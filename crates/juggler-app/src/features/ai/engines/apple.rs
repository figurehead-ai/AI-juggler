//! ADR-0033 §4.1 (AJ-E3802): Apple's on-device model, through AI
//! Juggler's Swift helper `juggler-apple-ai`
//! (`crates/juggler-app/helpers/juggler-apple-ai.swift`, built by
//! `scripts/build_apple_ai_helper.sh`).
//!
//! **It works only when Apple Intelligence is available and on.** The OS
//! seam answers first ([`juggler_platform::ai::system_model`]): on an
//! Intel Mac, a macOS before 26, Windows or Linux the helper is never
//! started. Otherwise the helper's `hello` carries the model's own
//! availability (`SystemLanguageModel.default.availability`) and context
//! size; a probe starts it, reads that line and lets it go. No model is
//! loaded until a job asks ([`AiEngine::respond`]); the helper then stays
//! for the next request and exits by itself after 60 s idle.
//!
//! It serves the `models` section's `apple_builtin` entry and nothing
//! else: no download, `Basic` tier, look-ups through guided steps.
//!
//! The helper also reads the network path (`NWPathMonitor`, a Swift-only
//! API, ADR-0033 §10) for the model download's pause: [`network_path`],
//! on any macOS, from a helper of its own that goes when it answered.

use std::path::PathBuf;
use std::sync::atomic::{self, AtomicBool};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use juggler_platform::ai::SystemModel;

use super::helper::{Health, Helper, StartFailure};
use crate::features::ai::{
    engine::{
        AiEngine, Card, Decoding, Draft, Embedding, EngineError, Finish, LanguageGuess, Readiness,
        Reason, Request, Started, Stop, Tier, ToolCallDraft, ToolProtocol, Usage,
    },
    models::{Engine as ModelEngine, ModelEntry, recommend::AppleAi},
};

/// The helper's file name, beside AI Juggler's own executable.
pub const PROGRAM: &str = "juggler-apple-ai";

/// The last part of the identifier the helper is signed as (its embedded
/// Info.plist, `helpers/juggler-apple-ai.Info.plist`), after the build's
/// identity's prefix (AJ-E3822).
pub const IDENTIFIER_SUFFIX: &str = "apple-ai";

/// The identifier this edition's helper is signed as: the app runs no
/// helper signed as anything else, and the App Sandbox names its
/// container after it (AJ-E3822: `ai.figurehead.juggler.apple-ai` for AI
/// Juggler and Nightly, `ai.figurehead.juggler.dev.apple-ai` for Dev).
#[must_use]
pub fn identifier() -> String {
    crate::edition::current().helper_identifier(IDENTIFIER_SUFFIX)
}

/// The protocol version this build speaks (5: `language`, 4: `embed`,
/// both 0.5.7; 3 added native tools, ADR-0040 §4.2; 2 the `network`
/// request).
pub const PROTOCOL: u64 = 5;

/// The first protocol with `embed`.
const EMBEDS: u64 = 4;

/// The first protocol with `language`.
const LANGUAGES: u64 = 5;

/// The most texts one `embed` request asks: each answer line stays under
/// the helper's 64 KB (a text's two vectors are about 4.4 KB packed).
const EMBED_BATCH: usize = 8;

/// The oldest protocol this build still runs (2: everything but native
/// tools). A helper on it is offered no tools; the step's guided output
/// carries its calls instead (the JSON protocol).
pub const PROTOCOL_MIN: u64 = 2;

/// Whether a helper's hello names a protocol this build runs.
fn speaks(hello: &serde_json::Value) -> bool {
    hello["protocol"]
        .as_u64()
        .is_some_and(|n| (PROTOCOL_MIN..=PROTOCOL).contains(&n))
}

/// How long a network-path reading may take, the helper's start included.
const NETWORK_WAIT: Duration = Duration::from_secs(5);

/// The network path as the system's monitor sees it now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetworkPath {
    /// A path is up.
    pub satisfied: bool,
    /// It costs money or data: a hotspot, cellular.
    pub expensive: bool,
    /// Low Data Mode is on for it.
    pub constrained: bool,
}

