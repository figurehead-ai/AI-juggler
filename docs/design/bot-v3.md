# Bot v3: the design from the five-angle review

**Status:** approved by the maintainer on 2026-12-18 (D-200). It builds out the north star (`bot-north-star.md`) in three phases, each slice its own pull request to main, measured on the gate (§3.8) before and after.


This design comes from five read-only reviews of the code on `main` (0.5.10) and of the maintainer's installed Nightly. The installed Nightly was read for counts and dates only, never contents. The five angles:

1. What the model actually receives.
2. Memory's life cycle on the real install.
3. The world model and reasoning questions.
4. Tools, loop and prompts against best practice.
5. Why our gates let bad answers through.

It stays inside the north star (`docs/design/bot-north-star.md`): smart context, a world model, graph memory, and model reasoning on every engine.

---

## 1. What is actually wrong

The engine is built. We starve it, override it, and then don't test it.

### A. Code writes answers the model should write

- **The memory answer:** `about.rs:357` puts **"My memory is empty so far."** into context whenever no v1 Note, Preference or Observed record exists. That's the case on the maintainer's install, even though the graph holds Patterns and Events. The model paraphrased this line into "I have no memory of what you've done".
- **The reports answer:** feature facts are pre-written answer sentences joined with `"; "`, labelled "read by code" and "in your own words". The model recites them. That was the 130-word reports answer.
- **Code fallbacks after two refusals** (`ending.rs:129-332`):
  - `plain_reply`: a blind call that sends only the question, told to mention nothing of the user's;
  - `found_lines` / `about_facts`: code-joined text posted as Bot's answer;
  - a fixed line picked from a list of thanks words.

  Each of these is a canned answer, against the north star.
- **About 28 refusal classes** with fixed notes and one redraft. On a 3B model, the outcome is mostly the code fallbacks above.

### B. The smart context is the smallest thing in the request

- On the 4K Apple row, the world-model section gets **380 tokens and is the first thing dropped**. The instructions alone get 790 to 915.
- On step 1, about **1.3K tokens sit unused**, and the world section never gets them.
- The user card ("you") gets **90 tokens**: name, language, 3 told items, and counts. It carries no Patterns, nothing Bot noticed, and no habits.
- An embedding "aside" check can strip the card down to name and language. Its ASIDE anchors include self-statements ("I'm Dana…").

### C. Memory about the user can't reach the model

- On device, anything reached only from `user:me` is dropped (`assemble.rs:828`).
- The user node is excluded from memory seeding (`:612`).
- Patterns and Events are stored with no label (`gate.rs:639,652`), so phrase search never finds them.
- Result: the 19 behaviour Patterns and the account Patterns can't reach "what do you know about me" on any engine.

### D. Memory barely fills

Real install, counts only:

- **The raw material is there:** 6,322 notices, 179 sessions, 84 projects and 12 Accounts.
- **What became memory:** 51 Events and 26 Patterns, all written today. 0 told items, 0 observed preferences, 0 reflections kept.
- **The causes:**
  - **8 of 18 event kinds have no writer:** session ended, task closed, switch done, account added, need raised, usage crossed, sign-in ended and question asked.
  - **Over 5,300 notices map to no event kind:** asks, review and leftovers.
  - **All 135 merged PRs were dropped:** they have no project id.
  - **Only 4 surfaces observe the user:** 57 acts in 13 days, and none since 12-15.
  - **Saving from chat needs a trigger phrase:** facts are saved only on a keyword cue (`asks_to_keep`). Nothing is learned from normal conversation.
  - **Failures are silent:** reflect and rate record `failed:true` with no reason.
- **Dreaming works.** It has nothing to work on.

### E. Two knowledge systems

About 5,500 lines of code-written "about Bot" sections live outside the graph, with their own ranking and budgets:

- feature nodes, ready lines, topics, abilities, environment and the user card;
- the graph has no nodes for features, settings, screens, reports, the guide or the FAQ;
- the reports screen doesn't even point at reports (`screens: &[]`).

