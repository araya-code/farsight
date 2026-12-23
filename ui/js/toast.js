/* FarSight Pre-Break Toast Window (toast.html) */
(function () {
  const API = window.FarSightAPI;
  let currentBreak = null;
  let warningSec = 10;
  let hydrated = false;
  let pendingTick = null;

  function applySettings(settings) {
    if (!settings) return;
    let theme = settings.theme || 'dark';
    if (theme === 'system') {
      theme = window.matchMedia && window.matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark';
    }
    document.documentElement.setAttribute('data-theme', theme);
    document.documentElement.classList.toggle('high-contrast', !!settings.highContrast);
    document.documentElement.classList.toggle('reduce-transparency', !!settings.reduceTransparency);
    const pct = Math.min(200, Math.max(100, Number(settings.textPercent || 100)));
    document.documentElement.style.fontSize = `${(16 * pct) / 100}px`;
    warningSec = Math.max(1, Number(settings.warningSec || 10));
  }

  function renderToast(phase, info, graceLeftSec) {
    const card = document.getElementById('toast-card');
    if (!info || !['warning', 'grace', 'ready'].includes(phase)) {
      card.hidden = true;
      currentBreak = null;
      return;
    }
    card.hidden = false;
    currentBreak = info;

    const titleEl = document.getElementById('ts-title');
    const subEl = document.getElementById('ts-sub');
    const fillEl = document.getElementById('ts-progress');
    const isLong = info.kind === 'long' || info.kind === 'extended';
    const baseName = isLong ? 'Long rest' : 'Eye break';

    if (phase === 'warning') {
      titleEl.textContent = `${baseName} in ${info.warningLeftSec}s`;
      subEl.textContent = `${info.durationSec >= 60 ? `${Math.round(info.durationSec / 60)} min` : `${info.durationSec}s`} to rest your eyes`;
      const pct = Math.min(100, Math.max(0, ((warningSec - info.warningLeftSec) / warningSec) * 100));
      fillEl.style.width = `${pct}%`;
    } else if (phase === 'grace') {
      titleEl.textContent = 'Waiting for a pause in your typing';
      subEl.textContent = `${baseName} ready (${graceLeftSec || 0}s quiet gap)`;
      fillEl.style.width = '100%';
    } else if (phase === 'ready') {
      titleEl.textContent = 'Break ready';
      subEl.textContent = `Start ${baseName.toLowerCase()} when you finish this thought`;
      fillEl.style.width = '100%';
    }

    document.getElementById('ts-snooze').hidden = !info.canSnooze;
    document.getElementById('ts-skip').hidden = !info.canSkip;
  }

  async function init() {
    document.getElementById('ts-start').onclick = () => {
      if (currentBreak) API.breakAction(currentBreak.id, 'start').catch(() => {});
    };
    document.getElementById('ts-snooze').onclick = () => {
      if (currentBreak) API.breakAction(currentBreak.id, 'snooze').catch(() => {});
    };
    document.getElementById('ts-skip').onclick = () => {
      if (currentBreak) API.breakAction(currentBreak.id, 'skip').catch(() => {});
    };
    document.getElementById('ts-close').onclick = () => {
      API.hideWindow().catch(() => {});
    };

    await API.subscribeAll({
      onTick: (tick) => {
        if (!hydrated) { pendingTick = tick; return; }
        renderToast(tick.schedule.phase, tick.schedule.current, tick.schedule.graceLeftSec);
      },
      onPrebreak: (info) => renderToast('warning', info, 0),
      onBreakStart: () => renderToast('break', null, 0),
      onBreakEnd: () => renderToast('work', null, 0),
      onSettingsChanged: (s) => applySettings(s)
    });

    const snap = await API.getSnapshot();
    API.updateSeq(snap.tick.seq);
    hydrated = true;
    applySettings(snap.settings);
    const activeTick = (pendingTick && pendingTick.seq > snap.tick.seq) ? pendingTick : snap.tick;
    pendingTick = null;
    renderToast(activeTick.schedule.phase, activeTick.schedule.current, activeTick.schedule.graceLeftSec);
  }

  document.addEventListener('DOMContentLoaded', init);
})();
