//! ADR-0040 §1 and §2 (AJ-E3836, D-162): Bot as an agent harness. **One
//! loop: the model plans, calls tools, reads and answers**, within its
//! budgets; code runs the tools and checks the answer.
//!
//! | File | What it holds |
//! |---|---|
//! | `mod.rs` | [`run`]: steps, stop conditions, the ref table, the scratchpad and summaries |
//! | [`budget`] | the budgets per run kind (§2.2) |
//! | [`protocol`] | what a step offers, the JSON protocol's shape, reading calls (§4) |
//! | [`prompt`] | the instructions and sections, results framed and summarised by code (§2.4, §2.5) |
//! | [`answer`] | the final answer's check (§2.6) |
//!
//! **Each step is one broker request** (ADR-0041 §2): the loop submits a
//! step, waits on its ticket, runs the tools here, and submits the next,
//! so a question in lane 1 runs between any agent's steps and tools never
//! run inside the broker. **The context is rebuilt every step**
//! (ADR-0038 §5) under the `BotStep` budget row
//! ([`crate::features::ai::context::BOT_STEP`]).
//!
//! Persisting steps and telling the window are the caller's
//! ([`RunSink`]): nothing here writes (`scripts/bot_tools_lint.py`).

pub mod answer;
pub mod asked;
pub mod budget;
mod counted;
mod debugged;
pub mod did;
mod disclaims;
mod ending;
mod fields;
pub(crate) mod found;
pub mod given;
mod handed;
mod in_front;
pub mod judged;
mod mend;
pub(crate) mod own_schedule;
mod partial;
pub mod prompt;
pub mod protocol;
pub mod queried;
pub(crate) mod read_back;
pub(crate) mod resort;
mod room;
pub mod run_on;
mod seeded;
mod usage_said;
use seeded::ranked_text;
pub mod sense;
mod skipped;
mod subs;
pub use seeded::Place;

#[cfg(test)]
mod memory_request_tests;
#[cfg(test)]
mod no_routing_tests;
#[cfg(test)]
mod request_shape_tests;
#[cfg(test)]
pub(crate) mod run12_tests;
#[cfg(test)]
mod seeding_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod thread_tests;
#[cfg(test)]
mod tiers_tests;
#[cfg(test)]
mod typed_request_tests;
#[cfg(test)]
mod usage_claims_tests;

use std::time::Instant;

use juggler_core::storage::memory::SecretScan as _;
use serde::Serialize;

use self::answer::Checked;
use self::budget::{Budget, Reached, RunKind, Used};
use self::given::{cut_bytes, masked_args};
use self::protocol::{ANSWER, DELEGATE, Holds, NOTE, Offered, START_JOB};
use crate::features::ai::broker::{BG_OUTPUT_MAX, Lane};
use crate::features::ai::context::{self, BOT_STEP, Piece};
use crate::features::ai::engine::{Decoding, Request, Stop, ToolCallDraft, ToolProtocol};
use crate::features::ai::run::{AiFailure, estimate};
use crate::features::ai::tools::reads::Reads;
use crate::features::ai::tools::registry::ToolRegistry;
use crate::features::ai::tools::{ConfirmDraft, Issued, RefTable, StepLine, ToolError};
use crate::features::bot::dto::BotLang;
use crate::features::bot::environment::Environment;
use crate::features::bot::model::BotModel;
use crate::features::bot::usage::Verdict;

/// What a run works toward.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Goal {
    /// The user's question (secrets masked; at most 600 characters), or a
    /// sub-agent's task.
    pub question: String,
    /// Its language.
    pub lang: BotLang,
    /// Its chips (`@1` first).
    pub chips: Vec<Issued>,
    /// ADR-0037 §5.4's ledger of the turns before the thread's recent
    /// ones, newest first.
    pub conversation: Vec<String>,
    /// 0.5.7: what the conversation carries (the last exchanges and the
    /// records talked about, as they are now): the first section of every
    /// step, above the screen ([`crate::features::bot::talked`]).
    pub thread: crate::features::bot::talked::Thread,
    /// 0.5.6: where the user asked from, as lines (the screen, its scope,
    /// at most [`given::HERE_MAX`] visible records); none for a report or
    /// a sub-agent.
    pub here: Vec<String>,
    /// 0.5.6: the screen asked from, its filter, and the record it is
    /// about, as the smart context's seeding reads them ([`crate::features::bot::seed`]).
    pub place: Place,
    /// 0.5.7: the smart context code gives a run that isn't a question (a
    /// report's lines, each naming its records by handle); when set, it is
    /// sent in the question's read's place, so the app's own goal words
    /// ("Report on 9:00 to 13:00") don't bring in Bot's facts about
    /// reports (Apple's model recited them, 0.5.7 item 1).
    pub context: Vec<String>,
}

/// The most characters a goal keeps.
pub const GOAL_MAX: usize = 600;

/// What a run may reach.
pub struct RunCx<'a> {
    /// The read-only services.
    pub reads: &'a dyn Reads,
    /// The tools.
    pub registry: &'a ToolRegistry,
    /// What started it.
    pub kind: RunKind,
    /// The lane of its steps (`None`: the question's own rule, its first
    /// step in lane 1 and the rest in lane 2).
    pub lane: Option<Lane>,
    /// The engine runs on this computer.
    pub on_device: bool,
    /// Last messages is on.
    pub last_messages: bool,
    /// Now, epoch ms (the records' clock).
    pub now_ms: i64,
    /// The run's stop.
    pub stop: &'a Stop,
    /// The user's own words in this topic, newest last.
    pub user_words: &'a [String],
    /// Draft tools may be offered: the window can show a run's draft as
    /// its confirm card (D-127: never an option the setup can't use).
    pub drafts: bool,
    /// Its budget row when not its kind's (ADR-0042 §4.1: a report's).
    pub budget: Option<Budget>,
    /// How long the user had already waited when a chat turn's run
    /// started (from their send: the turn's setup and reads): its wall
    /// counts from the send ([`budget::TURN`]); 0 for every other run.
    pub waited_ms: u64,
}

/// A step's kind (ADR-0040 §2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StepKind {
    /// One generation.
    Model,
    /// One tool call.
    Tool,
    /// A sub-agent.
    Sub,
    /// A scratchpad entry.
    Note,
    /// The final draft and its verdict.
    Answer,
    /// A background job paused.
    Wait,
    /// Stop, a budget, a failure.
    Stop,
}

impl StepKind {
    /// Its word in storage.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::Tool => "tool",
            Self::Sub => "sub",
            Self::Note => "note",
            Self::Answer => "answer",
            Self::Wait => "wait",
            Self::Stop => "stop",
        }
    }
}

