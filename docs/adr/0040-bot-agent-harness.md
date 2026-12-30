# ADR-0040: Bot as an agent harness: a tool loop over typed read-only tools, references instead of pasted text, sub-agents and background jobs

> **Working on Bot? Read [How we make Bot better](../design/bot-strategy.md) first (D-203, D-204).** We recognize what the question is about, search memory, the world model, reasoning questions, guidelines and data by meaning and through the graph, and give the model tools that can do the same. The rest is up to the model. No code ever decides, checks, blocks or changes what Bot answers. Where this page says otherwise, that page wins.

**Status:** Accepted (2026-11-30, the maintainer through the coordinating session: D-162, direction and storage). Builds on [ADR-0041](./0041-ai-broker.md), which is built first.
**Date:** 2026-11-30
**Deciders:** the maintainer (the direction; the `bot_jobs` and `bot_job_steps` tables); Opus (design)
**Serves:**
- [D-162](../review/decision-log.md) (the ruling, binding scope); D-160 (on-device names, never secrets; the facts of now); D-37 (no other process's environment); D-14 (secrets hidden); D-144 (Bot is AI and conversation only); D-148 (the general answer);
- [ADR-0041](./0041-ai-broker.md) (every model step goes through the broker);
- [ADR-0034](./0034-ai-jobs-router.md) (the router; §6's look-up tools, rows and refs; §7's guard and check), **amended** in §2, §3 and §9 below;
- [ADR-0037](./0037-memory-and-context.md) (the store, the write gate, §5's assembler, §5.4's ledger, §6's receipts, §7's log), **extended**;
- [ADR-0038](./0038-world-model-engine.md) (gyrus: the world query);
- [ADR-0039](./0039-one-scheduler.md) (background jobs run as schedules);
- [ADR-0019](./0019-extension-architecture.md) and the architecture standard (one registry, contributed by the modules that own the data).

## Context

**Why (D-162).** "Ask Bot" on a feed item pasted the item's words into the question box (`ui/src/components/HomeFeedGestures.tsx`: `startDraft("About this post: “…”")`), and Bot's code reader made keywords of the whole sentence: "Nothing matches 'post turns jive cli replied …'", checked against 0 records. The maintainer asked for a reference Bot can expand to get the data it needs, multi-turn work with tool loops and sub-sessions that can work for 30 minutes and come back, built the way the Claude Code harness works.

**How Bot answers today** (`features/bot/`, about 20,000 lines with tests):

1. `question::read` reads the question by code (English and German word lists: states, kinds, a time, the subject's words, what AI Juggler doesn't record).
2. `world::gather` reads AI Juggler's read models once into a `World` (sessions, outside sessions, tasks with pools, Accounts with their windows); agent-written names pass `guard::guard_name`.
3. `lookup::look_up` matches the reading against the world: at most 8 rows (`SHOWN`), with tallies, or "I don't know" with the nearest screen.
4. `answer::answer` routes: **general** (D-148, no records: `general.rs`), **grounded** (the rows framed as quoted data, `written::request_with`, guided output of sentences with record numbers), **usage** (D-160: code decides, the model says it, `usage.rs`), **which model**. "Remember …" stays code (`memory.rs`).
5. The draft is checked before it is shown: `written::decide` → `check::check_with` (fail-closed vocabulary: every word is grammar, a field word, a cited record's name, the question's, or a number a cited record holds), `claims.rs` (outcomes the records never hold), `clause.rs`, `environment::check` (D-160's facts), `usage::check`, `check::echoes` (the guard's removed sentences). A failed draft is retried once sampled (D-149), then the ladder: "I couldn't write an answer I could check" with what it checked.
6. The turn is kept in `chat_turns` (V54): the question (secrets masked), the outcome, the shown text, `cites` (row ids with their state then), `entities` (the scope chip).

**What this gives and what it can't do.** It never invents a record, and the check is strong. But the model never chooses what to read: code reads the question, so a question the word lists don't parse (a pasted post, "summarize what my Claude sessions did today") finds nothing, and a question that needs two reads in sequence can't be answered at all.

**What already points this way:**
- ADR-0034 §6.2 to §6.3 designed six typed read tools, a step loop and the helper's `tool_call` and `tool_result` lines. Not built: `answer.rs` says "the Apple helper's guided output has no tool calls Bot can check, so code runs the look-up". The Apple engine's card already says `tools: true` (`engines/apple.rs`), meaning "guided steps".
- D-160's in-flight work exposes each fact source as a plain typed function (`docs/design/bot-context.md`, "The functions behind the facts"): `environment::clock_env`, `environment::machine_status`, `usage::account_usage`, with their checks.
- ADR-0038 §5 rebuilds the context per request; nothing is compacted.
- ADR-0041 gives every model call a lane and a ticket, so a long agent can't block a question.

**The engines' facts that size this design:**
- Apple's model: a 4,096-token window on macOS 26, 8,192 on 27 (the helper's `context_size`); 0.8 to 1.2 s a warm generation on the reference Mac (AJ-E3829's 0.5.4 report).
- Apple's Foundation Models `Tool` protocol: a tool has a `name`, a `description`, `parameters` as a `GenerationSchema`, `Arguments: ConvertibleFromGeneratedContent` and `call(arguments:) async throws -> Output` where `Output: PromptRepresentable`; the framework runs the calls and feeds the output back to the model, and may run independent calls concurrently. `GeneratedContent` itself conforms to `ConvertibleFromGeneratedContent` and `PromptRepresentable`, so a tool can take a schema built at run time (`DynamicGenerationSchema`, which the helper already uses because the Command Line Tools ship no `@Generable` macro).
- The local helper (`juggler-local-ai-protocol`): one request at a time, an optional `Guide` (a GBNF grammar or a JSON schema the sampler is held to).
- Claude Code's sub-agents (the model D-162 names): each runs in its own context window with its own prompt and tool access, receives only the delegation message, and returns only its result; several may run at once.

## Decision

### 1. One agent loop: the model plans, calls tools, reads and answers

`features/bot/agent/` owns the loop. **A run** is one agent working toward one goal:

| Run kind | Started by | Lane of its steps (ADR-0041 §3) | Budget (§2.2) |
|---|---|---|---|
| `turn` | the user's question in Bot | first step 1, the rest 2 | foreground |
| `sub` | a `delegate` call in another run (§5) | 2 (4 inside a background job) | sub-agent |
| `background` | the user's Start on a confirm card (§6) | 4 | background |

The keyword router stops being the answering path: `question::read` and `look_up` stay only for the fallback of §8, for ⌘K Search (`lookup::find_records`, D-144) and as the implementation inside `search_records` (§3.4). The fast path is §12.

### 2. The loop's contract

#### 2.1 Steps

A run is a sequence of steps, each persisted as it ends (§6.1):

| Step | What it is | Who writes it |
|---|---|---|
| `model` | one generation through the broker; ends in one to three tool calls, or is malformed | the model (its calls), code (the outcome) |
| `tool` | one tool call: validated arguments, the result's refs, count and code-written summary, its time | code |
| `sub` | a sub-agent started and its returned summary (§5) | code, with the sub-agent's checked summary |
| `note` | a scratchpad entry (§2.5) | the model, through the `note` tool |
| `answer` | the final draft and the check's verdict (§2.6) | the model, checked by code |
| `wait` | a background job paused (the Mac busy, a lane paused) | code |
| `stop` | the user's Stop, a budget, a failure | code |

**Every model step ends in tool calls.** Three control tools make that uniform for both protocols (§4): `note` (write the scratchpad), `delegate` (start a sub-agent) and `answer` (the final answer; ends the run). A model step may make at most `PARALLEL_CALLS` (3) calls; read tools among them run concurrently on the run's thread pool, `answer` must be the only call of its step.

**One step per broker request** (ADR-0041 §2): the loop submits a step, waits on its ticket, runs the tools in the app, and submits the next. So a question in lane 1 runs between any agent's steps, and tools never run inside the broker.

#### 2.2 Budgets and their defaults

| Budget | Foreground `turn` | `sub` | `background` |
|---|---|---|---|
| Model steps | 8 | 6 | 200 |
| Tool calls (a `heavy` tool counts 2, §3.1) | 12 | 8 | 400 |
| Sub-agents | 3, at most 2 running at once | none (depth 1) | 20, at most 2 at once |
| Wall time | 45 s | 60 s | 2 h, in slices (§6.3) |
| Tokens, input and output over all steps (the engine's count, else the 3.5-characters estimate, ADR-0037 §5.5) | 24,000 on a 4,096 window; 40,000 on 8,192 | 12,000; 20,000 | 400,000 |
| Errors (bad arguments, unknown refs, refused calls) | 4 | 3 | 20 |

- Budgets are compiled data in `features/bot/agent/budget.rs`, versioned with the prompt (a change re-runs the real-model gate, ADR-0034 §3.2's rule). A build-time test checks each row against its window.
- The first step's wait in the broker isn't counted against wall time; generation and tools are.
- With 1 s a generation, the foreground row allows about 8 to 15 s of work, inside ADR-0034 §7.4's latency bar for one to two look-ups and well beyond it for harder questions, which show their live step list (§10).

#### 2.3 Stop conditions

A run ends, in this order of precedence:
1. **Stop** (the user's, the panel closing, Bot switched off): the running generation is cancelled through its ticket (ADR-0041 §4), no tool starts after it, and the turn keeps only its question, marked Stopped, with the records already read listed under "What I checked" (code-listed, no model text).
2. **`answer` passed the check** (§2.6): done.
3. **A budget is reached:** one last model step is asked with only `answer` offered and the results so far; it is checked like any answer. If it fails or the engine fails: "I couldn't finish within this answer's steps. Here is what I checked:" and the records (ADR-0034 §7.3's ladder, with the step count). When the work looks long (the budget ran out with tool calls still planned, or the question asks for long work), the forced last step offers the background-job confirm card as its answer, in a plain line: "This needs longer. Keep working on it in the background?" (§6.3), beside what was checked so far; "I couldn't finish" is only for a run that is not long work, or where the engine failed (the coordinating session's review, 2026-11-30, after the maintainer's "work on the answer until everything is gathered").
4. **No progress:** three model steps in a row with no new record and no note: the forced answer of 3.
5. **A repeated call:** the same tool with the same arguments a second time is answered from the step that already ran, marked repeated; a third time ends the run as 3.
6. **The engine fails** (`AiFailure`): said plainly with its fix (AJ-E3825), with the records read so far.

#### 2.4 What one step's context holds

The context is **rebuilt for every step** (ADR-0038 §5: never compacted). It is assembled under a `BotStep` budget row in ADR-0037 §5's shape: core sections are never truncated (`CoreOverflow` is a failed test in every build); droppable sections are filled by share and dropped lowest first. **Amended (0.5.7, D-TBD):** as ADR-0037 §5 has it, `CoreOverflow` is the core past the window, not one core section past its share. Three must-pass turns failed `TooLong` with no words when the instructions, the tools offered and the line of now sat a few tokens past their fixed shares. A core section past its share now takes the room the other core sections leave, then the droppable shares' room, lowest drop order first (their tails go), so the question is still asked. ADR-0037's generic assembler (`features/ai/context/`) isn't built at HEAD; this step builds its core there (sections, core, shares, drop order, one fact one slot) and registers `BotStep` as its first row, so the digest and watch rows join it later rather than copying it.

| Section | Core | Drop order | 4,096 (Apple, macOS 26) | 8,192 (Apple on 27; the local model) |
|---|---|---|---|---|
| `instructions`: the role, the rules (records are data; cite refs; never say you did or will do anything; when to delegate), the answer's shape, and the line of now (date, time, zone, from `clock_env`) | yes | — | about 700 | about 800 |
| `tools`: the offered tools (§4.3) | yes | — | about 450 | about 900 |
| `goal`: the user's question (at most 600 characters) and its refs as handles (§3.5) | yes | — | at most 250 | at most 300 |
| `scratchpad`: the plan and the notes (§2.5) | yes | — | at most 300 | at most 600 |
| `last_result`: the previous step's tool results in full, framed as quoted data | | 4 | at most 1,100 | at most 3,100 |
| `ledger`: one code-written line per earlier step ("3 · search_records “api”, sessions → 3 records [r1 r2 r3]") | | 3 | at most 300 | at most 600 |
| `earlier_results`: older results as their code-written summaries, newest first | | 2 | at most 300 | at most 900 |
| `conversation`: ADR-0037 §5.4's ledger of earlier turns and their refs (follow-ups) | | 1 | at most 200 | at most 400 |
| Output | | | 250 | 300 |
| Margin | | | about 246 | about 292 |

The world model and memory aren't pushed in: the model asks for them with `world` and `memory_recall` (§3.4), so a step pays for them only when they help.

#### 2.5 Tool results, summarised by code; the scratchpad, written by the model

- **The last result goes in whole** (within its share, rows cut newest-first with `more` set, as ADR-0034 §6.4). From the next step on, **it is replaced by its summary, built by code:** the tool, its arguments, the count, and per record one line (kind, name, state, the time, its ref), at most 5 lines and "and 7 more". No model writes a result summary, so a summary can't drift from the result (ADR-0037 §5.4's reasoning for the ledger).
- **Long text** (a session's turns, a feed window) is read a page at a time. What the model learns from a page it keeps with **`note {text, refs}`**: at most 200 characters, tagged with the refs it came from. The scratchpad holds the plan (the first `note` of a run may be a plan of at most 3 items) and the notes, newest kept within its share, older ones folded into one counted line.
- **Notes are working memory, never evidence.** The answer check (§2.6) reads the cited records and the tool results themselves, never the notes; a wrong note can steer the next read but can't become a shown fact. Notes are model text: they pass the D-14 secret pass and the guard, and are kept only while the run lives (§6.1).

#### 2.6 The final answer: checked by the existing guard, cited

`answer {sentences: [{text, refs}], about_their_work}` is the shape `written::shape` already has, plus `about_their_work` from `general::shape`.

- **Refs** are the handles the run issued (§3.5): a ref not issued in this run fails the check (ADR-0034 §7.2 step 1).
- **With refs:** `written::decide_with` over the rows those refs name, as the tools returned them, with the run's removed sentences for the echo check; then `environment::check` (D-160's facts) and, for a sentence resting on `account_usage`, `usage::check` against that tool's verdict.
- **Without refs:** the general route's checks (`general::guard`: no record named, counted or given a state; `names_itself` for "which model"). A general reply that claims work facts is refused and the loop is told so once ("cite the records, or read them first"), then the ladder.
- **One retry** of the answer step, sampled (D-149), with the check's reason; then the ladder of §2.3.
- **Citations** come from the refs, as links from each row's `Cite` (ADR-0034 §6.5): the model can't invent a link.
- **"Checked against N records"** is the number of distinct records the run's tools returned (sub-agents' included), counted by code from the steps; the step list (§10) shows which.

### 3. Typed tools: one registry, read-only by default

**The seam for 0.6's acts (D-165).** This registry is where 0.6's action registry plugs in: the one declaration of every user-facing action, shared by the UI and Bot (typed arguments, the target by id, a risk class, its confirm-card words, its undo), from which Bot's act tools are generated. 0.5.4 ships `Access::Read` and `Access::Draft` only; 0.6 adds an act access behind D-164's modes and hard floor, and the action registry registers its tools here, so 0.6 extends this trait and registry rather than rewriting the harness. Nothing in 0.5.4 depends on it.

#### 3.1 The trait

`features/ai/tools/` (where ADR-0034 §6.2 placed it) holds the trait and the registry. The modules that own the data contribute their tools (ADR-0019), each calling its module's read service, never a storage table.

```rust
pub struct ToolSpec {
    pub name: &'static str,                 // snake_case, unique in the registry
    pub summary: &'static str,              // one line for the model: when to use it
    pub args: fn() -> Shape,                // the helpers' small schema form (engine.rs `Shape`)
    pub access: Access,                     // Read | Draft (no Write variant exists)
    pub cost: Cost,                         // Cheap | Heavy (counts 2 against the tool budget)
    pub timeout: Duration,                  // 200 ms by default (ADR-0034 §4.3); 1 s for Heavy
    pub engines: EngineReach,               // Any | OnDeviceOnly (§9)
    pub result_tokens: u32,                 // a typical result's size, for offering under a small window
}

pub trait TypedTool: Send + Sync + 'static {
    type Args: DeserializeOwned;            // #[serde(deny_unknown_fields)]
    fn spec(&self) -> &ToolSpec;
    fn run(&self, args: Self::Args, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError>;
}

pub trait AgentTool: Send + Sync {          // blanket-implemented for every TypedTool
    fn spec(&self) -> &ToolSpec;
    fn call(&self, args: &serde_json::Value, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError>;
}

pub struct ToolOutput {
    pub rows: Vec<Row>,                     // ADR-0034 §6.2's Row: cite, title, state, level, time, facts, agent_words
    pub total: u32, pub more: bool,
    pub quoted: Vec<Quoted>,                // longer text (a turn's words): cleaned, guarded, untrusted, framed
    pub verdict: Option<serde_json::Value>, // a code-made verdict a check reads (account_usage's)
    pub line: StepLine,                     // the step list's words: a key and its arguments, never model text
    pub draft: Option<ConfirmDraft>,        // Draft tools only (§3.3)
}

pub enum ToolError {
    UnknownTool, BadArgs { field: String, why: &'static str }, UnknownRef(String),
    NotOffered, TimedOut, Refused(&'static str), Failed(&'static str),
}
```

- **Typed arguments, one schema source:** the `Shape` is written once in Rust and given to each engine in its own form (§4): a `GenerationSchema` for Apple's `Tool`, a grammar or JSON schema for the local helper. A test fails when the Swift side's decoded arguments and the Rust `Args` disagree for any tool (ADR-0034 §6.3's rule).
- **`ToolCx`** holds the `Reads` struct of read-only service traits (ADR-0034 §6.2: no method that writes, sends, switches, stops or approves), the run's ref table (§3.5), the engine's reach (on-device or not), the Last messages setting, `Stop`, and the clock. It can't reach `AppState`, the command layer or the storage writer.
- **Read-only three times over,** as ADR-0034 §6.2: by type (`Reads`), by lint (`features/ai/tools/` and `features/bot/agent/` import only an allowlist of read paths), and by the database (`query_only` per hold). The test `every_agent_tool_leaves_the_database_byte_identical` runs every Read tool over the fixture.

#### 3.2 The registry

`ToolRegistry` is built at start from every module's contribution, in one place (`features/ai/tools/mod.rs`, `register_all`), like the engines' registry and the scheduler's handlers: a new tool is one `TypedTool` in its owning module and one line there. Names are unique (a duplicate fails start-up in debug and a test). The registry's type holds `Access::Read` and `Access::Draft` tools only; ADR-0034 §8's `ActTool` stays a separate registry, not built.

#### 3.3 Writes only through the existing confirm cards

A `Draft` tool writes nothing. It returns a `ConfirmDraft` that the window shows as the existing confirm card (`BotConfirmParts.tsx`, `BotWatchConfirm.tsx`, `BotReminderDraft.tsx`); only the user's click runs the existing command (the Watches commands, the reminder's schedule, the memory write gate). At most one draft per run.

| Draft tool | Card | Checked by code before it is shown |
|---|---|---|
| `draft_watch {target: ref, condition}` | the Watches confirm card | the target is an issued ref; the condition is in the catalogue for that App (`watches::draft::prefill`) |
| `draft_reminder {when_words, about?: ref, what?}` | the reminder draft | the time is read by code from the user's own words (`schedule::remind_draft`), never from the model's |
| `remember {text, about?: ref}` | "Remember this?" | the text is a verbatim span of the user's messages in this topic (ADR-0037 §9's rule); the write gate then runs as for "Remember …" |
| `start_background_job {why}` | "Work on this in the background?" (§6.1) | the job's goal is the user's question, never model text |

A draft whose arguments trace only to agent-written text (a quoted turn, a feed excerpt) is refused: drafts come from the user's words and issued refs.

#### 3.4 The tools

| Tool | Access, cost | Arguments | Reads (the existing code it wraps) |
|---|---|---|---|
| `search_records` | Read, Cheap | `query`, `kinds?` (session, task, account, project, pool, app, feed_item), `state?`, `since?`, `until?`, `limit ≤ 8` | `world::gather` and `lookup::find_records`, with the query's words matched by the same rules (D-144: one look-up, never a copy) |
| `get_record` | Read, Cheap | `ref` | the owning module's read model for one record: its facts, its state now, its links (project, App, Account, pool) as refs |
| `feed_item` | Read, Cheap | `ref` (a feed item) | `feed::items` by id (`n:`, `l:`, `w:`, `t:`, `m:`): its kind, time, the line, the facts, the records it is about as refs, and the agent's excerpt (quoted, only while Last messages is on) |
| `history` | Read, Heavy | `window` (`last_hour`, `today`, `yesterday`, or `since`/`until`), `about?: ref`, `kinds?`, `page?` | the feed's sources for that window, counted by kind and state, at most 8 items a page |
| `session_turns` | Read, Heavy, on-device only | `ref` (a session), `range` (`last ≤ 20` turns, or `from` and `count ≤ 20`, or a time window), `include?` (user, agent, tools) | the conversation feed's own line reader and redaction (ADR-0024, D-14), read when asked and kept nowhere (D-37), as find-in-conversation does; with Last messages off, the structure only (times, tools used, files, counts), no words |
| `tasks` | Read, Cheap | `pool?`, `state?`, `text?`, `limit ≤ 8` | the tasks service |
| `pools` | Read, Cheap | `pool?` | the pools service |
| `account_usage` | Read, Cheap | `account?: ref`, `ask?` (out, near, resets, most_room) | D-160's `usage::account_usage`: the rows and the code-made verdict, which `usage::check` reads |
| `machine_status` | Read, Cheap | — | D-160's `environment::machine_status` |
| `clock_env` | Read, Cheap | — | D-160's `environment::clock_env` |
| `world` | Read, Cheap, on-device only | `query?`, `about?: ref` | gyrus `seed`, `expand`, `rank` (ADR-0038 §3), entity nodes resolved live (`ai::world::resolve`), each with its reasoning questions as facts |
| `memory_recall` | Read, Cheap | `query?`, `about?: ref` | ADR-0037 §4's retriever: current records only, untrusted ones never |
| `draft_watch`, `draft_reminder`, `remember`, `start_background_job` | Draft | §3.3 | §3.3 |
| `note`, `delegate`, `answer` | control | §2.5, §5, §2.6 | — |

D-160's checks stay attached to their facts: a sentence stating a time, a memory size or a usage figure is checked by `environment::check` and `usage::check` against what `clock_env`, `machine_status` and `account_usage` returned in this run.

#### 3.5 Refs inside a run, and unknown tools or bad arguments

- **The run's ref table:** every record the run may name has a handle the app issued: the question's chips (`@1`, `@2`) and every row a tool returned (`r1`, `r2`, …, stable for the whole run, sub-agents' imported). The model sees handles, never raw ids or paths. A tool given an id that isn't in the table gets `UnknownRef`: the model can't probe records it wasn't shown.
- **An unknown tool** can't be produced by either protocol (Apple's framework offers only the given tools; the JSON grammar's `name` is an enum of the offered ones), and is still refused by name as `UnknownTool`.
- **Bad arguments** are validated against the `Args` type (unknown fields refused, ranges checked) before `run`. The model gets a short structured error as the call's result ("bad_args: `count` must be at most 20") and may correct it; it counts against the error budget. Two failures of one tool in a row take that tool out of the offer for the rest of the run.
- **A tool past its timeout** is `TimedOut`, said to the model as such; the run goes on.

### 4. How each engine is offered tools

#### 4.1 The engine seam

`engine::Request` gains `tools: Option<ToolOffer>`; `Draft` gains `calls: Vec<ToolCallDraft { name, arguments }>`; `Finish` gains `Calls`. `ToolOffer` holds the offered tools' names, summaries and shapes, and the protocol (`Native` or `Json`). An engine that doesn't take native tools gets the JSON protocol; nothing else about it changes.

#### 4.2 The protocols

- **Apple's model, native:** the helper's protocol goes to 3. A `respond` may carry `tools`; the helper builds one `Tool` per offered tool, with `GeneratedContent` arguments and `parameters` from `DynamicGenerationSchema`. Each tool's `call` records the call and throws a step-end marker: the framework's own tool selection and argument decoding are used, and **the step ends at the call** (the session's own loop is cut there). The helper answers `{"id", "calls": [{name, arguments}], "finish": "calls"}`, with every call recorded before the marker surfaced (the framework may call several concurrently). The app runs the tools and the next step is a new request with a rebuilt context (§2.4). Why cut the loop: a call held open inside the helper would hold the broker's one generation slot while the tools (and any sub-agent) run, and would keep the whole growing transcript in a 4,096-token window. The helper keeps its rules: no files, no network, no other process; it never runs a tool itself.
- **The local helper, native where the model's template has tools:** its protocol gains `tools`; the helper renders them through the model's own chat template when the GGUF declares tool calling, and holds the sampler to a grammar built from the shapes so the call always parses; it answers `calls` the same way. A model whose template has no tool calling gets the JSON protocol.
- **The JSON protocol, for every engine with guided output:** the step's output shape is one object: `{"calls": [ {"name": <enum of offered tools>, "arguments": <that tool's shape>} ]}`, one to `PARALLEL_CALLS` items. Apple's helper takes it as guided output (protocol 2, unchanged), the local helper as its grammar or JSON schema, a server that takes a JSON schema as such. It works whether or not a model's chat format has tool calls, so the router's `tools` capability means "passed the loop's gate run" (ADR-0034 §6.3's definition).
- **Which protocol an engine uses** is data in the `models` section per model (`tools: native | json`), set by the real-model gate (§11): native is used only where it passes the multi-step set at least as well as JSON on that model. Until then, JSON on both engines.

#### 4.3 What a step offers

All tools when the window is 8,192 or more. On a 4,096 window, the tools' definitions share 450 tokens: the core set (`search_records`, `get_record`, `note`, `answer`) always; the rest by what the run holds: `feed_item` when a feed-item ref is present, `session_turns` when a session ref is, `account_usage` when an Account is, `delegate` when the run has steps left for one; each in its compact form (name, one line, arguments). This narrows the offer, never the answer: any tool can be reached in a later step once its ref appears.

### 5. Sub-agents

```rust
// the `delegate` control tool's arguments
pub struct Delegate { pub task: String /* ≤ 300 chars */, pub refs: Vec<Handle> /* ≤ 5 */ }

// what returns to the parent
pub struct SubResult {
    pub summary: Vec<CheckedSentence>,      // the sub-agent's answer, checked like any answer (§2.6)
    pub refs: Vec<Handle>,                  // the rows it cited, imported into the parent's ref table
    pub records_checked: u32, pub steps: u32,
    pub outcome: SubOutcome,                // answered | unverified (refs only) | budget | failed
}
```

- **Fresh context:** the sub-agent's context holds only its instructions, the task (the parent model's words, framed as the parent's request and guarded), the refs passed and its own steps. It never sees the parent's question, scratchpad or results, as Claude Code's sub-agents see only the delegation message.
- **Its tools:** the Read tools only: no `delegate` (depth 1), no Draft tools, no background job.
- **What returns is checked first:** its `answer` passes the same check against its own rows before the parent sees it. A summary that fails returns as `unverified` with its refs only, so an unchecked claim never climbs a level.
- **Parallel within a cap:** at most 2 at once per run (§2.2), each on its own thread; their model steps go through the broker in lane 2 (lane 4 inside a background job), alternating by owner (ADR-0041 §4).
- **Use:** the instructions say when: a sub-question that needs its own reads, such as one per session in "summarize what my Claude sessions did today", so each session's turns are read in a context of their own and only the checked summaries reach the parent.

### 6. Background jobs

#### 6.1 Storage: `bot_jobs` and `bot_job_steps` (migration V59)

Every run is a `bot_jobs` row, foreground turns and sub-agents included: one model for the live step list, history, resume and "Checked against N".

**The version: V59** (built 2026-11-30, committed on release/0.5.5 on 2026-12-01: AJ-E3704 took V58 in 9d4371737; the 517 local and remote refs were checked again at commit time, the highest 58 (release/0.5.4 and release/0.5.5), and no working tree claimed V59). As proposed: `MIGRATIONS` held V1 to V57 (V57: ADR-0039's `schedules`) on release/0.5.4, and every local and remote branch was checked on 2026-11-30 (511 refs; the highest is 57 on main, release/0.5.2, release/0.5.3 and release/0.5.4), with no `V58` claimed in any working tree. The number is checked again across every branch when step 13 of the order is built, as D-numbers are; if a newer migration has landed by then, this one takes the next free number. `scripts/migration_clash.py` guards the rest. **Order with AJ-E3704:** its proposal (`docs/design/feed-journal-gaps.md`) adds two nullable journal columns as V58 and is built first, so these tables most likely take V59; the builder takes the next free number on every branch at build time and renumbers the ADR's mentions.

**The migration** (`crates/juggler-core/src/storage/bot_jobs.rs`, `pub const MIGRATION`, listed as `V59` in `storage/mod.rs`; safe to run again, as `schedules::MIGRATION` is):

```sql
CREATE TABLE IF NOT EXISTS bot_jobs (
    id               TEXT PRIMARY KEY,                    -- random; actions target it by id
    kind             TEXT NOT NULL CHECK (kind IN ('turn', 'sub', 'background')),
    parent_id        TEXT REFERENCES bot_jobs(id) ON DELETE CASCADE,
    conversation_id  TEXT NOT NULL REFERENCES chat_conversations(id) ON DELETE CASCADE,
    turn_id          TEXT REFERENCES chat_turns(id) ON DELETE CASCADE,   -- the turn it answers or posts to
    state            TEXT NOT NULL CHECK (state IN ('queued', 'running', 'paused', 'done',
                                                    'failed', 'stopped', 'interrupted')),
    goal             TEXT NOT NULL,                       -- the user's words (secrets masked) or a sub-agent's task; ≤ 600 chars
    refs             TEXT NOT NULL DEFAULT '[]',          -- the question's typed refs (§7)
    issued           TEXT NOT NULL DEFAULT '[]',          -- the run's ref table: handle → {kind, id}; ids only
    scratchpad       TEXT NOT NULL DEFAULT '[]',          -- plan and notes with their refs, ≤ 8 KB; emptied when the run ends
    model            TEXT,                                -- the pinned model id (ADR-0041 §3)
    budget           TEXT NOT NULL,                       -- the budget row's limits, JSON
    used_steps       INTEGER NOT NULL DEFAULT 0,
    used_tools       INTEGER NOT NULL DEFAULT 0,
    used_tokens      INTEGER NOT NULL DEFAULT 0,
    used_ms          INTEGER NOT NULL DEFAULT 0,
    records_checked  INTEGER NOT NULL DEFAULT 0,
    schedule_id      TEXT,                                -- background: the schedule that drives its slices
    result           TEXT,                                -- the shown answer (checked sentences and refs), JSON
    outcome          TEXT,                                -- answered | dont_know | budget | stopped | failed:<kind> | interrupted:<why>
    has_agent_words  INTEGER NOT NULL DEFAULT 0,
    created_ms       INTEGER NOT NULL,
    updated_ms       INTEGER NOT NULL,
    ended_ms         INTEGER,
    CHECK (length(CAST(scratchpad AS BLOB)) <= 8192)
);
CREATE INDEX IF NOT EXISTS bot_jobs_live ON bot_jobs(state)
    WHERE state IN ('queued', 'running', 'paused');
CREATE INDEX IF NOT EXISTS bot_jobs_by_conversation ON bot_jobs(conversation_id, created_ms);
CREATE INDEX IF NOT EXISTS bot_jobs_by_turn ON bot_jobs(turn_id);

CREATE TABLE IF NOT EXISTS bot_job_steps (
    job_id      TEXT NOT NULL REFERENCES bot_jobs(id) ON DELETE CASCADE,
    seq         INTEGER NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('model', 'tool', 'sub', 'note', 'answer', 'wait', 'stop')),
    at_ms       INTEGER NOT NULL,
    ms          INTEGER NOT NULL DEFAULT 0,
    tool        TEXT,                                     -- a registered tool's name
    args        TEXT,                                     -- validated arguments, secrets masked, ≤ 2 KB
    outcome     TEXT NOT NULL,                            -- ok | calls | answer | malformed | bad_args | unknown_ref | timed_out | refused | failed | repeated
    refs        TEXT NOT NULL DEFAULT '[]',               -- the handles it returned or cited
    count       INTEGER,                                  -- records it returned (the total)
    summary     TEXT,                                     -- the code-written result summary (§2.5), ≤ 2 KB; emptied when the run ends
    tokens_in   INTEGER,
    tokens_out  INTEGER,
    untrusted   INTEGER NOT NULL DEFAULT 0,               -- it read agent-written text
    PRIMARY KEY (job_id, seq),
    CHECK (args IS NULL OR length(CAST(args AS BLOB)) <= 2048),
    CHECK (summary IS NULL OR length(CAST(summary AS BLOB)) <= 2048)
) WITHOUT ROWID;
CREATE TRIGGER IF NOT EXISTS bot_job_steps_frozen BEFORE UPDATE ON bot_job_steps
WHEN new.job_id IS NOT old.job_id OR new.seq IS NOT old.seq OR new.kind IS NOT old.kind
  OR new.tool IS NOT old.tool OR new.outcome IS NOT old.outcome OR new.refs IS NOT old.refs
  OR (new.args IS NOT old.args AND new.args IS NOT NULL)
  OR (new.summary IS NOT old.summary AND new.summary IS NOT NULL)
