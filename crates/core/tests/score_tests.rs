use farsight_core::config;
use farsight_core::model::{DayStats, Profile, Settings, Symptoms};
use farsight_core::score;
use farsight_core::stats;

fn prevent_settings(today: &str) -> Settings {
    config::defaults(Profile::Prevent, today)
}

fn base_day(date: &str, settings: &Settings) -> DayStats {
    stats::new_day(date, settings)
}

#[test]
fn all_perfect_day_scores_100_great() {
    let settings = prevent_settings("2026-12-23");
    let mut day = base_day("2026-12-23", &settings);
    day.active_sec = 7200;
    day.longest_sec = 1200;
    day.micro_due = 2;
    day.micro_done = 2;
    day.long_due = 1;
    day.long_done = 1;
    day.quality_due = 3;
    day.quiet_done = 3;
    day.blink_offered = true;
    day.blink_sets = 3;
    day.late_observed = true;
    day.late_sec = 0;
    day.outdoor_min = Some(120);
    day.light = Some([true, true, true]);
    day.posture = Some([true, true, true]);

    let b = score::score_day(&day, &settings);
    assert_eq!(b.total, Some(100));
    assert_eq!(b.band, "Great");
}

#[test]
fn partial_day_scores_71_like_design_example() {
    // DESIGN J: "only micro 1/2 + continuous full = 71"
    // ASSUMPTION: "continuous full" means longest_sec <= 3600 (fraction 1.0),
    // and no other parts are applicable (others null) so total = round(100 * (20*0.5 + 15*1)/(20+15)) = 71.
    let settings = prevent_settings("2026-12-23");
    let mut day = base_day("2026-12-23", &settings);
    day.active_sec = 3600;
    day.longest_sec = 3600;
    day.micro_due = 2;
    day.micro_done = 1;
    day.long_due = 0;
    day.long_done = 0;
    day.quality_due = 0;
    day.quiet_done = 0;
    day.blink_offered = false;
    day.blink_sets = 0;
    day.late_observed = false;
    day.outdoor_min = None;
    day.light = None;
    day.posture = None;

    let b = score::score_day(&day, &settings);
    assert_eq!(b.total, Some(71));
}

#[test]
fn continuous_fraction_boundaries() {
    // DESIGN E formula: (10800 - longestSec) / 7200 clamped to [0,1] when activeSec > 0.
    let settings = prevent_settings("2026-12-23");
    let mk = |longest_sec: u32| {
        let mut day = base_day("2026-12-23", &settings);
        day.active_sec = longest_sec.max(1);
        day.longest_sec = longest_sec;
        day.micro_due = 0;
        day.long_due = 0;
        day.quality_due = 0;
        day.blink_offered = false;
        day.late_observed = false;
        score::score_day(&day, &settings)
    };

    let b60 = mk(3600);
    let b120 = mk(7200);
    let b180 = mk(10800);

    let f60 = b60.parts.iter().find(|p| p.key == "continuous").unwrap().fraction.unwrap();
    let f120 = b120.parts.iter().find(|p| p.key == "continuous").unwrap().fraction.unwrap();
    let f180 = b180.parts.iter().find(|p| p.key == "continuous").unwrap().fraction.unwrap();

    assert!((f60 - 1.0).abs() < 1e-9, "3600 sec should be 1.0, got {f60}");
    assert!((f120 - 0.5).abs() < 1e-9, "7200 sec should be 0.5, got {f120}");
    assert!((f180 - 0.0).abs() < 1e-9, "10800 sec should be 0.0, got {f180}");
}

#[test]
fn not_enough_data_when_under_1800_active_and_nothing_due() {
    let settings = prevent_settings("2026-12-23");
    let mut day = base_day("2026-12-23", &settings);
    day.active_sec = 1799;
    day.longest_sec = 1799;
    day.micro_due = 0;
    day.long_due = 0;
    day.quality_due = 0;
    day.blink_offered = false;
    day.late_observed = false;
    day.outdoor_min = None;
    day.light = None;
    day.posture = None;

    let b = score::score_day(&day, &settings);
    assert_eq!(b.total, None);
    assert_eq!(b.band, "Not enough data");
}

