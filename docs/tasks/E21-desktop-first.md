# E21 — Desktop first: what's open, where, and one click to it

> Source: the maintainer, using 0.1.1 on the real setup (2026-10-24): "the
> whole point of our app is to show projects, sessions and actual Native
> Apps themselves and get to them … users are not going to spend hours in
> our app, they just want to get quick assessment where is what." The
> sessions shown must match what is really open in each app, profiles are
> not accounts, menus need icons and an order, and pages need sections.
> Closed, inactive and other sessions stay reachable, but are not shown by
> default. The approved design is the "AI Juggler redesign: desktop first"
> canvas; D-35 to D-37 record the rulings. Three reviews (feature coverage,
> planned features, journeys and edge cases) were folded in before any
> code. It ships as 0.1.x in four steps (AJ-E2101–E2103, E2104–E2107,
> E2108–E2109, E2110).
>
> **Law for every task here:**
> - **The five-second test.** Every screen answers what needs you, what is
>   open, where (app, profile, window), and gives one click to get there.
> - **Only what is really open, honestly.** "Open now" means a live
>   process; anything else is folded or behind View. Never claim "in
>   front" or "waiting for you" from a guess: say "viewed 2 min ago" or
>   "probably".
> - **Nothing hidden is silent.** Every view that is off by default leaves
>   a count where its rows would be, and the count turns it on.
> - **Never read a process's environment, a token or a key file.** The
>   desktop app's sessions carry a sign-in token in their environment.
> - **No prompt from a click.** Permissions are offered in Settings, never
>   raised by Go to it.
> - **Tool and app specifics live in adapters and data (ADR-0019).** A host
>   app is a registry entry, not a branch.

## Step 1 — what is open, and getting there (0.1.3)

### AJ-E2101 Live sessions from the apps' own files | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P0 | Effort L | Depends: —
**Goal**: AI Juggler knows which sessions are really open, in which app and profile, without reading any process's environment.
**User story**: As the maintainer with six Claude app profiles, the Codex app and a terminal open, I see exactly the sessions that are running, under the app and profile each runs in.
**Requirements**:
1. Each adapter SHALL report its live sessions per profile (`live_sessions(profile)`), from documented or observed per-session files:
   - Claude Code: `<profile>/sessions/<pid>.json` (pid, sessionId, cwd, status, `procStart`, `hostSessionId`);
   - the Claude app: its per-session state under the app's data folder (`lastFocusedAt`, archived, `postTurnSummary.status_category`), read field by field;
   - Codex: the app's loaded threads (thread-writer locks and the rollouts the app-server holds), and `codex resume <id>` processes.