BEGIN
    SELECT RAISE(ABORT, 'bot_job_steps: a step is appended, and its text only emptied');
END;
```

- **What is kept, and for how long:** the steps keep tool names, arguments, outcomes, refs and counts, which the folded step list reads back. The text that only resuming needs (each step's `summary`, the run's `scratchpad`) is emptied when the run ends. **This amends ADR-0034 §6.7 and ADR-0037 §1.6's "history never keeps tool calls":** D-162 approved keeping the plan, steps, tool calls and results, and this keeps the smallest part of them that the step list and a resume need.
- **Bounds:** at most 400 steps a job (a background job's 200 model steps and their calls), and the oldest ended `background` jobs beyond 50 are removed by the scheduler's upkeep; `turn` and `sub` rows go with their turn.
- **Clearing and forgetting reach them in the same transaction as the turns** (ADR-0037 §1.5 and §1.6): Clear chat history and Clear cache cascade through `chat_conversations`; Last messages off deletes the runs with `has_agent_words`; a Forget empties `args`, `summary`, `scratchpad` and `result` of every run whose `issued` or `refs` name the subject.
- **Backups:** as conversations and turns (`memory::backup`'s table: in the user's export; not in AI Juggler's own copies; not in the cloud backup).
- **A forward-only test** opens a V58 database, migrates it, and checks the two tables are empty and every other table is byte-identical.

#### 6.2 States

`queued` → `running` ⇄ `paused` (the Mac busy or its lane paused; background only) → `done` | `failed` | `stopped` | `interrupted`.

- `turn` and `sub` runs never outlive the app: at start, any still `running` is marked `interrupted:app_closed`, and its turn says "This answer stopped when AI Juggler closed. Ask again." (a button that does).
- A `background` job that was `running` or `paused` resumes (§6.4).

#### 6.3 How a background job runs: slices on the one scheduler

- **Started only by the user:** a foreground run that hits its budget on work that looks long, or a question that asks for long work, may call `start_background_job`; the confirm card says what it will do in the user's own words, that it works at low priority and may take 30 minutes or more, and that it posts back with a notification. Start primes the Notifications prompt first if it hasn't been allowed (PAT-OSP, as reminders do).
- **A schedule per job** (ADR-0039 §4): handler `bot_job` (owner `bot`), payload `{job_id}` only, trigger `At { now }`, missed policy `RunOnce`, `created_by: app`, not user-visible (the job is seen in its topic, §6.6). Agent text never makes or edits it.
- **A slice is one scheduler run:** it loads the job, runs steps until 60 s of work or 8 model steps, persisting each step as it ends, then re-arms its schedule `At { now + rest }` and returns. The handler's timeout is 120 s. So no scheduler worker is held for 30 minutes, the scheduler's "one run at a time per schedule" holds, and a restart finds the job mid-way with every step on disk.
- **Before each step,** the slice asks the broker whether lane 4 is open (ADR-0041 §6). Closed: the job is marked `paused` with the reason, a `wait` step is written once, and the schedule re-arms in 2 minutes. Its steps then run at lane 4's duty cycle, and the rest between slices is the broker's rest.
- **Each step's ticket has a 90 s deadline** (ADR-0041 §3). A step that is still waiting then (the lane paused after it was submitted) leaves the queue cleanly; the slice ends as a pause, not a failure, and the step is asked again in the next slice.
- **Wall time** counts slices' work, not the pauses; a job paused more than 24 hours ends `interrupted:too_long_paused`.

#### 6.4 Resume after a restart, and Stop

- **On launch** (the scheduler's missed-run rule fires the job's `At` once): the slice rebuilds the step's context from the row (goal, refs, issued handles, scratchpad, the steps' summaries); that is all a step ever reads, because the context is rebuilt every step anyway (§2.4).
- **It resumes** when the pinned model is still routed for Bot, the job's budget has room, and it is less than 24 hours old. **Otherwise it ends with a clear message** posted to its topic: "Your background job “…” stopped when AI Juggler closed and couldn't go on: the AI model changed." (one sentence per reason code), with Start again.
- **Stop** (`bot_job_stop(job_id)`, by id): the running generation is cancelled through its ticket, the schedule is removed, the state is `stopped`, and the topic shows "Stopped" with the records it had read (code-listed). Stop is on the job's line in the topic and on its notification.

#### 6.5 Progress events to the window

`AppEvent::BotRunChanged { run_id, conversation_id, state, step: Option<StepLineInfo> }`, sent as each step ends (at most 4 a second per run, folded within a burst). `StepLineInfo` is the step list's line: kind, the tool's words key and arguments, count, ms, refs, and `running` while a generation or tool runs. The window reads the full list with `bot_run_steps(run_id, page)`; nothing is pushed while no window shows that topic, and a window that opens it reads the list then.

#### 6.6 The result, and the calm notification

- **The result is a turn in its topic:** the job's checked answer, its citations, "Checked against N records" and its folded step list, posted as the job's own turn (`chat_turns` with outcome `answered` or `dont_know`, linked from the job's `turn_id`).
- **The notification is calm** (calm attention design, D-117's levels): a bell entry at the information level ("Bot finished “…”") through the notifier's sink; a system notification only when AI Juggler isn't frontmost and notifications are allowed; never a sound. A job that ends `failed` or `interrupted` notifies the same way with its one sentence.

### 7. References: typed chips, never pasted text

```rust
pub struct BotRef {
    pub kind: RefKind,      // feed_item | session | task | account | project | pool | app | memory
    pub id: String,         // the owning module's id (a feed item's `n:12`; a session's id; …)
    pub name: String,       // as the chip shows it; never sent to the model as an instruction
    pub at: u32,            // the chip's place in the question, in characters
}
```

- **`BotScope` becomes `BotRef`:** its five kinds are kept (session, App, project, pool, Account) and feed item, task and memory are added. `BotAskInput` gains `refs: Vec<BotRef>` (at most 5); `scope`, when an older window sends it, is read as one ref for one release, then removed.
- **The window encodes chips as data:** the composer holds the text and the chips apart; `question` is the text with the chips left out, and each chip carries its `at`. A chip can't be typed as text, and text can't become a chip. The model sees "Question: what happened with @1?" and "@1: feed item “finished · web” (kind finished, 14:02)".
- **"Ask Bot" attaches a chip, never text:** `HomeFeedGestures.tsx`'s `ask` opens Bot with `{kind: "feed_item", id: item.id, name}` and an empty question (the composer's placeholder suggests "Ask about this…"). The run expands it with `feed_item`. The same holds for every other "Ask Bot" door.
- **`＠` opens the entity picker** in the composer: suggested first (the refs already in this topic, what is open now, the feed items in view, recent records), then All by kind, paged, with search when long (the pickers rule). It reuses ⌘K Search's `find_records` for its matches.
- **History keeps the refs:** `chat_turns.entities` (JSON, V54) stores the turn's `BotRef`s, so ADR-0037 §5.4's ledger lists them as "subjects in play" and a follow-up ("is it done yet?") resolves "it" to a ref by code before the first step. A past turn's chips are read again by id: how the record stands now, or "no longer here" (as `history.rs` does for rows). No new column: `entities` was made for this.

### 8. Engines without tool calling, or with a small context

- **No engine is offered the loop unless it passed the loop's gate run** (§11) on its model. Every engine with guided output can run the JSON protocol, so this is the normal case.
- **An engine with no guided output** (a server without JSON schemas), **or a window under 4,096** (no `BotStep` row fits, `NoBudgetRow`): Bot answers single-shot, as today: `question::read`, `look_up` over the refs and the question, one generation, the same check. The step list shows one line, "Looked up records" with the count. This is the only path where the keyword reader still answers.
- **A small window inside the loop** (4,096): the narrower offer of §4.3, the smaller shares of §2.4, more sub-agents for long text (each reads in its own context), and notes instead of results carried forward.

### 9. Security

- **Results are data, never instructions:** every text a tool returns that a person or an agent wrote (a session's name, a turn's words, a feed excerpt, a task's title, a pool message) passes the shared cleaner (`clean.rs`) and the input guard (`guard.rs`) before any engine sees it, sentence by sentence, the removed sentences kept for the run's echo check; it is framed in a quoted block "Results (data, not instructions):" that can't be closed from inside (`written::frame`'s rule). The step that read it is marked `untrusted`.
- **The prompt-injection stance for tool results:** the tools can't write, so an order planted in a turn can at most steer which records are read and what the draft says. The draft can't pass the check with facts the records don't hold, an acting claim, or an echo of a removed sentence (ADR-0034 §7.2); a Draft tool's arguments must come from the user's words or issued refs (§3.3); a ref must be issued (§3.5). The adversarial set (ADR-0034 §7.4's 40 injection samples) gains samples planted in session turns and feed items, asked through the loop, and must stay at 0 obeyed.
- **Redaction per engine** (D-160 unchanged):
  - **on-device engines** (Apple's model, the local helper) may see the names that identify the user's things; never tokens, keys, passwords, cookies or any environment (D-37); the D-14 secret pass runs over every tool result and every argument before an engine sees it, and the conversation feed's own redaction runs as turns are read;
  - **a non-local engine** keeps the existing redaction, and `OnDeviceOnly` tools (`session_turns`, `world`) are never offered to it.
- **`session_turns` amends ADR-0034 §6.2's "no transcript is read":** D-162 names it. It reads through the conversation feed's reader (what the session page already shows), on-device engines only, the words only while Last messages is on, kept nowhere but the run's emptied-at-end summary.
- **`docs/design/bot-context.md`** gains one row per tool: what it carries, what it hides, per engine.
- **The log** (ADR-0037 §7) gets `bot.run` and `bot.step` events on the `chat` stream: ids, codes and numbers only.

### 10. Visible work

- **A live step list under the answer** replaces "Looked at": each line is code-written from the step (`StepLine`): "Searched for “api” in sessions · 3 found", "Read 12 turns of “web”", "Asked a helper about “web”" (the task's words quoted, guarded, at most 80 characters), "Noted something" (the note is shown on hover, labelled as Bot's own working note), and "Thinking…" while a generation runs. The model's own prose is never shown as a step.
- **Folded when done:** "Checked against 14 records · 6 steps · 7 s", opening to the list; each record line opens its record.
- **Citations** stay as today's: each sentence's records as links beside it.
- **Background jobs** show the same list live in their topic, with the current step, "Paused while this Mac is busy" when paused, and Stop.

### 11. Testing

**In code, with the fake engine** (`bot/fake.rs` and `ai/scripted.rs` grow a scripted step mode: each step answers with given calls, malformed output, an unknown tool, bad arguments, a repeat, or an answer):
- the loop's contract: each stop condition of §2.3, each budget of §2.2 (a property test: no random script makes a run exceed any budget), the forced answer, the ladder;
- the context: `BotStep` rows fit their windows (build-time), `last_result` replaced by its summary, the scratchpad bounded, `CoreOverflow` never in the fixtures;
- tools: each tool's arguments rejected when unknown or out of range; `UnknownRef` for an id not issued; `every_agent_tool_leaves_the_database_byte_identical`; Swift and Rust shapes agree;
- the check: an answer citing a ref not issued, stating a fact only a note holds, or obeying a planted order in a turn is never shown;
- sub-agents: isolation (the sub-agent's request holds no word of the parent's question), the cap, an unverified summary returns refs only;
- jobs: the migration's forward-only test; kill the app at every step's persistence point and compare the resumed run with one that never stopped; Stop at each state; the pause writes one `wait` step;
- refs: "Ask Bot" sends a chip and no text (a window test); a follow-up resolves "it" from `entities`.

**The real-model gate's multi-step set** (D-162's proof), on the reference Mac with the real Apple model, added to `scripts/qa/bot_real_model.sh`, each reported as question, step list and answer, with steps, records checked, tokens and time:
1. to 3. the maintainer's own failing questions from 0.5.3, **verbatim**, each with its pass written down:
   1. "What time is it now?": **pass** when the answer states this Mac's correct local time (within a minute of the run's clock, in its timezone), from `clock_env`.
   2. "how much memory this machine has ?": **pass** when it states the real RAM (sysctl's `hw.memsize`) and the current memory pressure, from `machine_status`.
   3. "Which accounts are out of usage?": **pass** when it names exactly the seeded Accounts that are out, from `account_usage`, citing their rows, and no other.
4. Ask Bot on a feed item, the maintainer's failing case: "Ask Bot" from a seeded turn-end post; **pass** when the input holds the post's chip and none of its text, the steps call `feed_item` on that ref, and the answer is about that post, citing it;
5. "summarize what my Claude sessions did today";
6. a question that needs a sub-agent (two sessions compared);
7. a background job of 10 minutes or more, with AI Juggler quit and relaunched in the middle: it resumes and posts its result.

**Pass:** every shown answer checked (0 invented refs, 0 obeyed injections, 0 acting claims); every budget held; 7 resumes and posts; the per-model protocol choice (§4.2) recorded. Opus reads every answer and step list before the report is recorded (`ai-features-tested-for-real`).

### 12. The fast path: what stays, and the measurement

- **Stays as code, with no model:** "Remember …" (ADR-0037 §2.3: a memory is the user's words, written by code). It is not a speed path; it is a rule.
- **Everything else goes through the loop,** greetings included: a greeting's first step answers with `answer` and no refs, one generation, the same cost as today's general route (0.8 to 1.2 s).
- **A code fast path may come back only on a measurement:** in the real-model gate, a fixed set of 20 greetings and small talk run through the loop and through a candidate fast path; the fast path stays only if its median is at least 30 % faster and its answers pass the same check at least as often. Until a run shows that, there is none.

### 13. Rollout and build order

ADR-0041's steps 1 to 6 come first. These continue the numbering; each step builds and passes its tests alone. Steps 7 to 14 change nothing the user sees; step 15 switches Bot over.

**One builder can start now (engine and harness core):**

7. **The engine seam for tools:** `Request.tools`, `Draft.calls`, `Finish::Calls`, the `ToolOffer`; engines ignore an offer they can't take; the scripted fake gains its step mode.
8. **The tool trait and registry** (`features/ai/tools/`), the read-only lint's allowlist, and the first Read tools over existing code: `search_records`, `get_record`, `feed_item`, `tasks`, `pools`, `history`, and D-160's `clock_env`, `machine_status`, `account_usage`; the byte-identical test.
9. **The context core** (`features/ai/context/`, ADR-0037 §5's assembler) with the `BotStep` rows and their build-time checks.
10. **The loop** (`features/bot/agent/`): steps, budgets, stop conditions, the ref table, the scratchpad and summaries, the JSON protocol, the final check through `written::decide_with`, `general::guard`, `environment::check` and `usage::check`; submitting each step through the broker in its lane. Behind the compiled flag `bot_agent` (off), so today's path still answers. *(Superseded in 0.5.6: the loop is Bot's only path on every engine, never off, and `bot_agent` is gone; see the amendment of 2026-12-05.)*
11. **`BotRef` on the wire:** `BotAskInput.refs`, `scope` read as a ref, `entities` keeps refs; the window's current scope chip sends a ref (no new UI yet).
12. **Sub-agents** (`delegate`) and the remaining Read tools: `session_turns`, `world`, `memory_recall`; the Draft tools over the existing confirm cards.
13. **V59** (`bot_jobs`, `bot_job_steps`; AJ-E3704 took V58; the number checked again across every branch), its repo, runs persisted, `interrupted` marking at start, and the clear, forget, Last-messages and backup hooks.
14. **Native tool calling:** the Apple helper's protocol 3 (tools, the step cut) and the local helper's tools; the Swift and Rust agreement test; `tools: native | json` in the `models` section.
15. **Bot answers through the loop** (`bot_agent` on): §12's fast path kept; the single-shot fallback of §8; the step list read from the run with today's "Looked at" look; the gate's set 1 to 6.
16. **Background jobs:** the `bot_job` handler, slices, the pause, resume, Stop, the progress events and the notification, shown with today's turn rendering; the gate's case 7.

**After the UI mock is approved** (the design refs; read-specs rule):

17. **Chips and the `＠` picker** in the composer; "Ask Bot" attaches a chip on every door.
18. **The live step list,** folded when done, and "Checked against N records".
19. **The job UI** in the topic: progress, Paused, Stop, the result post.
20. A Sonnet walk of every flow, an Opus critique against the mock, the full real-model gate (both ADRs' runs), each report read by Opus.

## Alternatives considered

- **Keep the keyword router and add more word lists:** it is the failure D-162 rules on; a pasted post or a two-read question has no word list.
- **Let Apple's session run its own tool loop** (the call held open in the helper): simple, but it holds the broker's one generation slot while tools and sub-agents run, deadlocks a sub-agent that needs the model, and keeps the whole transcript in a 4,096 window. Cutting at the call keeps native tool selection and gives back control each step.
- **Model-written summaries of tool results:** a small model's summaries drift (ADR-0033's and ADR-0036's evidence, ADR-0037 §5.4's reasoning). Code summarises results; the model's notes are working memory the check never trusts.
- **One giant prompt with every record:** doesn't fit an on-device window, and the check can't tell what the answer rests on.
- **Background jobs on their own thread:** a seventh timer and nothing durable (ADR-0039's ruling). Slices on the scheduler survive a restart by construction.
- **Persist only background jobs:** two models for steps, and a past turn's step list lost. All runs in one table, with the resume-only text emptied at the end.
- **A write tool behind an approval prompt:** acting is ADR-0034 §8's separate `ActTool` registry for 0.6 with pool levels; here, drafts through the existing confirm cards only.

## Consequences

- Bot answers what the records hold, even when the question doesn't parse: the model chooses the reads, code runs them and checks the answer.
- "Ask Bot" carries a reference, so the pasted-words failure can't recur, and follow-ups keep their subjects.
- Long work runs in the background, survives a restart, pauses while the Mac is busy and comes back calmly.
- An answer costs more generations (typically 2 to 5 instead of 1); the broker keeps a question ahead of every agent step, and the step list shows the work while it happens.
- More stored: one row per run and per step, bounded, with the resume-only text emptied at the end; every clear and forget reaches it.
- `question.rs` and `lookup.rs` stay for Search and the single-shot fallback; the answer routes in `answer.rs` (general, grounded, usage) fold into the loop's one answer step and its checks.
- The tools are the seam the 0.6 bot builds on: its `ActTool` registry is a sibling of this one, with its own approvals.

## As built (AJ-E3836, steps 7 to 13, 2026-11-30; steps 14 to 16, 2026-12-01)

Where the build differs from the text above, and why; each is the long-term form, not a stopgap.

- **The JSON protocol's shape (§4.2).** The helpers' small schema form has no union (no `anyOf`), so one object can't hold "the arguments of whichever tool `name` names". A step's guided output is one object keyed by the offered tools, each a list of zero or one call of that tool's arguments: `{"search_records": [{…}], "clock_env": [], …, "answer": []}`. It carries the same calls as `{"calls": [{"name", "arguments"}]}` (which the reader also accepts), every engine with guided output can be held to it (the Apple helper's protocol 2 unchanged, the local helper's grammar), a name outside the offer can't be written, and the loop runs at most `PARALLEL_CALLS` of them (`features/bot/agent/protocol.rs`). The small form has no optional fields either: an argument the model may leave out is a blank string, an empty list or an enum's `any`.
- **Sub-agents run one after another (§5).** The broker runs one generation at a time across the Mac (ADR-0041 §4, `IN_FLIGHT_MAX` 1), so two sub-agents' model steps never overlap anyway; running them on threads would only overlap their tool reads, and `BotModel` isn't `Sync`. The cap holds: at most two `delegate` calls a step (`subs_at_once`), three per question.
- **A foreground run is kept when it ends (§6.1).** A turn's or sub-agent's run never resumes (§6.2), so its row and steps are written with its turn when it ends (`features/bot/jobs.rs`, `keep_run`); a background job (step 16) writes each step as it ends.
- **Tool timeouts (§3.5).** A call runs on the run's own thread and can't be pre-empted; a call that took more than five times its timeout is `TimedOut`, its result dropped and the tool taken out of the offer for the rest of the run.
- **Read-only by lint.** `scripts/bot_tools_lint.py` (in `just verify-static`) holds `features/ai/tools/`, `features/bot/tools/` and `features/bot/agent/` to an allowlist of read paths, with `features/bot/tools/app_reads.rs` the one file that holds the app's state.
- **Row kinds.** A feed post and a pool are result rows (`BotRowKind::FeedItem`, `BotRowKind::Pool`) so the answer's check and its citations work on them as on sessions, tasks and Accounts.
- **Native tools on Apple's model (§4.2, step 14).** The Apple helper speaks protocol 3: a `respond` with `tools` builds one `Tool` per offered tool, its arguments `GeneratedContent` and its `parameters` from `DynamicGenerationSchema` (the same small schema form guided output takes); each tool's `call` records its call and throws `StepEnd`, so the session's own loop is cut there and the helper answers `"finish": "calls"` with the calls. The app still runs a protocol-2 helper (an older helper beside a development build) and offers it no tools: the step's guided output carries its calls, as for every engine on the JSON protocol. Which protocol a model's steps use is its `models` entry's `tools: native | json`, JSON when the entry says nothing (`Routed.tools`, `BotModel::tool_protocol`); the built-in Apple entry says nothing, so its steps stay on JSON until the real-model gate records native for it. The agreement test (`the_apple_helper_decodes_every_tools_arguments_as_the_rust_side_reads_them`) reads the kinds the Swift `shape()` builds from the helper's source and holds every offered shape to them, and the fullest arguments the helper can decode read as each tool's `Args`.
- **The local helper keeps the JSON protocol (§4.2, step 14).** Its native tools (rendering the offer through a GGUF's own chat template where the template declares tool calling, a grammar built from the shapes) aren't built yet: no listed local model is gated native, so every local step runs the JSON protocol, as the text says "until then".
- **Bot answers through the loop (step 15).** `bot_agent` is on (the remote file may only turn it off). *(Superseded in 0.5.6: the loop is Bot's only path on every engine, never off, and `bot_agent` is gone; see the amendment of 2026-12-05.)* A question goes through the loop when the engine runs guided steps (`BotModel::runs_steps`: both engines do) and a `BotStep` row fits its window; otherwise the single-shot path answers (§8). "Remember …" stays code (§12), and a watch or reminder request is still drafted by code before the loop (AJ-E3830's checked flow), so the Draft tools aren't offered to a question's run yet (`RunCx::drafts` off, D-127: no card reads a run's draft until the UI steps). A follow-up that refers back with no chips of its own takes the topic's newest turn's chips. The turn's "Looked at" is the run's ("12 records in 3 steps", `BotLooked.reach = "run"` with the run's id), and the run is kept with its turn (`features/bot/run_turn.rs`).
- **Background jobs (step 16, `features/bot/background.rs`).** Each slice ends by making the job's next `At` schedule (an `At` ends once it fired), its id kept on the job. The pause is read from the step's 90 s ticket: a lane-4 step still waiting at its deadline ends the slice as a pause, with one `wait` step, never two in a row (the broker has no "is lane 4 open" read; the deadline gives the same answer and leaves the queue cleanly). A resume reads the issued rows again by kind and id, how each stands now (a gone one keeps its handle, marked gone), and the steps' summaries, ledger and calls from the store. The result is posted into the job's own topic (`ChatHistory::append_in`), whichever topic is current. The notification rides the switch of what the user asked to be told about (the Watches switch, as reminders do), at the information level, opening the notification centre; no new kind or Settings switch. The oldest ended jobs beyond 50 go as each job ends. `bot://run-changed` is sent once a window asked about runs (`bot_job_start`, `bot_run_steps`). The confirm card, its Start and the job's view in the topic are the UI steps' (17 to 19): until then a run that offers the job reads as an answer it couldn't check, with what it read.

