# FarSight desktop design · v1

## Open decisions

- Use the research day (5 min hourly, every second long rest 15 min) for both profiles. Keep the original 2 min option as “Shorter rests”. Durations and scores are habit choices, never safety thresholds. Clinical review of the supplied copy, especially emergency guidance, is pending.
- A quiet input device can mean reading. Label inferred rests, offer an off switch and never infer gaze. Detection and overlay coverage require native QA. Strict is a commitment aid, never an OS lock.
- Ship the full routine immediately with optional prompts embedded in existing surfaces. Week-by-week introduction, cross-device sync and calendar integration can wait.

## A. Product

Prevent is for someone working long days who wants a routine before discomfort starts. Protect is for someone already noticing distance blur, strain or dryness who wants to keep working while arranging care. Both can change routines without losing history. Never promise prevention, reversal or treatment.

Design around predictable timing, a safe exit, private local data, and one useful action at a time. MVP includes the six sections below, two timers, guided cards, inferred rests, protected periods, tray controls, three modes, practice, exam and safety guidance, optional symptom log and transparent daily scoring. Later add per-app rules for builds/games, calendar busy periods, optional export, editable custom cards and correction of inferred rests. No camera capture, key logging or automatic display changes.

Build on Stretchly and BreakTimer’s flexible schedules, Workrave’s idle awareness, Safe Eyes and EyeLeo’s guidance and LookAway’s typing deferral. Differentiate through the combination of visible reasons for waiting, scheduled exceptions, an exit on every display and a habit explanation alongside separate symptoms. Compare unwanted interruptions per active hour and eligible completion rate in scripted sessions before making competitive claims.

## B. Journeys

1. First launch opens main, timers stopped. “What brings you here?” → “Prevent · Build a routine” or “Protect · I already feel discomfort”. Show the disclaimer below and persistent “Eye emergency?”.
2. “How do your eyes feel?” Optional four ratings as on Today. “Skip for now” stores nothing. Offer a private checklist for age, glasses/contacts, diabetes, medicines, injury, surgery and diagnosed conditions to discuss at an exam. Never store checklist details. “Something changed suddenly” opens safety immediately.
3. “Choose your rhythm” → Recommended, Shorter rests or Custom (H). Preview next three breaks, bedtime and Add quiet time. “How should breaks appear?” shows the C mode table. Strict needs “I understand how to exit” after preview. Back retains draft. Save on Finish. Reopening an unfinished setup starts again.
4. “Try a practice break” shows the real warning, Start now or a simulated Snooze, then five seconds of rest with End practice. Skip practice available except for Strict preview. Practice never affects stats. Finish → Today.
5. Help → “Show me around” replays a keyboard-accessible anchored tour. Highlight countdown (“Only active time counts”), Pause (“Protect a call”), Schedule (“Plan quiet hours”), Exercises (“Try one safely”), score (“See what counted”), tray illustration (“Close the window to keep reminders running” when supported), then practice. Next, Back, End tour, Escape and step n of 7. Return focus on exit. Pause scheduling during the tour via local draft before onboarding or manual pause during replay, restoring the previous pause on exit (replay only when running, use 30 min pause and resume only if still owned).

Daily start → setup checklist → quiet tray → warning → safe gap → guided rest → automatic return. No confirmation to resume. Offer daylight outside starting with 20–30 min, building toward 120 min, UV protection and never looking at the sun. Suggest two 30 min screen-free meals including phones and a longer block on days off. At evening time show lighting check again. Two hours before bed “Wrap up demanding work”, one hour before “Ready for a screen-free hour?” with “Done for today” pausing until tomorrow. Suggest 7+ hours of sleep for adults 18–60. These are inline Today/tray hints, coalesced into the next available prompt, never queued popups. At 60/120 continuous minutes suggest a five-minute rest / longer walk. At 10/12/14 active hours suggest finishing soon / reducing remaining screen work / “Please stop when you can.” Show only highest current priority after safety.

Protect offers the daily check on first Today visit, dismissible for that date. A higher value on any item vs previous saved report shows “Please get your eyes checked” above the score regardless of band. Any distance blur also surfaces exam guidance. Exam card due immediately in Protect, repeats every seven local dates after “Remind me next week” until “Exam complete”. “Already booked” lets user set appointment date. Explain taking screen distance, hours, symptom history and asking about focusing spasm, eye teaming, dry eye and cycloplegic assessment. With blurry distance vision check legal eyesight requirements before driving.

