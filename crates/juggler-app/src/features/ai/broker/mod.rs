//! ADR-0041 (AJ-E3835, D-163): one AI broker, the only caller of an
//! engine. Every generation goes through one queue with priority lanes
//! (§4), one warm instance per model (§5), lanes 3 and 4 paused while the
//! Mac is busy and kept to a duty cycle (§6).
//!
//! | File | What it holds |
//! |---|---|
//! | `mod.rs` | the API: [`BrokerApi`], [`Broker`], [`AiRequest`], [`Ticket`], [`Lane`], [`BrokerStatus`], [`BrokerEvent`] |
//! | [`queue`] | the scheduling rule: pure, no I/O, now passed in |
//! | `actor` | the actor thread and its messages |
//! | `worker` | one worker thread per engine, which runs the generation |
//! | [`pause`] | the busy-Mac pause and the duty cycle for lanes 3 and 4 |
//! | [`status`] | the snapshot for the window, the log events |
//! | [`host`] | the app's side: the router at dispatch, the logs, today's counts, the Mac's facts |
//!
//! **Enforced** (§8): [`super::engines::Registry`]'s `respond`, `start`
//! and `release` take a [`BrokerSeal`], which only this module can make;
//! `scripts/ai_broker_lint.py` fails any other engine call.
//!
//! **Shaped to move out** (§9): callers hold `Arc<dyn BrokerApi>`; every
//! type that crosses it is owned data with `Serialize` and `Deserialize`.
//! A job's stop crosses as its ticket: [`Ticket::wait_or_stop`] turns the
//! caller's flag into [`BrokerApi::cancel`].

mod actor;
pub mod host;
pub mod pause;
pub mod queue;
pub mod status;
mod worker;

#[cfg(test)]
mod real_model_tests;
#[cfg(test)]
mod tests;

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::dto::AiJob;
use super::engine::{AiEngine, Card, Draft, EngineError, Readiness, Request, Started, Stop, Tier};
use super::run::{AiFailure, Generated, JobModel};
use super::service::Routed;

pub use status::{BrokerEvent, BrokerStatus};

/// A request's lane (ADR-0041 §3): fixed by its job ([`lane_of`]), never
/// chosen per call. Lower is sooner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lane {
    /// The question the user waits on (Bot's first step, a watch draft).
    Interactive = 1,
    /// An agent's later steps and sub-agents.
    Agent = 2,
    /// Attention work: the turn review that feeds Needs you.
    Attention = 3,
    /// Background: the feed's lines, the digest, background jobs.
    Background = 4,
}

impl Lane {
    /// Every lane, in order.
    pub const ALL: [Self; 4] = [
        Self::Interactive,
        Self::Agent,
        Self::Attention,
        Self::Background,
    ];

    /// Its number, 1 to 4 (logs and tests; never shown).
    #[must_use]
    pub const fn number(self) -> u8 {
        self as u8
    }

    /// The lane numbered `n` (1 to 4).
    #[must_use]
    pub const fn of_number(n: u8) -> Option<Self> {
        match n {
            1 => Some(Self::Interactive),
            2 => Some(Self::Agent),
            3 => Some(Self::Attention),
            4 => Some(Self::Background),
            _ => None,
        }
    }

    /// Lanes 3 and 4: capped at [`BG_OUTPUT_MAX`], paused while the Mac
    /// is busy, kept to the duty cycle.
    #[must_use]
    pub const fn background(self) -> bool {
        matches!(self, Self::Attention | Self::Background)
    }
}

/// Each job's lane (ADR-0041 §3's table). `step` counts the generations
/// one foreground answer has asked already: Bot's first is lane 1, its
/// later steps lane 2. A builder adding a job adds one row here, with a
/// test.
#[must_use]
pub const fn lane_of(job: AiJob, step: u32) -> Lane {
    match job {
        AiJob::Bot if step == 0 => Lane::Interactive,
        AiJob::Bot => Lane::Agent,
        AiJob::Watches => Lane::Interactive,
        AiJob::Review => Lane::Attention,
        AiJob::Feed | AiJob::Digest | AiJob::Report => Lane::Background,
    }
}

/// The most output tokens a lane 3 or 4 request may ask for (ADR-0041
/// §4, the coordinating session's review): about 2 s of Apple's model warm
/// on the reference Mac, so a question waits for at most one such piece.
/// Work that needs more is split by its caller into pieces of this size.
pub const BG_OUTPUT_MAX: u32 = 192;

