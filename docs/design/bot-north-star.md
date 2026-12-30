# Bot's north star: smart context, a world model, graph memory

> Set by the maintainer, 2026-12-05. **This is what sets AI Juggler's Bot apart from every other assistant.**
> Every Bot change is measured against this page. A design, a task, a release or a gate that works against it is wrong, even if its tests pass.

## The golden rule

> Set by the maintainer, 2026-12-30. It is never broken. It wins over every other page, ruling, task and gate, and over anything below that seems to say otherwise.

**Never, ever, use deterministic functionality to decide how Bot thinks.**

The only way to make Bot more accurate and better is to **guide the model**: the right context at the right time, the right world model, memory, tools and information. [How we make Bot better](bot-strategy.md) is the strategy, and every change to Bot follows it.

- **Nothing before the model decides the answer.** No canned answers, no routing by keywords, no word lists or conditions on the question's words.
- **Nothing after the model decides the answer.** No code checks whether it is right, scores it, refuses it, sends it back, rewrites it or swaps it. A check at the back is the same thing as a canned answer at the front.
- **Checking belongs to testing only.** There, people or AI models judge an answer by reasoning over it and its log. It shows us what to improve in what the model was given, and never becomes part of the engine.
- **A wrong answer means Bot was guided wrongly.** Find what was missing, late or unclear in its context, world model, memory, tools or reasoning questions, and fix that. Never add a rule.
- **Code that breaks this rule is deleted when it's found.** It isn't queued, softened, moved or kept for testing.
- **Around an answer, code may only** mask secrets, run the tool the model called, link the records it names, lay out its words, and handle a reply that is empty, failed or cut off.

Before any change to Bot, ask: **does this give the model something better to think with, or does it think for the model?** If it thinks for the model, it isn't built.

## The promise

Bot knows your AI work the way a good colleague does:
- your apps and accounts, projects, sessions, tasks and pools;
- what you care about, how you work, and what happened while you were away.

It doesn't get that from a bigger model or a longer prompt. It gets it from three things we build ourselves:

1. **Smart context.** The context is rebuilt before every model call, from everything Bot knows that bears on this question, on this screen, right now.
2. **A world model.** A graph of the user's world. Its nodes carry rules for how they are used, what they link to, and the questions worth asking about them.
3. **Graph memory.** Memory in tiers that learns, ranks and forgets on purpose, so it stays sharp instead of growing heavy.

The model then **reasons** over that context and fetches more with tools when it needs to. This holds on every engine, Apple's on-device model included.

## 1. Smart context, built ahead of every prompt

Every request gets a fresh context. Nothing is compacted, and nothing is carried over blind. The steps run in this order:

1. **Where you are.** The screen you're on, its filter, the selected item and what's visible (`here`) is the **first, core section**. A question asked on the Bot reports feed is about Bot reports until it says otherwise. The screen is a starting point, never a limit: Bot still answers about anything.
2. **Seed.** The whole prompt is searched against the world model and memories:
   - keywords;
   - phrases;
   - the user's own names and aliases;
   - chips and `@` references;
   - the topic's own turns;
   - full-prompt search over nodes and memories.

   This retrieval is the heart of smart context. It is not routing: matching decides **what the model sees**, never **what the answer is**.
3. **Expand.** Walk the graph by each kind's rules, keeping the best K per step and stopping at a bounded depth.
4. **Rank.** Rank by relevance, usefulness and recency, one node per fact.
5. **Resolve.** Each picked node gets its live state from its own module: the session running now, the account at 58%.
6. **Attach.** Add the reasoning questions of the kinds that went in.
7. **Pack.** Fit everything into the engine's budget row. Core sections are never cut. Droppable sections give way lowest-priority first. Each fact gets one slot.
8. **Reason.** The model answers from that context. When the answer needs more, it calls a tool: records, the world graph, `about_bot`, the guide, a session's turns. Tool results **join** the context. They never replace it.
9. **Show.** The model's answer is shown as it wrote it (the golden rule). Records come back as linked rows the user can open, with "Show all" for long lists, and "What Bot looked at" lists every item and the matcher that brought it in.

## 2. The world model

The world model is a map, like the one in a person's head. Its nodes are:
- the user's own profile, names, preferences and behaviour;
- apps and profiles, accounts, projects, sessions, tasks and pools;
- topics and turns;
- memories, facts and rules.

