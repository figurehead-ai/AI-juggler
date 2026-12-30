# Growing lists: the inventory and the shared windowed list (0.5.5 J20)

> Status: inventory and design, 2026-12-03 (0.5.5, Opus). Read-only analysis of `release/0.5.5`; no code changed. It goes to the coordinator before any conversion, as J20 asks (`docs/qa/0.5.5-findings.md`). D-169 puts all of 0.5.5's feed work in this release, so the feed's conversion and this design land together.

The maintainer (J20): "you need to have smart infinite virtual scroll there, you don't want to be loading it all and running and bleeding memory … Same with any other infinite scrolls, like chat … we don't want to be crashing app."

## The short version

- **51 lists checked.** 26 are OK, 13 should move onto the shared windowed list, 9 need a cursor API first, and 3 need a cap.
- **Most backend reads are already bounded.** `paging.rs` (keyset `PageRequest`/`Page`, at most 200 rows a page) and `scripts/ipc_audit.py` (every command whose list can grow takes a `PageRequest`, or its `unbounded` allow line gives a bound) already do this. The leaks are in the UI. A list reads a page at a time, then keeps every row it read and mounts every one.
- **Half of the shared list already exists.** `components/PagedList.tsx` windows rows of variable height, with overscan, spacers, keyboard and `aria-setsize`. History, a project's sessions, Usage, the Floor and pool members already use it. What it lacks:
  - a limit on the rows it keeps (`usePagedList` appends forever);
  - steady scrolling when rows change above the view;
  - a bottom-anchored (chat) mode;
  - jump-to an unloaded page.

  The rail's windowing (`lib/rail-window.ts`) has the other half: estimated heights by row kind, and overscan in pixels. The shared list combines the two. It needs no new dependency.
- **The worst five:**
  1. **A session's conversation.** ⌘F can page in up to 400 × 30 = 12,000 turns and mount them all. A 2,000-turn conversation is mounted whole after Show earlier.
  2. **Replay.** Up to 16 MB of transcript comes in one IPC answer, and every turn is mounted.
  3. **The Home feed.** 5,000 posts, every card mounted, plus a retained copy for each filter combination.
  4. **Bot's thread.** 1,000+ turns, never pruned. Find loads up to 1,000 turns at once.
  5. **The terminal's scrollback.** Up to 100,000 lines for each open terminal, about 190 MB each at the maximum (estimate).

## How to read the tables

- **Paths.** UI files are under `ui/src/`. Rust files are under `crates/juggler-app/src/` unless another crate is named.
- **Paged.** How the list reads: keyset cursor and limit (page size), its own cursor, or load-all.
- **Windowed.** What is mounted: every loaded row, or only a window around the view.
- **Memory cap.** What limits the rows kept in memory, or "none".
- **Worst case.** A realistic heavy user's size. These are estimates, not measurements. The proof section measures them.
- **Verdict.**
  - **OK**: bounded or windowed well enough today.
  - **Convert**: move onto the shared windowed list. The backend is fine.
  - **Cursor**: needs a cursor API (or a missing filter) first, then the shared list.
  - **Cap**: needs a fixed cap or a bounded refetch.

## 1. Streams and conversations (the worst)

| # | List (screen) | UI files | Backend | Paged | Windowed | Memory cap | Worst case | Verdict |
|---|---|---|---|---|---|---|---|---|
| S1 | **Home feed** (Home, below the pinned needs) | `components/HomeFeed.tsx` (`useAutoPage`, `Tail`), `HomeFeedCard.tsx`, `HomeFeedParts.tsx`, `HomeFeedAway.tsx`, `HomeFeedDigest.tsx`, `lib/use-feed-stream.ts`, `lib/feed-rollup.ts`, `lib/paged.ts` | `feed_page` (`features/feed/commands.rs`, `features/feed/page.rs`, `FEED_PAGE` 30, every source read up to `limit` then merged) | Keyset, 30 a page. Three pages load by themselves (`AUTO_PAGES`, an IntersectionObserver sentinel, `rootMargin` 400 px), then Load more with no end. Narrow layout: 12 cards, then Show more. | **No.** Every card of every loaded page is mounted, in day sections with folded "shown less" rows. | **None** for one list. `paged.ts` keeps the 40 most recent lists (`KEPT`), and the feed's key includes its filters, so each filter combination keeps its own copy of every row read. Any change re-reads `max(30, loaded)` but at most 200 (`MAX_PAGE`), so a feed scrolled past 200 posts snaps back to 200 and loses its place. `keepCards` keeps a card map the size of the stream. | **5,000 posts** (a busy week: lifecycle, notices, switches, task events, pool messages, turns; D-169's Bot reports add more) | **Convert** |
| S2 | **Bot's thread** (Bot page and the docked Bot) | `components/bot/BotConversation.tsx`, `BotTurn.tsx`, `BotRows.tsx`, `BotWatchCard.tsx`, `lib/bot-store.ts` (`loadEarlier`, `reachMatch`, `stepMatch`) | `bot_page` (`features/bot/commands.rs`; its own keyset `before_ms` + `before_id`, 20 by default, at most 50), `bot_find` (≤ 500 ids, `FIND_MAX`), `bot_count` | Its own keyset, 20 at a time, by the "Earlier, since …" button. | **No.** Every turn is mounted, with day and topic dividers. | **None.** The whole thread loaded so far stays in `bot-store`. Find's `reachMatch` loads earlier pages one at a time, up to 50 (1,000 turns), until the match is loaded, and all of them stay mounted. | **1,000+ turns**: chat is never pruned, and D-169's reports and learning make Bot used more | **Convert** (and `bot_page` onto `PageRequest`) |
| S3 | **A session's conversation** (the session page; the driven panel; a subagent's conversation in the switcher and the Subagents tab) | `pages/session/LastMessages.tsx`, `ConversationTurn.tsx`, `TurnStretches.tsx`, `TurnWork.tsx`, `TurnParts.tsx`, `useConversation.ts`, `useStickToBottom.ts`, `useConversationFind.ts`, `FindBar.tsx`, `DrivenPanel.tsx`, `ConversationSwitcher.tsx`, `SubagentsTab.tsx`, `lib/conversation-store.ts`, `lib/conversation-feed-state.ts` | `conversations_follow` and `subagents_follow` (a snapshot of the newest ≤ 60 turns, then deltas of ≤ 100 turns), `conversations_earlier` (≤ 60, keyset by offset), `conversations_find` (≤ 500 hits a call, `find::HITS_MAX`). Files: `features/conversations/commands.rs`, `features/conversations/feed/{mod,find}.rs`, `juggler-adapters/src/conversation_feed.rs`, `conversation_lines.rs` (ADR-0024) | Keyset, 30 (`PAGE`). Follow starts at the newest. "Show earlier messages" adds 30 above, and reads up to 6 pages past stretches with no turns (`FURTHER_MAX`). | **No.** Every kept turn is mounted in one `<ol>`. A turn's work is folded by default, so its steps mount only when opened. | `TURNS_KEPT` 400 on a snapshot or a delta, cutting the oldest. **But `applyEarlier` is unbounded**, so Show earlier grows past 400. The next delta then cuts back to the newest 400 and drops the turns the reader just loaded: the view jumps. The store keeps 8 conversations (`KEPT`), so up to about 3,200 turns idle. ⌘F's jump pages earlier turns in until its match is loaded, up to `PAGES_MAX` 400 pages × 30 = **12,000 turns mounted**. | **2,000 turns** (long Claude Code and Codex sessions; QUALITY promises 500-turn transcripts) | **Convert** (worst) |
| S4 | **A call's detail** (the typed conversation reader, AJ-E3401: Output, Diff) | `pages/session/CallDetail.tsx`, `Markdown.tsx`, `ConversationImage.tsx` | `conversations_call_detail`, `conversations_image` (`features/conversations/commands.rs`) | Asked for when opened. | Output shows 40 lines from each end (`OUTPUT_ENDS`). A diff shows 400 lines (`DIFF_SHOWN`). **Show all mounts every line.** Images are lazy (IntersectionObserver). | None after Show all | A 50,000-line build log, a 20,000-line diff | **Cap** (window the lines at a fixed height, or cap them with Copy) |
| S5 | **Replay** (History › ⋯ › Replay) | `components/ReplayDialog.tsx` | `instance_replay` (`history.rs`, `REPLAY_CAP_BYTES` 16 MB, the newest part of the transcript) | **Load-all**: one IPC answer of up to 16 MB | **No.** Every turn, every history step and every process is mounted. | 16 MB of transcript | **Thousands of turns** from one 16 MB transcript | **Cursor** (read it through the conversation feed's follow and earlier, then reuse S3's reader) |
| S6 | **A pool thread's messages** (pool page › Messages, a session's Messages) | `pages/messages/ThreadView.tsx` | `messages_thread` (`features/messages/commands.rs`, `features/messages/views.rs`, `MESSAGES_PAGE` 30, its own cursor) | Its own cursor, 30, by an Earlier button | **No** | None (`earlier` grows) | Thousands: two agents answering each other up to the hop limit, again and again over a pool's life | **Convert** (cursor onto `PageRequest`) |
| S7 | **A pool's threads** (the Messages list on the left) | `pages/messages/MessagesView.tsx` | `messages_threads` (`THREADS_PAGE` 30, its own cursor), `messages_search` (≤ 30) | Its own cursor, 30, by a More button | **No** | None (`more` grows) | Hundreds to 1,000 threads a pool | **Convert** |
| S8 | **Shared documents** (pool page) | `pages/messages/SharedDocs.tsx` | `messages_docs` (20, its own cursor) | Its own cursor, 20, More | **No** | None | Hundreds | **Convert** (low) |
| S9 | **The terminal's scrollback** (session page, inspector, its own window, sign-in card) | `components/TerminalView.tsx` (xterm.js, `scrollback` from Settings › Sessions), `components/SessionsSettings.tsx`, `screens/WorkPanels.tsx`, `components/RightInspector.tsx`, `screens/TerminalWindow.tsx`, `components/SignInCard.tsx` | `terminal_snapshot` (`features/terminal/commands.rs`, `terminal.rs`): the supervisor's output ring of 512 KB a session (`juggler-supervisor/src/supervisor.rs` `DEFAULT_RING_CAPACITY`) | The ring is replayed on mount, then live. | xterm draws only the rows on screen. Its buffer keeps every scrollback line. | `settings_policy.rs`: 5,000 lines by default, **range 500–100,000**. xterm keeps about 12 bytes a cell, so 100,000 lines × 160 columns is about 190 MB for each mounted terminal (estimate). The ring holds only 512 KB, so lines past what it holds survive only while the view stays mounted. | Several terminals at 100,000 lines | **Cap** |

