# Changelog

All notable changes to AI Juggler will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

- **Reading a conversation with a huge line no longer hangs.** A line
  longer than 16 MB (a large tool output) left the reader going over the
  same 16 MB again and again, forever. Scheduled reports, the session
  page and Bot's look at a session's turns could stop for good on such a
  session. The reader now passes the line, counts it against its 48 MB
  limit, and finds the turns before it.
- **Searching a session whose last line is over 4 MB no longer runs
  forever.**

### Fixed (0.3.9)

- **A long conversation switches** (docs/releases/0.3.9.md): on
  2026-11-04 a switch of a Claude app conversation from one account to
  another stopped at "Something went wrong… Try again", every time. Its
  transcript was 798 MB, past the 512 MB a bundle could read into
  memory (`SESSION_FILE_MAX`); and once that was past, the after-launch
  check wanted the source byte-identical, while a conversation open in
  its app keeps writing at its end.
  - `BundleFile::on_disk`: a file the bundle can't hold travels as a
    frozen copy in the bundle's own scratch folder (`BundleScratch`, an
    APFS clone: no time, no space), removed with the bundle. `Carrier`
    keeps a bundle's whole in-memory part within `INLINE_MAX` (32 MB):
    the 1,719 small files of that conversation's folder held 460 MB, now
    68 MB at most.
  - Every check streams: hashes (`sha256_file`), the torn-tail check
    (`BundleFile::last_line_whole`, a window that grows for a very long
    last line), the compaction marker (`lines_with`), a collision's fork
    (`rewrite_lines_to`).
  - Codex rollouts too (one on this Mac is 7.6 GB, another 496 MB
    compressed): a compressed one is decompressed as a stream onto disk,
    bounded at 64 GB.
  - The after-launch check is a prefix check: the source still starts
    with exactly what was carried; anything earlier changed still stops
    it.
  - A switch never fills a disk: what it writes in full (a copy that
    can't be a clone, a fork, an unpacked rollout) checks for room
    first and every 64 MB as it goes (`ensure_room`, `RoomWriter`,
    `copy_file`), leaving `DISK_RESERVE` (4 GB) free; free space is read
    through `juggler_platform::room::free_space`, which a test can
    replace on its own thread. Tested on a mounted 64 MB disk image.
  - The switch screen says the disk space before it's confirmed
    (`switch_space_check`, `HandoverSupport::switch_room`: the carried
    files, sized as the bundle carries them, a fork or an unpacked
    rollout written in full): the size, what the copy takes, what's
    free, and when that's low or short what to do; Switch waits when
    it's short, with Check again.
  - Copy details writes the home folder as `~`, as a path and as
    Claude's folder name for it, and the screen shows what it copies.
  - The switch's steps reach the window as they happen
    (`pipeline::on_progress`, `switch://progress`): copying, checking,
    starting, confirming, with a bar and the seconds so far.
  - A failure says what happened (disk full, no permission, still
    writing, too large, gone, already there) instead of "Something went
    wrong"; Retry shows only when trying again can work
    (`SwitchFailure::retryable`, checked against the words for every
    failure); **Copy details** copies the words, the program's own
    detail (`ErrorWire::detail`) and the time, for a bug report.
  - Tested at the real size: `switch_real_size` in juggler-adapters (the
    pipeline) and juggler-app (the switch command), opt-in: an 800 MB
    transcript, 1,719 folder files and 904 file-history files, written to
    while it switches, in about 5 s on a quiet Mac (14 to 28 s with the
    Mac under heavy load from other work), at most 75 MB of memory; and
    a 7.8 GB one in 30 s.

- **A session started from another sits under it in Open now**
  (docs/releases/0.3.9.md): the maintainer's walk of 2026-11-04 found
  Claude app side sessions drawn as siblings of the session that started
  them. The adapter already read the app's `spawnedFrom` and the scan
  linked it (`started_links`), but only the session page's "Started from
  here" list used it. `ConversationInfo::started_from` now carries it,
  `RailItem::parentKey` takes it, and `rail-tree`'s `nestRows` draws each
  group's rows depth-first under their parent (up to 3 levels in; a row
  whose parent isn't shown keeps its own place). The row's name says
  what it was started from.

### Fixed (0.3.8)

- **An app or profile that lost its window when macOS restarted its
  display** (docs/releases/0.3.8.md): after the window server's watchdog
  restart of 2026-11-04, five Claude profiles ran on with no window and
  no place in the apps macOS knows, and Open could only say "isn't open
  now".
  - `juggler_platform::apps::detached`: not registered
    (`NSRunningApplication` by pid) **and** started before this login
    session (the user's `loginwindow`); either unreadable means not lost.
    `apps::quit` sends SIGTERM.
  - Open and Go to it answer `reached: "lost"` with the place's id
    (`GoToOutcomeInfo::place_id`); the window's toast asks "Restart it?"
    (`showGoTo`), and `places_restart` quits the process, waits up to
    10 s, then starts it as it ran (`start::start`, its tool folder),
    never beside one that won't quit and never one that has its window.
  - Keep alive counts a lost instance as down, under its limits (3 in 10
    minutes, never locked, settling or quitting), and holds while a
    session in it is working; the notice says it was restarted.
  - A switch to Desktop refuses a lost profile instead of sending it the
    session (`handoff::Running::lost`); Settings and Home say "Lost its
    window" (`KnownPlaceInfo::lost`).
- **A call copied into another account outside AI Juggler counts once**
  (docs/releases/0.3.8.md): a conversation copied into a second account
  with no switch recorded (a Dev build's switch, a folder copied by hand,
  another Mac) counted under both, since P19's `drop_carried` only knows
  AI Juggler's switches. On the maintainer's Mac: 264 calls (726K new
  tokens) in 27 sessions.
  - The keeper rule (`Span::rank`) now runs over every account's holders
    (`usage_holders` by key, new index): the original keeps the shared
    history, the copy its own new messages; the one row moves to the
    keeper's account with its detail (`Rows::give`), and rows two accounts
    stored before are merged into it.
  - Codex's accounts keep no holders (their keys name the thread): a
    copied rollout's calls stay with the account that stored them first.
  - `REREAD_VERSION` 8: standings counted afresh
    (`UsageRepo::forget_standings`), then `UsageRepo::settle_copies` for
    copies whose files are gone. P19 is unchanged.

### Fixed (0.3.7)

- **Usage numbers, after the usage audit** (docs/releases/0.3.7.md,
  docs/research/model-pricing.md):
  - each call's detail beyond its classes is read and kept in the derived
    `usage_detail` table (outside the numbered schema; `REREAD_VERSION`
    7 reads history again): Claude's 1-hour cache writes, the prompt's
    size, speed and inference place, and a Codex thread's kind and
    conversation (`session_meta.source`, `session_id`);
  - every call is priced when it is stored (`PricingCatalog::price_event`:
    long-context, fast-mode and 1-hour rates, US-only 1.1×; seed v4 adds
    Claude Haiku 5.5) and its cost kept with the prices' version; a new
    table or a user override re-prices in batches (`UsageRepo::reprice`);
    summaries add the stored costs (`GroupCost`);
  - "tokens" everywhere are new tokens (`fold::io`, `newTokens`: input,
    cache writes, output and reasoning; cache reads apart), and a Codex
    review's or subagent's thread counts under its conversation
    (`HourRow::conversation`);
  - a limit's percentage is the vendor's reading, verbatim; the
    projection since is `WindowReading::projected`, shown apart as an
    estimate.

### Added (0.3.5)

- **Switch to Desktop or CLI** (docs/releases/0.3.5.md): the preflight's
  `destinations` (the target account's app profile, the usual choice);
  `switch_execute`'s `destination`; Desktop installs as before, then
  `places::handoff` sends `claude://resume?session=` to that profile's
  own process (`apps::send_link`, an Apple event to one pid) and waits
  for its `local_<id>.json`. The switch screen asks where, simple first.

### Fixed (0.3.5)

- **A profile starts on its tool folder** (`HostApp::folder_env`,
  `open --env CLAUDE_CONFIG_DIR=`): Open, Keep alive and the hand-off.
- **The conversation feed** (ADR-0024, docs/releases/0.3.5.md): a page
  follows a conversation (`conversations_follow`, a Channel of deltas
  under stable `generation:offset` turn ids) instead of re-reading a
  2 MiB tail every 4 s; turns append, earlier pages come on scroll
  (`conversations_earlier`), the scroll stays put.
- **Claude turns as the Claude app draws them**: every text in full and
  each run of calls one titled fold (`claude_folds`, `claude_tool_words`:
  the app's own words, never a raw tool name); a mid-turn message splits
  the turn. Codex keeps its "Worked for" row.
- **Desktop profiles named by their folder** (`ConversationInfo.started_in`
  from `entrypoint` / `originator`): a Claude app session never seen open
  belongs to that profile, never to a CLI app; the first scan waits for
  the profile folders once.
- **A Claude app profile is a switch target again**
  (`NotReady::FirstRun`, `complete_first_run`): the switch sets Claude
  Code's `hasCompletedOnboarding` in that profile as it switches.
- **The Overview's column is a tree** (This session, Subagents running,
  Sessions it started, Finished subagents) and keeps its height on a
  narrow page.

### Added (0.3.4)

- **The Overview's switcher** (docs/releases/0.3.4.md): beside a session's
  conversation, its running subagents, the sessions it started
  (`conversations_started`, from the Claude app's `spawnedFrom`) and the
  ended ones, each one click to its conversation in place; the own pane is
  never unmounted (a terminal never rebuilt).
- **Inactive apps in the rail** (D-64, docs/releases/0.3.4.md): grouped by
  App, an open app's sessions that aren't open sit under it behind "Last
  3 inactive" (a desktop app's from `KnownPlaceInfo.recent`); after Open
  now, "Inactive apps" lists every remembered desktop app and every CLI
  app with recent sessions and nothing open, with Start, Bring forward or
  New session (`aij:new-session { accountId }`), Keep alive in its menu.
  Home gives every remembered closed app a Start tile. A CLI app's header
  menu has New session.

### Changed (0.3.4)

- **Switch targets prefer the session's own tool** among those with room
  (`rankByRoom`'s `preferred`).
- **"Also:"** no longer lists inactive sessions grouped by App; Home says
  "n inactive sessions".

- **Page switching** (lib/shared-read, lib/scroll-memory): kept answers
  painted first and read again behind, scroll kept per page and tab,
  lazy screens rendered at once once loaded, hidden tabs read when shown;
  layout shift over 22 switches 0.24 → 0.009.
- **A conversation shows like the tools' own windows**
  (docs/releases/0.3.4.md, docs/research/native-conversation-display.md):
  a finished turn's work (its notes and steps) folds into one row
  ("Worked for 4 min · Ran 3 commands · 2 notes") before its reply; the
  latest turn of a working session shows open; the question card reads
  only the reply; a conversation sits on a near-black, neutral `.reading`
  surface in the dark theme.

### Fixed (0.3.4)

- **A switch target the switch would refuse is held back**:
  `switch_targets` runs the target tool's launch check
  (`handover::access::launch_blocker`) and sets `filtered_reason` and
  `setup_needed`; the words say a Claude app session doesn't do the
  terminal Claude Code's first run (and a sign-in change asks again), and
  an unparsable settings file says so instead.
- **The shell no longer scrolls under a long rail**: screen-reader names
  in rail rows and headers are positioned by their own buttons.
- **The Subagents tab**: opens on Running only when something runs (chosen
  each time it's shown, AJ-E2810 req 2); the summary names stopped and
  "with no recorded end" beside failed; "No type recorded" can be picked;
  another app's session page gets D-48's subagents line.

### Added (0.3.3)

- **Open starts an app or profile that isn't running; Keep alive per app
  and profile** (D-63, SPEC §1 amendment 3, docs/releases/0.3.3.md): AI
  Juggler remembers the desktop apps and profiles it sees running
  (`features::places`, at most 32); Start and Open in Settings › Desktop
  apps, Home's tiles and an ended session's "Open in {app}" (Codex at the
  thread by its link); Keep alive starts one again when it stops, behind
  the app in front, never while locked, settling, or quitting, at most 3
  times in 10 minutes, paused by a stop in AI Juggler; every start checks
  the bundle and that no other user can change it; the record is reserved
  from the window's setting writer.

### Fixed (0.3.3)

- `worktree_isolation` waits out the 2-second git status cache instead of
  racing it (a CI flake on #201).
- The pools access test waits for the panel to finish saving before it
  clicks Revoke (a CI flake on #202).
- The Needs you count test waits for the counts to meet at their full
  value, not the moment they agree at 1 while the preview still loads.
- A lab test's profiles and a design mock use neutral names ("Lab A",
  "Lab B", "work-b"); evidence of past runs keeps what those runs printed.

### Fixed (0.3.2)

- **The maintainer's 0.3.0 findings, batched** (docs/releases/0.3.2.md):
  credits running out mid-window, and a reading's age; one banner and
  "N more"; close and snooze in the same frame (backend call timing in
  Report a problem); "Continue on another account…" opens a dialog for
  every kind of session; "Remind me at <time>" replaces "Queue for the
  reset" and opens the session when due; a switch checks access and the
  target's setup before anything changes, names the copied folder as
  Claude Code does, watches that the conversation arrived and says where
  it continues; the terminal draws block characters (WebGL); Processes
  folds app and session rows at once; no web-view menu (Reload); group
  headers get their own menu; the top bar stays one row (This Mac's words
  shorten first; a broom and count on a narrow bar); the re-render's
  findings (rail age whole or not at all, menus fit their labels, the
  identity line wraps, crash report lines wrap, the port warning's
  background, skeletons on the grey page, "Close the The…"); the second
  look's: Processes fits at 1024 (Age and the CPU line give way first),
  the terminal's margin is dark, rail times stay whole, Home's first need
  wraps to two lines, commands wrap between words, the shortcut sheet
  says More below, darker light-theme placeholders.

### Changed (0.3.2)

- **A colour hierarchy in both themes** (D-62 decision 23): surfaces a
  step apart, an ink-2 level for sentences, labels dimmer than values,
  one primary fill, dialogs included; every level AA on every surface
  (the dark accent is #8787f6 for it).
- **Pickers: suggested, then All** (QUALITY.md "Finding things"): groups
  on long lists, search from 9, empty last, All pinned.

### Added

- **One local cache, sized by your Mac** (0.3, ADR-0023): what AI Juggler
  keeps to be quick (subagent lists, app icons, the search index) is one
  system. Each entry carries its format, the settings that shaped it and
  its source, and is dropped and rebuilt when any of them changes;
  turning Last messages off drops the cached subagent prompts and results
  at once. Its limit is 2 % of the free disk between 64 MB and 2 GB (or a
  fixed 250 MB, 1 GB or 4 GB); on a nearly full disk it trims to 64 MB and
  writes nothing new; on an 8 GB Mac it keeps less in memory. A cheap
  background pass trims the least recently used first. Settings › Advanced
  › Local cache shows each cache's size, clears it (saying what gets
  slower) and turns it off; nothing in it is ever sent, and its files are
  yours only (the app icons' were readable by other users of the Mac).
- **Subagents: what's running, what failed, what it cost** (0.3): a
  session's Subagents tab opens with a line like "437 subagents · 3
  running · 2 failed · 41% of this session's tokens" (the counts are one
  click to their view), then Running · Needs attention · All (it opens
  on Running when anything runs), a search over each one's task, prompt,
  result and files (`type:` and `file:` narrow it), a type and an order
  (newest, most tokens, longest). They're grouped under the message you
  sent that started them, older groups folded, with tree lines showing
  which subagent started which; a parent's tokens include its children's.
  Click one for its own page: the task it was given, its result (or why
  it failed, in one line), its work (tool calls, lines changed, files),
  its usage with an estimated cost and its share of the session, the
  processes it probably started (one click selects it in the Processes
  tab), and how to stop it in Claude Code (/tasks, select it, press x).
  Esc goes back to where you were. The Usage tab says how much the
  subagents used ("see which ›"), and a process a subagent probably
  started says so on its row. Tokens per subagent are part of the
  session's total for Claude Code and its own thread's for Codex; a tool
  that doesn't record a part says "Not recorded by …". A long session
  opens at once: AI Juggler keeps a small index of its subagents and
  reads only what grew (a 437-subagent session reopens in tens of
  milliseconds instead of re-reading its transcripts). A project's
  subagents can be shown the same way across its sessions.
- **Projects, Pools and Tasks in the header** (0.3): the header is now
  Home · Projects · Pools · Tasks · Accounts · Usage · History, and the
  lit tab is the page's title (the separate title is gone, so the header
  no longer wraps at 1280 px). ⌘⇧P, ⌘⇧O and ⌘⇧T open them; ⌘K finds them.
  **Projects** lists every project, the most recently worked first, with
  what needs you there, its sessions working and open, its open tasks
  (ready, in review) and this week's tokens; search by name or folder,
  New project on the title. **Tasks** shows every pool's tasks at once,
  as a Board (Ready · In progress · In review · Blocked) or the Plan
  (each pool's epics, stories and tasks), filtered by project, pool and
  who has it; a task opens beside the board with its own actions
  (Approve, Send back…, Free it, Cancel task, Start a session for it…).
  Agents still write the tasks; a task in review stays in Needs you too.
- **A project's page has everything about it** (0.3): Overview · Sessions ·
  Tasks · Pool · Subagents · Usage · History. Overview opens with open
  sessions and their apps, open tasks, this week's tokens and the
  accounts used; Tasks is the project's pool's plan and tasks; Pool sums
  its pool up (who's in it, their states, what waits on you) with **Open
  the pool ›**; History is the project's past sessions. Its crumb reads
  Projects › its name, and what needs you there shows beside its name.
- **Every door obvious** (0.3): a session in a pool shows the pool as a
  chip in its header that opens the pool's page; the tool's chip moved
  there from the top bar.
- **Pools, one live canvas** (0.3): the Pools screen shows
  every pool as a card — its members in small where they sit, the lead
  and anything waiting on you in colour, "6 members · 1 needs you · 2
  tasks moving" — and New pool. A pool's page is now its canvas: each
  session a node (its tool, account, state, the task it holds, the lead
  marked), messages and task hand-offs between them as arrows that light
  up as they happen, an agent's ask answered right on its node (Allow
  once, Always allow in this pool, Deny), a waiting message's Deliver and
  a paused chain's Let it continue on its arrow. Drag a session in from
  the side, drag a node where you like (kept per pool; Tidy up lays it
  out again, with Undo), drag one out or press Delete to take it out
  (Undo puts it back); ⋯ or a right-click makes it the lead, opens or
  stops it. The panel on the right follows what you select — the pool's
  settings, a member's asks, tasks, conversations and usage, or the
  conversation between two — and shows the pool's live activity
  otherwise. Tasks and Messages open over the canvas; List shows the same
  as rows for the keyboard and screen readers. Rename the pool and change
  what agents may do in its header. Links from Needs you still land on
  the pool's Messages or Tasks. Going back to 0.2 after this needs the
  copy 0.3 keeps of your data (Settings › About & updates).
- **Group the session list with one click** (0.3): under the search, a
  switch — App · Project · Account, and Pool once you've made a pool of
  your own (a project's own pool doesn't count). Your choice is kept on
  this Mac. The arrow keys move it; screen readers hear "Group sessions
  by".
- **What the other tool was told** (0.3): after a switch to another tool
  (say Claude Code to Codex), the done screen says in one line what was
  hidden from it and what was left out ("Hidden from Codex: 2 API keys ·
  Left out: 12 earlier turns, 1 note") and offers **Open the handover**:
  the handover, read-only, with the same rows as Start from a saved
  handover… (where it came from, what it carries and doesn't, what was
  withheld, and the handover itself). The switch's arrow in the Switch
  Graph opens the same. A switch on the same tool copies the whole
  session and writes no handover, so nothing shows there. Keys you chose
  to send as they were are said so, never called hidden. Only kinds and
  counts are kept, never a key itself.
- **Save handover…** on a session's page (0.3), beside Continue on
  another account: it saves the session's handover with keys and
  passwords handled as you chose, then says where it went and what was
  hidden, with **Open the handover** and **Reveal in Finder**. Save
  handover… in the Switch Graph ends the same way.
- **"Has room again" offers Switch back** (0.3): when an account you
  moved work away from has room again, its notice names that work
  ("“fix-auth-tests” can switch back to it") and its Switch back… opens the
  switch back for it — the plan first; nothing runs until you choose. With
  several, it names the newest and how many more; each keeps its own
  switch-back card on its page.
- **Notifications in one place** (0.2): a bell at the top right with one
  count — the same number as Needs you on Home, the Dock icon and a new
  menu-bar item. Click it (or press ⌥⌘N) for the notification centre:
  **Needs action** (your Needs you list) and **Earlier** (an account with
  room again, a finished session, a crash restarted, an update; 30 days).
  Each item offers its action, and ⋯ snoozes it or mutes its project or
  kind — muted things stop interrupting but are still counted; a snoozed
  one leaves the Needs you count until its snooze ends, then comes back by
  itself. Needs you is worked out by AI Juggler's service, so the badge
  and the menu-bar item stay right with the window closed.
  Nothing acts by itself. The menu-bar item lists what needs you and
  what's open, with Open AI Juggler and New session….
- **Banners in plain words**: an account almost out of room says how much
  is left, when it resets and how many sessions use it, with a meter,
  Hand over…, Queue for the reset and Snooze 1 h (no more "five_hour" or
  "(Measured)"). When AI Juggler's own service stops answering, the window
  keeps the last state it knew, says since when, and offers Retry.
- **Toasts** sit at the bottom right for six seconds with a bar for the
  time left; hovering pauses them; errors stay until you close them, with
  Retry where there is one.
- **Your menu** behind the avatar: Settings (⌘, as before), This Mac,
  Processes, your other Macs, Privacy, Appearance, keyboard shortcuts,
  help, Report a problem… and About and updates. The header keeps Home ·
  Accounts · Usage · History. Without a Figurehead account it shows your
  name from this Mac and one quiet "Connect a Figurehead account
  (optional)".
- macOS notifications can now also tell you when an account is almost
  out of room, has room again, or a crashed session was restarted (each
  off until you turn it on).

- **Pools** (0.2): group sessions that work together, name the group and
  say who leads. A session's menu has **Move to pool…**; once you've made
  a pool the list can group by pool and Filters and Home can show one
  pool. Each project has its own pool too, holding all its sessions on
  any account, so agent access can differ from project to project. A pool's page shows what each
  member is working on: its state, the step it says it's on (marked as its
  own words), the files it changed most recently, and "Unavailable" with
  the reason where AI Juggler doesn't know. Putting a session in a pool
  never starts, stops or types into it.
- **Agent access** per pool (Read, Work together, Full or Custom), set by
  you on the pool's page or in Settings › Agent access, with the "always
  allow" rules you made, each taken back with a click, a hop limit for
  messages put into sessions, and a stop for all of them. Agents can't
  reach pools yet; this is ready for when they can.
- **Tasks** (0.2): each pool keeps its work as tasks, ready work first,
  with epics and stories in its **Plan**. Agents in the pool add tasks,
  take a ready one (only one session gets it), say where it is and give it
  back with a note; a change above what the pool allows waits for your OK
  in Needs you. The agents write the tasks; you see and track them, and
  steer them by talking to the agents. On a task you can **Approve** or
  **Send back…** one in review (your note reaches the agent as your
  message), **Free it** when its agent's session has ended, or **Cancel
  task**. Only you start sessions: **Start a session for it…** on a
  task, on the launch settings you pick; an agent can only ask. A switch
  keeps the task, and a task can link the GitHub or Linear issue it comes
  from (its title looked up with your own `gh`, when you click).
- **Running subagents on every row** (0.2): with Sub-agents on in the
  rail's View, a session's row says how many subagents it runs now ("+2
  agents"), for Claude Code, Codex, OpenCode, Grok Build and Kimi Code
  alike, and for sessions other apps run (a CLI in a terminal, Codex in
  ChatGPT) as well as AI Juggler's own. The count is read from the same
  records as the session's Subagents tab, and shows only once read.
- **A switch offers this project's notes** (D-51, the maintainer's ruling
  of 2026-10-28): the notes Claude Code keeps for itself about a project
  didn't travel, so the other account forgot what the first had learned.
  When it lacks some, the switch now asks "Work Max's notes for this
  project (3) aren't on Personal: copy them?", unticked. Ticked, the
  missing notes are copied as private files and listed in its index, a
  note it has with other words is kept as it is (and the switch says so),
  and **Undo** takes out what was copied. A switch to a tool that keeps no
  notes (Codex) asks instead "Work Max's notes for this project (2):
  include them in the handover?", unticked; ticked, their text is quoted
  in the handover the new session reads first. A note that looks like it
  holds a key or password is left out, and the switch says which.
  Unticked, What's carried says they stay with their own account.
- **A switch is a line in a task's history**: when a session holding a
  task is continued on another account or tool, the task's history says
  "Planner continued on Personal (from Work Max)", its Sessions list the
  new session, and How this work travelled shows the task under both
  (the 2026-10-28 tasks lab, step 6).

### Changed

- **The 0.3 screenshot review's follow-ups** (0.3): a pool's canvas reads
  at any zoom — below 100 % each member keeps its place but draws its
  name and state at full size (12 px and up), its waiting count is a
  badge that opens what it asks with Allow once · Deny in place, and a
  message waiting on an edge is a small badge ("1 waiting", "Paused")
  that opens Deliver or Let it continue; full cards from 100 %. A window
  under 1100 px opens a pool as its List until you choose (kept per
  pool). A session's header has two chips, its state and an **Account**
  menu (the account, profile and folder, and Open the profile's page);
  where it runs moved onto the facts line. **⌘⇧Y** opens History (D-54
  had said ⌘⇧H, which is Continue on another account), and every header
  tab's tooltip names its key. The list's top is a shorter stack, and the
  View's lines are one height, a hint on its label's line. History's
  picker, open, is in the gallery; every gallery family has a design
  critique beside its captures, checked by `scripts/critique_check.py`
  in `just evidence` (AJ-E2814).
- **The View menu, redone** (0.3): ⇧V or the View button opens a real
  menu — "View" on top with **Reset** (only once something changed; your
  grouping stays), then **Show** lines with an icon, what each one is
  beside it and a ✓ (Inactive, Quiet ones, Ended today, Background runs,
  Subagents, Other Macs, Archived), then **Only** lines showing their
  value that open a list with a ✓ (App, Profile, Account, Project). Group
  by moved to the list's own switch.
- **One look for every choice** (0.3): checkboxes and radio buttons are
  drawn the same everywhere, in the app's colour, with a clear focus ring
  and a greyed state that says why; every drop-down (How it runs, History's
  filters, Open projects in, launch settings, pools, messages, tasks,
  accounts, Processes' filters) is the app's own picker with a ✓ on the
  chosen line instead of the system's. Settings › General's theme,
  density and order are rows of equal cards; the stop sheet's What to
  stop says what each choice does under it.
- **Menus from a button hang from it** (0.3): a page's ⋯ menu, a picker and
  the View open under their button (or above it, near the bottom of the
  window), never over it, and keep clear of the window's edge.
- **New session** (0.3): why the suggested account is the one is a badge
  beside its name; Customise and Expert setup… open with chevrons; the
  footer has Close and **Launch on** the picked account.
- **The limit dialog** (0.3) closes with × like every other dialog, and
  "You can switch back after the reset" sits in the Wait card it belongs
  to. The switch dialogs say **Cancel** (Escape still cancels), and their
  Details, "What does this mean?" and Settings › Sessions' Terminal fold
  with the app's chevron instead of the browser's triangle.
- **Processes** (0.3): a process's second line says what started it first
  ("Started by Bash: npm run dev") and the guess at its role last, so a
  narrow column cuts the guess, not the news.
- **The stop sheet says what it checked in one line** (0.3): "Checked: the
  process AI Juggler started (same start time and program) · its session
  has ended · stopping frees :5173". The command, program, folder and
  ports are behind **Details**. Its words are the app's: **Stop vite?**,
  **Stopped**, "Stopped when asked", "Needed a force stop", "Had already
  ended" (no more "Terminate PID", "SIGKILL" or "TERM was sent"), and the
  report ends with **Saved in Cleanup history**, a link to it.
- **Stop on another Mac waits 5 s with Undo**, as a Stop on this Mac does.
- **⌘N opens New session** (D-50, the maintainer's ruling of 2026-10-28,
  as the screen spec says); **New project** is ⌘⇧N, and the notification
  centre moved to ⌥⌘N to make room. The shortcuts list (?), ⌘K and the
  bell's tooltip say the new keys.
- Words shared by every system say **this computer**, not "this Mac"
  (0.2, ahead of Windows and Linux): the switch's blockers ("Studio lets
  this computer view only", "This computer's Claude Code version couldn't
  be read"), Fleet's refusals ("Link is off on this computer — nothing
  was sent."), first run, Usage, Processes, backups, privacy and crash
  reports, and Settings' "Tools on this computer". The This Mac page, My
  Macs and Fleet's own pages keep their names.
- A switch that didn't complete says each thing once (0.2): a short
  title, then what happened and what to do next, instead of the same
  "nothing changed" told twice; returning to the original does the same.
- A switch to or from another computer that didn't complete says each
  thing once too (0.2): what happened and one next step, naming the
  other computer ("Studio is offline, so nothing was sent. Check that
  Studio is on with AI Juggler open, then try again."), instead of the
  other computer's words from its own side followed by "Nothing was
  changed … on this Mac".
- The switch dialog (0.1.9): Cancel and a close button on every step, a
  fixed header and footer so the buttons always show, a readable confirm
  step ("Ready to switch to…", up to three lines, Details), and plain
  words for every failure with Retry. Compaction and "not the usual
  account" are no longer warnings or door conditions (D-03 amended); the
  keys question is asked only when another tool, another Mac or a saved
  handover will read the conversation. Missing items say whether they
  block, with steps to turn them on or to give a server its own token.
- Plain words everywhere (0.1.9, D-25): one central mapping turns errors
  into sentences; the technical text goes to errors.log (keys stripped,
  owner-only), which Export diagnostics includes. Quota alerts, tool
  names, statuses and detector names read in words.
- The session History tab, the go-to hotkey bringing AI Juggler forward,
  Compact density on the rail, a folder dropped on New session, and an
  optional Figurehead step at the end of first run (0.1.9, D-46).

- Switching from any session (0.1.8): a session another app runs (the
  Claude app, Codex in ChatGPT, a CLI in a terminal) offers every
  signed-in profile of every tool, and one click opens the switch screen
  while it is still open in its app. The switch only reads it; it stays
  open there, untouched, and continues as a new session in AI Juggler.
- Claude's model weeks (0.1.8): a weekly limit on one model ("This week ·
  Fable only") is shown and never read as "no weekly limit"; it doesn't
  count toward an account's % left.
- This Mac groups each tool's desktop app from its adapter (0.1.8): Codex
  in ChatGPT.app is "ChatGPT (Codex)"; a native-installer `claude` in a
  terminal is listed.
- Prices and details (0.1.8) leads with the totals, names sessions by
  title and project, folds a session's models on one day into one row and
  fits without sideways scroll; gpt-6.1-terra is priced.
- Sizes (0.1.8): files and disks in decimal units as Finder counts them,
  memory in 1,024-based units as macOS does, one rule for the UI and the
  backend.

- Apps show their own icons (0.1.6, D-38): the rail's rows and place
  headers, Home's apps and Needs you, History, a project's sessions and
  the palette show each app's icon as it is installed on your Mac (the
  Claude app, ChatGPT, Terminal, an editor, AI Juggler), read from the
  app at run time and kept in AI Juggler's own folder until the app
  changes. Nothing is sent anywhere, and no app's icon is in AI Juggler's
  repository. An app that isn't installed shows a clean letter mark. The
  profile is a dot beside the icon or at its corner, never over it. A
  Codex session started from Claude Code inside the Claude app now shows
  in that app's place, not under a place named after Claude Code.
- Switching to another tool (Claude Code ↔ Codex) hands over through a
  file: AI Juggler writes the handover (the conversation, redacted; what
  each tool call did; where the work stands) in its own folder, readable
  by you only, and the new session starts by reading it. The conversation
  no longer travels on the command line, so more of it fits (96 KB on
  every system, up from 24 KB on Windows); older turns that still don't
  fit are listed by what was asked in them, and the project's rules files
  are named so the other tool follows them too.
- Opening AI Juggler while it is already open brings the open one
  forward without touching its data first (it used to open the data,
  run its upgrades and recovery, and only then hand over).
- Updates (beta): a failed update says why in plain words — no
  connection, a download that didn't pass the signature check, one signed
  for another version, the backup — with the technical reason behind
  Details and **Try again**; the running version is never touched.
  **Restart to update** (Settings and a prompt on Home) appears only when
  no session is running, no switch is in flight and no bring-in is under
  way, and Settings says what it is waiting for; nothing restarts by
  itself. Every update prompt carries the channel's label (**Beta**).
  Review on the update notice opens Settings on the update itself.
- Going back to an earlier version works: before AI Juggler upgrades its
  database it keeps a copy of it (the two newest are kept), and Settings ›
  About & updates › **Go back to an earlier version** puts that copy back
  — after saying what changed since won't be in it — keeps today's data
  beside it, and quits so the earlier version can be installed. An older
  AI Juggler that opens newer data now says so in a window (on every
  desktop platform) and offers the copy or the pre-update backup, instead
  of quitting at launch without a word; it waits while another AI Juggler
  has the data open. A release whose database changes can't ship without a downgrade
  note in its release notes.
- The session, account, project and tool views say what they show in
  plain words: no task codes ("lands with AJ-E606+"), no "No data"
  placeholders, tools by name ("Claude Code") and states in the rail's
  words. Actions that don't work yet aren't shown; ones that don't apply
  right now stay greyed with the reason. The tool chip in a session's or
  an account's header opens the tool's own view: what's installed and its
  accounts' quota. An account's history says how long ago each session
  started (it said "now ago"), in days once it's more than two. A quota
  with no reading says "Not measured yet" everywhere, as Accounts does.
- Plain words everywhere: a quota reads "measured", "worked out" or
  "estimate" (never "MEAS"/"COMP"/"EST"), token counts say "tokens", and
  switching says what carries ("Full story, fresh start", "Same
  conversation, new account", "Switched back") instead of "F1",
  "transplant" or "switch-back ↺". A switch is "proven" or "not proven
  yet", and Accounts › "Which switches between accounts are proven"
  explains each one with "automatic tests" and "tried by hand". Sessions
  still running after a restart are "picked up after restart" (not
  "re-adopted"). The launch settings each account starts with are
  "Default" everywhere, also in a project's actions and New session.
  New session's footer speaks only when a folder is picked. A lint keeps
  developer words off the screen.
- Home and Accounts never recommend an account that's low for new work.
  When only a low one is measured, they say AI Juggler can't tell which
  account has room (Home used to say both "start new work on another
  account" and "Best for new work" for the same account at 6% left).
- On a large setup, sessions running outside AI Juggler show as running
  within seconds of the first launch: the newest files are read first,
  and what's live is worked out as the first pass goes, not only at its
  end (it took minutes).
- Opening AI Juggler right after it was force-quit (or crashed) starts
  it, instead of saying another one "is already open and isn't
  answering" when none was. When one really is open and stuck, the
  message offers **Try again**, and **Quit** quits. On macOS the message
  is AI Juggler's own window, so it never stays on screen after AI
  Juggler is gone.
- At a start, the conversation list and the projects no longer wait on
  the usage history being written: it's written in small steps, and the
  first read of your conversations runs once, not three times at once.
  Large conversation files are listed from their start and end first,
  so your conversations and running sessions show within seconds even
  with gigabytes of history; their token counts follow.
- Home never says "All clear" while an account has run out; it says so.
- History lists every session that has ended, including the ones you
  ran outside AI Juggler, each by what it was about (its title or first
  question), with its tool, project and account, and opens its page.
  Replay, Archive and Delete are in the row's ⋯ menu (and on
  right-click). Sessions everywhere are named by what they were about
  when you haven't named them.
- **Claude: measure limits for sessions started elsewhere (opt-in).** On
  an account used where it is, AI Juggler can add its capture to the
  account's status line, so sessions you start in the Claude app or a
  terminal report their limits too. It's off until you turn it on, after
  you see the exact one-line change. Your own status line keeps showing,
  nothing else in the file changes, and turning it off puts the file
  back as it was.
- A finished session's row no longer shows its account's "% left";
  only a running one does, once the account runs low.
- This Mac no longer lists a session as "under 1 MB": that was a session
  whose process had already exited, so nothing was measured. Such a
  session isn't listed, and its view shows its memory as unknown.
- New session opens without waiting: its launch settings and ranking
  load off the app's main thread, and it reuses the sessions the app
  already has. Its account lines say what Home says (an account with no
  reading of its own shows its latest session's), and Customise keeps
  keyboard focus, so Esc still closes it.
- On Home, J/K keep working after you mark a session reviewed or resume
  it, and A works from a row's own Mark reviewed button. Handed-over
  sessions no longer show under "Pick up where you left off". Home's
  header has the legend "?" too. "Find my accounts" on Home and Usage
  asks which tool when more than one is installed, like Accounts does.
  The tool choice keeps keyboard focus where you put it.
- Settings › Cleanup has the "Pause automatic cleanup" switch too. In
  Cleanup, keyboard focus stays on the ⋯ button after you pause, resume
  or press Escape. In a narrow window, ⌘B and the density shortcut only
  open or close the list for now; they never change your setting.
- Adding an account is short: name it and sign in, or pick a folder,
  see what's in it (size, sign-in, a too-large history offers settings
  only) and bring it in as a copy. First run, Accounts › Add account and
  New project's "Add an account" all use these steps; the old setup
  wizard is gone. Add account asks which tool only when more than one is
  installed, so the separate "Add Provider" button is gone too.
- Bringing in your Claude setups now **uses them where they are** by
  default: your Claude app and AI Juggler share one sign-in, one history
  and one set of settings, and AI Juggler doesn't change your files.
  Signed-in setups stay signed in. **Make separate copies** is right
  next to it if you want an isolated sandbox. Each account in Accounts
  says which it is.
- When some setups come in and some don't, you choose: **Continue** with
  the ones that came in, **Try again** for the others, or — for a copy
  that failed — **Use it where it is instead**. Close or Esc while
  bringing them in means **Stop**: the one in progress finishes and the
  rest wait.
- An account you brought in as a copy can switch to the folder it came
  from: **Use the original instead** on its card in Accounts. It then
  shares that folder's sign-in and history; the copy stays on disk.
- Cleanup says what it is in one line instead of "Tier 0 observe ·
  verified manual kills". Pause automatic cleanup and Cleanup settings
  sit behind ⋯, and Resume is on the "paused" banner. The machine filter
  only appears once another Mac is paired. Groups name the tool ("Claude
  Code"), and alerts point to "Cleanup".
- The app says **tool** where it said "Provider": History's search,
  Settings, pack secrets, the rail's filters, the session details and the
  backup's "not included" list.
- In a window narrower than 900 px, the rail folds to its icon column by
  itself and comes back when the window is wider. Your density setting
  doesn't change; ⌘B opens the list while the window is narrow.
- Home is also the morning triage. Sessions parked until a reset have
  their own section, with Resume once the reset is reached (they no
  longer read as "hit its limit"). "Pick up where you left off" lists
  what ended this week that you haven't marked reviewed. J/K or the
  arrows move between rows, Enter opens, A runs the row's action. Triage
  and Overview, which repeated Home, are gone from More.
- A calmer app, rebuilt around what you need first (decision D-25). The
  top bar is Home, Accounts, History and Settings; Usage, Fleet and
  Cleanup are under More, and Cleanup and Fleet show up by
  themselves when they have something for you. The rail is one list of
  your projects and their sessions: search, Needs you · Running · All,
  and the rest behind a Filters button that says when one is on. A row
  shows its state in words and adds a note only when it matters (low
  quota, parked, uncommitted files, a sign-in to check, a stale value).
- The app says **session** for what it used to call an Instance — in
  every screen, message and the guide (D-25). A session's conversation
  record is a "conversation". The code keeps its names.
- Home answers "what needs me?": sessions that need you, what's running,
  each account's runway, and where you left off.
- The session view opens on where the session runs (its branch or
  folder), its state, project, account and how long; Switch account… sits
  beside Stop, and the ranked list of accounts is one click (or ⌘⇧H)
  away instead of always open. Everything else is under Details. Announcements say what happened ("waiting for your reply"),
  not rule codes.
- Accounts shows each account's runway in words — the 5-hour window
  and the week, when each resets, and when this pace would run out — plus
  what runs on it and the best account for new work. Usage leads with the
  same runway and explains itself when nothing is set up yet.
- Add account finds what's already on this Mac and isn't in AI Juggler
  yet, the same way first run does, and goes straight to a fresh account
  when there's nothing new.
- When an account hits its limit, one decision: continue now on the best
  other account, park the session until the reset (it's offered back;
  nothing restarts on its own), or choose another.
- List density moved to Settings › Appearance, with each choice
  described.
- First run, when there are no accounts yet: what's already on this Mac
  (Claude Code in the terminal and the Claude desktop app's profiles),
  brought in as copies with one button; a sign-in list with "Sign in to
  all"; then the computer access this OS needs (macOS: Accessibility and
  Automation, Screen Recording), each with why, its live status and Allow.

- The project moved to its public home,
  [figurehead-ai/AI-juggler](https://github.com/figurehead-ai/AI-juggler),
  as a clean snapshot. Issue and PR numbers mentioned in earlier docs
  (`#8`, `#37`, …) refer to the pre-public development repository.
- Open-source setup: rewritten README, CONTRIBUTING (real dev setup and
  gates), SECURITY (private reporting, scope), new SUPPORT and
  GOVERNANCE, Dependabot, privacy reminders in the issue and PR templates.
- Dependencies brought current before launch: React 19, Vite 8 (Rolldown),
  TypeScript 7, Playwright 1.64.1, axe-core 4.14; in Rust, ed25519-dalek and
  x25519-dalek 3, chacha20poly1305 0.11, getrandom 0.4 and zstd 0.14 (keys,
  signatures and backup containers are byte-compatible: the known-answer
  tests pass unchanged).

### Fixed

- **An account on its credits isn't "out of room"** (0.3.2). A Codex
  account whose week was used up kept working on its pre-bought credits
  while AI Juggler said it had "run out of room · 0% of its weekly window
  left". Credits that cover (unlimited, or a balance above 0; "probably"
  when the tool doesn't say how many) are now their own room state: the
  notice says "Codex is using its credits" (under Earlier, not Needs you,
  with no empty meter, Continue on another account… still one click), the
  switch list, its confirm, New session's pick, the limit dialog, Home's
  Runway and the account card say "Using credits · 14,150 left" and that
  a session there goes on with its credits until the window resets. Such
  an account ranks after any with room in its window, before any truly
  out, and is never Suggested; with a balance of 0 nothing changes.

- **Deleting launch settings keeps their sessions** (0.3.1, D-60). One
  click on the bin deleted launch settings and every session made with
  them from History. Now it asks first; the settings stop starting
  sessions, the sessions they made stay in History, and while one of
  them is open the delete is refused, naming it.

- **Esc closes New session at once** (0.3.1). An Esc pressed right after
  ⌘N, before focus had moved into the sheet, did nothing; it closes the
  sheet wherever focus is now.

- **A wider stop checks every process before it stops it** (0.3): "Whole
  session tree" could stop a process whose number had been reused by
  another program since AI Juggler recorded it. Each process is now
  checked like the one you clicked (same start time, program and boot)
  and left alone if it isn't the same; the report says so ("1 process
  had already ended"). "This process and its helpers" stops only the
  helpers AI Juggler started: one it didn't start is listed as left
  running and never stopped.
- **The unsaved-work warning shows for a single process**: stopping an
  MCP server, a shell or a database warns that it may hold unsaved state
  even when it is alone in its group, which is always so for another
  app's leftover, and "Clean up what this session left" warns on each
  line.
- **Your Macs: "No access" can be chosen** in a paired Mac's Access sheet
  ("sees nothing of this computer and can't act here"); before, only View
  only and View + control were offered.
- **A paired Mac's processes say where to clean them**: Processes › Your
  other Macs, a link there, instead of a session's Processes tab, which
  has no Clean.
- **A saved handover is yours only** (0.3): its folder and files could be
  read by other users of the Mac; now only you can open them, like the
  rest of AI Juggler's data. Its Withheld line no longer counts keys you
  chose to keep as they were.
- **A session that hits its limit and stays open now says so** (0.3): a
  Claude Code session in a terminal shows its limit and keeps running, so
  AI Juggler only noticed once it ended. Now it reads the limit Claude
  Code records in the session itself: the session reads "Limit reached"
  at once, joins Needs you, and its page opens Continue on another
  account; Home's limit row, the limit dialog and Park work for it, and
  its terminal stays live. It clears when the session carries on or the
  limit resets; a warning that the limit is near never marks it, and a
  limit already in a resumed conversation never marks it again. A session
  without a terminal is marked by its tool's own word. Quitting the tool
  at its limit keeps it there, ready to continue elsewhere or be parked.
- **Going back names the newest version that reads your data**: "Go back
  to an earlier version" offered 0.1.0 (and 0.0.13) where 0.1.9 (and
  0.0.17) read the same data; schema 37 is now listed as 0.2.0's.
- **A session started from inside a Claude Code session no longer goes
  that session's way**: AI Juggler already dropped the parent session's
  markers, and now, when it sees them, also drops where that session
  sends its requests (`ANTHROPIC_BASE_URL`). A gateway you export in your
  own shell stays, and an account's or a profile's own endpoint is never
  touched.
- **The rail folded to icons** (⌘B, the 0.2 walk, F2) no longer says "All
  clear" while something needs you: it shows the same Needs you count as
  the bell (a sign-in or This Mac included; it opens Home), then every
  open session — yours and the ones other apps run — as its app's or
  tool's icon with its state's dot and a `!` when it needs you, in Open
  now's order. The logo and the Dev or Nightly mark are whole, one above
  the other.
- Below 1100 px the rail folds to icons by itself (the screen spec's
  width; it was 900 px), so the 1024×680 smallest window has room for the
  page (F14). ⌘B still opens the list there.
- **Needs you counts agree on each screen** (F4): the notification centre's
  "Needs action · n" and Home's heading count the rows they show, and a
  session's rail row says the same word as Home and the centre ("Done,
  review it", "Asks you").
- **The keyboard** (F11): a "Skip to page" link is the first stop; the
  session list is one stop on the Tab path (the row last used, else the
  open page's), its row's own buttons after it, and ↑ ↓ Home End move
  inside it — from a fresh start the page is a few Tabs away, not 84.
  Opening a page from a row that goes away (Home's J and Enter, ⌘K, a
  notice) puts the keyboard on the new page, not at the top of the window.
- **⌘K does things** (F7): the selected session's actions come first (a
  session another app runs too, and "switch" finds Continue on another
  account…), then New session…, Go to any screen (with its key),
  Notifications, Keyboard shortcuts and Show or hide the list, filtered by
  what you type; then sessions and projects, and "Search History for …"
  last. Screen readers no longer hear "terminal" before each session.
- Smaller ones (F18): Home's Your apps shows a seventh app instead of a
  "+1" tile ("Show 2 more apps" past that); a session's header names what
  it folded ("Account and folder") instead of "+2", and its profile's name
  gives way last; About says the channel this build is on (Nightly, Dev,
  Beta or Stable), as your menu does; the shortcuts list leaves Fleet's
  keys out until another computer is paired and says which ⌘0 is the
  terminal's; the list's View says "Subagents", what Inactive, Quiet ones
  and Background runs are, and offers "Not open in an app" instead of "An
  app".
- Continue on another account ranks the accounts by the room they have
  left, read as Home's Runway reads it, and marks **Suggested** the one
  Home calls "Best for new work" (the 0.2 walk, F1). Each account says its
  room ("75% left this week", when it resets). An account out of room is
  still offered, last, as "Out of room until Thu 08:00", with what picking
  it does: the conversation stops at its limit straight away. The switch
  says the same on every step (explained, with the guide), its last button
  reads **Switch anyway**, and Confirm no longer says "Nothing needs you".
  The switch card, the limit dialog and New session use the same order and
  the same Suggested account.
- New session (F17): "used most here" only on the account that is (it said
  so of every account before a folder was picked); the pick is yours when
  you made one (this project's default, your default, the account used
  last in this folder) and otherwise the Suggested one, and says which
  ("your default", "Suggested: the most room"). When it isn't the
  Suggested one, "Suggested: Account B has the most room (98% left). Use
  Account B" sits under it; a pick of yours out of room gives way to the
  Suggested one and says until when. Picking a row of "Ranked for you"
  makes it the pick.
- Continue on another account is on the row menu (and ⌘K) of a session
  another app runs too, with ⌘⇧H; ⌘⇧H takes the switch list of whatever
  session's page is open (the Suggested target gets the keyboard, once the
  list has loaded), and says why when none is (the 0.2 walk, F8). Each
  step of the switch puts the keyboard on its heading, not on ×, where ⏎
  closed it.
- An account's out-of-room banner and Home's row continue its open session
  on another account (AI Juggler's or another app's, the newest) instead
  of opening the account's page; with no session open the button says
  "Open its account" (F16). The banner says the day of a reset that isn't
  today ("resets at 8:00 AM tomorrow").
- The switch's words (F12): the conversation is "carried over", never
  "moves"; no "replays … natively"; "all 31,009 messages"; Details says
  "9 of the 18 things". "What's carried" and Confirm agree: MCP servers
  and skills go along only where the other account has them; ones this
  conversation used that it lacks are "Not on Account B yet: set up on the
  last step". The rankings say "75% left · measured" and "Signed out: sign
  in to it first" instead of "headroom" and "logged out".
- A project's pool page says what it counts: "0 sessions in AI Juggler · 3
  open in other apps", instead of "0 sessions" beside sessions open in the
  Claude app.
- History's replay shows "assistant" and unknown roles in colours readable
  on its dark background (they were 3:1).
- Asking whether Claude Code's own limits check is offered no longer
  makes an empty `overlays/limits-probe` folder in AI Juggler's data; the
  folder is made only when the check runs (the 0.2 walk, F19).
- For testers (the 0.2 walk, F19): the read-only test bridge now passes
  on Needs you's changes (and those of Processes, tasks, messages and
  driven sessions), so a bridged page's counts stay live; `just
  dev-bridge-data` fills a fresh AI Juggler Dev data folder with this
  computer's setups, used where they are, named "Account A–Z", with
  Claude Code's limits check off, starting no tool
  (`docs/qa/DEV-BRIDGE.md`).
- For testers (the 0.2 walk, F19): a Dev build started with the read-only
  test bridge no longer runs any tool's `--version` (the switch's targets,
  Settings › Accounts and a tool's page used to). What's installed is read
  from the tool's files only, and the screens say "Installed; its version
  isn't known (this build doesn't start tools to ask)" instead of "Couldn't
  check" or "Not installed".
- A test that opening the Processes tab never holds the window's thread
  could fail on a busy computer (it read only memory and could finish
  before it was first checked); it now checks that the tab answers at once
  and never waits on AI Juggler's storage, and keeps the stricter check
  for the pages that read storage.
- An OpenCode, Grok Build or Kimi Code session started in AI Juggler
  shows once in the list (0.2): AI Juggler now tells which conversation
  the session started (from the tool's own records, or the process it
  runs in) and folds it into the session's row, which carries its "+N
  agents". When more than one conversation could be the session's, it
  links none and both rows stay as before. On an OpenCode or Grok Build
  account you use where it is (shared with your own terminal), it links
  only what the session's own process shows: those tools don't record
  which program wrote a conversation, so a guess could take one of yours.
- **Accounts are told apart by your names** (the 0.2 walk): Usage's legend
  and breakdown, Accounts and Home's Runway title each account by the
  names you gave its profiles, never its team's name five times over;
  the team, sign-in and plan are its second line. A Codex sign-in no
  longer shows the end of an account id.
- **Processes counts each process once**: a desktop app's own processes,
  which every one of its sessions sits in, are listed once under the app
  as "The app itself · Shared by its 5 sessions", not once per session
  ("90 processes" for 18). A session busy at 223 % no longer says Idle,
  and a session with no title is named by its folder and when it
  started, never "Untitled session".
- **The first start says it's reading your history** instead of "0
  tokens" and "Not measured yet": Usage says how many conversations it
  has read so far, its tiles and the accounts' runways say "Reading your
  history…", and the figures fill in as soon as the read is done.
- **Session titles are your words**: a session's title is never AI
  Juggler's own prompt (a switch's history, a delivered message, a task's
  brief) or an image note; a switched session keeps the title of the
  first thing you asked, in every tool.
- **A project's Tasks and Messages are one click away**: a project's
  Overview has Agents, with Tasks, Messages and Agent access of its own
  pool. Settings › Agent access opens each pool's page from its name,
  unfolds its level in place, lists the pools a page at a time, and tells
  two projects with one name apart by their folder.
- **Plain words in Settings and Accounts**: How sessions run names each
  launch setting as everywhere ("Work · Default"), never its id, and
  offers "In AI Juggler, answer it here" or "In a terminal"; Accounts no
  longer says "context packs". About shows the build's own channel, as
  your menu does; Storage says its counts are AI Juggler's own records;
  the View says "Subagents"; a limit a plan doesn't have is said once.
- **Memory pressure says what to do**: every alert on This Mac, Home and
  the banner names what to quit or stop and that nothing is blocked, with
  See what's using it; a macOS service is named in words ("Virtual
  Machine (part of macOS)"), never by its identifier; This Mac explains
  why one app can show more than "Other apps and macOS".
- **"Tokens" means one thing**: in and out, as Usage counts them, on
  every runway and session page (a reading without that split says
  "cache included"). Every cost is marked as an estimate with "~" and
  says it's what the API would charge, not your bill; a partly priced
  figure reads "at least ~$53.2k", once.
- **OpenCode 2** accounts AI Juggler manages no longer collide with your
  own OpenCode or OpenCode Desktop: each of their sessions runs its own
  private server, which ends with the session, instead of OpenCode 2's
  shared background service. Your default OpenCode folder used where it
  is keeps the shared service. MCP servers in OpenCode 2's form
  (`mcp.servers`) are listed and set up in that form.
- **Grok Build** sessions can start with a first message, and a resume
  can carry one, so a switch can go into Grok with its handover.
- **Kimi Code** sessions show whether they're working, waiting on you or
  idle, and their exact tokens reach Usage, read from Kimi Code's own
  event log (read only; nothing is sent to a session).
- A long-running app session's conversation no longer reads "holds no
  messages" (0.1.9).
- Search results never show part of a key from a transcript (0.1.9).
- The cost tile never reads "$0" for usage it couldn't price, and a
  setting that fails to save puts the old value back and says why (0.1.9).
- The lifecycle forwarder ended after its first quiet half-second, so
  sessions AI Juggler ran weren't recorded as ended, restarted after a
  crash or notified (0.1.8). A panicking pass no longer stops a
  background tick.
- The Prices total was one model on one day, and empty once a model had
  no list price; the stale-pricing warning could never show (0.1.8).
- Counts that round up read in the next unit ("1.0M", never "1000k").

- Usage › Prices and details shows prices (0.1.8). It leads with the
  total at API list prices, what you pay and the models with no list
  price; then one row per session and day, named by its title and
  project (never its id), with the estimate right after the model and the
  session's models folded into one row you can open. Nothing scrolls
  sideways, rows keep one height, a model with no list price reads "No
  list price", and the total stays under the dollar column. The total
  was one model's one day before, and vanished once any model had no
  list price; it now sums every priced model and names the others.
  gpt-6.1-terra has its OpenAI list price; codex-auto-review has none
  published and stays unpriced.
- Usage shows each account's sessions left and its burn-down again,
  under its runway card: "About 6 usual sessions left (each about 10%)",
  the chart, and when this pace runs out. The new Usage dashboard had
  dropped them.
- Settings › Accounts opened from a tool's chip lands on Tools on this
  Mac every time. It sometimes opened at the top of the pane, when the
  accounts were read after the jump.
- Claude accounts used in the Claude app show their limits. They used to
  read "Not measured yet" for both windows, because Claude Code reports
  limits only to a status line, and the Claude app never runs one.
  AI Juggler now reads Claude's own records on your Mac, with nothing to
  set up:
  - the Claude app's meter, about every 15 minutes while the app is open
    on that profile;
  - Claude Code's record of a limit hit, with when it resets;
  - Claude Code's last `/usage`.

  Each reading names its source and age ("60% left · from the Claude app,
  12 min ago"). A 5-hour reading older than five hours shows as history,
  never as now. A team plan with no weekly limit says so. The status-line
  option now says it covers terminal sessions only.
- Quota warnings come back in the next window: after an account's first
  warning, later windows never warned again. A window with no known reset
  time still warns once.
- A switch to another account of the same tool says the same thing in the
  list and on the switch screen: "Same conversation, new account" (the
  list said "Full story, fresh start", though the switch resumes the same
  conversation).
- The whole window no longer slides up when a button low on Home takes
  focus: screen-reader words hung below the window, so the app itself
  could scroll.
- On Windows and Linux, Ctrl+Shift shortcuts (Ctrl+Shift+H, the switch
  and the others) work while you type in a session's terminal, as ⌘⇧ ones
  do on a Mac. Ctrl+Shift+C and Ctrl+Shift+V stay the terminal's copy and
  paste.
- Turning Fleet Link off stops this Mac hearing from your other machines
  at once, and ends a pairing still in progress. Before, a connection that
  was open when you turned it off kept receiving their sessions and saving
  them until it broke, and a pairing could still finish afterwards.
- Turning Fleet Link off also stops your other machines acting on this
  one: a session they were moving here, a command they sent, or a
  pairing they were finishing is refused from that moment, even if you
  then say yes to a question it asked. Clicking Link on and off quickly,
  or while AI Juggler is starting, no longer leaves it running when it
  shows as off, and its port is free again at once.
- Fleet: a pairing that finished on this Mac but may not have on the
  other one (it was stopped before the end) says so on that machine's row:
  "Pairing may not have finished on {name}. Pair again to be sure.", with
  Pair again starting a new pairing. It clears once that machine connects,
  or when it is set to No access or unpaired.
- Codex: a conversation that opens by summarising another one no longer
  counts that conversation's last model call again (on the maintainer's
  Mac, about 367,000 tokens across three conversations). Usage already
  counted is read again once, and a copy left from a conversation whose
  file is gone is removed too.
- Codex's older conversations count: Codex compresses older session files
  (`.jsonl.zst`), and AI Juggler read none of them, so their tokens and
  costs were missing (on a Mac used for a while, most of them).
- AI Juggler no longer opens Claude Code's `.credentials.json`: it read the
  file to check an expiry date. Whether you're signed in is told from the
  file being there, as the docs promised; Claude says itself when a sign-in
  has expired.
- Fleet can find your other Macs on macOS 15 and later: AI Juggler now
  says why it needs the local network, so macOS asks instead of silently
  blocking it.
- Jumping to a session's window works in signed builds: AI Juggler now
  carries the Apple Events permission macOS asks about, instead of being
  refused without a prompt.
- Watching your Mac's processes stays under 1 % of one core beside a busy
  Claude app: the other tools' processes are now measured every 4 seconds
  (8 at most), in the same read that finds new ones, instead of every 2
  seconds on top of it.
- Going back to an earlier version and forward again no longer leaves
  some cost credited to the wrong session: AI Juggler notices what the
  earlier version wrote and reads the conversations again once.
- This Mac counts what a session starts as soon as it starts (within about
  4 seconds). A build fanning out under a Claude app session could be
  missed for up to 10 seconds, so the app's figure read far too low.
- This Mac never drops a tool without a word: past the three heaviest, the
  rest are behind "and N more". Search helpers a finished Claude Code
  session left running are no longer counted as Claude in a terminal.
- Codex's context compactions now count, once: the usage of the compaction
  call, which Codex records outside its turns, was missed, and could count
  twice when AI Juggler read the file just as the compaction was written.
- A conversation resumed into a new session repeats the original's
  history. Its cost now stays with the original session, whatever order AI
  Juggler reads the files in, including a copy of a copy and a fork that
  both go on. In a few cases the copy is still credited with the shared
  part: an original that writes first after a fork, a fork resumed again
  before it wrote anything, and a resume that never wrote. An account's
  total is right either way. Counts already stored are read again once, so
  these fixes reach them.
- The tools AI Juggler runs are found in fixed system places, never by
  searching your `PATH` (git included).

- An account's limits no longer read "100% left" when nothing has been
  measured yet: on Home, Accounts, Usage, a session's details and New
  session, a window with no reading says "Not measured yet". It also
  shows the tokens used in that window, and an empty bar instead of a full
  one. A reset time shows only when the tool itself reported it; before,
  one was worked out from your own use, and under steady use it read
  "now".
- **Codex**: AI Juggler now shows Codex's limits and its credit balance,
  as measured. Codex records them in its own session files, so "Codex
  doesn't report its limits" is gone. It shows the windows Codex reports
  (on many plans only the weekly one), never a 5-hour window Codex
  doesn't have.
- A measured limit says when it was read ("as of 12 min ago", then a
  time, then a date). It no longer jumps back when a session resumed
  days later reports its old week, or when two sessions report a point
  apart. Once a window resets with no newer reading, it says "Not
  measured since the reset" instead of 0% or the old figure. Credits say
  who reported them and when.
- Usage no longer turns the whole window blank. A cost with no value
  yet (no fee set, a model with no price, Codex's credits) crashed it;
  each now reads as missing, and a model with no price says "No price
  for <model> yet", never $0.
- A screen that hits a problem shows "This screen hit a problem" with
  **Try again** and **Copy details**, while the sidebar and the header
  keep working. Before, one screen's error blanked the whole window. The
  error goes to the crash report only if crash reports are on.
- Token counts are right. Claude's were counted two or three times: one
  reply is written as several lines, one per part, and each line was
  counted. Codex's were counted twice, because its input includes its
  cached input and its output its reasoning. Counts already stored are
  read again once from your history files, so the totals correct
  themselves.
- Usage puts a price on the models you use. It knows the current Claude
  models and the GPT-5 models Codex runs on, from Anthropic's and
  OpenAI's own price pages. Codex rows now carry their model too.
- Home under memory pressure: the warning banner no longer covers Home's
  headline, and Home shows the warning once, under Needs you. The figure
  is the same everywhere: the whole Claude app across its windows ("about
  16 GB across 3 windows"), not one window. While the warning is on,
  This Mac says "Under memory pressure" too, and so does the sidebar's
  footer, which used to say "healthy" whatever the Mac's state. The
  collapsed sidebar says "All clear" only while the Mac has room.
- A tool that doesn't report its limits says so on every screen. Before,
  Usage could show it at "100% left" while Home said it doesn't report.
- Suggested accounts and switch targets show the account's name, not
  its internal id, and say "Not enough use to forecast" instead of
  "exhausts ≈0 min". New session's account list says one thing per
  account, in the same words as Home.
- A screen's "Copy details" says "Copied", or shows the details to
  select when the copy fails.
- First run's "See a live preview of each session" (Screen Recording) no
  longer stays stuck after you allow it in System Settings. macOS only
  shows the new answer once AI Juggler reopens, so the card now says so
  and offers **Reopen AI Juggler**, telling you first if sessions are
  running. After the reopen, first run comes back to the same step. The
  page also checks again as soon as you return from System Settings, and
  it says "Allowed" only once macOS does.
- Opened from Finder, AI Juggler now finds tools installed with npm (like
  Codex) and can start them: it uses the same PATH as your Terminal, so
  `node` is found. Before, Add account only offered Claude, and a Codex
  session or sign-in couldn't start. A tool it finds but whose version it
  can't read is still offered, marked "Found; couldn't check its
  version" — never "not installed".
- A switch that replays a conversation always carries at least its
  newest turn (cut to fit when it alone is too long) and refuses — before
  starting anything — when there is no conversation to carry; each
  replayed turn is quoted, so text inside a turn can't pose as another
  turn. A session copied in from another Mac can only land as a plain
  session file in its account, and a copy never overwrites a file.
- The session list no longer shows every project from your Claude
  history as a bare row with a "0". Projects you haven't run anything in
  yet sit under a short **Projects** heading. Each reads like a session:
  a folder mark, the name, and when you last worked there, how many
  conversations, and with which accounts. Worktrees count as their
  repository, clones of one repository are grouped, and every group
  folds (and stays folded).

- Switching a session you started in the app no longer stops at
  "Couldn't tell which file is this session": AI Juggler finds the
  session's own file (same folder, started after the launch) when you
  switch and remembers it — for Claude Code and Codex alike. It never
  guesses: when two sessions of one account share a folder, or two files
  could be the one, it still asks.

- A message to Codex that starts with "-" (a list item, say) is passed as
  text, never read as an option; a session id that looks like an option
  is refused instead of resuming something else (Codex and Claude Code).
  The Expert-setup line for a Codex account now pins its SQLite folder
  too, and First run finds a `CODEX_HOME=` line in your shell files.
- Measured quota from Claude's status line works on a real Mac. The
  status line command pointed at a path under "Application Support"
  without quotes, so the shell split it at the space and the capture
  never ran. Existing installs are repaired the next time AI Juggler
  checks them, and your own status line stays chained.
- Started from a terminal that exports `ANTHROPIC_API_KEY` (or an auth
  token), AI Juggler ran every account on that one key. Each account now
  signs in as itself; a key set in an account's own settings still works.
- A launch setting that picks a model no longer rewrites the account's
  `settings.json` (it replaced the whole file, losing hooks and
  permissions); the model goes in as Claude's own `--model` option.
- Bringing in a Claude setup that has a linked folder (for example a
  skill under `skills/` that is a link to somewhere else) no longer fails
  with "cannot copy skills/…". The folder is kept as a link that points
  where it did — AI Juggler never follows it or copies what it points to
  — and the import says which links it kept. Linked files are still
  copied, so the copy never shares a file with your original. A broken
  link, or one this system won't let AI Juggler make, is left out with a
  note instead of failing the import.
- Everything you can click shows the pointing hand: buttons, rows,
  menus, filters, checkboxes and links all showed the arrow.
- The bring-in screen can always be closed: **Not now** at first run,
  **Close** from Accounts › Add account, or Esc.
- Security: a switch arriving from a paired Mac can no longer write files
  outside the target account's folder or replace a file it already has —
  names and session ids in a switch bundle are now checked before
  anything is written. (Only possible with Fleet pairing, which is beta.)

- The "?" at the bottom of the session list now opens the guide to what
  the icons and words mean (it opened out of sight), in the list's own
  words.
- First run says where each Claude setup is open right now (the Claude
  app or a terminal) and calls the default ~/.claude "Default"; it no
  longer guesses "Terminal" for a folder the desktop app uses.
- An account that needs its sign-in shows on Home under Needs you, with
  Sign in right there, instead of replacing Home with a separate screen.

- Session rows are readable at the WCAG contrast minimum in both themes:
  their second line and time use the stronger grey, and ended sessions
  are shown by a quieter title instead of being faded.

- Release builds ride out a short outage at Apple's signing services: a
  missing timestamp or an unanswered notary or ticket request is retried
  (up to four tries); any other signing failure still stops the build.

- A session's resource history stopped updating after five minutes, so
  its sparkline froze and the "this uses a lot" check looked at old
  numbers. It now keeps the latest five minutes.
- When a session ended, a helper it left running could drop out of the
  snapshot that protects heavy helpers from automatic cleanup. The last
  live view is now kept until the session is fully finished.
- Project names in the top bar show as written ("ai-juggler", not
  "Ai-Juggler").

- The More menu opened underneath the page, so only its first item
  could be clicked; it now paints above everything and closes on Escape
  or a click elsewhere.

- Screen readers and voice control: buttons are now named by the words they
  show (WCAG 2.5.3). Instance rows, filter chips, project tiles, remote rows
  and switch targets read their visible text first; the rest of a row's
  details is its description, so nothing is lost.

### Added

- **Search the words of every session** (AJ-E1538, opt-in). Settings ›
  Privacy can let History find sessions started outside AI Juggler by
  what was said in them, too. It says how much room the index will take
  before you turn it on, builds it in the background from the tools' own
  files (read only), and deletes it when you turn it off.
- **The switch is ready before the limit** (AJ-E1513). Once an account
  nears its limit (80 % of a window, or under 45 minutes left at the
  current pace), AI Juggler prepares the switch for the session in the
  background: it checks the switch to the account it would suggest and
  keeps a redacted copy of the conversation in its own folder, readable by
  you only. When the limit is hit, the dialog says "Ready to continue on
  Work · prepared 4 min ago". Nothing switches by itself; the copy is
  deleted when the session ends or the window resets.
- **Monthly caps** (AJ-E1514). Set an amount a month for an account or a
  group of projects (Usage › Set a monthly cap), and Needs you tells you at
  80 % and 100 % of this month's estimated cost. Nothing is ever stopped.
  The amounts are the same estimates as Usage, at published prices.
- **The Privacy page says what a paired Mac sees**: which sessions run
  where, with their project and account names, states and usage totals,
  never your sign-ins, files or prompts.
- **Start a session on another Mac** (AJ-E1515). With paired Macs, New
  session asks where it runs: pick a paired Mac and choose from its own
  projects and accounts; it starts there over the link (that Mac checks
  everything, as for any remote action) and opens here. A Mac that can't
  (not connected, view only) says why. Usage and Fleet show what each Mac
  used in the last 24 hours.
- **The number that says AI Juggler works** (AJ-E1523): a "juggling loop", a session that reached its usage limit with its work going on elsewhere, counted in the opt-in usage statistics and documented in `docs/usage-stats.md`. A switch away from a session at its limit now counts as the limit's, however the switch screen was opened.
- **Coming from another tool** (AJ-E1519). A guide for Claude Squad,
  Vibe Kanban, Crystal and cc-switch users says what comes across and what
  to do about the rest. A worktree Claude Squad or Vibe Kanban removed now
  stays with its repository's project instead of becoming a project of
  its own (AI Juggler remembers where each one belongs while they list
  it), and a config folder their profiles point Claude Code or Codex at is
  offered in Add account. Their files are read without being changed, and
  only those folders.
- **Sessions left and a burn-down** (AJ-E1512). Usage now says, per
  account and window, about how many of your usual sessions are left
  (worked out from the tool's own readings and your past sessions, with
  its confidence word), and draws the window's burn-down: what's been
  used, where this pace goes (and when it runs out, if that's before the
  reset), and the reset.
- **A Privacy page** (AJ-E1518), under More and linked from Settings ›
  Privacy: what AI Juggler reads, changes and sends, and what it never
  does. Each line names the tests that check it, behind the line, and a
  test fails the build if a line names a test that isn't there. The same
  list is in `docs/guide/trust.md`. New tests back the lines no test held
  before: only three crates can reach the network, each to its own address
  (Figurehead, GitHub, your paired Macs); the window can talk only to the
  app; no tool is pointed at a proxy or another provider address; and no
  switch starts without a click.
- **The tools' terms on Add account** (AJ-E1518): one line on what each
  tool's terms say about several accounts, with the terms linked. The
  words are checked against the vendors' own pages, with the source and
  date in a register.
- **Start from a context pack** (AJ-E1511). New session › **Start from a
  context pack…** opens a pack you saved: it's checked whole first (every
  file as the pack recorded it, nothing outside it, no keys), then shown
  as a switch is: where it came from, what it continues as, what carries
  and what doesn't, and what was withheld when it was made. Pick the
  account (any tool) and the folder, and the new session starts with the
  pack as its handover; the switch history records where it came from.
- **Report a problem** (AJ-E1517). Settings › General has **Report a
  bug** (the GitHub form) and **Export diagnostics…**: one zip with
  AI Juggler's version, the database's schema, your settings and its own
  logs, scrubbed on this Mac (no transcripts, terminal output,
  credentials, home folder or user name; settings that hold tokens,
  addresses or paths are left out and named). Every file is shown before
  it's saved, and the zip holds exactly what you saw; if anything still
  looks like a secret, nothing is saved. Crash reports now also mask a
  `NAME_KEY=value` in the middle of a line.
- **macOS notifications, when you want them** (AJ-E1510). Settings ›
  Notifications › **Notify me outside AI Juggler** has five switches, all
  off until you choose: a session waits for you, looks stuck, hits its
  usage limit or finishes, and This Mac is getting tight. Each state is
  told once, never while AI Juggler is in front; the quiet hours hold
  them until they end, and an Account left out of the digest stays quiet
  too. Clicking one brings AI Juggler forward on that session (or This
  Mac).
- **A new account starts with your usual settings** (AJ-E1508). Add
  account's fresh account offers **Start with the same settings as …**
  an account of the same tool: its MCP servers, its permissions and its
  status line, each ticked, and its plugins with the command that
  installs them. Any account can do the same later from its menu
  (**Copy settings from…**), an account brought in as a copy among them.
  Its sign-in, history and caches never come with it, a setting with a
  secret written in it stays behind (a permission rule with one stays
  behind on its own), AI Juggler's own usage capture is never mistaken
  for your status line, and each setting can be undone in Settings.

- **Terminal tools** (AJ-E1506). Above every session's terminal: whether
  it's Live, Reconnecting or Ended, and Find (⌘F, with next, previous and
  a count), Copy, text size, Maximize (⌘↩) and Own window (the same
  terminal in its own window, for another display). ⌘-click opens a web
  address or a file path the terminal printed: a file in your editor, a
  folder in Finder; nothing printed is ever run. Scrolled up, a button
  takes you back to the bottom.
- **Rules and MCP servers the same across tools** (AJ-E1507), in one
  reviewed click. The project's header says **Rules in sync** or
  **1 rules file differs** (a missing file counts only for a tool that
  works there), and opens one sheet, also in every project's menu
  (**Compare rules and servers…**). Pick the master copy, see the diff
  applying it would make, and apply it to one file; a tool that can read
  another file (Claude Code's `@AGENTS.md`) can read the master instead
  of a copy. A link, or a file that changed since you looked, is never
  written. Each account's MCP servers are listed too, and one can be
  copied to another account in that tool's own form; secrets stay
  behind, named. Every change can be undone there or in Settings.

- **Keep work going** (AJ-E1509). Settings › Sessions has four new
  switches. "Restart sessions that crash" (off by default) starts a
  crashed session again on the same launch settings with its conversation
  resumed, at most 3 times in 10 minutes. It never restarts after a usage
  limit, a stop you made or a failed sign-in, and a launch setting can
  choose for itself under its Options. "Keep the Mac awake while sessions
  work" (on when plugged in; "On battery too" is off) holds off idle sleep
  only while a session is working; the screen can still sleep and the lid
  still sleeps the Mac. Monitoring isn't throttled by App Nap while
  sessions run. "Reopen AI Juggler if it quits unexpectedly" (on) brings
  it back after a crash, and the sessions it was running show "ended when
  AI Juggler quit unexpectedly" and resume where restarting is on.
  "Open AI Juggler at login" (off by default, also offered on the
  welcome) uses macOS's own login items. This Mac says what's keeping the
  Mac awake, with the setting a click away, and how much AI Juggler itself
  uses.
- **A This Mac page** (AJ-E1528). "See what's using it", the This Mac
  panel's "See all", More › This Mac and the rail's "This Mac" line open
  it. It shows the Mac's state in words and meters, then what's using it:
  each tool with its sessions or windows (the Claude app's marked "not
  started by AI Juggler", with nothing to click), what's working the Mac
  hard with links, recent alerts and advice, and anything left behind.
  Home's panel stays a summary.
- **Make it smoother** (AJ-E1527). The welcome lists the optional
  permissions (today, jumping to a session's own window), each with its
  state and its Allow or Open System Settings, in the same rows as first
  run's. They're never required: "Not now" puts them away. Afterwards,
  while one is still off, Home shows a small reminder row, never a
  modal, and its own "Not now".
- **Telling projects and sessions apart** (AJ-E1532). Every project has
  a mark, the same on the rail, Home, History and its page: its own icon
  when its folder has one (a Tauri, Electron or Xcode app icon, a
  favicon or a logo, read and never changed), else two letters on one of
  twelve colours that stay apart in both themes. Clones of one
  repository share their mark and carry their number. **Change its
  mark…** in a project's menu picks the colour, letters or an emoji.
  Every account now has a round avatar in its colour, with initials that
  tell accounts sharing a first word apart ("Wo" and "Pe" for
  claude-work and claude-personal). A session row shows its tool and the
  account serving it, and says "on Work Max" to a screen reader. A
  project's row shows the accounts that worked there, a ring on any
  running there now. A folded project shows as a stripe in its colour.
- **A welcome for new installs** (AJ-E1524). With no accounts yet, Home
  now explains what AI Juggler is for and what it found on this Mac
  ("We found Claude Code and Codex on this Mac", or install links when
  nothing is there). It shows four things it does for you and a trust
  line: it never stores your passwords or keys, and never sits between
  you and the tool. Two ways in, **Find my accounts** and **Add a fresh
  account**, and a short "How it works". Usage and Fleet point back to
  it while no account is in.
- **One kind of page for everything** (AJ-E1533). A session, a project,
  an account and a tool now open the same kind of page. It says what the
  item is and what it belongs to, shows its tabs (only those with
  something in them), and keeps its actions at the top.
  - A project's page lists every session that worked there, yours from
    your own terminal too, live first. It shows its branch and what
    isn't committed, and what each account spent there.
  - A session's numbers agree from its header to every tab.
  - Open an account from its name on Accounts, and a tool from More ›
    Tools.
- **Always know where you are** (AJ-E1534). The open item is selected
  in the list (and scrolled to), whatever it is, and the top bar follows
  the page you're on. Each kind of item has its own mark. Folders show
  as `~/…`, never the full path.
- **Sessions started outside AI Juggler** (AJ-E1529). Every account's
  conversations now show, the ones you started in your own terminal or
  in the Claude app too: under their project in the list (live ones first, with a
  quiet "outside AI Juggler" mark), on Home, in each account's running
  count and in the go-to palette. Open one to see where it ran and on
  which account, then continue it in AI Juggler or copy the command that
  resumes it. Removed and pruned worktrees fold into their repository
  instead of showing as moved projects, and Codex conversations count
  too, once each, however often they were resumed. Each session in the
  list ends in its account's initials, in that account's own colour,
  the same on every screen. AI Juggler never stops or changes what it
  didn't start.
- **Right-click menus** (AJ-E1537). Right-click a session, a project, an
  account, a history entry or a line on This Mac for its actions, in the
  Mac's own menu. The same menu opens from the row's ⋯ button, a page's
  header and Shift+F10. A greyed-out item says why, and Stop, Forget,
  Remove and Delete sit apart at the end. New: copy a session's resume
  command, start a new session in a project, copy a project's path.
- **Name, pin and tidy sessions and projects** (AJ-E1502). Rename a
  session or a project (the folder keeps its name), pin it to the top,
  open a project in your editor, point a moved project at its new
  folder, or forget one you're done with until you use it again.
- **Tool marks** (AJ-E1526). Wherever a tool is named (Add account, first
  run, account cards, the rail, the inspector, Usage and This Mac), a
  small mark sits beside its name. Claude Code and Codex show a neutral
  letter mark for now, because Anthropic and OpenAI ask for approval
  before their logos are used. Other companies' names and logos belong to
  their owners (see TRADEMARKS.md).
- Tools are described by their adapters (AJ-E1525, ADR-0019). Every
  screen reads a tool's name, sign-in words, install page and first run's
  groups from one catalog. A new tool needs no change to the interface,
  and a check keeps tool names out of shared code. Nothing you see
  changes, apart from one wording: Home's sign-in line now says "Claude
  Code's own sign-in".
- **Settings › Sessions** (AJ-E1505). **Stuck after** sets how long a
  session may go without output (with its CPU near idle) before it's
  marked Looks stuck. Raise it if your builds run quietly. It applies to
  running sessions at once, no restart. Under **Terminal**: the font size
  and scrollback, applied to open terminals at once. Each has a one-line
  reason and **Reset**.
- **Keys** (AJ-E1504). Press **?** to see every shortcut, by area.
  **⌘1–4** open Home, Accounts, Usage and Fleet. **⌘⇧I** folds the
  inspector to its header line (the open tab keeps its room), and the
  window remembers it. The inspector's tabs moved to **⌥⌘1–6**. While
  you type in a field or the terminal, plain keys and Ctrl-combos are
  yours: Ctrl+K, Ctrl+B, Ctrl+N and Ctrl+F now reach the shell instead of
  the app. ⌘ shortcuts still work there.
- **One way every action answers** (AJ-E1503). A toast at the bottom of
  the window says what happened, with **Undo** where it can be undone
  (or ⌘Z outside a text field). Stopping one session is held for 5
  seconds: Undo in time and the stop is never sent. Mark reviewed,
  snooze, mute, archive and unarchive can be undone; the switch's undo
  window is the same toast. Toasts are read out by screen readers and
  never take focus.
- Quitting (⌘Q or the window's close button) while sessions are live
  says how many are running and what quitting does to them: a terminal
  session ends with AI Juggler, and a desktop session keeps running. Pick
  **Quit anyway**, **Stop them first** or Cancel. With nothing live,
  AI Juggler quits at once.
- While the rail, Home and Accounts load they show rows shaped like their
  own, rather than "No sessions yet" or "Bring in your accounts" for a
  moment.
- **Codex** is the second Provider (AJ-E1301). AI Juggler finds the Codex
  CLI, gives each Codex account its own folder (`CODEX_HOME`), signs it
  in with OpenAI's own `codex login`, and starts, resumes or runs Codex
  in it. Sessions run without Codex's background server, so stopping a
  session stops all of it. Verified against Codex CLI 0.163.0. Watching
  sessions and switching follow (E13).
- First run finds your existing Codex setups (`~/.codex`, `$CODEX_HOME`,
  any `~/.codex-…` folder, `CODEX_HOME=` in your shell files) and brings
  one in as a copy — the original keeps working, untouched (AJ-E1302).
  Your sign-in stays with the original (a Codex sign-in can't be shared
  between two folders without signing one out), so each copy signs in
  once. Codex's own databases stay behind (Codex rebuilds them from the
  copied history); the light import leaves the history behind too and
  lists what it skipped.
- Codex sessions read like Claude ones (AJ-E1303): the conversation,
  the model each turn ran, tokens, compaction and errors come from
  Codex's own session files, in both of its history formats. The
  account's identity check uses Codex's account id (never a token).
- Switching with Codex, in beta (AJ-E1304). Between two Codex accounts
  the session's file is copied into the other account and resumed
  there — the original is never changed, and a session that already
  exists there gets a new id instead of overwriting. Between Claude Code
  and Codex the conversation is replayed into a new session on the other
  side (with secrets handled the way you chose — a replay waits until
  you have chosen). Every Codex switch is labelled Beta: none has been
  checked on real accounts yet.
- Codex setups can be used where they are, like Claude Code ones
  (AJ-E1306, ADR-0018). Bringing in `~/.codex` (or another Codex home)
  no longer has to make a copy: AI Juggler runs your own home, so it
  stays signed in and Codex outside AI Juggler sees the same sessions.
  Nothing of AI Juggler's is written into it. `~/.codex` itself runs with
  `CODEX_HOME` unset, as a plain `codex` does. A Codex copy can switch to
  its original ("Use the original instead"), and a failed Codex copy can
  come in where it is instead. Copies stay available for anyone who
  wants a sandbox.
- AI Juggler now watches the Mac itself, not only its sessions (E14,
  AJ-E1401): processor and memory use, macOS's own memory-pressure level,
  swap, free space on the disks your sessions use, power and thermal
  state, sampled every 2 seconds with five minutes of history. One plain
  summary — "Plenty of room", "Getting tight" or "Under pressure", with
  the reasons — is what Home, the launch advisor and the alerts will show.
  Old swap doesn't count against you; swap that keeps growing does. Memory
  in use counts app memory, wired and compressed data, close to the
  figure Activity Monitor shows.
- AI Juggler now also measures the Claude tools it didn't start (E14,
  AJ-E1402/E1403): each Claude desktop app window and each `claude` in a
  terminal, over all the processes it runs, matched to your account by the
  folder it uses. They count in "what your AI tools use" and are always
  labelled as not started by AI Juggler. They are never offered stop or
  cleanup. A session is called heavy when it stays above 90 % of a core
  or 2 GB for a minute.
- Home has a **This Mac** panel beside Runway (E14, AJ-E1404). It says how
  your Mac is doing ("Plenty of room", "Getting tight", "Under pressure",
  and why), how much memory and CPU your AI tools use right now, the
  heaviest three, and how many processes were left running after their
  session closed, with a Clean up button. A session working your Mac hard,
  or a Mac under pressure, shows up under Needs you with one action.
- A rail row now notes a session's memory or CPU only while that session
  is heavy. The session view shows "CPU 12% · 1.1 GB · 3 helpers" under
  its title instead of keeping it under Details (AJ-E1405).
- New session now answers "Has this Mac got room?" beside the account's
  own verdict (E14, AJ-E1406/E1407): OK, Tight or Not now, with the
  reasons and what would make room ("Closing feat/read-model frees about
  3.2 GB"). It learns from your own sessions how heavy each launch setting
  is (the median peak of sessions that ran at least a minute and didn't
  fail, after three; until then it says "not measured yet", with a Tight
  or Not now verdict too). A deleted launch setting's or Account's
  measurements go with it. It never stops you starting a session.
  **Downgrade note:** this adds database schema v29. An older build
  refuses a v29 database (`SchemaTooNew`) rather than risk it, so going
  back to a build before this one needs the database backup taken before
  the upgrade.
- AI Juggler tells you when your Mac is struggling (E14, AJ-E1408): memory
  pressure that lasts, swap that keeps growing, a processor flat out for
  minutes, a hot Mac, a disk running out of space, or a session working
  it hard. Each is said once (at most one of a kind every 30 minutes),
  with what's using the most and what of it is high, and stays under
  Needs you while it lasts. A Mac hovering near a line doesn't flap: an
  alert, and a heavy session, clear only after 45 s back under it. A
  notice goes once its condition has ended. It never stops anything by
  itself.
- This Mac gives advice from your own sessions (AJ-E1409): how many
  sessions it comfortably runs at once, and which launch setting is the
  heaviest. It shows only once there are enough sessions to go on.
- Three update channels (decision D-20): **Nightly** (built from the latest
  code every day), **Beta** and **Stable** (each promoted with the
  maintainer's approval). Choose Stable or Beta in Settings › About &
  updates; moving to a steadier channel never installs an older version.
- Settings, organised as in the approved design: a section list beside
  every policy you own — Context packs & secrets, Cleanup (with a default
  for new Accounts, off unless you choose it), Accounts & renewal dates
  (with how early to remind you), Notifications (quiet hours for the
  hourly digest and which Accounts it includes), Fleet permissions, and
  Data.
- Editions that install side by side (decision D-23): **AI Juggler** for
  everyday work, **AI Juggler Nightly** for trying the newest build, and
  **AI Juggler Dev** for development (`just dev`). Each has its own data,
  Keychain items, Fleet port and icon, so none can change another's data.
- Derived workflows for the beta (E10):
  - an identity guard so an Instance never runs on the wrong account;
  - git worktree isolation for a second Instance in a project;
  - parking a quota-blocked Instance until its reset;
  - a morning summary from a timestamped status journal;
  - a Triage view;
  - History: transcript search, archive, read-only replay, and per-Account
    retention with a dry run;
  - backup and restore of AI Juggler's own data (ADR-0016);
  - announced, verified, user-initiated updates for release builds, with
    release and rollback workflows (docs/RELEASING.md).
- Quality-signals engine (AJ-E409): per-Instance tokens/min, error rate,
  context report, session cost from a versioned in-repo pricing table
  (`crates/juggler-core/src/quality/pricing.v1.json`, **pricing table v1**
  — captured 2026-10-13 from anthropic.com/pricing; future row changes bump
  the version and land here).
- Repository bootstrap: license (MIT), contribution guide, code of conduct,
  security policy, issue/PR templates, placeholder CI.
- Deep-dive research notes for Claude Code, Codex, ZCode, and the tooling
  landscape (`docs/research/`).
- Product proposal (`docs/PROPOSAL.md`) and technical specification
  (`docs/SPEC.md`) — published for review.
- CONTRIBUTING guidance: only final artifacts belong in the repo (no
  conversation logs or exploration transcripts).
- Machine health subsystem (spec §5): system + per-session resource
  monitoring, overload alerts, launch admission advisor, crash recovery,
  and optimization recommendations.
- Fleet / multi-machine architecture (spec §11): mDNS discovery, code
  pairing, gRPC over mutual TLS, telemetry/control sync with
  credentials-never-leave-the-machine invariant; fleet milestones M6/M7
  toward 1.0.
- Release & platform policy: macOS-first signed + notarized builds
  (Apple Developer via Vuxtra), strict semver with 0.x beta channel,
  stable channel at 1.0.
- Execution plan (docs/plan/EPICS.md): epics → tasks → acceptance
  criteria for M0 through 1.0, per-milestone validation gates with
  committed gate reports and user confirmation.
- Quality standards (docs/plan/QUALITY.md): engineering standards and
  the per-task Definition of Done applied to every requirement.
- Architecture decision records (docs/adr/): Tauri 2, adapter
  architecture, automation policy, fleet transport, MIT license.
- Autonomous build runbook (docs/plan/RUNBOOK.md): the operating
  contract for unattended build runs — PR flow, DoD, gate stops, hard
  rails.
- First run and Add accounts list the Codex setups found on this Mac in
  their own **Codex** group, beside the Claude ones, and say when the
  Codex CLI still needs installing (AJ-E1301). Machines with only Claude
  setups see the screen exactly as before. Codex setups always come in
  as copies: the "use them where they are" choice shows only when a
  Claude Code setup is on the list, and a Codex-only first run says
  copies throughout. Sign-in steps (First run, Home and Accounts) name a
  Codex account's sign-in the same way everywhere: "Codex's own sign-in
  (OpenAI)".

### Added (M0-1)

- Cargo workspace with the seven `juggler-*` crates; workspace lint
  baseline (clippy pedantic subset, `unwrap/expect/panic/todo` warnings,
  `missing_docs` deny, `unsafe_code` forbid); pinned toolchain
  (1.99.0, MSRV 1.99); cargo-deny policy; `just` task runner
  (`just verify` = the CI gate, locally).

### Added (M0-2)

- CI pipeline: `verify` job (fmt, clippy `-D warnings`, tests, docs with
  `-D warnings`, cargo-deny, llvm-cov coverage artifact) plus a
  cross-platform build matrix (macOS arm64 + x86_64 cross-check, Linux,
  Windows); required status checks enforced on `main`.

### Added (M0-3)

- Domain model in `juggler-core`: typed identifiers, `Account`, `Profile`,
  `SessionRecord`, session statuses (incl. `QuotaBlocked`), usage snapshots
  with confidence levels, quota windows, transcript refs; typed
  `CoreError`.
- SQLite storage: WAL + foreign keys, forward-only versioned migrations
  (newer-schema databases rejected, corrupt files degrade to
  `NotADatabase`), repositories for accounts/profiles/sessions with
  cascade deletes.
- Crash-safe `atomic_write` helper.
- Property-based round-trip tests (proptest) for every entity plus
  migration, corruption, cascade, and atomic-write edge cases.

### Added (M0-4)

- `juggler-adapter`: the `HarnessAdapter` contract — capability flags,
  discovery reports with `verified_against` version pinning, launch
  specs (interactive/headless, account-aware), the read-only
  `SessionWatcher` event interface, and an id-keyed adapter registry.
- `juggler-adapters`: the scriptable `fake-harness` binary (JSONL
  transcripts, turns/stall/burn/exit fixtures, resume) and the
  `FakeHarnessAdapter` reference implementation with a polling watcher.
- End-to-end adapter test: discover → prepare account → launch spec →
  run → watch (discovered/appended/ended) → resume.

### Added (Gate V0)

- Gate V0 validation report (docs/qa/gate-M0.md): CI matrix, coverage
  baseline meeting QUALITY.md targets, functional acceptance evidence,
  quality audit with fixes applied in-PR, and carried-forward items.
- Coverage-closing tests: repository update/delete paths, launch-spec
  constructors, registry trait-object usage, adapter degrade paths.

### Added (M0-5)

- `juggler-supervisor`: PTY (interactive) and piped (headless) spawning
  with per-profile env overlays; lifecycle event bus
  (Started/Exited with signal detail); bounded output ring buffer
  (512 KiB/session); SIGTERM→SIGKILL stop ladder; process-tree
  descendant tracking via sysinfo ppid walks; append-only supervision
  journal with crash re-adoption (`adopt_orphans`, zombies treated as
  dead); children survive supervisor/app death by design.
- Integration tests: spawn/capture/stop, external SIGKILL → journaled
  exit, drop-survival + journal re-adoption, process-tree tracking,
  PTY output capture, unknown-session errors.

### Added (M1-1)

- Tauri 2 application shell (`juggler-app`): strict CSP (self only),
  minimal core capability, generated brand icon placeholder, `app_info`
  command + `app://ready` event, typed both sides via ts-rs (Rust is
  the single source for TS types).
- Webview UI scaffold (`ui/`): React 18 + TypeScript + Vite + Tailwind
  v4; dark-first design tokens; base primitives (Button/Card/Chip/
  StatCard/QuotaRing); inline SVG icons; app shell (rail nav, status
  bar, dashboard placeholder); typed bridge with browser fallback.
- CI: `ui` job (typecheck + build) as a required check; Tauri Linux
  system dependencies for cargo jobs.

### Added (M1-2)

- Claude Code adapter: PATH + installer-default + override binary
  discovery with `--version` verification against pinned releases
  (drift warns, never fails); isolated `CLAUDE_CONFIG_DIR` account
  preparation (0700 dirs, 0600 managed-marker, idempotent); metadata-only
  login detection (credentials-file presence + macOS namespaced keychain
  probe — never reads token contents); guided vendor-login launch spec;
  interactive/headless launch specs with settings-overlay env merging.

### Changed

- Handover model upgraded from summary packs to tiered session sync:
  native resume (T1), cross-account session transplant (T2), cross-harness
  transcript replay (T3); context packs remain as preview/export format (T4).
- Explicit automation policy in spec and proposal: monitoring, alerts,
  suggestions, and staging are automated; every state-changing action is
  executed by an explicit user click.

### Added (M1-5)

- Claude Code transcript parser: version-tolerant JSONL extraction
  (uuid/parentUuid/sessionId, roles, text content, token usage) with
  per-kind counters, malformed-line skip-and-count (never panics), and
  resume dedupe by message uuid (first occurrence wins).
- Committed anonymized fixture corpus: basic conversation with
  tool_use/tool_result, subagent sidechains, resumed-session duplicates,
  and malformed damage cases.
- notify-based transcript watcher: fs events wake the watcher; a bounded
  recursive walk is the self-healing diff source (lost/coalesced fs
  events recover on the next poll); emits Discovered/MessageAppended.
- Fuzz scaffold (`fuzz/`): `transcript_parse` target exercising parser +
  dedupe on arbitrary bytes (cargo-fuzz, nightly; outside the workspace).

### Added (M1-3)

- App backend: `AppState` (SQLite storage, adapter registry, journaling
  supervisor) with per-platform data-dir resolution; 13 typed Tauri
  commands (accounts, profiles, sessions, launch/stop, login state and
  copyable vendor-login command, dashboard stats); lifecycle forwarder
  persisting session status transitions; `Profile.name` (schema v2
  migration).
- Supervisor fix surfaced by integration testing: the PTY path now
  inherits the base environment and applies the profile overlay on top
  (spec §4 env semantics).
- Launcher UI (Profiles screen): account cards with harness glyph, plan
  and login chips; per-profile rows with model chips and one-click
  Launch; add-account and new-profile modals; guided-login modal with
  copyable isolated login command (external-terminal fallback) and
  re-check; empty states; dashboard shows live counts. Typed bridge with
  plain-browser design-preview mocks.
- Integration tests (unix): two accounts launch in parallel through the
  full app stack with complete config-dir isolation and per-account
  settings overlays; write containment verified across the sandbox
  (zero writes outside the app data dir).

### Added (M1-3b)

- Smart onboarding foundation (ADR-0006, spec §12.1): adapter-level
  `scan_environment` finds existing setups — the vendor default
  (`~/.claude`), `$CLAUDE_CONFIG_DIR` overrides (other manager tools),
  and `.claude*` home-pattern dirs (manual or AI-created) — with
  metadata-only login probes, dedup, and most-useful-first ordering.
- Config import: `import_account` byte-copies a discovered setup into a
  fresh managed dir (0700 + marker), skipping rebuildable caches, with a
  2 GiB fail-fast ceiling and a read-only guarantee toward the source
  (tree-snapshot tested). Keychain-locked logins honestly report the
  one-time re-login path; file-based logins carry over.
- Login aids capped at "we open things": per-adapter `login_url`, opened
  in the system browser via tauri-plugin-opener.
- App commands `environment_scan`, `account_import` (creates a default
  `Main` profile so imports are immediately launchable), and
  `login_open_web`; typed bridge entries with browser-preview mocks.
- Integration tests: scan classification/dedup/sorting, import
  correctness + source immutability + ceiling, and the command-level
  onboarding path (import → launch → session recorded).

### Added (M1-4)

- Embedded terminal (xterm.js + PTY streaming, issue #20): tabbed
  terminal dock at the bottom of the window — drag-resizable, collapsible
  with ⌘J, layout persisted. Live sessions and guided logins stream into
  it; closing a tab's panel and reopening replays the retained tail.
- Supervisor: PTY keyboard input (`write_input`), resize (`resize_pty`),
  live output taps (ring listeners, one forwarder per terminal), and
  exit probes (`is_finished`).
- App surface: `terminal_spawn_login` (vendor login in an isolated PTY),
  `terminal_attach` (idempotent streaming), `terminal_write/resize/kill/
  snapshot`; base64 chunk events batched at a 16 ms flush — the 60 fps
  UI budget. Guided login now runs fully in-app; the login modal also
  opens the vendor's sign-in page (claude.ai) or copies the command.
- Launch flows land in the dock: clicking Launch opens a terminal tab
  attached to the interactive session.
- Tests: PTY input/resize/tap round-trip; 20 concurrent streaming
  sessions fan-out without deadlock (M1-4 perf floor); app-level
  terminal cores (echo → snapshot replay → stop ladder); login spec
  env-scoping proof.

### Changed (design iteration 4 — instance-centric IA, ADR-0007)

- Reframed the product around what it manages — **instances of AI coding
  tools (CLI today, desktop next) working on tracked projects** — instead
  of a CLI-session board.
- Domain (schema v3): `sessions.kind` (`terminal` | `desktop`) and a
  first-class `projects` table keyed by canonical root; launches touch
  their project and link the session to it — the lineage that powers
  switch/hand-over.
- UI rebuilt to two modes: left rail = **Projects / Instances / Sessions**
  (project panel: who's on it now, account history, launch-with-another-
  account; instance panel: status, kind badge, open-terminal/stop);
  global menus top-right (Overview, Accounts, Usage, Fleet) with a
  primary Add action.
- `projects_list` command with active-instance and account-history
  rollup; ts-rs `ProjectInfo`.
- Tests: projects repo roundtrip, session kind/project-link persistence,
  and the juggling integration proof — two accounts, one shared
  directory, one tracked project with both accounts in its history and
  the live instance surfaced.

### Changed (design iteration 5 — workflow navigator)

- The left rail is now the workflow itself (ADR-0007): three tabs —
  Projects / Instances / Sessions — whose live list lives inside the
  rail (collapsing to icons with ⌘B), plus a New session action
  (⌘N) anchored in the navigator.
- Selecting anything loads its panel on the right; selecting a session
  or instance embeds its **terminal directly in the panel** — the
  bottom dock is gone. Panels cross-link: session → its project,
  project → its sessions, project → launch-with-another-account (the
  one-click juggle), all drill-in-place.
- New-session modal: profile picker + optional directory (launching
  into a directory creates/reuses its project), lands selected with
  its terminal open.
- Guided logins join the Sessions rail list under "Sign-ins" and open
  in the same panel; ended items keep replayable scrollback.

### Changed (design iteration 6 — rail polish: responsive by construction)

- Tabs reflow instead of clipping: labels truncate cleanly down to a
  threshold, then fade to icon-only with tooltips (rail widths
  208–360px); collapsed shows stacked icon tabs. Nothing overflows at
  any width.
- Drag-resize restored on the rail (hairline handle that lights up on
  hover/drag, persisted width; double-click collapses), with the
  layout audit-driven at default/narrow/collapsed states.
- Tighter design-system pass on the rail: 7px row rhythm, 12.5/10.5px
  type pair, Linear-style 2px accent selection bars, focus-visible
  rings, proper aria tablist semantics, tooltips only when labels are
  hidden.
- Thin overlay-style scrollbars across rail and panels.

### Added (M1-3b Phase C — onboarding wizard)

- The zero-knowledge add-account flow (ADR-0006, spec §12.1): Detect
  (auto environment scan, findings in plain language with origin and
  sign-in state) → Identity (plain-words purpose + plan tier, or
  one-tap import of a discovered setup) → Login (sign in inside AI
  Juggler / open claude.ai / copyable command / re-check, with the
  honest keychain note when import can't carry the login) → Summary
  (what was created, what was skipped, original untouched).
- First run with zero accounts opens the wizard automatically (once
  per explicit dismissal); Accounts → Add account uses the same flow.
- Replaces the old add-account form modal; fully reviewable in a
  plain browser via mocks.

### Added (scanner: other manager tools, verified against t3.codes)

- Environment scan now covers **other manager tools' profile roots**
  (new `manager-tool` origin): t3.codes' `ClaudeCodeProfiles/` verified
  on a real machine with five live profiles. Manager-tool findings say
  plainly that the tool and its sessions are never touched.
- Login honesty for pre-2.1.56 setups: when only the legacy shared
  keychain entry exists, manager-tool imports note that a one-time
  re-login inside AI Juggler is likely.
- Operational runner (ignored test) importing real profiles into the
  app's data dir; used to import the user's five t3.codes profiles
  read-only (originals manifest-verified untouched; live session
  transcripts kept growing in the source, proving t3 undisturbed).

### Added (Gate V1 prep)

- `docs/qa/gate-M1.md`: dogfood environment prepared with the five
  imported t3.codes accounts, per-account re-login expectations (shared
  legacy keychain), acceptance checklist, and manifest re-verification
  step.
- UI honesty pass: the header chip names only Claude Code (Codex/ZCode
  ship with their adapters); quota rings say usage tracking lands in M2.

### Fixed (Gate V1 dogfood findings)

- User-stopped sessions now record `stopped`, not `failed`: portable-pty
  surfaces our stop-ladder kills as plain non-zero exit codes, so the
  supervisor tracks stop intent (`was_stopped`) and the lifecycle
  forwarder maps it to the new `SessionStatus::Stopped` (schema-neutral
  wire value `stopped`; UI chip included).
- `dogfood_v1` operational runner: the agent-run mechanics dogfood
  (two imported t3 accounts in parallel on one project, real claude
  under PTY, streaming + stop + project lineage verified; evidence in
  docs/qa/gate-M1.md).

### Added (the golden path — from the experience review)

- **Single instance**: a second launch focuses the running app (no more
  ghost windows); startup reconciles stale "running" sessions whose
  processes died with the last app run (marked stopped — journal
  adoption keeps true survivors live).
- **Your real projects, day one**: `projects_backfill` parses every
  imported transcript (cwd read from transcript content, never guessed
  from encoded dir names) and surfaces the user's actual project
  history with per-account attribution — schema v4 (`history_json`).
  On this machine: 6 real projects (two app repos, a code-graph tool, t3
  worktrees…) with account history, idempotent, run at startup.
- **Get-ready home**: any account not signed in makes the app open on a
  checklist — one click per account opens Claude's own sign-in in an
  embedded terminal; progress "N of M ready"; skippable.
- **New session without typing**: recent projects (real history) +
  native macOS folder picker + drop-a-folder-anywhere; account list
  shows sign-in state before launch (unusable accounts disabled with
  the reason, not silent).
- **The juggle (v0)**: `session_handover` — moves a session's transcript
  to another account (byte copy, same project subpath) and resumes it
  there (`claude --resume <id>`), recording lineage (source
  HandedOver → continuation with native id + transcript ref). "Continue
  on another account" chips on every session panel.
- Login-state banner on sign-in terminals; `LaunchMode::Resume` in the
  adapter contract.

### Stage 1 — plan documents rewritten to the settled decisions (D-01..D-15)

- Decision log marked **Final** on maintainer instruction (2026-10-13);
  second-opinion review corpus committed (two-pass reports, competitive
  reviews, 107-task E-catalog with evidence contracts, 27 wireframes).
- SPEC rewritten where the decisions demanded it: §3 domain
  (Provider/Account/Instance vocabulary, Switch Graph, spawn ledger,
  pack v2, honesty states), §5 (ledger-owned verified cleanup, D-08
  tiers), §6 (two clocks, D-12), §7 (unlimited bidirectional
  Switching, hybrid door, switch-back resume+delta, per-pair fidelity
  badges), §9 (Inspector-primary UX, indicator grammar, Cleanup
  Centre), §11 (Fleet at launch, D-13), §12.1 (cross-Provider
  onboarding).
- PROPOSAL re-centered (Switch → See → Clean; D-09 tagline); EPICS
  resequenced with phase frame, slip rule, and expanded gate evidence.
- ADR-0008..0013 accepted (terminology, pack v2 + user-owned
  redaction, spawn ledger, Switch Graph, two clocks, Fleet at launch);
  ADR-0003's automation invariant gains its two recorded amendments.
- README truth-fixed (shipped vs specified vs labelled-beta table);
  docs/qa/beta-exit.md defines the eight beta-exit gates.
- Billing/renewal API research recorded (docs/research/billing-apis.md):
  no sanctioned public renewal endpoints found for any Provider —
  subscription clocks stay user-entered (D-12).
- AJ-E901..E910 DONE-EVIDENCED with per-task evidence manifests and
  the Stage-1 acceptance packet (docs/qa/evidence/AJ-E910/). No
  product code changed (scope proof in the packet).

### Stage 2 begins — E8 evidence machinery (AJ-E801/E802/E806) + D-16 themes

- **Evidence store (AJ-E801)**: `docs/qa/evidence/<task-id>/` with the
  manifest template (6 fields + redaction checklist), a generated
  `_index.md`, and `scripts/evidence_check.sh` (gate-doc link
  resolution, credential-pattern secret scan, index freshness) wired
  into `just verify` and the CI verify job.
- **Visual harness (AJ-E802)**: Playwright against the production
  build with seedable bridge fixtures — all 9 SessionStatus values,
  honest-empty and ready-home sets; capture matrix 4 viewports
  (incl. Tauri's 1024×680 minimum and 390×844) × 2 themes; 41
  captures; browsable generated gallery; byte-identical determinism
  self-test (pinned clock + reduced-motion); not-yet-existing states
  recorded as NOT CAPTURED with owning task IDs, never omitted.
- **Gates (AJ-E806)**: single gate vocabulary across justfile /
  QUALITY.md / CI (verify, ui, evidence now; visual/a11y/perf named
  with owners); seeded-failure proofs for unit and visual gates
  (captured red, then green after removal); a11y seeded failure
  recorded DEFERRED → AJ-E804.
- **D-16 dual theme implemented**: Light + Dark token layer (values
  only — token names unchanged), System/Light/Dark choice persisted,
  `⌘⇧L` cycles, flash-free init, WCAG-minded light palette; both
  themes captured in the gallery.

### E1 naming (Phase A + B1 + B2) — Providers/Accounts/Instances begin

- **AJ-E101**: ADR-0008 confirmed Accepted + Amendment A-1 recorded
  (identifier semantics: `SessionId` stays the *Instance* id; new
  `ConversationId` newtype wraps the *native* conversation id; wire
  and storage columns unchanged).
- **AJ-E102 (Phase A — UI copy)**: user-facing copy swept to the
  charter vocabulary ("provider:", "Launch settings", honest cwd
  placeholder); gallery re-captured green in both themes.
- **AJ-E103 (Phase B1 — domain aliases)**: `ProviderId = HarnessId`
  and `ProviderAdapter` additive aliases; zero wire change.
- **AJ-E104 (Phase B2 — Instance/Session split)**: `SessionRecord` →
  `InstanceRecord` (old name aliased one minor version);
  `native_id: Option<String>` → `conversation: Option<ConversationId>`
  (DB column and values untouched — proven by a raw-SQL v4-fixture
  round-trip test, user_version unchanged); `InstanceStatus` alias;
  `launch_settings()` accessor pending AJ-E105's field rename;
  `SessionInfo.conversation_id` exposes the conversation in the
  view-model; 83 tests green.

### E1 Phase B3 (AJ-E105) — Launch settings demotion

- `Profile` → `LaunchRecipe` canonically (`Profile`/`LaunchRecipeId`
  aliases retained one minor version); stored values untouched
  (alias round-trip test green).
- Accounts screen: per-Account "Start on <label>" primary (disabled
  with reason while signed out) + "Edit launch settings" section,
  collapsed by default, with the spec's helper copy; recipe rows show
  "Default" for the auto-created Main. No new window.alert.

### E1 Phase B4 (AJ-E106) — schema v5

- Forward-only V5 migration: `accounts.harness → provider_id`,
  `sessions → instances` (+ `native_id → conversation_id`,
  `profile_id → launch_recipe_id`), `profiles → launch_recipes` —
  pure `ALTER … RENAME` inside the per-version transaction;
  user_version 4→5 exactly once on open; zero stored values
  rewritten (proven by an in-place v4-file upgrade test with real
  values); downgrade still fails `SchemaTooNew`. Repositories query
  only the new names.

### E1 Phase B5 (AJ-E107) — bridge + generated-types rename

- DTOs: `ProviderInfo` / `LaunchRecipeInfo` / `InstanceInfo` canonical
  (`HarnessInfo`/`ProfileInfo`/`SessionInfo` deprecated aliases one
  version; `#[serde(alias = "harness")]` keeps old payloads
  deserialising). Wire fields: `provider`, `launch_recipe_id`,
  `conversation_id`.
- Tauri commands gain canonical names (`providers_list`,
  `launch_recipes_list`, `instances_list`) with legacy names registered
  as one-version aliases; arguments/returns unchanged.
- ts-rs regenerated (never hand-edited beyond the generated re-export
  alias files); bridge exposes canonical functions with `@deprecated`
  legacy aliases; all UI call sites on canonical names; gallery green
  end-to-end with the new wire fields.

### Renamed (E1, AJ-E101–E108) — terminology per ADR-0008

Old → new: harness → **Provider**; profile (as account) → **Account**;
profile (as launch config) → **Launch settings** (`LaunchRecipe`
internal); session (running process) → **Instance**; handover →
**Switch**. Stored data and wire IDs are unchanged; old databases
migrate automatically (schema v5). Deprecated aliases (Rust types,
serde fields, Tauri command names, bridge functions, TS types) remain
for one version. The terminology lint gate (`just terminology`) now
enforces the vocabulary in SPEC/PROPOSAL/EPICS and JSX copy.
