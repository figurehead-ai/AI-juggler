//! ADR-0034 §2 (AJ-E3802): the engines, the only place that names one.
//! The router and the jobs see [`Card`]s; [`Registry`] holds every engine
//! in its fixed order (the router's last tie-break) and builds the facts
//! about this Mac the recommendation reads (AJ-E3811).
//!
//! | Engine | State in this build |
//! |---|---|
//! | [`apple::Apple`], Apple's on-device model | real, behind the Swift helper |
//! | [`local::Local`], downloaded GGUF files | real, behind the llama.cpp helper (D-131) |
//! | [`server::Server`], the user's own server | a stub, last to build |
//!
//! **An engine's own stop** ([`AiEngine::stop_switch`], ADR-0035 §11.4):
//! while its flag is off it gives no card, isn't probed, and lets go of
//! what it holds; [`Registry::stopped`] names its format so nothing of it
//! is offered for download. Only the local engine has one
//! ([`local::MODELS_ON`], `local_models_on`); [`STOPS`] lists them.
//!
//! Windows and Linux compile all three: the OS seam
//! ([`juggler_platform::ai`]) says there is no system model there, so the
//! Apple helper is never started; the local engine has no helper there
//! yet, and the server stub serves nothing (D-52).

pub mod adapters;
pub mod apple;
pub mod helper;
pub mod local;
pub mod server;

use std::path::Path;

use juggler_platform::ai::Chip as HostCpu;

use super::broker::BrokerSeal;
use super::engine::{AiEngine, Card, Draft, EngineError, Request, Started, Stop, StopSwitch};
use super::models::recommend::{HostChip, MacFacts};
use super::models::{Chip, Engine as ModelFormat, ModelEntry};
use crate::features::flags::Flag;

/// Every engine's own stop (ADR-0035 §11.4), each declared in its
/// engine's module: the one list the app's flags and the offer read.
pub const STOPS: &[StopSwitch] = &[local::STOP];

/// Every engine, in the router's order.
#[derive(Debug)]
pub struct Registry {
    apple: apple::Apple,
    local: local::Local,
    server: server::Server,
}

impl Registry {
    /// The engines of this build, nothing started.
    #[must_use]
    pub fn new() -> Self {
        Self::with(apple::Apple::new(), local::Local::default())
    }

    /// The engines with these Apple and local engines (tests).
    #[must_use]
    pub fn with(apple: apple::Apple, local: local::Local) -> Self {
        Self {
            apple,
            local,
            server: server::Server,
        }
    }

    /// The Apple engine (tests of its helper's lifecycle).
    #[must_use]
    pub const fn apple(&self) -> &apple::Apple {
        &self.apple
    }

    /// Every engine, in order.
    #[must_use]
    pub fn engines(&self) -> [&dyn AiEngine; 3] {
        [&self.apple, &self.local, &self.server]
    }

    /// Every engine's cards for `models`, in order: pure, no I/O. An
    /// engine whose stop is off (`on` reads a flag) gives none.
    #[must_use]
    pub fn cards(&self, models: &[ModelEntry], on: &dyn Fn(&Flag) -> bool) -> Vec<Card> {
        self.engines()
            .iter()
            .enumerate()
            .filter(|(_, it)| !stopped_by(**it, on))
            .flat_map(|(engine, it)| it.cards(engine, models))
            .collect()
    }

    /// Asks every engine again (may start a short-lived helper); an
    /// engine whose stop is off isn't asked, and lets go of what it holds.
    pub fn probe(&self, on: &dyn Fn(&Flag) -> bool) {
        for engine in self.engines() {
            if stopped_by(engine, on) {
                engine.release();
            } else {
                engine.probe();
            }
        }
    }

    /// Lets every stopped engine go of what it holds (a stop that
    /// arrives while a helper runs ends it at the next answer).
    pub fn release_stopped(&self, on: &dyn Fn(&Flag) -> bool) {
        for engine in self.engines() {
            if stopped_by(engine, on) {
                engine.release();
            }
        }
    }

