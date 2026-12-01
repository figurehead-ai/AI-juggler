# E32 — Account and App: one word per thing, stored, each with its page

> Source: the maintainer, 2026-10-30, after clicking an App in the rail's App grouping and landing on an Account page
> (verbatim): "Account - Subscription, App - Physical desktop or CLI app
> or Profile, Projects - Git, code project, Session - Chat session
> belonging to App/Profile which also is connect to account. Multiple
> apps/profiles can have same account … fully research this in depth from
> multiple angles … find all the gaps or misalignments. Think about it
> from user perspective". The audit is
> [`docs/research/entity-model-audit.md`](../research/entity-model-audit.md);
> the maintainer approved its decisions on 2026-10-30 (D-62, decisions
> 1–7), and the New session redesign with them (decision 24).
>
> **Order.** First in 0.4's pools-and-links work: E31's pages and E30's
> App, Account and Tool members are built on these tables and words.
> AJ-E3201 and AJ-E3202 first; the pages after.
>
> **Validated by use (D-62).** Each task names its scenarios in
> [`docs/qa/0.4-validation-plan.md`](../qa/0.4-validation-plan.md) (A1–A10,
> N1–N5) and isn't done until they pass by hand, scored, with nothing
> under 4.
>
> **Law for every task here:** E29's law (design quality, plain words,
> progressive disclosure, instant and paged, honest numbers, nothing acts
> by itself, cross-platform seams, every change evidenced and walked by
> hand), the 14 principles in `docs/design/PRINCIPLES.md`, and the
> colour hierarchy from 0.3.2.

## Step 1 — the words and the tables

