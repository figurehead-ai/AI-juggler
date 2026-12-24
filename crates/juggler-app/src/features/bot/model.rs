//! AJ-E3825: Bot's model, as Bot sees it: the engine's status (its name,
//! version and window) and one generation. [`Live`] goes through the AI
//! broker (ADR-0041: its first generation in lane 1, the steps after it in
//! lane 2, one owner per question); the tests use a fake that counts its
//! calls, so a reply made without one fails them.

use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::features::ai::broker::{AiRequest, Lane, Work, lane_of};
use crate::features::ai::dto::AiJob;
use crate::features::ai::engine::{Request, Stop, ToolProtocol};
use crate::features::ai::run::{self, AiEngineStatusInfo, AiFailure, Generated};
use crate::features::ai::service::Service;
use crate::state::AppState;

/// Bot's model.
pub trait BotModel {
    /// The engine now, starting nothing.
    fn status(&self) -> AiEngineStatusInfo;

    /// One generation, the engine started first when it isn't running.
    ///
    /// # Errors
    ///
    /// The [`AiFailure`], logged by kind.
    fn generate(&self, request: &Request, stop: &Stop) -> Result<Generated, AiFailure>;

    /// ADR-0040 §1: one agent step in `lane` (a sub-agent's in lane 2, a
    /// background job's in lane 4); `None` keeps the question's own rule
    /// (its first generation in lane 1, the rest in lane 2).
    ///
    /// # Errors
    ///
    /// As [`BotModel::generate`].
    fn generate_in(
        &self,
        request: &Request,
        stop: &Stop,
        lane: Option<Lane>,
    ) -> Result<Generated, AiFailure> {
        let _ = lane;
        self.generate(request, stop)
    }

    /// ADR-0040 §4.2: how this model's agent steps are offered tools (the
    /// `models` entry's `tools`): JSON unless the real-model gate set
    /// native for it. An engine that can't take native tools ignores the
    /// offer and answers the step's guided output instead.
    fn tool_protocol(&self) -> ToolProtocol {
        ToolProtocol::Json
    }

    /// ADR-0040 §8: the engine runs the agent loop's guided steps (every
    /// engine with guided output can). One that can't answers single-shot,
    /// as does a window under 4,096 tokens (no `BotStep` row fits).
    fn runs_steps(&self) -> bool {
        false
    }

    /// 0.5.7 (smart context's whole-prompt search, [`super::meaning`]):
    /// `texts`' embeddings in `language` from the engine Bot runs on, on
    /// this Mac; why not, in words for the one log line, when it has none
    /// now. None by default.
    ///
    /// # Errors
    ///
    /// Why there are none.
    fn embed(
        &self,
        texts: &[String],
        language: &str,
    ) -> Result<Vec<crate::features::ai::engine::Embedding>, String> {
        let _ = (texts, language);
        Err("this model has no embeddings".to_owned())
    }

    /// 0.5.7 (the reply's language, the question's): `texts`' languages
    /// from the engine Bot runs on, on this Mac; why not, in words for the
    /// one log line, when it has no recognizer now. None by default.
    ///
    /// # Errors
    ///
    /// Why there is none.
    fn languages(
        &self,
        texts: &[String],
    ) -> Result<Vec<crate::features::ai::engine::LanguageGuess>, String> {
        let _ = texts;
        Err("this model has no language recognizer".to_owned())
    }
}

/// A model that wraps another (`self.$inner`) answers as it does on the
/// engine: its status, how its steps are offered tools and whether it runs
/// them; only its generations are its own.
macro_rules! inner_model_answers {
    ($inner:ident) => {
        fn status(&self) -> crate::features::ai::run::AiEngineStatusInfo {
            self.$inner.status()
        }

        fn tool_protocol(&self) -> crate::features::ai::engine::ToolProtocol {
            self.$inner.tool_protocol()
        }

        fn runs_steps(&self) -> bool {
            self.$inner.runs_steps()
        }

        crate::features::bot::model::inner_model_reads!($inner);
    };
}
pub(crate) use inner_model_answers;

/// A model whose reads of text (embeddings, languages) are another's
/// (`self.$inner`), as they are on that engine.
macro_rules! inner_model_reads {
    ($inner:ident) => {
        fn embed(
            &self,
            texts: &[String],
            language: &str,
        ) -> Result<Vec<crate::features::ai::engine::Embedding>, String> {
            self.$inner.embed(texts, language)
        }

        fn languages(
            &self,
            texts: &[String],
        ) -> Result<Vec<crate::features::ai::engine::LanguageGuess>, String> {
            self.$inner.languages(texts)
        }
    };
}
pub(crate) use inner_model_reads;

/// The app's model: Bot's job through `service`'s broker, for one
/// question.
pub struct Live<'a> {
    /// The AI service (the app's own, or a test's over fake helpers).
    service: &'a Service,
    /// The app.
    state: &'a Arc<AppState>,
    /// Generations asked so far for this question.
    steps: Cell<u32>,
    /// This question's owner key in the broker.
    owner: String,
}

/// The longest a question's embedding may take, the helper's start
/// included (the step after it would start the helper anyway).
const EMBED_WAIT: std::time::Duration = std::time::Duration::from_millis(1500);

thread_local! {
    /// When this thread's embeddings must end by ([`embeds_by`]).
    static EMBEDS_BY: Cell<Option<std::time::Instant>> = const { Cell::new(None) };
}

/// While it lives, the embeddings and language reads asked on this thread
/// end by `by` at the latest: the smart context's gathering limit (the
/// coordinator's ruling, 2026-12-23), so a slow embedding never holds a
/// chat turn past it. One already past it isn't asked.
#[must_use]
pub(crate) fn embeds_by(by: Option<std::time::Instant>) -> EmbedsBy {
    EmbedsBy(EMBEDS_BY.replace(by))
}

