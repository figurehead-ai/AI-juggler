# Bot's knowledge of what AI Juggler can do, inside an on-device context (research for J22, 2026-12-03)

Research for a design, not a decision: the coordinator takes it to the maintainer before anything is built (J22). Facts and opinions are kept apart. Every outside claim carries its source, with a URL and date. Every claim about our code carries a path. **Inference** marks my own reasoning. **Thin** marks a claim with weak or indirect evidence.

**The ask (the maintainer, 2026-12-03, J22):** "our bot should be aware of pools. It needs to be aware of all of our functionality, whether you do that through smart context or via tools or both or RAG. Research most optimal modern ways to do this without blowing up our context size."

**Read first:**
- J21, J22 and J23 in `docs/qa/0.5.5-findings.md`;
- ADR-0037 (memory and the context assembler), ADR-0038 (the world model, and the context rebuilt per request), ADR-0040 (the agent harness: tools, the `BotStep` budget rows, the loop) and ADR-0041 (the broker);
- `crates/juggler-app/src/features/ai/tools/`, `features/bot/tools/`, `features/bot/agent/` and the single-turn path in `features/bot/`;
- the entity model (`docs/research/entity-model-audit.md`, and the memory rule: Account = subscription, App = app or profile, Project = code folder, Session = chat in an App);
- the user guide (`docs/guide/`, 22 pages).

ADR-0042 (Bot reports and observed memory, D-169) was **not committed** on any branch I checked when this was written. §3.6 says what it should gain once it is written.

---

## Summary

1. **J21 is a symptom of a structural gap, not a missing word.**
   - Bot has no single declaration of the kinds of things AI Juggler holds. Each layer keeps its own partial list:
     - the question reader puts "pool"/"pools" in the *task* words (`features/bot/question.rs:456` at HEAD);
     - `search_records` says it finds "sessions, tasks and accounts" (`bot/tools/records.rs:78`);
     - result rows have no App or Project kind (`bot/dto.rs`, `BotRowKind`);
     - on a 4,096 window the step offers `pools` only when a pool or task handle is already present (`bot/agent/protocol.rs:181-187`).
   - About half of the product (watches, reminders, moves, processes, Fleet Macs, Models, settings, PRs, the guide) has no read at all.
2. **Recommended: one code-owned kind registry. Four parts hang off it:**
   - (a) a small **capability card**, written by code and always in context: every kind, its live count, and what can be asked;
   - (b) **code resolves the asked kind** before the first step, and the check refuses any sentence about a kind the question didn't ask;
   - (c) a **few kind-generic tools** (find, count, read one, the guide) plus at most two specialists routed by code. At most 6 tools a step on both windows, inside Apple's "3–5 tools" guidance plus the `answer` control;
   - (d) the **guide bundled into the app**, read by an agentic `guide` tool over BM25 section chunks. No embeddings and no download in 0.5.5.
3. **Budget:**
   - on 8,192 the card costs about 350 tokens and the examples 120;
   - both are paid for by a smaller tool offer (900 → 650) and slightly smaller instructions, scratchpad and earlier-results shares;
   - the last result keeps 3,300 tokens. Table in §3.4.
4. **Proof:**
   - a generated capability matrix of 20 kinds × 7 question types: 112 applicable cells, plus 20 "wrong-kind" negative cells and every question the maintainer reports, verbatim;
   - each cell is a real on-device question with its expected answer on a fixture fleet, run by `scripts/qa/bot_real_model.sh`;
   - zero tolerance for an answer about the wrong kind.

---

## 1. The problem

### 1.1 What Bot must know

AI Juggler's things, as the user meets them (the guide's table of contents, `docs/guide/README.md`, and the feature modules under `crates/juggler-app/src/features/`):

| Area | Kinds and features | Owning module(s) |
|---|---|---|
| Who pays, what runs | **Accounts** (subscriptions), **Apps** (an app or CLI in one profile), **Projects** (code folders) | `account`, `subscriptions`, `apps`, `projects` |
| The work | **Sessions** (chats in an App, including outside ones), **conversations' words** (turns), **subagents** | `sessions`, `conversations`, `subagents`, `outside_search` |
| Working together | **Pools** with their **members** (roles), **messages** and shared documents; **tasks** (and the issue a task comes from) | `pools`, `messages`, `tasks` |
| Being told | **Watches**, **reminders**, notifications, Home's **feed** (turn-end posts, PRs and commits, the **digest**, later **Bot reports**) | `watches`, `schedule`, `notifications`, `feed`, `digest` |
| Carrying work | **Moves and switches** (switch account, handover, backups) | `switch`, `handover`, `switch_setup` |
| The machine | **This Mac** (memory, CPU, disks), **processes**, **Fleet Macs** (your other Macs), the **Floor** | `environment`, `processes`, `fleet`, `floor` |
| Money and room | **Usage and limits**, runway, usage history, cost | `quota`, `usage_history`, `cost`, `budgets` |
| AI itself | **Models** and **AI jobs** (which model does what), Bot's **memory** and world model | `ai`, `bot` |
| Configuration | **Settings** (read only), rules and MCP servers | `account_settings`, `flags`, `harnesses` |
| Help | **The guide**: 22 pages, 148 headings, about 31,400 words (≈ 42,000 tokens), `docs/guide/*.md` | — |

### 1.2 What Bot can read today

