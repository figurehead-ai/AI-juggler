# Devon: staff engineer running ten-plus sessions in parallel

Kept from I1 §2 and I2 `devon.md`, sharpened with 2025–26 evidence. Source IDs refer to [sources.md](sources.md).

## Persona (one page)

- **Who:** 41. Staff engineer at an 80-person startup. Judges tools like infrastructure. (I1 §2, I2)
- **Setup:**
  - employer-paid Claude (two Max 20x seats, "Team A" and "Team B") and ChatGPT Business with Codex, plus Cursor;
  - a 64 GB laptop and a second Mac at home;
  - 10–20 agent sessions a day across four services. (I1 §2)
  - Parallel sessions and subagents are exactly what burns weekly limits fastest, by the vendor's own account (U3 staff reply; U1).
- **Goals:**
  - triage agents like CI, not babysit them;
  - see which of fifteen needs him;
  - keep the machine from grinding. (I1 §2)
- **Daily triggers:**
  - the morning after an overnight run: he queues work at night and reviews in the morning (U2 "overnight almost exclusively"; U14);
  - a burst of parallel starts;
  - the fan spinning;
  - end of day with work still open. (I1 §2)
- **What he knows:**
  - everything about git, worktrees, process tables.
  - His words: "agent", "session", "repo", "service", "stuck", "hung", "proc", "PR", "blocked". (I1 §2)
- **How he talks to an assistant:**
  - like a ticket queue: imperative, abbreviated ("overnight?", "first one", "kill them");
  - expects context carried between turns (C3).
  - Will test it with an edge case on purpose `[assumption]`.
- **Frustrations:**
  1. An agent that asked a question at 01:14 and waited seven hours (I1 §2 diary). Public echoes: a permission prompt missed for 10+ minutes (U9); 15–20 min a day finding the waiting one (U10).
  2. Can't tell "working" from "hung": a spinner with no output, pressing Enter to see if it's alive (U18).
  3. Leftover processes eating memory (I1 §2).
  4. Agents committing each other's half-done changes (U9).
  5. Silent overnight failures, like a cron that swallowed an auth error (U14).
- **Doesn't care about:** cost per token (his employer pays); hand-holding. (I1 §2)
- **Today, without AI Juggler:** tmux and worktrees, `ps` and notify scripts, Slack DMs to himself as an inbox, a status list per agent (U10), tried Claude Squad and Conductor. (I1 §2)

## Data setup (fixture spec)

**Now:** Thursday 8:02 AM local, America/Chicago. Quiet hours 11 PM–7 AM.

