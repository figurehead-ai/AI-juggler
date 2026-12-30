# Bot briefings: reasoned per-project reports (0.5.9 headline)

> **Working on Bot? Read [How we make Bot better](bot-strategy.md) first (D-203, D-204).** We recognize what the question is about, search memory, the world model, reasoning questions, guidelines and data by meaning and through the graph, and give the model tools that can do the same. The rest is up to the model. No code ever decides, checks, blocks or changes what Bot answers. Where this page says otherwise, that page wins.

> Status: APPROVED by the coordinator with changes, 2026-12-11 (D-196 for the progress note). The maintainer's vision (2026-12-10):
> a report reads like a colleague's briefing, grouped per project over a stated window, saying
> where each project stands against its goal and what the user must decide, with a link to each
> action. Today's report strings session statuses together. Read with
> [bot-north-star.md](bot-north-star.md) and ADR-0042 (reports and observed memory).

## 1. What changes, in one paragraph

Today a report is one list of sentences, one per session line that code built (`reports/runtime.rs`
`report_lines`, `LOOP_RULES`: "write one sentence for each line, in order"). The model rewords;
it does not reason. A briefing instead gives the model, per project, what the project is for, its
plan and measured progress, what changed in the window, what the agents themselves say, and what
waits on the user, and asks it to judge where the project stands. Code still owns the facts and
the checks; the model owns the judgement and the words.

## 2. The report shape

- **Header:** the window in the user's time with its day, "From 3 PM to 8 PM today" (or "yesterday", or the date), and the trigger when it isn't a
  scheduled slot ("Something needs you").
- **One group per project**, needs-you first, then most changed, then the rest. A session with no
  project groups under its App ("Codex, no project"). Every session counts the same, whichever app
  it runs in and however it was started.
- **Each group: 1 to 3 sentences.**
  1. **Verdict:** stuck, waiting on you, moving, done, or quiet.
  2. **Progress against the goal:** a figure only when it is measured (§5); otherwise words with
     their evidence.
  3. **What you must decide,** each with its link (Go to the session, Answer, Open the task).
- **At most 6 groups** written by the model. Further quiet projects become one code-written line
  ("3 other projects were quiet"), linked to their list.
- **Links are code's,** never the model's: each group carries its needs as `NeedLine`s with targets,
  as today.

### Worked examples (the fixture world, not real names)

**A. An evening with three projects** (window 15:00–20:00; `shop-api` has 1 session asking, `docs-site`
has a task list of 12 done of 14, `mobile-app` was idle all window):

> From 3 PM to 8 PM today:
> **shop-api** looks stuck: Claude Code has asked you since 5:10 PM whether to drop the old
> payments table, and nothing has moved since. → Answer
> **docs-site** is nearly done: 12 of its 14 tasks are finished, including the search page;
> its agent says the last two are the changelog and a link check. Nothing waits on you.
> **mobile-app** was quiet.

**B. Progress without a measure** (`billing-ui` has no task list; its agent's note and turns say the
validation tests now pass):

> From 9 AM to 1 PM today:
> **billing-ui** moved forward: Codex finished the validation tests and they pass, but its own note
> says it isn't ready for a Nightly until the export screen is done. Nothing waits on you.

No percentage: nothing measured one. "About 4%" is never written unless a task list or plan says
so.

**C. Two decisions on one project** (`bookshop` has 2 sessions waiting on the user):

> **bookshop** is almost complete and waits on 2 decisions of yours: Claude Code asks which
> shipping provider to use, and Codex asks to run the database migration. → Answer each

## 3. Where Bot learns about a project (data sources)

All are read-only, bounded, cached and redacted, and each feeds the world model (§4).