/// One generation at a time across the whole Mac (ADR-0041 §4); it rises
/// per engine only on a measurement.
pub const IN_FLIGHT_MAX: usize = 1;

/// How long a start may take, the helper's hello and a model's load
/// included.
pub const START_WAIT: Duration = Duration::from_secs(20);

/// The broker's seal (ADR-0041 §8): the engines' `respond`, `start` and
/// `release` take one, and only this module can make it, so nothing
/// outside the broker can call them.
#[derive(Debug)]
pub struct BrokerSeal(());

/// The one seal, kept private.
const SEAL: BrokerSeal = BrokerSeal(());

/// The seal for a test that drives a registry by hand (the router's
/// tests let go of the helpers they probed).
#[cfg(test)]
#[must_use]
pub const fn test_seal() -> &'static BrokerSeal {
    &SEAL
}

/// A ticket's id.
pub type TicketId = u64;

/// Which model a request runs on.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelChoice {
    /// The router decides at dispatch.
    #[default]
    Routed,
    /// This model id for every step of one run (ADR-0040 §2): a model the
    /// router no longer picks for the job ends the request with the
    /// route's failure, never a silent switch.
    Pinned(String),
}

/// What a request asks of its engine.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Work {
    /// One generation (the engine started first when it isn't running).
    Generate(Request),
    /// Only start the engine and check it answers (Bot opening, the
    /// Models page's check); a running engine answers at once.
    Start,
}

/// One request (ADR-0041 §3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AiRequest {
    /// Which job: its route, its words in the status.
    pub job: AiJob,
    /// Its lane ([`lane_of`]).
    pub lane: Lane,
    /// What it asks.
    pub work: Work,
    /// Its deadline, in milliseconds from submit: waiting and generating
    /// together; past it, never started.
    pub within_ms: u64,
    /// The model: routed at dispatch, or pinned.
    pub model: ModelChoice,
    /// The run it belongs to (one agent run, one sub-agent, one feed
    /// conversation): owners take turns within a lane.
    pub owner: Option<String>,
}

impl AiRequest {
    /// `work` for `job` in its first step's lane, routed, ending at
    /// `deadline`.
    #[must_use]
    pub fn new(job: AiJob, work: Work, deadline: Instant) -> Self {
        let within = deadline.saturating_duration_since(Instant::now());
        Self {
            job,
            lane: lane_of(job, 0),
            work,
            within_ms: u64::try_from(within.as_millis()).unwrap_or(u64::MAX),
            model: ModelChoice::Routed,
            owner: None,
        }
    }

    /// The same request in `lane`.
    #[must_use]
    pub fn in_lane(self, lane: Lane) -> Self {
        Self { lane, ..self }
    }

    /// The same request for `owner`'s run.
    #[must_use]
    pub fn owned_by(self, owner: &str) -> Self {
        Self {
            owner: Some(owner.to_owned()),
            ..self
        }
    }

    /// Why the broker refuses it before queueing, if it does.
    #[must_use]
    pub fn refused(&self) -> Option<Refused> {
        match &self.work {
            Work::Generate(request)
                if self.lane.background() && request.max_tokens > BG_OUTPUT_MAX =>
            {
                Some(Refused::OverCap {
                    asked: request.max_tokens,
                    cap: BG_OUTPUT_MAX,
                })
            }
            _ => None,
        }
    }
}

/// Why the broker refused a request without queueing it: a caller's
/// mistake, typed so a test names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refused {
    /// A lane 3 or 4 request asked for more than [`BG_OUTPUT_MAX`] output
    /// tokens: its caller must split the work into pieces.
    OverCap {
        /// The tokens asked for.
        asked: u32,
        /// The cap.
        cap: u32,
    },
}

/// How a ticket ended without an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrokerError {
    /// The engine, the route, the deadline or a stop: the failure the
    /// window says.
    Failed(AiFailure),
    /// Refused before queueing.
    Refused(Refused),
}

impl From<BrokerError> for AiFailure {
    fn from(error: BrokerError) -> Self {
        match error {
            BrokerError::Failed(failure) => failure,
            // The request was too long for its lane.
            BrokerError::Refused(Refused::OverCap { .. }) => Self::TooLong,
        }
    }
}