/// The network path, read by a short-lived helper at `program` (the
/// app's own when `None`); `None` when there is no helper, it isn't on
/// this protocol, or it couldn't tell.
#[must_use]
pub fn network_path(program: Option<PathBuf>) -> Option<NetworkPath> {
    let engine = Apple::with_program(program);
    let program = engine.program()?;
    let mut helper = Helper::start(&program, HELLO_WAIT).ok()?;
    if !speaks(&helper.hello) {
        return None;
    }
    let stop = Stop::at(Instant::now() + NETWORK_WAIT);
    let answer = helper
        .ask(&serde_json::json!({ "id": 1, "op": "network" }), &stop)
        .ok()?;
    if answer["id"].as_u64() != Some(1) || !answer["error"].is_null() {
        return None;
    }
    Some(NetworkPath {
        satisfied: answer["satisfied"].as_bool()?,
        expensive: answer["expensive"].as_bool()?,
        constrained: answer["constrained"].as_bool()?,
    })
}

/// How long a starting helper may take to say hello.
const HELLO_WAIT: Duration = Duration::from_secs(5);

/// AJ-E3825: how long a started helper stays with nothing to do before
/// it is stopped (the helper's own `idleSeconds`, so the two agree; the
/// app stops and reaps it at the same time, leaving nothing behind).
pub const IDLE_STOP: Duration = Duration::from_secs(60);

/// How often the idle watch looks.
const IDLE_LOOK: Duration = Duration::from_millis(500);

/// The context the model is assumed to have when the helper doesn't say
/// (macOS 26's figure).
const DEFAULT_CONTEXT: u32 = 4_096;

/// The model's own answer, from the helper's hello.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
    /// On and ready.
    Available,
    /// This Mac can't run it.
    NotEligible,
    /// Apple Intelligence is turned off.
    NotEnabled,
    /// The system is still getting the model.
    NotReady,
    /// The helper ran on a macOS without the model.
    NotThisOs,
    /// A word this build doesn't know: unknown fails closed.
    Unknown,
}

impl Availability {
    fn from_word(word: &str) -> Self {
        match word {
            "available" => Self::Available,
            "device_not_eligible" => Self::NotEligible,
            "apple_intelligence_not_enabled" => Self::NotEnabled,
            "model_not_ready" => Self::NotReady,
            "not_this_os" => Self::NotThisOs,
            _ => Self::Unknown,
        }
    }
}

/// What the engine last saw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seen {
    /// Not asked yet.
    NotAsked,
    /// The OS seam said no; the helper wasn't started.
    Os(SystemModel),
    /// The helper isn't in the app (or isn't safe to run: its owner or
    /// its code signature).
    Missing,
    /// The helper said this.
    Model {
        /// The model's availability.
        availability: Availability,
        /// Its context, in tokens.
        context_tokens: u32,
    },
    /// The helper didn't answer properly: couldn't check.
    Failed,
    /// The helper started and said nothing in time: couldn't check (a
    /// system prompt about it may be waiting for the user, AJ-E3823).
    NoAnswer,
    /// The system refused to run the helper, or stopped it (AJ-E3823).
    Blocked,
}

impl Seen {
    /// The card's readiness for what was seen.
    #[must_use]
    pub const fn readiness(self) -> Readiness {
        match self {
            Self::Model {
                availability: Availability::Available,
                ..
            } => Readiness::Ready,
            Self::Model {
                availability: Availability::NotReady,
                ..
            } => Readiness::Preparing(Reason::GettingReady),
            Self::Model {
                availability: Availability::NotEnabled,
                ..
            } => Readiness::NotHere(Reason::TurnedOff),
            Self::Model {
                availability: Availability::NotEligible,
                ..
            }
            | Self::Os(SystemModel::NotThisChip | SystemModel::NotThisVersion) => {
                Readiness::NotHere(Reason::NotThisComputer)
            }
            Self::Model {
                availability: Availability::NotThisOs,
                ..
            }
            | Self::Os(SystemModel::NotThisSystem) => Readiness::NotHere(Reason::NotThisSystem),
            Self::Missing => Readiness::NotHere(Reason::HelperMissing),
            Self::Os(SystemModel::MayHave)
            | Self::NotAsked
            | Self::Failed
            | Self::NoAnswer
            | Self::Blocked
            | Self::Model {
                availability: Availability::Unknown,
                ..
            } => Readiness::NotHere(Reason::Unknown),
        }
    }

