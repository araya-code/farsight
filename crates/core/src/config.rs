//! Settings defaults, validation and persistence.
use crate::exercises;
use crate::model::*;
use chrono::{NaiveDate, NaiveTime};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

pub const SETTINGS_SCHEMA: u32 = 1;
pub(crate) static STORAGE: Mutex<()> = Mutex::new(());
static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

/// Preset defaults (DESIGN.md H table). Protect sets examDue to today.
pub fn defaults(profile: Profile, today: &str) -> Settings {
    let protect = profile == Profile::Protect;
    Settings {
        schema_version: SETTINGS_SCHEMA,
        onboarded: false,
        profile,
        mode: Mode::Balanced,
        micro_interval_sec: 1200,
        micro_duration_sec: 20,
        long_interval_sec: 3600,
        long_duration_sec: 300,
        extend_alternate: true,
        warning_sec: 10,
        grace_sec: 60,
        credit_idle: true,
        pause_fullscreen: true,
        pause_mic: true,
        pause_camera: true,
        plans: Vec::new(),
        enabled_exercises: vec!["gaze".into(), "blink".into()],
        pencil_acknowledged: false,
        evening: "18:00".into(),
        bedtime: Some("23:00".into()),
        wind_down: true,
        symptom_prompt: protect,
        exam_due: protect.then(|| today.into()),
        sound: false,
        autostart: false,
        theme: Theme::Dark,
        high_contrast: false,
        reduce_transparency: false,
        text_percent: 100,
    }
}

/// "Shorter rests" variant.
pub fn shorter_rests(s: &mut Settings) {
    s.long_duration_sec = 120;
    s.extend_alternate = false;
}

pub(crate) fn parse_time(input: &str) -> Option<NaiveTime> {
    let [a, b, b':', c, d] = *input.as_bytes() else {
        return None;
    };
    [a, b, c, d]
        .iter()
        .all(u8::is_ascii_digit)
        .then(|| NaiveTime::parse_from_str(input, "%H:%M").ok())
        .flatten()
}

pub(crate) fn parse_date(input: &str) -> Option<NaiveDate> {
    if input.len() != 10 {
        return None;
    }
    let date = NaiveDate::parse_from_str(input, "%Y-%m-%d").ok()?;
    (date.to_string() == input).then_some(date)
}

/// Report the first invalid field using its IPC name.
pub fn validate(s: &Settings) -> Result<(), String> {
    let bounds = [
        (s.schema_version == SETTINGS_SCHEMA, "schemaVersion"),
        (
            (900..=1800).contains(&s.micro_interval_sec),
            "microIntervalSec",
        ),
        (
            (20..=30).contains(&s.micro_duration_sec),
            "microDurationSec",
        ),
        (
            (3600..=5400).contains(&s.long_interval_sec),
            "longIntervalSec",
        ),
        (
            (120..=300).contains(&s.long_duration_sec),
            "longDurationSec",
        ),
        ((5..=30).contains(&s.warning_sec), "warningSec"),
        (s.grace_sec <= 120, "graceSec"),
        (
            s.plans.iter().all(|plan| {
                !plan.weekdays.is_empty()
                    && plan.weekdays.iter().all(|day| (1..=7).contains(day))
                    && parse_time(&plan.start).is_some()
                    && parse_time(&plan.end).is_some()
                    && plan.start != plan.end
            }),
            "plans",
        ),
        (
            s.enabled_exercises
                .iter()
                .all(|id| exercises::known(id) && (id != "pencil" || s.pencil_acknowledged)),
            "enabledExercises",
        ),
        (parse_time(&s.evening).is_some(), "evening"),
        (
            s.bedtime
                .as_deref()
                .map_or(true, |time| parse_time(time).is_some()),
            "bedtime",
        ),
        (
            s.exam_due
                .as_deref()
                .map_or(true, |date| parse_date(date).is_some()),
            "examDue",
        ),
        ((100..=200).contains(&s.text_percent), "textPercent"),
    ];
    for (valid, field) in bounds {
        if !valid {
            return Err(format!("Invalid setting: {field}"));
        }
    }
    Ok(())
}

enum StoredSettings {
    Good(Settings),
    Future,
    Corrupt,
}

fn read_settings(bytes: &[u8], today: &str) -> StoredSettings {
    if let Ok(value) = serde_json::from_slice::<Value>(bytes) {
        if version(&value) > u64::from(SETTINGS_SCHEMA) {
            return StoredSettings::Future;
        }
        let profile = if value.get("profile").and_then(Value::as_str) == Some("protect") {
            Profile::Protect
        } else {
            Profile::Prevent
        };
        if let Some(settings) = decode(value, SETTINGS_SCHEMA, &defaults(profile, today)) {
            if validate(&settings).is_ok() {
                return StoredSettings::Good(settings);
            }
        }
    }
    StoredSettings::Corrupt
}