### AJ-E3201 One word per thing: Account, App, Tool, Project, Session, on screen, in the spec and in the guide | Status: DONE (2026-11-02: the rail by App, the words on screen, SPEC §3/§9, the guide and the Privacy page's claims; req. 4: the terminology lint flags the old uses in the UI's copy and the guide (`scripts/terminology_words.py`, run by `terminology_lint.sh`, with its self-test): "account" for a folder or profile, "profile" for an Account, a choice of one or a page, "instance", "place" for an App, "provider" for a Tool (an AI company is an "AI provider") and "harness"; its exceptions sit beside its rules (English idioms like "in place", cc-switch's own "provider" in its section of the guide). Its first run's hits fixed: the order menu, two shortcuts, the canvas toast, the desktop session's panel, the preview's new-app note, the delete sheet's "tool's own transcript file" (and the backend's), and the guide's "provider" for the AI company) | Priority P0 | Effort M | Depends: —
**Goal**: Every screen, menu, filter and doc uses the maintainer's words, and a lint keeps them.
**User story**: As someone reading the rail, "Claude app · b-work" is an App and "Work (Max)" is an Account, everywhere I see them.
**Requirements**:
1. SPEC §3 and §9.1, the guide and D-35/D-36's text SHALL use Account (subscription), App (an app or its profile; a CLI App is tool plus folder), Tool (the product), Project, Session; launch settings stay launch settings.
2. Every on-screen use (filters, ⌘K, menus, switch sheets, New session's "Which account?", Overview's "Accounts used", the session's Account chip that shows a folder) SHALL be corrected.
3. CLI sessions SHALL read "Claude Code · <folder>" with the terminal as a row detail.
4. The terminology lint SHALL flag the old uses.
**UI/UX reasoning**: one word per thing (D-62 decision 1).
**Performance budget**: n/a.
**Quality gates**: the terminology lint; the gallery's changed captures critiqued.
**Evidence/validation proof**: scenarios A1–A8 read every label.
**Visual testing**: every screen whose words change.
**Files to touch**: `docs/SPEC.md`, `docs/guide/`, `ui/src/**` (copy), `scripts/terminology_lint*`.
**Research basis**: the audit's gaps table.
**Handover note**: —

### AJ-E3202 Accounts and Apps stored: two additive tables, named, with plan, renewal and fee set once | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1; manifest `docs/qa/evidence/AJ-E3202/manifest.md`; v40's tables; the places book and Keep alive kept as the desktop Apps' rows; each sign-in stored as its Account; req. 3 done: the Account's own name, team else plan else the name all its Apps were accepted under at import (v52, 0.4.1 design note) else masked email, renamable, twins told apart by email; req. 4 done: v41 marks which of a folder's plan, renewal and fee moved to its Account, moved on read where the folders agree, asked once on the Account's Settings where they don't (each folder keeps its own until then, nothing cleared), every reader (runway renewal, reminders, cost fee, the Accounts cards, Settings › Accounts) through one rule, an App's Settings read-only with Set on its account, gallery 99-account-page critiqued. L2 on the replica and A8–A10 walked on the real setup remain) | Priority P0 | Effort L | Depends: AJ-E3201
**Goal**: An Account is a thing you can name and set once; an App is remembered when it isn't running.
**User story**: As someone with two Claude Code folders and a Claude app profile on one plan, I see one Account named "Work", renamable, with its renewal set once.
**Requirements**:
1. Tables `subscriptions` (Account) and `apps` SHALL be added, with `instances.app_id`; nothing existing changes meaning.
2. An Account SHALL be keyed by the vendor's sign-in, so one plan never splits; an unreadable sign-in reads "Account unknown" and is left out of counts with a note.
3. An Account's name SHALL be the name the user gave it, whenever they gave one; else its team; else its plan; else, for an Account with no team and no plan, the one name every one of its Apps was accepted under at import (for example "Work", seen and kept in first run's found step); else the masked email. Only a name the user accepted at import counts: a name worked out from a folder that the user never saw or accepted never names it. If one of its Apps was never accepted at import (added another way), or its Apps were accepted under different names, it falls back to team, else plan, else masked email. It SHALL be renamable, and a rename always wins.
4. Plan, renewal and fee SHALL move to the Account where the folders agree; where they disagree, the user chooses once.
5. The move SHALL take a backup first and lose nothing.
**UI/UX reasoning**: say a thing once; set it once.
**Performance budget**: grouping from the stored tables ≤ 5 ms; the move < 1 s.
**Quality gates**: L1 grouping and migration tables; L2 on the replica (several Apps per Account).
**Evidence/validation proof**: scenarios A8, A9, A10.
**Visual testing**: the conflict choice, both themes.
**Files to touch**: `crates/juggler-core/src/storage/`, `crates/juggler-core/src/accounts/`, `crates/juggler-app/src/newer_data.rs`.
**Research basis**: the audit's "What the code has today".
**Design note (main session, 2026-11-10)**: req. 3 now names an Account with no team and no plan by the name all its Apps were accepted under at import. "Never named by a folder silently" stays the rule: v52 stores the accepted name apart from the label (`account_import_names`), written only by the window's bring-in (`account_import`, `ImportRequest::accepted_name`: first run's found step shows the name, the manual path has the user type it). A desktop profile's linked folder, a seeded walk and a folder made in AI Juggler never note one, and existing rows stay NULL (nothing says which names were seen). The rule is `subscriptions::accepted_name`, read by `default_name` after team and plan and before the masked email. Every App is on one of the Account's folders, so the folders decide: a Claude app profile on a folder accepted as "Work" keeps "Work" (the user named that folder, and it is the same sign-in); only an App on a folder never accepted, or accepted under a different name, makes it fall back. The name the user gives the Account wins, and clearing it brings the accepted name back. Twins accepted under one name are told apart by email, as before. Every screen reads `display_name`; the preview's mirror (`ui/src/preview/names.ts`) follows the same rule.
**Handover note**: Schema numbers follow 0.3.x and AJ-E3003's.

### AJ-E3203 Claude app profiles found when they aren't running | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1; manifest `docs/qa/evidence/AJ-E3203/manifest.md`; built: the adapter says which app keeps its profiles side by side (`HostApp::siblings`, the Claude app) and lists the folder names beside one that ran, names only, never home or outside it, never beside the default instance, at most 64, under 50 ms; asked once on the App page ("Find this app's other profiles", naming the folder), kept, off in Settings › Desktop apps, which forgets what it found; each found profile is a desktop App row that starts from its sibling's bundle with only its folder; a profile is named by its Claude Code folder once its sessions link one, else its own folder; the Privacy page's line with its tests, including that nothing inside a profile folder is opened; gallery 99-app-profiles critiqued. L2 on the replica and A6 walked on the real setup remain) | Priority P1 | Effort M | Depends: AJ-E3202
**Goal**: Every Claude app profile the user has is easy to add as an App, even when it's closed (D-84: found profiles are offered, never added by themselves).
**User story**: As someone with six Claude app profiles, the App list shows all six, including the ones I haven't opened today.
**Requirements**:
1. AI Juggler SHALL list the folder names beside one seen running, never their contents, after asking once on the App page.
2. The Privacy page SHALL say what is read.
3. Each SHALL be offered ("Found on this Mac", Add / Not now) and become an App named "Claude app · <profile>" only when the user adds it, or imports the Claude Code folder it is linked to (D-84 replaced "each SHALL become an App").
**UI/UX reasoning**: no hidden things the user has.
**Performance budget**: the listing ≤ 50 ms.
**Quality gates**: L2 on the replica; a test that no file inside a profile is opened.
**Evidence/validation proof**: scenario A6.
**Visual testing**: the ask, both themes.
**Files to touch**: `crates/juggler-adapters/src/claude_app/`, `ui/src/screens/settings/Privacy*`.
**Research basis**: the audit, "Each tool".
**Handover note**: —

