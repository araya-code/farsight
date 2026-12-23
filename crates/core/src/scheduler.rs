//! Pure break scheduler state machine (DESIGN.md section F). No Tauri, no OS, no wall-clock reads.
//! The shell calls `tick` once per second and `command` for user actions, then executes the returned effects.
use crate::model::*;
use chrono::NaiveDateTime;

/// Injected time. `mono_ms` is monotonic (never goes backwards, jumps across sleep are detected by the
/// scheduler as a gap > 5 s and treated as Away). `local` is the local wall-clock time for plans/dates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Now {
    pub mono_ms: u64,
    pub local: NaiveDateTime,
}

/// User / tray / UI requests routed to the scheduler.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// micro / long (manual, no due/done counted) or practice
    StartBreak(Kind),
    /// act on the current opportunity; `id` must match `current.id` else Err("Break changed")
    BreakAction {
        id: String,
        action: Action,
    },
    StartExercise(String),
    Pause(Pause),
    Resume,
}

/// Side effects for the shell to execute AFTER the state is committed.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Show / update the pre-break toast (warning, grace or ready).
    ShowToast(BreakInfo),
    HideToast,
    /// Show the break overlay on displays per mode (Gentle = one display card, Balanced/Strict = all displays).
    ShowOverlay(BreakInfo),
    /// Hide overlay + toast and emit `break-end`.
    BreakEnded(BreakEnd),
    /// Play the soft chime once (only when settings.sound).
    Chime,
    /// Today's stats or score changed → persist and emit `stats-changed`.
    StatsChanged,
    /// Local date rolled over; contains the finished day to persist. Scheduler already started a new DayStats.
    DayRolled(DayStats),
    /// Non-intrusive OS notification (wind-down, continuous-use nudge, daily limits). Never more than one per 10 min.
    Notify {
        title: String,
        body: String,
    },
}

use crate::{
    config::{parse_date, parse_time},
    exercises,
    stats::{merge_day, new_day},
};
use chrono::{Datelike, Duration, NaiveDate, Timelike};
use std::collections::VecDeque;

const SNOOZE_SEC: u32 = 120;
const RUN_RESET_SEC: u32 = 300;
const QUIET_SEC: u32 = 2;
const BLINK_START_SLACK_SEC: u32 = 2;
const CLOSED_DAY_LIMIT: usize = 2;

#[derive(Clone, Copy)]
enum ManualPause {
    Timed(u64),
    Tomorrow(NaiveDate),
    Meeting,
}

#[derive(Clone, Copy)]
struct Protection {
    reason: Reason,
    until: Option<NaiveDateTime>,
}

struct Opportunity {
    id: String,
    kind: Kind,
    duration: u32,
    mode: Mode,
    scheduled: bool,
    exercise: Option<String>,
    snoozes: u32,
    snooze_left: u32,
    manual_start_only: bool,
}

struct Rest {
    start_ms: u64,
    observable: bool,
    quiet: bool,
    allow_blink: bool,
    blink_start_ms: Option<u64>,
    elapsed_sec: u32,
    blink_elapsed_sec: u32,
}

pub struct Scheduler {
    settings: Settings,
    today: DayStats,
    closing: Option<(NaiveDate, DayStats)>,
    closed_days: VecDeque<(NaiveDate, DayStats)>,
    day_seeded: bool,
    seed_changed: bool,
    date: NaiveDate,
    last: Now,
    detection: Detection,
    phase: Phase,
    next_id: u64,
    micro_work: u32,
    long_work: u32,
    extended_slot: bool,
    current_run: u32,
    pending: Option<Opportunity>,
    rest: Option<Rest>,
    warning_hold: u32,
    grace_left: u32,
    manual: Option<ManualPause>,
    protection: Option<Protection>,
    settle_until: u64,
    settle_left: u32,
    away_ms: u64,
    away_credited: [bool; 2],
    idle_baseline: Option<u32>,
    idle_buffer: Vec<NaiveDateTime>,
    work_ms: u64,
    work_since: u64,
    practice_started: u64,
    practice_pending: Option<Opportunity>,
    last_notice: Option<u64>,
    notices: u16,
    wind_down_notices: Option<(NaiveDateTime, u16)>,
}

impl Scheduler {
    /// today is the persisted DayStats for the injected local date.
    pub fn new(settings: Settings, today: DayStats, now: Now) -> Self {
        let phase = if settings.onboarded {
            Phase::Work
        } else {
            Phase::Setup
        };
        let day_seeded = today != new_day(&today.date, &settings);
        Self {
            settings,
            today,
            phase,
            last: now,
            work_since: now.mono_ms,
            date: now.local.date(),
            closing: None,
            closed_days: VecDeque::new(),
            day_seeded,
            seed_changed: false,
            detection: Detection::default(),
            next_id: 0,
            micro_work: 0,
            long_work: 0,
            extended_slot: false,
            current_run: 0,
            pending: None,
            rest: None,
            warning_hold: 0,
            grace_left: 0,
            manual: None,
            protection: None,
            settle_until: 0,
            settle_left: 0,
            away_ms: 0,
            away_credited: [false; 2],
            idle_baseline: None,
            idle_buffer: Vec::new(),
            work_ms: 0,
            practice_started: 0,
            practice_pending: None,
            last_notice: None,
            notices: 0,
            wind_down_notices: None,
        }
    }

    /// Called with the latest activity sample.
    pub fn tick(&mut self, now: Now, sample: &Detection) -> Vec<Effect> {
        let before = self.today.clone();
        let mut effects = Vec::new();
        let previous = self.last;
        self.last = now;
        self.detection = sample.clone();
        self.rollover(now, &mut effects);
        let gap = now.mono_ms.saturating_sub(previous.mono_ms);
        let long_gap = seconds(gap) >= RUN_RESET_SEC;
        let quiet = sample.idle_sec;
        let was_paused = self.phase == Phase::Paused;
        self.refresh_idle_baseline(quiet);
        if !self.settings.onboarded && !self.practicing() {
            self.phase = Phase::Setup;
        } else if self.refresh_protection(now, &mut effects) || was_paused {
            // The first unprotected sample establishes a new idle baseline.
            self.idle_baseline = self.detection.idle_sec;
        } else if self.practicing() {
            if gap > 5000 {
                self.finish(Outcome::Cancelled, now, &mut effects);
            } else {
                self.tick_practice(now, &mut effects);
            }
        } else if gap > 5000 {
            let mut rest_ms = 0;
            if self.phase == Phase::Break {
                if let Some(rest) = &self.rest {
                    rest_ms = previous.mono_ms.saturating_sub(rest.start_ms);
                }
                self.interrupt(now, &mut effects);
            }
            self.enter_away(&mut effects);
            let span = self.away_ms.saturating_add(rest_ms).saturating_add(gap);
            if long_gap {
                self.away_ms = span;
                self.away_credited = [true, true];
            } else {
                self.credit_away(span, &mut effects);
            }
        } else if self.phase == Phase::Break {
            self.tick_rest(now, quiet, &mut effects);
        } else {
            self.tick_activity(now, previous, &mut effects);
        }

        if long_gap {
            // Sleep starts a fresh cadence, including when it overlaps protection.
            self.current_run = 0;
            self.reset_timers(Kind::Long);
            self.pending = None;
        }
        if self.idle_buffer.is_empty() {
            self.close_day(&mut effects);
        }
        if std::mem::take(&mut self.seed_changed) || self.today != before {
            effects.push(Effect::StatsChanged);
        }
        effects
    }

    pub fn command(&mut self, now: Now, cmd: Command) -> Result<Vec<Effect>, String> {
        let unavailable = || "Action unavailable".to_owned();
        match &cmd {
            Command::BreakAction { id, action } => {
                let Some(info) = self.current().filter(|info| &info.id == id) else {
                    return Err("Break changed".into());
                };
                let allowed = match action {
                    Action::Start => self.phase != Phase::Break,
                    Action::Snooze => info.can_snooze,
                    Action::Skip => info.can_skip,
                    Action::Emergency => true,
                };
                if !allowed {
                    return Err(unavailable());
                }
            }
            Command::StartBreak(Kind::Practice)
                if matches!(self.phase, Phase::Setup | Phase::Work) => {}
            Command::StartBreak(Kind::Micro | Kind::Long) if self.phase == Phase::Work => {}
            Command::StartBreak(Kind::Micro | Kind::Long)
                if matches!(self.phase, Phase::Warning | Phase::Grace | Phase::Ready)
                    && !self.practicing() => {}
            Command::StartExercise(id) if self.exercise_available(id, now) => {}
            Command::Pause(_) | Command::Resume => {}
            _ => return Err(unavailable()),
        }

        let before = self.today.clone();
        let mut effects = Vec::new();
        self.rollover(now, &mut effects);
        match cmd {
            Command::StartBreak(Kind::Practice) => {
                self.practice_pending = self.pending.take();
                self.allocate(Kind::Practice, false, None);
                self.practice_started = now.mono_ms;
                self.phase = Phase::Warning;
                self.show_toast(&mut effects);
            }
            Command::StartBreak(kind) => {
                let long_requested = kind == Kind::Long;
                let replacing_micro = long_requested
                    && self
                        .pending
                        .as_ref()
                        .is_some_and(|pending| pending.kind == Kind::Micro);
                if self.pending.is_none() || replacing_micro {
                    self.commit_idle_buffer();
                    let scheduled =
                        long_requested && self.long_work >= self.settings.long_interval_sec;
                    let kind = if long_requested {
                        self.long_kind()
                    } else {
                        kind
                    };
                    self.allocate(kind, scheduled, None);
                }
                self.start_rest(now, &mut effects);
            }
            Command::BreakAction { action, .. } => match action {
                Action::Start => self.start_rest(now, &mut effects),
                Action::Snooze => self.snooze(now, &mut effects),
                Action::Skip | Action::Emergency => {
                    self.finish(Outcome::Skipped, now, &mut effects)
                }
            },
            Command::StartExercise(id) => {
                if let Some(rest) = self.rest.as_mut() {
                    rest.blink_start_ms = Some(now.mono_ms);
                    rest.blink_elapsed_sec = 0;
                } else {
                    self.allocate(Kind::Exercise, false, Some(id));
                    self.start_rest(now, &mut effects);
                }
            }
            Command::Pause(duration) => {
                self.manual = Some(match duration {
                    Pause::Meeting => ManualPause::Meeting,
                    Pause::Tomorrow => ManualPause::Tomorrow(
                        now.local.date().succ_opt().unwrap_or(now.local.date()),
                    ),
                    Pause::Minutes30 => ManualPause::Timed(now.mono_ms.saturating_add(1_800_000)),
                    Pause::Minutes60 => ManualPause::Timed(now.mono_ms.saturating_add(3_600_000)),
                    Pause::Minutes120 => ManualPause::Timed(now.mono_ms.saturating_add(7_200_000)),
                });
                if self.settings.onboarded || self.practicing() {
                    self.refresh_protection(now, &mut effects);
                }
            }
            Command::Resume => {
                self.manual = None;
                if self.settings.onboarded || self.practicing() {
                    self.refresh_protection(now, &mut effects);
                }
            }
        }
        if self.idle_buffer.is_empty() {
            self.close_day(&mut effects);
        }
        if self.today != before {
            effects.push(Effect::StatsChanged);
        }
        Ok(effects)
    }

