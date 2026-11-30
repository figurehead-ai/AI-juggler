# Commits, pull requests and the task-close note: what each tool keeps (AJ-E3706, the D-106 pass)

> 2026-11-30, 0.5.4, Opus. This is AJ-E3706 R5's research pass, run before any build. D-106's standing order: before calling a capability a gap, look for undocumented routes and record the findings. The standing rule "read unless impossible" (2026-11-28) also applies.

**Method.**
- **Structure only.** Real stores on this Mac were read for structure only: key and column names, structural enum values (a PR's `state`, a part's `type`), counts and file names.
  - No message, prompt, command text, repository name or PR title of the maintainer's was read or written down.
  - SQLite stores were opened `?immutable=1` (read-only, no `-shm` or `-wal` written).
  - Content checks belong in the build's fixtures.
- **Docs:** the vendors' public pages.
- **Paths** are written `~/…`.

## The question

The feed should say what an agent shipped: "opened PR #142 in web-app", "3 commits on feat/export", "finished the task, note: CSV and JSON both covered".

AJ-E3706 as written proposed:
- a `git log` at each session end;
- an automatic `gh pr list --author @me` for pull requests;
- a new `close(summary)` task tool.

The question for each supported tool is what it already keeps locally, so AI Juggler reads that first, keyless and without a network call.

## What each tool keeps

