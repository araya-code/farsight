/* 7-step keyboard-accessible anchored tour (DESIGN B step 5) */
(function () {
  const API = window.FarSightAPI;

  function createTour(rootEl, { getSnapshot, navigateTo }) {
    let active = false;
    let stepIndex = 0;
    let ownedPause = false;
    let previousFocus = null;

    const STEPS = [
      {
        selector: '#hero-countdown',
        section: 'today',
        title: 'Next break countdown',
        body: 'Only active time counts. If you step away or lock your screen, the timer pauses automatically.'
      },
      {
        selector: '#btn-pause-menu',
        section: 'today',
        title: 'Pause anytime',
        body: 'Protect a call, presentation, or focus block with a quick timed pause or "I’m in a meeting".'
      },
      {
        selector: '[data-nav="schedule"]',
        section: 'today',
        title: 'Plan quiet hours',
        body: 'Set recurring Quiet plans for standups or deep work, and configure smart mic/camera/fullscreen pauses.'
      },
      {
        selector: '[data-nav="exercises"]',
        section: 'today',
        title: 'Try exercises safely',
        body: 'Enable or practice guided eye-care sets with clear safety rules and evidence labels.'
      },
      {
        selector: '#today-score-card',
        section: 'today',
        title: 'See what counted',
        body: 'Your Eye Habit Score reflects today’s breaks, posture, lighting, and outdoor time—never your eyesight.'
      },
      {
        selector: '.sidebar',
        section: 'today',
        title: 'Runs quietly in the background',
        body: () => {
          const snap = getSnapshot();
          const hasTray = snap && snap.tick && snap.tick.schedule && snap.tick.schedule.detection && snap.tick.schedule.detection.tray;
          return hasTray
            ? 'Close the window to keep reminders running from your system tray.'
            : 'Keep FarSight open or minimized to keep your break reminders running.';
        }
      },
      {
        selector: '#btn-start-break',
        section: 'today',
        title: 'Try a break anytime',
        body: 'You can start a break early, run a blink set, or replay this tour from Help / Tutorial.'
      }
    ];

    function onKeyDown(e) {
      if (!active) return;
      if (e.key === 'Escape') {
        e.preventDefault();
        stop();
      }
    }

    async function start() {
      if (active) return;
      previousFocus = document.activeElement;
      active = true;
      stepIndex = 0;
      const snap = getSnapshot();
      if (snap && snap.tick && snap.tick.schedule && snap.tick.schedule.phase === 'work') {
        try {
          await API.pause('minutes30');
          ownedPause = true;
        } catch (_) {}
      }
      document.addEventListener('keydown', onKeyDown);
      render();
    }

    async function stop() {
      if (!active) return;
      active = false;
      document.removeEventListener('keydown', onKeyDown);
      rootEl.hidden = true;
      rootEl.innerHTML = '';
      if (ownedPause) {
        ownedPause = false;
        const snap = getSnapshot();
        if (snap && snap.tick && snap.tick.schedule && snap.tick.schedule.phase === 'paused' && snap.tick.schedule.pauseReason === 'timed') {
          try { await API.resume(); } catch (_) {}
        }
      }
      if (previousFocus && typeof previousFocus.focus === 'function') {
        previousFocus.focus();
      }
    }

    function render() {
      if (!active) return;
      const s = STEPS[stepIndex];
      navigateTo(s.section);
      rootEl.hidden = false;
      rootEl.innerHTML = '';

      const target = document.querySelector(s.selector) || document.body;
      const rect = target.getBoundingClientRect();
      const pad = 8;

      const backdrop = document.createElement('div');
      backdrop.className = 'tour-backdrop';

      const spotlight = document.createElement('div');
      spotlight.className = 'tour-spotlight';
      spotlight.style.left = `${Math.max(4, rect.left - pad)}px`;
      spotlight.style.top = `${Math.max(4, rect.top - pad)}px`;
      spotlight.style.width = `${Math.min(window.innerWidth - 8, rect.width + pad * 2)}px`;
      spotlight.style.height = `${Math.min(window.innerHeight - 8, rect.height + pad * 2)}px`;

      const popover = document.createElement('div');
      popover.className = 'tour-popover stack';
      popover.setAttribute('role', 'dialog');
      popover.setAttribute('aria-modal', 'true');
      popover.setAttribute('aria-labelledby', 'tour-title');

      const popWidth = Math.min(360, window.innerWidth - 32);
      let left = Math.min(Math.max(16, rect.left), window.innerWidth - popWidth - 16);
      let top = rect.bottom + 14;
      if (top + 200 > window.innerHeight) {
        top = Math.max(16, rect.top - 200);
      }
      popover.style.left = `${left}px`;
      popover.style.top = `${top}px`;

      const bodyText = typeof s.body === 'function' ? s.body() : s.body;
      popover.innerHTML = `
        <div class="row spread">
          <span class="badge">Step ${stepIndex + 1} of ${STEPS.length}</span>
          <button type="button" class="btn-plain" id="tour-end" aria-label="End tour">End tour</button>
        </div>
        <h2 id="tour-title">${s.title}</h2>
        <p>${bodyText}</p>
        <div class="row spread">
          <button type="button" id="tour-back" ${stepIndex === 0 ? 'disabled' : ''}>Back</button>
          <button type="button" class="btn-primary" id="tour-next">${stepIndex === STEPS.length - 1 ? 'Finish' : 'Next'}</button>
        </div>
      `;

      backdrop.appendChild(spotlight);
      backdrop.appendChild(popover);
      rootEl.appendChild(backdrop);

      popover.querySelector('#tour-end').onclick = () => stop();
      popover.querySelector('#tour-back').onclick = () => {
        if (stepIndex > 0) { stepIndex--; render(); }
      };
      popover.querySelector('#tour-next').onclick = () => {
        if (stepIndex < STEPS.length - 1) { stepIndex++; render(); }
        else stop();
      };
      popover.querySelector('#tour-next').focus();
    }

    return { start, stop, isActive: () => active };
  }

  window.FarSightTour = { createTour };
})();
