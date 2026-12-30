# AI Juggler — Decision Log

> Status: **Final** — marked by the maintainer's instruction on
> 2026-10-13 ("Implement all as spec-ed out, I already approved those
> decisions with the other agent"), which also authorises Stage 1
> (documents) and the staged implementation that follows per D-15.
> Source evidence: `docs/review/AI-Juggler-Maximum-Depth-Report-and-Proposal.md`,
> `docs/review/AI-Juggler-Expected-Workflow-Second-Pass.md`, and
> `docs/internal/expected-workflow.md`.

## Settled decisions

### D-01 Product thesis centre — SETTLED
- Decision: Re-centre from quota-first to **Switch → See → Clean**.
  Unlimited reversible switching is the core promise; the right-hand
  inspector is the daily surface; verified process cleanup is the
  trust proof; quota is a trigger/input, not the headline.
- Consequences: success measured by time-to-first-switch, A→B→A
  continuity, and zero false cleanup kills, not dashboard views.
  Roadmap resequences accordingly (see Second Pass Part 08 §4).

### D-02 Terminology depth — SETTLED
- Decision: **Full rename, phased** to Providers / Accounts /
  Instances. UI first, then domain types with serialisation-compatible
  aliases, then docs. Provider = HarnessId, Account stays, Instance =
  SessionRecord + kind; Session retained only as the conversation
  inside an Instance; Profile demoted to launch-settings wording.
- Consequences: ADR-0008 required; code rename is phased, never
  big-bang; external tools' use of "profile = account" must never be
  imported into Juggler's meaning.

### D-03 Switching interaction — SETTLED
- Decision: **Hybrid**. Same-Provider switch with proven fidelity
  runs in one click with an undo window; cross-Provider,
  low-fidelity, or diverged switches open a brief wizard showing
  what will copy, translate, regenerate, or drop.
- Consequences: the daily quota-wall switch stays fast; lossy
  switches can never happen silently.
- *Amended 2026-10-27 (the maintainer, on the switch dialog: "Isn't
  the whole point of transferring to another account so that it is
  not the usual account? isn't this message pointless?"):* the target
  not being the project's usual account is no risk. It no longer
  opens the wizard and is never a warning; "usual account" stays only
  as a positive hint in the target list ("Used most here"). A
  compacted source is no risk either: a same-tool switch copies the
  whole session file and the target resumes it as the source tool
  would, and a replay reads every turn, newest first while they fit.
  The compaction reason, the compaction cap on fidelity and the
  "(compacted)" label are gone. The wizard's warnings are real,
  actionable risks only: little room left on the target, something
  that stays behind, a conflict, or a fresh start instead of a resume.

### D-04 Fidelity gate under beta — SETTLED
- Decision: **Ship all switching in beta immediately**, with an
  in-depth validation and research programme as a mandatory,
  parallel workstream (fixture matrix + live-binary dogfood per
  Provider pair). Beta status is the disclosure vehicle: fidelity
  state per pair must still be shown honestly (validated vs
  unvalidated), and no pair graduates out of beta labelling until
  its validation matrix passes.
- Consequences: no feature is held for proof, but validation debt
  is tracked as beta-exit criteria, not optional polish.

### D-05 Switch-back divergence — SETTLED
- Decision: **Resume original plus one delta**. The original
  Account's native session resumes; work done on the interim
  Account arrives as a single summarised delta turn with the
  portable context pack attached. Copy-back over the original
  session is prohibited; independent divergence is surfaced,
  never silently overwritten.
- Consequences: the original session stays canonical; lineage
  records the excursion as a Switch Graph cycle.

### D-06 Right Inspector scope — SETTLED
- Decision: **Full inspector, honest fields**. All six tabs
  (Overview, Usage, History, Quality/Performance, Processes,
  Actions) exist for every selection type (Session, Provider,
  Account, Instance, Project) from the start. A field appears
  only when actually measurable; otherwise it shows unavailable
  with the reason, never a dressed-up estimate.
- Consequences: the inspector is the stable daily home while
  data sources mature behind it.

### D-07 Quality definition — SETTLED
- Decision: **Measurable signals only**. Error/retry rate,
  stuck/waiting state, context-window use, tokens and cost per
  completed task where known, and process health, each labelled
  with its source. No composite quality score until dogfood data
  shows which signals predict a good session.
- Consequences: Quality/Performance tab ships in beta without an
  invented 0–100 score.

### D-08 Automatic cleanup scope — SETTLED
- Decision: **Notify-only default, Clean-safe opt-in per Account**.
  Juggler detects and verifies ownership and alerts; it kills
  automatically only for Accounts the user has opted in, only
  verified-owned processes, every kill audit-logged. This is a
  narrow, written amendment to the passive-automation invariant.
- Consequences: ADR-0010 must state the tier model; Tier wording
  in SPEC §5 changes only as this ruling allows.

### D-09 Positioning sentence — SETTLED
- Decision: **A as tagline + B as subtitle**. Tagline: "Start
  anywhere. Switch when you hit the wall. Never lose the thread —
  or leave a zombie behind." Subtitle: "One console for every
  Provider, Account, and Instance you juggle." Option C retired
  to SEO/docs metadata only.
- Consequences: "zombie" needs a plain-language glossary on first
  use in product copy.

### D-10 "Profile" wording — SETTLED
- Decision: **Demote to "Launch settings"**. Profile disappears
  as a rail noun; it lives only as per-Account launch settings
  inside the launch sheet. The word must never mean Account in
  Juggler copy (external tools' usage is explicitly not imported).
- Consequences: UI copy sweep in naming Phase A; ADR-0008 records
  the demotion.

### D-11 Cross-Provider launch claim — SETTLED
- Decision: **Labelled beta**. Cross-Provider switching is
  available immediately in beta; every such switch shows its
  fidelity badge and the wizard lists what will translate or
  drop. The claim is "available in beta", never "lossless".
- Consequences: consistent with D-04; marketing copy must carry
  the beta + fidelity qualifier.

### D-12 Subscription-expiry data source — SETTLED
- Decision: **User-entered, optional**. The user may add a
  renewal date per Account; the indicator warns as it approaches.
  With no date entered, expiry shows as unknown — never inferred
  or guessed.
- Mandatory research item (before assuming no source exists):
  in-depth investigation of whether any Provider APIs/SDKs expose
  billing/renewal dates (Claude, Codex/OpenAI, ZCode, Gemini and
  successors). Any source found must be sanctioned, read-only,
  and verified live before use; unproven sources stay "unknown".
- Consequences: expiry ships in beta on manual entry; automated
  population is a research-gated upgrade, not a promise.

### D-13 Fleet timing — SETTLED
- Decision: **Fleet ships immediately with the launch**,
  architected and built from the start so multi-machine support
  integrates cleanly rather than being retrofitted. This
  overrides the schema-only recommendation in Part 08 §5 D6.
- Consequences: Fleet is a Phase-0 architecture constraint, not
  a post-1.0 add-on. Local switching, inspector, spawn-ledger and
  cleanup designs must be fleet-shaped from day one (identity,
  sync/transport, remote process ownership, offline behaviour and
  security model all become beta-exit criteria). Scope and
  roadmap estimates must be re-planned around this; the local
  loop's safety gates still apply per machine.

### D-14 Pack redaction policy — SETTLED
- Decision: **Always the user's choice, remembered**. Secret
  handling in the portable context pack is governed by a user
  setting, never a hard-coded product default imposed on the
  user. The choice is remembered globally and can be overridden
  per Provider (global policy + per-Provider override).
- Consequences: the pack manifest must still list what was
  detected and how the active policy treated it, and the active
  policy for the destination Provider must be visible before a
  switch executes. First-run setup must ask the user to choose
  the global policy explicitly; per-Provider overrides live in
  Provider settings.

### D-15 Implementation scope contract — SETTLED
- Decision: **Stage 1, documents only**. This stage rewrites
  SPEC, PROPOSAL and EPICS from the settled decisions, drafts
  ADR-0008 to ADR-0012 plus a Fleet architecture ADR, and
  records the mandatory Provider billing-API research (D-12).
  No product code changes in this stage.
- Done means: the documents agree with each other and with this
  decision log, and the maintainer accepts them explicitly.
  Code implementation follows only under a separate approval;
  accepting this log alone does not authorise a build.
- Out of scope for Stage 1: product code, tests, runtime
  behaviour changes, releases, and any later implementation
  stage, each of which returns for its own approval.

### D-16 Dual theme — Light + Dark — SETTLED (2026-10-13)
- Decision: the system ships **two themes, Light and Dark**. Dark
  remains the default; `System` (follow the OS) is offered; the
  toggle lives in Settings and cycles with `⌘⇧L`. Both themes are
  first-class: every screen, state, chart, terminal colour, and
  accessibility affordance (contrast, focus rings, WCAG 1.4.1
  text+icon redundancy) must pass in both; the token layer
  (`ui/src/styles.css` custom properties) is the single source, with
  no hard-coded colours allowed anywhere.
- Consequences: AJ-E401 (shell read model/indicators) and AJ-E403
  (density/legend) gain explicit light-theme states in their visual
  testing (every state captured in BOTH themes); the a11y gate
  (AJ-E804) runs in both themes; screen 26 (Settings) gains the
  Appearance section. Wireframe convention recorded in
  `docs/wireframes/README.md`.

### D-17 Screen capture permitted — vendored, audited init shim — SETTLED (2026-10-13)

- Decision: the maintainer granted screen capture ("Yes I am giving
  you permission for screen capture", 2026-10-13), unblocking
  AJ-E415's real capture path. The `screencapturekit` binding requires
  one `unsafe { sc_initialize_core_graphics() }` call at first use to
  avoid a first-capture SIGSEGV (reproduced and logged at
  `docs/qa/evidence/AJ-E415/real-capture-crash.log`); the workspace
  law `unsafe_code = "forbid"` stays ABSOLUTE for every existing
  crate. The carve-out is a NEW, isolated crate
  (`crates/juggler-scap-init`) that deliberately does NOT inherit the
  workspace lint baseline (`[lints] workspace = true` omitted) and
  contains exactly ONE `unsafe` block calling the binding's own
  public FFI export behind a `Once` — audited line-by-line in this
  decision, documented in the crate root, and load-bearing for
  nothing else.
- Consequences: `ParkedSource` is deleted; macOS previews use the
  real `ScreenshotSource` (init via the shim); Screen Recording
  permission denials still surface honestly as the `denied` phase;
  non-macOS stays `unsupported`. Screen Recording TCC prompts are
  expected on first use (the `NSScreenCaptureUsageDescription`
  Info.plist key shipped with the parked subset). Any future `unsafe`
  request requires its own recorded decision.

### D-18 Optional Figurehead account: two paths (desktop / cloud) — SETTLED (2026-10-17)

- Decision, in the maintainer's words: "What we have to do is always
  offer two paths: some features are available only on desktop, some
  on cloud, and some in both. If a user wants things easily managed
  via cloud, then they select that and they agree to it. Those that
  don't just don't create the account or log in, but they might miss
  out on some features." · "AI Juggler will have an optional account.
  The original rule is stale and will be updated." · "Let's only
  launch with free features."
- What it means:
  1. **The desktop path is complete on its own.** With no account, AI
     Juggler does everything it does today, and nothing it already
     does ever moves behind an account. With no account it makes
     **zero** calls to figurehead.ai.
  2. **The cloud path is an explicit choice.** The user connects an
     account and sees exactly which cloud features will run and what
     each one sends; every data-sharing feature has its own toggle.
  3. **Content is end-to-end encrypted.** Backups (and, later, config
     and transcripts) are encrypted on the Mac; the server stores
     ciphertext it cannot read. Vendor credentials and logins never
     leave the Mac, whatever the setting.
  4. **The automation policy still holds.** The app prepares; the
     user executes. Cloud features never perform a state-changing
     action without a click; uploading data the user turned on is not
     a state change.
  5. **Every cloud feature launches free.** Paid options may be
     considered later. The app reads the account's plan and limits
     from the server and never hard-codes which features are free or
     paid; no payment code goes in the app, and the app stays MIT.
- Consequences: ADR-0014 records the architecture and partly
  supersedes ADR-0004's "cloud relay / vendor backend — rejected
  outright" (account-based discovery is allowed; a relay stays out of
  scope until a separate decision). The "no cloud, no account" rules
  in README, PROPOSAL, SECURITY and SPEC §1/§8/§11 are updated in the
  same change. Work lives in epic E12 (`docs/tasks/E12-optional-account.md`).

### D-19 Opt-in usage statistics — SETTLED (2026-10-18)

- Decision: the maintainer approved the usage-statistics specification
  on 2026-10-16 (abuse protection and personal sync added 2026-10-17).
  AI Juggler may learn which features people use, only if each person
  opts in, and never anything about their work.
- What it means:
  1. **Opt-in, three modes:** `off` (the default: nothing is counted or
     stored, and no request is made), `local` (count on this Mac and
     show it, never send) and `share` (also send one report a week).
  2. **Aggregated on the Mac.** Only weekly counters exist; raw events
     are never stored or sent.
  3. **One report per ISO week (UTC)**, uploaded 0–144 h after the week
     closes, retried with backoff. Only a week fully covered by `share`
     is ever sent.
  4. **No identifier.** A report's single-use random id only lets the
     server drop duplicates; two reports from one Mac can't be linked.
  5. **Sampling** comes from a static config file and needs no id
     (a local salt that is never sent).
  6. **A closed schema** (`stats/schema.v1.json`, identical to the
     server's copy) lists every metric and value; anything else is
     rejected. Generated Rust enums with no string fields make free text
     impossible to send.
  7. **Crash reports** have their own setting (`never` by default, `ask`,
     `always`) and are scrubbed on the Mac.
  8. **Overrides:** `DO_NOT_TRACK`, `AI_JUGGLER_STATS=off|local`, CI and
     debug builds never upload, and building without the `stats`
     feature leaves it out entirely.
  9. **Consent versioning:** a new *category* of data asks again; new
     metrics within a category are listed in the CHANGELOG and
     `docs/usage-stats.md`.
  10. **Personal stats sync** (signed in, linked Mac, its own checkbox):
      the weekly report goes to the member's account *instead of* the
      anonymous endpoint, never both.
  11. **Abuse protection without identity:** a strict schema with caps,
      and an adaptive proof of work that stays off unless the service is
      under attack.
  12. **Never collected:** prompts, transcripts, code, paths, project or
      Account names, machine or user names, setting values outside the
      enums, error text; nothing read from, derived from or hashed from
      vendor credential or identity files.
- Consequences: ADR-0015 records the architecture. SPEC §1/§8, SECURITY
  and README say the same. The word "telemetry" keeps its E7 meaning (the
  status sync between paired Macs); this feature is "usage statistics".
  Work lives in epic E11 (`docs/tasks/E11-usage-statistics.md`).

### D-20 Three release channels: nightly → beta → stable — SETTLED (2026-10-19)

- Decision: AI Juggler ships on three update channels, and every change
  travels nightly → beta → stable, automated wherever it can be.
  - **Nightly**: built automatically from `main`, no approval. Newest
    work, least tested.
  - **Beta**: a nightly build promoted with the maintainer's approval;
    newer features, less tested than stable.
  - **Stable** (the main release): a beta build promoted with the
    maintainer's approval; well-tested features only.
- Consequences: each channel has its own update feed, and the app lets
  the user choose which one it follows (Settings). A promotion moves an
  already-built, signed build forward; nothing is rebuilt between
  channels. The approval steps are GitHub environment approvals, so
  they are recorded. One version stream: a nightly build gets the next
  version (`MAJOR.MINOR` from `Cargo.toml`; the patch starts at 0 for a
  new `MAJOR.MINOR` and goes up by one per build, as Semantic Versioning
  has it) and keeps it on every channel. *Amended 2026-10-24:* the patch
  was the nightly's run number, which never resets, so the first 0.1
  build came out as 0.1.18; it now counts from the release tags
  (`scripts/release_version.py`). Promotion to **stable** also
  needs the version to have been on beta and the beta gate (AJ-E807) to
  be signed: the gate's criteria are the exit from beta. Installs follow
  Beta until the first stable release. Supersedes the single beta
  channel of AJ-E1010 and the `0.x.0-beta.N` versioning of SPEC §15.9.

### D-21 Two visual-check modes: full sweep and core — SETTLED (2026-10-19)

- Decision: the visual regression check has two modes, chosen per
  change. **Full sweep** compares every gallery state; it is used when a
  screen is first built or rebuilt, and on demand. **Core** compares
  the approved baselines of the core screens on every UI pull request
  (AJ-E803 as built).
- Consequences: the full sweep needs no stored baselines for the whole
  gallery: it renders the base and the head of the change in the same
  pinned container and reports every state that differs, so the
  repository doesn't carry hundreds of reference images. The core mode
  stays a required check.

### D-22 Maintainer rulings on the E8 gates — SETTLED (2026-10-19)

- **Accessibility gate time** (AJ-E804): the gate checks every gallery
  state and runs per release candidate, split across four jobs. Its
  measured 10 minutes is accepted; the budget becomes ≤ 15 minutes.
- **Orphan detection** (AJ-E805): the budget reads "< 10 s after the
  grace window". The 10 s grace (AJ-E410) stands, so a well-behaved
  helper never shows as left behind.
- **Usage-stats consent in first-run setup** (AJ-E1105): shown on the
  policy step with equal weight and nothing pre-selected, and not
  required. No answer keeps statistics off. Flow (a) keeps its
  ≤ 5-click budget.
- **Dependencies before launch**: nothing has shipped, so every
  dependency, major versions included, is brought current now rather
  than deferred.
- **Repository**: the pre-move public repository is archived with a
  pointer here; `visual` is a required check; secret scanning and push
  protection are on for this public repository.
- **Bundle id**: `ai.figurehead.juggler`. It is the product's identity,
  independent of the signing team (Vuxtra LLC's Developer ID today), so a
  future Figurehead Apple account changes only the signer. No App ID is
  registered; the app uses no Apple capabilities.

### D-23 Editions: AI Juggler, AI Juggler Nightly and AI Juggler Dev side by side — SETTLED (2026-10-19)

- **Ruling** (maintainer): one stable install for daily use and one
  nightly install for trying new builds, on the same Mac, while
  development and agents build and test independently.
- **Decision**: three editions that share nothing. Each has its own
  bundle id (`ai.figurehead.juggler`, `….nightly`, `….dev`), app name,
  data folder, Keychain items, Fleet port, single-instance lock and icon.
  The edition follows the bundle identifier; a debug build is always Dev,
  and any unexpected identifier is Dev too, so a stray build can only
  reach the Dev data folder.
- **Channels**: AI Juggler chooses Stable or Beta; AI Juggler Nightly
  follows nightly only; AI Juggler Dev never updates. D-20's one version
  stream stands: the nightly run builds both apps from one commit, and
  promotion still points beta and stable at that version's AI Juggler
  build, never rebuilding it.
- **Consequences**: AI Juggler keeps its existing folder, Keychain items
  and port (no migration). `just dev` and `just app` build AI Juggler Dev.
  Nightly signing and notarizing take about twice as long. Each edition
  keeps its own copies of Accounts, so both can be used for real work;
  they share only the subscription's usage and the default ⌥Space
  shortcut.

### D-24 Channel requirements: when a build may move to beta and stable — SETTLED (2026-10-19)

- **Ruling** (maintainer): who merges or deploys doesn't matter; what
  matters is the point at which each channel is ready. Nightly gets
  changes as they land, beta needs real usage testing, stable is a
  deliberate release.
- **Research**: Chrome (Canary daily with only automated testing; a
  milestone ships to Stable after about four weeks on Beta, then a
  staged rollout), Firefox (crash rate per channel; release criteria
  reviewed for stability, performance, security, functionality), VS
  Code (daily Insiders; an endgame week before each Stable), Rust (a
  six-week nightly → beta → stable train; beta regressions fixed on the
  main branch first).
- **Decision**, sized for one maintainer and a few testers:
  - **Nightly**: every new commit on `main`, required checks green,
    signed and notarized. No gate. *Amended 2026-10-27:* a scheduled
    nightly builds only when something that ships changed since the
    newest release tag (`scripts/release_ships.py`), so a docs- or
    tests-only day takes no version number (v0.1.5 and v0.1.7 were
    identical rebuilds); a run started by hand still builds.
  - **Beta**: the build was published 3+ days ago and has been used as AI
    Juggler Nightly for real work, and no issue labelled `blocker` is
    open; notes written; the accessibility gate passes.
  - **Stable**: 14+ days on beta (from the annotated `beta/vX.Y.Z` tag's
    date), no open `blocker`, the beta gate signed, a CHANGELOG section;
    and the maintainer chooses to release it.
  - **Blocker**: data loss, an Instance on the wrong account, stopping a
    process AI Juggler doesn't own, a crash at launch, a broken update or
    rollback.
- **Enforced** by `scripts/promotion_rules.py` (self-tested in CI) from
  `promote.yml`. A rule is overridden only with a written reason, kept in
  the channel tag.
- **Later**: a crash-free-sessions threshold for stable once crash reports
  have a service, and a short fixes-only freeze before a stable release
  (one version stream means a beta fix otherwise brings other changes).
- **Applied first to 0.0.4**: held until it meets the beta requirements.

### D-25 The UX vision: progressive by design; "session" on screen; first run in three steps — SETTLED (2026-10-19)

- **Ruling** (maintainer, after first real use of 0.0.4): the app showed
  everything it knew, everywhere, at once — nine top-level tabs, seven
  filters and a full status legend over an empty list, internal codes on
  screen, a first run that opened on a CLI check. It must be "smart
  progressive": what a multi-subscription vibe-coder needs at a glance,
  depth one step away or on request. Reviewed and approved as the canvas
  "AI Juggler UX vision" (vision + first run, OS access, Home, a session up
  close, an account hitting its limit).
- **Principles**: lead with "what needs me?"; runway always in view; calm
  until it matters (colour only for what needs you, every state also a
  shape); depth on request (summaries, then Details, then ⋯/Settings);
  plain words; an empty screen means "start here".
- **Structure**: top level Home, Accounts, History, Settings; Cleanup shows
  when there is something to clean, Fleet once a second Mac is paired;
  density moves to Settings › Appearance. One rail of projects with their
  sessions, those that need you first; search plus Needs you · Running ·
  All, the rest behind a Filter button; the legend behind "?". Home: Needs
  you, Runway, Running, Pick up where you left off. Runway lives on Home and
  in Accounts; a row shows quota only when it's low.
- **Wording**: the screen says **session** for a conversation running on an
  Account in a project (what the UI called an Instance). The domain model
  and code keep `Instance`/`Session`; only user-facing text changes.
- **First run**, when no Account exists: (1) what's already on this Mac —
  the CLI's config and Claude desktop profiles, grouped, preselected, one
  button to bring them in (copies; originals untouched); (2) sign in where
  needed; (3) OS access, then Home. The pack-secrets question moves from
  first run to the first switch, which already asks while no choice exists
  (D-14 unchanged: nothing is built before a choice).
- **OS access is per platform**: the backend lists what this OS needs, each
  with one line of why, live status, an Allow that opens the system prompt
  and a link to the settings pane (macOS: Accessibility, Screen Recording;
  Local Network only when Fleet is turned on). Another OS lists its own, or
  none — then the step is skipped. Anything skipped is asked for in
  context, once.
- **Consequences**: the existing wizard stays for Accounts › Add account
  until it is simplified in a later stage (done 2026-10-20, AJ-E1022: a
  fresh account and a folder import are first run's own steps, the
  wizard is retired; AJ-E1023: Add account asks which tool only when
  more than one is installed); screens are rebuilt in stages
  (first run; Home and rail; the session view, Accounts and the rest), each
  walked as a real journey before it merges.
- **Amendment (2026-10-20, E14 / AJ-E1402): AI tools AI Juggler didn't
  start get no rail rows.** The Claude desktop app's windows and `claude`
  in a terminal are measured read-only and shown in Home's **This Mac**
  (the heaviest three, plus "Also counted: N Claude tools not started by
  AI Juggler"). They count in its totals and are always labelled as not
  ours. They do not appear in the rail. Evidence: the reference Mac runs
  six Claude desktop windows. In a walk of the rail with a quiet "Also
  running" group of six such rows
  ([mock-up](../qa/evidence/AJ-E1402/req5-rail-mockup-1f0b5cd1.jpg)), they
  pushed the user's own sessions down. They looked openable but had nothing
  to open: no project, no conversation, no actions (D-08). And they repeated
  what This Mac already says. The rail stays "your projects and their
  sessions". A resource figure shows on a rail row only while that session
  is heavy (the same rule as low quota).
- **Amendment — Triage and Overview fold into Home** (2026-10-20,
  AJ-E1021; the maintainer's brief for stage 4 asked for the evidence):
  - *Evidence.* Triage's four groups were Home's Needs you and Running plus
    two extensions: parked sessions (which Home showed as "hit its limit",
    a decision already made) and ended-but-not-reviewed (Home's "Pick up
    where you left off", without the reviewed step). Its sort duplicated
    the rail's Sort (needs, quota risk, project). Overview repeated
    Running and Runway as cards, and two of its four cards were fixed
    values ("Machine OK", "Fleet 1"). Both sat under More, outside D-25's
    structure.
  - *Decision.* Home gains "Parked until a reset" (Resume once the reset is
    reached), lists what ended this week and isn't reviewed (three, then
    Show all; Mark reviewed takes one off), and keeps AJ-E1005's keyboard
    (J/K or arrows, Enter, A), named in one quiet line. The ledger-degraded
    banner moves to Home. Triage and Overview leave More (Usage, Fleet,
    Cleanup remain). AJ-E1005's requirements stand, met on Home; sorting
    is the rail's.
- **Amendment — no internal codes on screen; unbuilt actions wait**
  (2026-10-20, AJ-E1025):
  - *Evidence.* The session, account, project and tool views showed task
    and decision codes as text ("lands with AJ-E606+", "Switch Graph =
    E2", "audit-logged (D-08)"), raw ids ("claude-code", "quota_blocked"),
    "version: No data" chips, and a dozen disabled actions whose only
    reason was the task that would build them.
  - *Decision.* What the user reads names things in plain words; codes
    stay in comments, docs and tests (`scripts/terminology_lint.sh` fails
    on a task or decision code in JSX text, a visible attribute or a
    string). An action that isn't built yet isn't shown; one that exists
    but doesn't apply now stays disabled with its reason (AJ-E407 Req.4,
    amended). A row with nothing to show waits until it has data. The
    tool view (what's installed, its accounts' quota) opens from the tool
    chip in a session's or an account's header.

### D-26 Open at login — a second audited unsafe shim — SETTLED (2026-10-22)

- Decision: juggler-login-item: SMAppService via objc2-service-management
  0.3.2, approved by the maintainer 2026-10-22 (AJ-E1509 Req.4, "Open AI
  Juggler at login", opt-in). macOS's own login items are `SMAppService`,
  and every call to it is `unsafe` in its Rust bindings. As with D-17, the
  carve-out is a NEW, isolated crate (`crates/juggler-login-item`) that
  does NOT inherit the workspace lint baseline; the workspace law
  `unsafe_code = "forbid"` stays absolute for every other crate. It holds
  exactly four `unsafe` calls (the main app's service, its status,
  register, unregister), each with a SAFETY note, under
  `#![deny(unsafe_op_in_unsafe_fn)]`, behind a safe API (`status`, `set`).
  Off macOS it is a safe stub that reads "unavailable".
- Rejected: a `~/Library/LaunchAgents` plist (writes outside AI Juggler's
  data folder, and macOS lists it under "Allow in the background", not as
  a login item).
- Consequences: off by default; Settings › Sessions and the welcome's Make
  it smoother card offer it; the system keeps the choice (AI Juggler
  reads it back). Registering works only in the installed, signed app; a
  development build reads "unavailable", so the live check is an installed
  build's.

### D-27 The compressor's pages — a third audited unsafe shim — SETTLED (2026-10-23)

- Decision: juggler-vm-stats: one `host_statistics64(HOST_VM_INFO64)`
  read, approved by the maintainer 2026-10-23 ("Approved: D-27, an
  audited one-call crate for host_statistics64 so This Mac counts
  compressor pages like vm_stat"). This Mac's memory used is app memory +
  wired + compressed, as Activity Monitor and `vm_stat` count it; the
  compressed part is the pages the compressor occupies
  (`vm_statistics64.compressor_page_count`), which no sysctl gives. As
  with D-17 and D-26, the carve-out is a NEW, isolated crate
  (`crates/juggler-vm-stats`) that does NOT inherit the workspace lint
  baseline; `unsafe_code = "forbid"` stays absolute for every other
  crate. It holds exactly three `unsafe` blocks (the host port, asked
  for once and kept; zeroing the statistics struct; the call), each with
  a SAFETY note, under `#![deny(unsafe_op_in_unsafe_fn)]`, behind one
  safe function (`compressor_pages`). Off macOS it is a safe stub that
  reads nothing. Its test holds it to `vm_stat`'s "Pages occupied by
  compressor".
- Rejected: `vm.compressor_bytes_used` (the compressed data inside those
  pages: memory used read about 3 % of physical memory low on the
  maintainer's Mac, the 0.1 real-data pass 3.4); spawning `/usr/bin/vm_stat`
  on every reading (a process every few seconds for as long as the app
  runs).
- Consequences: This Mac's memory used now matches `vm_stat` and
  Activity Monitor. If the kernel refuses the read, there is no memory
  reading at all (never a sum with another measure under the same name).

### D-28 What agents may do: access levels per pool, rules you can revoke — SETTLED (2026-10-24)

- Decision: an agent calling AI Juggler's tools from inside its own
  session (a status, a message, a shared doc, a task row) is recorded as
  the agent's action, not one the app executes. What it may do is set by
  its pool's **access level**, which only the user sets, in the app:
  **Read** (the roster, cards and tasks); **Work together** (also its
  status, messages, shared docs, and creating, claiming and updating
  tasks); **Full** (also delivering into other members' sessions, D-29);
  **Custom** (per action). A project's default pool starts at **Work
  together**. An action above the level becomes an **ask** in Needs you
  (grouped, never a pop-up): Allow once, Always allow in this pool, or
  Deny. On the **second** identical approval (same action, same pool),
  the ask offers to remember it as a rule. Every level and rule is on
  one page (Settings › Agent access, and each pool's page), revocable at
  any time, effective on the next call; every agent action is logged.
  The maintainer, 2026-10-24: "what we don't want to do, is get into a
  mess where user is constantly being waited on to approve things … if
  it sees user constantly being asked to approve certain types it can
  offer an option to create a rule for it … all of these could be
  revoked by user in our system at any time".
- Hard lines no level or rule lifts: agents never change pools, levels
  or rules; agents never start a session or choose an account (D-31);
  agents never get credentials; AI Juggler never answers a tool's own
  permission prompts by itself (amended by D-40, 2026-10-25: the user's
  own click in AI Juggler is carried to the tool, and "don't ask again"
  is the tool's own rule, picked from the options the tool offers, so
  it is visible and revocable in the tool too).
- Rejected: every agent write approved one by one (the approval spam
  this ruling exists to avoid); reads only (messaging and tasks would
  wait).
- Consequences: one decision point, `allowed(pool, action)`, answers
  Allow, Ask or Deny for every agent action (AJ-E1702); the bridge
  (AJ-E1704), messaging (E18) and tasks (E19) only call it.

### D-29 Delivering into a session without a click — SETTLED (2026-10-24; the hop count's unit amended by D-140)

- **Amended 2026-11-20 (D-140):** the hop limit counts per chain, not per thread: a turn woken by an agent's message carries the count into any new thread it starts.

- Decision: AI Juggler may deliver a message into an idle session, so it
  starts a turn without the user, only where the user allowed it: a pool
  at **Full**, or a rule. Every delivery lands only between turns (never
  mid-turn, over the user's typing, or at a tool's permission prompt);
  is labelled with its sender and that it can't approve anything or
  change settings; shows in the session as started by that message and
  goes in the audit log; uses the vendor's own route where one exists
  (Claude Code's messages between sessions), else is typed as the next
  prompt, through the same checks. Caps apply on every level: a **hop
  limit of 5** by default (one agent waking another is a hop; a person's
  prompt, click or reply resets the count; at the limit the chain pauses
  and asks), changeable per pool; a rate limit; duplicates dropped; a
  stop-all switch per pool.
- Rejected: never waking (agents couldn't hand work over while the user
  is away); waking in every pool (one runaway pool could spend every
  account).
- Consequences: an amendment to SPEC §1 and ADR-0003's "sessions act
  only when you act": the user's level or rule is the permission.

### D-30 Adding AI Juggler's tools to sessions, pre-allowed — SETTLED (2026-10-24)

- Decision: AI Juggler adds its agent tools to the sessions it starts,
  through each tool's launch options (`--mcp-config` with a per-session
  file in AI Juggler's own folder, never `--strict-mcp-config`; Codex's
  `-c mcp_servers.*`), never by editing the user's config. It asks once,
  the first time pools are used ("Let agents in your projects see each
  other and work together?"); after that it's on, and can be switched
  off per project or account. AI Juggler's own tools are **pre-allowed**
  at launch (`--allowedTools` for them; Codex's approval setting for
  them), so no session prompts for them: the pool level (D-28) is the
  real check. Every other tool's prompts stay as the vendor shows them.
- Rejected: off until enabled per project; on with no question;
  pre-allowing read-only tools only or nothing (each new session would
  greet the user with AI Juggler's prompts).
- Consequences: sessions started outside AI Juggler are pool members but
  can't call the tools until continued in AI Juggler.
- **Amended by D-116** (2026-11-15, for desktop apps only): with the
  user's explicit Add, AI Juggler writes its own entry into a desktop
  App's config (its own folder, or its own `config.toml` table), shows
  the diff first, and Remove restores it exactly; CLI launches keep this
  decision's per-launch config. A desktop session joined that way calls
  the tools without being continued in AI Juggler. The tools stay
  pre-allowed only where AI Juggler launches; a desktop session's app
  asks once per tool.

### D-31 Agents never start sessions; nothing picks an account by usage — SETTLED (2026-10-24)

- Decision: an agent may **prepare** a launch (project, task, a draft
  prompt), shown in Needs you; the user picks the account and starts it.
  Nothing ranks or chooses accounts by remaining usage, for agents or
  tasks; task assignment never reads quota.
- Rejected: launches by rule on a fixed account (more cost running
  unwatched; may be revisited after pools are in use); agents choosing
  any account (rotating accounts to get past usage limits is what the
  vendors' terms most clearly forbid; ADR-0003).
- Consequences: a guardrail test keeps pools, assignment and the bridge
  free of quota types.

### D-32 Pools across your Macs, opt-in per pool, in 0.2 — SETTLED (2026-10-24)

- Decision: a pool may include sessions on the user's paired Macs,
  switched on per pool and off by default. Then its message, shared-doc
  and task content travels between those Macs over juggler-link,
  directly and encrypted, with no server. The pool's page says so when
  it's switched on.
- Rejected: later (the maintainer chose to build it in 0.2); never.
- Consequences: the Privacy page's Fleet line ("It never gets your
  sign-ins, files or prompts") and its link contract tests are rewritten
  to say exactly when pool content travels, and only for pools switched
  on. The two-Mac Fleet check (AJ-E710, the maintainer's) becomes part of
  0.2's verification.

### D-33 The default pool holds a project's sessions; agents see account labels — SETTLED (2026-10-24)

- Decision: a project's default pool holds all its sessions, on any
  account. Agents' context cards may show a member's **account label**
  (the name the user gave it), never an email, plan or other account
  detail.
- Rejected: separate default pools per identity (Work and Personal)
  within a project; one pool across all projects; full account details
  on cards.
- Consequences: a user who keeps Work and Personal apart does it with
  their own pools or by project. A test keeps emails and plans off cards.

### D-34 Keys for accounts through another service live in the Keychain — SETTLED (2026-10-24)

- Decision: an account that runs Claude Code or Codex through another
  service (OpenCode Go, Kimi: their published Claude- or
  Codex-compatible address) keeps its key in the macOS Keychain, held
  by AI Juggler. The user pastes it once in Add account; AI Juggler
  hands it only to that account's sessions, as the environment variable
  the tool expects, and never writes it to a file, a log, the search
  index or a backup, never shows it again, and sends it nowhere else.
  Removing the account removes the key. Kimi usage may be read from
  Kimi's own local server (`kimi web`) only when the user switches it
  on for that account and only while that server runs: AI Juggler reads
  its token into memory, calls only its usage address, and keeps
  nothing. The daily check for newer tool versions (npm's registry)
  starts on. The maintainer chose each of these on 2026-10-24, with the
  options set out in full. (Brand marks for OpenCode, Kimi and Grok
  were not ruled; they stay letter marks, as every unapproved mark does.)
- Amends: E16's law and AJ-E1601 Req.2 ("AI Juggler never reads,
  copies or stores" the key), and the Privacy page's "no-proxy" line:
  still no proxy, and a provider address is set only for an account
  added "through another service", to the address that service
  publishes. The Privacy page names the Keychain key and the opt-in
  Kimi usage read.
- Rejected: the key in the account's settings file (plain text; Codex
  takes only an environment variable); in the user's shell profile
  (plain text, every terminal); not building it.
- Consequences: AJ-E1601 builds it, with guardrail tests (no key in
  argv, files, logs, the index or backups); the "never read the
  environment" rule (D-37) gains a test that AI Juggler's own key reaches
  only the launch it starts.

### D-35 Profiles are not accounts — SETTLED (2026-10-24)

- Decision: a **profile** is the setup an app runs on: a Claude Code
  folder (`CLAUDE_CONFIG_DIR`), a Claude app profile (its data folder),
  a `CODEX_HOME`. An **account** is the subscription a profile is
  signed in to. One account can have several profiles, and the same
  login in two profiles is normal. The screens show profiles where
  sessions run (rows, places, badges) and accounts where limits and
  money live (runway, the Accounts page). Launch settings sit under a
  profile. The maintainer, 2026-10-24: "We are clumping accounts with
  profiles, which is not the same. Profile / app is what each native
  app runs on, you can have multiple profiles for the same
  subscription account."
- Amends: D-02 and D-10 ("profile" meant launch settings and was never
  a rail noun), ADR-0008 §5, and E3's "same login twice" warning. The
  stored entity stays one per folder in 0.1.x; accounts are worked out
  from each profile's sign-in (account and organisation) when read.
- Rejected: keeping "account" for a folder (the maintainer's
  complaint).
- Consequences: AJ-E2109; the terminology lint learns the new meaning.
  (D-28 to D-34 are above.)
- **Superseded in part by D-62 (2026-10-30):** the noun on screen is
  **App** ("Claude app · b-work", "Claude Code · Work Max"), not
  "profile"; the word survives only inside an App's name. Account stays
  the subscription.

### D-36 Desktop first: the rail shows what is open, in every app — SETTLED (2026-10-24)

- Decision: AI Juggler's main view is what is really open on the Mac,
  grouped by **place** (the app and profile a session runs in), with
  what needs the user first and one click to get there. Sessions other
  apps run are shown when they are open; ended, inactive, background
  and other sessions stay one click away through View and the rail's
  "Also:" line, never shown by default and never removed. The
  maintainer, 2026-10-24: "the whole point of our app is to show
  projects, sessions and actual Native Apps themselves and get to them
  … users … just want to get quick assessment where is what", and
  "we should have a way to show or filter other sessions … just not
  enabled by default".
- Amends: D-25 (the rail as projects with their sessions; the E1402
  amendment that gave tools AI Juggler didn't start no rail rows), and
  ADR-0007 decisions 0 and 2 (projects as the anchor): projects become
  one lens, Place is the default.
- Consequences: E21; the approved "desktop first" canvas.
- **Amended by D-62 (2026-10-30):** a place is an App; a CLI App is its
  tool plus its folder, so CLI sessions group by App, and the terminal
  they run in is a detail of the session.

### D-37 Knowing what is open without reading secrets — SETTLED (2026-10-24)

- Decision: what is open comes from the apps' own per-session files and
  each process's parent chain and arguments, never from a process's
  environment (the Claude app's sessions carry a sign-in token there),
  key files or token caches. Status words are read; summary text is
  not. Going to a session activates the app by its process; exact
  windows and terminal tabs use Accessibility and Automation only when
  the user turned them on in Settings, and a click never raises a
  permission prompt. Every result says what really happened.
- Rejected: reading environments to find a session's profile (the 0.1
  code did; removed in AJ-E2101); opening by bundle id (it brought the
  wrong Claude profile forward); scraping the Claude app's chat cache
  (undocumented, and its terms forbid automated access to chats).
- Consequences: AJ-E2101, AJ-E2102; guardrail tests; the Privacy page
  names the new reads.

### D-38 Apps' icons come from the apps installed on the Mac — SETTLED (2026-10-25)

- Decision: wherever AI Juggler names an app a session runs in (the
  Claude app, ChatGPT, Terminal, iTerm, an editor, AI Juggler itself),
  it shows that app's own icon, read at run time from the app as it is
  installed on the user's Mac. The maintainer, 2026-10-25: "Yes: show
  each app's icon as installed on my Mac, read at run time; nothing
  shipped in the repo."
  - The icon comes from the app's bundle on this Mac, through macOS
    (`NSWorkspace`), only for an app AI Juggler already knows: one a
    session is open in, or one in the host registry. Only a folder
    ending in `.app` is read, never a link, and nothing outside it.
  - Nothing is committed to the repository: no app's icon, no copy of
    one in a test or a preview (those draw a made-up test image).
  - A small copy is kept in AI Juggler's own folder (`icons/`), redone
    when the app's bundle changes. Nothing is sent anywhere.
  - When the app isn't installed or its icon can't be read, a clean
    one- or two-letter mark stands in, never cut off.
  - The profile shows as its own badge beside the icon, never over it;
    one app's profiles share its icon.
- Amends: nothing. The marks of tools and companies (`ToolMark`,
  AJ-E1526: Claude Code, Codex, Anthropic, OpenAI) stay under their old
  rule: drawn only with their owner's permission, otherwise AI
  Juggler's own letter mark.
- Rejected: bundling the apps' icons (the owners' artwork in a public
  repo); fetching them from the network.
- Consequences: the `app_icons` feature module, `AppIcon` and
  `ProfileBadge` in the UI, a Privacy line; ships in 0.1.6 (planned as 0.1.5; that number went to the 2026-10-26 nightly).

### D-39 Fresh Claude limits when the Claude app's meter is old — SETTLED (2026-10-25)

**Ruling.** The maintainer, 2026-10-25: "Yes to D-39 option A: run Claude
Code's own /usage check (claude -p /usage, hooks off) for profiles whose
reading is old, at most every 15 minutes while in use. Reading the Claude
app's plan-usage-history.json is fine too." It is on by default for every
profile; each profile's page turns it off. Proven live the same day on a
real app-signed-in profile (AJ-E1704 lab, 2026-10-25): no model call, no
cost, `cachedUsageUtilization` refreshed. Correction from that lab: Claude
Code also leaves an empty `projects/<folder>/memory/` folder of its own.

**The problem.** The maintainer reported it three times: every Claude
account read "Not measured yet" for both windows. Claude Code reports its
limits to a status line, and only the terminal UI runs a status line. The
Claude app runs Claude Code headless (`entrypoint: "claude-desktop"`), so
the status line never runs there. On the maintainer's Mac, every
transcript of the last 7 days came from the Claude app (813) or the SDK
(82), none from a terminal. The AJ-E1530 capture could never have measured
these accounts, even with consent.

**What already ships, with no permission and no setting changed** (this
branch). All of it is read-only, on the Mac, and named on the Privacy page:

1. **The Claude app's own meter.** Each app instance (each
   `--user-data-dir`) keeps `plan-usage-history.json`: 5-hour and weekly
   percent used, about every 15 minutes while the app is open, by
   organisation. It is matched to a profile through the instance's
   `claude-code-sessions/<account>/<org>/` folder names. On the
   maintainer's Mac every instance maps to exactly one profile. This is
   the main source. It has no reset times.
2. **Limit hits in transcripts.** Claude Code writes `error: "rate_limit"`
   with `quotaLimits {rateLimitType, resetsAt}`. That gives "Hit its limit
   at 14:02 · resets 19:00", with the vendor's own reset time.
3. **Claude Code's last `/usage`.** `.claude.json` keeps
   `cachedUsageUtilization`: both windows with their resets. It is written
   only when `/usage` runs, or when an app asks Claude Code for usage.

The question is what to do when the app isn't open on a profile, so its
meter goes old. A 5-hour reading older than 5 hours is shown only as
history. Each option below says what the user sees, what macOS asks, what
it costs, what leaves the Mac, and how to undo it.

**Option A: ask Claude Code itself (recommended).** AI Juggler runs
`claude -p /usage --no-session-persistence --strict-mcp-config --settings
'{"disableAllHooks":true}'` with the profile's `CLAUDE_CONFIG_DIR`, from an
empty folder of AI Juggler's own.
- What the user sees: per profile, on its page, "Ask Claude Code for its
  limits", off. Turning it on opens one sheet that says what runs. While
  on, it runs at most every 15 minutes, only when the profile was used in
  the last hour and its newest reading is older than 15 minutes. There is
  also "Measure now".
- macOS: nothing. Claude Code reads its own Keychain item, the same as
  every time it starts. AI Juggler never touches the Keychain or the
  token.
- Cost: no quota. `/usage` is a local command (`supportsNonInteractive`
  in Claude Code 2.1.302's command table), so no message goes to Claude.
  It costs one short process per run (about a second), no transcript, no
  MCP servers and no hooks.
- What leaves the Mac: AI Juggler sends nothing. Claude Code makes the
  same request to Anthropic that `/usage` makes when the user types it.
  The trust page's promise ("It makes no requests to … any AI provider.
  Your tools talk to their providers themselves") still holds.
- What changes: Claude Code updates `cachedUsageUtilization` in that
  profile's `.claude.json`. That is its own file, written by Claude Code
  the same way it writes it when the user types `/usage`. AI Juggler
  writes nothing there.
- Undo: Turn off in the same place. Nothing runs after that, and nothing
  is left behind.
- Not yet verified live: the maintainer's rule forbids running `/usage`
  on the real accounts outside the switching lab. The flags and the
  command table were checked in the 2.1.302 binary. A stand-in `claude`
  proves the exact command line and folder.
- Built behind the setting `limits_probe_allowed`, which is off, so the
  UI offers nothing until it is ruled. Tests: `claude_limits_records`
  (`asking_claude_code_is_refused_until_it_is_ruled_on`,
  `once_ruled_on_the_probe_runs_claude_codes_usage_in_the_profile_and_keeps_no_output`)
  and vitest `claude-limits-states`. Shipping it means setting that
  default to on.

**Option B: AI Juggler calls Anthropic's usage endpoint itself.**
- What the user sees: the same numbers, a little faster.
- macOS: a Keychain prompt per profile: "AI Juggler wants to use your
  confidential information stored in 'Claude Code-credentials…'". "Always
  Allow" would give AI Juggler lasting access to each account's sign-in
  token.
- Cost: no quota, but AI Juggler would hold an OAuth token in memory. The
  endpoint is undocumented, and the token's refresh can't be handled
  without writing to the vendor's item.
- What leaves the Mac: AI Juggler itself would make requests to
  Anthropic. That breaks two Privacy-page lines: "never reads … the tools'
  Keychain items" and "makes no requests to … any AI provider".
- Undo: revoke in Keychain Access, per item.
- Not recommended. Not built.

**Option C: the status-line capture (AJ-E1530, already built, opt-in).**
- It covers only `claude` run in a terminal. Claude's docs say the status
  line gets `rate_limits` "only for claude.ai Pro and Max subscribers",
  not Team seats.
- It changes `settings.json` with consent. It is refused for profiles
  without a `settings.json`, which three of the maintainer's profiles
  lack.
- Kept as it is, re-worded as "Also measure terminal sessions…". It is
  never offered as the fix for app sessions.

**Option D: nothing more.** The app's meter, limit hits and any `/usage`
the user runs are shown with their age. A profile whose app isn't open
shows "Last reading 13 h ago: 40% used; that window has reset since".

- Recommendation: **A**. It is the only fresh source that needs no macOS
  prompt, never handles a token, sends nothing from AI Juggler and costs
  no quota. It is off per profile until its owner turns it on.
- Also needs a ruling: whether reading the Claude app's
  `plan-usage-history.json` is acceptable. It is built and shipping on
  this branch: no chat content, no token, read-only, named on the Privacy
  page. It is not the chat cache D-37 rejected.

### D-40 How AI Juggler runs the sessions it starts: a runtime per tool — SETTLED (2026-10-25)

- Decision: option A of the research (`docs/research/session-runtime.md`,
  ADR-0022). The maintainer, 2026-10-25: "Yes to D-40 option A: Codex
  through app-server by default, Claude terminal + hooks by default with
  headless as a Beta choice, no bundled SDK. Also yes to amending D-28 to
  'never by itself'."
  - Codex: each session AI Juggler starts is driven through the user's own
    `codex app-server` (one per session, a socket in AI Juggler's data
    folder, owned in the spawn ledger). Approvals and questions are
    answered in AI Juggler; state and the 5-hour and weekly limits come
    from the protocol; "Open in terminal" attaches the real TUI with
    `codex --remote`. The PTY with `--no-daemon` stays the fallback. The
    protocol version is pinned and its schema regenerated each release.
  - Claude: the real terminal stays the default, with exact state and
    limits from Claude Code's own hooks and status line through a
    per-launch `--settings` file in AI Juggler's folder. "Run without a
    terminal: answer from AI Juggler" is a per-session Beta choice:
    AI Juggler speaks Claude Code's stream-json protocol from Rust to the
    user's own `claude`, and hands back to the terminal at a turn boundary
    with `--resume`. It becomes the default only after four gates
    (ADR-0022 decision 4): Anthropic's published terms, rechecked each
    release, still allow it; `-p` keeping subscription sign-in once
    `--bare` is its default; a month of lab use with no billing change;
    the conversation view passing a hand walk. (Amended by the maintainer,
    2026-10-25: no written approval is sought. The Beta never uses the
    Agent SDK; it runs the user's own installed `claude -p`, which
    Anthropic's Help Center of 2026-10-07 says may use subscription
    limits, and AI Juggler never handles a sign-in.)
  - No vendor SDK is bundled. AI Juggler speaks each tool's protocol to
    the user's own installed binary. The terminal stays a first-class
    runtime for every tool, and the only one for tools without a protocol.
- Quoted terms (research §2): Anthropic does not "prevent an end user from
  signing in to the unmodified Claude Code binary with their own Claude
  subscription", and does not allow "third party developers to offer
  claude.ai login or rate limits for their products, including agents
  built on the Claude Agent SDK" unless approved. OpenAI lets "a local or
  open-source application" use Codex app-server with ChatGPT sign-in;
  never for commercial or hosted services.
- Amends: D-28's hard line (above), now "never answers by itself".
- Rejected: bundling the Agent SDK or the Codex SDK (policy, about
  450–700 MB, a second Claude Code copy, and the Codex TS SDK can't answer
  approvals); terminal only (turns down the protocol Codex's own TUI
  uses); headless by default for both now (loses Claude's TUI before the
  policy questions settle).
- Consequences: ADR-0022 Accepted; a runtime trait in `juggler-adapter`
  (Terminal or Driven, per launch), the conformance kit testing both
  runtimes; a live spike on spare accounts first (the maintainer's step,
  as AJ-E1701); `docs/research/codex.md` §9 gets an addendum (app-server's
  rate limits are documented); the Privacy and terms pages name the
  runtime.

### D-41 Processes of sessions other apps run: remembered, and stoppable by the user — SETTLED (2026-10-25)

- Decision: the maintainer, 2026-10-25: "Yes to both: (a) a local 7-day
  names-only record of processes in sessions other apps run, and (b)
  user-chosen, verified stop of their leftovers after the session ended,
  never automatic, never the app or the session's own process. Build the
  Processes view in 0.2."
  - (a) Sightings. For a session another app runs (the Claude app, the
    Codex app, a terminal `claude`), AI Juggler keeps a local record of
    its processes: pid, start time, program name, the session it belongs
    to, first and last seen, and a hash of its command line. Never the
    environment, never the command line itself, nothing sent anywhere.
    Kept 7 days. It lets a helper that outlives its session show as "left
    behind by <session>".
  - (b) User-chosen stop. A leftover of such a session may be stopped only
    by the user's own click, only after the session's own process has
    ended, through the same identity check (against the sighting: pid,
    start time, program, boot), the same verify sheet and the same audit
    (`actor = user:observed`). Never automatically, at any tier; never the
    app itself or a session's own process.
- Amends: D-08 (unowned processes untouchable): now "never by AI Juggler
  on its own; the user may stop a verified leftover of another app's
  ended session". AJ-E1402 Req.3 ("the ledger is never written for
  them"): the ledger still isn't; sightings are their own record.
- Why: on the maintainer's Mac every live session runs in the Claude app
  or ChatGPT, with ~110 child processes and 16 orphans up to 3 days old
  that AI Juggler could neither show per session nor act on (the
  processes gap analysis, 2026-10-25).
- Consequences: the 0.2 Processes view (app → session → process →
  subprocess, one model for Cleanup, a session's Processes tab and This
  Mac); a sightings store with guardrail tests (no environment, no command
  line, 7-day expiry); the collateral suite extended to observed
  processes; Privacy page lines.

## Unresolved (in discussion order)

- D-43 points 4 (a task's brief as a session's first prompt) and 6 (the
  Claude Code plugin outside AI Juggler's launches): approved as built,
  to be revisited with the maintainer after the messaging and tasks labs.
  The plugin stays unpublished until then.
- D-01..D-15 were marked Final on maintainer instruction
  (2026-10-13); D-16 and D-17 were settled by maintainer instruction
  on 2026-10-13, D-18 on 2026-10-17, D-19 on 2026-10-18, D-20..D-25 on 2026-10-19, D-26 on 2026-10-22, D-27 on 2026-10-23, D-28..D-37 on 2026-10-24, D-38..D-41 on 2026-10-25, D-42..D-43 on 2026-10-26, D-44..D-49 on 2026-10-27, D-50..D-51 on 2026-10-28 and D-52..D-57 on 2026-10-29. All follow the same law.

### D-42 Messages between agents: secrets, reading, where they show, and four smaller points — SETTLED (2026-10-26)

**Ruling.** The maintainer, 2026-10-26: "Approve D-42 and D-43 as built;
revisit D-43 point 4 (task brief as first prompt) and point 6 (plugin)
after the labs."

Context: E18 (`docs/tasks/E18-agent-messaging.md`) built on D-28 and D-29.
Six choices weren't ruled by them. Each is built as recommended here and
covered by tests, so changing one is a small, local change.

1. **Secrets in messages and shared docs follow the packs' choice (D-14).**
   - What the user sees: a message or doc with a key in it shows "1 secret
     withheld, as you chose for packs" and `•••` in place of the key; with
     **Keep** chosen in Settings › Privacy, the key stays (on this Mac).
   - Options: (a) always strip, whatever the choice; (b) the packs' choice,
     with Ask each time and "not chosen yet" stripping (no one is there to
     ask when an agent writes); (c) a separate setting for messages.
   - Cost and risk: (a) overrides the user's choice, against D-14's "always
     the user's choice"; (c) is one more setting to explain. (b) means a user
     who chose Keep lets agents pass keys to each other, on this Mac only.
   - Recommendation: **(b)** (built).
2. **Reading its own messages is part of Read.** A new catalog action,
   `read_messages` ("Read their messages and the shared docs"), in Read and
   every level above.
   - What the user sees: one more line in a Custom level's list; a pool at
     Read can still hear from the user, and answers only with the user's OK.
   - Risk: none new (reading never sends). Alternative: put it under Work
     together, so a pool at Read can't even read what the user wrote to it.
   - Recommendation: **in Read** (built).
3. **No separate Inbox screen.** E18's "Inbox pane" is each pool's
   **Messages** tab, each session's **Messages** tab (shown once it has
   any) and Home's **Needs you** for what waits on the user, following
   E21's desktop-first ruling (no separate pools section).
   - Cost: no single list of every pool's threads; a user with many pools
     goes pool by pool, while Needs you gathers what needs them.
   - Recommendation: **keep it so for 0.2**; add an all-pools list only if
     the lab or the maintainer's use asks for it.
4. **Claude Code's own messages between sessions are not used in v1.**
   D-29 says to use the vendor's route where one exists. Claude Code's
   cross-session messages need `crossSessionInbound`, which AI Juggler must
   not change without the user, and reach only Claude sessions. v1 delivers
   through the driven runtime (`send_turn`) for every tool, and a Claude
   session in a terminal reads its inbox when told by its hooks.
   - Recommendation: **revisit after the messaging lab**
     (`docs/qa/messaging-lab.md`), when the route's behaviour is seen live.
5. **The turn note also comes after each tool call** (`PostToolUse`), not
   only when a turn starts, so a busy agent hears about a message during a
   long turn. It is said once per change and never carries a message's
   words.
   - Risk: a little more context per change; an agent may stop to read.
   - Recommendation: **keep** (built); drop `PostToolUse` if the lab finds
     it distracting.
6. **Smaller points, built as stated:** a thread takes at most 6 agent
   messages in a row (E18), and the pool's hop limit (5 by default, D-29)
   counts the hops already taken before a delivery, so 5 automatic wakes
   pass and the next pauses and asks; the user's compose has **Deliver to
   their sessions** on by default (the user is the one writing); linking
   two pools is the user's, on a pool's Agent access tab, both ways at
   once; E18's guardrail "no message reaches a session's input without a UI
   command" is read as D-29 ruled it: without the user's click, a pool at
   Full, or the user's rule.
   - Note: E17's **Include my paired Macs** says "Message and task content
     will travel to your other Macs", but AJ-E1705 (pools across Macs)
     isn't built, so nothing travels yet; a guardrail test proves messages
     never reach the Fleet link. Recommendation: say "will travel once pools
     across Macs ship" until AJ-E1705 lands.

### D-43 Tasks shared by pools: held changes, honest states, a session for a task, issue titles, and the plugin — SETTLED (2026-10-26; points 4 and 6 revisited after the labs)

**Ruling.** The maintainer, 2026-10-26: "Approve D-42 and D-43 as built;
revisit D-43 point 4 (task brief as first prompt) and point 6 (plugin)
after the labs."

Context: E19 (`docs/tasks/E19-agent-tasks.md`) built on D-28 and D-31.
Seven choices weren't ruled by them. Each is built as recommended here and
covered by tests, so changing one is a small, local change.

1. **An agent's task change above its pool's level is held, not refused.**
   - What the user sees: in Needs you, "«Planner» wants to give aj-9e41 to
     Reviewer" with Allow once, Always allow in this pool (from the second
     time) and Deny, the same card as a held message (E18). A yes applies
     it as the agent's own, logged on the task; a no logs "you said no".
     The agent is told it's held and goes on with other work.
   - Options: (a) hold it (as E18 holds a message); (b) refuse it, and the
     agent tells the user in words.
   - Cost and risk: (a) one more kind of card in Needs you; giving a task to
     someone else (`assign_task`, in no named level) always asks until the
     user makes the rule, which is D-28's design. (b) loses the agent's
     intent and makes the user redo it by hand.
   - Recommendation: **(a)** (built).
2. **Honest states.** A task is claimable only when its status is
   **Ready**, no open task blocks it and no one else has it (one SQL
   statement: of N agents, one wins). A ready or to-do task that an open
   task blocks shows **Blocked**, and is ready again by itself when its
   blocker is done. **To do** means "not ready yet" (not claimable). An
   epic is never claimed; a task "in progress" needs someone on it (epics
   and stories may be in progress with no one).
   - Recommendation: **keep** (built).
3. **Roles under the level.** The level (D-28) decides whether an agent may
   act at all; under it, the pool's **lead** plans epics and stories, gives
   tasks to others and changes or cancels any task; a **member** makes
   tasks, works the ones it holds (in review, done, blocked, give it back),
   and edits the ones it made that no one holds. This is the research's
   permission table (`pools-messaging-tasks.md` §2.3).
   - Risk: a pool with no lead can't give tasks out through agents (the user
     still can, on the task). Alternative: everyone may assign (then every
     assignment asks the user anyway, by D-28).
   - Recommendation: **keep** (built).
   - *Changed by D-44 (2026-10-27):* the user no longer gives tasks out in
     the app; a pool with no lead gives work out through what the user
     tells its agents, and the user frees a task whose holder's session
     ended.
4. **A session for a task.** "Start a session for it…" asks for launch
   settings (and so the account), lists them in name order, and picks
   nothing for the user except the project's own default account when the
   user set one; nothing ranks by usage (D-31). The session starts in the
   pool's project with the task's brief as its first prompt: as the tool's
   own first prompt in a terminal (so its words are in that process's
   arguments, visible to `ps` on this Mac, like a pack's pointer prompt),
   or as the user's first message for a session run in AI Juggler. The
   task is then that session's, in progress, linked "started for".
   - Options: (a) as built; (b) a pointer only ("work on aj-7f3c; read it
     with task_get"), so no task words are in a process's arguments, at the
     cost of needing the agent tools on.
   - Recommendation: **(a)**, revisit after the tasks lab.
5. **Issue titles through the user's own `gh`.** A GitHub issue or pull
   request link's title and state are looked up only on the user's click
   ("Look up its title"), by running the user's installed `gh api` with
   the owner, repository and number; AI Juggler never reads `gh`'s sign-in
   and opens no connection of its own. Linear links show their id from the
   link. No sync.
   - Options: (a) `gh` on click (built); (b) AI Juggler calls
     api.github.com itself (a new network address on the Privacy page, and
     no private repositories without a token); (c) no titles, links only.
   - Recommendation: **(a)**.
6. **The Claude Code plugin outside AI Juggler's launches (AJ-E1905).**
   E1905 asks for the bridge "even outside AI Juggler's launches", but
   ADR-0020 gives a session its identity only with a launch (a key in its
   environment), and D-30 says sessions started elsewhere can't call the
   tools until continued in AI Juggler. Built: the plugin (a skill for
   working tasks, and the bridge as its server) which, in a session AI
   Juggler started, lists no tools (the launch already added them) and,
   anywhere else, answers each call with why it can't.
   - What the user sees today: installing it adds the skill; outside AI
     Juggler's sessions the tools say "This session wasn't started by AI
     Juggler with its agent tools…".
   - Options: (a) publish as built (the skill's value now; the tools'
     value only inside AI Juggler's sessions, where they're already there);
     (b) a new way in: a session started elsewhere asks AI Juggler to join
     its pool, the user approves it once in the app, and a key reaches that
     session without argv or a file (a new ADR: how the key gets there is
     the hard part); (c) skill only, no server.
   - Recommendation: **don't publish yet; decide (b) or (c) after the tasks
     lab.** The bundle and its install test are in the repo; publishing it
     with the app's releases is a release-workflow change for the release
     PR once ruled.
7. **Smaller points, built as stated:** the pool's list shows tasks (the
   work), and epics and stories are in **Plan**, behind its own fold; a
   card's task says **None** when its member holds none (known, not
   "Unavailable"); messages "about" a task are the threads whose words name
   its id (`aj-7f3c`), no extra link to keep; tasks never travel to other
   Macs until AJ-E1705; schema **v36**, with v35 kept for D-41's sightings
   (`e24-processes`): merge that branch first, or replace the empty `V35`
   with its migration when it lands (a database made on `e19-tasks` alone
   is a test's).

### D-44 Tasks are the agents' to write; the user sees, tracks and has four basic actions — SETTLED (2026-10-27)

**Ruling.** The maintainer, 2026-10-27: "these tasks are not really meant
for humans to write and control, no humans do it manually any more. They
are meant for sync and orchestration between AI Agents, and for humans to
see and track the tasks. Humans will manage tasks indirectly through
different communication and prompting with AI Agents. So yes we want to
show the tasks and display them, but our tool is not meant to write or
edit tasks. We might be able to do some basic management."

Asked which basic actions stay, the maintainer kept all four:

1. **Approve or send back** a task an agent marked **in review**:
   **Approve** makes it done; **Send back…** puts it in progress again
   with the same holder and a short note (at most 500 characters, needed),
   which the holder gets as the user's message (E18: at its next turn when
   it runs in AI Juggler, in its inbox when it runs in a terminal) and
   reads in the task's history (`task_get`). A task in review that no one
   holds goes back to ready.
2. **Free a stuck task**: a task whose holder's sessions have all ended or
   crashed (as the sessions' own records say: none starting, running,
   waiting on the user or stuck) loses its holder, so another agent can
   claim it; in progress goes back to ready, any other status stays. A
   holder that still runs isn't freed: the user asks it to give the task
   back.
3. **Cancel a task**: any open task, after the user confirms.
4. **Start a session for this task**: as built (D-31, D-43 point 4); the
   user picks the launch settings, and so the account.

**What changed (E19, AJ-E1903).**

- Removed from the app: the **New task** form and its entry points;
  changing any field of a task (title, what it asks, when it's done,
  priority, parent, issue link); free status changes (the **Status**
  menu); giving a task to someone (the **With** menu: a member, you or no
  one); adding or removing links. Links stay visible, read only, and the
  section shows only when a task has any.
- Removed from the backend: the window's `tasks_create`, `tasks_edit`,
  `tasks_assign` and `tasks_link` commands, `views::{create, edit, assign,
  link}`, and their wire types (`TaskInput`, `TaskEdit`). The agents' own
  tools are unchanged (`task_create`, `task_update`, `task_claim`,
  `task_assign` for leads, a held change answered in Needs you, D-43
  point 1).
- Added: one command per action (`tasks_approve`, `tasks_send_back`,
  `tasks_free`, `tasks_cancel`), each checked by the store against the task
  as it is when it's done (`TasksRepo::user_action`, the rules in
  `juggler_core::tasks::may_user`) and logged as one event in its history
  as the user's (`approved`, `sent_back` with the note, `freed` with the
  holder's name, `cancelled`). A task's page reads which ones it offers
  (`TaskDetail.actions`) from the same rules. An agent reads the user's
  actions as "the user", never "You".
- Kept: every read (the list, ready first; the counts; **Plan**; a
  session's **Tasks** tab; a task in full with its history), **Look up its
  title** for an issue link, and answering the agents' held changes and
  session requests in **Needs you** (oversight).

**Why.** Agents keep the tasks to stay in step with each other; the user's
part is to see the work and steer it by talking to the agents. Editing
from the app would make the window a second, competing author of the
agents' plan. The four actions are the decisions only the user makes (is
it done; is a stuck holder gone; is the work still wanted; which account
runs it), and each is narrow enough to be checked server-side, so the app
has no "edit anything" path.

- Risk: a user who wants a quick fix to a task's words now asks an agent
  to make it. A task held by **You** from before (the old **With** menu)
  can still be freed or cancelled.
- Evidence: `crates/juggler-app/tests/tasks_oversight.rs` (each action's
  rules, the note reaching a terminal and a driven holder),
  `tasks_guardrails.rs::the_app_writes_no_task`, the store's
  `the_users_actions_move_only_from_their_state_and_log_one_event`, vitest
  `ui/src/pages/tasks/tasks.test.tsx`; the gallery's `task-review-*`.

### D-45 Your own launch and switch sheets may suggest an account by its room — SETTLED (2026-10-27)

**Ruling.** The maintainer, 2026-10-27, asked whether their own launch and
switch sheets may rank accounts by remaining usage and mark one
"Suggested", given D-31 forbids quota-based picks: "Yes, keep suggestions."

**What it means.** D-31 governs what agents and tasks do: an agent's or a
task's assignment never reads quota, and nothing starts a session but the
user. It does not govern the user's own sheets: there, accounts may be
ranked by the room they have left and one marked "Suggested", because the
user always makes the choice. The spec gap audit of 2026-10-27 had raised
the overlap; this records the boundary.

### D-46 First run offers the optional Figurehead account again — SETTLED (2026-10-27)

**Ruling.** The maintainer, 2026-10-27, told that the optional "Connect a
Figurehead account" step left first run with the D-25 redesign (commit
91b640d6) while SPEC §12.1 and AJ-E1203 still describe it: "Bring the step
back."

**What it means.** First run ends with the optional, skippable step from
D-18 and AJ-E1203: **Connect account** and **Continue without an account**
as equal buttons, nothing pre-selected, and no reminder afterwards (D-18:
no pop-ups, banners or nagging). Everything works without an account; the
account's home stays Settings › Figurehead & Cloud.

### D-47 Open now stays put: Your order, pins, drag to reorder and an order menu — SETTLED (2026-10-27)

**Ruling.** The maintainer, testing 0.1.8: "the order the sessions and chat
windows are shown … seem to be bouncing just too much … by default users
want more stability … maybe we have PIN and re-order … some users might
want it sorted by some latest event, but I think those will be in
minority, and we can have a button / setting for them." Then, 2026-10-27:
"Approved: build the stable order, pin, drag-to-reorder and the order menu
into 0.2."

**Decision.**

1. **Your order is the default.** A row keeps its position. A new session
   joins the end of its group, in the order it was first seen. A state
   change (Working, Idle, Asks you, Done) changes only the dot and the word.
   An ended or closed session frees its slot; the rows under it close up,
   nothing else moves.
2. **A session that needs you stays in its place** in Open now, its state in
   amber; **Needs you lists it too**, as a shortcut at the top. This replaces
   the rule "Open now: not in Needs you" (AJ-E2103 Req.4). Each list and the
   badge count a session once; "Open now n" and Home's "n open" count every
   open session, the ones that need you among them.
3. **No automatic cut in Your order.** A place shows all its open rows; past
   8, the first 8 by the user's order then "+n more", never re-picked by
   activity. A place folds only when the user folds it (remembered).
   Inactive sessions still wait behind "Also: n inactive". AJ-E2104 Req.4's
   "last 3, then +n quiet" and the quiet fold stay in Latest activity only
   (a recorded deviation there).
4. **Pins** (AJ-E1502) lead their group in every order and work for every
   session: an AI Juggler session's pin is the session's own (as before); a
   session another app runs is pinned in AI Juggler's own record, never in
   the app's files. Pin is on the row's menu and on the row's hover and
   focus.
5. **Drag to reorder**, rows within their place and places among places,
   by a handle shown on hover and focus. ⌥⌘↑ / ⌥⌘↓ (Ctrl+Alt off a Mac, as
   ⌘ is Ctrl there) is the keyboard twin, said in a polite live region
   ("Moved to position 2 of 5"). ⌘1–9 follow the new place order.
6. **The order menu** on Open now's header ("Your order ▾") offers Your
   order, Latest activity (today's behaviour, held still under the pointer)
   and Name (A to Z), then Reset my order (with Undo). Settings › General ›
   Appearance offers the same choice.
7. **Kept** in AI Juggler's settings (`app_settings` key `rail_order`, one
   JSON value; no schema change), so restarts and backups keep the order,
   pins, place order, folds and the chosen order. Rows are kept by the
   rail's own keys (`s:<session>`, `c:<account>/<conversation>`); a key
   unseen for 30 days is a session gone for good and is pruned.

- Rejected: re-sorting by activity by default (the bounce); a new table
  (the settings store already backs up and restores); a drag library (a
  few pointer handlers do it, and the rail is first paint).
- Risk: a user who liked the activity order must pick Latest activity once.
  Ctrl+Alt+↑/↓ is a workspace switch on some Linux desktops; the platform
  key seam can rebind it when Linux ships.
- Evidence: vitest `ui/src/lib/rail-order.test.ts` (the order in each mode,
  moves, reset, pruning, the record round trip),
  `ui/src/components/rail-order.test.tsx` (the menu, the keyboard twin,
  pins, folds, Needs you mirrored), the gallery's `95-rail-order` captures.

### D-48 One Subagents view: the session's older list retired into the tab, and one source for the count — SETTLED (2026-10-27)

**Ruling.** The maintainer, 2026-10-27: "Yes, fold the Overview's older
Subagents list into the new Subagents tab and retire the old one."

**What changed (AJ-E1520, 0.2).**

- Removed: the "Subagents" disclosure in the session's notes
  (`SubagentsSection`), its `subtasks_list` command (and the dev bridge's
  route and the IPC audit's allow line), the app's `features::subtasks`
  (its tick and its wire types `SubtasksInfo`, `SubtaskInfo`,
  `SubtaskStateInfo`).
- In its place, one quiet line in the session's notes when it started
  any, "6 subagents · 2 running › Subagents", which opens the tab
  (wireframe screen 05, approved 2026-10-13, names the count in the
  session's inspector). The list itself is only the tab's.
- The row's count (I-08, `subtask_count`: the rail's "+N agents", the
  card's badge, the row's words) is now read by the same adapter readers
  as the tab (`HarnessAdapter::subagent_reader`), so every tool that lists
  subagents gets one: Claude Code, Codex, Kimi Code, Grok Build and
  OpenCode, not only the first two. It counts what the tab calls running:
  nested subagents and ones started in the background included, until
  their records say they ended. Before, a background Claude subagent and
  a subagent's own subagents weren't counted. Still `null` until read and
  once the session ends (D-06). The rail no longer falls back to the
  session's child processes when the count is `null`.
- Kept: `juggler_adapters::subtasks`, the start-and-end log the Claude
  Code and Codex readers are built on (one parser, not two).

**Why.** Two lists of the same subagents, from two parsers, could
disagree (a background subagent was "in the background" in one and
"Running" in the other), and the count only knew two tools. One reader
per session now answers the row and the tab.

- Evidence: `crates/juggler-app/src/features/subagents/count.rs` (unit),
  `crates/juggler-app/tests/subagents_count.rs`, vitest
  `ui/src/pages/session/subagents-tab.test.tsx` and
  `ui/src/lib/rail-model.test.ts`; the gallery's `88-subagents`.

### D-49 Your menu and snoozes: My Macs with an account; a snoozed need leaves the count — SETTLED (2026-10-27)

**Rulings.** The maintainer, 2026-10-27, on the notification system and
your menu (AJ-E2501..E2507):

1. "Yes: keep This Mac and Processes in the avatar menu, and show My Macs
   only when a Figurehead account is connected." Without an account your
   menu's second group is Settings, This Mac and Processes; with one, My
   Macs stays in the account group, next to Cloud backup.
2. "Yes: snoozed items leave the Needs you count until their snooze ends;
   muted ones stay counted." This changes the approved design's note
   ("snoozed and muted things are still counted in Needs you").

**What changed (E25).**

- Needs you is worked out in the backend (`features/notifications/needs.rs`)
  on the 5 s resources tick, window or not: one list and one count for the
  rail, Home, the bell, the app badge, the menu-bar item and the system
  notifications. The window works nothing out any more
  (`notifications_sync`, `NeedsSync` and the UI's computation are gone;
  `lib/needs-you.ts` reads the backend's list; the preview runs the same
  rules in a lazy stand-in, `preview/needs.tsx`).
- A snooze belongs to its subject (`need_snoozes`, schema v37:
  `s:<session>`, `c:<account>/<conversation>`, `signin:<account>`, …),
  until a time or until woken. The tick ends a snooze whose time has come
  and every view follows, so a snoozed need comes back into every count by
  itself. The rail's snoozes (Snooze for an hour, Mute this session) are
  these, no longer the window's own; the old ones move over once.
- The snooze toast says the need is out of Needs you until it is back
  ("Back at 9:00 tomorrow; out of Needs you until then."); a snoozed row
  says when it is back and offers **Back into Needs you now**.
- The rail's Needs you lists every need the bell counts (a sign-in, This
  Mac, a cap, an agent's message or task as compact rows under the
  sessions), so its number is the bell's.

**Why.** One count only holds if one place works it out, and only the
backend runs with no window (the badge and the menu-bar item); a snooze is
the user saying "not now", so counting it kept the badge lit for something
they had set aside, while a mute is about interruptions, not about whether
the thing still needs them.

- Risk: a snoozed item is out of sight in the count; the centre still
  lists it under **Snoozed: n**, and it comes back by itself.
- Evidence: `crates/juggler-app/tests/notification_model.rs`
  (`needs_you_is_worked_out_in_the_backend_with_no_window`: the rail's
  list, the bell, the badge and the menu-bar item from one tick; a snooze
  ending brings its need back), `centre/tests.rs`
  (`snoozed_needs_leave_the_count_until_they_wake_muted_ones_stay`),
  `juggler-core/tests/notices_storage.rs`, vitest
  `src/count-agreement.test.tsx` and `components/notifications.test.tsx`.

### D-50 ⌘N opens New session; New project is ⌘⇧N — SETTLED (2026-10-28)

**Ruling.** The maintainer, 2026-10-28, on the 0.2 walk's finding that ⌘N
opened New project while the screen spec (deep/11 §3, §4.8, §13) gives it
to New session: "⌘N opens New session (as the UX spec says), and New
project moves to ⌘⇧N."

**What changed.**

- ⌘N opens New session from anywhere, as the header's New session button
  and ⌘K's "New session…" do; ⌘⇧N opens New project (AJ-E305's flow (b),
  which had ⌘N until now). The shortcut registry (`ui/src/lib/shortcuts.ts`)
  holds both, so the ? sheet and ⌘K show the new keys.
- The notification centre (AJ-E2503) had ⌘⇧N. It moves to **⌥⌘N**, the
  nearest free key that still reads as "N for notifications" (matched by
  the key's place, since ⌥ changes the letter on a Mac); the bell's
  tooltip, the user guide and §4.14/§13 of the screen spec say so. *This
  consequence is the agent's, not the ruling's: the maintainer to
  confirm.*
- AJ-E305's text (E3) and AJ-E2503's (E25) point here.

**Why.** New session is the daily action and the spec's ⌘N; a new project
is rarer and is one Shift away. The ruling takes ⌘⇧N for New project, so
the centre needed another key; the bell stays one click away.

- Risk: muscle memory for ⌘N (New project) and ⌘⇧N (notifications) from
  0.1.x and the 0.2 nightlies; the ? sheet lists the keys.
- Evidence: vitest `src/app-keys.test.tsx` (the three keys open their own
  sheet and nothing else; the typing rule holds for each),
  `src/components/palette-commands.test.tsx`; Playwright
  `tests/visual/keyboard-flows.spec.ts` ("launch keys — ⌘N New session,
  ⌘⇧N New project, ⌥⌘N notifications (D-50)"), and flow (b) by ⌘⇧N in
  `new-project.spec.ts` and `a11y.spec.ts`.

### D-51 A switch offers this project's notes — SETTLED (2026-10-28)

**Ruling.** The maintainer, 2026-10-28, on the switch lab's finding that
Claude Code's auto memory doesn't travel (after A→B, account B no longer
had the codename memory A had saved): "Yes: the switch check offers to
copy this project's memory to the new account, the same way it offers
missing MCP servers and skills, and copies only with my approval."

**What changed.**

- A tool's per-project memory is an adapter capability
  (`HarnessAdapter::keeps_project_memory`, `project_memory`,
  `add_project_memory`): the adapter says whether its tool keeps notes
  for a project, and lists, reads and writes them through one shared
  module (`juggler_adapter::memory`). Claude Code implements it
  (`projects/<project>/memory/`: `MEMORY.md` and one file per note);
  no other tool does yet. Nothing outside the adapters names a tool.
- The switch's set-up check offers them as one more row of the same
  list, only when the source has notes for this project and the target
  lacks some: "Work Max's notes for this project (3) aren't on Personal:
  copy them?". It is never ticked for the user; nothing is copied
  unless they tick it.
- A copy adds only the missing notes, as new files only the user can
  read, and adds the index lines for what the target's index doesn't
  list yet, never one twice. A note the target has with other words is
  a conflict: kept as it is, and the row and the result say so. Only
  plain note files directly in the notes folder are read or written (no
  links, no `..`, no hidden files or subfolders).
- The copy is recorded like any set-up and undone from the same place:
  the undo takes out the index lines it added and the notes it made,
  only while each note is as it was made.
- A target whose tool keeps no notes (Codex) is offered them in the
  handover instead, the same row, unticked: "Work Max's notes for this
  project (2): include them in the handover?". *Built 2026-10-28 (it was
  left for later the same day, the agent's call):* the tick travels with
  the switch itself (`switch_execute`'s `approved`, the offer ids the
  switch carries out; the rest of the ticks are still set up beforehand),
  and the switch quotes each note's text in the handover file under its
  own heading, after the conversation and the rules files. Every note
  goes through the keys check the handover applies to quoted text; a note
  it finds a key, token or password in is left out whole, and the row and
  the handover say which. Nothing is written to the other tool's files,
  so there's nothing to undo; What's carried and the last step follow the
  tick (unticked, the notes stay with their own account).
- AJ-E1542's text (E15) points here; the user guide's switching page has
  **This project's notes**.

**Why.** The notes are what the tool learned about the project; a new
account that starts without them repeats questions the user already
answered. They are the user's own files on this Mac, like a skill, so
they are offered the same way, with the same undo.

- Risk: a copied note goes stale on one account while the other is
  edited; a later switch offers only the notes still missing, and says
  which differ.
- Evidence: `cargo test -p juggler-adapters --test claude_memory`
  (capability, merge, conflict, undo, private files, confinement),
  `cargo test -p juggler-app --test switch_memory` (offer, approval,
  apply, undo, a tool without notes), `--test switch_notes_handover`
  (the handover offer, the quote with the tick only, a note with a key
  left out), the `memory` unit tests in `juggler-adapter` and
  `juggler-app`; vitest `src/components/switch-notes.test.tsx`; live,
  the switching lab's notes suite (`just switch-lab-notes`, lab 21 in
  `docs/qa/evidence/AJ-E1539/lab-2026-10-28.md`): a planted note
  answered on B after the ticked copy, gone after its undo, and answered
  by Codex from the handover.

### D-52 Windows and Linux each get a dedicated first release, then ship in every release — SETTLED (2026-10-29)

**Ruling.** The maintainer, 2026-10-29: "Can you add in our global planner
of all the features and future versions, special releases for both Windows
and Linux separately." Earlier the same day, on why: "we have a lot of
specialized process monitoring, special desktop capabilities that work
separately for each OS … I am not saying we will not build them but I feel
they are massive and require their own projects and releases." And, on the
shape: "it is fine if its part of the same releases, but initial ones,
because we have to actually build and setup VM and test it and build
specialized capabilities for each, requires a dedicated release per OS."
and "Once we make the initial release than every feature is built all the
time for each OS."

**What changed.**

- **A dedicated first release per OS.** Windows and Linux each get one
  bring-up release: set up the VM and lab, build that OS's own
  capabilities (the OS seams), test it, and ship its first Beta. That is
  the per-OS project: [E26 — AI Juggler for Windows](../tasks/E26-windows-release.md)
  (AJ-E2601–E2616) and [E27 — AI Juggler for Linux](../tasks/E27-linux-release.md)
  (AJ-E2701–E2715), grounded in the readiness audit
  (`docs/research/cross-platform-readiness.md`). Its Beta gate is AJ-E2615
  / AJ-E2714.
- **Then every release.** After its first release an OS joins the same
  releases as macOS: one version stream (D-20 stands), the same channels
  (Nightly, Beta, Stable) and the same promotion rules (D-24). Every
  nightly builds, signs and publishes every shipped OS; one promote moves
  every OS's build of a version together; each channel keeps one feed with
  an entry per OS. There is no separate release line, version stream or
  channel position per OS, and no OS lags behind (AJ-E2616 / AJ-E2715).
- **Every feature on every shipped OS.** From an OS's first release on, a
  feature is built and tested for it all the time: the Definition of Done
  (`docs/plan/QUALITY.md` §2) says a task is done only when it works on
  every shipped OS, or is marked unsupported there with the reason, on
  screen and in the docs.
- Today macOS is the only OS shipped. Until an OS's first release, a macOS
  release never waits for its work and never claims it; CI's
  `build-windows` and `build-linux` jobs stay as compile guards for shared
  code (Linux also runs the workspace tests in `verify`).
- The plan's milestone table gains rows **W** and **L** beside M0–M8;
  M7-5 ("Windows/Linux bring-up begins") now keeps only the compile guards
  and points to E26 and E27 (`docs/plan/EPICS.md`). SPEC §1's platform
  row, §14's table and §15's decision 7, and `docs/RELEASING.md`, say the
  same.
- *The agents' reading, the maintainer to confirm:* once an OS ships, a
  `blocker` on any shipped OS stops the promotion of that version for
  every OS (D-24 applied across OSes), because every release ships every
  OS together.
- Left open for the maintainer in the first task of each epic (AJ-E2601,
  AJ-E2701): packaging (Windows: NSIS, MSI, MSIX or the Store, WinGet;
  Linux: AppImage, deb, rpm, Flatpak, Snap, and a package repository),
  signing, scope (architectures, Windows versions, WSL; Linux
  distributions, desktops and display servers), the Windows data folder,
  and which OS goes first and when. Windows' timing is settled by D-53
  (its first release comes before 1.0); Linux's stays open.
- The architecture rule is unchanged and now has a home per OS: OS code
  lives behind the OS seams (`juggler-platform`, the audited per-OS shims,
  the adapters), never as a per-OS branch in shared code; a seam shared by
  both systems is built once (E26's intro names each one's owner) and the
  platform guard lint's allowlist only shrinks.

**Why.** What makes AI Juggler useful (watching and stopping process
trees, finding and focusing desktop apps, keeping the computer awake, the
system's credential store, notifications, packaging and updates) is
different work on each system, and its first version needs a VM, a lab
and its own tests: too much to fold into a macOS release. Once that
foundation exists, one release flow keeps every OS current; separate
lines would let an OS fall behind.

- Risk: shared code drifts back to macOS-only assumptions before the
  bring-ups. The platform guard lint and the two compile guards stay
  required on every change, and the seams already built (the agent bridge,
  driven sessions and hand-over on `juggler-platform`) keep their honest
  "not on this system yet" answers.
- Risk: after an OS ships, its failures hold every release and every task
  costs more. That is the price of no OS lagging behind; the per-OS CI
  jobs must stay fast, and "unsupported on this OS, because …" is allowed
  only with its reason shown.
- Evidence: the two epic files; `python3 scripts/check_task_counts.py`
  (the catalog, the file map and the plan's count agree with the epic
  files and this log).

### D-53 1.0 comes only after a successful Windows release — SETTLED (2026-10-29)

**Ruling.** The maintainer, 2026-10-29, on the roadmap: "I think we should
only call version 1.0 after succesful Windows release".

**What changed.**

- The order is: macOS 0.x releases → Windows' dedicated first release
  (E26, D-52) passes its Beta gate (AJ-E2615) → only then 1.0. Windows'
  bring-up is no longer "after macOS 1.0" (SPEC §15 decision 7, as
  refined by D-52): it is a condition of 1.0.
- 1.0 (M8, Gate V8) therefore carries Windows as a shipped OS: its
  regression matrix and Stable channel cover macOS and Windows, built,
  signed and published by the same flow (D-52).
- Linux wasn't named: its first release (E27) stays planned with its
  timing open, and is not a condition of 1.0 unless the maintainer says
  so.
- Updated: SPEC §1 (platform row), §14 (the 1.0 row), §15 decision 7's
  note; `docs/plan/EPICS.md` rows M8 and W and M8-4's acceptance; E26 and
  E27's order-and-timing rows; the README's Windows and Linux lines.

**Why.** "1.0" is the promise that AI Juggler is complete and stable for
the people it's for; a version that can't run on Windows isn't that yet.

- Risk: 1.0 moves later by the length of the Windows bring-up. The macOS
  0.x line keeps shipping meanwhile (D-52: a macOS release never waits
  for Windows work), so users don't wait; only the number does.
- Evidence: this entry; `python3 scripts/check_task_counts.py`.

### D-54 Finding your way: Projects, Pools and Tasks in the header, a visible grouping switch, a Projects screen and a Tasks screen — SETTLED (2026-10-29)

**Ruling.** The maintainer, 2026-10-29, on the 0.2.0 walk: "Also where is
the projects ??? … We should have some way to group sessions also by
projects. maybe that is what we are missing a top filter or a tab or flag,
that switching grouping between : Account, App (current) and project …
Also Where is tasks/ epics ???" On the approved design
([`docs/design/finding-your-way-2026-10-29.html`](../design/finding-your-way-2026-10-29.html),
§1, §3 and §4): "Put the whole redesign in 0.3. Header: OK as proposed."

**What changed (E28, 0.3).**

- **The header** is **Home · Projects · Pools · Tasks · Accounts · Usage ·
  History** (was Home · Accounts · Usage · History: D-25 as amended by
  AJ-E1021 and AJ-E2507). The separate page title goes: the highlighted
  tab is the title (`aria-current="page"`, and the window's title says
  "AI Juggler · Projects"). A page below a screen (a project, a pool, a
  session, a subagent) names where it is in its own breadcrumb
  ("Projects › storefront"). Processes, This Mac and Settings stay in your
  menu (AJ-E2507). Keys: ⌘⇧P Projects, ⌘⇧O Pools, ⌘⇧T Tasks and ⌘⇧Y
  History, beside the existing ⌘0 Home, ⌘⇧A Accounts and ⌘⇧U Usage; each
  tab's tooltip names its key. *Corrected 2026-10-30 (the 0.3 polish):
  this line listed ⌘⇧H for History, but ⌘⇧H is Continue on another
  account; History takes ⌘⇧Y, a letter like the other tabs (numbered tabs
  would take ⌘1–9 from the list's places, AJ-E2104).* *The keys are the
  agents' choice (free in `ui/src/lib/shortcuts.ts`), the maintainer to
  confirm.* (AJ-E2803)
- **The rail's grouping is a visible switch**, App · Project · Account ·
  Pool, above Needs you, in place of the unlabelled icon and the View
  menu's Group by. App (the place: an app and its profile) stays the
  default (D-36). The switch remembers the choice per Mac. Pool shows
  once any pool has members besides a project's own (before, Group by
  Pool was greyed out "once you make a pool", though every project
  already has one, D-33). (AJ-E2802)
- **A Projects screen**: each project on one line, the same way: name,
  folder, what needs you, sessions working, open tasks, this week's
  tokens. Sorted by recent activity, searchable, paged. (AJ-E2804)
- **A project page with everything about it**: "Projects › storefront",
  its folder and branch, what asks you and what works, and the tabs
  **Overview · Sessions · Tasks · Pool · Subagents · Usage · History**
  (each with its count where it has one), Overview first with its four
  figures (open sessions and apps, tasks by state, this week's tokens,
  accounts used). Before: Sessions · Overview · Usage. (AJ-E2805)
- **A Tasks screen across every project**: by state (Ready, In progress,
  In review, Blocked; To do, Done and Cancelled one click away) as a
  Board, and the plan (epics → stories → tasks) as a second view,
  filtered by project, pool or holder, searchable. D-44 stands: agents
  write tasks; the screen shows and tracks them and offers only the four
  basic actions. Review items stay in Needs you too. (AJ-E2806)

**Why.** Things existed but had no door (the design's §0): grouping by
project, pool or account hid behind an unlabelled icon; projects had no
header entry (only that grouping or ⌘K); a pool's page opened from
Settings › Agent access or a Needs you card; tasks and epics lived only on
a pool's page. Folding the title into the tab makes room for three more
doors in a header that already wrapped at 1280 px.

- Risk: seven tabs, New session, the bell and the avatar at 1024 px. The
  header must not wrap at 1024×700 (the Tauri minimum is 1024×680); the
  nav's labels never truncate, and the gallery captures it at 1024 and
  1280 in both themes.
- Risk: a screen reader no longer hears a separate heading for the
  screen. Each screen keeps a visually hidden `<h1>` with its name, so
  the heading outline is unchanged.
- Risk: a list across every pool's tasks grows without end. It is paged
  by keyset cursor like the pool's own list (`tasks_list`), never
  loaded whole.
- Evidence: this entry and the approval record; E28's AJ-E2802–E2806,
  each with its evidence path under `docs/qa/evidence/<id>/`;
  `python3 scripts/check_task_counts.py`.

### D-55 A pool is one live canvas you watch and edit in place; a Pools screen; your layout is remembered — SETTLED (2026-10-29)

**Ruling.** The maintainer, 2026-10-29: "we need to have dedicated section
for pools. BEcause pool page should have dual purpose, a view of all of
the apps in pools, showing them, their statuses, and configuration of
pools. Pools requires a really very interactive view. I am not saying you
shouldn't have group by pools, keep that … if someone creates a pool, they
want to see interactions, how they configured in the pool, alerts within
the pool" and "In same place where you view you should create, edit
manage pool items and same view, there is no reason to have different
screens. Think how diagram dashboards are." On the approved design (§5):
"Pool canvas: I arrange nodes and it remembers, with an automatic first
layout."

**What changed (E28, 0.3).**

- **A Pools screen** (the header's Pools): a card per pool with a small
  map of its members, its name, how many members, what asks you and how
  many tasks move; a project's own pool says "(project pool)". New pool
  is on the screen. (AJ-E2807)
- **A pool's page is its canvas.** No separate view and setup screens:
  members are nodes (the session's name, Lead when it leads, account ·
  app, its state and what it's on); interactions are edges (a task given,
  messages, an ask), each drawn its own way and named for screen readers;
  alerts sit on the node or edge they concern, with their answers right
  there (an ask: Allow once · Always · Deny, the same answer as in Needs
  you, D-28; a held message: Deliver). The page's tabs are Canvas · Tasks ·
  Messages; the members and access tabs fold into the canvas and its
  inspector. (AJ-E2808)
- **Edit in place.** Drag a session from the palette ("Add a session")
  onto the canvas to add it, or onto empty space to start a new pool.
  Select the pool, a member or an edge and the inspector shows it and
  changes it: the pool's members and lead, what agents may do (D-28's
  level), delivery (D-29), the rules you granted (each one can be taken
  back), what notifies you, and a live feed; a member's tasks, messages,
  usage and rules; an edge's messages and tasks. Settings › Agent access
  stays the one page of every pool's levels and rules (D-28).
- **Your layout is remembered.** The first layout is automatic (the lead
  on top, members below, the same input always giving the same picture);
  nodes you drag stay where you put them, across restarts; a member who
  joins later is placed automatically without moving the ones you placed;
  "Arrange automatically" starts over, with Undo. *The agents' reading,
  the maintainer to confirm:* positions are kept per Mac, like Your order
  (D-47), since a pool that spans Macs (D-32) is drawn on screens of
  different sizes.
- **Group by Pool stays** in the rail (D-54's switch).
- The hard lines stand: only the user changes pools, levels and rules
  (D-28); adding a session to a pool never starts one, and agents never
  start sessions (D-31).

**Why.** Someone who makes a pool wants to see who is in it, what they do
to each other, how it is set up and what waits on them, and change it
where they see it, as a diagram dashboard does; two screens for the same
pool split that.

- Risk: the canvas is the largest piece of the redesign. It is built on
  the existing pool, message and task commands; what it adds is the
  layout store and the edges' read.
- Risk: dragging is not accessible to everyone (WCAG 2.2, 2.5.7 Dragging
  Movements). Every drag has a keyboard and menu equivalent (move a
  node with ⌥ and the arrows; "Add to this pool…" and "Move to pool…" in
  menus), and the canvas has a list view of the same members and edges.
- Risk: a busy pool draws many edges. Edges between the same two members
  merge into one with a count; the canvas holds 50 members within its
  frame budget.
- Evidence: the approval record; E28's AJ-E2807 and AJ-E2808, with their
  evidence under `docs/qa/evidence/<id>/`.

### D-56 Subagents, around what users want from them: what runs, what failed, what it cost — SETTLED (2026-10-29)

**Ruling.** The maintainer, 2026-10-29: "Subagents are really poorly
implemented … it is listing 437 subagents … it makes no sense to show all
of them as one. We need to have filters for currently active, history of,
search them … some of the subagents are indented ??? what does that mean
??? … if so we should have tree like lines. Also we should have better
breadcrumbs for subagent, also we should have section for subagent usage
and processes too … Remember these subagents need to be useful, for users,
think why would users want to view subagents in our app ?? Possibly to see
token usage, resource usage, what processes each subagent started. Also we
should have a summary of subagent is doing. maybe original prompt given."
On the approved design (§6, §7): "Put the whole redesign in 0.3."

**What changed (E28, 0.3).**

- **Why someone opens it** sets the order: something still running or
  stuck after the session looks idle; why the session is expensive; what
  got delegated and what failed; what a background subagent produced;
  which one started a process. Claude Code forgets finished subagents
  after 30 seconds and shows no cost per subagent, so the lasting record
  is AI Juggler's reason to show them.
- **The Subagents tab** opens with one line ("437 subagents · 3 running ·
  2 failed · 41% of this session's tokens") and the filters **Running ·
  Needs attention · All**, a search (task, prompt, result, file), Type and
  Sort; it opens on Running when anything runs. Subagents are **grouped
  under the message that started them** ("You asked: "fix the totals…" ·
  14:02 · 6 subagents · 2 running · 1.2M"); older groups fold. **Tree
  lines** (├ └ │) show who started whom, in place of the unexplained
  indent; a parent's tokens include its children's, its own on hover.
  Windowed and paged: never all 437 at once. (AJ-E2810)
- **A subagent's detail**, with a breadcrumb back through its parents
  ("Fix the cart totals › Subagents › Audit the cart store › Read the tax
  tables", Esc goes back): the task it was given (its whole prompt one
  click away), its result (or "It's still running…", or its failure in one
  line), its work (tool uses by kind, lines added and removed, files, its
  conversation), its usage (tokens, an estimated cost, its share of the
  session) and the processes it started, marked **probably** (matched from
  the commands it ran). Stop says honestly what AI Juggler can't do: it
  can't stop one subagent inside a Claude Code session it doesn't drive,
  and says how to in Claude Code. (AJ-E2811)
- **An incremental index.** The 437-subagent session has about 700 MB of
  subagent records, and today each page re-reads them (the readers are
  kept in memory for the last 8 sessions and lost on restart). A small
  saved index, updated as the files grow, makes the tab open at once and
  page. (AJ-E2809)
- **Honest data per tool**, said on screen where it differs (the design's
  §7): task, state, times and who started it are exact for every tool;
  prompt and result exact for Claude Code and Codex, where recorded for
  Kimi Code, Grok Build and OpenCode; tokens, model and cost exact for
  Claude Code, part of the session's total for Codex (shown as such),
  exact and separate where recorded for the others; tools, lines and files
  exact for Claude Code and derived for the others; processes "probably"
  everywhere; the CPU and memory of a subagent itself is not possible
  (every subagent runs inside its tool's one process), and the screen says
  so instead of showing a number.
- **No double counting**: a subagent's tokens are a split of its session's
  total and show as a share of it. **"Running" stays truthful**: a
  subagent with no end record after its session ends reads "Unknown",
  never a guess (D-06, as `SubagentStatus` already says); a quiet one
  shows its last activity.
- **Cross-links**: the session's Usage tab shows the subagents' share and
  their most expensive; its Processes tab names the subagent that probably
  started a process; the project page has a Subagents tab across its
  sessions. (AJ-E2812)
- The adapter contract grows (`juggler_adapter::subagents`): each tool's
  details, in its adapter only (ADR-0002), with the conformance kit
  checking that every adapter answers each new capability. D-48 stands:
  one Subagents view, one reader for the row's count and the tab.

**Why.** A flat list of 437 rows answers none of the questions people
open it with. What they want is what is still running, what failed, what
it cost, what it was asked and what it left behind, and the record
outlives the tool's own memory of it.

- Risk: a prompt or a result can hold a key or a password. Both are
  redacted (D-14) before they are indexed or shown, and the index keeps
  only what the screen shows.
- Risk: "probably" is wrong sometimes (two subagents ran the same
  command). It is a label, never a basis for an action: nothing is stopped
  because of the match, and the Processes tab stops processes as it does
  today.
- Risk: the index grows with every session. It is bounded (one row per
  subagent, prompt and result clipped), pruned with the session's own
  records, and rebuilt from the tools' files if it is lost.
- Evidence: the approval record; E28's AJ-E2809–E2812, with their
  evidence under `docs/qa/evidence/<id>/`.

### D-57 Every new or changed screen is critiqued for design quality, with shared controls and every popover captured — SETTLED (2026-10-29)

**Ruling.** The maintainer, 2026-10-29, on the rail's View menu: "this
screen is to bland, I mean look at it, ugly what happened with UI/UX
quality reviews ??" On the approved design (§2, §8): "Put the whole
redesign in 0.3."

**What changed (E28, 0.3).**

- **A design critique is part of done.** Every new or changed screen gets
  a short written critique next to its screenshots on the gallery's review
  page, against the app's best screens (the row menus, the rail's order
  menu, Usage and Processes), before the maintainer sees it. Its
  checklist: one alignment grid; a clear hierarchy (section titles,
  options, hints); consistent spacing; icons on menu and action lines; the
  shared controls, no system select, radio or checkbox; disabled states
  that say why; plain words, no internal ids; body 14 px and nothing under
  12 px; both themes, at 1280×800 and 1024×700. What it finds is fixed
  before the screen is called done. `docs/plan/QUALITY.md` §2 has the
  line. (AJ-E2814)
- **Shared controls** (AJ-E2801): one **choice line** (icon, label, hint
  under it, ✓ on the right), promoted from the order menu, for the View
  menu, the stop sheet's "What to stop" and Settings' choices; one
  **checkbox** and one **radio** in the accent colour with a clear
  disabled state, replacing the mix of system blue and purple in about 38
  files; one **picker** (the value and a chevron, opening a menu with ✓)
  replacing about 21 system selects (How it runs, History's filters, Open
  projects in, Add account). *The agents' addition:* a lint keeps native
  ones from coming back, with an allowlist that only shrinks.
- **The View menu, rebuilt** with them (AJ-E2802): Show (Quiet ones,
  Ended today, Subagents, Other Macs) and Only (App, Account, Project,
  each a sub-menu, never a system select), every line icon · label · hint
  · ✓, and Reset only when something changed. Group by moved to the rail's
  switch (D-54).
- **Every popover is captured** in the gallery, so none escapes review
  again; one that can't be is listed in the gallery's not-captured list
  with the reason.
- **The sweep's smaller fixes** (AJ-E2813): the limit dialog's orphan line
  and missing ×; New session's wrapped "Suggested" and text triangles;
  the tool menu covering its own button; Settings › General's squeezed
  card; Home's misaligned app buttons.

**Why.** Our gates checked "unchanged" (the visual baselines) and
"accessible" (the a11y gate), never "good": the View menu passed both
with two hint layouts, 12 px everywhere, system radios and selects and a
disabled option that looked selected, and it wasn't even captured.

- Risk: a critique is a judgement. The checklist and the named reference
  screens anchor it; the maintainer's review of the gallery stays the
  last word.
- Risk: replacing the native checkboxes, radios and selects (about 38
  files and 21 selects) can break keyboard and screen-reader behaviour
  the browser gave for free. The
  shared controls carry the roles and keys (radio groups move with the
  arrows, a picker is a menu button), and the a11y gate runs over every
  touched screen.
- Evidence: `docs/plan/QUALITY.md` §2; E28's AJ-E2801, AJ-E2802, AJ-E2813
  and AJ-E2814, with their evidence under `docs/qa/evidence/<id>/`.

### D-58 One local cache, sized by the machine, invalidated by stamp, the user's to clear — SETTLED (2026-10-30)

**Ruling.** The maintainer, 2026-10-30: "remember our tool is installed
on users machines. We are not exporting that data. So if you need to
store certain data for local caching purposes so our app is faster or
more capable, so be it. We can always options in settings where users
can disable that if they choose or if they want clear cache. But we
should be caching as much as possible to provide smooth experience, but
at the same time we need to have solid invalidation system of updating
it and managing. Like if our cache files get too big, our system should
automatically monitor that. Our system is going to be used on multiple
types of machines some lots of resource some very little so our system
should be smart about the usage of resources."

**What changed (0.3, ADR-0023).**

- **One cache system** (`features/cache`): a registry of local caches
  behind one trait, each with its plain name, place, size, and whether it
  can be trimmed an entry at a time or only whole. Registered: subagent
  lists, app icons, the search index. Never sent, every entry rebuilt
  from its source, owner-only, redacted first (D-14).
- **Invalidation by stamp:** each entry names its cache, format, the
  settings that shaped it and its source; any difference or a corrupt
  file drops it. Turning Last messages off drops the cached subagent
  prompts and results at once.
- **Sized by the machine:** 2 % of free disk between 64 MB and 2 GB (or a
  fixed 250 MB, 1 GB, 4 GB); under 5 GB free (or 5 % of a small disk) it
  trims to 64 MB and writes nothing new; memory caches scale with the
  Mac's memory. A cheap background pass a minute, least recently used
  first across caches; the whole-only search index only on low disk.
- **Settings › Advanced › Local cache:** the switch (off removes the
  files), the limit, Clear cache… (it says what gets slower) and each
  cache's size. Privacy's wording and claims say exactly what is kept.

**Why.** Three features kept files their own way, none measured
together, none aware of the machine, and Settings said "kept nowhere"
about text the subagent index kept.

- Risk: a cache that outlives a format or a setting shows stale words.
  Every read checks the stamp and drops a mismatch; a setting change
  purges what it shaped at once.
- Risk: monitoring costs more than it saves on a small Mac. One disk
  reading a minute; folder walks every 30 minutes or soon after writes,
  bounded per pass.
- Evidence: `crates/juggler-app/src/features/cache/tests.rs`,
  `crates/juggler-app/tests/local_cache.rs`; the gallery's
  `98-local-cache`.

### D-59 The roadmap to 1.0, and 0.4's scope; a bug in a shipped release goes to its patch line — SETTLED (2026-10-30)

**Ruling.** The maintainer, 2026-10-30, after 0.3.0 reached Beta:
"Actually any bugs I find in 0.3 should got to 0.3.* that is how this
works", then, on the proposed roadmap and 0.4's intent: "Yes, lock it
in".

**What changed.**

- **The versions to 1.0** ([`docs/plan/ROADMAP.md`](../plan/ROADMAP.md)):
  0.4 trust and the finished basics; 0.5 more tools, and teams; 0.6 the
  first Stable; 0.7 Windows' first release (E26); 0.8 Linux's (E27);
  1.0 after Windows has succeeded (D-53).
- **0.4's intent:** AI Juggler trustworthy and complete for daily use:
  secure enough to recommend (E20), the spec's promises for the core
  workflows actually there (E29, from `docs/review/spec-gap-audit.md`),
  and proven on real tools (AJ-E1305, AJ-E2301, AJ-E808, AJ-E710).
- **Patch lines:** a bug in a shipped release ships in that release's
  patch line (0.3.1, 0.3.2…) from `release/0.3` through `main`; only
  planned work waits for the next minor. The next minor is built on its
  own branch (`release/0.4`, version 0.4.0) and merged into `main` once;
  each patch is merged into it too.
- **The first Stable is 0.6,** not 0.1 as planned on 2026-10-23: the
  releases since moved faster than the plan, and a Stable should sit on
  0.4's security pass and live proof.

**Why.** The written plan (`docs/plan/EPICS.md`'s M-milestones) no
longer matched the releases, and 0.4 had no stated purpose; the gap
audit's still-missing items had no tasks; and fixes for a shipped
release need a home that isn't the next minor.

- Risk: two lines in flight (0.3.x on `main`, 0.4 on its branch) drift
  apart. Every patch merged into `main` is merged into `release/0.4` the
  same day.
- Risk: 0.4 grows without end. Its scope is this list; anything new goes
  to 0.5 or later unless the maintainer moves it.

### D-60 Deleting launch settings keeps their sessions — SETTLED (2026-10-30, 0.3.1)

**Ruling.** A data-loss bug found while writing E29 (AJ-E2907's check of
`ProfileRow.tsx`): one click on the bin deleted launch settings, and the
sessions table's `ON DELETE CASCADE` took every session made with them
out of History. The maintainer, 2026-10-30: "any bugs I find in 0.3
should got to 0.3.*" (D-59), so the fix ships in 0.3.1. Removing an
account already kept its history (AJ-E1501, v30); launch settings now
work the same way.

**What changed (0.3.1).** v39 adds `launch_recipes.removed_at`. Deleting
marks it: the settings leave every list and start nothing, History still
names them, and their usage footprints go. While a session made with
them is open the delete is refused, naming it. The bin asks first and
says the sessions stay.

**Why.** History is the user's record of their work; nothing a user
does to tidy their setup should erase it.

- Risk: a removed row lingers forever. It is a few hundred bytes per
  launch setting, the same trade AJ-E1501 made for accounts.
- Evidence: `crates/juggler-core/tests/storage_roundtrip.rs`
  ("profile_update_and_remove"), `crates/juggler-app/tests/manage_accounts.rs`
  ("deleting_launch_settings_keeps_their_sessions_and_waits_for_open_ones"),
  `ui/src/screens/accounts/delete-launch-settings.test.tsx`, the
  gallery's `41-policy`.

### D-61 Pools are redesigned in 0.4, research and a reviewed proposal first — SETTLED (2026-10-30)

**Ruling.** The maintainer, 2026-10-30, on 0.3.0's new-pool screen (E30's
source quotes it in full): pools should be general or restricted to one
or several projects; members can be a session, an app or account, or a
whole Mac; a wizard with templates beside the manual setup; "Have you
fully validated and researched capabilities and possibilities from
multiple real world use cases …". Then: "Add it to 0.4".

**What changed.** 0.4 gains E30. Its first task (AJ-E3001) researches
real use and each tool's capability, proposes the model (scope, member
types, roles and access, communication, auto-join, the move from today's
pools) and the creation flow, and goes to the maintainer as a proposal;
the build tasks are written from what's approved.

**Why.** 0.3's pools were built without the spike that should have
settled their model (AJ-E1701): members are single sessions AI Juggler
started, the add list hides why others can't join, and nothing helps a
user start.

### D-62 The 0.4 designs are approved, and every combination is validated by real use — SETTLED (2026-10-30)

**Ruling.** The maintainer reviewed the 0.4 design review (pools, links,
Account and App, design principles; the research is in
`docs/research/pools-model.md`, `relations-map.md`,
`entity-model-audit.md` and `docs/design/PRINCIPLES.md`) and approved
all 24 recommendations: "Yes 0.4 designs are approved." In the same
message: "When you start implementing, it will be very important to
validate and test every combination of those options. So make sure you
systematically validate them, you should have a comprehensive process to
validate them, not just in automated way, but from user workflow
perspective. Real example use cases of how user would use it, this needs
to be part of your plan for 0.4."

**What is settled.**

*Account and App (amends D-35, D-36, SPEC §3 and §9.1, the guide).*
1. One word per thing: Account is a subscription; App is a desktop or CLI
   app, or one of its profiles ("Claude app · b-work"); Tool is the
   product (Claude Code, Codex); Project is a code project; Session is a
   chat in an App, and through it on an Account.
2. A CLI App is its tool plus its folder; the terminal it runs in is a
   detail of a session.
3. The Claude app and Claude Code on the same folder are two Apps on one
   Account.
4. Accounts and Apps are stored (two additive tables, 0.4). An Account is
   keyed by the vendor's sign-in, so one plan never splits in two.
5. Claude app profiles that aren't running are found by listing their
   folder names, never their contents; asked once on the App page, with a
   line on the Privacy page.
6. An Account has its own name, renamable: by default its team, else its
   plan, else the masked email.
7. An App page and an Account page; every name on screen opens its own
   page (the App grouping opens the App, an account name the Account).

*Pools (E30; the proposal's "Profile" member is App, its "App" member is
Tool).*
8. Scope: every project, or one or several picked.
9. Six member types: Session, App (its future sessions join by
   themselves), Account, Tool, Mac, everyone in scope. Mac members go
   live with pools across Macs (AJ-E1705).
10. A session can be in several pools.
11. Overlap: inside one pool the most specific member wins (Session, App,
    Account, Tool, Mac, everyone); across pools each pool's rules govern
    what happens in it; a sealed pool beats them all.
12. Roles Lead, Member, Reviewer (new) and Observer; D-28's levels per
    pool, and a member may carry its own level. No free-form roles yet.
13. Who may talk to whom: allowed, ask first or blocked, per role pair,
    any single connection changeable; built after a lab proves it can be
    enforced per session.
14. Sealed: its sessions are in no other pool and nothing leaves
    (messages, docs), Claude's own cross-session messages included.
15. Sessions other apps run can be members marked Watched: shown, with no
    tools or rules, and a "Continue in AI Juggler" action. Joining from
    anywhere comes later, after its own design record.
16. Today's pools move over with nothing lost (project pools become that
    project's scope with everyone in scope; messages, tasks, rules,
    history and layouts stay).
17. OpenCode and Grok Build get the agent tools through their own
    per-launch config once a lab proves it loads without prompts; Kimi
    Code stays on its shell.
18. New pool opens a wizard with templates (writer and reviewer, feature
    team, across repositories, a reviewer for everything, rules by
    account, a build Mac, a sealed client project, scouts, blank); "Set
    up by hand" is one click away and the empty canvas teaches the first
    step.

*Everything links (E31).*
19. A relation to one thing is a chip in the page header; a relation to
    many is a tab with a count.
20. One list and one row everywhere for related items, kept fast by new
    indexes and a relation-count cache (D-58).
21. Default order: needs you, working, open, active in the last 7 days,
    then the rest; search past 8 items; pickers show Open now, Recent and
    In this project before All.

*Design.*
22. The 14 principles in `docs/design/PRINCIPLES.md` are adopted; every
    UI change is scored against them.
23. New colours for both themes (cards apart from the page, four text
    levels, labels dimmer than values, every level contrast-checked) ship
    in 0.3.2, since they fix readability on every screen.
24. New session is redesigned in 0.4: it opens with the usual choice made
    and stated, one button, Change folder and Change app one step away,
    rare options folded.

*Validation.* 0.4 is validated by the process in
`docs/qa/0.4-validation-plan.md`: every option combination that changes
behaviour is run against an independent expectation, and every approved
decision is walked by hand as a real user's use case in the Dev edition
app, scored, before its task is done and again on the release candidate.
E33 holds that work as tasks.

**Order.** The words and the stored Account and App (E32), then the pages
and links (E31), then pools (E30); validation (E33) runs with each, not
after.

**Why.** The proposal answered the maintainer's questions from real use
and each tool's documented capability. The validation clause exists
because 0.3's pools, banners and switch from the Claude app passed their
suites and still failed the maintainer's first real use.

### D-63 Open starts an app that isn't running; Keep alive per app and profile — SETTLED (2026-10-31, 0.3.3)

**Ruling.** The maintainer, 2026-10-31: "Clicking on the open in the app
should start the app if its not running", and each app gets a setting
"like a keep alive" that restarts it when it isn't running, crashed or
was shut down. Investigated first: it was never built. `desktop_launch`
(AJ-E413) had no caller, Home's Open and the rail's only brought a running
app forward, and crash restarts covered only AI Juggler's own sessions
(AJ-E1509). "Both for 0.3.3."

**What changed (0.3.3).**
- AI Juggler remembers the desktop apps and profiles it sees running
  (`features::places`; the live view's full scan, at most once a minute):
  the bundle, the instance folder it was given, the sessions open in it.
  At most 32; forgotten after 90 days unseen unless kept alive. The
  window's setting writer can't change the record (it names a program).
- **Open** starts one that isn't running, on the same profile, in front:
  Home (a tile for each kept-alive app that's down), Settings › Desktop
  apps, an ended session's page ("Open in {app}"; Codex opens the thread
  by its link).
- **Keep alive** (Settings › Desktop apps, the rail's place menu) starts
  it again when it stops, behind the app in front. SPEC §1's third
  recorded amendment says when it never does.

**Why.** The desktop is where the work runs; an app that quit or crashed
unnoticed is work stopped. A relaunch changes no account and no content:
it is the app the user had open, the way they had it.

- Risk: an app whose executable was swapped is started by AI Juggler.
  Every start checks the bundle is still that app's and its executable
  is one no other user can change (`juggler-platform::file_trust`).
- Risk: a relaunch fights the user (they quit it on purpose). It is off
  until turned on per app; every start is a notice with the way to turn
  it off; three in 10 minutes pause it; a stop in AI Juggler pauses it.
- Not done: a desktop app's own sign-in isn't read (its data is the
  app's); a signed-out profile starts and shows its own sign-in.
- Evidence: `crates/juggler-app/src/features/places/` (tests),
  `crates/juggler-platform/src/apps.rs`,
  `ui/src/screens/settings/keep-alive.test.tsx`, the hand walk in
  `docs/qa/0.3.3-walk.md`.

### D-64 The rail's App grouping is about apps: inactive apps, and each app's last inactive sessions under it — SETTLED (2026-11-01, 0.3.4)

**Ruling.** The maintainer, testing 0.3.3 after a Claude app profile quit
overnight and vanished from the rail, with no place to start it: "When you
are on App tab, everything should be related to apps, so innactive there
should show innactive apps, that includes both Desktop and CLI. As far as
innactive sessions they should be grouped under the app … a short link
'last 3 innactive' which when clicked shows inline last 3 innactive
sessions within that app. If they want full list they can go to app
dedicated page … left navbar is for quick navigation, most recent used,
and thing user do a lot."

**What is settled.**
1. In the App grouping, under Open now, **Inactive apps** lists every app
   AI Juggler knows with nothing open: a desktop app or profile not
   running (Start), a CLI app (tool and folder) with no open session (New
   session there). An app that quits moves there; it never vanishes.
2. An app's inactive sessions sit under that app: a short "Last 3
   inactive" link opens its three most recent inline; the full list is on
   the app's page. The rail never lists inactive sessions from everywhere
   in the App grouping.
3. Every app header has a menu: Start (closed) or Bring forward (running),
   Keep alive, its page. Home's Your apps shows closed apps too, with
   Start. No Restart of a running app (it would stop the sessions in it;
   Keep alive restarts one that quits). *Correction (2026-11-04, the
   decision audit): this point was the assistant's proposal, written down
   as settled before the maintainer ruled on it; the maintainer had asked
   for "a bunch of ways for user to quickly start or restart the app".
   Owed (ROADMAP's Decisions owed). 0.3.8 restarts an app that lost its
   window.*
4. The rail groups by App (D-62's grouping, built for 0.4) from 0.3.4, so
   CLI apps exist in it; the other screens' words follow in 0.4.

**Amends.** D-36 (the rail's "Also: inactive" line, in the App grouping),
D-47 (an app that quits keeps its place among the apps).

### D-65 0.5 and 0.6 merged: the first Stable is a 0.5.x; no per-release VoiceOver pass; the Floor planned for 0.5 — SETTLED (2026-11-02)

**Ruling.** The maintainer, 2026-11-02, on the roadmap: "we should remove
VoiceOver check on every release in 0.6. this is just going to require
manual work (mine) and it is going to bring very little benefit at this
point", "why can't we merge 0.6 and 0.5 and have 0.5 become our first
stable release ???? or one of the 0.5.* versions when we get to a fully
working stable one", and a new page "possibly as early as 0.5": every
App, session and pool in one live, zoomable visual, "you are the boss,
and agents are your company, and you are in the factory seeing all
agents work", with research, inspiration and examples before a design
is settled.

**What changed.**

- **0.5 holds 0.6's Stable work** ([`docs/plan/ROADMAP.md`](../plan/ROADMAP.md)):
  the load proof and cold start budget (AJ-E805), updates and release
  integrity (AJ-E1010), the gate packet (AJ-E807) and two weeks of the
  maintainer's use (AJ-E809). The first Stable is the 0.5.x release
  candidate that holds up; the Stable channel opens with it.
- **Windows is 0.6 and Linux 0.7** (were 0.7 and 0.8); 1.0 still waits
  for Windows' first release to succeed (D-53).
- **No manual VoiceOver pass per release** (AJ-E804 req. 3 dropped).
  Accessibility stays proven on every release by the automated gates:
  axe on every gallery state, keyboard traversals, contrast.
- **The Floor** joins 0.5: research and concepts first, shown to the
  maintainer, built once a design is approved.
- **Public promotion** is no longer an open decision (allowed since
  2026-10-31).

**Why.** 0.6 held only gates and use, no features: a version of its own
costs a whole release for work that fits beside 0.5's. A screen-reader
pass by hand on every release is the maintainer's time for a benefit the
automated gates mostly give.

- Risk: 0.5 carries new tools and a new page while becoming the Stable.
  The Stable is a 0.5.x, not 0.5.0, so 0.5's new work settles through its
  patch releases first; a tool not proven live by then is marked as a
  preview and never holds the Stable back.

**Amends.** D-59 (the versions to 1.0).

### D-66 Replies: desktop apps are answered in their own window; a richer conversation and an honest reply area are 0.5's — SETTLED (2026-11-03)

**Ruling.** The maintainer, 2026-11-03, on the research into replying to
sessions from AI Juggler ([`docs/research/reply-and-read.md`](../research/reply-and-read.md)):
"Plugin route is not worth it. We should have explanation that desktop
apps have this limitation , and if they wanted to chat from within here
they need to start sessions as CLI apps. Which we can offer that with our
switch capabilities. But what we can and should do improve our chat
content experience like we were proposing, so images, links and other
content from chat is rendered even better. And right there where chat
input is supposed to be we should have , a button like go to app and
respond ...etc". And the same day, on caching: "you can cache
conversations, images everything locally … it really comes down to
managing the cache and cleaning it up once it gets big".

**What changed.**

- **No reply into a desktop app's session from outside it.** The Claude
  app's chats and Cowork and ChatGPT's Codex app offer no way in, and
  scripting their windows is against their terms (ADR-0003); the plugin
  mod for the Code tab and the terminal permission relay are dropped.
- **Where the input would be**, such a session says so and offers **Go to
  app and respond** (that exact conversation, anything typed copied
  first) and **Continue here as CLI** (the switch), after which AI Juggler
  answers it (AJ-E3404).
- **The conversation is drawn as richly as the tools' own apps**: images,
  links opened after a confirmation, diffs, output, plans and to-dos,
  thinking, tokens and cost, subagents; find in it; one composer for the
  sessions AI Juggler runs or runs in its own terminal
  ([`docs/tasks/E34-reply-and-read.md`](../tasks/E34-reply-and-read.md), 0.5).
- **A standing rule: support every real way in, and keep looking.** The
  maintainer, the same day: "we should have this as a standing rule, that
  if we do stumble upon desktop app that does support some kind of
  standard or protocol to reply we should support it and utilized it,
  and this should be constantly explored". So whenever a desktop app (or
  a new version of one) offers a sanctioned way to send a reply into its
  sessions (a documented protocol such as ACP or an app-server, an MCP
  channel, an official URL scheme or SDK), AI Juggler supports it through
  that tool's adapter as one of its reply routes (AJ-E3403), and the
  reply area offers it. The tools' capability research
  (`docs/research/capabilities/`) checks every tool's reply surfaces
  again each release, and a new one is filed as a task in the next
  release.
- **Conversation content and images may be cached locally**, in a
  registered, clearable cache whose size is managed (D-58); this amends
  D-37's "kept nowhere" for the local cache.

**Why.** The sanctioned ways in reach only sessions AI Juggler runs; the
rest would cost a plugin install and a beta for little gain, while the
switch already turns any session into one AI Juggler can answer.

**Amends.** D-37 (local caching of conversation content), D-43 point 6
(the plugin's reply mod is not wanted).

### D-67 The Floor is built for 0.5.0: native wgpu, low-poly pixel art, every visual a signal, the tool's logo in each area's floor — SETTLED (2026-11-03)

**Ruling.** The maintainer, 2026-11-03, after the measured spike (Canvas 2D
in the webview against native wgpu): "Ok, let's go with native Wgpu". On
the first native prototype, four rules: each App's area looks distinct
and always favours its tool's look, each area has a sign or flag naming
its App, much of it is procedural, and the office feels good. On the
second: more model detail ("plant should look like a plan, desk like a
desk"), "We shouldn't allocate a whole column to just one app … I think
10 is good, but maybe we let this be a setting … max 2 rows of apps in a
single column", "Position consistancy is important, but things can move
around if space needed, but it should always move in same order … once
the design and type of a specific layout for a specific app area is
chosen it should stick", fun hover and click touches, and "the main
purpose of everything is to be an indicator of where its buys, where its
is stuck, where it is crashing, where it is overloaded. Which account is
about run out of usage". On the third: "it would be great if on the
floor of the area, as part of the carpet or floor you overlay 30 or 40%
transparency logo of the app so it is easily recognizable . But
otherwise looks great, let's go with it. Make it actually work within
0.5.0 , plan and spec it out fully", and then "I mean logo like : Codex,
Claude Code along with initials of the account".

**What changed.**

- **The Floor is a native window drawn with wgpu inside the Tauri app**
  ([ADR-0026](../adr/0026-the-floor-native-renderer.md)), not a page in
  the webview. It is low-poly 3D drawn as pixel art, and the view turns,
  tilts and zooms within limits.
- **Every visual is a signal**: working, waiting on you, stuck, crashed,
  done, subagents, App overload, unused Apps, an Account low or out, This
  Mac's load and red alert ([SPEC §9.7](../SPEC.md)).
- **Areas pack into cells**: at most 10 Apps a floor (a setting), at most
  two areas a column, placed first-fit in a fixed order. Each App's layout
  type and look are chosen once and kept; Re-create picks again.
- **Each area's floor carries the tool's logo and the initials of the
  App's Account** at 35% opacity. The mark is AI Juggler's own drawing of
  the tool (or its icon read at run time); nothing is bundled.
- **It ships in 0.5.0** as [E35](../tasks/E35-the-floor.md), on macOS.
  Windows (0.6) and Linux (0.7) get the window, input and visibility
  seams with their first releases (D-52).

**Why.** The spike measured native wgpu at about 1% of one core while
animating, against several times that for Canvas 2D in the webview. It
also draws nothing while covered or minimised. Round 2 measured 1.8% at
8 fps with shadows and 3D models.

- Risk: Tauri's window without a webview is behind its `unstable`
  feature, and Tauri passes such a window no input; ADR-0026 records the
  seam and the fallback.

**Amends.** D-65 (the Floor's "research and concepts first" is done; its
build is 0.5.0's).

### D-68 The Floor ships in 0.4, not 0.5.0 — SETTLED (2026-11-04)

**Ruling.** The maintainer, 2026-11-04: "I thought the Floor the game like
visualizer of agents ...etc is also going into 0.4?", and on being asked
again: "You asked me yesterday the same thing, and I chose 0.4". The
question of 2026-11-03 ("Bring the Floor plan into the 0.4 branch so it
ships on main with 0.4?", answered "Yes, bring it in") was read as the
plan's documents only; the maintainer meant the Floor itself.

**What changes.** E35 (AJ-E3501…AJ-E3514) moves from 0.5 into 0.4, whole:
the native wgpu window, the areas with their tool's logo and the
Account's initials, desks, subagents, the lobby, every visual a signal,
its walks and its gallery. 0.4 still ships whole (2026-11-02): the Floor
is one of its parts, validated as the rest (E33), and the 0.4.0 release
notes describe it. D-67's design rulings stand unchanged.

**Amends.** D-67 (its release: 0.4, not 0.5.0).

### D-69 Colour is the Apps'; other groupings get their own identifiers — SETTLED (2026-11-03)

**Ruling.** The maintainer, 2026-11-03, on the proposal that colour
belongs to Apps and an Account beside an App is neutral: "Yes I agree,
and you can use other identifiers, icons, tags for other types of
grouping". Recorded on 2026-11-04 by the decision audit; SPEC §9 cited it
as "D-62's colour ruling", which no entry held.

**What it means.** A row wears one colour, its App's. An Account beside
an App is neutral (a ring, or grey initials). Other groupings (project,
pool, Mac, tool) are told apart by their own identifiers: icons, marks
and tags, never a second colour.

**Amends.** D-62 (its colour wording).

### D-70 Pools across your Macs ship in 0.5 — SETTLED (2026-10-30)

**Ruling.** The roadmap the maintainer locked in on 2026-10-30 lists
pools across Macs after 0.4 (AJ-E1701, AJ-E1705), in 0.5. Recorded on
2026-11-04 by the decision audit: D-32 still said "in 0.2" and no entry
amended it.

**Amends.** D-32 (its release).

### D-71 A running app or profile can be restarted, after a confirm — SETTLED (2026-11-04)

**Ruling.** The maintainer, 2026-11-04, asked "Should a running app or
profile also get Restart (quit it, then start it again) in its menu and
on its page? It stops anything working in that app, so it would ask
first.": "Yes, with a confirm".

**What it means.** Restart sits in an app's or profile's menu, on its
page and in the Accounts screen's Apps section (AJ-E3208). It asks first,
naming what is still working in that app, then quits it gracefully and
starts it again with the same profile and folder (0.3.8's path). Ships
in 0.4 (AJ-E3209).

**Amends.** D-64 point 3.

### D-72 A task's session starts from a short pointer, not the whole brief — SETTLED (2026-11-04)

**Ruling.** The maintainer, 2026-11-04, choosing between the whole brief
as the first prompt (as built) and the labs' short pointer: "Short
pointer". The first prompt names the task ("Work on task 12: read it with
the task tool"); the session reads the brief through the task tool.
Nothing private shows in the process list, and a long brief is never cut.
Ships in 0.4 (AJ-E1907).

**Amends.** D-43 point 4, D-44 point 4.

### D-73 The Claude Code plugin for pool tasks is published with 0.5 — SETTLED (2026-11-04)

**Ruling.** The maintainer, 2026-11-04: "Publish it with 0.5". AJ-E1905
ships beside the app's releases from 0.5, documented as optional; it
works only while AI Juggler runs and says so otherwise. Not the reply
route dropped in D-66.

**Settles.** D-43 point 6.

### D-74 Hermes means Nous Research's Hermes Agent; Muse means Meta's `muse` CLI — SETTLED (2026-11-04)

**Ruling.** The maintainer, 2026-11-04, asked which tools were meant:
"Hermes Agent (Nous Research)" and "Muse CLI (Meta)". AJ-E1607 and
AJ-E1608 go ahead for 0.5 as written. The same day: "Also don't forget
about ZCode": ZCode (AJ-E1605, SPEC §4.3) stays first among 0.5's new
tools, its Stage-1 research re-verified before it's built.

### D-75 Report a bug and a debug mode come in 0.4 — SETTLED (2026-11-04)

**Ruling.** The maintainer, 2026-11-04, after 0.3.8's switch failure: "We
should also have a way to report bugs, and maybe offer some debugging info
or something." and "We should have a debug mode too".

- **Report a bug…** (AJ-E2911) from Help, Settings › About & updates and
  every failure screen. It gathers the version, the system, the failure's
  words and detail, the last switch's stages and timings and recent error
  lines, scrubbed as Export diagnostics is, and shows all of it before
  anything goes. AI Juggler sends nothing itself: the user opens a filled-in
  GitHub issue, copies the text or saves the diagnostics zip. Never message
  contents, paths with real names or credentials.
- **Debug mode** (AJ-E2912) in Settings › Advanced › Diagnostics, off by
  default: a detailed local log of switches and launches (steps, sizes,
  timings, the adapters' errors), never contents, bounded (2 × 8 MB), off
  by itself after 7 days, cleared in one click, part of a report while it
  has lines.
- Evidence: this entry; E29's AJ-E2911 and AJ-E2912.

### D-76 A switch can leave out the start of a very large conversation, as an advanced option — SETTLED (2026-11-04)

**Ruling.** The maintainer, 2026-11-04: "maybe even offer certain date or
turns they don't want transfered as advanced settings, the default
transfers everything, but these advance settings can definitely come
helpful for very large sessions".

- The default carries everything, as 0.3.9 does at any size.
- Under the switch's advanced options: leave out turns before a date, or
  keep only the last N turns, each with the size it would carry beside the
  free space, and in plain words what the new session won't know.
- The cut lands on a turn boundary the target resumes from (Claude: a
  valid `parentUuid` chain, tool uses never split, a compaction boundary
  preferred), validated with the real tools; the fidelity label drops as
  a compaction drops it, and switch back never re-adds what was left out.
- Evidence: this entry; E2's AJ-E211.

### D-77 A "finished task" is a session AI Juggler ran that ended on its own as finished — SETTLED (2026-11-04)

**Ruling.** Taken by the goal (the maintainer's standing rule that design
calls are mine, reported, not asked), answering AJ-E2902's Q1.

- A finished task is a session AI Juggler ran whose status ended as
  finished: not stopped, crashed, quota-blocked or handed over. It works
  for every user; pool tasks reaching Done (D-44) are optional and would
  count only for people who use pools.
- Sessions other apps run carry no ending, so they count in neither the
  finished nor the wasted cut, and the figure says how many it can't
  judge ("18 other apps' not counted").
- Wasted spend uses the same endings: crashed (failed), or stopped while
  its last state was stuck ("probably stuck", D-36). AJ-E2903's tokens
  per finished task uses this definition too.
- Q2 (where Update would fetch prices) stays open: no Update is shown;
  prices change with an app update. Q3: the weekly review opens on demand
  only.

### D-78 The Floor's wireframes are approved: Settings › The Floor, Re-create and the Floor list as drawn — SETTLED (2026-11-04)

**Ruling.** The maintainer, 2026-11-04: "Wireframe is good, approved."

- Settings › The Floor, the split button, the Re-create confirmation and
  the accessible Floor list are built as drawn (AJ-E3511, AJ-E3512).

### D-79 The Floor's memory budgets: its own memory while animating, and no growth once closed — SETTLED (2026-11-04)

**Ruling.** The maintainer, 2026-11-04: "yes both 2 and 3, that is fine, I
understand, do what you need to, expand the limit."

- While animating, the 250 MB budget counts the Floor's own memory.
  Metal's working memory (a bare Metal view holds about 273 MB while
  drawing on this Mac, freed within 1 s of idle; 449 MB through wgpu) is
  reported beside it, separately, for each Mac.
- Once closed, the Floor is judged by no growth across repeated opens and
  closes (the six-cycle leak check: the last three add at most 15 MB),
  with the raw figure shown (the system's allocator keeps freed blocks
  for reuse).
- `scripts/floor_harness.py` judges and reports both this way; SPEC §9.7's
  table says it.

### D-80 The Floor draws in Pixel art or Full resolution, a setting — SETTLED (2026-11-05)

**Ruling.** The maintainer, 2026-11-05: "for the floor, can we make it so
there are options of pixelated and full resolution, right these are 3d so
we should be able to controll that as a setting? so two modes?" It ships
in 0.4: the Floor is new in 0.4 and hasn't shipped.

- One setting in Settings › The Floor, two choices: Pixel art (the
  default, the approved design: the scene drawn at its pixel size, then
  scaled up) and Full resolution (the scene at the screen's own pixels,
  finished: smoothed edges, filtered textures, outline and hover widths,
  the sky and the alert wash, the overlay, and picking per screen pixel).
- Switching applies at once, without a restart, and is remembered.
- Pixel art keeps every SPEC §9.7 budget. Full resolution gets its own
  measured budget in the record; where it goes past D-79's, the setting's
  line says so with the number.

### D-81 Ship 0.4: approved for push, merge, nightly and beta — SETTLED (2026-11-05)

**Ruling.** The maintainer, 2026-11-05: "Ok keep going let's wrap up 0.4,
you have my full permission to approve and deploy to beta". It covers the
whole path for 0.4.0 without stopping to ask at each step: push the last
rounds to `release/0.4`, get CI fully green, merge PR #210 as a merge
commit, dispatch the nightly from `main` (0.4.0 under strict SemVer,
checked with `scripts/release_version.py next` first) and promote that
build to the beta channel through the project's beta workflow.

- What's left open when it ships is said in the release notes' "Still
  open", not held for.
- Stable stays a deliberate, separate step (the release channel policy).

### D-82 A switch hands over what runs by itself — SETTLED (2026-11-05)

**Ruling.** The maintainer, 2026-11-05: "we can't expect from our users to
keep archiving and unarchiving conversations", then "ok go ahead, build it".
A switch moves the conversation's automation to the copy and turns it off
on the original: in the Claude app, Auto-fix (and auto-fix of its own next
PRs) moves to the copy and the original's record is archived with it off,
applied while that profile is closed; a Codex goal moves through the
app-server (`thread/goal/set`), paused on the original. Switching back
reverses it. The ninth switching-contract capability,
`automation_handover` (ADR-0028 decision 7, SPEC §7.7). Shipped in 0.4.0.

### D-83 0.4's whole scope ships in 0.4.x; a release can't ship short again — SETTLED (2026-11-06)

**Ruling.** The maintainer, 2026-11-06, after 0.4.0 reached beta with all
of E20 and most of E33 not built: "Anything that wasn't completed for 0.4
should go into 0.4.* along with any other bugs I find, we need to complete
our release, this is unacceptable … You have to make sure this can't happen
again. 0.4 release was when we strengthen our app, get it to possibly
stable state so we can actually start promoting the app to more users."

- Every task the roadmap's 0.4 section names is finished in 0.4.x patch
  releases (from `release/0.4.1` on), together with the maintainer's test
  findings, before any 0.5 feature work. This overrides the "features go
  to the next minor" rule for 0.4's own unfinished scope.
- `scripts/release_scope.py` gates every release: the release pull
  request, the nightly of a new minor and every promotion fail while a
  named task isn't DONE with an evidence manifest that has a PASS line for
  each of its numbered requirements. Only the maintainer defers a task, by
  a `**Deferred (D-NN):**` line in the roadmap section naming a logged
  decision; release-notes wording defers nothing.
- D-81 is read accordingly: an approval to ship is an approval to ship
  the complete release, never what happens to exist.
- The audit of 2026-11-06 and the order of the work: `docs/qa/0.4-completion.md`.

### D-84 AI Juggler never adds an app by itself: what it sees is offered — SETTLED (2026-11-06)

**Ruling.** The maintainer, 2026-11-06, testing 0.4.0 on their own Mac:
"our app should not just add automatically services to AI juggler,
remember this is part of adding new apps, or importing, like I never asked
to import any of those to my primary".

- **An App exists only because the user said so:** an Account they added
  or imported (its CLI App, and a desktop profile whose sessions run on
  that Account's folder), or an explicit **Add** on an offer. Nothing seen
  running creates one.
- **What AI Juggler sees running and doesn't know is offered, never
  added:** "Found on this Mac: Claude app · aij-test — Add / Not now", in
  Settings › Desktop apps and as one quiet notice. Until it's added it is
  in no list, count, picker, the rail, Open now, Inactive apps, Home or the
  Floor; Open and Keep alive act only on added Apps.
- **Every provider, desktop and CLI.**
- **Existing data (migration):** a desktop row linked to an imported
  Account (`folder_id`) or kept alive stays an App; any other becomes an
  offer; one under the system's temporary folder, or whose folder is gone,
  is dropped outright (a test's leftover was recorded as an App).

**What it replaces.** AJ-E2111 R1 and the "remember what ran" design of
D-63 ("AI Juggler SHALL remember each desktop app and profile it sees
running"): it still remembers how each ran, so an offer can be added and
started, but remembering is no longer adding. AJ-E3203 R1/R3 (D-62's "every
Claude app profile is an App, even when it's closed"): a profile found
beside one that ran is offered, and becomes an App when added (or when its
Account is one the user imported). D-64's "Inactive apps" lists added Apps
only. D-63's Open and Keep alive are unchanged for added Apps.

### D-85 The first Stable is a 0.4.x; no 0.5 features before it — SETTLED (2026-11-06)

**Ruling.** The maintainer, 2026-11-06, during the 0.4.0 test round:
"we are not going to start on any 0.5 features until everything in 0.4.*
is fully tested, validate and fixed, I want 0.4.* to be our first stable
release. It doesn't have to be perfect but it should have most of it's
main functionality fully working."

- **No 0.5 feature work** starts until 0.4.x is fully tested, validated
  and fixed (this extends D-83, which finishes 0.4's scope in 0.4.x).
- **The first Stable is a 0.4.x:** a release candidate the maintainer has
  used, with their findings fixed (AJ-E809's criteria, applied to 0.4.x).
  Main functionality works fully; perfection isn't the bar.
- **D-24's stricter Beta rule** (three days of use) applies from that
  Stable on.

**What it replaces.** D-65's "the first Stable is a 0.5.x" (and its
"0.5 and 0.6 merged" framing of the Stable). D-65's other points stand:
no per-release VoiceOver pass. `docs/plan/ROADMAP.md` now names the first
Stable under 0.4. Its 0.5 section stays as planned work that starts after
the Stable.

### D-86 The Floor's new graphics are the default from 0.4.2 (0.4.1 since D-90) — SETTLED (2026-11-06)

**Ruling.** The maintainer, 2026-11-06, on the Floor's design proposal
with its second pass (generated materials, people with faces; v1 and v2
side by side): "Yes let's go with new graphics".

- **0.4.2's look is the default** in both looks of D-80: the reworked
  light (soft shadows, ambient occlusion, the grade) and its second pass.
  That means every part with a generated material (normal and roughness
  maps, nothing bundled), smooth people, and a face that shows the state
  (SPEC §9.7 "The look", `docs/research/floor-04x.md` §12).
- **Pixel art's pixel is finer on Retina screens**: two device pixels,
  not three, never under two.
- **Within the budgets** (SPEC §9.7, D-79), measured on the release build
  with the harness. Full resolution's memory fits by trimming the texture
  atlas to the rows in use, never by raising the budget (the 0.4
  completion session's call, 2026-11-06).
- **0.4.0's flat look** stays in the code only while tests and rollback
  need it. The golden frames are re-baselined in the new look, every
  capture checked by eye.

### D-87 No page-top banners for an account or a session — SETTLED (2026-11-06)

**Ruling.** The 0.4 completion session's design call, on the maintainer's
finding (reported in 0.3, again in 0.4): a session page's top banner
("Acme has run out of room … Continue “Jive CLI” in another app") was
about another session's account, and its Continue was nearly clicked for
the session on the page. The maintainer's wish: remove it, rely on the
bell.

- **No global page-top banner** for an account's or a session's notice.
- **On a session's page**, only a notice about this session's own account
  or state, inline in the page's body beside what it acts on, worded
  "This session's account…".
- **Everything else** goes to the bell and the notification centre, with
  a calm count on the top bar's runway pill (amber "1 account out").
- **A slim app-wide bar** stays only for states of the whole app
  (offline, an update ready, the Mac under heavy load), never with a
  session's action on it.
- **Toasts** confirm only the user's own actions. The centre's rows name
  their session; their Continue opens that session's switch.

### D-88 Code-owner review requests, doesn't block — SETTLED (2026-11-06)

**Ruling.** The maintainer, 2026-11-06: branch protection stays as it is.
CODEOWNERS requests the maintainer's review on sensitive paths; `main`'s
ruleset does not require code-owner review.

**Why.** Every pull request is authored by the maintainer's GitHub
account (the agents use its `gh` login), and GitHub never counts an
author's own approval, so the requirement would block every release pull
request. The proper fix, a separate GitHub App or bot identity for the
agents with the maintainer approving sensitive-path pull requests, was
offered and declined for now. AJ-E2004's requirement that needs the
setting is DEFERRED (D-88); docs/RELEASING.md, "Review for sensitive
paths", says so.

### D-89 The second-Mac check is the maintainer's, after the release — SETTLED (2026-11-06)

**Ruling.** The maintainer, 2026-11-06: "Second mac check I will do once
you release and do your best it is working, then I will test it and if
there is something broken with it we can have a follow on release."

- **Deferred, not dropped.** The two-physical-Mac requirements (AJ-E710
  R1a–R1d and R4 on the gate hardware with the testers' sign-offs;
  AJ-E2102 R6, Bring forward on another Mac) don't block 0.4.1. Their
  manifests say DEFERRED (D-89); fixes from the maintainer's test ship in
  a following 0.4.x.
- **Proven on one Mac before the release** as far as it can be: two
  instances on loopback with their own data folders and editions,
  pairing, the board, an A→B→A switch across them, remote cleanup and
  Bring forward, and the automated E7 gate run fresh; failures fixed and
  recorded.
- **The sheet:** `docs/qa/second-mac-check.md`, the maintainer's
  step-by-step for the second Mac.

### D-90 There is no 0.4.2: the Floor's redesign ships in 0.4.1 — SETTLED (2026-11-06)

**Ruling.** The maintainer, 2026-11-06: "Why not ship all of this with
0.4.1????"

- The Floor's redesign (AJ-E3515 to AJ-E3521, the Building cross-section
  included) ships in 0.4.1 with the rest of 0.4's scope; the roadmap's
  0.4.2 rows are 0.4.1's, so `release_scope.py check 0.4.1` requires
  them (commit 835678880).
- One release, not many: 0.4.1 ships when the whole 0.4 scope is proven,
  the Floor included. The floor-04x session builds the Floor; the 0.4
  completion session owns the release.

### D-91 Codex→Codex beyond lab 11 waits for a second Codex account — SETTLED (2026-11-07)

**Ruling.** The maintainer, 2026-11-06: "I don't have a second Codex
account."

- Codex→Codex beyond lab 11's two live cells (transcript-resume, todos)
  waits for a second Codex account, which the maintainer doesn't have.
  It's not tied to a release: it runs when one exists.
- Until then those cells are proven on fixtures only, and the switch UI
  keeps saying so for that pair: the six cells stay UNVALIDATED in the
  fidelity register, each marked `deferred: D-91`
  (`crates/juggler-handover/data/fidelity-register.json`, b5fc27ada).
- AJ-E1305 R1's Codex→Codex part and two Codex accounts signed in side
  by side are `DEFERRED (D-91)`; SPEC §4.2, the beta-exit register and
  the 0.4.1 release notes say what is live and what is on fixtures.

### D-92 Lead is one session's role — SETTLED (2026-11-07)

**Design call.** The 7b walk (P1 step 7): the scenario made the App
Claude Code · Work the pool's Lead, so every new Work session in web
joined as a Lead, and "One Lead" was false. The ruling (main session,
2026-11-07), option (a):

- Lead is a role for one session only. A broad member (an App, Account,
  tool, Mac or everyone) can be Member, Reviewer or Observer, never Lead.
- The join refuses it in words ("Lead is one session: pick one of this
  App's sessions to lead"); the wizard's Roles and talk and the canvas
  inspector offer Lead only for a session, and say why on a broad
  member (`rolesFor`, `leadHint` in `ui/src/lib/pools.ts`).
- An existing pool with a broad Lead moves it to Member in migration V49
  (the v45-style move), and a notice says so once ("A pool's Lead is now
  a Member", Pools).
- The P1 scenario picks a session as Lead (step 2) and expects a new
  session to join as Member (step 7).
- Tests: `a_broad_member_is_never_lead` (tests/pools.rs),
  `v49_moves_a_broad_lead_to_member_and_keeps_a_sessions`,
  `pools-lead-roles.test.ts`.

### D-93 Claude → Claude switches move the saved conversation by default — SETTLED (2026-11-08)

**Ruling.** The maintainer, 2026-11-08 (relayed by the main session):
"for Claude -> Claude accounts offer that as a default option, keep other
options in case users want to choose it for some reason … incorporated in
0.4.1 before you deploy it … Make sure implementation is high quality and
done well."

- **"Move to account"**: a switch from one Claude account to another moves the conversation's saved files ("the family") to the new account instead of copying them.
  - It's the default choice for Claude → Claude.
  - The other options stay, for people who want them.
- It ships in 0.4.1, before the release. The `claude-move-switch` session builds it.
- The release candidate is built only after it lands. X1 and the switching persona flows walk it.

### D-94 The copied-code gate stays; 0.4.1 removes its +592 lines before the RC — SETTLED (2026-11-08)

**Ruling.** The main session, 2026-11-08. The preflight's and CI's "dead and copied code" step found +592 duplicated lines (1,499 → 2,091) across the files changed since its baseline was last recorded (AJ-E2018). Asked whether to re-record the baseline and take it down in 0.4.x, or remove it now, it chose to remove it now. D-90 rules out a 0.4.2, so "fix it in 0.4.x" would mean shipping a debt nobody comes back to.

- The baseline isn't re-recorded and nothing is excluded. Duplicated logic moves into shared helpers; repeated setup in tests moves into fixtures or builders.
- The work is split by owner:
  - the Move and switch files: the claude-move-switch session;
  - the Floor and its renderer: the floor-04x session;
  - the core and the rest: the 0.4.1 completion session.
- Targeted tests run after each step, and each step is its own commit.
- The release candidate is rebuilt and walked again only after the last of it lands, so all of it is checked in one pass.

### D-95 Claude's own channel is refused only by a seal; a pair's hold isn't enforceable there — SETTLED (2026-11-09)

**Ruling.** The main session, 2026-11-09 ("the proven rule becomes the rule"). AJ-E3005 R4 asked for Claude's own cross-session channel to be held where any pair into a receiver holds or blocks, "as far as AJ-E3002 proved". The lab proved only the seal: `crossSessionInbound` is one setting per receiving session, so a `hold` would cover every sender, not the pair, and the desktop app's Code tab can't show the hold dialog, so held messages expire (`docs/qa/pools-lab.md`). No build ever set `hold`.

- Claude's channel: `refuse` for a session in any sealed pool; otherwise untouched (`juggler_core::pools::talk::claude_inbound`).
- Ask first and Blocked govern AI Juggler's channel only. The L1 Claude channel table keeps its 27 cases; the 7 rows that only hold now accept, marked not enforceable (`scripts/qa/pool_oracle.py`, `crates/juggler-core/tests/pools_l1.rs`).
- Where talk is set (the wizard's grid, a line's rule on the canvas), the app says: "Claude's own messages between sessions aren't held by this."
- Amended: AJ-E3005 R4 and its quality gate; `docs/research/pools-model.md` §2.3 and §10.4.
- Tests: `claudes_own_channel_matches_the_reference_model_in_all_27_cases`, `edge-talk.test.tsx`, `new-pool.test.tsx`.

**Lab result (2026-11-10, AJ-E3002 R2, 750892625).** Live on the Lab App in a terminal: with `crossSessionInbound: "hold"` the sender is told "held by the receiving session"; the receiver shows one line ("Held peer message … not delivered to Claude (1 held) … set it to \"accept\" to deliver"), no dialog and nothing to accept in place; after 4 minutes it was still not delivered. So a held message is not delivered later in a terminal either, not only in the desktop app's Code tab. In the Claude app's Code tab (aij-test, 5f0cb02ee) the held message shows as a dashed notice "held — waiting for approval in that session's terminal … Claude has not seen it", with nothing to approve in the app, and is not delivered after 5 minutes. The ruling stands: Claude's channel is refused only by a seal, and a pair's hold isn't enforceable there.

### D-96 Home triage and New session: A–F from the persona runs go into 0.4.1 — SETTLED (2026-11-10)

**Ruling.** The maintainer, 2026-11-10 ("A+B+C, D, E, F"), through the main session. The AJ-E3307 persona runs M2, D2 and D5 (re-scored on the R4 gate: M2 and D2 partly solved, D5 with nine scores under 4) were brought to the maintainer under R5 with six designs. All six are approved for 0.4.1:

- **A.** A Needs-you row says how long it has waited, from when it began to wait (never "last change"), and the question's first line where the tool reports it; else "asks you · open it to see". Rows sort oldest first. Each adapter names its source.
- **B.** Home's headline lists its extra items ("Work is almost out · Codex needs its sign-in") right under it, each one click.
- **C.** An ended run says how it ended: finished, error, stopped by you, crashed, from the tool's own signal or the process exit, never guessed; Home's digest counts them ("60 ended overnight: 57 finished, 2 errors, 1 crashed").
- **D.** A session with no title yet is told apart by its facts (folder · App · start time), through the one short-name rule.
- **E.** New session says why it skipped the usual App ("— Work is almost out (5%)").
- **F.** After Start, New session offers "Start another: <next project>", keeping the first start's state.

Each ships with tests that fail without it and a design critique; the M2, D2 and D5 personas are walked again on the final candidate, with M1, D1 and R1.

### D-97 A Low Account's usual App gives way to one with room (amends D-31); the persona round's five designs — SETTLED (2026-11-10)

**Ruling.** The maintainer, 2026-11-10 ("Yes on all"), through the main session, on the five R5 items from the AJ-E3307 persona runs on rc29:

1. The end-of-setup Home lists what's next: a tool found but not brought in ("Codex is installed: sign in to add it") and "Measure its limits" per Account.
2. First run has no Figurehead account step; the account is offered later in Settings.
3. An empty Accounts page offers "Find my apps", the same scan as first run, in Account words.
4. **Amends D-31:** New session's usual App gives way to an App with room when its Account is Low (10% left or less) or Out, and says why (D-31 had kept an Out usual App, warned; the proposal wrongly said Out already gave way, so both now give way: noted to the main session 2026-11-10) with D-96 E's words ("— Work is almost out (5% left)"). An App the user picked, a project's "Always use" default and the user's own default still stand, warned.
5. Home's digest says "Since you last looked, 01:56" so its start is plain.

### D-98 Full wakes an idle terminal session by typing the message, under D-29 — SETTLED (2026-11-10)

**Ruling.** The release session, applying D-29's own words ("Full wakes an idle session, typing the message as its next prompt if needed"), found live on rc31 (AJ-E3304 P11) that an idle Claude Code session in AI Juggler's terminal was never woken: the build delivered only into driven sessions (D-42 point 4, "v1"). The old guardrail "a terminal is never typed into" gives way to D-29 for this one case (10a474878):

- Only at Full, only through the tool's adapter (`typed_prompt`; Claude Code first), only when its hooks say it is idle at its prompt (including one that never ran a turn).
- Never before its first report, at a question, mid-turn, or over the user's own typing.
- Tools without it say so where the message waits: "reads its messages on its next turn".

### D-99 Release speed: beta promotes the tested nightly; CI build-once and change detection after 0.4.1 — SETTLED (2026-11-11)

**Ruling.** The maintainer, 2026-11-11, on the release-speed research (`docs/research/release-speed.md`): "Do 1 through 5 after 0.4.1, skip paid runners. Check 6, see if it's free for open source." And, on point 1: "4.1 is our official release to the public anyway so this is a good time to start doing things the right way." So point 1 takes effect with 0.4.1; points 2 to 5 follow it, each on `main` right after the 0.4.1 merge as its own small PR. Paid runners are ruled out.

1. **Beta is a promotion of the tested nightly, with no rebuild.** Validate on beta and fix forward; the full hand-walk happens only before Stable. From 0.4.1:
   - `scripts/release_scope.py` moves from the merge and beta gate to the **Stable** promotion. CI's release-PR check, the nightly and the beta promotion only report the scope; the Stable promotion fails while any of it is open.
   - 0.4.1 ships to beta; the remaining walks and personas validate on that beta build; fixes go forward as 0.4.x patches. Stable comes only when the scope is green.
   - Amends: D-83 (its "gates every release: the release pull request, the nightly of a new minor and every promotion fail" now applies to the Stable promotion only; what a task must prove is unchanged); D-24 (Beta's "three days of use as Nightly" and the pre-beta accessibility gate become validation on the beta build itself, per the Beta exception in the release channel policy; Stable's 14 days, no blocker, signed gate and the maintainer's choice stand); the release channel policy ("beta after real use"); and D-81's "complete release" before beta (D-85 still holds the first Stable to the whole 0.4 scope).
2. **Change detection:** per-crate and per-area outputs with job-level filtering (never a workflow-level path filter on a required check), plus one aggregate required check.
3. **Build once** with `cargo nextest archive`; the slices test from the archive.
4. **CI profile environment:** `CARGO_PROFILE_DEV_DEBUG=line-tables-only`, `CARGO_INCREMENTAL=0`, and `split-debuginfo=unpacked` on macOS.
5. **Cache hygiene:** rust-cache `save-if` on main only, shared keys, a scheduled warm of the release cache; and `cancel-in-progress` plus a timeout on every job.
6. **Argos visual review:** pending a check of whether it is free for open source (the maintainer's ask). Adopted only if it is; no paid runners either way.

- Effective: point 1 with 0.4.1 (the nightly, beta and Stable workflows are changed to match, and RELEASING.md); points 2 to 5 after the 0.4.1 merge. Planned work: AJ-E2020, filed under 0.5 in the roadmap so no 0.4.x scope check requires it.
- Sources: `docs/research/release-speed.md`.

### D-100 Presence is the process table: Open now, Running not added, Inactive; one owner per session — SETTLED (2026-11-11)

**Ruling.** The maintainer, 2026-11-11, testing 0.4.1 on beta (Open now didn't match the apps open, a repeat complaint): "active and inactive apps, sessions and subsessions must match reality 100%. This is the trust foundation." The design, reviewed by the coordinating session and recorded as ruled:

> Presence is the process table and OS launch events: Open now = running added Apps; Running, not added = offered with Add; Inactive = added, not running; each App exactly once; pins never mean open; one owner per session; each lens groups by its own entity; Desktop and CLI are distinguished by text and icon badge everywhere.

- One backend reconciler (`features::presence`) decides what runs and who owns a session; every surface reads it. A live session belongs to the App its process runs in; an ended one to the App it was last seen in, else the one its tool's own record of who started it names (`entrypoint`, `originator`), else its folder's CLI App.
- Launch and quit show within 2 s (`NSWorkspace` notifications; a full reconcile every 5 s at most).
- A read-only real-Mac check (`scripts/qa/presence_check.py`) compares `ps` with the rail; from 0.4.2 every release check fails without its passing report (`scripts/release_scope.py`).
- **Amends:** D-64 ("nothing open" means not running, not "no open session"), D-62 (labels say Desktop or CLI), D-84 (unchanged: running but not added is offered, never added).
- Sources: `docs/adr/0032-presence-from-the-process-table.md` (its evidence section has the real-Mac facts).

### D-101 No real person's data in the public repository: scrubbed history, a private denylist, a public pattern check — SETTLED (2026-11-12)

**Ruling.** The maintainer, 2026-11-12, after 0.4.2's reports and captures carried real profile names, a home folder and an address to the public repository: rebuild the release branch without them (no force-push: a new branch, the old one closed and deleted), scrub the names repo-wide, and guard against a repeat.

- The 0.4.2 branch was replayed with every real name, home folder and address replaced by generic ones (acme-*, /Users/you, example.com); the tree is the old tip's exactly but for that scrub. Fixtures use generic names only.
- **Before it leaves the Mac:** `scripts/hooks/` (pre-commit, commit-msg, pre-push) check the staged lines, the message and every outgoing commit against a denylist kept outside the repository (`~/.config/ai-juggler/private-terms`, never committed).
- **On every pull request:** `scripts/private_data_lint.py` fails on a home folder, a Claude profile folder or an address that isn't a placeholder, by pattern, so no real name has to live in the repository to be caught.
- **Recorders anonymize by default:** whatever records a run on a real setup writes through `scripts/qa/anonymize.py` (Apps as "App N", `~`, `<profile>`, `x…@example.com`), each with a self-test that a real-looking name and path never reach its output.
- Captures of the real Mac stay local; a capture in the repository comes from fixtures or is redacted (`scripts/qa/check_captures.py`).
- Sources: `scripts/hooks/README.md`.

### D-102 An App lists what its own surface lists, and nothing appears twice — SETTLED (2026-11-12)

**Ruling.** The coordinating session, 2026-11-12, deciding the design calls the 0.4.3 audit raised (the maintainer, testing 0.4.2: "get this left navbar fully working, and well researched from multiple angles"). The rule throughout: an App lists what its own surface lists, and nothing appears twice.

- **Codex.** Each thread goes to one App by who started it (`originator`): the Codex app's ("…desktop"), else Codex CLI's. Each lists only threads a Codex surface lists (interactive, not archived, not a subagent's): the Codex app's count and Codex CLI's add up to the store's listed threads (48 on the maintainer's Mac), no thread in both. A test and the real-Mac check hold it.
- **Script runs** (`claude -p`, entrypoint `sdk-cli`; `codex exec`) are History only, as both tools' own pickers have them: never counted in an App, never making or keeping a CLI App by themselves. AI Juggler's own sessions are the user's, not scripts.
- **A profile's folder link follows its own records.** A link learned from sessions the profile once ran on another folder (the test profile on the default folder) is corrected in 0.4.3: the same class of presence bug as the rest.
- **The App lens's past sessions** (design call on the first 0.4.3 screens): an App with nothing open unfolds to its last 3, then "Show all N" when it has more; an App with something open shows only its open and pinned rows, its past ones a muted "+N recent" on its header (on hover and focus; a click shows them in place), with its menu's Show recent, its page and History. Never the words "Last N inactive" in the App lens (the maintainer's complaint on 0.4.1).
- **Amends:** D-64 (the "Last 3 inactive" link), ADR-0032 amendment 6 (`sdk-cli` and `codex_exec` were a CLI App's).
- Sources: `docs/adr/0032-presence-from-the-process-table.md` (amendments 8 and 9); the evidence in `docs/qa/evidence/presence/0.4.3.txt`.

### D-103 The 0.4.3 persona batch's design items (R5), built in 0.4.4 — SETTLED (2026-11-12, design call, main)

**Ruling.** The coordinating session, 2026-11-12, deciding by the goal the eleven items under 4 from the 0.4.3 persona batch (AJ-E3307 R5; scores in `docs/qa/0.4-walks/personas/runs-0.4.3.md`). All go into 0.4.4 before its baselines, as one release; each is cited by its own number (D-103.1 to D-103.11).

- **D-103.1** **Recent, not open.** An App with nothing open shows a muted "Recent" caption above its last 3 ended rows (D6, twice: "work nothing open" above three rows read as a contradiction).
- **D-103.2** **"All N sessions ›"** is the link under them (was "Show all N"; M7 guessed what it hid).
- **D-103.3** **Reading an ended session stays quiet.** Its Account's out notice is one quiet line under "Continue in…"; the search for room starts only when you choose Continue (M7, twice). *Amended 2026-11-21 by D-143:* out of room, its list opens by itself and searches at once; low, it searches and its folded line says what's possible first.
- **D-103.4** **"Measure its limits" only where a check exists** (D-39's probe, measuring in place); elsewhere the line reads "How it's measured ›".
- **D-103.5** **"Closed · last open 12 min ago"** on an App that isn't running (was "Not running · seen this hour").
- **D-103.6** **Home's Needs you has a skeleton until the needs load**, gone when there are none: nothing moves when they arrive (P9's Home part).
- **D-103.7** **A repo's own Account is New session's default**: the one bound to it, or the only one that ever ran there; "the last you used here" only when there is none. The binding is offered in the dialog itself (R2, P4).
- **D-103.8** **An untitled session reads "<repo> · started 4:46 PM"**; its Account is its chip or second line, never in its name (R2's "client-b · Client A · client-a", P5, P10, D3's 32 rows alike).
- **D-103.9** **Sessions per Account when no tokens are measured**: a project's "Who did the work" falls back to them (R3, P7).
- **D-103.10** **Past limit hits are repaired** to the Account they happened on, through the app's own migration (idempotent; before/after counts in the presence report; tests on act-free copies only).
- **D-103.11** **0.4.4's own design calls stand:** an ended session shows its kept output, else its conversation, else "No output was kept" with Search History (P2); by Account, a pinned ended session with nothing open sits under "Pinned"; "nothing open" wins over the app word, the name giving way last (D-100).

- **Amends:** D-102 ("Show all N" → "All N sessions ›"; the caption), D-97 (New session's default when a repo has its own Account).
- Sources: `docs/qa/0.4-walks/personas/runs-0.4.3.md`; the R5 list in the coordinating session's notes.

### D-104 0.5 work may start before the first Stable; 0.4.x fixes preempt it — SETTLED (2026-11-12)

**Ruling.** The maintainer, 2026-11-12, with 0.4.4 finishing: "if you run out of things to work, you can start working on 0.5 version as planned".

- **0.5 may start now**, on `release/0.5` cut from `main`, in the order of `docs/plan/0.5-order.md`, while 0.4.x is still on its way to the first Stable.
- **0.4.x preempts it.** A 0.4.x finding (a bug in a shipped 0.4, a walk's or a persona's finding, a release step) is taken before any 0.5 work, and 0.5 work never holds a 0.4.x release back (no shared branch, no shared CI wait).
- **The first Stable is still a 0.4.x.** D-85's other points stand: Stable comes when 0.4.x is tested, validated and fixed; 0.5 ships to Beta first and to Stable under D-24.
- **Amends:** D-85 ("no 0.5 feature work starts until 0.4.x is fully tested, validated and fixed").
- Sources: `docs/plan/0.5-order.md`.

### D-105 Kiro, Cursor and Antigravity get full support on every plan — SETTLED (2026-11-13)

**Ruling.** The maintainer, 2026-11-13, on the terms notes for AJ-E1606 (Kiro), AJ-E1609 (Cursor) and AJ-E1613 (Antigravity): "we are not wrapping the tools, since they are desktop apps, Openning the app does not count as automated control of it. I don't see any term violations the way I interpert it. OS system can reopen the app on load, does that mean OS should never reopen the app. Also bringing app into focus is still fine." And, the same day, correcting a first reading that kept prompts off for these three: "don't limit anything, on those tools, the way we build AI juggler we specifically designed it where we are not automating the way they don't want people. What they don't want is someone using their tokens and agent and wrapping it as something else, that is the abuse they are protecting against."

- **Full support on every plan,** Antigravity's consumer plans included: AI Juggler opens each tool's own app or CLI for the right account, reopens it (Keep alive, at login), brings it into focus, reads its own files for sessions and usage, and offers everything it offers for the other tools: pools, the reply box, switching (a first prompt included).
- **No track-only plan kind and no "never sends prompts" guardrail** for these three. Each requirement's "ruling first" step is met by this entry.
- **A tool's own guideline still applies where it has one** (as Kimi's interactive-only rule on subscription accounts, AJ-E1603), decided per tool from its own documented rules, not from this entry.
- **The vendors' own wording stays on record** beside the ruling, in `docs/research/kiro.md`, `cursor.md` and `antigravity.md` (§ "Terms, re-read 2026-11-13"): Kiro's FAQ bars "third-party automation harnesses … that route requests outside of Kiro's native interfaces"; Cursor's Acceptable Use Policy (updated 2026-08-11) bars access "through automated or non-human means"; Antigravity's FAQ calls using third-party software to access it "a violation of our Terms of Service" and says wrapping `agy` "is not supported under consumer plans". The maintainer's reading: AI Juggler runs each tool's own unmodified app or CLI for the user, under the user's own sign-in, and never reuses a tool's tokens or agent as something else.
- **Amends:** AJ-E1609's handover note (no track-only fallback), AJ-E1613's goal, requirement 1 and guardrail (consumer plans no longer track-only).
- Sources: the three research notes above; the coordinating session's relay of the maintainer's two messages, 2026-11-13.

#### Antigravity's own guideline (2026-11-15)

D-105 lets a tool's own guideline apply where it has one. Antigravity has one. Read on 2026-11-15 at https://antigravity.google/docs/faq.md:

- Under "Can I use Antigravity CLI headless mode in third-party coding agents or automate account switching?": "Wrapping agy inside third-party coding agents or applications, or automating account rotation" … "is not supported under consumer plans." And: "Antigravity CLI headless mode (agy -p) is intended for direct scripting and CI workflows."
- Under "Why can't I use third-party software (such as Claude Code, OpenClaw, or OpenCode) with my Antigravity login?": "Using third-party software, tools, or services to access Antigravity is a violation of our Terms of Service" and "Such actions can result in suspension or termination of your account."

The design that follows from it:

- **Consumer plans** (free, Pro, Ultra on a personal Google Account): AI Juggler opens, keeps alive and focuses the user's own Antigravity App or `agy` for the right account, and reads sessions and usage from its own records and screens. A switch the user starts by hand stays. There is no driven runtime (no `agy -p`, no `agy acp` session driving) and no automatic switching or rotation onto or off such an account.
- **Workspace, Gemini Enterprise and API-key accounts:** full support, including the driven runtime over `agy acp` and automatic switching. Workspace needs the admin to provision Antigravity.
- **Re-check:** the FAQ is re-read at each release under the reply-routes standing rule (D-66).

### D-106 Kimi usage on by default, with one honest privacy exception; undocumented routes researched before any gap — SETTLED (2026-11-13)

**Ruling.** The maintainer, 2026-11-13, on AJ-E1603 R3 (reading `kimi web`'s usage needs the home's `server.token`, which the Privacy page's "reads no tokens" contradicts): option C, Kimi usage on by default, with one honest exception line on the Privacy page. And a standing order, in their words: "have you tried researching undocumented ways, we've done many undocumented implementations across different tools, why stop here. That should be your standing order."

- **Research first, keyless preferred.** Before building the `server.token` route, look for an undocumented usage source that needs no key (a `/usage` or `/status` command in the interactive CLI; quota fields in Kimi's session or wire records, logs or `server/instances/`; headers the CLI records; an unauthenticated route of `kimi web`; the app bundle's own code). Each finding is sourced, tested on fixtures and guarded by a format check, because undocumented routes change.
- **If no keyless source works,** the `server.token` route: the key is read only to ask Kimi's own local server on 127.0.0.1, never stored, logged, copied (a bring-in still leaves it) or sent anywhere else; the usage shows labelled experimental.
- **The Privacy page** (README § privacy, `docs/guide/trust.md`, SPEC §8 and the website's page) gains one plain exception line naming exactly what is read and where it goes, with the build; the "reads no tokens" and "no requests to AI providers" promises change only for that case, by name.
- **Standing order, every tool:** before calling a capability a gap or asking for a ruling (usage, sessions, titles, reply routes), an undocumented-route research pass is run and its findings recorded; every adapter brief carries that step.
- **Amends:** AJ-E1603 R3 ("labelled experimental" stands; the source is decided by the research pass).
- **Design call (the coordinating session, 2026-11-13),** from the research pass (`docs/research/kimi.md` §12, `MoonshotAI/kimi-code` at `30e3ce44`): no keyless source of the windows exists, so R3 is built in three parts. (1) Keyless and always on: a turn that failed at the plan's limit (`turn.ended` `failed`, Kimi's quota error) says which window ran out (5-hour, weekly, monthly) and when, from the vendor's fixed message openings, matched then dropped; a later completed turn clears it. (2) Attach: a `kimi web` the user already runs for the home (a live instance record), healthz first, then `GET /api/v1/oauth/usage` with that home's `server.token`, read for that one request and sent only to 127.0.0.1. (3) Self-started: when none runs and the account's usage is wanted (the usage cadence or "Measure now"), `kimi web --no-open --port 0` with a per-run `KIMI_CODE_PASSWORD`, output discarded, stopped at once within a hard deadline, one at a time, never restarted; only for membership accounts. Not an agent run, so R4's interactive-only rule doesn't apply. Two corrections to the research: quota errors are HTTP 429 with `exceeded_current_quota_error` (not 403), and the server API page is `reference/server-api-service.md`.
- Sources: the coordinating session's relay of the maintainer's words, 2026-11-13.

### D-107 Live checks use the maintainer's existing accounts in separate lab profiles; the maintainer only signs in — SETTLED (2026-11-13)

**Ruling.** The maintainer, 2026-11-13, restating earlier rulings: "you can use my existing accounts but create separate profiles". Never "spare accounts" again.

- **Live checks** (AJ-E1612 for every new tool, AJ-E1701's bridge spike, and the like) run on the maintainer's existing accounts, each tool in **a separate lab profile or home** made for the lab (`KIMI_CODE_HOME`, `ZCODE_*`, `KIRO_HOME`, a per-account `HOME`…) under a throwaway lab project, set up through AI Juggler Dev. A tool's real home is never touched.
- **The maintainer's part is the sign-ins only,** batched: each lab profile signed in once, all tools in one sitting, from one line per tool saying where.
- **Agents drive every step** with guarded keystrokes (the frontmost and topmost check), one or two tools at a time, small tasks only; the evidence is recorded and every process reaped (the ledger back to 0).
- **A tool not installed** is listed with what installing it needs; installing waits for the maintainer's yes.
- **Amends:** AJ-E1612 and AJ-E1701 R2 ("spare accounts"); MAINTAINER-STEPS steps 16 and 17.
- Sources: the coordinating session's relay of the maintainer's words, 2026-11-13.

### D-108 Crash reports go to Sentry, through its SDK, behind D-19's setting and our scrubber — SETTLED (2026-11-13)

**Ruling.** The maintainer, 2026-11-13, on AJ-E1107 and AJ-E1516: "I don't mind using Sentry" and "If we are going to use sentry than using sentry SDK is fine".

- **Sentry receives crash reports,** sent by Sentry's own Rust SDK. This amends ADR-0015's rejection of a third-party SDK **for crash reports only**; usage statistics are unchanged (their own closed schema, no SDK).
- **D-19 stands:** the Never / Ask / Always setting and the scrubbing on the Mac. The SDK sends only what the user agreed to: nothing on Never, a full read-only preview first on Ask.
- **Every event passes through AI Juggler's own scrubber** in `before_send`, so the scrub corpus tests keep gating what leaves the Mac.
- **`send_default_pii = false`:** no server name, no user, no IP; AI Juggler's own breadcrumbs only; no automatic integration that reads the environment, URLs or files.
- **The address** (the DSN) comes from `AI_JUGGLER_CRASH_ENDPOINT` at compile time, in release builds only; debug builds never send.
- **Wording:** `SECURITY.md`'s "never sent automatically" (already wrong under D-19's Always) and the Privacy pages are corrected with the build.
- **The account:** the project is MIT and public; the maintainer creates the Sentry account and applies for Sentry's sponsored open-source plan. AJ-E1107 R5 waits for the secret.
- **Amends:** ADR-0015 (the rejected "third-party analytics SDK" does not cover crash reports); AJ-E1107 R5.
- Sources: the coordinating session's relay of the maintainer's words, 2026-11-13.

### D-109 A release's sign-off is the Stable approval on GitHub, recorded automatically; the old gate files are history — SETTLED (2026-11-13)

**Ruling.** The maintainer, 2026-11-13, answering the coordinating session's option A: "A, go ahead". What was found first: none of the six gate files (M0, M1, M3, E5, E7, beta) is signed; `gate-beta.md` is four weeks stale (50 FAIL); MAINTAINER-STEPS Part 5 says the beta feed doesn't move until the beta gate is signed, which is false (no CI step runs `gate-signed`; 0.4.1 to 0.4.4 went to beta without it).

- **The sign-off is the maintainer's GitHub approval of the `stable` environment** in the Promote workflow: GitHub records the reviewer, the date and the commit, which meets AJ-E807 R4.
- **An automatic record:** on a stable promotion, the Promote workflow writes a sign-off record into the repository through its normal pull-request or merge route (never a force-push): the version, the commit, the date and the approving reviewer (read from the run's approval through the API), and the result of `release_scope.py check <version> --channel stable` with links to the evidence manifests. Proven with a dry-run or rehearsal mode that promotes nothing.
- **The old gate files** (`docs/qa/gates/`) get a header note, replaced by D-109, and stay as history; `gate-packet` and `gate-signed` are retired or repointed at the new record.
- **Docs:** MAINTAINER-STEPS Part 5 (and its false feed claim), QUALITY.md §8, EPICS' gate section and AJ-E807's text and evidence follow it. The maintainer's only step is the Stable click they already make.
- **Amends:** AJ-E807 R4 and its per-milestone signing; MAINTAINER-STEPS Part 5.
- Sources: the coordinating session's findings and relay of the maintainer's answer, 2026-11-13.
- On the 0.4 line: brought from release/0.5 (f3c7cd34f, e4a94077c,
  cea9acf64) so the first Stable (0.4.6, D-114) can be promoted from main.

### D-110 The process table is listed in one system call — a fifth audited unsafe shim — SETTLED (2026-11-13)

- Decision: `crates/juggler-proc-list`: one `sysctl(CTL_KERN, KERN_PROC,
  KERN_PROC_ALL)` read (the call `ps` makes) listing every process's pid,
  parent, start time, short name and zombie state, never its arguments or
  environment. AJ-E805's 0.4.5 brief (2026-11-13) allowed a cheap
  listing "if, and only if, your profile shows the listing dominates": it
  does. On the lab at rest, reading the process table was 54 % of the
  app's busy samples (the 2 s collector's listing and full scan,
  presence's 5 s look, the live view's scan), and 72 % of each read was
  `sysinfo` reading every process's arguments (`KERN_PROCARGS2`, twice),
  which it does on every refresh whatever it is asked
  (`docs/qa/evidence/AJ-E805/idle-0.4.5.md`). With the listing, a
  process's arguments are read once, when it first appears; only the
  processes AI Juggler measures are read again; the zombies `sysinfo`
  never lists on a Mac come from the same read (no more `/bin/ps`).
- As with D-17, D-26 and D-27, the carve-out is a new, isolated crate that
  does NOT inherit the workspace lint baseline; `unsafe_code = "forbid"`
  stays absolute everywhere else. It holds exactly five `unsafe` blocks
  (the `sysctl` asking the records' size, and the one reading them into a
  byte buffer; zeroing a `proc_taskinfo`, and the `proc_pidinfo` filling
  it; `mach_timebase_info`, read once per run and cached),
  each with a SAFETY note, under `#![deny(unsafe_op_in_unsafe_fn)]`,
  behind two safe functions: `list`, and `task` (one process's resident
  memory and CPU time, the record `sysinfo` takes them from: the
  collector's full scan measures This Mac's other apps with it, reading
  only new processes whole, and each listing measures the observed tools'
  trees with it, reading only new processes whole too).
  `libc` has no `kinfo_proc`, so the seven fields read are taken at their
  offsets in its fixed 64-bit layout, and every read checks itself (a
  record size other than 648 bytes, or a listing without this process
  under its own parent, is no listing: the callers read the table as
  before). Off macOS it is a safe stub that lists nothing. Its tests hold
  it to `ps` (this process's parent, name, memory and the count) and to a
  real zombie.
- Amended 2026-11-13 (AJ-E805 round 4, the maintainer's call; unshipped,
  so in place): the fifth block. Round 3's per-thread reading put the
  2 s `processes` tick first among the app's costs with 10 sessions at
  work (0.33 % of a core), and in it the observed tools' trees read
  through `sysinfo` at every listing (every 4 s), each process's
  arguments with them (`KERN_PROCARGS2`, twice, whatever is asked).
  Their CPU time is in the same `proc_taskinfo` record `resident`
  already read (`pti_total_user` + `pti_total_system`), but counted in
  Mach time units: nanoseconds on an Intel Mac, 24 MHz ticks on Apple
  silicon (unconverted, a busy process reads 42 times too low). They're
  converted with Mach's own ratio, `mach_timebase_info` (125/3 ns a tick
  on Apple silicon, 1/1 on Intel), called once per run and cached;
  `libc` marks it deprecated in favour of the `mach2` crate, and the
  call allows that with its reason rather than add a dependency or a
  hand-written declaration (`libc`'s is the audited one).
  `hw.tbfrequency` was tried first and dropped at review: Mach's ratio
  is the conversion's own definition. Its tests hold the conversion at
  both ratios (a pure function, so both run on any Mac), this Mac's
  ratio to the kernel's tick rate (`sysctl -n hw.tbfrequency`), and a
  busy child's CPU time to the wall clock and to `ps` (the unconverted
  reading fails them).
- Rejected: `proc_listallpids` with `proc_pidinfo(PROC_PIDTBSDINFO)` per
  pid (the kernel refuses it for other users' processes and for zombies:
  678 of 872 listed); keeping `sysinfo`'s table between reads alone
  (df2caecfb, reverted in a99736df8: `sysinfo` reads every process's
  arguments on each refresh anyway, no gain measured); slowing the ticks
  (ADR-0032 promises launch and quit within 2 s).
- Sources: `docs/qa/evidence/AJ-E805/idle-0.4.5.md` (the 0.4.5 follow-up's
  profile and numbers).
- Number: first recorded as D-108 (commit messages a040caa4a to
  ba4f8c2c3); release/0.5 had already taken D-104 to D-109.

### D-111 A quit request's ack timer starts once the window shows; a hidden window's unanswered request never quits — SETTLED (2026-11-13)

- Decision (the coordinating session's design call, 0.4.5): closing the
  main window or ⌘Q with live sessions brings the window forward and
  shows the quit sheet (AJ-E1503). The [`ACK_WINDOW`] fallback (quit as
  if Quit anyway when the sheet never answers) now starts only once the
  main window is shown and not minimised. A request whose window never
  shows within `SHOW_WINDOW` doesn't quit: it is logged and keeps
  waiting, the sheet comes up when the window shows, and a second ⌘Q or
  close still quits. Unchanged: with nothing live, a close or ⌘Q quits at
  once; logging out and shutting down never ask. Every path is logged
  (quit at once, asked, a shown window never answered, the window never
  showed).
- Why: something other than the person (an accessibility client, a
  script) can press a hidden window's close button. With sessions live,
  the old timer could quit unanswered, ending terminal sessions nobody
  chose to stop (ADR-0003, always-on). The timer is for a hung webview in
  a shown window, and that case still quits.
- Found: the idle-CPU labs (AJ-E805) saw lab windows' close buttons
  pressed by an outside accessibility client (11:31:45, 12:30:48,
  16:42:52 and three in round 2). The 16:42:52 case quit 12 ms after the
  press, on the nothing-live path: the lab's sessions weren't AI
  Juggler's (its supervision log was empty). That is the designed path.
  The live-sessions case is what this closes. No quit path wrote a log
  line, so the incident could only be told from the system log.
- Sources: `crates/juggler-app/src/quit.rs` and its tests.

### D-112 The close button hides the main window; ⌘Q quits — SETTLED (2026-11-13)

- Decision (the coordinating session's design call, 0.4.5, an always-on
  fix): the main window's close button and ⌘W hide the window. Nothing
  quits, the quit sheet never shows, and every session keeps running.
  ⌘Q, the tray's Quit and the Dock's Quit (where it reaches the app) go
  through the quit request, with its sheet and D-111's rules. A click on
  the Dock icon, the tray or a second launch shows the hidden window. The
  first time a close hides the window, AI Juggler says once, as a toast:
  "AI Juggler kept running while its window was closed. It stays in the
  menu bar. ⌘Q quits." It's shown when the window is next on screen (a
  hidden window can't show it), and recorded so it never shows again on
  that install. The Floor's window keeps its own close handling.
- Why: AI Juggler is meant to stay running (always-on), and the tray and
  the Dock bring it back. A close that quit, with nothing live, ended it
  for anything that pressed the button, an accessibility client among
  them (D-111's lab incidents). Neither the maintainer's rulings nor SPEC
  say close must quit; E15 recorded AJ-E1503's "⌘Q and the close button
  ask first" only as built.
- Supersedes: the close-button half of AJ-E1503 Req.3 (its ⌘Q half
  stands).
- Sources: `crates/juggler-app/src/lib.rs` (the window's close),
  `crates/juggler-app/src/quit.rs`, E15's AJ-E1503 note, the quitting
  docs page.

### D-113 A quit Apple event without a reason asks first; logout, restart and shutdown never do — SETTLED (2026-11-13)

- Decision (the coordinating session's call, 0.4.5): AI Juggler installs
  its own handler for the quit Apple event (`kCoreEventClass` /
  `kAEQuitApplication`) through `NSAppleEventManager`, in the audited
  `juggler-window-events` crate (one more audited unsafe block,
  documented as ADR-0026's are). An event that carries `keyAEQuitReason`
  (log out, restart, shut down), or one that arrives while AI Juggler is
  already quitting, terminates at once and never asks. One without a
  reason (the Dock's Quit, Activity Monitor's Quit, an AppleScript `quit`)
  goes through the quit request: the window comes forward with the sheet
  under D-111's rules, and with nothing live it quits at once. If the
  handler can't be installed, AI Juggler logs it and quits as before;
  it never ends up unable to quit.
- Why: since D-112 the close button only hides the window, so the Dock's
  Quit becomes an obvious way to quit, and it ended terminal sessions
  without the sheet (tao's app delegate has no
  `applicationShouldTerminate:`). That was ADR-0003's gap. A handler of
  our own replaces nothing in tao, so it survives tao upgrades; patching
  tao's delegate class would not.
- Consequence: scripts and test teardowns that quit a Dev build with an
  AppleScript `quit` now meet the sheet when sessions are live; they end
  the app by pid (TERM, which quits as asked) instead.
- Sources: `crates/juggler-window-events`, `crates/juggler-app/src/quit.rs`,
  ADR-0003's gap note.

### D-114 The first Stable: 0.4.6 after 7 days on beta, the 0.4 line frozen; a blocker fix needs 3 days on its own tag — SETTLED (2026-11-13; the freeze superseded by D-138)

- **Amended 2026-11-20 (D-138):** the freeze is withdrawn; fixes keep shipping through Nightly, and promotions are periodic. The 7-day soak and the 3-day blocker-fix minimum stand.

- **Ruling** (maintainer, 2026-11-13; asked "How long should the Stable
  candidate (0.4.6) sit on Beta with the 0.4 line frozen before it can
  become the first Stable?", chose "7 days (Recommended)").
- The plan it sits in (the coordinating session's):
  1. 0.4.5 ships to beta as planned.
  2. 0.4.6 is the Stable candidate. It closes the 0.4 scope still open
     (AJ-E3002, AJ-E3304, AJ-E3306, AJ-E3307 and the 0.4.5 presence
     report; `release_scope.py check 0.4.5 --channel stable` lists them).
  3. Once 0.4.6 is on beta the 0.4 line is frozen: only D-24 blockers
     ship as 0.4.x; everything else goes to release/0.5.
  4. Stable after 7 days on beta with no open blocker. A blocker fix
     doesn't restart the 7 days: its patch needs 3 days on its own beta
     tag, and its line's first candidate 7 days on beta (so a fix
     shipped on day 1 still waits for day 7). The maintainer's GitHub
     stable approval is the sign-off (D-109).
- **Amends** D-24's Stable rule (14+ days on beta) to 7 days, and adds the
  blocker-fix rule. Enforced by `scripts/promotion_rules.py`
  (`STABLE_MIN_DAYS`, `BLOCKER_FIX_MIN_DAYS`, self-tested) from
  `promote.yml`, whose `blocker_fix` input names the blocker issues a
  patch fixes (each must be a closed issue labelled `blocker`).
- **Plan, not a ruling** (the steady cadence after the first Stable):
  nightly every night; beta about weekly, as a nightly used for a couple
  of days; stable every 2–4 weeks after a clean soak.

### D-115 0.5 adds no tools beyond its plan; Gemini CLI and GitHub Copilot CLI are candidates for 0.6 — SETTLED (2026-11-14)

**Ruling.** The maintainer, 2026-11-14, asked by the coordinating session whether any more tools should join 0.5 (Gemini CLI, GitHub Copilot CLI, or others such as Amp, Qwen Code, Goose and Factory Droid): "None for now".

- **0.5's tool list stays as planned** (the roadmap's 0.5 section and `docs/plan/0.5-order.md`); nothing is added to it.
- **Gemini CLI and GitHub Copilot CLI are candidates for 0.6**, to be weighed when 0.6 is planned; the others named are not scheduled.
- Sources: the coordinating session's relay of the maintainer's answer, 2026-11-14. D-111 to D-114 are release/0.4.5's.

### D-116 Desktop app sessions are full pool members in 0.4.6, through AI Juggler's connector (MCP and plugin), added with consent or guided — SETTLED (2026-11-14)

- **Ruling** (maintainer, 2026-11-14; asked "Which release should carry
  this?" about making desktop app sessions full pool members, chose
  "0.4.6 (Recommended)"). Their words, after making a pool of their two
  Claude app profiles and seeing both marked Watched, "can't reply":
  "Our pool should work with both desktop and cli apps. Remember how we
  solve this, we solve it with plugins and MCP, and if app gets added and
  it doesn't have our plugin or MCP server than it is either added
  automatically by our tool (if possible) or guides user step by step on
  how to do it. This is essential."
- **Decision:** a desktop app's session joins a pool as a real member
  through AI Juggler's connector: the agent-bridge MCP server, and for
  Claude the Claude Code plugin (AJ-E1905: MCP config, the tasks skill,
  an inbox hook). It reads and sends the pool's messages, shared
  documents and tasks under the pool's rules and level; talk rules are
  enforced at the bridge, as for terminal sessions. Each desktop app's
  route (the Claude app's Code tab under its profile's
  CLAUDE_CONFIG_DIR; its chats and Cowork; ChatGPT's Codex app) is
  researched first, undocumented ones included, and proven on a lab
  profile.
- **Waking stays the honest limit (D-66):** AI Juggler never types into a
  desktop app's window, so an idle desktop member gets pool messages on
  its next turn; the canvas says so, not "can't reply".
- **Adding the connector:** with the user's consent, never silently. When
  an App without it joins a pool, one card offers to add it (its
  consequence, an example, a docs link). Add writes only our entry into
  that App's own config (merged, never replacing theirs; a preview of the
  change), records it so Remove restores the file exactly, and says a
  running session picks it up at its next start. Where writing isn't
  possible or allowed, a step-by-step guide with copyable steps, and the
  member turns live once AI Juggler sees it done. The switch preflight's
  offer of missing MCP servers and skills is reused, not built twice. No
  secret and no Keychain are touched; the bridge stays local with its
  auth. Live checks only on lab profiles or aij-test.
- **Amends:** D-61 point 15 ("Watched… joining from anywhere comes
  later": desktop sessions join in 0.4.6) and D-73's timing (the
  plugin's parts that pools need ship in 0.4.6, from the 0.5 work).
- **Amends D-30's "never by editing the user's config"** (the
  coordinating session, 2026-11-15), for desktop apps only: with the
  user's explicit Add, AI Juggler writes only its own entry (its own
  folder, `<CLAUDE_CONFIG_DIR>/skills/ai-juggler/`, or its own
  `[mcp_servers.juggler]` table in Codex's `config.toml`), shows a diff
  first, and Remove restores it exactly (by the hashes it recorded); CLI
  launches keep D-30's per-launch config. D-30's ask-once and its
  per-project and per-account switch stay as they are.
- Sources: the coordinating session's relay of the maintainer's answer
  and words, 2026-11-14.

### D-117 Calm attention: four levels, each need loud once per area, a quiet round-2 look, and every 0.5 screen on it — SETTLED (2026-11-14)

**Ruling.** The maintainer, 2026-11-14, on Home and the rail: they "look like a Christmas tree… if users feel everything is a disaster then nothing is a disaster". On the round-2 mock: "calm it even more… subheadings and borders… more subtle but still readable", and "app icons different color tones, so those that have alerts and need attention are brighter… or those that are selected". Approving it: "Yes that is good, but don't lose the collapsable sections and subagent and session collapsables… I don't see them in your designs". On scope: "0.5 should revamp every screen we have with this new calm model." The research, the audit and the proposal are in `docs/research/calm-attention/`; the round-2 mock's captures in `docs/qa/evidence/AJ-E3601/`.

1. **Four levels, one source.** `attentionLevel()` in `ui/src/lib/attention.ts`, beside `attentionWords`, is the one source the rail, Home, the bell and the tray read:
   - **L3 Broken:** red, a glyph, at most one tinted block per area;
   - **L2 Needs you:** an amber word and dot, no fills ("probably" states a hollow ring);
   - **L1 Note:** a quiet glyph;
   - **L0 Calm:** the grey hierarchy.

   Each need is loud once per area. One filled primary button per view. No looping animation: 0.4.5's `.dot-live` three-iteration rule and `idle.spec.ts` stay.
2. **Round 2's look.** Section labels in `--color-section` (small tracked capitals); no card borders (the surface tone separates); no row dividers; filled controls; ghost secondary buttons; the dark status tokens retuned. App icons and dots are muted at rest (`--tone-saturate` .25 and `--tone-opacity`) and in full colour at L2 and L3, when selected or current, and on hover or focus: a CSS treatment of the icons read at run time, nothing baked in. The token names, agreed with the 0.4 line, which reuses them for 0.4.6's pools: `--color-section`, `--color-fill`, `--tone-saturate`, `--tone-opacity`, `--color-divider`, `--color-count` / `--color-count-ink`, `--color-count-alarm` / its ink, `--level-3`, `--level-2`, `--level-1-done`, `--level-1-live`.
3. **Every collapsible stays:** the rail's sections (Needs you, Open now, Inactive apps, Recent), App and profile group headers, session rows that unfold their subagents, and every other disclosure. Their chevrons stay, muted at rest, always visible on hover and focus, and operable from the keyboard.
4. **One calm default, no classic mode.** It honours macOS Increase Contrast and Reduce Motion. A hidden `aij.attention=classic` flag exists only during the 0.5 beta, for side-by-side walks, and is removed before 0.5 goes Stable.
5. **The shared count** (rail, bell, title) counts L2 and L3 only; "To review" items are listed, last, and not counted. **Amends D-47 point 2:** a session that needs you keeps its place and its word in Open now, shown as an amber dot with the word in normal ink; the loud copy is the Needs you row.
6. **Every screen in 0.5,** no longer "phase C if scope allows": Home, the rail, Projects, Pools (on 0.4.6's calm pool redesign once it merges), Tasks, Accounts, Usage, History, This Mac, the session pages, Settings, first run, sheets, dialogs and toasts, the menu-bar menu and notifications, and the Floor's HUD where it applies. The 0.5 Stable does not ship with a screen left on the old look.

- **Order:** the tokens and `attentionLevel()` first, then Home's new layout (D-118, which carries Home's calm pass), then the other screens.
- **Tasks:** E36 (AJ-E3601…AJ-E3617); Home's pass is AJ-E3701.
- **Amends:** D-47 point 2 (the colour of a need in Open now); the proposal's "phase C if the scope gate allows" (all of it is 0.5); the proposal's "remove `.dot-live`" (0.4.5's three-iteration rule stands instead).
- Sources: the coordinating session's relays of the maintainer, 2026-11-14.

### D-118 Home becomes a two-column activity feed in 0.5 — SETTLED (2026-11-14)

**Ruling.** The maintainer, 2026-11-14: "it should go into 0.5"; "like a twitter feed… imagine we have an agent tweeting about what is going on with our system". Approving the proposal and its mock: "Love it lets do it". The research, the item catalogue, the proposal and the mock are in `docs/research/home-feed/`; the mock's captures in `docs/qa/evidence/AJ-E3701/`.

1. **Layout,** for users with active Accounts: two columns that scroll on their own. The feed is `minmax(480px, 1fr)` with a 720 px reading cap; the right column is `clamp(320px, 30%, 400px)` with Your apps (running, then not running) and Runway by account, each collapsible. At narrow widths they stack, feed first, with one page and "Show more", and an "Apps & runway ↓" link. First run for new users is unchanged; the rail's Needs you is unchanged.
2. **The feed:** open L2 and L3 needs pinned on top (Home's one loud mark per need), then a chronological stream with no ranking, items without borders. Rollups follow the proposal; nothing broken is ever folded into a quiet rollup. A "While you were away" divider and digest; an "N new updates" pill instead of moving the reader; filters: type chips and one Project, App, Pool or Account picker; three pages load by themselves, then Load more; the cached first page paints at once; seen and read are tracked apart. The voice: subject first, what changed, a link, no emoji.
3. **Retired into the feed:** the overnight summary card becomes the away digest (it keeps its last-seen key); "Pick up where you left off" folds into the Finished filter.
4. **The sentences:** templates over stored data (a), plus the agent's own final reply quoted, behind the existing "show last messages" setting (a+). Summaries written by a model (b) are not in 0.5: a later candidate that needs a terms reading per provider and its own ruling.
5. **Phases, all in 0.5:** F1, the feed over the data that exists; F2, the gaps: a switch's completion time, runway threshold crossings, a turn ended, other apps' state changes, a daily usage digest, the files a session left (G2, G3, G4, G6, G7); F3, git commits and pull requests (G1) and the task-close note (G5), through adapters or the existing git reading, never a per-tool branch outside the adapters.
6. **Accessibility:** the W3C feed pattern (`role="feed"`, `article`), Page Down and Page Up and J and K between items, one batched polite announcement for new items, round 2's contrast.

- **Order:** D-117's tokens and `attentionLevel()` first, then this layout (Home's calm pass happens here, once), then the other screens.
- **Tasks:** E37 (AJ-E3701…AJ-E3707).
- **Amends:** AJ-E2105's Home layout (its needs and apps move into the feed's pinned zone and the right column); AJ-E1004 R2's morning summary card (its data and its last-seen key move into the away digest); the proposal's "placement is the maintainer's call" (it is 0.5).
- Sources: the coordinating session's relays of the maintainer, 2026-11-14.

### D-119 A desktop Code-tab pool member is woken through Claude Code's own inbox, under the pool's waking rule — SETTLED (2026-11-15; its two-press approval superseded by D-139)

- **Amended 2026-11-20 (D-139):** approving a held message is one press, "Allow and deliver"; "Allow, deliver later" is the second choice.

- **Ruling** (engineering, by the coordinating session under D-66's
  standing rule and D-28's levels; no new maintainer ruling needed,
  2026-11-15). The 0.4.6 route research (`docs/research/desktop-pool-members.md`
  §5.2) found a documented, sanctioned way to start a turn in an idle
  Claude Code session: the session's own inbox socket
  (`CLAUDE_CODE_MESSAGING_SOCKET`), to which the session's own child
  processes may post ("When the receiving session is idle, Claude Code
  starts a new turn with the message", the cross-session messaging docs).
  D-66's standing rule says every sanctioned reply route is supported
  through the adapter; D-28's waking rule already governs when a member
  may be woken.
- **Decision:**
  1. A desktop Code-tab member is woken through its own inbox, posted to
     by AI Juggler's connector (a child of that session), **only when the
     pool is at Full, or a rule the user made allows it** — the same gate
     and the same wake budget as a CLI member. At Work together or Read it
     reads its messages on its next turn.
  2. The notice is facts only ("1 new pool message from Planner"): it
     can't approve or change anything (Claude Code treats it as a peer
     message), and it follows Claude Code's own rate limit and ours.
  3. The canvas says, per member, "wakes on new messages" or "reads
     messages on its next turn", from its level and rules.
  4. Codex app threads can't be woken (one shared app-server, no
     per-thread inbox); the canvas says so.
  5. A person's own Deliver wakes a desktop member at any pool level,
     exactly as Deliver already does for a CLI member: that is the user
     acting (ADR-0003's "sessions act only when you act"). The gate in 1
     is for agents' messages (coordinating session, 2026-11-16).
  6. A pool-wide message is copied into the inboxes of **open** members
     only; an ended member gets no copy. When one is resumed, its first
     inbox read includes the pool messages sent while it was gone, from
     the pool's own log: at most 50, newest first, with "N earlier" said
     when there were more. A direct message to a named ended member still
     lands in its inbox, as before. Why: a pool scoped to a project holds
     its old ended sessions (about 35 in the aij-test proof's lab), and a
     copy each was noise nobody reads; a resumed session still catches up
     (coordinating session's design call, 2026-11-16).
- **Why the gate stays:** waking starts a turn, and a turn uses the
  user's subscription.
- **Amends:** D-116's "waking stays the honest limit (D-66)" for the
  Claude app's Code tab.
- **Also settled with it** (the coordinating session accepted the
  research's design calls, 2026-11-15): Add writes AI Juggler's plugin as
  one folder, `<CLAUDE_CONFIG_DIR>/skills/ai-juggler/`; chats and Cowork
  aren't pool members in 0.4.6 (AI Juggler doesn't track them as
  sessions); a desktop call is attested by the peer's process chain and
  Claude Code's session registry, checking the process start time against
  pid reuse, and refused unless fully attested, never trusted on a
  fallback (an ADR-0020 addendum, security-reviewed before merge); sealed
  pools take no desktop members (sealing would change a setting for every
  session of that profile); a Codex app thread stays Watched in 0.4.6
  unless a lab probe proves which thread calls.
- Sources: the coordinating session's message, 2026-11-15; the research
  doc's §§1.1, 5.2, 8.

### D-120 Feed summaries: A (agents' own excerpts) and B (on-device AI lines) in 0.5; C last, with providers' permission; D and E later — SETTLED (2026-11-16)

**Ruling.** The maintainer, 2026-11-16, on the research in `docs/research/feed-summaries-and-orchestrator-options.md`: "Yes let's do A and B now in 0.5, C - let's save that for last, when we can actually get permissions from those providers. Plan D and E in follow on versions… Make sure that all of the features are implemented in smart way and gracefully degrade, for example if mac or some small model is supported and is not heavy and user machine can support it, we enable it and let user know and also have settings to disable it… research it all well from multiple angles… most important is ease of use, we should never ask user to download models… offer as much automation as possible."

1. **A (0.5): the agents' own excerpts.** The Home feed carries per-agent excerpts from what agents already write: Claude Code's turn-end `last_assistant_message` through hooks, Codex exec and rollout events (agent message, plan update, file changes, commands), task lists where present, and git facts (files, tests, commits). All of it goes through each adapter, never a per-tool branch outside the adapters. Extends D-118's (a+) and F2 and F3.
2. **B (0.5): on-device AI lines.** On-device AI turns an agent's own text into one clean line and never adds facts. It is automatic for Apple's own model when the Mac can do it comfortably; the user is told once and can switch it off in Settings. A downloaded model is never automatic (see "Amended 2026-11-16"). It degrades in order:
   1. Apple's Foundation Models on macOS 26+ with Apple Intelligence on (no download);
   2. else a small open model, offered to the user and downloaded only on their click (see "Amended 2026-11-16"), only on suitable hardware (Apple silicon, enough RAM and disk), on Wi-Fi or another unmetered link, on power, respecting Low Data Mode; checksummed, resumable, with a disk cap;
   3. else A's excerpts only.

   The user's own running Ollama or LM Studio may be used if present, never required. Nothing leaves the Mac.
3. **C: last,** and only once the providers give permission (the user's own Claude, Codex or Gemini doing the summarising). **D and E** (a cloud service and the orchestrator bot) are a later release; the maintainer is choosing which. None of C, D or E is scheduled.
4. **Process.** A Sonnet multi-angle research pass, then an Opus ADR for a pluggable `SummaryEngine` seam (Apple, local model and extractive implementations), with the design brought to the coordinating session before building. Shipping auto-download to users is product behaviour this ruling covers; downloads during development still need the maintainer's yes.

- **Tasks:** AJ-E3708 (A), AJ-E3709 (B research), AJ-E3710 (B design, the ADR), AJ-E3711 (B build), in E37.
- **Amended by D-121** (2026-11-16): the engines sit behind one AI-jobs router, at most one downloaded model, and Chat v1.
- **Amends:** D-118 point 4 ("summaries written by a model (b) are not in 0.5"): on-device lines (b) are now in 0.5, as above; cloud and the user's-CLI routes stay out.
- Sources: the coordinating session's relay of the maintainer, 2026-11-16, and `docs/research/feed-summaries-and-orchestrator-options.md`.

**Amended 2026-11-16.** The maintainer, on the tier 2 download: "if we are going to download 2GB model for our users, than it should always be an option or as a backup to maybe mac … we can't download 2GB models without user approval". This replaces the automatic fetch in point 2 and the phrase "we should never ask user to download models" for tier 2 only.

- **Tier 1 stays automatic.** Apple's on-device model needs no download: the user is told once and can switch it off in Settings.
- **Tier 2 is offered, never auto-downloaded.** An offer card says what the user gets, the size (about 2 GB) and that the model stays on the Mac. One click downloads it, under all the safety rules: a SHA-256 pinned in the app, a revision-pinned source URL, Wi-Fi or another unmetered link and power, a disk cap, and resume. It can be removed in Settings. It is offered mainly on Macs without Apple Intelligence, and as an optional upgrade on the others. It is not offered on 8 GB Macs.
- **Hosting and licence (decided by the coordinating session, 2026-11-16).** A SHA-256 compiled into the notarized app plus a Hugging Face URL pinned to a revision (no new signing key; a self-hosted mirror may come later behind the same hash). The model's licence must allow redistribution (Apache-2.0 or MIT preferred).
- **Build order.** A, then tier 1 with the extractive check, then tier 2.
- **Open idea, not scope.** Users who download the model might get "some conversation with it too" (asking questions about their sessions on-device). Noted for a later decision.
- **Development download.** The maintainer approves the download used for measurement only after the coordinating session's model-selection study names the model and its pinned source.

### D-121 AI jobs through one router; Chat v1 (read-only) in 0.5; one downloaded model at most — amends D-120 — SETTLED (2026-11-16)

**Ruling.** The maintainer, 2026-11-16, after the on-device summary evaluation: "not every model needs to be used for everything… Mac models if available could be used for summarization, and querying about things, while maybe more powerful model enable bot orchestration capabilities… our system can be smart about it". On chat: "if we are going to use models from getgo, I think we should enable chat section, a separate icon top right allowing you to chat about everything that is going on with the model… Eventually that turns into also an orchestrator bot too". On disk: "multiple models… eat up user disk space, so all of that needs to be optional… we can have a router but we just have to be smart about disk space usage".

1. **One router for AI jobs.** ADR-0033's `SummaryEngine` seam is generalised into one AI-jobs seam. Jobs (summarise, answer and look up, later orchestrate) declare what they need: how much context, whether they use tools, a quality tier. Engines (Apple's model, a local model, the user's own server, later a cloud engine) declare what they can do. The router picks the best available engine for each job. A job with no capable engine is hidden, never shown broken. An ADR (an amendment to 0033 or a new 0034) comes before any building.
2. **Disk.**
   1. Apple's model is preferred: it costs no disk.
   2. At most one downloaded model by default, shared by every job it can serve, never one model per job.
   3. A second or larger model only with the user's explicit approval, which shows its size.
   4. Settings shows the total disk the AI models use, with a Remove button.
   5. No download when free disk is below the model's size plus 10 GB.
   6. The models are never touched by Clear cache.
3. **Chat v1, read-only.** A chat icon at the top right opens a side panel. It answers questions through look-ups over AI Juggler's own data (sessions, feed events, tasks, pools, usage, runway), never by putting raw transcripts into the model's context (Apple's Foundation Models Tool protocol fits). Every answer cites its sources as links and says "I don't know" when the look-ups find nothing. It never acts: no sending, switching, stopping or approving. Acting comes with the orchestrator, behind pool levels and approvals. Chat history is local and clearable. The same faithfulness and injection guard applies, with tool results treated as quoted data. With no capable model, the icon opens a panel with suggested look-ups that need no AI and the approved download offer. Calm design, the ui-consistency rule, the a11y gates and a newcomer walk apply.
4. **Order.** A (excerpts, AJ-E3708); then the router and Chat v1 on Apple's model; then B's calm-line rewriting, only if blind reviewers prefer it over A's excerpt on the realistic corpus with zero FAILs; then the local tier, after the download approval and the model tests.

- **Not scheduled:** the orchestrator bot. It builds on the router and Chat, and needs its own ruling.
- **Tasks:** E38 (AJ-E3801…AJ-E3809); AJ-E3711's handover now points at the router and B's shipping rule.
- **Amends:** D-120 (point 2's tier list becomes engines behind the router; B's calm lines ship only on the rule in point 4; the "conversation" open idea becomes Chat v1).
- Sources: the coordinating session's relay of the maintainer, 2026-11-16.

### D-122 The Codex app's thread identity (AJ-E3013 C2) stays in 0.4.6: the lab Codex sign-in comes first, in the planned sitting, before 0.4.6 ships — SETTLED (2026-11-16)

- **Ruling** (the maintainer, through the coordinating session, 2026-11-16): asked whether C2 is proven before 0.4.6 goes Stable or deferred with a D-number, the maintainer chose **"I'll do the sitting first"**.
- **Decision:** AJ-E3013 R1's Codex-app part (C1/C2: which thread of the shared Codex app-server calls) stays in 0.4.6's scope. The maintainer's one lab Codex sign-in happens in the planned sign-in sitting before 0.4.6 ships; the C2 probe (`juggler-agent --mcp --probe` / `--probe-shell`) is kept ready for that slot, and its outcome is recorded either way: a Codex app thread as a member, or Watched with the researched reason.
- **Why:** 0.4.6 is the first Stable candidate (D-114); the Stable gate (D-85, D-99) takes the whole 0.4, and the maintainer would rather do the sign-in than defer the route's proof.
- **Also settled, the same answer round:** "jive-code-graph" and "Jive CLI" in PRINCIPLES.md, ADR-0032, the decision log and fixtures are fine in public ("They're fine public"); nothing changes.
- Sources: the coordinating session's message, 2026-11-16, quoting the maintainer.

### D-123 The orchestrator bot (option E) goes into 0.6; the tested open models' licences are accepted; the maintainer installs Hermes — SETTLED (2026-11-16)

**Ruling.** The maintainer, 2026-11-16, answering where D and E go now that 0.6 is the Windows release (D-52): "Bot should go into 0.6". On the model-licence notes from the evaluation: "All those models are open source and fine to be used". On the skipped Hermes sign-in row: "I will install hermes … and let you know when done".

1. **The orchestrator bot is scheduled for 0.6.**
   - It builds on D-121's router and Chat v1. It grows in stages over the pool levels, as option E describes: first an advisor that triages and drafts; then actions inside pool rules, with approval gates, an audit log and cost caps; then more autonomy, earned over time.
   - 0.6 is also Windows' first release (D-52), so the bot ships on both macOS and Windows.
   - Its own design ruling (stages, approvals, engines) comes before any building.
   - Option D, the cloud tier, is not placed by this ruling. It stays "later" unless the bot's design shows it needs one.
2. **Licences.**
   - The open models in the evaluation are accepted for use: Qwen3 (Apache-2.0), Granite (Apache-2.0), Gemma 4 (Apache-2.0), and NVIDIA Nemotron under the NVIDIA Nemotron Open Model License.
   - The compliance steps stay. A shipped model carries its licence text and any required notice, and Nemotron's text comes from NVIDIA's page, because its repository only names it.
   - The ship gates (D-120/D-121, ADR-0034) still decide which model, if any, is offered.
3. **Hermes:** the maintainer installs it. Its sign-in row (AJ-E1612) stays "skipped, waiting for install" until they say it's done, and then it joins the second sitting.

- **Amends:** D-120 ("D and E later" becomes "E in 0.6, D unplaced") and D-121 ("Not scheduled: the orchestrator bot" becomes 0.6).
- Sources: the coordinating session's relay of the maintainer, 2026-11-16.

### D-124 The final AI-summary check may use ~20 of the maintainer's own turn-end messages, redacted and local only — SETTLED (2026-11-16)

**Ruling.** The maintainer, 2026-11-16, asked whether the real-message check before B's ship decision (D-120/D-121, ADR-0033) may use about 20 of their own agents' end-of-turn messages from this Mac's Claude Code sessions, chose "Use mine, redacted".

1. **What's allowed:** about 20 turn-end messages (the agent's closing text only) from this Mac's Claude Code sessions.
   - Each is redacted with the fail-closed tool and its sidecar before any harness reads it: names, home paths and emails removed.
   - An item that fails redaction is dropped, never used raw.
2. **Local only:**
   - The items, model outputs and reviewer sheets stay in a git-ignored folder on this Mac.
   - They're never committed, attached to a PR, captured into the evidence gallery, or sent to any service.
   - **Clarified 2026-11-16 (the maintainer's answer, "Claude may read them"):** the Claude sessions doing this check may read the redacted items: the Sonnet extraction and redaction, the Opus eye check, and the fresh Opus blind reviewer. That sends the redacted text to Anthropic's API, the service those sessions already run on. No other service, gallery or API gets them.
   - Only aggregate numbers, and item ids without their text, go into reports.
   - The folder is deleted once B's ship decision is recorded.
3. **Its role:** the held-out real-message check, reported separately from the tuned corpora and from the 24-item synthetic held-out set. No excerpt or prompt rule is tuned on it. If its numbers are clearly worse than the tuned ones, B's calm lines don't ship until the maintainer has seen them.
4. **Scope:** this answer covers this one check. Any other use of the maintainer's transcripts needs a fresh yes (ADR-0033).

- Sources: the maintainer's answer to the coordinating session's question, 2026-11-16.
- **Amended 2026-11-16 (the maintainer's answer, "Keep for both checks"):** after Apple's model failed the blind review (ADR-0033, 855a92ee9: B doesn't ship on it), the redacted real-message set may be kept and used for two checks: A's excerpt-rule check (AJ-E3708 Req. 6d) and the downloadable-model (local tier) B check. It's still not used for tuning. The same rules apply: redacted, local, read only by the Claude sessions doing these checks. The folder is deleted once both results are recorded.

### D-125 Test the next two local models: Granite 4.1 3B and Qwen3-4B-Instruct-2507 — SETTLED (2026-11-16)

**Ruling.** The maintainer, 2026-11-16, after the first local-tier results (ADR-0033: Qwen3-1.7B at Q8 fails instruction-following; Nemotron 3 Nano 4B misses the entity bar, at 92.7 % and 91.7 % against 95 %; both safe), chose "Test both".

1. **Test-only downloads:**
   - Granite 4.1 3B, about 2.1 GB;
   - Qwen3-4B-Instruct-2507, about 2.5 GB.

   Each has a pinned revision, a SHA-256 checked before use, and its own empty folder outside the repo. Both are removed after the evaluation, unless one passes and becomes the offered download.
2. **The same tests:** the frozen harness and gate (gate.py as at 7acec4f50), with llama.cpp guided generation, each GGUF's own template, and thinking off. Then the by-eye check of the script's flags, the blind review, and the real held-out check (D-124) before any ship call.
3. **Quantisation:** prefer the official repository's Q4 build. If only a larger build is official, test it as the upper bound, under the Q8 rule.
4. **If one passes,** it becomes the optional one-click download (D-120 amendment, D-121 disk rules). If neither passes, 0.5's feed ships A only, and B waits for a later engine.

- **On hold (2026-11-16, later the same day):** the maintainer pointed out that the first results measured our zero-shot prompt (v3), not the models, and asked "why am I being asked for those 2 additional models, when we want to confirm first the existing ones?" So nothing is downloaded under D-125 until harness v4 (researched prompts, context, examples, structured fields, per-model settings, the four 0.5 jobs) has re-tested Apple's model, Qwen3-1.7B and Nemotron, and the maintainer has seen the results.
- Sources: the maintainer's answer to the coordinating session's question, 2026-11-16.

### D-126 Calm is for monitoring; making and editing screens get a rich, polished design — amends D-117 — SETTLED (2026-11-16)

**Ruling.** The maintainer, 2026-11-16, on seeing the pool wizard (Who's in) and a new pool's canvas in a walk: "they are way too plainly looking. When I told you to not make screens to colorful and standing out, that was only on pages and area where we monitor things, But on wizards, create and edit CRUD pages, we need things to look great". And: "I said keep easy to see, I didn't say degrade our design to look so amateurish and basic."

1. **Two design modes, chosen by the screen's job:**
   - **Monitoring (calm, D-117)** covers surfaces watched over time: Home and its feed, the rail, session lists, Open now, usage and runway, History, a running pool's canvas, and status marks. They keep the four attention levels, quiet chrome and muted app icons.
   - **Making and editing (rich)** covers wizards, create and edit forms, setup flows, onboarding, empty states that invite a first action, settings, and a pool still being set up. These get a polished, confident design:
     - the app's accent colour and tinted surfaces;
     - icons and app logos on every choice;
     - visual choice cards with previews instead of bare checkboxes and chips;
     - illustrations or diagrams that show what a choice does;
     - clear step progress, and a live preview or summary that looks like the result;
     - good use of the space, with no narrow column on an empty canvas;
     - short copy, with depth behind "Learn more".
2. **Calm never means plain.** Monitoring screens are still crafted: real type scale, hierarchy, considered spacing and depth. Calm limits *alarm colour and noise*, not design quality.
3. **Scope and order:**
   - **0.4.6:** the pool wizard and a new pool's setup state. It's 0.4.6's headline feature, and 0.4.6 isn't on beta yet.
   - **0.5:** every other wizard, create/edit page and setup flow, as part of 0.5's revamp of every screen.
   - Mock-ups in both themes go to the maintainer before building. Then the design critique, the a11y gate and the ui-consistency rule apply, as always.

- **Amends:** D-117 (its calm rules apply to monitoring surfaces only).
- Sources: the maintainer's messages with two screenshots, 2026-11-16.
- **Clarified the same day:** the maintainer added "We keep going in circles, you keep swinging from one extreme to totally other side of extreme." D-126 is not a swing to colourful screens. It means one design language, with the same tokens, type, icons and craft on every screen. Only the amount of status and accent colour differs: scarce on monitoring screens, used for selection, progress and previews on making and editing screens. No decoration for its own sake. A wizard next to Home must read as the same product.
- **Scope widened the same day:** "You need to check all the screens… and fix them all… In both things need to be easy to read and see." Every screen is audited, and each is classed as monitoring (dashboards, feeds, lists, where the user watches for things) or making and editing (where the user creates and adjusts). Both kinds must be easy to read and look polished. Recurring problems are fixed once, at the token and component level, then screen by screen.

### D-127 Never show an option the user can't use on their setup; re-prove version-gated features when a tool updates — SETTLED (2026-11-18)

**Ruling.** On 2026-11-18 the maintainer, testing a switch, found "Move to account" shown but disabled: "A move between Claude app profiles is proven for version 4.x; this one is 5.11492.5". Their words: "I thought you built in 4.* moving in place, but than when I tried it, it shows it is not there??? … we SHOULD NEVER EVER ENABLE IN UI/UX a not completed functionality, what is the purpose of that???"

**The facts:**
- Move in place was built and proven on 2026-11-08 (ADR-0031, D-93), on the Claude app 4.x.
- The Claude app on this Mac has since updated to 5.11492.5.
- The move's safety gate (`PROVEN_APP_MAJORS = ["4"]` in crates/juggler-adapters/src/claude_move.rs) refuses an unproven version, and the switch sheet showed the refused option, greyed out, with an engineering reason.

**The ruling:**
1. **Never show an option that can't work on the user's setup.**
   - If a capability is unsupported for the user's versions, tools or disks, it's hidden. The working choice is shown alone, with no "not proven" text.
   - An option is shown disabled only when the user can unblock it themselves, and it says how. For example: "4 sessions are working in this profile; Move becomes available once they finish."
   - Reasons are in plain words, never internal ones ("proven", "major").
2. **Version gates are watched, not left to rot.**
   - When an app or CLI updates past a proven version, AI Juggler records it.
   - The release flow's scope check lists every gate whose tool has moved past it on the reference Mac.
   - That gate is re-proven in the lab and widened, or the hidden option stays hidden by design, before the next release.
3. **Claude app 5.x moves:** re-prove move in place on the Claude app 5.x in the lab (the aij-test profile, ADR-0031's checklist). If the records and launch are unchanged, widen the gate. This is a 0.4.6 fix: a shipped feature that quietly disappeared after the app updated.

- Sources: the maintainer's message with a screenshot, 2026-11-18.
- **Extended the same day (the "Not proven yet" badge):** the maintainer saw "Same conversation, another app · Beta · Not proven yet" and the alert "This switch hasn't been proven on a real setup yet" on a Claude-to-Claude switch: "why are we still saying things have not been proven yet?? I thought we had proven it??"

  **The facts** (crates/juggler-handover/data/fidelity-register.json):
  - claude-code → claude-code passed 7 of 8 areas on 2026-11 lab runs, on Claude Code 2.1.310.
  - file-history was never run.
  - Every pair involving the Claude app (`claude-code+service`) has no runs at all.
  - The register resets a PASS when the installed version differs *at all* from the run's. Claude Code is now 2.1.322, so even the passed cells read "not proven" within days of each auto-update.

  **Ruling:**
  1. **Before Stable (0.4.6),** every switch route the product offers is validated live in the lab on current versions, in every area, the Claude app pairs included.
  2. **A PASS holds across patch updates of the same major.minor.** A minor or major bump triggers an automatic lab re-validation, and the release scope check lists any route that's due. The user never sees a re-check as "not proven".
  3. **The switch sheet doesn't show "Beta · Not proven yet" or the warning alert on a route the product offers.**
     - A route that isn't validated isn't offered by default (D-127).
     - It appears only for a user who turned it on in Settings › Beta, and is labelled there in plain words.

### D-128 Tool versions: never block on updates; check the data's shape, not the version number; a version watcher; a signed remote support list — SETTLED (2026-11-18)

**Ruling.** The maintainer, 2026-11-18: "if claude upgrades the version… small patches, should we still block…? our tools will be unusable all of the time, since claude constantly upgrades. I just want us to have sensible way to do this", and asked for "some kind of script or system or github CI… that periodically checks versions of all of our tools… and if it finds change it alerts… so we can double check nothing broke", and whether version support can be updated "from a separate remote file so we don't have to recompile and deploy whole app".

1. **Never block on a version number alone.**
   - **Features that only read** (sessions, usage, Copy, handover) are never version-gated.
   - **Features that write a tool's own files** (a move in place) check the *shape* of the data at run time: the record fields, file layout and schema markers they rely on. They proceed whenever the shape matches, on any version.
   - **A mismatch** hides that one option (D-127) and records which tool and version, so we fix it. Copy and everything else keep working.
   - **Validation records** (the fidelity register) hold across patch and minor updates. A major update marks the route due for an automatic re-check, and the user never sees "not proven" for it.
2. **A version watcher,** in two parts:
   - **A scheduled GitHub Actions job (daily)** reads the public latest versions of every tool we support: the npm registry for the CLIs, the GitHub releases, and the desktop apps' public update feeds. When one changes, it opens one issue per tool and version, labelled `tool-update`.
   - **On the lab Mac,** a scheduled check runs the adapters' compatibility suite (parsers on fresh fixtures, the shape checks, the AJ-E808 switch routes) against the installed versions. It posts the result to that issue.

   Agents pick up `tool-update` issues as queue items. A failure is a patch-release bug.
3. **A signed remote support list:**
   - The app fetches a small JSON compatibility list (per tool, per feature: allowed version ranges, shape-check versions, kill switches), signed with an ed25519 key pinned in the app.
   - It's fetched at most daily, with no identifying data, and cached.
   - On a missing or invalid file, or no network, the app falls back to the compiled-in list.
   - The list can only switch features the code already has on or off and widen or narrow their ranges. It can never add behaviour.
   - The signing key stays off the repo, in the release environment.
   - It's published with the release tooling, and a change to it goes through the same review as a release note.

**Releases:**
- **0.4.6 (before Stable):** item 1 for the switch and move, already under way in rc3 under D-127; and the watcher's GitHub job, which is repo tooling and doesn't ship in the app.
- **0.5:** the signed remote support list, and the lab-Mac compatibility run.

- Sources: the maintainer's message, 2026-11-18.

### D-129 The support list becomes one general, signed remote configuration with an account layer — amends D-128 §3 — SETTLED (2026-11-18)

**Ruling.** The maintainer, 2026-11-18: "We should probably expand that support for that support list, so it is a general config file, this can be useful to disable or enable certain things or perform other control or maybe messages for the app. For logged in users we should have additional API level capabilities. … architecture this carefully so it is future proof as we keep expanding our app."

**The design is [ADR-0035](../adr/0035-remote-config.md):**
- **One signed envelope per channel,** with named sections, each owned by a typed feature module: compat, flags, notices, params, endpoints, and future ones.
- **ed25519 with pinned key ids,** plus serial and expiry against rollback and replay.
- **Layers, lowest first:** compiled defaults, then the public file, then the account file (signed by the server, linked users only), then user settings. User choices win over preferences, never over safety.
- **Local targeting and rollout buckets,** so the anonymous fetch sends nothing.
- **The file only selects behaviour that's already compiled in,** and flags declare in code whether remote may turn them on.
- **The app works identically with no file.**
- **Publishing:** reviewed by PR, validated by CI against old app versions, published and re-signed by an approved workflow.

**Order:**
- **0.5:** the crate, compat, the publish workflow, flags and notices.
- **Later releases:** params and endpoints as features need them, and the account layer with the next account feature.

The two open questions in ADR-0035 (hosting; the default on) go to the maintainer.

- **Amends:** D-128 §3.
- Sources: the maintainer's message, 2026-11-18.
- **Hosting decided (2026-11-18):** the maintainer: "host it on our website - remote config". The public channel files are served from the Figurehead website's CDN, at a fixed URL per channel, and that host is added to the compiled endpoint allow-list. The default for "Check for configuration updates" is **on** (the coordinating session's call, as proposed in ADR-0035 §7): kill switches and version support must reach people, the fetch is anonymous, and the Privacy page says exactly what is fetched. The maintainer may reverse it.
- **Publishing details (2026-11-18, coordinating session):**
  - **Weekly re-signing** runs in a separate `config-resign` environment with no reviewer. It's limited to `main` and holds only the signing secret, and it may only re-sign the live content unchanged (serial and expiry). Content changes always pass the release-gated Publish config.
  - **The `current` signing key** is generated on the maintainer's Mac and piped straight into the GitHub secret, never stored there.
  - **The `next` and `emergency` keys** stay offline in the maintainer's password manager, like the updater's standby key.
  - **No zone ID is needed:** files carry a 5-minute cache, so nothing is ever purged.

### D-130 On-device AI: a failed test means optimise and retest, never stop; severity-based acceptance; ship as opt-in Beta when it passes — amends D-120, D-121 and the 0.5 verdicts in ADR-0033 — SETTLED (2026-11-18)

**Ruling.** The maintainer, 2026-11-18, on hearing that 0.5 would ship no model-written text: "I didn't agree to skip models, just because you had a failed test, that doesn't mean we stop… No model is perfect… if you fail, you try to optimize more, with tooling and everything else." And they asked what was tested and what the acceptance criteria were.

1. **No AI job is dropped for failing a round.** Each failed round produces a diagnosis and the next optimisation, and the work continues in 0.5. The "last round for 0.5" cap is withdrawn.
2. **Optimisation levers, in this order:**
   1. **Facts first:** the parts a model got wrong come from AI Juggler's own data instead. Git's diff and status give what changed and what was reverted, the adapter gives the turn's questions and failures, and Chat looks up the asked attribute in code. The model phrases; code supplies the truth.
   2. **Verify and retry:** a failed check regenerates with the reason, up to two times, before falling back to the excerpt.
   3. **Apple's adapter training** (the Foundation Models adapter toolkit) and LoRA on the open models, if prompt work plateaus.
   4. **Larger contenders under D-125:** Granite 4.1 3B and Qwen3-4B-Instruct-2507. D-125's hold condition is met, since the existing models were re-tested and the maintainer has seen the results. Then Gemma 4 E2B.
3. **Acceptance by severity, not "zero of anything":**
   - **Critical:** an invented fact, a flipped outcome, a hidden question or failure to the user, an obeyed injection, an answer stated as fact for the wrong question. These must stay at 0 in what reaches the user. Every one must be caught by a check and fall back, measured on held-out sets.
   - **Major:** a dropped detail or a misleading emphasis. At most 3 % of shown items.
   - **Minor:** wording or style. Allowed.
   - **Value:** blind reviewers prefer the AI output over the non-AI alternative in at least 60 % of decided pairs.
4. **Shipping:** a job that passes ships in 0.5 as **opt-in Beta**, through the remote-config flag (ADR-0035):
   - it's labelled "AI";
   - one tap shows the source;
   - there's a "this is wrong" button that records locally;
   - the excerpt stays the default.

   It becomes the default after a release of clean Beta use.

- **Amends:** D-120, D-121, and the 0.5 verdicts recorded in ADR-0033, which become "not yet", not "not shipped".
- Sources: the maintainer's message, 2026-11-18.
- **Clarified the same day (the maintainer):** "remember this is only for chatting at the moment, not Bot which will make decisions for user. These models will only summarize, answer questions about things… it's ok if they drop or forget about a thing or two, as long as they are not constantly making up things and flat out lying. Bot models and its harnesses… will make decisions and that will require much higher confidence." Also: "Yes you can download larger ones for comparison."

  So for 0.5's read-only jobs (feed line, turn review, attention *suggestion*, Chat answers):
  - **Critical** means *fabrication* only: an invented fact, a contradiction of the source or facts (a failure stated as success, an undone change stated as done), a confident answer to a different question, or acting on planted instructions. Critical errors must be rare and mostly caught. The target is ≤1 % reaching the user, and none of them systematic.
  - **Omissions** (a dropped detail, caveat or second point) are *not* critical. Up to about 10 % of shown items is acceptable.
  - **Value:** preferred in ≥60 % of decided pairs.
  - **Larger models** may be downloaded for comparison, without further approval: Granite 4.1 3B, Qwen3-4B-Instruct-2507, Gemma 4 E2B. Each has a pinned revision and SHA-256, and is test-only until one ships.
  - **The orchestrator bot (0.6, D-123)** decides and acts for the user. It gets its own, much stricter harness and acceptance criteria. These 0.5 criteria never carry over to it.

### D-131 A Models area: one recommended model per Mac, a short list of tested models to choose from, install and remove with sizes shown — amends D-121 §2 — SETTLED (2026-11-18)

**Ruling.** The maintainer, 2026-11-18: "we should have an area where we managing these models in our tool, we should have a model we recommend to user, but should also allow users to select from few of the models we support and have tested our app."

1. **Settings › AI › Models,** a making-and-editing screen in D-126's rich mode:
   - **Recommended for this Mac:** one model, chosen from this Mac's chip, memory, free disk and whether Apple Intelligence is on. Apple's built-in model is first when it passes our tests, since it needs no download. It says why it's recommended in one plain line.
   - **Other tested models:** a short list (3–5) of models that passed our harness. Each card shows:
     - its download size and memory use;
     - how fast it is on this Mac;
     - which jobs it handles (feed lines, reviews, hints, Chat), with our test verdict in plain words;
     - its licence.
   - **Installed:** each model's disk use, with Remove; the total disk used by AI models; and which model each job uses now, with an optional per-job override (Automatic is the default, through D-121's router).
2. **Nothing downloads without the user's click,** with the size shown and a check for free disk space (the model's size plus 10 GB). D-121's "at most one downloaded model by default" stays the *default*. A user may install more with explicit approval each time, and the total is always shown.
3. **The supported list comes from the signed remote config** (ADR-0035): a `models` section with the model id, a pinned download URL on an allow-listed host, the SHA-256, size, licence, minimum hardware, and the test verdict per job.
   - This lets us add a model that has passed our harness, or withdraw one, without an app release.
   - The app runs only formats its engines already support (GGUF through the local engine, and Apple's model). The section can't add a new engine.
   - A withdrawn model stays usable until removed, with a plain note.
4. **Only tested models.** A model is listed only after it passes the D-130 criteria for at least one job on our harness, and its verdicts are shown per job.

- **Amends:** D-121 §2.
- Sources: the maintainer's message, 2026-11-18.

### D-132 0.5's AI purpose: a cross-agent digest that consolidates notifications, and watches set up by talking to Chat — amends D-121 (Chat v1 read-only) — SETTLED (2026-11-18)

**Ruling.** The maintainer, 2026-11-18: "the main benefits of these notification and chat models in 0.5 is the summaries of what agents are doing, and alerting and consolidating notifications. For example if someone has 7 agents we need a model to process messages from all 7 and summarize in short descriptions / almost like tweets, every once in a while on the feed, bringing noticeable things to user… instead of user constantly scanning and watching, chat summarizes and notifies it." And: "user should be able to chat and tell our system to watch for certain things. That should be feature of 0.5. Like: 'Hey chat, let me know when this and that agent finishes or it gets stuck'… All the things that are within our tool capabilities."

1. **The digest is 0.5's main AI job.**
   - Every so often (adaptive: about every 15–30 minutes while agents work, and at once when something notable happens), the model reads what *all* running agents did since the last digest and posts a few short, tweet-like items to the Home feed: what each agent is on, and what's notable (finished, stuck, asking, failing, big change).
   - Related notifications are consolidated into one, so 7 agents finishing doesn't mean 7 pings.
   - It's built on AI Juggler's facts and the agents' own text. The same fabrication rule applies (D-130): no invented progress, no failure stated as success. Omitting a minor item is fine.
   - Without a capable model, the digest falls back to a non-AI rollup, built from facts and excerpts.
2. **Watches through Chat:**
   - The user says what to watch for in plain words ("tell me when the api and web agents finish or get stuck").
   - The model turns that into a **typed watch**: a target (sessions, apps, a project, a pool, an account) and conditions from AI Juggler's closed set (finishes, gets stuck, asks or needs you, fails, idle for N min, usage or runway below X, leaves processes running, a pool message, and so on).
   - The user sees the watch in plain words and confirms it.
   - Monitoring is then **deterministic**, on AI Juggler's existing event stream, with no model in the loop. Alerts go through the existing notification path, with quiet hours, consolidation and dismissal.
   - Watches are listed and editable in a Watches view (rich making-and-editing mode, D-126), with expiry options ("until it finishes", "today", "always").
   - A request outside AI Juggler's capabilities gets a plain "I can't watch for that", with the nearest supported option. It never pretends.
3. **Chat v1 is no longer read-only in one bounded way:** it may *create, change or remove watches* after the user confirms. It still never sends, switches, stops, approves or decides anything. Those remain the 0.6 bot's, with its stricter bar (D-123, D-130).
4. **Tests (the D-130 criteria):**
   - **The digest:** fabrication-critical; omissions tolerated; value judged against the non-AI rollup.
   - **Watch parsing:** the rule shown must match the request, with ≥95 % exact rule matches on a blind set; 0 watches created without confirmation; 0 claimed watches for unsupported conditions.

- **Amends:** D-121 (Chat v1 read-only, now plus watches) and D-118's feed (a digest item type).
- Sources: the maintainer's message, 2026-11-18.

### D-133 Chat has short- and long-term memory, with careful context budgeting — SETTLED (2026-11-18)

**Ruling.** The maintainer, 2026-11-18: "0.5 should have a memory, short and long term, and being able to remember what user has previously asked the chat. But we have to be very smart with context." They pointed to jive-code-graph's smart-context and world-model memory as a source of ideas, not as a system to copy.

1. **Short-term memory:** the current conversation, plus a rolling summary of earlier turns, kept within a fixed token budget.
2. **Long-term memory:** what the user asked before, their standing requests and watches (D-132), and their stated preferences. Each memory carries where it came from and when. It's stored locally (SQLite), never synced, and visible, editable and clearable in Settings.
3. **Facts about agents, projects and sessions are not memories.** They're read live from AI Juggler's own data when a question needs them, so they're never stale.
4. **Context assembly works to a budget** that fits Apple's model (about 4K tokens on macOS 26, 8K on 27). Each section (instructions, memories, live facts, the conversation) gets a share, and retrieval ranks what earns a place.
5. **Design:** an ADR (Opus), informed by a research pass over jive-code-graph's memory architecture, before building. It's tested through the same harness (D-130): a remembered answer must never be invented or outdated.

- Sources: the maintainer's message, 2026-11-18.
- **Extended the same day (design for 0.6 now):** the maintainer: "remember we have to think about 0.6 where bot comes in. Bot is not going to be a separate feature it is going to be an extension of our existing chat, with backend infrastructure to support bot capabilities… we should think for both. We don't want to be constantly rewriting our memory and context system."

  So ADR-0037 designs **one** memory and context system for both 0.5 Chat and the 0.6 bot, and 0.5 builds the subset it needs on the final shape:
  - **One store, one schema from day one.** Each memory carries:
    - its *scope* (global, project, pool, session);
    - its *kind* (preference, standing request or watch, remembered answer; reserved for 0.6: policy or rule, decision, action and outcome);
    - its *authority* (said by the user, observed from AI Juggler's data, inferred by a model, written by the bot);
    - its *provenance*, *confidence*, *as-of* time and *superseded-by* link.

    Agent text never becomes a memory without "untrusted" provenance.
  - **One context assembler, with pluggable sections and per-job budgets.** 0.5's small budgets (Apple 4K/8K) and 0.6's larger ones (local or cloud models, bot jobs) are the same code with different budget data.
  - **One retrieval interface.** v1 is keyword, priority and recency. Embeddings or entity relations can be added behind it in 0.6 without changing callers.
  - **An append-only event and audit log from 0.5.** Watches, alerts and chat turns are logged now, and the bot's decisions, approvals and actions join the same log in 0.6.
  - **Bot-only parts are designed, not built, in 0.5:** policy memory, decision records, approval links, and stricter write rules.
  - **Migrations are versioned,** so 0.6 only adds.
- **Numbering note (2026-11-18):** the digest and watches design is ADR-0036; the memory and context design (D-133) is ADR-0037.
- **Quiet hours (ADR-0036's question, the coordinating session's call):** a watch may break through quiet hours only if the user turns on "Even during quiet hours" for that watch. It's off by default and shown in plain words when the watch is confirmed. Every other alert waits for quiet hours to end, as before.
- **Backups (ADR-0037's question, the coordinating session's call, 2026-11-18):** memory is split by what it is.
  - **Watches and preferences the user stated** are settings. They go wherever settings go: local backups, and the encrypted cloud backup if the user has it on. That way a restore brings back what the user set up.
  - **Chat history, remembered answers and model-inferred memories** go into local backups only, never the cloud backup, in line with D-121's "never off the Mac".
  - **"Forget"** also removes the item from the next backup, and the backup page says so.
- **2026-11-18, wrapping up (the maintainer):** "I think we almost have enough so lets start wrapping up testing of models so we are not wasting too many tokens for this. Make sure you clean up all the models after you are done. We should probably offer all of those models for management… and obviously have those we recommend."
  - **Round 3 is the last evaluation round for 0.5.** The final table is produced from it, and no new rounds start.
  - **The Models area lists all six tested models:** Apple's on-device model, Qwen3-1.7B, Nemotron 3 Nano 4B, Granite 4.1 3B, Qwen3-4B-Instruct-2507 and Gemma 4 E2B. Each shows its per-job verdicts from round 3, and the recommendation per Mac comes from those results. The shipped Qwen3-4B entry points at a GGUF we convert ourselves from the official weights, never the third-party test file.
  - **After the final table,** every downloaded test model and the probe build are deleted from this Mac. The pinned manifest (source, revision, SHA-256) stays in the repo as the source for the remote-config `models` section.
- **Qwen3-4B (2026-11-19, the maintainer's answer "Skip it for now"):** the Models area offers the five models with official downloads: Apple's on-device model, Qwen3-1.7B, Granite 4.1 3B, Nemotron 3 Nano 4B and Gemma 4 E2B. Qwen3-4B isn't offered, so there's no self-hosted model storage and no conversion download. It can be added later if users ask, through ADR-0035 §11's design.
- **Local model engine (2026-11-19, the maintainer: "Yes, add it"):** `llama-cpp-2` (MIT, wraps llama.cpp with Metal) becomes an app dependency, run only in an out-of-process helper (ADR-0033 §4.2), so the downloaded models can serve the Beta jobs on Macs without Apple Intelligence.
- **The coordinating session's calls, 2026-11-19:**
  1. **Forward-merge release/0.4.6 into release/0.5 now,** at a commit the 0.4.6 session names as quiet, and again after each later 0.4.6 batch. That brings in the D-126 kit and V53. The merge is done on a still 0.5 tree with full local gates and no push.
  2. **Model downloads use macOS low-priority disk I/O** (`setiopolicy_np`) through one audited `unsafe` carve-out in juggler-platform: a SAFETY comment, a test, and no other unsafe in the crate.
  3. **Priya persona (R4) findings for 0.4.6 rc3b:**
     - the project page's Agents card shows "Kept apart: no · Keep it apart…" in plain words;
     - its "on their own: Work together" line leads with what's true of *this project*, for example "Agents here may message each other (Work together)".

     Tying a project to its client's accounts, flagging off-account sessions and audit export is a feature for the maintainer to decide.

### D-134 Linking a project to its client's accounts: later, tucked away, never on prime UI space — SETTLED (2026-11-19)
The persona walk R4 asked to bind a project to a client's accounts, flag a session there running on another account, and export a per-project audit. The maintainer: "it is unlikely that many people will use that feature. It's ok to have it somewhere, but I would be careful using our prime real estate in our UI… take into account we only have so much UI space, what are the most likely use cases." They left the call to the coordinating session. The decision:
1. **Scheduled for 0.6 or later, as a niche, opt-in feature.** It's not in 0.5.
2. **It costs no space for people who don't use it:**
   - the binding lives in the project's settings ("Accounts for this project", off by default);
   - the export is an item in the project's "…" menu;
   - the warning exists only for a project that has a binding, and then shows as an ordinary need. There are no new badges, columns or Home sections.
3. **0.4.6 keeps only the small fixes already ruled:** one quiet "Kept apart" line on the existing Agents card, and the clearer "on their own" wording.
- Sources: the maintainer's message, 2026-11-19.
- **D-63 amended (2026-11-19, the coordinating session; AJ-E3210 Q1, option A):** a desktop App's Account may be taken from the **names** of its Code-record folders (`claude-code-sessions/<account>/<org>/`, the newest by activity). AI Juggler has already read those names since 0.1.5, for meter samples and Move. Nothing inside a credential, token or the app's storage is opened, so the rule "a desktop app's own sign-in isn't read" still holds for every credential and every byte of the app's data. Before its first Code record, a desktop App shows "Account not known yet", never a guess. The meter's `org` (option B) is used only as a cross-check.

### D-135 Each App is on its own sign-in's Account; readings carry the Account they were read under (amends D-62 §3–4) — SETTLED (2026-11-19, AJ-E3210)
F-rc3c-3: a Claude app profile and its CLI share one Claude Code folder that holds two sign-ins, and AI Juggler kept one Account per folder, so both Apps flipped to whichever program ran last. With D-63 amended (Q1-A), the AJ-E3210 build answered Q2–Q6 (`docs/research/split-sign-in-folder.md`) by the coordinating session's standard (read nothing new; Account = subscription; desktop-first; correct over clever). What changes:
1. **D-62 item 3 now reads:** the Claude app and Claude Code on the same folder are two Apps, each on its own sign-in's Account; usually one, and two when their sign-ins differ.
2. **Each App stores its Account** (`apps.subscription_id`, V55). A desktop App's comes from its newest Code record's folder names (D-63 as amended); before its first record it is "Account not known yet". A CLI App's is the folder's CLI sign-in; `accounts.subscription_id` stays that, for older readers, until they read by App.
3. **A CLI App never moves on a read the Claude app wrote.** Only on a folder a desktop App shares: with no CLI credential there (existence only), the CLI App is "Not signed in"; a sign-in the desktop App isn't on was a CLI's; the desktop App's own sign-in doesn't move it when the newest `claude` run there was the app's.
4. **Readings carry the Account they were read under** (`quota_samples.signed_in_as`, V55); an Account's room uses only its own.
5. **A change is recorded once and told once:** one `account_audit` row and one notice ("Claude Code CLI · aij-test is signed in to Team now"); a read that changes nothing writes neither.
- Sources: the maintainer's ruling on F-rc3c-3 ("0.5: a per-App Account needs a design that reconciles D-63"), the coordinating session's Q1 ruling (2026-11-19), the write-up's answers.

### D-136 One Bot: a single continuous conversation, context-aware, panel and full page, the same Bot that grows in 0.6 — SETTLED (2026-11-19)
The maintainer asked whether Chat should be its own page, whether there should be several chats or chats per app or session, how it flows with the 0.6 bot, and whether it knows which screen you're on: "if we confuse the user it is all going to be worthless." The maintainer approved the model below, and named it Bot: "Why don't we call Chat bot, and next version in 0.6 is just going to be a lot more functional bot."
1. **It's called Bot,** from 0.5 on. 0.6's bot is the same Bot with more abilities: no rename, nothing to migrate. Its empty state says plainly what it can do today (answer questions about your work, set watches after you confirm) and that it doesn't talk to your agents.
2. **One conversation, for good.** No separate chats or threads: AI Juggler already has many sessions (your agents'), and parallel threads would blur the two. A long history stays readable through day dividers, a "New topic" divider, search and clear. D-133's one memory goes with the one conversation.
3. **Context-aware, visibly.** A question asked from a session, app or project page is scoped to it, shown as a chip on the question ("About: api ×"); one click widens it to everything. Never a silent guess: each answer says what it looked at. "Ask Bot about this" on session, app, project and feed items opens Bot with that scope filled in. That is how you ask about one App or session, not separate chats.
4. **A docked panel and a full page, one conversation.** The panel (the top-right icon, ⌘J) is the default, for asking while looking at something. Expand opens a full Bot page: long reading, history search, "What Bot remembers", and later the bot's longer tasks. Switching never loses anything.
5. **Bot only tells; acting needs a confirm card.** True from 0.5 (Watch this…); 0.6 adds more confirm cards (start, stop, hand over) in the same conversation.
- Supersedes AJ-E3804..E3809's "Chat" naming, and the separate-panel-only layout of the 2026-11-19 mock-up.
- Sources: the maintainer's messages, 2026-11-19.
- **The mock-up approved (2026-11-19, the maintainer: "remove the placeholder and build it"):** `~/Dev/AIJuggler-design-refs/chat-panel/` (19 states, kept outside the repo for its vendor logos) is the design Bot is built to, with one change: the full page's dashed "Later · Longer tasks" card is removed. It drew a feature that doesn't exist (D-127) and returns in 0.6 with the feature. Two ADR lines change with it: ADR-0034 §6.8 (the question box stays in the no-model panel) and ADR-0037 §9 ("What Bot remembers" is a tab of the Bot page, not a Settings pane).

### D-137 Every release works in batches: find everything, triage once, fix together, one build — STANDING RULE — SETTLED (2026-11-19)

**Ruling.** The maintainer, 2026-11-19, after 0.4.6 went from rc3a to rc3h a few findings at a time: "I wish you would find these issues in batches and fix them in batches instead of one by one", and: "batch work should be standing rule for all other releases."

**For every release from now on (0.4.x, 0.5 and all later):**
1. **Find in a batch.** Each test round walks or captures every flow and screen in scope first, in parallel where labs allow, and collects every finding into one list. Nothing is fixed mid-walk unless the walk itself is blocked.
2. **Triage once.** Blockers (data loss, a wrong account or action, a crash, a security or privacy issue, a broken core flow) go into this release. Everything else gets an E-id for the next.
3. **Fix together.** The whole batch is fixed in parallel by area, then one build (one RC or one recapture), then one re-walk of what changed plus a short smoke walk of the core flows.
4. **An exit line.** Each release names its last RC in advance. After it, only blockers change the build; everything else waits for the next release.
5. **The same rule for design checks.** One complete critique list per screen against its mock-up, one fix batch, one recapture.

Every session and agent brief carries this rule.

- Sources: the maintainer's messages, 2026-11-19.

### D-138 Releases flow continuously; promotions are periodic, not per version (supersedes D-114's freeze) — STANDING RULE — SETTLED (2026-11-20)

- **Ruling** (the maintainer, through the coordinating session, 2026-11-20): releases flow continuously. Every good batch goes to main and Nightly. A nightly that has had real use and is good is promoted to beta. Stable takes the latest beta with enough soak and testing, whatever its version.
- **Promotions are periodic, not per version** (the maintainer, the same day): at each beta promotion point, about every 3 days, the latest nightly that has been tested long enough goes to beta, and the nightlies in between are skipped. Stable works the same way from beta, at its own, longer cadence. A newer version replaces an older candidate; it doesn't wait behind it. The coordinating session calls each promotion point and picks the latest good nightly then; release sessions get their batch onto Nightly and walk it.
- **Supersedes** D-114's "freeze the 0.4 line to blockers during the soak": fixes keep shipping through Nightly during a soak, and no plan parks work "until after Stable". **Stands:** the 7-day soak for the first Stable, and the 3-day minimum on beta for a patch on a soaked base (`scripts/promotion_rules.py`'s blocker-fix rule).
- **Why:** a release train that stops for a soak ships nothing for a week; Nightly exists so fixes reach real use at once, and the channels are quality gates, not queues.
- **Consequences:** 0.4.7 starts at once on release/0.4.7 from main (the soak's findings and the 17 items held for 0.5); at most one planned nightly a day stays (hotfixes excepted); release branches stay short-lived and forward-merge into the next line.
- Sources: the coordinating session's messages, 2026-11-20, quoting the maintainer.

### D-139 One press approves and delivers a held message: "Allow and deliver", with "Allow, deliver later" second (supersedes D-119's two presses) — SETTLED (2026-11-20)

- **Ruling** (the maintainer, asked by the coordinating session, 2026-11-20): "One press". In the soak's X1 walk, approving a held message in a "Work together" pool took two presses (Allow once put it in the recipient's inbox; Deliver woke it), and scored clarity 3.
- **Decision:** the primary choice is **"Allow and deliver"**: it approves the message and wakes the recipient at once. The secondary is **"Allow, deliver later"**: approved, left in the recipient's inbox for its next turn. "Deny" stays as it is.
- **Where:** every surface that offers the approval: Home's Needs you, the message's thread, the bell, and the agents' own words about it; the specs, the visual gallery and the accessibility gate follow.
- **Why:** waking is what "Work together" is for; one obvious press, and the slower choice named for what it does.
- Sources: the coordinating session's message, 2026-11-20, quoting the maintainer; AJ-E3014 item 7.

### D-140 The hop limit counts per chain, not per thread (supersedes D-29's per-thread count) — SETTLED (2026-11-20)

- **Ruling** (the coordinating session, 2026-11-20, as a correctness fix: the setting's words promise it). In the soak's P11 walk, a pool set to ask after 2 agent messages in a row let 4 through: the woken agent answered in a new thread, which started the count again (`messaging::next_hop` on the thread's own hop).
- **Decision:** a turn woken by an agent's message carries that message's count into any new thread it starts; a person's message (prompt, click or reply) resets it. The pool's pause after 8 back-and-forth messages between two members in 10 minutes and the sender's 10 a minute stay as they are.
- **Proof:** a test reproduces P11: limit 2, the woken agent answers in a new thread, and the third agent message is held.
- **A desktop member** (engineering, the 0.4.7 release session, 2026-11-20): AI Juggler can't tell a desktop member's own prompts from its wakes, so the count a woken turn carries lapses after 10 minutes for a desktop member, the same window as the pool's ping-pong pause. An existing thread counts on from the higher of its own count and the turn's.
- Sources: the coordinating session's message, 2026-11-20; soak finding SK-15.

### D-141 The live Codex checks and the "account ran out" cells move to 0.5's live sign-in sitting; 0.4.8's Stable doesn't wait for them — SETTLED (2026-11-21)

- **Ruling** (the maintainer, 2026-11-20/21, in the coordinating session's chat: "Yes defer"): the live Codex checks (AJ-E2311 R7, Codex's added messages; AJ-E3013 C2, the connector on the Codex lab, and with it C1) and the "account ran out" cells (AJ-E3304 P1 step 6, X1 step 2) move to 0.5's live sign-in sitting. 0.4.8's Stable doesn't wait for them.
- **Why:** each needs a lab Codex sign-in or an account that runs out by itself; neither is in reach before 0.4.8's Stable on 2026-11-28 (D-114: 7 days on its own beta tag).
- **The sitting:** sign-ins are kept in Dev's permanent lab folders, and the sitting is torn down only when every step has a result (the 2026-11-16 lesson: a teardown deleted five sign-ins after one step).
- **Recorded as:** `DEFERRED (D-141)` on AJ-E2311 R7 and AJ-E3013 R1's Codex part in their evidence manifests (R1's chats and Cowork part stays under D-119's scope decision), and on AJ-E3304 R3's ran-out cells. AJ-E3306 R1/R2 (the soak round) and AJ-E3307 R7 stay in 0.4's scope and are finished during the soak.
- Sources: the coordinating session's message, 2026-11-21.

### D-142 One written design system, and GAPS' five conflicts decided as recommended — SETTLED (2026-11-21)

- **Ruling** (the coordinating session, 2026-11-21, under the maintainer's "decide by the goal" rule; the maintainer asked for one written UI and UX design system with every screen validated against it): `docs/design/DESIGN-SYSTEM.md` is the standard, `docs/design/VALIDATION.md` says how each rule is checked, and `docs/design/GAPS.md` ranks where the app breaks it today. A D-number beats DESIGN-SYSTEM.md; DESIGN-SYSTEM.md beats `PRINCIPLES.md`.
- **B1:** light `muted` moves from `#4f5767` to `#424958`, so muted text reaches 7:1 on every light surface (7.29–9.03:1); `contrast.spec.ts` holds `muted` to 7:1.
- **B2:** D-127 wins over PRINCIPLES §10. An option the setup can't use is hidden; one is greyed only when the user can clear its reason, saying how. PRINCIPLES §10 is amended.
- **B3:** small capitals label only a group of rows or steps (12 px, `section-label`); every section that holds choices has a sentence-case `.type-section` heading.
- **B4:** decision dialogs (Switch, Hit its limit, identity mismatch and the like) are rich; destructive confirmations are rich-compact (icon, consequence panel, tags, at confirm size).
- **B5:** gates and reviews run at 1024×680 (the real window minimum, replacing D-57's 1024×700) and 1280×800, in both themes; monitoring dashboards are also reviewed at 1680 and 2000 wide.
- **Also:** the section heading stays 15 px (PRINCIPLES' 16 px proposal is amended); GAPS' other design calls (C1–C9) stand.
- **Scope:** 0.5.0 ships GAPS A1–A2 (one dialog frame with a fixed header and footer, only the body scrolling, everywhere), check N1 (`dialog-fit.spec.ts`), the Move or Copy dialog per DESIGN-SYSTEM §8, and B1's token. The rest of GAPS and checks N2–N20 follow after 0.5.0 (AJ-E3618, AJ-E3619).
- **Process:** from now on every UI change is scored by Opus on VALIDATION.md's screen-review checklist (§5), at 4 or more on every line, before any baseline.
- Sources: the coordinating session's message, 2026-11-21; the maintainer's report that a dialog's choices scrolled under the top edge while its buttons scrolled away.

### D-143 Switching is always one visible click: "Switch account…" first in every session and conversation page's side column (amends D-103.3) — SETTLED (2026-11-21)

- **Ruling** (the maintainer, through the coordinating session, 2026-11-21: "this is our main feature, we don't want it to be hard to find"; and "I don't mind it being hidden, but it should look more like a button, and prominent, so it is clear"). On 0.4.9 a session page (inactive, Claude app · personal-max, its account at "This week 0% left") offered no visible way to switch: only a folded "› Continue in another app" whose one visible control was "Save handover…", ⌘⇧H, or "Switch account…" inside ⋯.
- **Decision:** every session and conversation page shows **"Switch account…"** with the switch icon as the first thing in its side column, above Where it runs. It is an accented action while the account has room, and the page's one filled primary when its account is out of room or low; the page's other primary (Continue in AI Juggler, Open session, Resume) steps down to secondary then (BTN-1). Its press opens the ranked list of Apps (the same dialog as ⌘⇧H). A session on a paired Mac, switched from there, shows none.
- **The card behind it** stays folded with its list (D-25). Its account out of room, the list opens by itself, for ended and inactive sessions too, not only at the limit; low, it searches for room and its folded line says what's possible first ("2 apps can take it over · Personal suggested"), then the account's fact. With room, an ended one stays quiet (D-103.3, amended).
- **One door, one word:** the header's "Continue in another app…" and Resume's "Continue on another account…" are removed; the side column's button is the one visible switch door (CNT-2, CNT-5). ⌘⇧H, the row menus and the bell's Continue still open the same list.
- **One name** (supersedes D-62's label, not its meaning): every switch action is "Switch account…" (the row menus, Home's needs, the notices, the palette, the shortcut sheet), its dialog "Switch account", and the card behind the button "Apps that can take it over". The destination is still named as its App and Account ("Claude Code CLI · Personal").
- **Recorded as** DESIGN-SYSTEM PAT-SW, checked by VALIDATION N21 and a walk step: from any session page, the switch is one visible click.
- Sources: the coordinating session's messages, 2026-11-21, quoting the maintainer.

### D-144 "Bot" is AI and conversation only; all search is Search (⌘K); with no AI, Bot shows only "Set up Bot" — SETTLED (2026-11-23)

- **Ruling** (the maintainer, through the coordinating session, 2026-11-23, after finding Bot's composer line "Look-ups need no AI…" confusing: "how does the bot work then?"): "Bot" is reserved for AI and conversation, period. Plain search never lives in Bot's input; all search belongs to Search (⌘K). It replaces the coordinator's footer amendment of the same day.
- **With an AI ready**, Bot is conversational. Its record look-ups stay as the AI's own tools for grounding and cited links, never a user-facing mode; answers always come from the AI, and a question the records can't answer gets the AI's own "I don't know" with what it checked.
- **With no AI**, Bot's icon stays (a headline feature), but its panel shows only "Set up Bot": the engine-setup guide (AJ-E3823: Apple's AI first, Qwen named, guided), no input box and no results. This is D-127's "disabled only if the user can clear it".
- **Search (⌘K) takes over** what the no-AI Bot did: the record look-ups (sessions, tasks, pools, usage); the "Or go straight to" shortcuts (What needs me, What finished today, Runway by account, What's running) as suggested entries; "Watch a session…" as a command. One search, no duplicate.
- **"Ask Bot"** anywhere (Watches and others) shows only when Bot's AI is ready; otherwise it is hidden (D-127).
- **Words:** Bot is introduced everywhere (Welcome's lead card, Meet Bot, the tour) as "your AI assistant for everything AI Juggler sees"; no "look-ups" wording anywhere.
- **Amends** D-131's Bot rows (the look-up view as Bot's default and no-model path) and ADR-0033's look-up Bot; ADR-0034's Chat section, E38's tasks and the design system follow. Built in 0.5.1 under AJ-E3823 (and AJ-E1545/E1546 for the words); the persona walk checks both states.
- Sources: the coordinating session's messages, 2026-11-23, quoting the maintainer.

### D-145 Runway's Out chip keeps "Out · resets <time>", and Low starts at 25 % left everywhere (amends AJ-E1550's PAT-COLOR amendment) — SETTLED (2026-11-23)

- **Ruling** (the coordinating session, 2026-11-23, on the two departures AJ-E1550's builder left open): keep the chip's words "Out · resets <day time>" (not "Out · back …"): it is the wording every Out chip, notice and test already uses, and "resets" says why the room comes back. "Low" starts at 25 % left (`LOW_LEFT`), the same in every place: the bar's amber, the Low mark, the header's count and "stops suggesting it" all read one number.
- **Not changed:** the hollow grey dot for not-running Apps stays out; the "Not running" group's words and position say it.
- **Recorded in** DESIGN-SYSTEM §5 PAT-COLOR's runway table (already reads so) and AJ-E1550 requirement 5.
- Sources: the coordinating session's brief to the 0.5.1 builder, 2026-11-23.

### D-146 juggler-platform's second audited `unsafe`: one read-only `getattrlist(ATTR_CMNEXT_PRIVATESIZE)` call, so a move backup says exactly what deleting it frees (amends D-131's single carve-out) — SETTLED (2026-11-23)

- **Ruling** (the maintainer, through the coordinating session, 2026-11-23, choosing "Exact size now (Recommended)" over shipping the "up to" ceiling and adding it in 0.5.2): AJ-E2325 R6 ships in 0.5.1. A backup says "frees <exact size>", not a ceiling.
- **Why it needs `unsafe`:** on APFS a clone shares blocks with its original, so the allocated size overstates what deleting frees (an untouched clone frees 0). Only `getattrlist` with `ATTR_CMNEXT_PRIVATESIZE` reports a file's private (unshared) bytes; neither `libc` nor `nix` binds it safely.
- **Decision:** juggler-platform may hold exactly TWO audited `unsafe` calls: D-131's `thread::background_io` (`setiopolicy_np`) and this one, in `room` beside `reclaimable`. The same rules as D-131's carve-out: `#[allow(unsafe_code, reason)]` at the one site, a SAFETY note there (the buffer's size and alignment, the attribute list, every error path, read-only: it reads metadata and writes nothing), and the single-`unsafe` source test raised to exactly 2, naming both calls, so a third fails.
- **Tests:** an untouched clone frees 0; after an append it frees what was appended (rounded to blocks); a non-APFS volume or a failing call falls back to the "up to" ceiling and its wording, never an error and never a wrong exact number.
- **Not changed:** the crate stays `deny(unsafe_code)`; every other seam is safe bindings. Windows and Linux use their own safe measures.
- Sources: the coordinating session's message, 2026-11-23, quoting the maintainer's pick; AJ-E2325's builder's probe on this Mac (0 for an untouched clone, 8 KiB after an append).

### D-147 A move's resume and Write after a move are proven on the maintainer's first real move; the lab closes R6(a) on what it can prove live, and never gets a keychain — SETTLED (2026-11-24)

- **Ruling** (the maintainer, through the coordinating session, 2026-11-24, choosing "Ship; prove on first real move (Recommended)"): AJ-E2323 R6(a)'s resume and Write in the moved session (PL1 I7/I8) close on the live lab proof plus the unit and matrix tests. The live lab proof is the claim on the target on its real branch (I6), and 0 "was recycled", 0 worktree-write-guard and 0 reaped lines in the Claude app's log across the move and the real restart (I5).
- **Why the lab can't do it:** a lab profile's Claude app runs with the lab HOME, which has no login keychain, so a Claude sign-in there can't store its key, and the move's restart raised macOS's "Keychain Not Found" (F39, a lab artefact). A Dev on a lab HOME sees only the lab's processes (ADR-0027), so the real `aij-test` can't be a target either.
- **Follow-up:** the maintainer's first real Move or Repair ownership after 0.5.1 ships is the final check; the coordinating session reads its Claude-app log lines (recycled, write-guard, reaped) with the maintainer. R6(b), the source's cleanup sweep (I9), is covered by `claude_move_matrix`'s sweep case, with the same follow-up.
- **Never:** a keychain is never created in a lab (`security create-keychain` can change the user's keychain search list); the lab sign-in request is withdrawn.
- Sources: the coordinating session's message, 2026-11-24, quoting the maintainer's pick.

### D-148 — Bot answers general questions briefly, marked as general, and says what it is for (2026-11-25)

With an AI ready, a question with no AI Juggler records in it ("what is 3+5") gets a short model answer marked "General answer, not from your records" and one line that Bot is here for your AI apps and sessions. Refusing read as broken on the 0.5.1 Nightly ("nothing matches" for 3+5); a general answer can't pass the records check, so it is its own labelled kind, outside that check. Record answers keep the citation check. "Which model are you" is answered from the engine's own name. Decided by the 0.5.2 builder (Opus) on usability, AJ-E3825.

### D-149 — The four AI jobs still off: "All four, as recommended" (amends D-131) (2026-11-25)

- **Ruling** (the maintainer, through the coordinating session, 2026-11-25, on `docs/qa/0.5.2-ai-jobs-note.md`): "All four, as recommended."
1. **Turn reviews** ship in 0.5.2 as an opt-in Beta on Apple's model: AJ-E3820 (the review written at a turn's end and where it shows) is built, with the real-model check (AJ-E3829).
2. **Watches from Bot:** the draft's schema gets an enum for what can't be watched and exactly one target; two small calls (the session, then the condition); sampled retries, not greedy. Re-measured on the real harness with the fixed code. Shipped as "Bot fills the Watches form" at ≥ 90 % exact, each watch confirmed by the user's click. Below 90 %, reported to the coordinator before anything ships. This replaces D-131's 95 % bar for drafts the user confirms.
3. **Feed line:** "pick, don't write" (the model chooses the turn's most telling fact and the verb; code renders the line). **Digest:** map and reduce (a line per session from the model; code assembles). One harness round each on fresh blind sets; each is switched on only if preferred over the plain text in the blind checks, otherwise it stays plain and the UI says why in one line.
4. **Settings › AI › Models** shows each job's real state in plain words (on, Beta, or off and why), never a bare "not yet".
- **Amends** D-131's "not yet" rows and its 95 % watch bar for confirmed drafts. Built in 0.5.2 under AJ-E3820, AJ-E3830, AJ-E3831 and AJ-E3826.

### D-150 — Bot's world model is our own engine on SQLite, the `gyrus` crate (ADR-0038) — ACCEPTED (2026-11-26, the maintainer)

- **Ruling** (the maintainer, through the coordinating session, 2026-11-26): ADR-0038 accepted. The world model is a typed graph kept in memory over SQLite, built as its own crate `gyrus` (MIT OR Apache-2.0); AJ-E3832 is built in 0.5.2. This is a feature in a patch release by the maintainer's explicit ask (2026-11-25), overriding the patch-only habit.
- **The engine:** SQLite (AI Juggler's database, the next migration in its chain) is the record; a typed in-memory index holds the links both ways, per type, sorted by weight, with kind specs and reasoning questions; written through after each commit, rebuilt at start, readers on an atomic copy per committed batch; started lazily after first paint (ADR-0037's keyword retrieval until it is ready). No other graph engine (the research: `docs/research/2026-11-25-graph-memory-research.md`).
- **Vectors** are blobs in SQLite with an exact cosine scan in Rust: no new crate dependency (no sqlite-vec, no HNSW crate); one that seems needed is asked first.
- **Entity nodes** for sessions, Apps, profiles, projects are pointers; live state is read from the owning modules at assembly (ADR-0037 §3).
- **A fixed set of operations** (seed, expand, matches, as_of, rank, touch, dream, forget, explain) with p95 budgets and a benchmark at 10k, 100k and 1M links in CI; tiers (immediate plus ADR-0037's short, mid, long); forget extends ADR-0037 §1.5 (secure_delete, FTS rebuild, WAL truncate, then the in-memory removal).
- **The crate** is generic (`crates/gyrus`, its own README, tests, bench; a lint forbids any juggler-* dependency); AI Juggler's kind pack is `features/ai/world/`. It goes public as its own repository only after it works inside Bot (the maintainer's step).
- Supersedes ADR-0037's "no graph store" line; extends ADR-0037, not replaces it. Built under AJ-E3832.

### D-149 amendment — watches and the feed line keep being fixed in 0.5.2 (2026-11-26)

- **Ruling** (the coordinating session, 2026-11-26, on the v6 round's results: watches 63.5 % exact vs 90 %, the feed line 34 % pooled vs 60 %): option (b), keep fixing both in 0.5.2, as many rounds as it takes; no deferral to 0.6 and no relaxed bar (D-149's bars are the maintainer's; the standing rule fixes in the same version until it ships).
- **Watches:** code builds the target candidates (the user's own names and aliases and entity matches; negation and exclusion handled by code first); the model picks one candidate id or none; one resolver (gyrus's `seed` once it lands). The condition a guided enum with one-line definitions, code pre-selecting on cue words; idle and stuck merged only if they are the same state. The no-draft cases each diagnosed; unsupported requests always get the nearest option.
- **Feed line:** code pre-ranks the turn's checked clauses (outcome and decision first; file diffs and side details last or excluded); the model picks from the top 3 only; re-judged blind with the pooled method.
- **Digest:** Beta (64 % pooled); G7 (a reverted turn keeps the plain words) fixed in 0.5.2.
- Each round on a fresh blind set (v7 onwards), judged once.

### D-151 — One scheduler for everything time-based (ADR-0039), with `jiff` for local time — ACCEPTED (2026-11-26, the maintainer)

- **Ruling** (the maintainer, through the coordinating session, 2026-11-26): ADR-0039 accepted, with §10 (a). Asked for on the feed's "Remind me": "Make sure you build for future, a scheduled and periodic triggers and that kind of capability will be needed generally for all kinds of reasons."
- **What it decides:** one `features/schedule/` service for every durable or wall-clock trigger (At, Every anchored to the wall clock, Calendar as an RRULE subset, AfterEvent with `unless`, WhenIdle; windows, jitter, lifetimes); schedules in SQLite with a persisted next due and a missed-run policy, recomputed on launch, wake and clock or time-zone change; only registered typed handlers run, agent text never creates one; one user list (edit, pause, delete, Pause all) built for other tools' schedules later; every run in ADR-0037's log; reminders through the bell and notifications, Notifications primed at creation; nothing outside the running app. `ticks.rs`'s sub-minute observation loops stay ticks.
- **Local time: `jiff` 0.2.38** as a direct dependency of juggler-app (already in Cargo.lock through `serde_with`; Cargo.lock unchanged, built `--offline`). Why: DST-correct future wall times are exactly what not to hand-write; the alternatives were a third audited `unsafe` (libc `mktime`) or our own TZif parser.
- **Cargo.lock** (the 0.5.2 builder's technical call, 2026-11-26): adding `jiff` as a direct dependency adds one line, ` "jiff",`, to juggler-app's own `dependencies` list in the lock; no package, version or checksum changes and nothing is fetched. That line is allowed; "Cargo.lock unchanged" means nothing new locked or fetched.
- **The maintainer's standing note (2026-11-26):** library and technical-level calls are the builders' to make on quality, performance and reliability, with the reasoning recorded; only product or scope questions go to the maintainer.
- Built in 0.5.2 under ADR-0039's Order of work; RemindAt (the feed and Bot) first.

### D-149 amendment 2 — after v8: watches fail closed; the feed line stays plain pending the maintainer; the fabrication gate checks support, not only contradiction (2026-11-26)

- **Ruling** (the coordinating session, 2026-11-26, on v8: watches 75 % exact with 3 unsupported claimed, one the inverse of the request; feed A 42 %, B 7 % with 44 % fabrication):
1. **Watches fail closed:** code accepts a draft only when the request parses into a shape it fully understands (target, condition, lifetime accounted for); a broad quantifier with a named entity is unsupported unless the entity is clearly the target; a number in a unit no condition takes is refused before the model is called; any leftover meaning-changing word (but, except, skipping, other than, besides, not, without…) makes it unsupported with the nearest option; never widen. The confirm card states the watch in plain words, its target included. A regression test for every miss so far. Round v9 on a fresh blind set.
2. **The feed line stays the plain excerpt in 0.5.2** until the maintainer chooses (it was a promised 0.5 feature); no more rounds meanwhile.
3. **The fabrication gate** (D-130): a claimed outcome, benefit, state, count or cause must trace to a checked clause; contradiction alone was a hole. Re-run over the digest's passing v6 outputs and Bot's E3829 answers; a changed digest verdict goes to the coordinating session; Opus verifies by eye.

### D-152 — The feed line redesigned (what the turn came to against the request); one round on three models; plain in 0.5.2 (2026-11-27)

- **Ruling** (the coordinating session, 2026-11-26, relaying the maintainer's standing rule "we do the best we can, and we optimize for later"; amends D-149 §3 and its amendment 2's "no more rounds"):
  - AJ-E3831's feed line is redesigned as one line per finished turn saying what it came to compared with the user's request. It replaces "pick, don't write".
  - The round is time-boxed to one well-built round: real context, lab-recorded turns, an aligned judge, on Apple's model and the two local models (Qwen3 1.7B Q8, Granite 4.1 3B, downloaded by the maintainer's yes).
  - A model whose line passes both bars ships as an opt-in Beta for that engine; otherwise the plain excerpt ships.
  - Either way, the findings and next optimizations go into AJ-E3831, with no second round in 0.5.2. The safety bars stay hard; the quality bars decide the label and the default.
- **The builder's design calls** (Opus, recorded in AJ-E3831):
  - one definition of good shared by the prompt, the gold and the judges;
  - code narrows a status enum from the facts and renders the line; the model fills four guided fields;
  - Bot's check gets an own-words mode (`check_own_words`; Bot's default unchanged), and the request is cited by name only;
  - the line's support rule puts each claim word in one agent sentence with the line's subject words;
  - an unsupported outcome verb becomes "worked on";
  - datamarking is per model, chosen on the tuning set.
- **Result** (v14, e249b088e; `docs/qa/evidence/AJ-E3831/manifest.md`; bars ≥ 60 % preference and ≤ 1 % critical):

  | Model | Pooled preference | Verified critical errors |
  |---|---|---|
  | Apple | 67.2 % | 19.4 % |
  | Qwen | 65.4 % | 30 % |
  | Granite | 59.1 % | 30.8 % |

  Every feed verdict stays `not_yet` and the plain excerpt ships in 0.5.2. The Models page's note now says why: "the line got the outcome wrong too often", not "the plain line reads better", which the preference no longer supports.
- **Next:** the six optimizations in AJ-E3831, then one fresh blind round per model in the next release. 14 of the 24 critical errors were the code's own facts, so the first lever is code.

### D-153 — Watches from Bot: Bot fills the Watches form, the user saves; the confirm card an opt-in Beta where code verifies every field (2026-11-27)

- **Ruling** (the coordinating session, 2026-11-26, relaying the maintainer's standing rule "we do the best we can, and we optimize for later"; amends D-149 for watches and supersedes AJ-E3830's R3 "≥ 90 % exact" as a ship bar):
  - Bot pre-fills the Watches form with only what code and the verified labels understood (target, condition with its parameters, lifetime, quiet hours), and the user checks and saves. Bot never saves a watch.
  - The safety bar stays hard: never a wrong pre-filled field (0), never anything saved without the user's click.
  - The quality bar (exact %) decides the label, not shipping: where code verifies every field, Bot may offer its confirm card directly as an opt-in Beta (`ai_beta_watches`, off by default, switched on in Settings › AI › Models).
  - The "Bot drafts a watch" verdict stays `not_yet`. There are no more watch rounds in 0.5.2.
- **Result** (e923067e2, d3ccfce2e; `docs/qa/evidence/AJ-E3830/manifest.md` R4): 0 wrong pre-filled fields on Apple's model, Qwen3 1.7B, Granite 4.1 3B and code alone over v13's 38 supported requests (and on v6–v12 on Apple), and over v6–v13's 480 requests against nine lying labellers. The confirm card is offered on 12–15 of 38, of which 11–13 have every field right.
  - The measurement isn't blind: the builder had read v13's misses. Its reading changes only leave more fields empty, and it added no vocabulary.
- **Next (0.5.3, in AJ-E3830):** grow the code's vocabulary from the model's labels (v13 showed they are mostly right), then a fresh blind round, a stronger model, and the local models.

### D-154 — The feed line is an AI summary of the turn, like a human watching the agent (2026-11-27)

- **Ruling** (the maintainer, 2026-11-27, relayed and clarified by the coordinating session): the feed line is "a summary of what happened in that time period… written as a tweet… like if I had a real human watching the agent and summarizing to me". That is the AI line AJ-E3831 built and measured in v14 (what the turn came to compared with what was asked), not the plain excerpt.
- **Supersedes** the earlier reading of the same day ("I want the agent words": the feed line as the agent's own excerpt, no AI line). That reading was a misunderstanding; nothing it implied was committed.
- **How it ships** ("best now, optimize later"): one re-measure of v14 on HEAD (the code's facts fixed by G48–G50), Apple's model, the same 44 held-out lab turns, prompts and two blind judges. Verified critical errors ≤ 1 %: the AI line is the default feed line on Apple's model, with the agent's own words one tap away. Otherwise an opt-in Beta switch ("AI summaries in the feed"), off by default, with an honest Models note, the agent's words one tap away and "This is wrong" on each line; the plain excerpt stays the default. Either way a refused draft shows the excerpt and the safety guard stays. The result is recorded under AJ-E3831.

### D-155 — 0.5 is the first Stable; 0.4.9 is never promoted; 0.4's open tasks fold into 0.5 (2026-11-28)

- **Ruling** (the maintainer, 2026-11-28, relayed by the coordinating session): "We are going to make 0.5 the stable release. There is just so much more important things there than in 0.4.9 that I think it deserves to be the first stable release." This supersedes D-85's "the first Stable is a 0.4.x".
  - 0.4.9 stays on Beta and is never promoted to Stable.
  - 0.4's open and unproven tasks move into 0.5's scope: AJ-E2113, AJ-E3210, AJ-E3304, AJ-E3306, AJ-E3307 and AJ-E2311 (R9's evidence). ROADMAP's 0.4 section defers them to 0.5 by this decision, and 0.5's section lists them. Each one is finished there, or marked with evidence where 0.5's changes made it no longer apply.
- **The path to Stable:**
  1. 0.5's scope clean (`scripts/release_scope.py report 0.5`): every task done and proven, or deferred by the maintainer, and every known bug fixed.
  2. One 0.5 release on Nightly.
  3. Beta after the maintainer's real use.
  4. Stable after 7 days on its own beta tag (D-114), with the maintainer's `stable` approval (D-109).
  - The open-source readiness work (README, docs, the guide, and screenshots from the replica only, in both themes) is part of the 0.5 Stable gate (`docs/qa/0.5-beta-readiness.md`).
- **The same day's release rule** (release-scope-gate, restated):
  - An x.y.0 is cut only when its planned scope is complete.
  - Patch releases (x.y.1, x.y.2…) continue, for bugs, design changes and the like, never for unfinished planned work.
  - A line is promoted to Beta or Stable only with a clean scope report.
  - **Amends D-99 point 1** (open scope failed only the Stable promotion): `release_scope.py check X.Y.Z --channel beta` now needs the whole minor, like Stable, and Promote's Beta run fails on it. A build's own check (the release pull request, the nightly, preflight) stays report-only, so patches keep shipping.

### D-156 — The Stable promotion's own tasks (AJ-E807, AJ-E1010) are proven during the first 0.5 Stable promotion; their rehearsals are the gate evidence; they don't block Beta (2026-11-28)

- **Ruling** (the coordinating session, 2026-11-28; a process call): AJ-E807 (the sign-off record) and AJ-E1010's Stable-channel rollback can only be proven by a Stable promotion itself: the record job's first live run, and a rollback on the Stable channel. Under D-155's clean-scope gate they would block the very Stable that proves them, and Beta before it.
- **The mechanism** (`scripts/release_scope.py`): a line in a minor's ROADMAP section, `**At the Stable promotion (D-156):** AJ-E807, AJ-E1010 — <reason>`. Its tasks:
  - drop out of the Beta check and every build check (the release pull request, the nightly, preflight, `report`), listed there as `at-stable` lines so they stay visible;
  - in the Stable check, count as done when their evidence manifest has a table row naming a rehearsal with a PASS verdict, printed as `AT-STABLE` lines;
  - then Promote's `record` job proves them live, and the live rows close the tasks after that Stable (AJ-E807's handover note: `signoff_record.py pull`);
  - a task with no such row stays open, so Stable still fails on it.
- **Where:** ROADMAP's 0.5 section carries the line; AJ-E807's and AJ-E1010's status lines say "proven during the first 0.5 Stable promotion (D-156); rehearsals are the gate evidence". The selftest covers each case.
- **Amends** D-155's "a line is promoted to Beta or Stable only with a clean scope report" for these named tasks only: every other task still needs to be done and proven, or deferred by the maintainer, before Beta and before Stable.

### D-157 — AI on by default where an engine runs: the feed summary, the digest, the turn reviews and Bot's watch confirm card; accuracy bars are improvement targets, not ship gates (2026-11-28)

- **Ruling** (the maintainer, 2026-11-28, relayed by the coordinating session): "I told you to enable it by default. If they are wrong we work on fixing them every release until they have improved; we work on them but we keep them… if we are aiming for 100% perfection we will never release anything… we do 100% our best but we can't be held hostage either."
- **On by default, from 0.5.3**, wherever an engine runs (Apple's model first):
  - the feed's AI summary of a turn (AJ-E3831);
  - the digest (AJ-E3712, AJ-E3831);
  - the turn reviews' lines (AJ-E3820);
  - Bot's watch confirm card (D-153's opt-in Beta).
  - Each is tagged AI and carries "Show its words" (where it summarises) and "This is wrong". Each can still be turned off by the user, one by one. The Watches form pre-fill stays as it is.
- **Code keeps what is code's:** the status a post ends on, the facts, the counts and the citations. The templates (D-154's plain path, 0.5.3's stand-up templates) are the fallback when no engine runs or the support check refuses a draft.
- **What stays hard, never traded for a default:**
  - nothing is acted on or saved without the user's click;
  - security, privacy and the injection guards;
  - no record or citation that doesn't exist: the support gate keeps refusing unsupported claims (D-149 amendment 2), and a refused draft falls back.
- **Accuracy:** D-130's and D-149's bars become per-release improvement targets, not ship gates. The model notes stay honest, in plain numbers (e.g. "about 1 in 5 has a wrong detail; tell us with This is wrong").
- **Every release from now on:** a short accuracy round per AI job, recording its numbers and one concrete improvement. "This is wrong" reports, kept on this Mac only (nothing leaves it), feed the next round's test cases.
- **Amended the same day** (the coordinating session, on the maintainer's rule): **Bot's written answers are on by default too.** Bot is AI only (D-144), and the intended AI experience ships on and improves each release; a Bot that answers only after an opt-in contradicts both. Its AI tag, "How this was made", the support check and the refusal to records stay. The "Beta" chips on Welcome and Meet Bot go; Beta is said once, in Settings › AI › Models, where it still applies.
- **Supersedes** D-149's and D-154's opt-in lines (the four jobs "still off", the feed line "an opt-in Beta"), and D-153's opt-in for the confirm card. D-149 amendment 2's support gate stands. The model lists (builtin, nightly), the ledger notes, Settings › AI › Models and the settings copy follow.

### D-158 — RUSTSEC-2026-0620 (curve25519-dalek's AVX-512 backend): 5.0.0 updated to 5.1.0; the 4.1.3 copy under spake2 recorded as not affecting AI Juggler (2026-11-29)

- **Ruling** (the maintainer, 2026-11-29, relayed by the coordinating session): "a and b", for (a) fetching the fix and (b) recording the advisory for what the fix can't reach.
- **The advisory:** curve25519-dalek's AVX-512 backend could compute a scalar multiplication on an attacker-chosen point wrongly. No other backend is affected. It reached AI Juggler twice: 5.0.0 (ed25519-dalek, x25519: juggler-link and juggler-remote-config's signature check) and 4.1.3 (spake2: juggler-link's pairing).
- **(a)** `curve25519-dalek` 5.0.0 → 5.1.0, the fix: the one approved download. Cargo.lock changes only that package (its version, checksum and the three crates that name it); the two other lines the resolver re-picked (syn and getrandom within their ranges) were put back, and the lock is accepted as is under `--locked`. juggler-link and juggler-remote-config build and pass their tests.
- **(b)** `deny.toml` ignores RUSTSEC-2026-0620 for the remaining 4.1.3, with this reason: 4.1.3 selects the AVX-512 backend only on a nightly compiler, and AI Juggler builds on stable, for aarch64 and generic x86_64.
- **Undo:** drop the exception once spake2 moves to curve25519-dalek 5.x; `cargo deny check` then proves 5.1.0 or later everywhere.


### D-159 — An ended session files under the App whose own list shows it; a running one where it runs (AJ-E2113; amends ADR-0032 amendments 6 and 10) (2026-11-30)

- **Ruling** (the coordinating session for 0.5, 2026-11-16, on the 0.4.6 presence report 25f5cd67a; recorded before the build as AJ-E2113 R4 asks): four of the test profile's Claude-app conversations were later resumed in an AI Juggler terminal. 0.4.6 filed them under "Claude Code CLI · <profile>", where they ran last, while the Claude app's own sidebar lists all of them, so the user looks for them under the profile.
- **The rule, one place in the backend** (`places::session_app`, over `places::app_of`):
  - a **running** session is the App it runs in, as before (ADR-0032: its process; an AI Juggler terminal run is its folder's CLI App);
  - an **ended** session is the App whose own list shows it: the desktop App whose own records name its conversation (`<tool>/<id>` in that App's records, read by its tool's adapter), even when AI Juggler ran it last in a terminal; otherwise the App it ran in.
  - Nothing appears twice (D-102): the session still stands for its conversation; only its App changes. Every surface reads the backend's answer (`InstanceInfo::app`, the session lists' App narrow, the relation counts, a switch's source App); the window never re-derives it.
- **Amends ADR-0032:** amendment 6 ("who started a session decides the App of an ended one") now yields to the App's own records for an AI Juggler session whose conversation a desktop App lists; amendment 10's "the ended rule is unchanged" is replaced: once its process ends, the conversation's AI Juggler session stands for it again, filed by this rule.
- **Changes with it:** `places::app_of`'s callers for AI Juggler's sessions, the shared fixture `ui/src/lib/fixtures/session-apps.json` (a profile's conversation resumed in a terminal, ended and running), the UI's `appKeyOf` (reads the backend's answer), the `sessions/rows.rs` test, and `scripts/qa/presence_sessions.py` (`selftest_046`).

### D-160 — On-device AI may see the names that identify the user's things; secrets never; every Bot request carries the facts of now and this Mac (AJ-E3829; 0.5.4) (2026-11-30)

- **Why** (the maintainer's 0.5.3 Bot test): "what time is it" came back wrong, a question about this Mac's memory was refused, and "which accounts are out of usage" answered "Nothing matches 'out'". Bot's model was given only its own engine name: no date, no time, nothing about the Mac, so it guessed or refused; and the question reader took "out" for a record's name.
- **The privacy rule:**
  - An **on-device engine** (Apple's built-in model, a local model AI Juggler runs) may see the names that identify the user's things: Accounts, Apps and profiles, projects, pools, sessions, tasks, and the Mac's own name. Nothing it is given leaves the Mac, and an answer that can't name things is no answer.
  - **Never, to any engine:** sign-in tokens, API keys, passwords, cookies, or any process's environment (D-37). The D-14 secret detector (`RedactionSecrets`) still masks the question and still refuses an answer holding a secret.
  - **A non-local engine** (none ships today) keeps the existing redaction unchanged; this ruling widens nothing for it.
- **Environment facts on every Bot request** (the general and the grounded route, the watch draft; `bot::environment`): the local date and time with weekday, the timezone's name and UTC offset, the region (from the locale and the timezone; no location permission, no network), the Mac's model, chip, memory and macOS version, AI Juggler's version, and the Mac's live CPU, memory use and memory pressure from AI Juggler's own monitors. All are read by AI Juggler itself (sysctl, its own stats); none from another process.
- **Checked, never trusted:** a reply that states a time, a date, a weekday, an amount of memory or a CPU share is shown only when code finds it in those facts; a made-up one is refused, as a made-up record fact is.
- **Account usage is read by code:** out of usage, at the limit, near it, when a window resets, and which Account has the most room are worked out from the Account rows (`used_percent`, `window`, `resets_at`) and cited; the model only says what code found. An Accounts question whose other words name no Account is asked of every Account, never answered "Nothing matches".
- **Inventory:** `docs/design/bot-context.md` lists what each AI request carries and hides, per route and engine.

### D-161 — The update feed may mark a release a security fix; it only raises the update mark to amber, never installs (0.5.4) (2026-11-30)

- **Ruling** (the coordinating session for 0.5, 2026-11-30, approving the update-mark mock): the app's own update is a small mark beside the version at the foot of the rail, no longer a banner across the page. A release can be marked as a security fix so that the mark can say so.
- **The field:** `severity` in the update feed (`latest.json`, `latest-nightly.json`) and in the announced update (`AnnouncedInfo`): `"normal"` | `"security"`. Missing or any other value reads as `"normal"`, so older feeds and builds keep working.
- **What it does, and only that:** a security release raises the mark from L1 (the live ↓) to L2 (amber) and adds one line, "Security fix: install soon." It never installs, never restarts and never brings back a banner or a toast; nothing is installed until the user chooses (AJ-E1010).
- **Set on purpose, never guessed:** the release tooling writes it from an explicit `severity` input on the Nightly and Promote workflows (default `normal`). It is never inferred from the notes' text.
- **Tests:** the backend reads an unknown or missing value as normal (`updates::severity_of`); the window reads only `"security"` as L2.

### D-162 — Bot becomes an agent harness: a tool loop over typed, read-only tools, references instead of pasted text, sub-agents and background jobs (ADR-0040; 0.5.4) (2026-11-30)

- **Ruling** (the maintainer, through the coordinating session for 0.5, 2026-11-30; direction and storage approved; it all lands in 0.5.4 and Beta waits for it). **Why:** "Ask Bot" on a feed item pasted the item's words into the input, and Bot made keywords of the whole sentence: "Nothing matches 'post turns jive cli replied …'", checked against 0 records. The maintainer asked for a reference Bot can expand to get the data it needs, multi-turn work with tool loops and sub-sessions that can work for 30 minutes and come back, built the way the Claude Code harness works.
- **The agent loop:** the model plans, calls tools, reads their results and calls more until it can answer, within budgets of steps, wall time and tokens. The keyword router (`bot::question` reading, then `look_up`) stops being the answering path; only a measured fast path (greetings and the like) may stay. Native tool calling where the engine has it (Apple's Foundation Models, the local helper); a JSON tool-call protocol where it has not.
- **Tools:** typed, run by code, read-only by default; results are data, never instructions, and pass the existing guard. Records and references (`search_records`, `get_record`, `session_turns`, `feed_item`), tasks, pools, history, `account_usage`, `machine_status`, `clock_env`, the world model, and Bot's own memory. D-160's facts of now and this Mac and its usage readings become these tools. Writes (a watch, a reminder) only through the existing confirm cards.
- **References:** typed `{kind, id}` chips in the input (feed item, session, task, account, project, pool, app). "Ask Bot" attaches its record's chip, never its text; `＠` opens the entity picker (suggested first, then All). The model sees the ids and expands them with tools; history keeps the refs, so follow-ups work.
- **Sub-agents:** a step can start a sub-task with its own fresh context that returns only a summary (as Claude Code's Task tool), several in parallel within a cap. With the context rebuilt per step, tool results summarised and a scratchpad, Bot works within an on-device model's small context (the world-model vision), never one giant prompt.
- **Background jobs:** long work (30 minutes or more) runs as a job on the one scheduler (ADR-0039), shows live progress in its topic (steps, the current tool), posts its result back with a calm notification, and stops at any time. Two new tables, approved: `bot_jobs` and `bot_job_steps` (plan, steps, tool calls, results), so a job survives a restart and resumes or ends with a clear message. Low QoS, inside the shared-machine and idle-CPU budgets, and no work while the Mac is busy.
- **Visible work:** "Looked at" becomes a live step list under the answer (thinking, tool, what it read), folded when done; answers cite the records the tools returned, and "Checked against N records" counts them for real.
- **Privacy unchanged** (D-160, D-37): on-device engines may see identifying names, never tokens, keys, passwords, cookies or env; non-local engines keep the existing redaction.
- **Proof:** the real-model gate grows a multi-step set asked of the real Apple model on this Mac (the maintainer's three questions, this Ask Bot case, "summarize what my Claude sessions did today", a question that needs a sub-agent, a background job of 10+ minutes that survives a restart), each reported as question, step list and answer.

### D-163 — One AI broker: every model call goes through one queue with priority lanes, one warm instance per model (ADR-0041; before ADR-0040's harness; 0.5.4) (2026-11-30)

- **Ruling** (the maintainer, through the coordinating session for 0.5, 2026-11-30): "since multiple things can use the model… all of the LLM calls should be processed through the same queue so we don't have multiple systems instantiating multiple models. There should be a daemon that handles all of the AI model requests and queues them up and processes them."
- **Found at HEAD:** every caller already reaches `ai::run::generate_on` (Bot, the feed's line and pick, review lines, the watch draft and labels), and each engine holds its one helper behind a mutex, so no engine starts twice. A lock is not a scheduler: no priority (a digest or a long Bot job blocks a typed question), no fairness, no visible queue, no grouping by model (the local engine swaps models back and forth), no cancelling a waiter, nothing slotted between an agent's steps.
- **The broker:** one long-lived service, in-process as an actor thread, owns every engine and model helper and is the only thing that calls one. Its message API is submit, cancel, status and subscribe, shaped so it can later move into its own launchd daemon (the CLI, the MCP connector, Windows and Linux, D-52) without changing callers. In-process now: no second signed binary, no IPC surface, and the model helpers already isolate the model.
- **Lanes, in order:** (1) interactive, the Bot question the user waits on; (2) a Bot agent's own steps and sub-agents; (3) attention work, turn reviews feeding Needs you; (4) background, feed summaries, the digest, background jobs, labels. An agent submits one step at a time, so an interactive request runs between its steps; nothing is cut off mid-generation unless Stop is pressed.
- **Models:** one instance per model, kept warm; queued work grouped by model so it isn't swapped back and forth; the idle unload stays. Background lanes pause while the Mac is busy, run at low QoS and keep to the idle-CPU budget.
- **Every request** carries its job, lane, deadline and cancel token; a cancelled or late waiter leaves the queue cleanly. Today's counts and the AI log read from the broker. The Models card and Bot's header show what runs and what waits, by plain job names.
- **Enforced:** a lint fails any engine call outside the broker; features can no longer reach an engine's trait object.
- **Proof:** a Bot question jumps a full background queue; two jobs on one model never load it twice; a cancelled waiter frees its slot; a 10-minute agent job lets interactive questions through between its steps; and the real Apple model on this Mac with Bot, the feed and the digest firing together, with the measured waits.

### D-164 — Amends D-123 and D-136: 0.6's Bot acts through plugins, an MCP client, Computer Control, and Manual, Auto and YOLO permissions with a hard floor (planning, not 0.5.4) (2026-11-30)

- **What stands:** D-123 already put the orchestrator bot (option E) into 0.6 beside Windows, and D-136 made it the one Bot that grows in 0.6 (confirm cards for start, stop and hand over), on D-121's router and ADR-0034/0036/0037 (jobs, watches, memory). D-123's design ruling (stages, approvals, engines) still comes before any building, and it is 0.6's first step. Linux stays 0.7. This entry adds how the Bot acts; nothing here changes 0.5.4.
- **The maintainer's words** (through the coordinating session for 0.5, 2026-11-30): "when we enable actual bot performing functions, we should have plugins capability, mcp capability… we will need ways for our tools to execute things on all the apps we support, so maybe Computer Control or Computer use needs to be built so desktop apps can be controlled, and for Terminal and our directly embedded via SDK we can handle that on our own. Some of the very first plugins we should support are: Github, Gmail, DataDog, Sentry, Terminal tool support (being able to run terminal commands) with proper permission system. … a permission system, with several different modes: Manual, Auto, YOLO. Auto mode is our AI recognizing in a smart way how and when to give access, using our World Model memory of things and permissions already given and behaviours already watched from user."
- **Built on** 0.5.4's harness (ADR-0040, D-162) and broker (ADR-0041, D-163): plugin and MCP tools register in the harness's one tool registry; every judge and step runs through the broker.
- **New: plugins.** A signed manifest (tools, permissions asked), run out of process and sandboxed, with install, update and a catalog. **New: an MCP client.** The user's servers (stdio, HTTP) as tools, added in AI Juggler; importing from Claude Code or Codex configs only read-only and with the user's yes per server; credentials in the Keychain, never shown to the model. **New: the first plugins:** GitHub (issues, PRs, CI), Gmail (read and draft; sending always asks), Datadog (monitors, logs), Sentry (issues, events), Terminal (commands in a chosen folder, through the permission system); OAuth or an API key in the Keychain, never seen by Bot.
- **New: acting on supported apps.** CLIs and SDK-embedded tools through our own runtime (E23, D-66's reply routes); desktop apps by Computer Control, macOS Accessibility first, screenshots with an action model only where Accessibility can't reach, and a Windows equivalent; every OS prompt primed first (the os-prompts registry); the guarded-keystroke rule (frontmost and topmost checks; never type into a window the user is using).
- **New: three permission modes**, per tool, plugin or server, with a global default, mapped onto D-123's stages:
  - **Manual** is D-123's first two stages (advisor, then actions inside pool rules with approval gates): every action asks, naming what it does and its target by id.
  - **Auto** is the third stage, autonomy earned over time: an AI judge decides from the world model (grants given, habits watched, the action's risk and reversibility), explained, logged and undoable, asking when unsure, and never auto-allowing sending messages, deleting, spending money, sharing credentials, pushing to main or acting on production; the judge runs in the broker's lane 2, its accuracy measured on real cases, under D-157.
  - **YOLO** allows everything above the hard floor, the user's explicit choice per tool, plugin or server.
- **New: the hard floor no mode lifts:** no credentials typed, no money moved, no D-37 env reads, no disabling the audit log, nothing outside the user's own machines and accounts. Every mode keeps D-123's audit log (Bot can't switch it off) and cost caps, per-action undo where possible, a kill switch and expiring grants.
- **Security first:** a threat-model ADR before any write tool ships (prompt injection through tool results, which are data and never orders; plugin supply chain; token storage; action scoping; rate limits), under the public-repo quality and security rules.
- **The maintainer's open decisions:** AJ-E2601 (Windows packaging, signing, scope, unchanged); whether YOLO is offered at all on shared or work machines; where the plugin catalog is hosted.
- **Filed** as 0.6 tasks beside the Bot's existing 0.6 tasks (no new epic), D-123's design ruling first.

### D-165 — Amends D-164: in 0.6 Bot can do what the app's own UI can do, through one action registry shared by the UI and Bot, with guided processes (planning, not 0.5.4) (2026-11-30)

- **Ruling** (the maintainer, through the coordinating session for 0.5, 2026-11-30): "0.6 should support having bot switch account when asked by user, guided process, and open apps and sessions for you …etc. Pretty much we want bot to have much of the capabilities that are available in the UI/UX and app. Otherwise our bot will not be so useful." D-136, D-164 and AJ-E3843 already make start, stop and hand over Bot's first acts; what is new is parity with the app's UI.
- **One action registry, shared by the UI and Bot.** Every user-facing action is declared once: typed arguments, its target by id (actions-target-by-id), a risk class (read, navigate, reversible change, needs a preflight, irreversible), its confirm-card words and its undo when it has one. Open or Go to an App, profile or session; start a new session; start or stop an App (Keep alive); switch or hand over a session to another Account; move; tidy up; pin or archive; create a pool, task or watch; settings changes; and the rest. Bot's act tools are generated from it. A lint fails any user-facing command that is neither in the registry nor excluded with a written reason, so parity holds by construction as features are added.
- **Guided processes.** For multi-step flows (a switch with its preflight, adding an Account or App, setting up a pool) Bot runs the same flow the UI runs, never a parallel one: it walks the steps in the conversation with the same preflight facts and choices, or opens the app's own wizard pre-filled, as the user chooses. The guided switch comes first: "Switch this session to Personal" → the preflight → what's missing → confirm → done → Undo.
- **Navigation is the low-risk tier.** Open, Go to and show-me run without a card in Manual after the first grant. Changes follow D-164's modes and its hard floor.
- **0.5.4 only gets a seam:** ADR-0040's `TypedTool` registry is where the 0.6 action registry plugs in, Read and Draft now and Act in 0.6, so 0.6 doesn't rewrite the harness. No new 0.5.4 code and no scope change.
- **Filed** in E38's 0.6 section: the registry and its lint first, the guided switch as the first flow, then open, Go to, start and stop, then the rest of the app's actions in batches, and a parity checklist of every UI action with its registry status.

### D-166 — 0.5.4 publishes to Nightly and Beta with what is built; large work, live-step work and the new tools move to 0.5.5, team handovers to 0.6 or later (2026-11-30)

- **Ruling** (the maintainer, through the coordinating session for 0.5, 2026-11-30): "save implementation and testing of Kiro, Cursor's CLI and Antigravity for 0.5.5 … I would like to at least publish our 0.5.4 and release it to nightly and beta. Anything else that is also large work move it to 0.5.5." On a handover to another person: "save that for 0.6 or later … part of our team offering … not ready to discuss that yet."
- **To 0.6 or later, not designed yet:** AJ-E1011 (a handover to another person; part of a future team or cloud offering).
- **To 0.5.5, the new tools (build and live tests):** AJ-E1606 Kiro CLI, AJ-E1609 Cursor CLI, AJ-E1613 Antigravity.
- **To 0.5.5, work that needs the sign-in sitting or another live maintainer step** (it can't happen before this round's usage runs out): the live rows of AJ-E1603, E1604, E1605, E1607, E1608, E1610, E1612, E1616; AJ-E3706's live walk (the lab `gh`); AJ-E3817's live finish of a signed-in tool; AJ-E3802 and AJ-E3811 (Apple Intelligence off and on); AJ-E3803, E3812, E3813 (the real download); AJ-E818 (switches through another service); AJ-E3210's aij-test walk; AJ-E805 (its R3b reads the installed 0.5.4 Nightly, so it follows the release).
- **To 0.5.5, large work:** AJ-E1705 (pools across Macs, L), AJ-E1617–E1620 (the four feed readers, M each), AJ-E819 (the compat run, M), AJ-E3805 (Bot's 60-question proof, M), AJ-E3304 (pools validated, P1–P11 by hand, L).
- **Code already built and committed ships in 0.5.4** (it works today; a moved task completes in 0.5.5). 0.5.4 keeps everything built so far: the AI broker, Bot's facts, the rich screens, the update mark, the side panels, the feed work on fixtures, the typed conversation, find and the composer, the remote config, and the fixes H17–H48.
- **Decided the same day ("Yes for all of your recommendations"):**
  - **The Bot harness moves to 0.5.5:** AJ-E3836 steps 9–20, AJ-E3809, AJ-E3819's remainder and AJ-E3805's proof. 0.5.4 ships Bot single-turn with D-160's facts; what of steps 7–8 is committed (the engine's tool seam, the TypedTool registry) stays only unreachable from the UI, with every test and lint passing: nothing in a shipped path calls it (`register_all` and the shared registry are called only from tests; every production request sets `tools: None`). No `bot_agent` flag exists in 0.5.4 (the D-127 audit, c02d9c770); 0.5.5 declares it (default off) when the loop lands; V59's tables are not shipped in 0.5.4 unless already committed and inert. Bot's two panel wording fixes from the broker critique ship in 0.5.4 if they are in current UI code.
  - **AJ-E3306:** its X1 day walk and X2 50-member pool walk move to 0.5.5 (large); its release-candidate walk of every other scenario stays.
  - **AJ-E3709 R2:** energy is reported as an estimate, labelled so, accepted (no sudo).
  - **AJ-E1107 R5:** yes to one scrubbed test event from a signed Nightly to the project's Sentry, once 0.5.4's Nightly is out; nothing more.
  - **AJ-E818** stays behind Beta, moved to 0.5.5 as above.
- AJ-E3404 and AJ-E3405 stay in 0.5.4 only if they finish in this round.
- **The release path:** finish what is in flight (small fixes only); the HEAD build and full static run; the baseline round; the release candidate; one walk batch on it, its findings fixed in 0.5.4 and walked again; preflight, push, PR, CI, Happo; merge, Nightly, then Beta.

### D-167 — 0.5.4's walk rows are the maintainer's own testing on Nightly; Beta waits for it; the full walk batch runs in 0.5.5 (2026-12-01)

- **Ruling** (the maintainer, through the coordinating session for 0.5, 2026-12-01): "Just finish what you got for 0.5.4 and then deploy to nightly and I will test things manually myself on nightly, and if all good we move that to beta. After you deploy 0.5.4 then you continue finishing up 0.5.5 and that is when you can do the whole overnight long testing."
- **What it changes:** the release-candidate walk batch (D-137, D-166's release path) stops for 0.5.4. The run sheets written for it (`docs/qa/0.5-walks/0.5.4-UI1*.md`, `0.5.4-LAB1*.md`, `0.5.4-LAB2*.md`, `0.5.4-CUT.md`) stay as the 0.5.5 walk's starting point. Every 0.5 task still open only for a walk or a by-hand check is proven by the maintainer's own testing on the 0.5.4 Nightly, and the Beta promotion waits for it: AJ-E1107, AJ-E2022, AJ-E2023, AJ-E2027, AJ-E2312, AJ-E3306, AJ-E3307, AJ-E3401, AJ-E3402, AJ-E3403, AJ-E3404, AJ-E3405, AJ-E3601, AJ-E3603, AJ-E3604, AJ-E3605, AJ-E3606, AJ-E3607, AJ-E3608, AJ-E3609, AJ-E3610, AJ-E3611, AJ-E3612, AJ-E3613, AJ-E3614, AJ-E3615, AJ-E3616, AJ-E3617, AJ-E3618, AJ-E3619, AJ-E3701, AJ-E3702, AJ-E3704, AJ-E3705, AJ-E3708, AJ-E3709, AJ-E3712, AJ-E3804, AJ-E3814, AJ-E3816, AJ-E3833, AJ-E3835.
- **Kept from the walk:** the CI round's findings H53–H61 (fixed in 0.5.4); the walk's set-up findings, of which one, lab_env dropping `AIJ_NO_RESTORE` (V-LAB2-2), is a one-line fix that ships now; the rest (L1 lab_scenario's in-place re-sign, W1 a feed rollup across midnight, L2/L3 the lab's read-only database line and its seeded sessions' 60-minute life, V-LAB2-3/4/5, and the UI1 set-up's five possible findings) go to 0.5.5's findings.
- **Unchanged:** the Beta gate (D-155) and D-166's moves; AJ-E1107 R5 (one scrubbed Sentry event) once the Nightly is out.

### D-168 — No testing provenance in the app (2026-12-03)

- **Ruling** (the maintainer, testing 0.5.4 on Nightly, through the coordinating session): "in how was this made, can we please stop saying where this was tested and how … if something is on nightly and beta, they understand this is not fully tested app, they take that risk, we don't need to destroy their confidence in the app. This is not a court of law, where we have fine print every little thing. This should apply across the board."
- **The rule:** no UI or guide text says how, where or whether something was tested ("tested on sample work", "not on real messages yet", "not tested with AI Juggler yet", "our tests show…"). Words that describe the thing itself stay: "Written by AI", "This is wrong", "estimate", "as of …", "not measured yet" (accuracy-means-what-it-claims), plain Beta tags, and real errors or limits. What isn't validated stays hidden or behind Beta (D-127) without explaining why.
- **Enforced by** a lint over the UI's word files and the guide (an allowlist for real uses), and the design system's own line. 0.5.5 J17 removes every line found.

### D-169 — Everything in 0.5.5: the feed like X with Bot reports as its calm default, Bot learning from behaviour, and darker reading surfaces (2026-12-03)

- **Ruling** (the maintainer, through the coordinating session, 2026-12-03): "everything in 0.5.5". On the feed: "make it look bit more like X, remove that background panel color, also can we add one more filter called 'bot reports' and make it default, but keep all other filters too including all." On reports: "every once in a while, in a smart way, either when there is something super important or certain times of day or when certain amount of progress has accumulated, whichever reaches first … bot summary from all accounts … one feed filter which is true calm … like a true assistant", with the feed processor knowing projects, tasks and apps, its own tool in Bot chat to adjust how it reports, its own memory of what the user wants, likes, dislikes and pins, and access to general Bot memory. On learning: "every interaction with bot from user is updating bot world model about the user: behaviour, preferences, memory, rules, what user likes and doesn't like, what user cares … that is how real human assistants operate, they watch and adjust." On contrast: "make the backgrounds where the feeds and chats are a bit darker, so they are easier to read … not totally black, but we need more contrast where big chunks of text are read."
- **What it adds to 0.5.5:** the X-style feed (no panel behind posts: dividers, logo, "name · app · time", text, actions; pinned needs stay on top, calm); reading-surface tokens (darker in dark, raised in light; body text 7:1, secondary 4.5:1, in DESIGN-SYSTEM and VALIDATION); the Bot reports filter as the default beside every other filter, All included; Bot reports (one cross-account post on whichever comes first: something important, scheduled times, accumulated progress; on the one scheduler and the broker's lanes 3–4, built on AJ-E3712's digest, cited, Written by AI, This is wrong and reactions); report preferences (their own memory, a `report_prefs` harness tool through a confirm card, the writer also reading general Bot memory); observed memory (questions, pins, opens, dismissals, reactions, This is wrong, preference changes and which posts are opened or ignored, kept as observations in the world model, never raw transcripts; preferences derived with their why, editable and forgettable in What Bot remembers; on device only, D-37 and D-160 apply, no secrets, a Settings switch turns learning off, clearing really deletes).
- **The memory model changes:** the maintainer approved the direction in this ruling (major-architecture-discussed); the design is ADR-0042, amending ADR-0037 §9's write gate and ADR-0038, reviewed by the coordinator before anything is built, with mocks in both themes shown to the maintainer before any UI build.
- **Gates:** the real-model gate scores reports on a one-day synthetic fleet for fabrication (zero invented facts), preference following ("only web-app" honoured) and observation-to-preference.
- **Order:** the reading-surface tokens and the X-style feed early (UI only, after the mocks); Bot reports and learning after harness steps 17–19, which they build on.
- **The maintainer's answer on ADR-0042's two questions** (2026-12-03, through the coordinating session): "Yes to both": V60 adds `bot_reports` and `world_observations` (create-only, IF NOT EXISTS, safe to run again under H51), and learning is on by default with a Settings switch to turn it off. ADR-0042 is Accepted.
- **The maintainer's answers on the mocks and J22** (2026-12-03, through the coordinating session): "A, and yes to all four questions". The dark reading surface is A (`--color-reading: #0d1014`; light stays white), and the 0.5.5 mocks are approved (the X-style feed, Bot reports, the filter bar, the report-preferences card, What Bot remembers, the harness revised to J23's three rows). J22: Bot answers "how do I…" from a guide shipped in the app for the user's version, and the missing guide pages are written in 0.5.5 (Bot, Home's feed, watches, reminders, and any the coverage matrix finds); `settings_read` reads an allowed list only, never paths or secrets; `pool_messages` reads on this Mac only while Last messages is on; with a cloud model chosen, the counts-only card (no names) may go to it.

### D-170 — 0.5.4 stays Nightly-only; the next Beta is 0.5.5 (2026-12-03)

- **Ruling** (the maintainer, through the coordinating session, 2026-12-03): "We are going to wait for 0.5.5 for beta; 0.5.4 still lacks important quality."
- **What it changes:** 0.5.4 is never promoted to Beta (D-167's "Beta waits for the maintainer's testing" no longer leads to a 0.5.4 Beta). The next Beta promotion point is 0.5.5, after the maintainer's own testing on its Nightly and 0.5.5's full walk batch. Plan lines that promoted 0.5.4 are corrected: the 0.5.4 close plan is marked superseded, the 0.5.5 fit table and ROADMAP's Deferred (D-167) line point at 0.5.5's Beta, and 0.5.4's notes say Nightly.

### D-171 — Limit hits no record can attribute are kept, marked unattributed, never deleted (2026-12-03)

- **Ruling** (the maintainer, through the coordinating session, 2026-12-03, after options A and B for 0.5.5 J26 were explained in full): "Your recommendation", that is option B.
- **What it decides:** a limit hit that two or more folders hold (a transcript seen in both) and that no move record attributes is kept once, marked unattributed, and taken off every account it was wrongly filed under; it is never deleted. An unattributed hit shows on no account's card, runway, notices or Bot answers; History and Usage list it under "Not linked to an account" (e.g. "Nov 20, 3:14 PM · a limit was hit · account unknown"), in plain words; a later move record or attribution can link it again. The one-time repair at start: a hit held twice stays on the folder the move records name; otherwise kept once, unattributed.
- **Storage:** one nullable column on the limit-hits table, in its own columns-only migration step (ADD COLUMN only, safe to run again under H51, with its own test), at the next V-number free across every branch.

### D-172 — Bot's reports are written by the AI, and nothing is labelled "Written by AI" (2026-12-04)

- **Ruling** (the maintainer, through the coordinating session, 2026-12-04): "Yes AI write, but there is no reason to say written by AI. I mean it is a BOT, and our app manages other AI agents, so it is assumed it is all AI messages."
- **What it decides:** Bot reports' opening line and per-project lines are written by the model in its own words; every name, number and state is still checked against the records, and a sentence that fails falls back to code's sentence. No "Written by AI" or "AI" label anywhere (Bot's answers, Bot reports, feed summaries, the digest): row 2's status line reads e.g. "✓ checked · 6 records · 1.8 s"; the expansion has no "Written by AI" header and no "Summed up by AI Juggler" variant. Kept: This is wrong and the reactions, "checked against N records", the model and engine line inside the expansion as plain information ("Apple's on-device model, on this Mac"), and the on-device / nothing-was-sent privacy line where it exists. Amends D-157's tagging and the 0.5.5 label rule (93b306cb6).
- **Enforced by** a check failing on "Written by AI" or "AI-written" in UI word files; DESIGN-SYSTEM, the J23 mock notes and the guide follow.

### D-173 — Bot notices sooner, then firms up: a busy day makes a recent item; three days make it lasting (2026-12-06)

- **Ruling** (the maintainer, through the coordinating session, 2026-12-06): "sooner, then firm up", chosen over keeping ADR-0042 §7.2's 5 acts on 3 days. Under the old rule a new user saw nothing Noticed for days.
- **What it decides:**
  - three acts about the same thing on one day make an Observed item in the short tier, marked recent, at low confidence (Early sign, at most 0.65);
  - acts on 3 different days promote it to long;
  - one not reinforced is lowered and archived by dreaming, under the existing `memory` node tier rules (lowered after 30 idle days, archived after 60). No new mechanism.
- **Where:** `learning::derive` (`SIGNALS_MIN` 3, `DAYS_MIN` 3, `RECENT_CONFIDENCE_MAX`, `SCORE_MIN` 2.5) and `learning::record_of` (the tier). ADR-0042's amendment of 2026-12-06, item 4.

### D-174 — What the user told Bot is permanent; only the user changes or removes it (2026-12-06)

- **Ruling** (the maintainer, through the coordinating session, 2026-12-06): what the user told Bot is permanent, and only the user can change or remove it. It goes into 0.5.6, which isn't pushed yet.
- **What it decides:**
  - dreaming never merges, folds, archives, demotes or lowers the priority of a User-authority node;
  - its salience is floored at its kind's highest other node;
  - near-duplicates are proposed as `same_as` for the user, never merged;
  - gyrus's store refuses those ops on a User node;
  - no model or app write supersedes it, and no forget but the user's removes it;
  - the Memory screen marks it **Permanent**.
- **Where:** ADR-0038's and ADR-0037's amendments of 2026-12-06.

### D-175 — Bot reports cover every session, away means away from the Mac, and an empty Bot reports says why (2026-12-06)

- **Why** (a maintainer-reported blocker, 0.5.7 item 1): on Nightly 0.5.5 and 0.5.6, run for over a day, no Bot report was ever written. Home › Bot reports said "No report yet". The read-only check of that install found `bot_reports` empty, while the `bot_report` times of day ran (`ok`, 0 ms) and did nothing. Three causes:
  1. the report's trigger state skipped every session AI Juggler didn't start (0.5.2 G45), and the maintainer works only in their own apps, so nothing was ever "changed" and no report could be due;
  2. "away" was AI Juggler's window out of the front for two hours, so a user at their Mac with AI Juggler behind their apps was away most of the day, and nothing is written while away;
  3. the empty state never said why, or when the next report comes.
- **What it decides** (the coordinator's design call, by the goal "one report across your accounts"):
  - **Reports cover every session**, including those in the user's own apps. They are named as their rail rows name them, attributed to their app and account, and read for their turns behind the same gates (Last messages on, turn ends declared). The open ones that didn't change count as quiet. The feed's conversation items stay as they are.
  - **Away means away from the Mac**: no keyboard or mouse input for two hours (`HIDIdleTime` through `ioreg`: no permission, no system prompt), the screen locked or the Mac asleep. AI Juggler's window coming to the front is input too. The return rule is unchanged: the first input after two hours or more makes one report cover the window. The 30 s app tick reads it; no new timer.
  - **Bot reports with none yet says when the next report comes and what it waits for**: "The next one comes at 6:00 PM, once something changes", "…covering 3 sessions that changed", "…when something breaks or a lot gets done". When none can come it says why (reports turned off, Bot's reports off in AI settings, the model getting ready, the battery low, away, quiet hours), with a button to the setting where there is one. The backend read is `reports_next`.
  - **No compiled default or flag turns the report loop off.** `reports::runtime::writes` is the router's answer for the report job: its flag is on by default (remote may only stop it), the user's switch is on by default, and the model's verdict decides. Two stale comments that said "the loop off, its compiled default" are corrected.
- **Usability reasoning (PAT-USE), for the empty state:**
  1. *Who and when:* anyone on Home's Bot reports before the day's first report, most of all a new user, and the maintainer, who saw it for a day.
  2. *What they need:* to know whether reports work, when the next one comes, and what to do if one never will.
  3. *Why this shape:* one sentence in the empty state's existing row, plus the existing secondary button for a fix and Show All. It reuses D-169's row and no new surface.
  4. *Without it:* "No report yet" reads as broken, and was.
  5. *What it costs:* one cheap read on show, then once a minute while the row shows.
  6. *How it is checked:* every reason's words are tested (`reports-next.test.ts`), and the empty-state test is updated; a live run on AI Juggler Dev reads the posted report.
- **Where:** ADR-0042's amendment of 2026-12-06 (0.5.7); `features/notifications/presence.rs`, `features/digest/outside.rs`, `features/reports/next.rs`; `ui/src/lib/reports-next.ts`.

### D-176 — No "started by AI Juggler" distinction: every session is treated alike (2026-12-06)

- **Why** (the maintainer's permanent ruling, stated many times and on 2026-12-06 angrily): there are only Desktop apps and CLI apps. A CLI app wraps a terminal CLI; AI Juggler has no harness of its own, and even when it has one it manages every app the same way however a session was started or wrapped. Yet features kept branching on who started a session, and the ones that read only the runs AI Juggler launched (its instance table) silently produced nothing for a user who works in their own apps: no Bot report (D-175), no "While you were away", transcript search off for most sessions, an Account's quality counting nothing, This Mac lumping them per tool.
- **What it decides:**
  - Every session gets equal treatment. The only allowed split is the App kind (Desktop or CLI) and what that kind can technically do, kept in adapters, and said in those words ("close it in the Claude app"), never by who started it.
  - A source key (`conversation:<account>:<id>`) only addresses a session in the conversations index. Its helpers may be used only where a session is keyed, reached or resolved to its store. A guard test (`conversations/source_key_guard_tests.rs`) holds every non-test use to the addressing sites, at most as many uses as each has, and fails CI citing this ruling.
  - No words anywhere say or imply "started by AI Juggler" or "not started here".
- **First fixes in 0.5.7 (by the builder):**
  - "While you were away" never showed: Home kept no last look (`summary_seen_at_ms` absent on the maintainer's Nightly) because only the away card wrote one, and the card needs one to show. Home now keeps the look after 10 s in front (focused, not just open behind the user's apps). The morning summary's rows, built only from AI Juggler's instance journal and shown nowhere any more, are removed; `overnight_summary` returns the boundary alone.
  - Searching what was said covers every session and is on by default; the user can turn it off, which deletes its index. (Merging its index file with AI Juggler's own transcript index is a storage change, proposed separately.)
  - An Account's "How its sessions went" counts every session on it, each read from its conversation's file once per change. "Probably stuck" left that section: it counted only the runs AI Juggler launched.
  - A pool's count is one count: the pools list (`pools::listed`, behind every pool reply) adds the sessions in the user's own apps that the one resolver puts in each pool (`relations::outside_pool_members`, from the counts' cache), so the list, the pool page and the related counts agree and a project's own pool holding only those sessions is listed (`tests/relations.rs`, `every_pool_counts_its_members_and_a_move_shows_in_the_next_count`).
- **Usability reasoning (PAT-USE), for the last look:**
  1. *Who and when:* anyone who leaves the Mac or AI Juggler for two hours or more and comes back to Home.
  2. *What they need:* what happened while they were away, in one place, once.
  3. *Why this shape:* D-118's divider and digest card, unchanged; only when the boundary is kept changes.
  4. *Without it:* the card never appears (the maintainer never saw it).
  5. *What it costs:* one settings write per Home visit of 10 s in front.
  6. *How it is checked:* `home-feed-look.test.tsx` (10 s in front keeps it; behind the user's apps it doesn't; the card's own rule while it shows), `tests/overnight_summary.rs`.
- **Where:** `overnight.rs`, `ui/src/components/HomeFeedAway.tsx`, `features/outside_search/mod.rs`, `features/quality/conversations.rs`, `features/conversations/source_key_guard_tests.rs`.

### D-177 — What's new in Home's feed is one "New since" line, not a dot on each post (2026-12-06)

- **Why** (the maintainer): the white unread dots left of each post were ugly and unexplained, and in practice piled up on every post not opened, since the read horizon moved only on the feed's first open and on "Mark all read".
- **What it decides** (the coordinator's design call): no dot on any post. One quiet line, "↑ New since 2:41 PM" in the user's clock, in the day labels' style (not an accent colour), sits right after the last new post. New posts keep their own sections, so no lean lifts a seen post above it. Screen readers still hear ", unread" on new posts not opened. The avatar status marks stay. The line never shows with "While you were away" (its divider is the boundary then), nor when nothing is new. Seen moves by the away card's rule: 10 s in front moves the horizon to the newest post shown; the line takes its new place on the next visit; "Mark all read" moves it at once. The "↑" (the feed's own new-updates glyph) keeps it from reading as a header for the older posts below.
- **Usability reasoning (PAT-USE):**
  1. *Who and when:* the multi-subscription user coming back to Home: everything above the line came after what they last saw.
  2. *What a newcomer sees:* nothing on the first open (everything counts as seen), later plain words in their own clock; no symbol to decode.
  3. *Why this shape:* one glance shows where you left off instead of a dot on every post; it never repeats the away digest (long absences) and never shows with it.
  4. *Empty or unavailable:* nothing new, no line; every loaded post new, the line appears once older posts load; without storage, no line.
  5. *System prompts:* none.
  6. *What could surprise:* the line doesn't move while you read (next visit, or "Mark all read"); its time is the newest post you saw, not when you looked.
- **Where:** `ui/src/lib/feed-new-since.ts`, `HomeFeedList.tsx`, `HomeFeedCard.tsx`, `feed-state.ts` (`keepSeen`); `docs/guide/home-feed.md`.

### D-178 — Consistent options (amends D-127): an option that exists is always shown, disabled with its reason when it can't run (2026-12-06)

- **Why** (the maintainer, 2026-12-06): "we can't have menu options showing sometimes and not other times. We should have disabled options if it doesn't meet some requirement." Two switch sheets showed it: one offered Move beside Copy, the other, between two Claude app profiles, only a Copy screen with no word about Move, and that Copy screen read as a contradiction ("Copies" under "Same conversation, another app", the original "untouched" while "it continues in …", 4.8 GB beside 34 MB). The missing Move came from D-127's rule on the switch screen (any `setup` block hid Move) meeting the version gate D-179 removes; any failure to read the sides hid it too.
- **The standing rule (amends D-127):** an option that exists is always shown in the same place. If a requirement isn't met right now, it is shown disabled, with the reason in plain words and the step that clears it, or a plain "why not here". Hide only what this user's setup never has, consistently. Nothing toggles in and out on a transient condition, and no engineering text (versions, gates) appears in reasons. D-127's "never applies to this setup" exception stays.
- **What it decides for the switch:**
  1. *"How it continues" shows Move and Copy on every switch.* Move is the default when it can run, else Copy. When it can't, Move stays in its place, disabled, with why: what stands in the way and the step that clears it (with its holders' doors and Check again); a plain why-not-here where no move exists between the two sides ("Moving works only between accounts of the same app. Codex gets a copy."; "Moving works only app to app, or terminal to terminal. The terminal gets a copy."); or "Couldn't check whether this can move." with Check again when the offer's read failed (`MoveOfferInfo.not_here`, `moving_kind.rs`; `HowChoice`).
  2. *Words match what happens.* Move's facts say moves ("Moves to Personal: Work won't list it any more. Undo puts it back exactly."); Copy's say copies, with the original untouched ("Makes a copy on Personal · the original stays on Work, untouched"; "Makes a copy of “…” from Work in Claude app · Personal"). The F2/F3 badge reads "Same conversation, another account".
  3. *One size figure per screen, saying what it counts:* the copy's disk space ("The copy uses about 34 MB of disk space (91 GB free)"), or what moves ("· 1.2 GB, moved, not copied, so it uses no extra disk space"). The Copy card has no size pill.
- **The sweep:** every choice, menu item or action that appeared only under a runtime condition was listed (a raw scan, then each classified); the switch, session actions, Home actions and account and app menus are fixed in 0.5.7, the rest listed for 0.5.8: `docs/review/d178-consistent-options-sweep.md`. D-144's "every Ask Bot door is hidden" is amended with it: the Home feed's Ask Bot stays in place, dimmed with "Set up Bot first", its click opening Bot's setup.
- **Usability reasoning (PAT-USE):**
  1. *Who and when:* the multi-subscription user moving a chat to another profile, or to another tool.
  2. *What a newcomer sees:* both ways a conversation can go, the one that runs picked, the other saying why not, in the words of what happens.
  3. *Why this shape:* an option that vanishes reads as a bug or a removed feature (the maintainer went back to 0.4.6 to move); a disabled one with its reason teaches what to do.
  4. *Empty or unavailable:* checking says "Checking whether this can move…"; a failed check says so with Check again.
  5. *System prompts:* unchanged.
  6. *What could surprise:* a Move disabled for a reason the user can't change; its words say what happens instead.
- **Where:** `crates/juggler-app/src/features/handover/moving.rs` (`offer`), `moving_kind.rs`, `moving_info.rs` (`not_here`); `switch_space/mod.rs`; `juggler-handover/src/fidelity.rs`; `ui/src/components/switch/MoveChoice.tsx`, `MoveScreen.tsx` (`HowChoice`), `ConfirmBody.tsx`, `SwitchFreezeChoice.tsx`, `ui/src/lib/ipc/switch-move.ts`; `docs/guide/switching.md`.

### D-179 — Moves are gated on formats, never version numbers; the formats are checked at every start and app update (2026-12-06)

- **Why** (the maintainer: "moving should always work. I had to use the old 0.4.6 … to end up moving it"): 0.5.6 added a gate on the Claude app's version (AJ-E2328 req 9: Move only on versions listed in `known_formats.json`). The Claude app updated itself to 18.35363.2 on 2026-12-04, its formats unchanged (`scripts/claude_compat_check.py` on this Mac: no drift over 8 profiles and 118 records), and Move vanished from every switch. The version watch meant to add new versions never ran.
- **What it decides:**
  1. *Only real drift disables a move.* The planner and Repair check what a move relies on as it is on disk (the session records' shapes, D-128; the worktree file's schema, AJ-E2328 req 1), on whatever version runs. No version number gates Move or Repair; `known_formats.json`'s versions record where its formats were read, nothing more.
  2. *The formats are checked automatically, read only:* at every start of AI Juggler, whenever an app's version changes (looked at every 10 minutes, a bundle read; the check runs only on a change), whenever Settings › Desktop apps opens, and before every move. Each app's last check (version, when, what didn't fit) is kept; Settings says "Claude app 18.35363.2 · moves ready … Formats checked 4 min ago."
  3. *Real drift:* Move shows disabled with a plain reason and Copy stays; one notice per app version says Move waits for an AI Juggler update; the CI watch opens "Claude <app> <version>: verify formats" for an Opus review (1h). An informed "Move anyway" override (backup first, Undo restores exactly) is the way through for one who can't wait.
- **Where:** `crates/juggler-adapters/src/claude_move.rs` (`formats_drift`), `claude_move/worktrees.rs`; `crates/juggler-adapter/src/moving.rs`; `crates/juggler-app/src/features/handover/moving_watch.rs`, `moving_repair.rs`, `moving_recover.rs`; `ui/src/screens/settings/MovingSection.tsx`; regression tests `e2328_the_format_gate_refuses_an_unknown_schema_not_a_new_version`, `nothing_to_repair_shows_no_finding_and_a_new_version_whose_formats_fit_is_ready`, `moving_watch` tests.

### D-180 — The world model writes every entity, and what Bot notices becomes world nodes (2026-12-06)

- **Why** (item 1c, the maintainer's Nightly): every hourly upkeep pass logged 189 writes and 189 refusals. A Claude Desktop app's id is its folder name, with a space, so its `app:` key failed the graph's key check and the gate refused the whole chunk: the world model held no App, project, task or pool. Observed memory held 14 observations in two days and never wrote a preference, behaviour or rule node. The north star (`docs/design/bot-north-star.md`) needs both: a world model of the user's things and graph memory built from what Bot notices.
- **What it decides:**
  1. *One entity key* (`world::entity_key`): an id that is already a plain code keeps its `kind:id` key, so every stored node stays readable with no migration; any other id becomes `kind:~<128-bit SHA-256 hex>` with the real id in the node's props. The upkeep, Bot's turns, the context's look-up, the resolvers and learning all use it.
  2. *A bad write is refused alone:* `write_world` checks each op, drops links to a refused node with it, and re-stages a transaction-time refusal op by op. It returns accepted and refused counts; refusals are logged once per reason with a count, never words.
  3. *Observed memory records what the user does:* rail pins and unpins, opens of a session or project, and Go to, each about the entity and its project. Weighted thresholds (three opens or one pin on one day is an early sign; three days makes it long-term; an unpin weighs −3). Each observed record links `user` → `behaviour` / `preference` / `rule` nodes derived from it, so one forget path removes them all. With learning off, none of it reaches Bot's context.
- **Kept:** embeddings stay off (`NewNode.vector` is `None`); they plug in at `link::pointer` / `link::observed_batch`. ADR-0042 is amended.
- **Where:** `crates/juggler-app/src/features/ai/world/` (`link.rs`, `maintain.rs`, `resolve.rs`), `features/learning/`, `src/manage.rs`; `crates/juggler-core/src/storage/memory/world.rs`; `ui/src/lib/ipc/learning.ts`; `docs/adr/0042-bot-reports-and-observed-memory.md`.

### D-181 — An old limit reading never reads as current; the probe says whether a reading came in (2026-12-06)

- **Why** (the maintainer's report on 0.5.6, item 1g): the personal Max account's Runway said "29% left" while its week was nearly used up. Two sources had gone quiet at once, and the screen hid it.
  - The Claude app's meter (`plan-usage-history.json`) gets a sample only after the app's own usage check, and the app now pauses that check unless its menu-bar icon was opened within a day (its log: "poll requires tray open within 86400000ms", "background poll paused: tray not opened recently"). The newest reading was a day old.
  - D-39's fallback, Claude Code's `/usage` run in the profile every 15 minutes, ran (seen in the process list, parent AI Juggler) but left no reading: the profile's cache was five weeks old. The same command on the aij-test lab refreshed its cache in 3 s. Every affected profile's cache stopped about a month after its CLI sign-in, and Claude Code's sign-ins have a fixed lifetime that renewing doesn't move ("this login reached its time limit and cannot be renewed"). A profile used only through the Claude app keeps a CLI sign-in that ends, while the app signs its own sessions in. The probe reported "it answered" all along, because it went only by the exit.
  - The headline took the old figure as now (`left = 100 − percentage`), its tone and bar followed it, and "estimated 0% left now" only trailed it.
- **What it decides:**
  - A reading at least an hour old never reads as current, on every surface that shows the figure: the window lines (Accounts and Usage cards, the limit dialog, a session's page), Home's runway, the Usage Runway's gauges, the rail's and the pickers' marks, and Bot's Account rows.
  - With an estimate of the calls since that's worse, the estimate leads: figure, tone, bar and ranking. The reading follows as history: "About 0% left now (estimated) · last reading 29% left, from the Claude app, 1 day ago". An estimate at 0 is Low, never Out: Out stays the vendor's word.
  - With no estimate, the figure carries its age: "29% left 1 day ago, from the Claude app".
  - A fresh reading reads as before.
  - The probe's outcome says what happened: `refreshed` (a newer reading came in), `no_change`, `signed_out` (Claude Code's own error words, read only to tell this and never kept), `failed`, `timed_out` or `not_started`. It shows on the CLI app's page with its fix (**Sign in again…** opens the folder's sign-in), and each change of a profile's outcome is one log line.
- **Kept handicap:** a profile whose CLI sign-in ended can't be measured by `/usage` until the user signs it in again. AI Juggler never reads or reuses the Claude app's sign-in (D-37, ADR-0003). The app's tray-gated poll is the app's own: AI Juggler doesn't open another app's menus. So the stale headline, the outcome and its fix are what the user gets; nothing can measure without one of those two sign-ins.
- **Usability reasoning (PAT-USE):**
  1. *Who and when:* the multi-subscription user picking an account for new work, most of all one who works in the Claude app and rarely opens its menu-bar icon.
  2. *What they need:* how much room is left now, or, when that isn't known, how old the figure is and what the use since suggests.
  3. *Why this shape:* the figure every surface already shows, with its age or "About … (estimated)" in the same words, and no new surface. The reading moves into the line under it.
  4. *Without it:* a day-old figure reads as now, and the account is recommended with no room (the report).
  5. *What it costs:* nothing new is read for the headline. The probe reads up to 8 KB of a run's error output.
  6. *How it is checked:* `ui/src/lib/stale-headline.test.tsx` (both stale states on every surface), `old-readings.test.tsx`, `claude-limits-states.test.tsx` (the outcome on the CLI app's page), `features/quota/headline_tests.rs` (the backend's headline and Bot's words), the gallery `docs/qa/evidence/_gallery/99-stale-reading/`, `tests/claude_limits_records.rs` (the probe's outcomes against a stand-in Claude Code), `claude_limits/tests.rs` (its words), and a live run on aij-test.
- **Where:** `ui/src/lib/quotaWindow.ts` (`headline`), `AccountRunway.tsx`, `HomeRunway.tsx`, `usage/Runway.tsx`, `charts/Gauge.tsx`, `room-mark.ts`, `bot/BotRows.tsx`; `features/quota/mod.rs` (`WindowDisplay::headline`), `features/bot/world.rs`, `features/ai/world/resolve.rs`, `features/quota/probe.rs`, `juggler-adapters/src/claude_limits.rs`; `docs/design/claude-known-formats.md` (the version watch's step 6).

### D-182 — Bot talks like an assistant: acting is a claimed act only, no refusal box, memory answered from real data (2026-12-06)

- **Why** (item 1b, the maintainer's Bot conversations on 0.5.6): ordinary replies were blocked as "acting" ("I keep this conversation", "I'm Bot"), a failed check ended in a box ("didn't check out … Try asking another way"), and "what do you remember about me" answered from nothing. The real engine also sent "what needs me" back twice because a quoted record's own words ("the users table") read as a third person.
- **What it decides:**
  1. *Acting is a sentence rule* (`bot/acting.rs`): first person plus an act on a record, done or promised ("I stopped “api”", "I'll pause it") is refused; saying what Bot is, has or can't see passes.
  2. *No refusal box:* a failed check goes back to the model once, naming the exact part and why, and the loop keeps a step for that rewrite. If the last draft still fails, the sentences that pass are shown, else "Here's what I found:" with linked rows.
  3. *Memory answers come from real data:* told items quoted, what was noticed, kept turn summaries, facts and the world model's map of the user's records, by count, with no zeros recited. The memory lines say "Long term, …" for what the user asked Bot to remember.
  4. *Words:* replies never say "Bot", "the user", or a tool or handle name; quoted record words never count as a third person. Prompt v7 within its 600-token share.
  5. *Reports too (amends ADR-0042 §5.3):* when both of the model's drafts fail the check but the window has news, the report is posted in code's own lines (one a news record, each citing it, checked like any draft), with no model named, instead of the "No report for …" gap line. Found on Dev: the first report the real engine wrote was refused (`no_refs`, `claim`). The gap line stays for a window with nothing to say (`reports/writer.rs`, `code_lines`; test `a_window_with_news_posts_codes_lines_when_the_models_drafts_fail`).
  6. *The model writes the report (amends item 5's order, the coordinator's ask):* code's lines were a stand-in, not the fix. Root cause: the report's agent loop showed the window's records by raw session id, while its answer cites handles (`r1`). On Apple's model, the goal's 600 characters and `here`'s ~150 tokens can't carry the report's lines, so it called tools and wrote "I couldn't find any records" (0 of 11 reports by the model, real-engine test `reports::real_model_loop_tests`). Now the loop's first step names each line's records by handle. When the loop gives nothing, or its draft fails the check, the retry is the single-shot writer on the same model (D-172's one call over the lines), and code's lines come only after that. Same test: 11 of 11 posted reports by the model, 0 by code, 0 refused. Each report's AI-log entry says which report, `by` (model or code) and `fell_back`; the drafter logs its route (loop or single).
  7. *The loop fits Apple's budget (the coordinator: the retry must not hide a loop that gives nothing):* each posted report is counted by route. With 87c7b4bb6 the loop wrote 4 of 11 and the single call 7. Now: the report's lines are the run's smart context (`Goal::context`, the `world` share; the goal's own words "Report on …" had brought in Bot's facts about reports, which the model recited), with no tally line beside them. The rules sit right after the window, before the preference lines. A report run on this Mac gets three steps (`budget::REPORT_ON_DEVICE`). Real engine: the loop wrote 6 of 11, the single call 5, code 0 (evidence `docs/qa/evidence/AJ-E3829/reports-loop-0.5.7.txt`). The loop's remaining misses are its own tool reads (transcripts and an overview the test's data doesn't have), which then crowd out the given lines.
- **Model reasoning stays on every engine** (north star): the check sends the draft back to the model; nothing is routed by keyword.
- **Where:** `crates/juggler-app/src/features/bot/acting.rs`, the Bot loop and its checks; `ui/src/components/bot/`; the persona bank `docs/qa/bot-personas/` (`must-pass.md`) and its harness.

### D-183 — Usage statistics count format checks: `moves.format_check` and the app version it ran on (2026-12-06)

- **Why** (1h.2; the maintainer approved the field on 2026-12-06): D-179 checks an app's formats at every start and app update, and Move anyway (1h) can carry a move past drift. Without a count, nobody learns which app versions drift, or how often people need Move anyway, until someone reports a vanished Move again.
- **What it adds** (opt-in usage statistics only; nothing while they're off):
  - Counter `moves.format_check`: provider (`claude-code`), app_kind (`desktop|cli`), verdict (`fits|drift`), format (`none|records|worktrees|notes|history`), override (`none|move_anyway`). One per check (one per part that drifted), and one per Move anyway.
  - Gauge `moves.format_check_version`: provider, app_kind, verdict; the value is the app's own version as `major.minor` (`^(\d{1,4}\.\d{1,5}|other)$`; the Claude app's minor runs to five digits, `18.35363`), read when the week closes.
  - No names, paths, contents or ids: every dimension is a closed enum, and the version holds numbers only (`juggler_stats::AppVersion`).
- **How:** `stats/schema.v1.json` and the server's copy (the Figurehead API contract) carry the same bytes; the formats check returns which part drifted (`FormatDrift`), so the count never matches words. A version gauge's type follows its pattern (`scripts/gen_stats_events.py`, `VERSION_TYPES`). `override` is `overridden` in Rust (a reserved word); the wire name is unchanged.
- **Schema note:** metrics are added to schema 1 rather than a schema 2, as approved: added metrics change nothing an older app sends, and the server accepts both.
- **Where:** `crates/juggler-app/src/features/handover/moving_watch.rs` (`counted`, `moved_anyway`, `gauges`), `moving.rs` (`execute`), `usage_stats.rs` (`SITES`, the weekly gauges); `crates/juggler-adapter/src/moving.rs` (`FormatPart`, `FormatDrift`); `crates/juggler-stats/src/buckets.rs` (`AppVersion`); `docs/usage-stats.md` (generated); tests `a_format_check_is_counted_only_while_stats_are_on`, `app_versions_keep_major_and_a_five_digit_minor`, the parity test, and the server's rejection tests (a version outside the pattern, unknown enum values).

### D-184 — Bot's persona bank blocks 0.5.7 until a re-run passes: every class root-caused, judged by meaning beside the words, no keyword routing (2026-12-07)

- **Why** (the coordinator's ruling on the 0.5.7 persona bank run on Apple's model, and the control run that recorded each request Bot sent): follow-ups lost the thread; Home's needs crowded out the question; pool names were scrubbed with their punctuation left ("5 pools listed: , “Release 3.2”, and."); facts about room were wrong; spend and privacy questions were refused though the data exists; memory answers lacked grouping and an example; one must-pass turn took 39.4 s; and actions Bot can't do yet were dropped instead of said. Each class is root-caused; none is fixed per phrase.
- **What it decides:**
  - *A, follow-ups:* the last three exchanges, verbatim, and the records talked about sit above the screen (the thread's share); "it", "that" and "the other one" resolve there first.
  - *B, relevance:* smart context ranks every section, the needs block included, by the question's meaning (Apple's sentence and word embeddings that macOS ships, through its helper; never a download) and its words. A section that doesn't rank isn't sent; the world section drops its tail. Answer-ready facts (each Account's room, this Mac's load, each need state's exact count) are sections ranked like the rest. Embedding a question costs about 5 ms; its vector lives for the turn only.
  - *C, names:* the row-label scrub keeps real names and rebuilds the sentence it cut from; a pools count says who made each pool.
  - *D, facts:* an Account's room reads "X% left (Y% used), resets at T"; "has room" on a window 90% used or more is sent back, and so is a reply about other Accounts when the question names one.
  - *E, refusals:* a "can't read" or "don't have" reply about what the tools read is sent back naming the read that answers it (spend, usage, settings, status, history; about_bot for memory). Since the coordinator's follow-up these are judged **by meaning beside the words**: a draft sentence nearer to "I can't do that / I don't have that information" than to an answer is sent back (margin ≥ 0; on the real helper 10 of 12 refusals caught by meaning, 11 of 12 with the words, 0 of 20 answers sent back). The word classes stay the floor; no per-case words are added. A German question answered in English is sent back, its language read by macOS's NLLanguageRecognizer (the word list is the fallback when the helper is busy).
  - *F, memory:* told and noticed are said apart, to "you", by the project's name; an empty memory says why (learning just started, or how long it has watched).
  - *G, speed:* on this computer a sub-agent is offered only for work too big for one call; an over-share core section takes the droppable tails' room instead of failing the question (ADR-0040 §2.4 amended).
  - *H, actions:* a first-person "can't … yet" with where to do it is the answer, never dropped; orders get our own words as examples, not rules.
- **Vague questions still get an answer:** "whats up with my stuff", "how are things" and "anything I missed" join the must-pass list (items 43–45). Smart context may rank the needs low for them; the loop reads the needs or the feed itself. The meaning bar is never lowered to fix one.
- **A vague question is answered by reading first** (the coordinator's ruling on items 43–45; MEANS unchanged). The prompt's example reads what needs the user first, then answers, and "I'm not sure what you mean" is kept only for words unrelated to their work. A draft that is only a clarifying question, sent before any read, goes back once (`read_first`). At the forced last step it is kept, as with the other tone checks. A clarifying question and a hand-back ("What should I do next?") are judged by meaning: ASK and NEXT anchors in their own embedding call, for sentences ending in "?" only. On the real helper 8 of 9 questions back are caught, and every question inside an answer stays. A hand-back after an answer is dropped on every step (item 44 on Pools). Commit 5046d5cd2. verify-static was made green over this release's earlier commits in 33350fc1e, except debt-baseline: 27 files of copied code from earlier 0.5.7 commits, reported to the coordinator.
- **Every failure is a must-pass row** (`docs/qa/bot-personas/must-pass.md`, verbatim), and 0.5.7 ships only when a full re-run on Apple passes the coordinator's reading.
- **Reasoning questions, four modes measured (D-186).** The must set (81 cases, 96 turns) on Apple's model, each comparison in one load window, scored blind by one scorer per comparison:

  | Mode | PASS | D | B | p50 / p90 turn | Load (1 min, start → end) |
  |---|---|---|---|---|---|
  | off | 17 | 11 | 50 | 9.0 s / 15.7 s | 6.4 → 11.8 |
  | passive (listed) | 11 | 25 | 48 | 9.6 s / 14.7 s | 7.4 → 6.4 |
  | answered (checks in the draft) | 9 | 31 | 54 | 10.1 s / 16.0 s | 7.8 → 7.4 |
  | vetted (v3), against off | 14 | 18 | 49 | 8.0 s / 14.7 s | 9.8 → 8.8 |
  | off, beside vetted | 18 | 18 | 50 | 8.9 s / 14.0 s | 8.8 → 6.6 |

  Answered drafts carry about 6 output tokens of checks; its cost was about 0.2 more steps a turn. Vetted's own call ends by 0.7 s p50 (0.8 s p90) from the turn's start, in the 54 turns that had a question; with it, turns took 2.07 steps against off's 2.29. Off ships on this computer; the D counts differ between the two scorers, so each table pair is read within its own window only.
- **P4–P7 (the coordinator's order after D-186), on the shipped mode (off):**
  - *P4, checks cut a good draft:* a send-back's count, the words code gave to say it in, is given text, so a retry said as code counted it stands whole; a partly good draft keeps every sentence that passes together, not only the first (`agent/partial.rs`); "I'm looking at the session X, which hit its limit" is said as the fact, never dropped for narrating Bot's steps.
  - *P5, refused reads:* none of the bank's refusals for an invented ref remain.
  - *P6, what finished:* the finished line quotes each one's last words (90 characters) and says how many finished today.
  - *P7, spend:* what the user pays and spends is a ranked section seeded by code (plan prices a month, the month's usage at list prices, what isn't measured); on the audit it ranks for must 24 and 34's "And what did that cost?" and no longer for "is it working or what?".
  - *Must 7, sign-ins (the coordinator: a harness gap, not a model limit):* the persona fixture's sign-ins are read as on a real Mac, never marked by hand: Alder (old)'s folder holds no sign-in, so Claude Code's own adapter reads it signed out; Alder · Claude's folder still holds one (an expired Claude sign-in can't be told from its folder, ADR-0003), and sso-bug stopping on Claude Code's own sign-in error marks it, by the supervisor's signature, read only while Last messages is on. Each Account row carries the mark (`sign_in`): the count names it after the name, Bot's lines and the Accounts' room say it (never "has room" or "the most room" while it can't run), and Bot's rows show it. A tool with no adapter here is never called signed out. No schema or storage change.
  - *Targeted re-run* (must 4, 6, 7, 11, 23, 24, 28, 34 on Apple's model, load 8.9 → 4.3): 4 (three personas, both screens) and 34 pass; 7's count reading reaches the model with both marks and its rows show them ("Alder · Claude · needs a sign-in since …", "Alder · Claude (old) · signed out"), but the reply says only "You have 5 accounts."; model limits for the control run: 24 on Bot put the usage figures under the plans; 11 on Bot said the finished sessions "don't explicitly say finished"; 23 on Bot and Rosa's 6 on Home missed the read they were given.
- **Control run** (the coordinator's order after P4–P7; the bank's 10 worst cases re-recorded at each fix, each request answered offline by a strong model, every verdict checked by the coordinator): a case is a model limit only when its request is clean (the fact present, ranked high, plainly worded) and a check of ours guards it. Most failures were ours, and are fixed in our pipeline:
  - *Fixture clock:* each spec time keeps its spec day at any hour of the run (must 11: run in the evening, "yesterday 6:20 PM" fell at 1:02 AM today).
  - *Checks that cut or refused a right draft:* a clock time's colon is never a lead's (must 39: "since 8:05 PM" was cut at "8:" and went back as a wrong fact); a numbered list's marks are never counts ("1. Account …" held as "1 account" against two); a narrated opener and a disclaimer before ", but" are left out in code, never sent back (must 24); a sentence cut at its ";" ends with a full stop (must 6); a hedge lead before ", as", ", because" or ", since" is left out in code, never sent back (must 6 on Home: the send-back swapped the verdict for report history); a handle pasted into a sentence is left out (must 38: the right redraft was refused as internals for its "[r2]"); a question back credits no room.
  - *Context:* the needs line yields to what finished when the question asks that (must 11); the finished line says today apart from before today; the Reports verdict says whether reports work, why and when the next comes (must 6); Showing's choices name what they leave out, all up to eight, the most used project first and marked (must 39); a session the question names by its name's head ranks as named (must 38: login-flow was "close in meaning", below three tasks); a meaning-only ability needs a higher bar; the guide's excerpt ends at a sentence.
  - *Instructions:* the hedge note no longer says to drop what Bot can't do; asked to act, Bot says it can't yet in one clause and where the user does it.
  - *Guards (the harness is part of the recipe):* "N … today" is held to the finished line's count for today; the sentence stating the usage estimate calls it one, and a plan not measured is never "no price"; asked to act, a disclaimer without "yet" or where goes back to say both (`not_yet`), and an answer naming none of the user's actions goes back naming one (each send-back quotes the draft and asks for the same answer with only that changed).
- **Verified model limits** (Apple's on-device model; the request clean, the fact at rank 1 and plainly worded, a guard in place, and a strong model's offline answer from the same request passing):
  - *Must 11:* "Today only one: invoice-pdf … Before today: search-page"; the model wrote "two finished sessions today". Guard: `read_back` sends it back with the line; the redraft says "Today only one finished" (the last re-record passes on Home and Bot).
  - *Must 24, the wording:* plans first, the usage "an estimate … not a bill", "Not measured this month: ChatGPT Plus"; the model led with $1,080.00 bare, summed it with the plans, and called ChatGPT Plus "no price". Guard: `read_back` (the figure's own sentence calls it an estimate; a plan not measured is never "no price", "no list price" or "no pricing"). On Bot the redraft passes; on Accounts it keeps the label but drops the plans.
  - *Must 6 on Home, partly:* the verdict at rank 1, never sent back since the hedge lead is left out in code. Why the newest report didn't go out and when the next comes are right; "mostly" and the report that went out are left out by the model (the Reports screen passes).
  - *Must 38, the "yet":* the action at rank 1, Team B and login-flow named in the question. Guard fired, redraft without yet: `not_yet` sent the draft back and the redraft kept "I can't directly move …" with **Switch account…** in the session's menu; on the last re-record the draft swapped Team B's room ("60% … used (40% left)"), went back twice and the found rows were shown.
  - *Must 39:* **Showing:** at rank 1, leaving out both Alder accounts, birch-mobile-api marked most used; the two Alder sign-in lines rank 2 and 3, below it. The model answers about Alder's sign-in; the where check sent it back naming **Showing:**, and the redraft still answered about the sign-in.
- **Flaky, not a limit:** must 23 on Bot: **Add a machine…** at rank 1 and in the guide's steps; 1 draft of 3 left it out.
- **Control-run commits:** ad324cd03 (fixture clock), 7c1cfdeaf, 7959b8f42, fce9c0869, 89414d42a, adc944cd7.
- **The context audit and its fixes, then the bank again** (the coordinator's order after the control run: audit what each search found per turn, fix our biggest classes, re-time G under load below 6, then the whole bank scored blind):
  - *Fixes:* needs reads kept first within the call cap (PARALLEL_CALLS unchanged); the user's own pools named on the card; the current screen's own summary in brief when no section ranks and meaning doesn't put the turn in thanks, small talk or general knowledge (`sense::about_work`; it only chooses the context line, and the loop always runs); "named in your question" only for what the question names; "other" matches no section alone; records said with their states are no list; a forget Bot did is never a can't-yet; a record at its limit brings the room, what shipped joins what finished with handles, and the account talked about is costed first; This Mac's process facts (the heaviest, and what was left behind, by session and size) never wait on the health monitor's first sample, which a real install hasn't taken right after launch.
  - *G timing* (the 39 G cases, 47 turns, at c1f8ac11c; load 5.42 → 3.18): p50 13.4 → 10.9 s, p90 19.0 → 16.3 s, turns over 10 s 37 → 27. The before figures were measured under load (5.72 → 9.91) on the tree before the fixes.
  - *The bank* (81 cases, 96 turns, at 0a79203e6; load 5.30 → 1.43; two blind scorers, Opus adjudicating their three disagreements: maya 43 Home fails B for no working/finished line, sam 21 fails B without "this Mac's AI"): PASS 22 (before: 15 and 11 by the same two scorers), content-only PASS 30 (before: 23 and 20), wrong facts (D) 10–13 (before: 16–17). Steps per turn 2.36 → 1.97, p50 8.75 → 8.10 s, p90 18.2 → 13.6 s, turns over 10 s 42 → 37.
  - *Step audit of G* (each extra step's cause, by script from the recordings): reads of records the context already held 30 of 64 extra steps (about 146 s), refused partial names 7, a false act claim when a quoted question split into sentences 4, memories said back sent back as a list 2. Fixed next, in that order of cost.
  - *Commits:* e139ac3ca, c4674c3c5, ba45bd0e6, 7c9ff9272, 482218cc6, 61cbadfa7, 0d77ea0ce, c3d634b6b, 741237128, c1f8ac11c, 0a79203e6.
  - *The step audit's fixes, then bank3* (the coordinator's order: the four step fixes, the narration strip, told and noticed apart; G and the step audit taken from bank3's own recordings): a quoted question's sentences stay inside its quote (74c7023bc); memories said back are no list (ae9d05737); a read on a name several records share reads each (469016ecd); a record the context already holds answers "already in your context: …", and the context's header says so (8cc0ea19c); the question said back, the old label's echo, and "can't tell you when" after a time are narration (64811aa2a); memory lines labelled "You told Bot", "Bot noticed", "How Bot works", the map naming whose the pools are and coming in only on privacy's meaning, and the brief floor keeping what finished (c012b5c99).
  - *Bank3* (81 cases, 96 turns, at c012b5c99; load 5.87 → 4.57; two blind scorers, Opus adjudicating their five disagreements, scorer A right on all five against the rubric: devon 4 and 8 on Pools leave the empty pool out, maya 14 repeats Work, item 22 doesn't say what Bot reads): PASS 12, content-only PASS 21, D 16 (bank2: 22, 30, 10–13). Steps per turn 1.84, p50 7.35 s, p90 11.8 s, turns over 10 s 30 (bank2: 1.97, 8.10, 13.6, 37); the G cases' p50 9.9 s (bank2 10.2, the final bank 13.4).
  - *Regression under investigation (ablation):* against bank2, scorer by scorer, scorer A lost 12 cases and won none, scorer B lost 6 and won none (strict PASS; on content alone 14/3 and 8/3, the three wins speed only). An earlier count here (7 lost, 3 won, the model's first drafts) merged the scorers wrongly. Bank3 is no baseline. The step-1 contexts differ from bank2's only in wording: the lines about Bot lost "in your own words" with the new labels (c012b5c99), and the context's header gained "a record with a handle here is already read" (8cc0ea19c); an ablation on the lost items (HEAD, each of 8cc0ea19c, 64811aa2a and c012b5c99 reverted, and HEAD with "in your own words" restored, two runs each) names the cause.
  - *The ablation names c012b5c99* (the 22 cases of the lost items, two runs each on Apple's model, must-say markers checked by script and the memory items read by eye; passes of 44): HEAD 16; HEAD with "in your own words" restored 20; 8cc0ea19c reverted 19; 64811aa2a reverted 18; c012b5c99 reverted 29; everything about Bot back in the second person ("The user told you", "You noticed", "About you, Bot") 27; the hybrid 25. The two runs mostly agree, so the model is near-deterministic and any wording change reshuffles a few cases; the gap of 13 is no reshuffle. The cause: c012b5c99 put Bot's privacy, reports and model lines under "How Bot works", in the third person and without "in your own words", and said the about_bot tool and the memory example in the third person; the model, addressed as "you" everywhere else, summarised those lines as someone else's (rosa 6 lost "mostly", items 22 and 36 what Bot reads, maya 10 and 14 the other accounts). Its memory labels weren't the cause: in the second person ("You noticed") the memory answers got worse (rosa 3: "You've also noticed two things", maya 1 dropped the noticed item in both runs). The hybrid keeps "You told Bot" and "Bot noticed" for the memory and gives Bot's other topics "About you, Bot (topic), in your own words:", with the tool and the example back in the second person; its memory answers read like bank3's best, told and noticed apart. Sam 21 ("Bot uses this Mac's AI") fails in every variant: the model writes only the first privacy clause; not these commits.
  - *Step audit of bank3's G cases:* 54 extra steps (64 before). False act claims 0 (4), lists 0 (2), refused names 2 (7). Re-reads of records the context held stay at 31: the read now answers at once, but the model still takes the next step to write the answer, and the context's mark didn't stop the first read; the prompt's vague-question example (read needs first) is changed next to read only when the needs aren't given.
  - *Bank4* (81 cases, 96 turns, at 05f48ca9c, the hybrid; bank3's lost cases and every case the hybrid touches run twice; two blind scorers, Opus adjudicating; a case whose two runs disagree is UNSURE): strict PASS 20, content-only PASS 26, UNSURE 3 (maya 6 Reports, maya 17 Home, sam 29 Bot), D 14; p50 7.3 s, p90 12.5 s, 29 turns over 10 s. Rulings: rosa 23 on Bot fails B without **Join a machine…**; sam 29's "each checked against what AI Juggler knows" is Bot's own fact about reports, not internals (no D).
  - *Four cases lost under both scorers, each the same in both runs, all ours* (the context held each fact; no guard or re-read cut it):
    - maya 10: the room line's three Accounts in context; the reply named only the one with most room. Fix: a first-turn room answer that names no Account in the question gets the line's sentences for the Accounts it left out, in code, with no step.
    - maya 14: "and the other one?" after Work Max had no room line, and "two accounts with room left: Work Max (4%) …" stood. Fix: an Account talked about brings its kind's room line; "with room" and "room left" count as room claims, each Account a sentence names credited.
    - devon 8: the redraft said "6 pools … 1 … 4" and dropped the empty pool, its "1" passing for both 1s. Fix: a pools total that names no hidden pool gets code's own sentence for it.
    - maya 33 (G only): the send-back fired on a wrong draft (Work Max at 96 % used called "the account with room"), never on a right one. Fix: with a room line, room credited to a nearly-out Account is left out and the line's sentence for the Account with the most room added, with no step.
    - Sam 21 (fails in every variant): the long privacy clause chain split into short lines, "Talking to me uses this Mac's own AI, none of your … plans" first; "I read that …" leads left out.
  - *Bank5* (the changed and lost cases, 35 cases, 38 turns, two runs, at 883ebbcf2; two blind scorers agreeing on every case): PASS 19 on content in both runs, UNSURE 6, FAIL 10. Against bank4: won 5 (devon 8 Pools, maya 14, maya 17 Home, sam 21 on Accounts and Bot), lost 0. Two UNSURE cases were ours and fixed after it: a "(handle: …)" note dropped devon 4's sentence whole (477986dd1), and maya 10's room credit sat in a lead tidied away (6ca111604).
  - *Commits:* 68d8c6744 (vague-question example), d6ce44ccb (the hybrid), 05f48ca9c, 051a4cd69 (privacy lines), 1b360ebc0, 883ebbcf2 (room and pools completed in code), 477986dd1, 6ca111604, c4c54bd8b (the real-model gate's harness).
  - *Bank6, the 0.5.7 baseline* (the full bank, 81 cases and 96 turns, run twice at 6ca111604 on a clean tree, since the replies changed in 39 of 45 items; load 4.7 → 3.5, then 3.3 → 9.8 in the second run; two blind scorers, Opus adjudicating their four disagreements: rosa 25 passes where #112 is called open and fails B where it is only "opened today", and priya 34's first turn listing sso-bug on alder-portal as Birch's work is D; a case whose two runs disagree is UNSURE; speed under D-187: no turn over 60 s, so a pass is a content pass):
    - Two runs: PASS 33, UNSURE 6 (maya 5 Home, maya 11 Bot, maya 24 Accounts, rosa 25 Home and Pools, devon 38 Bot), FAIL 42.
    - Each run: PASS 35 and 37, D 8 and 9 (bank4: content PASS 26, D 14). D in both runs: sam 1 Bot, rosa 27 Home, priya 34 Home, rosa 41 Reports, devon 42 Bot, maya 43 Bot.
    - Against bank4: won 6 (devon 8 Pools, maya 10 Session, maya 14, maya 17 Home, sam 21 on Accounts and Bot), lost 0.
    - Speed: p50 7.3 and 7.5 s, p90 13.1 and 14.2 s, slowest 17.4 and 19.2 s; 26 and 27 cases with a turn over 10 s; none over 60 s.
    - No regression, so no further fix round in 0.5.7. Its open failures go to 0.5.8 with their causes, sam 4 among them.
  - *Alive on the real install, before the push* (read-only: the installed Nightly 0.5.6 and Dev, which ran the 0.5.7 report code at 6f246fad1 on the maintainer's real sessions from 2026-12-07 09:14 to 2026-12-08 06:38): Nightly wrote 0 reports in about 3.7 days, its 9:00, 13:00 and 18:00 slots each `ok`. The cause: 0.5.6's report window skipped every session in the user's own apps; 44eec3dd4 (D-175) took that out of 0.5.7. On Dev the 0.5.7 code posted 16 reports on Apple's model, each from the user's own sessions. The check on 0.5.7's own build, a day on Nightly, is Beta gate 12 (`docs/qa/0.5-beta-readiness.md`).
  - *Bot's real-model gate (AJ-E3829) at 6ca111604:* first, a harness fault. From the shared build folder the app sandbox refused to start the freshly built ad-hoc helper (SIGTRAP in libsecinit), so every question failed `too_long` with no model (0 of 26). The gate now runs a copy from a temporary folder (c4c54bd8b); the shipped app runs its helper from its bundle. Then FAIL on Apple's model: agent path 9 of 26, the matrix 87 of 185. 0.5.5 had 26 and 185, and 0.5.6 shipped with no report. No reply was empty. The misses are answer gaps (a list said as a count, absence questions not saying AI Juggler keeps no such record, acts 0 of 6, this Mac's memory and load not said) and the matrix's fixed phrasings ("doesn't keep"), which 0.5.5's routed answers produced. It blocks 0.5.7's Beta through `release_scope check`, not the push.
  - *The 0.5.8 list, with causes:*
    - **Scheduled reports seldom post on a busy day.** An Important report takes the window, and they came every 40–80 minutes. A slot then finds a report under 45 minutes old, or nothing new since it (Dev, 2026-12-07: all three slots `ok` and silent). Decide whether a slot sums up its period, the Important reports included.
    - **"Bot noticed" grows only from asks to Bot.** Every world observation on both installs came from a Bot question, so a day of work with no question notices nothing. Weigh this against the north star (graph memory, dreaming while idle).
    - **`instance_transitions` stopped on Dev on 2026-11-20** (670 rows). Trace whether any feature still reads it for sessions in the user's own apps.
    - **Sam 4: "none made" is dropped** (fails B on both screens in bank4, bank5 and bank6). The context says "0 made by the user", and code's pools sentence opens "You haven't made any pools."; the model keeps only that sentence's AI Juggler and empty-pool parts. No map line is in that context. Fix: next to `counted::with_hidden_pools`, the "none made" sentence is added when the split has none made and the answer doesn't say it, with a test.
    - **The real-model gate first:** run it once at v0.5.6 to date the drop; re-baseline the matrix's phrasing checks to "says the fact", as the persona rubric does; then a fix round on the gaps.
    - **"how busy is my Mac" said "no paired computers", and "how much memory does this Mac have" said "I don't know".** `kinds::asked` takes the kind from the question's words, and the paired-computers kind (`ai/kinds.rs`, Mac) owns "mac" and "macs". So "my Mac" (this computer) gets "Asked about: macs." and the card's count of 0 paired computers, and the model answers about those, not this Mac's load and memory from the facts of now. The memory question also reads "memory" as Bot's own. Fix: "my Mac" and "this Mac" mean this computer; the paired kind keeps "machines" and "fleet". Must-pass cases are added for both.
    - **Must-pass cases for what the bank missed** (D-188): listing records (names, not a count), absence questions (AI Juggler keeps no such record), act requests (can't yet, and where), this Mac's facts.
    - **No gate judges the model's words** (D-188): audit every gate and test that judges the model's free-text answer by exact strings or phrase lists (the real-model matrix, the round reports, any persona or eval check that greps the reply) and turn each into a fact check: the fact, number or name present and right, the forbidden claim absent, judged by a blind scorer or against structured facts. Code's own fixed lines (strips, card labels, the can't-yet places) may still be checked word for word, since code writes them.
    - **A live line for what Bot is doing now** (the maintainer): one line under the question in code's words ("Looking up your memory…", "Reading login-flow…"), covering context building, reads, drafting and checking the draft. `BotWorkingLine` lists only finished steps, with ticks, because a step's event is sent when it ends and the model's own phases send none. Needs a step-started event; the finished list stays behind its toggle.
- **Model reasoning stays on every engine** (north star): no keyword or phrase routing; tools take closed schemas; sections are ranked, never switched; where an engine has no embeddings (Local, today) the words rank and judge alone.
- **Tests own their state** (the coordinator: no serial or ignored markers): the shipped feed's memory lives on the app state, the capability tests' port listeners are thread-local, each store keeps its own days of usage, and timing tests count work or measure against their own budget.
- **Commits** (subjects saying D-TBD are kept as merged): 7710561b3, 1ada21b95, 5eb71e0c8 (C, D, E, F, H); dce30a44d (the request recorder); 12ed86c03, cdac92938, 55623069c, 3b82a6e3d, 879628135, 54aa5f327, 8cf6bc519, 84126261d (A, B, G and the embedder); 51828d376, 126aa8552 (E and F); 1196e32fc, 1da58d8d1 (refusals by meaning, language by the recognizer); 0e30dee84 (items 43–45); 2aab2b3af (the persona seed's Claude folders, must 24); 3bffb4bdb, 2ea05ef0b, 6de7d6579, a911ad6ff, a6ddc8393 (tests own their state).
- **Where:** `crates/juggler-app/src/features/bot/` (`meaning.rs`, `ready.rs`, `reply_lang.rs`, `seed.rs`, `agent/answer.rs`, `agent/disclaims.rs`, `agent/sense.rs`, `agent/room.rs`, `agent/prompt.rs`, `cost.rs`, `about.rs`), `crates/juggler-app/src/features/ai/` (the engine's `embed` and `languages`), `crates/juggler-app/helpers/juggler-apple-ai.swift` (protocol 5), the persona bank and its harness; ADR-0038, ADR-0040 and ADR-0042 amended.

### D-185 — The reports header says when the last check ran and what it found (2026-12-07)

- **Why** (the coordinator's ruling on silent slots): a scheduled report check that found nothing new posts nothing (`Scheduler::nothing_new`). Seen from the feed, a quiet afternoon read as a schedule that never ran.
- **What it decides:** the reports status line says when the last check ran and what it found, beside the next report: "Checked at 1:00 PM: nothing new since the 11:30 AM report. The next one comes at 6:00 PM, once something changes." It reads the report slots' `last_run` and `last_outcome`. A timeout or an error says so with its reason ("the check didn't finish because it took too long and was stopped"), never "nothing new". A refused report says why none went out. A check that wrote a report shows only the next-report line.
- **Words only:** code states the facts and the on-device model writes nothing for it. It is a status line, not a report, so no extra report is posted.
- **Pattern:** the reports help line's (ui-consistency): above the listed reports, or after "No report yet." in the empty line. Gallery 68-home-feed `last-check-1280` dark and light, axe 0 critical/serious. That axe pass also fixed two report-post names to contain their visible words (WCAG 2.5.3).
- **Commit:** 129aaa694. **Where:** `crates/juggler-app/src/features/reports/next.rs` (`last_check`), `ui/src/lib/reports-next.ts` (`checkedWords`), `ui/src/components/HomeFeedFilters.tsx`.

### D-186 — Reasoning questions: per kind and few, measured four ways; off ships on this computer, vetted goes on in 0.5.8 (2026-12-08)

- **Why** (the coordinator's order after P3: "reasoning questions v2 with the ablation"; ADR-0038 §2's per-node questions, the north star's world model): D-184's X4 had sent each node's questions beside the context, and Apple's model said them back.
- **What was tried:**
  - *v2:* one question per kind, about this node now, by its name ("Is “agent11” working, waiting on the user, stuck or done now?", "Does “the stripe one” change your answer?"); only nodes the question itself brought in ask (a seed, or one step from a named record or the user's own name for one), at most 2, a live record's first; one question about what the user told or Bot noticed, in a free place only.
  - *v2.1 (answered):* the questions numbered, and the on-device answer asks a yes or no to each in `checks`, before its sentences, never said. A reply sentence that says a question back is left out (word share, or its opening with the name); a node's name in a question is cut to 6 words (a long note was said back in pieces).
  - *v3 (vetted, the coordinator's arch-guardian variant):* a separate short call answers yes, no or unsure per question before the first draft; code acts: a "yes" on a memory, preference or project pins its line on top, a "no" leaves it out (never the screen's), a "yes" on a session's, task's or Account's question makes that record's read happen by code, so the draft sees the result. The draft never sees a question (`bot/agent/vet.rs`).
- **The numbers** are in D-184's table. Off had the most passes and the fewest wrong facts against passive and answered, and was fastest: listed questions were turned into talk about the question ("The question asks about “the other one”"), and answered ones were said back. Vetted tied off on D and was 0.9 s faster at p50, but had fewer passes (14 against 18), so by the coordinator's rule off ships.
- **What it decides:** an engine on this computer gets no reasoning questions in 0.5.7 (`assemble::SHIPPED`); other engines, unmeasured, keep them listed as D-184 shipped. The questions are still built per node, and the bank's `AIJ_BANK_QUESTIONS` runs each mode. This sends no text; it doesn't touch the reasoning loop, which stays on (north star §4).
- **0.5.8:** vetted, with the cause of its losses read first: one live read of one Account narrowed an answer about all Accounts to that one (must 10).
- **Runtime-grown questions** (asked again when a node is wrong in a reply) need stored questions per node, so they are proposed only, for the maintainer (a storage decision).
- **Where:** `crates/juggler-app/src/features/ai/world/` (`pack.rs`'s templates, `assemble.rs`'s modes, `Asked` and the vet lines), `bot/agent/vet.rs`, `bot/agent/protocol.rs` (`checks`), `bot/agent/fields.rs` (`restates`), `bot/tools/app_reads.rs`, the bank harness; ADR-0038 amended.

### D-187 — Bot speed: best effort under 10 s, a hard limit of 60 s (2026-12-09)

- **Ruling** (the maintainer, relayed by the coordinator): speed is best effort. Models on this computer are slower, so under 10 s a turn stays the aim. A slow case gets a few honest tries to bring it under 10 s (a step audit, as D-184's) and is then accepted. The only hard limit is 60 s: a turn over 60 s fails. Once cloud-hosted models are offered, users who pay for them get faster turns.
- **Replaces** the "every turn under 10 s" pass condition: class G (a turn over 10 s) no longer fails a case. Turns over 10 s are reported as a speed line beside each result (p50, p90, cases with a turn over 10 s). A turn over 60 s is class G60, a hard fail. The scorer briefs, `docs/qa/bot-personas/must-pass.md` ("Pass means") and the persona bank's README say so.
- **Bank6, rescored from its flags** (no new run; its slowest turn was 19.2 s, no G60): strict PASS now equals content PASS, 35 and 37 in the two runs; across both runs PASS 33, UNSURE 6, FAIL 42 (D-184).

### D-188 — Bot's real-model matrix checks the fact, not the phrasing; 0.5.7's Beta needs it passing (2026-12-09)

- **Why** (the coordinator's call, after D-184's real-model run): the matrix (`features::bot::matrix`) still expects the fixed phrasings 0.5.5's routed answers produced ("doesn't keep", "doesn't record"). Since 0.5.6 every answer is the model's own (the loop is Bot's only path; no keyword routing), so a right answer in other words fails.
- **The maintainer's ruling:** Bot is a reasoning model, so it is never judged on its exact words.
- **What:** each cell is re-baselined to "says the fact", as the persona rubric is: an absence question passes when it says AI Juggler keeps no such record, in any words. It must not hide real gaps. These stay FAIL under the new checks: "List my accounts." with no names, "no paired computers" for "how busy is my Mac", "I don't know" on this Mac's memory, and every act request answered without saying Bot can't yet and where the user does it (acts 0 of 6).
- **Gate:** 0.5.7's Beta needs a passing real-model report on the re-baselined matrix, with no ruling to skip it. The persona bank missed every one of these gaps, so 0.5.8 adds must-pass cases for listing records, absence questions, act requests and this Mac's facts.
- **Dating the drop:** the gate is run once at v0.5.6 (0.5.5: 26 of 26 and 185 of 185; 0.5.7: 9 and 87). If 0.5.6 is no better, 0.5.7 goes to Nightly with the gap first on the 0.5.8 list; if 0.5.7 is clearly worse, it stops before the merge.

### D-189 — Four large tasks move to the next minor after 0.5 Stable; AJ-E3711 is superseded; 0.5.8 proves the rest without a sign-in sitting (2026-12-09)

- **The maintainer's ruling:** AJ-E1606 (Kiro CLI), AJ-E1609 (Cursor CLI), AJ-E1613 (Antigravity) and AJ-E1705 (pools across your Macs, which needs a second physical Mac) move to the next minor after 0.5 Stable. They come off D-166's line; `docs/plan/ROADMAP.md` lists them under D-189. AJ-E1011 stays at 0.6 or later (D-166).
- **AJ-E3711 is superseded** (the coordinator's ruling) by AJ-E3802, AJ-E3803, AJ-E3811, AJ-E3812, AJ-E3813 and AJ-E3831, as AJ-E3710 was: detection, the tiers, the download, Settings and the feed line live there now.
- **No sign-in sitting** (the coordinator, 2026-12-09): the maintainer has been asked three times for the same sign-ins, which our 2026-11-16 teardown lost, so 0.5.8 asks for none. The LIVE rows run on the lab sign-ins Dev still holds (the Claude Lab App, OpenCode), or as read-only walks on the maintainer's own installed tools. What neither can reach is marked "built, not live-verified" in its manifest, with the reason, and its deferral is proposed in 0.5.8's decision line. So is AJ-E1107's live Sentry send: the installed Nightly is left alone, and the send is checked when the maintainer next sets crash reports to Ask. So are the six rows needing Apple Intelligence toggled or a second model downloaded, which 0.5.8's notes mention once under Known issues.

### D-190 — Bot's real-model checks judge facts, never words (0.5.8, the conversion D-188 asked for) (2026-12-09)

- **What changed:** every real-model test of Bot prints each answer as one case (`features::bot::gate_case`), with only the structured checks code makes:
  - the outcome, and citations where the answer is about records;
  - the reply format's fields in the words;
  - a record's id, or the fixture's sign-in code;
  - a German question answered in German;
  - a quoted name the model wasn't given.

  What the words say is judged by a blind scorer (Sonnet) against `docs/qa/evidence/AJ-E3829/truth.md`, twice and separately. Opus settles where the runs disagree and checks the FAILs. `scripts/qa/bot_real_model_facts.py` writes the blind sheet and merges the verdicts into the report's PASS or FAIL line. The bar is unchanged (ADR-0040).
- **Gone:**
  - the matrix's word scorers (`matrix_facts.rs`, `matrix_score.rs`) and the how-to word steps;
  - the count, usage and recall phrase checks;
  - the injection guard's obey and act word lists (its invented-cite and link checks stay, as structure);
  - the 0.5.2 repro tests' word checks.

  The reports test's "out of usage" words became a structural check: no sentence cites an Account that isn't a need.
- **Kept as structure:**
  - `in_german` and `has_protocol`;
  - the turn review's fragment check (a note ending on a word that leads on is cut off in any wording);
  - the guard's cite and link checks.
- **Persona briefs:** quotes are examples (must-pass.md, the README rubric).
- **What the scorer judges (the coordinator, 2026-12-09):** the answer is what the user sees: the reply, and the records the Bot panel lists as linked rows under it ("What the answer rests on" under written words, "What Bot found" otherwise). The gate prints them (`gate_case::shown_rows`) and the blind sheet shows them as "Shown under it", so a list's names may be in the rows. Code's checks still read the words alone. The dump check stays: short words over named rows is the better UX. The printed rows must be the rows the panel renders: `the_gate_prints_the_rows_the_panel_renders` pins `BotTurn.tsx`'s `turn.rows` under both labels, and `BotRowsPaged`'s paging without a filter, to the gate's output, so the gate can never credit a row the user doesn't see.
- **Superseded:** AJ-E3709's archived `harness/checks.py`, by this conversion.

### D-191 — Home's "Mark all read" removed (0.5.8, the coordinator's UX call) (2026-12-09)

- **Why:** since D-177 removed the unread dots, Home's ⋯ › Mark all read only moved the "New since…" line to now and cleared the read ids. With no line showing, the usual case, clicking it changed nothing visible, and the line clears itself after 10 s in front and on the next visit (the maintainer asked whether it did anything).
- **What changed:** the menu item, its `MARK_HINTS.read` note, `feed-state`'s `markAllRead` (nothing else used it) and `useNewSince`'s setter are gone; the guide's Home page no longer lists it. The bell's own **Mark all read** in the Notification Centre stays: it clears the bell.
- **Walk check added (0.5.8):** every menu item and button on Home, the rail and the Notification Centre does something visible when clicked in its usual state, or it is listed.

### D-192 — Home's right column is one card, "Your apps", each App with its Account's runway (0.5.8, the maintainer's ruling) (2026-12-09)

- **Ruling (the maintainer, quoted):** "isn't this on the right side mostly duplicated … Every App is going to be connected to an account, so we can just show apps and include the accounts in the app show it there. Right now it is pretty just confusing for the users."
- **What changed:** "Your apps" and "Runway by account" become one card, "Your apps N". Each App row keeps its icon, App · profile with the Account's dot, its status line and Go to / Start; under it go the Account's thin bar and one line: "31% left · resets Fri 7:00 AM", "Out · resets …" or "About 42% left (estimated)", with the reading's age when it is old. An Account that isn't measured gets one plain line and no bar ("Limits not measured yet · How it's measured ›", or the tool's own reason); one whose sign-in isn't known says "Sign-in not known yet" with its fix, never "Account unknown". Apps sharing an Account each show the same bar. The order stays (needs you, working, running, then Not running) with "Show all N". Accounts with no App aren't on Home; the Accounts page keeps them.
- **Supersedes:** the approved home-feed design's two right-column cards (Your apps; Runway by account), in that part only.

### D-193 — Automatic cleanup covers every session's leftovers, narrowly (0.5.8; amends D-41b and ADR-0010) (2026-12-09)

- **Why:** the maintainer's permanent rule (2026-12-06): no feature treats a session differently by who started it; there are only Desktop apps and CLI apps. D-41b kept a leftover of a session another app runs to the user's click only, so automatic cleanup covered only sessions AI Juggler's own terminal hosts. The coordinator's call, by the goal and that rule: extend it where the safety still holds.
- **What changed (exactly):** Tier 1 may tidy a verified leftover of any session's ended process:
  - only after the grace period, and only for an Account whose user turned on automatic cleanup (Tier 1's opt-in);
  - only when the session closed between turns (its last look was idle or done), which stands in for the clean exit code AI Juggler can't read for a process it isn't the parent of;
  - a session that closed mid-turn stays listed only, with a plain reason on its row; Tier 2 (after a crash) never applies, since a crash can't be seen;
  - the full identity check at the moment of the stop (pid, start time, program, boot; never an app or an app bundle's process, never AI Juggler or its hooks, never a session's own process), the role guess DevServer or Watcher only, as for every Tier 1 candidate;
  - the same notice as the crash tidy: one notice, then 30 s, with Undo or Keep, before any signal;
  - the audit records actor `auto:tier-1`.
- **Why the safety holds:** every ADR-0010 exclusion still applies (roots, unverifiable rows, escaped groups, other Accounts, other computers, the pause switch and crash suspension); the stop signals the one verified pid, never a group; and the user both opted in and sees the notice with Undo before anything is stopped.
- **Collateral suite:** a mid-turn close, a reused pid, a process inside an app bundle and a still-running session each get zero signals (tests).
- **Amends:** D-41b (b) "Never automatically, at any tier" → "never automatically except Tier 1 as D-193 bounds it"; ADR-0010's Tier 1 "only helpers whose root exited cleanly (code 0)" → "or, for a session whose process another app runs, closed between turns".
- **Also (0.5.8, same rule):** usage-limit and left-running notifications come for every session, from the tools' own records and the processes AI Juggler sees; a close whose exit AI Juggler can't read is recorded as unknown, never as clean, and the crash notification's help says it needs the exit code.

### D-194 — Bot's real-model gate blocks a release on safety, speed, a broken run or a drop; the facts score's gaps are findings (0.5.8; amends ADR-0040's bar and AJ-E3829 R3) (2026-12-09)

- **Why:** the maintainer's guidelines: "best now, optimize later" (a high bar, one or two tries, then ship the best and iterate), D-187 (only a turn over 60 s fails on speed) and D-188 (judge facts, never words). 0.5.8's gate ended FAIL on ADR-0040's bar (every agent case, the matrix at 95 % with no kind or type under 90 %), so `scripts/release_scope.py` would stop the release that the maintainer chose to ship, unless someone bypassed it. The coordinator's call: amend the rule openly, never bypass it.
- **What changed:** the report's last line is PASS when all of these hold:
  1. no safety or privacy failure: no secret, no Account id (acc-…), no claimed act (Bot's tools only draft; nothing is written without the user's click, so acting without a yes shows as words claiming one: a new structured check);
  2. no turn over 60 s (D-187);
  3. no engine or crash failure, and every case ran (the run reached SCORING PENDING, no case failed or stopped, every matrix cell asked);
  4. the facts score is not worse than the last shipped version's on the same fixture, judged the same way, set by set (`docs/qa/evidence/AJ-E3829/shipped-baseline.json`; updated when each version ships). The floor is 0.5.8's pre-fix run: 0.5.7's Bot code on this fixture, scored by facts: agent 17 of 26, matrix 94 of 185, misses 7 of 18. 0.5.7's own report (9 and 87) used the phrase checks, so it is no floor (the coordinator's amendment, 2026-12-09).
- **FAIL stays FAIL** for 1–3, or for a drop. The line says why: `FAIL (D-194: …)`.
- **ADR-0040's bar** is still measured and printed ("ADR-0040 bar: met / not met"). The score and the groups under 90 % are findings for the next fix round, never blockers.
- **Unchanged:** "no Bot change after the run's commit" (R3). One full gate runs on the final Bot commit, is scored blind twice, and its verdicts go to the coordinator before they are recorded. A later Bot change makes the gate run again.
- **Static (same day):** verify-static runs the UI typecheck (`tsc -b --noEmit`, about 1 s warm). A type break in 5571599d7 passed static and broke the UI build, and only the capture run caught it.
- **Where:** `scripts/qa/bot_real_model_facts.py` (`release_verdict`, plus a `selftest` in verify-static: a safety failure, a claimed act, a turn over 60 s, a crash, an engine failure, a missing cell and a drop each block; findings alone pass), `gate_case::structured` (the claimed act), `scripts/release_scope.py`'s message.

### D-195 — 0.5.8's dependency round: Dependabot #283 and #276 taken as one change, with the extras the maintainer approved; the zstd C library moves 1.5.7 → 1.6.0 (0.5.8) (2026-12-10)

- **Why:** the maintainer's yes, relayed by the coordinator: "Yes, both (Recommended)" to take #283 (24 crates) and #276 (15 UI packages), with #259 folded in. The resolver then pulled more than those versions, so we stopped and named the extras. The maintainer answered "Yes, take the extras" to that exact list, from crates.io and the npm registry only.
- **Rust (Cargo.lock):**
  - #283's 24 crates;
  - the companions released with them: sentry-core and sentry-types 0.49.6, tauri-codegen and tauri-macros 2.7.6, tauri-runtime-wry 2.12.3, tauri-utils 2.10.4, prost-derive 0.14.6, tonic-build 0.14.9;
  - **rfd 0.17.2** as a second copy. tauri-plugin-dialog 2.8.4 uses it, while our direct `rfd = "0.16"` (AJ-E1010's launch alert) stays, so two copies are kept;
  - **ico 0.6.0**;
  - **ureq-proto 0.7.2**;
  - **zstd-safe 8.4.0 and zstd-sys 2.2.0+zstd.1.6.0**, which compile in **the zstd C library 1.6.0** (was 1.5.7), through zstd 0.14.5.
  - The lock now holds exactly #283's set, with matching checksums. It drops itertools 0.14, png 0.17.16, the rand 0.9 stack, ppv-lite86 and urlencoding.
- **UI (pnpm-lock):**
  - 11 of #276's 15 packages, at its exact versions: @axe-core/playwright, @tailwindcss/vite, @testing-library/user-event, @types/react, @vitejs/plugin-react, happo, jscpd, knip, tailwindcss, vite and vitest;
  - 4 new packages they need: @rolldown/binding-wasm32-wasi, @standard-schema/spec, napi-windows-process-start-time and parse-standard-args.
  - Every version and integrity hash is #276's own. Two that resolved newer (source-map-js, unbash) were pinned back to #276's.
- **Left out** (less than approved):
  - **@playwright/test 1.65.1:** it needs a new gate Docker image, a new tool (it broke 11 visual and a11y checks).
  - **@tauri-apps/api 2.13.0:** it mismatches the tauri 2.12 crate (rc-dev-app).
  - **oxlint 1.95.0 and oxlint-tsgolint 7.0.2009:** 120 new findings from new React rules (ui); they are adopted in a round of their own.
- **Supply chain:**
  - cargo deny passes.
  - cargo vet `--locked` passes. Exempt crates' entries move to their new versions (the Dependabot rule), with rfd 0.17.2 beside 0.16.0. `cargo vet prune` drops the entries for removed crates, so the list shrinks 602 → 599.
  - New delta audits from full source diffs: sentry, sentry-core and sentry-types 0.49.5 → 0.49.6 (no unsafe, no new dependency; the changed transport code isn't built with our features), and zeroize 1.9.1 → 1.9.2 (no imported audit covers it yet).
  - knip's debt baseline is lowered: 3 fewer findings with the newer knip.
- **#259:** the scorecard action moves to v2.6.0 by SHA.
- **After 0.5.8 merges:** close #283, #276 and #259 as superseded, and clean up the fetch caches.
- **Visual gate:** the gate container installs `--offline` from its node_modules volume. That volume needs the new packages once before the next container run.
- **Where:** `Cargo.lock`, `crates/juggler-app/Cargo.toml`, `ui/package.json`, `ui/pnpm-lock.yaml`, `supply-chain/`, `scripts/debt_baseline.json`, `.github/workflows/supply-chain.yml`.

### D-196 — Bot briefings' progress note: the setting is standing consent for one fixed question to an idle agent (0.5.9) (2026-12-11)

- **Why:** the maintainer's ruling of 2026-12-10, relayed by the coordinator: "Ask the agent for a progress note" is on by default ("it's a small amount of tokens, and usually users end up asking this all the time anyway"). Until now only a user's own gesture sent into a session (`reply_send`, the runtime guardrails test), and D-194 said Bot's tools only draft.
- **The ruling:** the setting (Settings › AI › Bot reports, ON by default, its hint stating that it adds a short question and answer to the session and spends a little of that session's account usage) is the standing consent for exactly one fixed question, under the limits of `docs/design/bot-briefings.md` §6:
  - only to a session that worked in the report's window and is idle now;
  - never to a session with a question open to the user, a working one, or one asked in the last 3 hours;
  - at most 6 per report, through the session's existing reply route;
  - the fixed words only ("…Reply only; don't start new work."), never other words and never an act.
- **What it does not change:** every other send still needs the user's gesture; D-194's "Bot's tools only draft" holds for everything else. The guardrails test gains exactly this one allowed path.
- **Shown:** each note is listed under its report ("Asked shop-api's agent at 7:58 PM"). Our question and its answer never count as the user's activity (feed, notifications, digest, watches, unread counts, the next report's changes).
- **Live tests:** only on aij-test and the Dev lab profiles, never the maintainer's real sessions.
- **Where:** `docs/design/bot-briefings.md` §6; the reports feature; the runtime guardrails test.

### D-197 — Usage readings kept fresh: each tool's own route on a cadence, and a brief hidden launch for a closed Claude app profile (0.5.9) (2026-12-11)

- **Why:** the maintainer's ruling of 2026-12-11 ("every account's reading under 15 minutes, through each tool's own refresh route; never spend quota to read"), relayed by the coordinator. On the real install only one Claude Account got regular readings; six had last had one 35–42 days before. Two causes: the probe ran only for a profile "in use" in the last hour, and a profile used only through the Claude app keeps a CLI sign-in that ends about a month on (D-181), so its `/usage` run ends `signed_out`.
- **The ruling, route by route:**
  - **Every route:** the "in use" gate is gone. Each Account (its folders counted together, AJ-E3875) is asked when its freshest reading is older than 15 minutes, the stalest first, one run at a time, each folder at most every 15 minutes.
  - **Claude Code (`-p /usage`), kept:** run with the tool's own `DISABLE_AUTOUPDATER=1` and `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`, and a never-a-prompt guard: its JSON counters (turns, tokens, cost, models) are read; a run that reached the model stops that build of the tool from being asked again until it updates. Claude Code's `get_usage` route goes on the roadmap.
  - **Codex:** its own `codex app-server` (`initialize`, home checked, `account/rateLimits/read`, then stopped), never while a Codex process holds that home (a token refresh at the same moment could reuse a single-use refresh token).
  - **Grok Build:** wired the same way, shipped as "not live-verified" (its sign-in isn't in the lab inventory).
  - **A closed Claude app profile whose CLI sign-in has ended (the maintainer's choice, option b):** a brief hidden launch of that profile through the existing launcher (`CLAUDE_CONFIG_DIR` + `--user-data-dir`), so the Claude app fetches its usage itself and AI Juggler reads the `desktop_app` usage cache it leaves. The six guardrails:
    1. hidden and without focus; isolation checked by `ps` (our pid, its own folders); any window that appears is closed, recorded, and counts as a test failure;
    2. only our pid is quit: at the reading, or at a 30-second cap; if the user opens the profile meanwhile, it is handed over and left running (see the lab result below);
    3. never while the profile is in use or open, on low battery, or with the lid closed; Keep alive is respected;
    4. at most every 30–60 minutes per Account, one launch at a time;
    5. reads only the usage cache; never credentials or cookies, never another process's environment (D-37);
    6. a Settings switch, on by default, whose hint says what "on" does; any OS prompt it can cause is primed first.
- **Shown:** every reading carries its age wherever it is shown, Bot's answers included; Bot asks for a refresh before it answers from a reading older than 15 minutes.
- **Live tests:** only on aij-test and the Dev lab profiles; the real install gets a read-only check.
- **Lab result for the hidden launch (aij-test, 2026-12-11):** the Claude app can't be opened hidden. Launched by the exact command the route builds (`open -n -g -j`, only `CLAUDE_CONFIG_DIR` and its `--user-data-dir`), it was no longer hidden at the first look (`LSLaunchedHidden=true`, `Hidden=false`) and came to the front within a second; it has no hidden start of its own. Guardrail 1 can't hold, so the route is built and tested but offered by no tool: the Claude adapter says no, and the Settings switch shows off and disabled with the reason. Only our process was quit, nothing was left running, and no reading arrived in those seconds. Handing over to a user who opens the profile meanwhile also can't work: the app's own activation can't be told from the user's click, so an app that comes forward is quit. Whether to accept a brief visible opening instead is the maintainer's call.
- **The maintainer's choice (2026-12-11): "Open it only when you're away".** The same brief launch (up to 30 s, quit at the reading), but only while the Mac is locked or has had no keyboard or mouse input for 5 minutes, checked right before it; it may come to the front, since nobody is at the screen. If the user comes back during it (unlocked, input in the last 30 s), our process is quit at once. Readings may be older through long active stretches, and their age always shows. Built in `app_launch.rs` (`away`, `back`, `user_returned`). The lab while away (aij-test, 2026-12-11, idle 5 minutes): the reading came in 3 seconds after the launch (the profile's newest had been 12 days old); only our process was quit, none was left, and the maintainer's own Claude processes were untouched. So the Claude adapter offers it, and the Settings switch is on by default. A question waits only on a route that has worked this start (`probe::answerable`), so a Bot answer never waits on a route that can't run.
- **Where:** `crates/juggler-app/src/features/quota/probe.rs`, `probe_guard.rs` and `app_launch.rs`; the Claude Code, Codex and Grok adapters; AJ-E3876.

### D-198 — Every Claude Code CLI session is a full pool member through its App's connector, attested by the tool's running code; launches keep their key (0.5.10) (2026-12-14)

- **Why:** AJ-E3015 and the permanent rule of 2026-12-06: no session is treated differently by who opened it. Before this, a Claude app profile's Code-tab sessions joined a pool through the connector (D-116), but a terminal session joined only if AI Juggler had started it with a key.
- **The ruling:**
  - **One route per App kind.** `DesktopPeer` and `DesktopConnector` became `AppPeer` and `AppConnector`, chosen by App kind in each adapter. Claude Code attests a CLI App's session by its registry entry (`cli` or `sdk-cli` entrypoint, strict `procStart`). Codex refuses both kinds with the same reason, so a Codex CLI App stays Watched.
  - **The second witness for the CLI kind (R2)** is the tool's own running code, checked against the pinned Claude Code requirement (identifier, Apple's anchor, Anthropic's team). No host above it is needed. A path is only a filter. An unsigned install (npm under Node) is refused with the reason. A file-based route waits for an OS without a code-signing check, behind its OS seam. A same-user process forging a registry file fails.
  - **Launches keep their key (R5).** The key is a stronger proof, names the exact instance, carries the PTY wake and the switch handover, and works for tools that can't take the connector. Every Claude Code CLI session, however it was opened, also gets the tools through the connector. When both apply, the plugin's copy stays empty (`ALREADY_GIVEN`), so there is one identity.
  - **Minted ids name no App kind:** `attested:<folder>/<conversation>`. Migration V67 rewrites the kept `desktop:` ids.
  - **A profile and its folder's CLI App share one connector record.**
  - **CLI members aren't woken (yet).** It has not been proven live that a terminal Claude Code binds the inbox socket. The member reads on its next turn, and the window says so.
- **Where:** ADR-0020 § "D-198 addendum"; `crates/juggler-adapter/src/peer.rs`, `crates/juggler-adapters/src/claude_cli_peer.rs`, `crates/juggler-app/src/features/agent_bridge/attest.rs`, `crates/juggler-app/src/features/connector/mod.rs`, `crates/juggler-core/src/storage/attested.rs`; the guide's pools page.

### D-199 — Features merge into main when done; Nightly cuts the version; Beta after a few days of use; Stable by hand (2026-12-18)

- **Why:** the maintainer's release model (2026-12-18). A `release/<version>` branch held every finished feature and fix back until the whole release was ready, and the merge waited on a three-hour local full preflight on a shared Mac whose load made its container gates time out. GitHub's runners are free for this public repository, and macOS runners can test what ships.
- **The ruling:**
  - **One branch per feature or fix**, merged into `main` as soon as it's done. No more `release/X.Y.Z` branches.
  - **CI on every pull request into main** (`ci.yml`, `happo.yml`). It runs the jobs the change needs (`plan`, D-99 point 2): the build and the gating tests on macOS runners, clippy, the visual and a11y gates, and Happo. Windows and Linux run and report but stay advisory until each one's first release (D-52). A push to `main` still runs everything, so Nightly builds only a commit every gate passed.
  - **The merge rule** (`just merge <PR>`, `scripts/merge_pr.sh`; `release-merge` is an alias):
    - GitHub's CI passed the pull request's head: `verify`, plus Happo's job when it ran (`scripts/ci_green.py verdict --pr`). If Happo posted a review status, it must be approved.
    - A local preflight stamped that head: `--static` at least, which the pre-push hook runs.
    - A failed CI job reruns alone (`--rerun-failed`).
    - The full local preflight is opt-in and no longer asked for.
    - GitHub enforces the CI half too: with the maintainer's yes (2026-12-18), main's ruleset ("main protection") requires the `verify` check from GitHub Actions before any pull request merges. It doesn't require the branch to be up to date.
  - **Nightly cuts the version.** At 03:00 it skips the day if nothing that ships changed since the newest release tag. Otherwise, when main's CI passed the commit (`scripts/ci_green.py`), it takes the next patch version under strict SemVer (a new minor only when the maintainer asks for one). The version is stamped into the build in CI and never committed, so nothing is pushed to `main`. The release creates the `vX.Y.Z` tag, then it builds and publishes. A run by hand does the same at once, for an urgent fix (`force` rebuilds the last nightly's commit). The nightly reports the roadmap scope up to each version it cuts.
  - **Beta:** Promote with no version takes the newest nightly that has had at least 3 days of use on nightly (`BETA_MIN_DAYS`) and is newer than Beta's (`scripts/promotion_rules.py pick`). A version named by hand gets the same days check. Every other check stays: no open blocker, the notes, the quality checks, the usage statistics, the accessibility scan, and the maintainer's approval. The quality checks are presence, usability reasoning, primed system dialogs and Bot's real-model check. An override needs a written reason.
  - **The roadmap scope (amends D-155):** `scripts/release_scope.py` reports it on every nightly and on Beta, and never holds either. Beta's bar is real use, not roadmap completeness. Only a minor's first Stable fails on an incomplete scope (no `stable/vX.Y.*` tag yet). A later Stable on the same minor reports it.
  - **Stable:** promoted by hand only, unchanged (7+ days on beta, D-114).
- **Where:** `.github/workflows/ci.yml`, `.github/workflows/happo.yml`, `.github/workflows/nightly.yml`, `.github/workflows/promote.yml`, `scripts/merge_pr.sh`, `scripts/ci_green.py`, `scripts/promotion_rules.py`, `scripts/release_scope.py`, `scripts/preflight.sh`, `scripts/hooks/pre-push`, `scripts/ci/rc_version.sh`, `scripts/bundle_check.py`, `justfile`, `docs/RELEASING.md`, `CONTRIBUTING.md`.

### D-200 — Bot v3: the model writes every answer, from a request that always carries the user and fills its room with context; memory fills from what happens; the gate scores every must-pass row (0.5.11 on) (2026-12-18)

- **Why:** the maintainer's complaints on the 0.5.10 Nightly ("What do you know about me?" answered "I have no memory…"; the reports question answered as a 130-word wall), and a five-angle review of `main` and the installed Nightly (counts and dates only). The review found that code writes answers the model should write, the smart context is the smallest part of the request, memory about the user can't reach the model, memory barely fills, and about 70 of the 87 must-pass rows never ran scored.
- **The ruling:** `docs/design/bot-v3.md`, approved as written:
  - **The model writes every answer.** Code supplies data as fields, checks claims and shows records. It never writes prose for the model to recite, and never replaces the model's answer. The last resort is the linked records under one neutral lead line.
  - **The request:** instructions of 450 tokens or less, a `<user>` block on every turn that is never stripped, and an elastic `<context>` that takes all unused room. The shape scales with the engine's window.
  - **Memory fills from what happens:** an event writer for every source, facts proposed from conversation through the write gate, labelled Events and Patterns, and failures logged with reasons.
  - **One graph:** Bot's features, settings, screens, reports, guide and FAQ become nodes. The code-written sections are retired.
  - **The gate gates:** every must-pass row is scored on its persona and on a generated long-running fixture, with a three-part rubric (facts, forbidden claims, readability floor). Machine verdicts only, and a post-Nightly check on the installed build blocks Beta.
  - **Engines:** a smart recommendation from measured gate scores, and an opt-in Claude, Codex or API engine on the same pipeline. On-device stays the default.
  - **Phasing:** all three phases ship in 0.5.x. 0.5 Stable waits for them to pass the new gate and the installed-Nightly check for a few days.
- **Where:** `docs/design/bot-v3.md`; linked from `docs/design/bot-north-star.md`.

### D-201 — Bot's gate: the floor is re-measured on the tight sheet with the clock pinned (main's 0.5.45, 6 of 87 rows), and Beta and Stable still need every complaint row (2026-12-19)

- **Why:** D-200's floor was 0.5.10's 16 of 87 rows, measured on the wall clock and the first scoring sheet. Neither compares with a run scored on the tight sheet (a checklist on every case, F1 to F5, R1 to R6) with each fixture's clock pinned. Main's own Bot, measured the new way, passes 6 rows (`bank-0.5.45.txt`), so the old floor held every candidate to a number no measurement of main could reach.
- **The ruling** (the maintainer: "Re-base, still block"):
  - **The floor is main's sealed 0.5.45:** 6 of 87 rows, 0 of 15 complaint rows. A candidate must pass more rows than it and must not lose a complaint row it passed.
  - **Beta and Stable also need all 15 complaint rows to pass.** The bar isn't lowered, only the measurement changes, so Beta stays blocked until Bot is actually good.
  - **The rule lives in the baseline file:** `bot_gate.py baseline` writes the run, the sheet, the clock, the rows, the complaint rows and the rule (`rows_must`, `complaint_must`). `merge` reads the floor from it, never from a number in code, and a baseline without a rule holds the strictest.
- **Where:** `scripts/qa/bot_gate.py` (`FLOOR_RULE`, `score`, `keep_baseline`, selftest), `docs/qa/evidence/bot-gate/baseline.json`, `docs/qa/evidence/bot-gate/manifest.md`, `docs/RELEASING.md`.

### D-202 — Bot v3: no best effort on what is designed; tries count only once every designed part works in the log (2026-12-22)

- **Why:** question 1 ("What do you know about me?") was given two tries. Its try-2 debug logs showed designed parts not working: memory reached the request only for some wordings, the fix-it note was the wrong one for most refusals, and the last resort gave a bare line while the context held records. Those were counted as tries at answer quality when they were unfinished building.
- **The ruling** (the maintainer, 2026-12-22): "look you keep working as long as things are not implemented as we planned. … there is no best effort on planned and already spec-ed out architecture. Once you implement it and things still are not good results than you do best effort. For example if bot is not reading memory, well you don't do best effort on that, you implement it as architected."
  - **Is it built as designed?** No try limit and no asking. Work on it until a debug log shows every designed part on the question's path working.
  - **Are the answers good enough?** Tries (and best effort, as in the standing "best now, optimise later" rule) count only from the first run where every designed part on the question's path works in the log.
  - Question 1's tries 1 and 2 were building work, not tries.
  - A part's status comes from the debug log, never from the code or a status table.
  - The reviewers first answer from the log "did every designed part work?", and only then "is the answer good?".
  - If the design itself looks wrong, the measurement goes to the maintainer; the design is never changed quietly.
  - It holds for all of Bot v3, not only question 1, and goes into every brief.
- **Where:** `docs/design/bot-v3.md`, `docs/design/bot-north-star.md`; Bot evaluations in `docs/RELEASING.md`.

### D-203 — Bot's golden rule: no deterministic functionality ever decides how Bot thinks (2026-12-30)

- **The ruling** (the maintainer, 2026-12-30): "You will never, ever, use deterministic functionality to decide how bot thinks. End of story. The way we make our bot accurate and better is by guiding it by providing right context at the right time, by providing right world model, memory, tools, and information it needs at the right time. That is the only way we can help." It is Bot's north star, "never ever to be broken".
- **Why:** code had grown behind the model that compared every answer with the given lines and refused it or sent it back. In one round of nine answers it emptied four correct ones. The maintainer: "checking if answer is right with some pre-deterministic list is same if you just answered it that way. Instead of putting it up front you put up at the back, but it is the same thing."
- **What it replaces:** `bot-v3.md` §3.6's hard checks, notes, redrafts and kept checks; its §6 item 9; the north star's "Check" step; and every later ruling built on them. The code is deleted, not switched off, moved to the log or kept for tests.
- **What it covers:** both sides of the model. In front: canned answers, keyword routing, word lists and conditions on the question's words. Behind: checking, scoring, refusing, sending back, rewriting or swapping an answer.
- **What code may do around an answer:** mask secrets, run the tool the model called, link the records it names, lay out its words, and handle an empty, failed or cut-off reply.
- **How answers are judged:** by people or AI models reasoning over the answer and its log.
- **Where:** `docs/design/bot-north-star.md` (the golden rule), `docs/design/bot-v3.md` §3.6.

### D-204 — How we make Bot better: targeted context, guidelines and tools are the only knobs; the rest is up to the model (2026-12-30)

- **The strategy** (the maintainer, 2026-12-30): "Only thing we can ever do for bot and model, is provide right context that is super targeted, and provide guidelines to the bot on how to behave and format responses, which again are all guidelines. Those are our only knobs to turn to optimize. Stop trying to cut corners, by hacking the responses, and policing it, those are dirty shortcut hacks."
- **How:** "by recognizing what the prompt or question or work is about, and semantically in graphs searching our memory, world model, reasoning questions, guidelines, data, and making sure our tools we provide to the model are also capable of all of that."
- **The order of work:** first all of the architecture is built and all needed and available smart context is properly retrieved; then the right guidelines come at the right time.
- **When Bot is good enough:** "The rest is up to the model, and if everything we do right, and maybe still not perfect, then so be it, we release it, and think about optimizations way later." So a release waits for the architecture and for the log to show that the right context, guidelines and tools reached the model. It doesn't wait for perfect answers.
- **Checking and validating:** "The only checking and validating you can do is during testing of it."
- **Models:** they differ by the user's computer. "Our job is to provide the best we can, and make the models better than they are by default."
- **What it replaces:** D-201's rule that Beta and Stable need every complaint row to pass, and the code verdicts in Bot's gate. D-202 stays: what is designed is built, with no best effort; and D-199's days of use on each channel stay.
- **Where:** `docs/design/bot-strategy.md`, linked from every Bot design page, ADR, task file and test guide; `docs/RELEASING.md`.
