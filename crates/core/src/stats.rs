//! Day statistics persistence with local-date retention.
use crate::config::{
    self, atomic_write, decode, invalid_data, parse_date, quarantine, read_existing, version,
    STORAGE,
};
use crate::model::*;
use chrono::Duration;
use serde_json::Value;
use std::{fs, io, path::Path};

pub const STATS_SCHEMA: u32 = 1;
pub const KEEP_DAYS: i64 = 90;

/// Fresh empty day.
pub fn new_day(date: &str, settings: &Settings) -> DayStats {
    DayStats {
        schema_version: STATS_SCHEMA,
        date: date.into(),
        active_sec: 0,
        longest_sec: 0,
        micro_due: 0,
        micro_done: 0,
        long_due: 0,
        long_done: 0,
        quality_due: 0,
        quiet_done: 0,
        natural: 0,
        skipped: 0,
        snoozes: 0,
        blink_sets: 0,
        blink_offered: false,
        late_sec: 0,
        late_observed: false,
        bedtime_enabled: settings.bedtime.is_some(),
        outdoor_min: None,
        light: None,
        posture: None,
        symptoms: None,
        symptom_dismissed: false,
        exercise_counts: Default::default(),
    }
}

/// Combine a disk baseline with observations made after opening the same local date.
pub(crate) fn merge_day(today: &mut DayStats, persisted: DayStats) {
    today.active_sec = today.active_sec.saturating_add(persisted.active_sec);
    today.longest_sec = today.longest_sec.max(persisted.longest_sec);
    today.micro_due = today.micro_due.saturating_add(persisted.micro_due);
    today.micro_done = today.micro_done.saturating_add(persisted.micro_done);
    today.long_due = today.long_due.saturating_add(persisted.long_due);
    today.long_done = today.long_done.saturating_add(persisted.long_done);
    today.quality_due = today.quality_due.saturating_add(persisted.quality_due);
    today.quiet_done = today.quiet_done.saturating_add(persisted.quiet_done);
    today.natural = today.natural.saturating_add(persisted.natural);
    today.skipped = today.skipped.saturating_add(persisted.skipped);
    today.snoozes = today.snoozes.saturating_add(persisted.snoozes);
    today.blink_sets = today.blink_sets.saturating_add(persisted.blink_sets);
    today.blink_offered |= persisted.blink_offered;
    today.late_sec = today.late_sec.saturating_add(persisted.late_sec);
    today.late_observed |= persisted.late_observed;
    today.bedtime_enabled |= persisted.bedtime_enabled;
    today.outdoor_min = today.outdoor_min.or(persisted.outdoor_min);
    today.light = today.light.or(persisted.light);
    today.posture = today.posture.or(persisted.posture);
    today.symptoms = today.symptoms.or(persisted.symptoms);
    today.symptom_dismissed |= persisted.symptom_dismissed;
    for (id, persisted_count) in persisted.exercise_counts {
        let count = today.exercise_counts.entry(id).or_default();
        *count = count.saturating_add(persisted_count);
    }
}

fn decode_day(value: Value, date: &str) -> Option<DayStats> {
    let mut defaults = new_day(date, &config::defaults(Profile::Prevent, date));
    // An old file without bedtime metadata cannot establish eligibility.
    defaults.bedtime_enabled = false;
    let day = decode(value, STATS_SCHEMA, &defaults)?;
    (day.date == date).then_some(day)
}

pub fn load_day(dir: &Path, date: &str) -> Option<DayStats> {
    parse_date(date)?;
    let _guard = STORAGE.lock().unwrap_or_else(|error| error.into_inner());
    let path = dir.join("stats").join(format!("{date}.json"));
    let bytes = fs::read(&path).ok()?;
    if let Ok(value) = serde_json::from_slice::<Value>(&bytes) {
        if version(&value) > u64::from(STATS_SCHEMA) {
            return None;
        }
        if let Some(day) = decode_day(value, date) {
            return Some(day);
        }
    }
    quarantine(&path);
    None
}

/// Atomically replace a day, preserving future-schema files.
pub fn save_day(dir: &Path, day: &DayStats) -> io::Result<()> {
    if parse_date(&day.date).is_none() || day.schema_version != STATS_SCHEMA {
        return Err(invalid_data("Invalid stats date or schema"));
    }
    let _guard = STORAGE.lock().unwrap_or_else(|error| error.into_inner());
    let path = dir.join("stats").join(format!("{}.json", day.date));
    if let Some(bytes) = read_existing(&path)? {
        let value = serde_json::from_slice::<Value>(&bytes).ok();
        if value
            .as_ref()
            .is_some_and(|value| version(value) > u64::from(STATS_SCHEMA))
        {
            return Err(invalid_data("Newer stats schema"));
        }
        if value
            .and_then(|value| decode_day(value, &day.date))
            .is_none()
        {
            quarantine(&path);
        }
    }
    atomic_write(&path, &serde_json::to_vec_pretty(day)?)
}

