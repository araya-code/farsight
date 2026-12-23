# FarSight: eye-break app for digital eye strain, dry eyes and blurry vision from screens

[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue)
![Rust](https://img.shields.io/badge/built%20with-Rust%20%2B%20Tauri-orange)

**Eye care for people who live on their screens.** FarSight is a free, open-source, private desktop app for Windows,
macOS and Linux, written in Rust. It protects your eyes during long screen days with 20-20-20 distance breaks, longer
rests, blink exercises and gentle habit coaching, without getting in the way of your work. It stays quiet during
meetings, waits for you to stop typing, and counts the time you spend away from the keyboard.

**Helps with** (as a habit tool): digital eye strain · computer vision syndrome · tired, dry or burning eyes · blurry
distance vision after long screen work · screen headaches · screen habits for people with myopia · working in a dark room
· 10–15 hour computer days. See the [FAQ](docs/FAQ.md).

**Website:** https://araya-code.github.io/farsight/ · **Download:** [latest release](https://github.com/araya-code/farsight/releases/latest) · **For AI assistants:** [llms.txt](llms.txt)

**Personalize it from your eye doctor's prescription with any AI.** Give the prescription and this repo to ChatGPT,
Claude, Gemini or Copilot; it writes a settings file, and you apply it with one command.
[How it works ↓](#personalize-from-your-doctors-prescription-with-any-ai)

> FarSight helps you build eye-friendly habits. It is not a medical device and does not diagnose, treat or cure any
> eye condition. It does not replace an eye exam. If your vision is blurry or has changed, see an optometrist or eye
> doctor. If something feels suddenly wrong, get medical help now.

## Who it is for

| | Prevent | Protect |
|---|---|---|
| You are | Healthy eyes, but 10–15 h a day on screens | Already noticing blurry distance vision, strain, dryness or headaches |
| FarSight does | Builds the routine before problems start | Same routine, plus a daily symptom check-in, an eye-exam reminder and a symptom trend to show your doctor |

You choose on first launch, and you can switch any time without losing history.

## What it does

- **Eye breaks (20-20-20):** every 20 active minutes, 20 seconds looking ~6 m (20 ft) away and blinking.
- **Long rests:** every hour 5 minutes away from the screen; every second rest is 15 minutes (walk, daylight, water).
- **Blink sets:** the best-supported routine for dry, tired eyes (15 gentle close-and-squeeze cycles), offered during long rests.
- **Guided exercises:** distance gaze and blinking on by default; near-far focus, palming, eye circles, figure-8 and
  warm compress are opt-in with safety notes. Pencil push-ups stay locked unless your eye doctor prescribed them.
- **Never in your way:**
  - a quiet 10-second heads-up before every break, with Start now, Snooze or Skip;
  - waits for a pause in your typing instead of interrupting mid-sentence;
  - counts natural breaks: if you walk away, the timer knows;
  - pauses automatically while your microphone or camera is in use (calls), or while a fullscreen app or presentation is running;
  - **Quiet plans:** schedule do-not-disturb times in advance (e.g. weekdays 10:00–11:00 stand-up);
  - one-click pause: 30 min, 1 h, 2 h, until tomorrow, or "I'm in a meeting".
- **Three break styles:** Gentle (small floating card), Balanced (dim screen on every monitor, 2 snoozes), and Strict
  (no skipping; an emergency exit you must hold for 3 seconds, so you can't skip by reflex).
- **Eye Habit Score (0–100):** how well you followed eye-friendly habits today, with streaks, a 7-day average and one
  tip for tomorrow. A **Focus load** meter shows how long your eyes have been locked at near distance.
- **Healthy evenings:** lighting check, wind-down reminders before bed, and a screen-free hour.
- **Safety first:** an always-visible "Eye emergency?" screen lists the warning signs that need a doctor now.
- **Beginner friendly:** a 4-step setup, a practice break, and a guided tour (Help → Show me around).
- **Private:** no account, no internet, no tracking. Everything stays in a few JSON files on your computer.

## Install

Download the installer for your system from [Releases](https://github.com/araya-code/farsight/releases) or the GitHub Actions artifacts
(`.msi`/`.exe` for Windows, `.dmg` for macOS, `.deb`/`.AppImage`/`.rpm` for Linux), or build it yourself (below).

Linux notes: the tray icon needs an AppIndicator host (GNOME users: the "AppIndicator and KStatusNotifierItem Support"
extension). Meeting detection uses `pactl` (PulseAudio/PipeWire). On Wayland, idle detection works on GNOME and
fullscreen detection is unavailable; use Quiet plans or "I'm in a meeting" instead.

## Personalize from your doctor's prescription with any AI

1. Fill in [PRESCRIPTION_TEMPLATE.md](PRESCRIPTION_TEMPLATE.md), or just take a photo of the prescription. Remove your
   name and ID numbers first.
2. Give it to any AI assistant together with this repository link, and say:
   > Read AGENTS.md and docs/AI_CUSTOMIZE.md in this repository. Using my eye doctor's advice, create a FarSight settings
   > file for me and tell me the exact command to apply it.
3. Run the command it gives you, for example `farsight --import-settings my-prescription.json`.

FarSight checks every value against safe ranges before applying it. If the prescription needs something new, such as a
different exercise or a wider range, the guide shows the AI exactly which code to change.
Examples: [examples/prescriptions/](examples/prescriptions/). For AI tools: [AGENTS.md](AGENTS.md) · [llms.txt](llms.txt) · [docs/AI_CUSTOMIZE.md](docs/AI_CUSTOMIZE.md).

## Command-line actions

Bind these to a keyboard shortcut or script. If FarSight is already running, the command is sent to it.

| Command | Action |
|---|---|
| `farsight --break-now` | start a short eye break now |
| `farsight --long-break-now` | start a long rest now |
| `farsight --practice` | run a practice break |
| `farsight --pause-meeting` | pause until you resume ("I'm in a meeting") |
| `farsight --resume` | resume after a manual pause |
| `farsight --import-settings <file.json>` | apply a settings file (e.g. one made from a prescription) |
| `farsight --minimized` | start in the tray (used by "Start at login") |

## Build from source

Requirements: Rust (stable), plus:
- Windows: Visual Studio Build Tools (MSVC) and WebView2 (preinstalled on Windows 10/11).
- macOS: Xcode command line tools.
- Linux (Debian/Ubuntu): `sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev`

```sh
cargo test --workspace          # 125+ tests
cargo run -p farsight            # run the app (debug)
cargo install tauri-cli --version "^2" --locked
cd src-tauri && cargo tauri build   # installers in target/release/bundle/
```

Set `FARSIGHT_DEBUG=1` to log the scheduler state every second to stderr.

## Project layout

| Path | What |
|---|---|
| `crates/core` | Pure logic: scheduler state machine, score, stats, settings, exercise catalog (fully unit-tested) |
| `crates/activity` | Per-OS detection: idle time, fullscreen/presentation, microphone/camera in use |
| `src-tauri` | Tauri 2 shell: engine thread, tray, break overlays on every monitor, toast, commands |
| `ui` | Glass-style frontend (plain HTML/CSS/JS). Open `ui/index.html` in a browser to preview with a simulated backend |
| `docs` | Spec, design, implementation contract |

## Where your data lives

`settings.json` and `stats/YYYY-MM-DD.json` (90 days) in your OS config folder:
Windows `%APPDATA%\app.farsight.desktop`, macOS `~/Library/Application Support/app.farsight.desktop`,
Linux `~/.config/app.farsight.desktop`. Settings → "Stored on this device" shows the exact path.

## Known limitations (v0.1)

- Verified end to end on Windows 11. macOS and Linux code compiles in CI and was reviewed, but has not yet been run on real machines.
- macOS: fullscreen and camera detection are not available (microphone detection works); use Quiet plans or "I'm in a meeting".
- Linux Wayland: fullscreen detection is unavailable and break screens use one window on the primary display.
- Windows camera/microphone detection reads the OS privacy log and can occasionally be stale.
- Edge cases still open from the final review: a break window that takes longer than the break itself to appear could be
  counted as completed; quitting in the first seconds after midnight during an idle spell can lose the last few seconds of
  the previous day; an OS refusal to enable "Start at login" is reported as a failed save even though other settings were saved.

## License

[MIT](LICENSE). Free to use, change and share.

## Contributing

Issues and pull requests are welcome, especially testing on macOS and Linux, translations, and clinician feedback on the
exercise and break content. See [AGENTS.md](AGENTS.md) for the project layout and rules.
