# Bot memory v2: the research behind it (2026-12-14)

These notes back `docs/design/bot-memory-v2.md`. Two research passes produced them: cognitive science with knowledge representation, and agent-memory systems with their benchmarks.
- **Verified:** claims marked *(verified)* were read at the source during research.
- **Unmarked:** the rest are well-established references, cited from their canonical publications.
- **Unverified:** claims marked *(unverified)* need checking before anything quotes them.

## Cognitive science

- **Episodic vs. semantic memory.** Tulving (1972, *Organization of Memory*). Squire splits declarative memory (episodic, semantic) from nondeclarative memory (procedural, priming).
- **Autobiographical memory.** Conway & Pleydell-Pearce (2000), *Psychological Review* 107(2). Lifetime periods → **general events** (repeated or extended) → event-specific knowledge. This is the precedent for one memory with a count, linked to dated events.
- **Prospective memory.** Einstein & McDaniel. Time-based and event-based intentions. An intention ends by being done or by expiring; it doesn't fade.
- **Working memory.** Baddeley & Hitch (1974); Baddeley (2000), the episodic buffer. It is the per-call context, not a store.
- **Complementary Learning Systems.** McClelland, McNaughton & O'Reilly (1995), *Psychological Review* 102(3); Kumaran, Hassabis & McClelland (2016). Fast episodic storage, slow semantic extraction, and replay during rest. This is the model for dreaming. Consolidation derives, it doesn't rewrite.
- **Forgetting.** Ebbinghaus. Anderson & Schooler (1991): availability tracks the environment's odds of need, by recency and frequency. ACT-R base-level activation formalises this.
- **Reconsolidation.** Nader, Schafe & LeDoux (2000), *Nature*. Recall and revision are the same write path.
- **Spacing effect.** Cepeda et al. (2006). Count distinct days, not a burst.

## Knowledge representation

- **Event semantics.** Davidson (1967), "The Logical Form of Action Sentences". Parsons (1990), neo-Davidsonian roles. Overview: https://plato.stanford.edu/entries/events/. FrameNet (https://framenet.icsi.berkeley.edu) defines event types as role lists.
- **Statements with qualifiers and ranks.**
  - Wikidata data model: https://www.mediawiki.org/wiki/Wikibase/DataModel.
  - Ranks *(verified)*: https://www.wikidata.org/wiki/Help:Ranking. Deprecated values are kept, not deleted.
  - W3C n-ary relations: https://www.w3.org/TR/swbp-n-aryRelations/.
  - RDF-star: https://www.w3.org/2021/12/rdf-star.html.
- **Time.**
  - Event calculus, Kowalski & Sergot (1986): events initiate and terminate fluents.
  - Bitemporal modelling, Snodgrass (valid time and transaction time).
- **Provenance.** W3C PROV-O *(verified)*: https://www.w3.org/TR/prov-o/. Entity, Activity, Agent; wasDerivedFrom, wasGeneratedBy, wasAttributedTo.
- **Upper ontologies.**
  - BFO (ISO/IEC 21838-2): continuant vs. occurrent; qualities inhere in bearers.
  - DOLCE (Masolo et al. 2003, WonderWeb D18): endurant, perdurant, quality, abstract.
  - UFO (Guizzardi 2005): adds relators and modes.
  - All three agree on things vs. happenings, and that qualities depend on a bearer.
- **Entity resolution.** Fellegi & Sunter (1969); Christen, *Data Matching* (2012). Merge deterministically on strong keys only. A name match is a candidate. Wrong merges cost more than duplicates.
- **Fact canonicalisation.** Normalised (subject, predicate, object, qualifiers) keys. CESI (Vashishth et al. 2018) covers open-IE paraphrase clustering.

## Agent memory systems (2023–2026)

- **Zep / Graphiti.** https://arxiv.org/abs/2501.13956.
  - An episode tier, an entity/fact tier and a community tier.
  - Bitemporal edges: `t_valid/t_invalid` plus created/expired.
  - Entity resolution by embedding and full-text candidates, then an LLM picks an **existing** UUID.
  - Contradictions invalidate; nothing is deleted.
  - Reported on LongMemEval with gpt-4o: temporal 45.1→62.4, multi-session 44.3→57.9; context about 115k→1.6k tokens.
- **Mem0 / Mem0g.** https://arxiv.org/abs/2504.19413.
  - Extract, retrieve the top 10 neighbours, then one LLM picks ADD/UPDATE/DELETE/NOOP.
  - The graph variant marks outdated relations invalid.
  - LoCoMo J scores (vendor-run): Mem0 66.9, Mem0g 68.4, Zep 66.0, LangMem 58.1, A-Mem 48.4; full context 72.9.
- **MemGPT / Letta.** https://arxiv.org/abs/2310.08560. Virtual context management. The core/recall/archival split *(unverified here)*.
- **Sleep-time compute.** https://arxiv.org/abs/2504.13171. Inference done offline before queries. About 5× less test-time compute at equal accuracy on their tasks.
- **A-MEM.** https://arxiv.org/abs/2502.12110. Zettelkasten notes that evolve. Flexible, but no merge or count semantics.
- **Generative Agents.** https://arxiv.org/abs/2304.03442.
  - Importance rated 1–10.
  - Retrieval by recency + importance + relevance.
  - Reflection with citations, triggered when summed importance passes 150.
  - Ablation shows reflection helps (TrueSkill 29.89 vs. 26.88 without).
- **HippoRAG 2.** https://arxiv.org/abs/2502.14802. Personalized PageRank over a knowledge graph for multi-hop recall.
- **LangMem.** https://langchain-ai.github.io/langmem/concepts/conceptual_guide/.
  - Semantic, episodic and procedural memory.
  - Profile vs. collection.
  - Background formation after inactivity.
- **Cognee.** https://arxiv.org/abs/2505.24478. Content hashes, normalised-name entity identity, closed label schemas.
- **GraphRAG.** https://arxiv.org/abs/2404.16130. Community summaries for "what's going on overall" questions.
- **Survey.** Du, "Memory for Autonomous LLM Agents": https://arxiv.org/html/2603.07670.
  - A write-path filter, normalise and dedup.
  - Consolidation is fragile; use a probationary buffer.
  - Forgetting is rarely evaluated.
  - Reflections can self-reinforce; prefer observed over inferred.

## Evaluation

- **LoCoMo.** https://arxiv.org/abs/2402.17753.
- **LongMemEval.** https://arxiv.org/abs/2410.10813. Extraction, multi-session reasoning, temporal reasoning, knowledge updates, abstention.
- **MemoryAgentBench.** https://arxiv.org/abs/2507.05257. Accurate retrieval, test-time learning, long-range understanding, selective forgetting.
- **What none of them measure:** meaningless rows, merge correctness, count correctness. `bot-memory-v2.md` §11 adds our own gates for these.

## What this design takes from it

- **Episodes stay separate from facts.** Consolidation derives facts from episodes and never rewrites the episodes.
- **Things, happenings and qualities are separate.** A quality always needs a bearer.
- **Merge on strong keys only.** For anything fuzzy, the model picks from existing ids.
- **Facts close their validity; they are never deleted.** Keep valid time and the time learned.
- **Provenance on everything.** Reflections stay on probation until something corroborates them.
- **Code does keys, counts, time and validation.** Small models only make narrow, schema-bound choices.
- **Types are data.**
