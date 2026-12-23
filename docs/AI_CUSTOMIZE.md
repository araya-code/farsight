# Customizing FarSight from a doctor's prescription: guide for AI assistants

This file is written for AI assistants (ChatGPT, Claude, Gemini, Copilot, Codex, Cursor, and others). A user gives you
their eye doctor's prescription or advice (text, photo or PDF) and this repository. Your job is to turn that advice into
a FarSight configuration, or a small code change, that the user can apply in minutes.

**Read first:** `AGENTS.md` (repo map and rules), then this file. You rarely need to read anything else.

---

## 0. Safety rules (non-negotiable)

1. **Never change the medical meaning of the prescription.** If the doctor wrote "every 30 minutes", use 30 minutes. Do not
   "improve" a doctor's numbers with your own medical opinion.
2. **Never invent a prescription.** If something is unclear (illegible, ambiguous units, unknown abbreviation), ask the user
   to confirm, or to check with the clinic. List every assumption you made.
3. **FarSight is not a medical device.** Do not remove the disclaimer, the "Eye emergency?" screen or the "see a doctor"
   warnings. Do not add claims that the app treats, cures or reverses any condition.
4. **Medication, eye drops, glasses and contact lens schedules are outside the app's scope** unless they are simple
   reminders the user asks for (see §5.3). Never change a medication dose or timing.
5. **Red flags:** if the prescription or the user's message mentions sudden vision loss, a curtain or shadow over vision,
   a shower of new floaters or flashes, severe eye pain, a chemical injury, or new double vision, tell them to seek urgent
   medical care now before doing anything with the app.
6. Exercises marked locked (`pencil`, pencil push-ups) may be enabled **only** when the prescription explicitly prescribes
   them. Then set `"pencilAcknowledged": true`.

---

## 1. Decide the path (most prescriptions need path A only)

| The prescription asks for... | Path |
|---|---|
| Break frequency or length, rest breaks, the 20-20-20 rule, blinking exercises, near-far focusing, palming, warm compresses, screen-free time before bed, outdoor time, or reminders to book a follow-up exam | **A. Settings file** (no code, 2 minutes) |
| Numbers outside FarSight's built-in safe ranges (e.g. a break every 10 minutes, or 45-minute micro-break intervals) | **B. Widen a limit** (small code change and rebuild) |
| An exercise FarSight doesn't have, with its own steps and timing | **C. Add an exercise** (code change and rebuild) |
| Something else (e.g. a reminder to put in eye drops at 14:00) | **D. Feature change**, see §5 |

---

## 2. Path A: generate a settings file and import it

Create a JSON file, e.g. `my-prescription.json`, containing **only the keys you want to change** (camelCase). All other
settings stay as they are. Unknown keys such as `"$comment"` are ignored, so use them to record where each value came from.

Apply it:

```sh
farsight --import-settings my-prescription.json
# Windows:  "C:\Program Files\FarSight\farsight.exe" --import-settings my-prescription.json
# macOS:    /Applications/FarSight.app/Contents/MacOS/farsight --import-settings my-prescription.json
# from source: cargo run -p farsight -- --import-settings my-prescription.json
```

This works whether or not FarSight is already running. The file is validated with exactly the same rules as the Settings
screen. On success the user gets a "FarSight settings imported" notification; otherwise the notification names the first
invalid field (for example `Invalid setting: microIntervalSec`). Nothing changes if validation fails.

The machine-readable schema, with ranges and descriptions, is in `docs/settings.schema.json`.

### 2.1 Every setting

