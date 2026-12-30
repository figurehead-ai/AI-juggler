# Bot's per-model adapters

> **Working on Bot? Read [How we make Bot better](bot-strategy.md) first (D-203, D-204).** We recognize what the question is about, search memory, the world model, reasoning questions, guidelines and data by meaning and through the graph, and give the model tools that can do the same. The rest is up to the model. No code ever decides, checks, blocks or changes what Bot answers. Where this page says otherwise, that page wins.

**Status:** 0.5.11, first adapter: Apple's on-device model. Follows Bot v3 §3.10 ("There's no per-engine logic outside the engine adapters") and the progressive model strategy (Bot is smart on any model; a bigger model is an optional upgrade).

## Why

The gate's control runs record the exact request Bot sends and answer it offline with a strong model. When the context held everything and the strong answer is right, the small model's miss is a model gap. A model gap is never accepted as a limit: it is answered for that model, with the wording, few-shot examples and reasoning questions that model needs. Until now there was no place for that. The only per-engine split was the tool protocol (native or JSON) and the budget row (by window).

## The seam

One adapter per supported model, in `crates/juggler-app/src/features/ai/engines/adapters/`. An adapter is data, never logic (the 0.5.11 seam holds the model's examples; see below for its reasoning questions):

| Field | What it holds | Where it goes |
|---|---|---|
| `model_id` | the model's id in the `models` section (`apple-on-device`) | the lookup key |
| `examples` | extra examples, each a condition and what to do, in the shared instructions' own form (no quoted reply a model could copy) | after the shared examples, in the instructions, under "More examples:" |

- `adapters::for_model(id)` returns the adapter, or none. No adapter: the request is exactly what it was, so every other engine's default path is unchanged.
- The engine says which model answers (`AiEngineStatusInfo::model_id`); Bot reads the adapter once per run, beside the tool protocol.
- The adapter's examples are a section of their own (`tuning`) in the `BotStep` rows: a **spare** share, which reserves nothing and is placed after the smart context, in the room it leaves (at most 220 tokens). An adapter never cuts the smart context (0.5.11, after the 0.5.80 gate: as a core share it took 220 tokens from the room the context's lines are chosen in).
- **Reasoning questions per model come next**, when a control run proves one is needed. They will be kind-agnostic templates (`{name}` filled from the nodes that went in), attached through the world model's `Ask` beside each kind's own: a table keyed by kind names outside the registry would break "kinds are data" (Bot memory v2 §4). Like the examples, they only add lines; code never acts on an answer to one. None of the 0.5.72 control runs pointed at a question gap: each miss was a tool not called or a line misread, which examples answer.

## Rules for an adapter's words

- Conditions in words, never a quoted reply.
- No phrase from the gate's fixtures. Each example is written on other wording than the bank's, and tested on wording the gate doesn't use.
- Curated: one to two models per tier (Apple's on-device; the recommended local model; the opt-in cloud engine). A new model gets an adapter only when a control run proves a gap on it.
- Every example names the gate row and the control run that proved the gap, in a code comment.

## Apple's on-device adapter (first)

From the gate's 0.5.70 run and the control runs of 0.5.72 (each request recorded with `AIJ_BANK_REQUESTS` and answered offline):

| Rows | Context held | Apple's model did | Strong offline answer | Adapter answer |
|---|---|---|---|---|
| 18, 19, 64 | the remember line and the instructions' remember example | read records, the guide or the world instead of keeping it | `remember` with the user's words | (0.5.11: dropped; rows 18, 19 and 64 failed with it and without in the targeted runs) |
| 35 | last month's plan prices and estimates per account, the user's own billing rule | "the record has no per-client breakdown" | each account's figures, labelled estimates, the billing rule applied | (0.5.11: dropped after the 0.5.80 gate; it led to invented per-client figures and gained no row) |
| 79 (long-running) | "AI Juggler keeps no time of change for any account" | named a pool as the account | no account keeps a time of change | (0.5.11: dropped after the 0.5.90 gate; row 79 on the gate's fixture passed without it, on the long-running fixture failed with it, and it turned rows 69 and V6 from passing to failing) |
| 53 (after its pipeline fix, 0.5.73) | the account's row under the answer, the send-back saying the row opens it | "I cannot directly open" again in the redraft | name the account, its row opens it | an example: asked to open or show a record → name it, its row opens its page on a click, not open until then (0.5.11: row 52 passed with it, failed without) |
| 29 (Sam, 0.5.73) | "No report has been posted yet" | "I didn't say anything in my last report" | none posted yet, the next can come at 1:00 PM | (0.5.11: dropped; the same false claim came with it and without) |

Rows 29, 51, 53, 72 and 79 (gate fixture) were pipeline faults first (context order, a code fix-up writing sentences, a denied open tidied away before its check, a guide section cut at its first chunk, a right answer refused because our own "keeps no time" line was worded unlike the others) and are fixed in the pipeline, for every engine; the rows in the table are what was left on Apple's model after those fixes.

## Budget

`tuning` is a spare share of 220 tokens on both `BotStep` rows (Apple's one example measures about 40 since the 0.5.90 gate): it reserves nothing, so the smart context is chosen in the same room as with no adapter (on the 4K row 1,330 tokens, as in 0.5.70), and the examples take what the smart context leaves, after it. On a first step that is nearly always all of them (the thread's room is empty); on a later step with a long result they may give way, never the context. `request_shape_tests` measures the adapter's text against its share.

0.5.80 (the gate on #311): as a core share it cut the room the smart context's lines are chosen in from 1,330 to 1,110 tokens on the 4K row. The recorded first requests (`AIJ_BANK_REQUESTS` with `AIJ_BANK_NO_MODEL=1`, 0.5.70 against 0.5.80) showed the lost rows' contexts held the same facts in both; what changed was the instructions: the adapter's examples and two shared ones. The per-client example (must 35) led to per-client figures nobody recorded (priya, long-running fixture) and gained no row, so it is gone; the open example now says the row opens the page on a click, after "The account is open now" with nothing opened.

## Keeping an example (0.5.11)

An example stays only while a targeted gate run (the rows it was written for, scored blind) shows its row passing with the adapter and failing without, and no new false claim. 0.5.11's runs, on the 25 rows the 0.5.80 gate lost, gained or claimed falsely on: with the trimmed adapter (4 examples) 8 rows passed and 8 cases claimed falsely; with no adapter 7 rows and 10 cases. Rows 52 and 79 passed only with their examples; rows 18, 19, 29 and 64 failed either way, so the remember and none-posted examples went. One scorer per run: a row's single flip is a hint, not proof, and the next full gate is the check.

0.5.90 (the gate on #311, then the maintainer-approved row-loss repeat test): rows 52, 69 and V6 passed 4 of 4 on 0.5.70 and failed 4 of 4 on the branch. Their requests (recorded with `AIJ_BANK_REQUESTS` on both sides, then replayed on Apple's helper one change at a time) held the same prompt for 69 and V6 on both sides: only the instructions differed. Without the change-time example (must 79) row 69 (Maya) and V6 passed, and kept passing under each small change of the shared examples (5 of 5 each, against 3 of 7 and 5 of 7 with it); row 79 on the gate's fixture passed without it (7 of 7), and on the long-running fixture failed with it. It went. The open example stays; row 52's misses come from its context (below each answer the three "Open its page" lines, one per kind, read as three things to say), which no example wording tried in the replays moved.

