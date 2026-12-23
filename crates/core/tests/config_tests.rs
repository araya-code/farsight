use farsight_core::config;
use farsight_core::model::{Mode, Profile, Settings, Theme};
use std::fs;

fn sample_prevent(today: &str) -> Settings {
    config::defaults(Profile::Prevent, today)
}

fn sample_protect(today: &str) -> Settings {
    config::defaults(Profile::Protect, today)
}

#[test]
fn prevent_defaults_match_design_h() {
    let s = sample_prevent("2026-12-23");
    assert_eq!(s.schema_version, 1);
    assert!(!s.onboarded);
    assert_eq!(s.profile, Profile::Prevent);
    assert_eq!(s.mode, Mode::Balanced);
    assert_eq!(s.micro_interval_sec, 1200);
    assert_eq!(s.micro_duration_sec, 20);
    assert_eq!(s.long_interval_sec, 3600);
    assert_eq!(s.long_duration_sec, 300);
    assert!(s.extend_alternate);
    assert_eq!(s.warning_sec, 10);
    assert_eq!(s.grace_sec, 60);
    assert!(s.credit_idle);
    assert!(s.pause_fullscreen);
    assert!(s.pause_mic);
    assert!(s.pause_camera);
    assert!(s.plans.is_empty());
    assert_eq!(s.enabled_exercises, vec!["gaze".to_string(), "blink".to_string()]);
    assert!(!s.pencil_acknowledged);
    assert_eq!(s.evening, "18:00");
    assert_eq!(s.bedtime.as_deref(), Some("23:00"));
    assert!(s.wind_down);
    assert!(!s.symptom_prompt);
    assert_eq!(s.exam_due, None);
    assert!(!s.sound);
    assert!(!s.autostart);
    assert_eq!(s.theme, Theme::Dark);
    assert!(!s.high_contrast);
    assert!(!s.reduce_transparency);
    assert_eq!(s.text_percent, 100);
}

#[test]
fn protect_defaults_match_design_h() {
    let s = sample_protect("2026-12-23");
    assert_eq!(s.profile, Profile::Protect);
    assert!(s.symptom_prompt);
    assert_eq!(s.exam_due.as_deref(), Some("2026-12-23"));
    // Shared fields should still match the table.
    assert_eq!(s.micro_interval_sec, 1200);
    assert_eq!(s.micro_duration_sec, 20);
    assert_eq!(s.long_interval_sec, 3600);
    assert_eq!(s.long_duration_sec, 300);
    assert!(s.extend_alternate);
    assert_eq!(s.warning_sec, 10);
    assert_eq!(s.grace_sec, 60);
    assert_eq!(s.mode, Mode::Balanced);
    assert!(!s.onboarded);
    assert_eq!(s.schema_version, 1);
}

#[test]
fn shorter_rests_sets_long_duration_and_disables_alternate() {
    let mut s = sample_prevent("2026-12-23");
    config::shorter_rests(&mut s);
    assert_eq!(s.long_duration_sec, 120);
    assert!(!s.extend_alternate);
    // Other key fields unchanged.
    assert_eq!(s.micro_interval_sec, 1200);
    assert_eq!(s.long_interval_sec, 3600);
}

#[test]
fn validate_accepts_prevent_defaults() {
    let s = sample_prevent("2026-12-23");
    assert_eq!(config::validate(&s), Ok(()));
}

#[test]
fn validate_accepts_protect_defaults() {
    let s = sample_protect("2026-12-23");
    assert_eq!(config::validate(&s), Ok(()));
}

#[test]
fn validate_rejects_micro_interval_too_small() {
    let mut s = sample_prevent("2026-12-23");
    s.micro_interval_sec = 899;
    assert_eq!(config::validate(&s), Err("Invalid setting: microIntervalSec".to_string()));
}

#[test]
fn validate_rejects_micro_interval_too_large() {
    let mut s = sample_prevent("2026-12-23");
    s.micro_interval_sec = 1801;
    assert_eq!(config::validate(&s), Err("Invalid setting: microIntervalSec".to_string()));
}

#[test]
fn validate_rejects_micro_duration_too_small() {
    let mut s = sample_prevent("2026-12-23");
    s.micro_duration_sec = 19;
    assert_eq!(config::validate(&s), Err("Invalid setting: microDurationSec".to_string()));
}

#[test]
fn validate_rejects_micro_duration_too_large() {
    let mut s = sample_prevent("2026-12-23");
    s.micro_duration_sec = 31;
    assert_eq!(config::validate(&s), Err("Invalid setting: microDurationSec".to_string()));
}

#[test]
fn validate_rejects_long_interval_too_small() {
    let mut s = sample_prevent("2026-12-23");
    s.long_interval_sec = 3599;
    assert_eq!(config::validate(&s), Err("Invalid setting: longIntervalSec".to_string()));
}

#[test]
fn validate_rejects_long_interval_too_large() {
    let mut s = sample_prevent("2026-12-23");
    s.long_interval_sec = 5401;
    assert_eq!(config::validate(&s), Err("Invalid setting: longIntervalSec".to_string()));
}

#[test]
fn validate_rejects_long_duration_too_small() {
    let mut s = sample_prevent("2026-12-23");
    s.long_duration_sec = 119;
    assert_eq!(config::validate(&s), Err("Invalid setting: longDurationSec".to_string()));
}

