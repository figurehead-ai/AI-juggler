# E30 — Pools, redesigned from how people work

> Source: the maintainer, 2026-10-30, on 0.3.0's new-pool screen
> (verbatim):
> - "for the new pool we should have an additional wizard, that helps you
>   setup by picking from existing things and choosing from several
>   templates and helping you build it. And also obviously have manual
>   setup as is now."
> - "where are all of the existing projects, apps and sessions to create a
>   pool, all I see is one I copied ???"
> - "it is very confusing to understand how to create the pool in manual."
> - "How do pools work, have you really thought about it ?? Is it assigned
>   per project, general, where does that gets setup ?? I think pools
>   should have ability to be general, meaning all projects are visible,
>   but also pools should be able to be restricted to specific or multiple
>   projects ??? Also members of the pool can be a single session, or
>   whole app / account, and even whole machine (fleet)."
> - "remember the main purpose of the pool, to group Apps / accounts and
>   sessions, and give them certain access and roles, and possibly enable
>   or restrict communication between them. Have you fully validated and
>   researched capabilities and possibilities from multiple real world use
>   cases that will provide value ???"
> - On where it goes: "Add it to 0.4" (D-61).
>
> **What 0.3 has, and why it falls short.** Two kinds of pool: one per
> project, made automatically, and pools the user makes for one project or
> for none (no several-projects scope). Members are single sessions AI
> Juggler started, one pool each; a session another app runs can't join
> (it has no agent tools), and the add list leaves those out without
> saying why. No app, account or Mac as a member, nothing joins by itself,
> no templates, no guide. The pools spike that should have settled the
> model first (AJ-E1701) was never done.
>
> **Order.** AJ-E3001 is research and a proposal, reviewed by the
> maintainer before anything is built. The maintainer approved it on
> 2026-10-30 (D-62, decisions 8–18); the build tasks below are written
> from it. They follow E32 (the stored Account and App, which the App,
> Account and Tool members use) and E31 (the pages and the one list).
> AJ-E3002's labs come first, because decisions 13, 14 and 17 are built
> only where a lab says yes.
>
> **Validated by use (D-62).** Each task names the scenarios of
> [`docs/qa/0.4-validation-plan.md`](../qa/0.4-validation-plan.md) it must
> pass (P1–P11) and the layers that run them; it isn't done until its
> sheets in `docs/qa/0.4-walks/` pass with nothing scored under 4. E33
> holds the shared tools and the release-candidate pass.
>
> **Words.** The proposal's "Profile" member is App and its "App" member
> is Tool (D-62 decision 1).

## Step 1 — research and a proposal

### AJ-E3001 Pools from real use: research, the model and a proposal for review | Status: DONE (2026-10-30: `docs/research/pools-model.md`, the review page, approved as D-62) | Priority P0 | Effort L | Depends: —
**Goal**: A pool model grounded in how people actually run several agents, with the maintainer's approval before any build.
**User story**: As the maintainer, I read one proposal that shows the real situations pools serve, what each tool's agents can actually do, the model (scope, members, roles, communication), the wizard with its templates and the manual setup, and I approve or change it before code is written.
**Requirements**:
1. Use cases SHALL be researched from real practice (published multi-agent workflows, the tools' own docs on sub-agents and teams, the maintainer's own projects as read-only examples) and written as situations with who, what and the value each pool brings; at least: a feature team on one project; agents across repositories; a reviewer for everything; rules by account; a build Mac via Fleet; a sealed client project.
2. Each tool's capability SHALL be checked, not assumed: which can carry AI Juggler's agent tools (sessions AI Juggler starts; Claude Code with the plugin, AJ-E1905; Codex; the desktop apps), what a session another app runs can and can't do in a pool, and what that means for the user.
3. The model SHALL cover: scope (every project; one or several projects); member types (a session; a profile, so an app on an account, with its future sessions joining by themselves; an account; a Mac through Fleet) and what a member type means for rules and roles; roles and access per member (D-28's levels); communication between members (allowed, ask first, blocked; per pair or per role); how membership resolves when a session is covered twice (a session in its profile's pool and named in another); the project pools made automatically today and how they move to the new model without losing anything.
4. The creation flow SHALL be proposed with wireframes: a wizard (templates from requirement 1, picking from what exists: projects, apps, accounts, sessions, Macs) and the manual setup made clear (what to do first, what each control does); the add list shows every candidate with why one can't join and what would let it. (Amended 2026-11-06: the proposal page with its wireframes was reviewed and approved as D-62 on 2026-10-30; the page itself wasn't kept in the repo. The design as built stands in for it in the gallery, both themes at 1280 and 1024: `docs/qa/evidence/_gallery/97-pool-canvas` (new pool, the canvas) and `91-pools`.)
5. The proposal SHALL be a document the maintainer reviews (a shared page), with the decisions it asks for listed plainly; the build tasks of this epic are written from what's approved.
**UI/UX reasoning**: progressive disclosure (a template gets most people to a working pool in one step; depth stays one step away); one surface to see and manage (the canvas stays where a pool is seen and changed); plain words (D-25).
**Performance budget**: n/a (research); the proposal states the budgets the build will hold (a pool of 50 members opens at once; membership resolves without re-reading every session).
**Quality gates**: the proposal's claims about each tool carry evidence (a doc link or a live read-only check); no claim from memory.
**Evidence/validation proof**: `docs/research/pools-model.md` (the research), the proposal page, and the maintainer's recorded decision in the decision log.
**Visual testing**: wireframes in the proposal (both themes, 1280 and 1024).
**Files to touch**: `docs/research/pools-model.md` (new), `docs/review/decision-log.md` (the ruling), this epic (the build tasks, once approved).
**Research basis**: `docs/research/pools-messaging-tasks.md`; E17, E18, E19 and E28's pool tasks; ADR-0013 (Fleet); D-28 to D-33, D-55; AJ-E1701 (the spike never done).
**Handover note**: Takes over AJ-E1701's policy part; the bridge's live proof stays there. Readability (2026-10-30): the pool screens get the colour hierarchy pass with every screen.