2. The host app SHALL come from the process's parent chain (the first `.app`) and the Claude app instance from its `--user-data-dir` argument, never from environment variables.
3. Every environment read SHALL be removed (`running_setups`, `config_dirs_of`, `live::running_sessions`), with a guardrail test that the process scan never asks for environments.
4. A pid SHALL match its recorded start time before it counts as the same process.
5. Changes SHALL be watched (file events on the session folders), with liveness checks of known pids every 5 s and a full scan at most every 60 s.
6. An unknown file format SHALL fall back to what the documented files say, never to stale values.
**UI/UX reasoning**: Invisible; it feeds every list.
**Performance budget**: a refresh under 20 ms; no main-thread work.
**Quality gates**: fixtures for each file shape; the no-environment guardrail; PID reuse test.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2101/manifest.md`, with a read-only count on the maintainer's Mac (files, live processes, matches).
**Visual testing**: n/a.
**Files to touch**: `crates/juggler-adapter/` (trait), `crates/juggler-adapters/src/{claude_code,codex}*.rs`, `crates/juggler-app/src/running_setups.rs`, `features/conversations/live.rs`.
**Research basis**: the desktop-first technical research (2026-10-24).
**Handover note**: The Claude app's files are undocumented; parse tolerantly.

### AJ-E2102 Go to it | Status: DONE-EVIDENCED (2026-11-07, release/0.4.1) | Priority P0 | Effort M | Depends: AJ-E2101
**Goal**: One click or Enter brings the session's app, profile and, where possible, its window or tab to the front, and says what it did.
**User story**: As a user, I press Enter on a session and land in the right Claude app profile, or I'm told to pick it in that app's sidebar.
**Requirements**:
1. The app instance SHALL be activated by its process (`NSRunningApplication`), never by bundle id, so the right profile comes forward.
2. The command SHALL run off the main thread with a 1.5 s limit and show progress at once.
3. Exact windows (Accessibility) and terminal tabs (Automation) SHALL be used only when the user turned them on in Settings; a click never raises a prompt.
4. The outcome SHALL name the step reached: "Brought Claude · Work forward; pick the session in its sidebar", "(3 windows)", "minimised — click it in the Dock".
5. Codex threads SHALL open with `codex://threads/<id>`; editors with `cursor://file/<folder>` or `code <folder>`. A CLI session in an editor's terminal never uses the editor extension's session link.
6. A session on another Mac reads "Bring forward on <Mac>" and runs there (AJ-E711).
**UI/UX reasoning**: The primary action everywhere, one word and ↵.
**Performance budget**: feedback < 100 ms; done < 1.5 s.
**Quality gates**: tests for each outcome; no prompt without the setting.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2102/manifest.md`.
**Visual testing**: the outcome toast.
**Files to touch**: `crates/juggler-app/src/focus.rs`, `commands.rs` (`desktop_focus`), a host-app registry.
**Research basis**: as above.
**Handover note**: macOS lets an app pass activation on only while active, which holds after a click in AI Juggler.

### AJ-E2103 Open first: the rail's order | Status: DONE-EVIDENCED (2026-11-07, release/0.4.1) | Priority P0 | Effort S | Depends: AJ-E2101
**Goal**: The rail lists what needs you, then what is open, with ended sessions folded.
**User story**: As a user, the top of the rail matches what's on my desktop.
**Requirements**:
1. Sections SHALL be Needs you, Open now, then one line "Also: n ended today · n inactive · n background · History ›", each part turning its view on.
2. Ended sessions from other apps SHALL no longer be added under every project.
3. A session open in two places SHALL be one row that says so.
4. (D-47, 2026-10-27; replaces "Open now: not in Needs you".) A session that needs you SHALL stay in its place in Open now, its state in amber, and Needs you SHALL list it as well, as a shortcut. Each list, and the badge, SHALL count a session once.
5. (D-47.) Open now SHALL keep a stable order by default ("Your order"): a row keeps its position; a new session joins the end of its group; a state change only changes its dot and word; an ended session frees its slot and the rows under it close up. Pinned rows lead their group in every order. Rows and places SHALL be draggable, with ⌥⌘↑ / ⌥⌘↓ as the keyboard twin (said in a polite live region), and an order menu on Open now's header (and in Settings › General) SHALL offer Your order, Latest activity, Name and Reset my order. The order, pins, place order, folds and the chosen order SHALL survive restarts and backups.
**UI/UX reasoning**: The smallest change that fixes the order, before the new rail. D-47: the maintainer found the rail bouncing too much in 0.1.8; most users want it to stay put.
**Performance budget**: no extra reads.
**Quality gates**: vitest for the order and folds.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2103/manifest.md`.
**Visual testing**: the rail in both themes.
**Files to touch**: `ui/src/components/OutsideConversations.tsx`, `WorkflowRail.tsx`.
**Research basis**: the journeys review.
**Handover note**: —

## Step 2 — the new rail, Home and menus (0.1.4)