    /// Replace already validated settings.
    pub fn update_settings(&mut self, now: Now, settings: Settings) -> Vec<Effect> {
        let before = self.today.clone();
        let mut effects = Vec::new();
        self.rollover(now, &mut effects);
        let credit_changed = self.settings.credit_idle != settings.credit_idle;
        let schedule_changed = self.settings.micro_interval_sec != settings.micro_interval_sec
            || self.settings.long_interval_sec != settings.long_interval_sec
            || self.settings.warning_sec != settings.warning_sec
            || self.settings.grace_sec != settings.grace_sec;
        if self.settings.bedtime != settings.bedtime && self.today.active_sec == 0 {
            self.today.bedtime_enabled = settings.bedtime.is_some();
        }
        self.settings = settings;
        if credit_changed {
            self.idle_buffer.clear();
            self.idle_baseline = self.detection.idle_sec;
        }

        if self.practicing() {
            if self.settings.onboarded || self.protection_at(now).is_some() {
                self.refresh_protection(now, &mut effects);
            }
        } else if !self.settings.onboarded {
            self.interrupt(now, &mut effects);
            self.pending = None;
            self.phase = Phase::Setup;
            self.protection = None;
            self.idle_buffer.clear();
        } else if !self.refresh_protection(now, &mut effects) && self.phase == Phase::Setup {
            self.phase = Phase::Work;
            self.work_since = now.mono_ms;
            self.idle_baseline = self.detection.idle_sec;
        }
        let long_kind = self.long_kind();
        let pending = if self.practicing() {
            self.practice_pending.as_mut()
        } else {
            self.pending.as_mut().filter(|_| self.phase != Phase::Break)
        };
        if let Some(pending) = pending {
            pending.mode = self.settings.mode;
            if is_long(pending.kind) {
                pending.kind = long_kind;
            }
            pending.duration =
                Self::duration(&self.settings, pending.kind, pending.exercise.as_deref());
        }
        if self.working() && !self.practicing() {
            if schedule_changed && self.visible_pending() {
                effects.push(Effect::HideToast);
                self.phase = Phase::Work;
                self.warning_hold = 0;
            }
            if self.phase == Phase::Work {
                self.consider_warning(schedule_changed, &mut effects);
            } else {
                self.show_toast(&mut effects);
            }
        }
        if self.idle_buffer.is_empty() {
            self.close_day(&mut effects);
        }
        if self.today != before {
            effects.push(Effect::StatsChanged);
        }
        effects
    }

