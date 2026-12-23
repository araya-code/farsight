//! IPC commands (CONTRACT §4). All are `async` and wait for the engine on a blocking thread, so neither
//! the main thread nor the async runtime ever stalls (and window APIs cannot deadlock on Windows).
use farsight_core::scheduler::Command;
use farsight_core::{
    config, Action, CheckIn, Insights, Kind, Pause, Section, Settings, Snapshot, TickPayload,
};
use tauri::{AppHandle, State, WebviewWindow};

use crate::engine::{Engine, Reply, Request};
use crate::windows;

fn unavailable() -> String {
    "Action unavailable".into()
}

/// Commands that change settings or records, expose history or quit belong to the main window.
fn require_main(window: &WebviewWindow) -> Result<(), String> {
    if window.label() == windows::MAIN {
        Ok(())
    } else {
        Err(unavailable())
    }
}

async fn ask<T: Send + 'static>(
    engine: &Engine,
    make: impl FnOnce(Reply<T>) -> Request + Send + 'static,
) -> Result<T, String> {
    let engine = engine.clone();
    tauri::async_runtime::spawn_blocking(move || engine.call(make))
        .await
        .map_err(|_| unavailable())?
}

async fn run(engine: &Engine, command: Command) -> Result<TickPayload, String> {
    ask(engine, |reply| Request::Command(command, reply)).await?
}

#[tauri::command]
pub async fn get_snapshot(engine: State<'_, Engine>) -> Result<Snapshot, String> {
    ask(&engine, Request::Snapshot).await
}

#[tauri::command]
pub async fn get_insights(
    window: WebviewWindow,
    engine: State<'_, Engine>,
) -> Result<Insights, String> {
    require_main(&window)?;
    ask(&engine, Request::Insights).await
}

#[tauri::command]
pub async fn save_settings(
    window: WebviewWindow,
    engine: State<'_, Engine>,
    settings: Settings,
) -> Result<Settings, String> {
    require_main(&window)?;
    config::validate(&settings)?;
    ask(&engine, |reply| {
        Request::SaveSettings(Box::new(settings), reply)
    })
    .await?
}

#[tauri::command]
pub async fn start_break(engine: State<'_, Engine>, kind: Kind) -> Result<TickPayload, String> {
    if !matches!(kind, Kind::Micro | Kind::Long | Kind::Practice) {
        return Err(unavailable());
    }
    run(&engine, Command::StartBreak(kind)).await
}

#[tauri::command]
pub async fn break_action(
    engine: State<'_, Engine>,
    id: String,
    action: Action,
) -> Result<TickPayload, String> {
    run(&engine, Command::BreakAction { id, action }).await
}

#[tauri::command]
pub async fn start_exercise(
    engine: State<'_, Engine>,
    exercise_id: String,
) -> Result<TickPayload, String> {
    run(&engine, Command::StartExercise(exercise_id)).await
}

#[tauri::command]
pub async fn pause(engine: State<'_, Engine>, duration: Pause) -> Result<TickPayload, String> {
    run(&engine, Command::Pause(duration)).await
}

#[tauri::command]
pub async fn resume(engine: State<'_, Engine>) -> Result<TickPayload, String> {
    run(&engine, Command::Resume).await
}

#[tauri::command]
pub async fn save_check_in(
    window: WebviewWindow,
    engine: State<'_, Engine>,
    check: CheckIn,
) -> Result<Insights, String> {
    require_main(&window)?;
    ask(&engine, |reply| Request::CheckIn(check, reply)).await?
}

#[tauri::command]
pub async fn open_main(engine: State<'_, Engine>, section: Section) -> Result<(), String> {
    ask(&engine, move |reply| {
        Request::OpenMain(section, Some(reply))
    })
    .await
}

#[tauri::command]
pub async fn hide_window(
    app: AppHandle,
    window: WebviewWindow,
    engine: State<'_, Engine>,
) -> Result<(), String> {
    // Overlays only leave through break_action, otherwise Strict could be bypassed.
    match window.label() {
        windows::TOAST => {
            engine.send(Request::ToastDismissed);
            let handle = app.clone();
            app.run_on_main_thread(move || windows::hide_toast(&handle))
                .map_err(|e| e.to_string())
        }
        windows::MAIN => window.hide().map_err(|e| e.to_string()),
        _ => Err(unavailable()),
    }
}

#[tauri::command]
pub async fn quit_app(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    require_main(&window)?;
    crate::quit(&app);
    Ok(())
}