## C. Surface inventory and copy

Main, 1080 × 760 logical px, min 720 × 520, scrolling content. Sidebar FarSight, Today, Exercises, Schedule & Focus, Insights, Settings, Help / Tutorial, persistent Eye emergency?. Selected row marked with icon and fill. Close hides to tray when reachable.

| Section | Contents and interaction |
|---|---|
| Today | Local date, Running / reason + end time or “Until activity returns”, Pause / Resume. “Next eye break” or “Next long rest”, mm:ss, duration, secondary long timer, Start break, Blink set. Eye Habit Score ring opens Insights. Active time, completed, skipped, inferred count. “Desk check” and “Time outside” (edit total minutes), symptom and exam cards, one contextual tip. Empty states in E. |
| Exercises | Enabled first. Card title, evidence, dose, caveat, numbered steps, Include switch, Preview, Start for enabled timed cards. “Stop if uncomfortable” and safety rules always visible. Locked cards explain why. |
| Schedule & Focus | Micro interval and length, hourly interval and length, Extend every second rest switch, mode preview, warning and quiet gap, idle and detection toggles with live Available / Unavailable, evening and bedtime. “Quiet plans” list active/next, Add, Edit, Disable, Delete with confirmation. Named plan form, Mon–Sun chips, start/end local time, overnight preview, Save / Cancel. Reject empty days and equal times. |
| Insights | Today / last seven dates, daily score and denominator detail, streak, seven-day mean, active and longest session, guided vs inferred, skipped, snoozed, blink sets, outdoor minutes. Separate “How you felt” four labelled trend lines with accessible date/value table, gaps for missing values. “Log symptoms” sliders 0 none to 10 worst for distance blur, dryness/burning, ache, headache. Require all four explicit choices, Save / Skip. |
| Settings | Profile, check-in and exam controls, bedtime reminders, start at login, sound, theme, higher contrast, reduce transparency, text size. “Restore recommended routine” previews changes before Save. Dirty forms Save / Cancel, inline validation, retry errors without losing edits. “Stored on this device” and file location. |
| Help / Tutorial | Tour, practice, tray guide, capability limits, workstation guide, disclaimer, “When to get help”. |

Desk check uses the six questions in E, Yes / No, save each group of three together. Guide suggests a soft indirect lamp, match brightness to nearby paper, lower brightness at night, optional warmth for comfort, window to side, no reflected lights, clean weekly, highest comfortable refresh ≥60 Hz. Screen 50–100 cm away, centre 15–20° down, raised laptop with separate keyboard/mouse, zoom 125–150% if leaning, current glasses. Relax shoulders, drink to thirst. Avoid drafts, smoke and dust, consider humidity in dry air. “If your eyes often feel dry, ask your eye doctor or pharmacist whether lubricating drops suit you.” Consider glasses on long days, never nap in contacts unless prescribed.

**Toast** · 370 × 144 at work-area upper right inset 20 on active display (primary fallback), silent by default, never takes focus. “Eye break in 10s” / “Long rest in 10s”, duration, Start now, mode actions. During grace “Waiting for a pause”, then “Break ready”. Hide on protection, idle qualification or start. Tray duplicates actions.

**Overlay** · dim warm backing, central card, kind, remaining mm:ss, progress line, single instruction and secondary cue, optional start/end chime once across displays. Micro “Look into the distance” / “Find something 6 m (20 ft) away. Blink gently five times.” Long “Step away from the screen” / “Stand, relax your shoulders and look far away.” First minute distance, then “Move around. Drink if thirsty.” Extended “Take a walk outside if you can.” Offer blink set within long if ≥120 s left and fewer than three today. Show cycle n/15 with optional audio, no need to watch. Return to long card automatically. Never require input for completion. Emergency exit and Eye emergency? always available, latter exits first and opens safety. Never animate a bright flash.

| Mode | Presentation | Warning and active actions |
|---|---|---|
| Gentle | Floating nonactivating card on one display | Snooze 2 min unlimited, Skip, close/Esc skips |
| Balanced | All displays dimmed | Snooze 2 min once per opportunity then hide it, Skip, Esc skips |
| Strict | All displays dimmed after preview | No ordinary skip or snooze. Escape or Emergency exit immediately ends, records skip. Never trap OS switching or disable Quit. |