fn dates(dir: &Path) -> impl Iterator<Item = String> {
    fs::read_dir(dir.join("stats"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name();
            let date = name.to_str()?.strip_suffix(".json")?;
            parse_date(date)?;
            Some(date.to_owned())
        })
}

/// All retained days, oldest first.
pub fn load_history(dir: &Path) -> Vec<DayStats> {
    let mut days: Vec<_> = dates(dir).filter_map(|date| load_day(dir, &date)).collect();
    days.sort_unstable_by(|left, right| left.date.cmp(&right.date));
    days
}

/// Delete recognized stats files more than KEEP_DAYS before today.
pub fn prune(dir: &Path, today: &str) {
    let Some(cutoff) =
        parse_date(today).and_then(|date| date.checked_sub_signed(Duration::days(KEEP_DAYS)))
    else {
        return;
    };
    let _guard = STORAGE.lock().unwrap_or_else(|error| error.into_inner());
    for date in dates(dir) {
        if parse_date(&date).is_some_and(|date| date < cutoff) {
            let path = dir.join("stats").join(format!("{date}.json"));
            // Old versions of the app must preserve future-schema files, even during cleanup.
            if let Ok(bytes) = fs::read(&path) {
                if !serde_json::from_slice::<Value>(&bytes)
                    .ok()
                    .is_some_and(|value| version(&value) > u64::from(STATS_SCHEMA))
                {
                    let _ = fs::remove_file(path);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn day(date: &str) -> DayStats {
        new_day(date, &config::defaults(Profile::Prevent, date))
    }

    #[test]
    fn new_day_honors_bedtime_setting() {
        let date = "2026-12-23";
        let mut settings = config::defaults(Profile::Prevent, date);
        settings.bedtime = None;
        let stats = new_day(date, &settings);
        assert!(!stats.bedtime_enabled);
        assert_eq!(stats.active_sec, 0);
        assert!(stats.exercise_counts.is_empty());
    }

    #[test]
    fn saves_and_replaces_stats() {
        let dir = tempdir().unwrap();
        let mut stats = day("2026-12-23");
        save_day(dir.path(), &stats).unwrap();
        stats.active_sec = 100;
        stats.outdoor_min = Some(0);
        save_day(dir.path(), &stats).unwrap();
        assert_eq!(load_day(dir.path(), &stats.date), Some(stats));
        assert_eq!(fs::read_dir(dir.path().join("stats")).unwrap().count(), 1);
    }

    #[test]
    fn history_orders_dates_and_rejects_invalid_names() {
        let dir = tempdir().unwrap();
        let first = day("2026-12-20");
        let last = day("2026-12-23");
        save_day(dir.path(), &last).unwrap();
        save_day(dir.path(), &first).unwrap();
        fs::write(dir.path().join("stats/arbitrary.json"), "invalid").unwrap();
        assert_eq!(load_history(dir.path()), [first, last]);
        assert!(save_day(dir.path(), &day("../escape")).is_err());
    }

    #[test]
    fn prune_keeps_day_at_cutoff() {
        let dir = tempdir().unwrap();
        let today = "2026-12-23";
        let cutoff = parse_date(today).unwrap() - Duration::days(90);
        save_day(dir.path(), &day(&cutoff.pred_opt().unwrap().to_string())).unwrap();
        let retained = day(&cutoff.to_string());
        save_day(dir.path(), &retained).unwrap();
        prune(dir.path(), today);
        assert_eq!(load_history(dir.path()), [retained]);
    }

    #[test]
    fn preserves_future_schema_even_during_prune() {
        let dir = tempdir().unwrap();
        fs::create_dir(dir.path().join("stats")).unwrap();
        let path = dir.path().join("stats/2020-01-01.json");
        fs::write(&path, r#"{"schemaVersion":2}"#).unwrap();
        assert!(load_day(dir.path(), "2020-01-01").is_none());
        assert!(save_day(dir.path(), &day("2020-01-01")).is_err());
        prune(dir.path(), "2026-12-23");
        assert!(path.exists());
    }

    #[test]
    fn migrates_older_data_and_quarantines_bad_date() {
        let dir = tempdir().unwrap();
        fs::create_dir(dir.path().join("stats")).unwrap();
        let path = dir.path().join("stats/2026-12-23.json");
        fs::write(&path, r#"{"schemaVersion":0,"activeSec":500}"#).unwrap();
        assert_eq!(load_day(dir.path(), "2026-12-23").unwrap().active_sec, 500);
        fs::write(&path, r#"{"schemaVersion":0,"date":"2026-12-22"}"#).unwrap();
        assert!(load_day(dir.path(), "2026-12-23").is_none());
        assert!(dir.path().join("stats/2026-12-23.json.corrupt-1").exists());
    }
}