### AJ-E2104 Places, rows and the View | Status: DONE-EVIDENCED (2026-11-07, release/0.4.1) | Priority P0 | Effort L | Depends: AJ-E2103
**Goal**: The rail groups open sessions by place (app + profile), each row says what, where and its state, and every other view is one click away.
**User story**: As the maintainer, I read the rail in five seconds even with 40 sessions.
**Requirements**:
1. A place header SHALL show the app icon, the profile, a count and Open (brings a running app forward). *Amendment (D-63, 0.3.3):* a desktop app's menu also turns its Keep alive on and off; an app or profile AI Juggler remembers that isn't running is started by Open from Home, Settings › Desktop apps and an ended session's page ("Open in {app}"), exactly as it last ran.
2. A row SHALL show the app icon with the profile badge (monogram, 4.5:1), the title, a place line (project · app · profile · window or tab), and a state dot with its word. Runway shows on a row only when low.
3. States SHALL be one vocabulary everywhere: Asks you, Working, Idle, Done (review it), and the folded Ended. Every tool and app status maps onto them.
4. Quiet places SHALL fold ("Work · 4 idle"); a place shows working rows and the last 3, then "+n quiet". *Deviation (D-47, 2026-10-27):* this is now the **Latest activity** order only. In **Your order** (the default) and **Name**, a place shows all its open rows (the first 8 by the order, then "+n more", never re-picked by activity) and folds only when the user folds it, which is remembered; inactive sessions still wait behind "Also: n inactive". A place with a session that needs you is never quiet.
5. View (⇧V, and a button with a dot when not default) SHALL offer Group by (Place, Project, Pool, Account), Show (inactive, quiet, ended, background runs, sub-agents, other Macs, archived) and Only (app, profile, account, project, pool, Mac), plus Back to the defaults. Search and ⌘K take the same words (`is:ended`, `app:` …).
6. AI Juggler's own sessions SHALL be a place ("AI Juggler"); other Macs fold after this Mac. (Amended by D-62, 2026-10-30, recorded here 2026-11-07: a place is an App, so AI Juggler's own sessions sit in the App they run in — the CLI App of their account, listed first — each row saying "AI Juggler" as where it runs; there is no separate "AI Juggler" place. Other Macs still fold after this Mac. SPEC §3 and §9.)
**UI/UX reasoning**: The approved canvas.
**Performance budget**: a 40-session rail renders in < 16 ms; virtualised.
**Quality gates**: vitest per rule; a11y (labels state first; keyboard).
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2104/manifest.md`.
**Visual testing**: the rail at 1, 8 and 40 sessions, both themes.
**Files to touch**: `ui/src/components/WorkflowRail.tsx`, `ui/src/lib/railview.ts`, new place components.
**Research basis**: AltTab, Raycast, Vibe Kanban, Linear display options.
**Handover note**: ⌘1–9 go to places (stable), never to rows that re-sort.

### AJ-E2105 Home: what needs you and your apps | Status: DONE-EVIDENCED (2026-11-07, release/0.4.1) | Priority P0 | Effort M | Depends: AJ-E2104
**Goal**: Home says what needs you, shows each running app and profile, and the runway per account.
**User story**: As a user, I open AI Juggler and see "2 things need you", the apps I have open, and how much room each account has.
**Requirements**:
1. The heading SHALL be one sentence about what needs you, with the other counts as links.
2. Needs you SHALL hold every kind of item, each with its own primary: a session asking (Go to it), a limit reached (Continue elsewhere or Wait), a sign-in, a heavy Mac, left-behind processes, and on 0.2 agent messages (Deliver), agent requests (Allow once), prepared launches (Start) and paused chains (Continue). (Amended 2026-11-07: a paused chain's primary is "Deliver", the word the pool's canvas and Messages use for letting the waiting message go in; a pool or thread paused by you has "Resume". The first item has no bubble with the session's last message: Last messages are read only when a session's own page opens, as Settings › Privacy promises, so Home says what waits in its title and detail, never the message text.)
3. "Your apps" SHALL show one tile per running app and profile (count, needs-you badge, the account's runway, Open), at most 6 then "+n". *Amendment (D-63, 0.3.3):* an app or profile kept alive that isn't running has a tile too (why it's down, Start), and a running one kept alive says so.
4. Runway by account SHALL list subscriptions with their profiles, and say "Not measured yet" with the way to measure it.
**UI/UX reasoning**: The approved canvas.
**Performance budget**: Home interactive < 300 ms.
**Quality gates**: vitest; the load gate.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2105/manifest.md`.
**Visual testing**: Home empty, typical, busy; both themes.
**Files to touch**: `ui/src/screens/Home.tsx`, `ui/src/components/`.
**Research basis**: as above.
**Handover note**: —

