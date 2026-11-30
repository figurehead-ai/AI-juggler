//! ADR-0041 §2: the actor thread, `ai-broker`. It owns the queue and the
//! engines' run state and never generates: it hands a request to its
//! engine's worker and keeps answering messages, so a cancel or a status
//! read is never stuck behind a generation. Started on the first submit;
//! with nothing waiting it blocks on its channel (no timer, no wake-up).

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::pause::{Facts, Pause, Rest};
use super::queue::{Entry, Queue};
use super::status::{self, BrokerEvent, BrokerStatus, LogStream, RunNow, RunView, WaitView};
use super::worker::{self, Job};
use super::{
    AiRequest, BrokerError, Engines, Host, Lane, ModelChoice, SEAL, Ticket, TicketId, Work,
};
use crate::features::ai::dto::AiJob;
use crate::features::ai::engine::{Draft, EngineError, Started, Stop};
use crate::features::ai::run::{AiCount, AiFailure, Generated};
use crate::features::ai::service::Routed;

/// The window is told at most this often (four times a second).
const EVENT_EVERY: Duration = Duration::from_millis(250);

/// A paused lane's waiters are looked at again this often.
const PAUSE_RECHECK: Duration = Duration::from_secs(5);

/// The Mac's facts are read at most this often.
const FACTS_EVERY: Duration = Duration::from_secs(2);

/// The status lists at most this many waiters.
const WAITING_SHOWN: usize = 20;

/// The model last used counts as loaded for this long after its last
/// answer: the shortest idle unload (Apple's helper, 60 s). The actor
/// never asks an engine (a running generation holds the engine's lock),
/// so the warm model is the actor's own record.
const WARM_FOR: Duration = Duration::from_secs(60);

/// The actor's messages: owned values, no references (ADR-0041 §2).
pub(super) enum Msg {
    /// A request and where its answer goes.
    Submit(Box<Queued>),
    /// Leave the queue, or stop running.
    Cancel(TicketId),
    /// Tell this receiver of every change.
    Subscribe(mpsc::Sender<BrokerEvent>),
    /// A worker found its engine not running and is starting it.
    Starting(TicketId),
    /// A worker started its engine (or failed to).
    Started {
        ticket: TicketId,
        result: Result<Started, EngineError>,
    },
    /// A worker finished: the draft (`None` for a start alone).
    Finished {
        ticket: TicketId,
        result: Result<Option<Draft>, EngineError>,
        ms: u64,
    },
    /// The router's answer may have changed: re-route what waits.
    EnginesChanged,
    /// Let every engine go, then reply.
    Release(mpsc::Sender<()>),
    /// Every handle is gone: end the thread (its workers end with it).
    Shutdown,
}

/// A request in the queue, with its host and its answer's sender.
pub(super) struct Queued {
    id: TicketId,
    request: AiRequest,
    host: Arc<dyn Host>,
    reply: mpsc::Sender<Result<Generated, BrokerError>>,
    since: Instant,
    deadline: Instant,
    since_wall_ms: i64,
}

/// What the actor and the handles share: the engines, the published
/// snapshot and run state, the clock's epoch.
pub(super) struct Inner {
    engines: Arc<dyn Engines>,
    status: Mutex<BrokerStatus>,
    run: Mutex<RunNow>,
    epoch: Instant,
}

/// The handles' side: the actor's sender (the actor starts on first
/// use) and the ticket counter. When the last handle goes, the actor is
/// told to end.
pub(super) struct Shared {
    inner: Arc<Inner>,
    tx: Mutex<Option<mpsc::Sender<Msg>>>,
    next: AtomicU64,
}

impl Drop for Shared {
    fn drop(&mut self) {
        if let Ok(tx) = self.tx.get_mut()
            && let Some(tx) = tx.take()
        {
            let _ = tx.send(Msg::Shutdown);
        }
    }
}

