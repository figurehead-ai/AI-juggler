# Bot memory v2: one general memory model (0.5.10)

> **Working on Bot? Read [How we make Bot better](bot-strategy.md) first (D-203, D-204).** We recognize what the question is about, search memory, the world model, reasoning questions, guidelines and data by meaning and through the graph, and give the model tools that can do the same. The rest is up to the model. No code ever decides, checks, blocks or changes what Bot answers. Where this page says otherwise, that page wins.

> **Status:** accepted design. It is built in 0.5.10, the release that closes 0.5. The maintainer asked for it on 2026-12-14 and placed it in 0.5.10 the same day.
> **Reads first:** `bot-north-star.md`, ADR-0037 (memory and context), ADR-0038 (world model engine), ADR-0042 (reports and observed memory), `memory-score.md`.
> **Replaces:** the "outcome folded into an entity" model of 0.5.7 (`Op::Reinforce` on entity nodes) and the memory screen's entity rows. It amends ADR-0038 §2 (links) and §4 (dreaming). It keeps gyrus, the pack-as-data, tiers, score, the forget path and smart context's pipeline.

## 1. Why

On the maintainer's real install, 0.5.9's memory screen listed rows like **"A account · went very well"**, many times over. They called it absurd. They were right on every count:

1. **No name.**
   - 0.5.9 re-keyed accounts to the subscription Account id (AJ-E3875). The old folder-keyed `account:<folder>` nodes stayed, because entity tiers never archive.
   - Outcomes still land on those old nodes, because notices carry the folder id. The old nodes no longer resolve, so the screen fell back to "A account".
2. **No content.** An outcome is folded into two numbers on the entity: intensity, and valence, where the last outcome wins. The event itself, its date and how often it happened are thrown away. "went very well" is those two numbers turned into words. An account that keeps hitting its limit can read "went very well" if its last outcome was a merged PR.
3. **Looks repeated.** Seven different accounts, each nameless, each saying the same two words.
4. **Not general.** Kinds are the app's object list. Kind-specific code is spread over about ten files: `screen.rs` `LISTED_SQL`/`ITEM_KINDS`, `memory_screen.rs` `entity_text`/`OUTCOME_KINDS`, `resolve.rs`'s `match kind`, `outcomes.rs` `ends()`, `link.rs`, `graph_meaning.rs`, `assemble.rs` and `reports/notes.rs`.

The maintainer's requirements, in their words:
- separate actions, results and adjectives from objects, items and names;
- one memory for repeats, with counts, linked to the dated occurrences;
- every memory has enough context to be useful;
- classify every type of memory from research, not hardcoded to today's options.

## 2. What the research says (short)

The full notes are in `docs/research/bot-memory-v2-sources.md`. What decided this design:

- **Cognitive science.**
  - Episodic memory holds dated happenings; semantic memory holds general facts (Tulving); procedural memory holds know-how (Squire); prospective memory holds intentions.
  - Repeated episodes become **general events** with their specifics attached (Conway's Self-Memory System).
  - Consolidation turns many episodes into one generalisation during rest, without rewriting the episodes (Complementary Learning Systems, McClelland et al. 1995). That is our dreaming.
  - Availability tracks recency and frequency (Anderson & Schooler; ACT-R).
  - Repetitions spread over days count more than a burst (the spacing effect), so we count **distinct days**, not raw rows.
- **Knowledge representation.**
  - An event is a thing with roles and a time (Davidson, Parsons; FrameNet frames as role lists).
  - A fact holds over an interval, opened and closed by events (event calculus). We keep both the valid time and the time we learned it (bitemporal).
  - Outdated facts are deprecated, never deleted (Wikidata ranks).
  - Every claim carries provenance (W3C PROV).
  - **Upper ontologies (BFO, DOLCE, UFO) agree** on the split between continuants (things) and occurrents (events and states), and that **qualities depend on a bearer**. A quality is never stored alone.
- **Agent memory systems, 2023–2026.**
  - Zep/Graphiti: episodes separate from entities and facts; bitemporal edges; invalidate, never delete; entity resolution returns an existing id.
  - Mem0: extract, find neighbours, then ADD/UPDATE/DELETE/NOOP.
  - Generative Agents: importance plus reflection with citations.
  - LangMem: semantic, episodic and procedural memory; profile vs collection.
  - Cognee: content hashes and closed label sets.
  - GraphRAG: summaries per community.
  - Evaluations (LoCoMo, LongMemEval) reward fact-level units with time, temporal edges, knowledge updates, abstention and a small precise context.
  - None of them test "nothing meaningless" or count correctness, so we write our own gates (§11).
- **Small on-device models.** Code does keys, merging, counting, time and validation. The model makes narrow, schema-bound choices: pick from candidates, coarse importance, sentences from cited facts.

## 3. The model: eight sorts, kinds as data

A **sort** is what kind of memory something is. The sorts come from the research and are fixed in code, because each has its own rules for identity, repeats, time and decay. A **kind** is a domain type (account, session, limit hit, "uses account"). Kinds are **data** in the world pack: a new kind is a pack row, never Rust.

| Sort | What it is (research) | Identity / repeats | Time | Decay / revision | Example |
|---|---|---|---|---|---|
| **Entity** | A thing that persists (continuant) | One node per thing, by the kind's **strong key**; other ids are **aliases** | When first and last seen | Never fades while live; dormant when unseen past the kind's period; retired when its source is gone, with its name kept | Account "Work" |
| **Event** | Something that happened, with roles (occurrent, episodic) | One node per occurrence **bucket**: (event kind, subject, the kind's bucket, e.g. a day); repeats inside the bucket add to its `count` and its dated evidence | `at` (first in bucket), `last` | Compacted into its Pattern after the kind's retention; dates kept in the Pattern | 14 Dec: Account "Work" hit its weekly limit (3 times) |
| **Pattern** | A general event: repeats consolidated (Conway; CLS) | One per (event kind, subject) | `first_seen`, `last_seen`, `distinct_days` | Activation by recency and frequency; never loses its counts | Account "Work" hit its weekly limit 7 times on 5 days since 1 Dec, mostly Thursday afternoon |
| **State** | A fact that holds over a time (fluent, semantic) | One per (subject, predicate, object); functional predicates have one current value | `valid_from`, `valid_to`, `learned_at` | Contradiction closes the old one (`valid_to`) and deprecates it, never deleted | Project "web" uses Account "Work", since 2 Nov |
| **Quality** | A characterisation that needs a bearer (dependent) | Never its own node: a property of an Event, Pattern, State or Entity, on a dimension the pack declares | Its bearer's | Newer supersedes on the same dimension; history stays on the Pattern | outcome = bad; severity = high |
| **Note** | What the user told Bot, in their words (declarative, user authority) | One per subject, superseded on re-say (ADR-0037) | `said_at` | Kept until the user forgets it | "Remember: the web project ships on Fridays" |
| **Commitment** | Something to do or watch for later (prospective) | One per (owner, trigger, action) | `due`, `status` | Ends by being done or expiring, which is an Event; it doesn't fade | Watch: tell me when "Work" passes 80% |
| **Procedure** | How to do something, or a learned rule of behaviour (procedural) | One per (condition, action) | Last used, success count | Reinforced by successful use, weakened by failure, retired at low use | When a session stalls, check its account first |

Bot's **reflections** (dreaming's summaries, §8) are States or Procedures with `authority = model`, `derived_from` links to their evidence, and a probation tier until corroborated. **Working memory** isn't stored: it's smart context, built per call (north star §1).

Qualities are attributes, so "went very well" can only exist as `outcome = good` **on a named event or pattern**. The row that started this design can't be written any more.

## 4. The registry: every kind is a pack row

`features/ai/world/pack.rs` grows from "node kinds and link kinds" into the registry. Each row declares:

- **Entity kind:**
  - `strong_key` (the field that names it; account → the Account id);
  - `alias_keys` (folder ids, old key shapes);
  - `name_from` (the live module that names it);
  - `dormant_after`, `retire_when` (its source is gone);
  - `walk` rules, `question`, `searchable`.
- **Event kind:**
  - `roles` (e.g. `limit_hit {account, session?, app?}`) and `subject_role`;
  - `bucket` (hour, day, or week);
  - `qualities` (dimensions it carries);
  - `retention` (when its events compact into the pattern);
  - `pattern_min` (occurrences before its Pattern shows on the screen; a severe single event shows at once);
  - `sentence` (template), `half_life`, `importance`, `source` (which app records write it).
- **Predicate (for States):**
  - subject and object kinds;
  - `cardinality` (functional or multi);
  - `live` (true when the app's own records already know it; see §6);
  - `sentence`, `importance`.
- **Quality dimension:** `scale` (bad/ok/good, low/high, or numeric), `sentence words`.
- **Note, Commitment and Procedure kinds:** their fields and `sentence`.

Everything that is now a `match kind` in Rust reads the registry instead:
- the screen's listable sorts;
- the outcome kinds;
- `ENTITY_KINDS`, `EMBEDDED`;
- `resolve`'s per-kind lookup, through a `name_from` table of resolvers keyed by kind string, one function per module;
- `outcomes::ends`;
- `link.rs` batches;
- `reports/notes.rs`'s hand-built key.

A lint (`scripts/check_kinds_as_data.py`) fails CI on a new string match over kind names outside the registry and adapters.

## 5. Identity: one key per thing

- **Strong keys only, in code.** An entity is merged only on its strong key or a registered alias. Never on name similarity alone.
- **Fuzzy matches stay links.** A name match makes a `maybe_same` link. The model may then be asked one narrow question: "is X the same as one of these candidates? answer an id or none". A yes becomes a merge only through the same rule as dreaming's merge (§8).
- **Accounts (the bug):**
  - The strong key is the subscription Account id.
  - Folder ids and old `account:<folder>` keys become aliases (`gyrus_aliases`).
  - Notices, runway and needs map folder → Account (`subscriptions().folders()`) before anything is written.
  - The folder itself is a `profile` entity (its own Desktop or CLI App), linked `uses_account`.
- **Every entity keeps a name snapshot:** `props.name` plus `props.name_as_of`, written at every sync and refreshed live. A node whose source is gone still has a name, so it can be shown or retired on purpose; it never reads "A account".
- **Pointers no live module resolves** for the kind's `retire_when` period are retired by dreaming. Their memories move to the canonical node through the alias, or go with them.

## 6. What is stored, and what is read live

The world model reads **current** facts live from the app's own records: the session running now, the account at 58%. Memory stores only what the live records can't give:

- **history:** Events and Patterns;
- **learned facts:** States the user said, or Bot inferred, or the live records forget, such as a project's usual account;
- **the user's own words:** Notes;
- **intentions:** Commitments;
- **know-how:** Procedures.

A predicate marked `live` in the registry is never stored as a State. Its current value is resolved at context time. This removes the double storage between world model and memory: entities live once in gyrus as named pointers, their live state comes from the modules, and their history comes from Events and Patterns.

## 7. The write path and its gate

All writes go through one function, `memory::write(Candidate)`.

1. **Sources.**
   - App records, by code, with no model:
     - notices (limit hit, failure, stuck, need);
     - session ended, PR merged, task closed;
     - switch done, account added;
     - progress notes;
     - usage readings crossing a line.
   - The user, through Bot's remember flow and watches.
   - Dreaming's reflections (model, probation).
2. **Resolve.** Every role and subject resolves to a canonical entity key (§5). An unresolved reference isn't written. It waits up to a day in a small unresolved buffer, and is dropped if it never resolves.
3. **Gate (code).** A candidate is written only if:
   - (a) its subject is a named entity;
   - (b) it says what happened or holds: event kind, predicate plus value, or note text;
   - (c) it says when or how often;
   - (d) it has provenance: the source record ids, or "user said" with the turn id;
   - (e) it isn't sentiment-only. A Quality must name its bearer.

   User Notes pass (b) and (c) by being the user's own words with a time. Their entity references are linked when they resolve.
4. **Canonical key and upsert.** The key comes from the registry (§3 Identity column). If it exists, the write **adds evidence**: `count += 1`, `last`, `distinct_days`, and the evidence list (the newest 20 dated ids plus the total). It never creates a node then. States with a functional predicate close the old value (`valid_to`, rank `deprecated`). New writes return what happened: `added`, `counted` or `superseded`.
5. **Qualities** go on the event as properties. The Pattern tallies them (outcome: 5 bad, 2 good).
6. **Entity salience** is computed at rank time from the entity's linked Patterns (recency, count, the worst outcome). It is never written onto the entity. `Op::Reinforce` on entities is removed. Intensity gets a decay: half-life per event kind, applied by dreaming.

## 8. Dreaming: consolidation while idle

Dreaming runs in idle upkeep, as today. Its jobs, in order:

1. **Roll up.** Events past their retention compact into their Pattern. Counts and dates stay; per-event detail goes.
2. **Patterns' shape.** Code computes the facts:
   - rate per week;
   - most common day and hour;
   - trend (more or fewer than the previous period);
   - the worst and last outcome.

   All in code, no model.
3. **Entities.**
   - Merge on alias;
   - mark dormant when unseen;
   - retire unresolved pointers past `retire_when`;
   - refresh name snapshots.
4. **Reflections** (model, the background lane, on every engine).
   - From the strongest new Patterns and States, the model writes at most a few one-sentence insights, each citing its evidence ids. Examples: "Work runs out mid-week while web is active; Personal stays under 30%."
   - Code checks every name and number in it against the cited evidence (the same check as answers).
   - It enters as `authority = model`, probation tier.
   - It's promoted when a later Pattern agrees, and retired when one contradicts it.
5. **Duplicates.** Same canonical key can't happen by construction. Near-duplicate Notes or reflections, by vector and same subject, are merged by evidence union. The newer wording is kept and the older becomes an alias.
6. **Decay and tiers** as in `memory-score.md`, now on Patterns, States and Notes instead of entities.
7. **Log** what moved per item (ids and verbs), not only counts, so "What Bot did while idle" can say it.

## 9. The memory screen

- **Rows are memories, not things.** Patterns, States, Notes, Commitments, Procedures and reflections. Entities don't appear as rows. They are the chips on rows, filters, and the map.
- **Each row's first line is the sentence Bot itself uses**, from the registry template and the stored values. Example: *Account "Work" hit its weekly limit 7 times on 5 days since 1 Dec, mostly Thursday afternoon.*
- **The second line:**
  - the sort ("Pattern", "Fact", "You said", "Watch", "Rule", "Bot noticed");
  - the subject chips;
  - "from 7 events" (opens to the dated list, each a link to its source when it still exists);
  - where it came from;
  - tier; when Bot last used it.
- **Grouped by subject** (one header per account, project and so on), with sort filters. Search covers the sentences.
- **Actions per row:** Forget, Correct (a Note that supersedes), Open source.
- No row without a named subject and a what-and-when can be built. The view model refuses it, so the screen can't regress to "A account".

## 10. Everything that uses memory moves with it

The rule: after 0.5.10, no consumer reads entity intensity or valence, or a kind list of its own. Each reads Events, Patterns, States and the registry. The list below comes from the 2026-12-14 read-only audit, as file:line at 550706c56. Each consumer moves in 0.5.10, and its test proves it.

### 10a. Every consumer, and what changes

| Consumer | Reads/writes today | Change |
|---|---|---|
| Smart context: `ai/world/assemble.rs` `seed/expand/rank/resolve`; `bot/agent/seeded.rs:1442` | Seeds from `named_in` (exact titles), `memory_fts`, aliases, vectors. The rank weighs node intensity and importance. Nodes that don't resolve are dropped quietly. | Seeds include Patterns, States, Notes and Commitments about matched entities. The rank uses Pattern-derived salience. Unresolvable nodes are counted and shown as skipped in "What Bot looked at", and they no longer use up `WALK_CAP`/`TOP_K` (dangling nodes are closed, §5). |
| **`tools/app_reads.rs:59-60` passes `topic: None, recent: &[]`** | `assemble.rs:465` then drops every "Earlier" line. The per-turn `turn_summary`/`topic` memory never reaches context in production. | Pass the conversation's topic and recent turns. The topic's turns become conversation Events folded into a topic Pattern ("asked about Work's limit 4 times this week"). |
| `bot/graph_meaning.rs` `EMBEDDED/ENTITIES`; `fill` on every turn | Hardcoded kinds. A full scan each turn. An in-memory "unembeddable" set. | Embeddable comes from the registry. The words hash is kept on the node, so `fill` touches only changed nodes. Runs in upkeep and on change, not per turn. |
| Bot tools: `world_model`/`world_cited`, `user_card`, `report_prefs` | Same `topic: None`. Name and language are Note records, while `user:me` is empty. | Topic passed. The user's name and language become States on `user:me` (functional predicates). Tools return sentences with evidence. |
| `bot/about.rs:171` | Loads up to 10,000 records per kind to count them. | `COUNT(*)` per sort. |
| `bot/memory.rs` remember flow and aliases (`:586-690`) | Note records keyed by word hash. Aliases are stored as records and as `gyrus_aliases` on the **memory** node. | Notes stay (sort Note). Aliases go on the **entity** node. A re-say supersedes. The resolution step links the Note's entities. |
| Reports and briefings: `reports/runtime.rs:593` `noticed`, `prefs`, `digest/clock.rs`; `reports/notes.rs:605` agent notes | Read `memory_records` only, never the graph. Agent notes are written as untrusted `fact` nodes with a hand-built `project:` key and never read back. | Briefings read the window's Events and the Patterns (new vs. repeated) through one memory API. An agent's progress note is an Event (`progress_note`, roles: session, project), keyed through `entity_key`. It's quoted as the agent's words and never indexed as trusted. |
| Learning: `learning/mod.rs:452`, `link.rs:267-359` | `observed` records carry counts, days and first/last: already a Pattern, but with no event links. A `group` preference has no bearer. | They become behaviour Patterns with their counts kept, and observations as their Events. A group's bearer is the `user:me` entity. |
| Dreaming and upkeep: `ai/world/maintain.rs`, `rate.rs`, `outcomes.rs`, `gyrus/dream.rs`, `bot/dream_log.rs` | `gather()` runs twice per pass. `rate` asks the model about pointer nodes from text that only restates their score. Nodes that don't resolve are marked rated forever. Outcomes are a Rust match that reinforces entities. | One `gather()` per pass. **No rating of entity pointers.** Rating applies to Patterns, States, Notes and reflections. Outcome rules move to registry Event kinds. Dreaming takes on §8's jobs, and its log says what moved. |
| Memory screen and map: `memory_commands.rs`, `memory_map.rs` `kind_name/link_words`, `memory_screen.rs`, core `screen.rs` `ITEM_KINDS/LISTED_SQL/OUTCOME_LINE`; UI `map-layout.ts familyOf`, `memory-words.ts KIND_WORDS`, `MemoryList.tsx:36` | Every kind table is hardcoded, in Rust and in TS. `gather()` runs per call, and up to 500 notices are re-read per entity row. | One registry, shipped to the UI through ts-rs (display word, plural, family/colour, sort). Rows are built from stored values, so no notice re-reads. `gather()` is cached per request. |
| Memory score: `gyrus/score.rs`, `memory-score.md` | Intensity stretches the half-life. Entities cross 0.45 and get listed. | The score applies to the memory sorts. Entity salience is derived at rank time. A repair migration clears entity intensity (V64 precedent). |
| Watches (`watches/store.rs`), feed leanings (`feed/commands/prefs.rs`), report settings | StandingRequest and Preference records. | Watches become Commitments. Settings-style preferences are States on `user:me`, written by code with `authority = user`. The write gate admits them by provenance: the user's own setting. |
| Forget, erase, backup: `ai/memory/mod.rs:157`, core `erase.rs`, `backup.rs` | Cascades over records and gyrus. | Cascades over every sort, events included. The canary test is extended. |
| `memory_entities` (core) | Duplicates gyrus `about` links. | Derived from gyrus, or dropped. Recall goes through gyrus links. |
| Tests: persona harness, `ai/world/tests.rs`, `outcomes.rs` tests, `memory_screen_tests.rs`, `tests/newer_data.rs:253`, `tests/backup_restore.rs:956` | Assert "Reinforce on the entity" and the "went well" words. Raw SQL inserts. | Rewritten to the new model. These fail loudly, which is what we want. |

- **Smart context** (`assemble.rs`):
  - Seeds add Patterns and States about the entities matched.
  - The rank uses the Pattern-derived salience.
  - `resolve` gets the sort-aware line (the sentence plus live state).
  - A node that fails to resolve is reported in "What Bot looked at" as skipped, never silently dropped.
- **Reports and briefings:** a briefing's "what changed" reads Events in the window. Its "is this new?" reads Patterns (first time vs the 7th this week).
- **Learning** (`features/learning`): `observed` records become Patterns of the user's behaviour. Their counts and days carry over.
- **Bot's tools** that read memory or the world return sorts with sentences and evidence.
- **The map** draws entities as nodes and memories as their satellites. The links are the typed links.
- **Forget:** forgetting an entity removes its Events, Patterns and States. "Forget what Bot learned" removes model-authored and observed memories. The canary test covers every sort.

## 11. Gates (proof on real-shaped data)

Each gate runs on the persona bank, plus a fixture shaped like the maintainer's install: 13 accounts across 7 tools, 7 Claude profiles, the 0.5.9 account re-key with legacy folder nodes, weeks of notices.

1. **Meaning:** every listed row names its subject and says what and when, or how often. No row's sentence equals another's.
2. **Counts:** replaying N limit hits over D days gives one Pattern with count N and `distinct_days` D, and N evidence dates. A burst of 20 in one hour counts 1 day.
3. **Identity:** the legacy `account:<folder>` nodes migrate to their Account. No orphan, no "A account", no lost link.
4. **Knowledge update:** a functional State changed is no longer current; the old one is visible in history (LongMemEval's update category).
5. **Temporal:** "when did Work last hit its limit?" and "how often this week?" are answered from Patterns with the right dates (temporal category).
6. **Abstention:** asked about something never stored, Bot says it doesn't know.
7. **Consumers:** the Bot persona conversations (`bot-persona-conversations`), the NA1 night-away briefings, and the report gates all pass on the new memory. Ablation: memory off vs on, measured.
8. **Forget:** every sort is really deleted.
9. **Kinds as data:** the lint passes. Adding a test-only event kind by pack row alone works end to end: written, consolidated, listed, retrieved.
10. **On-device:** the reflection and candidate-pick prompts run on Apple's on-device model, with schema-valid output and a measured rejection rate.

As built (AJ-E3888, 0.5.10):
- The bank's memory rows (`docs/qa/bot-personas/must-pass-memory.md`, V1–V7) on a fixture shaped like the maintainer's install (`personas/maintainer.rs`), judged three ways: offline by code on the context Bot builds (`personas::memory_rows`), on this computer's model by the blind scorer (`scripts/qa/bot_real_model.sh`, sets `memory` and `onboarding`), and by the persona harness (`AIJ_BANK_SET=memory`). A briefing's line is judged by code (`a_briefings_line_has_counts_and_dates`).
- What the rows found in our pipeline, fixed: a Pattern's context line said its span only, so "when last" and "this week" had no answer (it now adds the last time and the last 7 days' count, `memories::recent_words`); a project's sessions named after it took the project's seed (`named_in`); a question that says a kind and names none reached no Pattern, which has no words to be found by (`assemble::kind_patterns`); the records the user pointed at, and their memories, gave way to a feature's node and a listing on this computer's row (`agent::seeded::named_up`); one Event of a kind per subject takes a read (its Pattern says how often).
- Ablation adds Patterns and States (`ai::world::ablation`); the cost gate adds memory (`ai::world::budget_tests::a_turn_with_bot_memory_stays_within_its_budget`). §11.10 (reflection on-device) is not yet measured.
- The real-model run's audit fixed four more of ours: a setup walk not under way is named to the model (`setup::idle_line`); a bare name the model wraps in a sentence is kept (`kept_name`); the context's "(why: …)" is taken off a reply (`given::without_handles`); the walk's harness asks the window's own words. Run 3's verdict on Apple's on-device model was FAIL (memory 7 of 13, setup walk 0 of 6, first-minutes 10 of 25). After a control run (each failed request answered offline by a strong model) the pipeline's share was fixed: the setup walk's clicked way in is taken by code and a typed turn is read for the walk by the model in one guided step; a talked-about record and its memories outrank feature nodes and the subject carries over; the ending's fallback says the asked record's lines; a Pattern says its last 7 days; a record named in the question says "never, as far as AI Juggler has seen" for an event others of its kind have. Run 6: FAIL, memory 7 of 13, setup walk 5 of 6 (six of six structurally; 6 of 6 on its re-run after one rewording), first-minutes 15 of 25; what still fails had its facts in the request (`docs/qa/evidence/AJ-E3888/manifest.md`, `control-0.5.10/control.md`).

## 12. Migration (a one-time upkeep step, guarded by a setting)

1. Re-key `account:<folder>` nodes to `account:<Account id>` through the folder → Account map. The folder becomes an alias and a `profile` entity. Links move over. Merge with an existing canonical node.
2. Entity intensity and valence from 0.5.7–0.5.9 can't be split back into events, because their notices are purged after 30 days. They are **cleared**. Notices still present (≤30 days) are **replayed** through the new write path into Events and Patterns, so recent history is rebuilt with real dates.
3. Unresolvable entity pointers get a name snapshot from any surviving record. Otherwise they are retired.
4. `observed` records become behaviour Patterns. `standing_request` records become Commitments. `note`/`preference` records become Notes, `alias:` records entity aliases, and `digest` records stay as report sources.
5. gyrus gets a V3 batch only if a column is truly needed. Counts, evidence and validity go in props first (they're read by code, not by SQL filters). The screen's `LISTED_SQL` literal is replaced by a registry query.
6. ADR-0038 is updated: links actually written, vectors (graph_meaning) and the new dreaming jobs. ADR-0037 gets the sort mapping.

## 13. The world model: the same faults, fixed in 0.5.10

The same audit checked the world model against this design's rules. Its faults are the memory's faults, and some of them switch off parts of the north star without anyone noticing.

1. **Kinds are hardcoded in 20+ tables** (Rust and TS: `ENTITY_KINDS`, core `EntityKind`, `OBSERVED_KINDS`, `ITEM_KINDS`, `questions::LIVE`, `EMBEDDED`, `OUTCOME_KINDS`, `resolve_ranked`, `row_key`, `entities_batch`, `vet_question`, `outcome_reason`, `kind_name`, `familyOf`, `KIND_WORDS` …). The pack becomes the registry of §4. It is declared as data compiled into the binary, and every table above reads it. The lint of §4 keeps it that way.
2. **Unnamed nodes.**
   - Besides accounts, other nodes stop resolving: an App known only through a session, tasks past `TASKS_READ = 400`, and sessions or projects removed from disk.
   - Fixes: name snapshots (§5), a resolver per kind with no cap on the id lookup (an indexed read, not the first 400), and retiring what is gone.
3. **Duplicates.**
   - The same thing under several keys: folder vs. Account, `turn:` vs. `turn_summary`, the hand-built `project:` key, and aliases on the wrong node.
   - Links are only ever added: a task moved between pools keeps both `part_of` links.
   - Fixes: one key function from the registry, and `entities_batch` closes relations that changed (`Op::Close` with `valid_to`).
4. **Qualities on the wrong bearer.** An Account inherits the full strength of every session's outcome, so "had many sessions" read as "went very well". Fixed by §7: qualities live on Events and Patterns, and an Account's are its own events (limit hit, sign-in ended), plus a roll-up line computed at read time.
5. **No time.** `valid_from`/`valid_to` exist in gyrus, but nothing sets them, and `Op::Close`/`Op::Unlink` are never used. Relations and entities are opened and closed with their source events from now on. A deleted Account, session, project or pool is closed, not left live.
6. **Reasoning questions are switched off.**
   - On the on-device engine they're off (`questions.rs:35` `SHIPPED = Questions::Off`). On the others they're `Passive`.
   - Only 8 of 16 kinds have a question, and `profile`'s question belongs to a kind nothing writes.
   - The north star says the questions are attached **and** reasoned over on every engine. 0.5.10:
     - every kind's questions come from the registry, with several per kind allowed;
     - questions go to every engine, the on-device model included, as part of the context it reasons over;
     - answers are checked like any claim (the check step), never routed by keywords;
     - the Vetted path's code is either used or deleted, with no dead mode left;
     - a gate measures answers with and without the questions on the persona bank.
7. **Declared links that are never written**: `uses_account`, `member_of`, `works_on`, `profile_of`, `governs`, `contradicts`, `supersedes`. Their walk rules (session→pool, app→account) are therefore dead. 0.5.10 writes:
   - `uses_account`: profile → Account, and session → Account;
   - `member_of`: session → pool;
   - `works_on`: session → project;
   - `profile_of`: profile → App;
   - `supersedes`: a newer State or Note → the older;
   - `contradicts`: a reflection that a Pattern contradicts.

   `governs` is removed unless a Procedure uses it.
8. **The keyword and phrase index over the graph is empty.**
   - Only searchable, trusted, labelled nodes are indexed. Entities and memories are `not_searchable` and unlabelled. So the north star's phrase search over the world model finds nothing beyond `named_in`'s exact titles.
   - In 0.5.10, every entity's name snapshot and aliases, and every memory's sentence, are indexed: trusted for code- and user-written, untrusted kept separate. Phrase search then reaches the graph.
9. **Waste.**
   - Per turn: a whole-world entity diff and a vector fill.
   - Per page: 500 notices re-read for each row.
   - Per pass: `gather()` runs twice.
   - Rating asks the model about pointer nodes.
   - `about` counts memory by loading 10,000 rows.

   0.5.10 removes each of these: sync on change and in upkeep, stored values, one gather, rating only for memory sorts, and `COUNT(*)`.

Gate (§11 grows):
- the north star's smart-context steps each proven live on the persona bank: phrase search hits graph nodes, Earlier lines reach context, questions are attached on-device, walks follow written links;
- a per-turn cost budget, measured before and after.

As built (AJ-E3886, 0.5.10):
- Questions: one path. Every engine, this computer's included, gets the questions of the records the context holds, listed last as "Check for yourself, never say it: …", one per record before any second one. The Off, Passive, Vetted and Answered modes and `agent/vet.rs` are deleted; the answer shape has no `checks`.
- Links written at sync: `uses_account` session → Account (its folder), `member_of` session → pool (the memberships), `works_on` session → task (the tasks it works on; session → project is `part_of` already, so `works_on` names the task). A whole relation the records no longer hold is unlinked (`Op::Unlink`; `Op::Close` is node-only). `governs` is removed: no Procedure uses it. Profile → Account `uses_account` is the identity step's (§5); `supersedes` and `contradicts` the events step's (§7). `profile_of` is left to the step that needs it.
- Index: every entity is searchable, its label its name snapshot (§5; a session's or pool's head before " · "), so a profile is found by its folder's name; every memory node is labelled with its sentence. A rename rewrites the label once, and a node whose label isn't its name is written once more. Function words never match on their own, whatever the index's size.
- Waste: the turn syncs only when the records' fingerprint changed (or a node it names went missing), and the vector fill runs then and in upkeep; one gather per upkeep pass; only memory sorts are rated (project no longer is); `about` counts with `COUNT(*)`. The memory screen's 500-notice re-read is the screen step's.
- Gate: `personas::ablation_tests` (Devon's bank, judged by facts in the context; each piece off loses exactly the facts only it carries, every piece on carries all, on either engine) and `ai::world::budget_tests` (13 Accounts, 1,500 sessions: an unchanged turn's sync about 2 ms after vs about 40 ms before, debug build).

## 14. What stays

- gyrus's store, authority and user-permanence rules;
- tiers, score and hysteresis;
- the walk, FTS, vectors and forget;
- the pack mechanism and `entity_key`;
- the remember flow's cues;
- `observed`'s aggregate (the model for Patterns);
- smart context's pipeline;
- the north star's rule that the model reasons on every engine, with no keyword routing. Matching only chooses what the model sees.