/// What the broker gives every caller (ADR-0041 §2): a cloneable handle;
/// [`Broker`]'s client implements it in process, a socket client will
/// later.
pub trait BrokerApi: Send + Sync {
    /// Queues one request. Never blocks; the ticket waits.
    fn submit(&self, request: AiRequest) -> Ticket;
    /// Takes a waiting request out of the queue, or stops a running one.
    fn cancel(&self, ticket: TicketId);
    /// What runs and what waits, now: a snapshot, no round trip.
    fn status(&self) -> BrokerStatus;
    /// Every change after this call, at most four a second.
    fn subscribe(&self) -> mpsc::Receiver<BrokerEvent>;
}

/// A queued request's answer to come.
pub struct Ticket {
    id: TicketId,
    answer: mpsc::Receiver<Result<Generated, BrokerError>>,
    cancel: Box<dyn Fn(TicketId) + Send + Sync>,
}

impl std::fmt::Debug for Ticket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ticket")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// How often a waiting caller looks at its stop flag (poll: only while
/// its own request waits or runs, bounded by the request's deadline).
const STOP_POLL: Duration = Duration::from_millis(20);

impl Ticket {
    /// Its id.
    #[must_use]
    pub const fn id(&self) -> TicketId {
        self.id
    }

    /// Blocks until the answer, the cancel or the deadline.
    ///
    /// # Errors
    ///
    /// The [`BrokerError`].
    pub fn wait(self) -> Result<Generated, BrokerError> {
        self.answer
            .recv()
            .unwrap_or(Err(BrokerError::Failed(AiFailure::Unknown)))
    }

    /// [`Ticket::wait`], cancelling the ticket once `stop` is pressed
    /// (Bot's Stop, a closed panel): the in-process mapping of a job's
    /// shared flag to [`BrokerApi::cancel`].
    ///
    /// # Errors
    ///
    /// The [`BrokerError`].
    pub fn wait_or_stop(self, stop: &Stop) -> Result<Generated, BrokerError> {
        let mut cancelled = false;
        loop {
            match self.answer.recv_timeout(STOP_POLL) {
                Ok(answer) => return answer,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err(BrokerError::Failed(AiFailure::Unknown));
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    if !cancelled && stop.stopped() {
                        cancelled = true;
                        self.cancel();
                    }
                }
            }
        }
    }

    /// The same as [`BrokerApi::cancel`] for this ticket.
    pub fn cancel(&self) {
        (self.cancel)(self.id);
    }
}

/// The engines the broker owns: the app's [`super::engines::Registry`],
/// or one engine for a harness round ([`standalone`]). Every method that
/// starts, uses or releases an engine takes the [`BrokerSeal`].
pub trait Engines: Send + Sync + 'static {
    /// One generation on `card`'s engine.
    ///
    /// # Errors
    ///
    /// The engine's [`EngineError`].
    fn respond(
        &self,
        card: &Card,
        request: &Request,
        stop: &Stop,
        seal: &BrokerSeal,
    ) -> Result<Draft, EngineError>;

    /// Starts `card`'s engine for its model and checks it answers.
    ///
    /// # Errors
    ///
    /// The engine's [`EngineError`].
    fn start(&self, card: &Card, stop: &Stop, seal: &BrokerSeal) -> Result<Started, EngineError>;

    /// Whether `card`'s engine still runs what it started.
    fn running(&self, card: &Card) -> bool;

    /// Lets every engine go of what it holds.
    fn release(&self, seal: &BrokerSeal);
}

impl Engines for super::engines::Registry {
    fn respond(
        &self,
        card: &Card,
        request: &Request,
        stop: &Stop,
        seal: &BrokerSeal,
    ) -> Result<Draft, EngineError> {
        Self::respond(self, card, request, stop, seal)
    }

    fn start(&self, card: &Card, stop: &Stop, seal: &BrokerSeal) -> Result<Started, EngineError> {
        Self::start(self, card, stop, seal)
    }

    fn running(&self, card: &Card) -> bool {
        Self::running(self, card)
    }

    fn release(&self, seal: &BrokerSeal) {
        Self::release(self, seal);
    }
}