| Tool | Commits | Pull requests | Task close / wrap-up | Reader today |
|---|---|---|---|---|
| **Claude Code**: the CLI, and the Claude app's Code tab (the same transcripts) | Bash `git commit` tool calls with their results; `gitBranch` on every line | **`pr-link` lines** in the transcript: `{type, prNumber, prRepository, prUrl, sessionId, timestamp}` | `system` / `stop_hook_summary`; the task list (`task_lists.rs`, AJ-E3708) | the turn reader (commands); **`pr-link` not read** |
| **Claude app**: its record of each Code-tab session | `writtenBranches[]`, `branch`, `sourceBranch`, `worktreePath` | **`prs[]`** in `claude-code-sessions/<account>/<org>/local_<id>.json`: `{prNumber, repo, host, provider, url, branch, baseRef, state, own, autoFix}`, with `state` OPEN, MERGED or CLOSED, **kept current by the app** | `postTurnSummary {status_category, status_detail, needs_action}`, `turnWrapUp.description`, `lastTurnReport` | records read for Auto-fix (`claude_app_automation.rs`) and states (`claude_live.rs`); **`prs` not read for the feed** |
| **Codex**: the CLI and the app | `commandExecution` items `{command, aggregatedOutput, exitCode}`; **`threads.git_sha, git_branch, git_origin_url`** (the checkout at the thread's start) | `gh pr create` commands with their output; the GitHub connector's `create_pull_request` MCP calls | `task_complete.last_agent_message`; `thread_goals` (objective, status `complete`) | the turn reader (commands); `codex_goals.rs`; **`git_sha` not read** |
| **ZCode** | tool `part`s (commands with output); `session.summary_additions/deletions/files` | commands only; `session.share_url` is ZCode's own share link, not a PR | `session_target` (objective, status `complete`); `todo` | the store reader (AJ-E3705 Part C) |
| **OpenCode** (1.x store) | the same family store as ZCode | commands only (its GitHub agent runs in CI, not on this Mac) | `todo` | the store reader |
| **Muse Code** | commands from `session.jsonl` (exit not read yet: AJ-E1616 R2) | commands only | the agent's words | the session reader (AJ-E1616) |
| **Kimi Code, Grok Build, Hermes** | their commands, once their readers land (AJ-E1617, AJ-E1618, AJ-E1619) | the same | the same | not built: the folder's git is their only source until then |
| **Any tool** | the session folder's git, read-only | — | — | `worktree.rs` (status only) |

### Evidence

**Claude Code, `pr-link`.**
- **On this Mac:** 60 transcripts under `~/.claude/projects/` touched in the last 20 days were read for line `type` and key names only. They hold 26,236 `pr-link` lines with the keys above. A session writes its link more than once, so a reader dedupes by repository and number.
- **The behaviour is documented, the line's format isn't.** The CLI reference, accessed 2026-11-30, describes `--from-pr`: "Open the session picker filtered to sessions linked to a specific pull request … Sessions are linked automatically when Claude creates the pull request".
- **Guards:** a format check (the five keys, `prUrl` an `https` URL whose path ends `/pull/<n>` or `/merge_requests/<n>`) and a fixture. A line of another shape is skipped, never guessed.
- **Same lines in the app:** the Claude app's Code tab writes the same transcripts (`cliSessionId`, AJ-E3705), so this one reader covers both.

**Claude app, `prs[]`.**
- **Counts:** 33 records under `~/Library/Application Support/Claude/claude-code-sessions/`; 26 have `prs`, with 127 PR entries (107 `MERGED`, 19 `OPEN`, 1 `CLOSED`, all provider `github`).
- **The app keeps the state current itself.** That is what its Auto-fix rule reads (`claude_app_automation.rs::fixes`), so a merge or a close can be told without asking GitHub.
- **No time per PR.** A PR entry has no timestamp, so a state change is told at the time AI Juggler saw it ("is merged, seen 9:58 AM"), never as a merge time.
- **Profiles:** a profile started with its own `--user-data-dir` keeps its records under that folder (the profile launcher's rule). The reader takes the instance's home, as `claude_app_family::records_of` already does.

**Codex.**
- **`~/.codex/thread_history_1.sqlite`, `thread_items`:**
  - 305,554 `commandExecution` items, with keys `command`, `cwd`, `aggregatedOutput`, `exitCode`, `durationMs`.
  - 385 of them run `git commit` and 97 run `gh pr create` (counts from a `LIKE`; no text read out).
  - 6 `mcpToolCall` items call the GitHub connector's `create_pull_request`.
  - 1,035 items carry a `/pull/` URL.
- **The rollouts** (`~/.codex/sessions/…/rollout-*.jsonl`) carry the same items (`event_msg` / `item_completed`).
- **`~/.codex/state_5.sqlite`, `threads`:** `git_sha`, `git_branch`, `git_origin_url`, the checkout when the thread started. With it, "commits since it started" is exact: `git rev-list <git_sha>..HEAD`, not a time guess.
- **`~/.codex/goals_1.sqlite`, `thread_goals`:** `objective`, with `status` one of active, paused, blocked, usage_limited, budget_limited or complete.
- **No PR state record** was found in any Codex store.

**ZCode and OpenCode.**
- **ZCode's `~/.zcode/cli/db/db.sqlite`:**
  - `session` has `share_url`, `summary_additions`, `summary_deletions`, `summary_files` and `summary_diffs`.
  - `session_target` has `objective` and a `status` that can be `complete`.
  - `todo` holds statuses (68 completed, 16 in progress, 60 pending).
  - `session_task_link` is empty.
  - Part types: `tool` (12,282), `text`, `reasoning`, `step-start`/`step-finish`, `compaction`, `file`, `timeline`.
- **No table records a commit or a pull request.** They show up only as the agent's commands.
- **OpenCode 1.x** is the same store family (`docs/research/tool-turn-history.md`).

**Muse, Kimi, Grok, Hermes.**
- **Muse:** its record kinds (from the vendored echo log, `crates/juggler-adapters/tests/muse_fixture/`) hold no git or PR record, so commands are the route.
- **Kimi, Grok, Hermes:** neither the documented wire nor the session files name a git or PR record (their research pages). Commands are the route once the readers land.

### Searched and not found
- AI Juggler has no Git setting today. A search of the app's setting keys found only `projects_git_status`, a dev-bridge route. R2's premise ("the existing Git setting allows it") doesn't hold.
- `gh` runs today only on a click, to look up a task's linked issue or pull request (`features/tasks/issues.rs`). It has a 10 s timeout and runs the user's own `gh` with its own sign-in.

## The design call: keyless first, no automatic `gh`

Under "decide by the goal" and "enhance, never replace", I amend AJ-E3706 as follows. The task records the refinement.

1. **Pull requests come from what the tools keep.**
   - **Where they're read:**
     - Claude Code's `pr-link` lines (CLI and app);
     - the Claude app's `prs[]`;
     - for every tool whose commands are read, a `gh pr create` (or `glab mr create`) command that succeeded, with the URL in its output;
     - Codex's GitHub connector calls.
   - **No automatic network call.** The automatic `gh pr list` is dropped:
     - it needed a setting that doesn't exist;
     - it would make a network call by itself;
     - it would find PRs the session didn't open.
   - **Merged or closed:**
     - From the Claude app's own record, where it keeps one.
     - Elsewhere, looked up only when the user opens the PR's menu, through the existing `tasks/issues.rs` lookup, which already accepts a PR link.
     - Never on a timer.
2. **Commits, in two kinds:**
   - **The session's own:** a `git commit` command that succeeded, its `[branch sha] subject` line read from the head of its output. Said as "committed".
   - **The folder's:** read once at the session's end.
     - **When:** only when no command of the session was read for commits (a tool whose reader isn't built, or Last messages off).
     - **How:** `git log` read-only in the session's folder. With Codex's `git_sha` it is the exact range since the start; otherwise `--since=<start>` and `--until=<end>`.
     - **Words:** "N new commits on <branch> while it ran", never "it committed", because the folder's git can't say who made them.
3. **The task-close note needs no new tool.**
   - **What already happens:** `task_update` with `status: done` and a `note` already writes a `noted` row and the `status` row, in one transaction at one time (`storage/tasks.rs`, `update`).
   - **The gaps:**
     - The feed reads only `verb = 'status'` (`storage/feed.rs`).
     - The tool's description offers `note` only for release and send-back.
   - **The build:**
     - The description invites a closing note when a task is done or in review.
     - The feed's task item joins that note: the same task and time, or else the newest `noted` row since the task's last claim. That is one lookup on `idx_task_events_task`.
     - A separate `close(summary)` would duplicate `task_update`.
   - **No schema change.** `task_events` stays append-only, as its triggers enforce.

## What the feed shows

| Item | From | Words (`feed-words.ts`) | Level | Rollup / click |
|---|---|---|---|---|
| A turn's post gains what it shipped | the turn's own commands and `pr-link` lines (`facts.shipped`), under the same gate as the turn's other facts (Last messages on) | "…Opened PR #142 'Add the export button' in web-app; committed 2 (a1b2c3d Fix the login race)". The title only when the `gh pr create --title` carried one. | inherits the post's | inside the post |
| **PR** (G-b), kind `pr` | opened: the first time a turn or record shows it; merged / closed: the Claude app record's state change, at the time it was seen | "Claude Code · Work Max opened PR #142 in web-app" · "PR #142 in web-app is merged" | L1 opened, L0 merged | one card per PR (`coalesce: pr:{host}/{repo}#{n}`); ↗ opens the PR's `https` URL (GitHub, GitLab, Bitbucket hosts only), and the session |
| **Commits** (G-a), kind `commits` | the folder's git at the session's end (only as above) | "4 new commits on feat/export in web-app while it ran" | L0 | into the session's finished card, or per project per hour; click opens the project's Git |
| **Task done**, with its note (P1 + G5) | `task_events`: `status → Done` and its `noted` row | "builder-2 finished **Wire the export button** in the Release pool. Note: “CSV and JSON both covered.”" | L0 (L1 when a review is wanted) | per pool per hour, as today |
| Auto-fix (an addition the record makes possible) | the Claude app record's `autoFix` on an open PR | "The Claude app is watching PR #142's checks (Auto-fix)": on the PR card's meta line, not an item of its own | — | inside the PR card |

**Storage.**
- **Notices (kinds `pr` and `commits`, no schema change):**
  - A PR opened is one Earlier notice keyed `pr:{host}/{repo}#{n}:opened`.
  - Each later state is one keyed `…:{state}`.
  - The feed coalesces them into one card, so nothing is rewritten.
  - The folder's commits are one notice per session end, `commits:{session}`.
- **Turn facts** aren't stored. They're read with the turn, as AJ-E3705 reads every turn fact, kept by the file's stamp.
- **The session's commit count** may also land in the ending's `facts` (AJ-E3704's G7 column, an unknown key kept), so the finished card can say it without a second read.

## The build plan (after this pass)

1. **The adapter's declaration.**
   - **What:** AJ-E3708's excerpt-source declaration gains `Shipped`: commits and pull requests from the tool's own data.
   - **Who declares it:** Claude Code (transcripts, and the Claude app's records for its desktop kind), Codex, ZCode, OpenCode and Muse.
   - **Enforced by:** conformance check 17.
   - **No tool check outside the adapters.**
2. **One shared parser:** `crates/juggler-adapters/src/common/shipped.rs`.
   - **Input:** a command, its exit (when known) and the first 2 KB of its output.
   - **Output:** a commit (`git commit` → `[branch sha] subject`) or a PR (`gh pr create` / `glab mr create` → its URL).
   - **Pure,** with fixtures for `-C dir`, `&&` chains, a failed commit, `--amend`, a PR on GitHub Enterprise, and a GitLab MR.
   - **Muse's rule:** with Muse's exit unread, a commit counts only when its output line is there.
3. **Readers:**
   - **Claude Code:** `pr-link` from the transcript tail it already reads (dedupe by repository and number).
   - **Claude app:** `prs[]` through `claude_app_family`, which the index scan already reads.
   - **Codex:** command items and GitHub connector calls; `threads.git_sha` as the start.
   - **ZCode, OpenCode and Muse:** their stored turns' commands through the parser.
4. **The feed:**
   - `facts.shipped` on turn posts.
   - The `pr` notices, written by the conversation index when a turn or record first shows a PR or a record's state changes.
   - The `commits` notice at a session's end: the folder's git, bounded by a hard 2 s timeout, off the main thread, only under `os_prompts::may_read`.
5. **Tasks:** `task_update`'s description, the feed's join, and the bridge's tool test for a done-with-note update.
6. **Words and checks:**
   - `feed-words.ts` and the three item types, in both themes.
   - Tests on a fixture repository (a commit, a merge, a detached head, no repository).
   - A test that nothing runs `gh` by itself.
   - A test that Last messages off reads no transcript for shipped facts (the folder's git and the app record's numbers still show).
7. **The lab walk** (the evidence line): a throwaway repository with one commit and one pull request opened by an agent on the lab account. Its GitHub sign-in in the lab profile is the maintainer's part (the sign-in sitting, D-107). Never a real repository.

**Performance.**
- Turn facts ride the existing turn reads and their stamp cache.
- The record is already read by the index scan.
- The only new process is one `git log` per session end, and only where no command was read.
- Nothing runs on a timer.

**Privacy.**
- Repository names, branch names, PR titles and commit subjects are shown locally only and redacted like every turn fact (D-14). They are never sent anywhere.
- The only network path is the user's own `gh`, on a click, as today.