/// One step as it ended: what the step list and a resume read.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct StepRecord {
    /// Its place in the run, from 1.
    pub seq: u32,
    /// What it was.
    pub kind: Option<StepKind>,
    /// A tool's name.
    pub tool: Option<String>,
    /// Its validated arguments, secrets masked, at most 2 KB.
    pub args: Option<String>,
    /// How it ended (`ok`, `calls`, `answer`, `malformed`, `bad_args`, …).
    pub outcome: String,
    /// The handles it returned or cited.
    pub refs: Vec<String>,
    /// Records it returned, in all.
    pub count: Option<u32>,
    /// The code-written result summary.
    pub summary: Option<String>,
    /// Tokens read, by the engine's count or the estimate.
    pub tokens_in: Option<u32>,
    /// Tokens written.
    pub tokens_out: Option<u32>,
    /// How long it took.
    pub ms: u64,
    /// It read agent-written text.
    pub untrusted: bool,
    /// The step list's words.
    pub line: StepLine,
}

/// Where each step goes as it ends (the store, the window's events).
pub trait RunSink {
    /// A step ended.
    fn step(&mut self, step: &StepRecord) {
        let _ = step;
    }
}

/// A sink that keeps nothing.
pub struct NoSink;

impl RunSink for NoSink {}

/// How a run ended (ADR-0040 §2.3).
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// An answer passed the check.
    Answered(Checked),
    /// The answer failed its check twice: the ladder ("I couldn't write
    /// an answer I could check") with what was checked.
    Unchecked(&'static str),
    /// A budget was reached on work that isn't long, and the forced answer
    /// failed: "I couldn't finish within this answer's steps".
    Budget(Reached),
    /// Long work: the background job's confirm card ("This needs longer.
    /// Keep working on it in the background?").
    OfferJob,
    /// The user's Stop.
    Stopped,
    /// The engine failed.
    Failed(AiFailure),
    /// No budget row fits the engine's window: the single-shot path
    /// answers (§8).
    NoRow,
    /// A background job's slice used its share (§6.3): the job goes on in
    /// its next slice, everything a step reads kept.
    Sliced,
    /// A background job's step waited past its ticket's deadline (lane 4
    /// paused while the Mac is busy, §6.3): the job pauses, not fails.
    Paused,
}

impl Outcome {
    /// Its code, for the run row and the log.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Answered(_) => "answered",
            Self::Unchecked(_) => "dont_know",
            Self::Budget(_) => "budget",
            Self::OfferJob => "offer_job",
            Self::Stopped => "stopped",
            Self::Failed(_) => "failed",
            Self::NoRow => "no_row",
            Self::Sliced => "sliced",
            Self::Paused => "paused",
        }
    }
}

/// What a run gives back.
#[derive(Clone, Debug)]
pub struct RunEnd {
    /// How it ended.
    pub outcome: Outcome,
    /// Its steps, in order.
    pub steps: Vec<StepRecord>,
    /// What it used.
    pub used: Used,
    /// Distinct records its tools returned ("Checked against N records").
    pub records_checked: u32,
    /// The ref table at the end (every issued row, as last read).
    pub refs: RefTable,
    /// The model's display name, from the engine.
    pub model_name: Option<String>,
    /// A Draft tool's card.
    pub draft: Option<ConfirmDraft>,
    /// The scratchpad at the end (a sliced job keeps it for its next
    /// slice; emptied when the run ends).
    pub notes: Vec<Note>,
    /// When the run asked, and the hours its records' times are said in:
    /// code's found lines say a record's times as the run did (0.5.10,
    /// run 13).
    pub now_ms: i64,
    /// See [`Self::now_ms`].
    pub offset_hours: i64,
    /// The turn's language: the last resort's lead line is in it.
    pub lang: BotLang,
    /// 0.5.11 (no keyword routing): the kinds and states the model's own
    /// tool calls asked for, in the order first asked.
    pub queried_kinds: Vec<queried::Queried>,
    /// Bot v3 §3.6: the lines the last request gave that hold a figure,
    /// each with where it came from, kept on the conversation's thread
    /// ([`crate::features::bot::given_before`]).
    pub given: Vec<crate::features::bot::given_before::GivenBefore>,
}

/// A note in the scratchpad (§2.5): working memory, never evidence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct Note {
    /// At most 200 characters, through the secret pass and the guard.
    pub text: String,
    /// The handles it came from.
    pub refs: Vec<String>,
}

/// The most characters a note keeps.
pub const NOTE_MAX: usize = 200;

/// A call past this many times its timeout is `TimedOut` (the result
/// dropped, the tool taken out of the offer).
const TIMEOUT_GRACE: u32 = 5;

/// Two steps in a row with no new record, fact or note end the run as a
/// budget does (0.5.6, the gate: a small model re-reading one record five
/// times took 17 s to its answer).
const NO_PROGRESS: u32 = 2;

/// A background job's slice (§6.3): steps run until this much work, then
/// the job re-arms its schedule and goes on in the next slice, so no
/// scheduler worker is held for the whole job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slice {
    /// Model steps in one slice.
    pub steps: u32,
    /// Milliseconds of work in one slice.
    pub ms: u64,
}

/// §6.3's slice: 8 model steps or 60 s of work.
pub const SLICE: Slice = Slice {
    steps: 8,
    ms: 60_000,
};

/// What a run carries from one slice to the next (§6.4): everything a
/// step reads, rebuilt from the job's row and its steps, since the
/// context is rebuilt every step anyway.
#[derive(Clone, Debug, Default)]
pub struct Carried {
    /// The ref table: the chips and every row issued, in order.
    pub refs: RefTable,
    /// The scratchpad.
    pub notes: Vec<Note>,
    /// Earlier results' code-written summaries, oldest first.
    pub earlier: Vec<String>,
    /// One code-written line per earlier step, oldest first.
    pub ledger: Vec<String>,
    /// The calls that ran: name, arguments, times asked, summary.
    pub seen: Vec<(String, String, u32, String)>,
    /// What the run used so far.
    pub used: Used,
    /// Steps already kept (the next step's number follows them).
    pub done: u32,
    /// The last step kept is a `wait`: a pause writes no second one.
    pub waiting: bool,
}