/// The app's side of the broker, per request (ADR-0041 §9: in process
/// now; the daemon's client will carry the same calls): the router at
/// dispatch, the logs, today's counts, the Mac's facts and the window.
pub trait Host: Send + Sync {
    /// The route for `job` now (`model` pinned or routed).
    ///
    /// # Errors
    ///
    /// Why the job doesn't run now ([`EngineError::Unsupported`]: no AI
    /// chosen for it).
    fn route(&self, job: AiJob, model: &ModelChoice) -> Result<Routed, EngineError>;
    /// The wall clock, epoch ms (the status and the logs).
    fn now_ms(&self) -> i64;
    /// Appends an event to the AI log (codes and numbers only).
    fn log(&self, stream: status::LogStream, what: &'static str, payload: serde_json::Value);
    /// Adds one generation's tokens to today's.
    fn count(&self, tokens_in: super::run::AiCount, tokens_out: super::run::AiCount);
    /// The facts the pause reads; other work's CPU only from samples at
    /// or after `quiet_since_ms` (epoch ms: no generation of ours ran
    /// since), `None` when there is none.
    fn facts(&self, quiet_since_ms: i64) -> pause::Facts;
    /// The broker's status changed (throttled by the broker).
    fn changed(&self) {}
}

/// The broker: one queue, one actor thread started on the first submit,
/// one worker thread per engine (ADR-0041 §2).
#[derive(Clone)]
pub struct Broker {
    shared: Arc<actor::Shared>,
}

impl std::fmt::Debug for Broker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Broker").finish_non_exhaustive()
    }
}

impl Broker {
    /// A broker over `engines`; nothing starts until the first submit.
    #[must_use]
    pub fn new(engines: Arc<dyn Engines>) -> Self {
        Self {
            shared: Arc::new(actor::Shared::new(engines)),
        }
    }

    /// A handle that submits for `host` (the in-process client).
    #[must_use]
    pub fn client(&self, host: Arc<dyn Host>) -> Arc<dyn BrokerApi> {
        Arc::new(Client {
            shared: Arc::clone(&self.shared),
            host,
        })
    }

    /// The status, with no host (the window's poll).
    #[must_use]
    pub fn status(&self) -> BrokerStatus {
        self.shared.status()
    }

    /// The engines' run state for the status (`ai_engine_status`).
    #[must_use]
    pub fn run(&self) -> status::RunNow {
        self.shared.run()
    }

    /// A generation is running or a start under way.
    #[must_use]
    pub fn busy(&self) -> bool {
        self.shared.status().running.is_some()
    }

    /// ADR-0041 §6 and ADR-0039 §2: the Mac isn't idle while a generation
    /// runs or anything waits in lanes 1 to 3. Lane 4 waiting doesn't
    /// count: maintenance and feed lines are both background work.
    #[must_use]
    pub fn holds_idle(&self) -> bool {
        let status = self.shared.status();
        status.running.is_some() || status.waiting_by_lane.iter().take(3).any(|n| *n > 0)
    }

    /// The user's own AI work: a lane 1 or 2 request waiting or running.
    /// Maintenance stops at its next batch while it is (`RunCtx::busy`).
    #[must_use]
    pub fn foreground(&self) -> bool {
        let status = self.shared.status();
        status
            .running
            .as_ref()
            .is_some_and(|run| run.lane <= Lane::Agent)
            || status.waiting_by_lane.iter().take(2).any(|n| *n > 0)
    }

    /// The router's answer may have changed (a pick, a Beta switch, the
    /// configuration): re-route what waits.
    pub fn engines_changed(&self) {
        self.shared.send(actor::Msg::EnginesChanged);
    }

    /// Lets every engine go of what it holds (the Models page's Remove,
    /// a test's end): a running generation is stopped first. Returns once
    /// released.
    pub fn release(&self) {
        self.shared.release();
    }

    /// Every change after this call, at most four a second.
    #[must_use]
    pub fn subscribe(&self) -> mpsc::Receiver<BrokerEvent> {
        self.shared.subscribe()
    }
}

/// The in-process client: the broker and the host its requests carry.
struct Client {
    shared: Arc<actor::Shared>,
    host: Arc<dyn Host>,
}

impl BrokerApi for Client {
    fn submit(&self, request: AiRequest) -> Ticket {
        self.shared.submit(request, Arc::clone(&self.host))
    }

    fn cancel(&self, ticket: TicketId) {
        self.shared.send(actor::Msg::Cancel(ticket));
    }

    fn status(&self) -> BrokerStatus {
        self.shared.status()
    }

    fn subscribe(&self) -> mpsc::Receiver<BrokerEvent> {
        self.shared.subscribe()
    }
}

/// One engine as the broker's engines (a harness round).
struct One(Arc<dyn AiEngine>);