### F. The reasoning questions do no reasoning

- They are static strings: at most 2 per turn, "check for yourself, never say these", and nothing answers them.
- The measured best mode, which answered them in a separate call, was removed in 0.5.10.
- Nothing grows them from failures.

### G. The gate doesn't gate

- **About 70 of the 87 must-pass rows never run scored.** #42 "what do you know about me" is one of them.
- **The rows that run use small fixtures.** #42's only data state is an empty three-day persona.
- **There is no readability criterion at all.**
- **A failure can be passed by hand.** 0.5.10's real-model gate said **FAIL (memory 6 of 13)**, and a hand-appended PASS cleared it.
- **No check runs on the installed build.**

### H. Smaller issues

- **The label is wrong:** "Bot's own answer · not from your records" is set whenever no rows are cited, including answers grounded in the card, memory or the guide.
- **The disclaimer check misses this case:** it doesn't catch "I have no memory".
- **The alias-resolved question never reaches the loop.**
- **The recorded-request harness is broken on this Mac:** the window reads 0, so every request fails as TooLong.

---

## 2. Principles of the design

1. **The model writes every answer.** Code supplies data, checks claims and shows records. It never writes prose for the model to recite, and never replaces the model's answer.
2. **Context is data, not sentences.** Facts are structured fields (`times=9:00,13:00,18:00 days=every change_by=tell Bot`), never finished answer sentences and never `"; "` chains.
3. **One graph.** Everything Bot knows is a world-model node with a resolver, links and a reasoning question: the user's world, and Bot's own features, settings, screens, reports, guide and FAQ.
4. **Core memory is always there.** A real `<user>` block is present on every turn and never stripped. Retrieval fills whatever room is left, as much as it can use.
5. **Memory fills from what actually happens.** Every notice kind and every user act becomes an event, and patterns, preferences and facts are derived from them. Failures are logged with reasons.
6. **Narrow tools and fix-it errors.** Five tools with unambiguous arguments. A refused draft gets a specific fix-it note, with up to two redrafts.
7. **The gate gates.** Every must-pass row is scored, on long-running data as well as personas, for facts, forbidden claims and readability. Machine verdicts only. The installed Nightly is checked too.

---

## 3. The design

### 3.1 Request shape (every engine; the 4K Apple row shown)

The budgets are per window: this is the 4K row, and larger windows scale up (§6.1).

| Block | Tokens (4K) | Always? | Content |
|---|---|---|---|
| instructions | ≤ 770 (measured 742–760) | yes | the instructions (the current prompt version), their sections named as these blocks, with no quoted reply and no "can't yet" (§5, decision 4) |
| tools | ≤ 350 | yes | the 5 tools below |
| `<user>` | ~250 | **yes, never stripped** (only shortened) | name, language, top told facts, top observed Patterns (named, with counts and dates), Accounts by tool, this week's projects, the last 3 notable events |
| `<screen>` | ~120 | yes | screen, filter, the record in view and visible items, as graph refs |
| `<now>` | ~40 | yes | time, quiet hours, the next report |
| `<context>` | **all remaining room** (~1.5–2K on step 1) | elastic | the smart-context walk: keyword, phrase and whole-prompt seeds plus screen seeds; each line has its why |
| thread / last result | as needed | elastic | takes room from `<context>` on later steps |
| output | 250 | yes | |

- Code-built zero lines ("ports 0 · signins 0 …") are removed.
- Unused core room always flows to `<context>`.

### 3.2 One graph

- **New node kinds**, pointers with resolvers that return **fields**: `feature`, `setting`, `screen`, `report`, `guide_section`, `faq`, `provider`, `pr`, `watch`, `machine`.
- **App nodes for apps with no sessions.** `World` gets an apps list.
- **Links:**
  - screen `shows` feature or kind;
  - feature `configured_in` setting;
  - feature `documented_in` guide_section;
  - report `covers` project or session;
  - account `uses_provider`;
  - project `usual_account`.