    /// Apply a validated self-report patch.
    pub fn check_in(&mut self, check: &CheckIn) -> Result<Vec<Effect>, String> {
        if check.outdoor_min.is_some_and(|minutes| minutes > 1440) {
            return Err("Invalid setting: outdoorMin".into());
        }
        if check.symptoms.is_some_and(|s| {
            [s.blur, s.dryness, s.ache, s.headache]
                .into_iter()
                .any(|value| value > 10)
        }) {
            return Err("Invalid setting: symptoms".into());
        }
        let before = self.today.clone();
        if let Some(value) = check.outdoor_min {
            self.today.outdoor_min = Some(value);
        }
        if let Some(value) = check.light {
            self.today.light = Some(value);
        }
        if let Some(value) = check.posture {
            self.today.posture = Some(value);
        }
        if let Some(value) = check.symptoms {
            self.today.symptoms = Some(value);
        }
        if let Some(value) = check.symptom_dismissed {
            self.today.symptom_dismissed = value;
        }
        Ok(if self.today == before {
            Vec::new()
        } else {
            vec![Effect::StatsChanged]
        })
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn state(&self) -> ScheduleState {
        let provisional = self.idle_buffer.len() as u32;
        let micro_in_sec = self.remaining(Kind::Micro).saturating_sub(provisional);
        let long_in_sec = self.remaining(self.long_kind()).saturating_sub(provisional);
        let (next_kind, next_in_sec) = if long_in_sec <= micro_in_sec {
            (self.long_kind(), long_in_sec)
        } else {
            (Kind::Micro, micro_in_sec)
        };
        ScheduleState {
            phase: self.phase,
            micro_in_sec,
            long_in_sec,
            next_kind,
            next_in_sec,
            pause_reason: self.protection.map(|p| p.reason),
            // The webview interprets an offset-free date-time in the user's local timezone.
            pause_until: self
                .protection
                .and_then(|p| p.until)
                .map(|until| until.format("%Y-%m-%dT%H:%M:%S").to_string()),
            settle_sec: if self.phase == Phase::Settling {
                self.settle_left
            } else {
                0
            },
            grace_left_sec: if self.phase == Phase::Grace {
                self.grace_left
            } else {
                0
            },
            current_run_sec: self.current_run,
            current: self.current(),
            detection: self.detection.clone(),
        }
    }

    pub fn today(&self) -> &DayStats {
        &self.today
    }

    /// The shell could not show the break overlay for break `id` (no monitor, window creation failed).
    /// Return a regular break to Ready for manual retry, or cancel a standalone session.
    pub fn presentation_failed(&mut self, now: Now, id: &str) -> Vec<Effect> {
        let Some(pending) = self
            .pending
            .as_mut()
            .filter(|pending| self.phase == Phase::Break && pending.id == id)
        else {
            return Vec::new();
        };
        let mut effects = Vec::new();
        if matches!(pending.kind, Kind::Practice | Kind::Exercise) {
            self.finish(Outcome::Cancelled, now, &mut effects);
        } else {
            pending.manual_start_only = true;
            self.rest = None;
            self.work_since = now.mono_ms;
            self.idle_baseline = self.detection.idle_sec;
            self.ready(&mut effects);
        }
        effects
    }

    /// Merge a disk record into a freshly opened day. Loaded and cached days already have a
    /// baseline. The next tick emits StatsChanged if the merge changed today's record.
    pub fn seed_day(&mut self, day: DayStats) {
        if !self.day_seeded && day.date == self.today.date {
            self.day_seeded = true;
            let before = self.today.clone();
            merge_day(&mut self.today, day);
            self.seed_changed |= self.today != before;
        }
    }

    fn practicing(&self) -> bool {
        self.pending
            .as_ref()
            .is_some_and(|pending| pending.kind == Kind::Practice)
    }

    fn working(&self) -> bool {
        matches!(
            self.phase,
            Phase::Work | Phase::Warning | Phase::Grace | Phase::Ready
        )
    }

    fn visible_pending(&self) -> bool {
        matches!(self.phase, Phase::Warning | Phase::Grace | Phase::Ready)
    }

    fn long_kind(&self) -> Kind {
        if self.extended_slot && self.settings.extend_alternate {
            Kind::Extended
        } else {
            Kind::Long
        }
    }

    fn remaining(&self, kind: Kind) -> u32 {
        let left = if is_long(kind) {
            self.settings
                .long_interval_sec
                .saturating_sub(self.long_work)
        } else {
            self.settings
                .micro_interval_sec
                .saturating_sub(self.micro_work)
        };
        self.pending
            .as_ref()
            .filter(|pending| pending.kind == kind || (is_long(kind) && is_long(pending.kind)))
            .map_or(left, |pending| {
                if pending.scheduled {
                    left.max(pending.snooze_left)
                } else {
                    pending.snooze_left
                }
            })
    }

    fn duration(settings: &Settings, kind: Kind, exercise: Option<&str>) -> u32 {
        match kind {
            Kind::Micro => settings.micro_duration_sec,
            Kind::Long => settings.long_duration_sec,
            Kind::Extended => 900,
            Kind::Practice => 10,
            Kind::Exercise => exercise.and_then(exercises::duration).unwrap_or(0),
        }
    }

    fn allocate(&mut self, kind: Kind, scheduled: bool, exercise: Option<String>) {
        self.next_id += 1;
        self.pending = Some(Opportunity {
            id: format!("b{}", self.next_id),
            kind,
            scheduled,
            mode: self.settings.mode,
            duration: Self::duration(&self.settings, kind, exercise.as_deref()),
            exercise,
            snoozes: 0,
            snooze_left: 0,
            manual_start_only: false,
        });
    }

    fn current(&self) -> Option<BreakInfo> {
        let pending = self.pending.as_ref()?;
        if !self.visible_pending() && self.phase != Phase::Break {
            return None;
        }
        let elapsed = self.rest.as_ref().map_or(0, |rest| rest.elapsed_sec);
        let embedded = self
            .rest
            .as_ref()
            .filter(|rest| rest.blink_start_ms.is_some());
        let exercise = if embedded.is_some() {
            Some("blink")
        } else {
            pending.exercise.as_deref()
        };
        let (step_index, cycle, instruction, detail) = exercises::guidance(
            pending.kind,
            exercise,
            embedded.map_or(elapsed, |rest| rest.blink_elapsed_sec),
            &self.settings,
        );
        let warning_left_sec = if self.phase != Phase::Warning {
            0
        } else if pending.kind == Kind::Practice {
            5_u32.saturating_sub(seconds(
                self.last.mono_ms.saturating_sub(self.practice_started),
            ))
        } else {
            self.remaining(pending.kind)
                .max(self.warning_hold)
                .saturating_sub(self.idle_buffer.len() as u32)
        };
        let special = matches!(pending.kind, Kind::Practice | Kind::Exercise);
        let can_snooze = !special
            && match pending.mode {
                Mode::Gentle => true,
                Mode::Balanced => pending.snoozes < 2,
                Mode::Strict => false,
            };
        Some(BreakInfo {
            id: pending.id.clone(),
            kind: pending.kind,
            mode: pending.mode,
            duration_sec: pending.duration,
            remaining_sec: pending.duration.saturating_sub(elapsed).max(
                embedded.map_or(0, |rest| {
                    exercises::BLINK_DURATION.saturating_sub(rest.blink_elapsed_sec)
                }),
            ),
            warning_left_sec,
            snoozes: pending.snoozes,
            can_snooze,
            can_skip: special || pending.mode != Mode::Strict,
            scheduled: pending.scheduled,
            exercise_id: exercise.map(str::to_owned),
            step_index,
            cycle,
            instruction,
            detail,
        })
    }

    fn show_toast(&self, effects: &mut Vec<Effect>) {
        if let Some(info) = self.current() {
            effects.push(Effect::ShowToast(info));
        }
    }

    fn start_rest(&mut self, now: Now, effects: &mut Vec<Effect>) {
        if !self.practicing() {
            self.commit_idle_buffer();
        }
        let pending = self.pending.as_ref().expect("rest requires an opportunity");
        let allow_blink = is_long(pending.kind) && self.blink_enabled();
        self.phase = Phase::Break;
        self.warning_hold = 0;
        self.grace_left = 0;
        self.rest = Some(Rest {
            start_ms: now.mono_ms,
            observable: self.detection.idle_sec.is_some(),
            quiet: true,
            allow_blink,
            blink_start_ms: None,
            elapsed_sec: 0,
            blink_elapsed_sec: 0,
        });
        self.record_blink_offer(now);
        effects.push(Effect::HideToast);
        effects.push(Effect::ShowOverlay(
            self.current().expect("active rest is visible"),
        ));
        if self.settings.sound {
            effects.push(Effect::Chime);
        }
    }

    fn tick_practice(&mut self, now: Now, effects: &mut Vec<Effect>) {
        if self.phase == Phase::Break {
            self.tick_rest(now, None, effects);
        } else if now.mono_ms.saturating_sub(self.practice_started) >= 5000 {
            self.start_rest(now, effects);
        } else {
            self.show_toast(effects);
        }
    }

    fn tick_rest(&mut self, now: Now, idle: Option<u32>, effects: &mut Vec<Effect>) {
        let duration = self
            .pending
            .as_ref()
            .expect("rest requires an opportunity")
            .duration;
        let rest = self.rest.as_mut().expect("rest has elapsed state");
        rest.elapsed_sec = seconds(now.mono_ms.saturating_sub(rest.start_ms));
        let measured = rest.elapsed_sec.min(duration);
        rest.observable &= idle.is_some();
        rest.quiet &= idle.is_some_and(|value| value >= measured);
        if let Some(start) = rest.blink_start_ms {
            rest.blink_elapsed_sec = seconds(now.mono_ms.saturating_sub(start));
            if rest.blink_elapsed_sec >= exercises::BLINK_DURATION {
                self.record_exercise("blink");
                self.rest
                    .as_mut()
                    .expect("rest still active")
                    .blink_start_ms = None;
            }
        }
        if self
            .rest
            .as_ref()
            .is_some_and(|rest| rest.elapsed_sec >= RUN_RESET_SEC)
            && !self.practicing()
        {
            self.current_run = 0;
        }
        // A set accepted within the start slack can finish just past the nominal rest end.
        let blink_running = self
            .rest
            .as_ref()
            .is_some_and(|rest| rest.blink_start_ms.is_some());
        if measured == duration && !blink_running {
            self.finish(Outcome::Completed, now, effects);
        } else {
            self.record_blink_offer(now);
        }
    }

    fn blink_enabled(&self) -> bool {
        self.settings
            .enabled_exercises
            .iter()
            .any(|id| id == "blink")
    }

    fn record_blink_offer(&mut self, now: Now) {
        if self.can_embed_blink(now) {
            self.today.blink_offered = true;
        }
    }

    fn can_embed_blink(&self, now: Now) -> bool {
        let Some((rest, pending)) = self.rest.as_ref().zip(self.pending.as_ref()) else {
            return false;
        };
        let elapsed = seconds(now.mono_ms.saturating_sub(rest.start_ms));
        let remaining = pending.duration.saturating_sub(elapsed);
        rest.allow_blink
            && rest.blink_start_ms.is_none()
            && self.today.blink_sets < 3
            && remaining > 0
            && remaining + BLINK_START_SLACK_SEC >= exercises::BLINK_DURATION
    }

    fn exercise_available(&self, id: &str, now: Now) -> bool {
        match self.phase {
            Phase::Break => id == "blink" && self.can_embed_blink(now),
            Phase::Work => {
                self.pending.is_none()
                    && exercises::duration(id).is_some()
                    && self
                        .settings
                        .enabled_exercises
                        .iter()
                        .any(|enabled| enabled == id)
                    && (id != "blink" || self.today.blink_sets < 3)
            }
            _ => false,
        }
    }

    fn record_exercise(&mut self, id: &str) {
        let count = self.today.exercise_counts.entry(id.into()).or_default();
        *count = count.saturating_add(1);
        if id == "blink" {
            self.today.blink_sets = self.today.blink_sets.saturating_add(1);
        }
    }

    fn finish(&mut self, outcome: Outcome, now: Now, effects: &mut Vec<Effect>) {
        let pending = self
            .pending
            .take()
            .expect("resolution requires an opportunity");
        let rest = self.rest.take();
        let quiet = rest.as_ref().is_some_and(|rest| rest.quiet);
        let observable = rest.as_ref().is_some_and(|rest| rest.observable);
        self.end_effects(pending.id, outcome, rest.is_some(), effects);
        self.phase = if self.settings.onboarded {
            Phase::Work
        } else {
            Phase::Setup
        };
        self.work_since = now.mono_ms;
        if pending.kind == Kind::Practice {
            self.pending = self.practice_pending.take();
            self.idle_baseline = self.detection.idle_sec;
            return;
        }
        self.idle_baseline = self.detection.idle_sec;
        if rest.as_ref().is_some_and(|rest| {
            now.mono_ms.saturating_sub(rest.start_ms) >= u64::from(RUN_RESET_SEC) * 1000
        }) {
            self.current_run = 0;
        }
        if pending.kind == Kind::Exercise {
            if outcome == Outcome::Completed {
                if pending.duration >= self.settings.micro_duration_sec {
                    self.micro_work = 0;
                }
                if let Some(id) = pending.exercise {
                    self.record_exercise(&id);
                }
            }
            return;
        }
        if pending.scheduled {
            self.record_resolution(pending.kind, outcome, observable, quiet);
        } else if outcome == Outcome::Completed {
            self.reset_timers(pending.kind);
        }
    }

    fn snooze(&mut self, now: Now, effects: &mut Vec<Effect>) {
        self.commit_idle_buffer();
        let pending = self
            .pending
            .as_mut()
            .expect("snooze requires an opportunity");
        pending.snoozes = pending.snoozes.saturating_add(1);
        pending.snooze_left = SNOOZE_SEC;
        let id = pending.id.clone();
        self.today.snoozes = self.today.snoozes.saturating_add(1);
        let was_rest = self.rest.take().is_some();
        self.phase = Phase::Work;
        self.work_since = now.mono_ms;
        self.warning_hold = 0;
        self.grace_left = 0;
        self.idle_baseline = self.detection.idle_sec;
        self.end_effects(id, Outcome::Snoozed, was_rest, effects);
    }

    fn end_effects(&self, id: String, outcome: Outcome, was_rest: bool, effects: &mut Vec<Effect>) {
        effects.push(Effect::BreakEnded(BreakEnd { id, outcome }));
        if was_rest && self.settings.sound {
            effects.push(Effect::Chime);
        }
    }

    fn interrupt(&mut self, now: Now, effects: &mut Vec<Effect>) {
        if self.phase == Phase::Away {
            self.discard_partial_extended();
        }
        if self.practicing()
            || self
                .pending
                .as_ref()
                .is_some_and(|pending| pending.kind == Kind::Exercise)
        {
            self.finish(Outcome::Cancelled, now, effects);
        } else if let Some(pending) = &self.pending {
            if self.rest.take().is_some() {
                self.end_effects(pending.id.clone(), Outcome::Interrupted, true, effects);
            } else if self.visible_pending() {
                effects.push(Effect::HideToast);
            }
            if !pending.scheduled {
                self.pending = None;
            }
        }
        self.warning_hold = 0;
        self.grace_left = 0;
    }

    fn protection_at(&mut self, now: Now) -> Option<Protection> {
        let midnight = |date: NaiveDate| date.and_hms_opt(0, 0, 0);
        let manual = match self.manual {
            Some(ManualPause::Timed(deadline)) if now.mono_ms < deadline => Some(Protection {
                reason: Reason::Timed,
                until: now
                    .local
                    .checked_add_signed(Duration::milliseconds((deadline - now.mono_ms) as i64)),
            }),
            Some(ManualPause::Tomorrow(date)) if now.local.date() < date => Some(Protection {
                reason: Reason::Tomorrow,
                until: midnight(date),
            }),
            Some(ManualPause::Meeting) => Some(Protection {
                reason: Reason::Meeting,
                until: None,
            }),
            _ => {
                self.manual = None;
                None
            }
        };
        manual.or_else(|| {
            if let Some(until) = plan_until(now.local, &self.settings.plans) {
                return Some(Protection {
                    reason: Reason::Plan,
                    until,
                });
            }
            [
                (
                    self.settings.pause_fullscreen,
                    self.detection.fullscreen,
                    Reason::Fullscreen,
                ),
                (
                    self.settings.pause_mic,
                    self.detection.microphone,
                    Reason::Microphone,
                ),
                (
                    self.settings.pause_camera,
                    self.detection.camera,
                    Reason::Camera,
                ),
            ]
            .into_iter()
            .find_map(|(enabled, active, reason)| {
                (enabled && active == Some(true)).then_some(Protection {
                    reason,
                    until: None,
                })
            })
        })
    }

    fn refresh_protection(&mut self, now: Now, effects: &mut Vec<Effect>) -> bool {
        self.protection = self.protection_at(now);
        if self.protection.is_some() {
            if self.phase != Phase::Paused {
                self.interrupt(now, effects);
                self.phase = if self.settings.onboarded {
                    Phase::Paused
                } else {
                    Phase::Setup
                };
                self.idle_buffer.clear();
                self.work_ms = 0;
                self.away_ms = 0;
            }
            self.idle_baseline = self.detection.idle_sec;
            true
        } else {
            if self.phase == Phase::Paused {
                self.settle(now, 30);
            }
            false
        }
    }

    fn settle(&mut self, now: Now, seconds: u32) {
        self.phase = Phase::Settling;
        self.settle_left = seconds;
        self.settle_until = now.mono_ms.saturating_add(u64::from(seconds) * 1000);
        self.work_ms = 0;
    }

    fn refresh_idle_baseline(&mut self, idle: Option<u32>) {
        match (self.idle_baseline, idle) {
            (Some(baseline), Some(idle)) if idle >= baseline => {}
            _ => self.idle_baseline = None,
        }
    }

    fn effective_idle(&self) -> u32 {
        if !self.settings.credit_idle {
            return 0;
        }
        self.detection
            .idle_sec
            .unwrap_or(0)
            .saturating_sub(self.idle_baseline.unwrap_or(0))
    }

    fn enter_away(&mut self, effects: &mut Vec<Effect>) {
        if self.phase != Phase::Away {
            if self.visible_pending() {
                effects.push(Effect::HideToast);
            }
            self.phase = Phase::Away;
            self.away_credited = [false; 2];
            self.away_ms = 0;
        }
        self.idle_buffer.clear();
        self.work_ms = 0;
    }

    fn credit_away(&mut self, span_ms: u64, effects: &mut Vec<Effect>) {
        self.away_ms = self.away_ms.max(span_ms);
        let elapsed = seconds(self.away_ms);
        if elapsed >= RUN_RESET_SEC {
            self.current_run = 0;
        }
        let qualifies_long = elapsed >= self.settings.long_duration_sec;
        let qualifies_micro = elapsed >= self.settings.micro_duration_sec;
        if qualifies_long && !self.away_credited[1] {
            self.reset_timers(Kind::Long);
            self.away_credited = [true, true];
        } else if qualifies_micro && !self.away_credited[0] {
            self.reset_timers(Kind::Micro);
            self.away_credited[0] = true;
        }
        let covered = self.pending.as_ref().is_some_and(|pending| {
            if is_long(pending.kind) {
                elapsed >= pending.duration
            } else {
                qualifies_micro
            }
        });
        if covered {
            let pending = self.pending.take().expect("covered opportunity exists");
            if pending.scheduled {
                self.record_resolution(pending.kind, Outcome::Natural, true, true);
            } else {
                self.reset_timers(pending.kind);
            }
            self.end_effects(pending.id, Outcome::Natural, false, effects);
        }
    }

    fn discard_partial_extended(&mut self) {
        // A regular-length rest resets cadence. Keep an Extended opportunity during that
        // same away spell in case it reaches 900 seconds, then discard it on return.
        if self.away_credited[1]
            && self
                .pending
                .as_ref()
                .is_some_and(|pending| pending.kind == Kind::Extended)
        {
            self.pending = None;
        }
    }

    fn reset_timers(&mut self, kind: Kind) {
        self.micro_work = 0;
        if is_long(kind) {
            self.long_work = 0;
        }
    }

    fn record_resolution(&mut self, kind: Kind, outcome: Outcome, observable: bool, quiet: bool) {
        let done = matches!(outcome, Outcome::Completed | Outcome::Natural);
        if is_long(kind) {
            self.today.long_due = self.today.long_due.saturating_add(1);
            self.today.long_done = self.today.long_done.saturating_add(u32::from(done));
            self.extended_slot = !self.extended_slot;
        } else {
            self.today.micro_due = self.today.micro_due.saturating_add(1);
            self.today.micro_done = self.today.micro_done.saturating_add(u32::from(done));
        }
        self.today.natural = self
            .today
            .natural
            .saturating_add(u32::from(outcome == Outcome::Natural));
        self.today.skipped = self
            .today
            .skipped
            .saturating_add(u32::from(outcome == Outcome::Skipped));
        if observable || !done {
            self.today.quality_due = self.today.quality_due.saturating_add(1);
            self.today.quiet_done = self
                .today
                .quiet_done
                .saturating_add(u32::from(done && quiet));
        }
        self.reset_timers(kind);
    }

    fn tick_activity(&mut self, now: Now, previous: Now, effects: &mut Vec<Effect>) {
        let idle = self.effective_idle();
        if idle >= self.settings.micro_duration_sec {
            self.enter_away(effects);
            self.credit_away(u64::from(idle) * 1000, effects);
            return;
        }
        if self.phase == Phase::Away {
            self.discard_partial_extended();
            self.settle(now, 2);
            self.idle_baseline = self.detection.idle_sec;
            return;
        }
        if self.phase == Phase::Settling {
            self.settle_left = ceil_seconds(self.settle_until.saturating_sub(now.mono_ms));
            if self.settle_left == 0 {
                self.phase = Phase::Work;
                self.work_since = now.mono_ms;
                self.consider_warning(true, effects);
            }
            return;
        }
        let elapsed = now
            .mono_ms
            .saturating_sub(previous.mono_ms.max(self.work_since));
        self.work_ms += elapsed;
        let whole = self.work_ms / 1000;
        self.work_ms %= 1000;
        let fraction_ms = self.work_ms;
        let timestamps = (0..whole).rev().filter_map(|offset| {
            now.local.checked_sub_signed(Duration::milliseconds(
                (offset * 1000 + fraction_ms + 1) as i64,
            ))
        });
        if idle > 0 {
            self.idle_buffer.extend(timestamps);
            // A new input may arrive between samples without ever producing a zero.
            let committed = self.idle_buffer.len().saturating_sub(idle as usize);
            let earlier: Vec<_> = self.idle_buffer.drain(..committed).collect();
            for time in earlier {
                self.count_second(time);
            }
        } else {
            self.commit_idle_buffer();
            for time in timestamps {
                self.count_second(time);
            }
        }
        if self.replace_micro_if_long_due(effects) {
            return;
        }
        match self.phase {
            Phase::Work => self.consider_warning(false, effects),
            Phase::Warning => {
                let pending = self
                    .pending
                    .as_ref()
                    .expect("warning requires an opportunity");
                let left = self
                    .remaining(pending.kind)
                    .max(self.warning_hold)
                    .saturating_sub(self.idle_buffer.len() as u32);
                if left == 0 {
                    match self.detection.idle_sec {
                        _ if self.settings.grace_sec == 0 => self.start_rest(now, effects),
                        Some(quiet) if quiet >= QUIET_SEC => self.start_rest(now, effects),
                        None => self.ready(effects),
                        Some(_) => {
                            self.phase = Phase::Grace;
                            self.grace_left = self.settings.grace_sec;
                            self.show_toast(effects);
                        }
                    }
                } else {
                    self.show_toast(effects);
                }
            }
            Phase::Grace => match self.detection.idle_sec {
                Some(quiet) if quiet >= QUIET_SEC => self.start_rest(now, effects),
                None => self.ready(effects),
                Some(_) => {
                    self.grace_left = self.grace_left.saturating_sub(whole as u32);
                    if self.grace_left == 0 {
                        self.ready(effects);
                    }
                }
            },
            Phase::Ready
                if self
                    .detection
                    .idle_sec
                    .is_some_and(|quiet| quiet >= QUIET_SEC)
                    && self
                        .pending
                        .as_ref()
                        .is_some_and(|pending| !pending.manual_start_only) =>
            {
                self.phase = Phase::Warning;
                self.warning_hold = self.settings.warning_sec + self.idle_buffer.len() as u32;
                self.show_toast(effects);
            }
            _ => {}
        }
        self.maybe_notify(now, effects);
    }

    fn ready(&mut self, effects: &mut Vec<Effect>) {
        self.phase = Phase::Ready;
        self.show_toast(effects);
    }

    fn replace_micro_if_long_due(&mut self, effects: &mut Vec<Effect>) -> bool {
        if self.long_work < self.settings.long_interval_sec
            || !self
                .pending
                .as_ref()
                .is_some_and(|pending| pending.kind == Kind::Micro)
        {
            return false;
        }
        let pending = self.pending.take().expect("micro opportunity exists");
        if self.visible_pending() {
            self.end_effects(pending.id, Outcome::Cancelled, false, effects);
        }
        self.allocate(self.long_kind(), true, None);
        self.phase = Phase::Warning;
        self.warning_hold = self.settings.warning_sec + self.idle_buffer.len() as u32;
        self.show_toast(effects);
        true
    }

    fn consider_warning(&mut self, fresh: bool, effects: &mut Vec<Effect>) {
        if self.replace_micro_if_long_due(effects) {
            return;
        }
        let kind = if let Some(pending) = &self.pending {
            pending.kind
        } else if self.remaining(self.long_kind()) <= self.remaining(Kind::Micro) {
            self.long_kind()
        } else {
            Kind::Micro
        };
        if self.remaining(kind) <= self.settings.warning_sec {
            if self.pending.is_none() {
                self.allocate(kind, true, None);
            }
            if self
                .pending
                .as_ref()
                .is_some_and(|pending| pending.manual_start_only)
            {
                self.ready(effects);
                return;
            }
            self.phase = Phase::Warning;
            self.warning_hold = if fresh {
                self.settings.warning_sec + self.idle_buffer.len() as u32
            } else {
                0
            };
            self.show_toast(effects);
        } else if self
            .pending
            .as_ref()
            .is_some_and(|pending| pending.snoozes == 0)
        {
            self.pending = None;
        }
    }

    fn commit_idle_buffer(&mut self) {
        for time in std::mem::take(&mut self.idle_buffer) {
            self.count_second(time);
        }
    }

    fn count_second(&mut self, local: NaiveDateTime) {
        self.micro_work = self.micro_work.saturating_add(1);
        self.long_work = self.long_work.saturating_add(1);
        self.current_run = self.current_run.saturating_add(1);
        self.warning_hold = self.warning_hold.saturating_sub(1);
        if let Some(pending) = &mut self.pending {
            pending.snooze_left = pending.snooze_left.saturating_sub(1);
        }
        let day = if local.date() == self.date {
            &mut self.today
        } else if let Some((_, day)) = self
            .closing
            .as_mut()
            .filter(|(date, _)| *date == local.date())
        {
            day
        } else {
            return;
        };
        day.active_sec = day.active_sec.saturating_add(1);
        day.longest_sec = day.longest_sec.max(self.current_run);
        if let Some(bedtime) = self.settings.bedtime.as_deref().and_then(parse_time) {
            day.bedtime_enabled = true;
            let before_bed = (bedtime - local.time())
                .num_milliseconds()
                .rem_euclid(86_400_000);
            if (1..=3_600_000).contains(&before_bed) {
                day.late_sec = day.late_sec.saturating_add(1);
                day.late_observed = true;
            }
        }
    }

    fn rollover(&mut self, now: Now, effects: &mut Vec<Effect>) {
        if now.local.date() == self.date {
            return;
        }
        self.close_day(effects);
        let date = now.local.date();
        let cached = self
            .closed_days
            .iter()
            .position(|(closed, _)| *closed == date)
            .and_then(|index| self.closed_days.remove(index));
        self.day_seeded = cached.is_some();
        let day = cached.map_or_else(
            || new_day(&date.to_string(), &self.settings),
            |(_, day)| day,
        );
        // Publish the new date immediately. Finalize the old stats once a
        // provisional idle spell confirms whether those seconds were work.
        self.closing = Some((self.date, std::mem::replace(&mut self.today, day)));
        self.date = date;
        self.notices = 0;
    }

    fn close_day(&mut self, effects: &mut Vec<Effect>) {
        if let Some((date, mut day)) = self.closing.take() {
            // Save closed-day late eligibility so standalone score_day agrees with insights.
            day.late_observed |= day.bedtime_enabled && day.active_sec > 0;
            self.closed_days.push_front((date, day.clone()));
            self.closed_days.truncate(CLOSED_DAY_LIMIT);
            effects.insert(0, Effect::DayRolled(day));
        }
    }

    fn maybe_notify(&mut self, now: Now, effects: &mut Vec<Effect>) {
        if !self.working()
            || self
                .last_notice
                .is_some_and(|last| now.mono_ms.saturating_sub(last) < 600_000)
        {
            return;
        }
        let bedtime = self
            .settings
            .bedtime
            .as_deref()
            .and_then(parse_time)
            .filter(|_| self.settings.wind_down)
            .and_then(|bedtime| {
                let date = if now.local.time() < bedtime {
                    self.date
                } else {
                    self.date.succ_opt()?
                };
                Some(date.and_time(bedtime))
            });
        let before_bed = bedtime.map(|bedtime| (bedtime - now.local).num_seconds());
        if let Some(bedtime) = bedtime.filter(|bedtime| {
            before_bed.is_some_and(|seconds| (1..=7200).contains(&seconds))
                && self.wind_down_notices.map(|(occurrence, _)| occurrence) != Some(*bedtime)
        }) {
            self.wind_down_notices = Some((bedtime, 0));
        }
        let candidates = [
            (
                self.today.active_sec >= 50_400,
                "Fourteen active hours",
                "Please stop when you can.",
            ),
            (
                self.today.active_sec >= 43_200 && self.today.active_sec < 50_400,
                "Twelve active hours",
                "Consider reducing your remaining screen work.",
            ),
            (
                self.today.active_sec >= 36_000 && self.today.active_sec < 43_200,
                "Ten active hours",
                "Consider finishing your screen work soon.",
            ),
            (
                self.current_run >= 7_200,
                "Two hours of close work",
                "Take a longer walk when you can.",
            ),
            (
                self.current_run >= 3_600 && self.current_run < 7_200,
                "One hour of close work",
                "Take a five-minute rest when you can.",
            ),
            (
                before_bed.is_some_and(|seconds| (1..=3600).contains(&seconds)),
                "One hour until bedtime",
                "Ready for a screen-free hour?",
            ),
            (
                before_bed.is_some_and(|seconds| (3601..=7200).contains(&seconds)),
                "Two hours until bedtime",
                "Wrap up demanding work.",
            ),
            (
                self.settings
                    .exam_due
                    .as_deref()
                    .and_then(parse_date)
                    .is_some_and(|due| due <= self.date),
                "Eye exam reminder",
                "Your eye exam reminder is due.",
            ),
        ];
        for (index, (due, title, body)) in candidates.into_iter().enumerate() {
            if !due {
                continue;
            }
            let flag = 1 << index;
            let notices = if matches!(index, 5 | 6) {
                &mut self
                    .wind_down_notices
                    .as_mut()
                    .expect("wind-down occurrence is due")
                    .1
            } else {
                &mut self.notices
            };
            if *notices & flag == 0 {
                *notices |= flag;
                self.last_notice = Some(now.mono_ms);
                effects.push(Effect::Notify {
                    title: title.into(),
                    body: body.into(),
                });
                break;
            }
        }
    }
}

fn seconds(ms: u64) -> u32 {
    u32::try_from(ms / 1000).unwrap_or(u32::MAX)
}

fn ceil_seconds(ms: u64) -> u32 {
    seconds(ms.saturating_add(999))
}

fn is_long(kind: Kind) -> bool {
    matches!(kind, Kind::Long | Kind::Extended)
}

fn plan_until(local: NaiveDateTime, plans: &[DndPlan]) -> Option<Option<NaiveDateTime>> {
    let plans: Vec<_> = plans
        .iter()
        .filter(|plan| plan.enabled)
        .filter_map(|plan| {
            Some((
                &plan.weekdays,
                parse_time(&plan.start)?,
                parse_time(&plan.end)?,
            ))
        })
        .collect();
    let today = local.date();
    let time = local.time();
    let weekday = today.weekday().number_from_monday() as u8;
    let yesterday = (weekday + 5) % 7 + 1;
    let mut until = plans
        .iter()
        .filter_map(|(days, start, end)| {
            if days.contains(&weekday) && time >= *start {
                if end < start {
                    return Some(today.succ_opt()?.and_time(*end));
                }
                if time < *end {
                    return Some(today.and_time(*end));
                }
            }
            if end < start && time < *end && days.contains(&yesterday) {
                return Some(today.and_time(*end));
            }
            None
        })
        .max()?;

    // Extend the end across adjacent or overlapping plans. A full weekly
    // cycle without a gap has no end.
    for offset in 0..=7 {
        let day = today.checked_add_signed(Duration::days(offset))?;
        let started = day.weekday().number_from_monday() as u8;
        let mut ranges: Vec<_> = plans
            .iter()
            .filter(|(days, start, end)| days.contains(&started) && start != end)
            .filter_map(|(_, start, end)| {
                let last = if start > end { day.succ_opt()? } else { day };
                Some((day.and_time(*start), last.and_time(*end)))
            })
            .collect();
        ranges.sort_unstable();
        for (start, end) in ranges {
            if start > until {
                return Some(Some(until));
            }
            until = until.max(end);
        }
        if until.date() == day && until.time().num_seconds_from_midnight() > 0 {
            return Some(Some(until));
        }
    }
    Some(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{defaults, shorter_rests};

    struct Clock {
        now: Now,
        sample: Detection,
        engine: Scheduler,
    }

    impl Clock {
        fn with(settings: Settings, local: &str) -> Self {
            let now = Now {
                mono_ms: 0,
                local: NaiveDateTime::parse_from_str(local, "%Y-%m-%d %H:%M:%S").unwrap(),
            };
            let day = new_day(&now.local.date().to_string(), &settings);
            Self {
                now,
                sample: Detection {
                    idle_sec: Some(0),
                    ..Detection::default()
                },
                engine: Scheduler::new(settings, day, now),
            }
        }

        fn advance(&mut self, seconds: u64) -> Vec<Effect> {
            self.now.mono_ms += seconds * 1000;
            self.now.local += Duration::seconds(seconds as i64);
            self.engine.tick(self.now, &self.sample)
        }

        fn run(&mut self, seconds: usize) -> Vec<Effect> {
            (0..seconds).flat_map(|_| self.advance(1)).collect()
        }

        fn phase(&self) -> Phase {
            self.engine.state().phase
        }
        fn current(&self) -> BreakInfo {
            self.engine.state().current.unwrap()
        }

        fn call(&mut self, cmd: Command) -> Result<Vec<Effect>, String> {
            self.engine.command(self.now, cmd)
        }

        fn action(&mut self, action: Action) -> Result<Vec<Effect>, String> {
            self.call(Command::BreakAction {
                id: self.current().id,
                action,
            })
        }
    }

    fn settings() -> Settings {
        let mut s = defaults(Profile::Prevent, "2026-12-23");
        s.onboarded = true;
        s
    }

    fn clock() -> Clock {
        Clock::with(settings(), "2026-12-23 09:00:00")
    }

    #[test]
    fn timed_pause_serializes_local_wall_time() {
        let mut c = clock();
        c.call(Command::Pause(Pause::Minutes30)).unwrap();
        assert_eq!(
            c.engine.state().pause_until.as_deref(),
            Some("2026-12-23T09:30:00")
        );
    }

    #[test]
    fn regular_away_rest_resets_extended_timer_without_resolving_slot() {
        for pending in [false, true] {
            let mut c = clock();
            c.engine.extended_slot = true;
            c.engine.long_work = 3500;
            if pending {
                c.engine.allocate(Kind::Extended, true, None);
            }
            c.sample.idle_sec = Some(840);
            c.advance(1);
            assert_eq!(c.engine.state().long_in_sec, 3600);
            assert_eq!(c.engine.state().micro_in_sec, 1200);
            assert_eq!(c.engine.long_kind(), Kind::Extended);
            assert_eq!(
                (c.engine.today().long_due, c.engine.today().long_done),
                (0, 0)
            );

            if pending {
                c.sample.idle_sec = Some(900);
                c.advance(1);
                assert_eq!(
                    (c.engine.today().long_due, c.engine.today().long_done),
                    (1, 1)
                );
                assert_eq!(c.engine.long_kind(), Kind::Long);

                c.engine.extended_slot = true;
                c.engine.allocate(Kind::Extended, true, None);
                c.engine.phase = Phase::Work;
                c.sample.idle_sec = Some(840);
                c.advance(1);
                c.sample.idle_sec = Some(0);
                c.run(3);
                assert!(c.engine.pending.is_none());
                assert_eq!(c.engine.today().long_due, 1);
                assert_eq!(c.engine.long_kind(), Kind::Extended);
            }
        }
    }

    #[test]
    fn sleep_resets_run_and_cadence_without_resolving_due_breaks() {
        for protected in [true, false] {
            let mut c = clock();
            c.run(1190);
            if protected {
                c.call(Command::Pause(Pause::Meeting)).unwrap();
                c.advance(299);
                assert_eq!(c.engine.state().current_run_sec, 1190);
            }
            c.advance(300);
            let state = c.engine.state();
            assert_eq!(state.current_run_sec, 0);
            assert_eq!((state.micro_in_sec, state.long_in_sec), (1200, 3600));
            assert!(c.engine.pending.is_none());
            assert_eq!(
                (c.engine.today().micro_due, c.engine.today().micro_done),
                (0, 0)
            );
        }
    }

    #[test]
    fn interrupted_manual_break_is_discarded() {
        let mut c = clock();
        c.call(Command::StartBreak(Kind::Micro)).unwrap();
        let id = c.current().id;
        let effects = c.call(Command::Pause(Pause::Meeting)).unwrap();
        assert!(effects.contains(&Effect::BreakEnded(BreakEnd {
            id,
            outcome: Outcome::Interrupted,
        })));
        c.call(Command::Resume).unwrap();
        c.run(30);
        assert_eq!(c.phase(), Phase::Work);
        assert!(c.engine.pending.is_none());
        assert_eq!(c.engine.today().micro_due, 0);
    }

    #[test]
    fn manual_long_replaces_pending_micro_in_all_startable_phases() {
        for phase in [Phase::Warning, Phase::Grace, Phase::Ready, Phase::Work] {
            for long_due in [false, true] {
                let mut c = clock();
                c.engine.allocate(Kind::Micro, true, None);
                c.engine.phase = phase;
                if phase == Phase::Work {
                    c.engine.pending.as_mut().unwrap().snooze_left = SNOOZE_SEC;
                }
                if long_due {
                    c.engine.long_work = c.engine.settings().long_interval_sec;
                }
                let old_id = c.engine.pending.as_ref().unwrap().id.clone();
                c.call(Command::StartBreak(Kind::Long)).unwrap();
                assert_eq!(c.phase(), Phase::Break);
                assert_eq!(c.current().kind, Kind::Long);
                assert_ne!(c.current().id, old_id);
                assert_eq!(c.current().scheduled, long_due);
                assert_eq!(c.engine.today().micro_due, 0);
            }
        }
    }

    #[test]
    fn date_revisit_restores_closed_stats_and_merges_a_disk_seed_once() {
        let mut c = Clock::with(settings(), "2026-12-23 23:59:58");
        c.run(3);
        let mut persisted = new_day("2026-12-24", c.engine.settings());
        persisted.active_sec = 500;
        persisted.longest_sec = 40;
        persisted.micro_due = 12;
        persisted.micro_done = 10;
        persisted.outdoor_min = Some(45);
        persisted.light = Some([true; 3]);
        persisted.blink_offered = true;
        persisted.symptom_dismissed = true;
        persisted.exercise_counts.insert("gaze".into(), 2);
        c.engine.record_exercise("gaze");
        c.engine.today.outdoor_min = Some(0);
        c.engine.seed_day(persisted.clone());
        c.engine.seed_day(persisted.clone());
        assert_eq!(c.engine.today().active_sec, 501);
        assert_eq!(c.engine.today().longest_sec, 40);
        assert_eq!(c.engine.today().outdoor_min, Some(0));
        assert_eq!(c.engine.today().light, Some([true; 3]));
        assert!(c.engine.today().blink_offered && c.engine.today().symptom_dismissed);
        assert_eq!(c.engine.today().exercise_counts["gaze"], 3);

        c.sample.idle_sec = Some(1);
        assert!(c.advance(1).contains(&Effect::StatsChanged));
        c.sample.idle_sec = Some(0);
        c.now.local -= Duration::days(1);
        c.advance(1);
        assert_eq!(c.engine.today().date, "2026-12-23");
        assert_eq!(c.engine.today().active_sec, 3);
        c.now.local += Duration::days(1);
        c.advance(1);
        c.engine.seed_day(persisted);
        assert_eq!(c.engine.today().date, "2026-12-24");
        assert_eq!(
            (c.engine.today().micro_due, c.engine.today().micro_done),
            (12, 10)
        );
        assert_eq!(c.engine.today().active_sec, 503);
    }

    #[test]
    fn strict_mode_allows_stopping_special_sessions() {
        let mut s = settings();
        s.mode = Mode::Strict;
        let mut c = Clock::with(s, "2026-12-23 09:00:00");
        for cmd in [
            Command::StartBreak(Kind::Practice),
            Command::StartExercise("gaze".into()),
        ] {
            c.call(cmd).unwrap();
            if c.phase() == Phase::Warning {
                assert!(c.current().can_skip);
                c.run(5);
            }
            assert!(c.current().can_skip);
            assert!(!c.current().can_snooze);
            c.action(Action::Skip).unwrap();
        }
        assert_eq!(c.engine.today().skipped, 0);
    }

    #[test]
    fn short_sleep_counts_time_already_spent_resting() {
        let mut c = clock();
        c.run(1190);
        c.action(Action::Start).unwrap();
        c.run(14);
        c.advance(6);
        assert_eq!(c.phase(), Phase::Away);
        assert_eq!(c.engine.state().micro_in_sec, 1200);
        assert_eq!(
            (c.engine.today().micro_done, c.engine.today().natural),
            (1, 1)
        );
    }

    #[test]
    fn short_long_rest_blink_offer_accepts_two_whole_seconds_of_slack() {
        let mut s = settings();
        shorter_rests(&mut s);
        let mut c = Clock::with(s, "2026-12-23 09:00:00");
        c.call(Command::StartBreak(Kind::Long)).unwrap();
        assert!(c.engine.today().blink_offered);
        c.run(2);
        c.now.mono_ms += 500;
        c.call(Command::StartExercise("blink".into())).unwrap();
        c.run(120);
        assert_eq!(c.engine.today().blink_sets, 1);
        assert_eq!(c.phase(), Phase::Work);
    }

    #[test]
    fn wind_down_notices_follow_the_bedtime_across_midnight() {
        let mut s = settings();
        s.bedtime = Some("00:30".into());
        let mut c = Clock::with(s, "2026-12-23 23:25:00");
        let mut effects = c.run(2702);
        c.call(Command::Pause(Pause::Meeting)).unwrap();
        c.advance(83_698);
        c.call(Command::Resume).unwrap();
        effects.extend(c.run(2702));
        for title in ["One hour until bedtime", "Two hours until bedtime"] {
            assert_eq!(
                effects.iter().filter(|effect| matches!(effect, Effect::Notify { title: actual, .. } if actual == title)).count(),
                2,
                "{title}"
            );
        }
    }

    #[test]
    fn settings_update_reconfigures_a_break_while_paused() {
        let mut c = clock();
        c.run(1190);
        let id = c.current().id;
        c.call(Command::Pause(Pause::Meeting)).unwrap();
        let mut s = settings();
        s.mode = Mode::Strict;
        s.micro_duration_sec = 30;
        c.engine.update_settings(c.now, s);
        c.call(Command::Resume).unwrap();
        c.run(30);
        assert_eq!(c.current().id, id);
        assert_eq!(c.current().mode, Mode::Strict);
        assert_eq!(c.current().duration_sec, 30);
        assert!(!c.current().can_skip && !c.current().can_snooze);
    }

    #[test]
    fn presentation_failure_retries_breaks_and_cancels_special_sessions() {
        let mut c = clock();
        for scheduled in [false, true] {
            if scheduled {
                c.run(1190);
            }
            c.call(Command::StartBreak(Kind::Micro)).unwrap();
            let id = c.current().id;
            assert!(c.engine.presentation_failed(c.now, "stale").is_empty());
            assert_eq!(c.phase(), Phase::Break);
            let effects = c.engine.presentation_failed(c.now, &id);
            assert_eq!(c.phase(), Phase::Ready);
            assert_eq!(effects, [Effect::ShowToast(c.current())]);
            assert_eq!(c.current().id, id);
            assert_eq!(c.current().scheduled, scheduled);
            assert!(c.engine.presentation_failed(c.now, &id).is_empty());
            assert_eq!(
                (c.engine.today().micro_due, c.engine.today().skipped),
                (0, 0)
            );
            c.sample.idle_sec = Some(2);
            c.run(3);
            assert_eq!(c.phase(), Phase::Ready);
            c.sample.idle_sec = Some(0);
            c.action(Action::Start).unwrap();
            assert_eq!(c.current().remaining_sec, 20);
            c.run(20);
        }
        for cmd in [
            Command::StartExercise("gaze".into()),
            Command::StartBreak(Kind::Practice),
        ] {
            let stats = c.engine.today().clone();
            c.call(cmd).unwrap();
            if c.phase() == Phase::Warning {
                c.run(5);
            }
            let id = c.current().id;
            let effects = c.engine.presentation_failed(c.now, &id);
            assert!(effects.contains(&Effect::BreakEnded(BreakEnd {
                id,
                outcome: Outcome::Cancelled,
            })));
            assert_eq!(c.phase(), Phase::Work);
            assert_eq!(c.engine.today(), &stats);
        }
    }

    #[test]
    fn warning_at_1190_and_due_at_1200() {
        let mut c = clock();
        c.run(1189);
        assert_eq!(c.phase(), Phase::Work);
        assert!(c
            .advance(1)
            .iter()
            .any(|effect| matches!(effect, Effect::ShowToast(_))));
        assert_eq!(c.current().warning_left_sec, 10);
        c.run(9);
        assert_eq!(c.current().warning_left_sec, 1);
        c.advance(1);
        assert_eq!(c.phase(), Phase::Grace);
        assert_eq!(c.engine.state().grace_left_sec, 60);
        assert_eq!(c.engine.today().micro_due, 0);
    }

    #[test]
    fn quiet_for_two_seconds_starts_overlaid_break() {
        let mut c = clock();
        c.run(1200);
        c.sample.idle_sec = Some(1);
        c.advance(1);
        assert_eq!(c.phase(), Phase::Grace);
        c.sample.idle_sec = Some(2);
        let effects = c.advance(1);
        assert!(effects
            .iter()
            .any(|effect| matches!(effect, Effect::ShowOverlay(_))));
        assert_eq!(c.current().remaining_sec, 20);
    }

    #[test]
    fn grace_cap_then_ready_renews_full_warning() {
        let mut c = clock();
        c.run(1259);
        assert_eq!(c.engine.state().grace_left_sec, 1);
        c.advance(1);
        assert_eq!(c.phase(), Phase::Ready);
        let id = c.current().id;
        c.sample.idle_sec = Some(2);
        c.advance(1);
        assert_eq!(c.phase(), Phase::Warning);
        assert_eq!(c.current().id, id);
        assert_eq!(c.current().warning_left_sec, 10);
    }

    #[test]
    fn unknown_idle_waits_for_explicit_start_unless_grace_is_disabled() {
        for grace in [0, 60] {
            let mut s = settings();
            s.grace_sec = grace;
            let mut c = Clock::with(s, "2026-12-23 09:00:00");
            c.sample.idle_sec = None;
            c.run(1200);
            assert_eq!(c.engine.today().active_sec, 1200);
            if grace > 0 {
                assert_eq!(c.phase(), Phase::Ready);
                c.action(Action::Start).unwrap();
            }
            assert_eq!(c.phase(), Phase::Break);
            c.run(20);
            assert_eq!(
                (c.engine.today().micro_done, c.engine.today().quality_due),
                (1, 0)
            );
        }
    }

    #[test]
    fn idle_nineteen_buffers_then_twenty_credits_once() {
        let mut c = clock();
        c.run(1190);
        c.sample.idle_sec = Some(19);
        c.advance(1);
        assert_eq!(c.engine.today().active_sec, 1190);
        assert_eq!(c.engine.today().natural, 0);
        c.sample.idle_sec = Some(20);
        c.advance(1);
        assert_eq!(c.phase(), Phase::Away);
        assert_eq!(
            (
                c.engine.today().micro_due,
                c.engine.today().micro_done,
                c.engine.today().natural
            ),
            (1, 1, 1)
        );
        c.advance(1);
        assert_eq!(
            (c.engine.today().quality_due, c.engine.today().quiet_done),
            (1, 1)
        );
    }

    #[test]
    fn short_idle_is_committed_on_input_return() {
        let mut c = clock();
        for idle in 1..=19 {
            c.sample.idle_sec = Some(idle);
            c.advance(1);
        }
        assert_eq!(c.engine.today().active_sec, 0);
        assert_eq!(c.engine.state().micro_in_sec, 1181);
        c.sample.idle_sec = Some(0);
        c.advance(1);
        assert_eq!(c.engine.today().active_sec, 20);
    }

    #[test]
    fn repeated_one_second_samples_commit_prior_work() {
        let mut c = clock();
        c.sample.idle_sec = Some(1);
        c.run(100);
        assert_eq!(c.engine.today().active_sec, 99);
        assert_eq!(c.engine.state().micro_in_sec, 1100);
    }

    #[test]
    fn frozen_away_resets_long_and_run_only_at_three_hundred() {
        let mut c = clock();
        c.run(100);
        c.sample.idle_sec = Some(299);
        c.advance(1);
        assert_eq!(
            (
                c.engine.state().long_in_sec,
                c.engine.state().current_run_sec
            ),
            (3500, 100)
        );
        c.sample.idle_sec = Some(300);
        c.advance(1);
        assert_eq!(
            (
                c.engine.state().long_in_sec,
                c.engine.state().current_run_sec
            ),
            (3600, 0)
        );
        assert_eq!(c.engine.today().natural, 0);
        c.sample.idle_sec = Some(0);
        c.advance(1);
        assert_eq!(c.engine.state().settle_sec, 2);
        c.run(2);
        assert_eq!(c.phase(), Phase::Work);
    }

    #[test]
    fn idle_credit_off_never_infers_rest() {
        let mut s = settings();
        s.credit_idle = false;
        let mut c = Clock::with(s, "2026-12-23 09:00:00");
        c.sample.idle_sec = Some(900);
        c.run(30);
        assert_eq!((c.phase(), c.engine.today().active_sec), (Phase::Work, 30));
    }

    #[test]
    fn long_wins_tie_and_every_second_slot_is_extended() {
        let mut c = clock();
        for expected in [Kind::Long, Kind::Extended, Kind::Long] {
            for _ in 0..2 {
                c.run(1200);
                assert_eq!(c.current().kind, Kind::Micro);
                c.action(Action::Skip).unwrap();
            }
            c.run(1190);
            assert_eq!(c.current().kind, expected);
            assert_eq!(
                c.current().duration_sec,
                if expected == Kind::Extended { 900 } else { 300 }
            );
            c.action(Action::Skip).unwrap();
            assert_eq!(
                (c.engine.state().micro_in_sec, c.engine.state().long_in_sec),
                (1200, 3600)
            );
        }
    }

    #[test]
    fn long_supersedes_overdue_micro_without_skip_or_due() {
        let mut c = clock();
        c.run(3600);
        assert_eq!(c.current().kind, Kind::Long);
        assert_eq!(c.current().warning_left_sec, 10);
        assert_eq!(
            (c.engine.today().micro_due, c.engine.today().skipped),
            (0, 0)
        );
    }

    #[test]
    fn snoozed_micro_is_superseded_by_maturing_long() {
        let mut c = clock();
        c.run(3580);
        let id = c.current().id;
        c.action(Action::Snooze).unwrap();
        c.run(20);
        assert_eq!(c.current().kind, Kind::Long);
        assert_ne!(c.current().id, id);
        assert_eq!(c.engine.today().snoozes, 1);
    }

    #[test]
    fn balanced_snooze_retains_id_and_eligible_postponement() {
        let mut c = clock();
        c.run(1190);
        let id = c.current().id;
        for snoozes in 1..=2 {
            c.action(Action::Snooze).unwrap();
            c.run(109);
            assert_eq!(c.phase(), Phase::Work);
            c.advance(1);
            assert_eq!(c.current().snoozes, snoozes);
            assert_eq!(c.current().id, id);
            assert_eq!(c.current().warning_left_sec, 10);
        }
        assert!(!c.current().can_snooze);
        assert_eq!(c.action(Action::Snooze), Err("Action unavailable".into()));
        assert_eq!(c.engine.today().micro_due, 0);
    }

    #[test]
    fn gentle_allows_multiple_snoozes() {
        let mut s = settings();
        s.mode = Mode::Gentle;
        let mut c = Clock::with(s, "2026-12-23 09:00:00");
        c.run(1190);
        for _ in 0..4 {
            c.action(Action::Snooze).unwrap();
            c.run(110);
        }
        assert!(c.current().can_snooze);
        assert_eq!(c.engine.today().snoozes, 4);
    }

    #[test]
    fn strict_rejects_snooze_and_skip_but_accepts_emergency() {
        let mut s = settings();
        s.mode = Mode::Strict;
        let mut c = Clock::with(s, "2026-12-23 09:00:00");
        c.run(1190);
        c.action(Action::Start).unwrap();
        assert_eq!(c.action(Action::Snooze), Err("Action unavailable".into()));
        assert_eq!(c.action(Action::Skip), Err("Action unavailable".into()));
        c.action(Action::Emergency).unwrap();
        assert_eq!(
            (c.engine.today().skipped, c.engine.today().quality_due),
            (1, 1)
        );
    }

    #[test]
    fn stale_id_does_not_mutate_current_break() {
        let mut c = clock();
        c.run(1190);
        let old = c.current().id;
        c.action(Action::Skip).unwrap();
        c.run(1190);
        let new = c.current().id;
        assert_ne!(old, new);
        assert_eq!(
            c.call(Command::BreakAction {
                id: old,
                action: Action::Start
            }),
            Err("Break changed".into())
        );
        assert_eq!(c.current().id, new);
    }

    #[test]
    fn manual_pause_resumes_into_settling_and_fresh_warning() {
        let mut c = clock();
        c.run(1195);
        let id = c.current().id;
        c.call(Command::Pause(Pause::Meeting)).unwrap();
        c.run(40);
        assert_eq!(c.engine.state().pause_reason, Some(Reason::Meeting));
        assert_eq!(c.engine.today().active_sec, 1195);
        c.call(Command::Resume).unwrap();
        assert_eq!(c.engine.state().settle_sec, 30);
        c.run(30);
        assert_eq!(c.current().id, id);
        assert_eq!(c.current().warning_left_sec, 10);
    }

    #[test]
    fn protection_priority_and_resume_do_not_override_automatic_pause() {
        let mut c = clock();
        c.sample.fullscreen = Some(true);
        c.sample.microphone = Some(true);
        c.sample.camera = Some(true);
        c.advance(1);
        assert_eq!(c.engine.state().pause_reason, Some(Reason::Fullscreen));
        c.call(Command::Pause(Pause::Meeting)).unwrap();
        assert_eq!(c.engine.state().pause_reason, Some(Reason::Meeting));
        c.call(Command::Resume).unwrap();
        assert_eq!(c.engine.state().pause_reason, Some(Reason::Fullscreen));
        c.sample.fullscreen = None;
        c.advance(1);
        assert_eq!(c.engine.state().pause_reason, Some(Reason::Microphone));
        c.sample.microphone = Some(false);
        c.advance(1);
        assert_eq!(c.engine.state().pause_reason, Some(Reason::Camera));
    }

    #[test]
    fn overnight_sunday_plan_combines_with_adjacent_monday_plan() {
        let mut s = settings();
        for (weekday, start, end) in [(7, "23:00", "00:30"), (1, "00:30", "01:00")] {
            s.plans.push(DndPlan {
                id: weekday.to_string(),
                name: "Quiet".into(),
                weekdays: vec![weekday],
                start: start.into(),
                end: end.into(),
                enabled: true,
            });
        }
        let mut c = Clock::with(s, "2026-12-27 23:59:59");
        c.sample.fullscreen = Some(true);
        c.advance(1);
        assert_eq!(c.engine.state().pause_reason, Some(Reason::Plan));
        assert_eq!(
            c.engine.state().pause_until.as_deref(),
            Some("2026-12-28T01:00:00")
        );
        c.now.local += Duration::minutes(60);
        c.advance(1);
        assert_eq!(c.engine.state().pause_reason, Some(Reason::Fullscreen));
    }

    #[test]
    fn timed_pause_uses_monotonic_even_on_wall_clock_change() {
        let mut c = clock();
        c.call(Command::Pause(Pause::Minutes30)).unwrap();
        c.now.local += Duration::hours(5);
        c.advance(1);
        assert_eq!(c.phase(), Phase::Paused);
        c.now.mono_ms += 1_798_000;
        c.advance(1);
        assert_eq!(c.phase(), Phase::Settling);
        assert_eq!(c.engine.state().settle_sec, 30);
    }

    #[test]
    fn tomorrow_pause_clears_on_next_local_date_without_idle_credit() {
        let mut c = Clock::with(settings(), "2026-12-23 23:59:58");
        c.call(Command::Pause(Pause::Tomorrow)).unwrap();
        c.sample.idle_sec = Some(299);
        c.advance(1);
        assert_eq!(c.engine.state().pause_reason, Some(Reason::Tomorrow));
        c.sample.idle_sec = Some(300);
        c.advance(1);
        assert_eq!(c.phase(), Phase::Settling);
        assert_eq!(c.engine.today().natural, 0);
        assert_eq!(c.engine.state().settle_sec, 30);
    }

    #[test]
    fn plans_are_reevaluated_when_local_hour_repeats() {
        let mut s = settings();
        s.plans.push(DndPlan {
            id: "repeat".into(),
            name: "Quiet".into(),
            weekdays: vec![7],
            start: "01:15".into(),
            end: "01:45".into(),
            enabled: true,
        });
        let mut c = Clock::with(s, "2026-11-01 01:44:58");
        c.advance(1);
        assert_eq!(c.phase(), Phase::Paused);
        c.advance(1);
        assert_eq!(c.phase(), Phase::Settling);
        c.now.local -= Duration::minutes(20);
        c.advance(1);
        assert_eq!(c.phase(), Phase::Paused);
        assert_eq!(c.engine.state().pause_reason, Some(Reason::Plan));
    }

    #[test]
    fn midnight_split_preserves_cadence_and_resolves_on_new_date() {
        let mut c = Clock::with(settings(), "2026-12-23 23:40:00");
        c.run(1199);
        let effects = c.advance(1);
        let old = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::DayRolled(day) => Some(day),
                _ => None,
            })
            .unwrap();
        assert_eq!(old.active_sec, 1200);
        assert_eq!(c.engine.today().date, "2026-12-24");
        assert_eq!(c.engine.today().active_sec, 0);
        assert_eq!(c.engine.state().current_run_sec, 1200);
        c.action(Action::Skip).unwrap();
        assert_eq!(c.engine.today().micro_due, 1);
    }