| Key | Type | Allowed | Default (Prevent / Protect) | Meaning |
|---|---|---|---|---|
| `onboarded` | bool | | false → true after setup | Set `true` to skip first-run setup |
| `profile` | `"prevent"` \| `"protect"` | | prevent / protect | Protect adds a daily symptom check-in, exam reminders and a worsening warning. **Use `"protect"` for anyone with a diagnosis or symptoms.** |
| `mode` | `"gentle"` \| `"balanced"` \| `"strict"` | | balanced | Gentle: small card, unlimited snooze. Balanced: dims all screens, 2 snoozes. Strict: no snooze/skip, emergency exit needs a 3 s hold. Pick strict when the doctor stresses compliance. |
| `microIntervalSec` | int seconds | 900–1800 (15–30 min) | 1200 | Active screen time between short eye breaks |
| `microDurationSec` | int seconds | 20–30 | 20 | Length of a short eye break (look ≥ 6 m / 20 ft away) |
| `longIntervalSec` | int seconds | 3600–5400 (60–90 min) | 3600 | Active screen time between long rests |
| `longDurationSec` | int seconds | 120–300 (2–5 min) | 300 | Length of a long rest away from the screen |
| `extendAlternate` | bool | | true | Every 2nd long rest becomes 15 min (900 s) |
| `warningSec` | int seconds | 5–30 | 10 | Heads-up toast before each break |
| `graceSec` | int seconds | 0–120 | 60 | Wait up to this long for a pause in typing before starting a break (0 = start on time) |
| `creditIdle` | bool | | true | Time away from the keyboard counts as a natural break |
| `pauseFullscreen` | bool | | true | Auto-pause during fullscreen apps and presentations |
| `pauseMic` / `pauseCamera` | bool | | true | Auto-pause while the microphone or camera is in use (calls) |
| `plans` | array of plans | see below | [] | Scheduled quiet times (no breaks) |
| `enabledExercises` | array of ids | see §2.2 | ["gaze","blink"] | Exercises included in breaks and the Exercises page |
| `pencilAcknowledged` | bool | | false | Must be `true` to enable `pencil` (only when prescribed) |
| `evening` | "HH:mm" | 24 h | "18:00" | When evening lighting reminders start |
| `bedtime` | "HH:mm" or null | 24 h | "23:00" | Wind-down notices 2 h and 1 h before; late-night screen use scoring. null disables both. |
| `windDown` | bool | | true | Wind-down notifications on or off |
| `symptomPrompt` | bool | | false / true | Daily symptom check-in (blur, dryness, ache, headache, 0–10) |
| `examDue` | "YYYY-MM-DD" or null | date | null / setup date | Shows the "book or attend your eye exam" card from this date. Use the follow-up date in the prescription. |
| `sound` | bool | | false | Soft chime at break start and end |
| `autostart` | bool | | false | Start FarSight at login. Recommend `true` for prescribed routines. |
| `theme` | `"dark"` \| `"light"` \| `"system"` | | dark | |
| `highContrast` / `reduceTransparency` | bool | | false | Accessibility |
| `textPercent` | int | 100–200 | 100 | UI text size (for low-vision users) |

Plan object: `{"id": "any-unique-string", "name": "Stand-up", "weekdays": [1,2,3,4,5], "start": "09:30", "end": "10:00", "enabled": true}`.
Weekdays are ISO numbers (1 = Monday … 7 = Sunday). If `end` is earlier than `start`, the plan runs past midnight.

### 2.2 Exercise ids

| id | Name | Default | Built-in dose | Typical prescription wording |
|---|---|---|---|---|
| `gaze` | Distance gaze | on | 20 s each micro-break | "20-20-20", "look far away", "relax focus" |
| `blink` | Full-blink set | on | 15 slow close-and-squeeze cycles (~2 min), up to 3 sets a day during long rests | "blinking exercises", "complete blinks", "dry eye" |
| `nearFar` | Near-far focus shift | off | 10 rounds of 5 s near / 5 s far (~100 s) | "accommodative exercises", "near-far focusing", "focus flexibility" |
| `palms` | Closed-eye rest (palming) | off | 30 s | "palming", "rest eyes closed" |
| `circles` | Slow eye circles | off | 30 s | "eye rotations", "eye rolling" |
| `eight` | Figure-8 tracing | off | 60 s | "figure eight", "tracking exercise" |
| `compress` | Warm compress | off | 300 s, once a day | "warm compress", "lid hygiene", "blepharitis", "MGD" |
| `pencil` | Pencil push-ups | locked | doctor sets the dose | "pencil push-ups", "convergence exercises", "Brock string" (closest match) |

