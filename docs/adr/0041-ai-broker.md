# ADR-0041: One AI broker: every model call through one queue with priority lanes, one warm instance per model, an in-process actor shaped to move out later

> **Working on Bot? Read [How we make Bot better](../design/bot-strategy.md) first (D-203, D-204).** We recognize what the question is about, search memory, the world model, reasoning questions, guidelines and data by meaning and through the graph, and give the model tools that can do the same. The rest is up to the model. No code ever decides, checks, blocks or changes what Bot answers. Where this page says otherwise, that page wins.

**Status:** Accepted (2026-11-30, the maintainer through the coordinating session: D-163). Built before [ADR-0040](./0040-bot-agent-harness.md)'s harness, which submits through it.
**Date:** 2026-11-30
**Deciders:** the maintainer (one queue, the lanes, in-process now and a daemon later); Opus (design)
**Serves:**
- [D-163](../review/decision-log.md) (the ruling, binding scope);
- [ADR-0034](./0034-ai-jobs-router.md): the router, §4's one queue (designed, never built), §4.3's skip rules;
- [ADR-0039](./0039-one-scheduler.md) §2: idle, defined once;
- [ADR-0040](./0040-bot-agent-harness.md): the agent loop's steps, sub-agents and background jobs;
- [ADR-0037](./0037-memory-and-context.md) §7: the append-only AI log;
- [ADR-0019](./0019-extension-architecture.md) and the architecture standard: one place, no duplication;
- D-52 (OS seams), shared-machine limits, the idle-CPU budget (ADR-0033 §7).

## Context

**The ruling (D-163).** "Since multiple things can use the model… all of the LLM calls should be processed through the same queue so we don't have multiple systems instantiating multiple models. There should be a daemon that handles all of the AI model requests and queues them up and processes them."

**What HEAD does today:**

- **Every shipped caller reaches one function**, `features/ai/run.rs` `generate_on`:
  - Bot, through `bot::model::Live`;
  - the feed's line and pick (`feed/summary.rs`), the turn review (`review/commands.rs`), the digest (`digest/runtime.rs`) and Bot's watch draft and labels (`bot/watch_draft.rs`), each through the `LiveJob` adapter (`run.rs`, `impl JobModel for LiveJob`, near line 453).
- **Two more paths call an engine directly:** `service::respond_for` (no caller left) and `run::Timed`, which the harness rounds (`examples/feed_line_round.rs`, `examples/watch_prefill_round.rs`) use to call `AiEngine::respond` on an engine they build themselves.
- **Each engine holds its one helper behind a mutex:** Apple, `helper: Arc<Mutex<Option<Helper>>>` (`engines/apple.rs`); the local engine, `running: Mutex<Option<Running>>` (`engines/local/mod.rs`). So no engine starts twice.
- **The idle unload is the engines' own:** the Apple helper exits after 60 s with nothing to do (its `idleSeconds`; `apple.rs`'s idle watch stops it at the same time); the local helper after `IDLE_EXIT_SECS` (120 s, `juggler-local-ai-protocol`), and a probe drops one idle longer.
- **What happened is kept in one `RunState`** on the AI service (`Phase::Idle | Starting | Answering | Failed`): Bot's header and the Models card (`ui/src/screens/settings/ai/ModelsBotCard.tsx`) read it through `ai_engine_status`. `run::busy` feeds the scheduler's idle (`schedule/idle.rs`).
- **Today's answers and tokens** (`run::today`, `note_usage`) are added only by `LiveJob`, and **engine events go to the AI log** (`log_event`, stream `chat`: `engine_started`, `engine_failed`, `answer_stopped`).
- **The callers run on whatever thread asked:** a Tauri command thread (the feed line, the review, Bot) or the digest's runtime. Several can call at once; the engine's mutex makes them wait in no order.