impl Shared {
    pub(super) fn new(engines: Arc<dyn Engines>) -> Self {
        Self {
            inner: Arc::new(Inner {
                engines,
                status: Mutex::new(BrokerStatus::default()),
                run: Mutex::new(RunNow::default()),
                epoch: Instant::now(),
            }),
            tx: Mutex::new(None),
            next: AtomicU64::new(1),
        }
    }

    /// The actor's sender, starting it on first use.
    fn sender(self: &Arc<Self>) -> Option<mpsc::Sender<Msg>> {
        let mut tx = self.tx.lock().ok()?;
        if let Some(tx) = tx.as_ref() {
            return Some(tx.clone());
        }
        let (send, receive) = mpsc::channel();
        let inner = Arc::clone(&self.inner);
        let to_self = send.clone();
        std::thread::Builder::new()
            .name("ai-broker".to_owned())
            .spawn(move || {
                low_priority();
                Actor::new(inner, receive, to_self).run();
            })
            .ok()?;
        *tx = Some(send.clone());
        Some(send)
    }

    /// Sends `msg` to the actor when it runs (a cancel or a change before
    /// the first submit has nothing to act on).
    pub(super) fn send(self: &Arc<Self>, msg: Msg) {
        let tx = self.tx.lock().ok().and_then(|tx| tx.clone());
        if let Some(tx) = tx {
            let _ = tx.send(msg);
        }
    }

    #[must_use]
    pub(super) fn submit(self: &Arc<Self>, request: AiRequest, host: Arc<dyn Host>) -> Ticket {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let (reply, answer) = mpsc::channel();
        let weak = Arc::downgrade(self);
        let ticket = Ticket {
            id,
            answer,
            cancel: Box::new(move |ticket| {
                if let Some(shared) = weak.upgrade() {
                    shared.send(Msg::Cancel(ticket));
                }
            }),
        };
        if let Some(refused) = request.refused() {
            tracing::warn!(target: "ai_broker", job = ?request.job, ?refused, "request refused");
            let _ = reply.send(Err(BrokerError::Refused(refused)));
            return ticket;
        }
        let since = Instant::now();
        let queued = Queued {
            id,
            deadline: since + Duration::from_millis(request.within_ms),
            since_wall_ms: host.now_ms(),
            request,
            host,
            reply,
            since,
        };
        match self.sender() {
            Some(tx) => {
                if let Err(mpsc::SendError(Msg::Submit(queued))) =
                    tx.send(Msg::Submit(Box::new(queued)))
                {
                    let _ = queued
                        .reply
                        .send(Err(BrokerError::Failed(AiFailure::Unknown)));
                }
            }
            None => {
                let _ = queued
                    .reply
                    .send(Err(BrokerError::Failed(AiFailure::Unknown)));
            }
        }
        ticket
    }

    #[must_use]
    pub(super) fn status(&self) -> BrokerStatus {
        self.inner.status()
    }

    #[must_use]
    pub(super) fn run(&self) -> RunNow {
        self.inner.run()
    }

    #[must_use]
    pub(super) fn subscribe(self: &Arc<Self>) -> mpsc::Receiver<BrokerEvent> {
        let (send, receive) = mpsc::channel();
        if let Some(tx) = self.sender() {
            let _ = tx.send(Msg::Subscribe(send));
        }
        receive
    }

    pub(super) fn release(self: &Arc<Self>) {
        let tx = self.tx.lock().ok().and_then(|tx| tx.clone());
        match tx {
            Some(tx) => {
                let (send, done) = mpsc::channel();
                if tx.send(Msg::Release(send)).is_ok() {
                    let _ = done.recv();
                }
            }
            // Never started: nothing runs, so release here.
            None => self.inner.engines.release(&SEAL),
        }
    }
}

impl Inner {
    fn status(&self) -> BrokerStatus {
        self.status.lock().map(|s| s.clone()).unwrap_or_default()
    }

    fn run(&self) -> RunNow {
        self.run.lock().map(|r| r.clone()).unwrap_or_default()
    }

    fn ms(&self, at: Instant) -> u64 {
        u64::try_from(at.saturating_duration_since(self.epoch).as_millis()).unwrap_or(u64::MAX)
    }

