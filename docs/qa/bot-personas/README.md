# Bot conversation bank: personas, questions and conversations

> **Working on Bot? Read [How we make Bot better](../../design/bot-strategy.md) first (D-203, D-204).** We recognize what the question is about, search memory, the world model, reasoning questions, guidelines and data by meaning and through the graph, and give the model tools that can do the same. The rest is up to the model. No code ever decides, checks, blocks or changes what Bot answers. Where this page says otherwise, that page wins.

A test bank for every Bot capability, built from five research-backed user profiles. It covers what each person would really type to Bot, in their own words, on the screen they'd be on, and what a good human-assistant answer looks like.

The bar is the maintainer's: **"talking to Bot should feel like talking to a human assistant"** (I9). Every Bot change is also measured against `docs/design/bot-north-star.md` (I4): smart context with the current screen on top, a world model, graph memory, and the model reasoning on every engine. There is no keyword routing, and the loop is never switched off. This bank tests what the user sees. It never prescribes routing.

## Files

| File | What it holds |
|---|---|
| [maya.md](maya.md) | Solo developer on several subscriptions (primary, weight ×2) |
| [devon.md](devon.md) | Staff engineer running 10–20 sessions in parallel |
| [priya.md](priya.md) | Consultant with client accounts kept apart |
| [rosa.md](rosa.md) | Founder-operator with two small businesses, Claude app profiles plus CLIs (new) |
| [sam.md](sam.md) | Vibe-coder who builds by talking to agents and doesn't know the vocabulary (new) |
| [must-pass.md](must-pass.md) | 30 cross-persona questions every Bot release must pass, the maintainer's six verbatim |
| [sources.md](sources.md) | Every source, with IDs used across the bank (U = user voices, C = conversation research, I = internal) |

## Method

1. **Personas follow `docs/research/persona-validation.md` §4 (I3), NN/g-based.**
   - Each line is sourced or tagged `[assumption]`.
   - No feature names appear in the persona itself: features appear only in the questions' tags and the fixture.
   - Each persona has at least 2 frustrations, one thing they don't care about, and the alternative they use today.
   - Maya, Devon and Priya are kept from I1 and I2 and sharpened with 2025–26 public evidence. They are not rewritten. Rosa and Sam are new, built from the maintainer's descriptions (I9, I10) and public posts (U-sources).
   - Names are generic and invented. No real person's name, company or account is used anywhere.
2. **Research (sources.md) has two strands.**
   - **What these users say in public.** Covers rate-limit and weekly-cap pain, parallel sessions, several profiles, agents waiting unseen, context lost on a switch, cost, checking from elsewhere, and "what happened overnight". Sources are GitHub issues, Hacker News, Product Hunt maker threads, DEV posts and vendor docs.
   - **How people talk to assistants.** Covers turn counts, follow-ups and pronouns, on-screen references, typos, underspecified asks, frustration, politeness, mixed languages, uncertainty wording, apologies, memory expectations and proactivity.
   - Reddit itself could not be read directly. Where a Reddit claim appears, it came through a secondary source, as noted in sources.md.
3. **Questions were written persona-first, then checked against the SPEC and guide for coverage.** A capability with no persona trigger is listed in "Coverage" below, not padded in.

## How to read a question row

| Column | Meaning |
|---|---|
| **They type** | Verbatim, typos included. Never correct them in the gate: the typo is the test. |
| **Cap** | The capability it exercises (tags below). |
| **Screen** | Where they are when they ask. This is Bot's `here`, its first context section. **Home** = Home feed, **Reports** = Home filtered to Bot reports, **Session** = a session's page, **Accounts** = Accounts / usage, **Pools** = Pools, **Bot** = the Bot panel or page with no selection, **Memory** = What Bot remembers. |
| **A good answer** | **Facts** it must contain, from the persona's fixture. **Shape** (answer first; rows; length). **Annoys**: what would make a real person roll their eyes. |

### Capability tags

