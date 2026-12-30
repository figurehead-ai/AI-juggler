# ADR-0042: Bot reports and observed memory: one cross-account report built on the digest, report preferences the user confirms, and learning from what the user does

> **Working on Bot? Read [How we make Bot better](../design/bot-strategy.md) first (D-203, D-204).** We recognize what the question is about, search memory, the world model, reasoning questions, guidelines and data by meaning and through the graph, and give the model tools that can do the same. The rest is up to the model. No code ever decides, checks, blocks or changes what Bot answers. Where this page says otherwise, that page wins.

**Status:** Accepted (2026-12-03). The coordinating session reviewed the design, its six UX calls and the 3-row rule for report posts (J23: the report text, one expandable status line, an action line only when there is an action). The maintainer answered the two questions left (2026-12-03, "Yes to both"): V60 adds `bot_reports` and `world_observations` (create-only, IF NOT EXISTS, safe to run again under H51, with its own test; its number rechecked across every branch before it is committed), and learning is on by default with the Settings switch to turn it off. The UI surfaces in §10 are built after their mocks, in both themes, are shown to the maintainer.
**Date:** 2026-12-03
**Deciders:** the maintainer (D-169: the direction, the triggers, the default filter, learning from behaviour); Opus (design); the coordinating session (review of this ADR and of V60)
**Serves:**
- [D-169](../review/decision-log.md) (the ruling, binding scope); D-132 (the digest's purpose: consolidate, summarise, tweet-like, every so often); D-157 (AI on by default where an engine runs; the support gate stays hard); D-160 (on-device names, never secrets); D-37 (no other process's environment); D-14 (secrets hidden); D-117 and D-126 (calm attention levels; rich making-and-editing surfaces); D-123, D-136 and D-153 (Bot never changes anything by itself; one Bot; drafts the user saves); D-127 (never show what can't be used); D-144 (Bot is AI only); D-168 (no testing provenance in UI words);
- [ADR-0036](./0036-digest-and-watches.md) §1 (the digest), which this ADR **turns into the report's fact layer** (§3);
- [ADR-0037](./0037-memory-and-context.md), **amended**: §1.1's kinds, §1.3's write gate, §1.8's backup table, §9's What Bot remembers (§6 and §7 here);
- [ADR-0038](./0038-world-model-engine.md), **amended**: the kind pack's `behaviour` nodes and one link (§7.4);
- [ADR-0039](./0039-one-scheduler.md) (the report's triggers and slots are schedules);
- [ADR-0040](./0040-bot-agent-harness.md) (the report is a harness run: tools, sub-agents, the answer check, a budget row), **extended**;
- [ADR-0041](./0041-ai-broker.md) (lanes 3 and 4).

## Context

**The ruling (D-169, 2026-12-03).** The maintainer wants the feed to read like X, with one more filter, "Bot reports", as its default beside every other filter, All included; reports that come "every once in a while, in a smart way, either when there is something super important or certain times of day or when certain amount of progress has accumulated, whichever reaches first"; a "bot summary from all accounts", "one feed filter which is true calm … like a true assistant"; a report writer that knows projects, tasks and apps, has its own tool in Bot chat to adjust how it reports and its own memory of what the user wants, likes, dislikes and pins, and reads general Bot memory. On learning: "every interaction with bot from user is updating bot world model about the user: behaviour, preferences, memory, rules, what user likes and doesn't like, what user cares … that is how real human assistants operate, they watch and adjust."

**What HEAD has, which this design rests on:**

- **The digest** (AJ-E3712, `features/digest/`, about 3,000 lines with tests; ADR-0036 §1):
  - `scheduler.rs`: pure and event-driven; every 15 to 30 minutes while agents work (by how many are active), a minute after a notable event, never sooner than 5 minutes after the last, none while the user is away and one on return. Its due time is published to the one scheduler as a transient `At` (ADR-0039 §11.4).
  - `runtime.rs` `gather` and `turn_facts.rs`: per changed agent, the facts of the window (states, endings, processes left, crashes, pool messages, task moves, each turn that ended with its tests and, while Last messages is on, the agent's excerpt).
  - `rollup.rs`: the non-AI digest, deterministic, every agent accounted for, needs and failures first.
  - `lines.rs`: the model picks each calm agent's line from that agent's checked clauses (on by default, D-157).
  - `store.rs`: one `digest` record per window on ADR-0037's store, 30 days; `source.rs`: the feed's `agent_digest` item; `wrong.rs`: This is wrong.
- **The harness** (ADR-0040, steps 7 to 16 built): typed read tools, refs, sub-agents, the answer check (`written::decide_with`, `environment::check`, `usage::check`, the support gate), background jobs in slices on the scheduler (`bot_jobs`, `bot_job_steps`, V59). Steps 17 to 19 (chips and the `＠` picker, the live step list, the job UI) wait on their mock. Since ed1a0bf71 the loop's compiled default is off until the real-model gate passes through it on Apple's model (6 of 12 there on 2026-12-01). *(Superseded in 0.5.6: the loop is Bot's only path on every engine, never off; see ADR-0040's amendment of 2026-12-05.)*
- **The broker** (ADR-0041): one generation at a time, lanes 1 to 4, lanes 3 and 4 paused while the Mac is busy, capped at `BG_OUTPUT_MAX` (192 tokens) a generation, with a burst allowance.
- **Memory** (ADR-0037, V54): `memory_records` with text kinds checked in Rust (a new kind needs no table rebuild), one `KindWriter` per owner, supersede, forget with `secure_delete`, the AI log; the feed's More or Less like this is already a `preference` record (slot `feed`, AJ-E3713, `features/feed/commands/prefs.rs`).
- **The world model** (ADR-0038, V56, `gyrus`): the pack already declares `user`, `preference` and `behaviour` kinds and the `prefers` and `behaves` links; nothing writes `behaviour` yet.
- **The feed's filters** (`ui/src/lib/feed-chips.ts`): All, Needs you, Sessions, Tasks, Pools, Switches & limits, This Mac, then the state chips and the App, Account, project and pool picker.

**What is missing.** The digest posts every 15 to 30 minutes per agent: that is the feed's busiest calm item, not a calm summary. Nothing summarises across Accounts, Apps and projects together; nothing waits for "enough happened"; there are no times of day. The user can't tell Bot how to report. Bot remembers only what the user says or asks (ADR-0037 §2.4: inferred notes stay an off-by-default Beta); it notices nothing of what the user does.

## Decision

### 1. One report, across everything

A **Bot report** is one feed post that summarises, across every Account, App and project, what happened since the previous report: what needs the user, what stopped, what finished, what moved. It is written by Bot through the harness (§4), every sentence cited to records, labelled **Written by AI**, checked before it is shown (§5).

- **One post at a time, never per agent.** A report replaces the digest's per-window, per-agent post (§3). Seven agents and three Accounts are one post.
- **Its shape** (the post's words are code's where the facts are code's, D-157):
  1. **The needs lines**, code-written from templates (ADR-0036 §1.5 rule 1, kept: an L2 or L3 need, a failure, an Account out, get no model words): "web-app asks you: which migration to keep", "Account 2 is out · resets 4:00 PM".
  2. **The summary**, Bot's words: at most 3 sentences, at most 280 characters together, each with its cites ("api and docs finished their test fixes; web-app is still on the login form").
  3. **Per group, folded:** one checked line per project (or Account where no project applies), from the sub-agents (§4.3), behind "Show more".
  4. **The footer:** "Checked against 23 records", opening the run's step list (ADR-0040 §10).
- **A report is never a need.** Needs stay pinned on top of the feed with their own notifications (D-117); the report mentions them in normal ink with a link.

### 2. When a report is written: whichever comes first

The report's trigger state is the digest's scheduler, extended (§3). It hears what the digest hears (the observation bus, the session rows, task and pool events) and keeps a **window**: from the end of the last posted report to now.

#### 2.1 The three triggers

| Trigger | Fires when | Settles | Lane |
|---|---|---|---|
| **Important** | a new L3; a needs-you that matters (an L2 need unanswered for 10 minutes, or at once when it is about something the user cares about: a stated focus or an observed "cares about" of medium confidence or more, §7); work stopped (a session crashed, failed, ended with an error, or looks stuck past the watch catalogue's stuck threshold; a pool with open tasks and no progress for 30 minutes; keep-alive gave up); an Account out (D-160's code verdict, its first crossing only) | 60 s, so a burst is one report (the digest's `NOTABLE_DELAY_MS`) | 3 |
| **Scheduled** | a time of day: by default 9:00 AM, 1:00 PM and 6:00 PM local, every day; changed through report preferences (§6) | — | 4 |
| **Progress** | accumulated work reaches 10 points: a finished turn 1, a task closed 3, a session done 3, a linked pull request read as merged 5 (the tasks' issue links, `tasks/issues.rs`) | 3 minutes with no new progress, at most 15 after crossing | 4 |

- **A scheduled time with nothing new posts nothing.** A slot within 45 minutes after a posted report folds into it.
- **Return from away** (the digest's `set_away`): nothing is written while the user is away; on return, one report covers the whole window at once ("While you were away"), whatever triggers fired meanwhile.

#### 2.2 Debounce, gaps and caps

- **Gaps:** at least 20 minutes between two reports; an Important one may come 5 minutes after the last (the digest's `MIN_GAP_MS`).
- **One at a time:** a trigger while a report is being written widens the next window (the digest's rule).
- **A daily cap of 12 reports;** past it only Important ones are written. A report preference may lower it.
- **The window is at most 36 hours;** a longer gap (the Mac asleep over a weekend) is reported as counts per project, then the newest day in full.

#### 2.3 Quiet hours and active hours

- **Quiet hours** (the user's notification setting, by reference, ADR-0039 §2's `window`): no report is written; the first report after them covers the night. The needs' own path still applies (pinned on top; their notifications by their own rules, "Even during quiet hours" included).
- **Active hours from a report preference** ("no reports before 9") work the same way for reports only.

#### 2.4 On the one scheduler (ADR-0039)

- Handler `bot_report`, owner the report module, payload `{trigger, window_end_ms}`:
  - **the trigger state's next due time** as a transient `At`, not user-visible, as the digest's is today;
  - **each scheduled time** as a `Calendar` row (`daily at 09:00`), `user_visible`, `created_by: app`, titled "Bot report", in the Schedules list (ADR-0039 §6), with its `window` from quiet and active hours, missed policy `RunOnce` (one report on launch covers what was missed).
- **A report is a background run** of ADR-0040 §6 (§4), so its slices run on the same scheduler and resume after a restart. A report run more than 2 hours old ends `interrupted`, and its window rolls into the next report.

### 3. What the digest becomes

The report is **built on AJ-E3712's digest, not beside it.** One window, one fact gatherer, one store of facts, one notification path:

| Digest part | Becomes |
|---|---|
| `scheduler.rs` (adaptive 15 to 30 minute cadence, notable at a minute) | **The report's trigger state.** It keeps `heard`, `set_away`, `take`, `defer`, the window and the transient `At`; the 15 to 30 minute cadence is removed; it gains §2's three triggers, gaps, cap, and quiet and active hours. Still pure, on the caller's clock. |
| `runtime.rs` `gather` and `turn_facts.rs` | **The report's facts**, unchanged, now served as the read tool `window_facts` (§4.2). Every report run starts with them. |
| `rollup.rs` | **The report's evidence and its needs lines.** It is computed for every report window and stored with it; its needs, failures and Account lines are the report's code-written lines (§1); it is what the check reads, and the baseline the gate compares against. Without an engine it is still posted (§3.1). |
| `lines.rs` (the model picks each calm agent's line) | **Retired.** The report writer (§4) replaces it. |
| `store.rs` (one `digest` record per window) | **Kept, as the facts of a report's window.** One `digest` record per report window, linked from the report (`bot_reports.digest_subject`, §8). The record is no longer a feed post. |
| `source.rs` (the `agent_digest` feed item) | **Replaced** by the report's feed source, `bot_report`. Digests written before this change stay visible under All until they expire (30 days). |
| `wrong.rs` (This is wrong) | **Kept**, now on a report's sentences, into the same feedback log. |
| The notification ("The digest", off by default) | **Renamed "Bot reports"**, still off by default; its text is code-composed from counts and names, never Bot's words (ADR-0036 §1.7): "Bot report · 3 finished · 1 needs you". The 60-second batch and consolidation stay in the notifications module. |
| Router job `Digest`, broker lane 4 | Job `Report`: lane 3 for an Important report, lane 4 otherwise (ADR-0041 §3's table gains the row; `lane_of` and its test). |

#### 3.1 Without an engine

With no engine routed for reports (no AI set up, or the loop's gate not passed on this Mac's engine), Bot doesn't write reports (D-144: Bot is AI only):
- **the Bot reports filter is not shown** and the feed opens on All (D-127);
- **the rollup is posted under All at the report's triggers**, as AI Juggler's summary, never labelled Bot or AI, so a Mac without AI keeps D-132's consolidated summary.

### 4. The report writer: a harness run

#### 4.1 The run

- **A `background` run** in `bot_jobs` (ADR-0040 §6), started by the `bot_report` handler, never by a model.
  - Its **goal is the app's own words** for the window ("Report on 9:00 AM to 1:00 PM; trigger: scheduled"), never the user's and never an agent's.
  - Its **conversation** is Bot's **Reports** topic, one per Mac, made with the first report: `bot_jobs.conversation_id` needs one, and it is where the user reads reports in Bot and replies to them (§10).
- **Its budget row, `report`** (ADR-0040 §2.2's table gains it; a build-time test checks it against each window): 24 model steps, 40 tool calls, 6 sub-agents (at most 2 at once), 5 minutes of work, 60,000 tokens, 6 errors.
- **Lanes:** its steps go through the broker in lane 3 for an Important report and lane 4 otherwise. Each generation stays under `BG_OUTPUT_MAX`. That is why the report's own words are short, and why each group is written by its own sub-agent (§4.3).
- **The run offers no Draft tools.** A report never drafts a watch, a reminder, a memory or a preference: drafts come only from the user's own words in a turn (ADR-0040 §3.3).
- **Report runs don't count against the 50 kept background jobs.** Their `bot_jobs` rows are pruned after 7 days; the post keeps its "Checked against N records" count, and its step list then says the steps are no longer kept.

#### 4.2 Context through the harness tools

The run's first step is **seeded by code** with `window_facts` (below) as its `last_result`, so every report starts from the same facts the rollup used. The model then reads more through the existing tools:

| Tool | In a report run |
|---|---|
| `window_facts` (**new**, Read, Heavy) | `{window, group?: ref}`: the digest's `gather` and `turn_facts` for the window, as rows with refs, grouped by project, App and Account, needs first. It is the digest's code exposed as a tool, with one implementation. |
| `history`, `search_records`, `get_record`, `feed_item` | as ADR-0040 §3.4 |
| `tasks`, `pools` | tasks closed or blocked and pool progress in the window |
| `account_usage` | each Account's state (out, near, resets), with D-160's verdict and check |
| `session_turns` (on-device only) | a session's turns in the window, words only while Last messages is on |
| `world` (on-device only), `memory_recall` | general Bot memory (notes, the user's names for things, focus) and observed preferences (§7), read like any memory |
| `report_prefs` (**new**, Read, Cheap) | the stated report preferences and the observed ones, each as a row with a ref (§6) |
| `note`, `delegate`, `answer` | as ADR-0040 §2 |

- **Stated report preferences are also core context:** code renders them into the run's `instructions` section, at most 150 tokens, never dropped. The top observed "cares about" and "likes" are rendered there too, at most 80 tokens, with their confidence.
- **What code enforces is never left to the model:** scope preferences ("only web-app") filter `window_facts`, `history` and `search_records` in this run by code, so out-of-scope records are never offered. Active hours are the scheduler's. Emphasis ("more on failures") and length go to the model as instructions, and the check holds the order (§5).

#### 4.3 Map and reduce, by sub-agents

- **One sub-agent per group** with changes in the window (a project, or an Account where no project applies), at most 6, ranked by needs, then by the user's cares-about, then by activity. Groups past 6 are counted by code ("and 2 more projects with small changes").
- **Each sub-agent** gets its group's ref and `window_facts` for that group, reads further as it needs (`session_turns`, `tasks`), and returns checked sentences (ADR-0040 §5: an unverified summary returns refs only).
- **The parent** writes the summary from the sub-agents' checked sentences and its own reads, then calls `answer`.

### 5. Cited, checked, and what happens when a report fails its check

#### 5.1 Citations

As Bot's answers cite (ADR-0040 §2.6): every sentence carries the refs it rests on; code turns them into links from each record's `Cite`. A sentence with no refs is refused in a report: the general route has no place in one.

#### 5.2 The check

Each sentence passes ADR-0040 §2.6's check (`written::decide_with` over the cited rows, `environment::check`, `usage::check`, the echo check, the support gate of D-149 amendment 2: support, not only no contradiction), plus the report's own rules:

1. **Scope:** every cited record is inside the stated scope preferences; one outside fails the sentence.
2. **Counts by code:** a number in a sentence ("4 sessions finished") must equal the count code makes over the cited rows.
3. **Time words** ("this morning", "since 1 PM") must fall within the report's window, checked against `clock_env`.
4. **No acting or promising:** nothing that says Bot, AI Juggler or anyone did or will do something for the user (ADR-0034 §7.2 step 6's stems).
5. **Emphasis held:** with "more on failures" stated, a failure in the window is in the needs lines or the first sentence.
6. **No secrets:** the D-14 pass leaves the text unchanged.

#### 5.3 When a report fails

- **The ladder:** a failed draft is retried once, sampled, with the reasons in plain words (D-149). Sentences that still fail are dropped: never shown, never rewritten by code. A group line that fails is left out of "Show more".
- **The report is not posted** when no summary sentence passes, when more than half of them were dropped, or when the engine fails. **An unchecked report is never posted, and no partial report is passed off as complete.**
- **Amended (D-182, 2026-12-06):** when the model's drafts fail but the window has news, the report is posted in code's own words instead: one line a news record, each citing it, true of its records by construction and checked like any draft, with no model named. The gap line stays for a window with nothing code can say. (The real engine on Dev dropped both drafts for `no_refs` and `claim`, and the user got only the gap line.)
- **Amended (D-182 item 6, 2026-12-06): the retry is the model's single call.** The loop drafts first on every engine (D-175). When it gives nothing to check, or its draft fails the check, the retry is the single-shot writer on the same model: one call that writes a sentence for each of the report's lines (D-172). Code's own lines come only after that. Why: on Apple's model the loop wrote 0 of 11 reports. Its prompt can't hold the report's lines where the model reads them first (the goal keeps 600 characters, and `here` about 150 tokens), so it called tools and answered "I couldn't find any records". With the retry, the model wrote 11 of 11. The loop's first step now also gives the lines with each record's handle (`runtime::report_lines`); before, it showed raw session ids, which the answer can't cite. The lines are the run's smart context (`Goal::context`, sent in the `world` section), and a run on this Mac has three steps (`budget::REPORT_ON_DEVICE`). On Apple's model the loop then wrote 6 of 11 reports and the single call 5.
- **The window carries forward:** the next report covers it.
- **Under the Bot reports filter, a quiet gap line** written by code, not by Bot, stands in its place: "No report for 1:00 PM · what happened is under All", linking to All for that window. It has no AI label: it states a fact.
- **Logged:** the refusal goes to the AI log (`report.refused`, with codes and counts) and is counted in the accuracy round (D-157).

#### 5.4 The post's labels and reactions

- **Written by AI** on the post (the existing AI tag), and **This is wrong** per sentence (`wrong.rs`, kept on this Mac).
- **Reactions:** **Useful**, **Not useful**, **Less like this**, **Pin**.
  - **Less like this** is the existing feed lean (a `preference` record, slot `feed`, group `report`, scoped to what the post was mostly about). It is a stated preference: the user said it.
  - **Useful** and **Not useful** are one reaction per report (`bot_reports.reaction`).
  - **Pin** keeps the report at the top of the Bot reports filter, under pinned needs, without expiry until unpinned.
  - Every reaction is also an observation (§7.1).
- **Ask Bot** on a report attaches the report's chip (`r:<id>`, a feed item ref, ADR-0040 §7); `feed_item` reads a report's sentences and cites, so "why did you say web-app stopped?" is answered from them.

### 6. Report preferences

#### 6.1 Their own memory section

Report preferences are `preference` records with a new slot, **`report`**, on ADR-0037's store: stated by the user (authority user, confidence 1), supersede-only, forgettable, one current record per slot and scope. Subject key `report:<slot>:<scope hash>`. They are shown as their own group in What Bot remembers, **How Bot reports** (§10). Their labels are `SettingLabel`s, so they travel as settings in backups (ADR-0037 §1.8).

| Slot | Example words | What code does with it |
|---|---|---|
| `scope_only` / `scope_skip` (a project, App, Account or pool, by id) | "only web-app", "leave docs out" | filters the run's reads (§4.2); the check's scope rule (§5.2) |
| `active_hours` | "no reports before 9", "nothing after 7 PM" | the report schedules' `window` |
| `times` (up to 6 times, with days) | "a report at 8 and at 5 on weekdays" | the `Calendar` rows (§2.4) |
| `triggers` (Important, Scheduled, Progress: each on or off; progress fewer or more) | "only when something important happens" | the trigger state |
| `emphasis` (more or less, from the closed set: needs, failures, finished work, tests, changes, tasks, pools, usage) | "more on failures", "less about usage" | instructions; the check's emphasis rule |
| `length` (short, normal, detailed) | "keep them short" | instructions; the summary's sentence cap (1, 3 or 5) |
| `daily_cap` | "at most 4 a day" | the trigger state's cap |

#### 6.2 The `report_prefs` tool pair

- **`report_prefs`** (Read, Cheap): the stated preferences and the observed ones, labelled apart, as rows with refs. It is offered in every Bot turn and in report runs, so "why are there no reports about docs?" is answered from the record.
- **`draft_report_prefs`** (Draft, ADR-0040 §3.3): `{changes: [{slot, subject?: ref, value}]}`. It returns a `ConfirmDraft` that the window shows as a confirm card. **It writes nothing.** Code checks every field before the card is shown, as D-153 checks a watch's:
  - the slot is in the closed set;
  - a subject is a ref issued in this run, or resolved by code from the user's own words in this message (⌘K Search's `find_records`), never from the model's words or an agent's;
  - a time is read by code from the user's words (`schedule::remind_draft`'s reader);
  - a value is in the slot's range.

  A draft whose arguments trace only to agent-written text is refused (ADR-0040 §3.3).
- **Only the user's Save writes.** The card reads, for example, "Bot reports: only about web-app · Save · Change · Cancel". Save runs one command, `report_prefs_save`, which in one transaction writes the records through the memory writer (source `bot_card`) and updates the report schedules. **Bot never changes a preference by itself** (D-123, D-136). Settings and What Bot remembers edit the same records directly (source `settings`).
- **Drafts in a turn wait for ADR-0040 steps 17 to 19.** Today a run's drafts are off (`RunCx::drafts`) until the card UI lands.

#### 6.3 The writer reads all of Bot's memory

Besides its own section, the report writer reads general Bot memory through `memory_recall` and `world`: the user's names for things (aliases), their notes, their focus, and observed preferences. Report preferences outrank observed ones; a stated preference always wins over an observed one on the same subject (§7.3).

### 7. Observed memory (amends ADR-0037 §1.1, §1.3, §1.8 and §9; ADR-0038 §2 and §6)

#### 7.1 The signals

What the user does is recorded as **observations**: typed, text-free events with ids, codes and numbers only. **Never a transcript, never the words of a question, never an agent's text.**

| Signal | Recorded when | Subject |
|---|---|---|
| `asked` | a Bot turn ends (only while Remember what I ask is on) | each entity the question resolved to, and the kinds it asked about (not its words) |
| `pinned`, `unpinned` | a post, a report or a memory is pinned or unpinned | the post's entities and its feed group |
| `opened` | a post's target, a report's cite, or a session from a notification is opened | the entity, the feed group |
| `dismissed` | a notification or a need is dismissed, a post is marked done | the entity, the feed group |
| `useful`, `not_useful` | a report's reaction | the report's main entities and groups |
| `more_like`, `less_like` | the feed's lean (already a stated preference) | the lean's group and scope |
| `wrong` | This is wrong | the item's entity and group |
| `pref_saved`, `pref_removed` | a report preference saved or forgotten | its slot and subject |
| `ignored` | a report was on screen for 2 s or more (`seen_ms`) and nothing was opened or reacted to within 24 hours (written by the derivation pass, §7.2) | the report's main entities and groups |
| `unlearn` | the user forgot an observed preference (§7.3) | the forgotten preference's subject and stance |

- **The feed groups** are the lean's existing groups (`prefs.rs` `GROUPS`: finish, failure, need, switch, usage, task, pool, mac, watch), with `report` in place of `digest`.
- **Where they live:** the table `world_observations` (§8). It is the world model's input, in the same database and under the same writer, not the AI log. The log is an audit trail, never a source for a model (ADR-0037 §7.3), and its spine can't be deleted on request.
- **Why not one gyrus node per signal:** observations are events, hundreds a day, and they would flood walks and the in-memory index. The graph holds their aggregates (§7.2).
- **Kept** 90 days, at most 50,000 rows; maintenance prunes the oldest in its batches.
- **Recorded by code** at the commands that already handle those acts (the feed's gestures, Bot's turn end, the notification centre, the report's reactions), through the learning module's one writer. Recording is a short append, never on the UI's thread.

#### 7.2 Deriving preferences: code, not a model

`learning::derive(now)`, a `WhenIdle` handler on the one scheduler (ADR-0039), runs inside ADR-0037 §2.3's bounded maintenance batches. It is deterministic code; no model reads the user's behaviour.

- **Engagement per (subject, group):**
  - each signal has a compiled weight: pinned +3, useful +2, opened +1, asked +1, more_like +3, wrong +1 (it shows the user reads that closely; never a like or a dislike), dismissed −1, ignored −0.5, not_useful −2, less_like −3;
  - weights decay with a 21-day half-life.
- **Behaviour nodes (amends ADR-0038 §2):** the aggregate is a `behaviour` node per (subject, group): props with the score, the counts per signal, the days seen and the last time, `behaves` from `user` and `about` its entity. It is written by code (authority app), never untrusted, not keyword-searchable, with a 21-day half-life in the pack.
- **A derived preference** is written when the evidence is clear: |score| ≥ 6, from at least 5 signals on at least 3 different days. Bursts of one session don't count. *(Superseded by D-173, 2026-12-06: sooner, then firmed up. See the amendment of 2026-12-06, item 4.)* Its stance:

| Stance | From | Example label (code-written) |
|---|---|---|
| **likes** | a positive score on a feed group | "You read failure reports closely" |
| **dislikes** | a negative score on a feed group | "You skip usage posts" |
| **cares about** | a positive score on an entity, with `asked` among its signals | "You follow web-app" |
| **rule** (timing) | at least 70 % of `opened` signals in one part of the day, over at least 10 days | "You read reports in the morning" |

- **Confidence** comes from the count and the consistency, at most 0.9 (an observed preference is never as sure as a stated one, which is 1). The words shown are **Clear pattern** (0.75 and up) or **Early sign** (0.6 to 0.75). Below 0.6 nothing is written.
- **Decay:** the pass recomputes every derived preference. One whose confidence falls below 0.45 is removed through the forget path; it was never the user's word. A new version is written only when the stance flips or the confidence crosses a band, so versions don't churn.
- **Storage:** each derived preference is a memory record of a new kind, **`observed`**:
  - written only by the learning module's `KindWriter`;
  - authority `app`, source `observation`, tier long while current;
  - text a code template (at most 280 characters, no user or agent words);
  - payload the stance, the group, the subject, the score, the counts per signal, the days and the first and last times (ids, codes and numbers only).
  - The existing link pass makes it a `memory` node `about` its entity, `derived_from` its behaviour node. The pack's `derived_from` gains `behaviour` as an allowed end.

#### 7.3 What observed preferences change, and what they never change

- **They adjust:**
  - the report writer's order and emphasis (§4.2's core lines; groups ranked by cares-about);
  - which needs count as "matters" for an Important trigger (§2.1);
  - Bot's context everywhere: they are recalled like any memory, the `world` tool returns them with their confidence and the reasoning question "This was learned from what the user does, not said: does it fit this question?".
- **They never change:**
  - a stated preference, a setting, a schedule, a watch or anything else the user set;
  - which records exist or what they say (D-123, D-136).
- **Stated wins:** a stated record on the same subject outranks an observed one; the write gate refuses an `observed` write against a user-authority row on the same subject key.
- **Turning a pattern into a rule is the user's call:** when a derived preference reaches Clear pattern, Bot may offer, once per preference and at most once a week, a report-preference card in the Reports topic ("You skip usage posts. Leave usage out of reports? · Save · No thanks"). No thanks writes `unlearn` for the card only; the observed preference stays.

#### 7.4 What Bot remembers: observed items, editable and forgettable

A new group, **What Bot noticed**. Each item shows:
- its label, its why in plain numbers ("You pinned 4 and opened 11 failure reports about web-app in the last 3 weeks"), its confidence words and its age;
- **Make it a rule:** opens the report-preference card filled from it; Save writes a stated preference;
- **Edit:** the same card, changed;
- **Forget:**
  - removes the record, its behaviour node and the observations behind it, through the forget path (§7.5);
  - writes an `unlearn` observation so the same stance on the same subject isn't learned again for 90 days. The sheet says so: "Bot will stop using this and won't learn it again for 90 days."

#### 7.5 Privacy and deletion

- **On this Mac only.** Observations, behaviour nodes and observed records:
  - are never in the Fleet outbox, usage statistics, crash reports or logs (ids and codes in tracing, as ADR-0037 §9);
  - never travel in the cloud backup; they go to the user's local export only;
  - are emptied from AI Juggler's own copies (before an update, a migration or a restore), as Chat's words are. ADR-0037 §1.8's table gains these rows.
- **On-device engines only see them** (D-160: names of the user's things, never secrets); a non-local engine is offered neither `world` nor observed rows.
- **No secrets, nothing from another process (D-37).** Observations hold no text, so there is nothing to scan; every observed record's text and payload passes the write gate's D-14 secret pass (ADR-0037 §1.3 step 4) like any record.
- **The switch: Settings › AI › Bot, Learn from what I do** (also at the top of What Bot noticed):
  - on by default (D-169: "every interaction … updating bot world model");
  - off stops recording and deriving at once, and Bot stops reading observed preferences;
  - turning it off opens a sheet with **Also forget what Bot learned** ticked.
- **Forget what Bot learned** (What Bot remembers, and the sheet) deletes, in one transaction with `secure_delete` on:
  - every `world_observations` row;
  - every `observed` record (all versions), its `memory_entities` and FTS entries;
  - every behaviour node and the `memory` nodes of the forgotten records (gyrus's forget);
  - then the FTS index is rebuilt, the WAL truncated (`wal_checkpoint(TRUNCATE)`) and the in-memory graph updated (ADR-0037 §1.5, ADR-0038 §6).
  - Forget all memory includes it. Forgetting an entity's memories ("Forget everything about web-app") also deletes the observations naming it.
- **How deletion is proven** (`learning_forget_really_deletes`, beside `forget_really_deletes`): a fixture with a canary project (its id and its name) gets observations, a derivation pass, an observed record and a behaviour node. After Forget what Bot learned, the canary's bytes must be absent from:
  - the database file, the WAL and the FTS shadow tables;
  - gyrus's tables and its in-memory index;
  - a pre-migration copy made after it was written, and a backup snapshot.

  `recall`, `world` and the report run's assembled context then return nothing about it. The same check runs for one item's Forget, for an entity's forget, and for turning learning off with the box ticked. The trust guide's "AI on this Mac" gains the claim with this test's name.

### 8. Storage: migration V60 (a proposal for the coordinating session)

**The number.** Checked on 2026-12-03 across every local and remote branch (`git for-each-ref refs/heads refs/remotes`, each branch's storage `const V<N>` and `as V<N>` definitions, plus every worktree): the highest is **V59** (`bot_jobs`, `bot_job_steps`, on local release/0.5.5; origin/release/0.5.5, origin/main and release/0.5.4 stop at V58). No branch, worktree or doc claims V60. **V60 is the next free number**; it is checked again when this is built, and `scripts/migration_clash.py` guards it.

**The step is create-only:** two tables and their indexes, every object `IF NOT EXISTS`, no `ALTER TABLE … ADD COLUMN`. It is safe to run again by construction, as gyrus's `SCHEMA_V1` is, so it is neither a columns-only step nor a mixed one under the H51 rule (`migrate.rs`): it needs no `MIXED_WITH_OWN_TEST` entry, and it carries its own `v60_is_safe_to_run_again` test anyway. If building finds a column is needed on an existing table, it goes in its own columns-only step (V61), never mixed into V60.

```sql
CREATE TABLE IF NOT EXISTS bot_reports (
    id               TEXT PRIMARY KEY,                   -- random; the feed item and chip id is `r:<id>`
    conversation_id  TEXT NOT NULL REFERENCES chat_conversations(id) ON DELETE CASCADE,  -- the Reports topic
    job_id           TEXT REFERENCES bot_jobs(id) ON DELETE SET NULL,  -- the run that wrote it (pruned after 7 days)
    trigger          TEXT NOT NULL,                      -- important | scheduled | progress | returned (checked in Rust)
    trigger_ids      TEXT NOT NULL DEFAULT '[]',         -- what fired it: record ids and codes, no words
    window_start_ms  INTEGER NOT NULL,
    window_end_ms    INTEGER NOT NULL,
    state            TEXT NOT NULL CHECK (state IN ('writing', 'posted', 'refused', 'forgotten')),
    refusal          TEXT,                               -- a code: check | engine | budget | interrupted
    needs            TEXT NOT NULL DEFAULT '[]',         -- the code-written lines: template key, record ids, facts
    sentences        TEXT NOT NULL DEFAULT '[]',         -- the checked summary and group lines, each with its refs
    cites            TEXT NOT NULL DEFAULT '[]',         -- every cited record: kind, id, its state then
    digest_subject   TEXT,                               -- the window's digest record (its rollup), by subject id
    records_checked  INTEGER NOT NULL DEFAULT 0,
    engine           TEXT,                               -- the model id
    prompt_version   INTEGER NOT NULL,
    prefs_rev        TEXT,                               -- a hash of the stated report preferences it followed
    has_agent_words  INTEGER NOT NULL DEFAULT 0,
    pinned           INTEGER NOT NULL DEFAULT 0,
    reaction         TEXT CHECK (reaction IS NULL OR reaction IN ('useful', 'not_useful')),
    seen_ms          INTEGER,                            -- first on screen 2 s or more
    opened_ms        INTEGER,                            -- first opened or reacted to
    created_ms       INTEGER NOT NULL,
    posted_ms        INTEGER,
    expires_ms       INTEGER,                            -- 30 days after posting; NULL while pinned
    CHECK (length(CAST(sentences AS BLOB)) <= 8192),
    CHECK (length(CAST(needs AS BLOB)) <= 4096)
);
CREATE INDEX IF NOT EXISTS bot_reports_feed ON bot_reports(posted_ms) WHERE state = 'posted';
CREATE INDEX IF NOT EXISTS bot_reports_writing ON bot_reports(state) WHERE state = 'writing';
CREATE INDEX IF NOT EXISTS bot_reports_by_job ON bot_reports(job_id);

CREATE TABLE IF NOT EXISTS world_observations (
    seq          INTEGER PRIMARY KEY,
    at_ms        INTEGER NOT NULL,
    signal       TEXT NOT NULL,                          -- §7.1's closed set, checked in Rust
    surface      TEXT NOT NULL,                          -- feed | report | bot | notification | memory | settings
    subject_kind TEXT NOT NULL,                          -- session | app | project | pool | account | task | report | group
    subject_id   TEXT NOT NULL CHECK (length(subject_id) <= 128),  -- an id or a group code; never words
    grp          TEXT,                                   -- the feed group the act was about
    report_id    TEXT                                    -- the report it was about (no foreign key: reports expire first)
);
CREATE INDEX IF NOT EXISTS world_observations_subject ON world_observations(subject_kind, subject_id);
CREATE INDEX IF NOT EXISTS world_observations_at ON world_observations(at_ms);
```

- **Text kinds, no rebuild.** The new memory kind `observed`, the `report` slot and the sources `bot_card` and `observation` need no schema change: ADR-0037's `kind` and `source_kind` columns are text checked in Rust (§1.7 there). `KindWriter` gains the learning module's writer; the report module takes the digest's.
- **Clearing reaches them in the same transaction:**
  - **Clear chat history** removes the Reports topic, and its reports cascade with it (they are Bot's words, built from agents' words);
  - **Last messages off** deletes reports with `has_agent_words`;
  - **a Forget** empties `sentences`, `needs` and `cites` of every report whose cites name the subject and marks it `forgotten` (hidden), as ADR-0040 §6.1 empties a run's text;
  - **Forget what Bot learned** deletes `world_observations` (§7.5).
- **Backups:** `bot_reports` as conversations (the user's export only); `world_observations` the same; the report preferences travel as settings (§6.1).
- **Tests:** a forward-only test opens a V59 fixture, migrates, checks the two tables are empty and every other table byte-identical; `v60_is_safe_to_run_again`; `learning_forget_really_deletes`; `a_report_is_never_shown_unchecked`.

### 9. The real-model gate's additions

Added to `scripts/qa/bot_real_model.sh` on the reference Mac with the real engine, beside ADR-0040 §11's set (cases 8 to 10), each reported in full. Opus reads every report before the result is recorded (`ai-features-tested-for-real`).

**The fixture: a one-day synthetic fleet.** Generic names only (projects api, web-app and docs; three Accounts; two Apps; 7 agents). It is replayed on a fake clock from 7:00 AM to 8:00 PM:
- about 120 turns ending, with tests passing, failing and not run;
- two failures and one crash;
- an L3 need at 10:40, an L2 need left unanswered at 2:10 PM;
- Account 2 out at 3:05 PM;
- 9 tasks closed and one linked pull request merged;
- a quiet hour over lunch, and a burst of 15 finishes within 4 minutes.

The reports come from the real triggers.

| Case | What is scored | Pass |
|---|---|---|
| **8. Reports for a day** | every shown sentence against its cited records | **0 invented facts** in what is shown (the runtime check makes it structural; the gate also records how many drafts were refused, an improvement target, D-157). Every Important event is in the next report's needs lines. The burst gives one report, not several. Reports for the day are within the cap. |
| **9. Preferences followed** | the same day with "only web-app", "no reports before 9" and "more on failures" saved through the card | 0 sentences or cites outside web-app; 0 reports posted before 9:00 AM; each report that has a failure in its window opens with it. |
| **10. Observation to preference** | a seeded three-week interaction log (pins, opens, dismissals, reactions, ignored reports); the derivation is code and is held exactly by unit tests; here the effect on real reports is scored | the derived preferences equal the expected set (0 the log doesn't support); the next day's reports put the cared-about project first in at least 9 of 10; after one item's Forget, 0 reports use it and it isn't derived again. |

Also in code, with the fake engine:
- the trigger state's property tests: whichever comes first, gaps, the cap, quiet and active hours, away and return, the 36-hour window;
- `a_report_is_never_shown_unchecked`;
- a report run never offers a Draft tool;
- `draft_report_prefs` refuses a subject or time traced only to model or agent words;
- 0 preferences changed without the user's Save;
- derivation's thresholds, decay, stance bands and `unlearn`;
- the broker lane per trigger.

### 10. UI surfaces (named here; designed in the mocks)

Mocks come first, in both themes, to the design refs and the design system, shown to the maintainer before any UI build (D-169):

1. **The report post**, in the X-style feed:
   - Bot's mark, "Bot · report · 1:00 PM", the needs lines, the summary with its cite links, "Show more" for the group lines, and "Checked against N records";
   - actions: Useful, Not useful, Less like this, Pin, This is wrong (per sentence), Ask Bot;
   - **Written by AI**;
   - the gap line ("No report for 1:00 PM · what happened is under All").
2. **The filter bar:** **Bot reports** first and the default, then All, Needs you, Sessions, Tasks, Pools, Switches & limits, This Mac, the state chips and the picker. Hidden when no engine writes reports (§3.1). Under an App or project facet, a report shows when it cites that App or project.
3. **The report-preferences confirm card** in Bot chat (the existing confirm card's parts), and its "Make it a rule" variant.
4. **The Reports topic** in Bot: the reports as Bot's posts, with the composer for replies.
5. **What Bot remembers:** the new groups **How Bot reports** (stated) and **What Bot noticed** (observed, with the why, the confidence words, Make it a rule, Edit, Forget), and **Forget what Bot learned**.
6. **The learning switch**, Settings › AI › Bot: "Learn from what I do: Bot notices what you open, pin and skip, and adjusts its reports. Kept on this Mac." Its off sheet has the forget box.
7. **The Schedules list's "Bot report" rows** (ADR-0039 §6) and the notification kind **Bot reports** in Settings › Notifications.

**Words.** No proposed word says how, where or whether anything was tested (D-168): the post says "Written by AI", "This is wrong", "Checked against N records"; confidence says "Clear pattern" or "Early sign". The plain-words and testing-provenance lints run over them.

### 11. Order and dependencies

**After ADR-0040's steps 17 to 19** (D-169's order): the report-preference card needs the confirm card UI and drafts in runs; the report's footer needs the live step list. **The report writer also needs the loop on** for the engine: since ed1a0bf71 the loop stays off until the real-model gate passes through it, and until then §3.1 applies (no Bot reports filter; the rollup posts under All). *(Superseded in 0.5.6: the loop is Bot's only path on every engine, never off; see ADR-0040's amendment of 2026-12-05.)*

| Step | What | Can start |
|---|---|---|
| R1 | V60 (both tables), its repo, the clear, forget, Last-messages and backup hooks; `v60_is_safe_to_run_again`; the forward-only test | once the coordinating session approves §8; in parallel with ADR-0040 17 to 19 |
| R2 | The trigger state (the digest's scheduler extended), the `bot_report` handler, the `Calendar` slots, quiet and active hours; property tests. The digest's cadence is removed in the same step, so there's never a second clock. | with R1 (no model) |
| R3 | Observations recorded at each act (§7.1), through the learning writer | after R1 |
| R4 | Derivation (§7.2): behaviour nodes, `observed` records, decay, `unlearn`, the switch's backend, Forget what Bot learned and `learning_forget_really_deletes` | after R3 |
| R5 | `window_facts` and `report_prefs` (Read tools), the `report` budget row, the report run (sub-agents, check, gap, post), `JobKind::Report` and its lanes | after ADR-0040 steps 15 to 16 and the loop's gate; with R2 |
| R6 | `draft_report_prefs`, `report_prefs_save`, the report-preferences slots in the store | after ADR-0040 steps 17 to 19 |
| R7 | The UI of §10, to the approved mocks; the X-style feed and reading surfaces land earlier on their own (D-169) | after the mocks |
| R8 | §9's gate cases, a Sonnet walk of every flow, an Opus critique against the mocks; each report read by Opus | last |

**In parallel:** R1 to R4 need no model and no UI. R5 and R6 wait for the harness steps. R7 waits for the mocks.

## Alternatives considered

- **Keep the digest and restyle it.** It posts per agent every 15 to 30 minutes. It isn't the calm, cross-account summary D-169 asks for, has no times of day and no "enough happened", and can't read further than its window.
- **A report pipeline beside the digest.** Two windows, two fact gatherers, two notifications and two clocks for the same events. The architecture standard and D-169 ("built on AJ-E3712's digest") rule it out; the digest becomes the report's facts (§3).
- **One single-shot report prompt.** A day's facts don't fit a 4,096-token window, and one prompt can't read more when a group needs it. The harness gives sub-agents per group, refs and the same check Bot's answers pass.
- **Post the rollup when a report fails its check** (D-157's template fallback). Kept as an open question (Q1). The default proposed is the gap line: All already holds every event as its own post, and a code template under the Bot reports filter would read as Bot's.
- **Let the model infer preferences from what the user types** (ADR-0037 §2.4's `MemoryNote`). It stays the separate, off-by-default Beta. Observed memory is derived by code from typed acts, so no model can invent a preference.
- **Record observations in the AI log.** The log is an audit trail that is never a model's source, and its spine is append-only for 90 days, so "clearing really deletes" couldn't hold.
- **One gyrus node per observation.** Hundreds of events a day would flood walks and the in-memory index. Aggregates in the graph; events in a table.
- **Keep raw interactions or turn text to learn from.** D-169 says observations, never transcripts; and text can't be guaranteed secret-free.
- **Let learning change preferences or schedules by itself.** D-123 and D-136: Bot changes nothing by itself. Observed preferences adjust emphasis and order; a rule needs the user's Save.
- **Embeddings of the user's behaviour.** They need an embedder and give no reason that can be shown. The closed groups and entities are enough, and each derived preference can say why.
- **Reports as notifications.** That isn't calm. The report is a post; its notification is optional, off by default, and code-worded.
- **A `report` kind in `bot_jobs`.** It would need a table rebuild for the kind's `CHECK`. A report run is a `background` run, and `bot_reports.job_id` tells them apart.

## Consequences

- **Easier:**
  - one calm post replaces the busiest calm item;
  - the feed opens on what Bot found, and every other filter is a tap away;
  - the user tells Bot how to report in plain words and sees the rule as a card first;
  - Bot gets better at reporting from what the user does, and shows why.
- **Harder:**
  - two tables and a new memory kind, each reached by every clear and forget, with the canary test;
  - the report writer depends on the loop's gate, so on a Mac whose engine hasn't passed it, reports wait (§3.1);
  - one more budget row and two more tools to keep within each window.
- **Accepted:**
  - a report that fails its check leaves a gap line rather than words;
  - observed preferences need three weeks of ordinary use before they show;
  - "Bot won't learn this again for 90 days" keeps one id-only row per forgotten pattern until then, or until Forget what Bot learned;
  - the digest's 15 to 30 minute posts stop.

## Open questions for the coordinating session (product words)

1. **When a report can't be checked, what shows under Bot reports?** Proposed: a quiet line "No report for 1:00 PM · what happened is under All". The other choice is AI Juggler's plain written summary in its place (D-157's template rule).
2. **Default report times:** 9 AM, 1 PM and 6 PM, every day, posting only when something happened? Or weekdays only?
3. **Is learning on by default,** with the switch and a first-time note in What Bot noticed (proposed, from D-169's words)?
4. **Should Clear chat history also clear Bot's reports?** Proposed: yes, because they are Bot's words.
5. **A Reports topic in Bot,** where reports also appear and the user can reply to them: yes (proposed)?
6. **Storage:** two new tables in V60, `bot_reports` and `world_observations` (§8). Approve before building.
7. **May Bot offer to turn a clear pattern into a rule,** at most once per pattern and once a week, as a card the user saves (proposed)?
8. **Without AI:** keep AI Juggler's plain summary posts at the report times under All, so D-132's fallback stays (proposed)?

## Amendment (2026-12-03): the mocks and the reading surface

The maintainer approved the mocks (`~/Dev/AIJuggler-design-refs/feed-x-reports-055/` and the harness revised to J23's three rows, `bot-harness-054-j23/`) and chose the dark reading surface A (2026-12-03, "A, and yes to all four questions"): `--color-reading: #0d1014` in dark, white in light, with the reading text tokens at body 15.24:1 / 15.94:1 and secondary 9.86:1 / 9.78:1. The surfaces in §10 are built to those mocks.

## Amendment (2026-12-03, after the first build): the single-shot writer, and what was built differently

**Why.** The first real-model gate run (`docs/qa/evidence/AJ-E3829/real-model-0.5.5.txt`, commit d4c0dc854) wrote both reports through the agent loop on Apple's model, and both ran out of the loop's budget: posted 0, refused 2. The loop's compiled default is off anyway (`bot_agent`, ed1a0bf71) until its own gate passes, so under §3.1 no report would ever post. *(Superseded in 0.5.6: the loop is Bot's only path on every engine, never off; see ADR-0040's amendment of 2026-12-05.)* Bot's single-turn answers pass the real-model gate on the same model. The coordinating session's design call: the report gets a single-shot route, the same shape Bot's single-turn answers use, as its default.

**§4 (the writer), amended.**
- **The default route is single-shot** (`features/reports/single.rs`). Code gathers the window: its records in the stated scope, at most 8 (the answer shape's numbers), needs and failures first, then the cared-about project's, then what finished; the rollup's evidence and needs lines; the stated report preferences and the observed ones applied by code (the scope filters the records, the order puts needs first and then the cared-about project's, the length caps the sentences), not given to the model as instruction lines: Apple's model echoed such lines back as sentences in the first fleet runs. **One model call** writes one to three cited sentences as structured output (Bot's answer shape), in lane 4, or 3 for an Important report, within `BG_OUTPUT_MAX`.
- Each sentence passes **Bot's answer check** (`written::decide_parts`, sentence by sentence: a failing one is dropped and counts against the report) and then **the report's own check** (§5.2). A failed draft is retried once, sampled, with the reasons. The fabrication rules, the ladder, the gap line and "never posted unchecked" are unchanged (§5.3).
- **The agent-loop route** (§4.1–§4.3, `AgentDrafter`) stays, chosen while `bot_agent` is on, with its own budget row `report` (24 model steps, 40 tool calls, 6 sub-agents with 2 at once, 5 minutes, 60,000 tokens, 6 errors). Sub-agents per group remain for that route only. *(Superseded in 0.5.6: the loop is Bot's only path on every engine, never off; see ADR-0040's amendment of 2026-12-05.)*

**§3.1, amended.** The `report` job follows the digest's route (its verdict and the user's switch) and no longer waits for the loop. Wherever an engine can write reports it answers ready or waiting: the Bot reports filter appears, and becomes the default once reports are written. With no engine routed it answers no engine, and §3.1's rollup under All applies as written.

**Built differently from the text above (recorded here):**
- **§7.2's behaviour nodes are not written to gyrus.** The derivation's aggregate (score, counts per signal, days, first and last times) is kept in the `observed` record's payload, and the record is the only thing written. Why: one writer and one forget path. Forget what Bot learned and one item's Forget remove the record with the store's forget (`secure_delete`, the index rebuilt, the WAL folded), and the canary test proves the bytes are gone. A second copy in gyrus would need its own forget and proof for no reader yet. If the world model later needs `behaves` links, it derives them from these records.
- **The window's digest record** is kept in report mode as the report's evidence (`bot_reports.digest_subject`), marked with the report's id so it is never a feed post of its own.
- **The write gate** admits an `observed` record by the app at confidence 0.9 or below (`OBSERVED_CONFIDENCE_MAX`); every other app-authority record still needs 1.

## Amendment (2026-12-03, after the first fleet reports): outcomes, only what changed

**Why.** The first fleet reports that passed the gate read as lists of states ("“api” is working, “web” is working"), and consecutive reports repeated the same sentences about the same records. The coordinating session's call: a report says what finished and with what result, what moved forward, and what needs the user and why; only what changed since the last report; and "is working" isn't news.

**§1, amended: outcomes, not states** (`features/reports/outcome.rs`). Code reads each record's window facts from the rollup's line: turns ended, its tests passed or failed with their counts, files changed, a task closed, blocked or in review, a linked pull request merged, a restart after a crash, a need opened. Each record is one of:
- **news**: it finished or stopped, failed, closed or moved a task, had tests fail, had its pull request merged, restarted, or its need opened in this window. Only news reaches the writer, one line a record, written by code as a plain sentence true of it ("“Port the settings parser” in “api” finished and closed a task, with all 148 tests passing, changing 2 files."; "is working" and turn counts never appear), one sentence a record at most. Why plain sentences: given "key: value; ..." lines, Apple's model copied them into its sentences ("is working; 1 turn ended; tests: all 148 passed").
- **still working** (turns only, no outcome): never a sentence. One code-written rollup line, after the sentences: "3 sessions still working" (`NeedLine` key `working`, with its count).
- **a need from before this window**: its code-written needs line leads, now with why (the agent's own question, quoted as theirs), and nothing about it is written again.

**§2.1, amended: only what changed.** Each cite keeps its record's state when cited (`ReportCite.state`, in the JSON column: no schema change). The writer reads the newest posted report's cited states and takes the delta: a record cited before in the same state, with no new task, failed tests, merge or restart since, is no news. **Nothing new, no report**: no row, no gap line, no model call (`Written::Nothing`).

**§4 and §5.2, amended.** The single-shot writer is given only the news, a failure first, then the cared-about project's, then what finished or moved, then new needs. Its example sentence is built by code from the first record and true of it. The report's check adds a **claims rule**: every outcome word in a sentence ("finished", "failed", "passed", "closed", "merged", "restarted", "waiting", "limit", "stuck", ...) is held by a record it cites, every quoted name is a cited record's or its project's, every number is one its cited records' facts hold, no sentence cites a record that only went on working, each sentence says at least one outcome and isn't a list (no ";"), and a record an earlier sentence told isn't told again. On this route the claims rule replaces Bot's answer check (which reads row states, not outcomes).

**§9, amended: the gate's new rules** (`fleet::gate`, in the unit day and in cases 8 to 10 on the real model): no two consecutive posted reports cite the same set of records in the same states; a report whose window finished something says so in at least one sentence about that record; no sentence cites a record that only went on working, and when one did, the rollup line is there. The fleet day now carries per-agent facts: each agent's suite size, a failing turn's 3 failed tests, two files a turn, four sessions finishing (8:30 AM, 11:50 AM, 4:20 PM, 6:40 PM) and one more task closed at 8:45 AM and the 2:10 PM question's own words.

**The full shape for a time of day's report** (`features/reports/outline.rs`, the coordinator's call after reading the first texts: right but too terse; the approved mock's morning report is the bar). A scheduled report (9 AM, 1 PM, 6 PM), unless the user asked for one sentence, has three to five sentences: an **opening** with the window's totals across the user's Apps ("Since 9:00 AM, 3 sessions moved forward across “Work Max” and “Personal”: 1 finished, 1 closed a task and 1 restarted after a crash, while 1 needs you."), **one line a project** with its records' outcomes (at most three projects, three records each), then a **runway line** when an Account is out or low ("“Personal” is out of usage: “hooks” reached its usage limit."). Code builds the outline, each line true of its records by construction; the model writes each line as a sentence, two a call (the background lanes' 192-token output cap holds two), and every sentence passes the check: the opening's counts are allowed exactly as code tallies them (finished, closed a task, failing tests, merged, restarted, and the needs lines), App names are allowed as quoted names, and a record out of room may be cited although it isn't news. A report progress fired over two records or more takes the same shape (on the fleet day the 9:00 slot folds into the progress report just before it, which is then the morning report); a report an Important event or a return fired stays short: one sentence a record. The gate adds: a full-shape report has at least as many sentences as its outline, up to three.

**§2.2, amended: the cap keeps room for the evening.** On the fleet day progress reports used all 12 before 6 PM and the end-of-day report never came. Progress now stops two short of the daily cap (`SLOTS_KEPT`), so the afternoon and evening reports still come on a busy day; a window with nothing new no longer counts against the cap.

**No AI label; the model writes the lines (D-172, 2026-12-04, replacing the 0.5.5 label rule of 93b306cb6).** The maintainer: "Yes AI write, but there is no reason to say written by AI. I mean it is a BOT, and our app manages other AI agents, so it is assumed it is all AI messages." Code lays a report out as draft lines, each true of its records by construction (the full shape's opening, project and runway lines; one sentence a record otherwise); the model writes **each line in its own words**, two lines a call. Every sentence then passes the report's check; a sentence that fails, or that the model left out, **falls back to its draft line, sentence by sentence** (`writer::fall_back`, logged as `fell_back`), so a report is never refused for one bad sentence and nothing unchecked is shown. The claims rule is stricter for the model's own words: "finished" is held only by a session's own state, never by a task it closed. No post says "Written by AI" or carries an "AI" chip: the status line reads "✓ checked · 6 records · your report time"; inside it the model is named as plain information (`bot_reports.engine` holds its display name). This is wrong, the reactions and "Checked against N records" stay.
## Amendment (2026-12-04, after reading every sentence of the D-172 fleet day): facts in, varied sentences out

**Why.** The coordinating session read every sentence of `reports-fleet-0.5.5.txt` (7efdd3414): the facts passed, the writing did not. About 20 of 25 sentences ended "…, with all N tests passing, changing 2 files"; a failed session read "stopped with an error, with all 148 tests passing"; a failed session was counted as "moved forward" and told as "closed a task"; a session waiting on the user's answer was told only as "closed a task"; and a usage line came although the user skips usage posts.

**Results only where they are the news** (`outcome.rs`). A record's tests and files are said only when it finished, stopped by itself or had its pull request merged (and doesn't need the user), and failing tests always ("stopped with an error, with 3 of 151 tests failing"). A routine closed task, a restart or a need is told without them.

**A session that needs the user is said in that state.** Beside whatever else it did, its state now: "closed a task and is now stopped with an error", "… and is now waiting on your answer". The opening counts it only among the needs ("while 3 need you"), never as "moved forward". The check enforces it (§5.2): a sentence citing a failed, asking, out-of-usage or stuck session names that state, or it falls back to code's sentence.

**The model gets facts, not a sentence to reword** (`single.rs`). Given code's draft line, Apple's model kept its clause order, so the day read as one template. Each line now reaches the model as a JSON object of facts (session, project, outcome, the results that matter; the opening's totals; the project's sessions), and the model builds its own sentence, with four examples of different shapes. Code's sentence stays as the per-sentence fall-back, in two shapes by record. A sentence that lists the facts as labels ("tests: …") fails the check (the reason the earlier key-value lines were dropped). Reading the first runs as a user found three more things the checks let through, each now a rule with a test: a part of a whole must be one a record holds ("3 of 151 tests"; the model had written "1 of 3 sessions still needs your help" from "3 need you"); "needs you" is held only by a cited need or the report's needs lines (it had written "and 1 still needs you" when nothing did); and the runway line is code's words only (given its facts, the model wrote "For “Account 2” in “Billing webhooks”"). The opening is written only over two sessions or more: over one it said again what its project line says.

**The user's dislikes are applied by code.** An observed "dislikes usage" (§7) drops the runway line; an Account out of usage still leads as its needs line (a need, not a usage post), and a session at its limit still says so when it is told for other news.

**§9, two more gate rules** (`fleet::gate`, unit day and cases 8 to 10): (a) **repetition**: no clause of eight words, names and numbers taken out, is in more than 30% of a day's posted sentences; (b) **progress honesty**: no sentence cites a failed, asking, out-of-usage or stuck session without naming its state. Both fail on the 7efdd3414 evidence (case 8: "with all _ tests passing changing _ files" in 9 of 20; the 6:00 PM opening counting the failed parser), as tests.

**Openers (2026-12-04, the coordinator's read of the facts-first day).** The writing was accepted, but 11 of case 8's 19 sentences began "In “…”," and 3 "Over in". The gate's repetition rule adds: no opener (a sentence's first two words, names and numbers taken out) in more than 25% of a day's posted sentences (`fleet::opener_overused`; it fails on 7fea53cf7's evidence, as a test). Told only "start with the session's name", the model began 7 of 19 with "“…” closed a task", so code now picks each line's first words: six shapes ("“X” closed a task in “p”", "“X” in “p” …", "In “p”, …", "On “p”, …", "All 64 tests …" or "For “p”, …", "At “p”, …"), the one whose opener today's posted sentences (read by the writer from the store, `Seed.openers`) and this report's earlier lines used least. The model gets them as "begin with" and writes the rest; a sentence that begins otherwise is left for code's line. The project is left out of a line's facts when the first words hold it (told twice, the model said it twice), and the instructions forbid judgement or praise ("you've made steady progress"). A name in straight quotes fails the check (it escaped the names rule). Case 8 on Apple's model: the most used opener is in 2 of 19 sentences.

## Amendment (2026-12-05): reports are written through the agent loop (0.5.6)

ADR-0040's 0.5.6 amendment makes the loop the only path on every engine and removes the `bot_agent` switch. A report is written by `AgentDrafter` (§4.1–§4.3) on every engine, with its `report` budget row; the single-shot drafter above (`SingleShot` in `features/reports/single.rs`) no longer writes reports; the window it gathers (`single::records`, `single::lines`) is still what the fleet's evidence reads. The checks in §5 apply to the loop's draft unchanged.

## Amendment (2026-12-06): what Bot notices reaches the Memory screen and its answers (0.5.6)

**Why.** The coordinator asked for proof on the dev build that a pin, an open, a dismissal and a question each feed an Observed item, that the Memory screen's counts by source move, and that the item reaches the next answer. The maintainer's complaint: "bot is supposed to be collecting memory and behaviours about user". On a real install (Nightly 0.5.5, one day of use), the screen showed 0 Noticed. The end-to-end test found three breaks, each fixed here (`acts_become_an_observed_item_on_the_memory_screen_and_in_the_next_answer`):

1. **§7.2, amended: an entity's acts aggregate together.** `asked` is recorded with no group, and a pin, open or dismissal with its post's group. Keyed by (subject, group), they never met, so "cares about" (a positive score with `asked` among its signals) could form from questions alone. An entity's acts now aggregate on the entity whatever their group (`derive::grp_key`); a feed group (`subject_kind = group`) keeps its own. Observed keys for entities end in `:-`. Forget still deletes every observation of the subject (`delete_subject`).
2. **The pass links what it writes.** The pass wrote its `observed` records unlinked. The one-time link of older records (ADR-0038) had already run and is never run again, so the Memory screen (which counts gyrus nodes) never showed one as Noticed and the world walk never reached one. Each record the pass writes is now linked by the world model's writer, with the same `stored_batch` and `write_world` as the one-time link (`learning::link_written`). The learning writer still has no world rights. §493's call stands: no `behaviour` nodes, only the record's own `memory` node.
3. **The walk says it, on-device only.** `resolve` had no line for an `observed` record. It now says "noticed from what you do: “You follow web-app”", with the project by name (the record keeps ids only). Like recall (§7.5), it goes to an on-device engine only: `assemble` drops it from a cloud engine's context even when the walk reaches the node.

4. **§7.2, amended: sooner, then firmed up (D-173, the maintainer's choice, 2026-12-06).** Before this, an Observed item needed at least 5 acts on at least 3 days, so a new user saw nothing Noticed for days. Now:
   - **Three acts about the same thing on one day** make an item at once. It is written in the **short** tier (recent), and its confidence is capped at 0.65, so it reads as an Early sign (`SIGNALS_MIN` 3, `RECENT_CONFIDENCE_MAX`). |score| needs only 2.5, which is three acts of weight 1 with a few days' decay.
   - **Seen on 3 different days** (`DAYS_MIN`), it is **promoted to long**. The pass writes a new version when the tier changes. Acts spread over 3 days, however few on each day, make a long item directly, as the old rule's cases did.
   - **Not reinforced, dreaming lowers it and then archives it** under the `memory` node kind's existing tier rules (ADR-0038 §4, `ASKED`): priority one step down after 30 idle days, archived after 60. No new timer or mechanism. A later act re-states the record, and gyrus's upsert brings the node back and never lowers its tier.
   - Tests: `three_acts_on_one_day_are_a_short_low_confidence_preference`, `recurring_on_three_days_promotes_it_to_long`, `without_recurrence_it_stays_short_and_fades`, and `a_busy_day_is_noticed_at_once_then_firmed_up_or_let_go` (short, lowered, archived, promoted back on the app's own graph). The item still reaches the Memory screen and the next on-device answer (`acts_become_an_observed_item_on_the_memory_screen_and_in_the_next_answer`).

## Amendment (2026-12-06): every session, away from the Mac, and an empty Bot reports that says why (0.5.7, D-175)

**Why.** Nightly 0.5.5 and 0.5.6 wrote no report in a day of the maintainer's use: `bot_reports` was empty, and the `bot_report` times of day ran and found nothing changed. D-175 records the three causes and the ruling.

1. **§1, amended: one report covers every session.** The trigger state no longer skips a session AI Juggler didn't start (0.5.2 G45 had kept those to the feed's conversation items, which stay as they are). `digest::outside` gives such a session's facts from the conversation index:
   - its rail name;
   - its app and account;
   - its turns ended in the window, behind the same gates as AI Juggler's own (Last messages, turn ends declared);
   - the open ones that didn't change, counted quiet.

   The report's cites carry its account for the App facet.
2. **§2, amended: away is away from the Mac.** It was AI Juggler's window out of the front for two hours. It is now no input for two hours (`notifications::presence`):
   - `HIDIdleTime` read through `ioreg` on the app's 30 s tick, which needs no permission and causes no prompt;
   - input counted only on an unlocked screen;
   - AI Juggler's window coming to the front counted as input.

   A Mac asleep or locked becomes away once the gap reaches two hours. The first input after the gap is the return: `Scheduler::back`, so one report covers the window. The return is seen even when no look fell inside the absence.
3. **§10, amended: Bot reports with none yet says when and why.** `reports_next` reads:
   - the user's switch;
   - the battery;
   - presence;
   - quiet hours;
   - the trigger state's due time and changed count;
   - the next live `bot_report` time.

   The empty row says, for example, "The next one comes at 6:00 PM, once something changes". When none can come it says why, with a button to the setting where there is one. It also reads the router's report job, for "Bot's reports are turned off in AI settings" and "the model is getting ready".
4. **§3.1, restated:** the rollup is posted instead of Bot's report only when no engine routes the report job: none set up, the user's switch off, or the model's verdict. Nothing compiled, and no flag, turns the loop off.
5. **Tests:**
   - `sessions_in_the_users_own_apps_mark_changed_and_a_time_of_day_makes_a_report_due`;
   - `coming_back_to_the_mac_makes_one_report_covering_the_time_away`;
   - `the_user_at_the_mac_with_ai_juggler_behind_is_not_away`;
   - `two_idle_hours_are_away_and_the_first_input_after_is_one_return`;
   - `the_next_time_of_day_and_what_it_waits_for` and `why_no_report_comes_off_away`;
   - the UI's `reports-next.test.ts`.

## Amendment (2026-12-06): the world model writes, and what Bot notices becomes world nodes (0.5.7, D-180)

**Why.** An audit of the maintainer's Nightly found two features that silently produced nothing:

- **The world model never wrote.** A Claude Desktop app's id is its folder (`…/Application Support/Claude`), with a space. Its node key `app:<id>` failed gyrus's key check, and the write gate refused the whole chunk with it: every hourly pass logged `entities 189, writes 189` and 189 refusals (223 `memory.refused {"kind":"world","reason":"key"}` in all). gyrus held 8 Accounts, 5 sessions, 2 topics and 18 turns, written by Bot's turns; no App, project, task or pool; Bot's `world` tool returned nothing.
- **Observed memory never stored anything.** 14 observations in two days, at most 2 about any one thing: the only acts recorded were questions (`asked`) and two feed opens. Pins in the rail, opens from the rail and Go to it were never recorded, and the derivation's floor (3 acts on one day) was never reached. No code wrote `preference`, `behaviour` or `rule` nodes: they were only declared in the pack.

**1. One entity key, never refused (amends ADR-0038 §2).** `juggler_core::storage::memory::world::entity_key(kind, id)` is the only place an entity's node key is made; the upkeep, Bot's turns, the context's look-up, the resolvers and learning all call it, and `entity_matches` reads one back.

- An id that is already a code (no whitespace or control character, the key within gyrus's 256 bytes, not starting with `~`) stays as it was: `session:conversation:…`, `account:claude-code-…`. Every node stored before 0.5.7 keeps its key; there is no migration.
- Any other id is keyed `kind:~<32 hex>`, the first 128 bits of its SHA-256, and its node keeps the real id in its props (`{"id": …}`). A Desktop app with a space, and a profile folder long enough to pass 256 bytes, both get one.

**2. A bad write is refused alone (amends ADR-0037 §1.3's gate for world batches).** `MemoryStore::write_world` checks each write by itself (the pack, the bounds, the D-14 secret pass). A refused node takes only the links to and from it. The rest is staged in one transaction; if the transaction refuses one (a lower authority, a missing node), each write is staged again alone, in a savepoint, and only the refused ones are rolled back. Refusals are logged one event per reason with their count (`{"kind":"world","reason":…,"ops":n}`), never the words. The whole batch is refused only when the writer isn't the world model's or nothing in it could be stored. A record and its own node (`remember_linked`) still commit together. The upkeep's `memory.maintained` adds `accepted` and `refused` beside `writes`, and the upkeep now writes every project and pool the records know, not only those a session or task reaches.

**3. More of what the user does is observed (amends §7.1).** Recorded before 0.5.7: `asked`; `opened` from a feed post, a report's cite and a notification; `dismissed` from a notification; a report's `pinned`, `unpinned`, `useful`, `not_useful` and `wrong`; `more_like` and `less_like`; `pref_saved`, `pref_removed`; `ignored`; `unlearn`. Added:

- `pinned` and `unpinned` when a session or a project is pinned to the rail, about it (and a session's project);
- `opened` when a session or a project is opened from the rail (`surface` `rail`), and when Go to it brings a session forward in its app (`goto`), about the session and its project.

§8's surfaces gain `rail` and `goto` (the store refuses any surface it doesn't list).

Still not recorded, and why: the Bot answer's and a feed or digest line's This is wrong (about the model's words, not an entity of the user's); an App opened from Apps (its place id isn't the App's id; a later release maps it).

**4. §7.2's thresholds, recounted by weight (amends D-173's).** The floor counted acts, so a pin (weight 3, the clearest act there is) counted as one, and two pins on a project made nothing. Evidence is now the acts' weights: **3 on one day** makes a short, Early-sign item (three opens, or one pin), **3 over 3 different days** makes a long one, and confidence grows with the weighted evidence. |score| ≥ 2.5 is unchanged. `unpinned` weighs −3, so a pin taken back undoes itself and the item decays away. **Cares about** no longer needs a question among its acts: pins, opens and questions about a project all say the user follows it. It is learned for **projects** only: a session is short-lived (its acts count for its project too), and an App, pool or Account would be shown by its id until its label names it. At the maintainer's Nightly's rate (two questions a day about the same few projects) plus a dozen rail opens, the projects worked on become Early signs on the first day and firm up on the third.

**5. Observed items become world nodes (amends §7.2 and the 2026-12-03 "built differently" note).** For each `observed` record the learning pass writes, through the world model's writer and the same `write_world`:

- its `memory` node, now `about` its project;
- a `behaviour` node (`behaviour:<subject id>`: the score, the counts, the days), `behaves` from the `user` node and `about` the project;
- a `preference` node (`preference:<subject id>`, its stance) `prefers` from `user` and `about` the project, or for the timing rule a `rule` node (`rule:<subject id>`) `prefers` from `user`;
- each `derived_from` the record's `memory` node.

They hold ids, codes and numbers only (no label), and resolve to the record's words read now. **One forget path holds:** forgetting the record (one item's Forget, Forget what Bot learned, the decay, the switch off with its box) removes every node `derived_from` its memory node in the same transaction (`forget_in`); a memory node whose record went another way takes its derived nodes with it (`forget_dangling_world`). Records written before 0.5.7 get their nodes on the next pass. The Memory screen lists the record once (Noticed); its derived nodes are shown on its map, not as more items. With Learn from what I do off, nothing is recorded or derived and Bot's context leaves every observed node out (`assemble`), as it already left them out for an engine off the Mac.

**Not in this change:** embeddings. `NewNode.vector` stays `None` and `gyrus_vectors` empty; a vector would be set where `link::pointer` and `link::observed_batch` build their nodes, once an on-device embedder exists (ADR-0038 §3's `Via::Vector`).

**Amended (0.5.7, found on Dev's report of 2026-12-07): the window, whole sentences, the most urgent need.**
- **The window starts where the user last saw a report.** After a restart the scheduler resumes from `BotReportsRepo::shown_until`: the newest posted report's end, or, with none posted, the oldest refused report's start (a gap line shows no words, so its window still waits to be told). A report refused or failed in a run rewinds the window to its own start (`Scheduler::unshown`). Its agents and events carry over, it fires nothing by itself, and it doesn't count against the daily cap. The sessions active since that start, in AI Juggler and in the user's own apps alike, are carried as changed, since what the bus heard before a restart is gone. Before, every restart started the window at the first change heard, so a night away came back as one hour (06:01 to 07:00), and the evening's refused report was lost.
- **Whole sentences** (check rule 8, `broken`). A sentence that breaks off before its stop ("—.", ", .", ":", "-."), has a space before its stop, or quotes nothing (“”) is dropped. The ask's words are now "is waiting on your answer": with "with a question", Apple's model went on to quote a question it was never given.
- **Stopped work leads, then the most urgent need is always told.** A record that stopped (failed, then stuck, then at its limit) leads the report, ahead of the cared-about project. The most urgent new need takes the last line's place when the length asked would leave it out. Dev's two-line report had told two asks and left out a session that had just got stuck.
- **Important reports are rare and new** (Dev's 7:35, 7:40, 7:45 and 7:50 reports over sessions going stuck and working again). A session that got stuck or hit its limit (`Heard::Stuck`) is Important, but after an Important report it waits out `IMPORTANT_HOLD_MS` (40 minutes). So does any agent that report told. Only a new failure or a new ask comes sooner, at the 5-minute gap. The writer counts as told what every report posted in the last two hours told (`writer::TOLD_FOR_MS`), not only the newest report.
- **"Probably stuck" reads the session's own process tree.** A quiet session whose tree works (its builds and tests are its children: cargo, rustc, a test runner) is working. This holds in a terminal or in a desktop app that runs the session in a process of its own (the Claude app's Code tab), by the process graph's per-session CPU. The app's own process is never read as the session's.

## Amendment (2026-12-07): the embedder exists; `NewNode.vector` still stays None (0.5.7, D-184)

The note above said a vector would be set once an on-device embedder exists. One exists now: the Apple helper's `embed` (ADR-0038's amendment of this date). In 0.5.7 it ranks only the smart context's sections for a turn. Observed nodes and pointers get no vector. When vectors are added, `link::pointer` and `link::observed_batch` will set them during the idle upkeep (never on a request's clock), and only on an engine with embeddings. Until then, `NewNode.vector` stays `None`.