    #[test]
    fn sleep_gap_measures_away_without_fabricated_work() {
        let mut c = clock();
        c.run(15);
        c.advance(600);
        assert_eq!(c.phase(), Phase::Away);
        assert_eq!(c.engine.today().active_sec, 15);
        assert_eq!(
            (
                c.engine.state().current_run_sec,
                c.engine.state().long_in_sec
            ),
            (0, 3600)
        );
        c.advance(1);
        assert_eq!(c.phase(), Phase::Settling);
    }

    #[test]
    fn setup_practice_is_isolated_and_has_contract_timings() {
        let mut s = settings();
        s.onboarded = false;
        let mut c = Clock::with(s, "2026-12-23 09:00:00");
        c.run(1200);
        assert_eq!(c.phase(), Phase::Setup);
        assert_eq!(
            c.call(Command::StartBreak(Kind::Micro)),
            Err("Action unavailable".into())
        );
        c.call(Command::StartBreak(Kind::Practice)).unwrap();
        assert_eq!(
            (c.current().warning_left_sec, c.current().duration_sec),
            (5, 10)
        );
        c.sample.idle_sec = Some(999);
        c.run(5);
        assert_eq!(c.phase(), Phase::Break);
        c.run(10);
        assert_eq!(c.phase(), Phase::Setup);
        assert_eq!(
            c.engine.today(),
            &new_day("2026-12-23", c.engine.settings())
        );
        c.engine.update_settings(c.now, settings());
        assert_eq!(c.phase(), Phase::Work);
    }