Manual exercises and practice always have Stop, no snooze. Overlay close routes through the same exit handler. Snooze mid-rest restarts full duration. “Skipping keeps this stretch of close work going. A short look away is still useful.” No guilt dialog.

**Tray/menu bar** · tooltip “Eye 12:40 · Long 32:40” or reason. Menu Open FarSight, disabled live status, Start eye break, Start long rest, current actions, Pause submenu (30 min, 1 h, 2 h, Until tomorrow at local midnight, I’m in a meeting until manually resumed), Resume manual pause, Settings, Eye emergency?, Quit. Automatic pauses identify source and link to Edit plan or detection setting. Resume never overrides other causes.

**Exercise catalog** · stable ids below. Use supplied medical notes §3 steps and caveats. Before any exercise show “Stop for pain, double vision, dizziness, nausea, headache, new flashes or floaters. Never press on your eyes or practise while driving. Ask your doctor first after surgery or injury or with eye disease.” Exercises cannot cure myopia or replace glasses.

| id | Default and timing | Steps |
|---|---|---|
| gaze | on, limited, 20 s | Light the room, look 6 m away or farthest available, relax without forcing sharpness, blink normally. |
| blink | on, limited, 120 s | Relax, gently close 2 s, open 2 s, close with comfortable lid squeeze 2 s, open and relax 2 s. Repeat 15 times up to three sets daily. Never squeeze hard, skip after eye or eyelid surgery. |
| nearFar | off, limited, 100 s | Ask examiner first. Alternate thumb at 30–40 cm and target 6 m away, 5 s each ×10, at most twice daily. |
| palms | off, no evidence, 30 s | Clean warm hands cupped over closed eyes without touching eyes. Breathe slowly. |
| circles | off, no evidence, 30 s | Head still, slow comfortable circle, three each way. Stop if dizzy. |
| eight | off, no evidence, 60 s | Imagine sideways eight 3 m away, trace slowly, reverse halfway. |
| compress | off, care only, 300 s | Once daily, clean wrist-tested warm cloth, lenses out, never hot, no pressure or painful red eye. |
| pencil | locked, no timer | Only show clinician guidance after “My eye doctor told me to”. No app dose or automatic inclusion. |

Only gaze and blink enter scheduled prompts. Disabled gaze → “Rest away from the screen.” Disabled blink removes blink cues. Other switches enable manual practice only.

### Safety screen · verbatim supplied copy

### Short disclaimer
> FarSight helps you build eye-friendly habits. It is not a medical device and does not diagnose, treat or cure any eye condition. It does not replace an eye exam. If your vision is blurry or has changed, see an optometrist or eye doctor. If something feels suddenly wrong, get medical help now.

### See a doctor

> **Get emergency help now** (emergency number or nearest emergency department; do not drive yourself) if you have:
> - Sudden loss of vision, or suddenly much worse vision, in one or both eyes
> - A dark curtain or shadow across your vision
> - A sudden shower of new floaters or flashes of light
> - Severe eye pain, or a red painful eye with blurred vision, halos around lights, nausea or vomiting
> - Pain when looking at light
> - An eye injury, something stuck in the eye, or a chemical splash (rinse with clean water straight away)
> - New double vision, or vision change with a bad headache, weakness, face drooping or trouble speaking
>
> **Get urgent advice the same day** if you have:
> - A few new floaters or flashes, or any increase in them
> - A red or painful eye, especially if you wear contact lenses (take them out)
> - New sensitivity to light
>
> **Book an eye exam soon** if you have:
> - Blurry distance vision (yes, this is you: book it now)
> - Headaches, eye ache or dryness that lasts more than a few weeks
> - Symptoms that do not improve with breaks



## D. Visual system

| Token | Dark default | Light |
|---|---|---|
| canvas / solid | #101318 / #1B2129 | #E9EFEE / #F8FAF9 |
| ink / secondary | #EDF1F4 / #ACB7C4 | #182D32 / #455D63 |
| action / on-action | #92DCC8 / #102D29 | #146657 / #F5FAF8 |
| attention | #F1C481 | #80480B |
| hairline | white 12% | navy 15% |