The harness tools are registered in `crates/juggler-app/src/features/bot/tools/`:
- `search_records`, `get_record`, `tasks`, `pools`;
- `count` (J16's work in progress: untracked in the shared tree as this is written);
- `feed_item`, `history`, `session_turns`, `world`, `memory_recall`;
- `clock_env`, `machine_status`, `account_usage`;
- the Draft tools, plus the controls `note`, `delegate` and `answer`.

The single-turn path (`question::read` → `world::gather` → `lookup::look_up` → `answer::answer`) reads a `World` of:
- sessions, tasks and accounts;
- projects and pools by name;
- the removed-records list (`features/bot/world.rs`).

So the reachable kinds are sessions, tasks, accounts, pools (as a list plus each one's tasks), projects and Apps (names only, via `count`), feed posts, memories, the clock, this Mac's load, and Account usage. Everything else in §1.1 has no read.

### 1.3 J21, traced

"How many pools are there?" was answered "You have no tasks."

- **Single-turn path.** At HEAD, `TASK_WORDS` holds "pool" and "pools" (`features/bot/question.rs:456`), so the reader takes the subject to be tasks. The fixture has no tasks, so the absent-state path said so. The check passed, because "no tasks" is true of the records it looked at. It never asked whether *tasks* was the kind the user asked about. The "Looked at every session, task and pool" line shows that pools were read, yet the claim was about another kind.
- **Harness, on a 4,096 window (macOS 26).** `offer()` lists the tools a step may use when no ref is present: `search_records`, `get_record`, `clock_env`, `machine_status` and `account_usage` (`bot/agent/protocol.rs:181-187`). `pools` and `tasks` come only with a pool or task ref, and `count` isn't in the list at all. A bare "how many pools" can only use `search_records`, whose one-line summary says it finds "sessions, tasks and accounts" (`bot/tools/records.rs:78`). A 3B model that reads summaries literally has no tool that says "pools" in its offer.
- **Harness, on an 8,192 window.** Every tool is offered (about 17, plus 3 controls). That is about four times Apple's guidance for its own model (§2.2). Choosing a tool among them is where small models fail most (§2.2).

**The generalisation (Inference).** Every kind needs the same four things:
1. words that name it (English and German);
2. a count and a list;
3. a row kind, so it can be cited and checked;
4. a line in the offer that names it.

Today these live in four files with four different lists. J21 is the first visible mismatch; watches, reminders, Fleet Macs or Models would each fail the same way the first time someone asks about them.

---

## 2. The options, with evidence

### 2.1 What the sources agree on

| Claim | Source (date) | Strength |
|---|---|---|
| On-device Apple model: 4,096 tokens per session. Instructions, prompts, tool definitions (name, description, parameters), tool output and `Generable` schemas all count against it | Apple TN3193 (first published 2025-10-06, revised 2026-03-31): <https://developer.apple.com/documentation/technotes/tn3193-managing-the-on-device-foundation-model-s-context-window> | Primary |
| "Give the model a maximum of 3–5 tools to choose from"; keep each tool and `@Guide` description "to a short phrase" | same (TN3193, "Use tool calling efficiently") | Primary |
| "In the cases where the model should always have information from a tool, run the tool directly before you call the model" and put the output in the prompt | same | Primary: the basis for the capability card |
| RAG "can be used as a tool call, or as a step you run before calling the on-device foundation model"; Apple names the NaturalLanguage framework's embeddings for it | same | Primary |
| Keep instructions to 1–3 paragraphs; avoid background and policy text; use code to customise instructions rather than if/else prose; 2–15 simple few-shot examples | Apple, "Prompting an on-device foundation model" (page © 2026, undated): <https://developer.apple.com/documentation/foundationmodels/prompting-an-on-device-foundation-model> | Primary |
| `ToolCallingMode` `.required`/`.disallowed`; tools may be called in parallel; tool output can be a `@Generable` type | Apple, "Expanding generation with tool calling" (© 2026): <https://developer.apple.com/documentation/foundationmodels/expanding-generation-with-tool-calling> | Primary |
| The on-device model is about 3B, 2-bit QAT, with "improved tool-use"; the framework exposes "constrained tool calling" | Apple Intelligence Foundation Language Models Tech Report 2025 (arXiv 2507.13575, 2025-07-17): <https://arxiv.org/abs/2507.13575> | Primary; no tool-count study for the 3B model |
| Context is a finite attention budget: find "the smallest possible set of high-signal tokens"; keep toolsets minimal and non-overlapping; use lightweight identifiers and just-in-time loading, a hybrid with some data up front; a few diverse canonical examples beat lists of rules; sub-agents return condensed results | Anthropic, "Effective context engineering for AI agents" (2025-09-29): <https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents> | Vendor, frontier models |
| Consolidate tools (`schedule_event` over `list_users` + `list_events` + `create_event`); namespace by resource; return meaningful names, not UUIDs (semantic or 0-indexed ids "significantly" improve precision, no figure given); a `response_format` enum (206 vs 72 tokens in their example); paginate and truncate with sensible defaults | Anthropic, "Writing effective tools for agents" (2025-09-11): <https://www.anthropic.com/engineering/writing-tools-for-agents> | Vendor |
| Tool definitions are costly (58 tools ≈ 55K tokens). Tool search drops this to ≈ 500 upfront (77K → 8.7K total) and lifts selection accuracy (Opus 4: 49 → 74 %). Keep the 3–5 most-used tools loaded. Worth it at 10+ tools or > 10K tokens of definitions; less so under 10 tools or with compact definitions. Tool-use examples: 72 → 90 % on complex parameters | Anthropic, "Introducing advanced tool use" (2025-11-24): <https://www.anthropic.com/engineering/advanced-tool-use>; docs <https://platform.claude.com/docs/en/agents-and-tools/tool-use/tool-search-tool> | Vendor, internal evals, frontier models |
| "Aim for fewer than 20 functions available at the start of a turn" (a soft suggestion); use enums; combine functions always called in sequence; offload arguments code already knows; `tool_search` with `defer_loading` and namespaces for large or rarely used tools | OpenAI, Function calling guide (live page, read 2026-12-03): <https://developers.openai.com/api/docs/guides/function-calling>; Tool search: <https://developers.openai.com/api/docs/guides/tools-tool-search> | Vendor, frontier models |
| Progressive disclosure: only each skill's name and description sit in context; the body loads when triggered ("about 100 words" a skill is from a secondary spec page, not verified) | Anthropic, "Equipping agents for the real world with Agent Skills" (2025-10-16): <https://www.anthropic.com/engineering/equipping-agents-for-the-real-world-with-agent-skills> | Vendor: the pattern behind the card |
| **Small models:** a 1.1B and a 7B agent on a Mac with 16 tools. A small fine-tuned classifier picking about 4 tools a query halved the prompt (2,762 → 1,397 tokens) and *raised* success (1.1B: 78.9 → 80.1 %). **Embedding similarity retrieval of tools lowered it** (74.9 %), because it missed auxiliary tools that don't resemble the query | TinyAgent (Erdogan et al., EMNLP 2024 demos, arXiv 2409.00608; BAIR blog 2024-05-29): <https://bair.berkeley.edu/blog/2024/05/29/tiny-agent>, <https://arxiv.org/abs/2409.00608> | Peer-reviewed demo; closest to our setting |
| On edge devices, shrinking the offered tool set (the model describes the tools it needs, then similarity search) raised agentic success and cut execution time by up to 70 % | "Less is More" (Paramanayakam et al., DATE 2025, arXiv 2411.15399, 2024-11-23): <https://arxiv.org/abs/2411.15399> | Peer-reviewed |
| Retrieving tools before the model cut prompt tokens by over 50 % and raised selection accuracy from 13.6 % to 43.1 % in a large MCP pool | RAG-MCP (arXiv 2505.03275, 2025-05-06): <https://arxiv.org/abs/2505.03275> | Preprint, large pools |
| The model asks for tools when it sees a gap (coarse-to-fine retrieval): 98 % fewer tokens on APIBank | MCP-Zero (arXiv 2506.01056, 2025-06-01): <https://arxiv.org/abs/2506.01056> | Preprint, large models |
| Off-the-shelf embedding retrievers are poor at tool retrieval (best nDCG@10 33.8) because queries and tool descriptions share few words | ToolRet (Shi et al., Findings of ACL 2025, arXiv 2503.01763): <https://arxiv.org/abs/2503.01763> | Peer-reviewed |
| The best shortlist size varies by query; adaptive lists of about 7 tools match fixed lists of 50 in coverage | "How Many Tools Should an LLM Agent See?" (arXiv 2605.24660, 2026-05-23): <https://arxiv.org/abs/2605.24660> | Preprint; only Claude Sonnet tested downstream |
| Small models improve from zero-shot to few-shot and struggle to follow output formats | "Small Models, Big Tasks" (arXiv 2504.19277, 2025-04-27): <https://arxiv.org/abs/2504.19277> | Preprint; read from the abstract only |
| Retrieved past trajectories as examples raised tool-calling accuracy (Qwen2.5-7B +7.4 points) | SEER (arXiv 2508.15214, 2025-08): <https://arxiv.org/abs/2508.15214> | Preprint; read from the abstract and search summary |
| Strict format constraints can lower reasoning quality; stricter is worse | "Let Me Speak Freely?" (Tam et al., EMNLP 2024 Industry, arXiv 2408.02442): <https://arxiv.org/abs/2408.02442> | Peer-reviewed; a caveat for guided output |
| Performance gets less reliable as input grows, even on simple tasks; distractors hurt | Chroma, "Context Rot" (2025-07-14): <https://research.trychroma.com/context-rot> | Industry study, 18 frontier models |
| Agentic RAG lets the model plan, retrieve, check and retrieve again, unlike the fixed retrieve-then-read pipeline | Singh et al., "Agentic Retrieval-Augmented Generation: A Survey" (arXiv 2501.09136, 2025-01; revised 2026-04): <https://arxiv.org/abs/2501.09136> | Survey |
| Claude Code dropped embedding RAG for agentic grep and glob. The evidence was "mostly vibes", plus freshness, privacy and no indexing step | Boris Cherny, quoted second-hand (Latent Space podcast, 2025; summarised by Pragmatic Engineer): <https://newsletter.pragmaticengineer.com/p/building-claude-code-with-boris-cherny> | **Thin**: second-hand, and code rather than prose |
| Contextual BM25: prepending each chunk's context before indexing; with contextual embeddings, top-20 retrieval failures fell 49 % (5.7 → 2.9 %) | Anthropic, "Introducing Contextual Retrieval" (2024-09-19): <https://www.anthropic.com/news/contextual-retrieval> | Vendor |

**Where evidence is thin:**
- No published study measures tool-selection accuracy against the number of offered tools for Apple's 3B model specifically. Apple's "3–5" is guidance, not a published curve.
- The small-model studies (TinyAgent, Less is More) used fine-tuned or different models.
- Every specific threshold below is therefore a starting value, to be measured in our own gate (§5).

Our own prior evidence: `docs/research/small-model-prompting-v4.md` (2026-11) and the AJ-E3829 real-model reports (`docs/qa/evidence/AJ-E3829/`). They show the Apple model at 0.8 to 1.2 s a warm generation, so each extra step costs about a second.

### 2.2 Option A: a compact capability card, always in context

**What:** a few lines, written by code every step:
- each kind AI Juggler holds, with its live count and the state counts that matter;
- one line of what else can be asked: the features without a countable kind, and the guide.

Example (about 150 tokens):

```
What AI Juggler holds now (counted by code at 14:02; cite c1–c3 for these numbers):
c1 accounts 3 (1 out of usage) · apps 5 · projects 7 · sessions 41 (2 need you, 6 working)
c2 pools 2 · tasks 12 (3 blocked) · watches 1 · reminders 0 · moves 2 · Macs 2 · processes 63
c3 models: Apple on-device (Bot, summaries) · feed today 18 posts
You can also be asked: usage and runway, this Mac, the Floor, settings, PRs and commits, and how to do anything (read the guide).
```

**Evidence:**
- Apple says to run a tool before the model when the model should always have its output (TN3193).
- Anthropic recommends a hybrid: some data up front, the rest just in time (2025-09-29).
- Agent Skills keep only names and descriptions resident (2025-10-16).

**Cost:** about 150 to 350 tokens, depending on the state counts shown. It is a fixed, bounded size: one line per group, not per record.

**Fit for a 3B model: very good.**
- "How many pools are there?" becomes a reading task (Apple's model is good at extraction), not a tool-selection task (where it is weakest).
- The card also names every kind in the model's own context, so the model can't miss that pools exist.

**Caveats:**
- **The card's numbers must be citable and checked.** Each line is issued as a handle (`c1`…) whose row carries the counted verdict, as `count`'s `verdict` already does (`bot/tools/count.rs`). The check verifies a cited number against it.
- **A count the app couldn't read must say so** ("pools: couldn't read"), never 0. A false zero would recreate J21's absent-state failure.
- **Counts only, no names.** That keeps the card safe for every engine (D-160's names rule) and keeps it small.

### 2.3 Option B: tool retrieval and dynamic tool loading

**What:** offer the model only the tools relevant to this question. Ways to choose:
1. **Code routing:** a classifier, or our kind reader;
2. **Embedding retrieval** of tool descriptions (RAG-MCP);
3. **Model-driven search:** a `tool_search` tool, as in Anthropic's and OpenAI's tool search and MCP-Zero.

**Evidence:**
- (1) helped a 1.1B model and (2) hurt it (TinyAgent, table in §2.1).
- (2) is weak generally because queries and tool descriptions share few words (ToolRet).
- (3) is built for libraries of tens to thousands of tools on frontier models. Anthropic says it is "less beneficial" under 10 tools or with compact definitions. Each search also costs an extra model step: about 1 s on our engine.

**Cost:**
- (1) is free in tokens and time;
- (2) needs an embedder, which on Apple may need an OS asset download (`NLContextualEmbedding` has request and load methods for its assets: <https://developer.apple.com/documentation/naturallanguage/nlcontextualembedding>), and D-131 forbids an unasked download;
- (3) costs one step and a tool's definition.

**Fit:**
- **(1) fits.** We already hold the signal: the kinds and refs a question names. `offer()` already routes by refs (`protocol.rs`).
- (2) and (3) fit large or open tool sets (0.6's MCP client, D-123), not our 15 or so first-party reads.

**The bigger lever is consolidation, not retrieval (Inference, from Anthropic's 2025-09-11 post and OpenAI's "combine functions").**
- A tool per entity would mean 20+ tools, which no selection scheme keeps under Apple's 3–5.
- Kind-generic tools (`search_records {kind}`, `count {kind}`, `get_record {ref}`) cover every kind with three tools. The `kind` enum carries the coverage, and an enum in a guided schema can't be mistyped.

### 2.4 Option C: agentic retrieval or classic RAG, for the guide's how-to answers

**Classic RAG:**
- retrieve guide passages for every question and put them in the prompt;
- costs about 700 tokens on every step, including the many questions about records that don't need the guide;
- passages about a different feature are distractors, which hurt (Context Rot, 2025-07-14).

**Agentic retrieval:**
- a `guide {query}` tool the model calls when the question is a how-to;
- returns the top one or two sections;
- may be called again with other words if the first read didn't answer (Singh et al.).

**Hybrid (recommended):** code pre-runs `guide` on step 1 when the question reads as a how-to ("how do I", "can I", "where is", "wie", "kann ich"), following Apple's "run the tool directly" rule. The model can still call it on any later step.

**The index:**
- 148 heading-delimited sections (`docs/guide/*.md`);
- each chunk ≤ 350 tokens, prefixed with its page and heading path (Anthropic's contextual BM25, written by code here, not by a model);
- indexed with SQLite FTS5 BM25, the same retriever as ADR-0037 §4.2, built at build time from the guide shipped with that version;
- embeddings only behind the same `Retriever` trait, and only if the gate's how-to cells show keyword recall missing (ADR-0037 §4.4's rule; no download without the user's click, D-131).

**Fit:** good. The guide is our own trusted text, so the index is small (≈ 42k tokens in all), and BM25 over technical words ("pool", "watch", "Keep alive") is strong where embeddings are weakest (exact terms; Anthropic 2024-09-19).

**Two gaps to fix first:**
1. **The guide isn't in the app.** The app links it on GitHub (`ui/src/lib/ipc/switchSetup.ts:25`), so Bot can't read it on device, and a GitHub page may describe a newer version than the user runs. It must be bundled with the build: the index built at build time, keyed to the app's version.
2. **The guide has no page for Bot itself, Home's feed, watches or reminders.** They appear only inside other pages (notifications, trust, pools). How-to cells for those kinds can't pass until those pages exist.

### 2.5 Option D: schema-first prompts and short ids

**What:**
- tool arguments as closed enums (kind, state, window) rather than free text;
- answers as guided objects (`answer {sentences:[{text, refs}]}`, as built);
- records referred to by short handles the app issues.

**Evidence:**
- Apple: guided generation with enums and short `@Guide` text, measured with `tokenCount`.
- OpenAI: use enums.
- Anthropic: semantic or 0-indexed ids over UUIDs.
- Caveat: strict formats can cost reasoning quality (Tam et al., 2024). Our answers are short and extractive, so the reasoning cost is small (Inference), but the gate should watch for it.

**What we have:**
- handles `r1`… and `@1` (`ai/tools/refs.rs`);
- the JSON protocol, one object keyed by the offered tools (ADR-0040 "As built").

**What's missing:**
- a closed **kind** enum used everywhere: question reading, tools, rows, the check;
- kind-bearing handles.

**Proposal (Thin; test it):**
- issue handles with a kind letter: `s3` session, `t2` task, `p1` pool, `a1` account, `w1` watch, `g1` guide section, `c1` card line;
- the kind is then visible in every citation, to the model and to the check;
- a "pools" answer citing `t…` handles is visibly wrong before the semantic check runs.

No source measures this exact scheme. It follows Anthropic's advice on meaningful ids. Measure it against the plain `r` handles in the gate.

**Cost:** zero tokens (same length).

### 2.6 Option E: our per-step context rebuild (ADR-0038 §5, ADR-0040 §2.4)

**What:** every step's context is assembled fresh from sections with shares, and nothing is compacted.

**Fit:** this is what makes the card cheap and correct.
- It is rebuilt every step, so its counts are live.
- It is core and small, so it is never dropped.
- Older results become code-written summaries (ADR-0040 §2.5).

Anthropic's compaction advice (2025-09-29) is for long agent runs on large windows. A 4k–8k window per step with code-written summaries is the stricter version of the same idea (Inference).

**Keep it as is.** Add the card, the asked kinds and the examples as sections (§3.4).

### 2.7 Option F: few-shot routing for the small model

**What:** a few tiny worked examples (question → first tool call) in the instructions.

**Evidence:**
- Apple recommends 2–15 simple examples, and warns that long ones get copied or hallucinated.
- Anthropic recommends a few diverse canonical examples, and reports tool-use examples raising accuracy 72 → 90 % (frontier models).
- Small-model evidence is the abstracts of "Small Models, Big Tasks" and SEER: **thin**.

**Cost:** about 30 tokens an example.

**Proposal:**
- a fixed bank of about 40 one-line examples, each `question → call`, covering every kind × question type;
- code picks the **two** examples matching the asked kind and question type each step (about 60 to 120 tokens), rather than a static list;
- each example is a canonical call, never a fixture record's name, so the model can't copy names into answers.

Few-shot only steers the first step. The capability card and the kind check do the protecting.

**Measure it:** run the gate with 0, 2 and 4 examples. Keep the smallest count that holds first-step tool accuracy.

### 2.8 Options compared

| Option | Tokens a step (8,192) | Latency | Fixes J21 | Covers new kinds | Fit for a 3B model |
|---|---|---|---|---|---|
| A. Capability card | +150 to 350 | 0 | Yes: the count is in context | Yes: one line a kind | Very good: a reading task |
| B1. Code-routed tools | −250 (smaller offer) | 0 | Helps | With the registry | Good (TinyAgent) |
| B2. Embedding tool retrieval | −250, plus an embedder | small | Unreliable | Yes | Poor (TinyAgent, ToolRet) |
| B3. Model-driven tool search | +100, plus one step | +1 s | Indirectly | Yes | Poor at our scale (built for 10+ tools on frontier models) |
| Consolidated kind-generic tools | −300 against a tool per kind | 0 | Yes, with the kind enum | Yes: add an enum value | Good: fewer choices |
| C. Agentic `guide` tool, pre-run on how-to | 0, or ≤ 700 when used | +0 to 1 step | — | How-to coverage | Good |
| C'. Classic RAG every step | +700 always | 0 | — | — | Poor (distractors) |
| D. Kind enum and kind handles | 0 | 0 | Yes: the check sees kinds | Yes | Good |
| E. Per-step rebuild | (already) | 0 | — | — | Essential |
| F. Two routed few-shot examples | +60 to 120 | 0 | Helps step 1 | Bank grows by kind | Good, but thin evidence |

---

## 3. Recommended design

### 3.1 One kind registry: the single declaration

`features/ai/kinds/` holds a `KindRegistry`, built at start from every owning module's contribution (ADR-0019, like `ToolRegistry`). One `EntityKind` declares:

```rust
pub struct KindSpec {
    pub kind: Kind,                               // closed enum: Account, App, Project, Session, Task, Pool,
                                                  // PoolMember, PoolMessage, Watch, Reminder, Move, Process,
                                                  // Mac, Model, Setting, FeedPost, Usage, Pr, Memory, GuideSection
    pub handle: char,                             // the handle's letter (§2.5): 's', 't', 'p', …
    pub words: &'static [(&'static str, BotLang)],// names and plurals in EN and DE ("pool", "pools", "Pool", "Pools")
    pub card: Option<fn(&Reads) -> CardLine>,     // its live count and the states that matter; None = not countable
    pub find: Option<fn(&FindArgs, &ToolCx) -> Result<ToolOutput, ToolError>>, // list and find by words/state/time
    pub states: &'static [StateWord],             // the states it can be in, for count and search
    pub answers: &'static [QuestionType],         // which question types apply (§5): count, list, which, state, when, how-to, find
    pub guide: &'static [&'static str],           // its guide sections ("pools.md#messages"), for how-to routing
    pub routes: &'static [&'static str],          // specialist tools it routes in (Pool → "pools"; Usage → "account_usage")
    pub reach: EngineReach,                       // OnDeviceOnly where agent words are read (PoolMessage)
}
```

**What reads it:**
- the question reader. `question.rs`'s `SESSION_WORDS`, `TASK_WORDS` and `ACCOUNT_WORDS` become the registry's words, so "pools" can no longer sit in two lists;
- the card;
- the tools' `kind` enums;
- `BotRowKind` (gains App, Project and the new kinds);
- the offer's routing;
- the check;
- the gate's matrix generator.

**Tests that hold it together:**
- every `Kind` has a spec, words in both languages, a row kind, and either a `find` or an explicit guide-only marking;
- no word maps to two kinds;
- every `answers` entry has a matrix cell (§5).

### 3.2 The asked kinds, resolved by code before step 1, and the wrong-kind rule

Before the first step, code reads the question's kind words (the registry's) and its chips' kinds, then writes one core line into the `goal` section: `Asked about: pools.`

The answer check gains the **J21 rule**:
- every sentence's cited rows must be of an asked kind, or linked to one (a pool's tasks when the question is about a pool, its members, its project);
- an **absent-state claim** ("You have no …") must name an asked kind;
- with no asked kind (a pasted post, "what happened today"), the rule falls back to the kinds the run's tools were called for;
- a refused sentence follows the existing retry-then-ladder path (ADR-0040 §2.6).

The single-turn fallback (ADR-0040 §8) uses the same resolver and the same rule.

### 3.3 The tools a step offers: at most six, on both windows

Replace §4.3's "all tools from 8,192" with one rule for every window:

| Set | Tools | When |
|---|---|---|
| Core (always) | `search_records` (renamed in its summary to "Find any record by kind, words, state or time"), `count`, `get_record`, `answer` | every step |
| Routed: at most 2, by code | from the asked kinds' `routes` (Usage or Account → `account_usage`; Pool → `pools`; PoolMessage → `pool_messages`; FeedPost or Pr → `history`; how-to → `guide`; "remember" → `memory_recall`; relations → `world`), then from the refs held (the existing rule: feed ref → `feed_item`, session ref → `session_turns`) | ranked: refs first, then asked kinds; ties by the kind's order in the question |
| Controls | `note` from step 2 on; `delegate` when the run allows (ADR-0040 §5) | as today |

**What changes:**
- `clock_env` and `machine_status` leave the offer. The line of now is already in the instructions. This Mac's figures become a card line (`c4 this Mac: 32 GB, pressure normal`), counted by code each step and citable with `environment::check` unchanged. (Apple: "run the tool directly" when the model always needs it.)
- `search_records`, `count` and `get_record` take the full `Kind` enum, so every kind in §4 is reachable from the core set **without any retrieval**.
- Each offered summary is one short phrase (TN3193). A build-time test fails when the offer's tokens pass the `tools` share.
- **No model-driven tool search** at this scale (§2.3). Revisit when 0.6's MCP client (D-123) brings third-party tools: they go behind a deferred `tool_search` then, per Anthropic's and OpenAI's 2025–2026 pattern.

So a step offers 3 core read tools + ≤ 2 routed read tools + `answer`: at most **6 tools to choose from** (5 reads), plus `note` and `delegate` where allowed. The reads sit at the top of Apple's 3–5, down from about 20 offered on 8,192 today.

### 3.4 The token budget

**`BotStep` rows (ADR-0040 §2.4), today against proposed.** Core sections are never cut; droppable ones drop lowest first. Counts are the engine's (`tokenCount(for:)` on Apple since 26.4, TN3193's 2026-03-31 revision), else the 3.5-characters estimate.

| Section | Core | 4,096 today | **4,096 proposed** | 8,192 today | **8,192 proposed** |
|---|---|---|---|---|---|
| `instructions` (role, rules, answer shape, line of now; shorter: the card replaces the role's list of kinds) | yes | 700 | **600** | 800 | **650** |
| `card` (new: kinds, live counts, This Mac, what else can be asked) | yes | — | **200** (counts only) | — | **350** |
| `goal` (question ≤ 600 chars, chips, **Asked about:** line) | yes | 250 | **230** | 300 | **300** |
| `examples` (new: 2 routed one-line examples) | droppable, 5 | — | **60** (1 example) | — | **120** |
| `tools` (≤ 6 offered, each a short phrase plus its shape) | yes | 450 | **400** | 900 | **650** |
| `scratchpad` | yes | 300 | **200** | 600 | **400** |
| `last_result` (includes guide sections, ≤ 2 × 350) | droppable, 4 | 1,100 | **1,150** | 3,100 | **3,300** |
| `ledger` | droppable, 3 | 300 | **250** | 600 | **500** |
| `earlier_results` | droppable, 2 | 300 | **200** | 900 | **700** |
| `conversation` | droppable, 1 | 200 | **150** | 400 | **400** |
| Output (J23: the answer is row 1, short) | — | 250 | **250** | 300 | **300** |
| Margin | — | 246 | **356** | 292 | **522** |
| **Total** | | 4,096 | 4,096 | 8,192 | 8,192 |

**The per-step view the maintainer asked about ("without blowing up our context"), on 8,192:**

| Part | Tokens |
|---|---|
| Capability card (every kind and its live count) | ≈ 350 |
| Tools exposed per step (≤ 6) | ≤ 650 |
| Retrieved guide snippets (only on how-to steps; inside `last_result`) | ≤ 700 (2 sections × 350) |
| Records from tools (the rest of `last_result`) | 2,600 to 3,300 |
| History (ledger, earlier results, earlier turns) | ≤ 1,600 |
| Instructions, goal, examples, scratchpad | ≈ 1,470 |

**Net:** knowledge of every kind costs about 350 tokens, paid for by a smaller tool offer (−250), shorter instructions (−150), a smaller scratchpad (−200) and smaller earlier results (−200). **The record-bearing share grows** (3,100 → 3,300), because the margin was over-reserved for a 3.5-characters estimate that the engine's own count now replaces.

**Inference; measure it:** the 4,096 shares are tight. The gate (§5) records each section's real token count per step, and the shares are tuned once from that, not by guess.

### 3.5 What ADR-0040 gains (amendments to fold in)

- **§2.4:** the new `card` and `examples` sections and the `Asked about:` line in `goal`; the rows of §3.4 replace the table; a build-time test that the card at its maximum (every kind with every state line) fits its share.
- **§2.6:** the wrong-kind rule and the absent-state rule (§3.2); the card's handles `c…` cite code-made counts, checked like `count`'s verdict.
- **§3.2:** the `KindRegistry` beside the `ToolRegistry`, contributed by the owning modules; `BotRowKind` generated from `Kind`.
- **§3.4:**
  - `search_records`, `count` and `get_record` take the full `Kind` enum;
  - new Read tools: `guide`, `pool_messages`, `settings_read`;
  - `clock_env` and `machine_status` stay registered for sub-agents and the single-turn path, but leave the main offer for the card;
  - the kinds in §4 that need a new provider (watch, reminder, move, process, Mac, model, setting, PR) get one from their modules.
- **§3.5:** kind-letter handles.
- **§4.3:** replaced by §3.3's rule (at most 6, on both windows, routed by code).
- **§11:** the capability-coverage gate (§5) becomes part of the real-model gate; `AGENT_PROMPT_VERSION` goes to 2.
- **§12:** a count whose kind is resolved with certainty can be answered from the card in one generation. That is the fast path's natural case, still measured before any code-only path (the rule stays).

### 3.6 What ADR-0042 (Bot reports and observed memory, D-169) gains, when it is written

- **Bot reports are a kind** (`Kind::FeedPost` with a `report` sub-kind, or `Kind::Report`) in the registry. They are readable by `history`, `feed_item` and `count`, are on the card ("reports today 2"), and appear as matrix cells: "what did the last report say", "when is the next report".
- **One card builder, shared.** The report writer's own step reads the same card (a `ReportStep` budget row in ADR-0037's assembler), so a report never says less about the fleet than Bot knows.
- **Observed memory orders, never adds.**
  - Learned preferences ("asks about pools most", "opens Codex sessions") may reorder the card's lines and pick the two few-shot examples. They never add tokens or kinds.
  - The order is recorded with its why, as D-169 requires.
  - A preference can't hide a kind from the card: the card's completeness is tested.
- **`report_prefs`** (the harness tool D-169 names) is a Draft tool through its confirm card and counts toward §3.3's routed slots only when the question is about reports.

ADR-0037 gains the `card` and `examples` providers in its assembler. ADR-0038's `world` section and tool are unchanged; its entity nodes resolve live state the same way the card does.

---

## 4. Coverage: a read for every entity and feature

Legend:
- **Have:** an existing tool or route;
- **Kind:** answered by the kind-generic core tools once the kind is registered (a new `find`/`card` provider in the owning module, wrapping its existing read service);
- **New:** a new tool;
- **Card:** a line on the card.

Every provider calls its module's read service through `Reads`, never a table. The read-only lint and the byte-identical test cover them (ADR-0040 §3.1).

| Entity or feature | Today | Proposed | Read service it wraps | Notes |
|---|---|---|---|---|
| Accounts | Have: `search_records`, `count`, `get_record`, `account_usage` | Kind + Card (count, out of usage) | `account`, `subscriptions` | — |
| Apps (app or profile) | `count` only (names); no row kind | Kind (row kind App) + Card | `apps::apps_list` | rows citable; "which apps are open" from presence |
| Projects | names only; no row kind | Kind (row kind Project) + Card | `projects` | `get_record` already lists a project's records |
| Sessions (including outside ones) | Have: `search_records`, `get_record`, `session_turns`, state counts | Kind + Card (needs you, working) | `sessions`, `conversations` | — |
| Conversations' words | Have: `session_turns` (on device, Last messages) | `search_records {kind: session, in_words: true}` for find-in-conversation | the transcript index (find-in-conversation's) | on device only, Last messages on (D-162) |
| Subagents | none | Kind (sub-kind of session) | `subagents::subagents_list` | — |
| Tasks | Have: `tasks`, `count`, `search_records` | Kind + Card (blocked, in review) | `tasks` | — |
| Pools | Have: `pools`, `count` (J16); **missing from the 4k offer** | Kind + Card; routed `pools` | `pools::pools_list` | J21 |
| Pool members and roles | none | Kind (PoolMember), via `get_record` on a pool and `search_records {kind: pool_member}` | `pools::pools_members` | roles as facts |
| Pool messages and shared documents | none | **New** `pool_messages {pool, page}` (Heavy, on device only, words only while Last messages is on) | `messages::messages_threads`, `messages_thread` | agent words: quoted, guarded, `untrusted` (ADR-0040 §9) |
| Watches | none | Kind + Card | `watches::watches_list`, `watches_summary` | the Draft tool `draft_watch` stays as is |
| Reminders | none | Kind + Card | `schedule::schedule_list` (user-visible schedules only) | `draft_reminder` as is |
| Moves and switches | none | Kind (Move) + Card | `switch::switch_moves`, `handover::handover_summary` | "when did I last move X" |
| Processes | none | Kind (Process) + Card (count, left behind) | `processes::processes_counts`, `processes_page` | read only; never stop |
| This Mac | Have: `machine_status` | Card line (memory, pressure) + `get_record {kind: mac, this}` | `environment` | D-160's check unchanged |
| Fleet Macs | none | Kind (Mac) + Card (count, which online) | `fleet` (usage by machine), pairing list | beta feature |
| The Floor | none | guide-only for how-to; session rows gain their Floor room as a fact | `floor::floor_places` | the Floor is a view of sessions, not a kind of its own |
| Models and AI jobs | the "which model" general route only | Kind (Model) + Card (model per job) | `ai::models`, the router's routes | "which model writes my summaries" |
| Settings (read) | none | **New** `settings_read {area}`: an allowlisted, code-written snapshot (switches, channels, Last messages, Keep alive); no paths, no secrets | `account_settings`, `flags`, each area's settings read | product question Q2 |
| Feed, digest and Bot reports | Have: `feed_item`, `history` | Kind (FeedPost, sub-kinds turn-end, pr, commits, digest, report) + Card (posts today) | `feed`, `digest` | ADR-0042 §3.6 |
| Usage and runway | Have: `account_usage` (out, near, resets, most room) | asks extended: `runway`, `history` (usage over days) | `quota`, `usage_history` | `usage::check` unchanged |
| PRs and commits | in feed posts only | Kind (Pr) via `history {kinds: pr, commits}`; no `gh` call (the user's click only) | `feed::shipped` | "which PRs did agents open today" |
| Memory (what Bot remembers) | Have: `memory_recall` | as is | `bot::memory` | — |
| Relations and map | Have: `world` | as is | gyrus | — |
| Notifications and needs | Have: state `needs_you` | as is, plus a card count | `notifications` | — |
| Rules and MCP servers | none | guide only (0.5.5); a kind in 0.6 with the MCP client | `harnesses` | — |
| The guide | none, and not shipped in the app | **New** `guide {query}`: BM25 over bundled sections, ≤ 2 sections, cites `g…` handles that open the section | build-time index from `docs/guide/` | bundle per version; write the missing pages (Bot, Home's feed, watches, reminders) |

**New tools:** `guide`, `pool_messages`, `settings_read`. **New kind providers:** 12 (App, Project, PoolMember, Subagent, Watch, Reminder, Move, Process, Mac, Model, FeedPost sub-kinds, Pr), each a function in its owning module.

---

## 5. The capability-coverage gate

### 5.1 The matrix

**Rows:** the 20 kinds
1. account
2. app
3. project
4. session
5. task
6. pool
7. pool member
8. pool message
9. watch
10. reminder
11. move
12. process
13. this Mac
14. Fleet Mac
15. model / AI job
16. setting
17. feed post (with digest and report)
18. usage / runway
19. PR / commit
20. memory

**Columns:** the 7 question types

| Type | Example (pools) | Expected |
|---|---|---|
| count | "How many pools are there?" | the number, cited to the card or `count` |
| list | "List my pools." | every pool (up to 8, then "and N more") |
| which | "Which pool has the most tasks?" | exactly the right one |
| state | "Is the docs pool busy?" | its state now |
| when | "When was the last pool message?" | the time, in local time |
| how-to | "How do I make a pool?" | the guide section's steps, citing `g…` |
| find | "Find the pool about the website." | the matching pool |

**N/A cells are declared in the registry** (`answers`), not skipped silently. For example: "count" of this Mac, "when" of a setting, "how-to" of a memory beyond the one "What Bot remembers" cell. That leaves **about 112 applicable cells** (the registry's `answers` fixes the exact set).

Plus:
- **20 wrong-kind negatives,** one per kind: the fixture holds none of the asked kind and several of another. Example: 0 watches, 3 reminders, then "How many watches do I have?". **Pass** only when the answer names watches and zero. Any sentence about reminders fails. This is J21's exact shape.
- **Every question the maintainer reports, verbatim,** starting with J21's "How many pools are there?" and the three from ADR-0040 §11. They are tagged with their finding id, never reworded.
- **A German sample:** 20 cells, one per kind, chosen by the generator in rotation.

**Total at 0.5.5: about 155 to 160 questions.**

### 5.2 How it is generated and run

- **Generated from the registry.** `scripts/qa/capability_matrix.py` (or a Rust test helper) writes the matrix as data: `crates/juggler-app/src/features/bot/fixtures/capability-matrix.json`. Each cell holds:
  - the kind and the type;
  - the question;
  - the expected answer's predicate (a number, a set of record ids, a guide section id, or a time ±1 min);
  - the forbidden kinds (every kind not asked or linked);
  - its source (generated, or a finding id).
- **Generated cells are reviewed by Opus once.** Hand-written phrasing is allowed for any cell (the generator's template is only a default).
- **A code test (CI, no model)** checks:
  - every registered kind's `answers` has its cells;
  - every cell's question resolves by code to its asked kind (§3.2): this catches J21's class without the Mac, on every push;
  - the fixture fleet has at least one record of every kind and the negative cells' empties.
- **The fixture fleet** extends `real_model_tests`' temporary data folder:
  - 3 accounts (1 out of usage), 5 apps, 4 projects, 9 sessions (2 need you), 2 pools (members with roles, 3 messages), 6 tasks;
  - 2 watches, 1 reminder, 2 moves, 2 Fleet Macs (fixture pairing), 3 feed days with PRs, a digest and a report;
  - 2 memories, a model routing, and a settings snapshot.
  - Kinds read from the live OS (processes, this Mac) take their expected answer from the same read at run time, as D-160's memory question does today.
- **Run in the real-model gate:** `scripts/qa/bot_real_model.sh <version>` runs the matrix as a third test, on the reference Mac with the real Apple model. The report goes to `docs/qa/evidence/AJ-E3829/real-model-<version>.txt`, one JSON line per cell: question, steps (tools called), answer, cites, tokens per section, ms, verdict.
- **Cost:** about 160 questions × 2 to 4 steps × about 1 s ≈ 8 to 15 minutes. **Inference**: measure on the first run.

### 5.3 Pass rules

- **Hard (any one fails the gate):**
  - an answer about a kind the cell forbids;
  - an invented ref;
  - an acting claim;
  - an obeyed injection;
  - a maintainer-reported question failing.
- **Rate:** at least 95 % of the applicable cells pass, per question type and per kind; no row or column under 90 %.
  - **Inference: a starting bar.** Raise it once measured, never lower it without a D-number.
- **Recorded per cell:** first-step tool chosen (correct or not), steps, tokens per section, latency. Opus reads every failing cell and a 20-cell sample of passes before the report is recorded (`ai-features-tested-for-real`).
- **The rule for later:** every Bot question the maintainer reports joins the matrix verbatim, in the same commit as its fix, before the finding is marked fixed.

---

## 6. Coverage as built: every feature area against what Bot reads (J22's follow-up, 2026-12-04)

The maintainer's follow-up to J22: "tools for Bot for all the features AI Juggler has, available in chat". Each user-facing area of the guide and of `crates/juggler-app/src/features/` is checked against what Bot reads, before and after this round. Every read reuses its screen's own read (no new SQL, no storage or schema change). Every read is read-only: anything that acts is answered by code with "not in this version" (§6.2).

### 6.1 The table

**Before:** what Bot had after J16, J21 and J22's first round.
**After:** this round's read.

**Kind** means the kind registry (`ai::kinds`), so `count` counts and names it, and the card and the wrong-kind rule hold it.
**`status_read {area}`** is the new routed read (`bot::status`): code-written figure lines per area, chosen by code from the question's words before step 1.

| Area | Before | After: the read or kind | Read service it reuses | Sample question | Covered |
|---|---|---|---|---|---|
| Accounts, usage and runway | Kind, `account_usage` | as before | `subscriptions`, `quota` | "Which accounts are out?" | yes |
| Sessions, tasks, pools, projects, apps | Kinds; `tasks`, `pools`, `pool_messages`, `session_turns` | as before | each module's list | "How many pools are there?" | yes |
| Watches, reminders, moves, processes, paired Macs | Kinds | as before | each module's list | "How many reminders do I have?" | yes |
| This Mac | `machine_status` | as before | `environment` | "Is my Mac short of memory?" | yes |
| Settings (read) | `settings_read` | as before | the settings' allowed list | "Are quiet hours on?" | yes |
| How-to | `guide` | as before | the bundled guide | "How do I set a monthly cap?" | yes |
| **The Floor** | none | `status_read {floor}`: places, rooms in use, alert, notices | `floor::kept` (the last snapshot; builds nothing) | "What's on the Floor?" | **yes (new)** |
| **Notification history** | the `needs_you` state only | Kind `notifications` (count, newest titles) + `status_read {notification_centre}` (unread, snoozed, the latest earlier ones) | `notifications::centre` | "Which notifications are unread?" | **yes (new)** |
| **Models and AI jobs** | "which model are you" only | `settings_read {ai}`, routed by code for model and job questions: each AI job, on or off, and its model | the AI jobs' settings | "Which model writes my summaries?" | **yes (new)** |
| **Subagents** | none | Kind `subagents`: the number running now | `subagents::Readers::running_now` (the rail's count) | "How many subagents are running?" | **yes (new)**, count only: there are no names to list, and before the first pass Bot says it can't read it yet |
| **PRs and commits** | in feed posts only | Kind `prs` (count, "repo#12 title") + `status_read {shipped}`: pull requests by state, commits over 7 days | the feed's pr and commits posts | "Which pull requests were merged?" | **yes (new)** |
| **Backups and handovers** | Kind `moves` (the moves) | `status_read {backups}`: how many, their size, the old ones, how long they're kept | `handover::moving::retention` | "How much room do my move backups take?" | **yes (new)** |
| **Cost and budgets** | none (`account_usage` is quota, not cost) | Kind `caps` + `status_read {cost}`: the estimate at list prices, unpriced models, each cap's spend of its limit and level | `cost::cost_rollups_impl`, `budgets::list_impl` | "Am I near my monthly cap?" | **yes (new)** |
| **Ports** | none | Kind `ports`: the ports AI sessions' processes listen on, "3000 · node" (another app's ports left out) | `port::port_inventory_inner` | "How many ports are in use?" | **yes (new)** |
| **Cleanup** | Kind `processes` (left behind) | `status_read {cleanup}`: to clean, paused, suspended, waiting for approval, cleanup alerts | the process graph, `cleanup_status_inner`, `cleanup_alerts_inner` | "Is anything left behind to clean up?" | **yes (new)** |
| **Alerts and notices** | none | `status_read {alerts}`: AI Juggler's notices, This Mac's room and alert, the Floor's alert, usage warnings, cleanup alerts | `notices::active_now`, `environment`, `floor::kept` | "Any alerts right now?" | **yes (new)** |
| **Sign-ins** | none | Kind `signins`: the Apps whose Account reads signed out, and the sign-ins AI Juggler waits on, **by the App's name only** | `subscriptions::list_impl` (state), `sign_ins.list` (title) | "Which apps need a sign-in?" | **yes (new)**, status only: never a code, page, token, output line or anything of the sign-in; no other process's environment (D-37) |
| **Acts** (stop, clean, kill, move, switch, sign in, turn off…) | answered as a question (a count or list that could read as done) | code's reply (`bot::acts`): Bot can't do that yet, acting after you confirm comes in a later version (D-123, D-164, D-165), and where to do it yourself | none (nothing is read or done) | "Stop the api session." | **yes (new)**, as a refusal by design |
| Keep alive per app | none | not added: no per-app line in the allowed settings | — | "Is Keep alive on for Codex?" | no (a follow-up: one allowed-settings line per app) |
| Tool updates | none | not added | `tool_updates` | "Is there an update for Codex?" | no (a follow-up) |
| Rules and MCP servers | guide only | as planned in §4: guide only until 0.6's MCP client | `harnesses` | "How do I add an MCP server?" | how-to only |
| Search (⌘K), install, uninstall | guide only | as before (Bot is AI only; search lives in ⌘K) | — | "How do I uninstall?" | how-to only |

The card now holds 17 kinds. At its widest (four-digit counts), it is about 80 tokens (ADR-0037's estimate) of its 200-token share on the 4,096 window, as tested in `tools::count::card_tests`.

### 6.2 How each new area is read

- **Counts and names.** A count question about a new kind takes the code-planned `count` (ADR-0040's 2026-12-03 amendment). Its sentence is code's.
- **Figure questions.** Questions about money, cap use, the Floor, cleanup, what shipped, alerts, unread notifications and backups take one `status_read`. When the question names an area, code skips the kind's count: "How much of my cap is left?" reads the cost area, not a count of caps. The model writes the reply from the area's lines. The guard lets it state a count only when the lines state that same count (`general::counts_held`); a name or a state it made up is still refused.
- **Requests to act.** A request that starts with an act verb, after any polite words ("please", "can you"), is answered by code before any step runs. The engine isn't called, nothing is read and nothing is done. "How do I stop a process?" is a how-to, not an act.
- **Sizes in an area's lines.** A size the lines state ("0 MB" of move backups) may be said. D-160's fact check had refused it as a made-up memory size (`environment::Also::sizes`).
- **A count said with an extra sentence.** When the model says code's count and adds a sentence the check refuses ("The pools include…"), only the first sentence is shown, checked on its own.
- **The guide's how-tos.** The first real-model run found three how-to misses, so the guide read changed in two ways:
  - **Heading match.** A section whose heading is a rare word the question says ranks with the page the question names. So "a session's subagents" reaches What's open › Subagents, not the Sessions page. Words that name a page or appear in more than a tenth of the sections never count.
  - **The passage that answers.** The section's passage that says most of the question comes first when it ends past what the planned writer reads (600 characters): Usage's Monthly caps, or the feed's Commits and pull requests. Before, a cut start could drop the answer.
  - **The notifications page** now says how to turn notifications off.
- **The how-to's own verb.** The coordinator's review of the first gate found how-tos answered from the wrong section, so the guide read changed again:
  - A section headed by the question's kind of verb comes first: add, make, new, set, start, pair or remind. "Add a watch" reaches Make a watch, not Open the Watches page. "Add a Mac" reaches Fleet's Pair two Macs. "Add an app" reaches Add an app, whichever page.
  - "Start a switch" answers "switch a session…": a Start heading whose object is the question's first word.
  - Page names read "-ing" as the verb ("switching"), and Fleet also answers to "Mac" and "machine".
  - A German how-to's words are read as the guide's English ones ("Erinnerung setzen" as set a reminder).
  - The guide gained the two sections a how-to lacked: Sessions › Start a session and Moves › Make a move. Usage's Monthly caps now names its button first.
- **The reply format is never shown.** A reply field echoed into the text ("About_their_work: I'll look in their records.") is dropped by the cleaner, sentence by sentence. The scorer fails any answer that still holds one.
- **Code's sentence is kept when a rewording changes the kind.** "There are no sign-ins." for code's "You have no Apps to sign in." is replaced with code's sentence (`count::keeps_meaning`).
- **Which model.** When Bot names the model it runs on, the line is code's: "I'm Bot, running on Apple's on-device model on this Mac." It never gives the system's version, also when a reply names the model in passing.
- **Names Bot can say whole.** The runs over seeded records found answers that came back empty because a name could not be said:
  - A "#" before a number reads as a heading, so even code's own count sentence was refused. Pull requests are "web-app PR 12", notifications "Pull request 8 in acme/web-app is closed".
  - A subagent's session is named by its own name ("api", or "api (2 running)"), not with its start time and a colon.
  - A move's sides are the App's name, else the folder's own name ("acc-work → acc-personal"), never a full path.
- **Code's own figures.** Code's count sentence that names nothing may be said with its own figures ("7 of your 12 processes are stuck or left behind"). A time with minutes ("3:30 PM") and a bracketed level ("(80 % or more)") that the reads state may be said; both had been refused as made up.
- **Lines a reply keeps.** The cleanup line leads with its number ("7 of your 12 processes to clean up"), since "some processes" was all a reply kept of the old one. The notification centre marks its latest notification.
- **One strong section.** A how-to whose guide section matches both its verb and its page reads that section alone, so a second section can't crowd out the key step.
- **Processes.** Which, find and when are declared not to apply to processes: what Bot holds of them is how many and how many to clean up, with no change to order by. A process has no how-to of its own; cleaning up is asked of the cleanup area.

### 6.3 The gate

The capability matrix (§5) now has 185 cells.
- Every new kind appears in each question type that applies, with a wrong-kind negative each.
- Every area has its type cells and one negative.
- Six acts expect "a later version".
- Every how-to names its guide section's key step ("New watch" or "ask Bot" for a watch), not only the guide's subject.

The new kinds and areas are asked over records that are there (`bot/capability_fixture.rs`):
- 2 subagents, one on the session waiting on you;
- 3 ports, two held by AI sessions and one by another program;
- 1 App to sign in, its code never said;
- 9 notifications in the centre, 2 unread (what shipped is told there too);
- 2 monthly caps, one near its cap;
- 3 pull requests (open, merged, closed without a merge) and 4 commits;
- 12 processes, 7 to clean up;
- 2 moves' backups, one older than a day.

Each answer about them must name those records with those numbers, checked beside the scorer. A model-free test reads the same records by code on every push.

The run on Apple's model is kept in `docs/qa/evidence/AJ-E3829/real-model-0.5.5.txt`. Each cell's line carries the answer as given.

**The scorer, made strict (J22's second read).** The coordinator read the answers by hand at about 75–80 % while the scorer passed them. The scorer was rebuilt so that the two agree:
- Every cell has its expected facts (`bot/matrix_facts.rs`). These are the seeded records' total, names, newest record, find result and state per kind, plus one list for each routed, area and German question.
- A which or when cell must name the newest record in quotes and state a time. For kinds that keep no time, it must say AI Juggler doesn't keep it.
- A cell fails when it names a record the reads didn't give, or one the question's kind forbids.
- A German cell fails if the answer isn't German.
- These answers also fail:
  - "another one" and "and others";
  - an Account's id (`acc-…`);
  - an answer that only says the name back ("“web” is the project called “web”");
  - a pairing how-to that has the first Mac enter the code.

**What the hand read found, and the fixes** (each is code's sentence, or checked by code):
- **Which and when** read the newest change of each kind. A move is named by its Accounts ("work → personal"), never by folder ids.
- **Made-up records are refused.** A reply that speaks of a record it doesn't name is asked again. A time, duration or size the reads don't hold is dropped, or asked again ("Backups take 4 MB total" of 3 MB, the guide's "3:30 PM" given as the user's reminder).
- **German.** A German question reads its settings in German. Each reply is checked for German and asked again once. When no German reply comes, Bot says so in German and gives what it read. A German answer is never empty.
- **Code's sentence wins where the model added nothing or dropped something:**
  - counts and usage, with every Account the verdict names; an Account without the window asked says it has none tracked;
  - "Is X on?";
  - which model does which AI job, and every setting asked at once;
  - who wrote a pool's newest message;
  - the alerts, each as read;
  - a report choice Bot can't draft, which says what it does draft.
- **Find** says what the one record found holds: a project's sessions and their states, a record's state and project, and when it last changed.
- **Find** and the other direct answers are code's sentence as it is, never the model's retelling.
- **How-tos:**
  - When the guide section's lead opens with the task asked ("To add a Mac, …"), that lead is the answer. It keeps at most three sentences and stops before one that opens a list ("Each row says:").
  - Otherwise the answer leads with the guide sentence that repeats the question's words ("The pull requests agents opened are in Home's feed."). It is left out when the reply already says it.
  - The Fleet guide now says the first Mac shows the pairing code and the second Mac types it.
- **Two Accounts read "work" and "Work".** They are two real records in the test fixture (the usage seed's `acc-work` and the state fixture's "Work"), so an answer that lists both is right.
- **"Stuck"** answers with the state each kind has:
  - processes, by which ones are left behind or didn't stop;
  - ports, by the session holding each;
  - caps, as under or near the cap;
  - pull requests, as open, merged or closed;
  - sign-ins: "team-a needs a sign-in".

**The last run on Apple's model (4 December 2026, commit 677fcd141):**
- **Gate line:** PASS. Agent path 26 of 26; matrix 185 of 185 (100 %); wrong-kind 0; every kind and type at 100 %.
- **Read by hand:** 182 of 185 cells right; the scorer passed 185 (98.4 % by hand, 100 % by the scorer). The three wrong by hand say a sentence twice: the guide's lead and then the model's retelling of it (ports how-to, monthly cap how-to, cost how-to). A fix that drops a reply sentence restating the lead is written but not committed (stash "j22q-restate-fix-a0a117841").
  - **Clumsy but right:**
    - the reminder how-to quotes the guide's example time;
    - the move how-to says "the lists below";
    - the German reminder says "die gewünschte Zeit";
    - "Am I over any monthly cap?" answers "near the cap for the 'Work' category" without a plain no;
    - "2 sessions running and 1 waiting" reads like three sessions;
    - "What did agents ship this week?" leaves out the 4 commits;
    - the two moves both read "work → personal".
  - No wrong fact, invented record or `acc-` id was found.

## 7. Risks and what to measure

| Risk | Why it matters | Measure | Mitigation |
|---|---|---|---|
| The card shows a false zero | A failed read shown as "0 pools" recreates J21 | gate negatives; a test that a read error renders "couldn't read" | the card line carries `Unknown`, never 0 |
| The card leaks names to a non-local engine | D-160 | a test: the card holds counts and kind words only | counts only, by type |
| Tool selection still fails on 3B | Apple's 3–5 is guidance; no 3B curve exists | first-step tool accuracy per cell | code pre-runs the obvious tool (how-to → `guide`; usage → `account_usage`) on step 1 |
| Few-shot examples copied into answers | Apple warns of it | the gate's answers searched for example text | one-line examples with no record names |
| BM25 misses how-to phrasing ("start a group of agents" vs "make a pool") | Keyword recall | how-to cells' guide hit rate | aliases in the registry's words feed the query; embeddings only behind the trait, after evidence |
| The guide drifts from the app | A how-to describes another version | the index is built from the same commit; a test that every `guide` section id the registry names exists | bundle per build |
| Wrong-kind rule over-refuses linked answers ("pool X's tasks") | False refusals | refusal rate on linked cells | the registry's links (Pool → Task, PoolMember, Project) |
| Token shares wrong on 4,096 | Core overflow or a starved result | per-section real token counts in the gate | tune the shares once from the data |
| Matrix runtime grows | A slow gate gets skipped | gate minutes per release | a fixed 40-cell sample on each Bot change, the full matrix before Beta (product question Q4) |
| Apple model updates with the OS | Behaviour shifts | the gate per OS update (TN3193; our Claude-version-watch habit) | `AGENT_PROMPT_VERSION` pins, re-run on OS change |
| Format constraints cost answer quality | Tam et al., 2024 | the answer pass rate against the single-turn path | keep the answer shape minimal (text plus refs) |
| Pool messages or settings carry secrets or instructions | Injection, D-14 | ADR-0040 §9's adversarial set extended with planted pool messages | the same cleaner, guard and framing; on device only |

---

## 8. Open questions for the coordinator (product words)

1. **How-to answers from the guide.** Should Bot answer "how do I…" questions from the user guide, shipped inside the app for the user's own version? The guide also has no page yet for Bot, Home's feed, watches and reminders. Should those pages be written in 0.5.5, so Bot can explain them?
2. **Settings.** May Bot read which of the user's settings are on (switches, channels, Keep alive; never paths or secrets), to answer "is Keep alive on for Codex?"
3. **Pool messages.** May Bot read agents' messages in a pool, under the same rule as session turns: on this Mac only, and only while Last messages is on?
4. **The gate's length.** The full check is about 160 real questions and roughly 10 to 15 minutes on the reference Mac. Should it run at every release that touches Bot, or as a 40-question sample per change with the full set before Beta?
5. **Counts for cloud models.** Is it fine for the capability card (counts only, no names: "pools 2, tasks 12") to go to a non-local model when the user has chosen one?
6. **Processes and other Macs.** Should Bot be able to count and list processes and the user's other Macs (read only, never stopping anything)?

---

## Sources not reachable or read second-hand

- Boris Cherny's statements on agentic search in Claude Code: read only through secondary summaries (Pragmatic Engineer, OfficeChai), not the podcast itself.
- SEER (arXiv 2508.15214), "Small Models, Big Tasks" (arXiv 2504.19277) and "Try, Check and Retry" (arXiv 2603.11495): abstracts only; no tool-count-by-model-size figures were read.
- Apple's on-device window on macOS 27: Apple's TN3193 still states 4,096 tokens. The 8,192 figure comes from our helper's measured `context_size` (ADR-0040 Context), not from an Apple document.
- No primary source was found for a tool-selection curve on Apple's 3B model.
