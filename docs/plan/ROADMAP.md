# AI Juggler — Roadmap

The versions ahead, what each is for, and what it holds. Locked in by
the maintainer on 2026-10-30 (D-59); 0.5 and 0.6 merged on 2026-11-02 (D-65). Each item names its task, so the
detail and the evidence live in [`docs/tasks/`](../tasks/README.md); this
page is the order and the reason.

## Where we are

| Version | Channel | What it brought |
|---|---|---|
| 0.1 | Beta | Accounts and profiles, sessions, switching A→B→Codex→A with history, tasks and context kept, honest usage, This Mac, onboarding |
| 0.2 | Beta | Switching to the account with the most room, one Needs you, notifications, pools with messages and tasks between agents, OpenCode, Grok Build and Kimi Code, Processes |
| 0.3 | Beta (2026-10-30) | Projects, Pools and Tasks in the header, the pool canvas, Subagents, the local cache (D-58), the redesign (E28) |
| 0.3.1–0.3.5 | Beta | Deleting launch settings keeps their sessions (D-60); Open starts a closed app, Keep alive (D-63); inactive apps in the App grouping (D-64); a switch continues in Desktop or the CLI; the conversation drawn as the Claude app draws it, growing live; lower CPU at rest |

Nothing is on Stable yet: the first Stable is a 0.4.x (D-85; it was a 0.5.x under D-65).

## How releases flow

- **A bug in a shipped release goes to its patch line.** A bug found in
  0.3 ships as 0.3.1, 0.3.2 and so on, from `release/0.3` through
  `main`; it is never held for 0.4. Planned work goes to the next
  minor.
- **The next minor is built on its own branch** (`release/0.4`, version
  0.4.0) and merged into `main` once, when it is ready. Until then
  `main` carries the 0.3 line, so the nightly builds 0.3.x. Each patch
  that lands on `main` is merged into `release/0.4` so the fix is in
  both.
- **At most one release a day,** a hotfix or security fix excepted; a
  round of fixes ships together ([RELEASING.md](../RELEASING.md)).
- **Before a push to `main` or `release/*`:** `just preflight` on that
  commit, a fast low-load check on this Mac; every heavy gate runs on
  GitHub's runners, split across jobs, and a merge needs them all green
  ([QUALITY.md](./QUALITY.md) §7, ADR-0025).

## 0.4 — Trust and the finished basics

**Intent.** Make AI Juggler trustworthy and complete for daily use:
secure enough to recommend, the spec's promises for the core workflows
actually there, and proven on real tools rather than only in tests.

**Why now.** 0.3 made everything easy to find. Before AI Juggler is
promoted, or becomes the base of a first Stable, it needs a security
pass (it holds sign-ins for many AI accounts, runs agents, has a local
agent bridge and pairs Macs), the features the spec and wireframes
promised but the code never got (`docs/review/spec-gap-audit.md`), and
proof on real accounts of what has so far been proven with fakes.