/// The run's state.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts about one run (each read on its own), not a state machine"
)]
struct Run<'a, 'm> {
    cx: &'a RunCx<'a>,
    model: &'m dyn BotModel,
    goal: &'a Goal,
    budget: Budget,
    window: u32,
    row: &'static context::BudgetRow,
    refs: RefTable,
    notes: Vec<Note>,
    last: Vec<String>,
    earlier: Vec<String>,
    pending: Vec<String>,
    ledger: Vec<String>,
    seen: Vec<(String, String, u32, String)>,
    failures: Vec<(String, u32)>,
    out: Vec<String>,
    removed: Vec<String>,
    usage: Option<Verdict>,
    counts: Vec<crate::features::bot::count::Count>,
    /// 0.5.7: how many of [`Self::counts`] the capability card made at the
    /// start (counts after them are reads).
    card_counts: usize,
    card: Vec<String>,
    /// 0.5.7: the thread's lines, the first section of every step.
    thread: given::ThreadLines,
    /// The handles the needs line was given before any step: context,
    /// not records checked, until a tool returns them.
    pre_issued: Vec<String>,
    /// 0.5.7: the last step's results didn't fit whole (items cut or a
    /// result section dropped): the work is too big for one call.
    crowded: std::cell::Cell<bool>,
    /// 0.5.7: the question's meaning against the smart context's
    /// sections, for the run (never kept after it).
    meaning: Option<crate::features::bot::meaning::Meaning>,
    /// 0.5.7: what the answer check read of the drafts' meaning and
    /// language, for this turn only ([`sense`]).
    sensed: sense::Kept,
    /// Every handle a tool returned in this run.
    read: std::collections::HashSet<String>,
    /// 0.5.7 (must 24): a spend read answered in this run.
    spend_read: bool,
    /// 0.5.7 ship bar: a read was refused, and one came back empty, this
    /// run ([`answer::CheckCx::zero_unread`]).
    read_refused: bool,
    read_empty: bool,
    /// 0.5.6 finding 4b: the handles a plain answer's linked rows are, when
    /// it names none: the latest `records` result's, or what needs the
    /// user (its line's records).
    listed: Vec<String>,
    world: Vec<String>,
    you: Vec<crate::features::bot::keyed::Keyed>,
    /// 0.5.11 (item 7): what the last resort may link of the user.
    known: seeded::Known,
    /// Bot v3 §3.1: `<now>`'s facts besides the clock, read once a run.
    now_facts: Vec<String>,
    shown: String,
    /// 0.5.10: the send-back note as the last request placed it (its quoted
    /// draft perhaps shortened), so what was sent leaves exactly it out.
    note_sent: std::cell::RefCell<Option<String>>,
    engine_name: Option<String>,
    facts_read: Vec<String>,
    used: Used,
    steps: Vec<StepRecord>,
    no_progress: u32,
    /// 0.5.6: every fact line (and verdict) a tool has given this run; a
    /// step reading a new one made progress (the fixed tools read by words, so new facts
    /// can come without a new record).
    facts_seen: std::collections::HashSet<String>,
    new_facts: bool,
    /// What the model is told before its one retry (a tone send-back
    /// quotes its draft and names what to change).
    retry: Option<String>,
    /// The first draft, checked with the tone checks off: what a
    /// sub-agent's, background job's or report's run ends on when its
    /// retry fails (never a chat turn's, 0.5.9).
    fallback: Option<Checked>,
    /// A draft was refused this run (the next refusal ends it).
    answer_failed: bool,
    /// Bot v3 §3.6: the redrafts a chat turn has left, shared by the
    /// check, the tiers, the run-on and the output cap.
    redrafts_left: u8,
    /// Bot v3 §3.6: a chat turn's drafts with no hard fault, in order.
    kept: Vec<ending::Kept>,
    /// Bot v3 §3.6: every `answer` call of a chat turn, in order (the
    /// last resort's records).
    drafts_seen: Vec<serde_json::Value>,
    /// Bot v3 §3.6: the run-on was asked about (once a turn).
    asked_run_on: bool,
    /// 0.5.7: the draft sent back needs only rewording, so the next step
    /// is its one redraft, no more reads.
    redraft_only: bool,
    /// 0.5.7: the first draft sent back, whose passing sentences a
    /// question may still show.
    first_draft: Option<serde_json::Value>,
    called_tools: bool,
    model_name: Option<String>,
    draft: Option<ConfirmDraft>,
    sub_records: Vec<(crate::features::ai::tools::RefKind, String)>,
    protocol: ToolProtocol,
    /// 0.5.11: the answering model's adapter, if any ([`prompt::tuning`]).
    adapter: Option<&'static crate::features::ai::engines::adapters::ModelAdapter>,
    /// 0.5.11: the turn's meaning is clearly aside ([`sense::clearly_aside`]).
    aside: bool,
    slice: Option<Slice>,
    slice_steps: u32,
    slice_started: Instant,
    done: u32,
    waiting: bool,
    /// 0.5.11 (no keyword routing): the kinds and states the model's own
    /// tool calls asked for ([`queried::of_call`]).
    queried_kinds: Vec<queried::Queried>,
}

/// Bot v3 §3.6: what a step cut off at the output cap is told.
pub const SAY_IT_SHORTER: &str = "Your last step was cut off: it ran past the length one step may take. Say it shorter: the same answer in fewer words, or one tool call.";

/// The most characters a sub-agent's task keeps.
pub const TASK_MAX: usize = 300;

/// The most refs a sub-agent is given.
pub const TASK_REFS: usize = 5;

/// Runs `goal` to its end (ADR-0040 §2).
pub fn run(cx: &RunCx<'_>, goal: &Goal, model: &dyn BotModel, sink: &mut dyn RunSink) -> RunEnd {
    let carried = Carried {
        refs: RefTable::with_chips(goal.chips.clone()),
        ..Carried::default()
    };
    run_from(cx, goal, model, sink, carried, None)
}