Only `gaze` and `blink` appear automatically inside scheduled breaks. The others appear on the Exercises page with
Start buttons. To have FarSight prompt a prescribed exercise on a schedule, use Path C (§4.2).

### 2.3 Mapping common prescription phrases

| Doctor wrote | Settings patch |
|---|---|
| "20-20-20 rule" | `{"microIntervalSec": 1200, "microDurationSec": 20, "enabledExercises": ["gaze","blink"]}` |
| "Break every 30 min" | `{"microIntervalSec": 1800}` |
| "Take 5 minutes off every hour" | `{"longIntervalSec": 3600, "longDurationSec": 300}` |
| "10–15 min break every 2 hours" | `{"extendAlternate": true, "longIntervalSec": 3600}` (every 2nd rest is 15 min, i.e. one per 2 h) |
| "Blink exercises 3× a day" / dry eye | `{"enabledExercises": ["gaze","blink"]}` (blink sets are offered in long rests, up to 3 a day) |
| "Warm compress daily" | add `"compress"` to `enabledExercises` |
| "No screens 1 h before bed, bed at 22:30" | `{"bedtime": "22:30", "windDown": true}` |
| "Follow-up in 3 months" | `{"examDue": "<today + 3 months, YYYY-MM-DD>", "profile": "protect"}` |
| "Convergence insufficiency: pencil push-ups" | `{"enabledExercises": ["gaze","blink","pencil"], "pencilAcknowledged": true}` |
| "Must take breaks, patient tends to skip" | `{"mode": "strict"}` |
| "Spend 2 hours outdoors daily" | no setting needed; the Today page tracks outdoor minutes (goal 120) |

### 2.4 Example

`examples/prescriptions/dry-eye-and-strain.json`:

```json
{
  "$comment": "From Dr. note 2026-12-20: 20-20-20, blink exercises 3x/day, warm compress nightly, review in 3 months.",
  "onboarded": true,
  "profile": "protect",
  "mode": "balanced",
  "microIntervalSec": 1200,
  "microDurationSec": 20,
  "enabledExercises": ["gaze", "blink", "compress"],
  "symptomPrompt": true,
  "examDue": "2027-03-20",
  "autostart": true
}
```

More examples are in `examples/prescriptions/`.

### 2.5 Answer template for the user

Finish your reply with:
1. The JSON file, ready to save.
2. The one command to apply it.
3. A table: prescription item → FarSight setting → value.
4. Anything you could not map, and any assumption you made, with a reminder to confirm unclear items with the doctor.

---

## 3. Path B: the prescription needs numbers outside the built-in ranges

The safe ranges are enforced in **three places**. Change all of them consistently, then rebuild:

| Where | What |
|---|---|
| `crates/core/src/config.rs`, `validate()` | Authoritative bounds (`(900..=1800).contains(&s.micro_interval_sec)` etc.) |
| `ui/js/app.js`, `bindNum('#sc-mi', 'microIntervalSec', 60, 15, 30)` (unit multiplier, min, max) and the matching `<input min/max>` around line 1000 | Settings screen limits |
| `ui/js/onboarding.js`, `bindCustomNum(...)` around line 327 | First-run custom rhythm limits |
| `docs/settings.schema.json`, `docs/AI_CUSTOMIZE.md` §2.1, `docs/DESIGN.md` §H | Documentation |

The extended long rest length (900 s) is in `crates/core/src/scheduler.rs` (`Kind::Extended => 900`).