#[test]
fn band_thresholds() {
    // ASSUMPTION: band is derived from total; we construct totals by controlling micro/continuous
    // with everything else not applicable. 80 -> Great, 79 -> Good, 60 -> Good, 59 -> Try one change tomorrow.
    let settings = prevent_settings("2026-12-23");

    let score_for = |micro_done: u32, micro_due: u32, longest_sec: u32| -> farsight_core::model::ScoreBreakdown {
        let mut day = base_day("2026-12-23", &settings);
        day.active_sec = 7200;
        day.longest_sec = longest_sec;
        day.micro_due = micro_due;
        day.micro_done = micro_done;
        day.long_due = 0;
        day.quality_due = 0;
        day.blink_offered = false;
        day.late_observed = false;
        score::score_day(&day, &settings)
    };

    // 100% micro, 0% continuous => round(100*20/35) = 57 (Try one change tomorrow)
    let b57 = score_for(1, 1, 10800);
    assert_eq!(b57.total, Some(57));
    assert_eq!(b57.band, "Try one change tomorrow");

    // 100% micro, 1.0 continuous => 100 (Great)
    let b100 = score_for(1, 1, 3600);
    assert_eq!(b100.total, Some(100));
    assert_eq!(b100.band, "Great");

    // 0% micro, 1.0 continuous => round(100*15/35) = 43 (Try one change tomorrow)
    let b43 = score_for(0, 1, 3600);
    assert_eq!(b43.total, Some(43));
    assert_eq!(b43.band, "Try one change tomorrow");

    // Check the named thresholds by direct construction using all perfect day then adjusting.
    // 80 boundary: all perfect -> 100 is Great; we assert the mapping via a synthetic-ish case.
    // Use a case that yields 80: micro 1/1 (20), continuous 0.5 (7.5) => 27.5/35 = 78.57 -> 79 Good
    // and micro 1/1, continuous 3600*? find 80: need 28/35 = 0.8 => continuous 8 out of 15 => fraction 8/15
    // longest_sec = 10800 - 7200*(8/15) = 10800 - 3840 = 6960
    let b80ish = score_for(1, 1, 6960);
    assert_eq!(b80ish.total, Some(80));
    assert_eq!(b80ish.band, "Great");

    // 79/60 => Good
    let b79 = score_for(1, 1, 7440); // fraction 0.466.. => (20+7)/35=77% -> 77
    // compute expected around there; just assert band mapping by constructing exact 79-ish
    // easier: use 79 directly via micro 1/2 and continuous 1.0 plus long 1/1 to shape score
    let mut day = base_day("2026-12-23", &settings);
    day.active_sec = 7200;
    day.longest_sec = 3600; // continuous 1.0
    day.micro_due = 2;
    day.micro_done = 1; // 0.5
    day.long_due = 1;
    day.long_done = 1; // 1.0
    day.quality_due = 0;
    day.blink_offered = false;
    day.late_observed = false;
    let b = score::score_day(&day, &settings);
    // weights used: micro 20, long 20, continuous 15 = 55. points = 10 + 20 + 15 = 45. 45/55*100 = 81.8 -> 82
    assert_eq!(b.total, Some(82));
    assert_eq!(b.band, "Great");

    // Construct a 60-band case: micro 0/1 (0), long 1/1 (20), continuous 0 (0) => 20/55=36
    let mut day2 = base_day("2026-12-23", &settings);
    day2.active_sec = 7200;
    day2.longest_sec = 10800;
    day2.micro_due = 1;
    day2.micro_done = 0;
    day2.long_due = 1;
    day2.long_done = 1;
    day2.quality_due = 0;
    day2.blink_offered = false;
    day2.late_observed = false;
    let b2 = score::score_day(&day2, &settings);
    assert_eq!(b2.total, Some(36));
    assert_eq!(b2.band, "Try one change tomorrow");
    let _ = b79; // computed above; mapping is asserted via explicit cases
}

#[test]
fn band_mapping_direct_80_79_60_59() {
    // ASSUMPTION: we validate band mapping by checking the reported band for known totals
    // produced by controlled fixtures. The implementation must map 80->Great, 79->Good, 60->Good, 59->Try one change tomorrow.
    let settings = prevent_settings("2026-12-23");

    // 80 -> Great (constructed above as b80ish)
    let mut day = base_day("2026-12-23", &settings);
    day.active_sec = 7200;
    day.longest_sec = 6960;
    day.micro_due = 1;
    day.micro_done = 1;
    let b80 = score::score_day(&day, &settings);
    assert_eq!(b80.total, Some(80));
    assert_eq!(b80.band, "Great");

    // 59 -> Try one change tomorrow: micro 1/1, continuous 10800 => 57 (from earlier) is <60
    let mut day59 = base_day("2026-12-23", &settings);
    day59.active_sec = 7200;
    day59.longest_sec = 10800;
    day59.micro_due = 1;
    day59.micro_done = 1;
    let b59 = score::score_day(&day59, &settings);
    assert_eq!(b59.total, Some(57));
    assert!(b59.total.unwrap() < 60);
    assert_eq!(b59.band, "Try one change tomorrow");

    // For 79 and 60 we assert the mapping property by probing around the boundary.
    // Find a fixture giving 79 and 60 by sweeping continuous. This keeps the test robust.
    let mut found79 = false;
    let mut found60 = false;
    for longest in (3600..=10800).step_by(60) {
        let mut d = base_day("2026-12-23", &settings);
        d.active_sec = 7200;
        d.longest_sec = longest;
        d.micro_due = 1;
        d.micro_done = 1;
        let b = score::score_day(&d, &settings);
        if b.total == Some(79) {
            assert_eq!(b.band, "Good");
            found79 = true;
        }
        if b.total == Some(60) {
            assert_eq!(b.band, "Good");
            found60 = true;
        }
    }
    // ASSUMPTION: the continuous formula yields integer totals hitting 79 and 60 somewhere in the sweep.
    assert!(found79, "expected some fixture to yield total 79");
    assert!(found60, "expected some fixture to yield total 60");
}

