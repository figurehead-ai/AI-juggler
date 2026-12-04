//! ADR-0040 §13 step 15 (AJ-E3836, D-162): **Bot answers through the
//! agent loop.** A question is a `turn` run ([`super::agent::run`]): the
//! model chooses what to read, code runs the read tools and checks the
//! answer. The turn keeps what the window shows (the checked sentences
//! and the records they cite, or what was checked when no answer could
//! be), and the run is kept with its steps ([`super::jobs::keep_run`]).
//!
//! **What stays code** (§12): "Remember …", and the requests code drafts
//! ahead of the loop (a watch, a reminder: AJ-E3830's checked flow).
//! **The single-shot path** (§8) answers when the engine can't run guided
//! steps ([`BotModel::runs_steps`]), when no `BotStep` row fits its
//! window, or with `bot_agent` turned off.
//!
//! **A run's draft is its turn's card** (ADR-0040 §3.3): a Draft tool is
//! offered only when the question routes it in (ADR-0042 §6.2's
//! `draft_report_prefs` for a question about Bot's reports); a watch or
//! a reminder is still drafted by code before the loop. When a run's
//! budget runs out on long work, its card offers the background job.

use std::sync::Arc;

use juggler_core::storage::memory::{Actor, NewEvent, NewTurn, Stream};

use super::agent::budget::RunKind;
use super::agent::{BOT_AGENT, GOAL_MAX, Goal, NoSink, Outcome, RunCx, RunEnd, StepKind, run};
use super::dto::{
    BotGeneral, BotLooked, BotOutcome, BotRef, BotRowInfo, BotScope, BotTurnInfo, BotUnknown,
    BotWritten,
};
use super::history::{Meta, cites_json, shown_text, turn_info};
use super::model::BotModel;
use super::world::World;
use crate::error::{AppError, AppResult};
use crate::features::ai::engine::Stop;
use crate::features::ai::run::AiFailure;
use crate::state::AppState;

/// The most records a turn shows as "what I checked".
const SHOWN: usize = 8;

/// The most characters one line of the conversation ledger keeps.
const LEDGER_LINE: usize = 240;

/// Whether this question goes through the free-choice loop: `bot_agent`
/// on and an engine that runs guided steps whose agent mode isn't
/// code-planned (ADR-0040's 2026-12-03 amendment: `planned` models take
/// [`super::planned`]).
#[must_use]
pub fn on(model: &dyn BotModel) -> bool {
    flag_on()
        && model.runs_steps()
        && model.tool_protocol() != crate::features::ai::engine::ToolProtocol::Planned
}

/// `bot_agent` is on (a test's own thread may force it).
#[must_use]
pub fn flag_on() -> bool {
    crate::features::flags::is_on(&BOT_AGENT) || tests::forced()
}

/// What one question brings to its run.
pub struct Ask<'a> {
    /// The question as kept (secrets masked).
    pub question: &'a str,
    /// The user's own words (a post's ask without the post's words).
    pub asked: &'a str,
    /// Its chips.
    pub refs: Vec<BotRef>,
    /// The scope it rode on, kept with the turn.
    pub scope: Option<BotScope>,
    /// What the turn keeps beside it so far (its language, chips, memories
    /// used).
    pub meta: Meta,
    /// The records now.
    pub world: &'a World,
    /// ADR-0037 §5.4: the topic's last exchanges, oldest first, when the
    /// question refers back.
    pub history: &'a [(String, String)],
    /// The user's own words in this topic, oldest first, this question
    /// last.
    pub user_words: Vec<String>,
    /// The memories the question used, by subject: each is linked to the
    /// turn, so its forget reaches the turn too (ADR-0037 §1.5).
    pub linked: Vec<String>,
    /// 0.5.5 J23: the window's own id for this ask and the topic it is
    /// in: each step is told to the window as it ends, so the working row
    /// lists them (none: nothing is told).
    pub live: Option<(String, String)>,
}

/// 0.5.5 J23: a foreground run's steps, told to the window as they end
/// (`bot://run-changed`, the background jobs' own event, its run the
/// ask's id), never kept: the run is kept whole with its turn.
struct AskSink {
    ask: String,
    topic: String,
}

