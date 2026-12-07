//! ADR-0034 §2 (AJ-E3802): the seam between AI jobs and the engines that
//! run them. **Jobs declare three needs; engines declare three
//! capabilities against the same three,** plus the facts the router
//! orders by. Neither side knows the other: a new engine is one
//! [`AiEngine`] in `engines/`, a new job is one [`super::jobs::JobSpec`],
//! and adding either changes nothing in the other.
//!
//! The router ([`super::router`]) sees only [`Card`]s: no engine, tool or
//! model name lives outside the engines' own modules and the `models`
//! section's typed records (the architecture lint,
//! `scripts/tool_literal_lint.py`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use super::models::{Engine as ModelFormat, ModelEntry};
use crate::features::flags::Flag;

/// The least quality a job accepts, and what an engine's model gives.
/// Ordered: a job accepts its tier or better.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tier {
    /// A model we can't measure (the user's own server).
    Unknown,
    /// A 3B to 4B on-device model.
    Basic,
    /// A larger local model, if one is ever approved.
    Capable,
    /// A cloud engine (not built).
    Strong,
}

/// What a job needs (ADR-0034 §2: three needs, no more).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Needs {
    /// The least context, in tokens, the job can work in.
    pub context_tokens: u32,
    /// It drives look-ups (Chat's step loop, ADR-0034 §6.3).
    pub tools: bool,
    /// The least quality it accepts.
    pub tier: Tier,
}

/// Why an engine can't serve now: a key into the words module, never
/// text. Each is said in plain words by the surface that shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reason {
    /// This operating system has no such engine (yet).
    NotThisSystem,
    /// This computer can't run it (its chip, its memory).
    NotThisComputer,
    /// The system's AI is turned off; the user can turn it on.
    TurnedOff,
    /// The system is still getting its model ready.
    GettingReady,
    /// AI Juggler's own helper for it is missing from this build.
    HelperMissing,
    /// It isn't built in this version of AI Juggler.
    NotBuilt,
    /// It failed three times within an hour (ADR-0033 §3's health rule).
    Unhealthy,
    /// Its state couldn't be read; unknown fails closed.
    Unknown,
}

/// Whether an engine can take a job now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readiness {
    /// It can.
    Ready,
    /// It will be able to soon, by itself (a model being prepared).
    Preparing(Reason),
    /// It can't, here and now.
    NotHere(Reason),
}

/// One model an engine can run, as the router sees it: the three
/// capabilities, and the facts it orders by (never matches on).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    /// The engine's place in the registry: opaque to the router, the
    /// registry's own order as the last tie-break.
    pub engine: usize,
    /// The `models` section's id of the model it runs (its verdicts).
    pub model: String,
    /// The context it runs that model with, in tokens.
    pub context_tokens: u32,
    /// It can drive look-ups (guided steps, ADR-0034 §6.3).
    pub tools: bool,
    /// The model's quality.
    pub tier: Tier,
    /// It runs a file AI Juggler downloaded (D-121: zero disk first).
    pub uses_download: bool,
    /// Its helper is alive or its model loaded already.
    pub running: bool,
    /// Whether it can take a job now.
    pub ready: Readiness,
}

/// The shape guided output must take: a schema in the helpers' small
/// form (`{"type":"object","name":…,"properties":[{"name","description",
/// "schema"}]}` with `string`, `enum`, `bool`, `integer` and `array`), the
/// harness's form (AJ-E3709 v4). Every engine constrains its output to it
/// (ADR-0034 §2: guided output is a floor, not a need).
pub type Shape = serde_json::Value;

/// How a generation decodes (D-149). A first attempt keeps the model's
/// tested decoding; a job's retry after a failed check samples, so the
/// rejected draft isn't written again word for word.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Decoding {
    /// The model's tested decoding (Apple's: greedy; a downloaded
    /// model's: its entry's sampling).
    #[default]
    Tested,
    /// A seeded sample at this temperature (thousandths).
    Sampled {
        /// The temperature × 1000.
        temperature_milli: u32,
        /// The seed (the job derives it from what it asks and the attempt).
        seed: u32,
    },
}

impl Decoding {
    /// The temperature a retry samples at (thousandths): the harness v6
    /// value its rounds measure (`core6.RETRY_TEMPERATURE`).
    pub const RETRY_TEMPERATURE_MILLI: u32 = 600;

    /// The sample for retry `n` (1, 2, …) of a request keyed `key`; `Tested`
    /// for the first attempt (`n` 0).
    #[must_use]
    pub fn for_attempt(key: &str, n: u32) -> Self {
        if n == 0 {
            return Self::Tested;
        }
        // FNV-1a: stable across runs and builds, no dependency.
        let mut hash: u32 = 0x811c_9dc5;
        for byte in key.bytes().chain(n.to_le_bytes()) {
            hash ^= u32::from(byte);
            hash = hash.wrapping_mul(0x0100_0193);
        }
        Self::Sampled {
            temperature_milli: Self::RETRY_TEMPERATURE_MILLI,
            seed: hash,
        }
    }
}