**What a mutex doesn't give.** D-163 lists it: no priority (a digest or a long Bot job blocks a typed question), no fairness, no visible queue, no grouping by model (the local engine would swap models back and forth), no cancelling a waiter (a thread blocked on the mutex can't leave), and nothing slotted between an agent's steps. ADR-0040's agent loop makes this worse: one Bot answer becomes several generations, a background job hundreds, and sub-agents run side by side.

**Measured on the reference Mac** (AJ-E3829's real-model report for 0.5.4, Apple's model on macOS 27, warm): one generation takes 0.8 to 1.2 s. A cold call was 2.5 to 2.8 s (ADR-0034 §4.1). So a question that waits behind one running generation waits about a second; behind a queue of ten feed lines, ten.

## Decision

### 1. One broker, the only caller of an engine

`features/ai/broker/` owns every engine and model helper. Nothing else calls `AiEngine::respond`, `start` or `release`.

| File | What it holds |
|---|---|
| `broker/mod.rs` | the API: `BrokerApi`, `Broker`, `AiRequest`, `Ticket`, `Lane`, `BrokerStatus`, `BrokerEvent` |
| `broker/queue.rs` | the scheduling rule: **pure**, no I/O, no clock of its own (now is passed in), exhaustively tested |
| `broker/actor.rs` | the actor thread and its messages |
| `broker/worker.rs` | one worker thread per engine, which runs the generation |
| `broker/pause.rs` | the busy-Mac pause and the duty cycle for lanes 3 and 4 |
| `broker/status.rs` | the snapshot for the window, today's counts, the log events |

The router (ADR-0034 §3) stays a pure function the broker calls at dispatch. The AI service (`service.rs`) keeps the one query ("which jobs are available now"), the probes, the picks and the Beta switches. Generation moves out of `run.rs` into the broker; `run.rs` keeps `AiFailure`, `AiCount`, the status types and today's figures, read from the broker.

### 2. The actor and its message API

**One actor thread, `ai-broker`,** started lazily on the first submit (no timer, no wake-up while empty, as ADR-0034 §4 said). It owns the queue and the engines' run state. It never generates: it hands a request to the engine's worker and keeps answering messages, so a cancel or a status read is never stuck behind a generation.

**Messages** (one `mpsc` channel in; owned values, no references):

```rust
enum Msg {
    Submit(Box<Queued>),              // a request and the sender its answer goes to
    Cancel(TicketId),
    Subscribe(mpsc::Sender<BrokerEvent>),
    Finished { engine: usize, ticket: TicketId, result: Result<Draft, EngineError>, ms: u64 },
    EnginesChanged,                   // a probe, a pick, a flag, a model removed: re-route what waits
    Release { reply: mpsc::Sender<()> },  // Models page: let every helper go
    Wake,                             // a deadline, the pause re-checked, a rest over
}
```

**The API callers see** (a cloneable handle; `Broker` implements it in process):

```rust
pub trait BrokerApi: Send + Sync {
    /// Queues one generation. Never blocks; the ticket waits.
    fn submit(&self, request: AiRequest) -> Ticket;
    /// Takes a waiting request out of the queue, or stops a running one.
    fn cancel(&self, ticket: TicketId);
    /// What runs and what waits, now: a snapshot, no round trip to the actor.
    fn status(&self) -> BrokerStatus;
    /// Every change after this call, throttled (§7).
    fn subscribe(&self) -> mpsc::Receiver<BrokerEvent>;
}

impl Ticket {
    pub fn id(&self) -> TicketId;
    /// Blocks until the answer, the cancel or the deadline.
    pub fn wait(self) -> Result<Generated, AiFailure>;
    /// The same as `BrokerApi::cancel` for this ticket.
    pub fn cancel(&self);
}
```

`status` reads a snapshot the actor publishes after every change (behind its own short lock), so the window's polls never queue behind the actor.

### 3. The request

