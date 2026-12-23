//! The one engine thread (CONTRACT rule 10). It owns the `Scheduler`; everything else talks to it through
//! `Request`s. It never waits on the main thread: all window / tray work is queued with `run_on_main_thread`.
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use crossbeam_channel::{bounded, Receiver, RecvTimeoutError, Sender};
use farsight_core::scheduler::{Command, Effect, Now, Scheduler};
use farsight_core::{
    config, exercises, score, stats, Action, BreakInfo, CheckIn, DayStats, DayView, Detection,
    Exercise, Insights, Phase, Section, Settings, Snapshot, TickPayload,
};
use tauri::{AppHandle, Emitter};
use tauri_plugin_autostart::ManagerExt;

use crate::{tray, windows};

const COMMAND_TIMEOUT: Duration = Duration::from_secs(2);
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(5);
const TICK: Duration = Duration::from_secs(1);
const PROBE_EVERY: Duration = Duration::from_secs(5);
const SAVE_DEBOUNCE: Duration = Duration::from_secs(5);
const SAVE_CHECKPOINT: Duration = Duration::from_secs(60);
const INSIGHTS_THROTTLE: Duration = Duration::from_secs(5);
const PRESENTATION_FAILED: &str =
    "Couldn't show the break screen — start it from the tray when ready.";

/// Answer channel of a request. It carries a deadline so that a command already reported to its
/// caller as failed is never executed later.
pub struct Reply<T> {
    tx: Sender<T>,
    deadline: Instant,
    /// Set by whoever gets there first: the engine (about to execute) or the caller (gave up).
    taken: Arc<AtomicBool>,
}

impl<T> Reply<T> {
    /// Call before a mutation. `false`: the request expired and must be dropped without executing.
    fn claim(&self) -> bool {
        Instant::now() < self.deadline && !self.taken.swap(true, Ordering::SeqCst)
    }

    fn send(&self, value: T) {
        let _ = self.tx.send(value); // the caller may be gone
    }
}

fn unavailable() -> String {
    "Action unavailable".into()
}

fn could_not_save() -> String {
    "Could not save changes".into()
}

pub enum Request {
    Snapshot(Reply<Snapshot>),
    Insights(Reply<Insights>),
    Command(Command, Reply<Result<TickPayload, String>>),
    /// Fire-and-forget command (tray menu); errors are only logged.
    TrayCommand(Command),
    SaveSettings(Box<Settings>, Reply<Result<Settings, String>>),
    CheckIn(CheckIn, Reply<Result<Insights, String>>),
    /// Show the main window on a section; Emergency first exits any running break.
    OpenMain(Section, Option<Reply<()>>),
    /// The OS asked to close an overlay: skip when the mode allows it, else ignore.
    OverlayClosed,
    /// The user closed the toast with its "×".
    ToastDismissed,
    /// Whether any overlay of break `id` could actually be shown (sent by the main thread).
    PresentationResult {
        id: String,
        ok: bool,
    },
    /// Persist today's stats and any finished day still waiting to be written.
    Flush(Reply<Result<(), String>>),
    /// Quit path: flush, then stop accepting changes.
    Shutdown(Reply<Result<(), String>>),
}

/// Managed state: the only way into the engine.
#[derive(Clone)]
pub struct Engine {
    tx: Sender<Request>,
}

impl Engine {
    pub fn send(&self, request: Request) {
        if self.tx.send(request).is_err() {
            eprintln!("farsight: engine thread is not running");
        }
    }

    /// Send a request and wait at most 2 s for its answer. Blocks the calling thread.
    pub fn call<T>(&self, make: impl FnOnce(Reply<T>) -> Request) -> Result<T, String> {
        self.call_within(COMMAND_TIMEOUT, make)
    }

    /// Flush everything and make the engine refuse further changes. Blocks the calling thread.
    pub fn shutdown(&self) -> Result<(), String> {
        self.call_within(SHUTDOWN_TIMEOUT, Request::Shutdown)?
    }