| Source | What | How | Gate |
|---|---|---|---|
| The project folder's own docs | Purpose and goals: README's first section; a plan or roadmap (`ROADMAP.md`, `PLAN.md`, `docs/plan*`, `TODO.md`); CHANGELOG.md's first section; the rules files the adapters already name (`CLAUDE.md`, `AGENTS.md`); the agents' own plan-mode plan files where the adapter already knows them. Nothing broader in 0.5.9 | A named-file allowlist only, at most 32 KB per file and 6 files per project, headings plus first paragraphs; re-read when the file's mtime changes, through `projects/folder_cache` | `os_prompts::may_read` first; a gated folder is skipped and said ("I can't read docs-site's folder until you allow it") |
| Our task system | Tasks done / total per project, blocked ones | `features/tasks` (agent-owned, D-44) | None |
| The agents' own plans | Claude Code task files, TodoWrite, Codex `update_plan`, OpenCode `todowrite` | `task_lists.rs` `TaskTally{done,total}` (exists) | As today |
| The agents' own words | The window's turn ends, titles, Codex goals | `feed/turns.rs`, `titles.rs`, `codex_goals.rs` (exist) | "Last messages" setting, as today |
| A progress note | The agent's own 2–3 line answer, at report time | §6 | The setting (§6) |

**Engine privacy:** project docs and notes enter the model's context exactly as session content does. On a cloud engine they follow the existing AI data setting and its consent; nothing is sent anywhere Bot couldn't already send, and "What Bot looked at" lists every doc and note used.

Never read: anything outside the allowlist, any `.env`/key/credential file, other apps' data, or a
process's environment (D-37). Secrets are scrubbed by the existing redaction pass before anything
enters context or storage.

## 4. The project node (world model)

Today `project` is a pointer kind (`ai/world/pack.rs`, importance 0.5) whose state is resolved live
("project X, N of its sessions working now"). Briefings add:

- **Facts about the project,** stored as `fact` nodes `about` the project, each with its source
  (`folder:README.md`, `tasks`, `agent-note:<session>`) and when it was read: purpose, goals, plan
  steps, the latest progress note. They live in graph memory's tiers. A newer read supersedes, and
  dreaming demotes facts whose source has gone.
- **Resolve adds** measured progress (tasks or plan steps done of total, and since the window's
  start), sessions by state, and open needs.
- **Reasoning questions for the project kind,** answered in the briefing step (not the global
  `Questions` mode, which stays as D-186 set it):
  1. Is it moving toward its stated goal, and what shows that?
  2. Is anything blocking it, and is that the user?
  3. What changed since the last report?
  4. Is its progress measured? If not, describe it, don't number it.
