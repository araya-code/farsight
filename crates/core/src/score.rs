//! Eye Habit Score and historical insights.
use crate::config::parse_date;
use crate::model::*;
use crate::stats::new_day;
use chrono::Duration;
use std::collections::BTreeMap;

fn ratio(numerator: u32, denominator: u32) -> Option<f64> {
    (denominator != 0).then(|| f64::from(numerator) / f64::from(denominator))
}

fn checks(answers: Option<[bool; 3]>) -> Option<f64> {
    answers.map(|answers| f64::from(answers.into_iter().map(u8::from).sum::<u8>()) / 3.0)
}

fn calculate(day: &DayStats, settings: &Settings, closed: bool) -> ScoreBreakdown {
    let blink = settings.enabled_exercises.iter().any(|id| id == "blink");
    let late = settings.bedtime.is_some()
        && day.bedtime_enabled
        && (day.late_observed || (closed && day.active_sec > 0));
    let candidates = [
        (
            "micro",
            20,
            ratio(day.micro_done, day.micro_due),
            "Try taking the next short distance break.",
        ),
        (
            "quality",
            10,
            ratio(day.quiet_done, day.quality_due),
            "Try stepping away from input for the whole break.",
        ),
        (
            "long",
            20,
            ratio(day.long_done, day.long_due),
            "Try taking the next long rest away from the screen.",
        ),
        (
            "continuous",
            15,
            (day.active_sec > 0).then(|| (10800.0 - f64::from(day.longest_sec)) / 7200.0),
            "Try a longer rest between stretches of close work.",
        ),
        (
            "blink",
            10,
            (blink && (day.blink_offered || day.blink_sets > 0))
                .then(|| f64::from(day.blink_sets) / 3.0),
            "Try a gentle blink set during a long rest.",
        ),
        (
            "late",
            10,
            late.then(|| 1.0 - f64::from(day.late_sec) / 3600.0),
            "Try a screen-free hour before bed.",
        ),
        (
            "outdoor",
            5,
            day.outdoor_min.map(|minutes| f64::from(minutes) / 120.0),
            "Try spending a little more time outside.",
        ),
        (
            "light",
            5,
            checks(day.light),
            "Try a lamp beside your screen.",
        ),
        (
            "posture",
            5,
            checks(day.posture),
            "Try enlarging text so you can read without leaning.",
        ),
    ];
    let mut parts = Vec::new();
    let (mut weighted, mut weight, mut largest_loss) = (0.0, 0.0, 0.0);
    let mut tip = "Keep your usual rhythm.";
    for (key, points, fraction, suggestion) in candidates {
        // Contract: parts always lists all nine keys in table order; null = not applicable (excluded, rescaled).
        let Some(fraction) = fraction else {
            parts.push(ScorePart { key: key.into(), weight: points, fraction: None });
            continue;
        };
        let fraction = fraction.clamp(0.0, 1.0);
        let available = f64::from(points);
        let earned = available * fraction;
        weighted += earned;
        weight += available;
        if available - earned > largest_loss {
            largest_loss = available - earned;
            tip = suggestion;
        }
        parts.push(ScorePart {
            key: key.into(),
            weight: points,
            fraction: Some(fraction),
        });
    }
    let resolved = day.micro_due > 0 || day.long_due > 0;
    let total = (weight > 0.0 && (day.active_sec >= 1800 || resolved))
        .then(|| (100.0 * weighted / weight).round() as u8);
    let band = match total {
        Some(80..=100) => "Great",
        Some(60..=79) => "Good",
        Some(_) => "Try one change tomorrow",
        None if day.active_sec == 0 && !resolved => "Rest day",
        None => "Not enough data",
    };
    ScoreBreakdown {
        total,
        band: band.into(),
        parts,
        tip: tip.into(),
    }
}

/// Score an open day using the data observed so far.
pub fn score_day(day: &DayStats, settings: &Settings) -> ScoreBreakdown {
    calculate(day, settings, false)
}

fn worsened(current: Symptoms, previous: Symptoms) -> bool {
    current.blur > previous.blur
        || current.dryness > previous.dryness
        || current.ache > previous.ache
        || current.headache > previous.headache
}

