# FarSight implementation contract (binding; senior-engineer decisions on top of DESIGN.md)

When DESIGN.md and this file disagree, THIS FILE WINS.

## 1. Layout and ownership

```
Cargo.toml                 workspace (members: crates/core, crates/activity, src-tauri)
crates/core/               farsight-core: PURE logic, no tauri, no OS APIs (file IO only in config.rs/stats.rs)
  src/model.rs             IPC types (FROZEN: only the orchestrator edits)
  src/scheduler.rs         state machine         (W1)
  src/score.rs             Eye Habit Score       (W1)
  src/stats.rs             day stats persistence (W1)
  src/config.rs            settings defaults/validate/load/save (W1)
  src/exercises.rs         catalog + guidance text (W1)
  tests/*.rs               black-box tests       (W5)
crates/activity/           farsight-activity: per-OS idle / fullscreen / mic / camera (W3)
src-tauri/                 Tauri 2 shell: engine thread, commands, tray, windows, persistence calls (W2)
ui/                        static frontend, vanilla HTML/CSS/JS, no npm, no bundler (W4)
```

Public function signatures in crates/core/src/*.rs and crates/activity/src/lib.rs are the API. Implementers
replace the `todo!()` bodies and may add private items and NEW pub items, but must not change or remove existing
pub signatures. Model types in model.rs are frozen.

## 2. Decisions that override DESIGN.md

1. **Modes.**
   - Gentle: one floating card window (420×320 logical, centered on the primary monitor, not fullscreen). Snooze (120 s) unlimited, Skip, Esc = skip.
   - Balanced (default): fullscreen dim overlay on every monitor, card on every monitor. Snooze (120 s) max **2** per opportunity, then `canSnooze=false`. Skip allowed. Esc = skip.
   - Strict: fullscreen overlay on every monitor. `canSnooze=false`, `canSkip=false`. Only exit = **Emergency exit**
     button which the UI requires to be **pressed and held 3 s** (prevents reflex skipping) and then sends
     `break_action {action:"emergency"}`; recorded as skipped. Esc does nothing. Never disable Quit from the tray.
2. **Snooze** postpones by 120 eligible work seconds; then a fresh warning (warningSec) is shown.
3. `ScheduleState.currentRunSec` (unbroken near-work seconds, resets after ≥300 s of rest/away) and
   `Snapshot.platform` were added to DESIGN G types.
4. Practice (`start_break {kind:"practice"}`) = synthetic 5 s warning → 10 s rest; never touches stats; allowed in setup and work.
5. While `settings.onboarded == false` the scheduler stays in `setup` phase (no breaks). Saving settings with onboarded=true moves it to `work`.
6. Sound: no audio files. The shell emits event `chime` (payload `null`) for `Effect::Chime`; **main window** plays a soft
   WebAudio tone (sine 528 Hz→396 Hz, 0.6 s, gain ≤0.15) only if settings.sound.
7. Notifications (wind-down, continuous-use nudge, daily limits, exam reminder) via tauri-plugin-notification, at most one per 10 min.
8. Tray tooltip updates every second: `"Eye break in 12:40 · Long rest in 32:40"` or `"Paused · In a meeting"`.
   On macOS also `set_title` with `"12:40"`. Tray icon: static app icon (dynamic ring icon is optional nice-to-have).
9. App startup: create `main` window hidden; show it if `onboarded == false` or the process was NOT started with
   `--minimized` (autostart passes `--minimized`). Closing main hides it (prevent_close). Second instance launch shows main.
10. `pauseUntil` is LOCAL wall-clock time `YYYY-MM-DDTHH:MM:SS` without an offset (overrides DESIGN G "RFC3339 with offset"); the scheduler only knows local civil time.
11. All IPC runs through ONE engine thread that owns the Scheduler (crossbeam channel + 1 s tick). Commands send a
    request with a reply channel and block ≤2 s for the answer. Never call UI/tray from inside a lock.

## 3. Windows (labels → files)

| label | file | created | properties |
|---|---|---|---|
| `main` | `index.html` | at startup (hidden unless rule 9) | 1080×760, min 720×520, decorations true, transparent false, center |
| `toast` | `toast.html` | lazily on first warning, then hidden/shown | 370×150, decorations false, transparent true, always_on_top, skip_taskbar, focused false, resizable false, top-right of primary work area inset 20 |
| `overlay-<n>` | `overlay.html?display=<n>&count=<N>` | on break start, one per monitor (Gentle: only overlay-0 as a 420×320 card) | decorations false, transparent true, always_on_top, skip_taskbar, focused(n==0), resizable false, position/size = monitor physical bounds set AFTER build; close requests prevented (route to skip for Gentle/Balanced, ignore for Strict); hidden on break-end |

## 4. Commands (window.__TAURI__.core.invoke) — exactly DESIGN G table, plus:

| name | args | returns |
|---|---|---|
| `get_snapshot` | `{}` | `Snapshot` |
| `get_insights` | `{}` | `Insights` |
| `save_settings` | `{settings}` | `Settings` (validated; also applies autostart) |
| `start_break` | `{kind}` | `TickPayload` |
| `break_action` | `{id, action}` | `TickPayload` |
| `start_exercise` | `{exerciseId}` | `TickPayload` |
| `pause` | `{duration}` | `TickPayload` |
| `resume` | `{}` | `TickPayload` |
| `save_check_in` | `{check}` | `Insights` |
| `open_main` | `{section}` | `null` |
| `hide_window` | `{}` | `null` — hides the calling window (used by toast "×") |
| `quit_app` | `{}` | `null` |

Errors are plain strings (`"Invalid setting: microIntervalSec"`, `"Break changed"`, `"Action unavailable"`, `"Could not save changes"`).

## 5. Events (Rust → JS via emit to all windows)

`tick` (TickPayload, every second + after each mutation), `prebreak` (BreakInfo), `break-start` (BreakInfo),
`break-end` (BreakEnd), `settings-changed` (Settings), `stats-changed` (Insights), `navigate` (Section), `chime` (null).
UI must subscribe before calling get_snapshot and ignore ticks with an older `seq`.

## 6. Dev/testing

- Build: `cargo build -p farsight` from repo root. Run: `target/debug/farsight.exe`.
- Use a private target dir per worker: `CARGO_TARGET_DIR=<a folder outside the repo>/farsight-<worker-id>` (if the repo is in a synced folder such as OneDrive, never put target/ inside it).
- Cross-platform compile check for pure crates: `cargo check -p farsight-core -p farsight-activity --target x86_64-unknown-linux-gnu` and `--target aarch64-apple-darwin` (targets installed).
- UI can be opened directly in a browser: `ui/js/mock-tauri.js` installs a fake `window.__TAURI__` when the real one is absent.