impl super::agent::RunSink for AskSink {
    fn step(&mut self, step: &super::agent::StepRecord) {
        super::background::tell(&super::background::BotRunChanged {
            run_id: self.ask.clone(),
            conversation_id: self.topic.clone(),
            state: "running".to_owned(),
            step: Some(super::background::step_line(step)),
        });
    }
}

/// ADR-0037 §5.4's ledger of earlier turns, newest first: one
/// code-written line each.
fn ledger(history: &[(String, String)]) -> Vec<String> {
    history
        .iter()
        .rev()
        .map(|(asked, said)| {
            let line = format!(
                "You asked \u{201c}{}\u{201d}; Bot answered \u{201c}{}\u{201d}",
                asked.replace('\n', " "),
                said.replace('\n', " ")
            );
            line.chars().take(LEDGER_LINE).collect()
        })
        .collect()
}

/// The steps that read or delegated, counted by code.
fn reads(end: &RunEnd) -> u32 {
    let n = end
        .steps
        .iter()
        .filter(|s| {
            matches!(
                s.kind,
                Some(StepKind::Tool | StepKind::Sub | StepKind::Note)
            )
        })
        .count();
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// How the run ended, as the turn shows it.
pub(super) struct Shown {
    /// The turn's outcome.
    pub outcome: BotOutcome,
    /// The records it shows: the ones cited, or what was checked.
    pub rows: Vec<BotRowInfo>,
    /// The checked sentences, citing `rows`.
    pub written: Option<BotWritten>,
    /// A general answer (no record cited).
    pub general: Option<BotGeneral>,
    /// Why the engine failed.
    pub failure: Option<AiFailure>,
    /// Why there is no answer.
    pub unknown: Option<BotUnknown>,
}

/// A run's end as a turn shows it (a question's, or a background job's
/// result).
pub(super) fn shown(end: &RunEnd, model_name: String) -> Shown {
    let checked_rows = || end.refs.rows().take(SHOWN).cloned().collect::<Vec<_>>();
    let mut out = Shown {
        outcome: BotOutcome::DontKnow,
        rows: Vec::new(),
        written: None,
        general: None,
        failure: None,
        unknown: None,
    };
    match &end.outcome {
        Outcome::Answered(checked) if checked.general => {
            out.outcome = BotOutcome::General;
            out.general = Some(BotGeneral {
                text: checked
                    .parts
                    .iter()
                    .map(|p| p.text.as_str())
                    .collect::<Vec<_>>()
                    .join(" "),
                model_name,
                off_topic: false,
            });
        }
        Outcome::Answered(checked) => {
            out.outcome = BotOutcome::Answered;
            out.rows.clone_from(&checked.rows);
            out.written = Some(BotWritten {
                parts: checked.parts.clone(),
                model_name,
                on_this_mac: true,
            });
        }
        Outcome::Failed(failure) => {
            out.outcome = BotOutcome::Failed;
            out.failure = Some(*failure);
            out.rows = checked_rows();
        }
        // The ladder (§2.3): no answer it could check, said so, with what
        // it checked.
        Outcome::Unchecked(_) | Outcome::Budget(_) | Outcome::OfferJob => {
            out.unknown = Some(BotUnknown::Unverified);
            out.rows = checked_rows();
        }
        Outcome::Stopped | Outcome::NoRow | Outcome::Sliced | Outcome::Paused => {}
    }
    out
}

/// ADR-0040 §2.3 and §3.3: the card a run's end offers the user: the
/// background job when its budget ran out on long work, or the
/// report-preferences card its draft filled (ADR-0042 §6.2).
pub(super) fn card_of(end: &RunEnd) -> Option<super::dto::BotCard> {
    use crate::features::ai::tools::ConfirmDraft;
    if end.outcome == Outcome::OfferJob {
        return Some(super::dto::BotCard::BackgroundJob);
    }
    match &end.draft {
        Some(ConfirmDraft::ReportPrefs { changes }) => super::report_card::card(changes.clone()),
        _ => None,
    }
}

/// Answers `ask` through the loop: the turn as the window shows it, or
/// `None` when the single-shot path should answer (no `BotStep` row fits
/// the engine's window).
///
/// # Errors
///
/// Storage failures.
pub fn answer(
    state: &Arc<AppState>,
    model: &dyn BotModel,
    stop: &Stop,
    ask: Ask<'_>,
) -> AppResult<Option<BotTurnInfo>> {
    let now = ask.world.now_ms;
    let goal = Goal {
        question: ask.asked.trim().chars().take(GOAL_MAX).collect(),
        lang: ask.meta.lang,
        chips: ask.refs.iter().map(BotRef::issued).collect(),
        conversation: ledger(ask.history),
    };
    let status = model.status();
    let reads_now = super::tools::app_reads::AppReads::new(state, now);
    let registry = crate::features::ai::tools::registry::shared();
    let cx = RunCx {
        reads: &reads_now,
        registry: &registry,
        kind: RunKind::Turn,
        lane: None,
        on_device: crate::features::ai::models::Engine::named_on_this_computer(
            status.engine.as_deref(),
        ),
        last_messages: crate::features::conversations::last_messages::enabled(state),
        now_ms: now,
        stop,
        user_words: &ask.user_words,
        // ADR-0042 §6.2: a run's report-preferences draft shows as its
        // card (the other drafts are code's, before the loop).
        drafts: true,
        budget: None,
    };
    let end = match ask.live.clone() {
        Some((ask_id, topic)) => run(&cx, &goal, model, &mut AskSink { ask: ask_id, topic }),
        None => run(&cx, &goal, model, &mut NoSink),
    };
    if end.outcome == Outcome::NoRow {
        return Ok(None);
    }
    if end.outcome == Outcome::Stopped || stop.stopped() {
        let info = super::commands::stopped_turn(state, ask.world, ask.question, ask.scope)?;
        keep(state, &info.id, &goal, &end);
        return Ok(Some(info));
    }
    let model_name = end
        .model_name
        .clone()
        .or(status.model_name)
        .unwrap_or_default();
    let shown = shown(&end, model_name);
    let run_id = super::jobs::fresh_id(now);
    let mut meta = Meta {
        refs: ask.refs.clone(),
        scope: ask.scope.clone(),
        looked: Some(BotLooked {
            reach: "run".to_owned(),
            scope: None,
            memories: u32::try_from(ask.meta.used.len()).unwrap_or(0),
            run: Some(run_id.clone()),
            steps: Some(reads(&end)),
            records: Some(end.records_checked),
            counted: None,
        }),
        total: end.records_checked,
        unknown: shown.unknown,
        failure: shown.failure,
        ..ask.meta
    };
    if let Some(written) = &shown.written {
        meta.written_model = Some(written.model_name.clone());
        meta.written_cites = written.parts.iter().map(|p| p.cites.clone()).collect();
    }
    if let Some(general) = &shown.general {
        meta.general_model = Some(general.model_name.clone());
    }
    meta.card = card_of(&end);
    let kept = keep_turn(state, ask.question, &ask.linked, &shown, &end, &meta, now)?;
    keep_as(state, &run_id, &kept, &goal, &end);
    let mut info = turn_info(&kept, None, &|_| None);
    info.rows = shown.rows;
    info.written = shown.written;
    info.general = shown.general;
    info.live = true;
    Ok(Some(info))
}

/// The turn kept for a run's answer, the AI log's event, the memories it
/// used linked to it, and the turn in the world model (ADR-0038 §5), as
/// the single-shot path keeps a turn.
fn keep_turn(
    state: &Arc<AppState>,
    question: &str,
    linked: &[String],
    shown: &Shown,
    end: &RunEnd,
    meta: &Meta,
    now: i64,
) -> AppResult<juggler_core::storage::memory::Turn> {
    let entities = serde_json::to_string(meta).unwrap_or_else(|_| "{}".to_owned());
    let text = shown_text(shown.written.as_ref())
        .or_else(|| shown.general.as_ref().map(|g| g.text.clone()));
    let agent_words =
        shown.rows.iter().any(|r| r.quote.is_some()) || end.steps.iter().any(|s| s.untrusted);
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let kept = storage
        .chat()
        .append(&NewTurn {
            at_ms: now,
            question,
            outcome: shown.outcome.code(),
            shown: text.as_deref(),
            cites: &cites_json(&shown.rows),
            entities: &entities,
            has_agent_words: agent_words,
        })
        .map_err(super::commands::memory_error)?;
    let mut event = NewEvent::new(now, Stream::Chat, "turn", Actor::User);
    event.subject = Some(("chat_turn", kept.id.clone()));
    event.payload = serde_json::json!({
        "outcome": shown.outcome.code(),
        "rows": shown.rows.len(),
        "run": end.outcome.code(),
        "steps": end.used.steps,
        "tools": end.used.tools,
        "records": end.records_checked,
        "failure": shown.failure.map(AiFailure::code),
    });
    let _ = storage.ai_log().append(&event, None);
    for subject in linked {
        storage
            .memory()
            .link_turn(&kept.id, subject)
            .map_err(super::commands::memory_error)?;
    }
    // The turn in the world model, about the records its answer rested
    // on (ADR-0038 §5), as the single-shot path links it.
    let about: Vec<(super::dto::BotRowKind, String)> = shown
        .rows
        .iter()
        .filter(|_| shown.outcome == BotOutcome::Answered)
        .map(|r| (r.kind, r.id.clone()))
        .collect();
    in_world(state, &storage, &kept, &about, now);
    Ok(kept)
}

/// The turn in the world model, part of its topic, about the records its
/// answer rested on (ADR-0038 §5); then the uses its context queued, in
/// the same hold.
pub(super) fn in_world(
    state: &Arc<AppState>,
    storage: &juggler_core::storage::Storage,
    kept: &juggler_core::storage::memory::Turn,
    about: &[(super::dto::BotRowKind, String)],
    now: i64,
) {
    let _ = state.world.write(
        state,
        storage,
        &crate::features::ai::world::link::turn_batch(&kept.id, &kept.topic, about, now),
        now,
    );
    state.world.flush_uses(storage, now);
}

/// The run kept with its steps beside its turn (§6.1); a failure to keep
/// it is logged, never the answer's.
fn keep_as(
    state: &Arc<AppState>,
    id: &str,
    turn: &juggler_core::storage::memory::Turn,
    goal: &Goal,
    end: &RunEnd,
) {
    if let Err(error) = super::jobs::keep_run(
        state,
        id,
        &turn.topic,
        Some(&turn.id),
        RunKind::Turn,
        goal,
        end,
    ) {
        tracing::warn!(?error, "bot run: couldn't keep it");
    }
}

/// [`keep_as`] for a turn known by id (a stopped one).
fn keep(state: &Arc<AppState>, turn_id: &str, goal: &Goal, end: &RunEnd) {
    let turn = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| storage.chat().turn(turn_id).ok().flatten());
    if let Some(turn) = turn {
        keep_as(state, &super::jobs::fresh_id(turn.at_ms), &turn, goal, end);
    }
}