## Step 2 — the pages

### AJ-E3204 The App page | Status: DONE-EVIDENCED (2026-11-07, release/0.4.1; re-checked and walked: `docs/qa/evidence/AJ-E3204/manifest.md`, `docs/qa/evidence/E32-walk-2026-11-07.md`) | Priority P0 | Effort L | Depends: AJ-E3202
**Goal**: An App has its own page: its sessions, projects, usage, settings and processes.
**User story**: Clicking "Claude app · b-work" in the rail opens that App, with only its own sessions.
**Requirements**:
1. Header chips: Tool, Account (with "room shared with n Apps"), Mac; Go to it brings the app forward; a CLI App's main button is New session here.
2. Tabs with counts: Overview, Sessions, Projects, Pools (once E30 lands), Launch settings (CLI), Usage, Processes while it runs.
3. Settings holds launch settings, the window preview, tidy-up and "show in the rail".
**UI/UX reasoning**: the five-second test; the review's App page wireframe.
**Performance budget**: opens ≤ 150 ms from cache.
**Quality gates**: L3 pairs; critique.
**Evidence/validation proof**: scenarios A1, A3, A4.
**Visual testing**: both themes, 1024 and 1280.
**Files to touch**: `ui/src/pages/AppPage*.tsx` (new), `ui/src/pages/registry.ts`.
**Research basis**: the audit's "Proposed App page".
**Handover note**: —

