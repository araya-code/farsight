use farsight_core::config;
use farsight_core::model::{Action, Detection, Kind, Mode, Outcome, Pause, Phase, Profile};
use farsight_core::scheduler::{Command, Effect, Now, Scheduler};
use farsight_core::stats;

fn now_at(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32, mono_ms: u64) -> Now {
    let local = format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}")
        .parse()
        .expect("valid datetime");
    Now { mono_ms, local }
}

fn add_one_sec(local_s: &str) -> String {
    // Parse "YYYY-MM-DDTHH:MM:SS" and add one second. Handles minute/hour/day rollover
    // for the simple cases used in these tests (no month/year rollover needed).
    let parts: Vec<&str> = local_s.split('T').collect();
    let date = parts[0];
    let time = parts[1];
    let dparts: Vec<i32> = date.split('-').map(|x| x.parse().unwrap()).collect();
    let tparts: Vec<u32> = time.split(':').map(|x| x.parse().unwrap()).collect();
    let (mut y, mut mo, mut d) = (dparts[0], dparts[1] as u32, dparts[2] as u32);
    let (mut hh, mut mm, mut ss) = (tparts[0], tparts[1], tparts[2]);
    ss += 1;
    if ss >= 60 { ss = 0; mm += 1; }
    if mm >= 60 { mm = 0; hh += 1; }
    if hh >= 24 {
        hh = 0;
        d += 1;
        // Simple month-end handling for Dec used in tests.
        let dim = match mo { 1|3|5|7|8|10|12 => 31, 4|6|9|11 => 30, 2 => 28, _ => 31 };
        if d > dim { d = 1; mo += 1; if mo > 12 { mo = 1; y += 1; } }
    }
    format!("{y:04}-{mo:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}")
}

fn advance(now: Now) -> Now {
    let s = now.local.format("%Y-%m-%dT%H:%M:%S").to_string();
    let next_s = add_one_sec(&s);
    let local = next_s.parse().expect("valid datetime");
    Now {
        mono_ms: now.mono_ms + 1000,
        local,
    }
}

fn active_sample() -> Detection {
    Detection {
        idle_sec: Some(0),
        fullscreen: Some(false),
        microphone: Some(false),
        camera: Some(false),
        tray: true,
    }
}

fn idle_sample(idle_sec: u32) -> Detection {
    Detection {
        idle_sec: Some(idle_sec),
        fullscreen: Some(false),
        microphone: Some(false),
        camera: Some(false),
        tray: true,
    }
}

fn onboarded_prevent() -> farsight_core::model::Settings {
    let mut s = config::defaults(Profile::Prevent, "2026-12-23");
    s.onboarded = true;
    s
}

fn new_scheduler_onboarded() -> (Scheduler, Now) {
    let settings = onboarded_prevent();
    let today = stats::new_day("2026-12-23", &settings);
    let now = now_at(2026, 12, 23, 9, 0, 0, 0);
    (Scheduler::new(settings, today, now), now)
}

fn has_show_toast(effects: &[Effect]) -> bool {
    effects.iter().any(|e| matches!(e, Effect::ShowToast(_)))
}

fn has_show_overlay(effects: &[Effect]) -> bool {
    effects.iter().any(|e| matches!(e, Effect::ShowOverlay(_)))
}

fn find_break_end(effects: &[Effect]) -> Option<farsight_core::model::BreakEnd> {
    effects.iter().find_map(|e| match e {
        Effect::BreakEnded(b) => Some(b.clone()),
        _ => None,
    })
}

fn collect_effects_for_ticks(sched: &mut Scheduler, now: &mut Now, n: usize, sample: &Detection) -> Vec<Effect> {
    let mut all = Vec::new();
    for _ in 0..n {
        *now = advance(*now);
        let mut e = sched.tick(*now, sample);
        all.append(&mut e);
    }
    all
}