    /// Apple Intelligence for the recommendation (AJ-E3811). Only the
    /// model's own answer or the OS seam says "this Mac can't run it"; a
    /// probe that failed, got no answer or was blocked couldn't check
    /// (AJ-E3823), and never leads to a download.
    #[must_use]
    pub const fn apple_ai(self) -> AppleAi {
        match self {
            Self::Model {
                availability: Availability::Available,
                ..
            } => AppleAi::On,
            Self::Model {
                availability: Availability::NotEnabled,
                ..
            } => AppleAi::Off,
            Self::Model {
                availability: Availability::NotReady,
                ..
            } => AppleAi::Preparing,
            Self::Model {
                availability: Availability::NotEligible | Availability::NotThisOs,
                ..
            }
            | Self::Os(
                SystemModel::NotThisChip | SystemModel::NotThisVersion | SystemModel::NotThisSystem,
            ) => AppleAi::Unavailable,
            Self::NoAnswer => AppleAi::NoAnswer,
            Self::Blocked => AppleAi::Blocked,
            Self::Os(SystemModel::MayHave)
            | Self::NotAsked
            | Self::Missing
            | Self::Failed
            | Self::Model {
                availability: Availability::Unknown,
                ..
            } => AppleAi::Unchecked,
        }
    }

    /// Why it can't serve, for a state that isn't ready.
    const fn readiness_reason(self) -> Reason {
        match self.readiness() {
            Readiness::NotHere(why) | Readiness::Preparing(why) => why,
            Readiness::Ready => Reason::Unknown,
        }
    }

    const fn context_tokens(self) -> u32 {
        match self {
            Self::Model { context_tokens, .. } if context_tokens > 0 => context_tokens,
            _ => DEFAULT_CONTEXT,
        }
    }
}

/// The Apple engine.
#[derive(Debug)]
pub struct Apple {
    /// The helper, when a test names it; otherwise beside the app.
    program: Option<PathBuf>,
    /// The started helper, shared with its idle watch.
    helper: Arc<Mutex<Option<Helper>>>,
    /// When it last answered (or started).
    used: Arc<Mutex<Instant>>,
    /// How long it may idle before it is stopped ([`IDLE_STOP`]).
    idle: Duration,
    /// An idle watch is running.
    watching: Arc<AtomicBool>,
    health: Health<Seen>,
    next_id: Mutex<u64>,
    /// The last quick read left behind unanswered (0: none). While one is
    /// open, a new ask doesn't hold off the idle stop: a helper that has
    /// answered nothing for [`IDLE_STOP`] since its oldest open request
    /// is stopped and the next read starts another (the reviewer,
    /// 2026-12-23).
    owed: Mutex<u64>,
}

impl Apple {
    /// The engine, its helper beside AI Juggler's executable.
    #[must_use]
    pub fn new() -> Self {
        Self::with_program(None)
    }

    /// The engine with its helper at `program` (tests).
    #[must_use]
    pub fn with_program(program: Option<PathBuf>) -> Self {
        Self::with_idle(program, IDLE_STOP)
    }

    /// The engine with its helper at `program`, stopped after `idle`
    /// with nothing to do (tests of the idle stop).
    #[must_use]
    pub fn with_idle(program: Option<PathBuf>, idle: Duration) -> Self {
        Self {
            program,
            helper: Arc::new(Mutex::new(None)),
            used: Arc::new(Mutex::new(Instant::now())),
            idle,
            watching: Arc::new(AtomicBool::new(false)),
            health: Health::new(Seen::NotAsked),
            next_id: Mutex::new(0),
            owed: Mutex::new(0),
        }
    }