System-ui, -apple-system, BlinkMacSystemFont, Segoe UI, sans-serif. Body 16/24, captions 14/20, headings 26/32 weight 600, timers 56/60 tabular. Eight px spacing grid, radii 12 controls, 20 cards, 28 shell, pill status. Frosted surfaces use 84% solid over restrained teal and indigo radial gradients, 1px hairline, inset top highlight white 6%, shadow 0 16px 40px black 18%, backdrop blur 24px saturate(115%), 12px on controls. Use solid if unsupported, reduced transparency or increased contrast. Keep text over controlled backing even on bright desktops. Motion 160 ms opacity/ease-out, no looping effects, disable transitions under prefers-reduced-motion. Honor forced colors. Aim 4.5:1 text and 3:1 controls. Visible 3px focus outline, 44px targets, semantic buttons, Tab order follows reading order, arrows in radio groups, Escape closes dialogs, restore focus. Announce changes once, never every second. Rem sizing 100–200%, collapse grids and scroll, never crop exit.

## E. Eye Habit Score

“How well you followed eye-friendly habits today. It does not measure your eyes or diagnose anything.” Show score /100, band, resolved counts, one actionable tip. Let f be clamped to [0,1]. Omit missing parts entirely. Round half up once, 100 × sum(weight × f) / sum(included weights). No denominator, or <1800 active seconds with no resolved opportunities → null “Not enough data”. No tracked activity all day → “Rest day”.

| key | weight | f and eligibility |
|---|---:|---|
| micro |20| microDone / microDue when due >0 |
| quality |10| quietDone / qualityDue when measurable opportunities >0, skips contribute zero. Idle is an estimate of input inactivity only. |
| long |20| longDone / longDue including extended when due >0 |
| continuous |15| (10800 − longestSec)/7200 if activeSec >0 |
| blink |10| blinkSets / 3 when enabled and first offer made or set logged |
| late |10| 1 − lateSec/3600 once any tracked time in hour before configured bedtime, or at close of tracked day with bedtime enabled |
| outdoor |5| outdoorMin / 120 if entered including explicit zero |
| light |5| true count / 3 for room light on, screen not glaring, no reflections |
| posture |5| true count / 3 for arm’s length, top at or below eyes, text readable without leaning |

80–100 “Great”, 60–79 “Good”, below 60 “Try one change tomorrow”. Tip from largest missing weighted points, ties table order, e.g. “Try a lamp beside your screen.” If perfect “Keep your usual rhythm.” Last seven local dates including today, mean of non-null rounded scores rounded half up. Streak = consecutive scored dates ≥80 ignoring nulls, through yesterday plus today if qualified, only close a miss at midnight. “Three steady days. Your next break can help keep that going.” No threats, no points for longer work. Symptoms never enter the formula.

## F. Engine

lib.rs wires single instance, plugins, storage and a 1 Hz worker using Instant and local chrono time. config.rs validates/migrates. activity.rs implements ActivitySource::sample → idle seconds and optional fullscreen/presentation, mic, camera flags by target. Poll input each second and expensive probes every 5 s off UI thread with timeout. Never collect content. scheduler.rs is pure Rust (state + event → state + effects), no Tauri, injected clocks and samples. exercises.rs owns catalog and timed step lookup. stats.rs reduces outcomes into dates, score.rs pure E. commands.rs validates window and arguments, serializes requests through same engine queue as tray.rs. windows.rs executes effects on main thread after state commit, emits snapshots, positions physical monitor bounds after creation, reconciles hotplug. No lock held across UI, file or IPC callbacks.

### State tables

Columns I setup, W work, N warning, G grace, R ready, B break, A away, P paused, S settling. “–” unchanged for automatic events, reject invalid commands. Process rows in priority order for simultaneous inputs, then publish one tick. An interrupt suspends the same opportunity including snooze count, hides UI and clears partial guided progress. No missed-break debt.