#[test]
fn onboarded_false_stays_setup_and_no_breaks() {
    let mut settings = config::defaults(Profile::Prevent, "2026-12-23");
    settings.onboarded = false;
    let today = stats::new_day("2026-12-23", &settings);
    let mut now = now_at(2026, 12, 23, 9, 0, 0, 0);
    let mut sched = Scheduler::new(settings, today, now);

    let effects = collect_effects_for_ticks(&mut sched, &mut now, 1500, &active_sample());
    assert_eq!(sched.state().phase, Phase::Setup);
    assert!(!effects.iter().any(|e| matches!(e, Effect::ShowOverlay(_))));
    assert!(!effects.iter().any(|e| matches!(e, Effect::ShowToast(_))));
    assert!(!effects.iter().any(|e| matches!(e, Effect::BreakEnded(_))));
}

#[test]
fn after_1190_ticks_phase_is_warning_and_toast_shown() {
    let (mut sched, mut now) = new_scheduler_onboarded();
    let sample = active_sample();
    let mut all = Vec::new();
    // 1190 ticks total
    for _ in 0..1190 {
        now = advance(now);
        let mut e = sched.tick(now, &sample);
        all.append(&mut e);
    }
    assert_eq!(sched.state().phase, Phase::Warning);
    assert!(has_show_toast(&all), "expected a ShowToast effect by 1190 ticks");
}

#[test]
fn at_1200_with_idle_0_enters_grace_typing() {
    let (mut sched, mut now) = new_scheduler_onboarded();
    let sample = active_sample();
    // 1190 ticks -> warning
    for _ in 0..1190 {
        now = advance(now);
        sched.tick(now, &sample);
    }
    assert_eq!(sched.state().phase, Phase::Warning);
    // 10 more ticks to reach 1200 total
    for _ in 0..10 {
        now = advance(now);
        sched.tick(now, &sample);
    }
    // ASSUMPTION: with continuous typing (idle_sec 0) at due time, scheduler enters grace (typing) not break.
    assert_eq!(sched.state().phase, Phase::Grace);
}

#[test]
fn grace_then_idle_2_seconds_enters_break_and_shows_overlay() {
    let (mut sched, mut now) = new_scheduler_onboarded();
    let active = active_sample();
    for _ in 0..1200 {
        now = advance(now);
        sched.tick(now, &active);
    }
    assert_eq!(sched.state().phase, Phase::Grace);

    let idle = idle_sample(2);
    let mut effects = Vec::new();
    for _ in 0..5 {
        now = advance(now);
        let mut e = sched.tick(now, &idle);
        effects.append(&mut e);
        if sched.state().phase == Phase::Break {
            break;
        }
    }
    assert_eq!(sched.state().phase, Phase::Break);
    assert!(has_show_overlay(&effects), "expected ShowOverlay when break starts");
}

#[test]
fn break_completes_after_duration_and_records_micro_done() {
    let (mut sched, mut now) = new_scheduler_onboarded();
    let active = active_sample();
    for _ in 0..1200 {
        now = advance(now);
        sched.tick(now, &active);
    }
    assert_eq!(sched.state().phase, Phase::Grace);

    let idle = idle_sample(2);
    // enter break
    for _ in 0..5 {
        now = advance(now);
        sched.tick(now, &idle);
        if sched.state().phase == Phase::Break { break; }
    }
    assert_eq!(sched.state().phase, Phase::Break);

    // run through microDurationSec (20s) more ticks
    let mut all = Vec::new();
    for _ in 0..30 {
        now = advance(now);
        let mut e = sched.tick(now, &idle);
        all.append(&mut e);
        if sched.state().phase == Phase::Work { break; }
    }
    assert_eq!(sched.state().phase, Phase::Work);
    let ended = find_break_end(&all).expect("expected BreakEnded effect");
    assert_eq!(ended.outcome, Outcome::Completed);
    assert_eq!(sched.today().micro_done, 1);
}

