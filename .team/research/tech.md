# SaveEye — Technical Research (Rust + Tauri 2)

> Scope: stack choices, exact crate versions/features, Tauri 2 implementation snippets, per-OS activity detection, build prerequisites, and pitfalls for a tray-resident eye-break reminder app (Windows / Linux / macOS, static HTML/CSS/vanilla JS frontend, plain `cargo build`, no npm bundler).
>
> Research date: **2026-12-23**. Versions come from the crates.io API (`max_stable_version`); API signatures were checked on docs.rs for the exact versions listed. Anything marked **sketch** has not been compiled on this machine and should be compile-checked on the target OS.

---

## Open questions / risks (read first)

1. **macOS Focus / Do Not Disturb**: no public API. Private files/defaults (`~/Library/DoNotDisturb/DB/*`, `com.apple.controlcenter` defaults) changed across macOS 12–15+ and are unreliable. Treat DND as "not detected" or an opt-in heuristic; do not make break scheduling depend on it.
2. **macOS camera-in-use**: AVFoundation has no public "is in use" query. The usual workaround is CoreMediaIO `kCMIODevicePropertyDeviceIsRunningSomewhere` (not documented for this purpose) — verify on current macOS. Microphone / audio-output activity via CoreAudio `kAudioDevicePropertyDeviceIsRunningSomewhere` is reliable.
3. **macOS fullscreen detection**: no single API. The `CGWindowListCopyWindowInfo` heuristic in §3.3 (layer-0 window covering a display, excluding own PID) needs no Screen Recording permission but is a heuristic; verify against fullscreen Spaces and Stage Manager. That snippet is a **sketch** (objc2 FFI types must be compile-checked on macOS).
4. **Linux Wayland**: idle time needs compositor-specific DBus (GNOME Mutter `IdleMonitor`; no standard protocol across KDE/Sway/Hyprland); fullscreen detection is mostly unavailable; always-on-top/positioning of overlay windows is compositor-dependent (GNOME/Mutter will not keep regular clients above fullscreen apps). X11 is the reliable path; Wayland must degrade gracefully.
5. **Linux camera/mic**: mic + playback via `pactl` (PulseAudio / `pipewire-pulse`, a runtime CLI dependency); camera via `/proc/<pid>/fd` symlink scan to `/dev/video*` (only sees same-user processes; may be restricted in Flatpak/hardened setups).
6. **Windows camera/mic registry**: `HKCU\...\CapabilityAccessManager\ConsentStore\{microphone,webcam}` + `NonPackaged` subkeys with `LastUsedTimeStop == 0` is undocumented, build-dependent, and can hold stale zero values after a crash. Windows 11 Focus state also has no public API (`NOC_GLOBAL_SETTINGS_TOASTS_ENABLED` is best-effort only).
7. **Thin/young detection crates**: `tauri-plugin-idlemonitor` 0.2.5, `rightkit-presence` 0.1.2, `user-idle3` 0.7.3 are recent/niche and were not vetted for production. Only `system-idle-time` 1.0.4 is recommended for idle time; everything else is hand-rolled in §3.
8. **Tauri 3 alpha**: `tauri 3.0.0-alpha.7` exists on crates.io. This document targets stable **2.13.1**; pin it and commit `Cargo.lock` so a future 3.0 stable does not silently break the build.
9. **`macOSPrivateApi` assumption is outdated**: as of **Tauri 2.12.1** (PR #16166, commit `c9a3cb892`) transparency/fullscreen on macOS no longer require the private API. On 2.13.1 `app.macOSPrivateApi: true` and the `macos-private-api` cargo feature are harmless no-ops; they are only needed if you pin Tauri ≤ 2.12.0. See §2.9.
10. **Mixed-DPI multi-monitor and negative coordinates**: overlay placement uses physical pixels for `Monitor` but logical units for builder setters. The snippet in §2.6 sets physical position/size after build; verify on a mixed-DPI, multi-monitor setup before release.

---

## 1. Recommended crates (versions, features, URLs)

All versions are the latest stable on crates.io as of **2026-12-23**.

### 1.1 Core Tauri + application runtime

| Crate | Version | Features to enable | Purpose | URL |
|---|---|---|---|---|
| `tauri` | **2.13.1** | `tray-icon`, `image-png`, `custom-protocol` (optional: `image-ico`, `devtools`, `linux-ksni`; `macos-private-api` only for Tauri ≤ 2.12.0) | App runtime, tray, windows, menu, events, commands | https://crates.io/crates/tauri |
| `tauri-build` | **2.8.1** | default (`config-json`) | Build script: embeds config/frontend, Windows resources/icons, cfg aliases | https://crates.io/crates/tauri-build |
| `serde` | **1.0.230** | `derive` | Command args/payloads, settings persistence | https://crates.io/crates/serde |
| `serde_json` | **1.0.157** | — | Settings file, event payloads | https://crates.io/crates/serde_json |
| `tauri-plugin-single-instance` | **2.5.5** | — (optional `deep-link`, `semver`) | Focus existing instance instead of launching a second tray icon | https://crates.io/crates/tauri-plugin-single-instance |
| `tauri-plugin-autostart` | **2.7.0** | — | Launch at login (Windows registry, macOS LaunchAgent/AppleScript, Linux XDG `.desktop`) | https://crates.io/crates/tauri-plugin-autostart |
| `tauri-plugin-notification` | **2.8.1** | — (optional `win7-notifications`) | Native OS notifications | https://crates.io/crates/tauri-plugin-notification |
| `chrono` | **0.4.46** | `clock`, `std` (no default features) | Local time, schedule windows, formatting | https://crates.io/crates/chrono |
| `parking_lot` | **0.13.0** | — | Small fast mutexes for shared state | https://crates.io/crates/parking_lot |
| `crossbeam-channel` | **0.5.17** | — | Engine thread messaging (`recv_timeout`) | https://crates.io/crates/crossbeam-channel |
| `dirs` | **7.0.0** | — | Config directory (`config_dir()`) — `directories` 6.0.0 is the alternative | https://crates.io/crates/dirs |
| `log` | **0.4.35** | — | Logging facade (`tracing` 0.1.45 is the alternative) | https://crates.io/crates/log |
| `anyhow` | **1.0.105** | — | App-level error handling | https://crates.io/crates/anyhow |
| `thiserror` | **2.0.21** | — | Typed errors in platform modules | https://crates.io/crates/thiserror |
| `tokio` | **1.55.0** | `rt`, `time`, `sync` (only if you prefer async over the thread engine) | Tauri already ships an async runtime; not required | https://crates.io/crates/tokio |

Optional Tauri plugins (verified latest versions, add only if needed): `tauri-plugin-opener` **2.7.3** (open docs/URLs), `tauri-plugin-global-shortcut` **2.4.1** (e.g. "take a break now" hotkey), `tauri-plugin-window-state` **2.5.1**, `tauri-plugin-log` **2.10.2**, `tauri-plugin-process` **2.4.0**, `tauri-plugin-os` **2.4.0**, `tauri-plugin-fs` **2.8.0**, `tauri-plugin-dialog` **2.9.0**, `tauri-plugin-positioner` **2.4.0** (tray-relative positioning), `tauri-plugin-deep-link` **2.6.3**. URLs follow `https://crates.io/crates/<name>`.

### 1.2 Tray icon rendering (optional)

Tauri's `tray-icon` feature pulls `tray-icon` **0.28.0** transitively (do not depend on it directly unless you bypass Tauri's re-export). For a live countdown on Windows you must draw an RGBA icon yourself:

| Crate | Version | Features | Purpose | URL |
|---|---|---|---|---|
| `image` | **0.25.10** | `png` (default) | Load/decode icon assets if not using `tauri::image::Image::from_path` | https://crates.io/crates/image |
| `png` | **0.18.1** | — | Minimal PNG encode/decode if you want a lean dependency | https://crates.io/crates/png |
| `fontdue` | **0.9.5** | — | Rasterize digits (`20:00`) into the tray RGBA buffer; `ab_glyph` **0.2.33** is the alternative | https://crates.io/crates/fontdue |
| `tiny-skia` | **0.12.0** | — | 2D vector drawing into a pixmap if the tray icon gets elaborate | https://crates.io/crates/tiny-skia |
| `resvg` / `usvg` | **0.51.0** | — | SVG → RGBA if you author the tray icon as SVG | https://crates.io/crates/resvg |
| `rodio` | **0.23.0** | — | Native break chime; usually unnecessary — the overlay webview can play a sound with Web Audio | https://crates.io/crates/rodio |

### 1.3 Per-OS detection crates

**Cross-platform idle time (recommended):**

| Crate | Version | Features | Purpose | URL |
|---|---|---|---|---|
| `system-idle-time` | **1.0.4** (2025-11-30) | default = `["x11", "wayland"]` | `get_idle_time() -> Result<Duration, _>`; Windows `GetLastInputInfo`, macOS CoreFoundation, Linux X11 (`x11rb`) + Wayland DBus (`zbus`) | https://crates.io/crates/system-idle-time |
| `user-idle3` | 0.7.3 (2026-05-20) | default `["x11"]` | Alternative fork of `user-idle`; unmaintained upstream `user-idle` is 0.6.0 (2023) | https://crates.io/crates/user-idle3 |
| `tauri-plugin-idlemonitor` | 0.2.5 (2026-12-11) | — | Tauri v2 plugin for lock/unlock + idle; young, not vetted | https://crates.io/crates/tauri-plugin-idlemonitor |
| `rightkit-presence` | 0.1.2 (2026-11-25) | — | Fullscreen/meeting presence heuristics (non-Tauri); young, not vetted | https://crates.io/crates/rightkit-presence |

**Windows** (`#[cfg(windows)]`):

| Crate | Version | Features | Purpose | URL |
|---|---|---|---|---|
| `windows-sys` | **0.101.0** | `Win32_Foundation`, `Win32_UI_Input_KeyboardAndMouse`, `Win32_UI_Shell`, `Win32_System_SystemInformation` | Raw Win32: `GetLastInputInfo`, `GetTickCount64`, `SHQueryUserNotificationState` | https://crates.io/crates/windows-sys |
| `windows` | **0.101.0** | same feature names (plus `Win32_System_Registry` if you skip `winreg`) | Richer WinRT/COM bindings if ever needed; docs.rs builds for Windows only | https://crates.io/crates/windows |
| `winreg` | **0.56.0** | — | Ergonomic registry access for `CapabilityAccessManager\ConsentStore` camera/mic state | https://crates.io/crates/winreg |

**macOS** (`#[cfg(target_os = "macos")]`):

| Crate | Version | Features | Purpose | URL |
|---|---|---|---|---|
| `objc2-core-graphics` | **0.3.2** | — | `CGEventSourceSecondsSinceLastEventType` (idle), `CGWindowListCopyWindowInfo`, `CGDisplayBounds`, `CGGetActiveDisplayList` | https://crates.io/crates/objc2-core-graphics |
| `objc2-core-foundation` | **0.3.2** | — | `CFArray`, `CFDictionary`, `CFNumber`, `CFString`, `CFRetained`, `CGRect` | https://crates.io/crates/objc2-core-foundation |
| `objc2-foundation` | **0.3.2** | — | `NSArray`/`NSDictionary` bridging if needed (`objc2` 0.6.5 is the core dependency) | https://crates.io/crates/objc2-foundation |
| `objc2-app-kit` | **0.3.2** | — | `NSWorkspace`, `NSRunningApplication`, `NSApplication` if you go beyond CG APIs | https://crates.io/crates/objc2-app-kit |
| `coreaudio-sys` | **0.2.18** | — | Raw CoreAudio: `AudioObjectGetPropertyData`, `kAudioDevicePropertyDeviceIsRunningSomewhere` | https://crates.io/crates/coreaudio-sys |
| `core-foundation` / `core-graphics` | 0.10.1 / 0.25.0 | — | Non-objc2 alternatives; `core-graphics` 0.25's `window` module is now minimal, so prefer `objc2-core-graphics` | https://crates.io/crates/core-foundation · https://crates.io/crates/core-graphics |
| `coreaudio-rs` | 0.14.2 | — | Friendlier CoreAudio wrapper (docs.rs build is sparse; `coreaudio-sys` is the safer bet) | https://crates.io/crates/coreaudio-rs |

**Linux** (`#[cfg(target_os = "linux")]`):

| Crate | Version | Features | Purpose | URL |
|---|---|---|---|---|
| `x11rb` | **0.14.0** | default (pure Rust, no `libXss` link needed) | X11 idle via `screensaver_query_info` (`ms_since_user_input`), EWMH fullscreen check | https://crates.io/crates/x11rb |
| `zbus` | **6.8.0** | default (blocking API) | Wayland idle via GNOME `org.gnome.Mutter.IdleMonitor.GetIdletime` | https://crates.io/crates/zbus |
| `libc` | 0.2.192 | — | Only if you drop to raw syscalls/stat | https://crates.io/crates/libc |

> `x11` 2.21.0 / `gtk` 0.19.0 / `glib` 0.22.11 / `cairo-rs` 0.22.11 exist but are **not** needed: `x11rb` speaks the X protocol directly, and Tauri already links GTK3 through `wry` on Linux.

### 1.4 `Cargo.toml` for `src-tauri/`