    #[test]
    fn work_practice_preserves_snoozed_opportunity() {
        let mut c = clock();
        c.run(1190);
        let id = c.current().id;
        c.action(Action::Snooze).unwrap();
        let before = c.engine.today().clone();
        c.call(Command::StartBreak(Kind::Practice)).unwrap();
        c.run(15);
        assert_eq!(c.engine.today(), &before);
        assert_eq!(c.engine.state().micro_in_sec, 120);
        c.run(110);
        assert_eq!((c.current().id, c.current().snoozes), (id, 1));
    }

    #[test]
    fn protection_interrupts_overlay_and_resumes_same_opportunity() {
        let mut c = clock();
        c.run(1200);
        c.action(Action::Start).unwrap();
        let id = c.current().id;
        c.run(10);
        c.sample.microphone = Some(true);
        let effects = c.advance(1);
        assert!(effects.contains(&Effect::BreakEnded(BreakEnd {
            id: id.clone(),
            outcome: Outcome::Interrupted
        })));
        assert_eq!(c.engine.today().micro_due, 0);
        c.sample.microphone = Some(false);
        c.advance(1);
        c.run(30);
        assert_eq!(c.current().id, id);
        c.action(Action::Start).unwrap();
        assert_eq!(c.current().remaining_sec, 20);
    }

