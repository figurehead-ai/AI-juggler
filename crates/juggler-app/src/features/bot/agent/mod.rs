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
pub mod given;
pub mod prompt;
pub mod protocol;
mod seeded;
mod subs;
pub use seeded::Place;

#[cfg(test)]
mod tests;

use std::time::Instant;

use juggler_core::storage::memory::SecretScan as _;
use serde::Serialize;

use self::answer::{CheckCx, Checked, Refusal};
use self::budget::{Budget, Reached, RunKind, Used};
use self::protocol::{ANSWER, DELEGATE, Holds, NOTE, Offered, START_JOB};
use crate::features::ai::broker::{BG_OUTPUT_MAX, Lane};
use crate::features::ai::context::{self, BOT_STEP, Piece};
use crate::features::ai::engine::{Decoding, Request, Stop, ToolCallDraft, ToolProtocol};
use crate::features::ai::run::{AiFailure, estimate};
use crate::features::ai::tools::reads::Reads;
use crate::features::ai::tools::registry::ToolRegistry;
use crate::features::ai::tools::{ConfirmDraft, Issued, RefTable, StepLine, ToolCx, ToolError};
use crate::features::bot::dto::BotLang;
use crate::features::bot::environment::Environment;
use crate::features::bot::model::BotModel;
use crate::features::bot::usage::Verdict;

