//! `farsight --import-settings <file.json>`: apply a settings patch (for example one an AI assistant generated
//! from a doctor's prescription, see docs/AI_CUSTOMIZE.md). The file holds a JSON object with any subset of the
//! Settings keys (camelCase). Keys not given keep their current value; unknown keys (e.g. "$comment",
//! "prescription") are ignored. The merged result is validated with the same rules as the Settings screen.
use std::path::{Path, PathBuf};

use farsight_core::{config, model::Settings};
use serde_json::Value;
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::engine::{Engine, Request};

pub const IMPORT_ARG: &str = "--import-settings";

/// The file argument after `--import-settings`, resolved against `cwd` when relative.
pub fn import_path(args: &[String], cwd: &Path) -> Option<PathBuf> {
    let index = args.iter().position(|a| a == IMPORT_ARG)?;
    let raw = PathBuf::from(args.get(index + 1)?);
    Some(if raw.is_absolute() { raw } else { cwd.join(raw) })
}

/// Merge a JSON patch object onto the current settings and validate the result.
pub fn merge(current: &Settings, patch: &Value) -> Result<Settings, String> {
    let Value::Object(patch) = patch else {
        return Err("The file must contain a JSON object of settings".into());
    };
    let mut base = serde_json::to_value(current).map_err(|e| e.to_string())?;
    if let Value::Object(map) = &mut base {
        for (key, value) in patch {
            // Only known keys; schemaVersion is owned by the app.
            if map.contains_key(key) && key != "schemaVersion" {
                map.insert(key.clone(), value.clone());
            }
        }
    }
    let merged: Settings =
        serde_json::from_value(base).map_err(|e| format!("Wrong value type: {e}"))?;
    config::validate(&merged)?;
    Ok(merged)
}

/// Read, merge, validate and save; reports the outcome as a notification. Never blocks the caller.
pub fn run(app: &AppHandle, path: PathBuf) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let result = apply(&app, &path);
        let (title, body) = match &result {
            Ok(()) => (
                "FarSight settings imported".to_string(),
                format!("Applied {}", path.display()),
            ),
            Err(e) => ("FarSight could not import settings".to_string(), e.clone()),
        };
        eprintln!("farsight: {title}: {body}");
        let _ = app.notification().builder().title(title).body(body).show();
        crate::windows::show_main(&app);
    });
}

fn apply(app: &AppHandle, path: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    let patch: Value =
        serde_json::from_str(&text).map_err(|e| format!("Not valid JSON: {e}"))?;
    let engine = app
        .try_state::<Engine>()
        .ok_or_else(|| "FarSight is still starting, try again".to_string())?;
    let snapshot = engine.call(Request::Snapshot)?;
    let merged = merge(&snapshot.settings, &patch)?;
    engine.call(|reply| Request::SaveSettings(Box::new(merged), reply))??;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use farsight_core::model::Profile;
    use serde_json::json;

    fn base() -> Settings {
        config::defaults(Profile::Prevent, "2026-12-23")
    }

    #[test]
    fn partial_patch_keeps_other_keys() {
        let s = merge(
            &base(),
            &json!({"microIntervalSec": 1500, "$comment": "from prescription"}),
        )
        .unwrap();
        assert_eq!(s.micro_interval_sec, 1500);
        assert_eq!(s.long_interval_sec, 3600);
    }

    #[test]
    fn out_of_bounds_is_rejected() {
        let err = merge(&base(), &json!({"microDurationSec": 5})).unwrap_err();
        assert_eq!(err, "Invalid setting: microDurationSec");
    }

    #[test]
    fn schema_version_cannot_be_overridden() {
        let s = merge(&base(), &json!({"schemaVersion": 99})).unwrap();
        assert_eq!(s.schema_version, config::SETTINGS_SCHEMA);
    }

    #[test]
    fn pencil_requires_acknowledgement() {
        assert!(merge(&base(), &json!({"enabledExercises": ["gaze", "pencil"]})).is_err());
        let s = merge(
            &base(),
            &json!({"enabledExercises": ["gaze", "pencil"], "pencilAcknowledged": true}),
        )
        .unwrap();
        assert!(s.enabled_exercises.contains(&"pencil".to_string()));
    }

    #[test]
    fn shipped_examples_are_valid() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/prescriptions");
        let mut count = 0;
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            let patch: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            merge(&base(), &patch).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            count += 1;
        }
        assert!(count >= 4);
    }

    #[test]
    fn relative_path_resolves_against_cwd() {
        let args = vec!["farsight".into(), IMPORT_ARG.into(), "rx.json".into()];
        assert_eq!(
            import_path(&args, Path::new("/home/me")),
            Some(PathBuf::from("/home/me/rx.json"))
        );
    }
}