/// [`embeds_by`]'s guard: the limit before it comes back when it drops.
pub(crate) struct EmbedsBy(Option<std::time::Instant>);

impl Drop for EmbedsBy {
    fn drop(&mut self) {
        EMBEDS_BY.set(self.0);
    }
}

/// An embedding's or a language read's stop: [`EMBED_WAIT`] from now,
/// patient on a test's pinned clock, and never past [`embeds_by`]'s limit.
pub(crate) fn embed_stop() -> Result<Stop, String> {
    let now = std::time::Instant::now();
    let wait = now + juggler_core::clock::patient(EMBED_WAIT);
    match EMBEDS_BY.get() {
        Some(by) if by <= now => Err("the smart context's gathering limit was reached".to_owned()),
        Some(by) => Ok(Stop::at(wait.min(by))),
        None => Ok(Stop::at(wait)),
    }
}

/// Each question's owner key.
static QUESTIONS: AtomicU64 = AtomicU64::new(1);

impl<'a> Live<'a> {
    /// Bot's model for one question on `service`.
    #[must_use]
    pub fn new(service: &'a Service, state: &'a Arc<AppState>) -> Self {
        Self {
            service,
            state,
            steps: Cell::new(0),
            owner: format!("bot-{}", QUESTIONS.fetch_add(1, Ordering::Relaxed)),
        }
    }
}

impl BotModel for Live<'_> {
    fn status(&self) -> AiEngineStatusInfo {
        run::status_on(self.service, self.state, AiJob::Bot)
    }

    fn generate(&self, request: &Request, stop: &Stop) -> Result<Generated, AiFailure> {
        self.generate_in(request, stop, None)
    }

    fn tool_protocol(&self) -> ToolProtocol {
        crate::features::ai::service::route_on(self.service, self.state, AiJob::Bot.job())
            .map_or(ToolProtocol::Json, |routed| routed.tools)
    }

    /// Both engines AI Juggler runs (Apple's model, the local helper) hold
    /// a generation to a guided shape.
    fn runs_steps(&self) -> bool {
        true
    }

    /// Outside the broker: an engine busy with a generation says so at
    /// once and the turn ranks by words (`EMBED_WAIT` at most).
    fn embed(
        &self,
        texts: &[String],
        language: &str,
    ) -> Result<Vec<crate::features::ai::engine::Embedding>, String> {
        crate::features::ai::service::embed_on(
            self.service,
            self.state,
            AiJob::Bot.job(),
            texts,
            language,
            // 0.5.11 (D-200): patient on a test's pinned clock, so the
            // gate's turn never ranks by words because the machine was slow.
            &embed_stop()?,
        )
        .map_err(|(why, engine)| format!("{why:?} on {engine:?}"))
    }

    /// Outside the broker, as [`Self::embed`].
    fn languages(
        &self,
        texts: &[String],
    ) -> Result<Vec<crate::features::ai::engine::LanguageGuess>, String> {
        crate::features::ai::service::languages_on(
            self.service,
            self.state,
            AiJob::Bot.job(),
            texts,
            &embed_stop()?,
        )
        .map_err(|(why, engine)| format!("{why:?} on {engine:?}"))
    }

    fn generate_in(
        &self,
        request: &Request,
        stop: &Stop,
        lane: Option<Lane>,
    ) -> Result<Generated, AiFailure> {
        self.service.ensure_probed(&self.state.data_dir);
        let asked_before = self.steps.get();
        self.steps.set(asked_before.saturating_add(1));
        let asked = AiRequest::new(AiJob::Bot, Work::Generate(request.clone()), stop.deadline())
            .in_lane(lane.unwrap_or_else(|| lane_of(AiJob::Bot, asked_before)))
            .owned_by(&self.owner);
        self.service
            .client(self.state)
            .submit(asked)
            .wait_or_stop(stop)
            .map_err(AiFailure::from)
    }
}

/// AJ-E3829's seam: one question through Bot's real routing on
/// `service`'s engine (the app's, or a check's own over the real helper),
/// kept like any turn; the turn, its outcome and the model that wrote it.
#[derive(Debug, Clone)]
pub struct CheckedTurn {
    /// The turn as the window gets it.
    pub turn: super::dto::BotTurnInfo,
    /// Its outcome's code (`answered`, `general`, `failed`, …).
    pub outcome: &'static str,
    /// The model that wrote it, from the engine's own name.
    pub model_name: Option<String>,
}

/// See [`CheckedTurn`].
///
/// # Errors
///
/// As [`super::commands::bot_ask_with`].
pub fn ask_for_check(
    state: &Arc<AppState>,
    service: &Service,
    question: &str,
) -> crate::error::AppResult<CheckedTurn> {
    let live = Live::new(service, state);
    let turn = super::commands::bot_ask_with(
        state,
        &super::dto::BotAskInput {
            question: question.to_owned(),
            scope: None,
            again: None,
            refs: Vec::new(),
            here: None,
            setup: None,
        },
        &live,
    )?;
    let model_name =
        words_model(&turn).or_else(|| turn.details.as_ref().map(|d| d.model_name.clone()));
    Ok(CheckedTurn {
        outcome: turn.outcome.code(),
        model_name,
        turn,
    })
}

/// The model that wrote a turn's words: its written answer's, else its
/// general reply's.
pub(crate) fn words_model(turn: &super::dto::BotTurnInfo) -> Option<String> {
    turn.written
        .as_ref()
        .map(|w| w.model_name.clone())
        .or_else(|| turn.general.as_ref().map(|g| g.model_name.clone()))
}