- **`here` always seeds the walk:** the screen node, the filter node, the record in view and the visible records.
- **The parallel systems go:** `about.rs`, `features.rs`, `feature_nodes.rs`, `ready.rs`, `abilities.rs`, `about_reports.rs`, `environment.rs` and `user_card.rs` are retired as text sections. Their readers become node resolvers that return fields.
- **Report events:** posted, skipped (with reason) and changed become Events and Patterns. "How often" can then use both what is set and what actually happened.

### 3.3 Memory that fills

- **Event writers for every source:**
  - asks, review and leftovers notices get event kinds;
  - the 8 kinds with no writer get writers in their own modules;
  - merged PRs derive their project from the account and branch, or take the account as subject.
- **More observation:** session opens, switches, Home and needs actions, and Go to. A log explains why derive writes no preference.
- **Facts from conversation:** after each turn, the model proposes zero or more candidate facts or preferences. The existing write gate accepts or refuses them, and every refusal is logged with its reason. This replaces the keyword-only `asks_to_keep`.
- **Labels:** every Event and Pattern is labelled with its rendered sentence and indexed for phrase search, as bot-memory-v2 §13 requires.
- **Visible failures:** reflect, rate and derive log their reasons. "What Bot did while idle" shows them. An aliveness check fails when a sort with sources has zero items.
- **Dreaming stays.** It finally gets material.

### 3.4 Retrieval reaches the user

