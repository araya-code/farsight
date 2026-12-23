//! Window management (CONTRACT §3). Every function here must run on the main thread.
//! Failures are logged and skipped: a broken window never stops the engine.
use std::cell::RefCell;
use std::collections::HashMap;

use farsight_core::{Mode, Section};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder,
};

pub const MAIN: &str = "main";
pub const TOAST: &str = "toast";
pub const OVERLAY_PREFIX: &str = "overlay-";

const TOAST_SIZE: (f64, f64) = (370.0, 150.0);
const TOAST_INSET: f64 = 20.0;
const CARD_SIZE: (f64, f64) = (420.0, 320.0);

#[derive(Clone, Copy, PartialEq)]
struct Bounds {
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    /// false = Gentle floating card
    cover: bool,
}

thread_local! {
    /// Last bounds applied per overlay label (main thread only).
    static APPLIED: RefCell<HashMap<String, Bounds>> = RefCell::new(HashMap::new());
}

/// Log a failure; returns whether the call succeeded.
fn log<T>(what: &str, result: tauri::Result<T>) -> bool {
    if let Err(e) = &result {
        eprintln!("farsight: {what}: {e}");
    }
    result.is_ok()
}

/// Create the hidden main window at startup.
pub fn create_main(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    WebviewWindowBuilder::new(app, MAIN, WebviewUrl::App("index.html".into()))
        .title("FarSight")
        .inner_size(1080.0, 760.0)
        .min_inner_size(720.0, 520.0)
        .center()
        .visible(false)
        .build()
}

pub fn show_main(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN) else {
        log(
            "create main window",
            create_main(app).and_then(|w| w.show()),
        );
        return;
    };
    log("unminimize main", window.unminimize());
    log("show main", window.show());
    log("focus main", window.set_focus());
}

pub fn open_main(app: &AppHandle, section: Section) {
    show_main(app);
    log("emit navigate", app.emit("navigate", section));
}

fn create_toast(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    WebviewWindowBuilder::new(app, TOAST, WebviewUrl::App("toast.html".into()))
        .title("FarSight")
        .inner_size(TOAST_SIZE.0, TOAST_SIZE.1)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .visible_on_all_workspaces(true)
        .focused(false)
        // The toast must never take keyboard focus, including when it is shown again (macOS
        // `show()` makes a focusable window key). It still receives mouse clicks; on macOS a window
        // that is never key needs "first mouse" for those clicks to reach the buttons.
        .focusable(false)
        .accept_first_mouse(true)
        .visible(false)
        .build()
}

pub fn show_toast(app: &AppHandle) {
    let window = match app.get_webview_window(TOAST) {
        Some(window) => window,
        None => match create_toast(app) {
            Ok(window) => window,
            Err(e) => return eprintln!("farsight: create toast: {e}"),
        },
    };
    if window.is_visible().unwrap_or(false) {
        return;
    }
    match app.primary_monitor() {
        Ok(Some(monitor)) => place_toast(&window, &monitor),
        Ok(None) => eprintln!("farsight: no primary monitor for the toast"),
        Err(e) => eprintln!("farsight: primary monitor: {e}"),
    }
    set_visible_without_focus(&window, true);
}

/// Top-right of the work area, inset 20 logical px.
fn place_toast(window: &WebviewWindow, monitor: &Monitor) {
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let right = area.position.x + area.size.width as i32;
    let x = right - ((TOAST_SIZE.0 + TOAST_INSET) * scale).round() as i32;
    let y = area.position.y + (TOAST_INSET * scale).round() as i32;
    log(
        "place toast",
        window.set_position(PhysicalPosition::new(x, y)),
    );
    log(
        "size toast",
        window.set_size(LogicalSize::new(TOAST_SIZE.0, TOAST_SIZE.1)),
    );
}

/// tao's `show()` activates a window after its creation even when built with `focused(false)`, so on
/// Windows the toast is shown and hidden through Win32 (both, so tao's visibility flag stays unused).
#[cfg(windows)]
fn set_visible_without_focus(window: &WebviewWindow, visible: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE, SW_SHOWNOACTIVATE};
    match window.hwnd() {
        // SAFETY: the handle belongs to a live window owned by this (main) thread.
        Ok(hwnd) => unsafe {
            ShowWindow(hwnd.0, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE });
        },
        Err(e) => eprintln!("farsight: toast handle: {e}"),
    }
}

#[cfg(not(windows))]
fn set_visible_without_focus(window: &WebviewWindow, visible: bool) {
    let result = if visible {
        window.show()
    } else {
        window.hide()
    };
    log("toast visibility", result);
}

pub fn hide_toast(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(TOAST) {
        set_visible_without_focus(&window, false);
    }
}

fn overlay_index(label: &str) -> Option<usize> {
    label.strip_prefix(OVERLAY_PREFIX)?.parse().ok()
}

/// Hide every overlay with index >= `from`.
fn hide_overlays_from(app: &AppHandle, from: usize) {
    for (label, window) in app.webview_windows() {
        if overlay_index(&label).is_some_and(|i| i >= from) {
            log("hide overlay", window.hide());
            APPLIED.with(|a| a.borrow_mut().remove(&label));
        }
    }
}

/// Hide overlays and toast (break over).
pub fn hide_breaks(app: &AppHandle) {
    hide_overlays_from(app, 0);
    hide_toast(app);
}

/// Wayland gives clients no window positioning, so per-monitor fullscreen windows can stack on one
/// output; use a single overlay there (DESIGN I fallback).
#[cfg(any(target_os = "linux", test))]
fn is_wayland(wayland_display: bool, gdk_backend: Option<&str>) -> bool {
    // GDK_BACKEND is a preference list; "x11" first means XWayland, where positioning works.
    wayland_display && gdk_backend.and_then(|list| list.split(',').next()) != Some("x11")
}

