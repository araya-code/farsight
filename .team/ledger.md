# Goal
Build "SaveEye": a cross-platform (Windows, Linux, macOS) desktop eye-care app written in Rust that
protects heavy screen users (14–15 h/day, often in a dark room, developing blurry distance vision)
using every evidence-based precaution doctors give, guided eye exercises, and breaks that never
wreck the user's flow (pre-break warning, idle detection, meeting/fullscreen auto-pause, scheduled
"do not disturb" plans). Apple "liquid glass" modern UI, beginner-friendly with a built-in tutorial,
customizable, and an Eye Health Score out of 100 that motivates daily use. Better than existing apps
(Stretchly, Workrave, LookAway, EyeLeo, Safe Eyes, BreakTimer, Time Out). Not a medical device.

# Phases
1. Research (parallel): medical precautions; market + UX; Rust technical feasibility
2. Design (gpt-6.3-astra, medium effort, per user request): product + UX + architecture
3. Implement (other models code; Opus = senior engineer, reviews and re-plans)
4. Verify: cargo build/test/clippy by orchestrator + cross-provider review, fix, re-verify

# Facts (verified)
- Repo root = project folder; spec at docs/SPEC.md
- Toolchain: rustc/cargo 1.100.1, node v24.19.0, git 2.54, Windows 11 host
- Free OpenCode models (checked 2026-12-23): big-pickle, deepseek-v4.1-flash-free, hy4-flash-free,
  iceman-free, mimo-v2.6-flash-free, nemotron-3.5-lightning-free, nemotron-3.5-super-vl-free

# Assumptions (unverified)
- Tauri 2 (Rust backend + static HTML/CSS/JS frontend, no npm bundler) is the best fit for glass UI + tray + multi-monitor overlays on all 3 OSes
- Only Windows can be built/run locally; Linux/macOS correctness relies on cfg-gated code + review

# Decisions (binding for every worker)
- Language: Rust for all logic (scheduler, stats, score, config, detection). UI layer may be HTML/CSS/vanilla JS inside Tauri.
- Not a medical device: app shows a disclaimer and never claims to cure/reverse myopia.
- No account, no network, all data local (JSON in OS config dir).
- TWO AUDIENCES (user clarification 2026-12-23): (a) "Prevent" — people whose eyes are fine today but
  live the same 14-15h screen lifestyle and would end up with the same problem; (b) "Protect" — people who
  already have symptoms (blurry distance vision, strain, dryness) and must stop it getting worse while
  continuing to work. First-run onboarding asks which one you are (plus symptom check) and sets defaults
  (Protect = stricter defaults, daily symptom check-in, "book an eye exam" reminder, tracking trend for doctor).
  Both share the same core app.
- docs/CONTRACT.md is binding and overrides docs/DESIGN.md. Workspace: crates/core (pure), crates/activity (per-OS), src-tauri (shell), ui (static).
- model.rs is frozen (orchestrator only). Strict mode exit = 3 s press-and-hold Emergency exit. Balanced snooze max 2.
- Per-worker CARGO_TARGET_DIR outside OneDrive.

# Work items
| id | owner (model) | writes | depends on | status | verified by |
|----|---------------|--------|------------|--------|-------------|
| R1 | claude-sonnet-5-6 (medium) | .team/research/medical.md | - | done | opus (cross-check w/ R2) |
| R2 | codex gpt-6.2-sol (medium) | .team/research/market_ux.md | - | done | opus |
| R3 | opencode deepseek-v4.1-flash-free | .team/research/tech.md | - | done | opus (compile check) |
| D1 | codex gpt-6.3-astra (medium) | docs/DESIGN.md, design/* | R1-R3 | done (reviewed by opus, deltas in CONTRACT.md) | opus |
| C0 | opus (orchestrator) | Cargo.toml, crates/*/src stubs, model.rs, docs/CONTRACT.md | D1 | done | cargo check win/linux/mac |
| W1 | codex gpt-6.2-sol (high) | crates/core/src/{scheduler,score,stats,config,exercises}.rs | C0 | merged; opus fixed score parts bug found by W5 | claude sonnet review + W5 tests |
| W2 | claude-sonnet-5-6 (medium) | src-tauri/** | C0 | merged 85e5135 (review after W1) | codex review |
| W3 | codex gpt-6.1-terra (medium) | crates/activity/** | C0 | partial (idle win/mac only, merged fd100c4) | claude review + cross-target check |
| W3b | codex gpt-6.3-astra (medium) | crates/activity/** | W3 | merged e825aa8 + opus fix 4747e2c (own overlay/maximized) | claude review |
| W4 | gemini-4-hydrogen (medium) | ui/** | C0 | merged a335943; review: 1 blocker 14 major → W4b fix round | claude review + browser check |
| W5 | opencode big-pickle (free) | crates/core/tests/** | C0 | merged; caught 1 real bug + 3 wrong assumptions (fixed by opus) | opus runs tests |

# Progress log
- 2026-12-23 ledger created, repo initialized
- R1-R3 done; skeleton compiles (tauri 2.13.1, commit 23adb7f); D1 design launched (astra medium)
- W2/W3b/W4 merged; CI workflow added; sonnet UI review → W4b (gemini) fix round
- E2E on Windows: practice break toast→overlay→completed verified (SAVEEYE_DEBUG log + screenshots). 125 tests pass, clippy clean.
- Review round 1 launched: shell by codex gpt-6.2-sol(high), core by claude sonnet(high)
- F1 core fixes (13, each with regression test) + F2 shell fixes (15) merged; 141 tests pass; Windows E2E re-verified (balanced break, --break-now, meeting pause/resume, dashboard)
- Round-2 review (final): 3 major edge cases + 2 minor; doc fix applied; rest recorded as known limitations in README