## Step 2 — labs that gate the rules

### AJ-E3002 Labs: talk enforced per session, Claude's own channel, OpenCode and Grok tools per launch | Status: DONE (2026-11-19: R1–R4 PASS in `docs/qa/evidence/AJ-E3002/manifest.md`; the record is `docs/qa/pools-lab.md` §1–§3, its live OpenCode and Grok part from rc17 to rc33) | Priority P0 | Effort M | Depends: AJ-E3001
**Goal**: Know, from live runs, which of the approved rules AI Juggler can actually enforce, before building them.
**User story**: As the maintainer, I read a yes or no per rule with its evidence, so nothing on the canvas promises what the tools won't do.
**Requirements**:
1. A lab SHALL show that a held or refused message between two sessions AI Juggler started (Claude Code, Codex) is enforced by the bridge per receiving session and per pool.
2. A lab SHALL show whether Claude Code's cross-session inbound setting, passed through the launch's `--settings` overlay, refuses or holds Claude's own peer messages for that one session, and what the Claude desktop app does with a held one.
3. A lab SHALL show whether OpenCode (`OPENCODE_CONFIG_CONTENT`) and Grok Build (its config overlay) load AI Juggler's agent tools per launch with no prompt; Kimi Code stays on its shell.
4. Each result SHALL be recorded in `docs/qa/pools-lab.md` with its commands and output; a "no" changes the build tasks before they start (the rule is shown as not enforceable, never faked).
**UI/UX reasoning**: honest capability: a rule the tool can't keep is labelled, never drawn as if kept.
**Performance budget**: n/a.
**Quality gates**: throwaway lab only, spare accounts; no real profile launched.
**Evidence/validation proof**: `docs/qa/pools-lab.md`; the decision log notes any "no".
**Visual testing**: n/a.
**Files to touch**: `docs/qa/pools-lab.md` (new), `crates/juggler-app/src/agent_bridge/` (lab probes only).
**Research basis**: `docs/research/pools-model.md` (capability table); ADR-0020; the 2026-10-26 lab.
**Handover note**: Gates D-62 decisions 13, 14 and 17.

## Step 3 — the model

### AJ-E3003 The pool model stored: scope, member kinds, several pools, levels per member, pair rules, sealed, and today's pools moved | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1; built 2026-11-04: schema v45, `crates/juggler-core/tests/pools_v45.rs`) | Priority P0 | Effort L | Depends: AJ-E3202, AJ-E3002
**Goal**: Store everything D-62 decisions 8–16 need, additively, and move 0.3's pools with nothing lost.
**User story**: As someone upgrading from 0.3, every pool, member, message, task and canvas position I had is still there, and my pools with no project now say "Every project".
**Requirements**:
1. Schema v40+ SHALL add scope rows (every project, these projects, no project), member kinds (Session, App, Account, Tool, Mac, everyone in scope), a per-member level, role-pair talk rules with per-connection overrides, a sealed flag and a project on tasks in multi-project pools; nothing existing is dropped or rewritten.
2. 0.3's one-pool-per-session index SHALL become one row per pool and member.
3. The move SHALL map: a project's default pool → that project, everyone in scope, "skip sessions another pool holds" on, same id, can't be deleted; the no-project pool → no project, everyone; a user pool with a project → that project; one with none → every project. A backup is taken first.
4. The Reviewer role SHALL be added beside Lead, Member and Observer.
**UI/UX reasoning**: nothing the user made changes meaning on upgrade (P9).
**Performance budget**: the move runs in < 1 s for 100 pools and 10 000 messages.
**Quality gates**: L1 migration table over every 0.3 pool kind × content; the reference diff shows additions only.
**Evidence/validation proof**: scenario P9; `crates/juggler-core/tests/pools_v45.rs` (every 0.3 pool kind with a row in every table keyed by a pool: the diff shows additions only; the move under 1 s for 100 pools and 10 000 messages; the copy taken first).
**Visual testing**: project pools render as before (gallery unchanged).
**Files to touch**: `crates/juggler-core/src/storage/mod.rs`, `storage/pools.rs`, `crates/juggler-app/src/newer_data.rs`.
**Research basis**: `docs/research/pools-model.md` "Moving today's pools".
**Handover note**: The schema number follows whatever 0.3.x has taken by then. Done as v45 (2026-11-04). Tests that roll a database back past v45 start from `crates/juggler-core/tests/fixtures/undo_v45.sql`. A session named on its own was checked against the scope when added, so the resolver doesn't drop it later; 0.3's rows move over unchanged.