| Event | I | W | N | G | R | B | A | P | S |
|---|---|---|---|---|---|---|---|---|---|
| Quit | exit | exit | exit | exit | exit | exit | exit | exit | exit |
| Date changed / settings saved | update | update | update | update | update | update | update | update | update |
| Finish setup | W | – | – | – | – | – | – | – | – |
| Protection begins or persists | – | P | P | P | P | P | P | P | P |
| Last protection clears | – | – | – | – | – | – | – | S | – |
| Sleep gap >5 s / lock | – | A | A | A | A | A | A | P | A |
| Idle reaches micro length | – | A | A | A | A | B | A | – | A |
| Input returns from away | – | – | – | – | – | – | S | – | – |
| Start now | – | B | B | B | B | – | – | – | – |
| Start exercise | – | B | – | – | – | embed | – | – | – |
| Practice | N* | N* | – | – | – | – | – | – | – |
| Snooze if allowed | – | – | W | W | W | W | – | – | – |
| Skip / emergency | – | – | W | W | W | W | – | – | – |
| Tick | – | count | warn | wait | wait | rest | credit | – | settle |
| Other / stale id | – | – | – | – | – | – | – | – | – |

| Tick handler | Transition and effects |
|---|---|
| count | Advance both elapsed work counters and stats. Choose smaller remaining, long wins ties. At ≤ warningSec enter N and allocate opportunity. |
| warn | Keep counting. At zero enter B if quiet ≥2 s or grace disabled, else G. Unknown input → R with manual Start now. |
| wait | Keep counting active time, clamp due to zero. Quiet ≥2 s → B. After graceSec → R, no forced interruption. In R quiet → fresh N with full warning. Unknown input stays R. If long matures replace micro with long and rewarn once. |
| rest | Monotonic elapsed, update step, on expiry resolve completed → W. Input affects quality only. Embedded blink finishes independently within long. |
| credit | Freeze while away. At each reached length reset corresponding elapsed counters. Resolve at most one pending opportunity, longest eligible first. Never create due counts solely for unsolicited idle spells. |
| settle | Freeze 30 s after protection, 2 s after away. Recheck causes, then W or fresh N if pending within warning horizon. |

- Protection = manual > union of plans > presentation/fullscreen > mic > camera. Re-evaluate all each tick even in P. Freeze counters, score exposure and idle baseline, no credit during protection. Discard stale signals, expose unavailable. Fresh warnings after interruption get full duration even when overdue. Manual exercise interruption cancels without scoring. Practice (*) uses isolated saved state, synthetic 10 s warning, simulated 2 s snooze and 5 s rest, no idle inference, exit restores prior setup/work, protection cancels.
- Active = eligible work seconds W/N/G/R. Buffer possible idle seconds up to micro length, commit on input return if shorter, discard on qualification. Display provisional countdown, never start an overlay after idle qualifies. Use post-pause sample deltas only. Lock/sleep uses measured away duration, no fabricated work on wake. Idle off/unavailable counts eligible wall time, no inferred credit. Reset continuous run after ≥300 s uninterrupted rest, independent of custom lengths. Track maximum daily run, split exposure at local midnight, keep scheduler cadence. Attribute outcomes to resolution date.
- Resolved scheduled opportunities alone increment due. Completion adds done, inferred completion also natural, measured full input silence adds quietDone. Skip adds skipped, no done. Include in qualityDue if input observable throughout or skipped. Long completion or skip resets both work timers, micro resets only micro. Alternate regular and extended long slots on resolution. Unsolicited natural long resets both without advancing slot. Early manual rest outside warning resets covered timers on completion but adds no due or done. Manual exercise freezes cadence, completed ≥micro length resets micro. No double counting embedded sets.
- Snooze retains id and kind, increments snoozes and postpones target 120 eligible seconds, reshow N for final warningSec. Long deadline supersedes pending micro without charging a skip. Prevent a second concurrent opportunity while snoozed. Practice and manual sessions never add skips. Mid-break settings apply next session except protection and accessibility. Other edits preserve elapsed, re-evaluate deadlines, fresh warning for newly due.
- Plans use local weekday of start, [start,end), end earlier means next day, overlapping ranges union. Evaluate wall minutes each tick including DST repeats and timezone changes. Manual duration uses monotonic deadline, tomorrow uses next local date. Restart starts fresh timers. If display fails show tray Ready and require manual start, never silently record a completed break.

## G. Stable IPC contract

Tauri 2 global API, local assets only. Rust snake_case fields and command parameters serialize camelCase. Enum tokens lower camelCase, unit variants strings. All object keys present, Option = value or null. Integral JSON numbers, durations seconds, dates YYYY-MM-DD, local times HH:mm, pauseUntil RFC3339 with offset or null for indefinite/unknown. IDs opaque strings. One engine writer. Shared types below.