/// Runs `goal` on from `carried` (§6.4): to its end, or, with a `slice`,
/// until the slice's share is used ([`Outcome::Sliced`]) or its step
/// waited past its deadline ([`Outcome::Paused`]).
#[expect(
    clippy::too_many_lines,
    reason = "one run in order: its budget, its steps, then its end"
)]
pub fn run_from(
    cx: &RunCx<'_>,
    goal: &Goal,
    model: &dyn BotModel,
    sink: &mut dyn RunSink,
    carried: Carried,
    slice: Option<Slice>,
) -> RunEnd {
    // The reviewer (2026-12-23): everything between the send and the
    // first step counts once, the capability card (9 s cold) and the
    // smart context included.
    let started = Instant::now();
    // A measured run's slow start (the reviewer, 2026-12-23): a cold
    // card or context, slept for real, so the wall's count and the real
    // time both carry it. A test's switch only: no build reads it.
    #[cfg(test)]
    if let Some(ms) = std::env::var("AIJ_BOT_SLOW_START_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|_| cx.kind == RunKind::Turn)
    {
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }
    let window = model.status().context_tokens.unwrap_or(0);
    let Ok(row) = context::row_for(&BOT_STEP, window) else {
        return RunEnd::without_row(carried, cx.now_ms, goal.lang);
    };
    let mut run = Run {
        cx,
        model,
        goal,
        budget: cx.budget.unwrap_or_else(|| Budget::of(cx.kind)).held(),
        window,
        row,
        refs: carried.refs,
        notes: carried.notes,
        last: Vec::new(),
        earlier: carried.earlier,
        pending: Vec::new(),
        ledger: carried.ledger,
        seen: carried.seen,
        failures: Vec::new(),
        out: Vec::new(),
        removed: Vec::new(),
        usage: None,
        counts: Vec::new(),
        card_counts: 0,
        card: Vec::new(),
        thread: given::ThreadLines::default(),
        pre_issued: Vec::new(),
        crowded: std::cell::Cell::new(false),
        meaning: None,
        sensed: sense::Kept::default(),
        read: std::collections::HashSet::new(),
        spend_read: false,
        read_refused: false,
        read_empty: false,
        listed: Vec::new(),
        world: Vec::new(),
        shown: String::new(),
        note_sent: std::cell::RefCell::new(None),
        engine_name: None,
        facts_read: Vec::new(),
        used: carried.used,
        steps: Vec::new(),
        no_progress: 0,
        facts_seen: std::collections::HashSet::new(),
        new_facts: false,
        retry: None,
        fallback: None,
        answer_failed: false,
        redrafts_left: ending::REDRAFTS,
        kept: Vec::new(),
        drafts_seen: Vec::new(),
        asked_run_on: false,
        redraft_only: false,
        first_draft: None,
        you: Vec::new(),
        known: seeded::Known::default(),
        now_facts: Vec::new(),
        called_tools: false,
        model_name: None,
        draft: None,
        sub_records: Vec::new(),
        protocol: model.tool_protocol(),
        adapter: crate::features::ai::engines::adapters::for_model(
            model.status().model_id.as_deref(),
        ),
        slice,
        slice_steps: 0,
        slice_started: Instant::now(),
        done: carried.done,
        waiting: carried.waiting,
        queried_kinds: Vec::new(),
        aside: false,
    };
    // 0.5.5 J22 §2.2: the capability card, counted once by code at the
    // start; its counts are checked as `count`'s are.
    let (card, counted) = crate::features::bot::tools::count::card(cx.reads, goal.lang);
    run.card = card;
    run.counts.extend(counted);
    run.card_counts = run.counts.len();
    // 0.5.6: the model Bot runs on now is a given fact ("which model are
    // you" is answered from it, never guessed).
    run.engine_name = model.status().model_name.filter(|n| !n.trim().is_empty());
    if let Some(name) = &run.engine_name {
        let on = if cx.on_device {
            ", on this computer"
        } else {
            ""
        };
        run.card.push(format!("Bot runs on: {name}{on}."));
    }
    run.gather(sink);
    // The coordinator (2026-12-23): a chat turn's wall counts from the
    // user's send: what came before the run, then all of its setup.
    if cx.kind == RunKind::Turn {
        run.used.ms = run
            .used
            .ms
            .saturating_add(cx.waited_ms)
            .saturating_add(elapsed_ms(started));
    }
    crate::features::bot::debug_log::note("context", || run.debug_context());
    let outcome = run.go(sink);
    // The wall's own count at the end, beside the real time since the
    // run began, so a log reader can check the two agree (the reviewer,
    // 2026-12-23).
    crate::features::bot::debug_log::note("run_used", || {
        serde_json::json!({
            "used_ms": run.used.ms,
            "waited_ms": cx.waited_ms,
            "run_ms": elapsed_ms(started),
            "wall_ms": run.budget.wall_ms,
        })
    });
    let offset_hours = run.offset_with(cx.reads.world().ok().as_deref());
    let given = run.given_lines();
    RunEnd {
        now_ms: cx.now_ms,
        offset_hours,
        lang: goal.lang,
        records_checked: run.records_checked(),
        outcome,
        steps: run.steps,
        used: run.used,
        refs: run.refs,
        model_name: run.model_name,
        draft: run.draft,
        notes: run.notes,
        queried_kinds: run.queried_kinds,
        given,
    }
}

/// What a step's calls came to.
enum Next {
    /// Go on to another step.
    Again,
    /// Force the last answer (a third repeat).
    Force,
    /// The run is over.
    Done(Outcome),
}

impl Run<'_, '_> {
    /// The smart context, read once a run and sent on every step (0.5.6):
    /// the question's meaning against every section (0.5.7, north star §1,
    /// from the engine's embeddings; none, or a sub-agent: words alone),
    /// then what the world, the thread, the needs, the answer-ready facts
    /// and Bot's own topics bring in, and the screen's summary if none did.
    fn gather(&mut self, sink: &mut dyn RunSink) {
        let (cx, goal) = (self.cx, self.goal);
        if cx.kind != RunKind::Sub {
            self.meaning = crate::features::bot::meaning::of(
                self.model,
                &crate::features::bot::seed::sections(),
                &ranked_text(goal),
                goal.lang,
            );
        }
        if self.given_only() {
            return;
        }
        self.card_counts();
        self.give_you(sink);
        if cx.kind != RunKind::Sub {
            self.now_facts = cx.reads.now_facts();
        }
        // Bot v3 §3.4: a question whose meaning (embeddings, never a word
        // list) is about the user seeds their own node at full weight.
        let about_user =
            cx.kind != RunKind::Sub && sense::about_user(self.model, &goal.question, goal.lang);
        // 0.5.11: only the request's order and one data line follow it.
        self.aside = cx.kind != RunKind::Sub
            && !about_user
            && sense::clearly_aside(self.model, &goal.question, goal.lang);
        self.world = if goal.context.is_empty() {
            let lines = seeded::smart_context(
                cx,
                goal,
                (self.meaning.as_ref(), about_user, self.row.elastic_room()),
                (&mut self.refs, &mut self.known.held),
            );
            self.give_skipped(sink);
            lines
        } else {
            goal.context.clone()
        };
        self.give_thread();
        self.give_needs(sink);
        let before = self.world.len();
        self.give_ready(sink);
        let ready = self.world[..self.world.len().saturating_sub(before)].to_vec();
        self.give_listing(sink);
        self.give_about(sink);
        self.give_abilities(sink);
        self.give_floor(sink);
        self.passage_up(&ready);
        self.you_beside_memory();
    }

    fn go(&mut self, sink: &mut dyn RunSink) -> Outcome {
        loop {
            if self.cx.stop.stopped() {
                return self.stopped(sink);
            }
            if let Some(slice) = self.slice
                && (self.slice_steps >= slice.steps || elapsed_ms(self.slice_started) >= slice.ms)
            {
                // The earlier results the next slice reads.
                let pending = std::mem::take(&mut self.pending);
                self.earlier.extend(pending);
                return Outcome::Sliced;
            }
            let step_tokens = self.row.window;
            if let Some(reached) = self.used.reached(&self.budget, self.window, step_tokens) {
                // The coordinator (2026-12-23): at a chat turn's wall a
                // kept draft ships; the forced step is only for a turn
                // with none.
                if reached == Reached::Wall
                    && self.cx.kind == RunKind::Turn
                    && !self.kept.is_empty()
                {
                    crate::features::bot::debug_log::note(
                        "wall_kept",
                        || serde_json::json!({ "ms": self.used.ms, "kept": self.kept.len() }),
                    );
                    return self.turn_settled(sink);
                }
                crate::features::bot::debug_log::note(
                    "budget_reached",
                    || serde_json::json!({ "reached": format!("{reached:?}"), "ms": self.used.ms, "kept": self.kept.len() }),
                );
                return self.forced(sink, Some(reached));
            }
            if self.no_progress >= NO_PROGRESS {
                return self.forced(sink, None);
            }
            let holds = Holds {
                window: self.window,
                on_device: self.cx.on_device,
                // 0.5.7 (speed, the bank's run): a sub-agent splits work
                // the run has found, so it is offered once the run has read
                // something. Offered on the first step, Apple's model handed
                // "what needs me" (its answer already in context) to two
                // sub-agents in turn: 39.4 s. On an engine on this computer
                // (one model, one call at a time) only when what it read
                // didn't fit one call: there it delegated to itself
                // ("Summarize what …") and opened records by guessed names.
                delegate: self.cx.kind != RunKind::Sub
                    && self.called_tools
                    && (!self.cx.on_device || self.crowded.get())
                    && self.used.subs < self.budget.subs
                    && self.used.steps.saturating_add(2) < self.budget.steps,
                drafts: self.cx.drafts && self.cx.kind != RunKind::Sub && self.draft.is_none(),
                start_job: false,
                // 0.5.7 (turn budget): a draft sent back for its wording
                // gets one redraft as the next step; reads after a send-back
                // ran the must-pass run's slowest turns (to 41.8 s).
                answer_only: self.redraft_only,
                note: self.cx.kind == RunKind::Background,
            };
            let offered = protocol::offer(self.cx.registry, holds, &self.out);
            let calls = match self.generate(&offered, sink) {
                Ok(calls) => calls,
                // A retry the model failed: a chat turn ends as a failed
                // draft does (never on the refused draft, 0.5.9); another
                // run on its checked first draft.
                Err(Outcome::Failed(failure)) => {
                    if self.cx.kind == RunKind::Turn && self.answer_failed {
                        return self.settled(sink, None, Outcome::Failed(failure));
                    }
                    return self
                        .fallback
                        .take()
                        .map_or(Outcome::Failed(failure), Outcome::Answered);
                }
                Err(done) => return done,
            };
            match self.calls(&calls, &offered, sink) {
                Next::Again => {}
                Next::Force => return self.forced(sink, None),
                Next::Done(outcome) => return outcome,
            }
        }
    }

    /// The coordinator's 60 s bar (2026-12-23): a redraft starts, and the
    /// window says so at once ("Checking the answer and writing it
    /// again"), as a step of the list, never the model's words.
    fn redrafting(&mut self, sink: &mut dyn RunSink) {
        self.record(
            sink,
            StepRecord {
                kind: Some(StepKind::Note),
                outcome: "ok".to_owned(),
                line: StepLine {
                    key: "redrafting",
                    args: Vec::new(),
                },
                ..StepRecord::default()
            },
        );
    }

    fn stopped(&mut self, sink: &mut dyn RunSink) -> Outcome {
        self.record(
            sink,
            StepRecord {
                kind: Some(StepKind::Stop),
                outcome: "stopped".to_owned(),
                ..StepRecord::default()
            },
        );
        Outcome::Stopped
    }

    /// The next step's number, after the steps earlier slices kept.
    fn next_seq(&self) -> u32 {
        u32::try_from(self.steps.len() + 1)
            .unwrap_or(u32::MAX)
            .saturating_add(self.done)
    }

    /// A background job paused (§6.3): one `wait` step, never two in a
    /// row.
    fn paused(&mut self, sink: &mut dyn RunSink) -> Outcome {
        let last = self.steps.last().map(|s| s.kind);
        let waiting = last.map_or(self.waiting, |kind| kind == Some(StepKind::Wait));
        if !waiting {
            self.record(
                sink,
                StepRecord {
                    kind: Some(StepKind::Wait),
                    outcome: "paused".to_owned(),
                    line: StepLine {
                        key: "paused",
                        args: Vec::new(),
                    },
                    ..StepRecord::default()
                },
            );
        }
        let pending = std::mem::take(&mut self.pending);
        self.earlier.extend(pending);
        Outcome::Paused
    }

    fn record(&mut self, sink: &mut dyn RunSink, mut step: StepRecord) {
        step.seq = self.next_seq();
        self.noted_step(&step);
        sink.step(&step);
        self.steps.push(step);
    }

    /// The hours records' times are given in: the clock's zone, else the
    /// world's.
    fn offset_with(&self, world: Option<&crate::features::bot::world::World>) -> i64 {
        self.environment()
            .offset_hours()
            .or_else(|| world.map(|w| w.offset_hours))
            .unwrap_or(0)
    }

    fn environment(&self) -> Environment {
        Environment {
            clock: self.cx.reads.clock(),
            machine: self.cx.reads.machine(),
        }
    }

    /// The step's request: the context rebuilt under the row.
    #[expect(
        clippy::too_many_lines,
        reason = "one request in order: each context piece, then the row's fit"
    )]
    fn request(&self, offered: &[Offered]) -> Result<Request, context::CoreOverflow> {
        let sub = self.cx.kind == RunKind::Sub;
        let mut goal = prompt::goal(&self.goal.question, &self.refs, sub, &self.goal.here);
        if self.aside {
            // 0.5.11: what the turn's meaning read, as a data line (the
            // model still decides what to say and whether to read).
            goal.insert(1, prompt::ASIDE_READ.to_owned());
        }
        // Bot v3 §3.1: `<now>` (time, quiet hours, next report) is its own
        // block beside every question; a word list would miss "is it Friday?".
        let this = self.this_computer_line();
        if let Some(told) = &self.retry {
            // 0.5.10 (the coordinator's decision: on the report loop the
            // briefing question, "Asked about", "Now" and "This Mac" filled
            // Apple's 200-token goal share, and the note went out as a bare
            // "…"): the send-back outranks the goal's other lines. Room
            // comes from the lowest-ranked first, This Mac, then Now's date
            // (its time of day stays), never the question; only the draft
            // quoted inside the note shortens, and a note that still doesn't
            // fit whole goes as it is: the goal is core, and takes the
            // context's droppable room. By budget rank, never by words.
            let share = self.row.share("goal").map_or(0, |s| s.tokens);
            let note = format!("Note from AI Juggler: {told}");
            let (lines, fitted) = given::goal_with_note(&goal, this.as_deref(), &note, share);
            goal = lines;
            goal.push(fitted.clone());
            *self.note_sent.borrow_mut() = Some(fitted);
        } else {
            goal.extend(this);
        }
        let mut notes: Vec<String> = self
            .notes
            .iter()
            .rev()
            .map(|n| {
                if n.refs.is_empty() {
                    format!("- {}", n.text)
                } else {
                    format!("- {} [{}]", n.text, n.refs.join(" "))
                }
            })
            .collect();
        notes.truncate(8);
        let pieces = [
            given::thread_piece(
                &self.thread,
                self.row.share("thread").map_or(0, |s| s.tokens),
            ),
            given::here_piece(
                &self.goal.here,
                self.row.share("here").map_or(0, |s| s.tokens),
            ),
            given::you_piece(&self.you, self.row.share("you").map_or(0, |s| s.tokens)),
            given::now_piece(&self.now_line(), &self.now_facts),
            given::world_piece(&self.world),
            Piece {
                section: "instructions",
                items: vec![prompt::instructions(
                    self.goal.lang,
                    sub,
                    self.protocol == ToolProtocol::Native,
                )],
                ..Piece::default()
            },
            prompt::tuning(self.adapter),
            Piece {
                section: "tools",
                heading: Some("Tools you may call this step:".to_owned()),
                items: protocol::tool_lines(offered, self.protocol),
                // A native engine's framework sends the tools' shapes
                // beside an empty section: their room stays theirs.
                reserve: if self.protocol == ToolProtocol::Native {
                    self.row.share("tools").map_or(0, |s| s.tokens)
                } else {
                    0
                },
                ..Piece::default()
            },
            Piece {
                section: "goal",
                items: goal,
                ..Piece::default()
            },
            asked::card_piece(&self.card),
            Piece {
                section: "scratchpad",
                heading: (!notes.is_empty())
                    .then(|| "Your working notes (not evidence; cite the records):".to_owned()),
                items: notes,
                ..Piece::default()
            },
            Piece {
                section: "last_result",
                items: vec![self.last.join("\n")],
                ..Piece::default()
            },
            Piece {
                section: "ledger",
                heading: Some("Steps so far:".to_owned()),
                items: self.ledger.iter().rev().cloned().collect(),
                ..Piece::default()
            },
            Piece {
                section: "earlier_results",
                heading: Some("Earlier results, summarised by AI Juggler:".to_owned()),
                items: self.earlier.iter().rev().cloned().collect(),
                ..Piece::default()
            },
            Piece {
                section: "conversation",
                heading: Some("Earlier in this conversation:".to_owned()),
                items: self.goal.conversation.clone(),
                ..Piece::default()
            },
        ];
        let assembled = context::assemble(self.row, &pieces)?;
        self.noted_sections(&assembled, &pieces);
        let results = ["last_result", "earlier_results"];
        self.crowded.set(
            assembled
                .cut
                .iter()
                .any(|(section, n)| *n > 0 && results.contains(section))
                || assembled.dropped.iter().any(|s| results.contains(s)),
        );
        let order = prompt::sections(self.aside);
        let mut prompt = if self.aside {
            assembled.text_in(&order)
        } else {
            assembled.text(&order)
        };
        prompt.push_str("\n\nYour next step:");
        let max_tokens = if self.cx.lane.is_some_and(Lane::background) {
            self.row.output.min(BG_OUTPUT_MAX)
        } else {
            self.row.output
        };
        Ok(Request {
            // 0.5.11: tuning's share is spare, last in the row, read here.
            instructions: assembled.text_in(&["instructions", "tuning", "tools"]),
            prompt,
            shape: Some(protocol::step_shape(offered)),
            max_tokens,
            decoding: if self.retry.is_some() {
                Decoding::for_attempt(&self.goal.question, 1)
            } else {
                Decoding::Tested
            },
            tools: Some(protocol::tool_offer(offered, self.protocol)),
        })
    }

    /// One generation: its calls, or the run's end.
    #[expect(
        clippy::too_many_lines,
        reason = "one generation in order: the request, the call, its cut or parse"
    )]
    fn generate(
        &mut self,
        offered: &[Offered],
        sink: &mut dyn RunSink,
    ) -> Result<Vec<ToolCallDraft>, Outcome> {
        let request = self
            .request(offered)
            .map_err(|_| Outcome::Unchecked("core_overflow"))?;
        self.shown.clone_from(&request.prompt);
        crate::features::bot::debug_log::note("request", || self.debug_request(offered, &request));
        let started = Instant::now();
        let generated = self.model.generate_in(&request, self.cx.stop, self.cx.lane);
        self.slice_steps = self.slice_steps.saturating_add(1);
        let generated = match generated {
            Ok(generated) => generated,
            Err(failure) => {
                debugged::failed(failure.code(), elapsed_ms(started));
                if self.cx.stop.stopped() {
                    return Err(self.stopped(sink));
                }
                // §6.3: a background step still waiting at its ticket's
                // deadline (lane 4 paused) pauses the job; the step is
                // asked again in a later slice and isn't counted.
                if self.cx.kind == RunKind::Background && failure == AiFailure::TimedOut {
                    return Err(self.paused(sink));
                }
                self.used.steps = self.used.steps.saturating_add(1);
                self.record(
                    sink,
                    StepRecord {
                        kind: Some(StepKind::Stop),
                        outcome: format!("failed:{}", failure.code()),
                        ms: elapsed_ms(started),
                        ..StepRecord::default()
                    },
                );
                return Err(Outcome::Failed(failure));
            }
        };
        self.used.steps = self.used.steps.saturating_add(1);
        self.model_name = Some(generated.model_name.clone());
        let tokens_in =
            generated.draft.usage.input.unwrap_or_else(|| {
                estimate(&format!("{}{}", request.instructions, request.prompt))
            });
        let tokens_out = generated
            .draft
            .usage
            .output
            .unwrap_or_else(|| estimate(&generated.draft.text));
        self.used.tokens = self
            .used
            .tokens
            .saturating_add(tokens_in)
            .saturating_add(tokens_out);
        self.used.ms = self.used.ms.saturating_add(generated.ms);
        self.noted_draft(&generated, (tokens_in, tokens_out));
        // Bot v3 §3.6: a chat turn's step cut off at the output cap is
        // never read as it stands: it goes back to be said shorter, one of
        // the turn's redrafts; with none left, the turn settles on its
        // kept drafts.
        if self.cx.kind == RunKind::Turn
            && generated.draft.finish == crate::features::ai::engine::Finish::Length
        {
            self.no_progress = self.no_progress.saturating_add(1);
            self.record(
                sink,
                StepRecord {
                    kind: Some(StepKind::Model),
                    outcome: "cut".to_owned(),
                    tokens_in: Some(tokens_in),
                    tokens_out: Some(tokens_out),
                    ms: generated.ms,
                    line: StepLine {
                        key: "thinking",
                        args: Vec::new(),
                    },
                    ..StepRecord::default()
                },
            );
            let again = self.redrafts_left > 0;
            self.redrafts_left = self.redrafts_left.saturating_sub(1);
            crate::features::bot::debug_log::note("cut", || {
                serde_json::json!({
                    "max_tokens": request.max_tokens,
                    "tokens_out": tokens_out,
                    "redraft": again,
                    "redrafts_left": self.redrafts_left,
                })
            });
            if !again {
                return Err(self.turn_settled(sink));
            }
            self.redrafting(sink);
            self.answer_failed = true;
            self.last = vec![SAY_IT_SHORTER.to_owned()];
            return Ok(Vec::new());
        }
        let parsed = protocol::parse_for(&generated.draft, offered, &self.shown);
        // A native engine's answer retyped as JSON is its plain reply.
        let parsed = if self.protocol == ToolProtocol::Native {
            parsed.map(protocol::as_reply)
        } else {
            parsed
        };
        self.record(
            sink,
            StepRecord {
                kind: Some(StepKind::Model),
                outcome: match &parsed {
                    Ok(_) => "calls".to_owned(),
                    Err(malformed) => malformed.code().to_owned(),
                },
                tokens_in: Some(tokens_in),
                tokens_out: Some(tokens_out),
                ms: generated.ms,
                line: StepLine {
                    key: "thinking",
                    args: Vec::new(),
                },
                ..StepRecord::default()
            },
        );
        match parsed {
            Ok(calls) => Ok(calls),
            Err(malformed) => {
                self.used.errors = self.used.errors.saturating_add(1);
                self.no_progress = self.no_progress.saturating_add(1);
                self.last = vec![format!(
                    "Your last step wasn't a valid step ({}): call one to three of the offered tools.",
                    malformed.code()
                )];
                Ok(Vec::new())
            }
        }
    }

    fn calls(
        &mut self,
        calls: &[ToolCallDraft],
        offered: &[Offered],
        sink: &mut dyn RunSink,
    ) -> Next {
        if calls.is_empty() {
            return Next::Again;
        }
        // 0.5.7: an answer beside a read this run hasn't made was written
        // before the result it needs: the reads run, the answer is set
        // aside and the model told so. Beside only repeats, it stands.
        let reads: Vec<ToolCallDraft>;
        let mut aside = false;
        let calls = if let Some(call) = calls.iter().find(|c| c.name == ANSWER) {
            let fresh = calls.iter().any(|c| {
                c.name != ANSWER && offered.iter().any(|o| o.name == c.name) && !self.has_seen(c)
            });
            if !fresh {
                return self.answer(&call.arguments, sink);
            }
            aside = true;
            reads = calls.iter().filter(|c| c.name != ANSWER).cloned().collect();
            reads.as_slice()
        } else {
            calls
        };
        if calls.iter().any(|c| c.name == START_JOB) && offered.iter().any(|o| o.name == START_JOB)
        {
            self.draft = Some(ConfirmDraft::BackgroundJob);
            return Next::Done(Outcome::OfferJob);
        }
        let issued_before = self.refs.issued();
        let notes_before = self.notes.len();
        // The previous step's results become their summaries (§2.5).
        self.last.clear();
        let pending = std::mem::take(&mut self.pending);
        self.earlier.extend(pending);
        self.called_tools = true;
        let mut force = false;
        let mut delegated = 0;
        for call in calls {
            if self.cx.stop.stopped() {
                return Next::Done(self.stopped(sink));
            }
            if !offered.iter().any(|o| o.name == call.name) {
                self.refused(sink, call, &ToolError::NotOffered);
                continue;
            }
            match call.name.as_str() {
                NOTE => self.note(&call.arguments, sink),
                DELEGATE if delegated < self.budget.subs_at_once => {
                    delegated += 1;
                    self.delegate(&call.arguments, sink);
                }
                DELEGATE => self.refused(
                    sink,
                    call,
                    &ToolError::Refused("two sub-agents a step at most"),
                ),
                _ => force |= self.tool(call, sink),
            }
        }
        if aside {
            self.last.push(
                "Your answer came in the same step as a read, before its result, so it was set aside. Answer from the result above, in a step of its own."
                    .to_owned(),
            );
        }
        if self.refs.issued() > issued_before
            || self.notes.len() > notes_before
            || std::mem::take(&mut self.new_facts)
        {
            self.no_progress = 0;
        } else {
            self.no_progress = self.no_progress.saturating_add(1);
        }
        if force { Next::Force } else { Next::Again }
    }

    /// A refused call: said to the model, counted as an error.
    fn refused(&mut self, sink: &mut dyn RunSink, call: &ToolCallDraft, error: &ToolError) {
        self.used.errors = self.used.errors.saturating_add(1);
        self.read_refused = true;
        let told = match error {
            ToolError::Candidates { of, .. } => self.refs.offer(of),
            _ => error.told(),
        };
        self.last.push(format!("Result of {}: {told}", call.name));
        let failures = self.failures_of(&call.name);
        if failures >= 2 && !self.out.contains(&call.name) {
            self.out.push(call.name.clone());
        }
        self.ledger.push(prompt::ledger_line(
            self.next_seq(),
            &call.name,
            &StepLine::default(),
            error.code(),
            &[],
        ));
        self.record(
            sink,
            StepRecord {
                kind: Some(StepKind::Tool),
                tool: Some(call.name.clone()),
                args: Some(masked_args(&call.arguments)),
                outcome: error.code().to_owned(),
                ..StepRecord::default()
            },
        );
    }

    fn failures_of(&mut self, name: &str) -> u32 {
        if let Some((_, n)) = self.failures.iter_mut().find(|(t, _)| t == name) {
            *n = n.saturating_add(1);
            return *n;
        }
        self.failures.push((name.to_owned(), 1));
        1
    }

    /// One read tool call; whether it was the third repeat (forcing the answer).
    fn tool(&mut self, call: &ToolCallDraft, sink: &mut dyn RunSink) -> bool {
        let key = serde_json::to_string(&call.arguments).unwrap_or_default();
        if let Some(third) = self.repeated(call, &key, sink) {
            return third;
        }
        let Some(tool) = self.cx.registry.get(&call.name) else {
            self.refused(sink, call, &ToolError::UnknownTool);
            return false;
        };
        let spec = *tool.spec();
        let started = Instant::now();
        let result = self.handed(tool, call);
        let ms = elapsed_ms(started);
        self.used.tools = self.used.tools.saturating_add(spec.cost.weight());
        self.used.ms = self.used.ms.saturating_add(ms);
        // 0.5.11 (D-200): on a test's pinned clock the time-out waits
        // [`juggler_core::clock::patient`], so a loaded machine never
        // drops a tool the gate's turn called.
        let late = juggler_core::clock::patient(spec.timeout.saturating_mul(TIMEOUT_GRACE));
        let result = if started.elapsed() > late {
            if !self.out.contains(&call.name) {
                self.out.push(call.name.clone());
            }
            Err(ToolError::TimedOut)
        } else {
            result
        };
        match result {
            Ok(out) => {
                for asked in queried::of_call(&call.name, &call.arguments) {
                    if !self.queried_kinds.contains(&asked) {
                        self.queried_kinds.push(asked);
                    }
                }
                if matches!(call.name.as_str(), "clock_env" | "machine_status")
                    && !self.facts_read.contains(&call.name)
                {
                    self.facts_read.push(call.name.clone());
                }
                self.took(call, key, out, ms, sink);
            }
            Err(error) => self.refused(sink, call, &error),
        }
        false
    }

    /// Whether this run already made `call` (same tool, same arguments).
    fn has_seen(&self, call: &ToolCallDraft) -> bool {
        let key = serde_json::to_string(&call.arguments).unwrap_or_default();
        self.seen
            .iter()
            .any(|(name, args, _, _)| *name == call.name && *args == key)
    }

    /// The same call asked again (§2.3.5): answered from the step that
    /// ran; `Some(true)` the third time (the run then forces its answer).
    fn repeated(
        &mut self,
        call: &ToolCallDraft,
        key: &str,
        sink: &mut dyn RunSink,
    ) -> Option<bool> {
        if let Some(seen) = self
            .seen
            .iter_mut()
            .find(|(name, args, _, _)| *name == call.name && *args == key)
        {
            seen.2 = seen.2.saturating_add(1);
            let (times, summary) = (seen.2, seen.3.clone());
            self.last.push(format!(
                "Result of {} (asked before; the same as then):\n{summary}",
                call.name
            ));
            self.record(
                sink,
                StepRecord {
                    kind: Some(StepKind::Tool),
                    tool: Some(call.name.clone()),
                    args: Some(masked_args(&call.arguments)),
                    outcome: "repeated".to_owned(),
                    ..StepRecord::default()
                },
            );
            return Some(times >= 3);
        }
        None
    }

    /// A call's result taken in: its draft card, its rows issued, its
    /// block for the next step, its summary, ledger line and step.
    /// 0.5.7 (class H: "make them only about tidewater on weekdays" is
    /// two report settings): a second report setting joins the card
    /// already drafted, one card still; the same setting is replaced.
    /// Whether `card` joined it.
    fn joined_card(&mut self, card: Option<&ConfirmDraft>) -> bool {
        let (
            Some(ConfirmDraft::ReportPrefs { changes }),
            Some(ConfirmDraft::ReportPrefs { changes: more }),
        ) = (&mut self.draft, card)
        else {
            return false;
        };
        for change in more {
            changes.retain(|c| c.slot != change.slot || c.subject != change.subject);
            changes.push(change.clone());
        }
        true
    }

    /// A result's card kept (one a conversation turn at most; a second
    /// report setting joins the first); `false`: refused.
    fn kept_card(
        &mut self,
        call: &ToolCallDraft,
        card: Option<&ConfirmDraft>,
        sink: &mut dyn RunSink,
    ) -> bool {
        if self.joined_card(card) {
            return true;
        }
        let Some(card) = card else { return true };
        if self.draft.is_some() || self.cx.kind == RunKind::Sub {
            self.refused(
                sink,
                call,
                &ToolError::Refused("one card a conversation turn at most"),
            );
            return false;
        }
        self.draft = Some(card.clone());
        true
    }

    fn took(
        &mut self,
        call: &ToolCallDraft,
        key: String,
        out: crate::features::ai::tools::ToolOutput,
        ms: u64,
        sink: &mut dyn RunSink,
    ) {
        if !self.kept_card(call, out.draft.as_ref(), sink) {
            return;
        }
        if let Some((_, n)) = self.failures.iter_mut().find(|(t, _)| *t == call.name) {
            *n = 0;
        }
        if call.name == "spend"
            || (call.name == "records"
                && call.arguments.get("action").and_then(|a| a.as_str()) == Some("spend"))
        {
            self.spend_read = true;
        }
        // A count's or a usage reading's verdict is a fact too.
        let verdict = out.verdict.as_ref().map(ToString::to_string);
        let (facts_before, known_before) = (self.facts_seen.len(), self.refs.issued());
        for fact in out.facts.iter().chain(verdict.iter()) {
            if self.facts_seen.insert(fact.clone()) {
                self.new_facts = true;
            }
        }
        let handles: Vec<String> = out.rows.iter().map(|row| self.refs.issue(row)).collect();
        if handles.is_empty() && call.name != "answer" {
            self.read_empty = true;
        }
        self.read.extend(handles.iter().cloned());
        // A read that brings back only what the context already holds
        // says so, so the model answers (the gate: "what needs me" read
        // the same sessions four times with the needs line given).
        let already = !handles.is_empty()
            && self.refs.issued() == known_before
            && self.facts_seen.len() == facts_before;
        // A read that finds nothing after one that answered points back
        // to it (runs 42 to 46: "what's in your memory?" read about_bot,
        // then world twice, and pasted world's "Nothing found." beside
        // about_bot's own "nothing yet").
        let empty = handles.is_empty() && out.facts.is_empty() && out.quoted.is_empty();
        if empty && facts_before > 0 {
            self.last.push(
                "Already in your context: what you read earlier in this question answers it. Answer from that."
                    .to_owned(),
            );
        }
        // 0.5.7: said without the needs line (repeating it here made the
        // needs the answer of questions that weren't about them).
        if already {
            self.last.push(
                "Already in your context: these records were read earlier in this question. Answer from what you have."
                    .to_owned(),
            );
        }
        // The rows a list answer shows: the latest result the model read.
        if matches!(call.name.as_str(), "records" | "count") && !handles.is_empty() {
            self.listed.clone_from(&handles);
        }
        self.removed.extend(out.removed.iter().cloned());
        let world = self.cx.reads.world().ok();
        let offset = self.offset_with(world.as_deref());
        if let Some(world) = &world {
            for gone in &world.removed {
                if !self.removed.contains(gone) {
                    self.removed.push(gone.clone());
                }
            }
        }
        let block = prompt::result_block(
            &call.name,
            &out,
            &handles,
            &self.refs,
            self.cx.now_ms,
            offset,
        );
        debugged::noted_tool(call, ms, &out, &handles, &block);
        self.last.extend(block);
        let summary = prompt::summary(
            &out.line,
            &call.name,
            &out,
            &handles,
            &self.refs,
            self.cx.now_ms,
            offset,
        );
        self.pending.push(summary.clone());
        let (seq, said) = (self.next_seq(), prompt::read_outcome(&out, &handles));
        self.ledger.push(prompt::ledger_line(
            seq, &call.name, &out.line, said, &handles,
        ));
        self.seen.push((call.name.clone(), key, 1, summary.clone()));
        self.record(
            sink,
            StepRecord {
                kind: Some(StepKind::Tool),
                tool: Some(call.name.clone()),
                args: Some(masked_args(&call.arguments)),
                outcome: "ok".to_owned(),
                refs: handles,
                count: Some(out.total),
                summary: Some(cut_bytes(&summary, 2048)),
                ms,
                untrusted: out.untrusted,
                line: out.line,
                ..StepRecord::default()
            },
        );
    }

    /// A `note` (§2.5): the model's working memory, cut, masked and
    /// guarded; refs must be issued.
    fn note(&mut self, args: &serde_json::Value, sink: &mut dyn RunSink) {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct NoteArgs {
            text: String,
            #[serde(default)]
            refs: Vec<String>,
        }
        let call = ToolCallDraft {
            name: NOTE.to_owned(),
            arguments: args.clone(),
        };
        let Ok(note) = serde_json::from_value::<NoteArgs>(args.clone()) else {
            self.refused(
                sink,
                &call,
                &ToolError::BadArgs {
                    field: "text".to_owned(),
                    why: "is required",
                },
            );
            return;
        };
        let refs: Vec<String> = note
            .refs
            .into_iter()
            .filter(|r| !r.trim().is_empty())
            .collect();
        if let Some(unknown) = refs.iter().find(|r| self.refs.get(r).is_none()) {
            let error =
                ToolError::UnknownRef(crate::features::ai::tools::refs::shown_handle(unknown));
            self.refused(sink, &call, &error);
            return;
        }
        let masked = crate::features::ai::memory::RedactionSecrets.mask(&note.text);
        let guarded =
            crate::features::bot::guard::guard(&crate::features::bot::clean::clean(&masked));
        let text: String = guarded.cleaned.trim().chars().take(NOTE_MAX).collect();
        if text.is_empty() {
            self.refused(sink, &call, &ToolError::Refused("empty note"));
            return;
        }
        self.notes.push(Note {
            text,
            refs: refs.clone(),
        });
        self.record(
            sink,
            StepRecord {
                kind: Some(StepKind::Note),
                tool: Some(NOTE.to_owned()),
                outcome: "ok".to_owned(),
                refs,
                line: StepLine {
                    key: "noted",
                    args: Vec::new(),
                },
                ..StepRecord::default()
            },
        );
    }
}

fn elapsed_ms(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}
