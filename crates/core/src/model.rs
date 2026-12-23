//! IPC contract types shared by the Rust engine and the web UI.
//! SOURCE OF TRUTH: docs/DESIGN.md section G + docs/CONTRACT.md. Do not rename fields:
//! the frontend reads them as camelCase JSON. All keys are always present; Option = value or null.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Profile { Prevent, Protect }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode { Gentle, Balanced, Strict }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Theme { Dark, Light, System }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase { Setup, Work, Warning, Grace, Ready, Break, Away, Paused, Settling }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind { Micro, Long, Extended, Exercise, Practice }

/// Why the scheduler is paused. Manual reasons: Timed, Tomorrow, Meeting. Automatic: Plan, Fullscreen, Microphone, Camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason { Timed, Tomorrow, Meeting, Plan, Fullscreen, Microphone, Camera }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome { Completed, Skipped, Snoozed, Interrupted, Cancelled, Natural }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Action { Start, Snooze, Skip, Emergency }

/// JSON tokens: "minutes30", "minutes60", "minutes120", "tomorrow", "meeting".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Pause { Minutes30, Minutes60, Minutes120, Tomorrow, Meeting }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Section { Today, Exercises, Schedule, Insights, Settings, Help, Emergency }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub schema_version: u32,
    pub onboarded: bool,
    pub profile: Profile,
    pub mode: Mode,
    pub micro_interval_sec: u32,
    pub micro_duration_sec: u32,
    pub long_interval_sec: u32,
    pub long_duration_sec: u32,
    pub extend_alternate: bool,
    pub warning_sec: u32,
    pub grace_sec: u32,
    pub credit_idle: bool,
    pub pause_fullscreen: bool,
    pub pause_mic: bool,
    pub pause_camera: bool,
    pub plans: Vec<DndPlan>,
    pub enabled_exercises: Vec<String>,
    pub pencil_acknowledged: bool,
    /// "HH:mm" local time when evening lighting reminders start.
    pub evening: String,
    /// "HH:mm" or null (null disables late scoring and wind-down).
    pub bedtime: Option<String>,
    pub wind_down: bool,
    pub symptom_prompt: bool,
    /// "YYYY-MM-DD" date the eye-exam card is next due, or null when exam complete / not wanted.
    pub exam_due: Option<String>,
    pub sound: bool,
    pub autostart: bool,
    pub theme: Theme,
    pub high_contrast: bool,
    pub reduce_transparency: bool,
    pub text_percent: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DndPlan {
    pub id: String,
    pub name: String,
    /// ISO weekdays 1 = Monday ... 7 = Sunday.
    pub weekdays: Vec<u8>,
    /// "HH:mm" local, [start, end). end <= start means the range ends the next day.
    pub start: String,
    pub end: String,
    pub enabled: bool,
}

/// One activity sample. null = unknown / unsupported on this platform.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Detection {
    pub idle_sec: Option<u32>,
    /// true while a fullscreen app (not FarSight) or presentation is in the foreground.
    pub fullscreen: Option<bool>,
    pub microphone: Option<bool>,
    pub camera: Option<bool>,
    /// true when a tray / menu-bar icon is available. Set by the shell, not by ActivitySource.
    pub tray: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleState {
    pub phase: Phase,
    pub micro_in_sec: u32,
    pub long_in_sec: u32,
    pub next_kind: Kind,
    pub next_in_sec: u32,
    pub pause_reason: Option<Reason>,
    /// Local wall-clock time "YYYY-MM-DDTHH:MM:SS" (no offset; JS `new Date()` parses it as local),
    /// only for timed/tomorrow manual pauses and plans; else null.
    pub pause_until: Option<String>,
    pub settle_sec: u32,
    pub grace_left_sec: u32,
    /// Seconds of the current unbroken near-work run (resets after a >=300 s rest). Drives the "focus load" meter.
    pub current_run_sec: u32,
    /// Present only in warning / grace / ready / break.
    pub current: Option<BreakInfo>,
    pub detection: Detection,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BreakInfo {
    pub id: String,
    pub kind: Kind,
    pub mode: Mode,
    pub duration_sec: u32,
    pub remaining_sec: u32,
    pub warning_left_sec: u32,
    pub snoozes: u32,
    pub can_snooze: bool,
    pub can_skip: bool,
    pub scheduled: bool,
    pub exercise_id: Option<String>,
    /// zero-based
    pub step_index: u16,
    /// one-based within repeated sets (blink 1..15), 0 otherwise
    pub cycle: u16,
    pub instruction: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Exercise {
    pub id: String,
    pub title: String,
    /// "limited" | "none" | "care" | "clinician"
    pub evidence: String,
    pub caveat: String,
    pub steps: Vec<String>,
    pub duration_sec: u32,
    pub locked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Symptoms {
    pub blur: u8,
    pub dryness: u8,
    pub ache: u8,
    pub headache: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayStats {
    pub schema_version: u32,
    pub date: String,
    pub active_sec: u32,
    pub longest_sec: u32,
    pub micro_due: u32,
    pub micro_done: u32,
    pub long_due: u32,
    pub long_done: u32,
    pub quality_due: u32,
    pub quiet_done: u32,
    pub natural: u32,
    pub skipped: u32,
    pub snoozes: u32,
    pub blink_sets: u32,
    pub blink_offered: bool,
    pub late_sec: u32,
    pub late_observed: bool,
    pub bedtime_enabled: bool,
    pub outdoor_min: Option<u16>,
    pub light: Option<[bool; 3]>,
    pub posture: Option<[bool; 3]>,
    pub symptoms: Option<Symptoms>,
    pub symptom_dismissed: bool,
    pub exercise_counts: BTreeMap<String, u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScorePart {
    /// "micro" | "quality" | "long" | "continuous" | "blink" | "late" | "outdoor" | "light" | "posture"
    pub key: String,
    pub weight: u8,
    /// null = not applicable today (excluded and rescaled)
    pub fraction: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreBreakdown {
    pub total: Option<u8>,
    /// "Great" | "Good" | "Try one change tomorrow" | "Not enough data" | "Rest day"
    pub band: String,
    pub parts: Vec<ScorePart>,
    pub tip: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayView {
    pub stats: DayStats,
    pub score: ScoreBreakdown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Insights {
    /// Last seven local dates, oldest first, today last; missing dates synthesized empty.
    pub days: Vec<DayView>,
    pub average7: Option<u8>,
    pub streak: u32,
    /// true when any symptom rose vs the previous saved report → UI shows "Please get your eyes checked".
    pub worsening: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TickPayload {
    pub seq: u64,
    pub schedule: ScheduleState,
    pub today: DayView,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub settings: Settings,
    pub tick: TickPayload,
    pub exercises: Vec<Exercise>,
    pub insights: Insights,
    pub config_dir: String,
    /// "windows" | "macos" | "linux"
    pub platform: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BreakEnd {
    pub id: String,
    pub outcome: Outcome,
}

/// Patch for today's self-reported data. null = unchanged.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckIn {
    pub outdoor_min: Option<u16>,
    pub light: Option<[bool; 3]>,
    pub posture: Option<[bool; 3]>,
    pub symptoms: Option<Symptoms>,
    pub symptom_dismissed: Option<bool>,
}