```rust
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Profile { Prevent, Protect }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode { Gentle, Balanced, Strict }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Theme { Dark, Light, System }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase { Setup, Work, Warning, Grace, Ready, Break, Away, Paused, Settling }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind { Micro, Long, Extended, Exercise, Practice }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason { Timed, Tomorrow, Meeting, Plan, Fullscreen, Microphone, Camera }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome { Completed, Skipped, Snoozed, Interrupted, Cancelled, Natural }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Action { Start, Snooze, Skip, Emergency }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Pause { Minutes30, Minutes60, Minutes120, Tomorrow, Meeting }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Section { Today, Exercises, Schedule, Insights, Settings, Help, Emergency }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub schema_version: u32,
    pub onboarded: bool,
    pub profile: Profile,
    pub mode: Mode,
    pub micro_interval_sec: u32,
    pub micro_duration_sec: u32,
    pub long_interval_sec: u32,
    pub long_duration_sec: u32,
    pub extend_alternate: bool,
    pub warning_sec: u32,
    pub grace_sec: u32,
    pub credit_idle: bool,
    pub pause_fullscreen: bool,
    pub pause_mic: bool,
    pub pause_camera: bool,
    pub plans: Vec<DndPlan>,
    pub enabled_exercises: Vec<String>,
    pub pencil_acknowledged: bool,
    pub evening: String,
    pub bedtime: Option<String>,
    pub wind_down: bool,
    pub symptom_prompt: bool,
    pub exam_due: Option<String>,
    pub sound: bool,
    pub autostart: bool,
    pub theme: Theme,
    pub high_contrast: bool,
    pub reduce_transparency: bool,
    pub text_percent: u16,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DndPlan {
    pub id: String,
    pub name: String,
    pub weekdays: Vec<u8>,
    pub start: String,
    pub end: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Detection {
    pub idle_sec: Option<u32>,
    pub fullscreen: Option<bool>,
    pub microphone: Option<bool>,
    pub camera: Option<bool>,
    pub tray: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleState {
    pub phase: Phase,
    pub micro_in_sec: u32,
    pub long_in_sec: u32,
    pub next_kind: Kind,
    pub next_in_sec: u32,
    pub pause_reason: Option<Reason>,
    pub pause_until: Option<String>,
    pub settle_sec: u32,
    pub grace_left_sec: u32,
    pub current: Option<BreakInfo>,
    pub detection: Detection,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BreakInfo {
    pub id: String,
    pub kind: Kind,
    pub mode: Mode,
    pub duration_sec: u32,
    pub remaining_sec: u32,
    pub warning_left_sec: u32,
    pub snoozes: u32,
    pub can_snooze: bool,
    pub can_skip: bool,
    pub scheduled: bool,
    pub exercise_id: Option<String>,
    pub step_index: u16,
    pub cycle: u16,
    pub instruction: String,
    pub detail: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Exercise {
    pub id: String,
    pub title: String,
    pub evidence: String,
    pub caveat: String,
    pub steps: Vec<String>,
    pub duration_sec: u32,
    pub locked: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Symptoms {
    pub blur: u8,
    pub dryness: u8,
    pub ache: u8,
    pub headache: u8,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayStats {
    pub schema_version: u32,
    pub date: String,
    pub active_sec: u32,
    pub longest_sec: u32,
    pub micro_due: u32,
    pub micro_done: u32,
    pub long_due: u32,
    pub long_done: u32,
    pub quality_due: u32,
    pub quiet_done: u32,
    pub natural: u32,
    pub skipped: u32,
    pub snoozes: u32,
    pub blink_sets: u32,
    pub blink_offered: bool,
    pub late_sec: u32,
    pub late_observed: bool,
    pub bedtime_enabled: bool,
    pub outdoor_min: Option<u16>,
    pub light: Option<[bool;3]>,
    pub posture: Option<[bool;3]>,
    pub symptoms: Option<Symptoms>,
    pub symptom_dismissed: bool,
    pub exercise_counts: std::collections::BTreeMap<String,u32>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScorePart {
    pub key: String,
    pub weight: u8,
    pub fraction: Option<f64>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreBreakdown {
    pub total: Option<u8>,
    pub band: String,
    pub parts: Vec<ScorePart>,
    pub tip: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayView {
    pub stats: DayStats,
    pub score: ScoreBreakdown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Insights {
    pub days: Vec<DayView>,
    pub average7: Option<u8>,
    pub streak: u32,
    pub worsening: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TickPayload {
    pub seq: u64,
    pub schedule: ScheduleState,
    pub today: DayView,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub settings: Settings,
    pub tick: TickPayload,
    pub exercises: Vec<Exercise>,
    pub insights: Insights,
    pub config_dir: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BreakEnd {
    pub id: String,
    pub outcome: Outcome,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckIn {
    pub outdoor_min: Option<u16>,
    pub light: Option<[bool;3]>,
    pub posture: Option<[bool;3]>,
    pub symptoms: Option<Symptoms>,
    pub symptom_dismissed: Option<bool>,
}
```

