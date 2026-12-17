# E8 — Validation, Visual, Performance & Quality: Implementation Tasks

> Epic owner: cross-cutting proof system. This epic defines HOW every
> other epic proves done. Settled law: D-01 (Switch → See → Clean),
> D-04 (ship in beta, validation as mandatory parallel workstream,
> no pair graduates until its matrix passes), D-07 (measurable signals
> only), D-15 (Stage 1 documents only — these tasks execute under a
> later implementation approval). Do NOT re-litigate D-01..D-15 in
> `docs/review/decision-log.md`. Sources: `docs/SPEC.md:14-24,434-442`,
> `docs/plan/EPICS.md:158-164`, `docs/plan/QUALITY.md:54-65,84-109`,
> `docs/review/pass2/02-unlimited-bidirectional-switching-engine.md`
> §10, `docs/review/pass2/04-daily-indicators-and-right-inspector.md`
> §§3-6, `docs/review/deep/11-ux-redesign-screen-spec.md` §§6-9,
> `docs/review/deep/13-critic-gaps-and-crosschecks.md` K1-K10.
> Vocabulary (D-02/D-10): Provider=HarnessId, Account, Instance=
> SessionRecord+kind, Session=conversation inside an Instance,
> Profile demoted to "Launch settings". Evidence root for every epic:
> `docs/qa/evidence/<task-id>/` (AJ-E801 owns the layout).
> All tasks: Status TODO until the named evidence artifact exists
> and passes at the stated threshold.

### AJ-E801 Evidence store layout and done-proof contract | Status: DONE-EVIDENCED (zcode-primary, 2026-10-13) | Priority P0 | Effort M | Depends: none
**Goal**: Create `docs/qa/evidence/<task-id>/` as the single, linkable home for every task's proof so a gate reviewer never hunts PR threads.
**User story**: As a maintainer signing a milestone gate (EPICS.md:158), I want one directory per task with a manifest of what was run and what passed, so that I can audit any claim in under two minutes.
**Requirements**:
1. The store SHALL contain one directory per task ID (e.g. `docs/qa/evidence/AJ-E401/`) holding `manifest.md`, raw logs, screenshots, and fixture references; no evidence SHALL live only in a PR description or chat log.
2. `manifest.md` SHALL record, for each claim: requirement ID, exact command/fixture/live step, threshold, observed result, PASS/FAIL, commit SHA, date, and reviewer; a missing field SHALL mark the claim `UNPROVEN`.
3. Every other epic's **Evidence/validation proof** SHALL resolve to a path under this store; a task whose evidence path does not exist SHALL NOT be marked DONE regardless of code state.
4. Binary evidence SHALL be content-addressed by name (`<claim>-<sha8>.png|log|json`); re-running a check SHALL add a new file, never silently overwrite a cited artifact.
5. The store SHALL include `_index.md` generated from the manifests (task, gate, verdict, date) and a `_template/manifest.md` new tasks copy verbatim.
6. Secrets, credentials, and unredacted transcripts SHALL NOT be committed; the template SHALL include a redaction checklist (paths hashed, tokens removed) and a guardrail-style assertion that no pack/evidence file contains a credential pattern.
**UI/UX reasoning**: No user surface; reviewer UX follows NN-g visibility of system status — the gate report (QUALITY.md §8 template) links each criterion to its evidence path, so status is inspectable without trust.
**Performance budget**: Index generation over 200 task dirs < 2 s; manifest write < 50 ms; store growth budget < 50 MB per milestone (screenshots compressed, logs trimmed to the failing window plus header).
**Quality gates**: `just verify` green; a link-check test asserts every `docs/qa/gate-M*.md` evidence link resolves inside the store; no new CI job beyond `just verify` (AJ-E807 owns gate verification).
**Evidence/validation proof**: Fixture: create `docs/qa/evidence/AJ-E801/` by running the template against AJ-E401's existing claims; pass = manifest renders all six fields per claim, link-check passes, and a deliberately broken link fails the check. Store the run log in `docs/qa/evidence/AJ-E801/link-check.log`.
**Visual testing**: None (documentation infrastructure). Screenshot proof deferred to AJ-E802; state "no visual surface changed" in the PR.
**Files to touch**: `docs/qa/evidence/_index.md` (new), `docs/qa/evidence/_template/manifest.md` (new), `docs/qa/gate-M0.md`, `docs/qa/gate-M1.md` (link pass only), `docs/plan/QUALITY.md:86`, `docs/plan/EPICS.md:158`.
**Research basis**: `docs/plan/QUALITY.md:86-109` (gate report template); `docs/plan/EPICS.md:160-164` (functional evidence rule); decision-log D-04 (validation debt is tracked, not optional).
**Handover note**: Trap: do not let epics invent their own evidence homes (`docs/qa/<epic>-*.md` sprawl). If a proof cannot be stored without secrets, store the redacted log plus a `REDACTED: <reason>` line — absence with a reason beats a silent gap.