/// One generation a job asks of an engine.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Request {
    /// The job's instructions (the frame, ADR-0033 §1).
    pub instructions: String,
    /// The framed prompt.
    pub prompt: String,
    /// The output's shape; `None` for plain text.
    pub shape: Option<Shape>,
    /// The most output tokens.
    pub max_tokens: u32,
    /// How it decodes (a retry samples, D-149).
    pub decoding: Decoding,
    /// ADR-0040 §4.1: the tools this step may call, and how. An engine
    /// that can't take native tools ignores the offer; the JSON protocol's
    /// calls then come back as the guided output `shape` asks for, so the
    /// caller reads them from [`Draft::text`] instead of [`Draft::calls`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<ToolOffer>,
}

/// ADR-0040 §4.1: the tools one agent step offers its engine.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ToolOffer {
    /// The offered tools, in the order the model sees them.
    pub tools: Vec<OfferedTool>,
    /// How the calls come back.
    pub protocol: ToolProtocol,
}

/// One offered tool: its registry name, its one line for the model, and
/// its arguments' shape (the helpers' small schema form, [`Shape`]).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct OfferedTool {
    /// Its name in the registry (snake case, unique).
    pub name: String,
    /// When to use it, in one line.
    pub summary: String,
    /// Its arguments' shape.
    pub args: Shape,
}

/// How an engine returns a step's tool calls (ADR-0040 §4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolProtocol {
    /// The engine's own tool calling (Apple's `Tool`, a GGUF template's
    /// tools): the calls come back in [`Draft::calls`] with
    /// [`Finish::Calls`].
    Native,
    /// One guided-output object, `{"calls": [{"name", "arguments"}]}`, in
    /// [`Draft::text`]: every engine with guided output can run it.
    Json,
}

/// One tool call a model made: data the loop validates before anything
/// runs (ADR-0040 §3.5), never trusted as is.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ToolCallDraft {
    /// The tool's name, as the model gave it.
    pub name: String,
    /// Its arguments, as the model gave them.
    pub arguments: serde_json::Value,
}

/// How a generation ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Finish {
    /// The model finished.
    Stop,
    /// It hit the token limit (the job's gate rejects a cut answer).
    Length,
    /// It ended at native tool calls ([`Draft::calls`], ADR-0040 §4.2):
    /// the step is cut there and the caller runs the tools.
    Calls,
}

/// What an engine wrote: data for the job's own check, never shown as is.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Draft {
    /// The text, or the guided output's JSON.
    pub text: String,
    /// How it ended.
    pub finish: Finish,
    /// The tokens the engine itself counted (AJ-E3825): `None` where it
    /// didn't say; a caller that shows a figure for one labels it an
    /// estimate, never passing a guess off as a count.
    pub usage: Usage,
    /// ADR-0040 §4.1: the native tool calls the step ended at (with
    /// [`Finish::Calls`]); empty for every other generation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub calls: Vec<ToolCallDraft>,
}

/// The engine's own token counts for one generation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Usage {
    /// Tokens read (instructions and prompt), when the engine said.
    pub input: Option<u32>,
    /// Tokens written, when the engine said.
    pub output: Option<u32>,
}

/// What a started engine says of itself (AJ-E3825: Bot's header, "which
/// model are you", the Models page).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Started {
    /// The context it runs the model with, in tokens (the engine's own
    /// figure: the helper's `context_size`, or the context loaded).
    pub context_tokens: u32,
    /// The model's version as the engine knows it (the system's version
    /// for the system's own model), when it says.
    pub version: Option<String>,
}

/// Why a generation gave nothing. Closed, and never carries text: the job
/// falls back to its plain path (ADR-0033 §3: one model attempt, never a
/// chain of engines).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineError {
    /// The engine can't serve now ([`Readiness::NotHere`]).
    NotHere(Reason),
    /// The model refused, or its guardrails stopped it.
    Refused,
    /// The prompt didn't fit the context.
    TooLong,
    /// The deadline passed; the helper was stopped.
    TimedOut,
    /// The job asked it to stop.
    Stopped,
    /// The helper died or broke the protocol.
    Crashed,
    /// The engine doesn't run this model.
    Unsupported,
}

/// 0.5.7: a text's embeddings, from an engine that has them (smart
/// context's whole-prompt ranking). Computed on this Mac only; a
/// question's is never stored, logged or sent.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Embedding {
    /// The whole text's vector.
    pub sentence: Vec<f32>,
    /// The mean word vector of its content words, when any has one.
    pub words: Option<Vec<f32>>,
}

