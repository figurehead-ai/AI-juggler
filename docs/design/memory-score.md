# Memory score: importance and outcome intensity, alongside time (accepted, built in 0.5.7)

> **Working on Bot? Read [How we make Bot better](bot-strategy.md) first (D-203, D-204).** We recognize what the question is about, search memory, the world model, reasoning questions, guidelines and data by meaning and through the graph, and give the model tools that can do the same. The rest is up to the model. No code ever decides, checks, blocks or changes what Bot answers. Where this page says otherwise, that page wins.

Status: **accepted and built in 0.5.7.** The maintainer answered the four questions below on 2026-12-06: store on the node; model-rated with rules as the seed; failures and successes weighed alike by intensity; 0.5.7. What was built, with its thresholds and weights, is recorded in [ADR-0038's 2026-12-07 amendment](../adr/0038-world-model-engine.md). Where the build differs from this proposal (intensity is unsigned with a separate valence; existing nodes keep the kind's rule instead of a written 0.3), the ADR says why.

Part of [Bot's north star](bot-north-star.md) §3: graph memory that learns, ranks and forgets on purpose.

## What Bot ranks by today

Dreaming (`crates/gyrus/src/dream.rs`, ADR-0038 §4) recomputes one number per node:

```
salience = 0.5 × recency + 0.5 × use
recency  = 0.5 ^ (idle days / the kind's half-life)
use      = min(1, ln(1 + uses) / ln 21)
```

Tiers move by use (promotion) and idle time (decay). A User node's salience is floored at the highest of its kind (D-174).

**What's missing:** how much a memory *matters*. "CI on web failed three times running and the release slipped" and "you opened web's README" score alike if both were used once, a day ago. A person keeps the first for months and forgets the second by Friday. So should Bot.

## The research it draws on

- **Generative Agents** (Park et al., 2023) rank memories by recency + importance + relevance. Importance is rated 1–10 by the model when the memory is written, and recency decays exponentially. Importance is what makes their agents' reflections about what mattered rather than what was frequent.
- **Emotional arousal strengthens consolidation** (McGaugh, 2004): strong outcomes, good or bad, are kept longer and recalled more readily. For a work assistant, "intensity" is how big the outcome was: a failed release outweighs a flaky test, and a shipped feature outweighs a tidy-up.
- **The forgetting curve with reinforcement** (Ebbinghaus; MemoryBank, Zhong et al., 2023): each recall strengthens a memory and slows its decay. Bot already does this through `use`.

## Proposal

Two new values per node, both 0..1, with how each was set:

| Value | Means | Set by |
|---|---|---|
| `importance` | How much it matters to the user's work, apart from how it turned out | the kind's rule (below), then the model's judgement while dreaming; the user's own statements are 1 |
| `intensity` | How strong the outcome it records was (signed: `valence` −1 failure … +1 success) | the event that made it: its size, its cost, how often it repeated |

**Salience becomes:**

```
salience  = 0.35 × recency' + 0.25 × use + 0.40 × importance
recency'  = 0.5 ^ (idle days / (half-life × (1 + 2 × intensity)))
```

- **Importance gets the largest share.** It is the signal the current score lacks. Use still counts, so what the user keeps coming back to rises.
- **Intensity stretches the half-life** rather than adding points. A strong outcome isn't *more relevant today*, it *fades slower*: at full intensity a 30-day half-life becomes 90 days. This matches how arousal acts on human memory: it changes retention, not momentary relevance.
- **Failures and successes get the same stretch.** The sign (`valence`) is kept for the questions Bot asks of a node ("what went wrong on web last month?"), not to rank failures above successes. That keeps Bot from turning gloomy, always leading with what broke. (Question 3 asks whether the maintainer wants failures to weigh more.)
- **Dreaming keeps its rules:** promotion by use, decay by idle time, archive, fold and merge, D-174's permanent User nodes. A high-importance node decays one priority step at twice `demote_after_days`.

### Where the values come from

1. **Rules per kind, at write time** (the world model's "rules and reasoning questions per kind"). No model call is needed:
   - *Intensity from the event:* a CI failure is 0.3, with +0.2 for each consecutive repeat (max 0.9). A failed release or lost work is 0.9. A merged PR is 0.4, and a shipped release 0.8. Running out of a subscription's limit mid-task is 0.6. A switch that kept history is 0.2.
   - *Importance from what it's about:* a need (the user is waiting) is 0.7, and anything about money, limits or renewals 0.6. A project the user pinned adds +0.2. A plain open is 0.1.
2. **The model's judgement while dreaming** (idle only, never on a request's clock): for new nodes since the last pass, one small batched call asks the kind's reasoning question, "How much does this matter to the user's work, 1–10, and why in five words?" The answer replaces the rule's importance and is kept with its reason, so the Memory screen can say why.
3. **The user:** what they told Bot is importance 1 (permanent, D-174). A pin raises it, and Forget removes the node.

### What the user sees

- **Memory screen:** each item gains "Matters: high · *failed release, web*" beside "Last used", with the reason in the item's detail.
- **Bot's answers and reports** lead with what mattered: "Since Monday web's CI failed three times running and the 0.4 release slipped; two PRs merged," not the most-opened items.
- Nothing new to set up. Settings › AI › Bot's **Learn from what I do** still turns observed memory off.

### Cost

- **Storage:** two `f32` and one `i8` per node, plus a short reason string on model-rated nodes. One gyrus schema version, with a migration that sets every existing node to importance 0.3 (recomputed on the first dream) and intensity 0.
- **Model:** one batched call per dreaming pass with new nodes, capped (for example 40 nodes per call), on the engine Bot already uses. Never during a turn.
- **Code:** `gyrus` (`NodeEntry`, ops, schema migration, `salience`), the pack's per-kind rules (`pack.rs`), the upkeep writers that set intensity (`features/ai/world/maintain.rs`, learning), the Memory screen, and tests: ranking, half-life stretch, migration, and D-174 floors still holding.

## Questions for the maintainer

1. **Store on the node or in its props?** On the node (proposed) makes it rankable in the index and costs a schema migration. In props avoids the migration, but ranking then has to read props for every candidate, which is slower on large graphs.
2. **Model-rated importance, or rules only?** Rules only costs nothing and is predictable but coarse. Model-rated (proposed) is sharper and explainable, at one idle-time call per pass.
3. **Do failures weigh more than successes?** Proposed: no, both stretch alike and the sign only answers questions. Some assistants weigh failures more so the same mistake isn't repeated.
4. **0.5.7 or 0.5.8?** The design fits 0.5.7's memory work, but the schema change and its tests make it the largest remaining item. It could ship in 0.5.7 behind its migration, or land first in 0.5.8.