    /// The started helper's process id (tests: that the idle stop left
    /// nothing behind).
    #[must_use]
    pub fn helper_pid(&self) -> Option<u32> {
        self.helper
            .lock()
            .ok()
            .and_then(|slot| slot.as_ref().map(Helper::pid))
    }

    /// It runs one model, the one its card named (the router sends no
    /// other), and not while unhealthy.
    fn may_serve(&self, model: &str) -> Result<(), EngineError> {
        if model.is_empty() {
            return Err(EngineError::Unsupported);
        }
        if self.health.unhealthy() {
            return Err(EngineError::NotHere(Reason::Unhealthy));
        }
        Ok(())
    }

    fn touch(&self) {
        if let Ok(mut used) = self.used.lock() {
            *used = Instant::now();
        }
    }

    /// The idle watch (AJ-E3825): once a helper is kept, a small thread
    /// looks every [`IDLE_LOOK`]; when the helper has had nothing to do
    /// for `idle`, or exited by itself, it is let go (its drop closes its
    /// input, kills and reaps it), and the watch ends. A job holding the
    /// helper is never idle. One watch at a time.
    fn watch_idle(&self) {
        if self.watching.swap(true, atomic::Ordering::AcqRel) {
            return;
        }
        let (slot, used, watching, idle) = (
            Arc::clone(&self.helper),
            Arc::clone(&self.used),
            Arc::clone(&self.watching),
            self.idle,
        );
        let look = IDLE_LOOK.min(idle / 2).max(Duration::from_millis(20));
        let spawned = std::thread::Builder::new()
            .name("ai-helper-idle".to_owned())
            .spawn(move || {
                loop {
                    std::thread::sleep(look);
                    let Ok(mut held) = slot.try_lock() else {
                        continue;
                    };
                    let idle_now = used.lock().map_or(true, |at| at.elapsed() >= idle);
                    let gone = held.as_mut().is_none_or(|h| !h.alive());
                    if gone || idle_now {
                        *held = None;
                        watching.store(false, atomic::Ordering::Release);
                        return;
                    }
                }
            });
        if spawned.is_err() {
            self.watching.store(false, atomic::Ordering::Release);
        }
    }

    /// The kept helper, started when there is none alive (its hello read
    /// and seen), then its readiness checked: a model that isn't ready
    /// lets the helper go.
    fn keep_started(
        &self,
        slot: &mut Option<Helper>,
        program: &std::path::Path,
    ) -> Result<(), EngineError> {
        if !slot.as_mut().is_some_and(Helper::alive) {
            *slot = None;
            *slot = Some(self.start(program).inspect_err(|_| self.health.failed())?);
            // A new helper owes nothing.
            if let Ok(mut owed) = self.owed.lock() {
                *owed = 0;
            }
            self.touch();
            self.watch_idle();
        }
        if let Readiness::NotHere(why) | Readiness::Preparing(why) = self.seen().readiness() {
            *slot = None;
            return Err(EngineError::NotHere(why));
        }
        Ok(())
    }

    /// What it last saw.
    #[must_use]
    pub fn seen(&self) -> Seen {
        self.health.seen(Seen::Failed)
    }

    /// The helper to run: a test's, or the app's own through the one
    /// resolver ([`juggler_platform::code_trust::own_helper`]): in the
    /// app's bundle (or beside it in a development build), ours or
    /// root's and writable by no one else, and signed as [`identifier`]
    /// by the app's own team. Anything else is missing (fails closed).
    fn program(&self) -> Option<PathBuf> {
        if let Some(program) = &self.program {
            return program.is_file().then(|| program.clone());
        }
        juggler_platform::code_trust::own_helper(PROGRAM, &identifier())
    }