    #[test]
    fn blink_embedding_counts_once_and_returns_to_long_card() {
        let mut c = clock();
        c.call(Command::StartBreak(Kind::Long)).unwrap();
        assert!(c.engine.today().blink_offered);
        let id = c.current().id;
        c.call(Command::StartExercise("blink".into())).unwrap();
        assert_eq!(c.current().cycle, 1);
        assert!(c.call(Command::StartExercise("blink".into())).is_err());
        c.run(119);
        assert_eq!(c.current().cycle, 15);
        c.advance(1);
        assert_eq!(c.current().id, id);
        assert_eq!(c.current().exercise_id, None);
        assert_eq!(c.engine.today().blink_sets, 1);
        c.run(180);
        assert_eq!(c.engine.today().exercise_counts["blink"], 1);
        assert_eq!(c.engine.today().long_due, 0);
    }

    #[test]
    fn blink_offer_checks_remaining_duration_and_day_cap() {
        let mut s = settings();
        shorter_rests(&mut s);
        let mut c = Clock::with(s, "2026-12-23 09:00:00");
        c.call(Command::StartBreak(Kind::Long)).unwrap();
        c.run(3);
        assert!(c.call(Command::StartExercise("blink".into())).is_err());
        c.run(117);
        c.engine.today.blink_sets = 3;
        assert!(c.call(Command::StartExercise("blink".into())).is_err());
    }