current exists in warning/grace/ready/break only. nextInSec is work countdown including snooze, zero in break. nextKind describes pending or earliest timer. remainingSec is full rest until started. stepIndex zero-based, cycle one-based or 0 outside repeated sets. pauseUntil only for displayed reason. fullscreen includes presentation. Detection null = unknown. DayView includes score computed for that date. days oldest first seven calendar dates, synthesize empty missing dates. parts all nine in E order, band exactly E strings. exerciseCounts keyed by id, absent = 0. Count completed guided sets including embedded once. New day defaults zero/false, empty map, null options, bedtimeEnabled from settings. seq increases per published snapshot within process.

### Commands

Use window.__TAURI__.core.invoke(name, args). Each Rust command returns Result<T,String> with injected State omitted here. Empty args = {}. JS resolves T directly, () = null. Reject invalid bounds, unknown ids, stale session or forbidden mode without mutation. Errors “Invalid setting: <field>”, “Break changed”, “Action unavailable”, “Could not save changes”. Refresh snapshot on stale id. Restrict settings and logs to main.

| Name | JS args with Rust types | T and effect |
|---|---|---|
| get_snapshot | {} | Snapshot, startup/recovery |
| get_insights | {} | Insights, on opening Insights or date change |
| save_settings | {settings: Settings} | Settings, full replacement including onboarding, apply autostart via plugin |
| start_break | {kind: Kind} | TickPayload, micro or long only in work, practice in setup/work |
| break_action | {id: String, action: Action} | TickPayload, Start pending now, Snooze, Skip or Emergency per C |
| start_exercise | {exerciseId: String} | TickPayload, manual or embed blink during long |
| pause | {duration: Pause} | TickPayload, replaces manual cause |
| resume | {} | TickPayload, clear manual only |
| save_check_in | {check: CheckIn} | Insights, patch today only, null means unchanged, validate 0–10 and 0–1440 minutes |
| open_main | {section: Section} | (), show/focus main and navigate, emergency first exits any overlay |
| quit_app | {} | (), flush and quit |

### Events

main → index.html, toast → toast.html, overlay-<n> → overlay.html (n zero-based display index). Reuse hidden windows. Subscribe via window.__TAURI__.event.listen before fetching snapshot, consume event.payload, ignore older seq, unsubscribe on unload. Events emitted from Rust, never client timers. New windows hydrate from snapshot even if first event missed.

| Name | Payload | Recipients and behavior |
|---|---|---|
| tick | TickPayload | all, once per second and immediately after mutations, reconcile visibility/content |
| prebreak | BreakInfo | main, toast, on entering warning or ready |
| break-start | BreakInfo | main, toast, all overlays, once on entering break, hide toast |
| break-end | BreakEnd | all, hide matching UI on resolution or interruption including warning dismissal |
| settings-changed | Settings | all, replace cached preferences, preserve dirty form |
| stats-changed | Insights | main on resolution, check-in, date or settings change |
| navigate | Section | main, tray or open_main, switch view |

## H. Persistence and defaults

Use app.path().app_config_dir() for app.farsight.desktop. settings.json and stats/YYYY-MM-DD.json store Settings and DayStats exactly, schemaVersion 1. Keep 90 local days, calculate displayed streak within retained history, label cap “90+”. Save on mutations, minute checkpoints, midnight and graceful exit. Temp sibling + atomic replace, keep previous good backup. Migrate older versions fieldwise, quarantine malformed data with warning, never overwrite newer schema. No cloud or analytics. Plain local files can contain sensitive symptoms. Do not persist detection samples, manual pauses or live opportunities.

