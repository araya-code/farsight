/* Simulated window.__TAURI__ backend for standalone browser testing (file://).
   Does nothing when the real Tauri 2 runtime is present. */
(function () {
  if (window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.event) {
    return;
  }

  const params = new URLSearchParams(window.location.search);
  const path = window.location.pathname.toLowerCase();
  const isOverlay = path.endsWith('overlay.html');
  const isToast = path.endsWith('toast.html');

  function localDateStr(offsetDays = 0) {
    const d = new Date();
    d.setDate(d.getDate() + offsetDays);
    const y = d.getFullYear();
    const m = String(d.getMonth() + 1).padStart(2, '0');
    const day = String(d.getDate()).padStart(2, '0');
    return `${y}-${m}-${day}`;
  }

  const PRESETS = {
    prevent: {
      schemaVersion: 1,
      onboarded: false,
      profile: 'prevent',
      mode: 'balanced',
      microIntervalSec: 1200,
      microDurationSec: 20,
      longIntervalSec: 3600,
      longDurationSec: 300,
      extendAlternate: true,
      warningSec: 10,
      graceSec: 60,
      creditIdle: true,
      pauseFullscreen: true,
      pauseMic: true,
      pauseCamera: true,
      plans: [
        { id: 'plan-standup', name: 'Morning sync', weekdays: [1, 2, 3, 4, 5], start: '09:30', end: '10:00', enabled: true }
      ],
      enabledExercises: ['gaze', 'blink'],
      pencilAcknowledged: false,
      evening: '18:00',
      bedtime: '23:00',
      windDown: true,
      symptomPrompt: false,
      examDue: null,
      sound: false,
      autostart: false,
      theme: 'dark',
      highContrast: false,
      reduceTransparency: false,
      textPercent: 100
    },
    protect: {
      schemaVersion: 1,
      onboarded: false,
      profile: 'protect',
      mode: 'balanced',
      microIntervalSec: 1200,
      microDurationSec: 20,
      longIntervalSec: 3600,
      longDurationSec: 300,
      extendAlternate: true,
      warningSec: 10,
      graceSec: 60,
      creditIdle: true,
      pauseFullscreen: true,
      pauseMic: true,
      pauseCamera: true,
      plans: [],
      enabledExercises: ['gaze', 'blink'],
      pencilAcknowledged: false,
      evening: '18:00',
      bedtime: '23:00',
      windDown: true,
      symptomPrompt: true,
      examDue: localDateStr(0),
      sound: false,
      autostart: false,
      theme: 'dark',
      highContrast: false,
      reduceTransparency: false,
      textPercent: 100
    }
  };

  const EXERCISES = [
    {
      id: 'gaze',
      title: '20-20-20 Distance Gaze',
      evidence: 'limited',
      caveat: 'Helps relax near-focusing effort; does not cure myopia or replace glasses.',
      steps: [
        'Light the room comfortably without glare on your screen.',
        'Look at something 6 m (20 ft) away, or the farthest point available.',
        'Relax your focus without forcing sharpness and blink normally.'
      ],
      durationSec: 20,
      locked: false
    },
    {
      id: 'blink',
      title: 'Complete Blink Set',
      evidence: 'limited',
      caveat: 'Never squeeze hard. Skip after recent eye or eyelid surgery.',
      steps: [
        'Relax your shoulders and face.',
        'Gently close your eyes for 2 seconds, then open for 2 seconds.',
        'Close with a comfortable, gentle lid squeeze for 2 seconds, then open and relax for 2 seconds.',
        'Repeat 15 times, up to three sets daily.'
      ],
      durationSec: 120,
      locked: false
    },
    {
      id: 'nearFar',
      title: 'Near–Far Focus Shift',
      evidence: 'limited',
      caveat: 'Ask an eye examiner first if you have focusing discomfort. At most twice daily.',
      steps: [
        'Hold your thumb 30–40 cm (12–16 in) from your eyes.',
        'Focus on your thumb for 5 seconds, then shift to a target 6 m away for 5 seconds.',
        'Repeat 10 times slowly without straining.'
      ],
      durationSec: 100,
      locked: false
    },
    {
      id: 'palms',
      title: 'Gentle Palming',
      evidence: 'none',
      caveat: 'Never press on your eyes. Stop if uncomfortable.',
      steps: [
        'Wash and warm your hands.',
        'Cup your palms gently over closed eyes without touching the eyelids.',
        'Breathe slowly and rest for 30 seconds.'
      ],
      durationSec: 30,
      locked: false
    },
    {
      id: 'circles',
      title: 'Slow Eye Circles',
      evidence: 'none',
      caveat: 'Stop immediately if you feel dizzy or uncomfortable.',
      steps: [
        'Keep your head still and face relaxed.',
        'Move your gaze in a slow, comfortable circle.',
        'Complete three circles each way.'
      ],
      durationSec: 30,
      locked: false
    },
    {
      id: 'eight',
      title: 'Sideways Figure Eight',
      evidence: 'none',
      caveat: 'Stop if dizzy or strained.',
      steps: [
        'Imagine a large sideways figure eight about 3 m away.',
        'Trace it slowly with your eyes for 30 seconds.',
        'Reverse direction halfway through.'
      ],
      durationSec: 60,
      locked: false
    },
    {
      id: 'compress',
      title: 'Warm Lid Compress',
      evidence: 'care',
      caveat: 'Once daily. Remove contact lenses first. Never hot, no pressure, skip with a painful red eye.',
      steps: [
        'Test a clean warm damp cloth on your inner wrist to confirm it is comfortably warm, never hot.',
        'Remove contact lenses if worn.',
        'Rest the cloth gently over closed eyelids for 5 minutes.'
      ],
      durationSec: 300,
      locked: false
    },
    {
      id: 'pencil',
      title: 'Clinician Convergence Exercise',
      evidence: 'clinician',
      caveat: 'Only perform if specifically prescribed by your optometrist or ophthalmologist.',
      steps: [
        'Follow the exact distance, repetitions, and stop rules given by your eye doctor.',
        'Stop immediately for double vision, headache, or eye pain.'
      ],
      durationSec: 0,
      locked: true
    }
  ];

  const settings = JSON.parse(JSON.stringify(PRESETS.prevent));
  if (params.get('onboarded') === '1' || isOverlay || isToast) {
    settings.onboarded = true;
  }
  const qMode = params.get('mode');
  if (qMode === 'gentle' || qMode === 'balanced' || qMode === 'strict') {
    settings.mode = qMode;
  }
  const qTheme = params.get('theme');
  if (qTheme === 'light' || qTheme === 'dark' || qTheme === 'system') {
    settings.theme = qTheme;
  }
  const qText = Number(params.get('text'));
  if (!Number.isNaN(qText) && qText >= 100 && qText <= 200) {
    settings.textPercent = Math.round(qText);
  }

  function makeStats(offsetDays, overrides = {}) {
    return Object.assign({
      schemaVersion: 1,
      date: localDateStr(offsetDays),
      activeSec: 19620,
      longestSec: 2700,
      microDue: 16,
      microDone: 15,
      longDue: 4,
      longDone: 4,
      qualityDue: 16,
      quietDone: 14,
      natural: 3,
      skipped: 1,
      snoozes: 2,
      blinkSets: 2,
      blinkOffered: true,
      lateSec: 0,
      lateObserved: false,
      bedtimeEnabled: true,
      outdoorMin: 35,
      light: [true, true, true],
      posture: [true, true, false],
      symptoms: { blur: 2, dryness: 3, ache: 1, headache: 1 },
      symptomDismissed: false,
      exerciseCounts: { gaze: 15, blink: 2 }
    }, overrides);
  }

  function computeScore(stats) {
    if (stats.activeSec === 0) {
      return { total: null, band: 'Rest day', parts: [], tip: 'Enjoy your screen-free time.' };
    }
    if (stats.activeSec < 1800 && stats.microDue === 0 && stats.longDue === 0) {
      return { total: null, band: 'Not enough data', parts: [], tip: 'Keep working normally to see today’s score.' };
    }
    const fMicro = stats.microDue > 0 ? Math.min(1, stats.microDone / stats.microDue) : null;
    const fQuality = stats.qualityDue > 0 ? Math.min(1, stats.quietDone / stats.qualityDue) : null;
    const fLong = stats.longDue > 0 ? Math.min(1, stats.longDone / stats.longDue) : null;
    const fCont = stats.activeSec > 0 ? Math.max(0, Math.min(1, (10800 - stats.longestSec) / 7200)) : null;
    const fBlink = stats.blinkOffered ? Math.min(1, stats.blinkSets / 3) : null;
    const fLate = (stats.bedtimeEnabled && stats.lateObserved) ? Math.max(0, Math.min(1, 1 - stats.lateSec / 3600)) : null;
    const fOut = stats.outdoorMin != null ? Math.min(1, stats.outdoorMin / 120) : null;
    const fLight = stats.light ? stats.light.filter(Boolean).length / 3 : null;
    const fPosture = stats.posture ? stats.posture.filter(Boolean).length / 3 : null;

    const parts = [
      { key: 'micro', weight: 20, fraction: fMicro },
      { key: 'quality', weight: 10, fraction: fQuality },
      { key: 'long', weight: 20, fraction: fLong },
      { key: 'continuous', weight: 15, fraction: fCont },
      { key: 'blink', weight: 10, fraction: fBlink },
      { key: 'late', weight: 10, fraction: fLate },
      { key: 'outdoor', weight: 5, fraction: fOut },
      { key: 'light', weight: 5, fraction: fLight },
      { key: 'posture', weight: 5, fraction: fPosture }
    ];

    let num = 0;
    let den = 0;
    let worstKey = null;
    let worstMissing = 0;
    for (const p of parts) {
      if (p.fraction !== null) {
        num += p.weight * p.fraction;
        den += p.weight;
        const missing = p.weight * (1 - p.fraction);
        if (missing > worstMissing) {
          worstMissing = missing;
          worstKey = p.key;
        }
      }
    }
    const total = den > 0 ? Math.round((100 * num) / den) : null;
    let band = 'Not enough data';
    if (total !== null) {
      band = total >= 80 ? 'Great' : total >= 60 ? 'Good' : 'Try one change tomorrow';
    }
    const tips = {
      micro: 'Take the next short eye break when it appears.',
      quality: 'Step back from typing during your next break.',
      long: 'Take a full 5-minute rest away from the screen.',
      continuous: 'Break up long stretches before 60 minutes.',
      blink: 'Try one gentle 2-minute blink set during your next long rest.',
      late: 'Wrap up demanding screen work before your wind-down hour.',
      outdoor: 'Step outside for 20–30 minutes of daylight if you can.',
      light: 'Try a soft indirect lamp beside your screen.',
      posture: 'Raise your screen or sit back to arm’s length.'
    };
    return {
      total,
      band,
      parts,
      tip: worstKey ? tips[worstKey] : 'Keep your usual rhythm.'
    };
  }

  const historyDays = [
    makeStats(-6, { activeSec: 21000, microDone: 13, microDue: 16, outdoorMin: 20, symptoms: { blur: 3, dryness: 4, ache: 2, headache: 2 } }),
    makeStats(-5, { activeSec: 18400, microDone: 15, microDue: 16, outdoorMin: 45, symptoms: { blur: 2, dryness: 3, ache: 2, headache: 1 } }),
    makeStats(-4, { activeSec: 0, microDue: 0, microDone: 0, longDue: 0, longDone: 0, qualityDue: 0, quietDone: 0, outdoorMin: 90, symptoms: null }),
    makeStats(-3, { activeSec: 24200, microDone: 17, microDue: 18, outdoorMin: 30, symptoms: { blur: 2, dryness: 3, ache: 1, headache: 1 } }),
    makeStats(-2, { activeSec: 22100, microDone: 16, microDue: 17, outdoorMin: 40, symptoms: { blur: 2, dryness: 2, ache: 1, headache: 0 } }),
    makeStats(-1, { activeSec: 20500, microDone: 15, microDue: 16, outdoorMin: 50, symptoms: { blur: 1, dryness: 2, ache: 1, headache: 0 } }),
    makeStats(0, { activeSec: 19620, microDone: 15, microDue: 16, outdoorMin: 35, symptoms: null })
  ];

  let seq = 1;
  let breakCounter = 1;
  const schedule = {
    phase: settings.onboarded ? 'work' : 'setup',
    microInSec: 760,
    longInSec: 1960,
    nextKind: 'micro',
    nextInSec: 760,
    pauseReason: null,
    pauseUntil: null,
    settleSec: 0,
    graceLeftSec: 0,
    currentRunSec: 2140,
    current: null,
    detection: {
      idleSec: 3,
      fullscreen: false,
      microphone: false,
      camera: null,
      tray: true
    }
  };

  function makeBreakInfo(kind, phase) {
    const mode = settings.mode;
    const isPractice = kind === 'practice';
    const isExercise = kind === 'exercise';
    const isLong = kind === 'long' || kind === 'extended';
    const durationSec = isPractice
      ? 10
      : isExercise
        ? 120
        : kind === 'extended'
          ? 900
          : isLong
            ? settings.longDurationSec
            : settings.microDurationSec;
    const instruction =
      kind === 'micro'
        ? 'Look into the distance'
        : kind === 'long'
          ? 'Step away from the screen'
          : kind === 'extended'
            ? 'Take a longer walk away from screens'
            : kind === 'practice'
              ? 'Practice rest · Look far away'
              : 'Complete Blink Set';
    const detail =
      kind === 'micro'
        ? 'Find something 6 m (20 ft) away. Blink gently five times.'
        : kind === 'long'
          ? 'Stand, relax your shoulders and look far away.'
          : kind === 'extended'
            ? 'Take a walk outside if you can.'
            : kind === 'practice'
              ? 'This is a 10-second practice break. It never affects your stats.'
              : 'Gently close 2s, open 2s, soft squeeze 2s, open 2s.';

    return {
      id: `brk-${breakCounter++}`,
      kind,
      mode,
      durationSec,
      remainingSec: durationSec,
      warningLeftSec: phase === 'warning' ? settings.warningSec : 0,
      snoozes: 0,
      canSnooze: !isPractice && !isExercise && mode !== 'strict',
      canSkip: mode !== 'strict',
      scheduled: !isPractice && !isExercise,
      exerciseId: isExercise ? 'blink' : null,
      stepIndex: 0,
      cycle: isExercise ? 1 : 0,
      instruction,
      detail
    };
  }

  // Initialize overlay/toast standalone preview states
  if (isOverlay) {
    const kind = params.get('kind') || 'micro';
    schedule.phase = 'break';
    schedule.current = makeBreakInfo(kind, 'break');
    schedule.current.remainingSec = Math.max(5, Math.min(schedule.current.durationSec, schedule.current.durationSec - 3));
  } else if (isToast) {
    const qPhase = params.get('phase') || 'warning';
    const kind = params.get('kind') || 'micro';
    schedule.phase = qPhase;
    schedule.current = makeBreakInfo(kind, qPhase);
    if (qPhase === 'grace') {
      schedule.graceLeftSec = 45;
      schedule.current.warningLeftSec = 0;
    } else if (qPhase === 'ready') {
      schedule.current.warningLeftSec = 0;
    }
  }

  const listeners = new Map();
  function emit(eventName, payload) {
    const set = listeners.get(eventName);
    if (!set) return;
    for (const cb of set) {
      try {
        cb({ event: eventName, payload });
      } catch (err) {
        console.error('[mock-tauri] listener error:', err);
      }
    }
  }

  function buildInsights() {
    const days = historyDays.map((s) => ({ stats: s, score: computeScore(s) }));
    const scored = days.map((d) => d.score.total).filter((t) => t !== null);
    const average7 = scored.length ? Math.round(scored.reduce((a, b) => a + b, 0) / scored.length) : null;
    let streak = 0;
    for (let i = days.length - 1; i >= 0; i--) {
      if (days[i].score.total === null) continue;
      if (days[i].score.total >= 80) streak++;
      else break;
    }
    return {
      days,
      average7,
      streak,
      worsening: params.get('worsening') === '1'
    };
  }

  function buildTick() {
    seq += 1;
    const todayStats = historyDays[historyDays.length - 1];
    return {
      seq,
      schedule: JSON.parse(JSON.stringify(schedule)),
      today: {
        stats: JSON.parse(JSON.stringify(todayStats)),
        score: computeScore(todayStats)
      }
    };
  }

  function buildSnapshot() {
    return {
      settings: JSON.parse(JSON.stringify(settings)),
      tick: buildTick(),
      exercises: EXERCISES.map((ex) => ({
        ...ex,
        locked: ex.id === 'pencil' ? !settings.pencilAcknowledged : ex.locked
      })),
      insights: buildInsights(),
      configDir: 'C:\\Users\\Demo\\AppData\\Roaming\\app.farsight.desktop',
      platform: 'windows'
    };
  }

  // 1 Hz simulated engine tick
  setInterval(() => {
    const today = historyDays[historyDays.length - 1];
    if (schedule.phase === 'work') {
      today.activeSec += 1;
      schedule.currentRunSec += 1;
      if (schedule.microInSec > 0) schedule.microInSec -= 1;
      if (schedule.longInSec > 0) schedule.longInSec -= 1;
      schedule.nextKind = schedule.longInSec <= schedule.microInSec ? 'long' : 'micro';
      schedule.nextInSec = Math.min(schedule.microInSec, schedule.longInSec);

      if (schedule.nextInSec <= settings.warningSec) {
        schedule.phase = 'warning';
        schedule.current = makeBreakInfo(schedule.nextKind, 'warning');
        schedule.current.warningLeftSec = schedule.nextInSec;
        emit('prebreak', JSON.parse(JSON.stringify(schedule.current)));
      }
    } else if (schedule.phase === 'warning' && schedule.current) {
      if (schedule.current.warningLeftSec > 1) {
        schedule.current.warningLeftSec -= 1;
        schedule.nextInSec = schedule.current.warningLeftSec;
      } else {
        schedule.current.warningLeftSec = 0;
        schedule.phase = 'break';
        schedule.nextInSec = 0;
        emit('break-start', JSON.parse(JSON.stringify(schedule.current)));
        if (settings.sound) emit('chime', null);
      }
    } else if (schedule.phase === 'grace' && schedule.current) {
      if (schedule.graceLeftSec > 1) {
        schedule.graceLeftSec -= 1;
      } else {
        schedule.graceLeftSec = 0;
        schedule.phase = 'ready';
      }
    } else if (schedule.phase === 'break' && schedule.current) {
      if (schedule.current.remainingSec > 1) {
        schedule.current.remainingSec -= 1;
        if (schedule.current.exerciseId === 'blink') {
          const elapsed = schedule.current.durationSec - schedule.current.remainingSec;
          schedule.current.cycle = Math.min(15, Math.floor(elapsed / 8) + 1);
        }
      } else {
        const finished = schedule.current;
        if (finished.scheduled) {
          if (finished.kind === 'micro') {
            today.microDue += 1;
            today.microDone += 1;
            schedule.microInSec = settings.microIntervalSec;
          } else {
            today.longDue += 1;
            today.longDone += 1;
            schedule.microInSec = settings.microIntervalSec;
            schedule.longInSec = settings.longIntervalSec;
            schedule.currentRunSec = 0;
          }
          today.qualityDue += 1;
          today.quietDone += 1;
        }
        schedule.current = null;
        schedule.phase = settings.onboarded ? 'work' : 'setup';
        emit('break-end', { id: finished.id, outcome: 'completed' });
        emit('stats-changed', buildInsights());
        if (settings.sound) emit('chime', null);
      }
    }
    emit('tick', buildTick());
  }, 1000);

  window.__TAURI__ = {
    core: {
      invoke: async function (cmd, args = {}) {
        switch (cmd) {
          case 'get_snapshot':
            return buildSnapshot();
          case 'get_insights':
            return buildInsights();
          case 'save_settings': {
            const incoming = args.settings || {};
            Object.assign(settings, JSON.parse(JSON.stringify(incoming)));
            if (settings.onboarded && schedule.phase === 'setup') {
              schedule.phase = 'work';
              schedule.microInSec = settings.microIntervalSec;
              schedule.longInSec = settings.longIntervalSec;
              schedule.nextInSec = Math.min(schedule.microInSec, schedule.longInSec);
            }
            emit('settings-changed', JSON.parse(JSON.stringify(settings)));
            emit('stats-changed', buildInsights());
            const t = buildTick();
            emit('tick', t);
            return JSON.parse(JSON.stringify(settings));
          }
          case 'start_break': {
            const kind = args.kind || 'micro';
            if (kind === 'practice') {
              schedule.phase = 'warning';
              schedule.current = makeBreakInfo('practice', 'warning');
              schedule.current.warningLeftSec = 5;
              emit('prebreak', JSON.parse(JSON.stringify(schedule.current)));
            } else {
              schedule.phase = 'break';
              schedule.current = makeBreakInfo(kind, 'break');
              emit('break-start', JSON.parse(JSON.stringify(schedule.current)));
              if (settings.sound) emit('chime', null);
            }
            const t = buildTick();
            emit('tick', t);
            return t;
          }
          case 'start_exercise': {
            const exId = args.exerciseId;
            const ex = EXERCISES.find((e) => e.id === exId);
            if (!ex) throw 'Unknown exercise';
            schedule.phase = 'break';
            schedule.current = makeBreakInfo('exercise', 'break');
            schedule.current.exerciseId = ex.id;
            schedule.current.durationSec = ex.durationSec || 60;
            schedule.current.remainingSec = ex.durationSec || 60;
            schedule.current.instruction = ex.title;
            schedule.current.detail = ex.steps[0] || '';
            schedule.current.cycle = ex.id === 'blink' ? 1 : 0;
            emit('break-start', JSON.parse(JSON.stringify(schedule.current)));
            const t = buildTick();
            emit('tick', t);
            return t;
          }
          case 'break_action': {
            if (!schedule.current || schedule.current.id !== args.id) {
              throw 'Break changed';
            }
            const action = args.action;
            const cur = schedule.current;
            const today = historyDays[historyDays.length - 1];
            if (action === 'start') {
              schedule.phase = 'break';
              cur.warningLeftSec = 0;
              emit('break-start', JSON.parse(JSON.stringify(cur)));
              if (settings.sound) emit('chime', null);
            } else if (action === 'snooze') {
              if (!cur.canSnooze) throw 'Action unavailable';
              cur.snoozes += 1;
              if (cur.mode === 'balanced' && cur.snoozes >= 2) cur.canSnooze = false;
              today.snoozes += 1;
              schedule.phase = settings.onboarded ? 'work' : 'setup';
              schedule.microInSec = 120;
              schedule.nextInSec = 120;
              schedule.current = null;
              emit('break-end', { id: cur.id, outcome: 'snoozed' });
            } else if (action === 'skip' || action === 'emergency') {
              if (action === 'skip' && !cur.canSkip) throw 'Action unavailable';
              if (cur.scheduled) {
                if (cur.kind === 'micro') {
                  today.microDue += 1;
                  schedule.microInSec = settings.microIntervalSec;
                } else {
                  today.longDue += 1;
                  schedule.microInSec = settings.microIntervalSec;
                  schedule.longInSec = settings.longIntervalSec;
                }
                today.skipped += 1;
                today.qualityDue += 1;
              }
              schedule.phase = settings.onboarded ? 'work' : 'setup';
              schedule.current = null;
              emit('break-end', { id: cur.id, outcome: 'skipped' });
              emit('stats-changed', buildInsights());
            }
            const t = buildTick();
            emit('tick', t);
            return t;
          }
          case 'pause': {
            const dur = args.duration || 'minutes30';
            schedule.phase = 'paused';
            schedule.current = null;
            if (dur === 'meeting') {
              schedule.pauseReason = 'meeting';
              schedule.pauseUntil = null;
            } else if (dur === 'tomorrow') {
              schedule.pauseReason = 'tomorrow';
              const d = new Date();
              d.setDate(d.getDate() + 1);
              d.setHours(0, 0, 0, 0);
              schedule.pauseUntil = d.toISOString();
            } else {
              schedule.pauseReason = 'timed';
              const mins = dur === 'minutes120' ? 120 : dur === 'minutes60' ? 60 : 30;
              schedule.pauseUntil = new Date(Date.now() + mins * 60000).toISOString();
            }
            const t = buildTick();
            emit('tick', t);
            return t;
          }
          case 'resume': {
            schedule.phase = settings.onboarded ? 'work' : 'setup';
            schedule.pauseReason = null;
            schedule.pauseUntil = null;
            const t = buildTick();
            emit('tick', t);
            return t;
          }
          case 'save_check_in': {
            const check = args.check || {};
            const today = historyDays[historyDays.length - 1];
            if (check.outdoorMin !== undefined && check.outdoorMin !== null) today.outdoorMin = check.outdoorMin;
            if (check.light !== undefined && check.light !== null) today.light = check.light;
            if (check.posture !== undefined && check.posture !== null) today.posture = check.posture;
            if (check.symptoms !== undefined && check.symptoms !== null) today.symptoms = check.symptoms;
            if (check.symptomDismissed !== undefined && check.symptomDismissed !== null) today.symptomDismissed = check.symptomDismissed;
            const ins = buildInsights();
            emit('stats-changed', ins);
            emit('tick', buildTick());
            return ins;
          }
          case 'open_main': {
            emit('navigate', args.section || 'today');
            return null;
          }
          case 'hide_window':
            return null;
          case 'quit_app':
            return null;
          default:
            throw `Unknown command: ${cmd}`;
        }
      }
    },
    event: {
      listen: async function (eventName, handler) {
        if (!listeners.has(eventName)) listeners.set(eventName, new Set());
        listeners.get(eventName).add(handler);
        return function unlisten() {
          listeners.get(eventName)?.delete(handler);
        };
      }
    }
  };
})();