    fn call_within<T>(
        &self,
        timeout: Duration,
        make: impl FnOnce(Reply<T>) -> Request,
    ) -> Result<T, String> {
        let (tx, answer) = bounded(1);
        let deadline = Instant::now() + timeout;
        let taken = Arc::new(AtomicBool::new(false));
        self.send(make(Reply {
            tx,
            deadline,
            taken: taken.clone(),
        }));
        match answer.recv_deadline(deadline) {
            Ok(value) => Ok(value),
            // Too late to cancel: the engine is executing it, so report what really happens.
            Err(RecvTimeoutError::Timeout) if taken.swap(true, Ordering::SeqCst) => {
                answer.recv().map_err(|_| unavailable())
            }
            Err(_) => Err(unavailable()),
        }
    }
}

/// Start the engine thread. `tray_ok` is set by the shell once a tray icon exists.
pub fn spawn(
    app: AppHandle,
    dir: PathBuf,
    settings: Settings,
    tray_ok: Arc<AtomicBool>,
) -> std::io::Result<Engine> {
    let (tx, rx) = crossbeam_channel::unbounded();
    let results = tx.clone();
    std::thread::Builder::new()
        .name("farsight-engine".into())
        .spawn(move || Core::new(app, dir, settings, tray_ok, results).run(rx))?;
    Ok(Engine { tx })
}

/// Monotonic clock from an `Instant` baseline. On Linux and macOS `Instant` stops during suspend, so the
/// extra wall-clock time is added back; the scheduler then sees the > 5 s gap it treats as Away.
struct Clock {
    base: Instant,
    last: (Instant, SystemTime),
    slept: Duration,
}

impl Clock {
    fn new() -> Self {
        let now = Instant::now();
        Clock {
            base: now,
            last: (now, SystemTime::now()),
            slept: Duration::ZERO,
        }
    }

    fn now(&mut self) -> Now {
        let (mono, wall) = (Instant::now(), SystemTime::now());
        let mono_delta = mono.duration_since(self.last.0);
        let wall_delta = wall.duration_since(self.last.1).unwrap_or_default();
        let gap = wall_delta.saturating_sub(mono_delta);
        if gap > Duration::from_secs(5) {
            self.slept += gap;
        }
        self.last = (mono, wall);
        Now {
            mono_ms: (mono.duration_since(self.base) + self.slept).as_millis() as u64,
            local: chrono::Local::now().naive_local(),
        }
    }
}

struct Core {
    app: AppHandle,
    dir: PathBuf,
    scheduler: Scheduler,
    clock: Clock,
    source: Box<dyn farsight_activity::ActivitySource>,
    probed: Detection,
    last_probe: Option<Instant>,
    tray_ok: Arc<AtomicBool>,
    exercises: Vec<Exercise>,
    history: Vec<DayStats>,
    /// Date of the scheduler's current day, to notice date changes.
    date: String,
    /// Finished days that could not be written yet, by date.
    unsaved: BTreeMap<String, DayStats>,
    /// Lets the main thread report presentation results back.
    tx: Sender<Request>,
    /// Set by `Shutdown`: no more ticks or changes.
    stopping: bool,
    seq: u64,
    dirty: bool,
    last_save: Instant,
    insights_pending: bool,
    last_insights: Option<Instant>,
    /// (id, phase, snoozes) the toast was last shown for.
    toast_key: Option<(String, Phase, u32)>,
    /// (id, snoozes) the user dismissed.
    toast_dismissed: Option<(String, u32)>,
    /// Break id whose overlay was shown (and announced with `break-start`).
    presented: Option<String>,
    /// Break id whose presentation failure was already handled.
    failed: Option<String>,
}

impl Core {
    fn new(
        app: AppHandle,
        dir: PathBuf,
        settings: Settings,
        tray_ok: Arc<AtomicBool>,
        tx: Sender<Request>,
    ) -> Self {
        let mut clock = Clock::new();
        let now = clock.now();
        let date = now.local.date().format("%Y-%m-%d").to_string();
        let today =
            stats::load_day(&dir, &date).unwrap_or_else(|| stats::new_day(&date, &settings));
        stats::prune(&dir, &date);
        let history = stats::load_history(&dir);
        Core {
            scheduler: Scheduler::new(settings, today, now),
            source: farsight_activity::platform_source(),
            exercises: exercises::catalog(),
            app,
            dir,
            clock,
            probed: Detection::default(),
            last_probe: None,
            tray_ok,
            history,
            date,
            unsaved: BTreeMap::new(),
            tx,
            stopping: false,
            seq: 0,
            dirty: false,
            last_save: Instant::now(),
            insights_pending: false,
            last_insights: None,
            toast_key: None,
            toast_dismissed: None,
            presented: None,
            failed: None,
        }
    }

