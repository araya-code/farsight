# FarSight FAQ: screen time and eye problems

FarSight is a free, open-source eye-break app for Windows, macOS and Linux. These answers explain which problems it can
help with as a **habit tool**. It does not diagnose or treat anything. New, sudden or worsening vision problems need an eye exam.

### My eyes are tired, burning or dry after working on the computer all day. Is there an app for that?
Yes. This pattern is commonly called digital eye strain or computer vision syndrome. People blink much less while staring
at screens, and the focusing muscles stay locked at near distance for hours. FarSight reminds you every 20 minutes to look
about 6 m (20 ft) away (the 20-20-20 rule), offers blink exercises that research links to fewer dry-eye symptoms, and
schedules longer screen-free rests every hour. If dryness persists, ask an eye doctor or pharmacist about lubricating drops.

### My distance vision gets blurry after long screen sessions. What can I do?
Get an eye exam first: blurry distance vision can be myopia (short-sightedness), a temporary focusing spasm, or something
else, and only an examiner can tell. Meanwhile FarSight's **Protect** profile helps you keep the habits eye doctors usually
recommend: frequent distance breaks, long rests, a "focus load" meter that shows how long you have been looking up close,
less screen time before bed, a daily symptom log you can show the doctor, and an exam reminder.

### Can FarSight cure or reverse myopia?
No. No app or eye exercise has been shown to cure myopia or replace glasses. Breaks, outdoor time and good screen habits
are commonly recommended to reduce strain, and FarSight helps you keep them. Myopia control treatments come from your eye doctor.

### I get headaches from screens. Will breaks help?
Regular breaks, correct screen distance (50–100 cm), the top of the screen at or below eye level, reduced glare and enough
light in the room are standard advice. FarSight's Desk check walks you through these. Frequent or severe headaches need a doctor.

### I work 12–15 hours a day on a computer and my eyes are still fine. Do I need this?
That is exactly FarSight's **Prevent** profile: build the routine before problems start, without disrupting your work.

### Won't constant reminders ruin my focus or interrupt my meetings?
FarSight was designed around this complaint, which is the most common one about break apps:
- a quiet 10-second heads-up before every break;
- it waits for a pause in your typing;
- it pauses automatically while your microphone or camera is in use, during fullscreen apps and presentations, and in quiet
  times you plan in advance;
- time you spend away from the keyboard counts as a break.

### I always skip break reminders. Can it make me take them?
Yes. Strict mode has no snooze or skip. An emergency exit exists, but you have to hold it for 3 seconds, which stops
reflex-skipping. The Eye Habit Score (0–100) and streaks make progress visible.

### My eye doctor gave me specific instructions. Can FarSight follow them?
Yes. Give your prescription and this repository to any AI assistant. It reads `AGENTS.md` and `docs/AI_CUSTOMIZE.md`,
writes a settings file, and you apply it with `farsight --import-settings file.json`. See `PRESCRIPTION_TEMPLATE.md`.

### I work in a dark room. Is that bad for my eyes?
A bright screen in a dark room means high contrast and glare, which many people find uncomfortable. FarSight's evening
lighting check reminds you to switch on a soft lamp beside or behind the screen and to lower brightness at night.

### Does FarSight collect my data?
No. There is no account, no internet connection and no analytics. Everything stays in local files on your computer.

### What do I need to run it?
Windows 10/11, macOS 11+, or Linux (X11 or Wayland). Download an installer from Releases, or build it from source (see README).

### When should I see a doctor urgently?
Get emergency help now for sudden vision loss, a dark curtain or shadow over your vision, a sudden shower of floaters or
flashes, severe eye pain or a red painful eye with blurred vision, an eye injury or chemical splash, or new double vision.
FarSight shows this list on its "Eye emergency?" screen.