## 2. Sessions, work and processes

| # | List (screen) | UI files | Backend | Paged | Windowed | Memory cap | Worst case | Verdict |
|---|---|---|---|---|---|---|---|---|
| W1 | **The rail** (sessions by place, project or flat) | `components/WorkflowRail.tsx` (`InstanceBoard`, `VIRTUALISE_AT` 50, `ROW_HEIGHT`), `components/PlaceBoard.tsx`, `lib/rail-lines.ts` (`LINE_HEIGHT` by kind, `VIRTUALISE_AT` 30), `lib/rail-window.ts` (`windowOf`, `offsetOf`), `components/rail-list-scroll.ts`, `components/rail-hold.tsx` | `instances_list` / `sessions_list` (`features/sessions/commands.rs`, `features/sessions/read_model.rs` `working_records`: open, active in the last day, and the newest 200 ended this week, `RECENT_ENDED`), `conversations_list` (the same working set) | Not paged: the working set is bounded | **Yes**, described in §5.1 | The working set | About 300 rows | **OK**: the pattern to generalise |
| W2 | **History** (Ended, Archived, with search) | `screens/History.tsx`, `pages/SessionsList.tsx` (`PagedSessions`), `components/PagedList.tsx` | `sessions_page` (`features/sessions/rows.rs`, keyset, 50), `sessions_counts`, `transcript_search` (≤ 100 hits) | Keyset, 50. The next page loads when the end is within 600 px (`AHEAD`), and Load more does the same. | **Yes** (`PagedList`: measured heights, `OVERSCAN` 6) | None for one list. Every row read stays in memory, and the height map is never pruned. A refresh re-reads at most 200, so a list scrolled past 200 shrinks. | 10,000+ sessions in a year | **OK** (the retention limit comes with the shared list, step 0) |
| W3 | A project's sessions (project page) | `pages/project/Callouts.tsx` → `PagedSessions` | `sessions_page` | As W2 | Yes | As W2 | Thousands | **OK** |
| W4 | Related sessions (an item's Related) | `components/RelatedList.tsx` → `PagedSessions` | `sessions_page`, `relations_related` (≤ 200 ids) | As W2 | Yes | As W2 | Hundreds | **OK** |
| W5 | A session's History tab | `pages/session/HistoryTab.tsx` + `PagedList` | `sessions_history` (`features/sessions/history.rs`, `PageRequest`) | Keyset | Yes | As W2 | Hundreds of events | **OK** |
| W6 | **The conversation switcher** (beside a conversation) | `pages/session/ConversationSwitcher.tsx`, `switcher-lists.tsx` | `subagents_list` (the tab's own first page: `WORKING_SHOWN` 30 of what works, `DONE_SHOWN` 8 of what finished) | First page only; more opens the Subagents tab, which holds the full list. | No | The first page | Dozens | **OK** |
| W7 | **Subagent trees** (a session's Subagents tab, a project's) | `pages/subagents/SubagentsView.tsx`, `SubagentTree.tsx`, `useSubagentRows.ts`, `ProjectSubagentsView.tsx`, `SubagentDetail.tsx` (children) | `subagents_list`, `subagents_project` (`features/subagents/commands.rs`, `features/subagents/tree.rs`, `PageRequest`), `subagents_detail` | Keyset. The next page loads near the end (`onNearEnd`). | **Yes**: a treegrid with a fixed 44 px row (`ROW_HEIGHT`), about 60 rows mounted | None (all pages read stay) | 1,000s of subagents in a long session, and at most 100 sessions it started (`STARTED_MAX`) | **OK** (retention with step 0) |
| W8 | **⌘K results** | `components/GoToPalette.tsx`, `components/palette/rows.ts` (`CAP` 5), `palette/use-found-records.tsx` | `bot_search` (≤ 8 rows, `lookup::SHOWN`); sessions from the working set | Capped: 5 a group, Settings 3. "See all results" opens History searched. With nothing typed, Recent, Actions and Open now (every running session) are not capped. | No | The caps | About 50 rows (Open now) | **OK** |
| W9 | **Tasks board columns** (Tasks) | `screens/tasks/TaskBoard.tsx`, `TaskCard.tsx` | `tasks_across` (`features/tasks/commands.rs`, `features/tasks/across.rs`, `PageRequest`) | Keyset, 20 a column (`COLUMN_PAGE`), Load more | **No** | None | Thousands (Done grows; agents write tasks, which are agent-owned) | **Convert** |
| W10 | **Task plans as trees** (the board's Plan; a pool's Plan) | `pages/tasks/TaskTree.tsx`, `screens/tasks/TaskBoard.tsx` (`PLAN_PAGE` 200), `pages/tasks/PoolTasks.tsx` (`PLAN_PAGE` 200) | `tasks_across` (plan), `tasks_plan`, `tasks_children` (50) | Keyset; Load more under each open node | **No** | None | 1,000s of items | **Convert** (the tree flattened to rows, as `SubagentTree`) |
| W11 | A pool's tasks list | `pages/tasks/PoolTasks.tsx` (`LIST_PAGE` 40) | `tasks_list` | Keyset, 40, Load more | **No** | None | Thousands | **Convert** |
| W12 | A session's tasks | `pages/tasks/PoolTasks.tsx` (session tasks), `useSessionTasks.ts` | `tasks_session` | Keyset, 50, Load more | **No** | None | Hundreds | **Convert** (low) |
| W13 | A task's history (task page) | `pages/tasks/TaskView.tsx` | `tasks_detail` (40 items, 20 history events with their own cursor, 100 links, 50 sessions, 10 threads) | First page only. The UI never passes the history cursor, so older events can't be reached. | No | The backend's caps | Bounded | **OK** (bounded; reaching older events goes with W9–W12) |
| W14 | **Processes** (table and tree; This Mac) | `screens/processes/ProcessesView.tsx`, `ProcessTree.tsx`, `useProcessRows.ts` (`PAGE_ROWS` 200, `KEPT_VIEWS` 12) | `processes_page`, `processes_status` (`features/processes/commands.rs`, `PageRequest`) | Keyset, 200, near the end | **Yes**: a treegrid with a fixed row height | None. Every change (`onProcessesChanged`) **re-reads every loaded page from the start** (`read(max(200, loaded))`), so 5,000 rows loaded means 25 IPC reads for each change. | 2,000–5,000 rows on a busy Mac (ended rows included) | **Cap** (keep at most ~10 pages; refresh only those pages, by their cursors) |
| W15 | **Cleanup history** (Processes › History) | `screens/processes/HistoryView.tsx` | `processes_history` (`PageRequest`, 50 by default) | Keyset, Load more | **No** (a table) | None | Thousands of events over months | **Convert** |
| W16 | Port map | `components/PortMap.tsx` | `port_inventory` (`features/port/commands.rs`; allow line "TO PAGE") | Load-all | No | None | Hundreds of listening ports | **Cursor** (low) |
| W17 | **Pool canvas** (nodes, edges, waiting messages, stream lines) | `pages/pool/Canvas.tsx`, `CanvasNode.tsx`, `CanvasEdges.tsx`, `useCanvas.ts` | `pools_canvas` (`features/pools/canvas.rs`: `MOST_NODES` 200, the newest 100 waiting messages, 30 stream lines), `pools_canvas_previews` (≤ 60 pools) | Capped | No (SVG) | 200 nodes. The pulse map is pruned after `PULSE_MS`. | 200 nodes and their edges | **OK** (capped) |
| W18 | A pool's list view (members as cards) | `components/PoolCards.tsx` + `PagedList` | `pools_members` (`features/pools/members.rs`, `PageRequest`) | Keyset | Yes | As W2 | Hundreds | **OK** |
| W19 | Pools screen cards; role holders | `screens/pools/PoolsScreen.tsx` (`CARDS_PAGE` 24), `pages/pool/RoleHolders.tsx` (10) | `pools_list` (one pool a project, bounded) | UI Show more over a bounded list | No | The number of pools | Hundreds | **OK** |
| W20 | Projects screen | `screens/projects/ProjectsScreen.tsx` (`PROJECTS_PAGE` 40) | `projects_list` (`features/projects/commands.rs`; allow line "TO PAGE") | Load-all, then UI Show more | No (the slice grows) | None | Hundreds | **Cursor** (low) |

## 3. Attention, Bot and AI

| # | List (screen) | UI files | Backend | Paged | Windowed | Memory cap | Worst case | Verdict |
|---|---|---|---|---|---|---|---|---|
| A1 | **Notification centre** (the bell) | `components/NotificationCentre.tsx`, `lib/needs-you.ts` | `notifications_page` (`features/notifications/commands.rs`, `features/notifications/centre.rs`, kept 30 days) | Needs: one shared page of 200. Earlier: 20 read, the newest 5 shown, then "See all on Home". | No | 200 needs + 5 | Bounded | **OK** |
| A2 | Muted and snoozed lists | `components/NoticeMutes.tsx`, `lib/needs-you.ts` | `notifications_mutes`, `notifications_snoozes` (`PageRequest`) | Keyset, Load more | No | None | Dozens (set by the user) | **OK** |
| A3 | Home's pinned needs, the rail's Needs you | `screens/Home.tsx`, `screens/home-cards.tsx`, `lib/needs-you.ts`, `components/PlaceBoard.tsx` | `notifications_page` (needs), `tasks_needs`, `messages_needs` (≤ 20 of each kind) | One page | No (pinned above the feed) | 200 | Bounded; a flood folds under a flood head | **OK** (stays outside the window) |
| A4 | The away summary (Home's "While you were away") | `components/HomeFeedAway.tsx`, `HomeFeedDigest.tsx` | `overnight_summary` (`overnight.rs`; allow line "TO PAGE: grows with sessions") | Load-all | No; the digest's lines have Show all | None | Hundreds of sessions after a weekend away | **Cursor** (top N with a count, the rest paged) |
| A5 | Watches, live | `components/watches/WatchesPage.tsx`, `WatchesLists.tsx` | `watches_list` (`features/watches/commands.rs`; `MAX_ACTIVE` 50 in `features/watches/model.rs`) | Keyset, 50 | No | 50 active | 50 | **OK** |
| A6 | Ended watches | `components/watches/WatchesLists.tsx` (`ENDED_PAGE` 10) | `watches_list` (ended) | Keyset, 10, Load more | **No** | None | Hundreds over months | **Convert** (low) |
| A7 | Reminders (yours) | `components/watches/RemindersSection.tsx` | `schedule_list` (`features/schedule/commands.rs`, 50) | Keyset, 50 | **No** | None | Hundreds | **Convert** (low) |
| A8 | Scheduled work (Settings) | `screens/settings/ScheduledWorkSection.tsx` | `schedule_list` (app, first 50) | First page only | No | 50 | Few | **OK** |
| A9 | **What Bot remembers** (Bot › memories sheet) | `components/bot/BotMemories.tsx`, `BotMemoryParts.tsx`, `BotSheets.tsx`, `lib/bot-memory.ts` | `bot_memories` (`features/bot/commands.rs` → `features/bot/memory.rs` `list`, `LISTED` 200 a kind, two kinds, with a history read for each) | Load-all, at most 400 | **No** | 400 | 400 today. **D-169's learned memory** (observations and the preferences drawn from them, editable in this sheet) makes it thousands. | **Cursor** (before D-169's learning ships) |
| A10 | A Bot run's steps | `lib/ipc/bot.ts` (`botRunSteps`: an answer's status line, `BotStatus.tsx`, drawn by the shared windowed list) | `bot_run_steps` (`features/bot/background.rs`, `PageRequest`; jobs pruned to `BACKGROUND_KEPT`) | Keyset | n/a | n/a | n/a | **OK** (paged; when a screen shows it, it uses the shared list) |
| A10b | Bot's `＠` picker and live jobs | `components/bot/BotRefPicker.tsx`, `components/bot/BotJob.tsx` | `bot_mention` (`features/bot/mention.rs`, `PageRequest`, one page of 8 shown, typing narrows it), `bot_jobs_live` (at most 20, `LIVE_LISTED`) | Keyset (one page) / bounded | No | Bounded | Small | **OK** (AJ-E3836 steps 17 and 19) |
| A11 | **The AI log** | No screen yet. It is read inside the backend only (`features/watches/store.rs`, `features/schedule/store.rs`, today's counts through the broker). | `juggler-core/src/storage/memory/log.rs` (`AiLog`: `read`, `of_subject`, prune watermarks by stream) | No command | n/a | Pruned by stream watermark | Grows with every AI step | **Cursor** (when it gets a screen: `PageRequest` by `seq`, then the shared list) |
| A12 | Debug log (Settings › Advanced › Debug mode) | `screens/settings/DebugModeSection.tsx` | `app_debug_log_show` (`features/app/diagnostics/mod.rs`, `debug_log.rs` `RECENT_LINES` 400; the file is at most 16 MB, rotated) | The newest 400 steps | One `<pre>` | 400 lines | Bounded | **OK** |
| A13 | Diagnostics card | `components/DiagnosticsCard.tsx` | `app_diagnostics_preview` | Bounded | No | Bounded | Small | **OK** |
| A14 | Models › jobs and broker | `screens/settings/ai/ModelsJobs.tsx`, `lib/ipc/ai-broker.ts` | `ai_jobs`, `ai_broker_status` | One per job kind | No | Bounded | Small | **OK** |

## 4. Usage, the Floor and Moves

| # | List (screen) | UI files | Backend | Paged | Windowed | Memory cap | Worst case | Verdict |
|---|---|---|---|---|---|---|---|---|
| U1 | Usage: sessions and top lists | `components/usage/TopLists.tsx` + `PagedList` | `usage_history_sessions` (`features/usage_history/commands.rs`, `PageRequest`) | Keyset | Yes | As W2 | Thousands | **OK** |
| U2 | Usage: wasted | `components/usage/WastedSheet.tsx` + `PagedList` | `usage_history_wasted` (`features/usage_history/cuts.rs`) | Keyset | Yes | As W2 | Hundreds | **OK** |
| U3 | Prices and details (cost rows) | `components/CostMatrix.tsx` + `PagedList`, `lib/ipc/costs.ts` | `cost_rows_page` (`features/cost/commands.rs`) | Keyset | Yes | As W2 | Thousands | **OK** |
| U4 | Usage by project, by app, cost cuts and review; chart markers | `components/usage/TopLists.tsx` (table), `CostCuts.tsx`, `CostReview.tsx`, `Dashboard.tsx` | `usage_history_summary` (`by_project`, `by_profile`, `switches` in `features/usage_history/dto.rs`) | One summary | No | Bounded by projects, apps and the range | Hundreds of rows at most | **OK** |
| U5 | **The Floor's list** | `pages/floor/FloorRows.tsx` + `PagedList` (`pageOf` over the snapshot) | `floor_snapshot` (`features/floor/commands.rs`) | Paged in the UI | Yes | Bounded by apps and sessions | Hundreds | **OK** |
| U6 | **Moves** (Settings › Desktop apps; a conversation's page) | `components/switch/MovesDoor.tsx` (`useMoves`), `screens/settings/MovesSection.tsx`, `lib/ipc/switch-move.ts` | `switch_moves` (`features/switch/moves.rs`, `PageRequest`, 50 by default) | **The first page only** (`page: null`), then **filtered by conversation in the UI**. A conversation's moves past the newest 50 overall never show, and there is no Load more. | No | 50 | Hundreds over months | **Cursor** (a `conversation` filter on `switch_moves`, the cursor wired, then the shared list) |
| U7 | Switch graph (a project's switch history) | `components/SwitchGraph.tsx` | `switch_graph_overview` (`features/switch/commands.rs`; allow line "TO PAGE") | Load-all | No | None | Hundreds | **Cursor** (low) |
| U8 | Cloud backups | `components/CloudBackupPanel.tsx` | `cloud_backup_list` (`cloud_backup.rs`; allow line "TO PAGE") | Load-all | No | None | Tens to hundreds | **Cursor** (low) |

**Checked and bounded, not counted above.** Each of these is bounded by how many of the thing exist. They stay plain, and the lint's allowlist names them:

- accounts, apps and profiles (`screens/accounts/*`, `screens/Profiles.tsx`);
- Macs (`screens/FleetScreen.tsx`, divergences, prompts);
- This Mac (`screens/ThisMacScreen.tsx`);
- sign-ins;
- New pool's Who (`screens/pools/NewPoolWho.tsx`, 20 and Show more);
- Agent access (`screens/settings/AgentAccessPane.tsx`, 12 and Show more);
- the composer's file picker (`reply_files`);
- Privacy and the settings panes.

`account_audit`, `cost_rollups` (rows) and `retention_preview` are "TO PAGE" in `scripts/ipc_audit.allow`. No screen lists their rows today.

## 5. The design

### 5.1 What exists, and what the rail does

**The rail** (`components/WorkflowRail.tsx`, `components/PlaceBoard.tsx`, `lib/rail-window.ts`, `lib/rail-lines.ts`, `components/rail-list-scroll.ts`) is the windowing the app already trusts:

- **Two thresholds.**
  - The flat board virtualises past `VIRTUALISE_AT` = 50 rows (`WorkflowRail.tsx`). The place, project and grouped board does so past `VIRTUALISE_AT` = 30 rows (`rail-lines.ts`).
  - Under the threshold everything is mounted, so small lists keep native find, focus and layout.
- **Rows as lines with known heights.**
  - The board flattens what it shows into `Line`s: section, need, header, row, more, notice, flood head and so on.
  - Each kind has a fixed height in `LINE_HEIGHT` (comfortable) or `LINE_HEIGHT_COMPACT`. A row is drawn with `minHeight` equal to its kind's height.
  - The flat board uses one height for every row, `ROW_HEIGHT` 50 or 32 px.
  - Offsets are sums of known heights. Nothing is measured, so a row never jumps from an estimate to a measured height.
- **The window.**
  - `windowOf(lines, top, height, overscan = 240, heights)` walks the lines from the top, summing heights. It skips lines that end more than 240 px above the view, then takes lines until it is 240 px past the bottom. It returns `[start, end)` and the heights `before` and `after`.
  - Two `aria-hidden` spacer divs of those heights keep the scrollbar honest.
  - The flat board uses ±4 rows instead of pixels.
- **Scroll state.**
  - `useRailListScroll` keeps `top` and `height` from the box's own `onScroll`.
  - A `ResizeObserver` watches the box and each child, and a `MutationObserver` watches rows coming and going, so the window and the "more below" cue (`data-more`) stay right when content changes without a scroll.
  - `PlaceBoard` reads `scroll.box.scrollTop` itself at render time, because a redraw can come before the scroll event.
- **Keyboard past the edge.** `stepPastEdge` scrolls one row, calls `flushSync(redraw)` so the next line is mounted, then moves focus to it. ↑ and ↓ never stop at the window's edge.
- **Steady when lines are added above.** `rail-hold.tsx` holds a new line above the reader, because WKWebView has no CSS `overflow-anchor`. It draws the line and then corrects the scroll by the line's own height. It reveals a line (`RAIL_REVEAL_EVENT`) by scrolling to its offset.
- **What it doesn't need.** The rail's data is one bounded in-memory working set, so it has no pages, no cursor and no retention.

**`components/PagedList.tsx` + `lib/paged.ts`** generalise half of this for paged lists:

- variable heights, measured after drawing (`offsetHeight`, by row key) on an estimate (`rowHeight`), with prefix-sum offsets and a binary-search `indexAt`;
- `OVERSCAN` 6 rows, and padding in place of spacers;
- the next page read within 600 px of the end, with Load more as the keyboard fallback;
- ↑, ↓, Home and End, drawing the target row first;
- `aria-setsize` and `aria-posinset`;
- a skeleton, then stale-while-revalidate from a 40-list memory, with keyset pages from `paging.rs`.

**Other pieces to reuse:**

- `useStickToBottom` keeps a reader's turn in place by its id when earlier turns are put above, and has a "New messages" pill.
- The feed's `heldBack` holds arrivals while the reader is scrolled down and says "N new".
- `useConversationFind` (AJ-E3402) searches a whole conversation in the backend.
- `scripts/ipc_audit.py` enforces bounded backend lists.

### 5.2 The shared windowed list

**One component and one hook**, evolved from what exists. There are no new dependencies, and every caller of the old ones keeps working through the change.

- **`components/WindowedList.tsx`** replaces `PagedList.tsx`. It keeps that name's export as a thin wrapper until all callers have moved.
- **`lib/list-window.ts`** holds the window math. It merges `rail-window.ts`'s `windowOf` and `offsetOf` with `PagedList`'s `offsets` and `indexAt`, so the rail and the lists share one implementation.
- **`lib/paged.ts`**'s `usePagedList` becomes `useWindowedPages`, which keeps pages, not a growing array.

**Heights and the window**

- **Estimates by row kind.** Every row has a `kind`, with an estimated height for each kind, as in the rail's `LINE_HEIGHT`: a feed post with an attachment, a turn with code, a day label.
  - Fixed-height lists (Processes, Subagents, tables) declare `fixed: true`. They skip measuring, as the rail's flat board does today.
- **Measured once drawn.**
  - One `ResizeObserver` watches the mounted rows. It catches images loading, code highlighting arriving, and folds opening.
  - Heights are kept by row id and dropped when their page is dropped, so the map is bounded. Today's `heights` map is not.
- **Offsets.**
  - Offsets are kept in a block prefix-sum structure (a Fenwick tree or 64-row blocks). A height change updates offsets in O(log n), not by rebuilding the whole array on every measure, as `PagedList` does now.
  - The window is a binary search on those offsets.
- **Overscan.** The window extends one viewport above and below, and at least 6 rows each way. Fast scrolling then never shows blank space, and the window stays under the 200-row budget at the smallest row height.
- **Two directions.**
  - **Top-anchored**: feed, tables, lists. The newest are at the top, and more loads below.
  - **Bottom-anchored**: conversations, Bot, pool threads. The view opens at the newest, at the bottom, and earlier pages load above.
  - Both use the same component. The direction sets where new rows arrive, where the reader sticks, and which edge loads.

**Steady scrolling (anchoring by id)**

WKWebView has no CSS `overflow-anchor` (see `rail-hold.tsx`), so anchoring is manual, by row id:

1. **Before** any commit that can move content above the view, the list records an anchor. Such commits include a page put in or dropped above, a height change above, rows inserted at the top, and a refresh. The anchor is the first row whose top is in view, and its offset from the viewport's top.
2. **After** layout, in `useLayoutEffect` before paint, it moves `scrollTop` so that row's offset is unchanged. This generalises what `useStickToBottom` does by `data-turn-id`.

**New rows at the newest edge**

- **The reader is at that edge** (within 4 px): the rows are shown and the view stays at the edge.
- **The reader has scrolled away**:
  - the rows are held, and an "N new" pill shows (the feed's `heldBack` and the conversation's New messages pill, merged);
  - nothing moves under the reader;
  - the pill brings them in and goes to the edge.
  - With **Reduce motion** on, it jumps instead of scrolling smoothly.

**At most ~10 pages kept**

- **What is kept.** Pages are kept by their start cursor. The list keeps at most 10 contiguous pages (`MAX_PAGES` = 10) around the view: 300–500 rows at today's page sizes, a few MB at most.
- **Dropping a page.** When the reader moves on, the page furthest from the view is dropped: its rows, heights and keys. The list keeps:
  - its row count;
  - its measured total height (or the estimate);
  - its two boundary cursors.
- **Spacers.** They span dropped pages and pages not yet read. The scrollbar reflects the whole list when the backend gives a `total`. Without one, the scrollbar grows as pages are read, as today.
- **Coming back.** Scrolling back into a dropped page refetches it by its cursor. The page shows skeleton rows of its known height, so nothing jumps, then measures and anchors.
- **Refresh.** A refresh (a backend event) re-reads only the kept pages, by their cursors, never from the start. That ends two problems:
  - today's truncation to 200 rows after a refresh (`readFirst`'s `MAX_PAGE` limit);
  - Processes' read of every loaded page on each change.
- **The 40-list memory** in `paged.ts` (`KEPT`) keeps only the first page and the scroll position for each key, never every row read. Coming back to a screen shows its first page at once, as today.

**Pinned items outside the window**

- **The `pinned` slot** is drawn above the windowed rows, never virtualised and never counted in the stream's `aria-posinset`. It holds:
  - the feed's pinned needs;
  - a thread's held asks;
  - a conversation's question or working line, which sit below the newest turn, so in the bottom slot.
- **Section labels** are rows of their own: the feed's day labels, Bot's day and topic dividers, the rail's sections. The current section's label also shows as a sticky overlay, so it stays visible when its row is outside the window.
- **The focused row is always mounted**, even outside the window, so it never loses focus (see Accessibility).

**⌘F and jump-to across pages that aren't loaded**

- **A page's own content.** The webview's native find can't see rows that aren't mounted. Every windowed list with text gets the app's find bar (`FindBar.tsx`, AJ-E3402) and searches in the backend, never only the rows loaded.
- **Locating a match.**
  - The backend answers each match with a cursor that places it: `{ key, cursor }`, the cursor of the page holding it. For a conversation this is the turn's offset, which `conversations_find` already returns (`FindHitInfo.offset`). For Bot, `bot_find` returns turn ids and will return their `(at_ms, id)` keyset. For the feed it is a post's sort key.
  - Going to a match drops the pages kept, reads the match's page (and one either side), and places it in the middle on estimated offsets. Then it measures, corrects, marks the match and focuses it.
  - A "Back to the newest" pill returns to the edge.
- **What this replaces.**
  - `useConversationFind`'s paging-in up to `PAGES_MAX` 400 pages.
  - `bot-store`'s `reachMatch` loop of up to 50 pages.
  - These are the two biggest ways memory grows today.

**Accessibility**

- **Roles.**
  - Lists use `list` / `listitem`.
  - The feed keeps the W3C feed pattern: `role="feed"`, `article` posts with `aria-posinset`, and `aria-setsize` set to the total or −1 when it isn't known.
  - Tables and trees use `grid` / `treegrid` with `aria-rowcount` (the whole list) and `aria-rowindex` (each row's place in it), as `ProcessTree` does.
  - Conversations are a `log`-like list of turns. New turns are announced politely, in batches, as the feed already does (one announcement per 30 s at most).
- **Keyboard.**
  - Roving `tabindex`: one row takes Tab.
  - ↑ and ↓ move by row, drawing the row first, as `stepPastEdge` and `PagedList` do.
  - Page Up and Page Down move by one view.
  - Home and End read the first or last page by cursor, then focus its edge row.
  - Load more stays as a visible fallback where pages load by scrolling (PAT-LST-2).
- **Focus kept.** The focused row is never unmounted while focused, even outside the window. If its page is dropped, its row is kept as a single pinned row. When rows change, focus stays on the same row id, never on the same index.
- **Announcements.** "Loading earlier messages…" and "30 more posts" use `aria-busy` and one polite status line. Nothing is said for each row.
- **Never hidden from assistive technology.** Spacers are `aria-hidden`. An unloaded page is never in the accessibility tree as empty rows. The set size says how many there are.

### 5.3 The backend cursor and limit contract

Every command whose list can grow takes a `PageRequest { cursor, limit }` and answers a `Page { items, next_cursor, total }`. The cursor is the keyset `SortKey` of `paging.rs`. The limit is clamped to 1–200, with 50 by default (`MAX_LIMIT`, `DEFAULT_LIMIT`). This is today's contract. The shared list needs three additions:

1. **A direction.** `PageRequest.direction: "older" | "newer"` (default `older`), and `Page.prev_cursor`. A dropped page can then be refetched from either side, and a bottom-anchored list can read newer pages after a jump.
2. **Locate.** Every list that has find or jump-to answers each hit with the cursor of its page:
   - `conversations_find` already does (its offsets);
   - `bot_find` adds the `(at_ms, id)` keyset;
   - the feed's find and filter answer with the post's `SortKey`.
3. **Live changes keep their place.** A list that changes while shown either:
   - sends deltas by row id, as the conversation feed does (ADR-0024's upserts); or
   - lets the UI re-read its kept pages by their cursors.
   It never answers a re-read with "the first N rows".

**Commands that move onto this contract:**

- **Their own cursors, to `PageRequest`/`Page`:**
  - `bot_page` (its `before_ms` + `before_id`);
  - `messages_thread`, `messages_threads`, `messages_docs` (their own cursors);
  - the history cursor of `tasks_detail`;
  - `conversations_earlier`, whose offset keyset is already right; it keeps its type and gains the same shape.
- **Allow lines marked "TO PAGE"**, which get paged:
  - `projects_list`, `overnight_summary`, `port_inventory`, `switch_graph_overview`, `cloud_backup_list`, `account_audit`, `retention_preview`;
  - `cost_rollups`' rows.
- **The two UI-side gaps:**
  - `instance_replay`'s transcript moves onto the follow and earlier pair over the stored file, and the dialog reuses S3's reader;
  - `switch_moves` gains a `conversation` filter, and its caller passes the cursor.
- **`bot_memories`** is paged before D-169's learned memory lands: by kind, newest first, with its search on the backend.

### 5.4 The terminal's fixed scrollback cap

- **Lower the range.** `TERMINAL_SCROLLBACK_RANGE` in `settings_policy.rs` becomes **500–10,000**. The default stays 5,000.
  - A stored value above the new maximum is clamped on read. Settings › Sessions says so once.
  - 10,000 lines × 160 columns is about 19 MB for each terminal (estimate).
  - Past about 10,000 lines, the 512 KB ring can't restore them anyway, so a higher setting only promised memory, not history.
- **The setting's hint** says what it costs: "Each terminal keeps up to 10,000 lines (about 20 MB)."
- **A terminal that isn't shown is disposed.** This covers a session page left, or the inspector switched to another session. Its view is replayed from the ring when it shows again, as `terminal_snapshot` already allows.
  - The cap on terminals mounted at once is the number on screen plus its own windows. The conversion checks, by test, which views keep an xterm mounted today (`WorkPanels.tsx`, `RightInspector.tsx`, `TerminalWindow.tsx`, `SignInCard.tsx`) and that no session has two mounted terminals that aren't shown.

### 5.5 The regression guard

- **UI lint `scripts/growing_list_lint.py`.** It is wired into `verify-static` and CI beside `env_read_lint.py` and has a `--selftest`.
  - **What fails.** A `.tsx` file in `ui/src` (tests excluded) that renders JSX with `.map(` over an array from a growing source, unless it renders through `WindowedList`. The growing sources are:
    - `useWindowedPages` or `usePagedList(...).items`;
    - the stores named in its source list (`bot-store` turns, `conversation-store` turns, the messages pages, the feed stream);
    - a command result whose Rust type is a `Page<…>` or whose `ipc_audit.allow` line is "TO PAGE".
  - **The allowlist.** `scripts/growing_list_lint.allow` lists `path:symbol` and why the list stays small, for example "the pools: one per project". It only shrinks, a stale line fails, and it starts with every unconverted row of this inventory, each with its J20 row number.
- **Backend: `scripts/ipc_audit.py` gains three checks.**
  1. A command whose allow line says "its own cursor" or "paged by its own keyset" is listed as debt, with the release that removes it.
  2. Every UI caller of a `Page`-returning command passes a cursor variable, never only `page: null` or a literal first page, unless the allow line says first-page-only and why. This catches `switch_moves` and `ScheduledWorkSection`.
  3. `PageRequest::limit()` is the only way a limit is read (no raw `request.limit` in a command body).
- **A vitest guard for each converted list.** It renders the list on 5,000 synthetic rows, scrolls the test kit's box from end to end, and asserts that `[data-row-key]` mounted is under 200 at every step. It counts only, with no wall clock, so it runs in the normal gates.

### 5.6 The proof for each list type

| List type | Fixture | End to end |
|---|---|---|
| Top-anchored stream | Home feed, **5,000 posts** of every kind, with day sections, the away divider and pinned needs | Top → bottom → top |
| Bottom-anchored conversation | A session, **2,000 turns** with tool calls, folds, images, code and a 20,000-line call output | Bottom → top → bottom, then ⌘F to a match in the oldest 10 % |
| Bottom-anchored Bot | **1,000 Bot turns** over 60 days, with topics and cards | Bottom → top → bottom, then find |
| Thread | **3,000 pool messages** in one thread | Bottom → top |
| Table and tree | Processes with **5,000 rows**; Tasks with **5,000**, a plan of 1,000 | Top → bottom, Home and End |

Fixtures come from the dev bridge and preview seeds. They are generic, with no real names.

**What each run checks:**

- **Mounted rows.** Under ~200 rows (`[data-row-key]`, pinned rows included) at every scroll step.
- **Memory.**
  - The heap is stable after 10 full scrolls. In Playwright's Chromium, the run uses CDP: it collects garbage, then reads the heap after scrolls 1 and 10. The heap after scroll 10 is within +10 % of scroll 1, with no upward trend.
  - At most 10 pages kept, read from the list's debug state.
- **Steadiness.**
  - Insert 30 rows at the newest edge while the view is in the middle: the anchor row's offset changes by ≤ 1 px.
  - Change a height above the view: the same.
- **Jump.** Going to an unloaded match puts it in view, marked and focused, with ≤ 10 pages kept.
- **Keyboard and focus.**
  - Page Up, Page Down, Home and End reach both ends.
  - A focused row scrolled far away is still focused, and ↓ goes to the next row.
  - axe passes on the list.
- **60 fps.**
  - Frame times are sampled with `requestAnimationFrame` during a scripted wheel scroll, **only on the load-gate harness** (`just load-gate`, `AJ_LOAD_GATE=1`, `ui/tests/visual/load.spec.ts`), with frame time at p95 ≤ 16.7 ms.
  - Normal gates assert counts and the heap trend only, never a wall clock.
- **Before and after.** Every number is taken on today's build first, then on the converted one:
  - rows mounted at the end of the scroll;
  - heap after scrolls 1 and 10;
  - p95 frame time;
  - IPC reads per refresh (Processes).

  They are recorded in the J20 evidence manifest. The load gate quotes the measured values, never the targets (QUALITY's rule).
- **By hand in the real app (WKWebView).** On the reference Mac, scroll each of the five list types end to end 10 times, and read the WebContent process's memory in Activity Monitor before and after. A Playwright Chromium heap is not WKWebView's.

### 5.7 The conversion order (worst first), and the files they share

| Step | What | Shares files with |
|---|---|---|
| **0** | **The shared list.** `components/PagedList.tsx` → `components/WindowedList.tsx` (and the `PagedList` wrapper); `lib/list-window.ts` (from `lib/rail-window.ts` and `PagedList`'s math); `lib/paged.ts` → `useWindowedPages` (pages kept, refetch by cursor, the 40-list memory keeps first pages only); `paging.rs` (`direction`, `prev_cursor`); the lint and the `ipc_audit` checks, with the allowlist naming every unconverted row. Every list already on `PagedList` (W2–W5, W18, U1–U3, U5) gets the page limit through this step and is re-tested. | Everything after it |
| **1** | **A session's conversation** (S3): bottom-anchored mode; `TURNS_KEPT` and `applyEarlier` replaced by the page limit (no more jump after Show earlier); ⌘F jumps by cursor. | `LastMessages.tsx`, `conversation-store.ts`, `conversation-feed-state.ts`, `useConversationFind.ts`, `useStickToBottom.ts`: shared by the session page, `DrivenPanel.tsx`, the switcher's subagent pane and `SubagentsTab.tsx` |
| **2** | **Replay** (S5) on S3's reader; `instance_replay` → follow and earlier over the stored transcript. | Step 1's files, plus `ReplayDialog.tsx` and `history.rs` |
| **3** | **The Home feed** (S1): cards as rows, day labels as section rows, pinned needs in the pinned slot, `heldBack` as the shared "N new" hold, `useAutoPage` gone. D-169's X-style feed is built on this, so it goes in the same pass. | `HomeFeed*.tsx`, `use-feed-stream.ts`, `feed-rollup.ts`; the hold logic with step 1 |
| **4** | **Bot's thread** (S2): `bot_page` → `PageRequest` with direction; `bot_find` returns keysets; `reachMatch` gone. | `BotConversation.tsx`, `bot-store.ts`: shared by `BotPage.tsx` and `BotDock.tsx`; bottom-anchored mode with step 1 |
| **5** | **Pool messages** (S6, S7, S8): the `messages_*` cursors → `PageRequest`. | `ThreadView.tsx`, `MessagesView.tsx`, `SharedDocs.tsx`, `features/messages/views.rs`; bottom-anchored mode with steps 1 and 4 |
| **6** | **Tasks** (W9–W12): columns, plans (tree flattened to rows, as `SubagentTree`), pool and session lists. | `TaskBoard.tsx`, `TaskCard.tsx`, `TaskTree.tsx`, `PoolTasks.tsx`, `TaskRow.tsx`, `features/tasks/views.rs` |
| **7** | **Processes** (W14: pages kept and refetched by cursor) and **cleanup history** (W15). | `useProcessRows.ts`, `ProcessTree.tsx`, `HistoryView.tsx`; fixed-row mode with `SubagentTree.tsx` |
| **8** | **What Bot remembers** (A9): `bot_memories` paged, then the shared list. **Before D-169's learned memory ships** (ADR-0042). | `BotMemories.tsx`, `BotMemoryParts.tsx`, `features/bot/memory.rs` |
| **9** | **The tail:** Moves (U6: the `conversation` filter and the cursor), ended watches (A6), reminders (A7), projects (W20), the away summary (A4), the port map (W16), the switch graph (U7), cloud backups (U8); the AI log's command when it gets a screen (A11). | Each its own screen; all on step 0 |
| **10** | **The terminal cap** (S9). It is independent and small (`settings_policy.rs`, `TerminalView.tsx`, `SessionsSettings.tsx`), so it can go at any time, in parallel with step 0. | None |
| **11** | **A call's Show all** (S4): fixed-height monospace lines in the shared list. | `CallDetail.tsx`; step 1's reader |

Each conversion removes its line from the lint's allowlist, so the list of unconverted rows only shrinks. Steps 1–5 share the bottom-anchored mode and its anchoring. Prove them together on the conversation fixture first, then the Bot and thread fixtures.

## 6. As built (2026-12-03: the terminal, step 0, step 1, the guards)

- **The terminal (S9).** `TERMINAL_SCROLLBACK_RANGE` is 500–10,000; a stored value outside it is clamped on read (`scrollback_in_range`) and by the terminal (`applyTerminalPrefs`); Settings › Sessions says "at most 10,000 (about 20 MB for each terminal)". Disposing a terminal that isn't shown is not built yet.
- **Step 0.** `lib/list-window.ts` (the math; the rail's `windowOf` goes through it), `lib/use-list-window.ts` (the windowing: estimates, measuring with a `ResizeObserver` bounded to mounted rows, one view of overscan and at least 6 rows, anchoring by row key worked out from offsets in the same frame, top and bottom edges, a kept row), `components/WindowedList.tsx` (`PagedList` re-exports it), `components/windowed-keys.ts` (↑/↓, Page Up/Down, Home, End, focus kept), `lib/paged.ts` + `lib/paged-spans.ts` (`useWindowedPages`: `KEEP_PAGES` 10, pages let go above kept by cursor and read again by it, reading on until they meet the kept rows; a refresh reads the kept pages again from the first kept page's cursor, as many rows as they held, so a list scrolled past 200 rows no longer shrinks and snaps back). Every list that was on `PagedList` (W2–W5, W18, U1–U3, U5) takes the limit.
  - **Offsets** are rebuilt in one pass when heights change, not a Fenwick tree: with at most 10 pages kept a list holds a few hundred rows, so a pass is microseconds and a tree would only add code.
- **Step 1 (S3).** The conversation store keeps at most `TURNS_KEPT` (10 pages of 30) around the reader (`setReader`): above, only how many were let go (read again by the first kept turn's offset); below, each page's start and size (`gap`, read again by the next page's start) while the newest stay followed (`tail`). `useTurnWindow` windows the session page's and the driven panel's turns (the switcher's subagent pane and the Subagents tab draw through `LastMessages`). ⌘F reaches a far match with `reach` (60 turns a read, pages furthest from it let go) and draws its turn through the window.
  - **No backend contract change was needed for steps 0 and 1.** Keyset cursors only go forward, so a page let go above is read again by its own stored start cursor, and a page let go below by the last kept page's next cursor; a conversation's offsets already read a page from either side through `conversations_earlier` (before the next page's start). `PageRequest.direction` and `Page.prev_cursor` wait for the first list that jumps into the middle of a keyset list without having read the pages before it (the feed's find, step 3; Bot, step 4).
- **The guards.** `scripts/growing_list_lint.py` (+ `.allow`, in `verify-static` and CI) and the three `ipc_audit.py` checks (`until <release>` on own-cursor lines, `first-page`, `raw-limit`; `PageRequest::limit_or` for the feed's own page size).
- **Step 2 (S5, Replay).** `instance_replay` answers the session's steps, switches and processes, and its transcript's size and sha256 (hashed a chunk at a time); its text is gone from the answer. `instance_replay_page` reads a page of turns before an offset through the conversation feed's own reader and redaction (`feed::file_page::read_page`), no follow. The dialog reads it through a `FeedSource` with its own `earlier` and draws it with `useTurnWindow`.
- **Bot's pages (wave 4).** `bot_page` takes a `PageRequest`; each turn carries its `cursor` (the keyset that reads the turns before it), so `bot-kept` reads above the oldest kept turn and the pages let go below by cursor.
- **Step 4 (S2, Bot's thread).** `bot-kept.ts` keeps at most 200 turns (10 pages of 20) around the reader; pages let go below are read again by `bot_page` before the next page's first turn (`bot-reread.ts`), so `bot_page` needed no direction either: turns are only added at the newest end. Find (`bot-find.ts`) reaches a match in either direction by its `at_ms`, letting go as it goes. `BotConversation` draws rows (day, topic, turn with its watch card, the pages let go below) through the bottom-anchored window. A run's steps (`BotStatus`) are on `WindowedList`.
- **Step 3 (S1, the Home feed).** `HomeFeedList` draws the feed's rows (away digest, day labels, posts, folded lines) through the top-anchored window in Home's scroll; each row is an article of the feed (or a day label), keyed by `data-row-key`. `useFeedStream` keeps 10 pages; `useAutoPage` is gone (the window reads the next page near the end; Load more stays).
- **Step 5 (S6, S7, S8, pool messages).** The threads and shared documents read through `useWindowedPages` over their commands' own cursors and draw in `WindowedList`; a thread reads its pages newest first and draws oldest first through the window. Wave 4 moved them onto `PageRequest`: `ThreadsPage`, `ThreadPage` and `DocsPage` hold a `Page` (the storage sequence keyset as an opaque `SortKey` cursor, `paging.rs` `before_seq` and `page_by_seq`), so no own-cursor debt is left.
- **Step 6 (W9 to W12, Tasks).** `components/WindowedRows.tsx` windows a list whose rows draw their own `<li>`; the board's columns, a pool's and a session's tasks use it. The plan's tree is flattened to rows (each fold, its stories, the tasks read under it, Show more) and windowed. W13 (wave 4): `tasks_detail` holds the history's first page (a `Page` of 20) and `tasks_history` reads the older ones by its cursor; `TaskHistory` draws them through `WindowedList`.
- **Step 9, in part.** `switch_moves` takes a `conversation` and filters before paging (the bug: a conversation's page read the newest 50 of every conversation); the Moves lists page by cursor in `WindowedRows`. Ended watches and reminders are on `WindowedRows`. Wave 4 paged the rest: `port_inventory` (rows a `Page`, `PortMap` on `WindowedRows`), `cloud_backup_list` (a `Page`, newest first; the Restore list on `WindowedList`), `switch_graph_overview` (a `Page` of works, only the page's works walked; `SwitchGraph` on `WindowedRows`, Overview reads one), `overnight_summary` (its rows a `Page`, the counts over all; Home reads one row, it only needs the window), and `projects_page` (search and recency order; the agent tools' project switches on `WindowedList`). `projects_list` stays whole for the rail, which needs every project; the Projects screen windows that held list (`WindowedRows`, no Show more).
- **Step 11 (S4).** `WindowedLines` draws a call's Show all (output and diff) through the window in its own 480 px box.
- **Terminals not shown (S9).** A session page holds one terminal, its own: moving to another session lets the first one's go (proved by test). A tab switch keeps it mounted, hidden, by AJ-E1533's gate (instant, never replayed); unmounting it there was tried and taken back.
- **Step 8 (A9, What Bot remembers).** Each group (names, what matters, notes) draws its memories through `WindowedRows`, a page of 40 at a time from the memories held; a door's memory is kept in the first page and brought into view (`WindowedRows`' `revealKey`).
- **Step 7 (W14, W15).** `useProcessRows` keeps its pages with their cursors (`paged-spans`): Load more reads one page, at most 2,000 rows kept, the top let go and read again by cursor near the start, a change reads only the kept pages. `ProcessTree` draws the rows let go as room. Cleanup history is on `useWindowedPages`, its table windowed with spacer rows.