| Kind | Records |
|---|---|
| Apps / profiles | Claude Code CLI: **Team A** and **Team B** config folders. Codex CLI (ChatGPT Business). Cursor. Claude app, one profile **Work**. |
| Accounts | **Team A** (Claude Max 20x): 5-hour out since 6:30 AM, resets 11:30 AM; weekly 88%, resets Friday 6:00 PM. **Team B** (Claude Max 20x): 5-hour 12%; weekly 40%, resets Monday 9 AM. **ChatGPT Business** (Codex): 5-hour 30%; weekly 25%. |
| Projects | **api**, **web**, **billing-svc**, **infra** |
| Sessions (overnight) | **login-flow** · api · Claude Code · Team A: waiting on Devon since 1:14 AM. Question: "The session-refresh test needs a real Redis. Can I add a docker-compose service, or should I mock it?" |
| | **dark-mode-tokens** · web · Codex CLI: finished 3:40 AM. Last turn "212 tests pass". |
| | **retry-backoff** · billing-svc · Claude Code · Team B: failed 2:20 AM, process exited 137 (killed). Last turn mid-test-run. |
| | **tf-cleanup** · infra · Claude Code · Team B: working, but no output since 4:05 AM; process alive, CPU near 0. App state: looks stuck. |
| | **rate-limit-mw** · api · Codex CLI: finished 5:10 AM, opened PR #482. |
| | **e2e-flake** · web · Claude Code · Team A: out of usage since 6:30 AM. |
| | 44 ended sessions over 7 days across the 4 projects. One of them, **redis-cache** (api · Claude Code · Team A, ended last Monday), mentions Redis. |
| Pools / tasks | Made by Devon: **Release 3.2**. Members: login-flow, rate-limit-mw, dark-mode-tokens, e2e-flake. Tasks: 2 done; "rate limiting" in review (PR #482); "session refresh" and "logout everywhere" blocked on login-flow; "changelog" ready. Plus 4 automatic project pools, one per project, each holding its project's sessions: api (12), billing-svc (11), infra (11), web (12), as the Pools cards count them. |
| This Mac | 64 GB, memory pressure high. 3 left-behind processes from yesterday's ended **snapshot-fix** (web): vitest workers, 3.6 GB in all. 41 processes from live sessions. |
| Fleet | 1 other Mac paired, **studio**: offline since Tuesday. |
| Reports | Yesterday 6:00 PM. 7:00 AM (first after quiet hours): "Overnight: login-flow asks you about Redis (since 1:14). retry-backoff failed (exit 137). tf-cleanup looks stuck. e2e-flake: Team A out. 2 finished: dark-mode-tokens, rate-limit-mw (PR #482)." |
| Memory | **Empty.** Nothing told. Learn from what I do is on; nothing noticed yet (new install, 3 days). |
| Watches / reminders | None |
| Rules / servers | Claude Code in api uses 2 MCP servers (github, postgres): Bot has no read of these (I5 §4) |

## Single questions (30)

| # | They type | Cap | Screen | A good answer |
|---|---|---|---|---|
| D1 | what happened overnight | reports, time | Home | **Facts:** needs first: login-flow has waited since 1:14 (about 7 h) with the Redis question. Then trouble: retry-backoff failed 2:20 (exit 137), tf-cleanup looks stuck since 4:05, e2e-flake hit Team A's limit at 6:30. Then finished: dark-mode-tokens (212 tests), rate-limit-mw (PR #482). **Shape:** "6 ran overnight: 1 needs you, 3 in trouble, 2 finished." Then grouped rows. **Annoys:** successes first; a paragraph per session (U14: failures are what get missed). |
| D2 | what needs me first | needs, advice | Home | **Facts:** login-flow: 7 h waiting, and it blocks 2 Release 3.2 tasks. Then retry-backoff (failed). **Shape:** one pick plus why, then the next. **Annoys:** no ranking reason. |
| D3 | why did billing die | sessions | Session: retry-backoff | **Facts:** failed 2:20 AM; the process exited 137, which means it was killed, often for memory. Memory pressure was high (if recorded). Its last turn. **Shape:** what's known, then what's a guess, said as a guess (C11). **Annoys:** a confident root cause the records don't hold. |
| D4 | is terraform stuck or just slow | sessions | Session: tf-cleanup | **Facts:** looks stuck: no output since 4:05 (4 h), process alive, CPU near 0. **Shape:** verdict first, then the 3 signals. **Annoys:** "It's working" because the process is alive (U18). |
| D5 | find the session where i was fixing login in api | sessions | Bot | **Facts:** login-flow (api), waiting on you. **Shape:** one linked row, plus older matches under "Show all" if any. **Annoys:** sending him to ⌘K instead of answering. |
| D6 | how many sessions are waiting on me | counts, needs | Home | **Facts:** 1, login-flow. **Shape:** "One: login-flow." **Annoys:** counting failed or out-of-usage sessions as waiting. |
| D7 | how many sessions do i have | counts | Bot | **Facts:** 6 from last night still listed as open or not acted on (1 waiting, 1 stuck, 1 out of usage, 1 failed, 2 finished), and 44 more ended this week. Say what "have" counted. **Shape:** number with its meaning. **Annoys:** a bare "50". |
| D8 | which ones are still running | sessions | Home | **Facts:** only tf-cleanup, and it looks stuck. e2e-flake is paused (out of usage). login-flow is waiting, not running. **Shape:** "Just one, and it looks stuck." **Annoys:** listing all 6. |
| D9 | whats eating my laptop | this-mac | Home | **Facts:** memory pressure high. 3 left-behind vitest workers from yesterday's snapshot-fix hold 3.6 GB. Live sessions' processes ranked by memory. **Shape:** cause first, then rows. **Annoys:** "Check Activity Monitor." |
| D10 | is it safe to kill the vitest stuff | act, this-mac | This Mac (Processes) | **Facts:** yes, they belong to snapshot-fix, which ended yesterday, and no live session uses them. Bot can't stop them yet; **Clean up** in Processes does. **Shape:** "Yes, they're left over from …", then the place. **Annoys:** "I can't advise on that." |
| D11 | how many processes are running | counts | Bot | **Facts:** 44: 41 from live sessions, 3 left behind. Say they're processes, not sessions. **Shape:** number plus the split. **Annoys:** calling them "working" (I6's wrong-verb check). |
| D12 | start api and web on whichever account has room | act, advice | Home | **Facts:** Bot can't start sessions yet. Team B has room (5-hour 12%, week 40%); Team A is out until 11:30. **New session** with Team B. **Shape:** the pick first, then the control. **Annoys:** "Starting…" |
| D13 | which account is closest to the weekly cap | usage | Accounts | **Facts:** Team A: 88% of its week, resets Friday 6 PM. **Shape:** one line. **Annoys:** answering about the 5-hour window. |
| D14 | will team A make it to friday | usage, advice | Accounts | **Facts:** at this week's pace, an estimate (say so). 12% left for about 34 h. The 5-hour window is out now. **Shape:** "Probably not at this pace", then the numbers. **Annoys:** precision theatre. |
| D15 | whats blocked in the release pool | pools, tasks | Pools: Release 3.2 | **Facts:** session refresh and logout everywhere, both blocked on login-flow's Redis question. **Shape:** 2 rows plus the cause once. **Annoys:** saying "tasks" without the pool. |
| D16 | How many pools? | counts, pools | Pools | **Facts:** he made 1, Release 3.2. AI Juggler also keeps 4 automatic project pools, one per project, each holding its project's sessions. **Shape:** two sentences. **Annoys:** "5 pools"; "1 pool" with no mention of the others. |
| D17 | whos in the release pool | pools | Pools: Release 3.2 | **Facts:** 4 sessions: login-flow (waiting), rate-limit-mw (finished), dark-mode-tokens (finished), e2e-flake (out of usage). **Shape:** rows with state. **Annoys:** names without states. *(Pool members aren't a row kind yet, I5 §4: watch this.)* |
| D18 | whats in review | tasks | Pools | **Facts:** "rate limiting", PR #482 from rate-limit-mw. **Shape:** one row. **Annoys:** "No tasks in review" because the screen isn't Tasks. |
| D19 | which PRs did agents open overnight | reports | Home | **Facts:** 1: #482 (api), opened 5:10 AM by rate-limit-mw. **Shape:** one row. **Annoys:** counting commits as PRs. |
| D20 | busier than yesterday? | compare, time | Home | **Facts:** sessions started or finished overnight vs yesterday's daytime. Numbers from the records only. **Shape:** "About the same: 6 vs 7." **Annoys:** a vague "Yes, it was a busy night!" |
| D21 | whats the studio doing | fleet | Bot | **Facts:** studio is paired but offline since Tuesday; no sessions there. **Shape:** one line. **Annoys:** "I don't know what studio is." |
| D22 | which mcp servers does api use | howto | Session: login-flow | **Facts:** Bot can't read servers yet. Where to see them (the guide's Rules and servers page). **Shape:** honest one-liner plus a link. **Annoys:** an invented list (a known gap, I5 §4). |
| D23 | how do i get pinged when something waits more than 10 min | howto | Home | **Facts:** from the guide: notifications for "waiting on you", or a watch. Plus: reports already flag a question that waited 10 minutes. **Shape:** 2 steps plus a link. **Annoys:** a 6-step tour. |
| D24 | watch terraform and tell me when it moves | act (watch) | Session: tf-cleanup | **Facts:** a watch card: "Tell me when tf-cleanup has new output or finishes", with **Watch** to confirm. **Shape:** the card. **Annoys:** "Done!" with no card. |
| D25 | whats in your memory? | memory | Bot | **Facts:** nothing yet. He hasn't told Bot anything, and in 3 days Bot hasn't noticed a pattern. How to add one ("Remember: …"). **Shape:** 2 sentences. **Annoys:** "I don't have memory"; inventing items. |
| D26 | do you log what i ask | about-bot | Bot | **Facts:** questions and answers stay on this Mac in Bot's conversation; Clear deletes them. Nothing is sent. **Shape:** "Only on this Mac", then the control. **Annoys:** vague privacy-speak. |
| D27 | is codex down or is it me | sessions, howto | Home | **Facts:** what AI Juggler sees: Codex sessions overnight finished fine (dark-mode-tokens 3:40, rate-limit-mw 5:10); nothing failed on Codex. Bot can't check the provider's status page [gap]. **Shape:** verdict from records first. **Annoys:** a guess at provider status. |
| D28 | how long has login been waiting | time, needs | Home | **Facts:** since 1:14 AM, 6 h 48 min. **Shape:** one line. **Annoys:** UTC. |
| D29 | standup summary for the release pool, 3 bullets | reports, pools | Pools: Release 3.2 | **Facts:** 2 done; rate limiting in review (#482); 2 blocked on login-flow's Redis question. **Shape:** exactly 3 bullets. **Annoys:** 5 bullets; a heading. |
| D30 | kill everything thats left over | act | This Mac | **Facts:** Bot can't stop processes yet. **Clean up** stops the 3 left-behind vitest workers (3.6 GB) and leaves live sessions alone. **Shape:** one sentence plus the control. **Annoys:** pretending to act. |

## Conversations

**D-C1 · Morning triage (Home)**
1. "overnight?" → the D1 answer, in short form.
2. "first one" → login-flow: the Redis question, quoted, with 7 h waiting. "first one" means the first item Bot listed.
3. "why's it waiting" → it asked whether to add a docker-compose Redis or mock it, and needs his call. "it" resolves to login-flow.
4. "what's it blocking" → 2 Release 3.2 tasks: session refresh, logout everywhere.
5. "ok and the stuck one" → tf-cleanup: no output since 4:05, process alive, CPU idle. Open it, or watch it.

**D-C2 · The laptop (Home)**
1. "fans are going nuts" → memory pressure is high. The top cause is 3 left-behind vitest workers (3.6 GB).
2. "which ones" → the 3 processes, with PIDs and sizes, from snapshot-fix (ended yesterday).
3. "are those from live stuff" → No. snapshot-fix ended at 5:48 PM yesterday, and no live session uses them.
4. "kill them" → Bot can't yet. **Clean up** in Processes stops exactly those 3.
5. "fine where" → the link to Processes (This Mac's **Clean up** opens it on Needs attention). snapshot-fix's row there has **Clean up (3)…**, which stops exactly those 3. Nothing is preselected: no link selects processes.

**D-C3 · Count, then correction (Pools)**
1. "how many pools" → he made 1, Release 3.2. AI Juggler also keeps 4 automatic project pools, one per project.
2. "no i mean ones i made" → 1: Release 3.2. Bot doesn't repeat the explanation.
3. "whats in it" → 4 sessions and 6 tasks, with states.
4. "who's on the blocked stuff" → nobody is working them. Both are blocked on login-flow, which waits on Devon.

**D-C4 · Empty memory, then remember (Bot)**
1. "what do you know about me" → nothing yet, and why (nothing told, nothing noticed in 3 days). One example of what to say.
2. "remember: api is the one that matters, and no pings at night" → two items kept: "api matters most"; "no notifications at night". For the second, Bot adds that quiet hours are already 11 PM–7 AM, so nothing pings at night now. It doesn't change a setting.
3. "what do you know about me now" → the 2 items (or 1 plus the setting he confirmed), with where to edit.
4. "actually drop the night thing" → the note is forgotten. Quiet hours are a setting, not a memory, so they stay as they are, with a link.

**D-C5 · Find, the one before, act (Bot)**
1. "where was the redis thing" → login-flow (asks about Redis now) and redis-cache (last Monday). Both rows, the current one first.
2. "the one before that" → redis-cache: Monday, api, ended, with its last turn.
3. "which account was it on" → Team A. "it" resolves to redis-cache, the last one named.
4. "move login to team B" → Bot can't move yet. **Switch account…** on login-flow, with Team B preselected. login-flow is waiting on him, so the move can carry the pending question.

## Mood and tone

| Case | They type | A good answer | Annoys |
|---|---|---|---|
| Angry | "7 HOURS. it asked a question at 1am and sat there. whats the point of this app" | "login-flow waited from 1:14. The 7:00 report flagged it, but nothing pinged you overnight: quiet hours were on, so nothing pings until 7." Then: "Its question: …", with **Open**. Then, once: how to be pinged for long waits even in quiet hours. | Defending the app; "I understand"; skipping the question he must answer. |
| Rushed | "stuck?" (on Home) | "tf-cleanup looks stuck: no output since 4:05. Nothing else is." | Asking which session. |
| Pasted error | "Killed: 9\nnpm ERR! code 137\nnpm ERR! signal SIGKILL" + "this the billing one?" | "Yes. retry-backoff (billing-svc) exited 137 at 2:20 AM: killed, most likely out of memory (memory pressure was high then)." Then the session link. | A general SIGKILL tutorial; not tying it to the record. |