```toml
[package]
name = "saveeye"
version = "0.1.0"
description = "Eye-break reminders for Windows, macOS and Linux"
edition = "2021"
rust-version = "1.94"          # tauri 2.13.1 declares 1.92; Tauri plugin docs recommend 1.94

[lib]
name = "saveeye_lib"
crate-type = ["staticlib", "cdylib", "rlib"]

[build-dependencies]
tauri-build = { version = "2.8.1", features = [] }

[features]
# The Tauri CLI injects `custom-protocol` for release builds; a plain
# `cargo build` / `cargo build --release` does NOT. Because SaveEye serves a
# static `../ui` folder (no dev server), enable it by default.
default = ["custom-protocol"]
custom-protocol = ["tauri/custom-protocol"]

[dependencies]
tauri = { version = "2.13.1", features = ["tray-icon", "image-png"] }
serde = { version = "1.0.230", features = ["derive"] }
serde_json = "1.0.157"
tauri-plugin-single-instance = "2.5.5"
tauri-plugin-autostart = "2.7.0"
tauri-plugin-notification = "2.8.1"
chrono = { version = "0.4.46", default-features = false, features = ["clock", "std"] }
log = "0.4.35"
parking_lot = "0.13.0"
crossbeam-channel = "0.5.17"
dirs = "7.0.0"
thiserror = "2.0.21"
anyhow = "1.0.105"
# Optional, only if you prefer the crate over hand-rolled idle code (§3.5):
# system-idle-time = "1.0.4"

[target.'cfg(windows)'.dependencies]
windows-sys = { version = "0.101.0", features = [
  "Win32_Foundation",
  "Win32_UI_Input_KeyboardAndMouse",
  "Win32_UI_Shell",
  "Win32_System_SystemInformation",
] }
winreg = "0.56.0"

[target.'cfg(target_os = "macos")'.dependencies]
objc2-core-graphics = "0.3.2"
objc2-core-foundation = "0.3.2"
coreaudio-sys = "0.2.18"

[target.'cfg(target_os = "linux")'.dependencies]
x11rb = "0.14.0"
zbus = "6.8.0"

[profile.release]
codegen-units = 1
lto = true
opt-level = "s"
panic = "abort"
strip = true
```

**Feature notes (verified against crates.io metadata for `tauri 2.13.1`):**

- Default features already include `wry`, `compression`, `common-controls-v6`, `dynamic-acl`, `x11`, `dbus` — do **not** set `default-features = false` unless you re-add them.
- `tray-icon` → `dep:tray-icon` (pulls `tray-icon` 0.28.0 / `muda` 0.22.3).
- `image-png` → `image/png`; needed for `Image::from_path` / `from_bytes` on PNG assets. Add `image-ico` for `.ico` decoding.
- `custom-protocol`: without it, `tauri-build` sets `is_dev()` true and `cargo build --release` will not embed `frontendDist`.
- `macos-private-api` still exists in 2.13.1 but is a no-op since 2.12.1; omit it.
- `linux-ksni` → `tray-icon?/ksni`: alternative Linux tray backend (StatusNotifierItem over DBus) when libayatana-appindicator is unavailable; tooltips work with it.
- `devtools` enables WebView devtools in release builds; keep it off for release.
- `tauri-plugin-autostart 2.7.0` has no cargo features. `tauri-plugin-notification 2.8.1` features: `win7-notifications`, `windows-version`, `windows7-compat`. `tauri-plugin-single-instance 2.5.5` features: `deep-link`, `semver`.

---

## 2. Tauri 2 how-to (code-heavy)

Verified against `tauri 2.13.1` docs.rs pages (links inline). Signatures cited here are the real ones for 2.13.1.

### 2.1 Project layout

```text
saveeye/
├─ ui/                          # static frontend — frontendDist points here
│  ├─ index.html                # main window (status, settings)
│  ├─ overlay.html              # full-screen break overlay (one per monitor)
│  └─ app.js / overlay.js / style.css
└─ src-tauri/
   ├─ Cargo.toml
   ├─ build.rs
   ├─ tauri.conf.json
   ├─ capabilities/
   │  └─ default.json
   ├─ icons/                    # 32x32.png, 128x128.png, 128x128@2x.png, icon.icns, icon.ico
   └─ src/
      ├─ main.rs                # thin: saveeye_lib::run()
      ├─ lib.rs                 # Builder wiring, tray, commands, engine
      └─ platform/              # win.rs, macos.rs, linux.rs (see §3)
```

`tauri.conf.json` `frontendDist` is resolved **relative to `src-tauri/`**, so `"../ui"` is correct. Tauri embeds the whole directory recursively at compile time and looks for `index.html` at its root.

### 2.2 Minimal `tauri.conf.json`

Schema: https://schema.tauri.app/config/2 · Config reference: https://v2.tauri.app/reference/config/

```json
{
  "$schema": "https://schema.tauri.app/config/2",
  "productName": "SaveEye",
  "version": "0.1.0",
  "identifier": "com.saveeye.app",
  "build": {
    "frontendDist": "../ui"
  },
  "app": {
    "withGlobalTauri": true,
    "windows": [
      {
        "label": "main",
        "title": "SaveEye",
        "width": 420,
        "height": 560,
        "resizable": false,
        "visible": false,
        "skipTaskbar": true,
        "center": true
      }
    ],
    "security": {
      "csp": "default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; media-src 'self' data:"
    }
  },
  "bundle": {
    "active": true,
    "targets": "all",
    "icon": [
      "icons/32x32.png",
      "icons/128x128.png",
      "icons/128x128@2x.png",
      "icons/icon.icns",
      "icons/icon.ico"
    ]
  }
}
```

Notes:

- `app.withGlobalTauri: true` exposes `window.__TAURI__` (`core.invoke`, `event.listen`, …) without any npm/@tauri-apps/api package. Requires no extra feature flag.
- `app.windows[0].visible: false` starts the app tray-only; show it from the tray menu. (`skipTaskbar: true` keeps it off the Windows taskbar while visible; on macOS it has no effect on the Dock icon — see §2.9.)
- `app.security.csp`: Tauri automatically adds nonces/hashes for its own injected scripts; the policy above allows inline styles and data URLs for the overlay. For a quick prototype you can set `"csp": null` and tighten later.
- Overlay windows are **not** declared here — they are created in Rust (§2.6) because they depend on the monitors attached at break time.
- `bundle.icon` paths must exist at compile time; `tauri-build` on Windows picks the `.ico` from this list to embed as the executable icon.
- Do **not** add `"macOSPrivateApi": true` for Tauri ≥ 2.12.1 (it is a documented no-op). Keep `"macOSPrivateApi": true` + `tauri` feature `macos-private-api` only if you pin Tauri ≤ 2.12.0.

### 2.3 Capabilities: `src-tauri/capabilities/default.json`

Files in `src-tauri/capabilities/*.json` are picked up automatically. Capabilities match **window labels** (not titles) and labels support glob patterns; custom `#[tauri::command]` commands are allowed to all windows by default unless restricted with `tauri_build::Attributes::app_manifest(...)`. Plugin/core commands (autostart, notification, window ops called from JS) require explicit permissions.

```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "description": "SaveEye main, settings and break-overlay windows",
  "windows": ["main", "settings", "overlay-*"],
  "permissions": [
    "core:default",
    "core:window:allow-show",
    "core:window:allow-hide",
    "core:window:allow-close",
    "core:window:allow-minimize",
    "core:window:allow-toggle-maximize",
    "core:window:allow-start-dragging",
    "core:window:allow-set-focus",
    "core:window:allow-set-always-on-top",
    "autostart:default",
    "notification:default"
  ]
}
```

- `core:default` bundles `core:app:default`, `core:event:default`, `core:image:default`, `core:menu:default`, `core:path:default`, `core:resources:default`, `core:tray:default`, `core:webview:default`, `core:window:default`. `core:window:default` only contains read-only getters — **show/hide/set-focus/close need the explicit `allow-*` entries above**.
- `autostart:default` = `allow-enable`, `allow-disable`, `allow-is-enabled`; `notification:default` includes `allow-notify`, `allow-is-permission-granted`, `allow-request-permission`, `allow-register-listener`, etc.
- `single-instance` has no JS API, so it needs **no** capability entry.
- The `$schema` file is generated on first `cargo build` into `src-tauri/gen/schemas/`; it is safe to commit or ignore.

Reference: https://v2.tauri.app/security/capabilities/

### 2.4 `build.rs`, `main.rs`, and Builder wiring

`src-tauri/build.rs`:

```rust
fn main() {
    tauri_build::build();
}
```

`tauri_build::build()` reads `tauri.conf.json`, embeds the Windows manifest/icon, sets cfg aliases `dev`, `desktop`, `mobile`, and exposes `DEP_TAURI_DEV` (true when `tauri` was compiled **without** `custom-protocol`).

`src-tauri/src/main.rs`:

```rust
// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    saveeye_lib::run();
}
```

`src-tauri/src/lib.rs` (wiring; pieces are defined in §2.5–§2.11):

```rust
use tauri::{Manager, WindowEvent};

mod engine;
mod platform;

use engine::{AppState, EngineMsg};

pub fn run() {
    let (tx, rx) = crossbeam_channel::unbounded::<EngineMsg>();
    let state = AppState::new(tx);

    tauri::Builder::default()
        // single-instance MUST be the first plugin registered
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_notification::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            engine::get_status,
            engine::pause,
            engine::resume,
            engine::snooze,
            engine::break_now,
            engine::skip_break,
            engine::set_autostart,
        ])
        .setup(move |app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            build_tray(app.handle())?;
            engine::spawn(app.handle().clone(), rx);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                // Keep running in the tray: hide instead of exiting.
                if window.label() == "main" || window.label().starts_with("overlay-") {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running SaveEye");
}

fn show_main(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.set_focus();
    }
}

fn toggle_main(app: &tauri::AppHandle) {
    let Some(win) = app.get_webview_window("main") else { return };
    if win.is_visible().unwrap_or(false) {
        let _ = win.hide();
    } else {
        let _ = win.show();
        let _ = win.set_focus();
    }
}
```

Verified signatures used above (docs.rs/tauri/2.13.1):

- `Builder::plugin`, `Builder::manage`, `Builder::invoke_handler`, `Builder::setup(FnOnce(&mut App<R>) -> Result<(), Box<dyn Error>>)`, `Builder::on_window_event(Fn(&Window<R>, &WindowEvent))`, `Builder::run(Context<R>)`.
- `tauri_plugin_single_instance::init<R, F: FnMut(&AppHandle<R>, Vec<String>, String) + Send + Sync + 'static>(f: F) -> TauriPlugin<R>` — https://docs.rs/tauri-plugin-single-instance/2.5.5/tauri_plugin_single_instance/fn.init.html
- `tauri_plugin_autostart::init<R>(macos_launcher: MacosLauncher, args: Option<Vec<&'static str>>) -> TauriPlugin<R>` — https://docs.rs/tauri-plugin-autostart/2.7.0/tauri_plugin_autostart/fn.init.html. `MacosLauncher` is `{ LaunchAgent, AppleScript }`. The 2.7.0 builder form also exists: `tauri_plugin_autostart::Builder::new().arg("--minimized").build::<R>()`.
- `tauri_plugin_notification::init()` — https://v2.tauri.app/plugin/notification/
- `tauri::Builder::on_window_event` fires for every window; `WindowEvent::CloseRequested { api, .. }` carries `api: CloseRequestApi` with `api.prevent_close()`.
- `Manager::get_webview_window(&self, label: &str) -> Option<WebviewWindow<R>>`, `AppHandle::tray_by_id`, `AppHandle::available_monitors`, `AppHandle::run_on_main_thread`, `AppHandle::exit`.

### 2.5 Tray icon, menu, and live countdown

Tray APIs (docs.rs): https://docs.rs/tauri/2.13.1/tauri/tray/struct.TrayIconBuilder.html · https://docs.rs/tauri/2.13.1/tauri/tray/struct.TrayIcon.html · guide: https://v2.tauri.app/learn/system-tray/

`TrayIconBuilder` methods verified in 2.13.1: `new()`, `with_id(id)`, `icon(Image)`, `icon_templated(Image)`, `native_icon(NativeIcon)`, `menu(&menu)`, `tooltip(s)`, `title(s)`, `show_menu_on_left_click(bool)`, `show_menu_on_right_click(bool)`, `on_menu_event(fn(&AppHandle<R>, MenuEvent))`, `on_tray_icon_event(fn(&TrayIcon<R>, TrayIconEvent))`, `build(manager) -> Result<TrayIcon<R>>`. `icon_as_template(bool)` and `menu_on_left_click(bool)` are **deprecated** in 2.13 — use `icon_templated` / `show_menu_on_left_click`.

```rust
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};

pub fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open SaveEye", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", "Pause reminders", true, None::<&str>)?;
    let break_now = MenuItem::with_id(app, "break_now", "Take a break now", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings…", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit SaveEye", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;

    let menu = Menu::with_items(app, &[&open, &pause, &break_now, &settings, &sep, &quit])?;

    TrayIconBuilder::with_id("saveeye-tray")
        .icon(app.default_window_icon().cloned().expect("bundled window icon"))
        .menu(&menu)
        .tooltip("SaveEye — next break in 20:00")
        .show_menu_on_left_click(false) // left click toggles window; right click opens menu
        .on_menu_event(|app, event| {
            let state = app.state::<crate::engine::AppState>();
            match event.id.as_ref() {
                "open" | "settings" => crate::show_main(app),
                "pause" => { let _ = state.tx.send(crate::engine::EngineMsg::TogglePause); }
                "break_now" => { let _ = state.tx.send(crate::engine::EngineMsg::BreakNow); }
                "quit" => app.exit(0),
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                crate::toggle_main(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}
```

