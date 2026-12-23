//! Tray icon, menu and the per-second status text (CONTRACT rule 8).
use std::sync::{Mutex, PoisonError};

use farsight_core::scheduler::Command;
use farsight_core::{Action, Kind, Pause, Phase, Reason, ScheduleState, Section};
use tauri::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::engine::{Engine, Request};
use crate::windows;

const TRAY_ID: &str = "farsight";

/// Menu items that change while running.
struct LiveItems {
    status: MenuItem<Wry>,
    resume: MenuItem<Wry>,
    snooze: MenuItem<Wry>,
    skip: MenuItem<Wry>,
    /// Id of the current break, which the two items above act on.
    break_id: Mutex<Option<String>>,
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let item = |id: &str, text: &str| MenuItem::with_id(app, id, text, true, None::<&str>);
    let status = MenuItem::with_id(app, "status", "Starting…", false, None::<&str>)?;
    let resume = MenuItem::with_id(app, "resume", "Resume", false, None::<&str>)?;
    let snooze = MenuItem::with_id(app, "snooze", "Snooze 2 min", false, None::<&str>)?;
    let skip = MenuItem::with_id(app, "skip", "Skip this break", false, None::<&str>)?;
    let pause = Submenu::with_items(
        app,
        "Pause",
        true,
        &[
            &item("pause30", "30 minutes")?,
            &item("pause60", "1 hour")?,
            &item("pause120", "2 hours")?,
            &item("pauseTomorrow", "Until tomorrow")?,
            &item("pauseMeeting", "I'm in a meeting")?,
        ],
    )?;
    let menu = Menu::with_items(
        app,
        &[
            &item("open", "Open FarSight")?,
            &status,
            &PredefinedMenuItem::separator(app)?,
            &item("micro", "Start eye break")?,
            &item("long", "Start long rest")?,
            &snooze,
            &skip,
            &pause,
            &resume,
            &PredefinedMenuItem::separator(app)?,
            &item("settings", "Settings")?,
            &item("emergency", "Eye emergency?")?,
            &item("quit", "Quit")?,
        ],
    )?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("FarSight")
        .menu(&menu)
        .show_menu_on_left_click(false) // ignored on Linux, where only the menu exists
        .on_menu_event(on_menu)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                windows::show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    app.manage(LiveItems {
        status,
        resume,
        snooze,
        skip,
        break_id: Mutex::new(None),
    });
    Ok(())
}

fn on_menu(app: &AppHandle, event: MenuEvent) {
    let request = match event.id.as_ref() {
        "open" => return windows::show_main(app),
        "quit" => return crate::quit(app),
        "snooze" => return break_action(app, Action::Snooze),
        "skip" => return break_action(app, Action::Skip),
        "micro" => Request::TrayCommand(Command::StartBreak(Kind::Micro)),
        "long" => Request::TrayCommand(Command::StartBreak(Kind::Long)),
        "pause30" => Request::TrayCommand(Command::Pause(Pause::Minutes30)),
        "pause60" => Request::TrayCommand(Command::Pause(Pause::Minutes60)),
        "pause120" => Request::TrayCommand(Command::Pause(Pause::Minutes120)),
        "pauseTomorrow" => Request::TrayCommand(Command::Pause(Pause::Tomorrow)),
        "pauseMeeting" => Request::TrayCommand(Command::Pause(Pause::Meeting)),
        "resume" => Request::TrayCommand(Command::Resume),
        "settings" => Request::OpenMain(Section::Settings, None),
        "emergency" => Request::OpenMain(Section::Emergency, None),
        _ => return,
    };
    send(app, request);
}

fn send(app: &AppHandle, request: Request) {
    if let Some(engine) = app.try_state::<Engine>() {
        engine.send(request);
    }
}

/// A stale id is rejected by the scheduler, so a click never hits a different break.
fn break_action(app: &AppHandle, action: Action) {
    let id = app.try_state::<LiveItems>().and_then(|items| {
        items
            .break_id
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    });
    if let Some(id) = id {
        let command = Command::BreakAction { id, action };
        send(app, Request::TrayCommand(command));
    }
}

fn mmss(seconds: u32) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

fn status_text(state: &ScheduleState) -> String {
    match state.phase {
        Phase::Setup => "Finish setup to start breaks".into(),
        Phase::Paused => {
            let reason = match state.pause_reason {
                Some(Reason::Timed) => "Paused by you",
                Some(Reason::Tomorrow) => "Until tomorrow",
                Some(Reason::Meeting) => "In a meeting",
                Some(Reason::Plan) => "Quiet plan",
                Some(Reason::Fullscreen) => "Fullscreen app",
                Some(Reason::Microphone) => "Microphone in use",
                Some(Reason::Camera) => "Camera in use",
                None => return "Paused".into(),
            };
            format!("Paused · {reason}")
        }
        Phase::Break => match &state.current {
            Some(info) => format!("Resting · {} left", mmss(info.remaining_sec)),
            None => "Resting".into(),
        },
        Phase::Ready | Phase::Grace => "Break ready".into(),
        Phase::Away => "Away · timers resting".into(),
        Phase::Work | Phase::Warning | Phase::Settling => format!(
            "Eye break in {} · Long rest in {}",
            mmss(state.micro_in_sec),
            mmss(state.long_in_sec)
        ),
    }
}

/// Main thread only.
pub fn update(app: &AppHandle, state: &ScheduleState) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let text = status_text(state);
    if let Err(e) = tray.set_tooltip(Some(&text)) {
        eprintln!("farsight: tray tooltip: {e}");
    }
    #[cfg(target_os = "macos")]
    {
        let title = match state.phase {
            Phase::Work | Phase::Warning | Phase::Settling => mmss(state.next_in_sec),
            _ => String::new(),
        };
        if let Err(e) = tray.set_title(Some(title)) {
            eprintln!("farsight: tray title: {e}");
        }
    }
    let Some(items) = app.try_state::<LiveItems>() else {
        return;
    };
    let manual = state.phase == Phase::Paused
        && matches!(
            state.pause_reason,
            Some(Reason::Timed | Reason::Tomorrow | Reason::Meeting)
        );
    let current = state.current.as_ref();
    *items
        .break_id
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = current.map(|info| info.id.clone());
    if let Err(e) = items
        .status
        .set_text(&text)
        .and_then(|()| items.resume.set_enabled(manual))
        .and_then(|()| {
            let can = current.is_some_and(|info| info.can_snooze);
            items.snooze.set_enabled(can)
        })
        .and_then(|()| {
            let can = current.is_some_and(|info| info.can_skip);
            items.skip.set_enabled(can)
        })
    {
        eprintln!("farsight: tray menu: {e}");
    }
}