```rust
pub struct AiRequest {
    pub job: AiJob,                 // which job: its route, its words in the status
    pub lane: Lane,                 // §4
    pub request: Request,           // instructions, prompt, shape, max tokens, decoding (+ tools, ADR-0040 §3)
    pub deadline: Instant,          // waiting and generating together; past it, never started
    pub stop: Stop,                 // the existing shared flag (ADR-0034 §4.2): Stop pressed, panel closed
    pub model: ModelChoice,         // Routed (the router decides at dispatch) | Pinned(model id)
    pub owner: Option<OwnerKey>,    // one agent run, one sub-agent, one feed conversation: fairness and status
}

pub enum Lane { Interactive = 1, Agent = 2, Attention = 3, Background = 4 }
```

- **The route is decided at dispatch, not at submit.** A request that waited while the user changed their pick, or while Apple Intelligence was turned off, runs on what the router says now; `EnginesChanged` re-routes the queue at once.
- **`Pinned`** keeps an agent run on one model across its steps (ADR-0040 §2: one tokenizer and one window for the whole run). A pinned model the router no longer allows ends that request with the route's failure, never a silent switch.
- **`owner`** groups one run's requests: the queue alternates between owners within a lane (§4), and the status says "Bot (background job): step 14".
- **Each job's lane is fixed by the job, not chosen per call:**

| Job | Lane |
|---|---|
| Bot: the user's question, its first step and the steps of a foreground answer while the user waits on it | 1 for the first step; 2 for the rest (ADR-0040 §2) |
| Watches from Bot (the draft and labels) | 1 |
| A Bot agent's later steps; sub-agents | 2 |
| The turn review (feeds Needs you) | 3 |
| The feed's line and pick; the digest; labels; Bot's background jobs | 4 |

A builder adding a job adds one row to this table in `broker/mod.rs` (`lane_of`), with a test.

### 4. Lane scheduling: strict priority with bounded aging, by owner, by warm model

**One generation at a time across the whole Mac** (`IN_FLIGHT_MAX = 1`) in 0.5.4. Apple's helper takes one request at a time; the local model wants the GPU and memory to itself; two models answering at once on a shared Mac (shared-machine limits) costs more than the wait. The constant can rise per engine only on a measurement.

**The pick, each time a generation ends or something arrives**, in `queue.rs`, pure:

1. **Lane 1 first, always.** Nothing ages past it.
2. **Then lanes 2 to 4 by effective lane**, where waiting improves a request's lane by one step per `AGE_STEP` (lane 3: 30 s; lane 4: 120 s), never above lane 2. So a feed line waits at most four minutes behind a busy agent, and a question never waits behind aged work.
3. **Within one effective lane, by owner, round-robin:** two agent runs advance a step each in turn, and one long run can't starve another.
4. **Then the warm model:** among the candidates left, a request for the model that is loaded now goes first, up to `STICKY_MAX` (4) in a row, then the oldest. This is the grouping D-163 asks for: queued feed lines for the local model don't swap with Apple's model per line. **Lane 1 ignores it:** a question for a cold model is taken next anyway.
5. **Then the oldest** (submit order).