    fn set_run(&self, change: impl FnOnce(&mut RunNow)) {
        if let Ok(mut run) = self.run.lock() {
            change(&mut run);
        }
    }
}

/// The worker and the actor run at the lowest priority (ADR-0041 §6, as
/// the scheduler's pool does).
pub(super) fn low_priority() {
    let _ = juggler_platform::thread::lowest_priority();
}

/// The request on its engine now.
struct Running {
    queued: Queued,
    routed: Routed,
    stop: Stop,
    began: Instant,
    began_wall_ms: i64,
    waited_ms: u64,
    starting: bool,
}

struct Actor {
    shared: Arc<Inner>,
    rx: mpsc::Receiver<Msg>,
    to_self: mpsc::Sender<Msg>,
    queue: Queue,
    payloads: HashMap<TicketId, Queued>,
    routes: HashMap<TicketId, Result<Routed, EngineError>>,
    running: Option<Running>,
    workers: HashMap<usize, mpsc::Sender<Job>>,
    pause: Pause,
    facts: Facts,
    facts_at: Option<Instant>,
    /// When our last generation ended, epoch ms: other work's CPU is read
    /// only from samples after it.
    quiet_since_ms: i64,
    rest: Rest,
    warm: Option<(String, Instant)>,
    subscribers: Vec<mpsc::Sender<BrokerEvent>>,
    told: Option<Instant>,
    untold: bool,
    releases: Vec<mpsc::Sender<()>>,
}

impl Actor {
    fn new(shared: Arc<Inner>, rx: mpsc::Receiver<Msg>, to_self: mpsc::Sender<Msg>) -> Self {
        Self {
            shared,
            rx,
            to_self,
            queue: Queue::new(),
            payloads: HashMap::new(),
            routes: HashMap::new(),
            running: None,
            workers: HashMap::new(),
            pause: Pause::new(),
            facts: Facts::default(),
            facts_at: None,
            quiet_since_ms: 0,
            rest: Rest::new(),
            warm: None,
            subscribers: Vec::new(),
            told: None,
            untold: false,
            releases: Vec::new(),
        }
    }

    fn run(mut self) {
        loop {
            let msg = match self.next_wake() {
                None => match self.rx.recv() {
                    Ok(msg) => Some(msg),
                    Err(_) => return,
                },
                Some(wait) => match self.rx.recv_timeout(wait) {
                    Ok(msg) => Some(msg),
                    Err(mpsc::RecvTimeoutError::Timeout) => None,
                    Err(mpsc::RecvTimeoutError::Disconnected) => return,
                },
            };
            if let Some(msg) = msg {
                if matches!(msg, Msg::Shutdown) {
                    return;
                }
                self.handle(msg);
            }
            self.expire();
            self.dispatch();
            self.publish();
        }
    }

    /// How long to sleep: until the earliest deadline, the end of a rest,
    /// a paused lane's next look, or the next allowed event. `None`:
    /// nothing to wake for.
    fn next_wake(&self) -> Option<Duration> {
        let now = Instant::now();
        let now_ms = self.shared.ms(now);
        let mut wakes: Vec<u64> = Vec::new();
        if let Some(deadline) = self.queue.next_deadline() {
            wakes.push(deadline);
        }
        if !self.queue.is_empty() && self.running.is_none() {
            if let Some(end) = self.rest.next_end(now_ms) {
                wakes.push(end);
            }
            if self.queue.waits_in(&[Lane::Attention, Lane::Background]) {
                wakes.push(now_ms + ms_of(PAUSE_RECHECK));
            }
        }
        if self.untold {
            let at = self.told.map_or(now, |told| told + EVENT_EVERY);
            wakes.push(self.shared.ms(at));
        }
        wakes
            .into_iter()
            .min()
            .map(|at| Duration::from_millis(at.saturating_sub(now_ms)))
    }

    fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Submit(queued) => self.queue_up(*queued),
            Msg::Cancel(ticket) => self.cancel(ticket),
            Msg::Subscribe(tx) => self.subscribers.push(tx),
            Msg::Starting(ticket) => self.starting(ticket),
            Msg::Started { ticket, result } => self.started(ticket, result),
            Msg::Finished { ticket, result, ms } => self.finished(ticket, result, ms),
            // Every dispatch re-routes; the loop ends at a shutdown.
            Msg::EnginesChanged | Msg::Shutdown => {}
            Msg::Release(reply) => {
                self.releases.push(reply);
                if let Some(running) = &self.running {
                    running.stop.stop();
                }
            }
        }
    }

    fn queue_up(&mut self, queued: Queued) {
        let since_ms = self.shared.ms(queued.since);
        self.queue.push(Entry {
            id: queued.id,
            lane: queued.request.lane,
            owner: queued.request.owner.clone(),
            model: None,
            since_ms,
            deadline_ms: self.shared.ms(queued.deadline),
        });
        self.payloads.insert(queued.id, queued);
    }

    fn cancel(&mut self, ticket: TicketId) {
        if self.queue.remove(ticket).is_some() {
            if let Some(queued) = self.payloads.remove(&ticket) {
                self.left(&queued, "cancelled");
            }
            return;
        }
        if let Some(running) = &self.running
            && running.queued.id == ticket
        {
            running.stop.stop();
        }
    }

    /// A waiter leaves without running: logged, and its caller told (a
    /// cancel is the stopped result, a late one timed out).
    fn left(&mut self, queued: &Queued, why: &'static str) {
        let waited = ms_of(queued.since.elapsed());
        queued.host.log(
            LogStream::Broker,
            "broker.left",
            status::left(queued.request.job, queued.request.lane, why, waited),
        );
        let _ = queued
            .reply
            .send(Err(BrokerError::Failed(AiFailure::TimedOut)));
        self.untold = true;
    }

    fn expire(&mut self) {
        let now_ms = self.shared.ms(Instant::now());
        for entry in self.queue.expired(now_ms) {
            if let Some(queued) = self.payloads.remove(&entry.id) {
                self.left(&queued, "deadline");
            }
        }
    }

    /// Re-routes every waiter (one route per host and job), sends away
    /// those no engine can serve now, and returns the routes.
    fn reroute(&mut self) {
        // One route per host and job (and pin): a handful at most.
        type Key = (usize, AiJob, ModelChoice);
        let mut cache: Vec<(Key, Result<Routed, EngineError>)> = Vec::new();
        self.routes.clear();
        for (id, queued) in &self.payloads {
            let key: Key = (
                Arc::as_ptr(&queued.host).cast::<()>().addr(),
                queued.request.job,
                queued.request.model.clone(),
            );
            let route = if let Some((_, route)) = cache.iter().find(|(k, _)| *k == key) {
                route.clone()
            } else {
                let route = queued.host.route(queued.request.job, &queued.request.model);
                cache.push((key, route.clone()));
                route
            };
            self.routes.insert(*id, route);
        }
        let failed: Vec<(TicketId, EngineError)> = self
            .routes
            .iter()
            .filter_map(|(id, route)| route.as_ref().err().map(|e| (*id, *e)))
            .collect();
        for (id, error) in failed {
            self.queue.remove(id);
            self.routes.remove(&id);
            if let Some(queued) = self.payloads.remove(&id) {
                let failure = AiFailure::of(error, None);
                if error != EngineError::Unsupported {
                    log_failure(queued.host.as_ref(), failure, "route", error);
                }
                let _ = queued.reply.send(Err(BrokerError::Failed(failure)));
                self.untold = true;
            }
        }
        let routes = &self.routes;
        self.queue.reroute(&|entry| {
            routes
                .get(&entry.id)
                .and_then(|r| r.as_ref().ok())
                .map(|r| r.card.model.clone())
        });
    }

    fn read_facts(&mut self) {
        let due = self.facts_at.is_none_or(|at| at.elapsed() >= FACTS_EVERY);
        // Sampled only while no generation of ours runs (ADR-0041 §6), so
        // our own model doesn't pause itself.
        if !due || self.running.is_some() {
            return;
        }
        if let Some(queued) = self.payloads.values().next() {
            let facts = queued.host.facts(self.quiet_since_ms);
            // No CPU sample since our last generation: keep the last one.
            let cpu = facts.other_cpu_percent.or(self.facts.other_cpu_percent);
            self.facts = Facts {
                other_cpu_percent: cpu,
                ..facts
            };
            self.pause.read(&self.facts);
            self.facts_at = Some(Instant::now());
        }
    }

    /// Whether `entry` waits for its lane's pause or rest at `now_ms`.
    fn held(&self, entry: &Entry, now_ms: u64) -> bool {
        if self.rest.resting(entry.lane, now_ms) {
            return true;
        }
        let local = self
            .routes
            .get(&entry.id)
            .and_then(|r| r.as_ref().ok())
            .is_some_and(|r| {
                r.engine
                    .is_some_and(crate::features::ai::models::Engine::downloads)
            });
        self.pause.why(entry.lane, local, &self.facts).is_some()
    }

    /// The waiters their lane's pause or rest holds back at `now_ms`.
    fn held_now(&self, now_ms: u64) -> Vec<TicketId> {
        self.queue
            .entries()
            .iter()
            .filter(|e| self.held(e, now_ms))
            .map(|e| e.id)
            .collect()
    }

    fn warm_model(&self) -> Option<String> {
        let (model, at) = self.warm.as_ref()?;
        (at.elapsed() < WARM_FOR).then(|| model.clone())
    }

    fn dispatch(&mut self) {
        if !self.releases.is_empty() && self.running.is_none() {
            self.shared.engines.release(&SEAL);
            self.warm = None;
            for reply in self.releases.drain(..) {
                let _ = reply.send(());
            }
            self.untold = true;
        }
        if self.running.is_some() || self.queue.is_empty() {
            return;
        }
        self.reroute();
        self.read_facts();
        let now = Instant::now();
        let now_ms = self.shared.ms(now);
        let warm = self.warm_model();
        let held = self.held_now(now_ms);
        let Some(entry) = self
            .queue
            .pick(now_ms, warm.as_deref(), &|e| held.contains(&e.id))
        else {
            return;
        };
        let (Some(queued), Some(Ok(routed))) = (
            self.payloads.remove(&entry.id),
            self.routes.remove(&entry.id),
        ) else {
            return;
        };
        let stop = Stop::at(queued.deadline);
        let job = Job {
            ticket: queued.id,
            card: routed.card.clone(),
            work: queued.request.work.clone(),
            stop: stop.clone(),
        };
        let engine = routed.card.engine;
        let tx = self.workers.entry(engine).or_insert_with(|| {
            worker::spawn(
                engine,
                Arc::clone(&self.shared.engines),
                self.to_self.clone(),
            )
        });
        if tx.send(job).is_err() {
            self.workers.remove(&engine);
            let _ = queued
                .reply
                .send(Err(BrokerError::Failed(AiFailure::HelperDidntStart)));
            return;
        }
        let generate = matches!(queued.request.work, Work::Generate(_));
        self.shared.set_run(|run| {
            run.starting = false;
            run.answering = generate;
            run.failure = None;
        });
        self.running = Some(Running {
            waited_ms: ms_of(now.saturating_duration_since(queued.since)),
            began_wall_ms: queued.host.now_ms(),
            queued,
            routed,
            stop,
            began: now,
            starting: false,
        });
        self.untold = true;
    }

    /// The worker is starting the engine first (counted in the wait).
    fn starting(&mut self, ticket: TicketId) {
        let Some(running) = self.running.as_mut().filter(|r| r.queued.id == ticket) else {
            return;
        };
        running.starting = true;
        self.shared.set_run(|run| {
            run.starting = true;
            run.answering = false;
        });
        self.untold = true;
    }

    fn started(&mut self, ticket: TicketId, result: Result<Started, EngineError>) {
        let Some(running) = self.running.as_mut().filter(|r| r.queued.id == ticket) else {
            return;
        };
        let Ok(started) = result else {
            // The worker's Finished carries the failure.
            return;
        };
        running.starting = false;
        running.queued.host.log(
            LogStream::Chat,
            "engine_started",
            serde_json::json!({
                "engine": running.routed.engine.map_or("", crate::features::ai::models::Engine::name),
                "context_tokens": started.context_tokens,
            }),
        );
        let at = running.queued.host.now_ms();
        let generate = matches!(running.queued.request.work, Work::Generate(_));
        self.shared.set_run(|run| {
            run.starting = false;
            run.answering = generate;
            run.started = Some(started);
            run.started_ms = Some(at);
        });
        self.untold = true;
    }

    fn finished(&mut self, ticket: TicketId, result: Result<Option<Draft>, EngineError>, ms: u64) {
        let Some(running) = self.running.take_if(|r| r.queued.id == ticket) else {
            return;
        };
        let Running {
            queued,
            routed,
            stop,
            began,
            waited_ms,
            ..
        } = running;
        let lane = queued.request.lane;
        let host = Arc::clone(&queued.host);
        let now_ms = self.shared.ms(Instant::now());
        let ran_ms = ms_of(began.elapsed());
        let (outcome, answer) = match result {
            Ok(Some(draft)) => ("ok", Ok(self.answered(&queued, &routed, draft, ms))),
            Ok(None) => {
                self.shared.set_run(|run| {
                    run.answering = false;
                    run.starting = false;
                });
                self.warm = Some((routed.card.model.clone(), Instant::now()));
                (
                    "started",
                    Ok(started_answer(&routed, &self.shared.run(), ms)),
                )
            }
            // AJ-E3804 R3: a stop (Bot's Stop, a cancel, a release) is
            // not a failure: the status isn't Failed.
            Err(EngineError::Stopped) if stop.stopped() => {
                host.log(
                    LogStream::Chat,
                    "answer_stopped",
                    serde_json::json!({ "ms": ms }),
                );
                self.shared.set_run(|run| {
                    run.answering = false;
                    run.starting = false;
                });
                ("stopped", Err(BrokerError::Failed(AiFailure::TimedOut)))
            }
            Err(error) => {
                let failure = self.failed(host.as_ref(), &routed, error);
                (failure.code(), Err(BrokerError::Failed(failure)))
            }
        };
        host.log(
            LogStream::Broker,
            "broker.ran",
            status::ran(
                queued.request.job,
                lane,
                routed.engine,
                waited_ms,
                ran_ms,
                outcome,
            ),
        );
        if matches!(queued.request.work, Work::Generate(_)) {
            self.rest.after(lane, ran_ms, now_ms);
        }
        self.quiet_since_ms = host.now_ms();
        let _ = queued.reply.send(answer);
        self.untold = true;
    }

    /// A generation's draft: the run state, the warm model, today's
    /// counts (every generation once), and the answer.
    fn answered(&mut self, queued: &Queued, routed: &Routed, draft: Draft, ms: u64) -> Generated {
        let at = queued.host.now_ms();
        self.shared.set_run(|run| {
            run.answering = false;
            run.starting = false;
            run.answered_ms = Some(at);
        });
        self.warm = Some((routed.card.model.clone(), Instant::now()));
        if let Work::Generate(request) = &queued.request.work {
            let tokens_in = AiCount::counted_or_estimated(draft.usage.input, &request.prompt);
            let tokens_out = AiCount::counted_or_estimated(draft.usage.output, &draft.text);
            queued.host.count(tokens_in, tokens_out);
        }
        generated(routed, &self.shared.run(), draft, ms)
    }

    /// A start or generation that failed: logged by kind, kept in the
    /// run state (Failed until the next one succeeds).
    fn failed(&self, host: &dyn Host, routed: &Routed, error: EngineError) -> AiFailure {
        let failure = AiFailure::of(error, routed.engine);
        let stage = if self.shared.run().starting {
            "start"
        } else {
            "answer"
        };
        log_failure(host, failure, stage, error);
        self.shared.set_run(|run| {
            run.answering = false;
            run.starting = false;
            run.failure = Some(failure);
        });
        failure
    }

    /// Publishes the snapshot, and tells subscribers and the host (at most
    /// four times a second; a burst folds into its last).
    fn publish(&mut self) {
        let now = Instant::now();
        let now_ms = self.shared.ms(now);
        let warm = self.warm_model();
        let held = self.held_now(now_ms);
        let order = self
            .queue
            .order(now_ms, warm.as_deref(), &|e| held.contains(&e.id));
        let waiting: Vec<WaitView> = order
            .iter()
            .take(WAITING_SHOWN)
            .filter_map(|e| {
                let queued = self.payloads.get(&e.id)?;
                Some(WaitView {
                    job: queued.request.job,
                    owner: queued.request.owner.clone(),
                    lane: queued.request.lane,
                    model: e.model.clone(),
                    since_ms: queued.since_wall_ms,
                })
            })
            .collect();
        let running = self.running.as_ref().map(|r| RunView {
            job: r.queued.request.job,
            owner: r.queued.request.owner.clone(),
            lane: r.queued.request.lane,
            model: Some(r.routed.card.model.clone()),
            starting: r.starting,
            started_ms: r.began_wall_ms,
            waited_ms: r.waited_ms,
        });
        let paused = [Lane::Attention, Lane::Background]
            .into_iter()
            .filter(|lane| self.queue.waits_in(&[*lane]))
            .filter_map(|lane| {
                self.pause
                    .why(lane, false, &self.facts)
                    .map(|why| (lane, why))
            })
            .collect();
        let mut waiting_by_lane = [0_u32; 4];
        for entry in self.queue.entries() {
            if let Some(n) = waiting_by_lane.get_mut(usize::from(entry.lane.number() - 1)) {
                *n = n.saturating_add(1);
            }
        }
        let snapshot = BrokerStatus {
            running,
            waiting_by_lane,
            waiting_total: u32::try_from(self.queue.len()).unwrap_or(u32::MAX),
            waiting,
            paused,
            warm: warm.into_iter().collect(),
        };
        let changed = self.shared.status.lock().is_ok_and(|mut status| {
            let changed = *status != snapshot;
            *status = snapshot;
            changed
        });
        self.untold |= changed;
        if self.untold && self.told.is_none_or(|told| now >= told + EVENT_EVERY) {
            self.untold = false;
            self.told = Some(now);
            self.subscribers
                .retain(|tx| tx.send(BrokerEvent::Changed).is_ok());
            if let Some(host) = self
                .running
                .as_ref()
                .map(|r| Arc::clone(&r.queued.host))
                .or_else(|| self.payloads.values().next().map(|q| Arc::clone(&q.host)))
            {
                host.changed();
            }
        }
    }
}

