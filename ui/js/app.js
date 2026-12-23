/* FarSight Main SPA (index.html) */
(function () {
  const API = window.FarSightAPI;

  let snapshot = null;
  let pendingTick = null;
  let currentSection = 'today';
  let pauseMenuOpen = false;
  let scheduleEdits = {};
  let settingsEdits = {};
  let editingPlanId = null;
  let planFormOpen = false;
  let planDraft = null;
  let strictAckSchedule = false;
  let pendingRestorePreview = false;
  let statusMessage = '';
  let statusTone = 'attention';
  let statusTimer = null;
  let onboardingCtrl = null;
  let tourCtrl = null;
  let tempSymptoms = { blur: 0, dryness: 0, ache: 0, headache: 0 };
  let symptomTouched = { blur: false, dryness: false, ache: false, headache: false };
  let symptomDraftDate = null;
  let deskLightDraft = [null, null, null];
  let deskPostureDraft = [null, null, null];
  let deskDraftDate = null;
  let bookingDateOpen = false;
  let lastStatsPatchMs = 0;

  const SHORT_DISCLAIMER =
    'FarSight helps you build eye-friendly habits. It is not a medical device and does not diagnose, treat or cure any eye condition. It does not replace an eye exam. If your vision is blurry or has changed, see an optometrist or eye doctor. If something feels suddenly wrong, get medical help now.';

  const SCORE_LABELS = {
    micro: 'Eye breaks',
    quality: 'Quiet breaks',
    long: 'Long rests',
    continuous: 'Continuous focus',
    blink: 'Blink sets',
    late: 'Before bedtime',
    outdoor: 'Time outside',
    light: 'Lighting check',
    posture: 'Posture check'
  };

  function esc(str) {
    return String(str ?? '').replace(/[&<>"']/g, (c) => ({
      '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'
    }[c]));
  }

  function applyThemeAndA11y(settings) {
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

  function playChime() {
    if (!snapshot || !snapshot.settings || !snapshot.settings.sound) return;
    try {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      if (!Ctx) return;
      const ctx = new Ctx();
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = 'sine';
      const now = ctx.currentTime;
      osc.frequency.setValueAtTime(528, now);
      osc.frequency.exponentialRampToValueAtTime(396, now + 0.6);
      gain.gain.setValueAtTime(0.001, now);
      gain.gain.linearRampToValueAtTime(0.12, now + 0.05);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.6);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(now);
      osc.stop(now + 0.62);
      setTimeout(() => { try { ctx.close(); } catch (_) {} }, 750);
    } catch (_) {}
  }

  function deepEqual(a, b) {
    return JSON.stringify(a) === JSON.stringify(b);
  }

  function getScheduleDraft() {
    return snapshot ? { ...snapshot.settings, ...scheduleEdits } : null;
  }

  function getSettingsDraft() {
    return snapshot ? { ...snapshot.settings, ...settingsEdits } : null;
  }

  function setScheduleEdit(key, val) {
    if (!snapshot) return;
    if (deepEqual(val, snapshot.settings[key])) delete scheduleEdits[key];
    else scheduleEdits[key] = val;
  }

  function setSettingsEdit(key, val) {
    if (!snapshot) return;
    if (deepEqual(val, snapshot.settings[key])) delete settingsEdits[key];
    else settingsEdits[key] = val;
  }

  function isScheduleDirty() {
    return !!(snapshot && Object.keys(scheduleEdits).some((k) => !deepEqual(scheduleEdits[k], snapshot.settings[k])));
  }

  function isSettingsDirty() {
    return !!(snapshot && Object.keys(settingsEdits).some((k) => !deepEqual(settingsEdits[k], snapshot.settings[k])));
  }

  function resetDraftsFromSettings(scope = 'all') {
    if (!snapshot) return;
    if (scope === 'all' || scope === 'schedule') {
      scheduleEdits = {};
      strictAckSchedule = snapshot.settings.mode === 'strict';
    }
    if (scope === 'all' || scope === 'settings') {
      settingsEdits = {};
      pendingRestorePreview = false;
    }
  }

  function announce(msg) {
    const region = document.getElementById('live-region');
    if (region) region.textContent = msg;
  }

  function updateStatusToastDom() {
    const toastBar = document.getElementById('status-toast');
    if (!toastBar) return;
    toastBar.hidden = !statusMessage;
    toastBar.className = `banner ${statusTone === 'danger' ? 'banner-danger' : 'banner-attention'}`;
    toastBar.setAttribute('role', statusTone === 'danger' ? 'alert' : 'status');
    toastBar.textContent = statusMessage;
  }

  function setStatusToast(msg, tone = 'attention') {
    statusMessage = msg;
    statusTone = tone;
    announce(msg);
    updateStatusToastDom();
    if (statusTimer) clearTimeout(statusTimer);
    statusTimer = setTimeout(() => {
      if (statusMessage === msg) {
        statusMessage = '';
        updateStatusToastDom();
      }
    }, 4500);
  }

  async function safeInvoke(promiseFn) {
    try {
      return await promiseFn();
    } catch (err) {
      const msg = typeof err === 'string' ? err : (err && err.message ? err.message : String(err));
      setStatusToast(msg, 'danger');
      return null;
    }
  }

  function showConfirmDialog({ title, message, confirmLabel = 'Confirm', cancelLabel = 'Cancel', danger = false }) {
    return new Promise((resolve) => {
      const prevFocus = document.activeElement;
      const backdrop = document.createElement('div');
      backdrop.className = 'modal-backdrop';
      backdrop.style.zIndex = '150';

      const card = document.createElement('div');
      card.className = 'modal-card stack';
      card.style.width = 'min(440px, 100%)';
      card.setAttribute('role', 'alertdialog');
      card.setAttribute('aria-modal', 'true');
      card.setAttribute('aria-labelledby', 'confirm-dlg-title');
      card.setAttribute('aria-describedby', 'confirm-dlg-msg');
      card.innerHTML = `
        <h2 id="confirm-dlg-title">${esc(title)}</h2>
        <p id="confirm-dlg-msg">${esc(message)}</p>
        <div class="row spread wrap" style="margin-top:6px;">
          <button type="button" class="btn-plain" id="confirm-dlg-cancel">${esc(cancelLabel)}</button>
          <button type="button" class="${danger ? 'btn-danger' : 'btn-primary'}" id="confirm-dlg-ok">${esc(confirmLabel)}</button>
        </div>
      `;
      backdrop.appendChild(card);
      document.body.appendChild(backdrop);

      const close = (result) => {
        document.removeEventListener('keydown', onKey);
        backdrop.remove();
        if (prevFocus && typeof prevFocus.focus === 'function') prevFocus.focus();
        resolve(result);
      };
      const onKey = (e) => {
        if (e.key === 'Escape') {
          e.preventDefault();
          close(false);
        }
      };
      document.addEventListener('keydown', onKey);
      card.querySelector('#confirm-dlg-cancel').onclick = () => close(false);
      card.querySelector('#confirm-dlg-ok').onclick = () => close(true);
      card.querySelector('#confirm-dlg-ok').focus();
    });
  }

  function navigateTo(section) {
    currentSection = section || 'today';
    pauseMenuOpen = false;
    if (currentSection === 'emergency') {
      if (tourCtrl && tourCtrl.isActive && tourCtrl.isActive()) tourCtrl.stop();
      if (onboardingCtrl) onboardingCtrl.hide();
    } else if (snapshot && snapshot.settings && !snapshot.settings.onboarded && onboardingCtrl) {
      onboardingCtrl.show();
    }
    document.querySelectorAll('[data-nav]').forEach((btn) => {
      if (btn.dataset.nav === currentSection) btn.setAttribute('aria-current', 'page');
      else btn.removeAttribute('aria-current');
    });
    renderMain();
  }

  function formatPauseLabel(sched) {
    if (!sched) return 'Running';
    if (sched.phase === 'paused') {
      const reasonMap = {
        timed: 'Timed pause',
        tomorrow: 'Paused until tomorrow',
        meeting: 'In a meeting',
        plan: 'Quiet plan active',
        fullscreen: 'Fullscreen app',
        microphone: 'Microphone active',
        camera: 'Camera active'
      };
      const base = reasonMap[sched.pauseReason] || 'Paused';
      if (sched.pauseUntil) {
        return `${base} · until ${API.fmtClockTime(sched.pauseUntil)}`;
      }
      if (sched.pauseReason === 'meeting') return `${base} · until resumed`;
      return base;
    }
    if (sched.phase === 'away') return 'Away · Until activity returns';
    if (sched.phase === 'settling') return `Settling (${sched.settleSec}s)`;
    if (sched.phase === 'setup') return 'Setup';
    return 'Running';
  }

  function getContextualBanner(sched, today, insights, settings) {
    if (insights && insights.worsening) {
      return {
        tone: 'banner-danger',
        text: 'Please get your eyes checked — one or more symptoms increased compared to your previous report.',
        actionLabel: 'When to get help',
        onAction: () => navigateTo('emergency')
      };
    }
    if (settings.profile === 'protect' && today.stats.symptoms && today.stats.symptoms.blur > 0) {
      return {
        tone: 'banner-attention',
        text: 'Distance blur noted — book an eye exam and check legal eyesight requirements before driving.',
        actionLabel: 'When to get help',
        onAction: () => navigateTo('emergency')
      };
    }
    if (today.stats.activeSec >= 14 * 3600) {
      return {
        tone: 'banner-attention',
        text: 'Over 14 active hours today. Please stop when you can.',
        actionLabel: 'Done for today',
        onAction: () => safeInvoke(async () => { const t = await API.pause('tomorrow'); if (t) applyTick(t); })
      };
    }
    if (today.stats.activeSec >= 12 * 3600) {
      return {
        tone: 'banner-attention',
        text: 'Over 12 active hours today — consider reducing remaining screen work.',
        actionLabel: 'Done for today',
        onAction: () => safeInvoke(async () => { const t = await API.pause('tomorrow'); if (t) applyTick(t); })
      };
    }
    if (today.stats.activeSec >= 10 * 3600) {
      return {
        tone: '',
        text: 'Over 10 active hours today — consider finishing soon.',
        actionLabel: null
      };
    }
    if (sched.currentRunSec >= 7200) {
      return {
        tone: 'banner-attention',
        text: 'A longer walk would help — you have been focusing near the screen for over 2 hours.',
        actionLabel: 'Start long rest',
        onAction: () => safeInvoke(async () => { const t = await API.startBreak('long'); if (t) applyTick(t); })
      };
    }
    if (sched.currentRunSec >= 3600) {
      return {
        tone: 'banner-attention',
        text: 'Time for a five-minute rest — you have been focusing near the screen for over an hour.',
        actionLabel: 'Start long rest',
        onAction: () => safeInvoke(async () => { const t = await API.startBreak('long'); if (t) applyTick(t); })
      };
    }
    if (settings.windDown && settings.bedtime) {
      const [bh, bm] = settings.bedtime.split(':').map(Number);
      if (!Number.isNaN(bh) && !Number.isNaN(bm)) {
        const now = new Date();
        const nowMins = now.getHours() * 60 + now.getMinutes();
        const bedMins = bh * 60 + bm;
        let minsToBed = bedMins - nowMins;
        if (minsToBed < 0) minsToBed += 1440;
        if (minsToBed > 0 && minsToBed <= 60) {
          return {
            tone: 'banner-attention',
            text: 'Ready for a screen-free hour? Adults 18–60 benefit from 7+ hours of sleep.',
            actionLabel: 'Done for today',
            onAction: () => safeInvoke(async () => { const t = await API.pause('tomorrow'); if (t) applyTick(t); })
          };
        }
        if (minsToBed > 60 && minsToBed <= 120) {
          return {
            tone: '',
            text: 'Wrap up demanding work — about 2 hours until bedtime.',
            actionLabel: null
          };
        }
      }
    }
    if (today.score && today.score.tip) {
      return { tone: '', text: today.score.tip, actionLabel: null };
    }
    return null;
  }

  function syncTodayDraftDates(stats) {
    if (deskDraftDate !== stats.date) {
      deskDraftDate = stats.date;
      deskLightDraft = stats.light ? [...stats.light] : [null, null, null];
      deskPostureDraft = stats.posture ? [...stats.posture] : [null, null, null];
    }
    if (symptomDraftDate !== stats.date) {
      symptomDraftDate = stats.date;
      tempSymptoms = { blur: 0, dryness: 0, ache: 0, headache: 0 };
      symptomTouched = { blur: false, dryness: false, ache: false, headache: false };
    }
  }

  function renderToday(container) {
    const { settings, tick, insights } = snapshot;
    const sched = tick.schedule;
    const today = tick.today;
    const stats = today.stats;
    const score = today.score;

    syncTodayDraftDates(stats);

    const dateLabel = new Date().toLocaleDateString(undefined, {
      weekday: 'long', month: 'long', day: 'numeric'
    });

    const isPaused = sched.phase === 'paused';
    const isManualPause = isPaused && ['timed', 'tomorrow', 'meeting'].includes(sched.pauseReason);
    const isAutoPause = isPaused && !isManualPause;

    const nextTitle = sched.nextKind === 'long' || sched.nextKind === 'extended' ? 'Next long rest' : 'Next eye break';
    const nextDur = sched.nextKind === 'long' ? settings.longDurationSec : sched.nextKind === 'extended' ? 900 : settings.microDurationSec;
    const runMin = Math.floor((sched.currentRunSec || 0) / 60);
    const runPct = Math.min(100, Math.round((runMin / 120) * 100));
    const meterClass = runMin < 45 ? 'meter-green' : runMin <= 90 ? 'meter-amber' : 'meter-red';
    const focusNote = runMin < 45
      ? 'Comfortable stretch — your next short break will keep focusing muscles relaxed.'
      : runMin <= 90
        ? 'Getting long — skipping keeps your focusing muscles locked at near distance.'
        : 'Extended near-focus stretch — step back for a 5-minute rest when you can.';

    const banner = getContextualBanner(sched, today, insights, settings);
    const pct = score.total !== null ? `${score.total}%` : '0%';
    const showSymptomCard = Boolean(settings.symptomPrompt) && !stats.symptomDismissed && !stats.symptoms;
    const todayDate = API.localDateStr(0);
    const showExamCard = Boolean(settings.examDue && settings.examDue <= todayDate);
    const lightComplete = deskLightDraft.every((v) => v === true || v === false);
    const postureComplete = deskPostureDraft.every((v) => v === true || v === false);

    container.innerHTML = `
      <div class="section-header">
        <div>
          <p id="today-date-label">${esc(dateLabel)}</p>
          <h1>Today</h1>
        </div>
        <div class="row wrap">
          <span class="pill ${isPaused ? 'pill-paused' : 'pill-running'}" id="status-pill">
            ● &nbsp; ${esc(formatPauseLabel(sched))}
          </span>
          <button type="button" class="btn-primary" id="btn-resume" ${isManualPause ? '' : 'hidden'}>Resume</button>
          <button type="button" id="btn-auto-link" ${isAutoPause ? '' : 'hidden'}>${sched.pauseReason === 'plan' ? 'Edit plan' : 'Detection settings'}</button>
          <div class="dropdown">
            <button type="button" id="btn-pause-menu" aria-haspopup="menu" aria-expanded="${pauseMenuOpen}">Ⅱ &nbsp; Pause</button>
            <div class="dropdown-menu" id="pause-dropdown-menu" role="menu" ${pauseMenuOpen ? '' : 'hidden'}>
              <button type="button" role="menuitem" data-pause="minutes30">30 minutes</button>
              <button type="button" role="menuitem" data-pause="minutes60">1 hour</button>
              <button type="button" role="menuitem" data-pause="minutes120">2 hours</button>
              <button type="button" role="menuitem" data-pause="tomorrow">Until tomorrow</button>
              <button type="button" role="menuitem" data-pause="meeting">I’m in a meeting</button>
            </div>
          </div>
        </div>
      </div>

      <div id="today-banner" class="banner ${banner ? banner.tone : ''}" style="margin-bottom:16px;" ${banner ? '' : 'hidden'}>
        <span id="today-banner-text">${banner ? esc(banner.text) : ''}</span>
        <button type="button" id="btn-banner-action" ${banner && banner.actionLabel ? '' : 'hidden'}>${banner && banner.actionLabel ? esc(banner.actionLabel) : ''}</button>
      </div>

      <div class="grid-2" style="margin-bottom:16px;">
        <article class="glass-card hero-card" id="hero-countdown">
          <svg class="hero-scene" viewBox="0 0 500 300" preserveAspectRatio="none" aria-hidden="true">
            <defs>
              <radialGradient id="sky"><stop stop-color="#90dec6" stop-opacity=".35"/><stop offset="1" stop-color="#90dec6" stop-opacity="0"/></radialGradient>
              <linearGradient id="veil"><stop stop-color="#193539"/><stop offset="1" stop-color="#193539" stop-opacity="0"/></linearGradient>
            </defs>
            <circle cx="390" cy="104" r="180" fill="url(#sky)"/>
            <circle cx="390" cy="104" r="38" fill="#a7ddcd" opacity=".72"/>
            <path fill="#527d79" d="M0 211L200 136 240 154 311 99 404 164 474 118 500 137V300H0Z"/>
            <path fill="#345b60" d="M0 220L188 151 291 190 366 145 413 161 500 114V300H0Z"/>
            <path fill="#24434d" d="M0 251Q220 131 332 201T500 168V300H0Z"/>
            <path fill="#192f3c" d="M0 264Q179 198 297 233T500 205V300H0Z"/>
            <rect width="500" height="300" fill="url(#veil)"/>
          </svg>
          <h2 id="today-next-title">${esc(nextTitle)}</h2>
          <div class="timer-big" id="today-next-timer">${API.fmtMmSs(sched.nextInSec)}</div>
          <p id="today-next-dur">${nextDur >= 60 ? `${Math.round(nextDur / 60)} minutes` : `${nextDur} seconds`} to rest your eyes</p>
          <p>Long rest in <span id="today-long-timer">${API.fmtMmSs(sched.longInSec)}</span></p>
          <div class="row wrap" style="margin-top:24px;">
            <button type="button" class="btn-primary" id="btn-start-break">▷ &nbsp; Start break</button>
            <button type="button" id="btn-start-blink">Blink set</button>
          </div>
        </article>

        <article class="glass-card score-card" id="today-score-card" tabindex="0" role="button" aria-label="Eye Habit Score details, open Insights">
          <h2>Eye Habit Score</h2>
          <div class="score-ring" id="today-score-ring" style="--pct:${pct};">
            <div class="score-ring-inner">
              <div class="score-num" id="today-score-num">${score.total !== null ? score.total : '—'}</div>
              <small id="today-score-sub">${score.total !== null ? 'out of 100' : esc(score.band)}</small>
            </div>
          </div>
          <b id="today-score-band" style="color:var(--action);">${esc(score.band)} · ${insights.streak >= 90 ? '90+' : insights.streak}-day streak</b>
          <p id="today-score-avg">7-day average: ${insights.average7 !== null ? insights.average7 : '—'}</p>
        </article>
      </div>

      <article class="glass-card" style="margin-bottom:16px;">
        <div class="row spread">
          <h2>Focus load</h2>
          <span id="today-run-badge" class="badge ${runMin < 45 ? 'badge-good' : 'badge-attn'}">${runMin} min unbroken</span>
        </div>
        <div id="today-run-bar" class="meter-track" role="progressbar" aria-valuenow="${runMin}" aria-valuemin="0" aria-valuemax="120" aria-label="Unbroken near-focus minutes">
          <div id="today-run-fill" class="meter-fill ${meterClass}" style="width:${runPct}%;"></div>
        </div>
        <p id="today-run-note">${esc(focusNote)}</p>
      </article>

      <article class="glass-card metrics-strip" style="margin-bottom:16px;">
        <div class="metric-cell"><small>Active time</small><b id="today-stat-active">${API.fmtDurationHuman(stats.activeSec)}</b></div>
        <div class="metric-cell"><small>Breaks taken</small><b id="today-stat-breaks">${stats.microDone + stats.longDone} of ${stats.microDue + stats.longDue}</b></div>
        <div class="metric-cell"><small>Natural breaks</small><b id="today-stat-natural">${stats.natural}</b></div>
        <div class="metric-cell"><small>Skipped</small><b id="today-stat-skipped">${stats.skipped}</b></div>
      </article>

      <div class="grid-equal" style="margin-bottom:16px;">
        <article class="glass-card stack">
          <div class="row spread">
            <h2>Desk check</h2>
            <span class="badge" id="today-desk-badge">${stats.light && stats.posture ? 'Checked today' : '6 quick checks'}</span>
          </div>
          <div class="stack" style="gap:8px;">
            <strong style="font-size:0.88rem;">Lighting (save 3 together)</strong>
            ${[
              'Room light is on (no bright screen in a dark room)',
              'Screen brightness matches nearby paper/wall',
              'No lamp or window reflections on screen'
            ].map((q, i) => `
              <div class="row spread" style="gap:8px;">
                <span style="font-size:0.86rem;">${q}</span>
                <div class="seg-group">
                  <button type="button" class="seg-btn" style="min-height:36px;padding:0 10px;" data-light="${i}" data-val="true" aria-pressed="${deskLightDraft[i] === true}">Yes</button>
                  <button type="button" class="seg-btn" style="min-height:36px;padding:0 10px;" data-light="${i}" data-val="false" aria-pressed="${deskLightDraft[i] === false}">No</button>
                </div>
              </div>
            `).join('')}
            <div><button type="button" id="btn-save-light" ${lightComplete ? '' : 'disabled'}>Save lighting check</button></div>
          </div>

          <div class="stack" style="gap:8px;padding-top:10px;border-top:1px solid var(--hairline);">
            <strong style="font-size:0.88rem;">Posture (save 3 together)</strong>
            ${[
              'Screen is about an arm’s length (50–100 cm) away',
              'Top of screen is at or below eye level',
              'Text is readable without leaning in'
            ].map((q, i) => `
              <div class="row spread" style="gap:8px;">
                <span style="font-size:0.86rem;">${q}</span>
                <div class="seg-group">
                  <button type="button" class="seg-btn" style="min-height:36px;padding:0 10px;" data-posture="${i}" data-val="true" aria-pressed="${deskPostureDraft[i] === true}">Yes</button>
                  <button type="button" class="seg-btn" style="min-height:36px;padding:0 10px;" data-posture="${i}" data-val="false" aria-pressed="${deskPostureDraft[i] === false}">No</button>
                </div>
              </div>
            `).join('')}
            <div><button type="button" id="btn-save-posture" ${postureComplete ? '' : 'disabled'}>Save posture check</button></div>
          </div>
        </article>

        <div class="stack">
          <article class="glass-card stack">
            <h2>Time outside</h2>
            <p>Aim for 20–30 min of daylight, building toward 120 min when possible. Never look directly at the sun.</p>
            <div class="row wrap">
              <label for="today-outdoor" class="sr-only">Outdoor minutes today</label>
              <input id="today-outdoor" type="number" min="0" max="1440" value="${stats.outdoorMin ?? ''}" placeholder="Minutes (e.g. 30)" style="width:150px;">
              <button type="button" class="btn-primary" id="btn-save-outdoor">Save minutes</button>
            </div>
          </article>

          <article class="glass-card stack" id="today-symptom-card" ${showSymptomCard ? '' : 'hidden'}>
            <div class="row spread">
              <h2>Daily symptom check-in</h2>
              <button type="button" class="btn-plain" id="btn-dismiss-sym" style="min-height:36px;">Dismiss today</button>
            </div>
            <p>Rate all four (0 = none, 10 = worst):</p>
            ${[
              ['blur', 'Distance blur'],
              ['dryness', 'Dryness / burning'],
              ['ache', 'Eye ache'],
              ['headache', 'Headache']
            ].map(([k, label]) => `
              <div class="field">
                <label for="today-sym-${k}">${label}: <b id="today-sym-val-${k}">${symptomTouched[k] ? tempSymptoms[k] : '–'}</b></label>
                <input id="today-sym-${k}" class="${symptomTouched[k] ? '' : 'range-unset'}" type="range" min="0" max="10" step="1" value="${tempSymptoms[k]}" data-today-sym="${k}">
              </div>
            `).join('')}
            <button type="button" class="btn-primary" id="btn-save-sym" ${Object.values(symptomTouched).every(Boolean) ? '' : 'disabled'}>Save symptom check</button>
          </article>

          <article class="glass-card stack" id="today-exam-card" ${showExamCard ? '' : 'hidden'}>
            <div class="row spread">
              <h2>Eye exam reminder</h2>
              <span class="badge badge-attn" id="today-exam-due-badge">Due ${esc(settings.examDue || '')}</span>
            </div>
            <p>Take your screen distance, daily hours, and symptom history. Ask about focusing spasm, eye teaming, dry eye, and cycloplegic assessment. With blurry distance vision, check legal eyesight rules before driving.</p>
            <div class="row wrap">
              <button type="button" id="btn-exam-week">Remind me next week</button>
              <button type="button" id="btn-exam-booked">Already booked</button>
              <button type="button" class="btn-primary" id="btn-exam-done">Exam complete</button>
            </div>
            <div class="row wrap" id="exam-booked-row" ${bookingDateOpen ? '' : 'hidden'}>
              <input type="date" id="exam-booked-date" value="${esc(settings.examDue || todayDate)}">
              <button type="button" class="btn-primary" id="btn-exam-save-date">Save date</button>
            </div>
          </article>
        </div>
      </div>

      <p><small>Your score reflects your habits. It does not measure your eyesight or diagnose anything.</small></p>
    `;

    // Wire Today interactions
    const pauseBtn = container.querySelector('#btn-pause-menu');
    const pauseMenu = container.querySelector('#pause-dropdown-menu');
    pauseBtn.onclick = (e) => {
      e.stopPropagation();
      pauseMenuOpen = !pauseMenuOpen;
      pauseBtn.setAttribute('aria-expanded', String(pauseMenuOpen));
      pauseMenu.hidden = !pauseMenuOpen;
    };
    container.querySelectorAll('[data-pause]').forEach((b) => {
      b.onclick = async () => {
        pauseMenuOpen = false;
        pauseBtn.setAttribute('aria-expanded', 'false');
        pauseMenu.hidden = true;
        const t = await safeInvoke(() => API.pause(b.dataset.pause));
        if (t) applyTick(t);
      };
    });
    container.querySelector('#btn-resume').onclick = async () => {
      const t = await safeInvoke(() => API.resume());
      if (t) applyTick(t);
    };

    container.querySelector('#btn-auto-link').onclick = () => navigateTo('schedule');

    container.querySelector('#btn-banner-action').onclick = () => {
      const curBanner = getContextualBanner(snapshot.tick.schedule, snapshot.tick.today, snapshot.insights, snapshot.settings);
      if (curBanner && curBanner.onAction) curBanner.onAction();
    };

    container.querySelector('#btn-start-break').onclick = async () => {
      const nk = snapshot.tick.schedule.nextKind;
      const kind = (nk === 'long' || nk === 'extended') ? 'long' : 'micro';
      const t = await safeInvoke(() => API.startBreak(kind));
      if (t) applyTick(t);
    };
    container.querySelector('#btn-start-blink').onclick = async () => {
      const t = await safeInvoke(() => API.startExercise('blink'));
      if (t) applyTick(t);
    };

    const scoreCard = container.querySelector('#today-score-card');
    scoreCard.onclick = () => navigateTo('insights');
    scoreCard.onkeydown = (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); navigateTo('insights'); } };

    container.querySelectorAll('[data-light]').forEach((b) => {
      b.onclick = () => {
        const idx = Number(b.dataset.light);
        const val = b.dataset.val === 'true';
        deskLightDraft[idx] = val;
        container.querySelectorAll(`[data-light="${idx}"]`).forEach((btn) => {
          btn.setAttribute('aria-pressed', String((btn.dataset.val === 'true') === val));
        });
        container.querySelector('#btn-save-light').disabled = !deskLightDraft.every((v) => v === true || v === false);
      };
    });
    container.querySelectorAll('[data-posture]').forEach((b) => {
      b.onclick = () => {
        const idx = Number(b.dataset.posture);
        const val = b.dataset.val === 'true';
        deskPostureDraft[idx] = val;
        container.querySelectorAll(`[data-posture="${idx}"]`).forEach((btn) => {
          btn.setAttribute('aria-pressed', String((btn.dataset.val === 'true') === val));
        });
        container.querySelector('#btn-save-posture').disabled = !deskPostureDraft.every((v) => v === true || v === false);
      };
    });

    container.querySelector('#btn-save-light').onclick = async () => {
      const ins = await safeInvoke(() => API.saveCheckIn({ light: [...deskLightDraft] }));
      if (ins) {
        snapshot.insights = ins;
        if (ins.days && ins.days.length) snapshot.tick.today = ins.days[ins.days.length - 1];
        patchToday(true);
        setStatusToast('Lighting check saved.');
      }
    };
    container.querySelector('#btn-save-posture').onclick = async () => {
      const ins = await safeInvoke(() => API.saveCheckIn({ posture: [...deskPostureDraft] }));
      if (ins) {
        snapshot.insights = ins;
        if (ins.days && ins.days.length) snapshot.tick.today = ins.days[ins.days.length - 1];
        patchToday(true);
        setStatusToast('Posture check saved.');
      }
    };
    container.querySelector('#btn-save-outdoor').onclick = async () => {
      const raw = container.querySelector('#today-outdoor').value.trim();
      if (raw === '' || !/^\d+$/.test(raw)) {
        setStatusToast('Enter outdoor minutes as a whole number between 0 and 1440.', 'danger');
        return;
      }
      const val = Number(raw);
      if (!Number.isInteger(val) || val < 0 || val > 1440) {
        setStatusToast('Enter outdoor minutes between 0 and 1440.', 'danger');
        return;
      }
      const ins = await safeInvoke(() => API.saveCheckIn({ outdoorMin: val }));
      if (ins) {
        snapshot.insights = ins;
        if (ins.days && ins.days.length) snapshot.tick.today = ins.days[ins.days.length - 1];
        patchToday(true);
        setStatusToast('Outdoor minutes saved.');
      }
    };

    const markTodaySym = (inp) => {
      const k = inp.dataset.todaySym;
      tempSymptoms[k] = Number(inp.value);
      symptomTouched[k] = true;
      inp.classList.remove('range-unset');
      const valEl = container.querySelector(`#today-sym-val-${k}`);
      if (valEl) valEl.textContent = String(tempSymptoms[k]);
      const saveBtn = container.querySelector('#btn-save-sym');
      if (saveBtn) saveBtn.disabled = !Object.values(symptomTouched).every(Boolean);
    };
    container.querySelectorAll('[data-today-sym]').forEach((inp) => {
      inp.oninput = () => markTodaySym(inp);
      inp.onchange = () => markTodaySym(inp);
      inp.onclick = () => markTodaySym(inp);
      inp.onkeydown = (e) => {
        if (['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End'].includes(e.key)) {
          setTimeout(() => markTodaySym(inp), 0);
        }
      };
    });
    container.querySelector('#btn-save-sym').onclick = async () => {
      if (!Object.values(symptomTouched).every(Boolean)) return;
      const ins = await safeInvoke(() => API.saveCheckIn({ symptoms: { ...tempSymptoms } }));
      if (ins) {
        snapshot.insights = ins;
        if (ins.days && ins.days.length) snapshot.tick.today = ins.days[ins.days.length - 1];
        patchToday(true);
        setStatusToast('Symptom check-in saved.');
      }
    };
    container.querySelector('#btn-dismiss-sym').onclick = async () => {
      const ins = await safeInvoke(() => API.saveCheckIn({ symptomDismissed: true }));
      if (ins) {
        snapshot.insights = ins;
        if (ins.days && ins.days.length) snapshot.tick.today = ins.days[ins.days.length - 1];
        patchToday(true);
      }
    };

    container.querySelector('#btn-exam-week').onclick = async () => {
      const saved = await safeInvoke(() => API.saveSettings({ ...snapshot.settings, examDue: API.localDateStr(7) }));
      if (saved) {
        snapshot.settings = saved;
        bookingDateOpen = false;
        patchToday(true);
        setStatusToast('Exam reminder snoozed for 7 days.');
      }
    };
    container.querySelector('#btn-exam-booked').onclick = () => {
      bookingDateOpen = !bookingDateOpen;
      const row = container.querySelector('#exam-booked-row');
      if (row) row.hidden = !bookingDateOpen;
    };
    container.querySelector('#btn-exam-done').onclick = async () => {
      const saved = await safeInvoke(() => API.saveSettings({ ...snapshot.settings, examDue: null }));
      if (saved) {
        snapshot.settings = saved;
        bookingDateOpen = false;
        patchToday(true);
        setStatusToast('Eye exam marked complete.');
      }
    };
    container.querySelector('#btn-exam-save-date').onclick = async () => {
      const d = container.querySelector('#exam-booked-date').value;
      if (!d) {
        setStatusToast('Choose an appointment date.', 'danger');
        return;
      }
      const saved = await safeInvoke(() => API.saveSettings({ ...snapshot.settings, examDue: d }));
      if (saved) {
        snapshot.settings = saved;
        bookingDateOpen = false;
        patchToday(true);
        setStatusToast(`Exam date updated to ${d}.`);
      }
    };
  }

  function patchToday(forceStats = false) {
    if (!snapshot || currentSection !== 'today') return;
    const { settings, tick, insights } = snapshot;
    const sched = tick.schedule;
    const today = tick.today;
    const stats = today.stats;
    const score = today.score;
    syncTodayDraftDates(stats);

    const isPaused = sched.phase === 'paused';
    const isManualPause = isPaused && ['timed', 'tomorrow', 'meeting'].includes(sched.pauseReason);
    const isAutoPause = isPaused && !isManualPause;

    const pillEl = document.getElementById('status-pill');
    if (pillEl) {
      pillEl.className = `pill ${isPaused ? 'pill-paused' : 'pill-running'}`;
      pillEl.innerHTML = `● &nbsp; ${esc(formatPauseLabel(sched))}`;
    }
    const resumeBtn = document.getElementById('btn-resume');
    if (resumeBtn) resumeBtn.hidden = !isManualPause;
    const autoLink = document.getElementById('btn-auto-link');
    if (autoLink) {
      autoLink.hidden = !isAutoPause;
      autoLink.textContent = sched.pauseReason === 'plan' ? 'Edit plan' : 'Detection settings';
    }

    const nextTitle = sched.nextKind === 'long' || sched.nextKind === 'extended' ? 'Next long rest' : 'Next eye break';
    const nextDur = sched.nextKind === 'long' ? settings.longDurationSec : sched.nextKind === 'extended' ? 900 : settings.microDurationSec;
    const nextTitleEl = document.getElementById('today-next-title');
    if (nextTitleEl) nextTitleEl.textContent = nextTitle;
    const nextEl = document.getElementById('today-next-timer');
    if (nextEl) nextEl.textContent = API.fmtMmSs(sched.nextInSec);
    const nextDurEl = document.getElementById('today-next-dur');
    if (nextDurEl) nextDurEl.textContent = `${nextDur >= 60 ? `${Math.round(nextDur / 60)} minutes` : `${nextDur} seconds`} to rest your eyes`;
    const longEl = document.getElementById('today-long-timer');
    if (longEl) longEl.textContent = API.fmtMmSs(sched.longInSec);

    const nowMs = Date.now();
    if (forceStats || nowMs - lastStatsPatchMs >= 3000) {
      lastStatsPatchMs = nowMs;

      const banner = getContextualBanner(sched, today, insights, settings);
      const bannerEl = document.getElementById('today-banner');
      if (bannerEl) {
        bannerEl.hidden = !banner;
        if (banner) {
          bannerEl.className = `banner ${banner.tone || ''}`;
          const bText = document.getElementById('today-banner-text');
          const bAct = document.getElementById('btn-banner-action');
          if (bText) bText.textContent = banner.text;
          if (bAct) {
            bAct.hidden = !banner.actionLabel;
            if (banner.actionLabel) bAct.textContent = banner.actionLabel;
          }
        }
      }

      const runMin = Math.floor((sched.currentRunSec || 0) / 60);
      const runPct = Math.min(100, Math.round((runMin / 120) * 100));
      const meterClass = runMin < 45 ? 'meter-green' : runMin <= 90 ? 'meter-amber' : 'meter-red';
      const focusNote = runMin < 45
        ? 'Comfortable stretch — your next short break will keep focusing muscles relaxed.'
        : runMin <= 90
          ? 'Getting long — skipping keeps your focusing muscles locked at near distance.'
          : 'Extended near-focus stretch — step back for a 5-minute rest when you can.';
      const runBadge = document.getElementById('today-run-badge');
      if (runBadge) {
        runBadge.className = `badge ${runMin < 45 ? 'badge-good' : 'badge-attn'}`;
        runBadge.textContent = `${runMin} min unbroken`;
      }
      const runBar = document.getElementById('today-run-bar');
      if (runBar) runBar.setAttribute('aria-valuenow', String(runMin));
      const runFill = document.getElementById('today-run-fill');
      if (runFill) {
        runFill.className = `meter-fill ${meterClass}`;
        runFill.style.width = `${runPct}%`;
      }
      const runNoteEl = document.getElementById('today-run-note');
      if (runNoteEl) runNoteEl.textContent = focusNote;

      const sActive = document.getElementById('today-stat-active');
      if (sActive) sActive.textContent = API.fmtDurationHuman(stats.activeSec);
      const sBreaks = document.getElementById('today-stat-breaks');
      if (sBreaks) sBreaks.textContent = `${stats.microDone + stats.longDone} of ${stats.microDue + stats.longDue}`;
      const sNat = document.getElementById('today-stat-natural');
      if (sNat) sNat.textContent = String(stats.natural);
      const sSkip = document.getElementById('today-stat-skipped');
      if (sSkip) sSkip.textContent = String(stats.skipped);

      const pct = score.total !== null ? `${score.total}%` : '0%';
      const ringEl = document.getElementById('today-score-ring');
      if (ringEl) ringEl.style.setProperty('--pct', pct);
      const numEl = document.getElementById('today-score-num');
      if (numEl) numEl.textContent = score.total !== null ? String(score.total) : '—';
      const subEl = document.getElementById('today-score-sub');
      if (subEl) subEl.textContent = score.total !== null ? 'out of 100' : score.band;
      const bandEl = document.getElementById('today-score-band');
      if (bandEl) bandEl.textContent = `${score.band} · ${insights.streak >= 90 ? '90+' : insights.streak}-day streak`;
      const avgEl = document.getElementById('today-score-avg');
      if (avgEl) avgEl.textContent = `7-day average: ${insights.average7 !== null ? insights.average7 : '—'}`;
    }

    const deskBadge = document.getElementById('today-desk-badge');
    if (deskBadge) deskBadge.textContent = stats.light && stats.posture ? 'Checked today' : '6 quick checks';

    const symCard = document.getElementById('today-symptom-card');
    if (symCard) {
      symCard.hidden = !(Boolean(settings.symptomPrompt) && !stats.symptomDismissed && !stats.symptoms);
    }

    const todayDate = API.localDateStr(0);
    const examCard = document.getElementById('today-exam-card');
    if (examCard) {
      const showExam = Boolean(settings.examDue && settings.examDue <= todayDate);
      examCard.hidden = !showExam;
      if (showExam) {
        const badge = document.getElementById('today-exam-due-badge');
        if (badge) badge.textContent = `Due ${settings.examDue}`;
      }
    }
  }

  function renderExercises(container) {
    const { settings, exercises } = snapshot;
    const enabledSet = new Set(settings.enabledExercises || []);
    const sorted = [...exercises].sort((a, b) => {
      const ae = enabledSet.has(a.id) ? 0 : 1;
      const be = enabledSet.has(b.id) ? 0 : 1;
      return ae - be;
    });

    const evLabel = {
      limited: 'Limited evidence',
      none: 'No clinical evidence',
      care: 'Care only',
      clinician: 'Clinician only'
    };

    container.innerHTML = `
      <div class="section-header">
        <div><h1>Exercises</h1><p>Guided cards for breaks or manual practice.</p></div>
      </div>

      <div class="banner banner-attention" style="margin-bottom:16px;">
        <strong>Safety rules:</strong> Stop for pain, double vision, dizziness, nausea, headache, new flashes or floaters. Never press on your eyes or practise while driving. Ask your doctor first after surgery or injury or with eye disease. Exercises cannot cure myopia or replace glasses.
      </div>

      <div class="grid-equal">
        ${sorted.map((ex) => {
          const isEnabled = enabledSet.has(ex.id);
          const isPencil = ex.id === 'pencil';
          const locked = ex.locked && !settings.pencilAcknowledged;
          return `
            <article class="glass-card stack">
              <div class="row spread">
                <h2>${esc(ex.title)}</h2>
                <span class="badge">${esc(evLabel[ex.evidence] || ex.evidence)}</span>
              </div>
              <p>${ex.durationSec > 0 ? `Duration: ${ex.durationSec >= 60 ? `${Math.round(ex.durationSec / 60)} min` : `${ex.durationSec}s`}` : 'Clinician-directed'}</p>
              <p><strong>Caveat:</strong> ${esc(ex.caveat)}</p>
              ${locked ? `
                <div class="banner">
                  <span>Locked until prescribed by an eye doctor.</span>
                  <label class="row" style="cursor:pointer;">
                    <input type="checkbox" id="chk-pencil-ack">
                    <span>My eye doctor told me to</span>
                  </label>
                </div>
              ` : `
                <ol style="margin:0;padding-left:18px;font-size:0.875rem;color:var(--secondary);">
                  ${ex.steps.map((s) => `<li>${esc(s)}</li>`).join('')}
                </ol>
              `}
              <div class="row spread" style="margin-top:auto;padding-top:8px;">
                ${!isPencil ? `
                  <label class="row" style="cursor:pointer;">
                    <button type="button" class="switch" role="switch" aria-checked="${isEnabled}" aria-label="Include ${esc(ex.title)}" data-ex-toggle="${esc(ex.id)}"></button>
                    <span>Include</span>
                  </label>
                ` : '<span></span>'}
                ${!locked && ex.durationSec > 0 ? `<button type="button" class="btn-primary" data-ex-start="${esc(ex.id)}">Start</button>` : ''}
              </div>
            </article>
          `;
        }).join('')}
      </div>
    `;

    const pencilAck = container.querySelector('#chk-pencil-ack');
    if (pencilAck) {
      pencilAck.onchange = async () => {
        if (!pencilAck.checked) return;
        const next = await safeInvoke(() => API.saveSettings({ ...snapshot.settings, pencilAcknowledged: true }));
        if (next) {
          snapshot.settings = next;
          renderMain();
        } else {
          pencilAck.checked = false;
        }
      };
    }

    container.querySelectorAll('[data-ex-toggle]').forEach((btn) => {
      btn.onclick = async () => {
        const id = btn.dataset.exToggle;
        const list = new Set(snapshot.settings.enabledExercises || []);
        if (list.has(id)) list.delete(id);
        else list.add(id);
        const next = await safeInvoke(() => API.saveSettings({ ...snapshot.settings, enabledExercises: [...list] }));
        if (next) {
          snapshot.settings = next;
          renderMain();
        }
      };
    });

    container.querySelectorAll('[data-ex-start]').forEach((btn) => {
      btn.onclick = async () => {
        const t = await safeInvoke(() => API.startExercise(btn.dataset.exStart));
        if (t) applyTick(t);
      };
    });
  }

  function renderSchedule(container) {
    const d = getScheduleDraft();
    const det = snapshot.tick.schedule.detection;
    const dirty = isScheduleDirty();
    const DAY_NAMES = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

    const availBadge = (val) => val === null || val === undefined
      ? '<span class="badge badge-attn">Unavailable</span>'
      : '<span class="badge badge-good">Available</span>';

    container.innerHTML = `
      <div class="section-header">
        <div><h1>Schedule &amp; Focus</h1><p>Break intervals, break mode, smart detection, and quiet plans.</p></div>
      </div>

      <div class="stack">
        <article class="glass-card stack">
          <h2>Break rhythm</h2>
          <div class="grid-equal">
            <div class="field">
              <label for="sc-mi">Eye break every (15–30 min)</label>
              <input id="sc-mi" type="number" min="15" max="30" value="${Math.round(d.microIntervalSec / 60)}">
            </div>
            <div class="field">
              <label for="sc-md">Eye break length (20–30 s)</label>
              <input id="sc-md" type="number" min="20" max="30" value="${d.microDurationSec}">
            </div>
            <div class="field">
              <label for="sc-li">Long rest every (60–90 min)</label>
              <input id="sc-li" type="number" min="60" max="90" value="${Math.round(d.longIntervalSec / 60)}">
            </div>
            <div class="field">
              <label for="sc-ld">Long rest length (2–5 min)</label>
              <input id="sc-ld" type="number" min="120" max="300" step="60" value="${d.longDurationSec}">
            </div>
          </div>
          <div class="toggle-row">
            <div><strong>Extend every second long rest to 15 minutes</strong><p>Matches the research rhythm for long screen days.</p></div>
            <button type="button" class="switch" role="switch" aria-checked="${d.extendAlternate}" id="sc-extend" aria-label="Extend every second long rest"></button>
          </div>
          <div class="grid-equal">
            <div class="field">
              <label for="sc-warn">Pre-break warning (5–30 s)</label>
              <input id="sc-warn" type="number" min="5" max="30" value="${d.warningSec}">
            </div>
            <div class="field">
              <label for="sc-grace">Typing quiet gap (0–120 s)</label>
              <input id="sc-grace" type="number" min="0" max="120" value="${d.graceSec}">
            </div>
          </div>
        </article>

        <article class="glass-card stack">
          <h2>Break mode</h2>
          <div class="grid-3">
            <button type="button" class="choice-card" data-sc-mode="gentle" aria-pressed="${d.mode === 'gentle'}">
              <strong>Gentle</strong>
              <span class="muted">Small floating card. Snooze unlimited, Skip or Esc anytime.</span>
            </button>
            <button type="button" class="choice-card" data-sc-mode="balanced" aria-pressed="${d.mode === 'balanced'}">
              <strong>Balanced</strong>
              <span class="muted">Dims all screens. Snooze up to 2×, Skip or Esc anytime.</span>
            </button>
            <button type="button" class="choice-card" data-sc-mode="strict" aria-pressed="${d.mode === 'strict'}">
              <strong>Strict</strong>
              <span class="muted">Dims all screens. No skip/snooze; hold Emergency exit 3s to leave.</span>
            </button>
          </div>
          ${d.mode === 'strict' ? `
            <label class="row" style="cursor:pointer;">
              <input type="checkbox" id="sc-strict-ack" ${strictAckSchedule ? 'checked' : ''}>
              <span>I understand how to exit Strict mode (hold Emergency exit 3 seconds, or Quit from tray)</span>
            </label>
          ` : ''}
        </article>

        <article class="glass-card stack">
          <h2>Smart pause &amp; detection</h2>
          <div class="toggle-row">
            <div><strong>Credit natural breaks</strong> ${availBadge(det.idleSec)}<p>Pause and credit time when you step away from keyboard/mouse.</p></div>
            <button type="button" class="switch" role="switch" aria-checked="${d.creditIdle}" data-sc-bool="creditIdle" aria-label="Credit natural breaks"></button>
          </div>
          <div class="toggle-row">
            <div><strong>Pause during fullscreen / presentations</strong> ${availBadge(det.fullscreen)}<p>Avoid interrupting slideshows or videos.</p></div>
            <button type="button" class="switch" role="switch" aria-checked="${d.pauseFullscreen}" data-sc-bool="pauseFullscreen" aria-label="Pause during fullscreen"></button>
          </div>
          <div class="toggle-row">
            <div><strong>Pause when microphone is active</strong> ${availBadge(det.microphone)}<p>Protect voice calls and meetings.</p></div>
            <button type="button" class="switch" role="switch" aria-checked="${d.pauseMic}" data-sc-bool="pauseMic" aria-label="Pause when microphone is active"></button>
          </div>
          <div class="toggle-row">
            <div><strong>Pause when camera is active</strong> ${availBadge(det.camera)}<p>Protect video calls without recording anything.</p></div>
            <button type="button" class="switch" role="switch" aria-checked="${d.pauseCamera}" data-sc-bool="pauseCamera" aria-label="Pause when camera is active"></button>
          </div>
        </article>

        <article class="glass-card stack">
          <h2>Evening &amp; bedtime</h2>
          <div class="grid-equal">
            <div class="field">
              <label for="sc-evening">Evening lighting check time</label>
              <input id="sc-evening" type="time" value="${esc(d.evening)}">
            </div>
            <div class="field">
              <label for="sc-bedtime">Bedtime (leave empty to disable)</label>
              <input id="sc-bedtime" type="time" value="${esc(d.bedtime || '')}">
            </div>
          </div>
        </article>

        <article class="glass-card stack">
          <div class="row spread">
            <div><h2>Quiet plans (DND)</h2><p>Recurring weekly windows where breaks pause automatically.</p></div>
            <button type="button" id="btn-add-plan">+ Add plan</button>
          </div>
          ${d.plans.length === 0 ? '<p>No quiet plans yet.</p>' : d.plans.map((p) => `
            <div class="banner">
              <div>
                <strong>${esc(p.name)}</strong> ${p.enabled ? '<span class="badge badge-good">Enabled</span>' : '<span class="badge">Disabled</span>'}
                <p>${p.weekdays.map((w) => DAY_NAMES[w - 1]).join(', ')} · ${esc(p.start)}–${esc(p.end)}${p.end <= p.start ? ' (next day)' : ''}</p>
              </div>
              <div class="row wrap">
                <button type="button" data-plan-toggle="${esc(p.id)}">${p.enabled ? 'Disable' : 'Enable'}</button>
                <button type="button" data-plan-edit="${esc(p.id)}">Edit</button>
                <button type="button" class="btn-danger" data-plan-del="${esc(p.id)}">Delete</button>
              </div>
            </div>
          `).join('')}

          ${planFormOpen && planDraft ? `
            <div class="glass-card stack" style="border-color:var(--action);">
              <h3>${editingPlanId ? 'Edit quiet plan' : 'New quiet plan'}</h3>
              <div class="field">
                <label for="pl-name">Plan name</label>
                <input id="pl-name" type="text" value="${esc(planDraft.name)}">
              </div>
              <div class="field">
                <span class="field-label">Days</span>
                <div class="row wrap">
                  ${DAY_NAMES.map((dn, idx) => {
                    const iso = idx + 1;
                    const active = planDraft.weekdays.includes(iso);
                    return `<button type="button" class="chip" data-pl-day="${iso}" aria-pressed="${active}">${dn}</button>`;
                  }).join('')}
                </div>
              </div>
              <div class="grid-equal">
                <div class="field">
                  <label for="pl-start">Start time</label>
                  <input id="pl-start" type="time" value="${esc(planDraft.start)}">
                </div>
                <div class="field">
                  <label for="pl-end">End time</label>
                  <input id="pl-end" type="time" value="${esc(planDraft.end)}">
                </div>
              </div>
              <p id="pl-err" style="color:var(--danger);"></p>
              <div class="row">
                <button type="button" class="btn-primary" id="pl-save">Save plan</button>
                <button type="button" class="btn-plain" id="pl-cancel">Cancel</button>
              </div>
            </div>
          ` : ''}
        </article>
      </div>

      ${dirty ? `
        <div class="save-bar">
          <span>You have unsaved schedule changes.</span>
          <div class="row">
            <button type="button" class="btn-plain" id="sc-cancel">Cancel</button>
            <button type="button" class="btn-primary" id="sc-save" ${d.mode === 'strict' && !strictAckSchedule ? 'disabled' : ''}>Save changes</button>
          </div>
        </div>
      ` : ''}
    `;

    const bindNum = (sel, key, scale, min, max) => {
      const el = container.querySelector(sel);
      if (!el) return;
      el.onchange = () => {
        const raw = el.value.trim();
        const num = Number(raw);
        if (raw === '' || Number.isNaN(num)) {
          el.value = String(Math.round(d[key] / scale));
          return;
        }
        const v = Math.min(max, Math.max(min, Math.round(num)));
        setScheduleEdit(key, Math.round(v * scale));
        renderMain();
      };
    };
    bindNum('#sc-mi', 'microIntervalSec', 60, 15, 30);
    bindNum('#sc-md', 'microDurationSec', 1, 20, 30);
    bindNum('#sc-li', 'longIntervalSec', 60, 60, 90);
    bindNum('#sc-ld', 'longDurationSec', 1, 120, 300);
    bindNum('#sc-warn', 'warningSec', 1, 5, 30);
    bindNum('#sc-grace', 'graceSec', 1, 0, 120);

    container.querySelector('#sc-extend').onclick = () => { setScheduleEdit('extendAlternate', !d.extendAlternate); renderMain(); };
    container.querySelectorAll('[data-sc-mode]').forEach((b) => {
      b.onclick = () => { setScheduleEdit('mode', b.dataset.scMode); renderMain(); };
    });
    const ack = container.querySelector('#sc-strict-ack');
    if (ack) ack.onchange = () => { strictAckSchedule = ack.checked; renderMain(); };
    container.querySelectorAll('[data-sc-bool]').forEach((b) => {
      b.onclick = () => { const k = b.dataset.scBool; setScheduleEdit(k, !d[k]); renderMain(); };
    });
    container.querySelector('#sc-evening').onchange = (e) => {
      const val = e.target.value;
      if (!val) { e.target.value = d.evening || '18:00'; return; }
      setScheduleEdit('evening', val);
      renderMain();
    };
    container.querySelector('#sc-bedtime').onchange = (e) => {
      setScheduleEdit('bedtime', e.target.value || null);
      renderMain();
    };

    container.querySelector('#btn-add-plan').onclick = () => {
      editingPlanId = null;
      planFormOpen = true;
      planDraft = {
        id: `plan-${Date.now()}`,
        name: 'Quiet time',
        weekdays: [1, 2, 3, 4, 5],
        start: '09:00',
        end: '10:00',
        enabled: true
      };
      renderMain();
    };
    container.querySelectorAll('[data-plan-toggle]').forEach((b) => {
      b.onclick = () => {
        const nextPlans = d.plans.map((x) => (x.id === b.dataset.planToggle ? { ...x, enabled: !x.enabled } : x));
        setScheduleEdit('plans', nextPlans);
        renderMain();
      };
    });
    container.querySelectorAll('[data-plan-edit]').forEach((b) => {
      b.onclick = () => {
        const p = d.plans.find((x) => x.id === b.dataset.planEdit);
        if (!p) return;
        editingPlanId = p.id;
        planDraft = JSON.parse(JSON.stringify(p));
        planFormOpen = true;
        renderMain();
      };
    });
    container.querySelectorAll('[data-plan-del]').forEach((b) => {
      b.onclick = async () => {
        const ok = await showConfirmDialog({
          title: 'Delete quiet plan?',
          message: 'This removes the quiet plan from your schedule.',
          confirmLabel: 'Delete',
          cancelLabel: 'Cancel',
          danger: true
        });
        if (!ok) return;
        const nextPlans = d.plans.filter((x) => x.id !== b.dataset.planDel);
        setScheduleEdit('plans', nextPlans);
        renderMain();
      };
    });

    if (planFormOpen && planDraft) {
      container.querySelectorAll('[data-pl-day]').forEach((b) => {
        b.onclick = () => {
          const iso = Number(b.dataset.plDay);
          if (planDraft.weekdays.includes(iso)) planDraft.weekdays = planDraft.weekdays.filter((x) => x !== iso);
          else planDraft.weekdays = [...planDraft.weekdays, iso].sort((a, b2) => a - b2);
          renderMain();
        };
      });
      container.querySelector('#pl-name').oninput = (e) => { planDraft.name = e.target.value; };
      container.querySelector('#pl-start').onchange = (e) => { planDraft.start = e.target.value; };
      container.querySelector('#pl-end').onchange = (e) => { planDraft.end = e.target.value; };
      container.querySelector('#pl-cancel').onclick = () => { planFormOpen = false; planDraft = null; renderMain(); };
      container.querySelector('#pl-save').onclick = () => {
        const errEl = container.querySelector('#pl-err');
        if (!planDraft.name.trim()) { errEl.textContent = 'Enter a plan name.'; return; }
        if (planDraft.weekdays.length === 0) { errEl.textContent = 'Select at least one weekday.'; return; }
        if (!planDraft.start || !planDraft.end) { errEl.textContent = 'Enter both start and end times.'; return; }
        if (planDraft.start === planDraft.end) { errEl.textContent = 'Start and end times cannot be equal.'; return; }
        const nextPlans = editingPlanId
          ? d.plans.map((x) => (x.id === editingPlanId ? planDraft : x))
          : [...d.plans, planDraft];
        setScheduleEdit('plans', nextPlans);
        planFormOpen = false;
        planDraft = null;
        renderMain();
      };
    }

    if (dirty) {
      container.querySelector('#sc-cancel').onclick = () => { resetDraftsFromSettings('schedule'); renderMain(); };
      container.querySelector('#sc-save').onclick = async () => {
        const merged = { ...snapshot.settings, ...scheduleEdits };
        const saved = await safeInvoke(() => API.saveSettings(merged));
        if (saved) {
          snapshot.settings = saved;
          resetDraftsFromSettings('schedule');
          applyThemeAndA11y(saved);
          renderMain();
          setStatusToast('Schedule settings saved.');
        }
      };
    }
  }

  function renderInsights(container) {
    const { insights, tick } = snapshot;
    const days = insights.days || [];
    const today = tick.today;
    const stats = today.stats;
    const score = today.score;

    // 7-day bar chart SVG
    const barW = 44;
    const gap = 18;
    const svgW = days.length * (barW + gap) + 20;
    const svgH = 160;
    const barsSvg = `
      <svg viewBox="0 0 ${svgW} ${svgH}" width="100%" height="160" role="img" aria-label="Last 7 days Eye Habit Score bar chart">
        ${days.map((dv, i) => {
          const x = 16 + i * (barW + gap);
          const val = dv.score.total;
          const h = val !== null ? Math.max(6, Math.round((val / 100) * 110)) : 4;
          const y = 126 - h;
          const fill = val === null ? 'var(--surface-hover)' : val >= 80 ? 'var(--action)' : val >= 60 ? 'var(--attention)' : 'var(--danger)';
          const label = dv.stats.date.slice(5);
          return `
            <g>
              <rect x="${x}" y="${y}" width="${barW}" height="${h}" rx="8" fill="${fill}" opacity="${val === null ? '0.4' : '0.9'}"></rect>
              <text x="${x + barW / 2}" y="${y - 6}" text-anchor="middle" fill="var(--ink)" font-size="11">${val !== null ? val : '—'}</text>
              <text x="${x + barW / 2}" y="148" text-anchor="middle" fill="var(--secondary)" font-size="11">${esc(label)}</text>
            </g>
          `;
        }).join('')}
      </svg>
    `;

    // 4-line symptom trend SVG (gaps for missing values)
    const symKeys = [
      ['blur', 'Distance blur', '#92dcc8'],
      ['dryness', 'Dryness', '#f1c481'],
      ['ache', 'Eye ache', '#8cb8f0'],
      ['headache', 'Headache', '#f08a8a']
    ];
    const lineW = 460;
    const lineH = 140;
    const padX = 24;
    const padY = 14;
    const stepX = days.length > 1 ? (lineW - padX * 2) / (days.length - 1) : 0;

    const symPaths = symKeys.map(([k, , color]) => {
      let dStr = '';
      days.forEach((dv, i) => {
        const s = dv.stats.symptoms;
        if (!s || s[k] === undefined || s[k] === null) {
          return;
        }
        const x = padX + i * stepX;
        const y = padY + (1 - s[k] / 10) * (lineH - padY * 2);
        const prevHas = i > 0 && days[i - 1].stats.symptoms;
        dStr += `${prevHas ? 'L' : 'M'}${x.toFixed(1)},${y.toFixed(1)} `;
      });
      return `<path d="${dStr}" fill="none" stroke="${color}" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>`;
    }).join('');

    const symDots = symKeys.map(([k, , color]) =>
      days.map((dv, i) => {
        const s = dv.stats.symptoms;
        if (!s) return '';
        const x = padX + i * stepX;
        const y = padY + (1 - s[k] / 10) * (lineH - padY * 2);
        return `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="3.5" fill="${color}"/>`;
      }).join('')
    ).join('');

    container.innerHTML = `
      <div class="section-header">
        <div><h1>Insights</h1><p>7-day habit trends, score breakdown, and symptom history.</p></div>
      </div>

      <div class="grid-2" style="margin-bottom:16px;">
        <article class="glass-card stack">
          <div class="row spread">
            <h2>Last 7 days</h2>
            <div class="row">
              <span class="badge">7-day avg: ${insights.average7 !== null ? insights.average7 : '—'}</span>
              <span class="badge badge-good">Streak: ${insights.streak >= 90 ? '90+' : insights.streak}d</span>
            </div>
          </div>
          ${barsSvg}
        </article>

        <article class="glass-card stack">
          <h2>Today’s score breakdown</h2>
          <p>${score.total !== null ? `${score.total}/100 · ${esc(score.band)}` : esc(score.band)}</p>
          <div class="stack" style="gap:6px;">
            ${(score.parts || []).map((p) => {
              const label = SCORE_LABELS[p.key] || p.key;
              if (p.fraction === null) {
                return `<div class="row spread"><span class="muted">${esc(label)}</span><span class="muted">Not applicable</span></div>`;
              }
              const pts = Math.round(p.fraction * p.weight);
              return `<div class="row spread"><span>${esc(label)}</span><b>${pts} / ${p.weight}</b></div>`;
            }).join('')}
          </div>
        </article>
      </div>

      <article class="glass-card metrics-strip" style="margin-bottom:16px;">
        <div class="metric-cell"><small>Longest focus</small><b>${API.fmtDurationHuman(stats.longestSec)}</b></div>
        <div class="metric-cell"><small>Quiet breaks</small><b>${stats.quietDone} of ${stats.qualityDue}</b></div>
        <div class="metric-cell"><small>Snoozes / Blink sets</small><b>${stats.snoozes} / ${stats.blinkSets}</b></div>
        <div class="metric-cell"><small>Outdoor minutes</small><b>${stats.outdoorMin ?? '—'}</b></div>
      </article>

      <article class="glass-card stack">
        <div class="row spread wrap">
          <h2>How you felt (0–10)</h2>
          <div class="row wrap">
            ${symKeys.map(([, label, color]) => `<span class="badge" style="border-color:${color};color:${color};">${esc(label)}</span>`).join('')}
          </div>
        </div>
        <svg viewBox="0 0 ${lineW} ${lineH}" width="100%" height="150" role="img" aria-label="7-day symptom trend chart">
          <line x1="${padX}" y1="${padY}" x2="${lineW - padX}" y2="${padY}" stroke="var(--hairline)" stroke-dasharray="3 3"/>
          <line x1="${padX}" y1="${lineH / 2}" x2="${lineW - padX}" y2="${lineH / 2}" stroke="var(--hairline)" stroke-dasharray="3 3"/>
          <line x1="${padX}" y1="${lineH - padY}" x2="${lineW - padX}" y2="${lineH - padY}" stroke="var(--hairline)"/>
          ${symPaths}
          ${symDots}
        </svg>
        <div style="overflow-x:auto;">
          <table class="data-table">
            <thead><tr><th>Date</th><th>Distance blur</th><th>Dryness</th><th>Eye ache</th><th>Headache</th></tr></thead>
            <tbody>
              ${days.map((dv) => {
                const s = dv.stats.symptoms;
                return `<tr>
                  <td>${esc(dv.stats.date)}</td>
                  <td>${s ? s.blur : '—'}</td>
                  <td>${s ? s.dryness : '—'}</td>
                  <td>${s ? s.ache : '—'}</td>
                  <td>${s ? s.headache : '—'}</td>
                </tr>`;
              }).join('')}
            </tbody>
          </table>
        </div>
      </article>
    `;
  }

  function renderSettings(container) {
    const d = getSettingsDraft();
    const dirty = isSettingsDirty();

    container.innerHTML = `
      <div class="section-header">
        <div><h1>Settings</h1><p>Profile, reminders, appearance, accessibility, and local data.</p></div>
      </div>

      <div class="stack">
        <article class="glass-card stack">
          <h2>Profile &amp; care reminders</h2>
          <div class="grid-equal">
            <button type="button" class="choice-card" data-st-prof="prevent" aria-pressed="${d.profile === 'prevent'}">
              <strong>Prevent</strong>
              <span class="muted">Build a steady break habit without daily symptom prompts.</span>
            </button>
            <button type="button" class="choice-card" data-st-prof="protect" aria-pressed="${d.profile === 'protect'}">
              <strong>Protect</strong>
              <span class="muted">Includes daily symptom check-in and eye-exam reminders.</span>
            </button>
          </div>
          <div class="toggle-row">
            <div><strong>Daily symptom check-in card</strong><p>Show the 4-item symptom check on Today.</p></div>
            <button type="button" class="switch" role="switch" aria-checked="${d.symptomPrompt}" data-st-bool="symptomPrompt" aria-label="Daily symptom check-in"></button>
          </div>
          <div class="toggle-row">
            <div><strong>Bedtime wind-down reminders</strong><p>Gentle evening hints 2h and 1h before bedtime.</p></div>
            <button type="button" class="switch" role="switch" aria-checked="${d.windDown}" data-st-bool="windDown" aria-label="Bedtime wind-down reminders"></button>
          </div>
          <div class="toggle-row">
            <div><strong>Start at login</strong><p>Launch quietly in the background when you sign in.</p></div>
            <button type="button" class="switch" role="switch" aria-checked="${d.autostart}" data-st-bool="autostart" aria-label="Start at login"></button>
          </div>
          <div class="toggle-row">
            <div><strong>Soft break chime</strong><p>Play a gentle WebAudio tone when a break starts or ends.</p></div>
            <button type="button" class="switch" role="switch" aria-checked="${d.sound}" data-st-bool="sound" aria-label="Soft break chime"></button>
          </div>
        </article>

        <article class="glass-card stack">
          <h2>Appearance &amp; accessibility</h2>
          <div class="field">
            <span class="field-label">Theme</span>
            <div class="seg-group">
              ${['dark', 'light', 'system'].map((t) => `<button type="button" class="seg-btn" data-st-theme="${t}" aria-pressed="${d.theme === t}">${t[0].toUpperCase() + t.slice(1)}</button>`).join('')}
            </div>
          </div>
          <div class="toggle-row">
            <div><strong>High contrast</strong><p>Stronger hairlines and secondary text contrast.</p></div>
            <button type="button" class="switch" role="switch" aria-checked="${d.highContrast}" data-st-bool="highContrast" aria-label="High contrast"></button>
          </div>
          <div class="toggle-row">
            <div><strong>Reduce transparency</strong><p>Use solid surfaces instead of frosted glass.</p></div>
            <button type="button" class="switch" role="switch" aria-checked="${d.reduceTransparency}" data-st-bool="reduceTransparency" aria-label="Reduce transparency"></button>
          </div>
          <div class="field">
            <label for="st-text-pct">Text size: <b id="st-text-pct-val">${d.textPercent}%</b></label>
            <input id="st-text-pct" type="range" min="100" max="200" step="10" value="${d.textPercent}">
          </div>
        </article>

        <article class="glass-card stack">
          <h2>Routine &amp; local data</h2>
          <div class="row wrap">
            <button type="button" id="st-restore">Restore recommended routine</button>
          </div>
          ${pendingRestorePreview ? `
            <div class="banner banner-attention">
              <span>Preview: 20 min / 20s eye breaks, 60 min / 5 min long rests, extend every 2nd rest to 15 min, Balanced mode. Click Save changes below to apply.</span>
            </div>
          ` : ''}
          <div>
            <strong>Stored on this device</strong>
            <p style="word-break:break-all;">${esc(snapshot.configDir)}</p>
          </div>
          <p><small>${esc(SHORT_DISCLAIMER)}</small></p>
          <div class="row wrap">
            <button type="button" class="btn-plain" id="st-quit">Quit FarSight</button>
            <small>Closing this window keeps reminders running. Quit stops them until you open FarSight again.</small>
          </div>
        </article>
      </div>

      <div class="save-bar" id="st-save-bar" ${dirty ? '' : 'hidden'}>
        <span>You have unsaved settings.</span>
        <div class="row">
          <button type="button" class="btn-plain" id="st-cancel">Cancel</button>
          <button type="button" class="btn-primary" id="st-save">Save changes</button>
        </div>
      </div>
    `;

    container.querySelectorAll('[data-st-prof]').forEach((b) => {
      b.onclick = () => {
        const prof = b.dataset.stProf;
        setSettingsEdit('profile', prof);
        setSettingsEdit('symptomPrompt', prof === 'protect');
        if (prof === 'protect' && !d.examDue) setSettingsEdit('examDue', API.localDateStr(0));
        renderMain();
      };
    });
    container.querySelectorAll('[data-st-bool]').forEach((b) => {
      b.onclick = () => {
        const k = b.dataset.stBool;
        setSettingsEdit(k, !d[k]);
        applyThemeAndA11y(getSettingsDraft());
        renderMain();
      };
    });
    container.querySelectorAll('[data-st-theme]').forEach((b) => {
      b.onclick = () => {
        setSettingsEdit('theme', b.dataset.stTheme);
        applyThemeAndA11y(getSettingsDraft());
        renderMain();
      };
    });
    container.querySelector('#st-text-pct').oninput = (e) => {
      const pct = Math.min(200, Math.max(100, Math.round(Number(e.target.value))));
      setSettingsEdit('textPercent', pct);
      const valEl = container.querySelector('#st-text-pct-val');
      if (valEl) valEl.textContent = `${pct}%`;
      const saveBar = container.querySelector('#st-save-bar');
      if (saveBar) saveBar.hidden = !isSettingsDirty();
      applyThemeAndA11y(getSettingsDraft());
    };
    container.querySelector('#st-quit').onclick = () => {
      showConfirmDialog({ title: 'Quit FarSight?', message: 'Eye break reminders stop until you open FarSight again.', confirmLabel: 'Quit', danger: true })
        .then((ok) => { if (ok) safeInvoke(() => API.quitApp()); });
    };
    container.querySelector('#st-restore').onclick = () => {
      setSettingsEdit('microIntervalSec', 1200);
      setSettingsEdit('microDurationSec', 20);
      setSettingsEdit('longIntervalSec', 3600);
      setSettingsEdit('longDurationSec', 300);
      setSettingsEdit('extendAlternate', true);
      setSettingsEdit('mode', 'balanced');
      pendingRestorePreview = true;
      renderMain();
    };

    container.querySelector('#st-cancel').onclick = () => {
      resetDraftsFromSettings('settings');
      applyThemeAndA11y(snapshot.settings);
      renderMain();
    };
    container.querySelector('#st-save').onclick = async () => {
      const merged = { ...snapshot.settings, ...settingsEdits };
      const saved = await safeInvoke(() => API.saveSettings(merged));
      if (saved) {
        snapshot.settings = saved;
        resetDraftsFromSettings('settings');
        applyThemeAndA11y(saved);
        renderMain();
        setStatusToast('Settings saved.');
      }
    };
  }

  function renderHelp(container) {
    const det = snapshot.tick.schedule.detection;
    container.innerHTML = `
      <div class="section-header">
        <div><h1>Help / Tutorial</h1><p>Interactive tour, practice break, workstation guide, and capability status.</p></div>
      </div>

      <div class="stack">
        <article class="glass-card row wrap spread">
          <div>
            <h2>Guided tour &amp; practice</h2>
            <p>Take a 7-step tour of FarSight or try a 10-second practice break.</p>
          </div>
          <div class="row wrap">
            <button type="button" class="btn-primary" id="hlp-tour">Show me around</button>
            <button type="button" id="hlp-practice">Try a practice break</button>
            <button type="button" class="btn-attention" id="hlp-emergency">When to get help</button>
          </div>
        </article>

        <article class="glass-card stack">
          <h2>System capabilities (${esc(snapshot.platform)})</h2>
          <p>FarSight never captures your camera, logs keys, or changes your display automatically. Unavailable signals fall back to manual controls.</p>
          <div class="grid-equal">
            <div>Idle / natural breaks: <b>${det.idleSec !== null ? 'Available' : 'Unavailable'}</b></div>
            <div>Fullscreen detection: <b>${det.fullscreen !== null ? 'Available' : 'Unavailable'}</b></div>
            <div>Microphone detection: <b>${det.microphone !== null ? 'Available' : 'Unavailable'}</b></div>
            <div>Camera detection: <b>${det.camera !== null ? 'Available' : 'Unavailable'}</b></div>
            <div>System tray / menu bar: <b>${det.tray ? 'Available' : 'Unavailable'}</b></div>
          </div>
        </article>

        <article class="glass-card stack">
          <h2>Workstation &amp; lighting guide</h2>
          <p>Use a soft indirect lamp, match screen brightness to nearby paper, lower brightness at night, place windows to the side to avoid glare, clean your screen weekly, and use the highest comfortable refresh rate (≥60 Hz).</p>
          <p>Keep your screen 50–100 cm away with the top at or below eye level, use a separate keyboard/mouse with a raised laptop, and zoom 125–150% if leaning in. Relax your shoulders, drink to thirst, avoid drafts/smoke/dust, and never nap in contact lenses unless prescribed.</p>
          <p>If your eyes often feel dry, ask your eye doctor or pharmacist whether lubricating drops suit you.</p>
        </article>

        <article class="glass-card stack">
          <h2>Disclaimer</h2>
          <p>${esc(SHORT_DISCLAIMER)}</p>
        </article>
      </div>
    `;

    container.querySelector('#hlp-tour').onclick = () => { if (tourCtrl) tourCtrl.start(); };
    container.querySelector('#hlp-practice').onclick = async () => {
      const t = await safeInvoke(() => API.startBreak('practice'));
      if (t) applyTick(t);
    };
    container.querySelector('#hlp-emergency').onclick = () => navigateTo('emergency');
  }

  function renderEmergency(container) {
    const showBackToSetup = snapshot && snapshot.settings && !snapshot.settings.onboarded;
    container.innerHTML = `
      <div class="section-header">
        <div><h1>Eye emergency?</h1><p>When to get medical help.</p></div>
        ${showBackToSetup ? '<button type="button" class="btn-primary" id="em-back-setup">Return to setup</button>' : ''}
      </div>

      <div class="stack">
        <article class="glass-card stack">
          <h2>Short disclaimer</h2>
          <p>${esc(SHORT_DISCLAIMER)}</p>
        </article>

        <article class="glass-card stack">
          <h2>See a doctor</h2>
        </article>

        <article class="glass-card stack banner-danger" style="border-width:1px;">
          <h2><strong>Get emergency help now</strong> (emergency number or nearest emergency department; do not drive yourself) if you have:</h2>
          <ul style="margin:0;padding-left:20px;">
            <li>Sudden loss of vision, or suddenly much worse vision, in one or both eyes</li>
            <li>A dark curtain or shadow across your vision</li>
            <li>A sudden shower of new floaters or flashes of light</li>
            <li>Severe eye pain, or a red painful eye with blurred vision, halos around lights, nausea or vomiting</li>
            <li>Pain when looking at light</li>
            <li>An eye injury, something stuck in the eye, or a chemical splash (rinse with clean water straight away)</li>
            <li>New double vision, or vision change with a bad headache, weakness, face drooping or trouble speaking</li>
          </ul>
        </article>

        <article class="glass-card stack banner-attention">
          <h2><strong>Get urgent advice the same day</strong> if you have:</h2>
          <ul style="margin:0;padding-left:20px;">
            <li>A few new floaters or flashes, or any increase in them</li>
            <li>A red or painful eye, especially if you wear contact lenses (take them out)</li>
            <li>New sensitivity to light</li>
          </ul>
        </article>

        <article class="glass-card stack">
          <h2><strong>Book an eye exam soon</strong> if you have:</h2>
          <ul style="margin:0;padding-left:20px;">
            <li>Blurry distance vision (yes, this is you: book it now)</li>
            <li>Headaches, eye ache or dryness that lasts more than a few weeks</li>
            <li>Symptoms that do not improve with breaks</li>
          </ul>
        </article>
      </div>
    `;

    const backBtn = container.querySelector('#em-back-setup');
    if (backBtn) {
      backBtn.onclick = () => navigateTo('today');
    }
  }

  function renderMainPreservingFocus() {
    const container = document.getElementById('main-view');
    const active = document.activeElement;
    const isInside = container && active && container.contains(active) && active.id;
    const activeId = isInside ? active.id : null;
    const activeVal = isInside && 'value' in active ? active.value : null;
    const selStart = isInside && typeof active.selectionStart === 'number' ? active.selectionStart : null;
    const selEnd = isInside && typeof active.selectionEnd === 'number' ? active.selectionEnd : null;

    renderMain();

    if (activeId) {
      const restored = document.getElementById(activeId);
      if (restored) {
        if (activeVal !== null && 'value' in restored && (restored.tagName === 'INPUT' || restored.tagName === 'TEXTAREA')) {
          restored.value = activeVal;
        }
        restored.focus();
        if (selStart !== null && typeof restored.setSelectionRange === 'function') {
          try { restored.setSelectionRange(selStart, selEnd ?? selStart); } catch (_) {}
        }
      }
    }
  }

  function renderMain() {
    if (!snapshot) return;
    const container = document.getElementById('main-view');
    if (!container) return;

    updateStatusToastDom();

    switch (currentSection) {
      case 'today': renderToday(container); break;
      case 'exercises': renderExercises(container); break;
      case 'schedule': renderSchedule(container); break;
      case 'insights': renderInsights(container); break;
      case 'settings': renderSettings(container); break;
      case 'help': renderHelp(container); break;
      case 'emergency': renderEmergency(container); break;
      default: renderToday(container);
    }
  }

  function applyTick(tick) {
    if (!tick || !snapshot) return;
    const prevSched = snapshot.tick ? snapshot.tick.schedule : null;
    const prevToday = snapshot.tick ? snapshot.tick.today : null;
    snapshot.tick = tick;
    if (onboardingCtrl) onboardingCtrl.onTick(tick);
    if (currentSection !== 'today') return;

    const curSched = tick.schedule;
    const curToday = tick.today;
    const phaseChanged = !prevSched || prevSched.phase !== curSched.phase || prevSched.pauseReason !== curSched.pauseReason;
    const nextKindChanged = !prevSched || prevSched.nextKind !== curSched.nextKind;
    const breakChanged = !prevSched || (prevSched.current?.id !== curSched.current?.id);
    const countsChanged = !prevToday ||
      prevToday.stats.microDone !== curToday.stats.microDone ||
      prevToday.stats.longDone !== curToday.stats.longDone ||
      prevToday.stats.microDue !== curToday.stats.microDue ||
      prevToday.stats.longDue !== curToday.stats.longDue ||
      prevToday.stats.natural !== curToday.stats.natural ||
      prevToday.stats.skipped !== curToday.stats.skipped ||
      prevToday.score.total !== curToday.score.total;

    patchToday(phaseChanged || nextKindChanged || breakChanged || countsChanged);
  }

  async function init() {
    // Wire sidebar navigation & keyboard arrows
    const navButtons = Array.from(document.querySelectorAll('[data-nav]'));
    navButtons.forEach((btn, idx) => {
      btn.onclick = () => navigateTo(btn.dataset.nav);
      btn.onkeydown = (e) => {
        if (e.key === 'ArrowDown') {
          e.preventDefault();
          navButtons[(idx + 1) % navButtons.length].focus();
        } else if (e.key === 'ArrowUp') {
          e.preventDefault();
          navButtons[(idx - 1 + navButtons.length) % navButtons.length].focus();
        }
      };
    });

    document.addEventListener('click', () => {
      if (pauseMenuOpen) {
        pauseMenuOpen = false;
        const pauseBtn = document.getElementById('btn-pause-menu');
        const pauseMenu = document.getElementById('pause-dropdown-menu');
        if (pauseBtn) pauseBtn.setAttribute('aria-expanded', 'false');
        if (pauseMenu) pauseMenu.hidden = true;
      }
    });

    // Subscribe BEFORE get_snapshot per CONTRACT.md §5
    await API.subscribeAll({
      onTick: (tick) => {
        if (!snapshot) {
          pendingTick = tick;
          return;
        }
        applyTick(tick);
      },
      onSettingsChanged: (newSettings) => {
        if (!snapshot) return;
        snapshot.settings = newSettings;
        applyThemeAndA11y(newSettings);
        if (currentSection === 'today') {
          patchToday(true);
        } else if (currentSection === 'schedule' || currentSection === 'settings' || currentSection === 'exercises') {
          renderMainPreservingFocus();
        }
      },
      onStatsChanged: (newInsights) => {
        if (!snapshot) return;
        snapshot.insights = newInsights;
        if (newInsights.days && newInsights.days.length) {
          snapshot.tick.today = newInsights.days[newInsights.days.length - 1];
        }
        if (currentSection === 'today') {
          patchToday(true);
        } else if (currentSection === 'insights') {
          renderMain();
        }
      },
      onNavigate: (section) => navigateTo(section),
      onChime: () => playChime()
    });

    snapshot = await API.getSnapshot();
    API.updateSeq(snapshot.tick.seq);
    if (pendingTick && pendingTick.seq > snapshot.tick.seq) {
      API.updateSeq(pendingTick.seq);
      snapshot.tick = pendingTick;
    }
    pendingTick = null;

    applyThemeAndA11y(snapshot.settings);
    resetDraftsFromSettings();

    const obRoot = document.getElementById('onboarding-root');
    const tourRoot = document.getElementById('tour-root');

    tourCtrl = window.FarSightTour.createTour(tourRoot, {
      getSnapshot: () => snapshot,
      navigateTo
    });

    onboardingCtrl = window.FarSightOnboarding.createOnboarding(obRoot, {
      onEmergency: () => {
        navigateTo('emergency');
      },
      onFinish: async (newSettings, symptomRatings) => {
        const saved = await API.saveSettings(newSettings);
        snapshot.settings = saved;
        resetDraftsFromSettings();
        applyThemeAndA11y(saved);
        if (symptomRatings) {
          const ins = await safeInvoke(() => API.saveCheckIn({ symptoms: symptomRatings }));
          if (ins) snapshot.insights = ins;
        }
        const fresh = await safeInvoke(() => API.getSnapshot());
        if (fresh) {
          snapshot = fresh;
          API.updateSeq(snapshot.tick.seq);
        }
        navigateTo('today');
        const wantTour = await showConfirmDialog({
          title: 'Setup complete',
          message: 'Would you like a quick 7-step tour of FarSight?',
          confirmLabel: 'Start tour',
          cancelLabel: 'Not now'
        });
        if (wantTour && tourCtrl) {
          tourCtrl.start();
        }
      }
    });

    navigateTo('today');

    if (!snapshot.settings.onboarded) {
      onboardingCtrl.start();
    }
  }

  document.addEventListener('DOMContentLoaded', init);
})();
