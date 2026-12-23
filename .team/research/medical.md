# SaveEye medical research

Research date: 2026-12-23. This is desk research, not medical advice, and no clinician has reviewed it.

## Open questions and limits (read first)

1. **Sources were mostly read as search excerpts, not full papers.** A clinician should check the numbers before release.
2. **The "66% blink drop" is not verified.** It matches the commonly quoted 1993 figure (about 22 blinks a minute at rest, 7 at a screen), but I could not retrieve those numbers from the original (Tsubota & Nakamori, New England Journal of Medicine 1993, vol. 328, p. 584). In the app, say "screen use can cut blinking by a third to a half" ([AAO](https://aao.org/newsroom/news-releases/detail/protect-your-eyes-from-too-much-screen-time)). Studies disagree: one found no significant rate difference between screen and paper, but more incomplete blinks on screen ([Portello 2014](https://pubmed.ncbi.nlm.nih.gov/24413278/)).
3. **The user's location is unknown.** Emergency wording below is generic. UK numbers are 999 and NHS 111.
4. **No evidence-based lux level for a dark home office, and none for a safe maximum of daily screen hours.** Those app values are design choices, marked **[design]**.
5. **Unknown about the user:** age, glasses or contacts, diabetes, medicines, past eye surgery or injury. The app should ask.
6. **A 14-15 hour PC day, 7+ hours of sleep, 1 screen-free hour and 2 hours outdoors barely fit in 24 hours.** The app should not pretend otherwise. Fewer screen hours is the biggest lever.

How to read this: **Good** = solid trials or official consensus. **Limited** = small, short or indirect studies, or expert advice. **None** = no real evidence. **[design]** = our own sensible choice.

---

## 1. Why this is probably happening

"Digital eye strain" (also called Computer Vision Syndrome) has two groups of symptoms: focusing and eye-teaming strain (ache, headache, blur), and surface dryness (burning, gritty, fluctuating blur) ([Sheppard & Wolffsohn 2018](https://bmjophth.bmj.com/content/3/1/e000146.abstract)).

### Focusing (accommodation)
- To see close, a muscle inside the eye tightens to change the lens shape. Hours of screen work keep it tightened.
- After long near work, distance vision can stay slightly blurred for a while. This is **near-work-induced transient myopia**. It is stronger in short-sighted people and after 60 minutes of work can last an hour or more ([study](https://PubMed.ncbi.nlm.nih.gov/9727402/), [review](https://pmc.ncbi.nlm.nih.gov/articles/PMC8102294)).
- If the focusing muscle does not relax properly, it causes **accommodative spasm** or **pseudomyopia** ("fake short-sightedness"). It usually follows a jump in near work and is most common in teenagers and young adults ([review](https://pmc.ncbi.nlm.nih.gov/articles/PMC8459808)).
- Only an eye exam can tell it apart from real myopia, typically using drops that temporarily relax focusing (cycloplegic refraction). There is no agreed treatment ([García-Montero 2022](https://www.mdpi.com/2411-5150/6/1/17)). **The app must not try to diagnose or treat it.**

### Eye teaming (vergence)
Both eyes turn inward to look close. Some people have trouble holding this (convergence insufficiency), which causes strain or double vision. It needs a proper test ([Cochrane](https://www.cochrane.org/CD006768/EYES_non-surgical-interventions-convergence-insufficiency)).

### Blinking and the tear film
- Each blink spreads the tear film, the thin liquid layer that keeps vision sharp. On screens people often blink less and more often blink incompletely (lids do not fully meet). Incomplete blinks may matter more than the rate ([TFOS 2023](https://openaccess.city.ac.uk/id/eprint/31838/1/1-s2.0-S1542012423000307-main.pdf)).
- A patchy tear film can cause burning and blur that clears briefly after blinking.
- Dry air, air conditioning, heating, smoke and contact lenses make it worse ([NHS](https://www.nhs.uk/conditions/dry-eyes/prevention), [EyeWiki](https://eyewiki.aao.org/Computer_Vision_Syndrome_%28Digital_Eye_Strain%29)).

### Dark room, glare, pupil
- A screen much brighter than its surroundings can strain the eyes ([AAO](https://aao.org/eye-health/diseases/computer-usage)). Reflections and glare add to it ([OSHA](https://www.osha.gov/etools/computer-workstations/components/monitors)).
- In dim light the pupil widens and focus drifts toward a resting point that is slightly near, so distance looks blurrier ("night myopia"). The focus drift seems to matter more than the pupil ([adaptive optics study](https://pmc.ncbi.nlm.nih.gov/articles/PMC3388063)). This concerns very low light, so do not assume it explains daytime blur.

### Other causes of blurry distance vision
Real myopia, astigmatism, an old glasses prescription, dry eye, or general health problems such as diabetes ([Boots Opticians](https://www.boots.com/my-eyes-and-vision/blurred-vision)). Young adults can still develop or worsen myopia ([IMI young adults](https://myopiainstitute.org/wp-content/uploads/2023/05/IMI-Onset-and-Progression-of-Myopia-in-Young-Adults.pdf)). Digital eye strain management includes correct glasses for the working distance ([TFOS 2023](https://openaccess.city.ac.uk/id/eprint/31838/1/1-s2.0-S1542012423000307-main.pdf)). **So the eye exam is the most important item in the whole app.**

### Evidence versus myth

| Claim | Verdict |
|---|---|
| Blue-light glasses reduce eye strain | Probably little or no short-term effect, low certainty ([Cochrane 2023](https://www.cochrane.org/CD013244/)). AAO does not recommend them ([AAO](https://aao.org/newsroom/news-releases/detail/protect-your-eyes-in-home-office)). |
| Screen blue light damages the eye | No scientific evidence ([AAO](https://aao.org/newsroom/news-releases/detail/protect-your-eyes-in-home-office)). |
| Night mode fixes sleep | Weak. Brightness and stopping screens matter more ([research summary](https://time.com/5752454/blue-light-sleep/)). Harmless for comfort. |
| Eye exercises can remove the need for glasses (Bates method etc.) | No good evidence ([AAO](https://www.aao.org/eye-health/ask-ophthalmologist-q/can-eye-exercises-improve-my-eyesight)). |
| Drinking more water cures dry eye | Not shown; one large observational study found no benefit ([Lifelines](https://pubmed.ncbi.nlm.nih.gov/35941821/)). |
| Dark mode protects eyes | Unproven. Dark text on light is often easier to read; a 4-person study hints light text on dark might affect myopia-related eye tissue ([Aleman 2018](https://pmc.ncbi.nlm.nih.gov/articles/PMC6052140/)). |

---

## 2. Precautions the app can remind or enforce

### Breaks

| # | Precaution | Number / action | Evidence |
|---|---|---|---|
| B1 | 20-20-20 | Every 20 min, look at something 20 ft (6 m) away for 20 s | Limited. Recommended by [AAO](https://aao.org/newsroom/news-releases/detail/protect-your-eyes-from-too-much-screen-time) and [AOA](https://www.aoa.org/AOA/Documents/Practice%20Management/Patient%20and%20Community%20Education%20Downloads/Q23_DigitalEyeStrain_Flyer_Flat.pdf) |
| B2 | Short movement break | 5 min every hour, stand up and look far | Limited to good for comfort: hourly 5-minute breaks reduced eyestrain without lowering output ([NIOSH 2000](https://stacks.cdc.gov/view/cdc/198356), [2007](https://stacks.cdc.gov/view/cdc/181697)) |
| B3 | Longer break | 15 min every 2 h **[design]** | Limited. UK regulator prefers frequent short breaks and sets no fixed rule ([HSE](https://hse.gov.uk/msd/dse/work-routine.htm)) |
| B4 | Meal breaks | 2 x 30 min fully away from screens **[design]** | Expert logic |
| B5 | Continuous-use limit | Nudge at 60 min without a 5-min break; strong alert at 120 min **[design]** | Based on B2 and the NITM studies above |

**How well does 20-20-20 work?** Be honest in the app. A 2-week study of 29 people with symptoms found software reminders reduced eye strain and dry eye symptoms, but the benefit faded a week after stopping and focusing measures did not clearly improve; I could not confirm it had a control group ([Talens-Estarelles 2023](https://pubmed.ncbi.nlm.nih.gov/35963776/)). A controlled lab study of 40-minute tasks found 20-second breaks made no significant difference; its authors said this does not show breaks are useless ([Johnson & Rosenfield 2023, summary](https://www.optometryadvisor.com/features/digital-eye-strain-may-not-be-solved-by-the-20-20-20-rule/)). Verdict: cheap, safe, worth doing, not proven. The exact numbers are a memory aid.

**Without disrupting work [design]:** small corner prompt first; allow one snooze of 2-5 min; delay during full-screen calls; count natural idle time (no input for the break length) as a break; make a blocking "strict mode" opt-in only.

### Blinking, air, surface

| # | Precaution | Number / action |
|---|---|---|
| S1 | Full blinks | At each micro-break, 5 slow, complete, gentle blinks **[design]** |
| S2 | Blink exercise set | 15 cycles, 3 times a day ([Wolffsohn 2025](https://publications.aston.ac.uk/id/eprint/47640)) |
| S3 | Air flow | No fan, AC vent or heater blowing at the face ([NHS](https://www.nhs.uk/conditions/dry-eyes/prevention)) |
| S4 | Humidity | Use a humidifier if air is dry ([NHS](https://www.nhs.uk/conditions/dry-eyes/prevention)); comfort target 40-60% **[design]** |
| S5 | Smoke, dust | Avoid ([NHS](https://www.nhs.uk/conditions/dry-eyes/prevention)) |
| S6 | Hydration | Drink normally, to thirst. A general health reminder only; do not claim it helps eyes ([Lifelines](https://pubmed.ncbi.nlm.nih.gov/35941821/)) |
| S7 | Artificial tears | Show only: "If your eyes often feel dry, ask your eye doctor or pharmacist whether lubricating drops suit you." No brands |
| S8 | Dry eye not better | See an optician or doctor if still dry after a few weeks of self-care ([NHS](https://www.nhs.uk/conditions/dry-eyes/prevention)) |

### Screen and workstation

| # | Precaution | Number / action |
|---|---|---|
| W1 | Viewing distance | 50-100 cm; about arm's length, at least 50 cm ([OSHA](https://www.osha.gov/etools/computer-workstations/components/monitors)) |
| W2 | Monitor height | Top of screen at or slightly below eye level ([OSHA](https://www.osha.gov/etools/computer-workstations/components/monitors)) |
| W3 | Gaze angle | Screen centre 15-20 degrees below eye level ([OSHA](https://www.osha.gov/etools/computer-workstations/components/monitors)) |
| W4 | Laptop | For long days use an external monitor, or raise the laptop and add a keyboard and mouse **[design, follows W1-W2]** |
| W5 | Text size | About 3 times the smallest size you can read; if you lean in, zoom to 125-150% ([UCLA](https://ergonomics.ucla.edu/injuries-and-prevention/visual-discomfort.html); percentages **[design]**) |
| W6 | Contrast | High and clear; avoid thin grey text ([AAO](https://aao.org/eye-health/diseases/computer-usage)) |
| W7 | Glare | No window or lamp reflected in the screen; matte screen or filter; window to the side ([OSHA](https://www.osha.gov/etools/computer-workstations/components/monitors)) |
| W8 | Refresh rate | Use the monitor's highest setting, at least 60 Hz; low rates can add fatigue ([EyeWiki](https://eyewiki.aao.org/Computer_Vision_Syndrome_%28Digital_Eye_Strain%29)) |
| W9 | Clean screen | Wipe weekly **[design]** |
| W10 | Glasses | Wear the current prescription. Ask the examiner about computer-distance glasses; tell them your screen distance in cm |

### Light

| # | Precaution | Number / action |
|---|---|---|
| L1 | Never a bright screen in a black room | Turn on a room light every time ([AAO](https://aao.org/eye-health/diseases/computer-usage) on screens brighter than surroundings) |
| L2 | Match brightness | A white page on screen should look about as bright as a sheet of white paper beside it, not like a lamp **[design]**; match room brightness ([UCLA](https://ergonomics.ucla.edu/injuries-and-prevention/visual-discomfort.html)) |
| L3 | Daytime room light | About 300 lux for screen work, up to 500 lux for paper. A 2026 study found mixed comfort results between the two ([Frontiers](https://www.frontiersin.org/journals/public-health/articles/10.3389/fpubh.2026.1875100/xml)) |
| L4 | Evening | Soft warm indirect light and lower screen brightness; about 100-200 lux **[design]** |
| L5 | Bias light (lamp behind monitor) | Optional. Reasonable, but I found no controlled trial |
| L6 | Dark or light theme | User preference. Suggest light theme in a lit room if small text is hard to read; never claim either prevents damage |

A normal webcam or app cannot measure lux reliably, so use a checklist question.

### Outdoors, sleep, lenses, checks

| # | Precaution | Number / action |
|---|---|---|
| O1 | Daylight outdoors | Goal 2 h a day total, start with 20-30 min. Good evidence for preventing myopia in **children** ([IMI](https://myopiainstitute.org/imi-whitepaper/interventions-for-myopia-onset-and-progression/)); limited in young adults ([Raine study](https://pubmed.ncbi.nlm.nih.gov/34989764/)). Never look at the sun; use UV protection |
| N1 | Screen-free wind-down | 60 min before bed ([NHS](https://www.nhs.uk/every-mind-matters/mental-wellbeing-tips/how-to-fall-asleep-faster-and-sleep-better/)) |
| N2 | Sleep | 7 or more hours for adults 18-60 ([AASM](https://aasm.org/seven-or-more-hours-of-sleep-per-night-a-health-necessity-for-adults/embed/)). Poor sleep is linked to dry eye ([review](https://pmc.ncbi.nlm.nih.gov/articles/PMC11416787/)) |
| N3 | Night mode | Optional after sunset; comfort only |
| C1 | Contacts and dryness | Give eyes a break by wearing glasses, especially on long days ([AAO](https://aao.org/eye-health/diseases/computer-usage)) |
| C2 | Contacts and sleep | Never sleep or nap in lenses unless your eye care provider prescribed it; infection risk rises up to 8 times ([CDC](https://www.cdc.gov/contactlenses/protect-your-eyes.html)) |
| C3 | Contacts and red eye | Remove lenses and get urgent advice ([NHS](https://www.nhs.uk/conditions/red-eye/)) |
| E1 | Eye exam | Book now; repeat reminder weekly until the user marks it done. Say you work 14-15 h at a screen, have distance blur, and ask about focusing spasm, eye teaming, dry eye and a cycloplegic check |
| D1 | Driving safety | If distance is blurry, check you meet your legal eyesight standard before driving. UK: read a number plate at 20 m, with glasses if needed ([GOV.UK](https://www.gov.uk/driving-eyesight-rules)) |
| R1 | Urgent warning signs | Always-visible "Eye emergency?" button (section 6) |

---

## 3. Eye exercises

**What exercises can do:** give breaks, remind you to blink, relax focusing for a moment. **What they cannot do:** cure myopia or replace glasses ([AAO](https://www.aao.org/eye-health/ask-ophthalmologist-q/can-eye-exercises-improve-my-eyesight)).

**Rules for all exercises:** stop if you get pain, double vision, dizziness, nausea, a headache, or new flashes or floaters. Do not press on the eyes. After recent eye surgery or injury, or with a diagnosed eye disease, ask a doctor first. Never do them while driving.

| Exercise | Evidence | Default |
|---|---|---|
| Distance gaze | Limited | ON |
| Full-blink set | Limited (best of this list), for dry-eye symptoms | ON |
| Near-far focus shift | Limited | OFF (opt-in) |
| Closed-eye rest / palming | None | OFF |
| Slow eye rolling | None | OFF |
| Figure-8 tracing | None | OFF |
| Warm compress | Good for lid problems as standard care; not an exercise | OFF |
| Pencil push-ups | Limited, convergence insufficiency only | OFF, locked |

### 3.1 Distance gaze (ON)
1. Look through a window or across the room at something 6 m or more away.
2. Let your eyes rest on it; do not strain to make it sharp.
3. Blink normally.

**Dose:** 20 s every 20 min; 1-2 min in hourly breaks **[design]**. **Caveat:** if no 6 m view exists, use the farthest point available. In a dark room, turn a light on first. See B1 evidence.

### 3.2 Full-blink set (ON)
1. Sit comfortably, face relaxed.
2. Close your eyes gently and hold about 2 s.
3. Open.
4. Close again, then squeeze the lids firmly but comfortably for about 2 s.
5. Open and relax. That is one cycle.

**Dose:** 15 cycles, 3 times a day. **Evidence:** 15 cycles with a squeeze, 3 times a day, was the best of the tested routines; it reduced symptoms and incomplete blinks, and benefits mostly faded within 2 weeks of stopping. It did not significantly change several tear measures, and the authors made a related app, a possible conflict of interest ([Wolffsohn 2025](https://publications.aston.ac.uk/id/eprint/47640)). Also supported by a before-and-after study using a 10-second routine every 20 min ([Kim 2021 summary](https://www.reviewofoptometry.com/news/article/a-10second-blink-exercise-can-improve-dry-eye)) and a 3-day randomized study ([Arita 2025 summary](https://www.healio.com/news/optometry/20250709/blinking-exercises-for-3-days-widened-distance-between-eyelids-improved-dry-eye-symptoms)). The 2-second holds are **[design]**. **Caveat:** no hard squeezing; skip after eyelid or eye surgery.

### 3.3 Near-far focus shift (opt-in)
1. Hold your thumb or a pen with small print about 30-40 cm away.
2. Focus on it for about 5 s.
3. Look at something 6 m or more away for about 5 s.
4. Repeat.

**Dose:** 10 rounds (about 2 min), up to twice a day **[design]**. **Evidence:** limited. Recent small studies suggest focusing flexibility can improve ([2026 review](https://www.frontiersin.org/journals/public-health/articles/10.3389/fpubh.2026.1889393/full)), but trials of focusing training did not help myopia ([AAO assessment, dated](https://aao.org/complimentary-therapy-assessment/visual-training-refractive-errors-cta--october-200)). **Caveat:** off by default because this user may have focusing spasm and adding focusing work is untested. Ask the examiner first.

### 3.4 Closed-eye rest / palming (opt-in)
1. Rub hands to warm them.
2. Cup them over closed eyes **without touching the eyeballs**.
3. Breathe slowly; open eyes gently.

**Dose:** 30-60 s. **Evidence:** none; it is just a pleasant rest. **Caveat:** no pressure, which may be harmful, particularly with glaucoma ([background](https://en.wikipedia.org/wiki/Bates_method)). Clean hands.

### 3.5 Slow eye rolling (opt-in)
1. Head still, eyes closed or open.
2. Look up, right, down, left in a slow circle.
3. Reverse.

**Dose:** 3 circles each way. **Evidence:** none found ([AAO](https://www.aao.org/eye-health/ask-ophthalmologist-q/can-eye-exercises-improve-my-eyesight) on exercises generally). **Caveat:** stop if dizzy.

### 3.6 Figure-8 tracing (opt-in)
1. Picture a large sideways 8 about 3 m away.
2. Trace it slowly with your eyes, head still.
3. Reverse.

**Dose:** 30 s each way. **Evidence:** none. **Caveat:** stop if dizzy or double.

### 3.7 Warm compress (opt-in care routine)
1. Wet a clean cloth with comfortably warm water; test on your wrist.
2. Hold on closed eyelids, lenses out, re-warming as needed.

**Dose:** 5-10 min once a day ([NHS blepharitis](https://www.nhs.uk/conditions/blepharitis/); [Moorfields](https://moorfields.nhs.uk/ae/patient-guides/blepharitis) suggests at least 3 min). **Caveat:** never hot; do not press; not for a painful red eye.

### 3.8 Pencil push-ups (locked until "my eye doctor told me to")
1. Hold a pencil at arm's length, look at its tip.
2. Bring it slowly toward your nose, keeping it single.
3. Stop when it doubles; move back out.

**Dose:** whatever the clinician prescribes. The app sets none. **Evidence:** this is for convergence insufficiency only. In an adult trial, home pencil push-ups did no better than placebo therapy (20% vs 31% met success criteria) ([CITT 2005](https://pubmed.ncbi.nlm.nih.gov/16044063/)); office-based therapy is better supported, mainly in children ([Cochrane](https://pmc.ncbi.nlm.nih.gov/articles/PMC8092638)). **Caveat:** can worsen strain if the diagnosis is something else.

---

## 4. Recommended default day (14-15 h user)

All timings are **[design]**, built on the evidence in section 2.

| When | What |
|---|---|
| Start of day | 30-second setup check: room light, no glare, distance, height, text size, glasses. Ideally 20-30 min outdoors first |
| Every 20 min | 20 s distance gaze + a few full blinks |
| Every 60 min | 5 min off screen: stand, look far, water if thirsty |
| Every 2 h | Make that break 15 min, outdoors if possible |
| Lunch and dinner | 30 min each with no screens (phone counts) |
| 3 times a day | Full-blink set, 15 cycles (about 2 min) |
| Daylight hours | Build to 2 h outdoors in total |
| Evening | Room lamp on, lower brightness, warm colour if liked |
| 2 h before bed | Wind-down notice: finish demanding work |
| 1 h before bed | Screens off; show "Done for today" |
| Night | 7+ h sleep |

**Timer logic:** a longer break resets all shorter timers. A blink set counts within a break.

**Caps:**
- Continuous use: nudge at 60 min, strong alert at 120 min.
- Daily active screen time: gentle notice at 10 h, stronger at 12 h, "please stop when you can" at 14 h. No medical evidence sets these limits, so do not present them as safe thresholds.
- Suggest at least one long screen-free block on days off.

**Easing in [design]:** week 1 micro-breaks and hourly breaks; week 2 add blink sets and wind-down; week 3 add outdoor goal. Too many prompts at once gets apps uninstalled.

**Track symptoms:** ask once a day, 0-10 each, for blur far away, dryness/burning, ache, headache. Show the trend for the eye exam. Keep this separate from the score.

---

## 5. Eye Health Score (0-100)

Show it as a **habit score**: "How well you followed eye-friendly habits today. It does not measure your eyes or diagnose anything." The weights are expert judgement **[design]**, not validated.

| Part | Weight | How to measure | Why this weight |
|---|---|---|---|
| Micro-breaks taken | 20 | completed / due | Widely recommended, frequent; evidence limited ([AAO](https://aao.org/newsroom/news-releases/detail/protect-your-eyes-from-too-much-screen-time)) |
| Break quality | 10 | share of breaks where no input for the full duration | A skipped break gives no rest. Input idle cannot prove the user looked far away, so say so |
| Long breaks | 20 | completed / due (5 min hourly, 15 min 2-hourly) | Best support for reducing eyestrain ([NIOSH](https://stacks.cdc.gov/view/cdc/181697)) |
| Continuous-use streaks | 15 | 15 if longest streak ≤60 min; falls evenly to 0 at 180 min | Long unbroken near work prolongs distance blur ([NITM](https://pmc.ncbi.nlm.nih.gov/articles/PMC8102294)) |
| Blink sets | 10 | sets done / 3 | Helps dry-eye symptoms ([Wolffsohn](https://publications.aston.ac.uk/id/eprint/47640)) |
| Late-night use | 10 | 10 if none in the hour before set bedtime; falls evenly to 0 at 60 min of use | Sleep and wind-down ([NHS](https://www.nhs.uk/every-mind-matters/mental-wellbeing-tips/how-to-fall-asleep-faster-and-sleep-better/)) |
| Outdoor time (self-report) | 5 | minutes / 120, capped | Myopia evidence good in children, limited in adults ([IMI](https://myopiainstitute.org/imi-whitepaper/interventions-for-myopia-onset-and-progression/)). Low weight because self-reported |
| Lighting check | 5 | yes answers / 3: room light on? screen not glaring-bright? no reflections? | Comfort; self-report ([OSHA](https://www.osha.gov/etools/computer-workstations/components/monitors)) |
| Posture/setup check | 5 | yes answers / 3: arm's length? top at or below eyes? text readable without leaning? | Standard ergonomics; self-report ([OSHA](https://www.osha.gov/etools/computer-workstations/components/monitors)) |
| **Total** | **100** | | |

**Rules [design]:**
- Do not count time when the user is away, asleep, or the app is paused for a call; count natural breaks.
- If a part has no data (no check answered), remove it and rescale the rest; if nothing was due, show "not enough data" below 30 active minutes.
- Bands: 80-100 great, 60-79 good, below 60 "try one change tomorrow". Show one tip, not blame.
- Show a 7-day average.
- Never let a high score hide symptoms: if symptoms worsen, show "Please get your eyes checked" whatever the score.

---

## 6. Exact text for the app

### Short disclaimer
> SaveEye helps you build eye-friendly habits. It is not a medical device and does not diagnose, treat or cure any eye condition. It does not replace an eye exam. If your vision is blurry or has changed, see an optometrist or eye doctor. If something feels suddenly wrong, get medical help now.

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

Sources: [NHS floaters and flashes](https://www.nhs.uk/conditions/floaters-and-flashes-in-the-eyes/), [NHS red eye](https://www.nhs.uk/conditions/red-eye/), [NHS eye pain](https://www.nhs.uk/symptoms/eye-pain/), [NHS vision loss](https://www.nhs.uk/conditions/vision-loss/), [NHS dry eyes](https://www.nhs.uk/conditions/dry-eyes/prevention), [Moorfields on acute glaucoma](https://moorfields.nhs.uk/for-patients/information-hub/narrow-angles). The chemical-splash and stroke-type lines (double vision, weakness, face, speech) are standard first-aid advice that I did not look up in this research; verify before release. Some sources treat sudden new floaters/flashes as same-day urgent care; we place a sudden shower in the higher tier to be cautious.
