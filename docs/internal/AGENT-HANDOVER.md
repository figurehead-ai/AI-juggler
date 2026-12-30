# Agent Handover — Read This First, Trust Nothing Else From Memory

> Written for an agent (or human) arriving with zero context: after a
> compaction, a context loss, or a team change. If chat history and
> this file disagree, this file and the decision log win.

## 30-minute cold start

1. Read [README.md](../tasks/README.md) in this directory (5 min).
2. Read [../review/decision-log.md](../review/decision-log.md)
   D-01..D-18 (10 min). These are settled with the maintainer. Do not
   re-ask, re-litigate or "improve" them; a change requires a new
   recorded decision with maintainer approval.
   For anything about Bot or AI, read
   [How we make Bot better](../design/bot-strategy.md) (D-203, D-204) before
   the task: it wins over older Bot pages.
3. Skim [TASK-CATALOG.md](../tasks/TASK-CATALOG.md); note the epic of your task.
4. Read your task in full, then read every source it cites under
   **Research basis** (repo files at cited lines, pass2/deep sections).
5. Check current repo state yourself (`git status`, the cited code)
   before believing any "already done" claim — including claims in the
   research reports, which describe the repo as of 2026-10-12/13.

## Current state snapshot (verify, do not trust blindly)

Updated 2026-10-18. Re-verify with `git log --oneline -20` and
`grep -h "^### AJ-" docs/tasks/E*.md | grep -c "DONE-EVIDENCED"`.

- **Repository:** public, `figurehead-ai/AI-juggler` (MIT). It started
  from a clean snapshot on 2026-10-18; issue/PR numbers in older docs
  refer to the pre-public development repository. **Everything here is
  public** — never commit personal data (real account names, e-mails,
  home paths, hostnames, real-desktop screenshots, tokens) or server
  internals of figurehead.ai (see CONTRIBUTING.md).
- Decision log: D-01..D-18. D-16 dual themes, D-17 screen-capture
  shim, D-18 optional Figurehead account (two paths; ADR-0014).