    fn run(mut self, rx: Receiver<Request>) {
        let mut next_tick = Instant::now();
        loop {
            match rx.recv_timeout(next_tick.saturating_duration_since(Instant::now())) {
                Ok(request) => self.handle(request),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            let now = Instant::now();
            if now >= next_tick {
                next_tick += TICK;
                // After a stall or sleep do not replay the missed ticks.
                if next_tick <= now {
                    next_tick = now + TICK;
                }
                self.tick();
            }
        }
    }

    fn tick(&mut self) {
        if self.stopping {
            return;
        }
        let probe_due = self.last_probe.map_or(true, |t| t.elapsed() >= PROBE_EVERY);
        if probe_due {
            self.probed = self.source.probe();
            self.last_probe = Some(Instant::now());
        }
        let mut sample = self.probed.clone();
        sample.idle_sec = self.source.idle_sec();
        sample.tray = self.tray_ok.load(Ordering::Relaxed);

        let now = self.clock.now();
        let effects = self.scheduler.tick(now, &sample);
        if debug_enabled() {
            let st = self.scheduler.state();
            eprintln!(
                "farsight[debug] phase={:?} idle={:?} fs={:?} mic={:?} cam={:?} micro_in={} long_in={}",
                st.phase, sample.idle_sec, sample.fullscreen, sample.microphone, sample.camera, st.micro_in_sec, st.long_in_sec
            );
        }
        self.apply(effects);
        // Re-sync overlays while resting so plugged / unplugged monitors are covered.
        if probe_due {
            let state = self.scheduler.state();
            if let (Phase::Break, Some(info)) = (state.phase, state.current) {
                self.show_overlays(&info);
            }
        }
        self.publish();
        self.persist();
        self.emit_insights(false);
    }

    fn handle(&mut self, request: Request) {
        match request {
            Request::Snapshot(reply) => {
                let snapshot = self.snapshot();
                reply.send(snapshot);
            }
            Request::Insights(reply) => {
                let insights = self.insights();
                reply.send(insights);
            }
            Request::Command(command, reply) => {
                if reply.claim() {
                    let result = self.command(command);
                    reply.send(result);
                }
            }
            Request::TrayCommand(command) => {
                if let Err(e) = self.command(command) {
                    eprintln!("farsight: tray command: {e}");
                }
            }
            Request::SaveSettings(settings, reply) => {
                if reply.claim() {
                    let result = self.save_settings(*settings);
                    reply.send(result);
                }
            }
            Request::CheckIn(check, reply) => {
                if reply.claim() {
                    let result = self.check_in(&check);
                    reply.send(result);
                }
            }
            Request::OpenMain(section, reply) => {
                if reply.as_ref().is_some_and(|reply| !reply.claim()) {
                    return;
                }
                if section == Section::Emergency {
                    self.exit_break();
                }
                self.on_main(move |app| windows::open_main(app, section));
                if let Some(reply) = reply {
                    reply.send(());
                }
            }
            Request::OverlayClosed => {
                let state = self.scheduler.state();
                if let (Phase::Break, Some(info)) = (state.phase, state.current) {
                    if info.can_skip {
                        let command = Command::BreakAction {
                            id: info.id,
                            action: Action::Skip,
                        };
                        if let Err(e) = self.command(command) {
                            eprintln!("farsight: overlay close: {e}");
                        }
                    }
                }
            }
            Request::ToastDismissed => {
                if let Some(info) = self.scheduler.state().current {
                    self.toast_dismissed = Some((info.id, info.snoozes));
                }
            }
            Request::PresentationResult { id, ok } => self.presentation_result(id, ok),
            Request::Flush(reply) => {
                let result = self.save_all();
                reply.send(result);
            }
            Request::Shutdown(reply) => {
                self.stopping = true;
                let result = self.save_all();
                reply.send(result);
            }
        }
    }

    fn ensure_running(&self) -> Result<(), String> {
        if self.stopping {
            Err(unavailable())
        } else {
            Ok(())
        }
    }

    fn command(&mut self, command: Command) -> Result<TickPayload, String> {
        self.ensure_running()?;
        let now = self.clock.now();
        let effects = self.scheduler.command(now, command)?;
        self.apply(effects);
        let payload = self.publish();
        self.persist();
        self.emit_insights(false);
        Ok(payload)
    }

    fn save_settings(&mut self, mut settings: Settings) -> Result<Settings, String> {
        self.ensure_running()?;
        config::validate(&settings)?;
        self.write_settings(&settings)?;
        // Same serialized step as the save, so the OS and the file cannot get out of order.
        let autostart = self.apply_autostart(settings.autostart);
        if let Err(actual) = autostart {
            settings.autostart = actual;
            if let Err(e) = self.write_settings(&settings) {
                eprintln!("farsight: reverting autostart: {e}");
            }
        }
        let now = self.clock.now();
        let effects = self.scheduler.update_settings(now, settings);
        let saved = self.scheduler.settings().clone();
        self.emit("settings-changed", saved.clone());
        self.apply(effects);
        self.publish();
        self.persist();
        self.insights_pending = true;
        self.emit_insights(true);
        if autostart.is_err() {
            return Err("Could not change start at login".into());
        }
        Ok(saved)
    }

    fn write_settings(&self, settings: &Settings) -> Result<(), String> {
        config::save(&self.dir, settings).map_err(|e| {
            eprintln!("farsight: saving settings: {e}");
            could_not_save()
        })
    }

    /// Make the OS login item match `wanted`. On failure returns the state the OS is actually in.
    fn apply_autostart(&self, wanted: bool) -> Result<(), bool> {
        let manager = self.app.autolaunch();
        let result = if wanted {
            manager.enable()
        } else {
            manager
                .is_enabled()
                .and_then(|on| if on { manager.disable() } else { Ok(()) })
        };
        result.map_err(|e| {
            eprintln!("farsight: autostart: {e}");
            manager
                .is_enabled()
                .unwrap_or(self.scheduler.settings().autostart)
        })
    }

    fn check_in(&mut self, check: &CheckIn) -> Result<Insights, String> {
        self.ensure_running()?;
        // Try the patch on a throwaway scheduler, so a failed save leaves the live record untouched.
        let now = self.clock.now();
        let mut draft = Scheduler::new(
            self.scheduler.settings().clone(),
            self.scheduler.today().clone(),
            now,
        );
        draft.check_in(check)?;
        if let Err(e) = stats::save_day(&self.dir, draft.today()) {
            eprintln!("farsight: saving check-in: {e}");
            return Err(could_not_save());
        }
        let effects = self.scheduler.check_in(check)?;
        self.apply(effects);
        self.publish();
        self.insights_pending = true;
        self.emit_insights(true);
        Ok(self.insights())
    }

    /// "Eye emergency?" leaves a running break before showing the safety screen.
    fn exit_break(&mut self) {
        let state = self.scheduler.state();
        let (Phase::Break, Some(info)) = (state.phase, state.current) else {
            return;
        };
        for action in [Action::Emergency, Action::Skip] {
            let command = Command::BreakAction {
                id: info.id.clone(),
                action,
            };
            match self.command(command) {
                Ok(_) => return,
                Err(e) => eprintln!("farsight: emergency exit: {e}"),
            }
        }
    }

    fn apply(&mut self, effects: Vec<Effect>) {
        // Finished days are stored first, so a revisited date is seeded from the newest record.
        let (rolled, others): (Vec<_>, Vec<_>) = effects
            .into_iter()
            .partition(|effect| matches!(effect, Effect::DayRolled(_)));
        for effect in rolled {
            if let Effect::DayRolled(day) = effect {
                // The record holds self-reported symptoms: log the date only.
                if debug_enabled() {
                    eprintln!("farsight[debug] effect DayRolled({})", day.date);
                }
                self.roll_day(day);
            }
        }
        self.seed_new_day();
        for effect in others {
            if debug_enabled() {
                eprintln!("farsight[debug] effect {effect:?}");
            }
            match effect {
                Effect::ShowToast(info) => self.show_toast(info),
                Effect::HideToast => {
                    self.toast_key = None;
                    self.on_main(windows::hide_toast);
                }
                Effect::ShowOverlay(info) => {
                    self.toast_key = None;
                    self.failed = None; // a new attempt
                    self.on_main(windows::hide_toast);
                    // `break-start` follows once the overlay is known to be up.
                    self.show_overlays(&info);
                }
                Effect::BreakEnded(end) => {
                    self.presented = None;
                    self.toast_key = None;
                    self.on_main(windows::hide_breaks);
                    self.emit("break-end", end);
                }
                Effect::Chime => self.emit("chime", ()),
                Effect::StatsChanged => {
                    self.dirty = true;
                    self.insights_pending = true;
                }
                Effect::DayRolled(_) => {} // handled above
                Effect::Notify { title, body } => self.notify(&title, &body),
            }
        }
    }

    fn show_toast(&mut self, info: BreakInfo) {
        let phase = self.scheduler.state().phase;
        let key = (info.id.clone(), phase, info.snoozes);
        if self.toast_key.as_ref() == Some(&key) {
            return; // content updates reach the toast through `tick`
        }
        self.toast_key = Some(key);
        // A dismissed toast stays away unless the break now waits for a manual start.
        if phase != Phase::Ready && self.toast_dismissed == Some((info.id.clone(), info.snoozes)) {
            return;
        }
        self.on_main(windows::show_toast);
        if matches!(phase, Phase::Warning | Phase::Ready) {
            self.emit("prebreak", info);
        }
    }

    fn show_overlays(&self, info: &BreakInfo) {
        let (id, mode) = (info.id.clone(), info.mode);
        let tx = self.tx.clone();
        self.on_main(move |app| {
            let ok = windows::show_overlays(app, mode);
            // Fails only while the engine is shutting down.
            let _ = tx.send(Request::PresentationResult { id, ok });
        });
    }

    fn presentation_result(&mut self, id: String, ok: bool) {
        let state = self.scheduler.state();
        let Some(info) = state.current else { return };
        if self.stopping || state.phase != Phase::Break || info.id != id {
            return; // stale result
        }
        let presented = self.presented.as_ref() == Some(&id);
        if ok {
            if !presented {
                self.presented = Some(id);
                self.emit("break-start", info);
            }
            return;
        }
        // A failed re-sync of a break that already reached the screen is not a failure to present it.
        if presented || self.failed.as_ref() == Some(&id) {
            return;
        }
        self.failed = Some(id.clone());
        self.toast_key = None;
        self.toast_dismissed = None;
        self.on_main(windows::hide_breaks); // before the effects show the "ready" toast
        let now = self.clock.now();
        let effects = self.scheduler.presentation_failed(now, &id);
        self.apply(effects);
        self.notify("FarSight", PRESENTATION_FAILED);
        self.publish();
        self.persist();
        self.emit_insights(false);
    }

    fn roll_day(&mut self, finished: DayStats) {
        self.unsaved.insert(finished.date.clone(), finished.clone());
        self.save_unsaved();
        stats::prune(&self.dir, &self.scheduler.today().date);
        self.history = stats::load_history(&self.dir);
        upsert(&mut self.history, finished);
        for day in self.unsaved.values() {
            upsert(&mut self.history, day.clone());
        }
        self.dirty = true;
        self.insights_pending = true;
        self.last_insights = None;
    }

    /// After a date change, continue from the record that already exists for the new date (the clock
    /// or time zone went back), so the next save does not overwrite it.
    fn seed_new_day(&mut self) {
        let date = self.scheduler.today().date.clone();
        if date == self.date {
            return;
        }
        let existing = self
            .unsaved
            .remove(&date)
            .or_else(|| stats::load_day(&self.dir, &date));
        if let Some(day) = existing {
            self.scheduler.seed_day(day);
        }
        self.date = date;
    }

    fn notify(&self, title: &str, body: &str) {
        use tauri_plugin_notification::NotificationExt;
        if let Err(e) = self
            .app
            .notification()
            .builder()
            .title(title)
            .body(body)
            .show()
        {
            eprintln!("farsight: notification: {e}");
        }
    }

    fn today_view(&self) -> DayView {
        let day = self.scheduler.today();
        DayView {
            stats: day.clone(),
            score: score::score_day(day, self.scheduler.settings()),
        }
    }

    fn payload(&mut self) -> TickPayload {
        self.seq += 1;
        TickPayload {
            seq: self.seq,
            schedule: self.scheduler.state(),
            today: self.today_view(),
        }
    }

    /// Emit `tick` and refresh the tray.
    fn publish(&mut self) -> TickPayload {
        let payload = self.payload();
        self.emit("tick", payload.clone());
        let schedule = payload.schedule.clone();
        self.on_main(move |app| tray::update(app, &schedule));
        payload
    }

    fn insights(&mut self) -> Insights {
        let today = self.scheduler.today().clone();
        let date = today.date.clone();
        upsert(&mut self.history, today);
        score::insights(&self.history, &date, self.scheduler.settings())
    }

    fn snapshot(&mut self) -> Snapshot {
        Snapshot {
            settings: self.scheduler.settings().clone(),
            tick: self.payload(),
            exercises: self.exercises.clone(),
            insights: self.insights(),
            config_dir: self.dir.display().to_string(),
            platform: std::env::consts::OS.to_string(),
        }
    }

    fn emit_insights(&mut self, force: bool) {
        let throttled = self
            .last_insights
            .is_some_and(|t| t.elapsed() < INSIGHTS_THROTTLE);
        if !self.insights_pending || (throttled && !force) {
            return;
        }
        self.insights_pending = false;
        self.last_insights = Some(Instant::now());
        let insights = self.insights();
        self.emit("stats-changed", insights);
    }

    fn persist(&mut self) {
        let since = self.last_save.elapsed();
        if (self.dirty && since >= SAVE_DEBOUNCE) || since >= SAVE_CHECKPOINT {
            let _ = self.save_all(); // logged there, and retried at a later checkpoint
        }
    }

    /// Retry finished days that could not be written; failures stay queued.
    fn save_unsaved(&mut self) {
        let dir = &self.dir;
        self.unsaved
            .retain(|date, day| match stats::save_day(dir, day) {
                Ok(()) => false,
                Err(e) => {
                    eprintln!("farsight: saving {date}: {e}");
                    true
                }
            });
    }

    /// Write queued days and today.
    fn save_all(&mut self) -> Result<(), String> {
        self.last_save = Instant::now();
        self.save_unsaved();
        if let Err(e) = stats::save_day(&self.dir, self.scheduler.today()) {
            eprintln!("farsight: saving stats: {e}");
            return Err(could_not_save()); // stays dirty, retried after the debounce
        }
        self.dirty = false;
        if self.unsaved.is_empty() {
            Ok(())
        } else {
            Err(could_not_save())
        }
    }

    fn emit<T: serde::Serialize + Clone>(&self, event: &str, payload: T) {
        if let Err(e) = self.app.emit(event, payload) {
            eprintln!("farsight: emit {event}: {e}");
        }
    }

    fn on_main(&self, f: impl FnOnce(&AppHandle) + Send + 'static) {
        let app = self.app.clone();
        if let Err(e) = self.app.run_on_main_thread(move || f(&app)) {
            eprintln!("farsight: main thread dispatch: {e}");
        }
    }
}

fn upsert(history: &mut Vec<DayStats>, day: DayStats) {
    match history.binary_search_by(|d| d.date.cmp(&day.date)) {
        Ok(i) => history[i] = day,
        Err(i) => history.insert(i, day),
    }
}

/// Set FARSIGHT_DEBUG=1 to log every tick and effect to stderr (manual QA).
fn debug_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("FARSIGHT_DEBUG").is_some_and(|v| v == "1"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHORT: Duration = Duration::from_millis(50);
    const LONG: Duration = Duration::from_millis(200);

    fn flush_reply(rx: &Receiver<Request>) -> Reply<Result<(), String>> {
        match rx.recv().expect("request sent") {
            Request::Flush(reply) => reply,
            _ => panic!("unexpected request"),
        }
    }

    #[test]
    fn a_command_reported_as_failed_is_never_executed() {
        let (tx, rx) = crossbeam_channel::unbounded();
        let engine = Engine { tx };
        // Nobody serves the queue until the caller has given up.
        assert!(engine.call_within(SHORT, Request::Flush).is_err());
        assert!(!flush_reply(&rx).claim());
    }

    #[test]
    fn a_command_still_running_at_the_deadline_reports_its_result() {
        let (tx, rx) = crossbeam_channel::unbounded();
        let engine = Engine { tx };
        let worker = std::thread::spawn(move || {
            let reply = flush_reply(&rx);
            assert!(reply.claim());
            std::thread::sleep(LONG);
            reply.send(Ok(()));
        });
        assert_eq!(engine.call_within(SHORT, Request::Flush), Ok(Ok(())));
        worker.join().expect("worker");
    }
}