    /// Starts the helper and reads what its hello says; a helper that
    /// doesn't start is seen as why (AJ-E3823).
    fn start(&self, program: &std::path::Path) -> Result<Helper, EngineError> {
        let helper = Helper::start_checked(program, HELLO_WAIT).map_err(|why| {
            self.health.see(match why {
                StartFailure::Blocked => Seen::Blocked,
                StartFailure::NoAnswer => Seen::NoAnswer,
                StartFailure::Broken => Seen::Failed,
                // AJ-E1547: not set up yet; nothing was asked.
                StartFailure::NotSetUp => Seen::NotAsked,
            });
            why.error()
        })?;
        let hello = &helper.hello;
        if !speaks(hello) {
            self.health.see(Seen::Failed);
            return Err(EngineError::Crashed);
        }
        let availability = Availability::from_word(hello["available"].as_str().unwrap_or(""));
        let context_tokens = hello["context_size"]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .unwrap_or(0);
        self.health.see(Seen::Model {
            availability,
            context_tokens,
        });
        Ok(helper)
    }

    fn helper_alive(&self) -> bool {
        self.helper
            .lock()
            .is_ok_and(|mut helper| helper.as_mut().is_some_and(Helper::alive))
    }
}

impl Default for Apple {
    fn default() -> Self {
        Self::new()
    }
}

impl AiEngine for Apple {
    fn cards(&self, engine: usize, models: &[ModelEntry]) -> Vec<Card> {
        let Some(entry) = models
            .iter()
            .find(|m| m.engine == ModelEngine::AppleBuiltin)
        else {
            return Vec::new();
        };
        let seen = self.seen();
        let ready = match seen.readiness() {
            Readiness::Ready if self.health.unhealthy() => Readiness::NotHere(Reason::Unhealthy),
            ready => ready,
        };
        vec![Card {
            engine,
            model: entry.id.clone(),
            context_tokens: seen.context_tokens(),
            tools: true,
            tier: Tier::Basic,
            uses_download: false,
            running: self.helper_alive(),
            ready,
        }]
    }

    fn probe(&self) {
        let os = juggler_platform::ai::system_model();
        if os != SystemModel::MayHave && self.program.is_none() {
            self.health.see(Seen::Os(os));
            return;
        }
        let Some(program) = self.program() else {
            self.health.see(Seen::Missing);
            return;
        };
        // A helper that doesn't start is seen as why by `start`.
        if let Ok(helper) = self.start(&program) {
            if self.seen().readiness() == Readiness::Ready {
                self.health.healed();
            }
            drop(helper);
        }
    }

    fn respond(&self, model: &str, request: &Request, stop: &Stop) -> Result<Draft, EngineError> {
        self.may_serve(model)?;
        if let Readiness::NotHere(why) | Readiness::Preparing(why) = self.seen().readiness() {
            return Err(EngineError::NotHere(why));
        }
        let program = self
            .program()
            .ok_or(EngineError::NotHere(Reason::HelperMissing))?;
        let mut slot = self.helper.lock().map_err(|_| EngineError::Crashed)?;
        self.keep_started(&mut slot, &program)?;
        let id = self.next_id.lock().map_or(0, |mut next| {
            *next += 1;
            *next
        });
        let mut line = serde_json::json!({
            "id": id,
            "op": "respond",
            "instructions": request.instructions,
            "prompt": request.prompt,
            "max_tokens": request.max_tokens,
        });
        let Some(helper) = slot.as_mut() else {
            return Err(EngineError::Crashed);
        };
        // ADR-0040 §4.2: native tools on protocol 3 (the step ends at the
        // calls); otherwise the step's guided output carries them.
        if let Some(tools) = native_tools(request, &helper.hello) {
            line["tools"] = tools;
        } else if let Some(shape) = &request.shape {
            line["schema"] = shape.clone();
        }
        // D-149: a retry samples (the helper's greedy decoding otherwise).
        if let Decoding::Sampled {
            temperature_milli,
            seed,
        } = request.decoding
        {
            line["sampling"] = serde_json::json!({
                "temperature_milli": temperature_milli,
                "seed": seed,
            });
        }
        let answer = match self.answer_to(helper, &line, id, stop) {
            Ok(answer) => answer,
            Err(EngineError::Crashed) => {
                *slot = None;
                self.health.failed();
                return Err(EngineError::Crashed);
            }
            Err(error) => {
                // Stopped, timed out or too long: never wait on it again.
                *slot = None;
                return Err(error);
            }
        };
        self.touch();
        draft(&answer).inspect_err(|error| {
            if *error == EngineError::NotHere(Reason::Unknown) {
                *slot = None;
                self.health.see(Seen::Failed);
            }
        })
    }