/// 0.5.7: a text's language as the engine's recognizer reads it (Apple's:
/// macOS's `NLLanguageRecognizer`, built in, never an asset): the
/// dominant language and the likeliest ones, each a BCP 47 code ("de",
/// "en") with its probability. Computed on this Mac; nothing is kept.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LanguageGuess {
    /// The dominant language, when the recognizer named one.
    pub dominant: Option<String>,
    /// The likeliest languages, most likely first.
    pub hypotheses: Vec<(String, f32)>,
}

impl LanguageGuess {
    /// The probability the text is in `code` (0 when not among the
    /// likeliest).
    #[must_use]
    pub fn chance(&self, code: &str) -> f32 {
        self.hypotheses
            .iter()
            .find(|(c, _)| c == code)
            .map_or(0.0, |(_, p)| *p)
    }
}

/// A job's stop: a shared flag and a deadline (ADR-0034 §4.2).
#[derive(Debug, Clone)]
pub struct Stop {
    flag: Arc<AtomicBool>,
    deadline: Instant,
}

impl Stop {
    /// A stop that fires at `deadline`, or when [`Stop::stop`] is called.
    #[must_use]
    pub fn at(deadline: Instant) -> Self {
        Self {
            flag: Arc::new(AtomicBool::new(false)),
            deadline,
        }
    }

    /// The same stop with another deadline: a step with its own time
    /// limit (loading a model), still stopped with the job.
    #[must_use]
    pub fn until(&self, deadline: Instant) -> Self {
        Self {
            flag: Arc::clone(&self.flag),
            deadline,
        }
    }

    /// Asks the job to stop.
    pub fn stop(&self) {
        self.flag.store(true, Ordering::Relaxed);
    }

    /// Whether it was asked to stop.
    #[must_use]
    pub fn stopped(&self) -> bool {
        self.flag.load(Ordering::Relaxed)
    }

    /// When it must end.
    #[must_use]
    pub const fn deadline(&self) -> Instant {
        self.deadline
    }
}

/// An engine: what it can serve now ([`AiEngine::cards`], pure), asking
/// the system again ([`AiEngine::probe`], lazily), and one generation
/// ([`AiEngine::respond`]). Nothing is started or loaded until a job asks.
pub trait AiEngine: Send + Sync {
    /// One card per model in `models` this engine can run, from its last
    /// probe: pure, no I/O, microseconds. An engine that runs none of
    /// them gives none.
    fn cards(&self, engine: usize, models: &[ModelEntry]) -> Vec<Card>;

    /// Asks the system again whether this engine can run: may start a
    /// short-lived helper, never loads a model. Off the window's thread.
    fn probe(&self);

    /// One generation with `model` (a card's), lazily starting what it
    /// needs.
    ///
    /// # Errors
    ///
    /// [`EngineError`]: the job then shows its plain path.
    fn respond(&self, model: &str, request: &Request, stop: &Stop) -> Result<Draft, EngineError>;

    /// 0.5.7: `texts`' embeddings in `language` (BCP 47), one per text,
    /// from what the engine ships (never a download). An engine without
    /// any, or busy with a generation, says so and the caller ranks by
    /// words alone.
    ///
    /// # Errors
    ///
    /// [`EngineError::Unsupported`] (no embeddings here or for this
    /// language), [`EngineError::TimedOut`] (busy with a generation:
    /// answering would wait), or why it couldn't start.
    fn embed(
        &self,
        texts: &[String],
        language: &str,
        stop: &Stop,
    ) -> Result<Vec<Embedding>, EngineError> {
        let _ = (texts, language, stop);
        Err(EngineError::Unsupported)
    }

    /// 0.5.7: `texts`' languages, from the recognizer the engine ships
    /// (never a download). An engine without one, or busy with a
    /// generation, says so and the caller reads the words instead.
    ///
    /// # Errors
    ///
    /// As [`AiEngine::embed`].
    fn languages(&self, texts: &[String], stop: &Stop) -> Result<Vec<LanguageGuess>, EngineError> {
        let _ = (texts, stop);
        Err(EngineError::Unsupported)
    }

    /// AJ-E3825: starts what `model` needs and checks it answers (the
    /// helper's hello, the model loaded), keeping it for the next
    /// request until it has been idle a while. An engine with nothing to
    /// start can't serve.
    ///
    /// # Errors
    ///
    /// [`EngineError`]: why it didn't start.
    fn start(&self, model: &str, stop: &Stop) -> Result<Started, EngineError> {
        let _ = (model, stop);
        Err(EngineError::Unsupported)
    }