### AJ-E3205 The Account page | Status: DONE-EVIDENCED (2026-11-07, release/0.4.1; re-checked and walked: `docs/qa/evidence/AJ-E3205/manifest.md`, `docs/qa/evidence/E32-walk-2026-11-07.md`) | Priority P0 | Effort M | Depends: AJ-E3202
**Goal**: The subscription has its own page, with its limits first.
**User story**: From a session's Account chip, I see the account's room, its Apps, sessions, projects and pools.
**Requirements**:
1. Limits, runway and the week first; plan, renewal and fee; no email or id, only its name (D-33).
2. Tabs: Overview, Apps, Sessions, Projects, Pools, Usage; quiet Apps last on a tinted surface.
3. Every "account" door today (runway cards, Home's runway, Accounts cards, "Measure its limits", notices for limits and renewal) SHALL open it.
4. The Accounts screen's cards SHALL drop the lone tool letter in the header (the maintainer, 2026-10-31, on the "C" on every card: "what does that represent ??"). The tool shows on each App row ("Claude Code · …", "Claude app · …"). The header names a tool, in words, only when the Accounts span more than one tool. No mark there reads as a button. ("Even Codex account has it": Claude Code and Codex both draw "C", so the letter told them apart for no one. A test pins a Claude and a Codex card being told apart in words.)
5. The folded rail's icons (the rail at its icon column, narrow windows and phone width) SHALL show each session's app icon, never the same tool letter ("C" for Claude Code and Codex alike). Found in 0.3.4's gate review (`folded-390x844`): the App grouping kept the letters. A test pins a Claude Code and a Codex session told apart in the folded rail.
**UI/UX reasoning**: the account is where limits live.
**Performance budget**: opens ≤ 150 ms from cache.
**Quality gates**: L3 pairs; usage numbers equal the vendor's own (oracle).
**Evidence/validation proof**: scenarios A2, A5.
**Visual testing**: both themes, 1024 and 1280.
**Files to touch**: `ui/src/pages/AccountPage*.tsx`, `ui/src/components/RunwayCards.tsx`, `HomeRunway.tsx`.
**Research basis**: the review's Account page wireframe.
**Handover note**: —

### AJ-E3206 Every name opens its own page | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1; manifest `docs/qa/evidence/AJ-E3206/manifest.md`. Built: an App's name opens the App: the rail's App headers, inactive apps, Home's tiles, a session's App chip and "Where it runs"; an Account's opens the Account: the Account grouping's headers, the session menu and "Where it runs" (A3), the Accounts cards, runway names and limit notices; a folder is its CLI App now, its page retired; the Accounts tab stays lit on both pages. Req. 2 done (2026-11-02): each App and each Account wears one colour, given once and stored (v42: `apps.colour_slot` and `subscriptions.colour_slot`, the least-used of eight on insert, the lowest on a tie, by a trigger so no insert skips it; the rows already there backfilled in list order), carried on `AccountInfo` (its CLI App's and its Account's), `KnownPlaceInfo`, `StoredAppInfo` and `SubscriptionInfo`; every mark goes through `appColor` and `accountColor` (lib/marks), the name-keyed `profileColor`, `assignProfiles` and `accountKeyColor` deleted; an App is the dot or pill beside its icon on the rail's App headers, rows and edges, idle apps, Home's tiles, the session header and its App chip, the App page, the Account page's Apps, the Accounts screen's rows, the folded rail, a project page's start rows, Continue in's Apps and a chart by folder; an Account is the round avatar in its colour on its cards, its page, Usage, the Account grouping's headers, Home's runway and every session row (by the Account its folder was last read as); something not stored yet falls back by its id; the preview and fixtures give slots by the same rule; a test over every surface. ⌘K and pickers (with AJ-E3105), and req. 3, the Tool page from Settings, 2026-11-06) | Priority P0 | Effort M | Depends: AJ-E3204, AJ-E3205
**Goal**: An App's name opens the App, an Account's name opens the Account, and ↗ brings the real app forward, on every screen.
**User story**: In the App grouping, a header opens the App; in the Account grouping, the Account.
**Requirements**:
1. The rail's grouping headers, chips, "Where it runs", runway names, notices, ⌘K results and pickers SHALL follow the rule.
2. One mark and one colour per App (today one folder can get two marks and three colours).
3. Settings › Accounts › "Tools on this computer": each tool's row SHALL open that Tool's page (AJ-E3104). Today the row shows the install and its account count, but nothing opens from it (found in the 0.3.3 walk).
**UI/UX reasoning**: one rule everywhere.
**Performance budget**: n/a.
**Quality gates**: a test over every link component's target; L3 pairs.
**Evidence/validation proof**: scenarios A1–A3, K1.
**Visual testing**: the rail in each grouping.
**Files to touch**: `ui/src/components/PlaceBoard.tsx`, `rail-items.ts`, `WhereItRuns.tsx`, `Avatar.tsx`, `ProfileBadge.tsx`, `ui/src/screens/settings/AccountsPane.tsx`.
**Research basis**: the audit's top gaps.
**Handover note**: —

### AJ-E3207 New session: the usual choice made and said, one button, the rest a step away | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1; manifest `docs/qa/evidence/AJ-E3207/manifest.md`; built: one sentence with its why from the cached launch settings, runways and Accounts, ⌘↩ and one primary; Change folder and Change app on the shared picker (Recent, Pinned, then All; Apps by room, the ones not signed in last); the rare options behind one fold whose label says their values; no history guesses with why; out of room said with the App that has room offered, never switched (D-31); the choice pure in lib/new-session-choice with unit tests; gallery 99-new-session critiqued. The L3 pairs run, the live start in the lab, and new regression baselines for the sheet (the maintainer's approval) remain) | Priority P0 | Effort M | Depends: AJ-E3202
**Goal**: Starting the usual session is one key, and nothing rare is in the way.
**User story**: New session opens with "Start in web-shop on Claude Code · Work" and ⌘↩ starts it.
**Requirements**:
1. It SHALL open with the usual folder and App chosen and stated in one sentence with a short why.
2. Change folder and Change app SHALL be one step away, using the pickers rule.
3. Rare options SHALL be folded behind one fold whose label shows their current values.
4. With no history it SHALL make its best guess and say why; when the usual App's Account is out of room or Low at 10% left or less it SHALL give way to the App with room on another Account and say why ("— Work is almost out (5% left)", "about" for an estimate), keeping it, warned, when none has room; an App the user picked (in the sheet or the door that opened it), a project's "Always use" default, the App kept from "Start another" and the user's own default stand, warned, the one with room offered, never switched by itself (D-31, amended by D-97).
**UI/UX reasoning**: principles 2–4 (prominence follows frequency, make the common choice and say it, fold the rare).
**Performance budget**: opens ≤ 100 ms with its choice made from cache.
**Quality gates**: L3 pairs over history × room × folder × tool × options × start key; a live start in the lab.
**Evidence/validation proof**: scenarios N1–N5.
**Visual testing**: both themes, 1024 and 1280.
**Files to touch**: `ui/src/screens/NewSession.tsx` and its parts.
**Research basis**: `docs/design/PRINCIPLES.md`; the review's New session wireframes.
**Handover note**: —

### AJ-E3208 Accounts and Apps, side by side: an Apps section on the Accounts screen | Status: DONE-EVIDENCED (2026-11-07, release/0.4.1; re-checked and walked: `docs/qa/evidence/AJ-E3208/manifest.md`, `docs/qa/evidence/E32-walk-2026-11-07.md`) | Priority P0 | Effort M | Depends: AJ-E3202, AJ-E3204
**Source**: the maintainer, 2026-11-01: "Our accounts section really need to be better or expanded into both Apps and Accounts so both can be easily get to." 0.3.4's release notes promise "an **Apps** section beside Accounts" in 0.4.
**Goal**: From the Accounts screen, every App is one click away as easily as every Account.
**User story**: I open Accounts and see my Accounts and, beside them, my Apps (Claude Code · Work Max, Claude app · Work, Codex · Main), each with its state, its Account, and Start or Open; a click opens its page.
**Requirements**:
1. The Accounts screen SHALL have two sections, Accounts and Apps (or tabs, if the screen reads better so), each counted.
2. Each App row SHALL show its icon and mark, its whole name, its Account, whether it runs, and Start (closed) or Open (running); Keep alive in its menu.
3. Apps SHALL include the desktop apps' profiles the user added, running or not; profiles found but not added SHALL be offered, not listed (D-84, AJ-E3203).
4. Restart for a running App (D-71, AJ-E3209) and 0.3.8's restart of one that lost its window show here too.
**UI/UX reasoning**: desktop-first navigation: what is open, where, one click to it; recognition over recall.
**Performance budget**: the screen paints from cache at once; ≤ 150 ms to a page.
**Quality gates**: the counts equal their lists; every App reachable; walked by hand (A-scenarios).
**Evidence/validation proof**: scenarios A1–A4; gallery captures in both themes.
**Visual testing**: both themes, 1024 and 1280.
**Files to touch**: `ui/src/screens/accounts/`, `ui/src/lib/apps.ts`.
**Research basis**: the review's Accounts wireframes; `docs/research/relations-map.md`.
**Handover note**: —

### AJ-E3209 Restart a running app or profile, after a confirm | Status: DONE-EVIDENCED (built 2026-11-04: `places::restart` takes `RestartOf::Confirmed` for a running one with its window, `places_restart`'s `confirmed`; one confirm (`components/RestartApp.tsx`: what it stops, Cancel focused, Escape closes) asked from the rail's App menu, the App page and the Accounts screen's Apps; outcomes name the app as the screens do ("Restarting Claude app · Work Max", `places::app_word`). Tests: `places::tests::a_confirmed_restart_quits_and_starts_one_that_has_its_window`, `apps-section.test.tsx`. The confirm checked in both themes: `docs/qa/evidence/AJ-E3209/manifest.md`. Left: the restart itself and Keep alive's take on it, by hand with the sanctioned test profile in the live sitting, since the lab bridge doesn't serve it and a desktop app runs outside a lab) | Priority P0 | Effort S | Depends: AJ-E3208
**Goal**: A stuck or misbehaving app is one confirmed click from a fresh start.
**User story**: Claude app · Work Max is slow; I pick Restart in its menu, read "Restart Claude app · Work Max? 2 sessions are working in it.", confirm, and it comes back on the same profile.
**Requirements**:
1. Restart SHALL be in the app's rail menu, on its page, and in the Accounts screen's Apps section.
2. It SHALL ask first, naming what is working in that app; nothing happens without the confirm.
3. It SHALL quit the app gracefully, wait for it to end (naming it if it stays), then start it again with the same profile and folder, through 0.3.8's restart path; it never starts a second copy beside a running one.
4. Keep alive SHALL treat a restart as intended (no crash count).
**UI/UX reasoning**: consequential action, named consequence, one confirm.
**Performance budget**: the confirm opens at once; the app back within its normal start time.
**Quality gates**: the restart path's tests (0.3.8's seams); a walk in the lab with a throwaway profile.
**Evidence/validation proof**: a lab profile restarted from each entry point.
**Visual testing**: the confirm in both themes.
**Files to touch**: `crates/juggler-app/src/features/places/`, `ui/src/components/` (the app menu), `ui/src/pages/app/`.
**Research basis**: 0.3.8's lost-window restart.
**Handover note**: —