    /// 0.5.7: the embeddings macOS ships (`NaturalLanguage`), through the
    /// kept helper. Never waits on a generation: a helper busy with one
    /// is `TimedOut` (answering would have waited) and the turn ranks by
    /// words. Nothing is
    /// downloaded: a language without them is `Unsupported`.
    fn embed(
        &self,
        texts: &[String],
        language: &str,
        stop: &Stop,
    ) -> Result<Vec<Embedding>, EngineError> {
        let lines = texts
            .chunks(EMBED_BATCH)
            .map(|batch| serde_json::json!({"op": "embed", "language": language, "texts": batch}));
        let answers = self.quick(EMBEDS, lines.collect(), stop)?;
        let mut out = Vec::with_capacity(texts.len());
        for (answer, batch) in answers.iter().zip(texts.chunks(EMBED_BATCH)) {
            out.extend(embeddings(answer, batch.len())?);
        }
        Ok(out)
    }

    fn languages(&self, texts: &[String], stop: &Stop) -> Result<Vec<LanguageGuess>, EngineError> {
        let line = serde_json::json!({"op": "language", "texts": texts});
        let answers = self.quick(LANGUAGES, vec![line], stop)?;
        answers
            .first()
            .ok_or(EngineError::Crashed)
            .and_then(|answer| language_guesses(answer, texts.len()))
    }

    fn start(&self, model: &str, _stop: &Stop) -> Result<Started, EngineError> {
        self.may_serve(model)?;
        if self.program.is_none() {
            let os = juggler_platform::ai::system_model();
            if os != SystemModel::MayHave {
                self.health.see(Seen::Os(os));
                return Err(EngineError::NotHere(Seen::Os(os).readiness_reason()));
            }
        }
        let Some(program) = self.program() else {
            self.health.see(Seen::Missing);
            return Err(EngineError::NotHere(Reason::HelperMissing));
        };
        let mut slot = self.helper.lock().map_err(|_| EngineError::Crashed)?;
        self.keep_started(&mut slot, &program)?;
        self.health.healed();
        Ok(Started {
            context_tokens: self.seen().context_tokens(),
            version: juggler_platform::ai::system_version(),
        })
    }

    fn running(&self) -> bool {
        self.helper_alive()
    }

    fn release(&self) {
        if let Ok(mut slot) = self.helper.lock() {
            *slot = None;
        }
    }
}

impl Apple {
    /// The helper's answer to the line `id`, sent now. A late answer to a
    /// quick read left behind earlier (a lower id) is read past; any
    /// answer is the helper alive (the idle clock afresh), and the one to
    /// `id` closes every request before it (it answers in turn).
    ///
    /// # Errors
    ///
    /// As [`Helper::ask`]; [`EngineError::Crashed`] for an answer to no line
    /// asked.
    fn answer_to(
        &self,
        helper: &mut Helper,
        line: &serde_json::Value,
        id: u64,
        stop: &Stop,
    ) -> Result<serde_json::Value, EngineError> {
        let mut answer = helper.ask(line, stop)?;
        loop {
            match answer["id"].as_u64() {
                Some(got) if got == id => {
                    if let Ok(mut owed) = self.owed.lock() {
                        *owed = 0;
                    }
                    return Ok(answer);
                }
                Some(got) if got < id => {
                    self.touch();
                    answer = serde_json::from_str(&helper.next_answer(stop)?)
                        .map_err(|_| EngineError::Crashed)?;
                }
                _ => return Err(EngineError::Crashed),
            }
        }
    }

