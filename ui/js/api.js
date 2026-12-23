/* Thin IPC wrapper around window.__TAURI__.core.invoke + event.listen */
(function () {
  let lastSeq = -1;

  function invoke(cmd, args = {}) {
    return window.__TAURI__.core.invoke(cmd, args);
  }

  async function listen(eventName, handler) {
    return window.__TAURI__.event.listen(eventName, (ev) => handler(ev.payload));
  }

  async function subscribeAll(handlers) {
    const unlisteners = [];
    if (handlers.onTick) {
      unlisteners.push(await listen('tick', (payload) => {
        if (!payload || typeof payload.seq !== 'number') return;
        if (payload.seq <= lastSeq) return;
        lastSeq = payload.seq;
        handlers.onTick(payload);
      }));
    }
    const map = [
      ['prebreak', handlers.onPrebreak],
      ['break-start', handlers.onBreakStart],
      ['break-end', handlers.onBreakEnd],
      ['settings-changed', handlers.onSettingsChanged],
      ['stats-changed', handlers.onStatsChanged],
      ['navigate', handlers.onNavigate],
      ['chime', handlers.onChime]
    ];
    for (const [name, fn] of map) {
      if (fn) unlisteners.push(await listen(name, fn));
    }
    return () => unlisteners.forEach((u) => { try { u(); } catch (_) {} });
  }

  function updateSeq(seq) {
    if (typeof seq === 'number' && seq > lastSeq) lastSeq = seq;
  }

  function fmtMmSs(totalSec) {
    const s = Math.max(0, Math.floor(totalSec || 0));
    const m = Math.floor(s / 60);
    const r = s % 60;
    return `${String(m).padStart(2, '0')}:${String(r).padStart(2, '0')}`;
  }

  function fmtDurationHuman(totalSec) {
    const s = Math.max(0, Math.floor(totalSec || 0));
    const h = Math.floor(s / 3600);
    const m = Math.floor((s % 3600) / 60);
    if (h > 0) return `${h}h ${m}m`;
    return `${m}m`;
  }

  function localDateStr(offsetDays = 0) {
    const d = new Date();
    d.setDate(d.getDate() + offsetDays);
    const y = d.getFullYear();
    const m = String(d.getMonth() + 1).padStart(2, '0');
    const day = String(d.getDate()).padStart(2, '0');
    return `${y}-${m}-${day}`;
  }

  function fmtClockTime(isoString) {
    if (!isoString) return '';
    const d = new Date(isoString);
    if (Number.isNaN(d.getTime())) return '';
    return d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  }

  function presetSettings(profile) {
    const isProtect = profile === 'protect';
    return {
      schemaVersion: 1,
      onboarded: false,
      profile: isProtect ? 'protect' : 'prevent',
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
      symptomPrompt: isProtect,
      examDue: isProtect ? localDateStr(0) : null,
      sound: false,
      autostart: false,
      theme: 'dark',
      highContrast: false,
      reduceTransparency: false,
      textPercent: 100
    };
  }

  window.FarSightAPI = {
    invoke,
    subscribeAll,
    updateSeq,
    fmtMmSs,
    fmtDurationHuman,
    localDateStr,
    fmtClockTime,
    presetSettings,
    getSnapshot: () => invoke('get_snapshot', {}),
    getInsights: () => invoke('get_insights', {}),
    saveSettings: (settings) => invoke('save_settings', { settings }),
    startBreak: (kind) => invoke('start_break', { kind }),
    breakAction: (id, action) => invoke('break_action', { id, action }),
    startExercise: (exerciseId) => invoke('start_exercise', { exerciseId }),
    pause: (duration) => invoke('pause', { duration }),
    resume: () => invoke('resume', {}),
    saveCheckIn: (check) => invoke('save_check_in', { check }),
    openMain: (section) => invoke('open_main', { section }),
    hideWindow: () => invoke('hide_window', {}),
    quitApp: () => invoke('quit_app', {})
  };
})();
