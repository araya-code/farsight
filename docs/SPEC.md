# Eye Care & Break Reminder App — Product & Medical Context Specification

## 1. User Context & Problem Statement
- **Primary Symptom:** Blurry distance vision (difficulty seeing far objects clearly), likely linked to prolonged near-focus strain and/or developing myopia.
- **Daily Screen Exposure:** 14 to 15 hours per day on a desktop/laptop PC.
- **Environment Habit:** Frequently works in a dark room with minimal ambient lighting, creating high screen-to-room contrast stress.
- **Medical Status:** Scheduled for a professional eye exam; this software is a supportive habit-and-ergonomics tool, not a replacement for clinical diagnosis or treatment.
- **Goal:** Build a modern, lightweight, distraction-free desktop application that enforces healthy visual breaks, guides safe eye-relaxation habits, and reduces dark-room contrast fatigue without feeling outdated or clunky.

---

## 2. Core Functional Requirements

### A. Smart Break Scheduler (Two-Tier Timer)
1. **Micro-Break (20-20-20 Rule):**
   - **Trigger Interval:** Every 20 minutes of active screen time (configurable: 15–30 min).
   - **Duration:** 20 to 30 seconds.
   - **Action:** Prompts the user to look at an object at least 20 feet (6 meters) away and blink slowly.
2. **Long Rest & Movement Break:**
   - **Trigger Interval:** Every 60 to 90 minutes of active screen time (configurable).
   - **Duration:** 2 to 5 minutes (default: 2 minutes as requested).
   - **Action:** Prompts the user to physically step away from the computer, stand up, hydrate, and relax focus in normal room lighting.

### B. Guided Eye & Environment Prompts
During breaks, display clean, step-by-step visual cards (with optional gentle audio cues) from a customizable library:
- **Distance Gaze:** Look out a window or across the room at a distant target (20+ feet) to relax ciliary focusing muscles.
- **Intentional Blinking Reset:** Close eyes gently for 2 seconds, open, and repeat 5–10 times to refresh the tear film.
- **Palming / Eyes-Closed Rest:** Rub hands together lightly and cup palms over closed eyes without pressing on the eyeballs for 30–60 seconds.
- **Room Lighting Check:** Reminder to turn on a soft bias/ambient light behind or beside the monitor instead of working in pitch darkness.
- **Posture & Hydration Check:** Roll shoulders back, check viewing distance (arm's length / ~50–70 cm), and drink water.
- *(Note: Avoid intense or painful eye-rolling/straining drills unless cleared by an eye doctor; allow the user to toggle specific exercises on/off after their appointment.)*

### C. Enforcement & Non-Intrusive UX
- **Pre-Break Warning:** Subtle 10-second toast/banner countdown before a break begins so the user isn't abruptly interrupted mid-keystroke.
- **Break Modes:**
  - *Gentle Mode:* Dismissible floating overlay.
  - *Balanced Mode (Default):* Full-screen translucent overlay with a skip/snooze button (e.g., snooze 2 minutes, max 2 times).
  - *Strict Mode:* Full-screen lock across all connected monitors with no skip button until the countdown finishes.
- **Smart Activity Detection:**
  - **Idle Detection:** Automatically pause/reset the active timer if the user is away from keyboard/mouse for longer than the break duration (so natural breaks count).
  - **Focus / Meeting Detection:** Optional toggle or auto-detection for fullscreen apps, calls, or active builds/renders so critical sessions aren't hijacked.

### D. Dark-Room & Display Wellness Features
- **Ambient Lighting Reminder:** Periodic evening/night check-in reminding the user to keep a low-glare lamp on in the room.
- **Warm Overlay / Brightness Cue (Optional):** Soft screen tint or reminder to lower display brightness/contrast at night so the monitor isn't the sole light source.

---

## 3. UI / UX & Technical Design Guidelines
- **Design Aesthetic:** Modern, minimal, native-feeling interface with dark-mode-first styling (low-contrast dark slate/charcoal surfaces rather than harsh pure white or neon backgrounds) to avoid blinding the user during breaks.
- **System Tray / Menu Bar First:** Runs quietly in the background with a tray icon showing time remaining until the next micro-break and long break, plus one-click *Pause*, *Start Break Now*, and *Settings*.
- **Cross-Platform / Modern Stack Suggestion:**
  - Lightweight native/hybrid desktop framework (e.g., Tauri + Rust/TypeScript, Electron, or native OS toolkit) with low RAM/CPU overhead and multi-monitor support.
  - Local JSON/SQLite config storage so preferences, custom exercise lists, and daily break-completion streaks persist locally without requiring an account or internet connection.

---

## 4. Suggested MVP Feature Checklist (For AI Code Generation)
- [ ] System tray icon with live countdown tooltip and quick-action menu
- [ ] Configurable Micro-Break (default: 20m work / 20s rest) and Long Break (default: 60m work / 2m rest) timers
- [ ] 10-second pre-break notification banner with sound toggle
- [ ] Multi-monitor dark-theme break overlay with step-by-step eye-rest instructions and progress bar
- [ ] Mode selector: Gentle, Balanced (with limited snooze), and Strict (no skip)
- [ ] Idle-time detection that automatically resets timers when the user steps away
- [ ] Editable JSON/UI list of eye-rest prompts (so user can update exercises based on their doctor's advice)
- [ ] Basic daily stats dashboard (breaks completed vs. skipped, total active screen hours)

---

*This is for informational purposes only. For medical advice or diagnosis, consult a professional. AI responses may include mistakes.*