### AJ-E3004 Membership resolved: who is in which pool, how, and with what role and level | Status: DONE (2026-11-04: `juggler_core::pools`; L1 28 224 cases against `scripts/qa/pool_oracle.py`; the L2 replica run is E33's) | Priority P0 | Effort L | Depends: AJ-E3003
**Goal**: Every session's pools, role and level come from one resolver that follows D-62 decision 11 exactly.
**User story**: As someone whose App is a pool member, every new session of that App in scope joins by itself, and its page says how it got in.
**Requirements**:
1. Membership SHALL resolve from in-memory maps (App, Account, Tool, Mac and project to pools), rebuilt on change events, never by re-reading sessions.
2. Inside one pool the most specific member SHALL win (Session › App › Account › Tool › Mac › everyone); across pools each pool's rules govern its own messages, tasks and docs; a sealed pool takes its sessions out of every other pool.
3. An out-of-scope or sealed-elsewhere session SHALL be refused with its reason and the step that would let it in; an unreadable sign-in reads "Account unknown" and the session stays in through any other member.
4. The bridge's whoami SHALL list the session's pools; a write names its pool and is refused if the session isn't in it (ADR-0020 §6 amended).
**UI/UX reasoning**: every "why is this here / why not" has an answer on screen.
**Performance budget**: a membership change resolves in ≤ 10 ms for 500 sessions and 50 pools; a pool of 50 opens from the cached roster.
**Quality gates**: L1 exhaustive (28 224 cases) against `scripts/qa/pool_oracle.py`; L2 on the replica.
**Evidence/validation proof**: scenarios P4, P5, P11; X2.
**Visual testing**: the session page's Pools tab (how it got in, skipped from).
**Files to touch**: `crates/juggler-core/src/pools/` (resolver), `crates/juggler-app/src/agent_bridge/`, `docs/adr/ADR-0020*.md`.
**Research basis**: `docs/research/pools-model.md` "Precedence", "Several pools per session".
**Handover note**: The same maps feed E31's Pools tabs and counts. Built 2026-11-04: `juggler_core::pools::Memberships` (indexed by member kind; 500 sessions × 50 pools in under 10 ms in a debug build), `SessionsRepo::pool_facts`, `pools_of_session` (how it got in, what left it out, with the step), and the bridge's `pool` argument (ADR-0020's D-62 addendum). The relation counts put a session under every pool it's in (`Row.more_pools`).

### AJ-E3005 Roles, levels and talk enforced: Reviewer, per-member level, allowed / ask first / blocked, sealed | Status: DONE-EVIDENCED | Priority P0 | Effort L | Depends: AJ-E3004, AJ-E3002
**Goal**: What an agent may do and whom it may tell is decided by the pool's rules, and the person sees every hold.
**User story**: As a feature-team lead, a member's message to another member waits in Needs you until I deliver it, and a sealed pool lets nothing out.
**Requirements**:
1. Talk SHALL be decided per role pair with any single connection overridden: allowed delivers (waking only at Full or by a rule, D-29), ask first holds in Needs you, blocked refuses and tells the agent why.
2. The Reviewer SHALL read every task, doc and card, message anyone, take review tasks and move one to approved or sent back as its own action, which asks the person at the pool's level; the final Approve stays the person's (D-44).
3. A member's own level SHALL replace the pool's for that member.
4. Sealed SHALL refuse links and every message or doc out; Claude's own channel per receiving Claude session SHALL be set to refuse in a sealed pool. A pair that holds or blocks is not enforceable on Claude's channel (D-95, as AJ-E3002 proved): it governs AI Juggler's channel, and where talk is set the app says "Claude's own messages between sessions aren't held by this."
5. Two pools waking one session SHALL respect the session's rate limit and each thread's hop limit; Stop all is per pool.
**UI/UX reasoning**: one count of holds everywhere; a refusal always says why.
**Performance budget**: a talk decision is ≤ 1 ms.
**Quality gates**: L1 exhaustive talk table (9 216 cases) and the Claude channel table (27; its 7 hold-only rows accept, not enforceable there, D-95) against the reference model; live checks in the lab.
**Evidence/validation proof**: scenarios P2, P4, P7, P11.
**Visual testing**: the held message in Needs you and on the canvas edge.
**Files to touch**: `crates/juggler-core/src/pools/`, `crates/juggler-app/src/agent_bridge/`, `crates/juggler-app/src/features/messages/`.
**Research basis**: D-28, D-29, D-44; `docs/research/pools-model.md` "Roles and access", "Communication".
**Handover note**: A rule AJ-E3002 found unenforceable shows as "can't be enforced for this tool", never as kept. 2026-11-04, built: talk per role pair and connection (`juggler_core::pools::talk`, L1 9 216 cases plus the 27 channel cases against the oracle) applied to agents' messages (blocked leaves the recipient out with words; ask first holds that copy in Needs you, never an "always"); the Reviewer (verdicts `approved` and `sent_back` on a task in review, never a build task; the person's Approve stays theirs); a member's own level replacing the pool's at the decision point; sealed pools refuse links and end theirs. Left: Claude's own channel through `--settings` (waits on AJ-E3002's lab). Done since: the Watched hold's reason (AJ-E3006 shows it in Needs you), and two pools waking one session share its one call limit (`crates/juggler-app/tests/pools_shared_limit.rs`: 30 calls across both pools, the 31st refused for either).

## Step 4 — on screen