/// A start's answer: no draft, the engine's facts.
fn started_answer(routed: &Routed, run: &RunNow, ms: u64) -> Generated {
    let draft = Draft {
        text: String::new(),
        finish: crate::features::ai::engine::Finish::Stop,
        usage: crate::features::ai::engine::Usage::default(),
        calls: Vec::new(),
    };
    generated(routed, run, draft, ms)
}

/// What a caller gets: the draft, the model's name and the engine's facts.
fn generated(routed: &Routed, run: &RunNow, draft: Draft, ms: u64) -> Generated {
    Generated {
        draft,
        model_name: routed.name.clone(),
        version: run.started.as_ref().and_then(|s| s.version.clone()),
        context_tokens: run
            .started
            .as_ref()
            .map_or(routed.card.context_tokens, |s| s.context_tokens),
        ms,
    }
}

/// Logs a failure by kind: the app log and the AI log.
fn log_failure(host: &dyn Host, failure: AiFailure, stage: &'static str, cause: EngineError) {
    tracing::warn!(kind = failure.code(), stage, error = ?cause, "AI engine failed");
    host.log(
        LogStream::Chat,
        "engine_failed",
        serde_json::json!({ "kind": failure.code(), "stage": stage }),
    );
}

fn ms_of(d: Duration) -> u64 {
    u64::try_from(d.as_millis()).unwrap_or(u64::MAX)
}