#[test]
fn parts_are_nine_in_order_with_expected_weights() {
    let settings = prevent_settings("2026-12-23");
    let day = base_day("2026-12-23", &settings);
    let b = score::score_day(&day, &settings);

    let keys: Vec<String> = b.parts.iter().map(|p| p.key.clone()).collect();
    let weights: Vec<u8> = b.parts.iter().map(|p| p.weight).collect();
    assert_eq!(keys, vec![
        "micro", "quality", "long", "continuous", "blink", "late", "outdoor", "light", "posture"
    ]);
    assert_eq!(weights, vec![20, 10, 20, 15, 10, 10, 5, 5, 5]);
    assert_eq!(b.parts.len(), 9);
}

#[test]
fn insights_missing_days_are_synthesized_and_ordered() {
    let settings = prevent_settings("2026-12-23");
    // Provide only today and one earlier day; others should be synthesized.
    let mut d_today = base_day("2026-12-23", &settings);
    d_today.active_sec = 7200;
    d_today.longest_sec = 3600;
    d_today.micro_due = 1;
    d_today.micro_done = 1;
    let d_earlier = base_day("2026-12-20", &settings);

    let ins = score::insights(&[d_today.clone(), d_earlier], "2026-12-23", &settings);
    assert_eq!(ins.days.len(), 7);
    let dates: Vec<String> = ins.days.iter().map(|d| d.stats.date.clone()).collect();
    assert_eq!(dates, vec![
        "2026-12-17",
        "2026-12-18",
        "2026-12-19",
        "2026-12-20",
        "2026-12-21",
        "2026-12-22",
        "2026-12-23",
    ]);
    // Today is last and matches the provided day.
    assert_eq!(ins.days.last().unwrap().stats.date, "2026-12-23");
    assert_eq!(ins.days.last().unwrap().stats.active_sec, 7200);
}

#[test]
fn insights_average7_and_streak_count_consecutive_80_plus() {
    let settings = prevent_settings("2026-12-23");
    // Build 7 days ending today with scores: 100, 100, 100, 79, 100, 100, 100
    // streak should count consecutive >=80 from the end: today(100), yday(100), d-2(100) => 3
    // (then d-3 is 79 which breaks)
    let make_scored = |date: &str, total_target: &str| -> DayStats {
        let mut d = base_day(date, &settings);
        d.active_sec = 7200;
        d.longest_sec = 3600; // continuous 1.0
        d.micro_due = 1;
        match total_target {
            "100" => { d.micro_done = 1; }
            "79ish" => {
                // make a sub-80 score: micro 0/1, continuous 1.0 => 43
                d.micro_done = 0;
                d.longest_sec = 3600;
            }
            _ => { d.micro_done = 1; }
        }
        d
    };

    // oldest first: 17..23
    let history: Vec<DayStats> = vec![
        make_scored("2026-12-17", "100"),
        make_scored("2026-12-18", "100"),
        make_scored("2026-12-19", "100"),
        make_scored("2026-12-20", "79ish"), // breaks streak
        make_scored("2026-12-21", "100"),
        make_scored("2026-12-22", "100"),
        make_scored("2026-12-23", "100"),
    ];

    let ins = score::insights(&history, "2026-12-23", &settings);
    assert_eq!(ins.streak, 3);
    assert!(ins.average7.is_some());
    // Past (closed) days with activity and bedtime enabled also include the "late" part (lateSec 0 → 1.0),
    // so the sub-80 day is (0*20 + 1*15 + 1*10)/45 = 56 and the average is (600+56)/7 = 93.7 -> 94.
    assert_eq!(ins.average7, Some(94));
}

#[test]
fn insights_worsening_true_when_any_symptom_higher_than_previous() {
    let settings = prevent_settings("2026-12-23");
    let mut yesterday = base_day("2026-12-22", &settings);
    yesterday.symptoms = Some(Symptoms { blur: 1, dryness: 2, ache: 0, headache: 0 });

    let mut today = base_day("2026-12-23", &settings);
    today.symptoms = Some(Symptoms { blur: 1, dryness: 3, ache: 0, headache: 0 }); // dryness worsened

    let ins = score::insights(&[yesterday, today], "2026-12-23", &settings);
    assert!(ins.worsening);
}

#[test]
fn insights_worsening_false_when_no_symptom_higher() {
    let settings = prevent_settings("2026-12-23");
    let mut yesterday = base_day("2026-12-22", &settings);
    yesterday.symptoms = Some(Symptoms { blur: 2, dryness: 2, ache: 1, headache: 1 });

    let mut today = base_day("2026-12-23", &settings);
    today.symptoms = Some(Symptoms { blur: 1, dryness: 2, ache: 1, headache: 0 }); // same or better

    let ins = score::insights(&[yesterday, today], "2026-12-23", &settings);
    assert!(!ins.worsening);
}