/// Recover a missing or malformed settings file from the last good backup.
pub fn load(dir: &Path, today: &str) -> Settings {
    let _guard = STORAGE.lock().unwrap_or_else(|error| error.into_inner());
    let path = dir.join("settings.json");
    if let Ok(bytes) = fs::read(&path) {
        match read_settings(&bytes, today) {
            StoredSettings::Good(settings) => return settings,
            StoredSettings::Future => return defaults(Profile::Prevent, today),
            StoredSettings::Corrupt => quarantine(&path),
        }
    }
    if let Ok(bytes) = fs::read(dir.join("settings.json.bak")) {
        if let StoredSettings::Good(settings) = read_settings(&bytes, today) {
            return settings;
        }
    }
    defaults(Profile::Prevent, today)
}

pub fn save(dir: &Path, s: &Settings) -> io::Result<()> {
    validate(s).map_err(invalid_data)?;
    let _guard = STORAGE.lock().unwrap_or_else(|error| error.into_inner());
    let path = dir.join("settings.json");
    if let Some(bytes) = read_existing(&path)? {
        match read_settings(&bytes, s.exam_due.as_deref().unwrap_or("1970-01-01")) {
            StoredSettings::Future => return Err(invalid_data("Newer settings schema")),
            StoredSettings::Good(_) => atomic_write(&dir.join("settings.json.bak"), &bytes)?,
            StoredSettings::Corrupt => quarantine(&path),
        }
    }
    atomic_write(&path, &serde_json::to_vec_pretty(s)?)
}

pub(crate) fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

pub(crate) fn version(value: &Value) -> u64 {
    value
        .get("schemaVersion")
        .and_then(Value::as_u64)
        .unwrap_or(0)
}

pub(crate) fn decode<T: DeserializeOwned + Serialize>(
    value: Value,
    schema: u32,
    defaults: &T,
) -> Option<T> {
    let stored = version(&value);
    let object = value.as_object()?;
    if object.is_empty()
        || object
            .get("schemaVersion")
            .is_some_and(|value| value.as_u64().is_none())
    {
        return None;
    }
    if stored > u64::from(schema) {
        return None;
    }
    let value = if stored < u64::from(schema) {
        let mut merged = serde_json::to_value(defaults).ok()?.as_object()?.clone();
        merged.extend(object.clone());
        merged.insert("schemaVersion".into(), schema.into());
        Value::Object(merged)
    } else {
        value
    };
    serde_json::from_value(value).ok()
}

pub(crate) fn read_existing(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path
        .file_name()
        .expect("storage path has a filename")
        .to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}

pub(crate) fn quarantine(path: &Path) {
    for number in 1.. {
        let candidate = sibling(path, &format!(".corrupt-{number}"));
        match candidate.try_exists() {
            Ok(true) => continue,
            Ok(false) => {
                let _ = fs::rename(path, candidate);
            }
            Err(_) => {}
        }
        break;
    }
}