/// What a run works toward.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Goal {
    /// The user's question (secrets masked; at most 600 characters), or a
    /// sub-agent's task.
    pub question: String,
    /// Its language.
    pub lang: BotLang,
    /// Its chips (`@1` first).
    pub chips: Vec<Issued>,
    /// ADR-0037 §5.4's ledger of earlier turns, newest first.
    pub conversation: Vec<String>,
    /// 0.5.6: where the user asked from, as lines (the screen, its scope,
    /// at most [`given::HERE_MAX`] visible records); none for a report or
    /// a sub-agent.
    pub here: Vec<String>,
    /// 0.5.6: the screen asked from, its filter, and the record it is
    /// about, as the smart context's seeding reads them ([`crate::features::bot::seed`]).
    pub place: Place,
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
    card: Vec<String>,
    /// 0.5.6: what needs the user, read by code, first in the smart
    /// context of every question (retrieval, never routing).
    needs: Option<String>,
    /// The handles the needs line was given before any step: context,
    /// not records checked, until a tool returns them.
    pre_issued: Vec<String>,
    /// Every handle a tool returned in this run.
    read: std::collections::HashSet<String>,
    /// 0.5.6 finding 4b: the handles a plain answer's linked rows are, when
    /// it names none: the latest `records` result's, or what needs the
    /// user (its line's records).
    listed: Vec<String>,
    world: Vec<String>,
    shown: String,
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
    /// The first draft, checked with the tone checks off: shown when the
    /// retry fails, so a checked answer is never lost to "no words".
    fallback: Option<Checked>,
    answer_failed: bool,
    called_tools: bool,
    model_name: Option<String>,
    draft: Option<ConfirmDraft>,
    sub_records: Vec<(crate::features::ai::tools::RefKind, String)>,
    protocol: ToolProtocol,
    slice: Option<Slice>,
    slice_steps: u32,
    slice_started: Instant,
    done: u32,
    waiting: bool,
}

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
pub fn run_from(
    cx: &RunCx<'_>,
    goal: &Goal,
    model: &dyn BotModel,
    sink: &mut dyn RunSink,
    carried: Carried,
    slice: Option<Slice>,
) -> RunEnd {
    let window = model.status().context_tokens.unwrap_or(0);
    let Ok(row) = context::row_for(&BOT_STEP, window) else {
        return RunEnd {
            outcome: Outcome::NoRow,
            steps: Vec::new(),
            used: carried.used,
            records_checked: 0,
            refs: carried.refs,
            model_name: None,
            draft: None,
            notes: carried.notes,
        };
    };
    let mut run = Run {
        cx,
        model,
        goal,
        budget: cx.budget.unwrap_or_else(|| Budget::of(cx.kind)),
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
        card: Vec::new(),
        needs: None,
        pre_issued: Vec::new(),
        read: std::collections::HashSet::new(),
        listed: Vec::new(),
        world: Vec::new(),
        shown: String::new(),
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
        called_tools: false,
        model_name: None,
        draft: None,
        sub_records: Vec::new(),
        protocol: model.tool_protocol(),
        slice,
        slice_steps: 0,
        slice_started: Instant::now(),
        done: carried.done,
        waiting: carried.waiting,
    };
    // 0.5.5 J22 §2.2: the capability card, counted once by code at the
    // start; its counts are checked as `count`'s are.
    let (card, counted) = crate::features::bot::tools::count::card(cx.reads, goal.lang);
    run.card = card;
    run.counts.extend(counted);
    // 0.5.6: the model Bot runs on now is a given fact ("which model are
    // you" is answered from it, never guessed).
    run.engine_name = model.status().model_name.filter(|n| !n.trim().is_empty());
    if let Some(name) = &run.engine_name {
        run.card.push(format!(
            "Bot runs on: {name}{}.",
            if cx.on_device {
                ", on this computer"
            } else {
                ""
            }
        ));
    }
    // 0.5.6 smart context: read once, sent on every step.
    run.world = cx
        .reads
        .smart_context(&goal.question, cx.on_device)
        .unwrap_or_default();
    run.give_needs(sink);
    let outcome = run.go(sink);
    RunEnd {
        records_checked: run.records_checked(),
        outcome,
        steps: run.steps,
        used: run.used,
        refs: run.refs,
        model_name: run.model_name,
        draft: run.draft,
        notes: run.notes,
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
                return self.forced(sink, Some(reached));
            }
            if self.no_progress >= NO_PROGRESS {
                return self.forced(sink, None);
            }
            let holds = Holds {
                window: self.window,
                on_device: self.cx.on_device,
                delegate: self.cx.kind != RunKind::Sub
                    && self.used.subs < self.budget.subs
                    && self.used.steps.saturating_add(2) < self.budget.steps,
                drafts: self.cx.drafts && self.cx.kind != RunKind::Sub && self.draft.is_none(),
                start_job: false,
                answer_only: false,
                note: self.cx.kind == RunKind::Background,
            };
            let offered = protocol::offer(self.cx.registry, holds, &self.out);
            let calls = match self.generate(&offered, sink) {
                Ok(calls) => calls,
                // A retry the model failed shows the checked first draft.
                Err(Outcome::Failed(failure)) => {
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
        sink.step(&step);
        self.steps.push(step);
    }

    /// The line of now: the clock's date, time and zone lines.
    fn now_line(&self) -> String {
        let env = self.environment();
        env.clock_lines(self.goal.lang)
            .lines()
            .filter(|l| l.starts_with("- Now") || l.starts_with("- Time zone"))
            .map(|l| l.trim_start_matches("- ").to_owned())
            .collect::<Vec<_>>()
            .join("; ")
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
        goal.extend(asked::line(&self.goal.question));
        // Now beside every question (the coordinator's call: a word list
        // misses "is it Friday?", "how long until my 6pm reset" and every
        // other language; about 15 tokens).
        goal.push(self.now_line());
        if let Some(told) = &self.retry {
            goal.push(format!("Note from AI Juggler: {told}"));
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
            given::here_piece(
                &self.goal.here,
                self.row.share("here").map_or(0, |s| s.tokens),
            ),
            given::world_piece(&self.world),
            Piece {
                section: "instructions",
                items: vec![prompt::instructions(
                    self.goal.lang,
                    &self.now_line(),
                    sub,
                    self.protocol == ToolProtocol::Native,
                )],
                ..Piece::default()
            },
            Piece {
                section: "tools",
                heading: Some("Tools you may call this step:".to_owned()),
                items: protocol::tool_lines(offered, self.protocol),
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
        let mut prompt = assembled.text(&[
            "here",
            "goal",
            "card",
            "world",
            "scratchpad",
            "last_result",
            "ledger",
            "earlier_results",
            "conversation",
        ]);
        prompt.push_str("\n\nYour next step:");
        let max_tokens = if self.cx.lane.is_some_and(Lane::background) {
            self.row.output.min(BG_OUTPUT_MAX)
        } else {
            self.row.output
        };
        Ok(Request {
            instructions: assembled.text(&["instructions", "tools"]),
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
    fn generate(
        &mut self,
        offered: &[Offered],
        sink: &mut dyn RunSink,
    ) -> Result<Vec<ToolCallDraft>, Outcome> {
        let request = self
            .request(offered)
            .map_err(|_| Outcome::Unchecked("core_overflow"))?;
        self.shown.clone_from(&request.prompt);
        let started = Instant::now();
        let generated = self.model.generate_in(&request, self.cx.stop, self.cx.lane);
        self.slice_steps = self.slice_steps.saturating_add(1);
        let generated = match generated {
            Ok(generated) => generated,
            Err(failure) => {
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
        let parsed = protocol::parse(&generated.draft, offered);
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
        if let Some(call) = calls.iter().find(|c| c.name == ANSWER) {
            return self.answer(&call.arguments, sink);
        }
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
        let told = error.told();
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

    /// One read tool call; whether it was the third repeat (the run then
    /// forces its answer).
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
        let result = {
            let tcx = ToolCx {
                reads: self.cx.reads,
                refs: &self.refs,
                on_device: self.cx.on_device,
                last_messages: self.cx.last_messages,
                stop: self.cx.stop,
                now_ms: self.cx.now_ms,
                lang: self.goal.lang,
                user_words: self.cx.user_words,
                model: self.engine_name.as_deref(),
            };
            let result = tool.call(&call.arguments, &tcx);
            // D-160: a usage read's verdict is kept for the answer's check
            // (`records`' usage actions read it too, 0.5.6).
            let usage = if call.name == "account_usage" {
                Some(call.arguments.clone())
            } else if call.name == "records" {
                crate::features::bot::tools::fixed::usage_args(&call.arguments)
            } else {
                None
            };
            if result.is_ok()
                && let Some(usage) = usage
            {
                self.usage = serde_json::from_value(usage)
                    .ok()
                    .and_then(|args| crate::features::bot::tools::facts::verdict(&args, &tcx).ok());
            }
            // 0.5.5 J16: a count the answer's check reads back.
            if result.is_ok()
                && call.name == "count"
                && let Some(counted) = serde_json::from_value(call.arguments.clone())
                    .ok()
                    .and_then(|args| crate::features::bot::tools::count::verdict(&args, &tcx).ok())
            {
                self.counts.push(counted);
            }
            result
        };
        let ms = elapsed_ms(started);
        self.used.tools = self.used.tools.saturating_add(spec.cost.weight());
        self.used.ms = self.used.ms.saturating_add(ms);
        let result = if started.elapsed() > spec.timeout.saturating_mul(TIMEOUT_GRACE) {
            if !self.out.contains(&call.name) {
                self.out.push(call.name.clone());
            }
            Err(ToolError::TimedOut)
        } else {
            result
        };
        match result {
            Ok(out) => {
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
    fn took(
        &mut self,
        call: &ToolCallDraft,
        key: String,
        out: crate::features::ai::tools::ToolOutput,
        ms: u64,
        sink: &mut dyn RunSink,
    ) {
        if let Some(card) = &out.draft {
            if self.draft.is_some() || self.cx.kind == RunKind::Sub {
                self.refused(
                    sink,
                    call,
                    &ToolError::Refused("one card a conversation turn at most"),
                );
                return;
            }
            self.draft = Some(card.clone());
        }
        if let Some((_, n)) = self.failures.iter_mut().find(|(t, _)| *t == call.name) {
            *n = 0;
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
        if already {
            self.last.push(self.needs.as_ref().map_or_else(
                || "Already in your context: these records were read earlier in this question. Answer from what you have.".to_owned(),
                |needs| format!("Already in your context: {needs} Answer from it."),
            ));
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
        let seq = self.next_seq();
        self.ledger.push(prompt::ledger_line(
            seq, &call.name, &out.line, "ok", &handles,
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

    /// Distinct records the run's tools and its sub-agents' returned.
    fn records_checked(&self) -> u32 {
        // The needs line's records are context, not checked, until read.
        let mut ids: Vec<(crate::features::ai::tools::RefKind, &str)> = self
            .refs
            .rows()
            .enumerate()
            .filter(|(at, _)| {
                let handle = format!("r{}", at + 1);
                !self.pre_issued.contains(&handle) || self.read.contains(&handle)
            })
            .map(|(_, r)| {
                (
                    crate::features::ai::tools::RefKind::of_row(r.kind),
                    r.id.as_str(),
                )
            })
            .collect();
        for (kind, id) in &self.sub_records {
            if !ids.iter().any(|(k, i)| k == kind && i == id) {
                ids.push((*kind, id.as_str()));
            }
        }
        u32::try_from(ids.len()).unwrap_or(u32::MAX)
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

    /// The answer's check (§2.6): shown, retried once sampled with the
    /// check's reason, or the ladder.
    fn answer(&mut self, args: &serde_json::Value, sink: &mut dyn RunSink) -> Next {
        match self.check(args) {
            Ok(checked) => {
                let refs = self.checked_refs(&checked);
                self.record_answer(sink, args, "answer", &refs);
                Next::Done(Outcome::Answered(checked))
            }
            Err(refusal) => {
                self.record_answer(sink, args, refusal.code(), &[]);
                if self.answer_failed {
                    if let Some((kept, code)) = self.kept_draft(args) {
                        let refs = self.checked_refs(&kept);
                        self.record_answer(sink, args, code, &refs);
                        return Next::Done(Outcome::Answered(kept));
                    }
                    return Next::Done(Outcome::Unchecked(refusal.code()));
                }
                self.answer_failed = true;
                self.retry = Some(self.told(args, refusal));
                self.fallback = self.with_cx(false, true, |cx| answer::check(args, cx)).ok();
                Next::Again
            }
        }
    }

    fn record_answer(
        &mut self,
        sink: &mut dyn RunSink,
        args: &serde_json::Value,
        outcome: &str,
        refs: &[String],
    ) {
        self.record(
            sink,
            StepRecord {
                kind: Some(StepKind::Answer),
                tool: Some(ANSWER.to_owned()),
                args: Some(masked_args(args)),
                outcome: outcome.to_owned(),
                refs: refs.to_vec(),
                line: StepLine {
                    key: "answered",
                    args: Vec::new(),
                },
                ..StepRecord::default()
            },
        );
    }

    /// The handles an answer cites, for its step row.
    fn checked_refs(&self, checked: &Checked) -> Vec<String> {
        checked
            .rows
            .iter()
            .filter_map(|row| {
                self.refs.handle_of(
                    crate::features::ai::tools::RefKind::of_row(row.kind),
                    &row.id,
                )
            })
            .collect()
    }

    /// The send-back: the check's reason and, for a tone item, the
    /// model's own draft quoted with what to change, so the retry gives
    /// the same answer without it instead of starting over.
    fn told(&self, args: &serde_json::Value, refusal: Refusal) -> String {
        if let Some(split) = (refusal == Refusal::Unlisted)
            .then(|| answer::unlisted_said(&answer::draft_words(args), &self.counts))
            .flatten()
        {
            return split;
        }
        let reason = refusal.told();
        let tone = matches!(
            refusal,
            Refusal::Hedge
                | Refusal::Zero
                | Refusal::AfterAsk
                | Refusal::Dump
                | Refusal::ThirdPerson
        );
        let flagged = tone
            .then(|| self.with_cx(true, false, |cx| answer::flagged(args, cx)))
            .flatten();
        match flagged {
            Some(item) => format!(
                "{reason} Your draft: \u{201c}{}\u{201d} Change only this: \u{201c}{item}\u{201d}. Write the same answer without it.",
                answer::draft_words(args)
            ),
            None => reason.to_owned(),
        }
    }

    fn check(&self, args: &serde_json::Value) -> Result<Checked, Refusal> {
        self.check_with(args, true)
    }

    /// The check, its tone checks on or off (off: the forced last step,
    /// the first draft kept as the fallback).
    fn check_with(&self, args: &serde_json::Value, tone: bool) -> Result<Checked, Refusal> {
        self.with_cx(tone, false, |cx| answer::check(args, cx))
    }

    /// The check's context: tone checks on or off, and whether this is the
    /// first draft kept as the fallback after a send-back.
    fn with_cx<T>(&self, tone: bool, fallback: bool, f: impl FnOnce(&CheckCx<'_>) -> T) -> T {
        let names = self
            .cx
            .reads
            .world()
            .map(|w| crate::features::bot::general::record_names(&w, &self.goal.question))
            .unwrap_or_default();
        let env = self.environment();
        f(&CheckCx {
            refs: &self.refs,
            question: &self.goal.question,
            names: &names,
            env: &env,
            removed: &self.removed,
            usage: self.usage.as_ref(),
            counts: &self.counts,
            facts_read: &self.facts_read,
            given: &self.given_text(),
            read: &self.shown.replace(&self.now_line(), ""),
            listed: &self.listed,
            memory_drafted: matches!(
                self.draft,
                Some(ConfirmDraft::Remember { .. } | ConfirmDraft::Forget { .. })
            ),
            judge: answer::Judge {
                can_act: self.cx.registry.specs().any(|spec| spec.access.acts()),
                tone,
                fallback,
            },
        })
    }

    /// 0.5.6: everything the last step was shown that a plain reply may
    /// say (the prompt as sent: the screen, the card, the smart context,
    /// the results, the conversation) and now.
    fn given_text(&self) -> String {
        format!("{}\n{}", self.shown, self.now_line())
    }

    /// The forced last step (§2.3): long work offers the background job
    /// (a foreground question only); otherwise one step with only `answer`
    /// offered, checked like any answer, or the ladder.
    fn forced(&mut self, sink: &mut dyn RunSink, reached: Option<Reached>) -> Outcome {
        let long = reached.is_some_and(|r| r != Reached::Errors) && self.called_tools;
        if long && self.cx.kind == RunKind::Turn {
            self.draft = Some(ConfirmDraft::BackgroundJob);
            self.record(
                sink,
                StepRecord {
                    kind: Some(StepKind::Stop),
                    outcome: "offer_job".to_owned(),
                    ..StepRecord::default()
                },
            );
            return Outcome::OfferJob;
        }
        let holds = Holds {
            window: self.window,
            on_device: self.cx.on_device,
            answer_only: true,
            ..Holds::default()
        };
        let offered = protocol::offer(self.cx.registry, holds, &self.out);
        let why = reached.unwrap_or(Reached::Steps);
        // Never nothing when a checked answer exists (the coordinator's
        // ruling; run 43: the wall ran out on the forced step after a
        // sent-back draft, and the checked first draft was lost).
        let calls = match self.generate(&offered, sink) {
            Ok(calls) => calls,
            Err(Outcome::Stopped) => return Outcome::Stopped,
            Err(_) => return self.first_draft_or(why),
        };
        let Some(call) = calls.iter().find(|c| c.name == ANSWER) else {
            return self.first_draft_or(why);
        };
        // The forced last step has no retry: its tone checks don't run;
        // names, numbers and counts are still held (the coordinator's C).
        match self.check_with(&call.arguments, false) {
            Ok(checked) => {
                let refs = self.checked_refs(&checked);
                self.record_answer(sink, &call.arguments, "answer", &refs);
                Outcome::Answered(checked)
            }
            Err(refusal) => {
                self.record_answer(sink, &call.arguments, refusal.code(), &[]);
                self.first_draft_or(why)
            }
        }
    }

    /// The checked first draft of a sent-back answer, else the ladder.
    fn first_draft_or(&mut self, why: Reached) -> Outcome {
        self.fallback
            .take()
            .map_or(Outcome::Budget(why), Outcome::Answered)
    }
}

fn elapsed_ms(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// `text` cut to at most `max` bytes on a character boundary.
fn cut_bytes(text: &str, max: usize) -> String {
    let mut end = text.len().min(max);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

/// A call's arguments as kept: secrets masked, at most 2 KB.
fn masked_args(args: &serde_json::Value) -> String {
    let text = serde_json::to_string(args).unwrap_or_default();
    cut_bytes(
        &crate::features::ai::memory::RedactionSecrets.mask(&text),
        2048,
    )
}