/// Summarize the last seven calendar dates and use retained history for streaks.
pub fn insights(history: &[DayStats], today: &str, settings: &Settings) -> Insights {
    let Some(date) = parse_date(today) else {
        return Insights {
            days: Vec::new(),
            average7: None,
            streak: 0,
            worsening: false,
        };
    };
    let retained: BTreeMap<_, _> = history
        .iter()
        .filter_map(|day| {
            let key = parse_date(&day.date)?;
            (key <= date).then_some((key, day))
        })
        .collect();
    let days: Vec<_> = (0..7)
        .rev()
        .filter_map(|offset| {
            let key = date.checked_sub_signed(Duration::days(offset))?;
            let stats = retained
                .get(&key)
                .map_or_else(|| new_day(&key.to_string(), settings), |day| (*day).clone());
            let score = calculate(&stats, settings, key < date);
            Some(DayView { stats, score })
        })
        .collect();

    let (sum, count) = days
        .iter()
        .filter_map(|day| day.score.total)
        .fold((0_u32, 0_u32), |(sum, count), score| {
            (sum + u32::from(score), count + 1)
        });
    let average7 = (count > 0).then(|| ((sum + count / 2) / count) as u8);
    let streak = retained
        .iter()
        .rev()
        .filter_map(|(&key, day)| {
            let total = calculate(day, settings, key < date).total?;
            (key < date || total >= 80).then_some(total)
        })
        .take_while(|&total| total >= 80)
        .count() as u32;
    let mut reports = retained.values().rev().filter_map(|day| day.symptoms);
    let worsening = reports
        .next()
        .zip(reports.next())
        .is_some_and(|(current, previous)| worsened(current, previous));
    Insights {
        days,
        average7,
        streak,
        worsening,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::defaults;

    const TODAY: &str = "2026-12-23";
    fn fixtures() -> (Settings, DayStats) {
        let settings = defaults(Profile::Prevent, TODAY);
        let day = new_day(TODAY, &settings);
        (settings, day)
    }

    fn fraction(score: &ScoreBreakdown, key: &str) -> Option<f64> {
        score
            .parts
            .iter()
            .find(|part| part.key == key)
            .and_then(|part| part.fraction)
    }

    #[test]
    fn perfect_score_is_one_hundred() {
        let (s, mut d) = fixtures();
        d.active_sec = 3600;
        d.longest_sec = 3600;
        d.micro_due = 3;
        d.micro_done = 3;
        d.long_due = 1;
        d.long_done = 1;
        d.quality_due = 4;
        d.quiet_done = 4;
        d.blink_sets = 3;
        d.late_observed = true;
        d.outdoor_min = Some(120);
        d.light = Some([true; 3]);
        d.posture = Some([true; 3]);
        let score = score_day(&d, &s);
        assert_eq!(score.total, Some(100));
        assert_eq!(score.parts.len(), 9);
        assert_eq!(score.band, "Great");
        assert_eq!(score.tip, "Keep your usual rhythm.");
    }

    #[test]
    fn half_micro_and_full_continuous_rescale_to_seventy_one() {
        let (s, mut d) = fixtures();
        d.active_sec = 1800;
        d.longest_sec = 1800;
        d.micro_due = 2;
        d.micro_done = 1;
        let score = score_day(&d, &s);
        assert_eq!(score.total, Some(71));
        assert_eq!(score.band, "Good");
        assert_eq!(score.parts.len(), 9);
        assert_eq!(score.parts.iter().filter(|p| p.fraction.is_some()).count(), 2);
    }

    #[test]
    fn continuous_ramp_clamps_at_both_ends() {
        let (s, mut d) = fixtures();
        d.active_sec = 12000;
        for (seconds, expected) in [
            (1800, 1.0),
            (3600, 1.0),
            (7200, 0.5),
            (10800, 0.0),
            (12000, 0.0),
        ] {
            d.longest_sec = seconds;
            assert_eq!(fraction(&score_day(&d, &s), "continuous"), Some(expected));
        }
    }

    #[test]
    fn late_ramp_requires_observed_or_closed_time() {
        let (mut s, mut d) = fixtures();
        d.active_sec = 3600;
        assert_eq!(fraction(&score_day(&d, &s), "late"), None);
        assert_eq!(fraction(&calculate(&d, &s, true), "late"), Some(1.0));
        d.late_observed = true;
        for (seconds, expected) in [(0, 1.0), (1800, 0.5), (3600, 0.0)] {
            d.late_sec = seconds;
            assert_eq!(fraction(&score_day(&d, &s), "late"), Some(expected));
        }
        s.bedtime = None;
        assert_eq!(fraction(&score_day(&d, &s), "late"), None);
    }

    #[test]
    fn score_null_rules_and_rest_day() {
        let (s, mut d) = fixtures();
        assert_eq!(score_day(&d, &s).band, "Rest day");
        d.active_sec = 1799;
        assert_eq!(score_day(&d, &s).total, None);
        assert_eq!(score_day(&d, &s).band, "Not enough data");
        d.active_sec = 1800;
        assert_eq!(score_day(&d, &s).total, Some(100));
        d.active_sec = 100;
        d.micro_due = 1;
        d.micro_done = 1;
        assert_eq!(score_day(&d, &s).total, Some(100));
    }

    #[test]
    fn explicit_false_and_zero_are_scored() {
        let (s, mut d) = fixtures();
        d.active_sec = 1800;
        assert_eq!(fraction(&score_day(&d, &s), "light"), None);
        d.light = Some([false; 3]);
        d.outdoor_min = Some(0);
        assert_eq!(fraction(&score_day(&d, &s), "light"), Some(0.0));
        assert_eq!(fraction(&score_day(&d, &s), "outdoor"), Some(0.0));
        d.outdoor_min = Some(180);
        assert_eq!(fraction(&score_day(&d, &s), "outdoor"), Some(1.0));
    }

    #[test]
    fn blink_eligibility_and_skip_quality() {
        let (mut s, mut d) = fixtures();
        d.micro_due = 1;
        d.quality_due = 1;
        d.skipped = 1;
        assert_eq!(fraction(&score_day(&d, &s), "quality"), Some(0.0));
        assert_eq!(fraction(&score_day(&d, &s), "blink"), None);
        d.blink_offered = true;
        assert_eq!(fraction(&score_day(&d, &s), "blink"), Some(0.0));
        s.enabled_exercises.clear();
        assert_eq!(fraction(&score_day(&d, &s), "blink"), None);
    }

    #[test]
    fn tips_break_ties_in_table_order() {
        let (s, mut d) = fixtures();
        d.micro_due = 1;
        d.long_due = 1;
        assert_eq!(
            score_day(&d, &s).tip,
            "Try taking the next short distance break."
        );
    }

    #[test]
    fn insights_fill_gaps_and_round_average_half_up() {
        let (s, mut perfect) = fixtures();
        perfect.active_sec = 1800;
        perfect.bedtime_enabled = false;
        let mut weak = perfect.clone();
        weak.date = "2026-12-19".into();
        weak.micro_due = 2;
        weak.micro_done = 1;
        let result = insights(&[perfect, weak], TODAY, &s);
        assert_eq!(result.days.len(), 7);
        assert_eq!(result.days[0].stats.date, "2026-12-17");
        assert_eq!(result.days[1].score.total, None);
        assert_eq!(result.average7, Some(86));
        assert_eq!(result.streak, 1);
    }

    #[test]
    fn today_miss_only_breaks_streak_after_midnight() {
        let (s, mut today) = fixtures();
        today.micro_due = 1;
        let mut good = today.clone();
        good.date = "2026-12-21".into();
        good.micro_done = 1;
        let history = [today, good];
        assert_eq!(insights(&history, TODAY, &s).streak, 1);
        assert_eq!(insights(&history, "2026-12-24", &s).streak, 0);
    }

    #[test]
    fn worsening_is_independent_of_perfect_score_and_ignores_missing_reports() {
        let (s, mut today) = fixtures();
        today.active_sec = 1800;
        today.symptoms = Some(Symptoms {
            blur: 3,
            dryness: 0,
            ache: 0,
            headache: 0,
        });
        let mut previous = today.clone();
        previous.date = "2026-12-19".into();
        previous.symptoms = Some(Symptoms {
            blur: 2,
            dryness: 8,
            ache: 0,
            headache: 0,
        });
        let missing = new_day("2026-12-22", &s);
        let result = insights(&[missing, today, previous], TODAY, &s);
        assert!(result.worsening);
        assert_eq!(result.days.last().unwrap().score.total, Some(100));
    }
}