fn single_overlay() -> bool {
    #[cfg(target_os = "linux")]
    {
        is_wayland(
            std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty()),
            std::env::var("GDK_BACKEND").ok().as_deref(),
        )
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

fn targets(app: &AppHandle, mode: Mode) -> tauri::Result<Vec<Bounds>> {
    let monitors = app.available_monitors()?;
    let cover = |m: &Monitor| Bounds {
        position: *m.position(),
        size: *m.size(),
        cover: true,
    };
    let single = single_overlay();
    if mode != Mode::Gentle && !single {
        return Ok(monitors.iter().map(cover).collect());
    }
    // Wayland may report no primary monitor at all.
    let primary = app.primary_monitor()?.or_else(|| monitors.first().cloned());
    if mode != Mode::Gentle {
        return Ok(primary.iter().map(cover).collect());
    }
    Ok(primary
        .map(|m| {
            let scale = m.scale_factor();
            let width = (CARD_SIZE.0 * scale).round() as u32;
            let height = (CARD_SIZE.1 * scale).round() as u32;
            Bounds {
                position: PhysicalPosition::new(
                    m.position().x + (m.size().width as i32 - width as i32) / 2,
                    m.position().y + (m.size().height as i32 - height as i32) / 2,
                ),
                size: PhysicalSize::new(width, height),
                cover: false,
            }
        })
        .into_iter()
        .collect())
}

fn create_overlay(app: &AppHandle, index: usize, query: &str) -> tauri::Result<WebviewWindow> {
    let url = WebviewUrl::App(format!("overlay.html?{query}").into());
    WebviewWindowBuilder::new(app, format!("{OVERLAY_PREFIX}{index}"), url)
        .title("FarSight break")
        .inner_size(CARD_SIZE.0, CARD_SIZE.1)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .visible_on_all_workspaces(true)
        .focused(index == 0)
        .visible(false)
        .build()
}

/// A reused window keeps its old URL; reload it when the display count changed.
fn sync_query(window: &WebviewWindow, query: &str) {
    match window.url() {
        Ok(mut url) if url.query() != Some(query) => {
            url.set_query(Some(query));
            log("reload overlay", window.navigate(url));
        }
        Ok(_) => {}
        Err(e) => eprintln!("farsight: overlay url: {e}"),
    }
}

/// Position and size in physical px AFTER build, so mixed-DPI setups are covered exactly. Shows the
/// window when it is hidden. Returns false when it could not be positioned, sized or shown.
fn present(window: &WebviewWindow, bounds: Bounds, visible: bool) -> bool {
    // Linux window managers keep panels above a monitor-sized window and ignore resizing of
    // non-resizable ones; real fullscreen covers the monitor.
    #[cfg(target_os = "linux")]
    {
        log("overlay unfullscreen", window.set_fullscreen(false));
        log("overlay resizable", window.set_resizable(true));
    }
    let mut ok = log("overlay position", window.set_position(bounds.position));
    ok &= log("overlay size", window.set_size(bounds.size));
    if ok && !visible {
        ok = log("show overlay", window.show());
    }
    // Moving between monitors with different scale factors can shift the window, and X11 window
    // managers may ignore the position of an unmapped one: assert it again before fullscreen.
    ok &= log("overlay position", window.set_position(bounds.position));
    #[cfg(target_os = "linux")]
    if bounds.cover {
        ok &= log("overlay fullscreen", window.set_fullscreen(true));
    }
    ok
}

/// Idempotent: also used to reconcile monitor hotplug during a break.
/// Returns whether at least one overlay is on screen.
pub fn show_overlays(app: &AppHandle, mode: Mode) -> bool {
    let targets = match targets(app, mode) {
        Ok(targets) => targets,
        Err(e) => {
            eprintln!("farsight: monitors: {e}");
            return false;
        }
    };
    if targets.is_empty() {
        eprintln!("farsight: no monitor to show the break on");
        return false;
    }
    let count = targets.len();
    let mut shown = false;
    let mut focus = None;
    for (index, bounds) in targets.into_iter().enumerate() {
        let label = format!("{OVERLAY_PREFIX}{index}");
        let query = format!("display={index}&count={count}");
        let window = match app.get_webview_window(&label) {
            Some(window) => {
                sync_query(&window, &query);
                window
            }
            None => match create_overlay(app, index, &query) {
                Ok(window) => window,
                Err(e) => {
                    eprintln!("farsight: create {label}: {e}");
                    continue;
                }
            },
        };
        let visible = window.is_visible().unwrap_or(false);
        let moved = APPLIED.with(|a| a.borrow().get(&label) != Some(&bounds));
        if !visible || moved {
            if present(&window, bounds, visible) {
                APPLIED.with(|a| a.borrow_mut().insert(label.clone(), bounds));
            } else {
                // Not cached, so the next reconcile tries again.
                APPLIED.with(|a| a.borrow_mut().remove(&label));
                if !visible {
                    log("hide overlay", window.hide());
                    continue;
                }
            }
        }
        shown = true;
        if !visible && index == 0 {
            focus = Some(window);
        }
    }
    hide_overlays_from(app, count);
    if let Some(window) = focus {
        log("focus overlay", window.set_focus());
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::is_wayland;

    #[test]
    fn wayland_detection() {
        assert!(is_wayland(true, None));
        assert!(is_wayland(true, Some("wayland,x11")));
        assert!(!is_wayland(true, Some("x11")));
        assert!(!is_wayland(true, Some("x11,wayland")));
        assert!(!is_wayland(false, None));
    }
}