| Area | What you get | Tasks |
|---|---|---|
| Security foundations | Signing apart from the build; a locked-down webview (command allowlist, capabilities, navigation); the agent bridge's security design; the Fleet key in the Keychain; safe restore and import of hostile files; supply-chain evidence; scheduled fuzzing; a key-compromise runbook; process, crypto and listener hygiene; a UI linter and stricter TypeScript | AJ-E2001…AJ-E2019 |
| The command palette | ⌘K does things: global commands, Accounts and apps, recents, fuzzy match, a preview, a real dialog | E29 |
| Cost and quality you can act on | Cost per finished task, wasted spend on crashed or stuck sessions, a weekly review, top project per account, retry rate and stuck episodes per account | E29 |
| Notifications tuned to you | A waiting threshold, quota at 80 and 95 %, per-project mute, Send test; a failed save puts the setting back | E29 |
| Settings that fit your hands | Search across Settings; shortcuts you can rebind, with a conflict check and reset | E29 |
| A first run that shows its confidence | Found, Likely and Guessed, with where each guess came from; Rescan at any time | E29 |
| Safe edges | Resume, Archive, Replay and Copy ID on an ended session; a keyboard-operable rail splitter; Home's filter chips and keys. (Deleting launch settings without losing their sessions ships earlier, in 0.3.1, D-60.) | E29 |
| Account and App | One word per thing, and an Apps section beside Accounts (2026-11-01), and Restart for a running app after a confirm (D-71): an Account is a subscription, an App is an app or one of its profiles, several Apps share one Account. Both stored and named, each with its own page; every name on screen opens its page; Claude app profiles shown even when closed. Approved (D-62) | E32: AJ-E3201…AJ-E3206, AJ-E3208, AJ-E3209 |
| New session, redesigned | It opens with your usual folder and App chosen and said in one sentence; ⌘↩ starts it; changing either is one step away; rare options folded (D-62) | AJ-E3207 |
| Everything links to everything | Every page (project, session, App, Account, pool, Mac, Tool) leads to everything related, both ways, with counts; one list and one row everywhere; lists open on what needs you and what's active, with search and filters; every picker shows what fits where you are, then All. Approved (D-62) | E31: AJ-E3102…AJ-E3105 |
| Pools, redesigned from how people work | A pool covers every project or the ones you pick; members are a session, an App (its new sessions join by themselves), an Account, a Tool, a Mac or everyone; a session can be in several pools; Lead, Member, Reviewer and Observer; who may talk to whom; sealed pools; other apps' sessions shown as Watched with Continue in AI Juggler; a wizard with nine templates beside a canvas that teaches; today's pools moved with nothing lost. Approved (D-62) | AJ-E3001…AJ-E3009 |
| The Floor | The whole company as a live office in its own native window: every App an area with its tool's look and logo, every session a desk, subagents beside them, Accounts' usage and This Mac in the lobby; every visual a signal; turn, tilt and zoom (D-67; moved into 0.4 by D-68; ADR-0026, SPEC §9.7) | E35: AJ-E3501…AJ-E3514 |
| A task's session starts from a pointer | The first prompt names the task and the session reads the brief through the task tool; nothing private in the process list (D-72) | AJ-E1907 |
| Validated by real use | Every option combination that changes behaviour run against an independent reference; every real use case (writer and reviewer, feature team, across repositories, a reviewer for everything, rules by account, a build Mac, a sealed client, scouts, the upgrade, and the Account, App, links and New session journeys) walked by hand in the app, timed and scored; all of it again on the release candidate ([the plan](../qa/0.4-validation-plan.md)); and personas walking their day from first run, as newcomers, each step scored on whether it worked, gave value, was clear and felt good, so 0.4 is ready to announce | E33: AJ-E3301…AJ-E3307 |
| Proven on real tools | Codex on real accounts; the runtime lab on real tools; the switching-fidelity matrix; Fleet on two Macs | AJ-E1305, AJ-E2301, AJ-E808, AJ-E710 |
| An honest picture | The shipped work of E21, E23, E24, E25 and E28 evidenced and its statuses brought up to date; the README's roadmap matches this page | E21, AJ-E2301…AJ-E2311, E24, E25, E28 |
| Releases that don't stall | A fast local preflight, the heavy gates on GitHub's free runners, release PRs merged as merge commits, deterministic tests | AJ-E3308 (#198's follow-up; ADR-0025) |

**Order inside 0.4** for the approved designs: the words and the stored
Account and App (E32), then the pages and links (E31), then pools (E30),
each validated as it's built (E33), not after. The Floor (E35) is built
alongside, in its own crates and window (ADR-0026), and validated the
same way.

**Not split** (2026-11-02): 0.4 ships whole and announcement ready; a release costs more time than building one.

**Completed in 0.4.x** (D-83, 2026-11-06): 0.4.0 reached beta without
its whole scope; every task above is finished in 0.4.x patch releases with
the maintainer's findings, before any 0.5 feature work. The audit and the
order: [0.4 completion](../qa/0.4-completion.md). `scripts/release_scope.py`
now fails a release PR, a new minor's nightly and every promotion while a
task named here is neither proven nor deferred by the maintainer.

**The first Stable** (D-85, 2026-11-06): no 0.5 feature work starts
until 0.4.x is fully tested, validated and fixed, and a 0.4.x becomes
the first Stable. It doesn't have to be perfect; its main functionality
has to work fully. As AJ-E809 describes, that 0.4.x is a release
candidate the maintainer has used, with their findings fixed. The Stable
channel opens with it (SPEC §15, open question 2), and the stricter Beta
rule (D-24's three days of use) applies from then on.

**Done when** every task above is evidenced, every scenario in the
[validation plan](../qa/0.4-validation-plan.md) passes on the release
candidate with nothing scored under 4, the full preflight passes, the
maintainer has used it, and its findings are fixed.

**Deferred (D-155):** AJ-E2113, AJ-E3210, AJ-E3304, AJ-E3306, AJ-E3307, AJ-E2311 — to 0.5, the first Stable: 0.4.9 stays on Beta and is never promoted (the maintainer, 2026-11-28); each is finished in 0.5's scope, or marked there with evidence where 0.5's changes made it no longer apply.

### 0.4.1 — the Floor from the maintainer's findings

Added after 0.4.0 from the maintainer's Floor findings. D-90
(2026-11-06): they ship in 0.4.1, and there is no 0.4.2; the release
check holds 0.4.1 to these rows, and the first Stable holds them all
(D-85).
D-93 (2026-11-08) adds Move to account, the default for a Claude → Claude
switch, to 0.4.1.

| Area | Tasks |
|---|---|
| The Floor reworked: labels by zoom, one floor at a time, hover cards, inactive Apps dimmed, the View menu, day and night, the reworked light | AJ-E3515…AJ-E3521 |
| Move to account: a Claude → Claude switch moves the whole family, journaled and undoable (D-93) | AJ-E212 |

### 0.4.6 — the Stable candidate

D-114 (2026-11-13): 0.4.6 is the first Stable's candidate. It closes the
0.4 scope still open (the rows above: AJ-E3002, AJ-E3304, AJ-E3306,
AJ-E3307, and the 0.4.5 presence report) and idle CPU's open ends from
0.4.5's AJ-E805 rounds. Once it is on beta, the 0.4 line is frozen: only
D-24 blockers ship as 0.4.x.

| Area | Tasks |
|---|---|
| Idle CPU's open ends: the web content's and GPU's brief spikes traced, Home drawing only on a change, a fully covered window measured | AJ-E812, AJ-E813, AJ-E814 |
| A speed test that fails under load: the relation counts proven cached by the work done, the timing moved to a benchmark that is not a gate | AJ-E815 |
| Pool setup a newcomer understands: a flow in order, every choice in plain words for whom it applies, the calm levels; the canvas's selection and its inspector's title | AJ-E3011, AJ-E3012 |
| Desktop app sessions as full pool members, through AI Juggler's connector, added with consent or guided (D-116) | AJ-E3013 |

### 0.4.7 — the soak's fixes, shipped as they're ready

The bugs 0.4.6's exit RC (rc3h) deferred and the soak's findings, shipped as a 0.4.x patch (patch releases for bugs) through Nightly while 0.4.6 soaks (D-138: nothing is frozen for a soak), built on release/0.4.7 from main and forward-merged into 0.5. Worked in batches (D-137); the soak's list is `docs/qa/0.4-walks/soak-0.4.6/`. The source list is [docs/research/0.4.6-deferred-to-0.5.md](../research/0.4.6-deferred-to-0.5.md).

| Area | Tasks |
|---|---|
| Pools and messages: a stable grid order, the project pool reached by its name, the hop limit in "N of 2" words and kept for every member, setup's side panel saying who joins now and later, shortened names, delete and the right panel's scroll; the held message's two presses is a question for the maintainer first (item 7) | AJ-E3014 |
| Sessions: one row during a hand-over, New session's order steady, the Stop toast naming the session, the switch dialog whole at 1280×800, the wizard rail pressable, the recovery limits, Codex's added messages checked live, usage readings exact (a whole 1 % is 1 %, first) | AJ-E2311 |
| Claude's turn-end codes read by its adapter, never named in the UI; a session in an external terminal placed by its own process before its conversation is indexed (0.4.6's deferred architecture items, moved from 0.5 by D-138's batch) | AJ-E2025 |

## 0.5 — More tools and teams

**Intent.** Bring the tools people use next, let work move between
people as easily as between accounts, and make AI Juggler a macOS
release people can rely on. **0.5 is the first Stable (D-155, superseding D-85's "a 0.4.x")**;
0.4.x fixes preempted it until then (D-104); the order is
[0.5-order.md](0.5-order.md). 0.5 ships to Beta first, then to Stable
under D-24.

| Area | Tasks |
|---|---|
| ZCode, Kiro CLI, Hermes Agent, Muse, Cursor CLI, Antigravity (every plan, D-105); the desktop apps opened, kept alive and focused, with replies wherever a route exists (D-66) | AJ-E1605…AJ-E1610, AJ-E1613 |
| Kimi Code's and Grok Build's usage finished | AJ-E1603, AJ-E1604 |
| Every new tool checked live on existing accounts in separate lab profiles (D-107) | AJ-E1612 |
| The Claude Code plugin published | AJ-E1905 (waits on D-43 point 6) |
| Pools across your Macs, on E30's pool model (rewritten 2026-11-30); the pools spike superseded by AJ-E3002's live labs | AJ-E1701, AJ-E1705 |
| A context pack handed to a colleague: "For someone else" on the existing save, opened by the existing Open pack (rewritten 2026-11-30; held on the maintainer's answer, the task fit's Q1) | AJ-E1011 |
| The switch picker lists each App (desktop profile, CLI folder) as its own row with its own sign-in | AJ-E213 |
| Crash reports behind their own setting | AJ-E1107 |
| Pair review, model arbitrage and an outage day: falsified first, then built or dropped | AJ-E1006, AJ-E1008 |
| Reply and read: the conversation drawn as richly as the tools' apps (images, links, diffs, output, plans, thinking, tokens), find in it, one composer for sessions AI Juggler runs, and where a desktop app holds a session, Go to app and respond or Continue here as CLI (D-66) | AJ-E3401…AJ-E3405 |
| A pool line's own talk rule set from the member before its first message (the role pair covers it until then); superseded by AJ-E3014's "Set its rule", built in 0.4.7 | AJ-E3010 |
| The 10-account, 50-session load proof; a cold start budget on the release build | AJ-E805 |
| Updates and release integrity finished | AJ-E1010 |
| Each release's sign-off recorded from the Stable approval (D-109) | AJ-E807 |
| What walking 0.4.8 found and its beta soak finds, fixed on release/0.4.9 and merged in (no separate 0.4.9: every known bug ships in 0.5.0): limits after a reset read the same everywhere, the Parked card, short time words, Bring in's running sessions, New session's sheet and memory, the pool wizard's pick, This Mac's room, the lab and test tools | AJ-E2312 |
| Release speed: beta promotes the tested nightly, CI builds once and tests what changed (D-99; planned after 0.4.1) | AJ-E2020 |
| Calm attention: four levels read from one place, each need loud once per area, a quieter look (section labels, no borders, App icons in full colour with state in the dot, the words and the order (PAT-COLOR-4, rewritten 2026-11-28)), every collapsible kept, on every screen: the 0.5 Stable doesn't ship with a screen on the old look (D-117) | E36 |
| Home as an activity feed: what needs you pinned on top, then what happened, newest first and rolled up, with a "while you were away" digest; Your apps and Runway by account beside it (D-118) | E37 |
| The feed's stand-up covers every app: other apps' turns read from their own local history unless truly impossible (AJ-E3705 Part C's readers; read-unless-impossible, D-154): Muse Code, Kimi Code, Grok Build and Hermes Agent, and a store's conversation page that follows along with OpenCode 2.x's turns (joined 0.5 on 2026-11-30) | AJ-E1616…AJ-E1620 |
| AI jobs through one router, and Chat v1. **Rescoped 2026-11-18 (ADR-0033, 659da7fec):** 0.5 ships no model-written text; Chat v1 ships as the look-up view (found records with links, no written answer); the downloaded-model parts and written answers are not shipped (D-120, D-121) | AJ-E3801…AJ-E3836 |
| The digest: a cross-agent scheduler posting short items to the feed, consolidated notifications and a non-AI rollup (D-132, ADR-0036) | AJ-E3712 |
| Watches: a typed, deterministic rule over the event stream, created and edited by talking to Chat with confirmation, a Watches view, alerts through the notification path, and the harness for the digest and watch parsing (D-132, D-130; the harness superseded by D-157's per-release accuracy round) | AJ-E3814, AJ-E3815, AJ-E3816, AJ-E3817, AJ-E3818 |
| The Models area: a `models` section of the remote config, a recommendation for this Mac, Settings > AI > Models, downloads with size, free-disk check and hash, and the disk rules of AJ-E3803 (D-131) | AJ-E3803, AJ-E3810, AJ-E3811, AJ-E3812, AJ-E3813 |
| Chat memory, short and long term, with context budgets (D-133, ADR-0037) | AJ-E3819 |
| One scheduler for everything time-based: reminders, watch deadlines, the digest's cadence and Bot's background jobs (D-151, ADR-0039) | AJ-E2027 |
| One AI broker for every model call (D-163, ADR-0041), and Bot as an agent harness on it: tool loops over typed tools, references, sub-agents and background jobs (D-162, ADR-0040) | AJ-E3835, AJ-E3836 |
| The turn review: the code-only review and the model's Beta lines (D-131; found missing by the pre-push walk, F-02) | AJ-E3820 |
| Feed summaries: A's excerpts built in the apps; B's research and its evaluation are done and its design is ADR-0033 (superseded in part by ADR-0034's one engine seam and D-131's Models area); D-154 ships the feed's AI summary as an opt-in Beta (AJ-E3831) | AJ-E3708, AJ-E3709, AJ-E3710, AJ-E3711 |
| The signed remote configuration: the crate and its trust rules (step 1 built and reviewed, ADR-0035), the compat section and its publish workflow, then flags and notices with their screens; hosted on the website, on by default (D-129). Params and endpoints and the account layer (ADR-0035 order, steps 3 and 4) come with the features that need them, in later releases | AJ-E2021, AJ-E2022, AJ-E2023 |
| The lab-Mac compatibility run on the installed tool versions (D-128) | AJ-E819 |
| Making and editing screens get a rich, polished design, from the screen audit's worst-25 list (Notifications, Add app and Add account first), built on 0.4.6's pool-wizard kit (D-126) | AJ-E3618, AJ-E3619 |
| Switches through another service (the `+service` pairs) validated live, or kept Beta-only by a logged choice (D-127, D-128) | AJ-E818 |
| The sign-in surface fixes the sign-in sitting found; an ended session filed under the App whose own list shows it (D-102) | AJ-E1615, AJ-E2113 |
| A 64-bit number reaches the window only below 2^53 (done) | AJ-E2024 |
| Bot onboarding (0.5.10): set up by talking to Bot, each step proposed and confirmed by the user's click, skippable, remembered and resumable, with the guide always in Bot's knowledge; tasks explained only; design first (docs/design/bot-onboarding.md) | AJ-E3871 |
| Every CLI session a full pool member (0.5.10): the same connector and keyless attestation as the Claude app, for the CLI App kind, so no session's pool tools depend on how it was started; security addendum first | AJ-E3015 |
| Bot memory v2 (0.5.10): one general memory model with kinds as data, named and consolidated with counts and dated events, a write gate, the screen redesigned, old nodes migrated, and the world model's same faults fixed (docs/design/bot-memory-v2.md) | AJ-E3882 |
| 0.4's open tasks, folded into the first Stable (D-155): an ended session under the App whose list shows it; each App on its own sign-in's Account; pools validated; the release candidate walked whole; persona validation; 0.4.6's deferred findings' R9 | AJ-E2113, AJ-E3210, AJ-E3304, AJ-E3306, AJ-E3307, AJ-E2311 |


**Deferred (D-166):** AJ-E1603, AJ-E1604, AJ-E1605, AJ-E1607, AJ-E1608, AJ-E1610, AJ-E1612, AJ-E1616, AJ-E3706, AJ-E3817, AJ-E3802, AJ-E3811, AJ-E3803, AJ-E3812, AJ-E3813, AJ-E818, AJ-E3210, AJ-E805, AJ-E1617, AJ-E1618, AJ-E1619, AJ-E1620, AJ-E819, AJ-E3805, AJ-E3304 — to 0.5.5 by the maintainer (2026-11-30): the new tools, the work that needs the sign-in sitting or another live step, and the large work; their built code ships in 0.5.4.

**Deferred (D-166):** AJ-E3836, AJ-E3809, AJ-E3819 — the Bot agent harness (steps 9–20), its newcomer walk and chat memory's remainder, to 0.5.5 by the maintainer (2026-11-30); 0.5.4 ships Bot single-turn with D-160's facts.

**Deferred (D-189):** AJ-E1606, AJ-E1609, AJ-E1613, AJ-E1705 — to the next minor after 0.5 Stable by the maintainer (2026-12-09): Kiro, Cursor's CLI and Antigravity are new tools still to build, and pools across Macs needs a second physical Mac; none blocks 0.5.

**Deferred (D-166):** AJ-E1011 — to 0.6 or later, part of a future team or cloud offering, not designed yet.

**Deferred (D-167):** AJ-E1107, AJ-E2022, AJ-E2023, AJ-E2027, AJ-E2312, AJ-E3306, AJ-E3307, AJ-E3401, AJ-E3402, AJ-E3403, AJ-E3404, AJ-E3405, AJ-E3601, AJ-E3603, AJ-E3604, AJ-E3605, AJ-E3606, AJ-E3607, AJ-E3608, AJ-E3609, AJ-E3610, AJ-E3611, AJ-E3612, AJ-E3613, AJ-E3614, AJ-E3615, AJ-E3616, AJ-E3617, AJ-E3618, AJ-E3619, AJ-E3701, AJ-E3702, AJ-E3704, AJ-E3705, AJ-E3708, AJ-E3709, AJ-E3712, AJ-E3804, AJ-E3814, AJ-E3816, AJ-E3833, AJ-E3835 — built; tested by the maintainer by hand on the 0.5.4 Nightly (2026-12-01 ruling), which stays Nightly-only (D-170); proven in 0.5.5's full walk batch before 0.5.5's Beta.

**At the Stable promotion (D-156):** AJ-E807, AJ-E1010 — only a Stable promotion can prove them (the sign-off record's first live run, the Stable channel's rollback), so they don't block Beta; at Stable their rehearsal PASS rows are the gate evidence and Promote's record job proves them live.

Accessibility stays proven by the automated gates on every release
(axe on every gallery state, keyboard traversals, contrast); the manual
VoiceOver pass per release is dropped (D-65).

A tool added in 0.5 that hasn't been proven live when 0.5 reaches
Stable is marked as a preview inside it, so it never holds the Stable
back.

## 0.6 — AI Juggler for Windows

A dedicated first release, then Windows in every release on the same
version and channels (D-52, [E26](../tasks/E26-windows-release.md)).
Packaging, signing and scope are the maintainer's decisions first
(AJ-E2601).

Bot grows into the orchestrator here too (D-123, D-136), acting through plugins, an MCP client, Computer Control and Manual, Auto and YOLO permissions with a hard floor (D-164, amending them), and able to do what the app's own UI can do through one action registry shared by the UI and Bot, with guided processes and a parity checklist (D-165, amending D-164); its tasks are [E38](../tasks/E38-chat.md)'s 0.6 section, AJ-E3837…AJ-E3865, and the maintainer's open decisions beside AJ-E2601 are YOLO on shared or work machines and the plugin catalog's hosting.


| Area | Tasks |
|---|---|
| The Windows first release (D-52): packaging, signing and scope are the maintainer's decisions first | E26 |
| Bot onboarding also creates tasks with the user, through the shared action registry, each one confirmed (the maintainer's ruling 2026-12-11: "In this version it just explains it, in bot 0.6 when we add control, it should do both") | AJ-E3871's 0.6 step |
| Bot acts (D-123, D-136, D-164, D-165): the design ruling first, the threat model, the act seam, the hard floor, the modes, plugins, the MCP client, the first plugins, Computer Control, one action registry shared by the UI and Bot, guided processes, the parity checklist and the 0.6 walk batch | AJ-E3837…AJ-E3865 |

## 0.7 — AI Juggler for Linux

A dedicated first release, then Linux in every release (D-52,
[E27](../tasks/E27-linux-release.md)). Formats, repository and the
support matrix are the maintainer's decisions first (AJ-E2701).

## 1.0

Stabilization from beta feedback (the Fleet protocol, the adapters, the
UX), only after Windows' first release has succeeded (D-53). Stable on
macOS, Windows and Linux.

## Decisions owed by the maintainer

| Decision | Holds up |
|---|---|
| Kimi Code's usage source | AJ-E1603 |
| Windows: packaging, signing, scope | AJ-E2601, then 0.6 |
| Linux: formats, repository, support matrix | AJ-E2701, then 0.7 |