    /// The formats whose engine is stopped now: no model of one is
    /// offered, recommended or picked (ADR-0035 §11.4).
    #[must_use]
    pub fn stopped(&self, on: &dyn Fn(&Flag) -> bool) -> Vec<ModelFormat> {
        self.engines()
            .iter()
            .filter_map(|engine| engine.stop_switch())
            .filter(|stop| !on(stop.flag))
            .map(|stop| stop.format)
            .collect()
    }

    /// One generation on `card`'s engine: the broker's alone
    /// (ADR-0041 §8, its [`BrokerSeal`]).
    ///
    /// # Errors
    ///
    /// The engine's [`EngineError`].
    pub fn respond(
        &self,
        card: &Card,
        request: &Request,
        stop: &Stop,
        _seal: &BrokerSeal,
    ) -> Result<Draft, EngineError> {
        #[cfg(test)]
        match record::request(&card.model, request) {
            record::Asked::Live => {}
            record::Asked::NoModel => return Err(EngineError::Unsupported),
            record::Asked::Replayed(out) => return out,
        }
        let out = self
            .engines()
            .get(card.engine)
            .ok_or(EngineError::Unsupported)?
            .respond(&card.model, request, stop);
        #[cfg(test)]
        record::draft(&out);
        out
    }

    /// Starts `card`'s engine for its model and checks it answers
    /// (AJ-E3825): the broker's alone (its [`BrokerSeal`]).
    ///
    /// # Errors
    ///
    /// The engine's [`EngineError`].
    pub fn start(
        &self,
        card: &Card,
        stop: &Stop,
        _seal: &BrokerSeal,
    ) -> Result<Started, EngineError> {
        self.engines()
            .get(card.engine)
            .ok_or(EngineError::Unsupported)?
            .start(&card.model, stop)
    }

    /// Whether `card`'s engine still runs what it started.
    #[must_use]
    pub fn running(&self, card: &Card) -> bool {
        self.engines()
            .get(card.engine)
            .is_some_and(|engine| engine.running())
    }

    /// Lets every engine go of what it holds: the broker's alone (its
    /// [`BrokerSeal`]; `Service::release` asks it).
    pub fn release(&self, _seal: &BrokerSeal) {
        for engine in self.engines() {
            engine.release();
        }
    }

    /// This Mac's facts for the recommendation (AJ-E3811), read through
    /// the OS seams: the chip, the memory, the free disk where AI files
    /// would live (`data_dir`'s disk), and Apple Intelligence as the last
    /// probe saw it. Unknown readings fail closed (no memory, no disk).
    #[must_use]
    pub fn mac_facts(&self, data_dir: &Path) -> MacFacts {
        let machine = juggler_platform::ai::machine();
        MacFacts {
            chip: host_chip(machine.chip),
            memory_gb: machine
                .memory_bytes
                .map_or(0, |bytes| bytes / 1_000_000_000),
            free_disk_bytes: juggler_platform::room::free_space(data_dir).unwrap_or(0),
            apple_ai: self.apple.seen().apple_ai(),
        }
    }
}

/// Whether `engine`'s own stop is off.
fn stopped_by(engine: &dyn AiEngine, on: &dyn Fn(&Flag) -> bool) -> bool {
    engine.stop_switch().is_some_and(|stop| !on(stop.flag))
}

/// The formats [`STOPS`] stops now, with no engine made (the Models
/// screen's offer and Download).
#[must_use]
pub fn stopped_formats(on: &dyn Fn(&Flag) -> bool) -> Vec<ModelFormat> {
    STOPS
        .iter()
        .filter(|stop| !on(stop.flag))
        .map(|stop| stop.format)
        .collect()
}

/// `models` without those of a `stopped` format (ADR-0035 §11.4).
#[must_use]
pub fn runnable(models: &[ModelEntry], stopped: &[ModelFormat]) -> Vec<ModelEntry> {
    models
        .iter()
        .filter(|model| !stopped.contains(&model.engine))
        .cloned()
        .collect()
}