### AJ-E3210 Each App on its own sign-in's Account, even when a Claude app profile and its CLI share a folder (F-rc3c-3) | Status: IN-PROGRESS (built 2026-11-19 on release/0.5: Q1-A as ruled, Q2–Q6 answered under D-135, V55; acceptance tests 1–9 pass; the live aij-test walk, test 10, is left) | Priority P1 | Effort L | Depends: AJ-E3202 (stored Accounts and Apps), a D-63 amendment (Q1)
**Goal**: Each App is on the Account it actually uses, even when a
Claude app profile and its CLI share a folder with different sign-ins.
**User story**: As someone whose test profile's Claude app is on my
personal plan and whose CLI is on my team seat, I see the app under the
plan and the CLI under the team. Each shows its own room, and neither
moves when the other runs.
**Requirements**:
1. A desktop App's Account SHALL come from its own sign-in, by the folder
   names of its Code records only (Q1-A, after the D-63 amendment).
2. A CLI App's Account SHALL come from the folder's CLI sign-in: moved
   only by a read a CLI wrote; "Not signed in" when the folder has no CLI
   sign-in (Q2).
3. Each App SHALL store its Account (Q3-i). Every surface that groups or
   marks room SHALL read it by App (Q6).
4. Readings SHALL carry the Account they were read under. An Account's
   room SHALL use only its own (Q4-i).