#[test]
fn snooze_allowed_twice_then_not_allowed_in_balanced() {
    let (mut sched, mut now) = new_scheduler_onboarded();
    let active = active_sample();
    // get to warning
    for _ in 0..1190 {
        now = advance(now);
        sched.tick(now, &active);
    }
    assert_eq!(sched.state().phase, Phase::Warning);
    let id = sched.state().current.as_ref().expect("current break info").id.clone();

    // first snooze
    let r1 = sched.command(now, Command::BreakAction { id: id.clone(), action: Action::Snooze });
    assert!(r1.is_ok(), "first snooze should be allowed: {:?}", r1);
    // drive back to warning
    // ASSUMPTION: snooze postpones by 120 eligible work seconds then shows warning again.
    for _ in 0..200 {
        now = advance(now);
        sched.tick(now, &active);
        if sched.state().phase == Phase::Warning { break; }
    }
    assert_eq!(sched.state().phase, Phase::Warning);
    let id2 = sched.state().current.as_ref().expect("current after snooze 1").id.clone();

    // second snooze
    let r2 = sched.command(now, Command::BreakAction { id: id2.clone(), action: Action::Snooze });
    assert!(r2.is_ok(), "second snooze should be allowed: {:?}", r2);
    for _ in 0..200 {
        now = advance(now);
        sched.tick(now, &active);
        if sched.state().phase == Phase::Warning { break; }
    }
    assert_eq!(sched.state().phase, Phase::Warning);
    let state = sched.state();
    let current = state.current.as_ref().expect("current after snooze 2");
    assert!(!current.can_snooze, "third snooze should not be allowed in balanced");
}

#[test]
fn strict_mode_rejects_skip_and_snooze_but_allows_emergency() {
    let mut settings = config::defaults(Profile::Prevent, "2026-12-23");
    settings.onboarded = true;
    settings.mode = Mode::Strict;
    let today = stats::new_day("2026-12-23", &settings);
    let mut now = now_at(2026, 12, 23, 9, 0, 0, 0);
    let mut sched = Scheduler::new(settings, today, now);
    let active = active_sample();

    // get to warning/break
    for _ in 0..1195 {
        now = advance(now);
        sched.tick(now, &active);
    }
    // reach break
    let idle = idle_sample(2);
    for _ in 0..20 {
        now = advance(now);
        sched.tick(now, &active);
        if sched.state().phase == Phase::Grace || sched.state().phase == Phase::Warning { /* keep going */ }
    }
    // force into break via idle
    for _ in 0..10 {
        now = advance(now);
        sched.tick(now, &idle);
        if sched.state().phase == Phase::Break { break; }
    }
    // If not in break yet, step more
    if sched.state().phase != Phase::Break {
        for _ in 0..30 {
            now = advance(now);
            sched.tick(now, &idle);
            if sched.state().phase == Phase::Break { break; }
        }
    }
    assert_eq!(sched.state().phase, Phase::Break);
    let id = sched.state().current.as_ref().expect("current").id.clone();

    let skip = sched.command(now, Command::BreakAction { id: id.clone(), action: Action::Skip });
    assert!(skip.is_err(), "skip should be rejected in strict mode");
    let snooze = sched.command(now, Command::BreakAction { id: id.clone(), action: Action::Snooze });
    assert!(snooze.is_err(), "snooze should be rejected in strict mode");

    let emergency = sched.command(now, Command::BreakAction { id: id.clone(), action: Action::Emergency });
    assert!(emergency.is_ok(), "emergency should be allowed in strict mode: {:?}", emergency);
    let effects = emergency.unwrap();
    let ended = find_break_end(&effects).expect("emergency should produce BreakEnded");
    assert_eq!(ended.outcome, Outcome::Skipped);
}

#[test]
fn wrong_id_returns_break_changed() {
    let (mut sched, mut now) = new_scheduler_onboarded();
    let active = active_sample();
    for _ in 0..1190 {
        now = advance(now);
        sched.tick(now, &active);
    }
    assert_eq!(sched.state().phase, Phase::Warning);
    let res = sched.command(now, Command::BreakAction { id: "wrong-id".to_string(), action: Action::Skip });
    assert_eq!(res, Err("Break changed".to_string()));
}

