# Bot's per-model adapters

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
- The adapter's examples are a core section of their own (`tuning`) in the `BotStep` rows, its room taken from the smart context's least share (as the instructions' was). Unused, it flows to `<context>` like any core room.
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
| 18, 19, 64 | the remember line and the instructions' remember example | read records, the guide or the world instead of keeping it | `remember` with the user's words | an example: a statement of a name for a record, or of what matters to them, with no question → keep it |
| 35 | last month's plan prices and estimates per account, the user's own billing rule | "the record has no per-client breakdown" | each account's figures, labelled estimates, the billing rule applied | an example: numbers per client or team → each account's figures, an account named for them or billed through by their rule is theirs |
| 79 (long-running) | "AI Juggler keeps no time of change for any account" | named a pool as the account | no account keeps a time of change | an example: asked which record of a kind changed, and the kind keeps no time → say so, never a record of another kind |
| 53 (after its pipeline fix, 0.5.73) | the account's row under the answer, the send-back saying the row opens it | "I cannot directly open" again in the redraft | name the account, its row opens it | an example: asked to open or show a record → name it, its row opens it |
| 29 (Sam, 0.5.73) | "No report has been posted yet" | "I didn't say anything in my last report" | none posted yet, the next can come at 1:00 PM | an example: asked what something said and none was posted → say so and when the next can come |

Rows 29, 51, 53, 72 and 79 (gate fixture) were pipeline faults first (context order, a code fix-up writing sentences, a denied open tidied away before its check, a guide section cut at its first chunk, a right answer refused because our own "keeps no time" line was worded unlike the others) and are fixed in the pipeline, for every engine; the rows in the table are what was left on Apple's model after those fixes.

## Budget

`tuning` is 220 tokens on both `BotStep` rows (Apple's five examples measure about 200), taken from the smart context's least share (4K: 330 → 110; 8K: 630 → 410). The least share is a floor: on a first step `<context>` still takes every token the others leave, and a model with no adapter leaves the 220 to it. `request_shape_tests` measures the adapter's text against its share.