### AJ-E3006 Sessions other apps run, as Watched members, and Continue in AI Juggler | Status: DONE (2026-11-10: R1–R3 PASS in `docs/qa/evidence/AJ-E3006/manifest.md`; R2's rc19 reopen fixed in c7085b64e and 78fab9a33, re-walked live on rc20) | Priority P0 | Effort M | Depends: AJ-E3004
**Goal**: Every session a person has can be shown in a pool, and the one step that gives it tools is right there.
**User story**: As someone with a Claude app session in my project, I add it to the pool as Watched, and Continue in AI Juggler gives it the tools.
**Requirements**:
1. A session another app runs SHALL be addable as Watched: on the canvas dashed, in counts, in other agents' rosters as "can't reply"; no tools and no rules apply; a message to it is held with the reason.
2. Continue in AI Juggler SHALL resume the conversation in a launch that carries the tools, keep its membership and say a new process starts.
3. Shell-only members (OpenCode, Grok Build, Kimi Code until AJ-E3002 says otherwise) SHALL be labelled and do what their shell allows.
**UI/UX reasoning**: no hidden candidates (the maintainer's "where are all of the existing … sessions").
**Performance budget**: Continue shows progress at once.
**Quality gates**: L2 on the replica's Claude app sessions; L3 pairs.
**Evidence/validation proof**: scenarios P1 step 7, P8; `docs/qa/evidence/AJ-E3006/manifest.md` (R2 live on rc15, 2026-11-09).
**Visual testing**: the Watched node and its fix, both themes.
**Files to touch**: `ui/src/screens/pools/`, `crates/juggler-app/src/commands/pools.rs`.
**Research basis**: `docs/research/pools-model.md` "Sessions other apps run".
**Handover note**: Joining from anywhere stays a later spike with its own ADR. 2026-11-04, built: a Watched member is `conversation:<folder>/<id>` (named on its own); counted in the pool's members; in agents' rosters as "watched: can't reply"; a message to it waits in Needs you with the reason and is read once it's continued (the session's refs include its conversation); continued in AI Juggler, its session matches the member as itself. On screen: the wizard and the palette add it, the canvas draws it dashed with Continue in AI Juggler. Shell-only members show "shell only" from the tool's own `agent_tools` support. Left: L2 on the replica's Claude app sessions and the by-hand walk (E33). 2026-11-09, after rc19 (R2 reopened): Continue on a conversation an earlier switch had copied into an App that already held it ran `claude --resume <id>-fork-<n>-0`; Claude Code resumes only by an id in UUID form and took that one for a name, so it showed its Resume picker ("No sessions match"). The App folder was right (the conversation's own, by its account). Fixed at the source: a forked copy gets a fresh UUID-form id (`juggler_adapter::handover::fork_native_id`, shared with Codex), and an adapter refuses a resume it can't open (`ToolLaunch::resume_refusal`), so an older copy is refused in words before any process starts. A terminal session whose hooks haven't reported reads Idle, and after 20 s without its first report waits for you on the tool's own screen (Asks you), never Working. Where it says a new process starts: the inspector's line and the canvas node's line under Continue ("Starts a new process here", no longer only a tooltip), and the toast once it started ("Continued in AI Juggler: a new process resumes it here.").

### AJ-E3007 New pool opens a wizard: templates, where and who from what exists, roles and talk, a review in sentences | Status: DONE-EVIDENCED | Priority P0 | Effort L | Depends: AJ-E3005, AJ-E3105
**Goal**: A template gets most people to a working pool in one step, with every choice shown before it's made.
**User story**: As someone new to pools, I pick "Writer and reviewer", pick my two sessions from Open now, and make the pool; the review said exactly what it would do.
**Requirements**:
1. Step 1 SHALL offer the nine templates (writer and reviewer, feature team, across repositories, a reviewer for everything, rules by account, a build Mac, a sealed client project, scouts, blank), each with its roles and talk as chips.
2. Step 2 SHALL pick where (every project or these) and who from what exists: sessions, Apps, Accounts, Tools, Macs, everyone; Open now, Recent, then All, search past 8; every greyed candidate says why and offers the step that lets it in; a side panel counts what each choice brings and what joins later.
3. Step 3 SHALL set roles per member, a level per member ("pool's" by default), the role-pair talk grid and the seal, with its consequence in plain words.
4. Step 4 SHALL say each rule in a sentence and what each member can actually do here (full, shell only, watched).
5. "Set up by hand on the canvas" SHALL be on every step; Back keeps choices; Esc and Cancel leave nothing made.
**UI/UX reasoning**: prominence follows frequency; one primary action per step; the 14 principles (D-62 decision 22).
**Performance budget**: every step opens ≤ 100 ms; the candidate lists from cache.
**Quality gates**: L3 all-pairs (about 60 rows) with timings; a critique per step.
**Evidence/validation proof**: scenarios P1–P8.
**Visual testing**: each step, both themes, 1024 and 1280.
**Files to touch**: `ui/src/screens/pools/NewPool*.tsx` (new), `ui/src/lib/pool-templates.ts` (new).
**Research basis**: the review's wireframes 1–4.
**Handover note**: Templates are data, so one is added without new screens. 2026-11-04, built: `ui/src/screens/pools/NewPool*.tsx`, `ui/src/lib/pool-templates.ts`, `ui/src/lib/new-pool.ts`; nine templates; every candidate by kind with its reason and fix; the role-pair grid; the review in sentences; Make sends the user's own calls; an empty pool's "Use a template" sets that pool up. Left: the L3 all-pairs rows with timings and the gallery's new captures (both run at the end of 0.4).

### AJ-E3008 Set up by hand: the canvas that teaches, member group nodes, the add palette with reasons, an edge's rule | Status: DONE-EVIDENCED | Priority P0 | Effort L | Depends: AJ-E3005
**Goal**: The canvas is where a pool is seen and changed, and it's clear what to do first.
**User story**: As someone who skipped the wizard, the empty canvas shows three numbered steps, and I make a working pool without reading docs.
**Requirements**:
1. The empty canvas SHALL show the three steps (where, who, lead and talk) with the first as the only primary button, and "Use a template".
2. A broad member SHALL draw as one dashed group node with its sessions and "new ones join"; past 50 members broad members group.
3. The add palette SHALL list every candidate by type with its reason; drag or Return adds.
4. Selecting a line between two members SHALL show its rule, let it be changed for that pair only, and list what's held between them with Deliver and Refuse.
**UI/UX reasoning**: one surface to see and manage; the inspector follows the selection.
**Performance budget**: a 50-member pool opens at once; a drag responds in one frame.
**Quality gates**: L3 pairs (about 40 rows); keyboard-only path.
**Evidence/validation proof**: scenarios P2, P10.
**Visual testing**: wireframes 5–6, both themes.
**Files to touch**: `ui/src/screens/pools/` (canvas, inspector, palette).
**Research basis**: E28's canvas; the review's wireframes 5–6.
**Handover note**: 2026-11-04, built: the teaching empty canvas (three steps, the next one primary, Use a template), the scope sheet, broad and Watched members as dashed group nodes with their sessions' count, the rule inspector (role, own level, take out), the palette's other candidates by kind with reasons, and a line's talk rule changeable for that pair only (`pools_edge_talk`). Also built: each group node draws a dashed line to every session it brings in on the canvas (up to the canvas's 60). Left: the keyboard-only path's check in the walk (the group nodes and the palette's rows are buttons in tab order).