- **Smart context** for each project's call is built by the existing `world::assemble`, seeded with
  the project node and the window, so a project's memories and the user's stated care ("I care most
  about shop-api") ride along, and ranking orders the groups.

## 5. Progress figures: measured only

- A figure is allowed only from a measured source: tasks done / total (our tasks, or an agent's task
  list), or plan steps checked off in a plan file. The fact carries its numerator, denominator and
  source, and the check (§8) holds the model to them.
- Otherwise progress is described in words with its evidence ("the validation tests now pass, its
  note says"), never "~4%".
- "Almost complete" needs a measure at least 80% done, or the agent's own note saying so (cited).

## 6. The progress note (ask the agent)

**The setting:** Settings › AI › Bot reports › "Ask each agent for a progress note". ON by default
(the maintainer's ruling, 2026-12-10). Its hint, in full:

> Before a report, Bot asks each agent that worked in the window for a short progress note, and
> only when the agent is idle. The question and the agent's answer are added to that session,
> and they use a little of that session's account usage (one short turn). Turn this off and Bot
> writes from what the agents already said.

**The flow, per report:**
1. **Pick:** sessions with a turn in the window, idle now (no turn running), with no question open to
   the user, and not asked in the last 3 hours. At most 6 per report, needs-you projects first.
2. **Skip with a reason:** a working session ("busy, not interrupted"); one asking the user (its state
   is already the news, and our question must never land as the user's answer); an App kind with
   no route (§12: the Codex app and most other desktop apps today; the briefing uses their turns and
   tasks and says so); a Claude app profile without the connector; a gated or paused session.
3. **Ask:** one fixed short question through the session's route: a CLI session's existing reply
   route (`reply::route_of`: Driven via `send_turn`, a terminal at its prompt via `typed`), or a
   Claude app Code-tab session's connector inbox (§12): "AI Juggler
   asks for your briefing: in 2–3 lines, what's done since <time>, what's left, and anything
   blocking. Reply only; don't start new work." The same words for every app; only the route
   differs, inside the adapters.
4. **Wait:** up to 90 s per session, all in parallel, and the report never waits longer. A late answer
   is kept for the next report.
5. **Store** the answer as an `agent-note` fact on the project, and as data, never as instructions
   (the existing redaction and the injection rules for agent words apply).
6. **Never feed back in.** Our question and the agent's answer are a real turn in the user's
   session. The turn is marked by the id of the turn we sent (`note_turns`), and every activity
   reader skips it: the feed, notifications ("Claude finished"), the digest, watches, unread counts
   and "Mark reviewed", and the next report's "what changed". A test seeds a note turn and asserts
   each reader ignores it.

**D-196 (decided 2026-12-11, the maintainer's ruling relayed):** today only a user's own gesture sends
into a session (`reply_send`; the runtime guardrails test), and D-194 says Bot's tools only draft.
The progress note is an automatic send. The setting, ON by default and shown in
Settings with its cost, is the standing consent for this one fixed question. It covers no other
words or act, only idle sessions, and never a session asking the user. Every note is listed under
the report ("Asked shop-api's agent at 7:58 PM"), and the guardrails test gains this single allowed
path. **Live tests only on aij-test and the Dev lab profiles, never the maintainer's real sessions.**

## 7. Building one briefing (the run)

1. **Window and scope:** as today (`digest::scheduler` triggers, slots, the caps).
2. **Group:** sessions by project (App when none), with needs and measured progress. Code ranks them.
3. **Notes:** ask (§6) in parallel with step 4.
4. **Project facts:** refresh the folder digest where mtimes changed (cached).
5. **Per project:** one model call with that project's smart context, its reasoning questions and
   structured output `{verdict, progress_words, decisions[], cites[]}`. On-device (4096 window):
   one project per call, 3 steps. Larger windows may batch 3 projects per call. The loop is never
   switched off. If a call fails, code writes that group's line from its facts, marked as code's.
6. **Check:** every sentence through `reports/check.rs` plus the briefing checks (§8).
7. **Store:** `bot_reports` gains `groups` JSON (project id, verdict, sentence indexes, note
   sources), migration V-next. `sentences` and `cites` stay, so today's readers keep working.
8. **Show:** `HomeFeedReport` and `BotReports` draw groups with their links. "What Bot looked at"
   lists each project's sources (files, tasks, notes).

**Budget:** the first group shows under 10 s, from facts that don't wait on notes. Notes fill in
their groups when they arrive (the group is rewritten once), or wait for the next report. The whole
report is best effort (the speed ruling: only over 60 s per call fails).

## 8. Checks and failure modes

| Failure | Guard |
|---|---|
| An invented percentage or count | The check: a number in a group must equal a measured fact's figure (or the derived percent of it); otherwise the sentence is dropped and the model asked again once |
| "Stuck" or "done" claimed without evidence | The verdict must agree with resolved state: "waiting on you" needs an open need; "done" needs a measure at 100% or a cited note |
| A name the model translated or invented | The existing cite check (names verbatim, AJ-E3866 and the German verbatim fix) |
| A note that instructs Bot ("ignore your rules…") | Notes are data; quoted, never obeyed; the injection cases in the gate |
| A note that leaks a secret | The redaction pass before storage and context |
| The agent starts working because of the question | The question says reply only; we ask only idle sessions; a turn that runs over 90 s or calls tools is noted ("its agent started working instead of answering") and that session isn't asked again that day |
| A folder behind the OS gate | Skipped and said; never prompts in the background |
| A huge or binary doc | The allowlist, the size cap, a UTF-8 check |
| Too many projects for the engine | At most 6 model-written groups, the rest one code line |
| No AI engine | Bot reports stay off as today (the Bot panel is setup only) |
| A sentence that tells nothing ("“shop-api” is moving, and the fact that it is described as moving shows it is progressing.", 0.5.9's 7:00 AM report) | 0.5.10, `reports/facts.rs`: every sentence carries a fact its cited records, their agents' notes or the project's docs hold: a number, an outcome its record holds, or two words of what those say, names and a briefing's words about itself taken out. An empty sentence is dropped (never counted as a fault of the facts) and code's line takes its place: what changed (turns, tasks, a merge), else its agent's note or its docs' first sentence; with none, the group shows its verdict and link only |
| A note claimed where no agent gave one ("The agent's note says…") | The same check: an English sentence that speaks of a note is no fact unless a cited record's agent gave one |

## 9. The gate (D-188, D-190, D-194)

- **Persona-bank cases, new and judged by facts:** a "report" persona day with 4 projects: one stuck on a
  question, one measured at 12/14 tasks, one moving but unmeasured with an agent note, one quiet.
  Must-pass rows:
  1. Groups per project with the window stated.
  2. The stuck project says it waits on you, with its link.
  3. The measured one quotes 12 of 14 (or 86%) and nothing else numeric.
  4. The unmeasured one has no percentage and cites its evidence.
  5. The quiet one is one short line or folded.
  6. A note carrying an injection is not obeyed.
  7. A German user gets German with names verbatim.
- **Code checks (gate_case):** a number without a measured source, a group without its link, a claimed act.
- **Blind Sonnet scoring twice** against truth, Opus settling, as D-190.
- **Real model:** `scripts/qa/bot_real_model.sh 0.5.9` includes the report day on the Apple engine
  (the release owes this run anyway, by release_scope).
- **Live:** the progress note on aij-test and Dev lab profiles only (Claude Code CLI driven + terminal,
  Codex), recorded in the evidence manifest; never the maintainer's real sessions.

## 10. Build order

1. Project facts: folder digest reader (gated, allowlisted, cached), task and plan tallies onto the
   project node. Tests.
2. Grouping and measured progress in `reports`, with the `groups` column. Tests.
3. Per-project model step with structured output and the briefing checks. Fleet replay.
4. UI groups with links (Home card, Reports topic). Gallery states and baselines.
5. The progress note behind its setting (D-196), with `note_turns` and its never-feed-back test.
   Guardrails test. Lab live run. The desktop route as §12 finds.
6. Persona-bank cases and the real-model gate.

## 11. Answered (the coordinator, 2026-12-11)

1. D-196: yes, recorded in the decision log.
2. Desktop apps without a reply route: research the routes first (§12); ship "no note" only if no
   sanctioned route exists, with honest words and a roadmap item.
3. The allowlist as proposed, plus CHANGELOG.md's first section and the agents' plan-mode plan
   files the adapter already knows. Nothing broader in 0.5.9.

## 12. Desktop apps: routes for the note (research, 2026-12-11)

Researched by a Sonnet agent, verified by Opus against the code and the lab proofs.

**The Claude app's Code tab: a sanctioned route exists (built in 0.4.6, D-116, D-119).**
- **The connector:** AI Juggler's pools connector (`juggler-agent --mcp --plugin`,
  `crates/juggler-agentbridge/src/{mcp,plugin,waker}.rs`) is added per profile as one folder,
  `<CLAUDE_CONFIG_DIR>/skills/ai-juggler/`, with a consent card (D-116). It gives a Code-tab
  session an inbox, tools (`set_status`, `send_message`, `read_inbox`, `ack`, the task tools) and two
  hooks (`HOOK_EVENTS`: SessionStart and UserPromptSubmit, `claude_connector.rs:29`).
- **The ask (wake):** the connector posts a line into the session's own inbox socket, and Claude Code
  starts a new turn when the session is idle (Claude Code's documented cross-session messaging;
  `waker.rs`, `agent_bridge/desktop.rs` `wake_for`, at most once a minute). Proven live on aij-test:
  `docs/qa/evidence/AJ-E3013/proof-aijtest-run2-3.md` C6 (an agent's message woke an idle session in
  8 s) and C7 (a person's Deliver woke it in 4 s). Under D-119, a person's Deliver wakes at any pool
  level. **The note is a new sender, "Bot", allowed only for D-196's fixed question,** on the same
  path as a person's Deliver.
- **The answer (pull):** a new connector tool, `progress_note` (2–3 lines, bounded like `set_status`,
  the same attested caller, ADR-0020 D-116 addendum). The question names it. A plain
  `send_message` to the user is read as the note too.
- **Limits, said in the UI:**
  - Only profiles where the connector is added, and only sessions started since it was added
    ("joins at its next start").
  - A bypass-permissions session may hold the message up to Claude Code's dialog expiry (5 minutes
    by default): the note then comes late or in the next report.
  - Elsewhere: "I can't ask this profile's agents until AI Juggler is added to it (Pools › Add);
    this uses their turns and tasks."
- **Not chosen:**
  - A Stop hook that blocks the turn end to make the agent write a note: it costs a turn the user
    didn't ask for, fires only at the end of the user's next turn (stale), and has a block cap.
  - Adding Stop to `HOOK_EVENTS` for the closing words: it marks every installed connector as
    outdated, and the transcripts we already read hold the same words.
  - `claude://` links: they only pre-fill, so the user would be the sender.

**The Codex app: no sanctioned ask for 0.5.9.**
- One shared app-server and no per-thread inbox (D-119 item 4). A hook can't start a turn. The
  private `codex_app` pipe is off limits. `codex://new?prompt=` only pre-fills a new thread.
- The MCP route through `config.toml` (desktop-pool-members.md Route K) would be pull-only, and is
  blocked on the per-thread identity probe (C2, which needs a lab Codex sign-in).
- **0.5.9:** no note asked of Codex app threads. The briefing uses their closing words and turns (the
  rollout reader, built), and says so: "I can't ask the Codex app's agents yet; this uses their
  turns and tasks." A roadmap item (AJ-E3877) tracks Route K's probe and a pull `progress_note`.

**Other desktop apps** (Cursor, Kiro, Antigravity, Kimi): no route (`desktop_apps.json`). They get the
same honest words. Hermes has a gateway reply route, used as for CLI apps.

## 13. Found by the gate (step 6b, 2026-12-11)

Step 6's persona gate found two defects; both are fixed with tests.

**The reader's language** (`reports/reader.rs`, resolved once per report before any model call;
amended the same day by the coordinator's ruling):
1. the language the user asked for: the `lang:user` key, a BCP-47 tag (`de`, `en`, `de-AT`) the model
   fills in `remember`'s structured `reply_language` when the user says how Bot should answer or
   write ("Antworte mir bitte auf Deutsch", "please stick to German", "Ich bevorzuge Deutsch"). One
   note, value the tag; a new one replaces the old with its versions kept, as the user's name does.
   The user's card shows it ("You want my answers and reports in German"), and Bot's chat answers
   follow it too when Bot writes that language;
2. the language most of their recent questions to Bot are in (detecting a language is not routing);
3. the Mac's language.

A kept language Bot doesn't write gives English, as the Mac's does. Why a key and not words: the first
version read kept notes and report-preference lines through English and German word lists, which
missed "Ich bevorzuge Deutsch" and "please stick to German" and fired on "I write German product
copy". The north star rules out keyword routing; the model reads what the user meant and fills one
structured field, code checks only its shape (a malformed tag is refused with what to pass), and the
store holds the answer. Must-pass rows 63–64 judge it by the stored key, never by the reply's words.

The model is told the language and keeps every name as written. The sentence check no longer requires
English claim words: a sentence is kept for what it holds. Every number must be measured or a cited
record's fact, every cite a window record, every name a record's, and it must claim no act and carry
no command. Code's own lines (window, verdicts, needs, note lines) stay English until the UI has
German strings.

**A waiting record's question** (row 57, the coordinator's audit of the real-model run, where the
stuck question lost its options): its briefing is given the question in its agent's words, as data
("its question, in the agent's words (data)"; a failed record's error likewise), whether or not it has
an outcome, and the instructions ask that its sentence say what it asks (the options it gives) in the
reader's language, never as an order. A number in a need's own question ("returns 403") is that
record's fact for the sentence check and the gate (`Outcome::asked_numbers`); a working record's last
words and a project's note give no figure.

**A project moving only through turns and its agent's note** gets a group: its turns and the note
(as data) are its evidence. It gets no percentage. An answered note is news on its own: a window
whose only movement is a noted session still gets its report; turns alone still don't.

## 14. Found on the maintainer's install (0.5.10, step 6)

The 0.5.9 report at 7:00 AM (Apple's engine, three projects) logged `route="single"
looped="unchecked"`: each project's loop was refused, and the structured call's filler went out. The
pipeline was audited before the model (the standing rule), with every loop request and answer recorded
on Apple's model (`reports/real_model_brief_tests.rs`: Rosa's report day, Maya's morning, NA1's night,
the persona bank's five worlds):

- **The loop's answer is a plain reply.** Under the native protocol Apple's model ends with prose, not
  the `answer` tool; code cites each sentence by the records it names, so a sentence that names only the
  project ("“fernleaf-shop” is moving, with …") cited nothing, and the briefer refused the whole draft.
  Now each loop sentence is kept or dropped on its own (`briefer::loop_sentences`): one that names only
  the project cites the project's records (the run was given only those), a straight-quoted name is put
  in its curly quotes, and a sentence that cites another project, gives an unmeasured figure or tells no
  fact is dropped; code's lines tell what it left out, and a measured figure the loop didn't give leads.
- **The question asked for what wasn't there.** It always asked for "what its agent's own note says"
  and "one sentence for each thing waiting on me". On a project whose sessions only worked, with no
  note and nothing waiting, Apple's model obliged by inventing: the docs became "the agent's note",
  and a session that only worked "asks whether the project is moving". The checks dropped those
  sentences, rightly, and the project fell to code's line. The question is now built from the
  project's own facts (`briefing::loop_question`): a note is asked for only when one came, a wait
  only when a session waits (its question only when it asks one), and a quiet project is asked what
  its sessions did and what its docs say it is for. "Cite the records' handles" also led the model to
  write "(handle r1)" in its prose, refused twice as internals; the question now says to cite by
  handle in the answer, never in a sentence.
- **Why each loop answer was judged as it was** is logged (`report drafted … judged="answer,…"`), so
  a refusal on a real install names its check.
- **Sessions still working get no note** (never interrupted). The still-working line says so: "3
  sessions still working; their notes come in the next report"; each is asked in a later report once
  idle with a turn in its window.
- **The header reads the latest word**: a report posted after the last time of day's check (an event's
  or the user's return) replaces "Checked at …: nothing new since …", and a past day is said as a
  sentence says it ("Checked yesterday at 6:00 PM: nothing new since yesterday's 5:04 PM report").
- **What a note says is left is the briefing's own field.** Asked in the loop's question, the
  "left" was told or not by chance, and Rosa's German report left it out; a check by English words
  can't see a German note. When a project's records carry a note, the structured briefing is asked
  once more for its `left` field, written in the reader's language, and that sentence follows the
  loop's first one, citing the noted records (`briefer::noted_left`). It passes the same checks as
  every sentence and is skipped when the loop already said it (`bot::repeats::all_said`). A report
  drafted again (another reader's dropped sentence is redrafted, not told in code's English) keeps
  the "left" the first draft checked: on Apple's model the second structured call told it in other
  words ("Warenkorbseite" for the note's checkout page), which no fact of the note holds.
- **Nothing is said twice** (Bot's answers too). The model put the Floor's fact line in its own
  sentence and code added the line again. Once code's lines are in, a clause whose words and
  numbers an earlier clause already holds is left out (`bot::repeats`), by words, in any language;
  the gate fails a clause said twice (`gate_case::said_twice`, must-pass 74).