    #[test]
    fn completion_measures_quality_and_chimes_only_at_boundaries() {
        let mut s = settings();
        s.sound = true;
        let mut c = Clock::with(s, "2026-12-23 09:00:00");
        c.run(1190);
        let start = c.action(Action::Start).unwrap();
        assert_eq!(
            start
                .iter()
                .filter(|effect| **effect == Effect::Chime)
                .count(),
            1
        );
        let mut chimes = 0;
        for idle in 1..=20 {
            c.sample.idle_sec = Some(idle);
            chimes += c
                .advance(1)
                .iter()
                .filter(|effect| **effect == Effect::Chime)
                .count();
        }
        assert_eq!(chimes, 1);
        assert_eq!(
            (
                c.engine.today().micro_done,
                c.engine.today().quality_due,
                c.engine.today().quiet_done
            ),
            (1, 1, 1)
        );
    }

    #[test]
    fn settings_edits_preserve_active_progress_and_pin_break_duration() {
        let mut c = clock();
        c.run(1000);
        let mut s = settings();
        s.micro_interval_sec = 900;
        c.engine.update_settings(c.now, s.clone());
        assert_eq!(c.current().warning_left_sec, 10);
        c.action(Action::Start).unwrap();
        s.micro_duration_sec = 30;
        s.mode = Mode::Strict;
        c.engine.update_settings(c.now, s);
        assert_eq!(
            (c.current().duration_sec, c.current().mode),
            (20, Mode::Balanced)
        );
    }