5. A change of Account SHALL be recorded once and told once (Q5).
**UI/UX reasoning**: Account = subscription; an App is on the one it
uses. Never show a wrong Out mark; say a change once.
**Performance budget**: the Accounts read stays ≤ its 0.4.6 time (it now
runs every 30 seconds while shown, acadb1b67); per-App grouping ≤ 5 ms.
**Quality gates**: L1 the tests above; L2 on the replica (a split
folder); the live aij-test walk.
**Evidence/validation proof**: the walk's record, the presence check's
PASS on the real setup.
**Visual testing**: the Runway and the rail with a split folder, in both
themes; the change notice.
**Files to touch**:
- `crates/juggler-adapters/src/claude_code.rs`, `claude_limits.rs`
- `crates/juggler-app/src/features/subscriptions/`, `features/quota/records.rs`,
  `features/pools/sign_in.rs`
- `crates/juggler-core/src/storage/` (a migration taking the next free number on release/0.5)
- `ui/src/lib/subscriptions.ts`, `room-mark.ts`, `room-targets.ts`
- `ui/src/components/RoomChip.tsx`, `HomeRunway.tsx`
- `ui/src/pages/session/ResumeButton.tsx`
- `scripts/qa/presence_sessions.py`
**Research basis**: [the write-up](../research/split-sign-in-folder.md) (root cause with file:line on release/0.4.6, six design questions, ten acceptance tests; the first is the ignored `stored_accounts.rs` test from 920d9666e); `docs/research/desktop-pool-members.md` §2;
`docs/research/entity-model-audit.md` (Account and App);
`claude_limits.rs` (`instance_sign_ins`, `app_usage_samples_from`).
**Handover note**: 0.4.6 shipped the stale-mark fix (acadb1b67) and the Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: built (V55, F36 `4a9893d91`); the live aij-test walk (test 10) is left.
ignored repro test (920d9666e) only. No link-keeping stopgap shipped, for
the reasons in "Why no 0.4.6 mitigation".