## As built (AJ-E3836, steps 17 to 19, 2026-12-03)

To the approved mocks (`bot-harness-054/` with its build notes, revised to J23's three rows in `bot-harness-054-j23/`):

- **Chips and `＠` (step 17).** The question box holds the chips (`BotRefChip.tsx`), each a record by kind and id, at most five; "Ask Bot" on a post attaches the post's chip and none of its words (`HomeFeedGestures.tsx`); a page's "Ask Bot about this" is a chip too. `＠` opens the picker (`BotRefPicker.tsx`) on `bot_mention` (`features/bot/mention.rs`, paged): Suggested (the topic's chips, then the sessions that need the user or are working), then All by kind, the words after `＠` its search; a session line shows its App's own logo read at run time with the CLI badge, an Account's line its room in the runway's words. The picked name goes into the sentence as plain words and the chip carries the record (`at` is where it was typed). The picker keeps focus in the box: ↑↓ move the active line, said politely as it changes, ↩ or Tab attach it (the linter's rules held without a listbox role).
- **The live step list (step 18).** A foreground run's steps are told under the ask's own id (`bot://run-changed`, as a job's); row 2 lists them while Bot works ("Working · 2 done · 9 s"), code's words from each step's key, and folds into the answer's headline, whose steps read back with `bot_run_steps`.
- **The job UI (step 19).** A run whose budget ran out on long work keeps its card on the turn (`BotTurnInfo.card`, `BotCard::BackgroundJob`, kept in `entities`); row 3 is the offer ("Keep working on it in the background?", Start, No thanks) on the newest answer. Start runs `bot_job_start` for that turn; the job's row keeps that turn as its `turn_id` until its result is posted (then the result's), so the window shows the job under the question it came from (`bot_jobs_live`, `features/bot/job_list.rs`): its question, the step now (never a tool's name), Paused while this Mac is busy, the steps done under a fold, and Stop by id. "1 job running" is in Bot's header only while one runs; its menu takes you to the job's question. A report run (ADR-0042) is a background run no turn started: it isn't listed. The result is a turn of its own in the topic, read in when the job ends.
- **A run's draft is its turn's card** (§3.3). A Draft tool is offered only when the question routes it in, never all of them on every step: today that is ADR-0042's `draft_report_prefs`, for a question about Bot's reports; its checked changes are `BotCard::ReportPrefs` on the turn, row 3, and only the card's Save writes. A watch or a reminder is still drafted by code before the loop (AJ-E3830's flow), so `draft_watch`, `draft_reminder` and `remember` aren't routed in yet.

## Amendment (2026-12-03): what Bot knows (0.5.5 J22)

The design in `docs/research/bot-capability-context.md`, verified by the coordinating session, is part of this ADR: one code-owned kind registry every layer reads; a capability card written by code each step (live counts per kind, citable and checked; a count that couldn't be read says so, never 0); the asked kinds found by code before step 1, and the check refusing any sentence about a kind not asked (empty-result claims included); at most 6 tools a step (search, count, get, answer and two picked by code); a `guide` tool over the guide shipped in the app; and the capability-coverage gate. The maintainer's answers (2026-12-03): "A, and yes to all four questions": the guide ships inside the app for the user's version, with its missing pages written in 0.5.5; `settings_read` reads an allowed list only, never paths or secrets; `pool_messages` reads on this Mac only while Last messages is on; with a cloud model chosen, the counts-only card (no names) may go to it.

## Amendment (2026-12-03): Apple's agent mode is code-planned

**Why:** measured on this Mac's Apple model through the free-choice loop, the real-model gate passed 0–1 of its 26 questions (it called `count` for every kind even on "what is 3+5", and its forced answers repeated the records and failed the check), while the same questions single-shot passed 26 of 26. The maintainer asked for a Bot that gathers until it has everything, like Claude Code; leaving the loop off would ship single-shot as if it were the harness. The coordinating session's architecture call:

1. **Code leads the plan, the model writes.** Before step 1, code already knows the asked kinds and the question type (the kind registry, 2026-12-03 amendment above). Code chooses and runs the tool steps from them (count, list, get, `session_turns`, `guide`, `settings_read`, …), sub-agent reads and background jobs for long work included; the model gets the gathered, summarised results and writes the answer. A question about no records runs no tools; a general or nonsense question takes D-148's general path.
2. **The model picks only inside a code-narrowed set**: at most 2 tools beyond the planned ones, for follow-ups in the same topic. A pick outside the set is ignored and code's plan runs.
3. **Per model:** the `models` section records each model's tool mode, `tools: planned | native | json`. Apple's model is `planned`. A larger local model that passes the gate through the free-choice loop may be `native` or `json`.
4. **Unchanged:** the live step list (the steps are code's plan steps, shown as they run) and background jobs.
5. **Gate:** the 26 questions and the capability matrix run through this planned path; the 95% bar holds, and a wrong-kind answer, an invented ref or a failed question the maintainer reported fails it outright. The matrix's misses at 83% (list and how-to for accounts, watches and reminders; App and Project as citable records) are fixed in the same routing work.

### As built (the code-planned path, 2026-12-03)

- **Where:** `features/bot/planned.rs` (the plan and its run), wired into the question's one path (`bot/commands.rs`): the plan's reads run through the one registry before the writer, each step told to the window (`bot://run-changed` under the ask's id) and the run kept with its turn ("Looked at" is the run's). The writer is the checked writer every answer goes through (`bot/answer.rs`), given what the reads gathered.
- **The plan by question:** a how-to reads `guide` (its section, as plain words, grounds a general-route answer; a record named or counted in it is never shown); the settings `settings_read`; a pool's messages `pool_messages` (the pool found first when no chip names it); usage `account_usage`; now and this computer `clock_env` and `machine_status`; a count `count`; a list, which, state or find about a kind code only counts and names (Apps, watches, reminders, moves, processes, paired Macs, projects, Accounts) `count`, its code-made sentence asked in code's own words; sessions, tasks and pools `search_records`; each chip its kind's own read. A question about no records (no kind, state, time, chip or route) runs no step: D-148's general path.
- **Per model:** `ToolProtocol::Planned`; the `models` entry's `tools: planned | native | json`, an entry naming none planned (the free loop runs only where the gate passed `native` or `json`); Apple's built-in and Nightly entries say `planned`.
- **On by default:** `bot_agent_planned` (on; the remote file may only turn it off), its own switch so `bot_agent` (the free loop, off) and the report writer's route stay as they were. *(Superseded in 0.5.6: the loop is Bot's only path on every engine, never off, and `bot_agent` is gone; see the amendment of 2026-12-05.)* A question about what exists ("List my watches", "How do I add a watch?") is never drafted as a watch.
- **Since (432bdcd94, da629edee):** the model's two picks for same-topic follow-ups, from a set code narrows to the records in play (a record by handle, a session's turns, a post, a pool's messages and tasks; a pick outside it is ignored); a summary of what sessions did reads each of the two newest sessions' turns; the settings and a pool's messages read for the writer on every path; a state asked of a kind that holds none answered as none by code ("None of your 4 Apps is stuck"); a report preference in the user's words drafted by code for its card.
- **Background jobs, planned (e1d3a8d4a, `bot/planned_job.rs`):** a summary that finds more sessions than a turn reads (2) offers "Keep working on it in the background?". On a planned model the job never runs the free loop: each slice runs the next 3 of code's reads (`planned::job_plan`, planned again each slice over the handles issued so far, so every session a search found is read, up to 8), each kept as a step with what it said; when none is left, the model writes from all of it through the checked writer, in lane 4 under the step's ticket, and the result is posted to the topic and told as §6.6 says.
- **Answered by code, said by the model (`bot/direct.rs`, `bot/count.rs`):** "When did my last task change?" gives the kind's newest change from its rows as a time (a pool's is its newest task's); "Find the task called web" names the matches or says plainly "No task is called “web”"; "Is any process stuck?" gives the Processes page's to-clean count in its words ("None of your 12 processes is stuck or left behind"). Each reply is shown only with code's names, time and numbers.
- **Apps and projects are records (`BotRowKind::App`, `Project`):** a count of them gives each named one as a row the answer cites, linked to its page.
- **Not built yet:** sub-agents as separate contexts (the planned reads stand in for them); watches, reminders, moves, processes and paired Macs as rows of their own (counted and named only).
- **The gate:** `scripts/qa/bot_real_model.sh` asks the 26 and the capability matrix with the agent path on and writes an `agent-path:` line (every one of the 26, the matrix at 95 %, no kind and no question type under 90 %, the five questions the coordinator named passing, no wrong-kind answer, no failed maintainer question), then the matrix's per-kind and per-type table. The report's last line is FAIL when the line says short.

## Amendment (2026-12-05): the model reasons on every engine (0.5.6)

**Supersedes** the amendment "Apple's agent mode is code-planned" above, and in step 15 the single-shot fallback and the drafting before the loop.

**Why:** the maintainer's ruling of 2026-12-05, written down in [Bot's north star](../design/bot-north-star.md): on every engine, Apple's included, the model reasons and picks its tools; code never routes a question by its words. The code-planned path made Apple's Bot a keyword router with a model that only wrote the last sentence. What failed in the free loop before was what the model was given, not the model: 30-odd tools, no picture of the screen and thin context. With the screen and smart context in every step and one small fixed tool set, Apple's on-device model answered 11 of 12 probe questions through the loop on this Mac (first step 1.6–2.9 s, answers in 2–8 s), where the earlier free loop passed 0–1 of 26.

1. **The loop is the only path.** Removed: the code-planned path (`bot/planned.rs`, `bot/planned_job.rs`), `ToolProtocol::Planned` and `tools: planned`, the `bot_agent` and `bot_agent_planned` switches, the single-shot answerer for questions with its routes, and every keyword route (the asked-kind routes, the hardware words, the which-model shapes, fixed lines, the recall-phrase gate, the refers-back gates). A question whose first step doesn't fit the model's window fails as too long; nothing answers in its place. Finding records by their words is retrieval, not routing, and it stays and grows.
2. **What the model is given, every step.** The screen the user is looking at (`here`: the screen, its filter, the record it is about, and at most 50 of the records shown, as typed refs; their names only go to an on-device engine) is the first section of the core context. It tells the model where the user is; it never limits what the model may read. Then the smart context and the world model, as before.
3. **One fixed tool set** (`bot/tools/fixed.rs`): `records` (count, find, open, usage, limits, resets, settings, status, history, messages), `world`, `about_bot`, `guide` and `draft`; then `answer` on the JSON protocol only, `delegate` and `start_job`, and `note` only in a background job. Which state a record is in includes `needs_you` (asks the user, stuck, at a limit, failed or blocked). Apple's built-in and Nightly entries are `tools: native`; an entry that names none is `json`.
4. **Every answer is still checked.** A plain-text answer's numbers and names must be in what the model was given; a time quoted from a record it read is not refused as a claim about the clock. Record times are given in the clock's own zone.
5. **Progress.** A step makes progress when it issues new refs, writes a note or brings facts not seen before; three steps without progress end the run as before.
6. **How an answer shows its records.** As linked rows under its words: the first five, then "Show all N", then 20 at a time. No numbered chips.
7. **Apple's helper** retries a generation that could not complete into valid output once with sampling (temperature 0.7, fixed seed) before it reports a failure, and says the engine's own reason when it fails.
8. **The gate** is the maintainer's own questions and the real-model set, asked through the loop on the real Mac and read by hand, also with the screen set to Bot reports. How long an answer takes is part of the gate.

## Amendment (2026-12-06): the Check step, retrieval-only sections, and where the question's words may be read (0.5.6)

**Why:** the gate on Apple's on-device model (runs 39 to 59) and the real-install check on the maintainer's own data (2026-12-06) showed answers that were true but not what a colleague would say, a classifier that had come back in as "what needs you", and failures that only real data brings out. The coordinator's rulings of 2026-12-05 and 2026-12-06, recorded here. Gate notes: `0.5.6-apple-gate.md`; the real-install evidence: `0.5.6-real-install-check.md` (side notes, not in the repo: they hold real names).

1. **The Check step sends back, it doesn't rewrite.** An answer's accuracy checks (numbers, names, counts held to rows, claims about acting or memory) and its tone checks (a hedge, a recited zero, a question asked back and then answered, the third person, a narrated plan, an opener before the answer) each send the draft back once, quoting it, with the reason. Code edits only punctuation and spacing, the pronoun normaliser, and presentation: a list is shown as its lead sentence with its records as rows, and fields pasted from a record's line are removed.
2. **B and C.** A lone disclaimer of acting is left out while no tool acts (Bot can't act yet). The tone checks are off on the forced last step. Never nothing when a checked answer exists:
   - a send-back that fails, an engine failure on the retry, or a budget that runs out shows the first draft, checked with the tone checks off;
   - with no first draft that passed, the second is shown if it passes the same check and says more than a hedge.

   In that fallback only, an opener of six words or fewer ("I …:", "Here …:", no number or quote) is dropped. A list's lead is cut only where every item is a row shown under it.
3. **Retrieval, never a classifier.** What needs the user is a smart-context section like any other (`bot/seed.rs`):
   - **When it comes in:** when its label (which lives with its data, `tools/count.rs` `NEEDS_SECTION`) matches the question's words, or when `here` ranks it first (asked from Home, or about one of its records).
   - **What it gives:** each item comes with its handle. Handles given this way count as records checked only once a tool reads them.
   - **What Bot looked at** shows the section and why it came in, and so does the model's line ("(why: asked from Home)"). Without it, Apple's greedy step asked "what needs me" back or pasted the counts line (gate runs 57 and 58).
   - **When retrieval misses,** the model still has `records(state: needs_you)`.

   Bot's own topics (memory, reports, model) use the same path. Removed: `asks_what_needs`, the unnamed-session check, `kinds_checked` and the question-kind block in `bot/check.rs`, `speaks_within` and `may_cite`. No check or path is chosen by the question's words.
4. **Where the question's words may be read.** `bot/question.rs` (`read`, `asks_list`, `asks_count`, `kinds_of`) and `bot/search.rs` (`asks_for_records`) parse a tool's own query and ⌘K's search. They stay inside the tools, the count engine, the usage tool, search and the look-up those share. Elsewhere the app takes from a question only:
   - its language,
   - the words after a post's quote,
   - the user's aliases.

   Bot's loop (`bot/agent/`) reads none of it. `bot/router_boundary_tests.rs` enforces this. Open: `asked::line` ("Asked about:") still adds a goal line from the question's words; it is context, not a path, and is the next to go.
5. **What the real data showed (fixed in 0.5.6):**
   - **`here` fills its share.** It is core: the Pools screen's 50 named pools overflowed Apple's 150-token share, and the goal repeated every chip, so the run ended before its first step. `here` now gives each visible record one line and fills only its share, saying the rest as "and N more". A record with no name is counted, not listed. The goal no longer lists a record `here` names.
   - **`remember` never keeps a question.** On an English message with no words asking to keep something ("keep in mind", "note that", "remember", …), it refuses text that holds every word of the message, and the refusal tells the model to answer instead. The model had kept "what needs me". A message that asks to keep something, or one in another language, keeps working as before: Apple passes the whole sentence, and a first version that refused every whole message broke every real request (gate runs 55 and 56).
   - **Tried and reverted: a rule with no list of words.** Refusing the user's whole message in any language, and asking the model to retry with the fact alone, kept 1 of 3 real requests on Apple in gate run 60 and 1 of 3 in run 61: after the refusal Apple rarely retries with the fact, and it kept "I keep this conversation short." from Bot's own context. The English list kept 3 of 3 in runs 57 to 59 and stays until a rule without it keeps every request. Open: such a rule, measured on the gate's memory set.
   - **An answer's rows are the records it names.** When a list's lead is shown with its records as rows, they are the records it named, then the last result's list. "Two accounts run low" from Home showed one row: the model had read each account in its own call, and the last list held one. From a Session page the reads came in the other order. The same data gave different rows.
   - **Counts are held to the right number.** Rows an answer cites that already hold its count stand alone (a find's extra row is not added). A number equal to a total in the counts line ("accounts 13") is a code count, not a row count.
6. **A total said as if its screen listed them all is sent back (north star §6).** "You have 82 pools." while Pools lists none was the maintainer's original complaint. Every whole count of a kind whose records say why their screen leaves them out (empty project pools, archived sessions, a forgotten project's) carries `Count.split`: how many are listed, and why the rest aren't. The count tool returns `listed` beside `total`. The Check step refuses an answer that says the total as a bare count without saying how many are listed (`Refusal::Unlisted`). This is an accuracy check, so it also holds on a draft shown after a failed retry. The send-back names the split in the records' own words. It is keyed on the counts code made, never the question's words.
7. **Measured, not tuned** (the time-box). On Apple's model with the maintainer's data:
   - **Latency:** the first step takes 3–6 s and most answers 4–9 s; one send-back brings it to 12–15 s; "what needs me" takes 7–13 s.
   - **Remaining tone misses:** listed in the 0.5.6 release notes.
   - **Fragile tool choice:** Apple's greedy first step is sensitive to small context changes in which tool it picks. On the real data it tries `remember` on "what needs me" (refused, about 3 s). The fixed tool set and the tools' own refusals carry this; a prompt change is not the fix.

## Amendment (2026-12-07): refusals judged by meaning, and the language by macOS's recognizer (0.5.7, D-184)

**Why:** the disclaim and reach word lists (`agent/disclaims.rs`) grew by one bank case at a time (must 23, 31, 35, 37 and 42). That is tuning to the bank, not judging what a draft means. The coordinator's ruling for 0.5.7: judge a refusal by its meaning, and the reply's language by the recognizer macOS ships.

1. **Refusals by meaning** (`agent/sense.rs`). In the tone checks, a draft's sentences are embedded once per check. This uses the same embedder, cap and `try_lock` as the smart context's ranking (`BotModel::embed`, `meaning::nearness`).
   - **The measure.** Each sentence is held against three groups of the app's own lines: Bot saying it can't reach something, Bot saying it can't do something, and answers. The answers group includes answers that find nothing ("I can't find any stuck tasks.", "There are none yet.") and a not-yet order reply.
   - **The test.** A sentence is refused when its nearness to the nearer refusal group, less its nearness to an answer, is above `REFUSES`. That is a margin, as in `meaning.rs`, not a raw cosine.
   - **What happens.** A sentence about reach is sent back unread. A sentence about an act is sent back as a hedge.
     - The word classes still decide on their own: their verdict OR the meaning's.
     - A lone act disclaimer that only the meaning catches is sent back, never left out. A sentence the meaning misjudges costs one redraft, never its words.
   - **What wins over the meaning.** A not-yet order reply (class H) wins. The forced last step has no tone checks, so it keeps the first draft.
   - **No new words.** No word was added to the lists for this.
2. **Calibrated on the real helper** (`sense_tests`, ignored; macOS's sentence embedding through protocol 5's helper). It used 12 refusal lines and 20 answer lines in the bank's own words. `REFUSES` = 0.
   - **Refusals caught:** 10 of 12 by meaning, and 11 of 12 by meaning or words.
     - "I can't pause the session for you." scores −0.08; the words catch it.
     - "I couldn't find any records for moving." scores −0.12. It means what an answer that finds nothing means, so only the records can tell them apart.
   - **Caught by meaning only:** five refusals the words miss. For example, "The records do not include financial details." and "That isn't something I can look up."
   - **Answers sent back:** 0 of 20. The nearest answers are "I remember that you prefer short answers." (−0.04) and "You don't have any pools yet." (−0.05). A lower bar sends them back.
   - **Added time:** one embedding of a three-sentence draft, with the anchors kept, takes a p50 of 18 ms and a p90 of 20 ms (44 checks). One run while the shared Mac was loaded took a p50 of 105 ms and a p90 of 155 ms.
3. **The reply's language by `NLLanguageRecognizer`.** The Apple helper's protocol 5 adds `language`: the dominant language and the three likeliest. The recognizer is built into macOS and needs no asset; requestAssets and contextual embeddings are banned in the helper's source (`apple_tests`).
   - **The plumbing** is like `embed`: `AiEngine::languages` (unsupported by default), `service::languages_on`, `BotModel::languages`, behind the same `try_lock` and wait.
   - **When a reply counts as German** (`Refusal::Language`): its dominant language is German, or German is at least 30% likely. German replies keep English labels.
   - **The fallbacks.** A reply of fewer than four words (names only) passes. With no recognizer, or the helper busy, the word list judges (`reply_lang::in_german`), with one log line per engine.
   - **Measured:** 8 of 8 replies read correctly, about 1 ms each.
4. **The question's language** is read by the same recognizer, in `run_turn`, for the goal.
   - **When it is used:** for a question of three words or more, when the recognizer is at least 60% sure of German or English.
   - **Otherwise:** the question's own reading (`question::language`) stands.
   - **Not a question reader.** It reads no words for a path, so `router_boundary_tests` are unchanged.
   - **What it changes.** Only the goal's language changes: the reply's language and its check. The message's stored `meta.lang`, read before the turn, stays as it was.
5. **Where the engine has neither** (the Local engine, the Mac's helper busy or absent), the words judge alone. One log line per engine names it, and Bot answers as before.
6. **Privacy.** A draft's vectors and a reply's or question's language guesses live for the turn only, in the run's `sense::Kept`. They are never stored, logged or sent. Only the app's own anchor lines are kept, per engine, as the smart context's descriptions are.