    #[test]
    fn late_seconds_follow_civil_hour_across_midnight() {
        let mut s = settings();
        s.bedtime = Some("00:30".into());
        s.wind_down = false;
        let mut c = Clock::with(s, "2026-12-23 23:59:58");
        let effects = c.run(4);
        assert!(effects
            .iter()
            .any(|effect| matches!(effect, Effect::DayRolled(day) if day.late_sec == 2)));
        assert_eq!(c.engine.today().late_sec, 2);
    }

    #[test]
    fn short_idle_across_midnight_splits_when_input_returns() {
        let mut c = Clock::with(settings(), "2026-12-23 23:59:58");
        c.sample.idle_sec = Some(1);
        c.advance(1);
        c.sample.idle_sec = Some(2);
        c.advance(1);
        assert_eq!(c.engine.today().date, "2026-12-24");
        c.sample.idle_sec = Some(0);
        let effects = c.advance(1);
        assert!(effects
            .iter()
            .any(|effect| matches!(effect, Effect::DayRolled(day) if day.active_sec == 2)));
        assert_eq!(c.engine.today().active_sec, 1);
    }

    #[test]
    fn notices_obey_cooldown_and_daily_thresholds() {
        let mut c = clock();
        c.engine.today.active_sec = 36_000;
        let ten = c.advance(1);
        assert!(ten.iter().any(
            |effect| matches!(effect, Effect::Notify { title, .. } if title == "Ten active hours")
        ));
        c.engine.today.active_sec = 43_200;
        assert!(!c
            .run(599)
            .iter()
            .any(|effect| matches!(effect, Effect::Notify { .. })));
        assert!(c.advance(1).iter().any(|effect| matches!(effect, Effect::Notify { title, .. } if title == "Twelve active hours")));
        assert!(!c
            .run(600)
            .iter()
            .any(|effect| matches!(effect, Effect::Notify { .. })));
    }

    #[test]
    fn check_in_validates_before_applying_and_reports_changes() {
        let mut c = clock();
        let invalid = CheckIn {
            outdoor_min: Some(10),
            symptoms: Some(Symptoms {
                blur: 11,
                dryness: 0,
                ache: 0,
                headache: 0,
            }),
            ..CheckIn::default()
        };
        assert!(c.engine.check_in(&invalid).is_err());
        assert_eq!(c.engine.today().outdoor_min, None);
        let check = CheckIn {
            outdoor_min: Some(0),
            ..CheckIn::default()
        };
        assert_eq!(c.engine.check_in(&check), Ok(vec![Effect::StatsChanged]));
        assert_eq!(c.engine.check_in(&check), Ok(Vec::new()));
    }
}