- The on-device `user:me` drop (`:828`) and the seeding exclusion (`:612`) are removed.
- The user node is always a seed. Meaning sets its weight and place, never whether it comes in (§6.5).
- What Bot knows about the user reaches the request as **named** items with counts and dates, from the graph's own nodes (§6.6), never "empty" while any sort holds items.
- The aside check never removes `<user>`. The self-statement anchors are removed from ASIDE.
- 0.5.11 (the 0.5.80 gate: "thx" read the user's work back, and a webhook's answer took a second sentence from the context): a turn whose meaning is clearly aside (`sense::ASIDE_CLEAR`, a wider margin than `ASIDE_BY`, measured on macOS's embedding) has its question after the context and one data line saying how it reads. Every block stays whole; only the order moves and a line is added.

### 3.5 Tools (five, narrow, typed, with one-line descriptions)

| Tool | Arguments | Purpose |
|---|---|---|
| `find` | kind, state, query, since, limit | list records; usage, settings and status are kinds too |
| `open` | ref | one record's facts, last turns and messages |
| `recall` | query, scope (user, memory, world, guide, bot), since | one search over the graph, memory, guide, FAQ and Bot's own nodes |
| `remember` | fact or pref or name, forget? | edits the user block (core-memory style) |
| `propose` | action (watch, reminder, setting, open, setup), ref, words | a confirm card |

- Error results say how to fix the call.
- Small engines use guided JSON `{answer, cites[]}`. The prose is always the model's.

### 3.6 Loop and checks

- **Hard checks stay:** secrets, numbers or names not in context, counts, and denying a memory or feature that the context holds.
- **The other classes fold into a single fix-it note** that names the offending sentence. Up to **2 redrafts**.
- **The readability check (already in `fix/bot-answer-shape`) stays:** answer first, short bullets, no `"; "` runs. The model rewrites its own text.
- **The last resort** is the linked records under one neutral lead line, for example "Here's what I found:". Never code prose, never a blind call.
- **Refusal or note: the redraft test** (the reviewer's kept-checks ruling, 2026-12-23). For each check, ask: *if every redraft repeats the fault, is the user better off with the draft or with the ending?*
  - **The ending is better: a refusal.** The draft is false and the user would act on it. Examples: a state or share its record contradicts, a reset on another day, room claimed on a full window, a lead-in with nothing after it, a time untold after one was said, or a refusal the run never had.
  - **The draft is better: a note.** It's sent back once with the sentence named and what's wrong; if every redraft repeats it, it ships as written. Examples: bare names that name a record, a question back before an answer, a disclaimer lead before the value, other talk of Bot's own steps, a citation mark ("(1)"), or an asked account with no row to show.
  - **A link follows the words.** A sentence that names one record while citing another of the same kind links, and is checked against, the record it names (`cite_moved` in the debug log).
- **Labels reflect the grounding:**
  - "From your records" when records are cited;
  - "From what Bot knows" for the user block, memory, features or guide;
  - "Bot's own answer" only when no context was used.

### 3.7 Reasoning questions, answered

- Questions become stored `question` nodes linked to a kind or node.
- A structured `checks` field in the draft answers them from context, on every engine. The answers appear in "What Bot looked at" and feed back as facts. They never choose the answer.
- Each failed must-pass or maintainer case adds a stored question on the node that failed, with its provenance. Dreaming prunes questions that are never used.

### 3.8 The gate

1. **Every must-pass row is scored** (1–87 and V1–V7). A coverage check by code fails the run on any unscored row.
2. **Two data states per row:** its persona, and a **long-running fixture**: weeks of sessions, 30–100 memories across tiers, a name, reports with skips, and non-default schedules. The fixture is generated, never copied from real data.
3. **A three-part rubric per case,** judged by an LLM against a fact checklist:
   - the facts are present;
   - no forbidden or contradicted claim ("no memory" while memory exists counts as **false** and blocks);
   - readability, with a code floor on length, sentences and `"; "` chains.
4. **Complaint rows block on any failure.** No baseline excuse.
5. **Held-out paraphrases:** 5–10 per complaint row, scored pass^k.
6. **Pairwise against the last shipped build** on complaint rows, with positions swapped.
7. **A post-Nightly installed-build check:** the installed app runs with a throwaway data dir seeded from the long-running fixture, on the on-device model, so no credentials are involved. It asks the complaint rows and paraphrases, and a failure blocks Beta.
8. **Machine verdict only:** `release_scope.py` reads the scorer's own line. A waiver names the row and reason and is told to the maintainer first.
9. **The recorded-request harness is fixed** on this Mac, so the request a question produces can always be printed.

### 3.10 Engine choice: smart, simple and honest (maintainer, 2026-12-18)

Today the recommender (`ai/service.rs:199`, `ai/models/recommend.rs`) picks Apple's on-device model on any Mac that has it. That model gives Bot 4K tokens, the very window this review found starving the context. The recommendation has to weigh what Bot needs, not only what's already installed.

- **Detect what's there**, read-only and never spending quota:
  - the hardware: chip, memory, free disk, Neural Engine and GPU class, and whether Apple Intelligence is on;
  - installed and downloadable local models (the catalog and feed), with each one's context window, speed on this chip class and footprint;
  - third-party engines the user already has, through their own sanctioned routes: Claude (Claude Code CLI or Agent SDK on the user's subscription), Codex CLI, and API keys the user has set for AI Juggler. Terms are read under "enhance, never replace"; a route whose terms don't allow this use is shown disabled, with the plain reason.
- **Recommend with reasons:**
  - **Recommended for this Mac:** the best engine for Bot by measured gate score (must-pass pass rate and readability on the long-running fixture), the context window and speed on this hardware. Example: "Qwen-X 8B, 32K context, about 6 s an answer on your M3 Pro, 5.1 GB download".
  - **What you already have:** for example "Apple's on-device model, ready now, small 4K window, answers about simple things well", plus any Claude or Codex engine found, as an opt-in. Cloud engines say plainly that Bot's turns use that subscription's quota and that the context leaves the Mac.
  - **One click** to download and switch, with progress, a disk check and a fallback to the current engine on failure. No settings maze.
- **Each choice states its trade-offs plainly:** privacy (on-device vs cloud), speed, quality (from our own measured scores, not vendor claims), disk and quota.
- **One pipeline:** the request shape (3.1) scales with the window. A 32K local model or a cloud engine gets a bigger `<user>` block, more `<context>` and full `recall` results. There's no per-engine logic outside the engine adapters.
- **The gate runs per engine class:** Apple 4K, the recommended local model and the opt-in cloud engine. The catalog's quality notes and the recommendation are generated from those measured scores, so a recommendation is never a guess.
- **Re-check:** when hardware or engines change (a new download, a CLI signed in, an OS update turning on Apple Intelligence), Settings shows a calm "a better engine is available" with reasons. It never switches on its own.

---

## 4. Phases

| Phase | Contents | Exit test |
|---|---|---|
| **1: stop the bleeding** (next 1–2 Nightlies) | 3.1 budget and `<user>` block; remove every code-written answer and fallback and "My memory is empty"; facts as fields; 3.4 retrieval reaches the user; 3.6 checks and labels; 3.8 items 1–4, 8 and 9; the post-Nightly check (3.8.7) | #42, #2, #66 and all complaint rows pass on the long-running fixture and on the installed Nightly |
| **2: memory fills, a smart engine choice** | 3.3 in full; aliveness counts; 3.10 detection and recommendation with the larger local models, measured on the gate | on the maintainer's install, after a few days of use, Events, Patterns and preferences grow from real activity; reflect and rate show no silent failures |
| **3: one graph, opt-in cloud engines** | 3.2 new kinds and the retirement of the code sections; 3.5 five tools; 3.7 answered and grown questions; 3.8 items 5–6; 3.10 Claude, Codex and API engines through their sanctioned routes | the full must-pass set on both data states, pass^k on paraphrases, no regressions pairwise |

0.5 Stable needs Phase 1 and Phase 2 green on the new gate and on the installed Nightly for a few days. Phase 3 can land in 0.5.x or open 0.6; that's the maintainer's call.

---

## 5. Decisions (maintainer, 2026-12-18)

1. **Phasing:** all three phases ship in 0.5.x. 0.5 Stable waits for phases 1–3 to pass the new gate and the installed-Nightly check for a few days.
2. **Engines:** Bot gets an **opt-in** engine that runs on the user's own Claude, or another API or CLI. It uses the same pipeline, blocks and tools, with a larger window and no separate logic. On-device stays the default. Every gate runs on every engine Bot ships with.
3. **Real-data check:** the post-Nightly check runs on the generated long-running fixture **and** on a read-only local copy of the installed app's AI Juggler data. Sign-in material and keychain items are excluded, the on-device model is used, and the run keeps only pass/fail verdicts per row, never content. The copy is deleted after the run.
4. **Instructions, measured (2026-12-18):** on the new request shape, the 0.5.10 instructions (prompt version 12, its sections named as the §3.1 blocks) measured **84 of 253** on the gate; slice 3's six rules and six examples under the 450-token cap measured **51**. The 0.5.10 text is the production text again (prompt version 16), without the quoted replies ("8.", "Anytime.", "I can't stop sessions yet: …", "Work Max or Personal Max?", "You have 4 accounts."), without "in your own words" and without "can't yet": each example says its condition and what to do in words, and an order is answered with where the user does it. It measures **742–760 tokens** (main or sub-agent, native or JSON protocol, English or German). **The 450 cap is lifted:** the instructions' share is 770 on the 4K and 8K rows, taken from the smart context's least share (650 → 330 on the 4K row, 900 → 630 on the 8K row); on a first step the smart context still takes every token the other blocks leave. Trimming is a follow-up, where each cut must hold the gate score.

---

## 6. Resolutions under D-202 (2026-12-22)

Question 1's design check (try 2's debug logs, 35 designed parts on its path) found places where this design contradicts itself or doesn't fit what was measured. These resolutions keep its intent. Under D-202, a part counts as working only when the debug log shows it working.

1. **Budgets are per window.** The §3.1 table is the 4K row. 8K and larger windows scale every block up (§3.10, "one pipeline"); Apple's requests measured 8,192 tokens with 300 for output. An answer cut off mid-sentence is a fault, whatever the row says.
2. **Prompt version:** the instructions are the current prompt version, not a fixed number.
3. **Patterns in `<user>` and in memory:** `<user>` always keeps the few strongest conclusions about the person. `<context>` adds the rest and never repeats one. One slot per fact (north star §1.7) wins.
4. **`<user>` size scales with the window**, like every other block. Its content list stays.
5. **"Decided by meaning":** the user node is always a seed. It gets a description of its own in the meaning scores, since nothing there stood for the user (every about-me wording measured nearest to "needs"). Meaning sets its weight.
6. **§3.4's memory topic against §3.2:** §3.2 wins. The memory text section is retired. The named items stay, coming from the graph's own nodes through resolvers.
7. **"Nothing is compacted"** stays true of what is sent now. The sitting rule is a rule about old answers: an answer from an older sitting, or to the same question asked again, is left out of the conversation part. The debug log says so, with the reason.
8. **Labels go by what the answer used and cites**, not by what was present in the request. A block that was present but not used doesn't make an answer "From what Bot knows".

9. **§3.6's two tiers, as built** (`crates/juggler-app/src/features/bot/agent/judged/`). One record of what a step was given and one reader (sentences, figures, frames, names) serve every check. The grammar each check reads is data per language, beside the thing it describes: an act tool's done and will words sit beside the tool, and the nouns that name the user's memory as a whole sit on the user node's kind.
   - **Hard** (2 redrafts, then the last resort): a secret; a figure, name or count that nothing given holds; denying what the context holds; claiming that Bot did something this turn that no tool did. The last one is added to §3.6's list because it is a false claim the user would act on ("I've set a watch", and no watch exists).
   - **Note** (every other class, folded into one fix-it note per draft, 2 redrafts, then the draft ships): each note quotes the sentence and the given line. Notes never lead to the last resort.
   - **What is given:** a tool's result always (only the step's own wording is left out). The user's words hold a figure, time or name said back, never a denial or a claimed act. Bot's own earlier reply is a note (said before) only for the same figure of the same subject. An earlier turn's line holds a figure of its own first named subject while its record is unchanged; changed, the note quotes the line as it is now; unreadable, it is a note.
   - **In a chat turn** (`agent/tiers.rs`): one budget of 2 redrafts in all, shared by the answer's check, the tiers, the run-on and the output cap. Each redraft gets one note holding everything open: hard faults first, then notes, then the run-on; a step cut at the cap is told to say it shorter. With the budget used, the drafts with no hard fault are the candidates: the one with the fewest open notes ships (the latest among equals), each open note logged; the last resort only when every draft had a hard fault. The checks the tiers read, and every older check that judged truth by words, no longer run on a chat turn's draft; other runs keep them.
   - **Earlier turns' lines** (`bot/given_before.rs`): each answered turn's given lines that hold a figure are kept with where each came from (a record by kind and id, a user-block line by its nodes and lead, another line by its lead), in memory, per conversation, for the last 3 turns. Before a figure one of them holds is trusted, the line is read again by that key: a record from the record now, the others from the lines the run built now.
   - **Known gaps** (cause, then owner):
     - unread-6 and -7: "per-client" resolves only by meaning to the per-account lines. Owner: group 1, the context.
     - unread-8 and -9: "it" is the account, and the guide never speaks of it. Owner: subject binding, a later group.
     - unread-23 and -24: the context. Owner: group 1.
     - read_first: the class is removed; a draft that only asks back is the model's own call, read by the reviewers.
     - A language mix ("2 laufende Subagenten" in an English draft, or English with "and" made "und"): no tier reads it. Only the language send-back before the tiers does, by the recognizer, and that is fooled by a few words of the other language. Owner: a later group.
   - **Style notes** (the reviewer's cause-2 ruling): talk of how Bot works inside ("There was an error in the arguments"), a training disclaimer when context was given, a question back when what was given answers it, and the user's records said as Bot's ("I have 4 accounts"), each by grammar data per language. A turn whose only open notes are style ones (these and the run-on) gets one redraft, not two, since a redraft costs the user about 10 s. "Here's what I found:" and "Shall I dig into anything more?" after an answer are none.
   - **What a line is spoken of with:** a kind declares the nouns of what its lines say (an Account's "% left" line answers "room"), and the computer's own line declares its own ("machine", "memory"). The Mac's nouns stand beside its line in `environment.rs` for now; they move to the world pack when the Mac becomes a kind there (the `machine` node kind above). A line is read with them when it, or the heading it stands under, is led by the kind's word. A feature node declares its act verbs (the reports: change, control, set, adjust) and what its facts hold ("report days: every day" holds weekends), so denying either is hard.
   - **"Learned" is held only to what Bot noticed:** "I haven't learned anything about you yet" is a false denial only over a line that says Bot noticed something, or its count of patterns. The accounts and sessions set up in the app are no learning, and the projects and apps a block lists from the user's activity aren't told apart from them yet: no line says where it came from. Over such a block the sentence passes. **The fix, at the merge:** the user card's activity rollups ("Apps the user's sessions ran in this week …", "Projects the user's sessions were in …") are built from Events and Patterns, and a `Keyed` line carries its nodes; "learned" is then held to the Keyed lines whose nodes are of a learned kind (a pattern or an event is learned; an account or a session is set up), by a flag on the kind in the world pack, never a list of words.
   - **A false ask of the user's, said back, is not judged:** on the loop's round 3, "I've also noted that you've asked me to set up AI Juggler, which hasn't started yet" was hard only for its keep claim ("I've also noted that …" with no keep this turn), not because the user never asked it. "You asked me to set up AI Juggler" on its own passes. The words it came from are no longer in the prompt, so no rule is added for it.
   - **What the tiers prove, and what they don't** (the live group-3 drafts, 2026-12-23): a reader rejected four drafts the tiers passed. So the tiers are never evidence that an answer is good. They are only the last guard against a few hard faults. An answer is judged good by a reader who reasons over the request and the draft.
   - **Two gaps, fixed at the source with no new class** (the reviewer's ruling; these drafts are the cases if either shows again):
     - **A claimed observation over a guide line:** "I noticed you've set up Notifications in Settings › Notifications" over the guide's general passage, which holds no fact about the user. The source is the guide passage in the request; group 1's gate keeps it out.
     - **The role swap:** Bot says the user's acts and told lines in the first person ("I am working on the project …", "I have not told you anything to remember"), or speaks of the user in the third person to them. Most likely, the source is the card's "the user" against the instructions' "you"; group 1's voice replay decides that.
     - If either still shows in a live answer after that, it gets a note (one redraft), never a refusal.
   - **A true draft that misses the question passes the tiers** (the reviewer's code review, 2026-12-23). Asked "how much memory this machine has ?", run 11's redraft "I have 4 accounts, 4 apps, 2 projects, 2 sessions (2 open), 3 tasks (2 blocked), 2 moves." ships: every figure is held, and nothing in it is false. No tier asks whether the answer answers. Between kept drafts, one that answers (a fact a given line holds, or a record cited) wins over one that doesn't, but a draft that answers something else still counts.
   - **The kept checks** in front of the tiers are listed in `agent/in_front.rs` (its module doc), each with its complaint row.
   - **Closed (the reviewer, 2026-12-23):** this is word grammar judging sentences; its job is to stop plain falsehoods, not to make Bot good. No new class, verb list or noun list without a false answer seen on the real install. A miss a complaint test covers keeps its old check in front of the tiers until the tiers cover it; any other miss is listed here.