#[test]
fn pause_minutes30_then_resume_goes_to_settling_then_work() {
    let (mut sched, mut now) = new_scheduler_onboarded();
    let active = active_sample();
    // settle into work
    for _ in 0..5 {
        now = advance(now);
        sched.tick(now, &active);
    }
    assert_eq!(sched.state().phase, Phase::Work);

    let p = sched.command(now, Command::Pause(Pause::Minutes30)).expect("pause");
    assert_eq!(sched.state().phase, Phase::Paused);
    // pause command should return effects (possibly empty) but phase must be paused.
    let _ = p;

    let r = sched.command(now, Command::Resume).expect("resume");
    let _ = r;
    // After resume should be settling
    assert_eq!(sched.state().phase, Phase::Settling);

    // After settling ticks, should return to work
    let mut settled = false;
    for _ in 0..60 {
        now = advance(now);
        sched.tick(now, &active);
        if sched.state().phase == Phase::Work {
            settled = true;
            break;
        }
    }
    assert!(settled, "expected to return to work after settling, got {:?}", sched.state().phase);
}

#[test]
fn pause_freezes_counters() {
    let (mut sched, mut now) = new_scheduler_onboarded();
    let active = active_sample();
    for _ in 0..100 {
        now = advance(now);
        sched.tick(now, &active);
    }
    assert_eq!(sched.state().phase, Phase::Work);
    let before = sched.state().micro_in_sec;
    assert!(before > 0, "should have accumulated some work time");

    sched.command(now, Command::Pause(Pause::Minutes30)).expect("pause");
    assert_eq!(sched.state().phase, Phase::Paused);
    let paused_at = sched.state().micro_in_sec;

    // Tick while paused - counters should not advance
    for _ in 0..30 {
        now = advance(now);
        sched.tick(now, &active);
    }
    assert_eq!(sched.state().phase, Phase::Paused);
    let after = sched.state().micro_in_sec;
    assert_eq!(after, paused_at, "micro counter should be frozen while paused");
}

#[test]
fn idle_20_seconds_during_work_credits_natural_micro_break() {
    let (mut sched, mut now) = new_scheduler_onboarded();
    let active = active_sample();
    // accumulate some work time
    for _ in 0..300 {
        now = advance(now);
        sched.tick(now, &active);
    }
    assert_eq!(sched.state().phase, Phase::Work);
    let before = sched.state().micro_in_sec;
    assert!(before >= 200, "expected some accumulated micro time, got {before}");

    // now go idle for >= 20s (micro duration default is 20)
    let idle = idle_sample(25);
    for _ in 0..30 {
        now = advance(now);
        sched.tick(now, &idle);
    }
    // micro_in_sec is "seconds until the next micro break": a natural break credit resets it to the full interval.
    let after = sched.state().micro_in_sec;
    assert!(after > before && after >= 1190, "expected micro_in_sec to reset after natural idle credit (before={before}, after={after})");
}

#[test]
fn practice_break_never_changes_today_stats() {
    let (mut sched, mut now) = new_scheduler_onboarded();
    let active = active_sample();
    for _ in 0..5 {
        now = advance(now);
        sched.tick(now, &active);
    }
    let before = sched.today().clone();

    let res = sched.command(now, Command::StartBreak(Kind::Practice));
    assert!(res.is_ok(), "start practice should succeed: {:?}", res);

    // Run through practice (warning + break) - practice is short per instructions (5s warning + 10s rest)
    let mut ended = None;
    for _ in 0..60 {
        now = advance(now);
        let effects = sched.tick(now, &active);
        if let Some(be) = find_break_end(&effects) {
            ended = Some(be);
            break;
        }
    }
    // Practice may end; either way stats must be unchanged.
    let after = sched.today().clone();
    assert_eq!(after.micro_done, before.micro_done, "practice must not change micro_done");
    assert_eq!(after.long_done, before.long_done, "practice must not change long_done");
    assert_eq!(after.skipped, before.skipped, "practice must not change skipped");
    assert_eq!(after.snoozes, before.snoozes, "practice must not change snoozes");
    assert_eq!(after.natural, before.natural, "practice must not change natural");
    assert_eq!(after.micro_due, before.micro_due, "practice must not change micro_due");
    assert_eq!(after.long_due, before.long_due, "practice must not change long_due");
    // If it ended, that's fine; outcome doesn't matter as long as stats unchanged.
    let _ = ended;
}