/// The real-model gate's loop run: `bot_agent` on for this thread only
/// (tests only).
#[cfg(test)]
pub(crate) fn force_loop() {
    tests::force();
}

#[cfg(not(test))]
mod tests {
    /// Never outside the tests.
    pub const fn forced() -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

    thread_local! {
        static FORCED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// A test's `bot_agent` on, on its own thread only.
    pub fn forced() -> bool {
        FORCED.with(std::cell::Cell::get)
    }

    pub(super) fn force() {
        FORCED.with(|f| f.set(true));
    }

    use crate::features::bot::dto::{BotAskInput, BotOutcome, BotUnknown};
    use crate::features::bot::fake::{Fake, ScriptStep};

    fn input(question: &str) -> BotAskInput {
        BotAskInput {
            question: question.to_owned(),
            scope: None,
            again: None,
            refs: Vec::new(),
        }
    }

    /// Step 15: a question goes through the loop on an engine that runs
    /// guided steps; the turn says what the run read ("Looked at" from
    /// the run, counted by code) and the run is kept beside it.
    #[test]
    fn a_question_is_answered_through_the_loop_and_its_run_kept() {
        force();
        let (_dir, state) = crate::features::bot::tests::state();
        let fake = Fake::steps(vec![
            ScriptStep::call("clock_env", serde_json::json!({})),
            ScriptStep::answer(&[("Hello, how can I help?", &[])], false),
        ]);
        let turn =
            crate::features::bot::commands::bot_ask_with(&state, &input("hello"), &fake).unwrap();
        assert_eq!(turn.outcome, BotOutcome::General, "{turn:?}");
        assert_eq!(turn.looked.reach, "run");
        assert_eq!(turn.looked.steps, Some(1), "one read: the clock");
        assert_eq!(fake.calls.get(), 2, "two steps, each one generation");
        assert_eq!(
            turn.general.as_ref().map(|g| g.text.as_str()),
            Some("Hello, how can I help?")
        );
        let run = turn.looked.run.clone().unwrap();
        let storage = state.storage.lock().unwrap();
        let kept = storage.bot_jobs().get(&run).unwrap().unwrap();
        assert_eq!(kept.kind, "turn");
        assert_eq!(kept.outcome.as_deref(), Some("answered"));
        assert_eq!(kept.turn_id.as_deref(), Some(turn.id.as_str()));
        let steps = storage.bot_jobs().steps(&run, 0, 100).unwrap();
        let tools: Vec<_> = steps.iter().filter_map(|s| s.tool.as_deref()).collect();
        assert_eq!(tools, ["clock_env", "answer"]);
        // Read back, the turn keeps the run it came from.
        let page = storage.chat().page(None, 5).unwrap();
        let meta: crate::features::bot::history::Meta =
            serde_json::from_str(&page.turns[0].entities).unwrap();
        assert_eq!(meta.looked.unwrap().run.as_deref(), Some(run.as_str()));
    }

    /// The ladder (§2.3): an answer that cites a record the run never
    /// issued fails its check, once more, and is never shown.
    #[test]
    fn an_answer_it_cant_check_is_never_shown() {
        force();
        let (_dir, state) = crate::features::bot::tests::state();
        let fake = Fake::steps(vec![ScriptStep::answer(
            &[("\u{201c}api\u{201d} finished.", &["r9"])],
            true,
        )]);
        let turn =
            crate::features::bot::commands::bot_ask_with(&state, &input("did api finish"), &fake)
                .unwrap();
        assert_eq!(turn.outcome, BotOutcome::DontKnow, "{turn:?}");
        assert_eq!(turn.unknown, Some(BotUnknown::Unverified));
        assert!(turn.written.is_none() && turn.general.is_none());
        assert_eq!(fake.calls.get(), 2, "the answer and its one retry");
    }

    /// `bot_agent` off (its default until the real-model gate passes
    /// through the loop): even an engine that runs guided steps answers
    /// single-shot.
    #[test]
    fn with_bot_agent_off_the_single_shot_path_answers() {
        let (_dir, state) = crate::features::bot::tests::state();
        let fake = Fake::steps(vec![ScriptStep::answer(&[("8.", &[])], false)]);
        let turn =
            crate::features::bot::commands::bot_ask_with(&state, &input("what is 3+5"), &fake)
                .unwrap();
        assert_ne!(turn.looked.reach, "run", "{turn:?}");
    }

    /// §8: a window under 4,096 tokens has no `BotStep` row: the
    /// single-shot path answers, and no run is kept.
    #[test]
    fn a_small_window_answers_single_shot() {
        force();
        let (_dir, state) = crate::features::bot::tests::state();
        let fake = Fake::steps(vec![ScriptStep::answer(&[("8.", &[])], false)]).with_window(2048);
        let turn =
            crate::features::bot::commands::bot_ask_with(&state, &input("what is 3+5"), &fake)
                .unwrap();
        assert_ne!(turn.looked.reach, "run", "{turn:?}");
        assert!(turn.looked.run.is_none());
    }
}