### AJ-E2106 Menus and ⌘K with icons and an order | Status: DONE-EVIDENCED (2026-11-07, release/0.4.1) | Priority P0 | Effort M | Depends: —
**Goal**: Menus read in one glance: getting there first, then working on it, then stopping, each with its icon.
**User story**: As a user, right-clicking a session shows Go to it first, and the same action looks the same everywhere.
**Requirements**:
1. Every action in the registry SHALL carry an icon, a group (getting there, working on it, stopping) and a rank.
2. Menus SHALL show at most three groups, most used first, stopping last in red; one level of submenus.
3. Never possible here SHALL be left out; not possible right now SHALL be greyed with the reason.
4. ⌘K SHALL list the selected item's actions with their shortcuts, then sessions, apps and projects.
**UI/UX reasoning**: Apple's menu guidance; the approved canvas.
**Performance budget**: menu opens < 50 ms.
**Quality gates**: a test that every action has an icon and a group; a11y menu roles.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2106/manifest.md`.
**Visual testing**: each menu, both themes.
**Files to touch**: `ui/src/lib/actions.ts`, `ui/src/lib/native-menu.ts`, the menu components.
**Research basis**: Apple HIG Menus and Context menus (2026).
**Handover note**: —

### AJ-E2107 Needs you from real signals | Status: DONE-EVIDENCED (2026-11-07, release/0.4.1) | Priority P0 | Effort M | Depends: AJ-E2101
**Goal**: "Asks you" and "Done, review it" come from what the apps record, not from idle time.
**User story**: As a user, the one session waiting for my answer is on top, and a session idle for 20 hours is not.
**Requirements**:
1. The Claude app's recorded status SHALL map: blocked → Asks you; review ready → Done, review it; completed → Idle. Only the status word is read, never the summary text.
2. Terminal sessions SHALL be read from the transcript's tail: a pending permission or question → Asks you.
3. "Done, review it" SHALL clear once the user has looked (a seen mark kept by AI Juggler).
4. Anything inferred SHALL say "probably".
**UI/UX reasoning**: Honest fields (D-06).
**Performance budget**: tails only for live sessions, ≤ 64 KB each.
**Quality gates**: fixtures per signal.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2107/manifest.md`.
**Visual testing**: each state.
**Files to touch**: the adapters' transcript readers, `features/conversations/`.
**Research basis**: the read-only field count on the maintainer's Mac (2026-10-24).
**Handover note**: —

## Step 3 — the session page and accounts (0.1.5)