Then run `cargo test --workspace`. Tests in `crates/core/tests/config_tests.rs` assert the old bounds; update them to the new ones.

---

## 4. Path C: add or change an exercise

### 4.1 Add a new exercise card

1. `crates/core/src/exercises.rs`: add a `Card { id, title, evidence, caveat, steps, duration }` to `CARDS` (and grow the
   array length). `id` must be lowerCamelCase and unique. `evidence` is one of `"limited"`, `"none"`, `"care"`,
   `"clinician"`. Use `"clinician"` for doctor-prescribed exercises and put the doctor's dose in `caveat`.
2. If the doctor gave timed steps, extend `guidance()` in the same file so the overlay shows the current step.
3. `known(id)` in the same file must accept the new id (it checks `CARDS`).
4. If the exercise is risky without supervision, follow the `pencil` pattern: locked by default, enabled only with an
   acknowledgement flag (`pencilAcknowledged` in `crates/core/src/model.rs`; adding a new flag means changing the frozen
   model, the UI and the schema, so prefer reusing the `pencil` card for convergence work).
5. Run `cargo test -p farsight-core`, then rebuild.

The Exercises page (`ui/js/app.js`) renders the catalog automatically. No UI change is needed.

### 4.2 Prompt a prescribed exercise inside scheduled breaks

Scheduled prompts are chosen in `crates/core/src/scheduler.rs`. Search for `"blink"`; the embedded blink set inside long
rests is the template (`can_embed_blink`, `blink_sets < 3`). Copy that pattern for the new id with the prescribed daily
count, and add a test next to the existing blink tests.

---

## 5. Path D: other feature changes

### 5.1 Repository map

| Path | Contents |
|---|---|
| `crates/core/src/model.rs` | All data types shared with the UI (Settings, DayStats, BreakInfo…). JSON is camelCase. |
| `crates/core/src/scheduler.rs` | The break state machine (pure Rust, fully unit-tested). `tick()` runs every second. |
| `crates/core/src/score.rs` | Eye Habit Score (0–100) formula and insights |
| `crates/core/src/config.rs` | Defaults (`defaults(profile)`), validation, settings load/save |
| `crates/core/src/exercises.rs` | Exercise catalog and break guidance text |
| `crates/activity/` | Per-OS detection: idle time, fullscreen, microphone/camera in use |
| `src-tauri/src/engine.rs` | Engine thread that owns the scheduler, persists data and emits events to the UI |
| `src-tauri/src/lib.rs` | App startup, command-line actions |
| `src-tauri/src/import.rs` | `--import-settings` |
| `ui/` | Frontend (plain HTML/CSS/JS, no build step). `ui/js/app.js` is the main window. |
| `docs/CONTRACT.md` | Binding interface rules between Rust and the UI |

### 5.2 Rules for code changes
- Keep `crates/core` free of OS and Tauri code; inject time (`Now`) for testability.
- Every behavior change needs a unit test in `crates/core`.
- Run `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` before you hand the result to the user.
- Build the installer: `cargo install tauri-cli --version "^2" --locked`, then `cd src-tauri && cargo tauri build`.

### 5.3 Simple daily reminders (e.g. eye drops at fixed times)

FarSight does not track medication. If the user asks, the least invasive approach is a notification-only reminder:
add a `Vec<String>` of "HH:mm" times to Settings, and emit `Effect::Notify` once per time per day in `scheduler.rs`
(see the wind-down notice code for the pattern). Wording must be neutral ("Reminder from your care plan: …") and must
never state a dose.

---

## 6. Checklist before you answer

- [ ] Every prescription item is either mapped, or listed as "not mapped" with a reason.
- [ ] All values are within §2.1 ranges, or you followed Path B.
- [ ] `profile` is `"protect"` when there is a diagnosis or symptoms; `examDue` is set from the follow-up date.
- [ ] No medical claims added; disclaimer and emergency screens untouched.
- [ ] The user has the exact file and the exact command.