pub(crate) fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(path.parent().expect("storage path has a parent"))?;
    let (temp, mut file) = loop {
        let id = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let temp = sibling(path, &format!(".tmp-{}-{id}", std::process::id()));
        match OpenOptions::new().write(true).create_new(true).open(&temp) {
            Ok(file) => break (temp, file),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    };
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = written.and_then(|()| fs::rename(&temp, path));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    const TODAY: &str = "2026-12-23";

    #[test]
    fn prevent_defaults() {
        let s = defaults(Profile::Prevent, TODAY);
        assert_eq!(s.enabled_exercises, ["gaze", "blink"]);
        assert_eq!((s.micro_interval_sec, s.long_interval_sec), (1200, 3600));
        assert_eq!(
            (s.mode, s.theme, s.bedtime.as_deref()),
            (Mode::Balanced, Theme::Dark, Some("23:00"))
        );
        assert!(!s.onboarded && !s.symptom_prompt && s.exam_due.is_none());
        assert_eq!(validate(&s), Ok(()));
    }

    #[test]
    fn protect_differs_in_check_in_and_exam_date() {
        let s = defaults(Profile::Protect, TODAY);
        assert!(s.symptom_prompt);
        assert_eq!(s.exam_due.as_deref(), Some(TODAY));
        assert_eq!(validate(&s), Ok(()));
    }

    #[test]
    fn shorter_profile_keeps_interval() {
        let mut s = defaults(Profile::Prevent, TODAY);
        shorter_rests(&mut s);
        assert_eq!(
            (s.long_duration_sec, s.long_interval_sec, s.extend_alternate),
            (120, 3600, false)
        );
    }

    #[test]
    fn validates_numeric_boundaries() {
        let mut s = defaults(Profile::Prevent, TODAY);
        s.micro_interval_sec = 899;
        assert_eq!(
            validate(&s),
            Err("Invalid setting: microIntervalSec".into())
        );
        s.micro_interval_sec = 900;
        s.text_percent = 201;
        assert_eq!(validate(&s), Err("Invalid setting: textPercent".into()));
        s.text_percent = 200;
        s.grace_sec = 0;
        assert_eq!(validate(&s), Ok(()));
    }

    #[test]
    fn validates_plan_days_and_times() {
        let mut s = defaults(Profile::Prevent, TODAY);
        s.plans.push(DndPlan {
            id: "quiet".into(),
            name: "Quiet time".into(),
            weekdays: vec![7],
            start: "22:00".into(),
            end: "01:00".into(),
            enabled: true,
        });
        assert_eq!(validate(&s), Ok(()));
        for days in [vec![], vec![0], vec![8]] {
            s.plans[0].weekdays = days;
            assert_eq!(validate(&s), Err("Invalid setting: plans".into()));
        }
        s.plans[0].weekdays = vec![1];
        for end in ["22:00", "24:00", "1:00", "01:00:00"] {
            s.plans[0].end = end.into();
            assert_eq!(validate(&s), Err("Invalid setting: plans".into()));
        }
    }

    #[test]
    fn validates_exercises_and_acknowledgment() {
        let mut s = defaults(Profile::Prevent, TODAY);
        s.enabled_exercises.push("pencil".into());
        assert_eq!(
            validate(&s),
            Err("Invalid setting: enabledExercises".into())
        );
        s.pencil_acknowledged = true;
        assert_eq!(validate(&s), Ok(()));
        s.enabled_exercises.push("missing".into());
        assert_eq!(
            validate(&s),
            Err("Invalid setting: enabledExercises".into())
        );
    }

    #[test]
    fn repeat_save_preserves_previous_good_settings() {
        let dir = tempdir().unwrap();
        let mut s = defaults(Profile::Prevent, TODAY);
        save(dir.path(), &s).unwrap();
        assert!(!dir.path().join("settings.json.bak").exists());
        s.onboarded = true;
        save(dir.path(), &s).unwrap();
        assert_eq!(load(dir.path(), TODAY), s);
        let backup: Settings =
            serde_json::from_slice(&fs::read(dir.path().join("settings.json.bak")).unwrap())
                .unwrap();
        assert!(!backup.onboarded);
    }

    #[test]
    fn malformed_settings_are_quarantined_without_losing_previous_quarantine() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        fs::write(&path, "broken").unwrap();
        assert_eq!(load(dir.path(), TODAY), defaults(Profile::Prevent, TODAY));
        fs::write(&path, "broken again").unwrap();
        load(dir.path(), TODAY);
        assert_eq!(
            fs::read_to_string(dir.path().join("settings.json.corrupt-1")).unwrap(),
            "broken"
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("settings.json.corrupt-2")).unwrap(),
            "broken again"
        );
    }

    #[test]
    fn corrupt_settings_recover_valid_backup_across_restarts() {
        let dir = tempdir().unwrap();
        let mut previous = defaults(Profile::Protect, TODAY);
        previous.onboarded = true;
        save(dir.path(), &previous).unwrap();
        let mut latest = previous.clone();
        latest.mode = Mode::Strict;
        save(dir.path(), &latest).unwrap();
        fs::write(dir.path().join("settings.json"), "broken").unwrap();

        assert_eq!(load(dir.path(), TODAY), previous);
        assert_eq!(
            fs::read_to_string(dir.path().join("settings.json.corrupt-1")).unwrap(),
            "broken"
        );
        assert_eq!(load(dir.path(), TODAY), previous);
    }

    #[test]
    fn older_settings_fill_missing_fields() {
        let dir = tempdir().unwrap();
        fs::write(
            dir.path().join("settings.json"),
            r#"{"schemaVersion":0,"profile":"protect","onboarded":true}"#,
        )
        .unwrap();
        let s = load(dir.path(), TODAY);
        assert!(s.onboarded && s.symptom_prompt);
        assert_eq!(s.exam_due.as_deref(), Some(TODAY));
        assert_eq!(s.schema_version, SETTINGS_SCHEMA);
    }

    #[test]
    fn future_settings_are_left_intact() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let future = r#"{"schemaVersion":9,"future":true}"#;
        fs::write(&path, future).unwrap();
        let s = load(dir.path(), TODAY);
        assert!(save(dir.path(), &s).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), future);
    }
}