Menu API verified: `MenuItem::with_id<M, I, T, A>(manager, id, text, enabled: bool, accelerator: Option<A>)`, `Menu::with_items<M>(manager, &[&dyn IsMenuItem<R>])`, `PredefinedMenuItem::separator(manager)`, `MenuItem::set_text`, `MenuItem::set_enabled`, `Menu::get(id) -> Option<MenuItemKind<R>>` (use the latter two to flip the "Pause"/"Resume" label). `TrayIconEvent` variants: `Click { id, position, rect, button, button_state }`, `DoubleClick { .. }`, `Enter/Move/Leave { .. }`; `MouseButton::{Left, Right, Middle}`, `MouseButtonState::{Up, Down}`.

**Per-OS tray behaviour (from docs.rs platform notes):**

| Capability | Windows | macOS | Linux (appindicator) |
|---|---|---|---|
| `set_title` text next to icon | ❌ unsupported | ✅ menu bar text | ⚠️ only shown with icon; tooltips need `linux-ksni` |
| `set_tooltip` | ✅ (short string) | ✅ | ❌ unless `linux-ksni` feature |
| `set_icon` (RGBA `Image`) | ✅ — this is how you show a countdown | ✅ | ✅ |
| left/right click events | ✅ | ✅ | ❌ not emitted; menu only |
| menu | ✅ | ✅ | ✅ **must** set a menu (empty `Menu` is enough); once set it cannot be removed/replaced, only its items mutated |
| template icon (dark/light) | n/a | `icon_templated(Image)` / `iconIsTemplate` | n/a |

**Live countdown on the tray icon.** `TrayIcon::set_title` is a no-op on Windows, so render the remaining time into an RGBA icon and call `set_icon` at ≤ 1 Hz. `tauri::image::Image::new_owned(rgba: Vec<u8>, width, height)` is a `const fn` (RGBA8, row-major, non-premultiplied). A self-contained ring gauge (no font crate needed); swap in `fontdue`/`ab_glyph` digits if you want `20:00` drawn in the icon:

```rust
use tauri::image::Image;

/// 32x32 tray icon: a ring whose lit fraction is `remaining / total`.
/// Blue = working, green = break, grey = paused.
pub fn render_tray_icon(remaining: u64, total: u64, in_break: bool, paused: bool) -> Image<'static> {
    const S: u32 = 32;
    let mut rgba = vec![0u8; (S * S * 4) as usize];
    let frac = if total == 0 { 0.0 } else { (remaining as f32 / total as f32).clamp(0.0, 1.0) };
    let fg: [u8; 4] = if paused {
        [130, 130, 130, 255]
    } else if in_break {
        [46, 204, 113, 255]
    } else {
        [52, 152, 219, 255]
    };
    let bg: [u8; 4] = [70, 70, 70, 170];
    let (cx, cy, r_out, r_in) = (15.5f32, 15.5f32, 14.0f32, 9.5f32);

    for y in 0..S {
        for x in 0..S {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let d = (dx * dx + dy * dy).sqrt();
            if d > r_out || d < r_in {
                continue;
            }
            // angle starting at 12 o'clock, clockwise, in [0, TAU)
            let mut a = dx.atan2(-dy);
            if a < 0.0 {
                a += std::f32::consts::TAU;
            }
            let lit = a / std::f32::consts::TAU <= frac;
            let c = if lit { fg } else { bg };
            let i = ((y * S + x) * 4) as usize;
            rgba[i..i + 4].copy_from_slice(&c);
        }
    }
    Image::new_owned(rgba, S, S)
}
```

Pushing the update (called from the engine thread — tray APIs must run on the main thread):

```rust
pub fn update_tray(app: &tauri::AppHandle, remaining: u64, total: u64, in_break: bool, paused: bool) {
    let app = app.clone();
    let _ = app.clone().run_on_main_thread(move || {
        let Some(tray) = app.tray_by_id("saveeye-tray") else { return };
        let mmss = format!("{:02}:{:02}", remaining / 60, remaining % 60);
        let label = if paused { "paused".to_string() } else { mmss };
        let _ = tray.set_tooltip(Some(format!(
            "SaveEye — {} ({})",
            if in_break { "break" } else { "next break" },
            label
        )));
        let _ = tray.set_icon(Some(render_tray_icon(remaining, total, in_break, paused)));
        // macOS: show the countdown as menu-bar text next to the icon.
        #[cfg(target_os = "macos")]
        let _ = tray.set_title(Some(label));
    });
}
```