| Settings key | Prevent | Protect |
|---|---|---|
| schemaVersion / onboarded | 1 / false | 1 / false |
| profile / mode | prevent / balanced | protect / balanced |
| microIntervalSec / microDurationSec | 1200 / 20 | 1200 / 20 |
| longIntervalSec / longDurationSec | 3600 / 300 | 3600 / 300 |
| extendAlternate | true | true |
| warningSec / graceSec | 10 / 60 | 10 / 60 |
| creditIdle / pauseFullscreen | true / true | true / true |
| pauseMic / pauseCamera | true / true | true / true |
| plans | [] | [] |
| enabledExercises | ["gaze","blink"] | ["gaze","blink"] |
| pencilAcknowledged | false | false |
| evening / bedtime / windDown | 18:00 / 23:00 / true | 18:00 / 23:00 / true |
| symptomPrompt / examDue | false / null | true / local date of setup |
| sound / autostart | false / false | false / false |
| theme / highContrast | dark / false | dark / false |
| reduceTransparency / textPercent | false / 100 | false / 100 |

Default draft Prevent. On Finish set onboarded true. Shorter rests sets longDurationSec 120 and extendAlternate false. Bounds micro 900–1800 / 20–30, long 3600–5400 / 120–300, extended fixed 900, warning 5–30, grace 0–120, text 100–200. New plan defaults unique id, “Quiet time”, ISO weekdays [1,2,3,4,5], 09:00–10:00, enabled. Null bedtime disables late scoring and wind-down. For bedtime crossing midnight assign late seconds to actual date of use.

## I. Capability targets

| Feature | Windows | macOS | Linux X11 | Wayland |
|---|---|---|---|---|
| Idle / quiet | GetLastInputInfo | CGEventSource | XScreenSaver | Mutter DBus if available |
| Fullscreen | foreground bounds vs monitor | CGWindow bounds heuristic | EWMH fullscreen | usually unknown |
| Mic / camera | ConsentStore heuristics, stale possible | CoreAudio / camera unknown unless verified | pactl source outputs / same-user video handles | same if accessible |
| Overlay | physical bounds per display | verify Spaces, menu bar | WM dependent | compositor placement, single window fallback |
| Tray | notification area | menu bar | AppIndicator host required | desktop extension may be required |

Ignore own windows. No reliable system Focus or meeting identity assumed. Never request recording for heuristics. Missing signal → null and manual meeting control. If idle unavailable offer Start now in Ready or explicit grace off. If tray unavailable keep main minimizable, allow visible Quit, second launch restores main. Tooltip unsupported → menu status. If strict coverage unavailable disclose and offer Balanced. Ship capability labels based on runtime support.

## J. Verification

- Pure fake-clock tests for every matrix cell including invalid command rejection. Check 1190 warning, 1200 due, 2 s quiet, 60 s cap, renewed warning, unknown input, 19/20 s idle, 299/300 s away, 900 s extension, tie priority, bounded snooze, interrupted overlays, duplicate ids, protected overlap, overnight Sunday plans, DST, suspend, midnight, profile edits and practice isolation.
- Score fixtures null before 30 min without due, all perfect 100, only micro 1/2 + continuous full = 71, continuous 60/120/180 min = 1/.5/0, late 0/30/60 min, missing checks vs false, outdoor cap, skip quality, natural counted once, seven-day gaps, rounding, streak rollover and worsening despite 100.
- Integration round-trip every DTO through serde and JS including nulls and enum casing. Simulate late listener, rapid double click, failed write, migration, future version, single instance, offline restart, autostart failure.
- Manual per OS: first launch both paths, practice and tour by keyboard, typing, drag, reading, video call, presentation, permission denied, overlapping DND, sleep/wake, trayless launch, repeat Quit. Verify no focus steal, no duplicate sound, exit from each monitor, negative coordinates, mixed DPI, unplug during break, dark/light, reduced motion/transparency, 200% text, screen reader and contrast over white wallpaper. Verify all emergency text and clinician review before release.
