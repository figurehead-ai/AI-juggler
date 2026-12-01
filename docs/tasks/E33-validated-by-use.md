# E33 — 0.4 validated by use: every combination, every real use case

> Source: the maintainer, 2026-10-30, approving the 0.4 designs (D-62):
> "it will be very important to validate and test every combination of
> those options … not just in automated way, but from user workflow
> perspective. Real example use cases of how user would use it, this
> needs to be part of your plan for 0.4."
>
> The process is [`docs/qa/0.4-validation-plan.md`](../qa/0.4-validation-plan.md).
> This epic builds its tools and runs it. Every build task in E30, E31
> and E32 names its scenarios and isn't done until they pass; the
> scenarios are walked again, together, on the release candidate.
>
> **Order.** AJ-E3301 comes first, since the build tasks need its
> reference model and scenario files from the start. AJ-E3302 to
> AJ-E3305 run alongside their epics. AJ-E3306 is the last thing before
> 0.4 ships.

> The Floor (E35) joined 0.4 on 2026-11-04 (D-68): its gates (AJ-E3513)
> and walks (AJ-E3514) are part of this validation; see the plan's
> "The Floor" section.

### AJ-E3301 The validation kit: scenario files, the reference model, the pairwise generator, timing and the walk sheet | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P0 | Effort L | Depends: —
**Goal**: One scenario drives the exhaustive tests, the oracle check, the scripted journey and the hand walk, so they can't drift apart.
**User story**: As the person walking P1, the sheet I fill in has the same steps and expectations the automation checked.
**Requirements**:
1. Scenario files (`docs/qa/scenarios/*.toml`) SHALL state the setup and each step's expected outcome.
2. `scripts/qa/pool_oracle.py` SHALL be written from D-62 and the research, not the Rust, with a `--selftest`; it emits L1's expected tables and checks L2's harness output.
3. `scripts/qa/pairwise.py` SHALL make deterministic all-pairs matrices with a coverage report; the matrices are checked in.
4. Click-to-feedback and click-to-done SHALL be recorded per step (0.3.2's IPC timing plus performance marks).
5. A walk sheet template and a lab setup script SHALL build each scenario's state in the throwaway HOME and tear it down (sessions stopped, processes reaped, no stray windows).
6. The replica SHALL gain pools, Watched sessions, several Apps per Account and a closed Claude app profile.
**UI/UX reasoning**: n/a.
**Performance budget**: L1's tables run in < 2 s.
**Quality gates**: the oracle's selftest in `just verify`; never pointed at a real HOME for writes.
**Evidence/validation proof**: the kit's own tests; one scenario (P1) run through all four layers as the proof.
**Visual testing**: n/a.
**Files to touch**: `docs/qa/scenarios/` (new), `scripts/qa/pool_oracle.py`, `scripts/qa/pairwise.py` (new), `crates/juggler-app/tests/qa_real_readonly.rs`, `docs/qa/0.4-walks/` (new).
**Research basis**: `scripts/qa/real_truth.py`, `replica_fixture.py`, AJ-E1529.
**Handover note**: 2026-11-04, built: 32 scenario files (`docs/qa/scenarios/`, P1–P11, A1–A10, K1–K4, N1–N5, X1–X2, 91 steps; `scripts/qa/scenario.py` reads them on Python 3.9 too, checks them, makes each walk sheet and the lab's seed); the all-pairs arrays (`scripts/qa/pairwise.py`, IPOG with no randomness: wizard 70 rows, canvas 42, pages 52, New session 18, each with a coverage report naming the row for every pair; `check` fails when stale or a pair is uncovered); the lab (`scripts/qa/lab_scenario.sh setup|open|teardown`: the replica HOME, the scenario seeded into AI Juggler Dev's data folder there by `tests/qa_scenario_seed.rs`, which refuses any folder that isn't a lab's; teardown stops what has files open under the lab and removes it); step timing (`ui/src/lib/walk-timing.ts`: click to feedback and to done, opt-in, `window.__AIJ_WALK__`); the replica gains two Claude folders on one sign-in and three Claude app profiles on disk (one run by `live`). `just qa-kit` runs in `verify-static`. P3 set up and torn down end to end in about 2 s, the seed checked in its database. Left: the proof run of P1 through all four layers — its live steps need a Claude sign-in in the lab (the parked acme-east sign-in) and Codex.


### AJ-E3302 Account and App validated | Status: DONE-EVIDENCED (2026-11-07, release/0.4.1: L1 grouping 27 000 cases against the reference model, L2 on the replica, L3 pairs, A1–A10 and N1–N5 walked with none under 4; `docs/qa/evidence/AJ-E3302/manifest.md`) | Priority P0 | Effort M | Depends: AJ-E3301, AJ-E3207
**Goal**: A1–A10 and N1–N5 pass by hand and in their layers.
**User story**: As the maintainer, I read a sheet per scenario with what was seen, how fast, and its score.
**Requirements**:
1. L1 grouping and migration tables; L2 on the replica; L3 pairs; L4 walks of A1–A10 and N1–N5 in the Dev edition app.
2. Every finding fixed and its scenario re-walked from the start.
**UI/UX reasoning**: test by hand, scored.
**Performance budget**: as each task states.
**Quality gates**: nothing under 4.
**Evidence/validation proof**: `docs/qa/0.4-walks/A*.md`, `N*.md`.
**Visual testing**: captures in each sheet, both themes.
**Files to touch**: `docs/qa/0.4-walks/`.
**Research basis**: the validation plan §5.
**Handover note**: —

### AJ-E3303 Links validated | Status: DONE-EVIDENCED (2026-11-07, release/0.4.1: L2 page counts 36 of 36 on the replica, L3 52 of 52 rows, K1–K4 none under 4; `docs/qa/evidence/AJ-E3303/manifest.md`) | Priority P0 | Effort M | Depends: AJ-E3301, AJ-E3105
**Goal**: K1–K4 pass, with every count equal to the reference.
**User story**: As someone walking the chain from Home to a pool and back, every hop is one click and every count is right.
**Requirements**:
1. L2 counts on the replica for every page and tab; L3 all pairs; L4 walks of K1–K4.
2. 1 000+ ended sessions page without a stall; "N new" never jumps the list.
**UI/UX reasoning**: everything links.
**Performance budget**: ≤ 150 ms per hop from cache.
**Quality gates**: nothing under 4.
**Evidence/validation proof**: `docs/qa/0.4-walks/K*.md`.
**Visual testing**: in each sheet.
**Files to touch**: `docs/qa/0.4-walks/`.
**Research basis**: the validation plan §5.
**Handover note**: —

### AJ-E3304 Pools validated: the exhaustive tables, the pairs, and P1–P11 by hand | Status: IN-PROGRESS (L1: `crates/juggler-core/tests/pools_l1.rs` against `scripts/qa/pool_oracle.py`; L3 wizard: all 70 rows pass, and L3 canvas: all 42 rows pass, 2026-11-07 (`ui/tests/visual/l3-wizard.spec.ts`, `l3-canvas.spec.ts`, `docs/qa/evidence/l3/wizard.json`, `canvas.json`; the canvas walk found a group column covering the lead, fixed in 7dd49af7f); P3–P11 walked on 0.4.0. L2 on the replica: 316 sessions, 0 problems, 2026-11-07 (`just replica-pools`, `docs/qa/evidence/AJ-E3304/l2-replica-2026-11-07.md`; found Account members matching no one and Pools tabs listing every project's own pool, both fixed). P1 and P2 walked live in the 7b lab on 2026-11-07 (64b8cbab4, b69cac079), again on rc3f/rc3g (383253171, 7b63809a0) and in the 0.4.6 soak's one run (556c9550c). Left: P1–P11 once on the 0.5 release candidate (R3); status rewritten 2026-11-28: the real-home lab ruling it waited on came as ADR-0027's condition 7b, the Lab app, approved 2026-11-07) | Priority P0 | Effort L | Depends: AJ-E3301, AJ-E3009
**Goal**: Every pool rule is right in every combination, and every template's real use works end to end with real tools.
**User story**: As someone setting up a writer and a reviewer, a feature team or a sealed client project, it does what the wizard said, with real Claude Code and Codex sessions.
**Requirements**:
1. L1: membership (28 224), talk (9 216), Claude's channel (27) and migration tables agree with the reference model.
2. L2 on the replica; L3 wizard (~60 rows) and canvas (~40 rows) pairs plus the named risky triples.
3. L4: P1–P11 walked once on the 0.5 release candidate, in one batch with AJ-E3306 and AJ-E3307 (D-137), in the lab (ADR-0027 7b's Lab app; D-107's separate lab profiles for other tools), with real sessions messaging, holding, refusing and switching. The expectations follow the later rulings: a held message is approved in one press, "Allow and deliver", with "Allow, deliver later" second (D-139); the hop limit counts per chain, not per thread (D-140, P11); a desktop app's session is a full pool member through AI Juggler's connector (D-116). (rewritten 2026-11-28: retargeted from 0.4 to the 0.5 candidate; D-139, D-140, D-116)
**UI/UX reasoning**: pools from real use (D-61).
**Performance budget**: as AJ-E3004 and AJ-E3008 state.
**Quality gates**: nothing under 4; a lab "no" from AJ-E3002 shows as not enforced, never faked.
**Evidence/validation proof**: `docs/qa/0.4-walks/P*.md`; the coverage report.
**Visual testing**: in each sheet.
**Files to touch**: `docs/qa/0.4-walks/`, `docs/qa/scenarios/`.
**Research basis**: the validation plan §3 and §5.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: P1–P11 run once on the release candidate.

### AJ-E3305 Every 0.4 screen scored against the 14 principles | Status: DONE-EVIDENCED (2026-11-07, release/0.4.1; every family retaken, scored on the 14 lines and walked by hand, six lows fixed, five explained for the maintainer: `docs/qa/0.4-walks/design.md`, `docs/qa/evidence/AJ-E3305/manifest.md`) | Priority P1 | Effort M | Depends: AJ-E3301
**Goal**: Each new or changed screen is checked for design quality, not only that it's unchanged and accessible.
**User story**: As the maintainer, the screens I open are readable, with the common choice prominent and the rare folded.
**Requirements**:
1. A checklist per screen of the 14 principles, filled in with captures at 1024 and 1280 in both themes.
2. A critique beside each gallery family (D-57); every "no" is fixed or explained.
**UI/UX reasoning**: D-62 decision 22.
**Performance budget**: n/a.
**Quality gates**: no unchecked principle on a shipped screen.
**Evidence/validation proof**: `docs/qa/0.4-walks/design.md`.
**Visual testing**: the gallery.
**Files to touch**: `docs/qa/0.4-walks/design.md`.
**Research basis**: `docs/design/PRINCIPLES.md`.
**Handover note**: —

### AJ-E3306 The release candidate walked whole: every scenario again, a day in the life, the load | Status: TODO | Priority P0 | Effort L | Depends: AJ-E3302, AJ-E3303, AJ-E3304, AJ-E3305
**Goal**: 0.5, the first Stable (D-155), ships only after everything passes together on the built app. (rewritten 2026-11-28: retargeted from 0.4, D-155)
**User story**: As the maintainer starting 0.4, the things I'd do on day one already worked for someone else.
**Requirements**:
1. Every scenario (`docs/qa/scenarios/`, 0.5's included) walked again on the 0.5 release-candidate build (a built Dev-identity app, not `tauri dev`), in one run with AJ-E3304's P1–P11 and AJ-E3307's personas: one walk batch, one findings list, triaged once (D-137). (rewritten 2026-11-28: retargeted from 0.4 to the 0.5 candidate, D-155, D-137)
2. X1 (a day: holds, a switch, notices, mutes, a cache clear, a crash and a restart) and X2 (a 50-member pool, 1 000+ ended sessions). **Moved to 0.5.5 by D-166** (2026-11-30, large work); 0.5.4's release candidate walk is every other scenario.
3. A summary for the maintainer: what passed, what was fixed, what's known and why, in `docs/qa/0.5-walks/release-candidate.md` (0.4's `docs/qa/0.4-walks/release-candidate.md` is the template). (rewritten 2026-11-28: the 0.5 candidate's page)
**UI/UX reasoning**: everything flows together.
**Performance budget**: every budget in E30–E32 held on the built app.
**Quality gates**: nothing under 4; the full preflight.
**Evidence/validation proof**: `docs/qa/0.5-walks/release-candidate.md` (0.4's run: `docs/qa/0.4-walks/release-candidate.md`).
**Visual testing**: captures opened by eye before commit.
**Files to touch**: `docs/qa/0.5-walks/`.
**Research basis**: the validation plan §7–§8.
**Handover note**: The maintainer's findings after release go to 0.5.x (rewritten 2026-11-28: was 0.4.x; D-155 folds this task into 0.5). AJ-E3302, AJ-E3303 and AJ-E3305 are done; AJ-E3304 walks in the same batch. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the release candidate's walk (D-137, D-155).

### AJ-E3307 Persona-based validation: personas walk their day from first run, scored as users feel it | Status: IN-PROGRESS (the research and the protocol written, 2026-11-02; personas, walks and the report remain) | Priority P0 | Effort L | Depends: AJ-E3301
> Source: the maintainer, 2026-11-02 (0.4 stays whole and announcement ready): "a full Role based / persona based validation … this is a workflow, usability, value, feeling of UI/UX test … put yourself in the shoe of the user, not the developer … Everything needs to be evidence based, ranked, quality checked."

**Goal**: Before the announcement, 0.5 (the first Stable, D-155; rewritten 2026-11-28 from 0.4) is used the way its users would use it, from the very beginning, and judged the way they would judge it.
**User story**: As someone who just installed AI Juggler with three AI subscriptions, I can tell within minutes what it does for me, get my day's work done in it without asking anyone, and come away glad I installed it.
**Requirements**:
1. Personas built from evidence (the maintainer's own use, the personas and journeys in `docs/review/deep/07-personas-and-journeys.md`, the research), each with goals, context, skill, frustrations and daily triggers, and each one's typical day-to-day flows written down before any walk. The flows include 0.5's own: Home's feed and its away digest, Bot (set up, then ask), Watches and reminders, and Settings › AI › Models. (rewritten 2026-11-28: retargeted to the 0.5 candidate, with 0.5's flows)
2. A written protocol, research based (`docs/qa/persona-validation.md`), that guards against the tester knowing the product: the walk is done as a newcomer, from what the screen shows, never from the code or the docs; the expectation before each step is written down before the step.
3. Each persona walked from first run, flow by flow, by hand in the built app on the throwaway lab (never a real account's data changed), each step evidenced: the screen before and after, what was expected, what happened, the time taken.
4. Each step scored 1–5 on: it worked; it gave value; it was clear how to do it; how it felt. Each flow also scored on whether the persona's problem was solved. Every score has a one-line reason.
5. Findings ranked by severity and by how many personas and flows they touch. Any bug is fixed at once, then that step is walked again. Anything scored under 4 is reasoned about, a better design proposed, and brought to the maintainer before it's changed.
6. A report for the maintainer: personas, flows, the score table, the ranked findings with evidence, what was fixed, and what waits on a decision.
7. **See it work (0.4.6, the coordinating session's ruling, 2026-11-16):** on the release candidate, in the 7b lab with the Lab App (`docs/qa/0.4-walks/7b-live-claude.md`), a newcomer persona sets up a pool, starts one session, and sees the team respond: a message between members, a review of work, and a task taken. Its value scores 6/7 or better; if it lands below 6, the fix goes into 0.4.6 before the candidate ships. (AJ-E3011's done-gate judges the setup alone, as no session may start there.)
**UI/UX reasoning**: tests and gates prove it works; only a user's walk proves it's worth using and clear.
**Performance budget**: each step's time recorded; any wait over 1 s noted as a finding.
**Quality gates**: no flow under 4 on any measure without the maintainer's decision; every bug found fixed and re-walked.
**Evidence/validation proof**: `docs/qa/0.5-walks/personas/` for the 0.5 candidate's run (one page per persona, captures, the score table) and the report; 0.4's runs stay in `docs/qa/0.4-walks/personas/`.
**Visual testing**: every capture opened by eye; redacted with the fail-closed tool where it shows anything real.
**Files to touch**: `docs/qa/persona-validation.md`, `docs/qa/0.5-walks/personas/`.
**Research basis**: `docs/research/persona-validation.md` (usability methods adapted for an AI tester, and their known failure modes).
**Handover note**: Runs on each piece as it lands (the App and Account pages first), and whole on the 0.5 release candidate with AJ-E3306 and AJ-E3304, in one walk batch (D-137). Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: R1's Bot step (set up, then ask) is generic enough; the harness Bot's own newcomer flows are AJ-E3809's.

### AJ-E3308 Releases that don't stall | Status: DONE-EVIDENCED (2026-11-09: built with 0.4's release work, #198's follow-up and ADR-0025; the evidence gathered for 0.4.1's release check: `docs/qa/evidence/AJ-E3308/manifest.md`) | Priority P1 | Effort M | Depends: —

> Source: ROADMAP 0.4, "Releases that don't stall" (#198's follow-up; ADR-0025). The row named no task, so the release check couldn't prove it (the open-19 audit, 2026-11-09).

**Goal**: A release doesn't wait on slow or flaky gates: the local check is fast, the heavy gates run on GitHub's free runners, a release PR merges as a merge commit, and a test passes or fails on the code alone.
**Requirements**:
1. A fast local preflight: `just preflight` runs the static checks and the tests a change can affect; the old serial run stays as `just preflight-full`.
2. The heavy gates run on GitHub's free runners (ADR-0025): the test binaries built once and run in partitions, the visual and accessibility gates in their own jobs, the checks main's ruleset requires named the same.
3. A release PR is merged as a merge commit, pinned to the commit CI passed; main's ruleset allows it.
4. Deterministic tests: a test passes or fails on the code alone (QUALITY.md's determinism rule, `scripts/machine_state_lint.py`).
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3308/manifest.md`.