**Why this rule, not another:**
- **Weighted fair queuing** gives each lane a share. That is right for many tenants; here there is one user whose typed question must win every time, and one generation at a time. A share would let a background job take a slot in front of a question.
- **Plain strict priority** starves lane 4 while an agent runs for half an hour; the aging bound fixes that with one number per lane.
- **Pre-empting a running generation** (ADR-0034 §4.1's "an interactive job stops a running background job") is **amended by D-163:** nothing is cut off mid-generation unless Stop is pressed. A capped generation is short (a Bot step about a second, a lane 3 or 4 piece at most `BG_OUTPUT_MAX`, below); cutting it wastes the work, and Apple's helper is restarted when stopped. An agent submits **one step at a time** (ADR-0040 §2), so a question runs between its steps.

**A lane-1 request waits for at most one capped generation** (the coordinating session's review, 2026-11-30). "About a second" holds for a Bot step, not for a digest or a long feed summary. So every request in lanes 3 and 4 carries an output cap, `BG_OUTPUT_MAX` = 192 tokens (about 2 s of Apple's model warm on the reference Mac), and work that needs more is split by its caller into pieces of that size, each its own request (the digest's map and reduce, a feed summary per turn), so a question can run between any two. Lane 2's steps are bounded by ADR-0040 §2.2's per-step output. **Target, measured by the gate (§11):** a lane-1 request's wait while the feed and the digest are busy is at most 3 s at p95 on the reference Mac, p50 recorded beside it. A cap that misses the target is lowered, never the target raised.

**Deadlines and cancels in the queue:** the actor sleeps until the earliest deadline among the waiters, the end of a rest (§6) or the next message. A waiter past its deadline leaves with `AiFailure::TimedOut` and is never started; a cancelled one leaves with the stopped result its caller already handles (`Err(EngineError::Stopped)` with the flag set, as `generate_on` maps it today). Either frees its place at once, and the next pick runs.

### 5. One warm instance per model, and the idle unload

- **Only the broker starts or releases an engine,** and only on that engine's worker, one call at a time. So "one instance per model" holds by construction, not by the mutex alone. The engines keep their mutexes as a second fence.
- **A start is a request too:** the first request for a cold model starts it (the helper's hello, the model loaded) on the worker, counted in that request's wait, and logged once (`engine_started`, as today).
- **The idle unload stays the engines' own** (Apple's 60 s, the local helper's 120 s). The broker doesn't keep anything alive: a model with queued work isn't idle, because the next request comes within its rest.
- **Swapping models on the local engine** happens only at a pick that chooses another model (§4 step 4 keeps it rare). The swap is the engine's own load, unchanged.
- **Release** (the Models page removing a model, an engine's stop switch, `service::release_engines`): the actor lets the running generation end, or stops it if it is the model being removed, fails what waits for that model with its route's failure, then calls `release` on the worker.

### 6. Lanes 3 and 4: paused while the Mac is busy, low QoS, a duty cycle

**The pause** (`pause.rs`, pure over facts the machine monitor already reads, `machine_health`):

| Fact | Lane 3 | Lane 4 |
|---|---|---|
| Low Power Mode, or the low-battery warning | paused | paused |
| On battery below 20 % | runs | paused |
| Thermal Serious | runs | paused |
| Thermal Critical | paused | paused |
| Memory pressure Warning | runs (Apple); paused (local model) | paused |
| Memory pressure Critical | paused | paused |
| Other work's CPU over 50 % of all cores, over the last minute | runs | paused, resumes below 35 % |

- **"Other work's CPU"** is the whole-Mac figure from `machine_health`'s series, sampled only while no generation of ours runs, so our own model doesn't pause itself.
- **A paused lane keeps its queue.** Its waiters keep their deadlines; a feed line past its deadline leaves as today's skip (ADR-0033 §7). Bot's background jobs pause between steps (ADR-0040 §6).
- **ADR-0034 §4.3's per-job skip rules stay** with the jobs, checked before they submit; this table is the lane's floor under them.
- **Lanes 1 and 2 never pause** for these facts: the user asked (ADR-0034 §4.3's reasoning), except where a job's own rule says it waits (Thermal Critical, the local model under memory pressure).

**Low QoS:** the workers and the actor run at the lowest priority, as `ticks.rs` and the scheduler's pool do; the Apple helper already runs at utility QoS. A generation's cost is the helper's, so the broker's real lever is **when** lanes 3 and 4 run:

**The duty cycle (the idle-CPU budget):** after a lane-4 generation, lane 4 rests three times as long as that generation took (at most 25 % of wall time on the model); lane 3 rests as long as it took (at most 50 %). Lanes 1 and 2 never rest. A rest ends early for nothing: it is the budget. ADR-0033 §7's bar holds: the app's idle CPU is back within the noise two minutes after a burst.

**Amendment (2026-11-30, after step 6's real-model run): a burst allowance, and no lost lines.** The real run showed the duty cycle stretching a 50-turn burst to about 10 minutes, while a feed line and a review wait at most 6 s (`LINES_WAIT`) and a timed-out summary was cached as "none", so most of a burst's feed summaries were lost for good. Two changes, both in the broker and its callers:
- **The duty cycle limits sustained load, not a burst.** Each of lanes 3 and 4 holds a token bucket of generation time: up to 60 s of model time (`BURST_ALLOWANCE`) runs back to back, and the bucket refills at the lane's duty rate (lane 4 one second per three of wall time, lane 3 one per one). A burst of feed lines after a pool's round runs at full speed; only a backlog that outlasts the allowance rests. The busy-Mac pauses above still apply before any of it, and the idle bar is unchanged (the bucket refills only while the lane waits).
- **A missed wait is not an answer.** When a caller's wait ends before its piece runs, the request stays in its lane and finishes; its result lands in the cache and reaches the window by its event (the feed's line, a review's line), so the post shows its line when it arrives. Only a kept line or a refusal is cached; a timeout is never cached as "none".
Tests: a 50-piece lane-4 burst on the fake engine finishes within its allowance at full rate, and a backlog past it rests at the duty rate; a summary whose caller stopped waiting still lands and is shown; the real-model run records how many of the burst's lines were shown and when.

**Idle (ADR-0039 §2) reads the broker:** idle means no generation running and nothing waiting in lanes 1 to 3, plus the power facts as today. Lane 4 waiting doesn't make the Mac un-idle: maintenance and feed lines are both background work, and maintenance stops at its next batch when an AI job arrives (`RunCtx::busy`, now the broker's "lane 1 or 2 waiting or running").

### 7. Status for the window: what runs and what waits, in plain job names

```rust
pub struct BrokerStatus {
    pub running: Option<RunView>,         // job, owner, lane, model, started_ms, waited_ms
    pub waiting: Vec<WaitView>,           // job, owner, lane, model, since_ms; at most 20, by pick order
    pub waiting_total: u32,
    pub paused: Vec<(Lane, PauseWhy)>,    // a code: low_power, busy_mac, too_hot, memory, battery
    pub models: Vec<ModelView>,           // model id, warm or not, last answered
    pub today: AiUsageInfo,               // answers and tokens, counted here for every job
}
```

- **The window is told** by one event, `AppEvent::AiBrokerChanged`, at most 4 times a second; it reads `ai_broker_status` then. Changes inside a burst are folded into the last.
- **The Models card** (`ModelsBotCard.tsx`) gains one line under the model: "Answering: Bot" or "Writing a feed summary", and "Waiting: 2 feed summaries, the digest". Paused lanes say why ("Background work waits while this Mac is busy").
- **Bot's header** shows "Waiting for the feed summary to finish" when its own question waits more than a second.
- **The words are the window's** (the words module), keyed by `AiJob` and `PauseWhy`: plain job names, never an engine's or a model's internal name (the existing lint), never a lane number.
- **`ai_engine_status` keeps its shape:** its phase now comes from the broker (Answering while a generation runs on that model, Starting during a start), so the Models card and Bot's header don't change for this step.

**Today's counts and the AI log move into the broker:** every generation adds to today's answers and tokens (the engine's count, else the labelled estimate), whichever job asked; Bot's answers are counted too (today only `LiveJob`'s were). The log gains `broker.ran` (job, lane, model, waited ms, ran ms, outcome code) and `broker.left` (job, lane, why: cancelled or deadline, waited ms), codes and numbers only (ADR-0037 §6's no-text rule), on a new stream `broker`. These carry the measured waits D-163's proof asks for.

### 8. Enforced: features can't reach an engine

**By visibility, at compile time:**
- `engines::Registry::respond`, `start` and `release` take a `&BrokerSeal` argument. `BrokerSeal` is a unit struct whose only constructor is private to `broker/`, so code anywhere else can't call them. `cards` and `probe` stay open: they are pure facts and a probe, not generation.
- `Service.engines` becomes private to `features::ai`; `run::generate_on` and `service::respond_for` are removed; `LiveJob` and `bot::model::Live` become thin adapters that submit and wait (their traits `JobModel` and `BotModel` are unchanged, so the features and their fakes don't move).
- `run::Timed` is replaced by `broker::standalone(engine)`: a broker over one engine for the harness rounds, so even the examples go through the same queue code.

**By lint,** because `AiEngine` is a public trait and an engine can be constructed: `scripts/ai_broker_lint.py`, built like `tool_literal_lint.py` (same exemptions: test code, generated code, comments), run in `just verify-static`. It fails:
- a call of `.respond(`, `.start(` or `.release(` on anything typed or named as an engine, or a mention of `AiEngine`, `engines::Registry` or an engine's constructor (`Apple::new`, `Local::new` and their `with_*`), **outside** `features/ai/engines/` and `features/ai/broker/`;
- a new thread or task that names a helper's program (`juggler-apple-ai`, `juggler-local-ai`) outside `features/ai/engines/`.

It has no allowlist, like the engine-name rule: a hit anywhere else fails. Its `--selftest` seeds a tree with each pattern.

### 9. In-process now; the same API as a launchd daemon later (D-52)

**In-process now, because:**
- the model helpers already isolate the model (their own processes, sandboxed, no network, ADR-0033 §4);
- a daemon would be a second signed and notarised binary with its own launch item, an IPC surface to secure, and a new OS prompt to prime (PAT-OSP) for no user-visible gain today;
- the tools ADR-0040 runs read the app's own data and must stay in the app.

**Shaped to move out without changing callers:**
- Callers hold `Arc<dyn BrokerApi>`, never `Broker`.
- Every type that crosses the API (`AiRequest`, `Request`, `Generated`, `BrokerStatus`, `BrokerEvent`, `AiFailure`) is owned data with `Serialize` and `Deserialize`. No callbacks, no references, no closures. `Stop` crosses as its ticket: cancelling is `cancel(ticket)`, which the in-process broker maps to the flag.
- **Tools never run in the broker.** A step that calls tools returns them to the caller (ADR-0040 §3); the caller runs them and submits the next step. So moving the broker out moves no data access.
- **Later:** a `juggler-ai` launchd agent speaks these messages over the per-edition local socket and key that the agent bridge uses (ADR-0020), and a `BrokerClient` implements `BrokerApi` over it. The CLI, the MCP connector, and the Windows and Linux builds (a service or a user unit behind the same seam, D-52) get one queue for the Mac. That move needs its own ADR and is not built now.

### 10. Windows and Linux (D-52)

The broker has no OS code: the pause reads `machine_health`'s facts through their existing seams, and an OS that can't say a fact (thermal state) reads it as fine, never as paused for good. The engines' own availability is unchanged.

### 11. Tests

**In code, with fake engines** (each counts starts and generations and can be told how long to take):
- `a_question_jumps_a_full_background_queue`: 30 lane-4 requests queued, one running; a lane-1 request runs next, after only the running one.
- `one_model_never_loads_twice`: 20 requests for one cold model from 8 threads at once; one start, 20 generations.
- `a_cancelled_waiter_frees_its_slot`: cancel the second of three waiters; it returns stopped at once, the third runs next, the engine never saw the second.
- `a_late_waiter_never_starts`: a deadline passed in the queue is `TimedOut`, never handed to the engine.
- `background_pieces_are_capped`: a lane 3 or 4 request asking for more than `BG_OUTPUT_MAX` is refused by the broker with a typed error (its caller must split it); a question behind a full background queue waits for at most one capped piece.
- `an_agent_lets_questions_through`: a fake agent submits one step at a time for 10 simulated minutes (the clock is passed in) while questions arrive every 20 s; each question waits at most one generation.
- `lane_four_ages_but_never_passes_lane_one`, `owners_take_turns`, `the_warm_model_goes_first_up_to_four`, `lane_one_takes_a_cold_model`: the pure rule, with property tests over random arrivals (no request waits past its aging bound while lanes 1 and 2 are empty).
- `busy_mac_pauses_lanes_three_and_four` with each row of §6's table, and the duty cycle's rest.
- `stop_during_generation_reaches_the_engine` and leaves the status Idle, not Failed (as AJ-E3804 R3 today).
- `every_generation_is_counted_once` and `broker_log_holds_no_text` (walks the payload types, fails on a `String` field, as ADR-0037 §6's test).
- `scripts/ai_broker_lint.py --selftest` in `verify-static`.

**On the reference Mac** (`scripts/qa/ai_broker_real.sh <version>`, a new step of the real-model gate): the real Apple model with Bot asking 10 questions while the feed writes lines for a burst of 50 turn ends and the digest runs. Reported per lane: waits (median, p95, max), generations, the one start, and the CPU two minutes after. **Pass:** a question's wait while the feed and the digest are busy is at most 3 s at p95 (p50 recorded beside it, §4's cap and target), and no lane 3 or 4 request ran past `BG_OUTPUT_MAX`; no second start; no lane-4 generation while the Mac was marked busy; idle CPU back within the noise. Opus reads the report before it is recorded.

## Alternatives considered

- **Keep the mutexes, add a priority hint:** a lock can't reorder its waiters, can't drop a cancelled one, and can't show a queue. Rejected by D-163.
- **A launchd daemon now:** a second signed binary, an IPC surface and an OS prompt, for a queue that only the app uses today. §9 keeps the door open at no cost.
- **ADR-0034 §4's "interactive stops background":** amended by D-163; with one-step submissions and one-second generations, waiting is cheaper than throwing work away.
- **A thread pool with N generations at once:** two models at once on a shared Mac costs memory and GPU; Apple's helper serialises anyway. One at a time until measured otherwise.
- **Per-feature queues** (the feed's own, Bot's own): exactly the duplication D-163 removes.

## Consequences

- A typed question is never stuck behind background work longer than one generation.
- One place counts tokens, logs model use and answers "what is AI Juggler's model doing now?", for the user and for us.
- ADR-0040's loop, sub-agents and background jobs get fairness and pausing for free.
- Every AI caller now waits on a ticket instead of holding an engine; a caller that used to run in parallel with another engine (Apple and the local model at once) now waits its turn. Accepted: it is what "one queue" means.
- One more thread (two with a worker), lazily started; nothing runs while the queue is empty.
- The harness rounds change from `Timed` to `broker::standalone`; their numbers stay comparable (the same engine call, one queue in front).

## Order of work

These come first in the combined order with ADR-0040 (its §13 continues the numbering). Each step builds and passes its tests alone.

1. **The pure rule** (`broker/queue.rs`, `broker/pause.rs`): lanes, aging, owners, the warm model, deadlines, the pause table, the duty cycle. Property tests. Nothing calls it yet.
2. **The actor, the workers and the API** over the existing registry; `BrokerSeal` on `respond`, `start` and `release`; `generate_on`'s body moves in; `LiveJob` and `bot::model::Live` submit and wait; `respond_for` removed; `Timed` becomes `broker::standalone`. Every job gets its lane (§3's table). Today's counts and the log move in. The fake-engine tests of §11.
3. **Idle reads the broker** (`schedule/idle.rs`, `RunCtx::busy`); `run::busy` removed.
4. **Status for the window:** `ai_broker_status`, `AppEvent::AiBrokerChanged`, the Models card's line and Bot's waiting line (words only, the existing card and header).
5. **The lint** (`scripts/ai_broker_lint.py` and its self-test) in `just verify-static`.
6. **The real-model concurrency run** (`scripts/qa/ai_broker_real.sh`) and its report, read by Opus.