### AJ-E802 Screenshot harness and states gallery | Status: DONE-EVIDENCED (zcode-primary, 2026-10-13) | Priority P0 | Effort L | Depends: AJ-E801
**Goal**: Provide one Playwright harness that captures every screen in every required state at fixed viewports, so visual claims are reproducible by any agent.
**User story**: As a frontend engineer landing a rail or inspector change, I want `pnpm visual:capture` to produce the full states gallery locally, so that I see empty/loading/error/stale variants before review.
**Requirements**:
1. The harness SHALL run the webview UI (`ui/`, Vite + Playwright) against the mocked bridge (`ui/src/lib/bridge.ts` MOCK data) with deterministic fixtures: seeded Instances/Accounts/Projects covering all 9 `SessionStatus` values (`crates/juggler-core/src/model.rs:188`), quota tiers Measured/Computed/Estimated, and honest-empty data.
2. Capture matrix SHALL be: viewports 1440x900, 1280x800, 1024x680 (Tauri `minWidth/minHeight`, `crates/juggler-app/tauri.conf.json`), and 390x844 (collapsed-rail check); themes light + dark; densities Comfortable + Compact (Minimal where the screen has a rail); states populated, empty, loading (skeleton), error (Banner + retained data), stale (`stale - Nm`), and offline/read-only where the screen spec requires them (deep/11 §8 matrix).
3. The gallery SHALL be a single browsable page (`docs/qa/evidence/_gallery/index.html` generated, or `ui` story route) grouping captures by screen → state → viewport → theme, each cell labelled with task ID and fixture name.
4. Capture SHALL be deterministic: animations frozen (`prefers-reduced-motion`), clocks pinned, network mocked; two consecutive runs on the same commit SHALL produce byte-identical PNGs except for an allowlisted timestamp region.
5. The harness SHALL fail loudly when a required state cannot be reached (missing fixture, unmounted screen) — a skipped state SHALL appear in the gallery as `NOT CAPTURED: <reason>`, never omitted.
**UI/UX reasoning**: WCAG 2.2 and deep/11 §8: every screen must render five states; the gallery makes that contract visible. Apple HIG consistency: fixed viewports include the real Tauri minimum (1024x680) so truncation bugs surface before dogfood.
**Performance budget**: Full gallery capture < 120 s on reference Mac; single-screen capture < 10 s; PNG per cell < 500 KB (palette-quantised); harness adds 0 ms to production runtime (dev-only).
**Quality gates**: `just verify` green (Rust untouched); `pnpm build` (tsc + vite) green; harness self-test: capturing the same fixture twice yields 0 differing pixels outside the allowlist.
**Evidence/validation proof**: Command `pnpm visual:capture -- --screen rail` (or the harness's documented equivalent) produces the rail gallery; pass = all required cells present or explicitly `NOT CAPTURED`, determinism check 0 px diff, output stored under `docs/qa/evidence/AJ-E802/`. A missing state without a reason line = FAIL.
**Visual testing**: This task IS the visual harness: deliver captures for WorkflowRail (9 states), Right Inspector Overview, and Onboarding Detect step as the seed set; comparison method defined here (pixel-diff, AJ-E803 thresholds); a11y spot-check: gallery page itself passes axe 0 critical.
**Files to touch**: `ui/package.json` (scripts only), `ui/playwright.config.ts` (new), `ui/tests/visual/` (new), `ui/src/lib/bridge.ts`, `ui/src/components/WorkflowRail.tsx`, `docs/qa/evidence/_gallery/` (generated).
**Research basis**: `docs/SPEC.md:442` (Playwright on webview); deep/11 §8 state matrix (lines 299-320), §12 testing hooks; `crates/juggler-app/tauri.conf.json` (1360x860 default, 1024x680 min); pass2/04 §7 wireframes.
**Handover note**: The repo has no Playwright dependency today (`ui/package.json`: vite/tsc only) — adding it is this task's scope, pinned and lockfile-committed. Trap: never capture against a live Tauri backend for the gallery; mocked-bridge determinism is the point. Live captures belong to dogfood (AJ-E809).

### AJ-E803 Visual regression thresholds and review workflow | Status: DONE-EVIDENCED | Priority P0 | Effort M | Depends: AJ-E802
**Goal**: Turn screenshots into a pass/fail gate with human review for intentional change.
**User story**: As a reviewer, I want any visual diff over threshold flagged with before/after/diff images so regressions cannot slip in as "looks fine".
**Requirements**:
1. Each gallery cell SHALL be compared pixel-by-pixel against the approved baseline; default threshold SHALL be 0.1% differing pixels and 0 pixels for text-bearing chrome (rail labels, buttons, badges) unless a baseline-update PR explains the change.
2. A failing comparison SHALL produce a triptych (baseline, current, highlighted diff) stored under `docs/qa/evidence/<task-id>/visual/` and linked from the PR; no failure SHALL be dismissed in chat only.
3. Baseline updates SHALL require a dedicated PR section naming the task ID, the intentional change, and maintainer approval; bulk "update all baselines" without per-screen notes SHALL NOT pass review.
4. Colour-only state changes SHALL be treated as failures if the text/icon equivalent is missing (WCAG 1.4.1), even when pixel diff is small.
5. The workflow SHALL run on UI-changing PRs only, complete in <5 min, and post a summary (cells passed/failed/not-captured) as the gate artifact.
**UI/UX reasoning**: NN-g visibility of status + error prevention: reviewers see exactly what changed per state, not a whole-app video. Baselines cover light/dark and Compact/Comfortable because density and theme are where regressions hide (deep/11 §8).
**Performance budget**: Comparison <5 min in CI for full gallery; triptych generation <2 s per failing cell; baseline store <100 MB with PNG quantisation.
**Quality gates**: Harness self-test with an intentionally shifted button MUST fail; reverting the shift MUST pass. `just verify` and `pnpm build` green.
**Evidence/validation proof**: Store self-test triptych + CI summary in `docs/qa/evidence/AJ-E803/`; pass = seeded regression caught, clean tree passes, one real baseline-update PR follows the per-screen note rule.
**Visual testing**: This task defines comparison for all epics; its own proof captures rail + inspector in both themes at 1280x800 and 1024x680.
**Files to touch**: `ui/tests/visual/` (compare config), `docs/qa/evidence/_gallery/`, `docs/plan/QUALITY.md` (visual gate clause), CI workflow files if present.
**Research basis**: deep/11 §8 state matrix; WCAG 2.2 1.4.1; E802 harness contract; decision-log D-04 (validation is mandatory, not optional).
**Handover note**: Trap: raising thresholds to make a red build green is a quality-gate change requiring maintainer approval recorded in the PR, never a silent config tweak.

### AJ-E804 Accessibility verification programme | Status: IN-PROGRESS (automated gate evidenced; the per-release VoiceOver pass dropped, D-65) | Priority P0 | Effort M | Depends: AJ-E802
**Goal**: Make WCAG 2.2 AA a repeatable proof, not a claim, for every shipped screen.
**User story**: As a keyboard/screen-reader user running parallel agents, I want focus order, labels and announcements verified so supervision does not require a mouse or perfect vision.
**Requirements**:
1. Automated axe-core scans SHALL run on every gallery state; pass = 0 critical and 0 serious violations; moderate violations require a filed task ID in the evidence manifest.
2. Keyboard traversals SHALL be recorded for the 6 core flows (launch, switch 1-click, switch wizard, cleanup confirm, onboarding, inspector tab walk): every action reachable, visible focus, no trap, Esc closes dialogs returning focus to the invoker.
3. ~~A manual screen-reader pass (VoiceOver on macOS) per release~~ dropped (D-65, 2026-11-02): manual work for little benefit now. Status text SHALL use `role="status"`/live regions without stealing focus, checked by the automated gate.
4. Text contrast SHALL be measured for body and faint text in both themes; anything below 4.5:1 (3:1 large text) SHALL fail or be redesigned, with measured ratios recorded.
5. Reduced-motion and 200% zoom states SHALL be captured for rail and inspector; no information SHALL exist only in animation, colour, or hover.
**UI/UX reasoning**: WCAG 2.2 AA (1.4.1, 1.4.3, 2.1.1, 2.4.7, 4.1.3) and Apple HIG accessibility: a supervision tool is used under fatigue and time pressure, where keyboard and announcement failures become task failures.
**Performance budget**: Axe suite <3 min; traversal scripts executable in <15 min per release; zero runtime cost (dev/test only).
**Quality gates**: Release gate fails on any critical/serious axe violation or broken core-flow traversal; findings without task IDs block the gate.
**Evidence/validation proof**: Store axe JSON, traversal recordings/notes and contrast table in `docs/qa/evidence/AJ-E804/`; pass = thresholds above met on the current build, re-run per release candidate.
**Visual testing**: Captures at 200% zoom and reduced-motion for rail/inspector/wizard at 1280x800, both themes, reviewed against baseline rules of AJ-E803.
**Files to touch**: `ui/tests/visual/` (a11y specs), `ui/src/components/WorkflowRail.tsx`, `ui/src/screens/WorkPanels.tsx`, `docs/qa/evidence/AJ-E804/`.
**Research basis**: pass2/04 §3 indicator redundancy rule; deep/11 §9 a11y spec; prior reports' unresolved contrast item (`styles.css` faint text) must be closed with measurements here.
**Handover note**: Do not certify from code reading. The earlier reviews explicitly left contrast/focus unverified; this task exists to replace inference with measurement.

### AJ-E805 Performance budgets and load proof (10 Accounts / 50 Instances) | Status: IN-PROGRESS (automated proof evidenced; release-build cold start 582 ms PASS, 2026-11-13. Status rewritten 2026-11-28: the newest R3 idle reading is 0.5's before the render-subscription fix, 1.48 % shown and 0.82 % hidden on 60 s medians of 5 with 10 stand-in sessions (ff86fbf66, `docs/qa/evidence/AJ-E805/idle-0.5-before.md`); the shown 180 s reading, 2.29 %, is over the 2 % budget: a real gap, fixed within the 2 % budget, never by relaxing it (the coordinating session, 2026-11-28). The 0.4.3 candidate's 5.7 % (`release-idle.txt`, no live session) is superseded by that method. Open: the 180 s gap and the after reading, R3a's equivalence measurement and R3b's real-Mac confirmation. 2026-11-28, `docs/qa/evidence/AJ-E805/idle-0.5.3.md`: HEAD read 3.06 % shown (60 s median), 4.06 % at 180 s, over the budget in every reading; three causes fixed in five commits (68ea3d2f4, cc2dc34c2, dc9a69d08, c79f8b477, 6e30e1088: the usage state written each second, Home drawing every post and runway row on each draw, reads answering nothing new); the after reading not taken cleanly (the Mac at load 40 to 111 from other work). Still open: the usage store with real-shaped load (about 1.1 %), a regression after c79f8b477 in the command reads (5 to 12 %, the feed's AJ-E3705/D-157 commits; fixed, below), R3a's subagents and Codex (Claude matched with `replica.py live --work`), R3b failing on the installed 0.4.9 at 6.3 to 8.0 % (its subagent count 4.7 %; the Nightly wasn't running). The feed's regression (blocked 0.5.3): fixed. 762c32b1b reads only what a transcript appended and ranks without copying every conversation; 16c1e5eb9 stops working out a turn at work at every page (the real cost: 16 to 50 ms per working session per page). Side by side with v0.5.2, ABAB, 2026-11-29: `feed_page` 45 and 46 ms a call against 74 and 43 ms, command-read threads 0.40 and 0.51 % against 0.87 and 0.53 %, quiet-rule CPU median 3.40 % against 3.76 % (22 quiet minutes). HEAD is no worse than 0.5.2, so the 0.5.4 condition is met. Moved to 0.5.4: the usage store (about 1.1 %), the subagent listing (R3b, 4.7 % on the installed 0.4.9), the `worked` post's diff stat read again at every page (shared with 0.5.2), and the path to under 2 % (both builds read 3.2 to 4.8 % on quiet minutes)) | Priority P0 | Effort L | Depends: AJ-E801
**UI**: no (a performance budget and its proof; nothing on screen changes)
**Goal**: Prove the app stays responsive at the scale the product promises, with budgets enforced as gates.
**User story**: As a power user with 10 accounts and dozens of live sessions, I want the rail and inspector to stay instant so supervision never lags the work.
**Requirements**:
1. Budgets SHALL be: cold start to interactive <2.5 s on reference Mac; rail render <300 ms at 50 rows; inspector selection-to-paint <200 ms; terminal input echo <50 ms local; switch pack assembly <5 s for 500 turns; orphan detection <10 s after process exit.
2. A load fixture SHALL seed 10 Accounts, 50 Instances (mixed statuses), 20 Projects and 500-turn transcripts, and drive rail scroll, inspector switching, search and cleanup inventory against it in an automated test.
3. Polling SHALL be budgeted: no watcher/poll under 1 s without a named requirement; CPU idle <2% with 10 live sessions, memory <600 MB excluding child processes, each measured and recorded. CPU is measured by `idle-0.4.5.md`'s method: the release app's `juggler-app`, its web-content process and its GPU process summed by pid, the window shown and then hidden, 60 s medians of 5 plus 180 s readings, with 10 stand-in lab sessions (`replica.py live`). The stand-ins count for this budget only once R3a shows they produce the same event and process load as real sessions. (rewritten 2026-11-28: was "10 live Instances"; the method of `idle-0.4.5.md`, and the stand-ins' condition from the coordinating session, 2026-11-28)
3a. The stand-ins' equivalence SHALL be measured in the lab: the events AI Juggler receives per minute (transcript writes, hook and lifecycle events) and the processes it watches, for the 10 stand-ins against real Claude Code and Codex sessions doing comparable work; they count only when both loads match within the readings' run-to-run spread, else the stand-ins are changed until they do. (added 2026-11-28: the coordinating session)
3b. One confirmation reading SHALL be taken on the real Mac with the maintainer's actual running apps, by the same method, read-only: by pid and the CPU counters, never touching their profiles' data and never reading another process's environment (D-37). (added 2026-11-28: the coordinating session)
3c. Each R3 reading SHALL also be taken with an engine present and D-157's AI jobs on, which is the default: the model helper processes (Apple's helper, the local engine's helper) summed by pid with the app's three; the stand-ins write turns, so the feed summary, the turn review and the digest run through the broker (ADR-0041); and the 180 s after the last turn read too, once the broker's idle unload and background pause apply. The 2 % budget holds for the idle part; the working part is recorded beside it with the jobs it ran. (added 2026-11-30: the task fit, verified by the coordinator)
4. Regressions >10% on any budget SHALL fail the gate unless a waiver with task ID and expiry is recorded in the evidence manifest.
5. Budgets SHALL be displayed in the gate report as measured values, never as copied targets.
**Rewritten 2026-11-30 (the 0.5.4 task fit, verified by the coordinator)**: R3c added. Every R3 reading so far ran with no AI helper process (`docs/qa/evidence/AJ-E805/idle-0.5.3.md`, line 183). Since D-157 the feed summary, the turn review and the digest run by default wherever an engine runs, and D-163's broker (ADR-0041) owns their helpers, so the budget is read with them on. R1–R5, R3a and R3b and the readings already taken stand.
**UI/UX reasoning**: NN-g response-time limits (0.1 s instant, 1 s flow, 10 s attention): supervision UI must feel instantaneous or users return to terminal sprawl. Budgets are therefore acceptance criteria, not aspirations.
**Performance budget**: This task owns the numbers above; test run <10 min; fixture generation <60 s.
**Quality gates**: `just verify` green; load test green on release candidates; waiver register reviewed at each gate.
**Evidence/validation proof**: Store load-test report (machine spec, fixture hash, measured table, PASS/FAIL per budget) in `docs/qa/evidence/AJ-E805/`; pass = all budgets met or waivered with expiry.
**Visual testing**: Capture rail and inspector under load fixture at 1440x900/1024x680, both themes; pass = no layout collapse, skeletons resolve, stale badges appear honestly under throttled refresh.
**Files to touch**: `crates/juggler-supervisor/` (instrumentation points), `crates/juggler-app/` (timing logs), `ui/tests/` (load driver), `docs/plan/QUALITY.md` (budget table).
**Research basis**: pass2/04 §§3-5 refresh/aggregate budgets; pass2/05 orphan ≤10 s; first-report F5.1 scale risks (thread/watcher/SQLite contention) — this task replaces estimates with measurements.
**Handover note**: Earlier scale numbers were reasoned estimates, explicitly not measurements. Never quote them as results; the first run of this fixture is the baseline. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): REWRITTEN (R3c added), see the note above.

### AJ-E806 Quality gates and CI enforcement | Status: DONE-EVIDENCED (zcode-primary, 2026-10-13) | Priority P0 | Effort M | Depends: AJ-E801
**Goal**: Encode every epic's quality gate in the repo's own verification entry points so no agent can skip them.
**User story**: As a maintainer, I want `just verify` plus the visual/a11y/perf gates to be the single definition of green.
**Requirements**:
1. `just verify` (fmt/clippy/tests) SHALL remain the Rust gate; UI gates SHALL be `pnpm build`, visual compare (AJ-E803), axe (AJ-E804) on UI-changing PRs; each gate SHALL be named identically in QUALITY.md, CI and this epic.
2. A gate SHALL NOT be weakened, skipped or threshold-raised without a PR that states the reason, the task ID and maintainer approval; the change itself is a quality decision recorded in the evidence manifest.
3. Flaky gates SHALL be quarantined with a task ID and a 14-day expiry, never retried silently until green; quarantine list is reviewed at each milestone gate.
4. Every task marked DONE SHALL link its evidence directory from its epic file status line in the same PR that flips the status.
**UI/UX reasoning**: Reviewer UX per NN-g visibility: one green/red vocabulary across local, CI and gate reports; no private definitions of done.
**Performance budget**: Full local gate suite <15 min on reference Mac; CI visual/a11y subset <8 min.
**Quality gates**: This task is the gate system; its own bar is a seeded failing test/visual/a11y case each proving the pipeline goes red.
**Evidence/validation proof**: Store three seeded-failure runs (unit, visual, axe) in `docs/qa/evidence/AJ-E806/`; pass = each turns the correct gate red and removal restores green.
**Visual testing**: Gate summary rendering captured at 1280x800; pass = failed cells link directly to triptychs.
**Files to touch**: `Justfile` or `justfile` if present (verify first), `.github/workflows/` if present, `docs/plan/QUALITY.md`, `ui/package.json` scripts.
**Research basis**: docs/plan/QUALITY.md gates; docs/plan/RUNBOOK.md process; agent-review-prompt offline gates (`just verify`, `cargo test --workspace`, `pnpm --dir ui build`).
**Handover note**: First inspect what CI actually exists today; do not assume a workflow file. If no CI exists, the task delivers the documented local gate script first and names CI creation as a follow-up task.

### AJ-E807 Release sign-off: the Stable approval, recorded with its evidence | Status: IN-PROGRESS (D-109 built 2026-11-13: promote.yml's `record` job and `scripts/signoff_record.py`, with its self-test and a rehearsal against a real past approval; R1–R4 PASS by test and dry run; left: the record job's first run on GitHub, at the first Stable promotion; proven during the first 0.5 Stable promotion (D-156); rehearsals are the gate evidence) | Priority P0 | Effort M | Depends: AJ-E803, AJ-E804, AJ-E805, AJ-E806
**Goal**: Make each release's sign-off an evidence review, not a status meeting: the maintainer's Stable approval, recorded with the proof it approved (D-109, which replaced the per-milestone gate files).
**User story**: As a maintainer approving a Stable, I want every task in its scope traced to stored proof and my approval recorded with it, so release claims are auditable later.
**Requirements**:
1. Each release's sign-off record SHALL list every task of the release's roadmap scope with its state and a link to its evidence manifest under `docs/qa/evidence/`; a task whose manifest doesn't prove each requirement SHALL show as UNPROVEN, OPEN or DEFERRED with its decision, never as proven.
2. The record SHALL carry the review inputs: the visual gallery delta since the previous Stable, the accessibility gate's result on the commit, the measured performance table (AJ-E805) and the unresolved items.
3. Beta-exit criteria SHALL include: fidelity matrix status per Provider pair (AJ-E808), zero verified-cleanup false kills, A->B->A continuity result, and Fleet security review sign-off (E7).
4. Sign-off SHALL be the maintainer's approval of the `stable` environment in the Promote workflow, recorded automatically with date, commit SHA and reviewer (D-109); Stable SHALL NOT move while the minor's roadmap scope is open (`release_scope.py check X.Y.Z --channel stable` in `promote.yml`).
**UI/UX reasoning**: NN-g visibility for governance: one record per Stable, on the release, in the run's summary and in `docs/qa/signoffs/`; links beat attachments and memory; the maintainer's only step is the click they already make.
**Performance budget**: Record generation <60 s; review target <60 min with the run's summary as the pre-read.
**Quality gates**: A run without an approval of `stable` MUST NOT produce a record, and a task whose manifest doesn't prove it MUST NOT show as proven (`signoff_record.py --selftest`, `release_scope.py --selftest`, in `just release-selftest` and CI).
**Evidence/validation proof**: A rehearsal record from a real past Promote run stored in `docs/qa/evidence/AJ-E807/`; pass = self-tests green, the rehearsal names the reviewer, commit and date and promotes nothing.
**Visual testing**: None: the record is Markdown read on GitHub, no app screen. The 2026-10-19 gate-packet capture stays as history.
**Files to touch**: `.github/workflows/promote.yml`, `scripts/signoff_record.py`, `scripts/release_scope.py`, `docs/qa/signoffs/`, `docs/plan/QUALITY.md` §8, `docs/plan/EPICS.md` gate section, `docs/RELEASING.md`, `docs/internal/MAINTAINER-STEPS.md` Part 5.
**Research basis**: EPICS.md:158-164; QUALITY.md §8; decision-log D-04/D-15, D-24, D-83, D-85, D-99, D-109.
**Handover note**: None of the six milestone gate files (M0, M1, M3, E5, E7, beta) was ever signed, and the beta feed never waited for them; D-109 made them history and retired `gate_packet.py`. After the first Stable promotion, copy its record into the repository (`python3 scripts/signoff_record.py pull X.Y.Z`), commit it on the release branch, add the live row to the manifest and close this task.

### AJ-E808 Provider-pair fidelity validation matrix (operations) | Status: DONE-EVIDENCED (2026-11-07, release/0.4.1; 25 cells decided live, the shipped Claude Code / Codex pairs closed or placed: Claude→Claude file history waits for a second Claude Code terminal sign-in, Codex→Codex beyond lab 11 deferred (D-91), ZCode and the +service pairs credential-only (`docs/qa/0.4-completion.md`); `docs/qa/evidence/AJ-E808/manifest.md`) | Priority P0 | Effort L | Depends: AJ-E801
**Goal**: Run and maintain the per-Provider-pair validation matrix that turns beta fidelity badges from claims into earned labels.
**User story**: As a user choosing a switch destination, I want the badge on each pair to reflect tests actually run on real binaries, not optimism.
**Requirements**:
1. The matrix SHALL cover, per ordered pair (Claude->Claude other Account, Claude->Codex, Codex->Claude, plus each new Provider on arrival): transcript resume, rules carry, todos, sidechains/subagents, file history, MCP references, cwd/worktree edge cases (dotted and long paths), and switch-back A->B->A.
2. Each cell SHALL be PASS/FAIL/UNVALIDATED with binary version, date, fixture ID and evidence path; UNVALIDATED is the default and SHALL render as `Beta — unvalidated` in product (E2 owns UI, this task owns truth).
3. Live-binary dogfood cells SHALL run on real installed Providers with a sacrificial project; stub/fake-harness results SHALL NOT promote a cell to PASS.
4. A Provider upgrade SHALL reset affected cells to UNVALIDATED until the matrix re-runs; the reset is automatic in the register, not remembered by a person.
5. Beta-exit SHALL require: same-Provider pairs PASS on all cells; cross-Provider pairs PASS or explicitly FAIL-with-user-facing-drop-list.
**UI/UX reasoning**: Honest-fields rule (D-06) applied to trust: badges are text + icon, never colour alone (WCAG 1.4.1); the drop-list wording comes from this register verbatim.
**Performance budget**: Full matrix re-run <1 working day per Provider release, scripted fixture portion <30 min; register update <10 min per cell.
**Quality gates**: No badge promotion without evidence path; register reviewed at every gate (AJ-E807).
**Evidence/validation proof**: Register + per-cell logs/screen recordings under `docs/qa/evidence/AJ-E808/`; pass = register complete for shipped pairs, each PASS traceable to a live run.
**Visual testing**: Capture the in-product fidelity badge and wizard drop-list for one PASS and one UNVALIDATED pair at 1280x800 both themes; pass = wording matches register exactly.
**Files to touch**: `docs/qa/evidence/AJ-E808/` (register), E2 epic (badge consumption), `docs/research/` (per-Provider notes), test fixtures beside adapters.
**Research basis**: pass2/02 §10 matrix; deep/09 handover test plan; decision-log D-04/D-11; SPEC §7 tiers.
**Handover note**: This is the task earlier reports kept deferring as "needs live dogfood". It is now a named, owned workstream; do not let feature work mark it implied-done.

### AJ-E809 Beta dogfood programme | Status: IN-PROGRESS (programme kit and report tooling evidenced; the four-week cohort is the maintainer's) | Priority P1 | Effort M | Depends: AJ-E807, AJ-E808
**Goal**: Recruit and run beta users (including Vibe Kanban/Crystal refugees) through scripted real workflows with recorded outcomes.
**User story**: As a maintainer, I want weekly evidence that real developers complete the Switch -> See -> Clean loop, so beta exit is based on behaviour not downloads.
**Requirements**:
1. Cohorts SHALL cover at least 3 personas from deep/07 (multi-subscription solo, parallel power user, consultant) with >=5 active users for 4 weeks before beta-exit review.
2. Scripted tasks SHALL include quota-wall switch, switch-back after reset, zombie cleanup, cross-Provider labelled-beta switch, and fleet join; completion, time, errors and verbatim friction notes recorded per run.
3. Success thresholds SHALL be: >=80% task completion unaided, A->B->A continuity judged successful by the user in >=80% of runs, zero false cleanup kills, median switch completion <2 min.
4. Findings SHALL be filed as tasks with persona + evidence links within 48 h; `[inferred]` proposals (pass2/07 W5/W6/W11) SHALL NOT be built until dogfood confirms demand.
5. Privacy: no credentials or unredacted transcripts collected; consent and redaction checklist per AJ-E801.
**UI/UX reasoning**: NN-g discount usability: small-n repeated task runs find the friction that analytics cannot; verbatim notes preserve the user's words for copy decisions.
**Performance budget**: Session <45 min per user per week; analysis <2 h per week; tooling is docs + existing evidence store only.
**Quality gates**: Beta-exit review (AJ-E807) cannot pass without this programme's 4-week report.
**Evidence/validation proof**: Weekly reports + run sheets in `docs/qa/evidence/AJ-E809/`; pass = thresholds measured and reported, including failures, with filed follow-up tasks linked.
**Visual testing**: With consent, capture participant screens at switch and cleanup moments (1280x800 typical); pass = captures redacted, labelled by task not by person.
**Files to touch**: `docs/qa/evidence/AJ-E809/`, `docs/plan/RUNBOOK.md` (dogfood cadence), deep/07 personas (validation annotations only).
**Research basis**: deep/07 validation plan; pass2/07 §13 falsification; pass2/12 dogfood programme; decision-log D-04.
**Handover note**: Personas are composites, not interview data; this programme is where they earn or lose their claims. Update persona files only from recorded evidence.

### AJ-E810 External research evidence standard | Status: DONE-EVIDENCED | Priority P1 | Effort S | Depends: AJ-E801
**Goal**: Set the proof bar for external claims (Provider APIs/SDKs, competitor facts) so research tasks produce reusable, checkable evidence.
**User story**: As an agent picking up a research task cold, I want a standard for what counts as proven so I do not re-derive or over-claim.
**Requirements**:
1. Every external claim SHALL carry: primary source URL, access date, quoted/paraphrased evidence, and a confidence label (Verified-primary / Verified-secondary / Negative-evidence / Inferred); negative-evidence SHALL never be worded as vendor denial.
2. Billing/renewal-date research (E6) SHALL test each Provider's sanctioned API/SDK/docs live where possible; "no API found" requires a documented search log (queries, sources checked) stored as evidence.
3. Competitor or API claims older than 90 days SHALL be marked stale and re-verified before use in a gate or marketing copy.
4. Secrets SHALL never be used to test an API; sacrificial accounts only, with maintainer approval recorded.
**UI/UX reasoning**: Applies honest-fields (D-06) to research: unknown stays unknown in every downstream document and UI string.
**Performance budget**: Standard adds <15 min per research task; re-verification sweep <1 h per release.
**Quality gates**: Gate reviews reject claims lacking confidence labels; stale claims block marketing use.
**Evidence/validation proof**: This file's first application (E6 billing research log) stored under `docs/qa/evidence/AJ-E810/`; pass = log complete per Provider with labels.
**Visual testing**: None; render this epic's register at 100-col, pass = labels and links readable, no table >4 columns.
**Files to touch**: `docs/tasks/E6-quota-cost-and-billing-research.md` (consumption), `docs/research/` (logs), `docs/qa/evidence/AJ-E810/`.
**Research basis**: decision-log D-12 research mandate; second-pass appendix unresolved items (negative-evidence caveats); pass2/06 search-log precedent.
**Handover note**: If a live API test needs a paid account action, stop and record it as a maintainer action; never improvise with a real user account.

### AJ-E811 Full-sweep visual check (D-21) | Status: DONE-EVIDENCED (claude-opus, 2026-10-19) | Priority P1 | Effort S | Depends: AJ-E802, AJ-E803
**Goal**: Give the maintainer a second visual check that covers the whole gallery, to run when a screen is first built or rebuilt and on demand, beside the per-PR core check.
**User story**: As the maintainer, I want to see every gallery state a change touched, base against head, without the repository carrying a baseline for each of the ≈ 860 states.
**Requirements**:
1. The full sweep SHALL render the whole gallery at the base of a change (its merge-base with the base branch by default) and at its head in the pinned Playwright container the core gate uses, and diff each state pairwise; no stored baselines.
2. The report SHALL list every changed state with base, head and diff images, the states only one side captured, and any gallery test that failed on either side. A state that renders differently twice on the same commit SHALL be listed as unstable, apart from the changed states, never silently dropped.
3. It SHALL run locally (`just visual-sweep`, `scripts/visual_gate.sh --full-sweep`) and in CI by `workflow_dispatch` for a pull request or branch; it SHALL NOT be a required check, and the core `visual` check SHALL stay as it is.
4. QUALITY.md SHALL say when to use which mode.
**Quality gates**: Base = head reports 0 changed states (unstable ones listed apart); a deliberate small change in a scratch commit shows up as changed, locally and in CI. `just verify`, `pnpm --dir ui build` and the core visual suite green.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E811/` — the noise run, the scratch-change reports (local and CI) and their triptychs.
**Files to touch**: `scripts/visual_sweep.sh`, `scripts/visual_sweep_diff.mjs`, `scripts/visual_gate.sh` (`--full-sweep` hand-off), `justfile`, `.github/workflows/visual-sweep.yml`, `docs/plan/QUALITY.md`, `docs/internal/MAINTAINER-STEPS.md`, `CONTRIBUTING.md`.
**Handover note**: The sweep reports, it does not block; an unexpected changed state is a regression to fix or a missing core baseline to add, never a reason to stop running the core check.

### AJ-E812 Idle CPU: the web content's and GPU's brief spikes traced | Status: DONE (2026-11-16; evidence docs/qa/evidence/AJ-E812/manifest.md) | Priority P1 | Effort M | Depends: AJ-E805
**Goal**: Find what makes the web content and GPU process jump to 3–8 % of a core for part of a minute while nothing changes on screen, and stop it at its cause.
**User story**: As someone who leaves AI Juggler open all day, I want it to stay quiet minute after minute, not most minutes.
**Requirements**:
1. The spikes SHALL be reproduced on the AJ-E805 lab (PD3 plus the replica, ten working sessions, window shown), in both a 0.4.4 and a current build, and their cause found from what the web content and the app do in that minute (no debugger attached; see AJ-E805's method).
2. The cause SHALL be fixed where it is, with a test that fails without the fix; no interval raised and no reading dropped to hide it.
3. The AJ-E805 median bar SHALL still hold, and the share of 60 s readings over 2 % SHALL be reported before and after.
**Quality gates**: Five kept 60 s runs, shown with ten working, none over 3 %; the median under 2 %.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E805/idle-0.4.6.md` — the cause, the fix and the readings (0.4.5 round 5 kept two of five over 3 %: 3.75 and 7.53).
**Files to touch**: found by the trace.
**Handover note**: Found in 0.4.5's round 5 (AJ-E805); both builds showed them under load, so they predate the one-reader work.

### AJ-E813 Home draws again only when what it shows changes, not on every This Mac reading | Status: DONE (2026-11-16; evidence docs/qa/evidence/AJ-E813/manifest.md) | Priority P1 | Effort S | Depends: AJ-E805
**Goal**: Home reads only the machine's summary level from This Mac's 5 s reading, but redraws all of itself on each one.
**User story**: As someone with Home open, I want it to cost nothing while nothing on it changes.
**Requirements**:
1. Home SHALL subscribe to This Mac's summary level through a memoised selector (or a subscription to that value alone), as the rail rows do since AJ-E805 round 4.
2. A render-count test SHALL show Home not redrawing on a reading whose level is unchanged, and redrawing once when it changes; it SHALL fail on the old code.
**Quality gates**: The test, tsc, vitest; the AJ-E805 bar holds.
**Evidence/validation proof**: the test, and its failing run on the old code, named in the commit.
**Files to touch**: `ui/src/screens/Home.tsx` (inside its size budget), `ui/src/lib/machine.ts`.
**Handover note**: Round 5 wrote such a selector and reverted it once the bar was met; this makes it a task, not a margin.

### AJ-E814 Idle CPU measured with the window fully covered | Status: DONE (2026-11-16; evidence docs/qa/evidence/AJ-E814/manifest.md) | Priority P2 | Effort S | Depends: AJ-E805
**Goal**: Measure AI Juggler's idle cost when its window is shown but fully covered by other windows, the state WebKit treats as hidden.
**User story**: As someone whose AI Juggler sits behind an editor, I want it to cost what a hidden window costs.
**Requirements**:
1. The covered state SHALL be made on a lab without activating any app the user is using (a lab-owned covering window, never a keystroke to another app), and checked by the window server's uncovered share.
2. Five kept 60 s runs, ten working, SHALL be reported beside shown and hidden.
**Quality gates**: The covered median under the shown median; any gap explained.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E805/idle-0.4.6.md`.
**Files to touch**: the measurement tools only, unless a cause is found.
**Handover note**: 0.4.5's rounds couldn't cover the window without activating another app (`open -j` left it 100 % uncovered).

### AJ-E815 The relation counts' speed test measures the work, not the clock | Status: DONE-EVIDENCED (2026-11-15) | Priority P1 | Effort S | Depends: AJ-E3102
**Goal**: `ten_thousand_sessions_count_cold_within_a_second_and_cached_within_5_ms` (`crates/juggler-app/tests/relations.rs`) gates on wall-clock bars of 5 ms; under load it fails with nothing wrong. Make it prove the cache works by what it does, and move the timing out of the gate.
**User story**: As a maintainer, I want a red test to mean a real regression, never a busy Mac or a loaded CI runner.
**Requirements**:
1. The cached counts SHALL be shown cached by work done: no rebuild across all 540 counts and the one `counts_many` ask (`state.relations.builds()` unchanged), and no session row read for them (a rows-read counter, or a fake store that counts its reads); a change SHALL still rebuild only the stale part (`builds() + 1`, as now).
2. The cold rebuild of 10 000 sessions SHALL keep only a generous bound (at least 10× its unloaded time), or none, with its work checked the same way.
3. The timings SHALL go to a separate benchmark that is not a gate (`cargo bench` or an ignored test run by name), printing the same `[perf]` lines and the old 1 s / 5 ms budgets beside them.
4. Every other gate test asserting an elapsed time under 50 ms SHALL be listed in the commit and changed the same way, or kept with its reason.
**Quality gates**: The test passes under a CPU load of several busy cores (a bounded, self-cleaning load generator; `pgrep -x yes` is 0 afterwards), and fails when the cache is bypassed (a scratch change that rebuilds on every count).
**Evidence/validation proof**: the loaded run and the failing scratch run, named in the commit.
**Files to touch**: `crates/juggler-app/tests/relations.rs`, the relations cache's counters (`crates/juggler-app/src/features/relations/`) if a rows-read counter is missing, a bench target.
**Handover note**: 0.4.5's light preflight on b694d08e3 failed it once at a load average of 20–29 (the slowest of 540 cached counts 97 ms against 5 ms; the cold rebuild 561 ms against 1 s); the same test passed three times alone right after. Done 2026-11-15: the gate checks `relations.builds()` (540 cached counts and one ask build nothing; the cold build exactly the two parts, bound 10 s); `relation_counts_timings` is the ignored benchmark; the bridge's 50 ms test gates the median (slowest < 500 ms); the terminal echo's median-of-best-round bar kept. Evidence: `docs/qa/evidence/AJ-E815/manifest.md`.

### AJ-E816 Local Playwright runs match CI: the local-only failures | Status: TODO | Priority P2 | Effort M | Depends: AJ-E805
**Goal**: The a11y, overload and tasks specs fail on this Mac and pass on GitHub's Linux CI (run on 83f700ed6). Find each cause and either fix it or pin the difference in the Playwright config, so a local run means what CI means.
**User story**: As a maintainer, I want a red local run to mean a real regression, so I don't re-run or doubt every gallery check I do on this Mac.
**Requirements**:
1. The 2026-11-15 local run (`nice -n 15 npx playwright test` on `a11y.spec.ts`, `overload-gallery.spec.ts`, `tasks-gallery.spec.ts`; 135 passed, 13 failed across both themes, 11 in the first run) SHALL be re-run on a quiet tree and each failure explained. Failures seen:
   - `a11y.spec.ts:238` "tiers — account toggles" (dark, light): `getByTestId('account-tier-toggles')` resolves but stays hidden for 5 s after the profile row opens. [Inferred] the profile page is not open or its toggles sit in a collapsed section; a stale build or the tree being edited during the run.
   - `a11y.spec.ts:2236` "recovery code sheet" (dark): timeout waiting for the Settings sidebar's Advanced button. [Inferred] the same slow or half-built page.
   - `overload-gallery.spec.ts:144` "the banner above a session" (1280 and 1024, both themes) and `:155` "busy processor, the Claude app" (both themes): timeout clicking the session row "Fake Desk app Working" in the instance board. [Inferred] a time-of-day or locale difference in the row's title (a local run showed "Session started yesterday…" where CI shows the fixture title), or the board not listing the session.
   - `tasks-gallery.spec.ts:197` "a pool's tasks" (dark): `getByTestId('rail')` not found on load. [Inferred] the dev server was mid-rebuild.
   - `tasks-gallery.spec.ts:248` "start a session for a task" (dark, light) and `:312` "keyboard: a held change answered with 1": timeout picking the profile `Deep work · Claude Code · Work Max` in the picker. [Inferred] the picker lists profiles in a different order or shows a different label from the fixture, from a local cache or fixture state.
2. Each cause SHALL be named by evidence (the error context, a trace, the fixture's clock and locale), not inferred; the specs that depend on today's date SHALL freeze the clock.
3. The Playwright config SHALL pin timezone, locale, colour scheme and the font set (or the specs SHALL not depend on them), and a local run SHALL start from a fresh build and an empty browser state.
**Quality gates**: The three specs pass locally on a quiet tree and in CI; the gallery images stay unchanged after a local run (`git status` clean for `docs/qa/evidence/_gallery`).
**Evidence/validation proof**: the local run's line report and the CI run's, named in the commit.
**Files to touch**: `ui/playwright.config.ts`, `ui/tests/visual/fixtures.ts`, the three specs only where they read the clock.
**Handover note**: The 2026-11-15 run happened while other sessions were editing `ui/src` in the same tree, so some failures may come from half-edited code, not from the Mac; a run in a clean worktree decides it. The run also rewrote 35 gallery images under `74-overload` and `95-tasks` (restored, never committed).

### AJ-E817 Gate tests measure the work, not the clock: the other wall-clock bounds | Status: IN-PROGRESS (R1 and R2 done 2026-11-16 on release/0.5; R3's list left) | Priority P1 | Effort M | Depends: AJ-E805
**Goal**: AJ-E815's class beyond the relation counts: a gate test that asserts an elapsed time fails on a busy Mac or a loaded runner with nothing wrong. Each one holds the work instead (visits, rows, rebuilds, reads counted) and its timing moves to `just load-gate` or an ignored test that prints a `[perf]` line.
**User story**: As a maintainer, I want a red preflight to mean a real regression, never a busy machine.
**Requirements**:
1. DONE: `tokens_per_min_100k_events_under_budget` (`crates/juggler-core/tests/quality_signals.rs`, 5 ms at 100k events; 8.29 ms under load in the preflight on 4da5fffd2, passing on a quiet rerun) is replaced by `tokens_per_min_visits_each_event_once`: `signals::tokens_per_min` takes any `IntoIterator` of events with no `Clone` bound (a second pass does not compile), and a counting iterator shows exactly n + 1 pulls at 10k and 100k events (10× the events, exactly 10× the work) with exact bars and sums. The timing is the ignored `tokens_per_min_100k_events_timing` (median of 5, the 5 ms budget printed beside it), run by `just load-gate`.
2. DONE: `ui/src/components/palette/palette-timing.test.ts` (the p95 ≤ 48 ms keystroke bound flaked) holds the work everywhere (every keystroke's groups at most `CAP` rows on the 750-object fixture, which overflows the cap) and asserts the 150 ms open / 48 ms p95 margins only under `AJ_LOAD_GATE=1`, run by `just load-gate`.
3. Each remaining gate test with a wall-clock performance bound SHALL be changed the same way, or kept with its reason written beside it. Found 2026-11-16 by a scan of `elapsed()`/`Instant`/`performance.now()` asserts (liveness deadlines of 2 s and more that only catch a hang, and `#[ignore]`d or release-only ones, left out):
   - Rust, tight (≤ 100 ms): `juggler-agentbridge/tests/bridge.rs` `calls_answer_in_under_50_ms`; `juggler-adapter/src/siblings.rs` `listing_the_most_profiles_takes_under_50_ms`; `juggler-adapters/tests/inference.rs` and `juggler-core/src/recommendation.rs` `two_hundred_candidates_within_budget` (50 / 100 ms); `juggler-core/src/storage/messages.rs` `a_thousand_messages_page_quickly` and `storage/tasks.rs` `a_thousand_tasks_list_quickly` (100 ms); `juggler-core/tests/pools_resolver.rs` (40 ms debug); `juggler-stats/src/tests.rs` `a_week_of_counters_flushes_in_under_5_ms` and `cycle_tests.rs` `assembly_is_fast` (50 ms); `juggler-handover/src/sync.rs` `two_thousand_line_files_diff_inside_the_budget` (100 ms CPU); `juggler-floor/src/kit.rs` `building_every_kit_is_quick` and `scene/tests.rs` (50 / 10 ms × scale); `juggler-app/src/features/floor/tests.rs` (2 ms × scale), `features/feed/tests.rs` (50 ms), `features/sessions/read_model.rs` `session_info_join_p95_under_budget_at_50_instances` (20 ms); `juggler-supervisor/tests/machine.rs` `tick_cost_stays_inside_the_budget` (2 ms p95), `orphan.rs` `collector_targeted_tick_overhead_under_budget`, `reconciler.rs` (100 ms p95 tick); `juggler-link/tests/transport.rs` `mutual_tls_with_pinned_keys_connects_and_serves` (best of 3); `juggler-app/tests/`: `relations.rs` (AJ-E815), `load_budgets.rs`'s four unignored tests (cold start 2.5 s, terminal echo 50 ms, This Mac 200 ms, the two CPU-share monitors), `concurrent_launch.rs` (200 / 50 ms CPU), `fleet_sync.rs` (10 ms CPU p95), `page_open_off_main.rs` (16 ms blocked), `pool_open_budget.rs` (50 ms), `tasks.rs` `two_hundred_tasks_list_fast_and_page` (100 ms), `triage_lifecycle.rs` (200 ms).
   - Rust, looser (≥ 300 ms): `juggler-app/tests/`: `project_sync.rs` `listing_stays_inside_its_budget` (300 ms CPU), `messages.rs` (500 / 500 / 200 ms), `session_lifecycle.rs` (1 s, 500 ms), `fleet_switch.rs` (500 ms), `paged_lists.rs` (six at 1 s), `conversations.rs` `the_list_answers_at_once_while_a_pass_is_reading` (1 s), `identity_guard.rs` (1 s, best of the launches), `switch_staging.rs` (5 s); `juggler-core/tests/pools_v45.rs` (1 s).
   - Release-build only (not in the debug gate): `juggler-core/tests/quota_windows.rs` (100 ms), `quota_forecast.rs` (500 ms).
   - vitest: `ui/src/components/sorting.test.tsx` (16 ms CPU), `ui/src/screens/home.test.tsx` (300 ms CPU), `ui/src/components/session-page-timing.test.tsx` (150 ms), `ui/src/components/privacy-card.test.tsx` (200 ms median).
**Quality gates**: each changed test passes under a bounded, self-cleaning CPU load (`pgrep -x yes` is 0 afterwards) and fails on a scratch change that does the work twice; `just load-gate` prints every moved timing.
**Evidence/validation proof**: the commits name each test changed and its scratch failure.
**Files to touch**: the tests above; a work counter in the code under test only where none exists; `justfile` (`load-gate`).
**Handover note**: AJ-E815 stays the relation counts' task; the brief's rule (2026-11-16, the coordinating session): no wall-clock bounds in gates. Many of the Rust tests already take the best of several runs or scale the bound in debug builds; that narrows the flake but does not remove it.


### AJ-E818 A live validation route for switches through another service (the `+service` pairs) | Status: PLANNED (0.5) | Priority P2 | Effort M | Depends: AJ-E808, AJ-E1601
Since D-127/D-128 (0.4.6), a switch is offered only when every fidelity area is decided for the current versions. The register's `+service` pairs (a tool running through another service, AJ-E1601: OpenCode through OpenCode Go and the like) are hard-coded `ci_green: false`, so they can never validate. They're hidden; Settings › Switching › Beta is their only door, in plain words.
- R1: a lab route for them. A service-routed lab account in a separate lab profile (existing accounts, never spare ones). The maintainer signs in during one sitting, with the page on screen; the agent drives everything else, every launch through lab_env.sh, verified by ps.
- R2: the AJ-E808 harness (`just switch-lab`) runs each `+service` pair in all 8 areas on the current versions, with file-history included. Record live cells with versions and evidence, replacing the hard-coded `ci_green: false` per pair only on a recorded run.
- R3: a validated pair is offered by default with no Beta tag; an unvalidated one stays behind Beta. The gate watch (scripts/gate_watch.py) lists them when due.
- Done when each `+service` pair the product offers is validated live or stays Beta-only by an explicit, logged choice.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: nothing newer validates a `+service` pair (the register hard-codes `ci_green: false`); the maintainer's answer to Q2 decides a live check or Beta-only by a logged choice.

### AJ-E819 The lab-Mac compatibility run: the adapters' suite on the installed tool versions (D-128 point 2) | Status: IN-PROGRESS (2026-12-03, the 0.5.5 builder C, Opus: R1–R4 built and passing on this Mac: `scripts/qa/compat_run.sh` ran every installed tool's adapter suites (792 tests) and the move's shape check on the aij-test profile, all pass, the record moved; a changed-shape fixture fails, files the bug and drafts the compat entry; left for the sign-in sitting: the switch routes once one is due (none today) and a shape check on a freshly made profile; `docs/qa/evidence/AJ-E819/manifest.md`) | Priority P1 | Effort M | Depends: AJ-E808, AJ-E2022
**Goal**: When a tool updates, one run on the lab Mac says whether AI Juggler still reads and switches it correctly, and posts the result where the update was noticed.
**User story**: As the maintainer, I get one issue per tool update with "parsers pass, shapes match, switch routes pass" or the failing line, so a patch is a queue item, not a surprise.
**UI**: no (repo tooling: a lab-Mac run and its posted result)
**Requirements**:
1. One run (`scripts/qa/compat_run.sh`, its lifetime bounded and cleaned up after) SHALL start from what `scripts/gate_watch.py` reports: each installed tool whose version differs from the one in the last recorded compat run. For each, it runs:
   - that adapter's fixture suites;
   - the shape checks, against fixtures made fresh from a lab-profile session of the installed version;
   - the AJ-E808 switch routes that `gate_watch.py` lists as due, recording decided cells as AJ-E808 already does.
2. It SHALL post one comment on the matching `tool-update` issue (`scripts/tool_versions.py`'s title for that tool and version): "parsers pass, shapes match, switch routes pass", or each failing line. With no issue yet, the result stays in the evidence folder; it never opens a second issue.
3. A failure SHALL be recorded as a bug against the tool and version. With AJ-E2022's compat section, it SHALL draft the entry that hides only the failing option. The draft is published only through the Publish config workflow after review, never by the run itself.
4. Lab profiles only: every launch through `lab_env.sh`, verified by `ps`, and read-only on real accounts. It runs when the lab Mac is quiet; no new timer or daemon.
**Rewritten 2026-11-30 (the 0.5.4 task fit, verified by the coordinator)**: Half of it exists: the daily watcher (`scripts/tool_versions.py`, `.github/workflows/tool-versions.yml`'s `tool-update` issues from each adapter's `release_feed`), the gate watch (`scripts/gate_watch.py`: `version_probes`, due register cells, `compat/shape-mismatches.json`) and the run-time shape checks. What is left is the one run that uses them and reports on the watcher's issue, with no second watcher or scheduler. AJ-E2022's compat section and Publish config workflow are built, so R3's draft goes through that workflow.
**UI/UX reasoning**: n/a (repo tooling).
**Performance budget**: runs off-hours; bounded lifetime and cleaned up after.
**Quality gates**: a selftest with a fixture that changes shape and fails; the run's output kept as evidence.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E819/manifest.md`, R1 to R4.
**Visual testing**: n/a.
**Files to touch**: `scripts/qa/`, `scripts/gate_watch.py`, `.github/workflows/`.
**Research basis**: D-128 point 2; D-127.
**Handover note**: AJ-E818 is the sibling for the `+service` pairs. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): REWRITTEN, see the note above.

### AJ-E820 The qa scenario tests read an injected process table, never this Mac's | Status: DONE (2026-12-11, release/0.5.9; evidence docs/qa/evidence/AJ-E820/manifest.md) | Priority P1 | Effort M | Depends: AJ-E3307, AJ-E2407
**Goal**: A scenario test's verdict depends only on its scenario, never on whatever else runs on the Mac (or runner) that runs it.
**User story**: As the maintainer, a red qa_scenario test means the product broke, not that another project's process grew to 11 GB while the gate ran.
**UI**: no (test harness)
**Requirements**:
1. The `qa_scenario_seed` tests (and every test that builds an `AppState` and ticks `features::processes`) SHALL read the process table from a source the test supplies: the scenario's own spawned processes plus any rows it seeds (an outsized idle process outside every session, a stray, a reused pid), never the real `ps` of the machine.
2. The seam SHALL be a test-only constructor or feature (no switch in a shipped build), reaching the supervisor's table (`publish_table`, crate-private today and republished from the real table on every tick) and the machine sampler's limits.
3. PD4's stopped-leftover test SHALL seed an outsized idle process outside every session and still see exactly its one leftover counted and listed (0.5.8 proved the arithmetic at the model level, `outsized_tests.rs`, and filtered the count; the seeded row proves it end to end).
4. A guard SHALL fail a scenario test that reads the real table (for example, a sentinel row the injected table carries and the real one never does).
**Why (2026-12-10, 0.5.8's RC preflight)**: `pd4s_stopped_leftover_leaves_every_count_at_the_next_tick` failed with (2, 2) for (1, 1): the graph read this Mac's table, and another project's idle 11 GB process, outside any session, is outsized, so it counted as one more to clean up (0.5.6 finding 6). 0.5.8 fixed the test's count (4164fcf1d) and pinned the invariant in `outsized_tests.rs`; a test that changes with what else runs is a gate that lies, so the harness is fixed here.
**UI/UX reasoning**: n/a (test harness).
**Performance budget**: no slower than today's scenario suite.
**Quality gates**: the guard of R4 in the suite; the full suite passes with a large process running beside it.
**Evidence/validation proof**: the scenario suite's run with a seeded outsized row and the guard's failing selftest.
**Visual testing**: n/a.
**Files to touch**: `crates/juggler-app/tests/qa_scenario_seed.rs`, `crates/juggler-supervisor/src/supervisor.rs`, `crates/juggler-app/src/features/processes/mod.rs`, test support.
**Research basis**: the 0.5.8 RC preflight; AJ-E2407 (the reconciler's table); 0.5.6 finding 6 (outsized).

### AJ-E821 The walkers' window captures never raise a system dialog on the maintainer's screen | Status: DONE (2026-12-11, release/0.5.9; evidence docs/qa/evidence/AJ-E821/manifest.md; the watched live capture runs at the next walk) | Priority P1 | Effort S | Depends: AJ-E3514, AJ-E3013, AJ-E1547
**Goal**: A walk that captures AI Juggler's (or the Claude app's) window leaves no system dialog behind: the only dialogs on screen are the ones the walk is there to see.
**User story**: As the maintainer, a walk on my Mac never leaves me a privacy prompt that our own tooling caused and that I have to work out and answer.
**UI**: no (QA tooling)
**Requirements**:
1. `scripts/qa/floor_drive` and `scripts/qa/app_drive` SHALL capture a window through a route that raises no prompt on the maintainer's Mac, the one the earlier walks used without one, found and named first. If no such route exists, the walk's brief SHALL say so before it starts, naming the dialog and who answers it, and the walk SHALL capture nothing until the maintainer has answered.
2. Every walker's capture SHALL be checked first against the on-screen system dialogs, and a dialog that appears in the same second as a capture SHALL be reported as the tool's own, never left unexplained.
3. The walkers' docs (`docs/qa/claude-app-drive.md`, the Floor walk's) SHALL say which route captures, and what it needs from the Mac.
**Why (2026-12-10, 0.5.8's upgrade-path walk)**: the first `floor_drive main shot` (it runs `/usr/sbin/screencapture` under the Claude app) raised "“Claude” is requesting to bypass the system private window picker and directly access your screen and audio." in the same second. It stayed on the maintainer's screen, beside the walk's own AI Juggler Dev alert, both left for the maintainer to answer.
**UI/UX reasoning**: n/a (QA tooling); the rule it serves is PAT-OSP: no system dialog we cause appears unannounced, our tools included.
**Performance budget**: a capture no slower than today's (about 200 ms).
**Quality gates**: a walk run on the Mac with a window watcher (window ids) shows no new UserNotificationCenter or SecurityAgent window from a capture.
**Evidence/validation proof**: the watcher's log of a capture-only run.
**Visual testing**: n/a.
**Files to touch**: `scripts/qa/floor_drive.swift`, `scripts/qa/app_drive.swift`, their docs.
**Research basis**: the 0.5.8 dialog log (`docs/qa/evidence/os-prompts/0.5.8.md`, row 3's note); macOS's screen-capture consent for a process that captures through `screencapture`.
**Handover note**: logged by the coordinator's call on 2026-12-10; 0.5.8 has the count filter and the model-level test only.

### AJ-E822 History's first page costs a page, and its test measures that against a full read in the same run | Status: DONE (2026-12-11, release/0.5.9; evidence docs/qa/evidence/AJ-E822/manifest.md) | Priority P1 | Effort S | Depends: AJ-E817
**Goal**: A page of History reads about a page's worth, and the test that guards it fails for a slow query, never for a busy Mac.
**User story**: As someone with years of sessions, History's first page opens at once, however many sessions I've kept; as the maintainer, a red paged-lists test means the query regressed.
**UI**: no (query and test)
**Requirements**:
1. Root-cause first (a suspected bug): `EXPLAIN QUERY PLAN` the paged sessions query (`sessions_page_impl`, its default order: open first, then newest) on the 10 000-session fixture, and check the index on its sort key. If it scans and sorts the whole set before taking the page, fix the query or the index so the first page reads about a page.
2. `paged_lists::sessions_come_a_page_at_a_time_in_a_stable_order` SHALL time the first page against a full read (`session_infos_snapshot`) in the same run and assert a ratio (the page well under the full read), in place of today's fixed 1 s cap that a busy Mac breaks; the reason goes beside it (AJ-E817 R3).
3. Its other paged tests get the same check where they carry a clock bound.
**Why (2026-12-10, 0.5.8's light preflight on 24663d9a2)**: the test failed with "first page took 1.166687292s" while another session linked at about 390 % CPU (the fixture took 38 s, about 8 s normally; alone it passed in 8.7 s). The same run's numbers point further: the first page (1.17 s) took longer than reading every session at once (1.03 s), where a page should be far cheaper. History has read this way since before 0.5.8, so it did not hold the release.
**UI/UX reasoning**: n/a (query and test); History's first page is a prime surface (instant and paged).
**Performance budget**: the first page at most a small fraction of the full read on the fixture (the ratio fixed from the root cause's numbers).
**Quality gates**: the ratio assert; the plan uses the index (no temp B-tree for the order).
**Evidence/validation proof**: the query plan before and after, and the test's [perf] lines quiet and loaded.
**Visual testing**: n/a.
**Files to touch**: `crates/juggler-app/tests/paged_lists.rs`, the sessions read model's paged query, the schema's index if needed.
**Research basis**: the 0.5.8 preflight log; AJ-E817 (gate tests measure the work, not the clock); the paged lists of the 0.1.5 review (`paged_lists.rs`).

### AJ-E823 Test hooks that switch a privacy gate never ship callable | Status: DONE (2026-12-11, release/0.5.9; evidence docs/qa/evidence/AJ-E823/manifest.md) | Priority P1 | Effort S | Depends: AJ-E1547
**Goal**: A release build holds no callable switch that changes what the OS-prompt gate holds or reads.
**User story**: As the maintainer, the gate that keeps macOS's dialogs explained can't be turned off by any code path in a shipped build, only in tests.
**UI**: no (build hygiene)
**Requirements**:
1. `juggler_platform::os_prompt::set_mounts_for_tests` and its static (`MOUNTS_FOR_TESTS`) SHALL compile only under `#[cfg(any(test, feature = "test-support"))]`, a new `test-support` feature of juggler-platform (it has no `[features]` today).
2. juggler-app SHALL turn that feature on in `[dev-dependencies]` only (its unit tests call the hook across crates, which `cfg(test)` alone can't reach); the workspace resolver 2 keeps it out of release builds, checked by building the release app and finding no `set_mounts_for_tests` symbol.
3. The same scan SHALL cover the gate's other test-only hooks (anything named `*_for_tests`, `#[doc(hidden)]` setters in `os_prompt`), each gated the same way or kept with its reason written beside it.
**Why (2026-12-10, the review of 266b4766b)**: the hook and the static it sets are public and ungated; no production code calls them, but a test hook that switches a privacy gate shouldn't ship callable.
**UI/UX reasoning**: n/a.
**Quality gates**: the release build without the symbol; `cargo test` and the guard test unchanged.
**Evidence/validation proof**: the symbol check's output.
**Visual testing**: n/a.
**Files to touch**: `crates/juggler-platform/Cargo.toml`, `crates/juggler-platform/src/os_prompt/mod.rs`, `crates/juggler-app/Cargo.toml`.
**Research basis**: the 0.5.8 CI batch (266b4766b) and its review.

### AJ-E824 Dependabot #276's four held-back UI packages, as a round of their own | Status: PLANNED (0.5.9) | Priority P2 | Effort M | Depends: AJ-E2007
**Goal**: The UI's tooling is current: the four packages that 0.5.8 left out of Dependabot #276 come in, each with what it needs.
**User story**: As the maintainer, the dependency PRs I close as superseded leave nothing behind untracked, and our lint and test tools stay supported.
**UI**: no (dependencies)
**Requirements**:
1. `@playwright/test` 1.64.1 → 1.65.1 SHALL come with a new pinned visual-gate image (by digest) built for it, every baseline compared clean or re-taken with notes, and a11y unchanged.
2. `@tauri-apps/api` ^2.12.4 → ^2.13 SHALL move only together with the tauri 2.13 crates (one change, the two sides on the same minor).
3. `oxlint` 1.89.0 → 1.95 and `oxlint-tsgolint` 7.0.2005 → 7.0.2009 SHALL land with their ~120 new findings fixed, or each rule left off with its reason written in the config.
   *Amended 2026-12-11 (Opus, measured):* 1.95 found 188 more, not 120. 33 of the 34 TypeScript ones (`no-unnecessary-type-assertion`, `no-meaningless-void-operator`) are fixed; the 34th, `void sessionHandover;` in `ui/src/shell/pages.tsx`, keeps a dead command's wrapper imported (the `session_handover` command has had no caller since the E205 switch flow), and taking that command out reaches its capability and trust tests, so it is baselined and its removal is a follow-up. The other 154 are React Compiler rules that were already on under 1.89, with baselines (`refs` 59, `set-state-in-effect` 54, `exhaustive-effect-dependencies` 33, `purity` 25 …): 1.95 detects more of them in unchanged code. Turning them off would drop guards we have, so they stay on, and `ui/lint-baseline.json` takes 1.95's counts for those rules once (new code still can't add any; the debt may only shrink). Paying that debt down is its own item.
4. Each goes through the supply-chain checks the 0.5.8 round used (lock integrity matching Dependabot's, the delta reviewed); downloads only with the maintainer's yes, per the standing rule.
**Found on the way (2026-12-11):**
- The 1.65 image's Node 26 ships no corepack, so every container job now starts the release's own pnpm through `scripts/ci/container_pnpm.sh`: from the gates' volume locally (offline), from npm on CI (checked against `packageManager`'s sha512).
- `@playwright/test` is pinned exactly (`1.65.1`): a caret took 1.65.2, which the image doesn't carry.
- tauri 2.13 moves to gtk-rs 0.19, so `rfd` goes 0.16 → 0.18 and tauri-plugin-dialog 2.8 → 2.9, with about 40 more crates (the maintainer's yes, 2026-12-11; cargo's exact list in the commit).
- The resolve took 54 crates; the maintainer's second yes ("Yes let's do it all") covered all of them, with cargo-deny, cargo-vet, the full Rust tests and a hand check of the dialogs in place of per-crate asks. cargo-deny: soup3's binding-generator scripts named in `deny.toml` (no build script runs them), and RUSTSEC-2024-0370's ignore dropped (gtk-rs 0.19 no longer pulls proc-macro-error). cargo-vet: 65 exemptions moved to their new versions, nine no longer used removed (599 → 593), and source-diff audits for cargo_metadata 0.19.2 → 0.23.1, cfg-expr 0.15.8 → 0.20.11, cssparser 0.37.0 → 0.38.0 and the new objc2-uniform-type-identifiers 0.3.2.
- Under this Mac's load (averages 15–17 from other work) the visual gate's slow tests time out on the old 1.64.1 image as well as the new one: a control run of the same eight tests failed 7 of 8 on both, so those failures are the machine's, not the image's.
**Why (2026-12-11, closing #276)**: 0.5.8's fd17eca73 took 11 of #276's 15 packages and left these four out on purpose (new gate image, tauri's minor, the new findings); #276 was closed as superseded in part, so this item keeps them tracked.
**UI/UX reasoning**: n/a.
**Quality gates**: the visual and a11y gates on the new image, lint clean, `pnpm` lock integrity, the Rust tests for the tauri move.
**Evidence/validation proof**: the gate runs and the lint counts before and after.
**Visual testing**: the full visual gate on the new image.
**Files to touch**: `ui/package.json`, `ui/pnpm-lock.yaml`, the visual gate's image pin, `Cargo.toml`/`Cargo.lock` for tauri, the oxlint config.
**Research basis**: fd17eca73's message; Dependabot #276.

### AJ-E825 A busy runner can't fail a release at the disk image's last step: `hdiutil convert` retried on "Resource temporarily unavailable" | Status: DONE (2026-12-11, release/0.5.9; evidence docs/qa/evidence/AJ-E825/manifest.md) | Priority P1 | Effort S | Depends: AJ-E2028
**Goal**: A release or Nightly never fails on a transient disk-image error after Apple has already accepted the notarization.
**User story**: As the maintainer, a Nightly I dispatch publishes on its first try unless something is really wrong; I don't re-run jobs for a busy runner.
**UI**: no (release tooling)
**Requirements**:
1. `scripts/sign_macos.sh`'s `hdi convert` (the read-write image to UDZO) SHALL retry up to 3 tries in all, a few seconds apart, when hdiutil fails with "Resource temporarily unavailable" (EAGAIN) in its stderr, whatever its exit code (it was 1).
2. Only that message is added: exit 1 with any other stderr still stops at once with the full report, as AJ-E2028 rules (retry only what a real run's log proves); the comment beside `hdi_transient` SHALL name this run as the proof.
3. Each retry prints its try and hdiutil's first stderr line, as the existing retries do; the last failure prints the full report.
4. A unit check (a fake `hdiutil` on PATH that fails once with that message, then succeeds; and one that fails with another message) proves both paths without a runner.
**Why (2026-12-11, 0.5.8's Nightly run 48699963471)**: "sign nightly" failed after notarization was Accepted: `hdiutil convert … rw.dmg -format UDZO` exited 1 with "convert failed - Resource temporarily unavailable"; a re-run of the failed job (attempt 2) was needed.
**UI/UX reasoning**: n/a.
**Quality gates**: the fake-hdiutil check; shellcheck on the script.
**Evidence/validation proof**: the check's output; the next Nightly's sign log.
**Visual testing**: n/a.
**Files to touch**: `scripts/sign_macos.sh`, its test.
**Research basis**: run 48699963471 attempt 1's log (job "build / sign nightly"); AJ-E2028's retry rule.

### AJ-E826 A test shard never runs on a cut-short archive: the nextest archive checked, and fetched again, before the tests | Status: DONE (2026-12-14, release/0.5.10; the archive checked against the build's digest, fetched again up to 3 tries; evidence docs/qa/evidence/AJ-E826/manifest.md) | Priority P2 | Effort S | Depends: AJ-E825
**Goal**: A CI test shard fails only for a test, never because its copy of the build's test archive arrived incomplete.
**User story**: As the maintainer, a red test shard means a test failed; I never re-run shards because a download was cut short.
**UI**: no (CI tooling)
**Requirements**:
1. Each `tests (n/6)` job SHALL check the downloaded `nextest.tar.zst` before nextest reads it: its sha256 against the digest the upload reported (the artifact's own), or at least `zstd -t` over the whole file.
2. On a failed check it SHALL fetch the artifact again, up to 3 tries in all, printing each try's size and digest; the last failure stops with "the test archive arrived incomplete" and both digests, never a nextest extraction error.
3. Only that check and its retry are added: a nextest failure after a good archive still fails the shard at once.
4. A script check (a truncated archive, then a good one) proves both paths without a runner.
**Why (2026-12-13, PR 293's run 49150131866 on dbdbd5bc1)**: tests (3/6), (5/6) and (6/6) exited 96 with "error extracting archive … incomplete frame". The download step said success after 32 s but never printed its "SHA256 digest of downloaded artifact" and "completed" lines. The same artifact (same id, size 2,596,520,778 and digest) extracted cleanly in shards 1, 2 and 4, all of whose 1,124 tests passed.
**UI/UX reasoning**: n/a.
**Quality gates**: the script check; actionlint and shellcheck on what changes.
**Evidence/validation proof**: the check's output; a CI run's log showing the archive's checked digest in every shard.
**Visual testing**: n/a.
**Files to touch**: `.github/workflows/ci.yml` (the tests job's download step), a small script under `scripts/` with its check.
**Research basis**: run 49150131866's shard logs (jobs 151198421488, 151198421517, 151198421539 against 151198421447); AJ-E825's retry-only-the-proven rule.


### AJ-E827 The alerts tick never holds the storage lock for a second: the readings are read first, the machines stepped after | Status: DONE (2026-12-14, release/0.5.10; moved from 0.5.11: everything known ships in 0.5.10; reads in holds of ≤13 ms, the machines stepped and the displays worked out with the lock let go; evidence docs/qa/evidence/AJ-E827/manifest.md) | Priority P2 | Effort S | Depends: AJ-E611
**Goal**: The quota alerts' tick takes the storage lock only for short reads and one write, so the window, Bot and every other tick never wait behind it.
**User story**: As someone with many Accounts, nothing in AI Juggler stalls for a second or two every time the alerts are stepped.
**UI**: no (a background tick; what it changes is that nothing waits)
**Requirements**:
1. `step_alerts` (`crates/juggler-app/src/features/alerts/mod.rs`, the lock taken at line 178) SHALL read what it needs under the lock (the accounts, the alert machines and digest blobs, each Account's newest readings), let it go, and step every machine and build the readings without it; then take the lock once more to write the machines and the digest back. No quota display or reading is computed while the lock is held.
2. A step that finds a newer write in between (another tick) SHALL keep the newer blob, never write back an older one.
3. With the maintainer's shape (13 Accounts: seven Claude, Codex, Grok, Kimi Code, Muse, OpenCode and Z Code, with months of readings), the lock SHALL be held under 50 ms per tick, measured by a test that times the hold, and the tick's results SHALL equal today's on the same data (alerts stepped, digest, readings).
4. The log's slow-lock line (the one that named this site in 0.5.8 and 0.5.10) no longer names it on that data.
**Why (2026-12-14, from the coordinator)**: the alerts tick holds the storage lock for 1 to 2 s at `alerts/mod.rs:178`, seen in 0.5.8 too; every other reader waits behind it meanwhile.
**UI/UX reasoning**: n/a (no visible change, beyond nothing waiting).
**Quality gates**: the timing test (R3) and the existing alerts tests unchanged; clippy, the Linux target too.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E827/manifest.md`: the hold before and after on the shape, and a log of a day on the installed Nightly without the slow-lock line for this site.