impl Engines for One {
    fn respond(
        &self,
        card: &Card,
        request: &Request,
        stop: &Stop,
        _: &BrokerSeal,
    ) -> Result<Draft, EngineError> {
        self.0.respond(&card.model, request, stop)
    }

    fn start(&self, card: &Card, stop: &Stop, _: &BrokerSeal) -> Result<Started, EngineError> {
        self.0.start(&card.model, stop)
    }

    fn running(&self, _: &Card) -> bool {
        self.0.running()
    }

    fn release(&self, _: &BrokerSeal) {
        self.0.release();
    }
}

/// The host of a harness round: one fixed model, no logs, no counts, a
/// Mac that is never busy.
struct Fixed {
    model: String,
}

impl Host for Fixed {
    fn route(&self, _: AiJob, _: &ModelChoice) -> Result<Routed, EngineError> {
        Ok(fixed_route(&self.model))
    }

    fn now_ms(&self) -> i64 {
        0
    }

    fn log(&self, _: status::LogStream, _: &'static str, _: serde_json::Value) {}

    fn count(&self, _: super::run::AiCount, _: super::run::AiCount) {}

    fn facts(&self, _: i64) -> pause::Facts {
        pause::Facts::default()
    }
}

/// A card for `model` on engine `engine` (the warm model's check; the
/// one-engine broker's route).
fn card_of(engine: usize, model: &str) -> Card {
    Card {
        engine,
        model: model.to_owned(),
        context_tokens: 0,
        tools: false,
        tier: Tier::Unknown,
        uses_download: false,
        running: false,
        ready: Readiness::Ready,
    }
}

/// The route of a one-engine broker: `model` on engine 0.
fn fixed_route(model: &str) -> Routed {
    Routed {
        card: card_of(0, model),
        name: model.to_owned(),
        short_name: model.to_owned(),
        engine: None,
        tools: crate::features::ai::engine::ToolProtocol::Json,
    }
}

/// AJ-E3830, AJ-E3831 (ADR-0041 §8): one engine and model as a job's
/// model for the harness rounds the examples run on the app's own engine
/// code, through a broker of its own (the same queue code): every call's
/// time kept, and each engine failure's words; with no engine, every call
/// refused (code alone).
pub struct Standalone {
    client: Option<(Broker, Arc<dyn BrokerApi>)>,
    job: AiJob,
    took: Mutex<Vec<Duration>>,
    failed: Mutex<Vec<String>>,
}

/// See [`Standalone`]: `model` on `engine` (`None`: no model), asked as
/// the feed's job (lane 1, so a round's own calls never wait on a rest).
#[must_use]
pub fn standalone(engine: Option<Arc<dyn AiEngine>>, model: &str) -> Standalone {
    Standalone {
        client: engine.map(|engine| {
            let broker = Broker::new(Arc::new(One(engine)));
            let client = broker.client(Arc::new(Fixed {
                model: model.to_owned(),
            }));
            (broker, client)
        }),
        job: AiJob::Feed,
        took: Mutex::new(Vec::new()),
        failed: Mutex::new(Vec::new()),
    }
}

impl Standalone {
    /// Each engine failure so far, as its failure reads (`{:?}`), for a
    /// round's log; a call refused for no engine isn't one.
    #[must_use]
    pub fn failures(&self) -> Vec<String> {
        self.failed.lock().map(|f| f.clone()).unwrap_or_default()
    }

    /// Each call's time so far, in milliseconds.
    #[must_use]
    pub fn took_ms(&self) -> Vec<u64> {
        self.took
            .lock()
            .map(|took| {
                took.iter()
                    .map(|d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Lets the engine go (the round's end).
    pub fn release(&self) {
        if let Some((broker, _)) = &self.client {
            broker.release();
        }
    }
}

impl JobModel for Standalone {
    fn generate(&self, request: &Request, stop: &Stop) -> Result<Draft, AiFailure> {
        let (_, client) = self.client.as_ref().ok_or(AiFailure::Refused)?;
        let began = Instant::now();
        let asked = AiRequest::new(self.job, Work::Generate(request.clone()), stop.deadline())
            .in_lane(Lane::Interactive);
        let answer = client.submit(asked).wait_or_stop(stop);
        if let Ok(mut took) = self.took.lock() {
            took.push(began.elapsed());
        }
        answer.map(|made| made.draft).map_err(|error| {
            if let Ok(mut failed) = self.failed.lock() {
                failed.push(format!("{error:?}"));
            }
            AiFailure::TimedOut
        })
    }
}