### AJ-E3009 Pools fit everything else: the switch check, notices, mutes, the Tasks filter, usage per pool | Status: DONE-EVIDENCED | Priority P1 | Effort M | Depends: AJ-E3005
**Goal**: Pools work with switching, notifications, tasks and usage as the proposal's fit table says.
**User story**: As someone switching a pool member to another account, the switch check tells me what happens to its pools before I confirm.
**Requirements**:
1. The switch check SHALL give one line per pool: stays with full tools, shell only, watched, out of scope, or leaves a sealed pool (confirm).
2. Each notice SHALL name its pool; mutes SHALL include a pool.
3. The Tasks screen's pool filter SHALL follow the pickers rule, empty pools last.
4. A pool SHALL show "used this week" per member as a view only; it never ranks or picks by room (D-31).
**UI/UX reasoning**: everything flows together (D-62 decision 22, principle 1).
**Performance budget**: the switch check stays ≤ 150 ms.
**Quality gates**: L3 pairs; live switch in the lab.
**Evidence/validation proof**: scenarios P1 step 5, P7, X1.
**Visual testing**: the switch sheet's pool lines.
**Files to touch**: `ui/src/components/switch/`, `crates/juggler-app/src/features/notifications/`, `ui/src/screens/Tasks.tsx`.
**Research basis**: `docs/research/pools-model.md` "Fit".
**Handover note**: 2026-11-04, built: the switch sheet's line per pool (`pools_switch_lines`: stays with full tools or shell only, leaves and why, joins, a sealed pool in amber); Mute this pool (a notice's menu, the pool page's switch, Settings lists it); the Tasks filters follow a pool's scope and a task's own project; a pool's members' usage this week in its inspector, a view only. Also built: a switch into or out of a sealed pool waits for the person's "Switch anyway" tick. Left: the 150 ms timing check and the live switch in the lab.

## Planned for 0.5

### AJ-E3010 A line's own talk rule set before its first message, from the member | Status: SUPERSEDED (2026-11-30, by AJ-E3014: any two members' own line rule is set from the List view's "Set its rule" before a first message, and the canvas label shows it) | Priority P2 | Effort S | Depends: AJ-E3008
**Goal**: Two members' own talk rule can be set before they have ever messaged each other.
**User story**: As someone setting up a pool, I open a member and set "Talk with Grok: ask first" before any message, instead of waiting for a line to appear on the canvas.
**Requirements**:
1. The member inspector SHALL list the pool's other members with "Talk with X: allowed / ask first / blocked", defaulting to their role pair's rule; choosing the pair's rule again clears the line's own rule (as EdgeTalk does).
2. A rule set this way SHALL show on the canvas line once one is drawn, and the line SHALL follow it.
**UI/UX reasoning**: the rc19 walk (E3002-R3 step 8) found a line exists only after a first message, so its own rule could only be set after one got through. Not required by AJ-E3005: the role pair's rule already covers every pair before any message (main session, 2026-11-09).
**Performance budget**: the inspector's list loads with the member, paged past 50.
**Quality gates**: vitest per control; the L3 canvas pairs gain the inspector path.
**Evidence/validation proof**: P2 re-walked with the rule set before the first message.
**Visual testing**: the member inspector, both themes.
**Files to touch**: `ui/src/pages/pool/InspectNode.tsx`, `ui/src/pages/pool/EdgeTalk.tsx`.
**Research basis**: `docs/qa/0.4-walks/E3002-R3.md` step 8; AJ-E3008 R4.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): SUPERSEDED by AJ-E3014 (SK-13, `c2b783525`: `ui/src/pages/pool/PairRule.tsx`, the canvas label in `CanvasEdges.tsx`); a member-inspector list would be a second door to the same rule. P2 is walked again with AJ-E3304.

## 0.4.6, the Stable candidate

