/* First-run Onboarding Wizard (DESIGN B steps 1-4) */
(function () {
  const API = window.FarSightAPI;

  const SHORT_DISCLAIMER =
    'FarSight helps you build eye-friendly habits. It is not a medical device and does not diagnose, treat or cure any eye condition. It does not replace an eye exam. If your vision is blurry or has changed, see an optometrist or eye doctor. If something feels suddenly wrong, get medical help now.';

  function createOnboarding(rootEl, { onFinish, onEmergency }) {
    let step = 1;
    let draft = API.presetSettings('prevent');
    let rhythmChoice = 'recommended';
    let strictAck = false;
    let symptomRatings = null; // null unless user explicitly sets all 4
    let tempRatings = { blur: 0, dryness: 0, ache: 0, headache: 0 };
    let symptomTouched = { blur: false, dryness: false, ache: false, headache: false };
    let practiceBreak = null;
    let practicePhase = 'idle'; // idle | warning | rest | done
    let practiceNote = '';
    let wizardError = '';
    let savingFinish = false;

    function escHtml(str) {
      return String(str).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
    }

    function applyRhythm(choice) {
      rhythmChoice = choice;
      if (choice === 'recommended') {
        draft.microIntervalSec = 1200;
        draft.microDurationSec = 20;
        draft.longIntervalSec = 3600;
        draft.longDurationSec = 300;
        draft.extendAlternate = true;
      } else if (choice === 'shorter') {
        draft.microIntervalSec = 1200;
        draft.microDurationSec = 20;
        draft.longIntervalSec = 3600;
        draft.longDurationSec = 120;
        draft.extendAlternate = false;
      }
    }

    function previewNextBreaks() {
      const now = new Date();
      const fmt = (mins) => {
        const d = new Date(now.getTime() + mins * 60000);
        return d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
      };
      const mMin = Math.round(draft.microIntervalSec / 60);
      const lMin = Math.round(draft.longIntervalSec / 60);
      return [
        `Eye break at ${fmt(mMin)} (${draft.microDurationSec}s)`,
        `Eye break at ${fmt(mMin * 2)} (${draft.microDurationSec}s)`,
        `Long rest at ${fmt(lMin)} (${Math.round(draft.longDurationSec / 60)} min)`
      ];
    }

    function render() {
      rootEl.hidden = false;
      rootEl.innerHTML = '';

      const card = document.createElement('div');
      card.className = 'modal-card stack';
      card.setAttribute('role', 'dialog');
      card.setAttribute('aria-modal', 'true');
      card.setAttribute('aria-labelledby', 'ob-title');

      const topBar = document.createElement('div');
      topBar.className = 'row spread';
      topBar.innerHTML = `
        <span class="badge">Step ${step} of 4</span>
        <button type="button" class="btn-attention" id="ob-emergency">Eye emergency?</button>
      `;
      card.appendChild(topBar);

      const body = document.createElement('div');
      body.className = 'stack';

      if (step === 1) {
        body.innerHTML = `
          <h1 id="ob-title">What brings you here?</h1>
          <p>Both paths let you adjust your routine anytime without losing history.</p>
          <div class="grid-equal">
            <button type="button" class="choice-card" data-profile="prevent" aria-pressed="${draft.profile === 'prevent'}">
              <strong>Prevent · Build a routine</strong>
              <span class="muted">For long screen days before discomfort starts. Gentle reminders and habit scoring.</span>
            </button>
            <button type="button" class="choice-card" data-profile="protect" aria-pressed="${draft.profile === 'protect'}">
              <strong>Protect · I already feel discomfort</strong>
              <span class="muted">For distance blur, strain or dryness. Includes a daily symptom check and eye-exam reminder.</span>
            </button>
          </div>
          <div class="banner"><small>${escHtml(SHORT_DISCLAIMER)}</small></div>
          <div class="row spread">
            <span></span>
            <button type="button" class="btn-primary" id="ob-next">Continue</button>
          </div>
        `;
      } else if (step === 2) {
        const allSymSet = Object.values(symptomTouched).every(Boolean);
        body.innerHTML = `
          <h1 id="ob-title">How do your eyes feel?</h1>
          <p>Optional baseline (0 = none, 10 = worst). Stored only on this device if you save it.</p>
          <div class="grid-equal">
            ${[
              ['blur', 'Distance blur'],
              ['dryness', 'Dryness or burning'],
              ['ache', 'Eye ache / strain'],
              ['headache', 'Headache']
            ].map(([k, label]) => `
              <div class="field">
                <label for="ob-sym-${k}">${label}: <b id="ob-sym-val-${k}">${symptomTouched[k] ? tempRatings[k] : '–'}</b>${symptomTouched[k] ? '/10' : ''}</label>
                <input id="ob-sym-${k}" class="${symptomTouched[k] ? '' : 'range-unset'}" type="range" min="0" max="10" step="1" value="${tempRatings[k]}" data-sym="${k}">
              </div>
            `).join('')}
          </div>
          <details class="glass-card" style="padding:14px 16px;">
            <summary style="cursor:pointer;font-weight:600;">Private checklist for your next eye exam (never stored)</summary>
            <p style="margin:8px 0;">Consider noting any of these to discuss with an optometrist or eye doctor:</p>
            <div class="row wrap" style="gap:10px;font-size:0.875rem;">
              <label><input type="checkbox"> Age over 40</label>
              <label><input type="checkbox"> Glasses or contacts</label>
              <label><input type="checkbox"> Diabetes</label>
              <label><input type="checkbox"> New medicines</label>
              <label><input type="checkbox"> Past eye injury</label>
              <label><input type="checkbox"> Eye surgery</label>
              <label><input type="checkbox"> Diagnosed eye condition</label>
            </div>
          </details>
          <div class="row spread wrap">
            <div class="row wrap">
              <button type="button" id="ob-back">Back</button>
              <button type="button" class="btn-attention" id="ob-sudden">Something changed suddenly</button>
            </div>
            <div class="row wrap">
              <button type="button" class="btn-plain" id="ob-skip-sym">Skip for now</button>
              <button type="button" class="btn-primary" id="ob-next" ${allSymSet ? '' : 'disabled'}>Save &amp; continue</button>
            </div>
          </div>
        `;
      } else if (step === 3) {
        const previews = previewNextBreaks();
        body.innerHTML = `
          <h1 id="ob-title">Choose your rhythm</h1>
          <div class="grid-3">
            <button type="button" class="choice-card" data-rhythm="recommended" aria-pressed="${rhythmChoice === 'recommended'}">
              <strong>Recommended</strong>
              <span class="muted">20s every 20 min · 5 min hourly · 15 min every 2nd rest</span>
            </button>
            <button type="button" class="choice-card" data-rhythm="shorter" aria-pressed="${rhythmChoice === 'shorter'}">
              <strong>Shorter rests</strong>
              <span class="muted">20s every 20 min · 2 min hourly</span>
            </button>
            <button type="button" class="choice-card" data-rhythm="custom" aria-pressed="${rhythmChoice === 'custom'}">
              <strong>Custom</strong>
              <span class="muted">Adjust intervals &amp; lengths</span>
            </button>
          </div>
          ${rhythmChoice === 'custom' ? `
            <div class="grid-equal glass-card" style="padding:14px;">
              <div class="field">
                <label for="ob-mi">Eye break every (15–30 min)</label>
                <input id="ob-mi" type="number" min="15" max="30" value="${Math.round(draft.microIntervalSec / 60)}">
              </div>
              <div class="field">
                <label for="ob-md">Eye break length (20–30 s)</label>
                <input id="ob-md" type="number" min="20" max="30" value="${draft.microDurationSec}">
              </div>
              <div class="field">
                <label for="ob-li">Long rest every (60–90 min)</label>
                <input id="ob-li" type="number" min="60" max="90" value="${Math.round(draft.longIntervalSec / 60)}">
              </div>
              <div class="field">
                <label for="ob-ld">Long rest length (2–5 min)</label>
                <input id="ob-ld" type="number" min="2" max="5" value="${Math.round(draft.longDurationSec / 60)}">
              </div>
            </div>
          ` : ''}
          <div class="glass-card" style="padding:12px 16px;">
            <strong>Preview</strong>
            <p>${previews.join(' · ')} · Bedtime ${escHtml(draft.bedtime || 'Off')}</p>
          </div>
          <h2>How should breaks appear?</h2>
          <div class="grid-3">
            <button type="button" class="choice-card" data-mode="gentle" aria-pressed="${draft.mode === 'gentle'}">
              <strong>Gentle</strong>
              <span class="muted">Small floating card. Unlimited snooze &amp; skip.</span>
            </button>
            <button type="button" class="choice-card" data-mode="balanced" aria-pressed="${draft.mode === 'balanced'}">
              <strong>Balanced (Recommended)</strong>
              <span class="muted">Dims screens. Snooze up to 2×, Skip or Esc anytime.</span>
            </button>
            <button type="button" class="choice-card" data-mode="strict" aria-pressed="${draft.mode === 'strict'}">
              <strong>Strict</strong>
              <span class="muted">Commitment aid: hold Emergency exit 3s to leave early.</span>
            </button>
          </div>
          ${draft.mode === 'strict' ? `
            <label class="row" style="cursor:pointer;">
              <input type="checkbox" id="ob-strict-ack" ${strictAck ? 'checked' : ''}>
              <span>I understand how to exit (hold Emergency exit for 3 seconds, or Quit from tray)</span>
            </label>
          ` : ''}
          <div class="row spread">
            <button type="button" id="ob-back">Back</button>
            <button type="button" class="btn-primary" id="ob-next" ${draft.mode === 'strict' && !strictAck ? 'disabled' : ''}>Continue</button>
          </div>
        `;
      } else if (step === 4) {
        body.innerHTML = `
          <h1 id="ob-title">Try a practice break</h1>
          <p>See how a break feels before your routine starts. Practice never affects your stats.</p>
          ${wizardError ? `<div class="banner banner-danger" role="alert"><span>${escHtml(wizardError)}</span></div>` : ''}
          <div class="glass-card stack center" style="align-items:center;text-align:center;padding:24px;">
            ${practicePhase === 'idle' ? `
              <p>A 5-second warning will appear, followed by a 10-second rest.</p>
              <button type="button" class="btn-primary" id="ob-start-practice">Start practice break</button>
            ` : practicePhase === 'warning' ? `
              <span class="badge badge-attn" id="ob-prac-warn-badge">Practice warning · ${practiceBreak ? practiceBreak.warningLeftSec : 5}s</span>
              <h2>Eye break starting soon</h2>
              ${practiceNote ? `<p>${escHtml(practiceNote)}</p>` : ''}
              <div class="row wrap" style="justify-content:center;">
                <button type="button" class="btn-primary" id="ob-prac-now">Start now</button>
                <button type="button" id="ob-prac-snooze">Snooze (simulated)</button>
                <button type="button" class="btn-plain" id="ob-prac-end">End practice</button>
              </div>
            ` : practicePhase === 'rest' ? `
              <span class="badge badge-good">Practice rest · ${escHtml(draft.mode)}</span>
              <div class="timer-big" id="ob-prac-rest-timer">${API.fmtMmSs(practiceBreak ? practiceBreak.remainingSec : 10)}</div>
              <p>Look 6 m (20 ft) away and relax your shoulders.</p>
              <button type="button" id="ob-prac-end">End practice</button>
            ` : `
              <span class="badge badge-good">Practice complete</span>
              <p>You’re ready to start your routine.</p>
            `}
          </div>
          <div class="row spread wrap">
            <button type="button" id="ob-back" ${savingFinish ? 'disabled' : ''}>Back</button>
            <div class="row wrap">
              ${draft.mode !== 'strict' && practicePhase !== 'done' ? `<button type="button" class="btn-plain" id="ob-skip-practice" ${savingFinish ? 'disabled' : ''}>Skip practice</button>` : ''}
              <button type="button" class="btn-primary" id="ob-finish" ${(draft.mode === 'strict' && practicePhase !== 'done') || savingFinish ? 'disabled' : ''}>${savingFinish ? 'Saving…' : 'Finish setup'}</button>
            </div>
          </div>
        `;
      }

      card.appendChild(body);
      rootEl.appendChild(card);

      // Wire events
      card.querySelector('#ob-emergency').onclick = async () => {
        await endRunningPractice();
        onEmergency();
      };

      if (step === 1) {
        card.querySelectorAll('[data-profile]').forEach((btn) => {
          btn.onclick = () => {
            const prof = btn.dataset.profile;
            const prevMode = draft.mode;
            draft = API.presetSettings(prof);
            draft.mode = prevMode;
            rhythmChoice = 'recommended';
            render();
          };
        });
        card.querySelector('#ob-next').onclick = () => { step = 2; render(); };
      } else if (step === 2) {
        const markSym = (inp) => {
          const k = inp.dataset.sym;
          tempRatings[k] = Number(inp.value);
          symptomTouched[k] = true;
          inp.classList.remove('range-unset');
          const lbl = card.querySelector(`#ob-sym-val-${k}`);
          if (lbl && lbl.parentElement) {
            lbl.parentElement.innerHTML = `${lbl.parentElement.textContent.split(':')[0]}: <b id="ob-sym-val-${k}">${inp.value}</b>/10`;
          }
          const nextBtn = card.querySelector('#ob-next');
          if (nextBtn) nextBtn.disabled = !Object.values(symptomTouched).every(Boolean);
        };
        card.querySelectorAll('[data-sym]').forEach((inp) => {
          inp.oninput = () => markSym(inp);
          inp.onchange = () => markSym(inp);
          inp.onclick = () => markSym(inp);
          inp.onkeydown = (e) => {
            if (['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End'].includes(e.key)) {
              setTimeout(() => markSym(inp), 0);
            }
          };
        });
        card.querySelector('#ob-back').onclick = () => { step = 1; render(); };
        card.querySelector('#ob-sudden').onclick = async () => {
          await endRunningPractice();
          onEmergency();
        };
        card.querySelector('#ob-skip-sym').onclick = () => { symptomRatings = null; step = 3; render(); };
        card.querySelector('#ob-next').onclick = () => {
          symptomRatings = Object.values(symptomTouched).every(Boolean) ? { ...tempRatings } : null;
          step = 3;
          render();
        };
      } else if (step === 3) {
        card.querySelectorAll('[data-rhythm]').forEach((btn) => {
          btn.onclick = () => { applyRhythm(btn.dataset.rhythm); render(); };
        });
        card.querySelectorAll('[data-mode]').forEach((btn) => {
          btn.onclick = () => { draft.mode = btn.dataset.mode; render(); };
        });
        const ack = card.querySelector('#ob-strict-ack');
        if (ack) {
          ack.onchange = () => { strictAck = ack.checked; render(); };
        }
        const bindCustomNum = (el, min, max, scale, key) => {
          if (!el) return;
          el.onchange = () => {
            const raw = el.value.trim();
            const n = Number(raw);
            if (raw === '' || Number.isNaN(n)) {
              el.value = String(Math.round(draft[key] / scale));
              return;
            }
            const clamped = Math.min(max, Math.max(min, Math.round(n)));
            draft[key] = clamped * scale;
            render();
          };
        };
        bindCustomNum(card.querySelector('#ob-mi'), 15, 30, 60, 'microIntervalSec');
        bindCustomNum(card.querySelector('#ob-md'), 20, 30, 1, 'microDurationSec');
        bindCustomNum(card.querySelector('#ob-li'), 60, 90, 60, 'longIntervalSec');
        bindCustomNum(card.querySelector('#ob-ld'), 2, 5, 60, 'longDurationSec');

        card.querySelector('#ob-back').onclick = () => { step = 2; render(); };
        card.querySelector('#ob-next').onclick = () => { wizardError = ''; practiceNote = ''; step = 4; render(); };
      } else if (step === 4) {
        const startBtn = card.querySelector('#ob-start-practice');
        if (startBtn) {
          startBtn.onclick = async () => {
            wizardError = '';
            practiceNote = '';
            startBtn.disabled = true;
            try {
              await API.saveSettings({ ...draft, onboarded: false });
              const tick = await API.startBreak('practice');
              practiceBreak = tick.schedule.current;
              practicePhase = 'warning';
            } catch (err) {
              wizardError = String(err);
              practiceBreak = null;
              practicePhase = 'idle';
            }
            render();
          };
        }
        const nowBtn = card.querySelector('#ob-prac-now');
        if (nowBtn) {
          nowBtn.onclick = async () => {
            if (practiceBreak) {
              try {
                const tick = await API.breakAction(practiceBreak.id, 'start');
                practiceBreak = tick.schedule.current;
                practicePhase = 'rest';
                practiceNote = '';
              } catch (err) {
                wizardError = String(err);
              }
            }
            render();
          };
        }
        const snoozeBtn = card.querySelector('#ob-prac-snooze');
        if (snoozeBtn) {
          snoozeBtn.onclick = async () => {
            if (practiceBreak && practiceBreak.canSnooze) {
              try {
                await API.breakAction(practiceBreak.id, 'snooze');
                practiceBreak = null;
                practicePhase = 'idle';
                practiceNote = '';
              } catch (err) {
                wizardError = String(err);
              }
            } else {
              practiceNote = 'In Balanced or Gentle mode, Snooze postpones a real break by 2 minutes. Practice continues without affecting stats.';
            }
            render();
          };
        }
        const endBtn = card.querySelector('#ob-prac-end');
        if (endBtn) {
          endBtn.onclick = async () => {
            await endRunningPractice();
            practicePhase = 'done';
            practiceNote = '';
            render();
          };
        }
        const skipPrac = card.querySelector('#ob-skip-practice');
        if (skipPrac) {
          skipPrac.onclick = async () => {
            await endRunningPractice();
            await finishSetup();
          };
        }
        card.querySelector('#ob-back').onclick = async () => {
          await endRunningPractice();
          practicePhase = 'idle';
          practiceNote = '';
          wizardError = '';
          step = 3;
          render();
        };
        card.querySelector('#ob-finish').onclick = async () => {
          await endRunningPractice();
          await finishSetup();
        };
      }
    }

    async function endRunningPractice() {
      if (!practiceBreak) return;
      const id = practiceBreak.id;
      const action = practiceBreak.canSkip ? 'skip' : 'emergency';
      practiceBreak = null;
      try {
        await API.breakAction(id, action);
      } catch (_) {}
    }

    async function finishSetup() {
      if (savingFinish) return;
      savingFinish = true;
      wizardError = '';
      render();
      const nextSettings = { ...draft, onboarded: true };
      try {
        await onFinish(nextSettings, symptomRatings);
        rootEl.hidden = true;
        rootEl.innerHTML = '';
      } catch (err) {
        wizardError = String(err);
      } finally {
        savingFinish = false;
        if (!rootEl.hidden) render();
      }
    }

    function onTick(tick) {
      if (step !== 4 || rootEl.hidden) return;
      const cur = tick.schedule.current;
      if (cur && cur.kind === 'practice') {
        practiceBreak = cur;
        const nextPhase = tick.schedule.phase === 'warning' ? 'warning' : tick.schedule.phase === 'break' ? 'rest' : practicePhase;
        if (nextPhase !== practicePhase) {
          practicePhase = nextPhase;
          render();
        } else if (practicePhase === 'warning') {
          const badge = rootEl.querySelector('#ob-prac-warn-badge');
          if (badge) badge.textContent = `Practice warning · ${cur.warningLeftSec}s`;
        } else if (practicePhase === 'rest') {
          const timer = rootEl.querySelector('#ob-prac-rest-timer');
          if (timer) timer.textContent = API.fmtMmSs(cur.remainingSec);
        }
      } else if (practicePhase === 'rest' || practicePhase === 'warning') {
        practiceBreak = null;
        practicePhase = 'done';
        render();
      }
    }

    return {
      start: () => { step = 1; render(); },
      hide: () => { rootEl.hidden = true; },
      show: () => { render(); },
      onTick
    };
  }

  window.FarSightOnboarding = { createOnboarding };
})();