    /// Whether what it started is still running (not stopped after its
    /// idle time).
    fn running(&self) -> bool {
        false
    }

    /// Lets go of what it holds (a helper, a loaded model).
    fn release(&self);

    /// ADR-0035 §11.4: the engine's own stop, declared in its module: an
    /// `OffOnly` flag the signed file may turn off to stop every model the
    /// engine runs (a flaw in its runner), and the file format those
    /// models have. `None`: it has no stop of its own.
    fn stop_switch(&self) -> Option<StopSwitch> {
        None
    }
}

/// An engine's stop (ADR-0035 §11.4): while `flag` is off, the engine
/// gives no card, starts nothing and lets go of what it holds, and no
/// model of `format` is offered for download. The files stay until the
/// user removes them; jobs fall back to another engine or their plain
/// path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StopSwitch {
    /// The engine's kill switch (`OffOnly`, on by default).
    pub flag: &'static Flag,
    /// The `models` section's format the engine runs.
    pub format: ModelFormat,
}

#[cfg(test)]
mod tool_seam_tests {
    #![allow(
        clippy::unwrap_used,
        clippy::indexing_slicing,
        reason = "a test: a failed step fails the test"
    )]

    use super::{
        Decoding, Draft, Finish, OfferedTool, Request, ToolCallDraft, ToolOffer, ToolProtocol,
    };
    use crate::features::ai::scripted::ScriptStep;

    fn plain() -> Request {
        Request {
            instructions: "i".to_owned(),
            prompt: "p".to_owned(),
            shape: None,
            max_tokens: 10,
            decoding: Decoding::Tested,
            tools: None,
        }
    }

    /// ADR-0040 §4.1: a request with no offer reads and writes as before
    /// (an older message without `tools` still reads), and an offer
    /// round-trips.
    #[test]
    fn a_request_without_an_offer_keeps_its_wire_and_an_offer_round_trips() {
        let text = serde_json::to_string(&plain()).unwrap();
        assert!(!text.contains("tools"), "{text}");
        let old: Request = serde_json::from_str(&text).unwrap();
        assert_eq!(old, plain());
        let offered = Request {
            tools: Some(ToolOffer {
                tools: vec![OfferedTool {
                    name: "clock_env".to_owned(),
                    summary: "Now".to_owned(),
                    args: serde_json::json!({"type": "object", "properties": []}),
                }],
                protocol: ToolProtocol::Json,
            }),
            ..plain()
        };
        let back: Request =
            serde_json::from_str(&serde_json::to_string(&offered).unwrap()).unwrap();
        assert_eq!(back, offered);
    }

    /// The scripted step mode: native calls end the step at them; the
    /// JSON protocol's calls are guided text; a failure is the engine's.
    #[test]
    fn scripted_steps_give_native_calls_json_calls_and_failures() {
        let native = ScriptStep::Native(vec![ToolCallDraft {
            name: "clock_env".to_owned(),
            arguments: serde_json::json!({}),
        }])
        .draft()
        .unwrap();
        assert_eq!(native.finish, Finish::Calls);
        assert_eq!(native.calls.len(), 1);
        let json = ScriptStep::call("get_record", serde_json::json!({"ref": "r1"}))
            .draft()
            .unwrap();
        assert!(json.calls.is_empty());
        assert_eq!(json.finish, Finish::Stop);
        assert!(json.text.contains("\"get_record\""));
        let text = serde_json::to_string(&json).unwrap();
        assert!(!text.contains("\"calls\":[]"), "{text}");
        let back: Draft = serde_json::from_str(&text).unwrap();
        assert_eq!(back, json);
        assert!(
            ScriptStep::Fail(crate::features::ai::run::AiFailure::TimedOut)
                .draft()
                .is_err()
        );
    }

    /// Bot's fake in step mode answers its script in order, the last
    /// repeated, and reports the window it was given.
    #[test]
    fn bots_fake_in_step_mode_answers_its_script_in_order() {
        use crate::features::bot::model::BotModel as _;
        let fake = crate::features::bot::fake::Fake::steps(vec![
            ScriptStep::call("clock_env", serde_json::json!({})),
            ScriptStep::answer(&[("It is noon.", &[])], false),
        ])
        .with_window(8192);
        let stop = super::Stop::at(std::time::Instant::now() + std::time::Duration::from_secs(5));
        let texts: Vec<String> = (0..3)
            .map(|_| fake.generate(&plain(), &stop).unwrap().draft.text)
            .collect();
        assert!(texts[0].contains("clock_env"));
        assert!(texts[1].contains("It is noon."));
        assert_eq!(texts[2], texts[1]);
        assert_eq!(fake.status().context_tokens, Some(8192));
        assert_eq!(fake.calls.get(), 3);
    }
}