- Stage 2 (implementation) is approved and running.
- Progress: 111/123 DONE-EVIDENCED — E1, E2, E3, E4, E5, E6, E9
  complete; E7 10/11 (all but the AJ-E710 gate); E8 4/10 (AJ-E801/E802/E806/E810 done; AJ-E803/E804/E805/E807/E808/E809 have every automated part evidenced and wait on the maintainer: E803 a decision on comparing the full gallery against its 100 MB / 5 min budgets, E804 the per-release VoiceOver pass, E805 release-app cold start and 10 live Instances on the reference Mac, E807 signing the gates, E808 live register cells on real binaries, E809 the four-week cohort); E10 7/11 (AJ-E1001..E1005, AJ-E1007, AJ-E1009; AJ-E1006/E1008 instruments ready, awaiting the cohort; AJ-E1010 built, awaiting the maintainer's signing setup and first signed build; AJ-E1011 stays P2 until dogfood shows pack-sharing demand, per its handover note); E12 7/7 (complete); E11 8/9, AJ-E1107 in progress — the setting, scrubbing, limits and the next-launch question are done; sending waits for the reporting service and a notarized build (AJ-E1106: the guardrail suite, every promise mapped to a test; AJ-E1109: personal stats sync; AJ-E1105: the consent step and Settings ▸ Privacy; AJ-E1103: every metric wired or marked not-yet, with a coverage gate; AJ-E1101: D-19, ADR-0015, schema; AJ-E1102: the juggler-stats crate and the `stats` feature; AJ-E1104: the weekly cycle — assembly, sampling, config, upload, backoff; AJ-E1108: the puzzle solver and user agent).
- Execution order from here: the AJ-E710 gate write-up → E10 →
  AJ-E1204/E1205/E1206/E1207 → usage statistics (E11, its own decision
  D-19 / ADR-0015) → E8 tail.
- CI: 5 required checks (`verify`, `ui`, `build-macos`, `build-linux`,
  `build-windows`) under a `main` ruleset (PR required, squash only,
  linear history). The org allows only GitHub-owned or verified
  actions pinned to full SHAs.
- Gates: `just verify`, `pnpm --dir ui test`, `pnpm --dir ui build`,
  and the full Playwright suite for UI changes (696 tests after AJ-E711).
  Local macOS gotchas: cargo needs the Swift shim RUSTFLAGS (see
  CONTRIBUTING.md); the `ports` test binds :5173 and :8000, so stop
  any dev server on those ports before `just verify`.
- Live-machine facts: imported copies of the maintainer's real
  profiles live in the app data dir; originals under other managers'
  roots and `~/.claude` are NEVER touched. Operational tests that read
  the real machine are `#[ignore]`d and name-agnostic.

## Non-negotiable invariants (product + process)

Product (from the original brief, still in force):
- Never automate or read vendor credentials; metadata-only detection,
  vendor's own login in an embedded terminal.
- Automation is passive (monitor/alert/suggest); state-changing
  actions are explicit clicks — with exactly two recorded amendments:
  D-08 cleanup Clean-safe per-Account opt-in, and D-14 pack handling
  per the user's remembered choice. No other exceptions exist.
- Zero writes outside managed directories; pre-existing installs are
  never modified; imports are byte-copies, manifest-verified.
- No traffic proxying/MITM; spawn unmodified real CLIs; all local
  (Fleet: user's own machines only, E7 security model).

Process (this task system):
- No task is DONE without its evidence stored under
  `docs/qa/evidence/<task-id>/` and passing at its stated threshold,
  including its visual-testing artifacts.
- Quality gates are never weakened, skipped or re-thresholded
  silently; that is itself a recorded quality decision (AJ-E806).
- External claims carry confidence labels (Verified-primary /
  Verified-secondary / Negative-evidence / Inferred); negative
  evidence is never worded as a vendor denial (AJ-E810).
- `[inferred]` features (AJ-E1006, AJ-E1008) are falsified by dogfood
  evidence before any build; a recorded REJECTED is a success.

## How to claim and work a task

1. Set its status to `IN-PROGRESS (your-id, YYYY-MM-DD)` in its epic
   file, in your first commit.
2. Work only within its **Files to touch** unless the task is wrong;
   if wrong, fix the task text first (same PR, explained) rather than
   silently expanding scope.
3. Respect every `Depends:` edge; if a dependency is incomplete, mark
   yourself `BLOCKED (reason, AJ-ID)` instead of building on sand.
4. Run the gates the task names (`just verify`, `cargo test
   --workspace`, `pnpm --dir ui build`, visual/a11y suites as they
   land). A red gate is a finding, not an obstacle to route around.
   BATCH them (maintainer directive 2026-10-13, reinforced
   2026-10-15): affected suites only while iterating; and PUSH/CI
   are batched too — MULTIPLE tasks (or a whole phase) per push,
   ONE full chunked pass + ONE PR + ONE CI watch per batch, never
   per task, never per fix. See IMPLEMENTATION-AGENT-PROMPT.md §5
   "Test batching strategy" (level b). If you are about to push and
   the previous push was < a full task ago, STOP — you are
   violating the directive.
5. Store evidence as you go (AJ-E801 manifest), including failures;
   a failed run with analysis beats a curated green one.
6. Flip to `DONE-EVIDENCED` only with evidence links in the same PR.

## Compaction / context-loss recovery

- Your memory of "what we decided" is not evidence. Re-read the
  decision log and this file; check `git log` and task statuses for
  what actually landed.
- If you find a task IN-PROGRESS with no recent commit, treat it as
  unclaimed: read its epic handover note, verify repo state, then
  either claim it fresh or return it to TODO with a note.
- Half-finished documents: the reports in `docs/review/` are frozen
  evidence; corrections belong in new files that cite them, never in
  silent edits (decision log and pass2 §5.2 rule).
- When in doubt about a settled point, grep the decision log first,
  the SPEC second, chat last.

## Traps that have already bitten this project

- Quota-first framing (corrected by D-01): do not re-centre quota.
- One-way "handover" thinking (D-03/D-05): switching is a loop with
  switch-back; copy-back is prohibited.
- Instances/Sessions collapse in shipped UI: Instance is the
  occurrence, Session the conversation inside it (D-02, AJ-E104).
- "Profile" meaning account (other tools' usage): here it is Launch
  settings only (D-10).
- Always-withhold pack redaction was recommended in pass2 and
  superseded by D-14 (user's remembered choice). Check the decision
  log before copying any pass2 "recommended default".
- Fleet deferral in pass2 roadmap superseded by D-13 (launch).
- Scale numbers in early reports are estimates, not measurements;
  AJ-E805 exists to replace them. Never quote them as results.
- Live handover fidelity is unproven on real binaries; AJ-E808 owns
  the truth. Stub/fake results never promote a fidelity badge.
- Credential byte-copy on import contradicts SPEC §8 wording; it is
  an open Phase-0 decision (E9), not a settled fact either way.
- Never touch live user data: `~/.claude`, other managers' profile
  roots, or the running app's state directories. Sacrificial/fixture
  projects only for live-binary validation.

## Open items that are research gates, not decisions

- Provider billing/renewal APIs: unknown until AJ-E601-E605/E909
  record per-Provider proof (D-12). Default product behaviour until
  then: user-entered, optional, never inferred.
- Codex/ZCode/Gemini switch fidelity: UNVALIDATED until AJ-E808.
- Persona claims: composites until AJ-E809 dogfood validates them.

## Who can change what

- Maintainer: decisions (decision log → Final), gate sign-offs,
  quality-gate weakenings, scope-stage approvals.
- Any agent: task execution within scope, evidence, task-text fixes
  with explanation, new follow-up tasks (new AJ IDs, never renumber).