    /// 0.5.7: `lines` asked of the kept helper in turn, each given its id
    /// (`embed`, `language`: quick reads that never wait on a generation:
    /// a helper busy with one says so at once), from protocol `since`.
    ///
    /// # Errors
    ///
    /// [`EngineError::TimedOut`] while the helper is busy or hasn't
    /// answered by `stop` (the helper then kept, its answer read past
    /// later), [`EngineError::Unsupported`] on an older helper, or why it
    /// couldn't start or answer.
    fn quick(
        &self,
        since: u64,
        lines: Vec<serde_json::Value>,
        stop: &Stop,
    ) -> Result<Vec<serde_json::Value>, EngineError> {
        if self.health.unhealthy() {
            return Err(EngineError::NotHere(Reason::Unhealthy));
        }
        let program = self
            .program()
            .ok_or(EngineError::NotHere(Reason::HelperMissing))?;
        let Ok(mut slot) = self.helper.try_lock() else {
            return Err(EngineError::TimedOut);
        };
        self.keep_started(&mut slot, &program)?;
        let Some(helper) = slot.as_mut() else {
            return Err(EngineError::Crashed);
        };
        if helper.hello["protocol"].as_u64() < Some(since) {
            return Err(EngineError::Unsupported);
        }
        let mut answers = Vec::with_capacity(lines.len());
        for mut line in lines {
            let id = self.next_id.lock().map_or(0, |mut next| {
                *next += 1;
                *next
            });
            line["id"] = serde_json::json!(id);
            let Some(helper) = slot.as_mut() else {
                return Err(EngineError::Crashed);
            };
            // An ask with nothing open starts the idle clock afresh: the
            // helper has work. One behind an open request doesn't, so the
            // clock runs from the oldest.
            if self.owed.lock().is_ok_and(|owed| *owed == 0) {
                self.touch();
            }
            match self.answer_to(helper, &line, id, stop) {
                Ok(answer) => answers.push(answer),
                // The coordinator's ruling (2026-12-23): a quick read the
                // caller stopped waiting for is left behind, not stopped.
                // The helper goes on (starting, loading its embeddings)
                // and its late answer is read past by id, so the next
                // question finds it warm.
                Err(EngineError::TimedOut) => {
                    if let Ok(mut owed) = self.owed.lock() {
                        *owed = (*owed).max(id);
                    }
                    return Err(EngineError::TimedOut);
                }
                Err(error) => {
                    *slot = None;
                    return Err(error);
                }
            }
        }
        self.touch();
        Ok(answers)
    }
}

/// A `language` answer's guesses, one per text asked; anything else is
/// unavailable.
fn language_guesses(
    answer: &serde_json::Value,
    asked: usize,
) -> Result<Vec<LanguageGuess>, EngineError> {
    if !answer["error"].is_null() {
        return Err(EngineError::Unsupported);
    }
    let found = answer["languages"].as_array().ok_or(EngineError::Crashed)?;
    if found.len() != asked {
        return Err(EngineError::Crashed);
    }
    Ok(found
        .iter()
        .map(|item| {
            let mut hypotheses: Vec<(String, f32)> = item["hypotheses"]
                .as_object()
                .map(|all| {
                    all.iter()
                        .filter_map(|(code, p)| {
                            #[expect(clippy::cast_possible_truncation, reason = "a probability")]
                            let p = p.as_f64()? as f32;
                            Some((code.clone(), p))
                        })
                        .collect()
                })
                .unwrap_or_default();
            hypotheses.sort_by(|a, b| b.1.total_cmp(&a.1));
            LanguageGuess {
                dominant: item["dominant"].as_str().map(str::to_owned),
                hypotheses,
            }
        })
        .collect())
}

/// An `embed` answer's vectors, one per text asked (an empty one where
/// the text had none); anything else is unavailable.
fn embeddings(answer: &serde_json::Value, asked: usize) -> Result<Vec<Embedding>, EngineError> {
    if !answer["error"].is_null() {
        return Err(EngineError::Unsupported);
    }
    // Each vector is base64 of its little-endian 32-bit floats.
    let numbers = |value: &serde_json::Value| -> Option<Vec<f32>> {
        use base64::Engine as _;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(value.as_str()?)
            .ok()?;
        (bytes.len() % 4 == 0).then(|| {
            bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| f32::from_le_bytes(*b))
                .collect()
        })
    };
    let vectors = answer["vectors"].as_array().ok_or(EngineError::Crashed)?;
    if vectors.len() != asked {
        return Err(EngineError::Crashed);
    }
    Ok(vectors
        .iter()
        .map(|v| Embedding {
            sentence: numbers(&v["sentence"]).unwrap_or_default(),
            words: numbers(&v["words"]).filter(|w| !w.is_empty()),
        })
        .collect())
}