Each kind has:
- **rules**: what it links to, how far to walk from it, and when it matters;
- **reasoning questions**: what to ask once it's in context, such as "is this session waiting on the user?" or "does this account run out before the work ends?".

Edges carry properties. Context is built by **traversing** the map, not by dumping tables.

It runs on **gyrus**, our own graph engine on SQLite (ADR-0038):
- pattern matching;
- rule-guided traversal;
- properties on nodes and edges;
- bounded, ranked top-K at every step.

## 3. Graph memory that learns and forgets

- **Tiers: immediate → short → mid → long.** Useful items are promoted, stale ones demoted. Nodes and memories both live in tiers.
- **Dreaming.** While Bot is idle it archives stale items, lowers their relevance, merges duplicates and prunes. The memory stays fast and focused however long it's used.
- **Two sources.**
  - What the user tells Bot ("Remember…").
  - What Bot **observes**: pins, opens, dismissals, reactions and questions. Every interaction updates Bot's picture of the user: their behaviour, their preferences, what they care about.
- **Facts and rules** are learned and stored as nodes, not re-derived each time.
- **Private by design.** Memory stays on the device, can be switched off, and every item can be forgotten. Secrets never enter context.

## 4. Reasoning on every engine

- The model reasons and chooses its tools on **every** engine, Apple's on-device model included. It uses each engine's native tool calling and structured output.
- **Never** let code choose the answer path by keywords, replace the model's reply with a fixed line, or switch the reasoning loop off.
- When answers are weak, improve the loop: instructions, smaller and sharper tools, structured output, better context. Don't fall back to rules, and don't blame the model.
- Bot works like an agent harness:
  - multi-step;
  - sub-agents with fresh context;
  - background jobs that run for minutes and report back;
  - live steps under each answer (ADR-0040).

## 5. Transparent by default

Users and developers can **see** what Bot knows and why:
- **the Bot memory screen**: the world graph, the memory tiers, where each item came from, why it's kept, when it was last used, with edit and forget;
- **what Bot looked at** for each answer: every item, its section, and the match that brought it in;
- **which model** answered, on this Mac or elsewhere.

Bot can explain itself in chat: its memory, what it has learned, how reports are built and when they arrive, and which model is in use.

## 6. Accuracy over tidiness

- Bot never hides data to look consistent with a screen. It **says what things are**. "You haven't made any pools. AI Juggler keeps 82 empty project pools, one per project; they show on Pools once a session joins." is right. "You have 82 pools" is wrong, and so is "you have none".
- Counts and names match what each screen means: listed or hidden, archived or auto-made, and Bot says which.

## 7. How we know it works

- Ask the **maintainer's own questions, word for word**, on the **real running install**, read-only. Read every shown answer by hand. A PASS count is never enough.
- Ask the same question from different screens, so `here` is exercised.
- Every kind: Bot's count and wording match the screen's meaning.
- Latency is measured too: time to the first visible step, and time to the answer.
- Fixtures prove code paths, never quality.

## The never list

- Deterministic code that decides how Bot thinks, before or after the model (the golden rule).
- Code that checks, scores, refuses, sends back, rewrites or swaps the model's answer.
- Keyword or phrase **routing** that decides the answer instead of the model. (Keyword and phrase **retrieval** for context is the core of smart context and stays.)
- A flag, remote switch or "planned" mode that turns reasoning off.
- Tool output replacing the smart-context sections.
- Compaction, or blind carry-over of old context.
- Fixed replies overriding the model.
- Hiding records from Bot to match a screen.
- Secrets or another process's environment in context.

## Where it lives

- [Bot v3](bot-v3.md) (D-200): how this is built now, from the five-angle review of 2026-12-18, in three phases.
- ADR-0037: memory and context.
- ADR-0038: the world model engine (gyrus).
- ADR-0040: the agent harness.
- ADR-0041: the AI broker.
- ADR-0042: reports and observed memory.
- Code:
  - `crates/gyrus/`;
  - `crates/juggler-app/src/features/ai/world/` (assemble, link, maintain, pack);
  - `crates/juggler-app/src/features/ai/context/`;
  - `crates/juggler-app/src/features/bot/`.
