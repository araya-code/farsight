/* FarSight Break Overlay Window (overlay.html?display=n&count=N) */
(function () {
  const API = window.FarSightAPI;

  let currentBreak = null;
  let holdTimer = null;
  let holdStart = 0;
  let holdRaf = null;
  let hydrated = false;
  let pendingTick = null;
  const HOLD_MS = 3000;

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
  }

  function kindLabel(info) {
    const modeCap = info.mode ? info.mode[0].toUpperCase() + info.mode.slice(1) : '';
    const map = {
      micro: 'Eye break',
      long: 'Long rest',
      extended: 'Extended rest',
      practice: 'Practice rest',
      exercise: 'Guided exercise'
    };
    const base = map[info.kind] || 'Eye break';
    return `${base} · ${modeCap}`;
  }

  function cancelHold() {
    if (holdTimer) { clearTimeout(holdTimer); holdTimer = null; }
    if (holdRaf) { cancelAnimationFrame(holdRaf); holdRaf = null; }
    const circle = document.getElementById('hold-progress');
    if (circle) circle.style.strokeDashoffset = '56.55';
    const label = document.getElementById('hold-label');
    if (label) label.textContent = 'Hold 3s · Emergency exit';
  }

  function startHold() {
    if (!currentBreak || holdTimer) return;
    holdStart = performance.now();
    const circle = document.getElementById('hold-progress');
    const label = document.getElementById('hold-label');
    const circumference = 56.55;

    function tickHold(now) {
      const elapsed = now - holdStart;
      const pct = Math.min(1, elapsed / HOLD_MS);
      if (circle) circle.style.strokeDashoffset = String(circumference * (1 - pct));
      if (label) label.textContent = `Hold… ${Math.ceil((HOLD_MS - elapsed) / 1000)}s`;
      if (pct < 1 && holdTimer) {
        holdRaf = requestAnimationFrame(tickHold);
      }
    }

    holdTimer = setTimeout(async () => {
      const id = currentBreak ? currentBreak.id : null;
      cancelHold();
      if (id) {
        try { await API.breakAction(id, 'emergency'); } catch (_) {}
      }
    }, HOLD_MS);
    holdRaf = requestAnimationFrame(tickHold);
  }

  function renderBreak(info) {
    currentBreak = info;
    const backdrop = document.getElementById('overlay-backdrop');
    const card = document.getElementById('overlay-card');
    if (!info) {
      backdrop.hidden = true;
      return;
    }
    backdrop.hidden = false;
    backdrop.classList.toggle('gentle-window', info.mode === 'gentle');

    document.getElementById('ov-kind').textContent = kindLabel(info);
    document.getElementById('ov-title').textContent = info.instruction || 'Rest your eyes';
    document.getElementById('ov-detail').textContent = info.detail || '';
    document.getElementById('ov-time').textContent = API.fmtMmSs(info.remainingSec);

    const cycleEl = document.getElementById('ov-cycle');
    if (info.cycle && info.cycle > 0) {
      cycleEl.hidden = false;
      const totalCycles = info.exerciseId === 'blink' ? 15 : info.exerciseId === 'nearFar' ? 10 : 0;
      cycleEl.textContent = totalCycles > 0 ? `Cycle ${info.cycle} of ${totalCycles}` : `Cycle ${info.cycle}`;
    } else {
      cycleEl.hidden = true;
    }

    const total = Math.max(1, info.durationSec || 1);
    const donePct = Math.min(100, Math.max(0, ((total - info.remainingSec) / total) * 100));
    document.getElementById('ov-progress').style.width = `${donePct}%`;

    const snoozeBtn = document.getElementById('ov-snooze');
    const skipBtn = document.getElementById('ov-skip');
    const holdBtn = document.getElementById('ov-emergency-hold');

    snoozeBtn.hidden = !info.canSnooze;
    skipBtn.hidden = !info.canSkip;
    skipBtn.textContent = (info.kind === 'exercise' || info.kind === 'practice') ? 'Stop' : 'Skip';
    holdBtn.hidden = info.mode !== 'strict';

    if (card && !card.dataset.ready) {
      card.dataset.ready = '1';
    }
  }

  async function init() {
    document.getElementById('ov-snooze').onclick = () => {
      if (currentBreak) API.breakAction(currentBreak.id, 'snooze').catch(() => {});
    };
    document.getElementById('ov-skip').onclick = () => {
      if (currentBreak && currentBreak.canSkip) API.breakAction(currentBreak.id, 'skip').catch(() => {});
    };
    document.getElementById('ov-eye-emergency').onclick = () => {
      API.openMain('emergency').catch(() => {});
    };

    const holdBtn = document.getElementById('ov-emergency-hold');
    holdBtn.addEventListener('pointerdown', (e) => {
      if (e.button !== 0) return;
      startHold();
    });
    holdBtn.addEventListener('pointerup', cancelHold);
    holdBtn.addEventListener('pointerleave', cancelHold);
    holdBtn.addEventListener('pointercancel', cancelHold);
    holdBtn.addEventListener('contextmenu', (e) => {
      e.preventDefault();
      cancelHold();
    });
    window.addEventListener('blur', cancelHold);
    window.addEventListener('pointercancel', cancelHold);
    holdBtn.addEventListener('keydown', (e) => {
      if ((e.key === ' ' || e.key === 'Enter') && !e.repeat) {
        e.preventDefault();
        startHold();
      }
    });
    holdBtn.addEventListener('keyup', (e) => {
      if (e.key === ' ' || e.key === 'Enter') cancelHold();
    });

    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' && currentBreak && currentBreak.canSkip) {
        e.preventDefault();
        API.breakAction(currentBreak.id, 'skip').catch(() => {});
      }
    });

    await API.subscribeAll({
      onTick: (tick) => {
        if (!hydrated) { pendingTick = tick; return; }
        if (tick.schedule.phase === 'break' && tick.schedule.current) {
          renderBreak(tick.schedule.current);
        } else {
          renderBreak(null);
        }
      },
      onBreakStart: (info) => renderBreak(info),
      onBreakEnd: () => { cancelHold(); renderBreak(null); },
      onSettingsChanged: (s) => applySettings(s)
    });

    const snap = await API.getSnapshot();
    API.updateSeq(snap.tick.seq);
    hydrated = true;
    applySettings(snap.settings);
    const activeTick = (pendingTick && pendingTick.seq > snap.tick.seq) ? pendingTick : snap.tick;
    pendingTick = null;
    if (activeTick.schedule.phase === 'break' && activeTick.schedule.current) {
      renderBreak(activeTick.schedule.current);
    } else {
      renderBreak(null);
    }
  }

  document.addEventListener('DOMContentLoaded', init);
})();