Tray icons are owned by Tauri's manager once built; `app.tray_by_id("saveeye-tray")` retrieves the handle later (verified signature: `tray_by_id<'a, I: ?Sized>(&self, id: &'a I) -> Option<TrayIcon<R>> where TrayIconId: PartialEq<&'a I>`, so `tray_by_id("saveeye-tray")` compiles).

### 2.6 Per-monitor overlay windows

`Monitor` (https://docs.rs/tauri/2.13.1/tauri/window/struct.Monitor.html): `name() -> Option<&String>`, `size() -> &PhysicalSize<u32>`, `position() -> &PhysicalPosition<i32>`, `work_area() -> &PhysicalRect<i32, u32>`, `scale_factor() -> f64`.

`WebviewWindowBuilder::position(x: f64, y: f64)` and `inner_size(w, h)` take **logical** units, while `Monitor` returns **physical** pixels. To avoid mixed-DPI math, build the window at 1×1 and then apply the monitor's physical position/size via `set_position` / `set_size` (both accept `Into<Position>` / `Into<Size>`, implemented for `PhysicalPosition<i32>` / `PhysicalSize<u32>`).

```rust
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub fn show_overlays(app: &AppHandle) -> tauri::Result<()> {
    let monitors = app.available_monitors()?;
    for (i, monitor) in monitors.iter().enumerate() {
        let label = format!("overlay-{i}");
        if let Some(win) = app.get_webview_window(&label) {
            let _ = win.set_position(*monitor.position());
            let _ = win.set_size(*monitor.size());
            let _ = win.set_always_on_top(true);
            let _ = win.show();
            continue;
        }

        let win = WebviewWindowBuilder::new(
            app,
            label.as_str(),
            WebviewUrl::App("overlay.html".into()),
        )
        .title("SaveEye — break time")
        .decorations(false)
        .transparent(true)          // CSS: html, body { background: transparent }
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .closable(false)            // hide/destroy from code; user cannot Alt+F4 it
        .shadow(false)
        .focused(false)             // do not steal keyboard focus from the user's app
        .visible_on_all_workspaces(true)
        .inner_size(1.0, 1.0)
        .build()?;

        win.set_position(*monitor.position())?;
        win.set_size(*monitor.size())?;
        win.show()?;
    }

    // Remove stale overlays if a monitor was unplugged.
    for (label, win) in app.webview_windows() {
        if let Some(idx) = label.strip_prefix("overlay-").and_then(|s| s.parse::<usize>().ok()) {
            if idx >= monitors.len() {
                let _ = win.destroy();
            }
        }
    }
    Ok(())
}

pub fn hide_overlays(app: &AppHandle) {
    for (label, win) in app.webview_windows() {
        if label.starts_with("overlay-") {
            let _ = win.hide();
        }
    }
}
```

Verified `WebviewWindowBuilder` methods used: `new(manager, label, WebviewUrl)`, `from_config(manager, &WindowConfig)`, `title`, `decorations`, `transparent`, `always_on_top`, `skip_taskbar`, `resizable`, `maximizable`, `minimizable`, `closable`, `shadow`, `focused`, `focusable`, `visible_on_all_workspaces`, `accept_first_mouse`, `inner_size`, `position`, `build`. Verified `WebviewWindow` methods: `show`, `hide`, `close`, `destroy`, `set_position`, `set_size`, `set_focus`, `set_focusable`, `set_always_on_top`, `set_skip_taskbar`, `set_visible_on_all_workspaces`, `set_ignore_cursor_events`, `set_fullscreen`, `set_fullscreen_on_monitor`, `on_window_event`, `current_monitor`, `available_monitors`.

- `WebviewUrl::App(PathBuf)` resolves against the embedded `frontendDist` (`"overlay.html"` → `ui/overlay.html`).
- Labels `overlay-0`, `overlay-1`, … are matched by the capability's `"overlay-*"` glob.
- **Click-through variant**: if the overlay should be purely decorative (no buttons), call `win.set_ignore_cursor_events(true)` (macOS/Windows) so clicks pass to the app underneath.
- **Interactive variant** (Skip / Snooze buttons on the overlay): keep `focused(false)` so it does not steal focus on creation, but if you need clicks/keyboard reliably on macOS, leave `focusable` at its default (`true`) and call `set_focusable(true)` when showing; `focusable(false)` on macOS can prevent the window from becoming key, which breaks buttons.
- **Fullscreen apps**: on Windows, `always_on_top` does not paint over exclusive-fullscreen D3D games; on macOS, fullscreen apps live in separate Spaces and the overlay may not cover them even with `visible_on_all_workspaces(true)`. On Wayland, `always_on_top` is not honored by GNOME/Mutter for regular clients. Treat the overlay as best-effort over fullscreen content and use a tray notification/sound as backup.
- Overlay HTML/CSS skeleton (`ui/overlay.html`):

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>SaveEye</title>
  <style>
    html, body { margin: 0; height: 100%; background: rgba(10, 14, 20, 0.82); color: #fff;
      font-family: system-ui, sans-serif; overflow: hidden; user-select: none; }
    .wrap { height: 100%; display: flex; flex-direction: column; align-items: center;
      justify-content: center; gap: 1.5rem; text-align: center; }
    .count { font-size: clamp(48px, 12vw, 160px); font-variant-numeric: tabular-nums; font-weight: 700; }
    button { font: inherit; padding: .6rem 1.2rem; border-radius: 999px; border: 0;
      background: #3498db; color: #fff; cursor: pointer; }
  </style>
</head>
<body>
  <div class="wrap">
    <div>Look 20 feet away for 20 seconds</div>
    <div class="count" id="count">20</div>
    <button id="skip">Skip break</button>
  </div>
  <script src="overlay.js"></script>
</body>
</html>
```

### 2.7 Prevent close / stay in tray

Two places to intercept closing:

```rust
// (a) Global, on the Builder — covers every window, including dynamically created ones.
.on_window_event(|window, event| {
    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
        if window.label() == "main" || window.label().starts_with("overlay-") {
            api.prevent_close();
            let _ = window.hide();
        }
    }
})
```

```rust
// (b) Per-window — useful if only specific windows should hide-to-tray.
let win = app.get_webview_window("main").unwrap();
win.on_window_event(|event| {
    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
        api.prevent_close();
        let _ = win_ref.hide(); // clone the WebviewWindow handle into the closure
    }
});
```

`WindowEvent` variants in 2.13.1: `Resized(PhysicalSize<u32>)`, `Moved(PhysicalPosition<i32>)`, `CloseRequested { api }` (`#[non_exhaustive]`, so match with `..`), `Destroyed`, `Focused(bool)`, `ScaleFactorChanged { .. }` (`#[non_exhaustive]`), `DragDrop(DragDropEvent)`, `ThemeChanged(Theme)`. `CloseRequestApi::prevent_close(&self)` — https://docs.rs/tauri/2.13.1/tauri/struct.CloseRequestApi.html

To make **Cmd+Q / Alt+F4 / "Quit"** still exit while window-close hides, quit via `app.exit(0)` from the tray menu. If you want Cmd+Q to hide instead of quit on macOS, handle `RunEvent::ExitRequested { api, .. }` and call `api.prevent_exit()` in a custom `.run(...)` callback instead of `.run(context)`.

### 2.8 Commands + events (Rust ↔ vanilla JS)

Rust side (`src-tauri/src/engine.rs`):

```rust
use parking_lot::Mutex;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Clone, Serialize)]
pub struct Snapshot {
    pub phase: &'static str,      // "work" | "break" | "paused"
    pub remaining_secs: u64,
    pub paused: bool,
}

pub enum EngineMsg { TogglePause, Pause, Resume, Snooze(u32), BreakNow, SkipBreak, Reload }

pub struct AppState {
    pub snapshot: Mutex<Snapshot>,
    pub tx: crossbeam_channel::Sender<EngineMsg>,
}

impl AppState {
    pub fn new(tx: crossbeam_channel::Sender<EngineMsg>) -> Self {
        Self {
            snapshot: Mutex::new(Snapshot { phase: "work", remaining_secs: 20 * 60, paused: false }),
            tx,
        }
    }
}

#[tauri::command]
pub fn get_status(state: State<'_, AppState>) -> Snapshot {
    state.snapshot.lock().clone()
}

#[tauri::command]
pub fn pause(state: State<'_, AppState>) { let _ = state.tx.send(EngineMsg::Pause); }

#[tauri::command]
pub fn resume(state: State<'_, AppState>) { let _ = state.tx.send(EngineMsg::Resume); }

#[tauri::command]
pub fn snooze(state: State<'_, AppState>, minutes: u32) { let _ = state.tx.send(EngineMsg::Snooze(minutes)); }

#[tauri::command]
pub fn break_now(state: State<'_, AppState>) { let _ = state.tx.send(EngineMsg::BreakNow); }

#[tauri::command]
pub fn skip_break(state: State<'_, AppState>) { let _ = state.tx.send(EngineMsg::SkipBreak); }

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;
    let mgr = app.autolaunch();
    if enabled { mgr.enable() } else { mgr.disable() }.map_err(|e| e.to_string())
}

/// Push a snapshot to every window and update the tray.
pub fn publish(app: &AppHandle, snap: Snapshot, total_secs: u64) {
    if let Some(state) = app.try_state::<AppState>() {
        *state.snapshot.lock() = snap.clone();
    }
    let _ = app.emit("timer://tick", snap.clone());          // Emitter::emit -> all windows
    // let _ = app.emit_to("main", "timer://tick", snap);     // or target one label
    crate::update_tray(app, snap.remaining_secs, total_secs, snap.phase == "break", snap.paused);
}
```

Verified: `Emitter::emit<S: Serialize + Clone>(&self, event: &str, payload: S) -> Result<()>`, `emit_to<I: Into<EventTarget>, S: Serialize + Clone>(&self, target: I, event: &str, payload: S) -> Result<()>`, `Manager::state::<T>()`, `try_state::<T>()`, `Listener::listen(event, Fn(Event) + Send + 'static)`. Custom commands are registered with `tauri::generate_handler![...]` and allowed by default (no capability entry needed). Rust command args named `minutes` arrive as `{ minutes: 5 }` from JS.

Frontend (`ui/app.js`), using the global API enabled by `withGlobalTauri`:

```js
(async () => {
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;

  const phaseEl = document.getElementById("phase");
  const clockEl = document.getElementById("clock");

  function render(s) {
    phaseEl.textContent = s.paused ? "Paused" : s.phase === "break" ? "Break time" : "Next break";
    const m = Math.floor(s.remaining_secs / 60);
    const sec = String(s.remaining_secs % 60).padStart(2, "0");
    clockEl.textContent = `${m}:${sec}`;
  }

  render(await invoke("get_status"));                 // pull current state once
  await listen("timer://tick", (event) => render(event.payload)); // push every second

  document.getElementById("snooze")?.addEventListener("click", () => invoke("snooze", { minutes: 5 }));
  document.getElementById("skip")?.addEventListener("click", () => invoke("skip_break"));
  document.getElementById("pause")?.addEventListener("click", () => invoke("pause"));
  document.getElementById("resume")?.addEventListener("click", () => invoke("resume"));
  document.getElementById("break-now")?.addEventListener("click", () => invoke("break_now"));
  document.getElementById("autostart")?.addEventListener("change", (e) => {
    invoke("set_autostart", { enabled: e.target.checked }).catch(console.error);
  });
})();
```

`ui/overlay.js` (each overlay listens for the break countdown and skip):

```js
(async () => {
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;
  const count = document.getElementById("count");

  const render = (s) => { count.textContent = s.phase === "break" ? String(s.remaining_secs) : ""; };
  render(await invoke("get_status"));
  await listen("timer://tick", (e) => render(e.payload));

  document.getElementById("skip")?.addEventListener("click", () => invoke("skip_break"));
})();
```

### 2.9 macOS transparency, vibrancy, and Dock icon

- **Transparency**: set `.transparent(true)` (or `"transparent": true`) on the window **and** make the page background transparent in CSS: `html, body { background: transparent; }`. On macOS, Tauri 2.13.1 supports transparent windows out of the box.
- **Private API flag**: since **Tauri 2.12.1** (`macOSPrivateApi` is documented in the config schema as: *"Enables the transparent background API and sets the `fullScreenEnabled` preference to `true`. No-op in Tauri 2.12.1+ because the APIs are always enabled now."* — https://schema.tauri.app/config/2), you do **not** need `"macOSPrivateApi": true` or the `macos-private-api` cargo feature. For Tauri ≤ 2.12.0 you need both. Keeping both on 2.13.1 is harmless (no-op) and keeps the config portable to older pins.
- **Vibrancy / window effects** (`windowEffects` in config or `WebviewWindowBuilder::effects`) also require `transparent: true`; see https://v2.tauri.app/learn/window-customization/.
- **Tray-only app (no Dock icon)**: in `setup`, `#[cfg(target_os = "macos")] app.set_activation_policy(tauri::ActivationPolicy::Accessory);` (`ActivationPolicy::{Regular, Accessory, Prohibited}` — https://docs.rs/tauri/2.13.1/x86_64-apple-darwin/tauri/enum.ActivationPolicy.html). **Pitfall**: with `Accessory`, windows may not become "key" windows, so buttons/text fields in the main/settings window can stop receiving input (see Tauri discussion #6038 and issue #9244). Test it; if settings need interaction, switch to `Regular` while the settings window is visible (`app.set_activation_policy(ActivationPolicy::Regular)`), or keep `Regular` and accept the Dock icon.
- **macOS tray icon**: provide a monochrome template image via `.icon_templated(image)` (or `app.trayIcon.iconIsTemplate: true` in config) so macOS inverts it for light/dark menu bars. `icon_as_template(bool)` on the builder is deprecated in 2.13.

### 2.10 Autostart, notifications, single-instance

```rust
// Autostart (tauri-plugin-autostart 2.7.0)
use tauri_plugin_autostart::ManagerExt;
// in setup / a command:
app.autolaunch().enable()?;          // writes HKCU\...\Run (Win), LaunchAgent plist (mac),
                                     // or ~/.config/autostart/*.desktop (Linux)
let on: bool = app.autolaunch().is_enabled()?;
app.autolaunch().disable()?;
```

- `ManagerExt::autolaunch(&self) -> State<'_, AutoLaunchManager>`; `AutoLaunchManager::{enable, disable, is_enabled} -> Result<_, Error>`. https://docs.rs/tauri-plugin-autostart/2.7.0/tauri_plugin_autostart/trait.ManagerExt.html
- Registration: `tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec!["--minimized"]))` or `tauri_plugin_autostart::Builder::new().arg("--minimized").build()`. On launch, check `std::env::args().any(|a| a == "--minimized")` to keep the main window hidden.
- Capability for JS-driven toggling: `autostart:default` (or the three `autostart:allow-*` permissions).

```rust
// Notifications (tauri-plugin-notification 2.8.1)
use tauri_plugin_notification::NotificationExt;
app.notification()
    .builder()
    .title("SaveEye")
    .body("Time for a 20-second eye break")
    .show()?;
```

- `NotificationExt::notification(&self) -> NotificationBuilder`; builder methods verified: `title`, `body`, `large_body`, `icon`, `large_icon`, `icon_color`, `show`. https://docs.rs/tauri-plugin-notification/2.8.1/tauri_plugin_notification/struct.NotificationBuilder.html
- **Windows**: notifications only display properly for **installed** apps (with Start Menu shortcut / AppUserModelID). In dev/portable runs they appear as "PowerShell"/generic — not a bug. Focus Assist / DND can suppress them. On Windows 7 enable the `win7-notifications` feature.
- The JS side can use `window.__TAURI__.notification.isPermissionGranted()` / `requestPermission()` / `sendNotification(...)` with `notification:default`.

```rust
// Single-instance (tauri-plugin-single-instance 2.5.5) — register FIRST
.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
    // A second launch happened: focus/show the existing window instead.
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.set_focus();
    }
}))
```

- On Linux the plugin uses a DBus name derived from the identifier (`org.{id}.SingleInstance`, dots/dashes → underscores); Snap/Flatpak builds need DBus permissions. https://v2.tauri.app/plugin/single-instance/

### 2.11 Background engine thread (authoritative timer in Rust)

Hidden/minimized webviews get their JS timers throttled (macOS 14+ background throttling; `backgroundThrottling` in config is only supported on macOS 14+ and ignored on Windows/Linux). **Never** drive break scheduling from JS `setInterval`; keep the clock in Rust and push state to the webviews.

```rust
use std::time::Duration;
use tauri::{AppHandle, Manager};

pub fn spawn(app: AppHandle, rx: crossbeam_channel::Receiver<EngineMsg>) {
    std::thread::Builder::new()
        .name("saveeye-engine".into())
        .spawn(move || {
            const WORK_SECS: u64 = 20 * 60;
            const BREAK_SECS: u64 = 20;
            let mut paused = false;
            let mut in_break = false;
            let mut remaining = WORK_SECS;

            loop {
                // Sleep up to 1 s, waking immediately for commands.
                match rx.recv_timeout(Duration::from_secs(1)) {
                    Ok(EngineMsg::TogglePause) => paused = !paused,
                    Ok(EngineMsg::Pause) => paused = true,
                    Ok(EngineMsg::Resume) => paused = false,
                    Ok(EngineMsg::Snooze(mins)) => {
                        paused = false;
                        if in_break { in_break = false; crate::hide_overlays(&app); }
                        remaining = (mins as u64) * 60;
                    }
                    Ok(EngineMsg::BreakNow) => {
                        paused = false;
                        if !in_break { in_break = true; remaining = BREAK_SECS; crate::show_overlays(&app).ok(); }
                    }
                    Ok(EngineMsg::SkipBreak) => {
                        if in_break {
                            in_break = false;
                            remaining = WORK_SECS;
                            crate::hide_overlays(&app);
                        }
                    }
                    Ok(EngineMsg::Reload) => { /* re-read settings from disk */ }
                    Err(crossbeam_channel::RecvTimeoutError::Timeout) => {}
                    Err(crossbeam_channel::RecvTimeoutError::Disconnected) => break,
                }

                if !paused {
                    remaining = remaining.saturating_sub(1);
                    if remaining == 0 {
                        if in_break {
                            in_break = false;
                            remaining = WORK_SECS;
                            crate::hide_overlays(&app);
                        } else {
                            in_break = true;
                            remaining = BREAK_SECS;
                            crate::show_overlays(&app).ok();
                            notify_break(&app);
                        }
                    }
                }

                let snap = Snapshot {
                    phase: if paused { "paused" } else if in_break { "break" } else { "work" },
                    remaining_secs: remaining,
                    paused,
                };
                let total = if in_break { BREAK_SECS } else { WORK_SECS };
                publish(&app, snap, total);
            }
        })
        .expect("failed to spawn engine thread");
}

fn notify_break(app: &AppHandle) {
    use tauri_plugin_notification::NotificationExt;
    let _ = app.notification().builder()
        .title("SaveEye")
        .body("Look 20 feet away for 20 seconds.")
        .show();
}
```

`AppHandle` is `Send + Sync + Clone`; `Emitter::emit` and `Manager::try_state` are safe from this thread. Window/tray APIs are marshalled to the main thread with `run_on_main_thread`. For activity-aware scheduling (pause while away, defer during calls/fullscreen), call the `platform::*` functions from §3 in the same loop (every 1–2 s) before decrementing `remaining`.

---

## 3. Per-OS detection techniques (code-level)

### 3.1 Capability matrix

| Signal | Windows | macOS | Linux X11 | Linux Wayland |
|---|---|---|---|---|
| Idle time (last input) | `GetLastInputInfo` + `GetTickCount64` ✅ | `CGEventSourceSecondsSinceLastEventType` ✅ | XScreenSaver `QueryInfo.ms_since_user_input` ✅ | GNOME `org.gnome.Mutter.IdleMonitor.GetIdletime` ✅; KDE/Sway/Hyprland: no standard, compositor-specific ❌/⚠️ |
| Screen locked / screensaver | `SHQueryUserNotificationState` → `QUNS_NOT_PRESENT` ✅ | no public API; idle time + `CGSessionCopyCurrentDictionary` (`CGSSessionScreenIsLocked`) ⚠️ | XScreenSaver `state` / `org.freedesktop.ScreenSaver` ⚠️ | `org.freedesktop.ScreenSaver` / logind `LockedHint` ⚠️ |
| Fullscreen app | `SHQueryUserNotificationState` → `QUNS_BUSY`, `QUNS_RUNNING_D3D_FULL_SCREEN` ✅ | `CGWindowListCopyWindowInfo` heuristic ⚠️ | EWMH `_NET_WM_STATE_FULLSCREEN` ⚠️ | compositor-specific; generally unavailable ❌ |
| Presentation mode | `QUNS_PRESENTATION_MODE` ✅ | no API; heuristic = fullscreen + camera/mic ⚠️ | heuristic only | heuristic only |
| Microphone in use | Registry `ConsentStore\microphone` (`LastUsedTimeStop == 0`) ⚠️ undocumented | CoreAudio `kAudioDevicePropertyDeviceIsRunningSomewhere` on input devices ✅ | `pactl list short source-outputs` non-empty (Pulse/pipewire-pulse) ⚠️ CLI dep | same (`pactl`) ⚠️ |
| Camera in use | Registry `ConsentStore\webcam` ⚠️ undocumented | CoreMediaIO `kCMIODevicePropertyDeviceIsRunningSomewhere` ⚠️ (sketch) | `/proc/*/fd` → `/dev/video*` scan ⚠️ | same ⚠️ |
| Audio playing | (no clean API; WASAPI session enumeration) | CoreAudio output devices `IsRunningSomewhere` ✅ | `pactl list short sink-inputs` non-empty ⚠️ | same ⚠️ |
| Do Not Disturb / Focus | no public API (`NOC_GLOBAL_SETTINGS_TOASTS_ENABLED` best-effort) ❌ | no public API ❌ | GNOME: `org.gnome.desktop.notifications` / DND setting via GSettings ⚠️ | same ⚠️ |

Legend: ✅ reliable public API · ⚠️ works with caveats/heuristics · ❌ not reliably detectable.

Design implication: **idle time and "don't interrupt" (fullscreen/presentation + mic/camera/audio) are the two core signals**. Implement idle + fullscreen + mic/cam per OS behind a small `platform` module returning a plain struct, and let the engine decide policy.

```rust
// src-tauri/src/platform/mod.rs
#[derive(Clone, Copy, Debug, Default)]
pub struct Activity {
    pub idle_ms: u64,          // ms since last keyboard/mouse input
    pub locked: bool,          // screen locked or screensaver active
    pub fullscreen: bool,      // fullscreen app or presentation mode likely active
    pub mic_in_use: bool,
    pub camera_in_use: bool,
    pub audio_playing: bool,
    pub dnd: Option<bool>,     // None = unknown
}

#[cfg(windows)]      mod win;
#[cfg(target_os = "macos")] mod macos;
#[cfg(target_os = "linux")] mod linux;

pub fn probe() -> Activity {
    #[cfg(windows)]      { win::probe() }
    #[cfg(target_os = "macos")] { macos::probe() }
    #[cfg(target_os = "linux")] { linux::probe() }
}
```

Policy suggestion for the engine (every 1–2 s): if `locked` or `idle_ms > 5 * 60_000` → pause the countdown (user is away); if `fullscreen || mic_in_use || camera_in_use || audio_playing` → defer a break (or shorten to a tray notification) until the signal clears, with a max deferral (e.g. 10 min) so the user still gets breaks. The rest of this section implements `probe()` per OS.

### 3.2 Windows

Crate: `windows-sys = "0.101.0"` with features `Win32_Foundation`, `Win32_UI_Input_KeyboardAndMouse`, `Win32_UI_Shell`, `Win32_System_SystemInformation`; `winreg = "0.56.0"`.

Verified Win32 signatures (docs.rs/windows-sys/0.101.0):

```rust
pub unsafe extern "system" fn GetLastInputInfo(plii: *mut LASTINPUTINFO) -> BOOL;
pub struct LASTINPUTINFO { pub cbSize: u32, pub dwTime: u32 }        // #[repr(C)]
pub unsafe extern "system" fn GetTickCount64() -> u64;
pub unsafe extern "system" fn SHQueryUserNotificationState(
    pquns: *mut QUERY_USER_NOTIFICATION_STATE,
) -> HRESULT;                                                         // S_OK == 0
pub const QUNS_NOT_PRESENT: QUERY_USER_NOTIFICATION_STATE = 1;        // locked / screensaver / inactive session
pub const QUNS_BUSY: QUERY_USER_NOTIFICATION_STATE = 2;               // fullscreen app running or Presentation Settings applied
pub const QUNS_RUNNING_D3D_FULL_SCREEN: QUERY_USER_NOTIFICATION_STATE = 3;
pub const QUNS_PRESENTATION_MODE: QUERY_USER_NOTIFICATION_STATE = 4;
pub const QUNS_ACCEPTS_NOTIFICATIONS: QUERY_USER_NOTIFICATION_STATE = 5;
pub const QUNS_QUIET_TIME: QUERY_USER_NOTIFICATION_STATE = 6;         // first hour after new-PC setup — NOT Focus/DND
pub const QUNS_APP: QUERY_USER_NOTIFICATION_STATE = 7;
```

Sources: https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getlastinputinfo · https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ne-shellapi-query_user_notification_state · https://docs.rs/windows-sys/0.101.0/windows_sys/Win32/UI/Shell/fn.SHQueryUserNotificationState.html

`src-tauri/src/platform/win.rs`:

```rust
use super::Activity;
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows_sys::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_BUSY, QUNS_NOT_PRESENT, QUNS_PRESENTATION_MODE,
    QUNS_RUNNING_D3D_FULL_SCREEN, QUERY_USER_NOTIFICATION_STATE,
};

pub fn probe() -> Activity {
    let (locked, fullscreen) = notification_state();
    let (mic_in_use, camera_in_use) = consent_store_activity();
    Activity {
        idle_ms: idle_ms(),
        locked,
        fullscreen,
        mic_in_use,
        camera_in_use,
        audio_playing: false, // no simple public Win32 query; omit or add WASAPI session enumeration
        dnd: None,
    }
}

pub fn idle_ms() -> u64 {
    let mut lii = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // SAFETY: `lii` is a valid, initialized LASTINPUTINFO for the calling thread's session.
    if unsafe { GetLastInputInfo(&mut lii) } == 0 {
        return 0;
    }
    // dwTime is a 32-bit tick count (wraps every ~49.7 days); wrapping_sub handles the wrap.
    let now = unsafe { GetTickCount64() } as u32;
    now.wrapping_sub(lii.dwTime) as u64
}

fn notification_state() -> (bool, bool) {
    let mut state: QUERY_USER_NOTIFICATION_STATE = 0;
    // SAFETY: `state` is a valid out-pointer. Returns S_OK (0) on success.
    let hr = unsafe { SHQueryUserNotificationState(&mut state) };
    if hr < 0 {
        return (false, false);
    }
    let locked = state == QUNS_NOT_PRESENT;
    let fullscreen = state == QUNS_BUSY
        || state == QUNS_RUNNING_D3D_FULL_SCREEN
        || state == QUNS_PRESENTATION_MODE;
    (locked, fullscreen)
}

/// Camera / microphone usage via the per-user CapabilityAccessManager store.
/// Undocumented but widely used (PowerToys, browser indicators):
///   HKCU\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\<device>
///     <PackagedAppId>\LastUsedTimeStop   (REG_QWORD; 0 == currently in use)
///     NonPackaged\<path with '#' instead of '\'>\LastUsedTimeStop
fn consent_store_activity() -> (bool, bool) {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    const BASE: &str = r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore";

    fn in_use(device: &str) -> bool {
        let path = format!(r"{BASE}\{device}");
        let Ok(root) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(&path) else {
            return false;
        };

        let is_active = |key: &RegKey| -> bool {
            key.get_value::<u64, _>("LastUsedTimeStop").map(|v| v == 0).unwrap_or(false)
        };

        // Packaged (Store/MSIX) apps are direct subkeys.
        for name in root.enum_keys().flatten() {
            if let Ok(k) = root.open_subkey(&name) {
                if is_active(&k) { return true; }
            }
        }
        // Classic Win32 apps live under "NonPackaged".
        if let Ok(np) = root.open_subkey("NonPackaged") {
            for name in np.enum_keys().flatten() {
                if let Ok(k) = np.open_subkey(&name) {
                    if is_active(&k) { return true; }
                }
            }
        }
        false
    }

    (in_use("microphone"), in_use("webcam"))
}
```

Windows notes and caveats:

- `GetLastInputInfo` is **session-scoped** (the caller's interactive session); fine for a desktop app. `GetTickCount64` is 64-bit, but `LASTINPUTINFO.dwTime` is still 32-bit, hence the cast + `wrapping_sub`.
- `SHQueryUserNotificationState` is the single best "don't interrupt me" call: it detects fullscreen apps, D3D fullscreen, presentation mode, and lock/screensaver in one call. It does **not** report Focus Assist / DND; `QUNS_QUIET_TIME` is the "new PC quiet time" state, not DND.
- `ConsentStore` registry detection: `LastUsedTimeStop == 0` means a stream is active right now; non-zero is the FILETIME when it stopped. Some entries stay at 0 after an app crashes; a stale zero only causes a conservative "defer break", never a crash. Poll at 2–5 s, not 100 ms (opening registry keys is cheap but not free). `winreg` 0.56: `RegKey::predef(HKEY_CURRENT_USER)`, `open_subkey`, `enum_keys()`, `get_value::<u64, _>()` (QWORD → `u64` via `FromRegValue`); keys close on drop.
- Windows 11 Focus/DND: no public API. The toast setting `HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\NOC_GLOBAL_SETTINGS_TOASTS_ENABLED` (`REG_DWORD`, 0 = off) is only a rough proxy for "toasts disabled" — treat as best-effort, return `dnd: None` by default.
- Audio playback detection on Windows would need WASAPI session enumeration (`IAudioSessionManager2` via the `windows` crate) — not worth it for v1; mic/camera + fullscreen already cover calls and media.

### 3.3 macOS

Crates: `objc2-core-graphics = "0.3.2"`, `objc2-core-foundation = "0.3.2"`, `coreaudio-sys = "0.2.18"`. (If you also want AppKit: `objc2-app-kit = "0.3.2"`, `objc2-foundation = "0.3.2"`.)

**Idle time** — `CGEventSourceSecondsSinceLastEventType(state_id, event_type) -> CFTimeInterval` (seconds, `f64`). `CGEventSourceStateID::CombinedSessionState` covers hardware + synthetic events. There is no `kCGAnyInputEventType` associated constant in `objc2-core-graphics 0.3.2` (`CGEventType` only has per-event constants), so pass the documented raw value `0xFFFFFFFF` as `CGEventType(-1)`:

```rust
// src-tauri/src/platform/macos.rs (part 1)
pub fn idle_ms() -> u64 {
    use objc2_core_graphics::{CGEventSourceSecondsSinceLastEventType, CGEventSourceStateID, CGEventType};
    let any_input = CGEventType(0xFFFF_FFFF_u32 as i32); // kCGAnyInputEventType
    let secs = CGEventSourceSecondsSinceLastEventType(
        CGEventSourceStateID::CombinedSessionState,
        any_input,
    );
    if secs.is_finite() && secs > 0.0 { (secs * 1000.0) as u64 } else { 0 }
}
```

https://docs.rs/objc2-core-graphics/0.3.2/objc2_core_graphics/fn.CGEventSourceSecondsSinceLastEventType.html · Apple: https://developer.apple.com/documentation/coregraphics/1454504-cgeventsourcesecondssincelastevent

**Fullscreen heuristic (sketch — compile-check on macOS)** — list on-screen windows with `CGWindowListCopyWindowInfo`, keep layer-0 windows (normal apps), exclude our own PID, and test whether the window's bounds cover an entire active display. Window *names* need Screen Recording permission; layer/bounds/owner PID do not.

```rust
// sketch: objc2-core-foundation / objc2-core-graphics FFI types need verification on macOS
#[cfg(target_os = "macos")]
pub fn fullscreen_app_running() -> bool {
    use objc2_core_foundation::{CFArray, CFDictionary, CFNumber, CFType, CGRect};
    use objc2_core_graphics::{
        kCGWindowBounds, kCGWindowLayer, kCGWindowOwnerPID, CGRectMakeWithDictionaryRepresentation,
        CGDisplayBounds, CGGetActiveDisplayList, CGMainDisplayID, CGWindowListCopyWindowInfo,
        CGWindowListOption,
    };

    // Bounds of every active display.
    let mut ids = [0u32; 16];
    let mut count = 0u32;
    let err = unsafe { CGGetActiveDisplayList(ids.len() as u32, ids.as_mut_ptr(), &mut count) };
    let mut displays: Vec<CGRect> = if err.0 == 0 {
        ids[..count as usize].iter().map(|&id| CGDisplayBounds(id)).collect()
    } else {
        Vec::new()
    };
    if displays.is_empty() {
        displays.push(CGDisplayBounds(CGMainDisplayID()));
    }

    // kCGWindowListOptionOnScreenOnly (1<<0) | kCGWindowListExcludeDesktopElements (1<<4)
    let opts = CGWindowListOption::from_bits_truncate((1 << 0) | (1 << 4));
    let Some(list) = CGWindowListCopyWindowInfo(opts, 0) else { return false; };
    let Some(windows) = list.downcast_ref::<CFArray<CFDictionary>>() else { return false; };

    let own_pid = std::process::id() as i32;
    for window in windows.iter() {
        // SAFETY: kCGWindow* keys are the documented keys for dictionaries in this array.
        let layer = unsafe { window.get_unchecked(kCGWindowLayer) }
            .downcast_ref::<CFNumber>()
            .and_then(|n| n.as_i32());
        if layer != Some(0) {
            continue; // layer 0 = normal application windows (skip menu bar, Dock, overlays of other layers)
        }
        let owner = unsafe { window.get_unchecked(kCGWindowOwnerPID) }
            .downcast_ref::<CFNumber>()
            .and_then(|n| n.as_i32());
        if owner == Some(own_pid) {
            continue; // never let SaveEye's own overlay count as a fullscreen app
        }
        let Some(bounds_dict) = (unsafe { window.get_unchecked(kCGWindowBounds) })
            .downcast_ref::<CFDictionary>()
        else {
            continue;
        };
        let mut rect = CGRect::ZERO;
        if !unsafe { CGRectMakeWithDictionaryRepresentation(Some(bounds_dict), &mut rect) } {
            continue;
        }
        if displays.iter().any(|d| {
            rect.size.width >= d.size.width && rect.size.height >= d.size.height
        }) {
            return true;
        }
    }
    false
}
```

Note: `CGRectMakeWithDictionaryRepresentation` and `CGRect::ZERO` live in `objc2-core-graphics` / `objc2-core-foundation` respectively — confirm the exact import paths when compiling; the API names and keys are verified (`kCGWindowLayer`, `kCGWindowBounds`, `kCGWindowOwnerPID` are `unsafe static &'static CFString`; `CGWindowListCopyWindowInfo(option: CGWindowListOption, relative_to_window: CGWindowID) -> Option<CFRetained<CFArray>>`). Known limitations: Stage Manager, fullscreen Spaces that are not currently on-screen, and apps that draw borderless "fullscreen" windows without covering a full display. Alternative without FFI: `osascript` System Events window bounds, but that needs Accessibility permission and is slower.

**Microphone + audio output (CoreAudio, sketch)** — enumerate devices via `kAudioHardwarePropertyDevices`, then query `kAudioDevicePropertyDeviceIsRunningSomewhere` (UInt32) per device; a running device with input streams = mic active, with output streams = audio playing. `coreaudio-sys 0.2.18` is raw bindgen over the CoreAudio headers, so constant/function names match Apple's headers:

```rust
// sketch: verify against coreaudio-sys 0.2.18 generated bindings on macOS
pub fn audio_activity() -> (bool, bool) {
    use coreaudio_sys::*;
    use std::mem::size_of;

    unsafe fn has_streams(dev: AudioDeviceID, scope: u32) -> bool {
        let addr = AudioObjectPropertyAddress {
            mSelector: kAudioDevicePropertyStreams,
            mScope: scope,
            mElement: kAudioObjectPropertyElementMain, // macOS 12+; older SDKs: kAudioObjectPropertyElementMaster
        };
        let mut size = 0u32;
        AudioObjectGetPropertyDataSize(dev, &addr, 0, std::ptr::null(), &mut size) == 0 && size > 0
    }

    unsafe {
        let dev_addr = AudioObjectPropertyAddress {
            mSelector: kAudioHardwarePropertyDevices,
            mScope: kAudioObjectPropertyScopeGlobal,
            mElement: kAudioObjectPropertyElementMain,
        };
        let mut bytes = 0u32;
        if AudioObjectGetPropertyDataSize(kAudioObjectSystemObject, &dev_addr, 0, std::ptr::null(), &mut bytes) != 0 {
            return (false, false);
        }
        let mut devices = vec![0 as AudioDeviceID; bytes as usize / size_of::<AudioDeviceID>()];
        if AudioObjectGetPropertyData(
            kAudioObjectSystemObject, &dev_addr, 0, std::ptr::null_mut(),
            &mut bytes, devices.as_mut_ptr().cast(),
        ) != 0 {
            return (false, false);
        }

        let (mut mic, mut out) = (false, false);
        for dev in devices {
            let run_addr = AudioObjectPropertyAddress {
                mSelector: kAudioDevicePropertyDeviceIsRunningSomewhere,
                mScope: kAudioObjectPropertyScopeGlobal,
                mElement: kAudioObjectPropertyElementMain,
            };
            let mut running: u32 = 0;
            let mut size = size_of::<u32>() as u32;
            let status = AudioObjectGetPropertyData(
                dev, &run_addr, 0, std::ptr::null(),
                &mut size, (&mut running as *mut u32).cast(),
            );
            if status == 0 && running != 0 {
                if has_streams(dev, kAudioObjectPropertyScopeInput) { mic = true; }
                if has_streams(dev, kAudioObjectPropertyScopeOutput) { out = true; }
            }
        }
        (mic, out)
    }
}
```

Reference property (Apple): https://developer.apple.com/documentation/coreaudio/kaudiodevicepropertydeviceisrunningsomewhere · CoreAudio HAL: `kAudioHardwarePropertyDevices`, `kAudioDevicePropertyDeviceIsRunningSomewhere`, `kAudioDevicePropertyStreams`, `kAudioObjectPropertyScope{Global,Input,Output}`. `kAudioObjectPropertyElementMain` replaced `kAudioObjectPropertyElementMaster` in the macOS 12 SDK; if you support older SDKs use the `Master` spelling. `coreaudio-rs 0.14.2` is a friendlier wrapper but its docs.rs build is sparse; `coreaudio-sys` is the safe choice.

**Camera in use (macOS)** — no AVFoundation API. The workaround used by menu-bar utilities is CoreMediaIO: enumerate `kCMIOHardwarePropertyDevices` and read `kCMIODevicePropertyDeviceIsRunningSomewhere` (UInt32) via `CMIOObjectGetPropertyData` (CoreMediaIO framework, link with `#[link(name = "CoreMediaIO", kind = "framework")]`). Not verified in this research; add `objc2-core-media` or a tiny extern block if you need it, and degrade to `camera_in_use = false` if it fails.

**DND / Focus (macOS)** — no public API. Do not ship a private-file check; return `dnd: None`.

**macOS `probe()` sketch:**

```rust
pub fn probe() -> super::Activity {
    let (mic_in_use, audio_playing) = audio_activity();
    super::Activity {
        idle_ms: idle_ms(),
        locked: false,                 // no public lock API; rely on idle_ms threshold
        fullscreen: fullscreen_app_running(),
        mic_in_use,
        camera_in_use: false,          // see CoreMediaIO note
        audio_playing,
        dnd: None,
    }
}
```

macOS permissions: none of the above requires Screen Recording, Accessibility, or Microphone permission — `CGEventSourceSecondsSinceLastEventType` and CoreAudio device properties are readable without prompts. Do **not** call `CGWindowListCopyWindowInfo` with options that read `kCGWindowName` values (that triggers the Screen Recording prompt); bounds/layer/owner are fine.

### 3.4 Linux

Crates: `x11rb = "0.14.0"` (pure Rust X11 protocol, no `libXss` needed), `zbus = "6.8.0"` (blocking DBus). Runtime CLI: `pactl` (from `pulseaudio-utils` or `pipewire-pulse`) for audio/mic streams.

**Idle time on X11** — XScreenSaver extension `QueryInfo` returns `ms_since_user_input` (verified `x11rb::protocol::screensaver::QueryInfoReply` field). Needs the X server's MIT-SCREEN-SAVER extension (present on Xorg; on XWayland it typically reports the XWayland idle, which may not reflect native Wayland input — check `XDG_SESSION_TYPE` first).

```rust
// src-tauri/src/platform/linux.rs (part 1)
#[cfg(target_os = "linux")]
fn idle_ms_x11() -> Option<u64> {
    use x11rb::connection::Connection;
    use x11rb::protocol::screensaver::ConnectionExt as _;

    let (conn, screen_num) = x11rb::connect(None).ok()?;
    let root = conn.setup().roots.get(screen_num)?.root;
    let reply = conn.screensaver_query_info(root).ok()?.reply().ok()?;
    Some(reply.ms_since_user_input as u64)
}
```

Docs: https://docs.rs/x11rb/0.14.0/x11rb/protocol/screensaver/struct.QueryInfoReply.html · https://docs.rs/x11rb/0.14.0/x11rb/protocol/screensaver/trait.ConnectionExt.html · protocol spec: https://www.x.org/releases/X11R7.7/doc/screensaverproto/savers.html

**Idle time on Wayland (GNOME)** — no cross-compositor protocol. GNOME/Mutter exposes `org.gnome.Mutter.IdleMonitor` at `/org/gnome/Mutter/IdleMonitor/Core`, method `GetIdletime() -> u64` (milliseconds since last input):

```rust
#[cfg(target_os = "linux")]
fn idle_ms_wayland_gnome() -> Option<u64> {
    let conn = zbus::blocking::Connection::session().ok()?;
    let reply = conn.call_method(
        Some("org.gnome.Mutter.IdleMonitor"),
        "/org/gnome/Mutter/IdleMonitor/Core",
        Some("org.gnome.Mutter.IdleMonitor"),
        "GetIdletime",
        &(),
    ).ok()?;
    reply.body().deserialize::<u64>().ok()
}
```

KDE Plasma exposes `org.kde.KIdleTime` / `org.kde.ScreenSaver`-style interfaces and wlroots compositors differ (e.g. `ext-idle-notify-v1` is a Wayland protocol, not DBus). The pragmatic approach: if `XDG_SESSION_TYPE=wayland`, try the GNOME DBus call; if it fails, try `system-idle-time` (which auto-detects compositor names via `org.freedesktop.DBus.ListNames`); if all fail, return `idle_ms = 0` and don't pause on idle.

**Fullscreen on X11** — EWMH: read `_NET_ACTIVE_WINDOW` on the root window, then `_NET_WM_STATE` on that window and look for `_NET_WM_STATE_FULLSCREEN`:

```rust
#[cfg(target_os = "linux")]
fn fullscreen_x11() -> Option<bool> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, Window};

    let (conn, screen_num) = x11rb::connect(None).ok()?;
    let root = conn.setup().roots.get(screen_num)?.root;
    let atom = |name: &[u8]| -> Option<u32> {
        Some(conn.intern_atom(false, name).ok()?.reply().ok()?.atom)
    };
    let active_atom = atom(b"_NET_ACTIVE_WINDOW")?;
    let state_atom = atom(b"_NET_WM_STATE")?;
    let fullscreen_atom = atom(b"_NET_WM_STATE_FULLSCREEN")?;

    let prop = conn.get_property(false, root, active_atom, AtomEnum::WINDOW, 0, 1).ok()?.reply().ok()?;
    let active: Window = prop.value32()?.next()?;
    let state = conn.get_property(false, active, state_atom, AtomEnum::ATOM, 0, 32).ok()?.reply().ok()?;
    let is_fullscreen = state.value32().map(|mut it| it.any(|a| a == fullscreen_atom)).unwrap_or(false);
    Some(is_fullscreen)
}
```

Wayland: fullscreen state is not exposed to regular clients by GNOME/KDE (no EWMH). Return `None` → `fullscreen = false`; rely on mic/camera/audio and idle instead.

**Audio + mic on Linux** — PulseAudio / PipeWire-pulse CLI (works on X11 and Wayland; `pactl list short source-outputs` lists active recording streams, `sink-inputs` lists active playback streams):

```rust
#[cfg(target_os = "linux")]
fn audio_activity() -> (bool, bool) {
    fn lines(args: &[&str]) -> Vec<String> {
        std::process::Command::new("pactl")
            .args(args)
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).lines().map(str::to_owned).collect())
            .unwrap_or_default()
    }
    // Source outputs exist only while some client is recording from a mic/source.
    let mic = !lines(&["list", "short", "source-outputs"]).is_empty();
    // Sink inputs exist only while some client is playing audio.
    let playing = !lines(&["list", "short", "sink-inputs"]).is_empty();
    (mic, playing)
}
```

`pactl` missing (minimal distro, Flatpak sandbox): `.output()` returns `Err`, both values become `false` — degrade gracefully and log once. For a native alternative, `libpulse-binding` / PipeWire's `pw-dump` JSON exist but add native deps; CLI is fine for a desktop app.

**Camera on Linux** — scan `/proc/<pid>/fd` for symlinks pointing at `/dev/video*` (any process that has the device node open is using the camera):

```rust
#[cfg(target_os = "linux")]
fn camera_in_use() -> bool {
    let Ok(proc_dir) = std::fs::read_dir("/proc") else { return false; };
    let own = std::process::id().to_string();
    for entry in proc_dir.flatten() {
        let name = entry.file_name();
        let Some(pid) = name.to_str().filter(|s| s.chars().all(|c| c.is_ascii_digit())) else { continue; };
        if pid == own { continue; }
        let Ok(fds) = std::fs::read_dir(format!("/proc/{pid}/fd")) else { continue; };
        for fd in fds.flatten() {
            if let Ok(target) = std::fs::read_link(fd.path()) {
                if target.to_string_lossy().starts_with("/dev/video") {
                    return true;
                }
            }
        }
    }
    false
}
```

Caveats: only same-user processes are readable; browsers open `/dev/video*` while the camera is merely permitted/selected in some cases (false positives); v4l2loopback/virtual cameras also match. Acceptable for "defer break while camera is busy".

**Linux `probe()`:**

```rust
pub fn probe() -> super::Activity {
    let wayland = std::env::var("XDG_SESSION_TYPE").map(|v| v.eq_ignore_ascii_case("wayland")).unwrap_or(false)
        || std::env::var_os("WAYLAND_DISPLAY").is_some();

    let idle_ms = if wayland { idle_ms_wayland_gnome().unwrap_or(0) } else { idle_ms_x11().unwrap_or(0) };
    let fullscreen = if wayland { false } else { fullscreen_x11().unwrap_or(false) };
    let (mic_in_use, audio_playing) = audio_activity();
    let camera_in_use = camera_in_use();

    super::Activity {
        idle_ms,
        locked: false,        // optional: org.freedesktop.ScreenSaver / logind LockedHint
        fullscreen,
        mic_in_use,
        camera_in_use,
        audio_playing,
        dnd: None,
    }
}
```

### 3.5 Cross-platform shortcut: `system-idle-time` 1.0.4

If you don't want to own the idle code, `system-idle-time` 1.0.4 (2025-11-30) wraps the same OS calls behind one function:

```toml
[dependencies]
system-idle-time = "1.0.4"   # default features: ["x11", "wayland"]
```

```rust
pub fn idle_ms() -> u64 {
    system_idle_time::get_idle_time()
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
```

Source: https://github.com/SpikeHD/system-idle-time · README example verified. Its Linux implementation checks `XDG_SESSION_TYPE == "wayland"`, then queries DBus compositor-specific idle (via `zbus`), else uses `x11rb` XScreenSaver; Windows uses `windows-sys` `GetLastInputInfo`; macOS uses CoreFoundation. You still need the fullscreen / camera / mic code above — `system-idle-time` only covers idle. Using it lets you drop `windows-sys`/`objc2-core-graphics` idle code, but `windows-sys` is still needed for `SHQueryUserNotificationState`, and `x11rb` for the EWMH fullscreen check, so the dependency saving is small on Windows/X11.

### 3.6 Recommended polling loop and thresholds

```rust
// inside the engine loop, every ~1 s (or every 2nd tick):
let a = platform::probe();
let away = a.locked || a.idle_ms > 5 * 60_000;              // 5 min no input → pause countdown
let busy = a.fullscreen || a.mic_in_use || a.camera_in_use || a.audio_playing;

if away {
    // Hold the countdown; when the user returns, restart the current work interval.
    away_since = Some(away_since.unwrap_or_else(Instant::now));
} else if away_since.take().is_some() {
    remaining = WORK_SECS; // fresh interval after returning
}

if busy && !in_break {
    // Defer the break; cap the deferral so breaks still happen during long calls.
    if defer_started.get_or_insert_with(Instant::now).elapsed() > Duration::from_secs(10 * 60) {
        // show a tray-only reminder / notification instead of a full-screen overlay
    }
} else if !busy {
    defer_started = None;
}
```

- Poll frequency 1–2 s is plenty; `SHQueryUserNotificationState`, XScreenSaver `QueryInfo`, and `CGEventSourceSecondsSinceLastEventType` are cheap. Registry scan (`ConsentStore`) and `/proc` scan should run at most every 2–5 s; `pactl` spawn is ~10–20 ms — run it every 2–5 s or only when a call is suspected (e.g. mic already active).
- Treat "busy" as **defer, not cancel**: cap deferral at ~10 min, and during deferral fall back to a non-intrusive notification (or tray tooltip change) rather than the full overlay.
- Keep probe failures non-fatal: each function returns `Option`/defaults so a missing `pactl`, a failing DBus call, or a denied registry read never crashes the engine.

---

## 4. Build prerequisites per OS

Primary source: https://v2.tauri.app/start/prerequisites/ (last updated Aug 20, 2026). Rust: https://www.rust-lang.org/tools/install. Tauri CLI is **optional** here — SaveEye builds with plain `cargo`.

### 4.1 Rust toolchain (all OSes)

- Install via rustup: https://rustup.rs (`curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh` on Linux/macOS; the Windows installer from rustup.rs).
- Version: **Rust ≥ 1.92** is required by `tauri 2.13.1` / `tauri-build 2.8.1` (`rust-version = "1.92"`, edition 2024); Tauri plugin docs recommend **Rust ≥ 1.94**. Pin `rust-version = "1.94"` and run `rustup update stable`.
- Components/targets:
  - Windows: `x86_64-pc-windows-msvc` (default on Windows rustup installs; confirm with `rustup show`). Add `aarch64-pc-windows-msvc` only if you build ARM64.
  - macOS: `rustup target add aarch64-apple-darwin x86_64-apple-darwin` for universal binaries.
  - Linux: `x86_64-unknown-linux-gnu` (default).
- Optional Tauri CLI for icons/installers only: `cargo install tauri-cli --locked` (gives `cargo tauri icon`, `cargo tauri build`). Not required for `cargo build`.

### 4.2 Windows

1. **Microsoft C++ Build Tools** (MSVC linker + Windows SDK): https://visualstudio.microsoft.com/visual-cpp-build-tools/ — during install check **"Desktop development with C++"**. (Full Visual Studio with the C++ workload also works.)
2. **WebView2 Runtime**: preinstalled on Windows 10 (1803+) and Windows 11. Only older Windows needs the Evergreen Bootstrapper: https://developer.microsoft.com/microsoft-edge/webview2/#download-section. For installers, Tauri's `bundle.windows.webviewInstallMode` can embed/bootstrapper it.
3. **VBSCRIPT** (optional): only needed for MSI installers (`bundle.targets` includes `msi`/`all` and you run `cargo tauri build`); plain `cargo build` does not build installers, so it is not required for development. If `light.exe` fails, enable Settings → Apps → Optional features → VBSCRIPT.
4. **Icons**: `src-tauri/icons/icon.ico` must exist and be listed in `bundle.icon`; `tauri-build` embeds it as the `.exe` icon. `icons/32x32.png`, `icons/128x128.png`, `icons/128x128@2x.png` are needed for `default_window_icon()` / tray and the PNG bundle icons. Generate them once with `cargo tauri icon path/to/logo.png` (needs the CLI) or any icon tool.
5. **No npm/Node needed**: frontend is static `ui/*.html|css|js`; `frontendDist: "../ui"` embeds it.
6. **Build** (PowerShell):

```powershell
cd src-tauri
cargo build              # debug
cargo build --release    # embeds ../ui because default = ["custom-protocol"]
# binary: target\release\saveeye.exe
```

`cargo run` also works; the app starts hidden (`"visible": false`) and lives in the tray — kill it from the tray menu or Task Manager while developing.

### 4.3 macOS

1. **Xcode** (App Store: https://apps.apple.com/gb/app/xcode/id497799835 or https://developer.apple.com/xcode/resources/) — launch it once so it finishes installing components. Xcode Command Line Tools alone (`xcode-select --install`) is usually sufficient for `cargo build`, but the Tauri docs specify Xcode.
2. **Rust targets** (for universal or cross-arch builds):

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cd src-tauri
cargo build --release --target aarch64-apple-darwin        # Apple Silicon
cargo build --release --target x86_64-apple-darwin         # Intel
# universal: lipo -create -output saveeye target/aarch64-apple-darwin/release/saveeye \
#   target/x86_64-apple-darwin/release/saveeye
```

3. **Frameworks**: CoreGraphics, CoreFoundation, CoreAudio, AppKit are linked automatically by the crates (`objc2-*` / `coreaudio-sys` emit `#[link(... kind = "framework")]`). No Homebrew packages are required for the stack in §1.
4. **Bundle metadata**: `bundle.macOS.minimumSystemVersion` defaults to `10.13`; `bundle.macOS.entitlements` / `infoPlist` / `hardenedRuntime` only matter when you sign/notarize with the Tauri CLI (`cargo tauri build`). A plain `cargo build --release` produces `target/release/saveeye` (an unbundled Mach-O executable, not a `.app`); tray + windows work when launched from Terminal, but notifications and autostart may require a proper `.app` bundle.
5. **Signing/notarization** (for distribution): Apple Developer ID + `codesign`/`notarytool` or `cargo tauri build`; not needed to run locally.
6. **Cannot cross-compile macOS from Windows/Linux** — build on a Mac (or macOS CI runner).

### 4.4 Linux (Debian/Ubuntu example)

From the Tauri prerequisites page:

```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev
```

- `libwebkit2gtk-4.1-dev` — WebKitGTK 4.1 (required by `wry`/Tauri 2).
- `build-essential`, `pkg-config` (usually pulled in) — C toolchain for `-sys` crates.
- `libayatana-appindicator3-dev` — tray icon on Linux (`tray-icon` uses the AppIndicator library). Without it, use the `linux-ksni` cargo feature (StatusNotifierItem via DBus) or ship no tray (not viable for SaveEye). At runtime the app needs `libayatana-appindicator3-1` (or `libappindicator3-1`).
- `libxdo-dev` — needed by the `linux-libxdo` path / Tauri's default X11 feature set on some distros; harmless to install.
- `libssl-dev` — only if you enable `native-tls` (default Tauri uses rustls/OS TLS); the docs list it.
- `librsvg2-dev` — SVG rendering for GTK/icon themes.
- **Not needed**: `libxss-dev` — `x11rb` talks the XScreenSaver protocol directly over the X socket (pure Rust). `libpulse-dev` — audio/mic detection shells out to `pactl`; install the runtime package `pulseaudio-utils` (or `pipewire-pulse` provides `pactl`) on the target machine.
- Other distros: Arch (`webkit2gtk-4.1`, `base-devel`, `curl`, `wget`, `file`, `libxdo`, `openssl`, `libappindicator-gtk3`, `librsvg`), Fedora (`webkit2gtk4.1-devel`, `openssl-devel`, `curl`, `wget`, `file`, `libxdo-devel`, `libappindicator-gtk3-devel`, `librsvg2-devel`), Alpine/NixOS/OSTree tabs exist on the prerequisites page.
- **Build**:

```bash
cd src-tauri
cargo build --release
# binary: target/release/saveeye
```

- **Runtime**: an X11 or Wayland session; a StatusNotifierItem host for the tray (GNOME needs the AppIndicator extension; KDE/XFCE/Cinnamon have it built in). For `.deb`/AppImage/RPM packaging use `cargo tauri build` (needs the CLI + `bundle.linux` config).

### 4.5 Plain `cargo build` vs `cargo tauri build`

| | `cargo build [--release]` | `cargo tauri build` (CLI) |
|---|---|---|
| Frontend embedding | requires `custom-protocol` (enabled by default in §1.4) | CLI adds `--features custom-protocol` automatically |
| Config/codegen | `tauri-build` + `generate_context!()` embed `tauri.conf.json` and `../ui` at compile time | same |
| Installers/bundles | ❌ (raw executable only) | ✅ `.msi`/`.exe`, `.dmg`/`.app`, `.deb`/`.rpm`/`.AppImage` |
| Rebuild after editing `ui/` | yes (`cargo build` again) | `cargo tauri dev` watches/rebuilds |
| Node/npm | not needed | not needed for a static `frontendDist` (no `beforeBuildCommand`) |

Because `frontendDist` is embedded at compile time, editing `ui/app.js` has no effect until you re-run `cargo build` (or use `cargo tauri dev`). `tauri.conf.json` changes likewise require a rebuild (the config is compiled into the binary via `generate_context!`).

### 4.6 Cross-compilation reality check

- Windows ↔ Linux: possible with `cargo-xwin` (Windows target from Linux) or a Linux VM/container, but tray/GTK/WebKit deps make it fragile; build natively or via CI matrix (`windows-latest`, `ubuntu-22.04`/`24.04`, `macos-14`/`macos-15` runners).
- macOS: must be built on macOS (Apple SDK/licensing + linker).
- Commit `Cargo.lock` for reproducible builds across the matrix.

---

## 5. Known pitfalls (and mitigations)

### Build & configuration

1. **Plain `cargo build --release` doesn't embed the UI** unless `custom-protocol` is enabled. Symptom: blank window / dev-server error / `Asset not found`. Mitigation: `default = ["custom-protocol"]` in `Cargo.toml` (§1.4); verify with `cargo tree -e features -i tauri | Select-String custom-protocol` (PowerShell) or `cargo tree -e features -i tauri | grep custom-protocol`.
2. **`frontendDist` is relative to `src-tauri/tauri.conf.json`** — `"../ui"`; `ui/index.html` must exist at the root of that folder. Overlay pages are `ui/overlay.html` → `WebviewUrl::App("overlay.html".into())`.
3. **`withGlobalTauri: true` is mandatory** for `window.__TAURI__`. Without it `window.__TAURI__` is `undefined` and every `invoke`/`listen` throws. (If CSP is set, don't block Tauri's injected script — leave Tauri's automatic CSP hash/nonce injection enabled, i.e. don't set `dangerousDisableAssetCspModification`.)
4. **Capabilities match window labels, not titles**, and dynamic labels need globs (`"overlay-*"`). Missing capability → `window.__TAURI__` core/plugin calls reject with "not allowed". `core:window:default` does **not** include `show`/`hide`/`set_focus`/`close` — add `core:window:allow-*` explicitly (§2.3). Custom commands are allowed by default, but if you later add `tauri_build::Attributes::app_manifest(...commands(&[...]))`, unlisted commands become denied.
5. **Missing icons break the build.** `bundle.icon` files must exist on disk; Windows needs `icons/icon.ico`; tray/`default_window_icon()` needs a PNG. `Image::from_path`/`from_bytes` for PNG requires the `image-png` cargo feature (`.ico` needs `image-ico`).
6. **Rust version**: `tauri 2.13.1` declares `rust-version = 1.92`; older toolchains fail with cryptic edition/feature errors. Use `rustup update stable` and set `rust-version = "1.94"`.
7. **Tauri 3 alpha on crates.io**: `tauri = "2.13.1"` (caret) will not jump to 3.x, but `cargo add tauri` in the future might. Commit `Cargo.lock` and pin major version explicitly.
8. **`#[cfg]`-gated platform dependencies**: put `windows-sys`, `winreg`, `objc2-*`, `coreaudio-sys`, `x11rb`, `zbus` under `[target.'cfg(...)'.dependencies]` so Windows builds don't try to compile CoreAudio and vice versa. Keep `platform/win.rs`, `macos.rs`, `linux.rs` behind matching `#[cfg]` modules.
9. **Release profile `panic = "abort"`** conflicts with some crates that rely on unwinding (rare here). If a dependency misbehaves in release, drop `panic = "abort"` first.

### Tray

10. **Windows tray cannot show text** (`set_title` unsupported). Live countdown requires rendering an RGBA `Image` (`Image::new_owned`) and calling `TrayIcon::set_icon`; tooltips are limited (~127 chars) and are not a reliable countdown surface. Update at ≤ 1 Hz; calling `set_icon` every frame causes flicker/CPU churn.
11. **Linux tray**: a menu **must** be set (an empty `Menu` is enough); once set it cannot be removed or replaced (mutate items instead); tooltips and click events are unavailable without the `linux-ksni` feature; the app needs `libayatana-appindicator3` at runtime and a StatusNotifierItem host (GNOME requires the AppIndicator extension). `TrayIconBuilder::show_menu_on_left_click`/`show_menu_on_right_click` are ignored on Linux.
12. **macOS tray**: use `icon_templated(...)` / `iconIsTemplate` for a monochrome template icon so it adapts to light/dark menu bars; `icon_as_template(bool)` and `menu_on_left_click(bool)` are deprecated in 2.13. `set_title` displays text next to the icon in the menu bar — good place for `20:00`.
13. **Tray handle lifetime**: `TrayIconBuilder::build(app)` registers the icon with the app manager; dropping the returned `TrayIcon` does not remove it, and `app.tray_by_id("saveeye-tray")` retrieves it later. Store the id in one place (a `const TRAY_ID: &str`) to avoid typos.
14. **Tray-only app exits when all windows are closed** unless close is prevented. With `visible: false` main window and `CloseRequested` → `prevent_close()` + `hide()`, the process stays alive; tray "Quit" must call `app.exit(0)`.

### Overlays & windows

15. **Mixed-DPI multi-monitor**: `Monitor::position()/size()` are **physical** pixels; `WebviewWindowBuilder::position()/inner_size()` are **logical**. Build at 1×1 then `set_position(*monitor.position())` / `set_size(*monitor.size())` (§2.6). On Windows with per-monitor DPI, verify overlays cover the full monitor and start at negative coordinates for left/top monitors.
16. **Transparent undecorated window flashes white on Windows**: set `"transparent": true`, `"decorations": false`, `"shadow": false`, and `"noRedirectionBitmap": true` (Windows-only config field that sets `WS_EX_NOREDIRECTIONBITMAP`); make CSS `html, body { background: transparent; }`. `windowEffects` (vibrancy/acrylic) also require `transparent: true`. On Windows 8+, `backgroundColor` alpha is ignored for the webview layer.
17. **Overlays over fullscreen apps**: exclusive-fullscreen D3D games on Windows, fullscreen Spaces on macOS, and fullscreen clients on GNOME Wayland may stay above or on a different workspace than your overlay. `visible_on_all_workspaces` is unsupported on Windows and on macOS fullscreen Spaces may still need `NSWindowCollectionBehaviorFullScreenAuxiliary` (set via AppKit if required). Fallback: sound + native notification + tray badge.
18. **`closable(false)` windows**: the user can't Alt+F4 them, and they should be hidden/destroyed programmatically (`win.hide()` / `win.destroy()`). Re-enumerate `available_monitors()` on every break and destroy `overlay-N` windows whose index is now out of range (monitor unplugged); otherwise stale overlays can remain off-screen or appear on the wrong display.
19. **Focus stealing**: `focused(false)` prevents the overlay from taking focus at creation. `focusable(false)` on macOS can prevent the window from becoming key, so buttons/inputs on the overlay may not respond — test; for a purely informational overlay use `set_ignore_cursor_events(true)` (click-through) and put "Skip"/"Snooze" in the tray menu or on a global shortcut instead. On Windows, a non-focusable overlay (`WS_EX_NOACTIVATE`-like) still receives mouse clicks but not keyboard.
20. **Overlay webview lifecycle**: creating a `WebviewWindow` per monitor on every break is slow (WebView2/WebKitGTK init ~100–300 ms each) and leaks memory if not destroyed. Create once, then `hide()`/`show()` and reposition on each break (§2.6).
21. **Tray/menu/window calls from background threads**: `TrayIcon::set_*`, `WebviewWindow::show/hide`, `set_position` etc. must run on the main thread. From the engine thread, wrap them in `app.run_on_main_thread(move || { ... })`; `Emitter::emit`, `Manager::state`, `AppHandle::exit` are thread-safe.

### macOS specifics

22. **`macOSPrivateApi` / `macos-private-api` are no longer needed** since Tauri **2.12.1** (PR #16166, commit `c9a3cb892`; schema text: *"No-op in Tauri 2.12.1+ because the APIs are always enabled now"*). Transparent windows work with just `transparent: true` + transparent CSS on 2.13.1. Keep the flag only if you must support Tauri ≤ 2.12.0.
23. **Accessory activation policy breaks window interaction**: `app.set_activation_policy(tauri::ActivationPolicy::Accessory)` removes the Dock icon (tray-only app), but windows may not become key windows, so buttons/text fields in the main/settings window can stop accepting input (tauri-apps discussion #6038, issue #9244). Mitigation: switch to `ActivationPolicy::Regular` while the settings window is open, or keep `Regular` and accept a Dock icon.
24. **CGWindowListCopyWindowInfo permissions**: reading window *names* requires Screen Recording permission (macOS 10.15+) and triggers a system prompt; layer, bounds, and owner PID do not. The fullscreen heuristic in §3.3 only reads layer/bounds/PID — never request names. Exclude `std::process::id()` so SaveEye's own overlay doesn't count as a fullscreen app.
25. **No public APIs for DND/Focus and camera-in-use on macOS** — don't ship private-file parsing (`~/Library/DoNotDisturb/DB/*`) as a hard dependency; it broke across macOS 12–15+. Return `dnd: None`, `camera_in_use: false` unless the CoreMediaIO probe is verified on your minimum macOS.
26. **Plain `cargo build` produces a bare executable, not a `.app`**: notifications and LaunchAgent autostart may behave differently (needs a bundle identifier/Info.plist). Test with `cargo tauri build` (or construct a minimal `.app`) before release.

### Windows specifics

27. **Notifications need an installed app**: without a Start Menu shortcut / AppUserModelID (i.e. dev builds or portable exe), Windows shows the notification as "PowerShell" or suppresses it. This is expected in dev; install the NSIS/MSI build to verify. Focus Assist/DND can also suppress toasts.
28. **`GetLastInputInfo` details**: session-scoped, and `dwTime` is a 32-bit tick count that wraps every ~49.7 days — always use `now.wrapping_sub(lii.dwTime)` with `GetTickCount64() as u32`. A zero result from a failed call should be treated as "active now" (idle 0), not "idle forever".
29. **`SHQueryUserNotificationState` semantics**: `QUNS_NOT_PRESENT` = locked/screensaver/inactive session; `QUNS_BUSY`/`QUNS_RUNNING_D3D_FULL_SCREEN`/`QUNS_PRESENTATION_MODE` = fullscreen/presenting; `QUNS_QUIET_TIME` is the new-PC quiet period, **not** Focus/DND; `QUNS_APP` means a single full-screen app (e.g. Start screen) — do not treat `QUNS_QUIET_TIME` or `QUNS_APP` as "busy".
30. **Camera/mic registry keys are undocumented and build-dependent**: the `ConsentStore` layout (`NonPackaged` subkey with `#`-encoded paths, `LastUsedTimeStop` QWORD) can change between Windows builds; entries can remain 0 after a crash. Always fail open (`false` on missing keys/errors) and never block the UI thread with registry scans. Poll every 2–5 s.
31. **Windows 11 Focus / DND has no public API**: `NOC_GLOBAL_SETTINGS_TOASTS_ENABLED` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings` is a coarse "toasts disabled" flag, not live Focus state. Leave `dnd: None`.

### Linux specifics

32. **Wayland is not X11**: `x11rb` only works under Xorg (or XWayland with caveats); idle on Wayland requires compositor-specific DBus (GNOME `org.gnome.Mutter.IdleMonitor.GetIdletime`); fullscreen state is not exposed; `always_on_top` and absolute window positioning are ignored by GNOME/Mutter for regular clients, so overlays may appear as normal windows. Detect `XDG_SESSION_TYPE`/`WAYLAND_DISPLAY` and degrade (tray notification + sound instead of full-screen overlay).
33. **Runtime tool dependencies**: `pactl` (PulseAudio/pipewire-pulse) may be absent on minimal systems or inside Flatpak/Snap sandboxes; treat missing tool as "no audio/mic info". `libayatana-appindicator3` must be installed for the tray; on GNOME also install the AppIndicator extension. Document these in the README/package `Depends`.
34. **`/proc` camera scan**: only sees processes of the same user; sandboxed apps (Flatpak portals) may not expose `/dev/video*` fds in the visible `/proc`; virtual cameras (`v4l2loopback`) also match. Treat as best-effort deferral signal.
35. **X11 `QueryInfo` on XWayland** reports XWayland's own idle, not native Wayland input — check the session type before trusting it.

### Detection & scheduling

36. **Never schedule breaks in JS**: hidden/backgrounded webviews throttle timers (macOS 14+ `backgroundThrottling`; Windows/Linux ignore that config). Keep the 1 Hz clock in the Rust engine thread (§2.11) and push snapshots via `app.emit`.
37. **Idle ≠ away**: use `idle_ms > 5 min` (configurable) to pause the countdown; when the user returns, restart the current work interval rather than firing an immediate break. Cap "busy" deferral (e.g. 10 min) so a long call still yields a non-intrusive reminder.
38. **Probe cost**: `SHQueryUserNotificationState`, `CGEventSourceSecondsSinceLastEventType`, and XScreenSaver `QueryInfo` are cheap (1–2 s polling fine); registry scan, `/proc` scan, and `pactl` spawn are heavier — throttle to 2–5 s and cache results; never run them on the main/UI thread.
39. **Error handling**: every platform probe returns defaults on failure (`idle 0`, `false`, `None`) and logs once; a failed probe must never stop the engine loop or crash the tray app.
40. **Autostart + `--minimized`**: when launched at login the main window should stay hidden. Check `std::env::args()` for the arg you passed to `tauri_plugin_autostart::init` / `Builder::arg` and skip `show_main`. On Linux the autostart entry is an XDG `.desktop` file; on macOS `LaunchAgent` is preferred over the deprecated AppleScript path.
41. **Single-instance ordering**: register `tauri_plugin_single_instance` **first** in the `Builder` chain; on Linux it claims a DBus name derived from the identifier (`org.{id}.SingleInstance`, dots/dashes → underscores) — Snap/Flatpak need DBus permissions or the plugin silently fails to deduplicate.
42. **Settings persistence**: store settings as JSON under `dirs::config_dir()/SaveEye/settings.json` (create dirs on first run, write atomically via temp file + rename); don't rely on the webview's `localStorage` for anything the Rust engine needs (the overlay windows have separate webview storage).

---

## References

- Tauri v2 prerequisites — https://v2.tauri.app/start/prerequisites/
- Tauri v2 system tray guide — https://v2.tauri.app/learn/system-tray/
- Tauri v2 window customization — https://v2.tauri.app/learn/window-customization/
- Tauri v2 capabilities — https://v2.tauri.app/security/capabilities/
- Tauri v2 config schema — https://schema.tauri.app/config/2
- Tauri v2 plugin docs — https://v2.tauri.app/plugin/autostart/ · https://v2.tauri.app/plugin/single-instance/ · https://v2.tauri.app/plugin/notification/
- Tauri 2.13.1 API docs — https://docs.rs/tauri/2.13.1/tauri/ (tray: `tauri::tray::TrayIconBuilder`, `TrayIcon`, `TrayIconEvent`; windows: `tauri::webview::WebviewWindowBuilder`, `WebviewWindow`, `tauri::window::Monitor`; menu: `tauri::menu::{Menu, MenuItem, PredefinedMenuItem}`; events: `tauri::Emitter`, `tauri::Listener`; `tauri::WindowEvent`, `tauri::CloseRequestApi`, `tauri::image::Image`, `tauri::AppHandle`, `tauri::Manager`)
- Tauri changelog (2.12.1 macOS private API no longer required, PR #16166 / commit `c9a3cb892`) — https://github.com/tauri-apps/tauri/blob/dev/crates/tauri/CHANGELOG.md
- `tauri-build` 2.8.1 source (`is_dev`, `DEP_TAURI_DEV`, `custom-protocol`) — https://docs.rs/crate/tauri-build/2.8.1/source/src/lib.rs
- `tauri-plugin-autostart` 2.7.0 — https://docs.rs/tauri-plugin-autostart/2.7.0/tauri_plugin_autostart/ · `fn.init` · `trait.ManagerExt` · `struct.Builder`
- `tauri-plugin-single-instance` 2.5.5 — https://docs.rs/tauri-plugin-single-instance/2.5.5/tauri_plugin_single_instance/fn.init.html
- `tauri-plugin-notification` 2.8.1 — https://docs.rs/tauri-plugin-notification/2.8.1/tauri_plugin_notification/struct.NotificationBuilder.html
- `system-idle-time` 1.0.4 — https://crates.io/crates/system-idle-time · https://github.com/SpikeHD/system-idle-time
- Win32 `GetLastInputInfo` — https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getlastinputinfo
- Win32 `QUERY_USER_NOTIFICATION_STATE` — https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ne-shellapi-query_user_notification_state
- Win32 `SHQueryUserNotificationState` — https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shqueryusernotificationstate
- `windows-sys` 0.101.0 — https://docs.rs/windows-sys/0.101.0/windows_sys/ (features list: https://docs.rs/crate/windows-sys/0.101.0/features)
- `winreg` 0.56.0 — https://crates.io/crates/winreg · https://github.com/gentoo90/winreg-rs
- Windows camera/mic registry technique (PowerToys VideoConference module; StackOverflow "How can I determine if a webcam is in use on Windows 10…") — https://stackoverflow.com/questions/61132854/how-can-i-determine-if-a-webcam-is-in-use-on-windows-10-without-activating-the-c
- Windows quiet hours / `NOC_GLOBAL_SETTINGS_TOASTS_ENABLED` discussion — https://stackoverflow.com/questions/35600128/get-windows-quiet-hours-from-win32-or-c-api
- `CGEventSourceSecondsSinceLastEventType` — https://docs.rs/objc2-core-graphics/0.3.2/objc2_core_graphics/fn.CGEventSourceSecondsSinceLastEventType.html · https://developer.apple.com/documentation/coregraphics/1454504-cgeventsourcesecondssincelastevent
- `CGWindowListCopyWindowInfo` — https://docs.rs/objc2-core-graphics/0.3.2/objc2_core_graphics/fn.CGWindowListCopyWindowInfo.html · https://developer.apple.com/documentation/coregraphics/1454852-cgwindowlistcopywindowinfo
- CoreAudio `kAudioDevicePropertyDeviceIsRunningSomewhere` — https://developer.apple.com/documentation/coreaudio/kaudiodevicepropertydeviceisrunningsomewhere
- `coreaudio-sys` 0.2.18 — https://crates.io/crates/coreaudio-sys · https://github.com/RustAudio/coreaudio-sys
- macOS activation policy / tray-only app — https://github.com/orgs/tauri-apps/discussions/6038 · https://github.com/tauri-apps/tauri/issues/9244 · https://docs.rs/tauri/2.13.1/x86_64-apple-darwin/tauri/enum.ActivationPolicy.html
- `x11rb` 0.14.0 screensaver extension — https://docs.rs/x11rb/0.14.0/x11rb/protocol/screensaver/trait.ConnectionExt.html · https://docs.rs/x11rb/0.14.0/x11rb/protocol/screensaver/struct.QueryInfoReply.html · XScreenSaver protocol: https://www.x.org/releases/X11R7.7/doc/screensaverproto/savers.html
- GNOME Mutter IdleMonitor (`org.gnome.Mutter.IdleMonitor.GetIdletime`) — https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/backends/meta-idle-monitor-dbus.c
- crates.io API (versions/features/deps as of 2026-12-23) — https://crates.io/api/v1/crates/&lt;name&gt;