### AJ-E3011 Pool setup a newcomer understands: a flow in order, every choice said in plain words for whom it applies | Status: DONE (2026-11-16; evidence docs/qa/evidence/AJ-E3011/manifest.md) | Priority P0 | Effort L | Depends: AJ-E3007, AJ-E3008
**Goal**: Someone who has never heard of pools, agents, roles, leads or permission levels makes a working pool by hand and knows, at every control, what it sets and for whom.
**User story**: As a newcomer, I give a pool a name and its projects, read in plain sentences what will happen, change only what I want, and never meet a word or a dropdown I can't explain.
**Requirements** (the maintainer's findings on 0.4.5's setup, 2026-11-14, via main):
1. The setup SHALL read as a flow in order: who's in, the lead, everyone else's role, talk rules, what sessions may do on their own, then seal. Each step has a heading, one line on why, and one spacing scale.
2. A short intro SHALL say what a pool is, why to make one and what happens after, in 2–3 lines with a small diagram: full on the first pool, collapsed afterwards.
3. Defaults: a name and its projects SHALL make a working pool; everything else is optional, prefilled, and explained.
4. Every dropdown and segmented control SHALL have a visible label first saying what it sets and for whom. The choice SHALL read back as a sentence ("New sessions in these projects join as Member and may Work together"). The "Everyone in this pool's projects" Member | Reviewer | Observer control becomes that sentence.
5. "Level" SHALL go: "What these sessions may do on their own: Look only / Work together / Anything", each with a one-line consequence and an example ("Work together: they can message each other and share notes and tasks; anything else waits for your OK in Needs you"). A member's own choice offers "Same as the pool".
6. Roles SHALL be cards with an icon, one line on what each can do, and who holds it. "Lead is one session" SHALL carry its own inline picker.
7. The talk rules SHALL use plain labels (no FROM↓·TO→). "Allowed" is calm and neutral; colour only for "Ask first" and "Blocked", so an exception stands out.
8. Every term SHALL have plain words or an info popover with an example and a docs link (`docs/guide/pools.md`). Every serious choice SHALL give its consequence and an example.
9. The screens SHALL follow the calm UI round 2 (L3 Broken / L2 Needs you / L1 Note / L0 Calm; section labels in small tracked caps; surface tone, not card borders; filled controls; ghost secondary buttons; muted app icons at rest), using 0.5's token names only (agreed with the 0.5 session; no new token without it). Every collapsible stays.
**UI/UX reasoning**: progressive disclosure for the newcomer: minimal defaults, depth on demand; one sentence instead of an unexplained control. The 0.4.5 screen "reads as a list, not a flow" and its 12 green "Allowed" cells hid the one exception.
**Performance budget**: each step renders at once from what the wizard already read; no new backend read per step.
**Quality gates**: a Sonnet newcomer persona walks the manual flow at least three times before the build and twice after, each screen scored on "Do I know what this does and who it affects?" (any "no" is redesigned and walked again), and every verdict checked by Opus; the design-quality critique; vitest per control; a11y; gallery captures of every step, both themes.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3011/` (the walks' score sheets before and after, the critique, the before/after captures); P10 re-walked.
**Visual testing**: every step of the setup and the talk rules, empty and filled, light and dark.
**Files to touch**: `ui/src/screens/pools/` (NewPool*, the wizard), `ui/src/pages/pool/` (RuleNodes, MemberLevel, SealSetting, ScopeSheet), `ui/src/lib/attention.ts` (attentionLevel), `docs/guide/pools.md`, the SPEC's pool wording where "Level" is named.
**Research basis**: E17, E30, the pool D-numbers (D-61, D-62), SPEC §9, deep/11, wireframes 5–6; the calm UI round 2 proposal (its §c, §c2 tokens).
**Handover note**: —

### AJ-E3012 The canvas's selection: one clear treatment, and the inspector always titled by what is selected | Status: DONE (2026-11-16; evidence docs/qa/evidence/AJ-E3012/manifest.md) | Priority P1 | Effort M | Depends: AJ-E3008
**Goal**: Selecting anything on the pool canvas shows clearly which card it is, and the inspector names it.
**User story**: As someone working on a pool, I click a card and see at once that it is selected, and the inspector on the right starts with its name.
**Requirements** (the maintainer, 2026-11-14, via main):
1. The inspector SHALL always lead with the selected object's own title, its kind and app as a subtitle ("Jive CLI" / "Session · Claude Code · Member"). This applies to a session, an App, an Account, everyone in scope, a line between members, and the pool itself when nothing is selected. Status SHALL be a pill under the title, never the heading.
2. One selection treatment SHALL hold across the canvas: a solid 2 px accent ring with an offset and a subtle raised surface. Dashed borders SHALL NOT mean selection. The selected card and the inspector SHALL be linked by the same accent on the inspector's title edge. Keyboard focus SHALL be visible and distinct from selection.
**UI/UX reasoning**: one surface to see and manage; the inspector follows the selection and says what it follows.
**Performance budget**: selection repaints one node and the inspector, within a frame.
**Quality gates**: vitest that the inspector's title matches the selected card for each member type; a11y: aria-selected/aria-current on the card and a heading naming it in the inspector; checked against every card state in both themes.
**Evidence/validation proof**: a gallery capture of a selected card beside every state, light and dark.
**Visual testing**: the canvas with each kind selected, both themes.
**Files to touch**: `ui/src/pages/pool/` (Canvas, CanvasNode, CompactNode, Inspector, InspectNode, InspectPool, InspectRule).
**Research basis**: AJ-E3008's inspector; the calm UI round 2 levels.
**Handover note**: —

### AJ-E3013 Desktop app sessions as full pool members through AI Juggler's connector, added with consent or guided (D-116) | Status: DONE-EVIDENCED (2026-11-21: R2–R6 proven and R1 for the Claude app's Code tab, docs/qa/evidence/AJ-E3013/manifest.md; the Codex app's live proofs C1/C2 moved to 0.5's live sign-in sitting by D-141, chats and Cowork out of 0.4 by D-119) | Priority P0 | Effort L | Depends: AJ-E3006, AJ-E1902
**Goal**: A Claude app or Codex app session in a pool reads and sends the pool's messages, docs and tasks as a member, like a CLI session.
**User story**: As someone who put two Claude app profiles in a pool, I add AI Juggler's connector to each with one click (or follow a short guide), and their sessions talk in the pool instead of showing "can't reply".
**Requirements** (D-116):
1. Route research SHALL come first, undocumented routes included, for: the Claude app's Code tab (its bundled CLI under the profile's CLAUDE_CONFIG_DIR: `.claude.json` mcpServers, the plugins folder, settings.json hooks), its chats and Cowork (`claude_desktop_config.json` per profile / --user-data-dir), and the ChatGPT Codex app (`config.toml`, shared with the CLI). Each route SHALL be proven on a lab profile: the bridge MCP loads without a prompt and its tools work.
2. Membership SHALL run through the agent-bridge MCP and, for Claude, the Claude Code plugin (its MCP config, the pool-tasks skill, and a new inbox hook: none exists yet). Messages, docs and tasks follow the pool's rules and what members may do on their own; talk rules are enforced at the bridge.
3. Waking (D-66): an idle desktop member gets messages on its next turn. The canvas SHALL say "gets messages on its next turn", not "can't reply". "Watched" goes for connected members. The disabled "Continue in AI Juggler" goes; Continue as CLI stays in the member's menu.
4. Adding the connector SHALL take consent on one card ("Add AI Juggler's connector to [App · profile] so its sessions can talk in this pool"), with its consequence, an example and a docs link. Add SHALL merge only AI Juggler's entry, show a diff preview first, and record what it wrote so Remove is exact. A running session picks it up at its next start, and a restart is offered where safe. Otherwise a step-by-step guide with copy buttons SHALL be shown, and its completion detected. The switch preflight's offer of missing MCP servers and skills SHALL be reused.
5. Safety: it SHALL write only that App's own config, never a secret or the login Keychain. The bridge stays local with its auth. Remove is tested. A security review comes before merge. Live checks run only on lab profiles or the sanctioned aij-test profile, never the maintainer's real profiles, unless the maintainer clicks Add in their own app.
6. AJ-E1905's release packaging (9c1e36562 on release/0.5) SHALL be cherry-picked, keeping only its plugin hunk of nightly.yml.
**UI/UX reasoning**: enhance, never replace: the user's own apps join the pool through their sanctioned extension points.
**Performance budget**: adding the connector writes one file and returns at once; a member's connection state reads from the bridge without polling.
**Quality gates**: config merge and unmerge fixtures per app type (Claude Code tab, Claude chats, Codex app); the guide's detection; a security review; a lab walk where a Code-tab session in a pool sends and receives a message and claims a task; AJ-E3011's newcomer walk extended to adding a desktop app.
**Evidence/validation proof**: `docs/research/desktop-pool-members.md` (the routes, each with its proof); `docs/qa/evidence/AJ-E3013/` (the lab walk, the merge/unmerge fixtures, the security review).
**Visual testing**: the consent card, the diff preview, the guide, a connected desktop member on the canvas, both themes.
**Files to touch**: `crates/juggler-adapters/` (each desktop adapter's connector seam), `crates/juggler-agentbridge/`, `plugins/claude-code/ai-juggler/` (the inbox hook), `ui/src/pages/pool/`, `docs/guide/pools.md`.
**Research basis**: D-116, D-66, AJ-E1905, AJ-E3006; `docs/research/desktop-pool-members.md` (to write).
**Handover note**: —

### AJ-E3014 0.4.6's deferred pool and message findings: stable grid order, the project-pool name, the hop words, setup's side panel, names, delete and the held-message flow | Status: DONE (0.4.7, walked on its nightly; follow-ups in 0.4.8) | Priority P1 | Effort M | Depends: AJ-E3013
**Deferred from 0.4.6's exit RC (rc3h), 2026-11-19 (D-114: the 0.4 line takes blockers only after beta).** The source list, with the walk rows that stay open and their reasons: [docs/research/0.4.6-deferred-to-0.5.md](../research/0.4.6-deferred-to-0.5.md). Work it as one batch (D-137): find, triage, fix together, one build.
**Requirements**:
1. **(rc3h item 1)** **The Pools grid still moves when a pool is made.** A new pool took slot 3 and pushed the project pool down, then moved again. 7695e15e0 holds the order only after the first move on the screen. Wanted: a stable order for the whole visit, with a new pool at the end.
2. **(rc3h item 2)** **Naming a project pool by its project ("web") is refused when the session is only in a custom pool on that project.** Example: "isn't in a pool called "web"; the only pool it belongs to is web team". Decide whether a session is in its project's own pool too, or make the refusal say how to reach it.
3. **(rc3h item 3)** **The hop counter's words.** The pause chip reads "3 agent messages in a row without you, over this pool's limit of 2", where the person expects "N of 2". Also: a delivering pool doesn't pause at its hop limit when the recipient is a desktop member or a terminal session AI Juggler can't type into; it only stops waking it.
4. **(rc3h item 4)** **Pool setup's side panel** says "Open a session in web: it joins" while the every-new-session switch is off. The Who's in step repeats the connector paragraph twice. P1's sheet also expects the side panel to say who joins now and who joins later; today only the review step does.
5. **(rc3h item 5)** `shortPoolName` (Settings › Agent access) doesn't shorten a told-apart name such as "web · all sessions (in lab)".
6. **(rc3h item 6)** Deleting a pool is only at the foot of its settings panel. The List view's right panel doesn't scroll by wheel.
7. **(rc3h item 7)** In a Work together pool, approving a held message takes two presses: Allow once (into the inbox), then Deliver (wake now). This is by design (D-119), but X1 scored clarity 3. It's a UX question for the maintainer.
8. **(rc3h batch)** Stop or Pause on a thread with an open hop-limit ask leaves the ask on Home, and its Deliver reopens the thread. Resume and Don't deliver are fixed in 0.4.6 (ba4fd61b6, 82bcc4f8d); this edge is left. The ask leaves Home when its thread stops or pauses, and Deliver never reopens a stopped or paused thread. A test for each.
9. **(P7's rc3a lab follow-ups, unchecked since)** Re-check on the beta build: a lone "No lead for now"; "Setup done" while the panel is still in setup; "Who's in: No one yet"; 3 nodes drawn for 2 sessions. Fix any that remain, with a test each, and record each result in the evidence manifest.
**Handover note**: Item 7 is a UX question for the maintainer (D-119's two presses scored clarity 3): bring it as one plain question with an example, and record the answer as a D-number.
**Quality gates**: verify-static; a failing-before test per fixed item; the screens touched walked once by Sonnet and checked by Opus.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3014/manifest.md`, one row per item.

