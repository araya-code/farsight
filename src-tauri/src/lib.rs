//! FarSight Tauri shell: plugins, state, startup windows and lifecycle.
mod commands;
mod engine;
mod import;
mod tray;
mod windows;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use farsight_core::config;
use farsight_core::scheduler::Command;
use tauri::{AppHandle, Manager, RunEvent, Window, WindowEvent};

use engine::{Engine, Request};

const MINIMIZED_ARG: &str = "--minimized";

/// Command-line actions, usable from a keyboard shortcut or script. When FarSight is already running,
/// a second launch forwards its arguments to the running instance (single-instance plugin).
///   --break-now        start a short eye break now
///   --long-break-now   start a long rest now
///   --practice         run a practice break (also works before setup is finished)
///   --pause-meeting    pause until resumed ("I am in a meeting")
///   --resume           clear a manual pause
///   --import-settings <file.json>   apply a settings patch (see docs/AI_CUSTOMIZE.md)
fn cli_command(args: &[String]) -> Option<Command> {
    use farsight_core::model::{Kind, Pause};
    args.iter().find_map(|a| match a.as_str() {
        "--break-now" => Some(Command::StartBreak(Kind::Micro)),
        "--long-break-now" => Some(Command::StartBreak(Kind::Long)),
        "--practice" => Some(Command::StartBreak(Kind::Practice)),
        "--pause-meeting" => Some(Command::Pause(Pause::Meeting)),
        "--resume" => Some(Command::Resume),
        _ => None,
    })
}

/// Launches forwarded while setup is still running (`None` entry = plain launch, show main).
/// The slot itself becomes `None` once setup has consumed it.
struct Startup(Mutex<Option<Vec<Option<Command>>>>);

impl Startup {
    fn slot(&self) -> MutexGuard<'_, Option<Vec<Option<Command>>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Act on a second launch once the app is up.
fn forwarded_launch(app: &AppHandle, command: Option<Command>) {
    match (command, app.try_state::<Engine>()) {
        (Some(command), Some(engine)) => engine.send(Request::TrayCommand(command)),
        _ => windows::show_main(app),
    }
}

/// Set once the tray icon exists; without it the main window must stay reachable.
struct TrayOk(Arc<AtomicBool>);

/// The quit path (tray "Quit" and `quit_app`): the engine saves everything first, then the app exits.
/// Does not block the caller.
pub(crate) fn quit(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(engine) = app.try_state::<Engine>() {
            if let Err(e) = engine.shutdown() {
                eprintln!("farsight: saving before quit: {e}");
            }
        }
        app.exit(0); // RunEvent::Exit flushes once more as a fallback
    });
}

pub fn run() {
    let app = tauri::Builder::default()
        .manage(Startup(Mutex::new(Some(Vec::new()))))
        // Must stay the first plugin.
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            if let Some(path) = import::import_path(&args, std::path::Path::new(&cwd)) {
                import::run(app, path);
                return;
            }
            let command = cli_command(&args);
            if let Some(queue) = app.state::<Startup>().slot().as_mut() {
                queue.push(command);
                return;
            }
            forwarded_launch(app, command);
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![MINIMIZED_ARG]),
        ))
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::get_insights,
            commands::save_settings,
            commands::start_break,
            commands::break_action,
            commands::start_exercise,
            commands::pause,
            commands::resume,
            commands::save_check_in,
            commands::open_main,
            commands::hide_window,
            commands::quit_app,
        ])
        .on_window_event(on_window_event)
        .setup(|app| {
            let dir = app.path().app_config_dir()?;
            if let Err(e) = std::fs::create_dir_all(&dir) {
                eprintln!("farsight: creating {}: {e}", dir.display());
            }
            let today = chrono::Local::now().format("%Y-%m-%d").to_string();
            let settings = config::load(&dir, &today);
            let onboarded = settings.onboarded;

            let tray_ok = Arc::new(AtomicBool::new(false));
            match tray::create(app.handle()) {
                Ok(()) => tray_ok.store(true, Ordering::Relaxed),
                Err(e) => eprintln!("farsight: tray unavailable: {e}"),
            }
            app.manage(TrayOk(tray_ok.clone()));
            let has_tray = tray_ok.load(Ordering::Relaxed);

            let engine = engine::spawn(app.handle().clone(), dir, settings, tray_ok)?;
            app.manage(engine);

            windows::create_main(app.handle())?;
            let args: Vec<String> = std::env::args().collect();
            let cwd = std::env::current_dir().unwrap_or_default();
            if let Some(path) = import::import_path(&args, &cwd) {
                import::run(app.handle(), path);
            }
            if let Some(command) = cli_command(&args) {
                app.state::<Engine>().send(Request::TrayCommand(command));
            }
            // Independent of CLI actions: first-run setup must never be hidden by one.
            let minimized = args.iter().any(|a| a == MINIMIZED_ARG);
            if !onboarded || !minimized || !has_tray {
                windows::show_main(app.handle());
            } else if cfg!(target_os = "linux") {
                // A Linux tray icon can be "created" with no host to display it: start minimized to the
                // taskbar instead of hidden so the app is always reachable.
                if let Some(main) = app.get_webview_window("main") {
                    let _ = main.show();
                    let _ = main.minimize();
                }
            }
            let queued = app.state::<Startup>().slot().take();
            for command in queued.into_iter().flatten() {
                forwarded_launch(app.handle(), command);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building FarSight");

    app.run(|app, event| match event {
        RunEvent::Exit => {
            if let Some(engine) = app.try_state::<Engine>() {
                if let Err(e) = engine.call(Request::Flush).and_then(|saved| saved) {
                    eprintln!("farsight: could not save stats on exit: {e}");
                }
            }
        }
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => windows::show_main(app),
        _ => {}
    });
}

/// Closing never destroys a window: main and toast hide, overlays route to "skip".
fn on_window_event(window: &Window, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    let app = window.app_handle();
    let label = window.label();
    api.prevent_close();
    if label.starts_with(windows::OVERLAY_PREFIX) {
        if let Some(engine) = app.try_state::<Engine>() {
            engine.send(Request::OverlayClosed);
        }
    } else if label == windows::TOAST {
        if let Some(engine) = app.try_state::<Engine>() {
            engine.send(Request::ToastDismissed);
        }
        windows::hide_toast(app);
    } else {
        let has_tray = app
            .try_state::<TrayOk>()
            .is_some_and(|t| t.0.load(Ordering::Relaxed));
        // On Linux a tray icon can be created with no host to display it, so never hide main there.
        let result = if has_tray && !cfg!(target_os = "linux") {
            window.hide()
        } else {
            window.minimize()
        };
        if let Err(e) = result {
            eprintln!("farsight: closing {label}: {e}");
        }
    }
}