### AJ-E2108 The session page: where it runs and its last messages | Status: DONE-EVIDENCED (2026-11-07, release/0.4.1) | Priority P0 | Effort M | Depends: AJ-E2102
**Goal**: A session's page says where it runs, shows its last messages, and offers Go to it and Continue on another account.
**User story**: As a user, I read the question a session is asking before I jump to it.
**Requirements**:
1. Header: app icon and profile badge, title, chips (state, place, profile, account, folder), Go to it.
2. Last messages: the last 2–3 turns from the transcript when the page opens, with secrets redacted, kept nowhere; a Settings switch (on); Claude app chats show their title only. Never in rows, the tray or notifications.
3. Where it runs; Runway; Continue on another account (accounts with their profiles, a one-line setup check each, profiles on the same account marked "no new room").
4. Tabs: Overview, Window preview, Usage, History; sessions AI Juggler starts keep their Terminal tab first. (Amended 2026-11-07: a session another app runs has Overview · Subagents (when it has some) · Usage · Processes (while it runs). No Window preview: the live preview (AJ-E415) mirrors a window AI Juggler knows is that session's own; another app's window shows whichever conversation that app has open, which may not be this one, so a picture beside this page could show another session. Go to it opens this exact session in its app instead (e07c0e65f). No History: that tab is AI Juggler's record of a session it ran (its launches and switches), and it keeps none for another app's; that session's recent turns are its Last messages.)
**UI/UX reasoning**: The approved canvas.
**Performance budget**: page < 150 ms; tail read < 30 ms.
**Quality gates**: redaction tests; the privacy claims.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2108/manifest.md`.
**Visual testing**: the page for each kind of session, both themes.
**Files to touch**: `ui/src/pages/`, `crates/juggler-adapters/src/transcript_tail.rs`.
**Research basis**: as above.
**Handover note**: —

### AJ-E2109 Accounts are subscriptions; profiles sit under them | Status: DONE-EVIDENCED (2026-11-07, release/0.4.1) | Priority P0 | Effort M | Depends: —
**Goal**: The Accounts page shows each subscription once, with the profiles that use it.
**User story**: As the maintainer with two subscriptions shared across six profiles, I see two accounts, each with its profiles.
**Requirements**:
1. Profiles SHALL be grouped by their signed-in identity (account and organisation), worked out when read; no database change in 0.1.x.
2. An account card SHALL show name, email, plan, and its limits, or "Not measured yet" with the way to measure it.
3. A profile row SHALL show its badge, name, apps using it, folder, how many are open, and its menu (sign in, launch settings, default, remove, measure limits). (Amended 2026-11-07: the row shows no folder path. The 0.4 design review (#63, 50326bbd5) took it off: a long private path on every row crowded the name and said nothing the App's page and its Settings (where the folder is shown and changed) don't; the row's menu leads there.)
4. Two profiles on one account SHALL share one runway, and the same login twice is normal, not a warning.
**UI/UX reasoning**: Chrome and Arc profiles; the approved canvas.
**Performance budget**: page < 150 ms.
**Quality gates**: grouping tests (personal vs team seat on one email stay apart).
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2109/manifest.md`.
**Visual testing**: one, two and six profiles; both themes.
**Files to touch**: `ui/src/screens/Profiles.tsx`, `crates/juggler-app/src/identity.rs`.
**Research basis**: D-35.
**Handover note**: The stored entity stays per folder until 0.2.

## Step 4 — Settings, docs and trust (0.1.6)

### AJ-E2110 Settings panes, docs and the Privacy page | Status: DONE-EVIDENCED (2026-11-07, release/0.4.1) | Priority P0 | Effort M | Depends: AJ-E2101..AJ-E2109
**Goal**: Settings is a set of named panes with grouped sections, and the docs and Privacy page say what the new reads are.
**User story**: As a user, I find any setting by its pane, and the Privacy page tells me what AI Juggler reads to know what's open.
**Requirements**:
1. Panes: General (About & updates), Desktop apps, Accounts, Sessions, Switching, Notifications, Privacy, Your Macs (when paired), Advanced (Cleanup, Data, Diagnostics, Figurehead & Cloud); every existing setting keeps a home.
2. Sections have headers and one-line footers saying what a setting does.
3. The Privacy page and its tests SHALL name the new reads: the apps' session files, the parent chain of processes, transcript tails.
4. The guide, README and terminology charter SHALL use profile and account as D-35 defines them.
**UI/UX reasoning**: Apple's System Settings pattern; the approved canvas.
**Performance budget**: n/a.
**Quality gates**: trust tests; terminology and plain-words lints.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2110/manifest.md`.
**Visual testing**: each pane, both themes.
**Files to touch**: `ui/src/screens/Settings.tsx`, `docs/guide/`, `README.md`, `docs/adr/0008-terminology-charter.md`.
**Research basis**: as above.
**Handover note**: —

### AJ-E2111 Open starts an app or profile that isn't running | Status: DONE (0.3.3; backend, UI, tests and the hand walk evidenced) | Priority P0 | Effort M | Depends: AJ-E2104, AJ-E2105
**Goal**: Open works whether the app is running or not (D-63).
**User story**: As a user, I click Open on an app or profile I closed, and it starts on the same profile, at the session where its app can.
**Requirements**:
1. AI Juggler SHALL remember each desktop app and profile the user added (by import, or Add on an offer; D-84 replaced "each one it sees running"): its bundle, the instance folder it was given, the sessions open in it; at most 32, forgotten after 90 days unseen unless kept alive. One seen running that the user never added SHALL only be offered ("Found on this Mac", Add / Not now), never become an App; one under the system's temporary folder SHALL never be recorded.
2. Open SHALL bring a running place forward, and start one that isn't, exactly as it last ran (the instance folder only), in front. A place SHALL count as running only while its recorded process is alive as the same program with the same start time (0.4.1: a reused pid read a closed profile as running). Open SHALL start a closed App from every door: the rail's App header and its menu, Inactive apps, the App page, Home, ⌘K, Settings › Desktop apps and an ended session's "Open in".
3. An ended session SHALL offer "Open in {app}" for the place it was last open in; Codex opens the thread by its link.
4. Every start SHALL check the bundle is still the app's and its executable is one no other user can change; the window's setting writer SHALL NOT change the record.
**UI/UX reasoning**: Nielsen's match with the real world: "Open" means open, whatever state the app is in.
**Performance budget**: Open answers within 1.5 s (else "Still opening…").
**Quality gates**: Rust tests (`features::places`, `juggler-platform::apps`), vitest (`keep-alive.test.tsx`), the IPC audit.
**Evidence/validation proof**: `docs/qa/0.3.3-walk.md`.
**Visual testing**: Home's closed tile, Settings › Desktop apps, an ended session's header, both themes.
**Files to touch**: `crates/juggler-app/src/features/places/`, `crates/juggler-platform/src/apps.rs`, `ui/src/components/HomeApps.tsx`, `ui/src/components/ConversationPage.tsx`, `ui/src/screens/settings/DesktopAppsPane.tsx`.
**Research basis**: `open(1)` and Launch Services (`-n` for a further instance).
**Handover note**: a desktop app's own sign-in isn't read; a signed-out profile starts and shows its own sign-in.

### AJ-E2112 Keep alive per app and profile | Status: DONE (0.3.3; backend, UI, tests and the hand walk evidenced) | Priority P0 | Effort M | Depends: AJ-E2111
**Goal**: An app or profile the user keeps alive is started again when it stops (SPEC §1 amendment 3, D-63).
**User story**: As a user, I turn on Keep alive for my work profile, and when it crashes or I quit it by mistake it comes back.
**Requirements**:
1. Keep alive SHALL be off until turned on, per app or profile (Settings › Desktop apps, the rail's place menu).
2. Gone SHALL mean its main process missing twice in a row; it SHALL start 5 s later, behind the app in front.
3. It SHALL NOT start while the screen is locked, within a minute of AI Juggler starting or the computer waking, or once AI Juggler is quitting.
4. After 3 starts in 10 minutes it SHALL pause and say why; a stop in AI Juggler SHALL pause it; Open SHALL end a pause.
5. Every start and pause SHALL be a notice whose action opens the switch.
**UI/UX reasoning**: Apple HIG on background activity: the user turns it on, sees each start, and can turn it off from the notice.
**Performance budget**: one process check per kept place every 2 s; the whole process list at most every 10 s while one is down.
**Quality gates**: as AJ-E2111; `keep::tests` cover each guard.
**Evidence/validation proof**: `docs/qa/0.3.3-walk.md`.
**Visual testing**: the notices, the switch on and paused, the rail menu.
**Files to touch**: `crates/juggler-app/src/features/places/keep.rs`, `crates/juggler-app/src/features/notifications/sources.rs`, `ui/src/components/PlaceHeader.tsx`.
**Research basis**: AJ-E1509's restart limits (`sessions::restart`).
**Handover note**: tries are counted in memory, as a session's are; an AI Juggler restart counts again.

### AJ-E2113 An ended session files under the App whose own list shows it; a running one where it runs | Status: DONE (0.5.4, 2026-11-30: D-159 recorded first; one backend rule, `places::session_app`, read by every surface; R1–R4 PASS by the shared fixture in Rust and the UI, `docs/qa/evidence/AJ-E2113/manifest.md`; the real-Mac presence record is the walk batch's) | Priority P1 | Effort M | Depends: ADR-0032, D-102
**Goal**: Go to finds a session where the user would look for it.
**UI**: yes (where an ended session is filed; no new control)
**Usability reasoning** (Opus, 2026-11-30, before building; re-checked against the built rail, App page, Search and chip by the fixture tests):
(1) **Who uses it, and what they expect.** Someone who works in a Claude app profile and sometimes continues a conversation in AI Juggler's terminal. Under "Claude app · <profile>" they expect what that profile's own sidebar lists, the conversations they continued elsewhere included.
(2) **What a newcomer sees.** Nothing new to learn: the session is a row under the profile, with its usual name, state and chip. While it runs in AI Juggler's terminal it sits under "Claude Code CLI · <folder>", where it runs, with the same row.
(3) **The value, in one place.** One rule in the backend (`places::session_app`, D-159) that the rail, the App page, Search (⌘K), the session's chip and Accounts' counts all read, so a session's chip, its row and its App's count always agree, and nothing is listed twice.
(4) **When it's unavailable or empty.** A profile whose records don't name the conversation (or no profile at all): the session stays in the App it ran in. A profile AI Juggler doesn't remember: the same.
(5) **System prompts.** None.
(6) **What could surprise.** A session seeming to "move" from the CLI App to the profile when it ends. This mirrors the Claude app's own sidebar, which lists it there all along, and the rail's open row still says where it runs while it runs. The CLI App on a profile's folder disappears from Inactive apps once nothing else counts under it (D-102: a profile's folder is a CLI App only while something counts there).
**Context**: the 0.4.6 presence report (25f5cd67a). Four of aij-test's Claude-app conversations were later resumed in an AI Juggler terminal. 0.4.6 files them under "Claude Code CLI · aij-test", where they ran (D-102's documented rule: consistent, nothing twice), but the Claude app's own sidebar lists all 26, so the user looks for them under the profile. The coordinating session's ruling for 0.5, 2026-11-16.
**Requirements**:
1. A **running** session SHALL file under the App it runs in, as today.
2. An **ended** session SHALL file under the App whose own list shows it: the Claude app profile when its records name the conversation, even if AI Juggler ran it last in a terminal; otherwise the App it ran in.
3. Nothing SHALL appear twice (D-102). Each surface (the rail, App pages, Search (⌘K), Accounts' counts) follows the one rule. (rewritten 2026-11-28: D-144, all search is Search (⌘K), so it takes Go to's place in this list)
4. `places::app_of` (backend), the shared fixture `session-apps.json` (new cases: a profile's conversation resumed in a terminal, ended and running), `appKeyOf` (UI) and the D-102 test SHALL change together. The presence check (`scripts/qa/presence_sessions.py`) SHALL follow the same rule. Before building, a D-number SHALL be recorded amending ADR-0032's amendments 6 (who started an ended session decides its App) and 10 ("the ended rule is unchanged"), which this changes; `selftest_046` in `presence_sessions.py` and the `sessions/rows.rs` test "AI Juggler's own: its CLI App" assert the old rule and change with it. (rewritten 2026-11-28: ADR-0032 amendments 6 and 10 need that D-number first)
**Quality gates**: the fixture's cases pass in Rust and the UI; the presence check passes on a real Mac.
**Evidence/validation proof**: a fixture diff, plus a presence record showing such a conversation under the profile once ended.
**Handover note**: 0.4.6 keeps the documented rule. While such a conversation is open in the Claude app, the rail must show it open there; 0.4.6's rc2 checks that live on aij-test.

### AJ-E2114 Every page with a side column can hide or show it, remembered per page type; a narrow page collapses it instead of stacking it | Status: DONE (0.5.4, 2026-11-30: built to the approved mock with AJ-E3834; R1–R7 PASS by tests, the side-panels gallery and axe, `docs/qa/evidence/AJ-E2114/manifest.md`; the release walk re-checks it in the Dev app) | Priority P1 | Effort M | Depends: AJ-E2104
**Found:** the maintainer, 2026-11-28, on 0.5.2 Nightly, with Bot docked on a session's page: "it is pushing sidebar content below the main chat content when bot sidepanel is enabled… I remember asking at one point to be able to hide / show side panels on overview and other similar pages, or collapsing them." The hide/show request had no task, so it was lost; it's filed here (the 0.5.3 findings list, H17).
**UI**: yes
**Usability reasoning** (Opus, 2026-11-28, before the mock; re-checked against the mock and the built pages):
(1) **Who uses it, and what they expect.** Someone on a session's, App's, Account's, Project's or Pool's page who wants more room for the main content, or who works in a narrow window. They expect a familiar panel toggle in the page header, like an editor's sidebar.
(2) **What a newcomer sees.** A quiet toggle at the page header's end, its tooltip naming the panel and the shortcut ("Hide the side panel  ⌘⌥\"). Pressing it slides the side column to a slim edge holding the toggle; the content reflows to full width.
(3) **The value, in one place.** Room for the conversation or the page's main list, on demand, the same way on every page with a side column. One component, one setting per page type, no per-page variants.
(4) **When it's unavailable or empty.** A page with no side column has no toggle. Below a page's own width threshold, the side column starts collapsed (never stacked under the content), and the toggle opens it as an overlay.
(5) **System prompts.** None.
(6) **What could surprise.** A collapsed panel hiding a need. Its slim edge keeps the panel's highest attention mark (D-117) so nothing that needs you is hidden silently. Docking Bot alone never triggers the narrow layout (H17: layouts read the page's own width).
**Requirements**:
1. Page layouts respond to the main area's own width (CSS container queries on the page container), never the window's. Docking Bot doesn't trigger the narrow layout on its own (H17).
2. Below a page's container threshold, its side column turns into the collapsed panel of R3, never stacked under the main content.
3. Every page with a side column (Session › Overview, Home's right column, the App, Account and Project pages, and Pool if it has one) gets a quiet toggle in its page header that hides or shows the column. Collapsed: a slim edge with the toggle and the panel's highest attention mark; the content reflows to full width.
4. A keyboard shortcut (⌘⌥\ or the nearest free one, checked against the shortcut registry), listed in the keyboard help.
5. The state is remembered per page type, as a local setting (try/catch around storage; a blocked store means the default, shown).
6. Accessible: the toggle has `aria-expanded` and `aria-controls`, and focus stays on it after a press; Reduce Motion turns the slide off.
7. Tests: the container-query layouts at 1280 and 1440 with Bot docked and at 1024 without; the toggle's state per page type; the shortcut; the attention mark on the slim edge.
**Quality gates**: verify-static; vitest; the a11y gate; captures in both themes at 1024, 1280 and 1440, with Bot docked and not; an Opus design critique.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2114/manifest.md`.
**Handover note**: a mock of the toggle and the collapsed edge goes to the coordinating session for review before the build.