### AJ-E3015 Every CLI session a full pool member through the same connector, however it was started | Status: DONE (2026-12-14, release/0.5.10; D-198 and ADR-0020's CLI addendum; R1–R6 pass, the live terminal run PASS against the fake harness; evidence docs/qa/evidence/AJ-E3015/manifest.md) | Priority P0 | Effort L | Depends: AJ-E3013
**UI**: yes (Pools: a CLI App's member card, inspector and New pool's Who's in get the same Watched, Add and connector card as a Claude app profile; Settings › Agent access's Agent tools footer; one gallery state, 99-cli-connector)
**Usability reasoning** (Opus, PAT-USE): (1) someone who runs Claude Code in their own terminal puts that app in a pool and expects its sessions to talk there, as a Claude app profile's do; the card says it by App kind ("Terminal"), with the same Watched and Add; (2) a newcomer sees the same one-line Watched reason, the same consent card with its plain sentence, the files under a fold and the exact folder, and a guide link to one section that covers both kinds; nothing new to learn; (3) the value is in the pool, on the App's own card and in Who's in, where the desktop route already lives; no new screen, no second route; (4) an App whose tool can't take the connector (Codex, or a tool with none yet) stays Watched with its reason and no Add, as the Codex app does (D-127: shown, disabled with why); (5) no system prompt: the connector writes two files in the App's own folder, and the code-signing check makes no prompt; (6) what could surprise: a terminal member isn't woken by pool messages, so its card says "Can't be woken: it reads messages when you next use it" and Deliver promises nothing; and a Claude app profile and the CLI App on the same folder share one connector, which the guide and the card's folder say.
**Why** (the maintainer's permanent rule: only Desktop apps and CLI apps, each managed the same however a session was started). Today a CLI session has the pool's tools only through the key AI Juggler puts in a process's environment when it opens it (AJ-E1704, D-30). A Claude Code session the user starts in their own terminal or CLI app never gets them: its keyless call is refused, because the attestation (AJ-E3013, `agent_bridge/attest.rs`, `claude_peer.rs`) accepts only a Claude app Code-tab session (`entrypoint: "claude-desktop"` plus the app's own session record). That's a split by who started the session, in behaviour.
**Route**: the one AJ-E3013 built, for the CLI App kind too. The connector (the same plugin, written only into the CLI App's own Claude config folder, on the user's yes, with Preview and Remove) and a keyless call attested from the system: the caller's parent chain from the kernel, then Claude Code's registry entry `<config>/sessions/<pid>.json` in exactly one added CLI App's config folder, with `entrypoint` a CLI one and `procStart` equal to that process's real start. Never the caller's environment or words (D-37).
**Requirements**:
1. `DesktopPeer`/`DesktopPlace` generalised to the App kind (or a sibling trait in the adapter): the Claude adapter attests a CLI App's session by its registry entry; the Codex CLI stays Watched with the reason the Codex app has (its threads can't be told apart).
2. A second witness for the CLI kind in place of the app's own record: the parent's real executable is a Claude Code program (its code signature where it has one, else the App's known install), decided in a security addendum to ADR-0020 with a D-number before code. A same-user process forging a registry file must fail.
3. `attest.rs` takes CLI Apps as candidates; the minted id stops saying `desktop:` (one session kind for both App kinds), with a migration for kept records.
4. Pools: a CLI App's card shows the same Watched/Add/connector states as a Claude app's; Who's in, Agent access and the member cards say it by App kind only. Gallery states and baselines.
5. Then the launch key is no longer the only route: decide (same addendum) whether launches keep it or every CLI session uses the connector, so no session's tools depend on how it opened.
6. Guide: pools.md, sessions-and-the-terminal.md and usage-and-limits.md say one route per App kind.
**Size**: L, about 2–3 focused days: adapter and attestation with tests (~1 day), the security addendum, the pools UI for the CLI kind with gallery states, and a live proof on Dev's Lab CLI App (a session started in a plain terminal reads and sends a pool message).
**Quality gates**: verify-static; failing-before tests for a CLI session's keyless call (accepted with the connector, refused with a forged registry file, a reused pid, or two Apps claiming it); the security addendum reviewed by Opus; the pool screens walked by Sonnet and checked by Opus.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3015/manifest.md`, one row per requirement, R4/R6 with captures.