/// The app's own helpers on disk, where they may run (AJ-E1555: the
/// system prompt registry compares their signatures).
#[must_use]
pub fn own_helpers() -> Vec<std::path::PathBuf> {
    [
        juggler_platform::code_trust::own_helper(apple::PROGRAM, &apple::identifier()),
        juggler_platform::code_trust::own_helper(
            juggler_local_ai_protocol::PROGRAM,
            &local::identifier(),
        ),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The network path for the model download's pause (D-52): the Apple
/// helper's reading on macOS; `None` on other systems, or when it can't
/// tell.
#[must_use]
pub fn network_path() -> Option<apple::NetworkPath> {
    if cfg!(target_os = "macos") {
        apple::network_path(None)
    } else {
        None
    }
}

impl Default for Registry {
    fn default() -> Self {
        Self::new()
    }
}

/// The OS seam's chip as the recommendation's: a generation past the
/// newest this build knows counts as newer than all.
fn host_chip(cpu: HostCpu) -> HostChip {
    match cpu {
        HostCpu::Other => HostChip::Intel,
        HostCpu::AppleSilicon(None) => HostChip::AppleNewer,
        HostCpu::AppleSilicon(Some(n)) => Chip::ALL
            .get(usize::from(n.saturating_sub(1)))
            .map_or(HostChip::AppleNewer, |(chip, _)| HostChip::Apple(*chip)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chip_the_build_doesnt_know_is_newer_than_all() {
        assert_eq!(host_chip(HostCpu::Other), HostChip::Intel);
        assert_eq!(
            host_chip(HostCpu::AppleSilicon(Some(1))),
            HostChip::Apple(Chip::M1)
        );
        assert_eq!(
            host_chip(HostCpu::AppleSilicon(Some(5))),
            HostChip::Apple(Chip::M5)
        );
        assert_eq!(
            host_chip(HostCpu::AppleSilicon(Some(9))),
            HostChip::AppleNewer
        );
        assert_eq!(host_chip(HostCpu::AppleSilicon(None)), HostChip::AppleNewer);
    }
}

/// Test-only: every request an engine is asked, as the engine gets it,
/// written to a JSONL file by the persona bank's harness
/// (`AIJ_BANK_REQUESTS`), so the same requests can be answered by another
/// model offline. With `no_model` nothing is called: the first request of
/// each turn is written and the step fails as an unsupported engine would.
///
/// With a replay ([`replay`], the harness's `AIJ_BANK_REPLAY`) no model is
/// called either: each step is answered with the draft a recorded run got
/// for the same case and step, so Bot's real checks run on recorded
/// drafts offline. A step the recording lacks (a new send-back asked for
/// a redraft) is written as `missing` and fails, which ends the turn. Each
/// answer step's outcome and each send-back's note are written too
/// ([`answered`], [`sent_back`]).
#[cfg(test)]
pub(crate) mod record {
    use std::collections::HashMap;
    use std::io::Write as _;
    use std::sync::Mutex;

    use super::{Draft, EngineError, Request};

    /// A recorded step: the prompt it was sent and what came back.
    struct Recorded {
        prompt: Option<String>,
        draft: Option<Draft>,
    }

    struct Recorder {
        file: std::fs::File,
        case: String,
        step: u32,
        no_model: bool,
        replay: Option<HashMap<(String, u32), Recorded>>,
    }

    static RECORDER: Mutex<Option<Recorder>> = Mutex::new(None);

    /// What a request gets while recording.
    pub(crate) enum Asked {
        /// Ask the engine.
        Live,
        /// Call no model: fail the step.
        NoModel,
        /// The recorded answer.
        Replayed(Result<Draft, EngineError>),
    }

    /// Starts writing to `path` (truncated).
    pub(crate) fn start(path: &std::path::Path, no_model: bool) {
        let file = std::fs::File::create(path).expect("the requests file");
        *RECORDER.lock().expect("the recorder") = Some(Recorder {
            file,
            case: String::new(),
            step: 0,
            no_model,
            replay: None,
        });
    }

    /// Answers every step from the recorded run in `recorded` (lines as
    /// [`start`] writes them), writing what happened to `path`.
    pub(crate) fn replay(recorded: &std::path::Path, path: &std::path::Path) {
        let text = std::fs::read_to_string(recorded).expect("the recorded run");
        let mut steps: HashMap<(String, u32), Recorded> = HashMap::new();
        for line in text.lines() {
            let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
                continue;
            };
            let (Some(case), Some(step)) = (value["case"].as_str(), value["step"].as_u64()) else {
                continue;
            };
            let key = (case.to_owned(), u32::try_from(step).unwrap_or(u32::MAX));
            let entry = steps.entry(key).or_insert(Recorded {
                prompt: None,
                draft: None,
            });
            match value["kind"].as_str() {
                Some("request") => {
                    entry.prompt = value["request"]["prompt"].as_str().map(str::to_owned);
                }
                Some("draft") => {
                    entry.draft = serde_json::from_value(value["draft"].clone()).ok();
                }
                _ => {}
            }
        }
        start(path, false);
        if let Some(r) = RECORDER.lock().expect("the recorder").as_mut() {
            r.replay = Some(steps);
        }
    }

    /// The case and turn the next requests belong to.
    pub(crate) fn case(label: &str) {
        if let Some(r) = RECORDER.lock().expect("the recorder").as_mut() {
            label.clone_into(&mut r.case);
            r.step = 0;
        }
    }

    fn line(r: &mut Recorder, value: &serde_json::Value) {
        let _ = writeln!(r.file, "{value}");
    }

    /// Writes `request` (a replay: answers it from the recording).
    pub(crate) fn request(model: &str, request: &Request) -> Asked {
        let mut guard = RECORDER.lock().expect("the recorder");
        let Some(r) = guard.as_mut() else {
            return Asked::Live;
        };
        r.step += 1;
        if let Some(steps) = &r.replay {
            let key = (r.case.clone(), r.step);
            let recorded = steps.get(&key);
            let draft = recorded.and_then(|s| s.draft.clone());
            let value = serde_json::json!({
                "kind": if draft.is_some() { "replayed" } else { "missing" },
                "case": key.0,
                "step": key.1,
                "same_prompt": recorded.and_then(|s| s.prompt.as_deref()) == Some(request.prompt.as_str()),
                "prompt": if draft.is_some() { None } else { Some(&request.prompt) },
            });
            line(r, &value);
            return Asked::Replayed(draft.ok_or(EngineError::Unsupported));
        }
        let value = serde_json::json!({
            "kind": "request",
            "case": r.case,
            "step": r.step,
            "model": model,
            "request": request,
        });
        line(r, &value);
        if r.no_model {
            Asked::NoModel
        } else {
            Asked::Live
        }
    }

    /// Writes what the engine gave back for the last request.
    pub(crate) fn draft(out: &Result<Draft, EngineError>) {
        let mut guard = RECORDER.lock().expect("the recorder");
        let Some(r) = guard.as_mut() else {
            return;
        };
        if r.replay.is_some() {
            return;
        }
        let value = serde_json::json!({
            "kind": "draft",
            "case": r.case,
            "step": r.step,
            "draft": out.as_ref().ok(),
            "error": out.as_ref().err().map(|e| format!("{e:?}")),
        });
        line(r, &value);
    }

    /// Writes an answer step's outcome (`answer`, a refusal's code, a
    /// fallback's) for the last request.
    pub(crate) fn answered(outcome: &str) {
        let mut guard = RECORDER.lock().expect("the recorder");
        let Some(r) = guard.as_mut() else {
            return;
        };
        let value = serde_json::json!({
            "kind": "answer",
            "case": r.case,
            "step": r.step,
            "outcome": outcome,
        });
        line(r, &value);
    }

    /// Writes a send-back: the refusal's code and the note the model gets.
    pub(crate) fn sent_back(code: &str, note: &str) {
        let mut guard = RECORDER.lock().expect("the recorder");
        let Some(r) = guard.as_mut() else {
            return;
        };
        let value = serde_json::json!({
            "kind": "check",
            "case": r.case,
            "step": r.step,
            "code": code,
            "note": note,
        });
        line(r, &value);
    }
}