/// The helper's `tools` for a request that offers them natively, when
/// the helper speaks protocol 3: each tool's name, its line and its
/// arguments' shape (the same small schema form guided output takes).
fn native_tools(request: &Request, hello: &serde_json::Value) -> Option<serde_json::Value> {
    let offer = request.tools.as_ref()?;
    if offer.protocol != ToolProtocol::Native
        || offer.tools.is_empty()
        || hello["protocol"].as_u64() < Some(3)
    {
        return None;
    }
    Some(serde_json::Value::Array(
        offer
            .tools
            .iter()
            .map(|tool| {
                serde_json::json!({
                    "name": tool.name,
                    "description": tool.summary,
                    "schema": tool.args,
                })
            })
            .collect(),
    ))
}

/// The native calls an answer ended at: each a name and an arguments
/// object, as the model gave them (the loop validates them before
/// anything runs, ADR-0040 §3.5); anything else is dropped.
fn calls(answer: &serde_json::Value) -> Vec<ToolCallDraft> {
    answer["calls"]
        .as_array()
        .map(|calls| {
            calls
                .iter()
                .filter_map(|call| {
                    Some(ToolCallDraft {
                        name: call["name"].as_str()?.to_owned(),
                        arguments: call
                            .get("arguments")
                            .filter(|a| a.is_object())
                            .cloned()
                            .unwrap_or_else(|| serde_json::json!({})),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// A count the helper gave, when it gave one.
fn count(answer: &serde_json::Value, key: &str) -> Option<u32> {
    answer[key].as_u64().and_then(|n| u32::try_from(n).ok())
}

/// The helper's answer as a draft, or its error.
fn draft(answer: &serde_json::Value) -> Result<Draft, EngineError> {
    match answer["error"].as_str() {
        None => Ok(Draft {
            text: answer["text"].as_str().unwrap_or_default().to_owned(),
            // Only "stop" is finished (the helper sends it only when the
            // answer is known whole: counted, or guided and decoded), and
            // "calls" with the calls it ended at; "length" or anything
            // else is possibly cut, and the job's gate rejects it. Never
            // fail open.
            finish: match answer["finish"].as_str() {
                Some("stop") => Finish::Stop,
                Some("calls") if !calls(answer).is_empty() => Finish::Calls,
                _ => Finish::Length,
            },
            // The helper counts only where the system's framework does
            // (macOS 27's); otherwise none, never a guess.
            usage: Usage {
                input: count(answer, "tokens_in"),
                output: count(answer, "tokens_out"),
            },
            calls: calls(answer),
        }),
        Some("refused") => Err(EngineError::Refused),
        Some("too_long") => Err(EngineError::TooLong),
        Some("unavailable") => Err(EngineError::NotHere(Reason::Unknown)),
        // 0.5.6: the framework's rate limit, still on after the helper's
        // one retry: a wait, never a crash (the helper is kept).
        Some("busy") => Err(EngineError::TimedOut),
        Some(_) => {
            // 0.5.6: the framework's words for an error the helper doesn't
            // map, kept in the log to find its cause (never shown).
            tracing::warn!(
                detail = answer["detail"].as_str().unwrap_or_default(),
                "the Apple helper's step failed"
            );
            #[cfg(test)]
            if std::env::var_os("AIJ_APPLE_AI_DETAIL").is_some() {
                eprintln!(
                    "apple-ai detail: {}",
                    answer["detail"].as_str().unwrap_or_default()
                );
            }
            Err(EngineError::Crashed)
        }
    }
}

#[cfg(test)]
#[path = "apple_tests.rs"]
pub(crate) mod tests;