#[test]
fn validate_rejects_long_duration_too_large() {
    let mut s = sample_prevent("2026-12-23");
    s.long_duration_sec = 301;
    assert_eq!(config::validate(&s), Err("Invalid setting: longDurationSec".to_string()));
}

#[test]
fn validate_rejects_warning_too_small() {
    let mut s = sample_prevent("2026-12-23");
    s.warning_sec = 4;
    assert_eq!(config::validate(&s), Err("Invalid setting: warningSec".to_string()));
}

#[test]
fn validate_rejects_warning_too_large() {
    let mut s = sample_prevent("2026-12-23");
    s.warning_sec = 31;
    assert_eq!(config::validate(&s), Err("Invalid setting: warningSec".to_string()));
}

#[test]
fn validate_rejects_grace_too_large() {
    let mut s = sample_prevent("2026-12-23");
    s.grace_sec = 121;
    assert_eq!(config::validate(&s), Err("Invalid setting: graceSec".to_string()));
}

#[test]
fn validate_rejects_text_percent_too_small() {
    let mut s = sample_prevent("2026-12-23");
    s.text_percent = 99;
    assert_eq!(config::validate(&s), Err("Invalid setting: textPercent".to_string()));
}

#[test]
fn validate_rejects_text_percent_too_large() {
    let mut s = sample_prevent("2026-12-23");
    s.text_percent = 201;
    assert_eq!(config::validate(&s), Err("Invalid setting: textPercent".to_string()));
}

#[test]
fn validate_rejects_plan_with_empty_weekdays() {
    let mut s = sample_prevent("2026-12-23");
    s.plans.push(farsight_core::model::DndPlan {
        id: "p1".to_string(),
        name: "Quiet time".to_string(),
        weekdays: vec![],
        start: "09:00".to_string(),
        end: "10:00".to_string(),
        enabled: true,
    });
    // ASSUMPTION: invalid plan shape is reported as the owning field name.
    assert_eq!(config::validate(&s), Err("Invalid setting: plans".to_string()));
}

#[test]
fn validate_rejects_plan_with_start_equal_end() {
    let mut s = sample_prevent("2026-12-23");
    s.plans.push(farsight_core::model::DndPlan {
        id: "p2".to_string(),
        name: "Quiet time".to_string(),
        weekdays: vec![1, 2, 3],
        start: "09:00".to_string(),
        end: "09:00".to_string(),
        enabled: true,
    });
    // ASSUMPTION: invalid plan shape is reported as the owning field name.
    assert_eq!(config::validate(&s), Err("Invalid setting: plans".to_string()));
}

#[test]
fn validate_rejects_unknown_exercise_id() {
    let mut s = sample_prevent("2026-12-23");
    s.enabled_exercises = vec!["gaze".to_string(), "notARealExercise".to_string()];
    assert_eq!(config::validate(&s), Err("Invalid setting: enabledExercises".to_string()));
}

#[test]
fn validate_rejects_pencil_without_acknowledgement() {
    let mut s = sample_prevent("2026-12-23");
    s.enabled_exercises = vec!["gaze".to_string(), "pencil".to_string()];
    s.pencil_acknowledged = false;
    // The error names the field the user changed (enabledExercises), not the acknowledgement flag.
    assert_eq!(config::validate(&s), Err("Invalid setting: enabledExercises".to_string()));
}

#[test]
fn save_then_load_roundtrip_in_tempdir() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut s = sample_protect("2026-12-23");
    s.onboarded = true;
    s.text_percent = 125;
    s.enabled_exercises = vec!["gaze".to_string(), "blink".to_string(), "palms".to_string()];

    config::save(dir.path(), &s).expect("save");
    let loaded = config::load(dir.path(), "2026-12-23");
    assert_eq!(loaded, s);
}

#[test]
fn load_malformed_settings_returns_defaults() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("settings.json");
    fs::write(&path, "{ this is not json").expect("write malformed");

    let loaded = config::load(dir.path(), "2026-12-23");
    let expected = config::defaults(Profile::Prevent, "2026-12-23");
    assert_eq!(loaded, expected);
}

#[test]
fn settings_json_uses_camel_case_keys() {
    let s = sample_prevent("2026-12-23");
    let value = serde_json::to_value(&s).expect("serialize");
    let obj = value.as_object().expect("object");
    for key in [
        "schemaVersion",
        "onboarded",
        "microIntervalSec",
        "microDurationSec",
        "longIntervalSec",
        "longDurationSec",
        "extendAlternate",
        "warningSec",
        "graceSec",
        "creditIdle",
        "pauseFullscreen",
        "pauseMic",
        "pauseCamera",
        "enabledExercises",
        "pencilAcknowledged",
        "windDown",
        "symptomPrompt",
        "examDue",
        "highContrast",
        "reduceTransparency",
        "textPercent",
    ] {
        assert!(obj.contains_key(key), "missing camelCase key: {key}");
    }
    // A couple of snake_case names must not appear.
    for bad in ["micro_interval_sec", "schema_version", "pause_fullscreen", "text_percent"] {
        assert!(!obj.contains_key(bad), "unexpected snake_case key: {bad}");
    }
}