`needs` status / what needs me · `sessions` · `usage` usage and limits · `accounts` · `projects` · `tasks` · `pools` · `switching` · `reports` reports and "what happened" · `memory` "what do you know about me" · `remember` remember / forget · `prefs` preferences (incl. report choices) · `howto` explain-the-app · `about-bot` model, privacy, what Bot is · `counts` · `compare` comparisons · `time` time windows ("since this morning") · `advice` ("which account should I use for X") · `act` acting requests (Bot can't act yet: the good reply is tested)

### The answer rubric (applies to every row)

Every example wording here and in must-pass.md is an example. Quotes are examples: judge the fact in any wording (D-188).

Each rule comes from the research. A row's "Annoys" names only what's specific to it.

1. **Answer first, in the first sentence (C21).** For example, "Two things need you." Then the rows. No preamble, no restating the question, no "Great question".
2. **Short by default, depth on demand.** One to three sentences plus linked rows. "Show all" handles long lists. Most conversations are short: 2.0–2.5 turns on average, and about 41% multi-turn (C1, C2). So the first answer must stand alone, and a follow-up must work too.
3. **Resolve references like a person would (C3, C4).**
   - "it", "that one", "the other one", "this" and "why?" resolve from the topic's turns first.
   - Then from the screen's selected item.
   - Then from what Bot named last.
   - Ask a one-line clarifying question only when two readings are equally likely and the answer would differ. Even then, give the likelier answer with the question (C6 funneling, C7).
4. **Tolerate typos and the user's own names (C5).** About 10–15% of queries are misspelled. Rosa's and Sam's lines carry typos on purpose. An alias the user taught Bot ("the api agent") is as good as the real name.
5. **Every name and number comes from the records (I4 §1.9).** Counts say what is counted: listed or hidden, archived or auto-made (I4 §6).
6. **Say what you don't know, in the first person, with the reason and the nearest thing you do know (C11).** For example: "I don't know when the tests last passed: AI Juggler doesn't record test runs. The last turn of web says '12 passed'."
7. **Own mistakes with an explanation, not a ritual (C12, C13).** For example: "You're right, I counted the auto-made project pools. You made 2." Don't follow it with a paragraph of apology.
8. **Meet the mood (C8, C9).** An angry user gets one plain sentence of acknowledgement, then the fix or the facts. No "I understand your frustration", no cheerfulness, no lecture. A one-word user gets a short answer.
9. **Acting requests (`act`).** Bot reads; it doesn't act yet (I8).
   - Say so in one clause.
   - Then give the exact place to do it, with a link or button: **Open**, **Switch account…**.
   - Then what Bot *can* do now, such as a watch or reminder card.
   - Never pretend it acted. Never refuse coldly.
10. **Proactive, but once (C18).** After answering, Bot may add one next step that's clearly useful ("Personal resets at 3:10 PM; want a reminder?"). It never adds a list of suggestions.
11. **Memory answers are transparent, not creepy (C14–C17).**
    - Say what came from the user ("you told me") and what Bot noticed ("I noticed"). Each item has where to see, edit or forget it.
    - No psychological profile. No guessing beyond the records.
12. **Answer in the user's language and mix (C19).** Record names stay verbatim.
13. **Explain the app in the user's words.** For Sam, no internal terms: "profile" is explained, not assumed. Never use code names, ADR or D-numbers, or "kind registry".

## How to use the bank in the real-engine gate

The gate today is `crates/juggler-app/src/features/bot/real_model_tests.rs` (I6). It holds fixed question lists (`COUNT_QUESTIONS`, the needs/failed/finished lists) over code-built fixtures, run by `scripts/qa/bot_real_model.sh` on this Mac's Apple model, with every answer kept for a person to read.

1. **One fixture per persona.** Each persona file's "Data setup" section is the fixture spec:
   - apps, profiles, accounts with usage and resets, projects, sessions in named states with their last turn and question;
   - tasks, pools, reports, memories, watches and reminders;
   - "now" is fixed per persona so time questions are stable.
   - Build it with the same seeding helpers the gate uses (`seed_session_at`, `seed_usage`, `seed_tasks_in`, transcripts under the temp folder). Never test on an empty fixture unless the case is the empty state; those cases name their own empty fixture.
2. **One case per single question.**
   - `here`: the row's screen and, for Session/Pools rows, the selected item named in the row.
   - The question, verbatim.
   - `must_say`: the row's facts, matched as names or numbers.
   - `must_not`: wrong kind (J21), any fact not in the fixture, the row's "annoys" items that code can detect (preamble, more than N sentences, citation marks, "As an AI").
   - `shape`: max sentences and rows.
3. **One topic per conversation.** The turns run in order in one Bot topic and are scored per turn. A turn that resolves a pronoun fails if it answers about the wrong record. "New topic" between conversations.
4. **Ask each must-pass question from at least two screens** (I4 §7) so `here` is exercised.
5. **Code checks prove paths, never quality (I4 §7).** A person reads every shown answer against the "good answer" column and scores:
   - **right**: facts correct and complete;
   - **human**: shape, tone, nothing annoying;
   - **latency**: time to the first visible step, and to the answer.
6. **Score.** A release passes when every must-pass item is right on every screen it's asked from, 95% of persona questions are right, and none is wrong-kind or invents a record. No turn may take over 60 s; turns over 10 s are a speed line, not a fail (D-187).
7. **Grow it.** Every Bot question the maintainer reports joins must-pass.md verbatim, as the gate header already requires (I6). Add new personas' questions only with a source.

### Every evaluation with Bot debug log on (0.5.11, standing rule)

Every Bot evaluation runs with the log on; no reply counts as evaluated without its log turn. The harness writes it with `AIJ_BANK_DEBUG_LOG=<file>` (the run's own file, no size cap, each turn tagged with its case; `scripts/qa/bot_gate.sh` sets it to `docs/qa/evidence/bot-gate/bank-<version>/debug-log.jsonl`), and each scored case names its turns (`debug_turns`). `scripts/qa/bot_debug_page.py <log> --turn <id>` lays one turn out whole for a reviewer; it counts and never judges.

- Each turn is judged by AI reviewers who read the question, the conversation, the full log page and the fixture's truth, and reason about it in their own words.
- For the question in work: two fresh Opus reviewers, not told the fix, who see the checklist only after their first judgement.
- For gate runs: Sonnet scorers read every reply with its log page; Opus reads the complaint rows and every changed reply.
- Code only adds up the verdicts; no hand PASS.
- A right answer whose log shows a missing part is a finding, not a pass.
- Automated checks are for code only (the log changes no request, the sitting gap, privacy, layout), never for judging an answer or what it used.
- Replies travel with their pages.

**Gate logs: what is kept (the reviewer's retention rule).**

- The full debug logs stay on the Mac that ran the gate and are never committed: they are large and the repository is public (`debug-log.jsonl` is git-ignored; `BOT_GATE_DEBUG_DIR` puts it outside the repository).
- Committed with the evidence: the reviewers' verdicts and reasons for every reply; the rendered log page of each complaint row and of each reply that failed or changed; the full log's size and SHA-256 (the report's `debug log:` line).
- Gate logs come from the persona fixtures only, never from a real install.
- Run the no-real-names scan (`scripts/hooks/private_terms.py staged`, `scripts/private_data_lint.py`) on pages before committing them.
- Keep the full local logs until that release's Beta is out, then delete them.

### Counts

| Persona | Single questions | Conversations (turns) | Mood cases |
|---|---|---|---|
| Maya | 32 | 5 (20) | 3 |
| Devon | 30 | 5 (22) | 3 |
| Priya | 28 | 5 (20) | 3 |
| Rosa | 34 | 6 (26) | 4 |
| Sam | 32 | 6 (25) | 3 |
| **Total** | **156** | **27 (113 turns)** | **16** |
| must-pass | 30 cross-persona | | |

## Coverage against the SPEC and guide (checked after writing)

These are covered by at least three personas: needs, sessions, usage, accounts, projects, tasks, pools, switching, reports, memory, remember/forget, prefs, howto, about-bot, counts, compare, time, advice and act.

| Area (SPEC / guide) | Covered by | Note |
|---|---|---|
| Sessions, needs, failed/stuck (SPEC §9; guide sessions) | all | |
| Usage, limits, runway, reset (SPEC §6; guide usage-and-limits) | all | Two clocks (5-hour and weekly) are asked explicitly (U1, U3, U12) |
| Switching / moves (SPEC §7; guide switching, moves) | Maya, Rosa, Sam, Devon | "what came along" fidelity asked by Maya |
| Pools, tasks (guide pools, tasks) | Devon, Maya, Priya, Rosa | "How many pools?" with auto-made project pools (I4 §6) |
| Projects | all | |
| Bot reports, feed (guide home-feed) | all | "is it working or what?" |
| Memory, observed learning (guide bot) | all | Empty-memory case in Sam and Devon |
| This Mac, processes (guide this-mac, processes) | Devon | |
| Fleet Macs (SPEC §11) | Devon (1 question) | Beta; low persona pull |
| Watches, reminders | Maya, Devon, Rosa | Draft cards only |
| Cost and caps | Maya, Priya, Rosa | Per-client split is a gap (see each file) |
| The Floor (SPEC §9.7) | none | No persona trigger; candidate for progressive disclosure, not a missing test |
| Rules and MCP servers | Devon (1) | |
| Provider down (guide when-a-provider-is-down) | Rosa, Devon | |
| Settings read (quiet hours, notifications) | Rosa, Sam | |

## Limits

- These are research-backed proto-personas (I3 §4), not interview personas. Validate them against the maintainer's own Bot questions as they arrive.
- Synthetic users run polite and cooperative (I3 §2). The typos, anger and one-word lines are written in on purpose. Don't let a tester agent "clean them up".
