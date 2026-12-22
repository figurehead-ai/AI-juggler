//! ADR-0041 §11: the broker with fake engines (each counts starts and
//! generations and can be told how long to take).

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::pause::{Facts, PauseWhy};
use super::queue::{Entry, Queue};
use super::status::LogStream;
use super::*;
use crate::features::ai::engine::{Decoding, Finish, Usage};
use crate::features::ai::models::ModelEntry;
use crate::features::ai::run::AiCount;

/// A fake engine.
#[derive(Default)]
struct Fake {
    gen_ms: u64,
    start_ms: u64,
    starts: AtomicU32,
    gens: AtomicU32,
    stops_seen: AtomicU32,
    running: AtomicBool,
    in_flight: AtomicU32,
    most_in_flight: AtomicU32,
    seen: Mutex<Vec<String>>,
    /// Each generation's prompt as it ended (whatever its result), in
    /// order: recorded before the worker tells the actor it finished.
    ended: Mutex<Vec<String>>,
    /// While set, a generation doesn't end on its own (past `gen_ms`): the
    /// test lets it go, so an order is checked with no clock.
    hold: AtomicBool,
}

impl Fake {
    fn new(gen_ms: u64) -> Arc<Self> {
        Arc::new(Self {
            gen_ms,
            start_ms: 30,
            ..Self::default()
        })
    }

    fn seen(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }

    fn ended(&self) -> Vec<String> {
        self.ended.lock().unwrap().clone()
    }
}

impl AiEngine for Fake {
    fn cards(&self, _: usize, _: &[ModelEntry]) -> Vec<Card> {
        Vec::new()
    }

    fn probe(&self) {}

    fn respond(&self, _: &str, request: &Request, stop: &Stop) -> Result<Draft, EngineError> {
        let now = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
        self.most_in_flight.fetch_max(now, Ordering::SeqCst);
        self.gens.fetch_add(1, Ordering::SeqCst);
        self.seen.lock().unwrap().push(request.prompt.clone());
        let until = Instant::now() + Duration::from_millis(self.gen_ms);
        let result = loop {
            if stop.stopped() {
                self.stops_seen.fetch_add(1, Ordering::SeqCst);
                break Err(EngineError::Stopped);
            }
            if Instant::now() >= stop.deadline() {
                break Err(EngineError::TimedOut);
            }
            if Instant::now() >= until && !self.hold.load(Ordering::SeqCst) {
                break Ok(Draft {
                    text: "fine".to_owned(),
                    finish: Finish::Stop,
                    usage: Usage {
                        input: Some(10),
                        output: Some(2),
                    },
                    calls: Vec::new(),
                });
            }
            thread::sleep(Duration::from_millis(1));
        };
        self.ended.lock().unwrap().push(request.prompt.clone());
        self.in_flight.fetch_sub(1, Ordering::SeqCst);
        result
    }

    fn start(&self, _: &str, _: &Stop) -> Result<Started, EngineError> {
        thread::sleep(Duration::from_millis(self.start_ms));
        self.starts.fetch_add(1, Ordering::SeqCst);
        self.running.store(true, Ordering::SeqCst);
        Ok(Started {
            context_tokens: 4_096,
            version: None,
        })
    }

    fn running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    fn release(&self) {
        self.running.store(false, Ordering::SeqCst);
    }
}

/// A host that keeps what it was told.
#[derive(Default)]
struct TestHost {
    logs: Mutex<Vec<(LogStream, &'static str, serde_json::Value)>>,
    counted: AtomicU32,
    facts: Mutex<Facts>,
}

impl Host for TestHost {
    fn route(&self, _: AiJob, model: &ModelChoice) -> Result<Routed, EngineError> {
        match model {
            ModelChoice::Routed => Ok(fixed_route("m")),
            ModelChoice::Pinned(id) if id == "m" => Ok(fixed_route("m")),
            ModelChoice::Pinned(_) => Err(EngineError::NotHere(
                crate::features::ai::engine::Reason::Unknown,
            )),
        }
    }

    fn now_ms(&self) -> i64 {
        i64::try_from(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis(),
        )
        .unwrap()
    }

    fn log(&self, stream: LogStream, what: &'static str, payload: serde_json::Value) {
        self.logs.lock().unwrap().push((stream, what, payload));
    }

    fn count(&self, _: AiCount, _: AiCount) {
        self.counted.fetch_add(1, Ordering::SeqCst);
    }

    fn facts(&self, _: i64) -> Facts {
        *self.facts.lock().unwrap()
    }
}

struct Rig {
    fake: Arc<Fake>,
    host: Arc<TestHost>,
    broker: Broker,
    client: Arc<dyn BrokerApi>,
}

fn rig(gen_ms: u64) -> Rig {
    let fake = Fake::new(gen_ms);
    let broker = Broker::new(Arc::new(One(fake.clone())));
    let host = Arc::new(TestHost::default());
    let client = broker.client(host.clone());
    Rig {
        fake,
        host,
        broker,
        client,
    }
}

fn ask(job: AiJob, prompt: &str, max_tokens: u32) -> AiRequest {
    AiRequest::new(
        job,
        Work::Generate(Request {
            instructions: String::new(),
            prompt: prompt.to_owned(),
            shape: None,
            max_tokens,
            decoding: Decoding::Tested,
            tools: None,
        }),
        Instant::now() + Duration::from_secs(60),
    )
}

/// Waits until `cond` holds (at most 5 s).
fn until(cond: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(5);
    while !cond() {
        assert!(Instant::now() < end, "timed out waiting");
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn each_job_has_its_lane() {
    assert_eq!(lane_of(AiJob::Bot, 0), Lane::Interactive);
    assert_eq!(lane_of(AiJob::Bot, 1), Lane::Agent);
    assert_eq!(lane_of(AiJob::Bot, 7), Lane::Agent);
    assert_eq!(lane_of(AiJob::Watches, 0), Lane::Interactive);
    assert_eq!(lane_of(AiJob::Review, 0), Lane::Attention);
    assert_eq!(lane_of(AiJob::Feed, 0), Lane::Background);
    assert_eq!(lane_of(AiJob::Digest, 0), Lane::Background);
    // ADR-0042 §3: a report's steps in lane 4; an Important one asks for
    // lane 3 (`Trigger::lane`).
    assert_eq!(lane_of(AiJob::Report, 0), Lane::Background);
    assert_eq!(lane_of(AiJob::Report, 5), Lane::Background);
}

#[test]
fn a_question_jumps_a_full_background_queue() {
    let rig = rig(40);
    let first = rig.client.submit(ask(AiJob::Feed, "bg-0", 120));
    until(|| rig.fake.gens.load(Ordering::SeqCst) == 1);
    let mut rest: Vec<Ticket> = (1..=30)
        .map(|n| rig.client.submit(ask(AiJob::Feed, &format!("bg-{n}"), 120)))
        .collect();
    let asked = Instant::now();
    let question = rig.client.submit(ask(AiJob::Bot, "question", 200));
    question.wait().unwrap();
    let waited = asked.elapsed();
    first.wait().unwrap();
    // The question ran right after the one running, before any of the 30.
    assert_eq!(
        rig.fake.seen()[..2],
        ["bg-0".to_owned(), "question".to_owned()]
    );
    assert!(waited < Duration::from_millis(40 + 40 + 60), "{waited:?}");
    for ticket in rest.drain(..) {
        ticket.cancel();
        let _ = ticket.wait();
    }
}

#[test]
fn one_model_never_loads_twice() {
    let rig = rig(5);
    let client = Arc::clone(&rig.client);
    let threads: Vec<_> = (0..8)
        .map(|t| {
            let client = Arc::clone(&client);
            thread::spawn(move || {
                let mut done = 0;
                for n in 0..20 {
                    if n % 8 == t {
                        client
                            .submit(ask(AiJob::Bot, &format!("q-{n}"), 50))
                            .wait()
                            .unwrap();
                        done += 1;
                    }
                }
                done
            })
        })
        .collect();
    let done: u32 = threads.into_iter().map(|t| t.join().unwrap()).sum();
    assert_eq!(done, 20);
    assert_eq!(rig.fake.starts.load(Ordering::SeqCst), 1);
    assert_eq!(rig.fake.gens.load(Ordering::SeqCst), 20);
    assert_eq!(rig.fake.most_in_flight.load(Ordering::SeqCst), 1);
}

/// Ordered, never timed (0.5.11: a 40 ms bound failed at 41.19 ms on a
/// CI runner): "running" is held until the test lets it go, so the
/// cancelled waiter must return while only "running" has started and
/// nothing has ended.
#[test]
fn a_cancelled_waiter_frees_its_slot() {
    let rig = rig(80);
    rig.fake.hold.store(true, Ordering::SeqCst);
    let running = rig.client.submit(ask(AiJob::Bot, "running", 50));
    until(|| rig.fake.gens.load(Ordering::SeqCst) == 1);
    let one = rig.client.submit(ask(AiJob::Bot, "one", 50));
    let two = rig.client.submit(ask(AiJob::Bot, "two", 50));
    let three = rig.client.submit(ask(AiJob::Bot, "three", 50));
    two.cancel();
    assert_eq!(
        two.wait().err(),
        Some(BrokerError::Failed(AiFailure::TimedOut))
    );
    assert_eq!(rig.fake.gens.load(Ordering::SeqCst), 1);
    assert!(rig.fake.ended().is_empty(), "{:?}", rig.fake.ended());
    rig.fake.hold.store(false, Ordering::SeqCst);
    running.wait().unwrap();
    one.wait().unwrap();
    three.wait().unwrap();
    assert_eq!(rig.fake.seen(), ["running", "one", "three"]);
    let left = rig
        .host
        .logs
        .lock()
        .unwrap()
        .iter()
        .any(|(stream, what, payload)| {
            *stream == LogStream::Broker && *what == "broker.left" && payload["why"] == "cancelled"
        });
    assert!(left);
}

#[test]
fn a_late_waiter_never_starts() {
    let rig = rig(150);
    let running = rig.client.submit(ask(AiJob::Bot, "running", 50));
    until(|| rig.fake.gens.load(Ordering::SeqCst) == 1);
    let mut late = ask(AiJob::Bot, "late", 50);
    late.within_ms = 30;
    let late = rig.client.submit(late);
    assert_eq!(
        late.wait().err(),
        Some(BrokerError::Failed(AiFailure::TimedOut))
    );
    running.wait().unwrap();
    assert_eq!(rig.fake.seen(), ["running"]);
}

#[test]
fn background_pieces_are_capped() {
    let rig = rig(20);
    for job in [AiJob::Feed, AiJob::Digest, AiJob::Review] {
        let over = rig.client.submit(ask(job, "long", BG_OUTPUT_MAX + 1));
        assert_eq!(
            over.wait().err(),
            Some(BrokerError::Refused(Refused::OverCap {
                asked: BG_OUTPUT_MAX + 1,
                cap: BG_OUTPUT_MAX
            }))
        );
    }
    // A piece at the cap runs; a question may ask for more.
    rig.client
        .submit(ask(AiJob::Feed, "piece", BG_OUTPUT_MAX))
        .wait()
        .unwrap();
    rig.client
        .submit(ask(AiJob::Bot, "question", 400))
        .wait()
        .unwrap();
    assert_eq!(rig.fake.seen(), ["piece", "question"]);
    // Refused requests are a caller's mistake: the window's failure is
    // "too long".
    assert_eq!(
        AiFailure::from(BrokerError::Refused(Refused::OverCap { asked: 1, cap: 0 })),
        AiFailure::TooLong
    );
}

/// Counted, never timed (0.5.10: a 170 ms wall-clock bound failed once
/// at 178 ms on a loaded Mac): from the moment a question is in the
/// actor's queue, at most one background piece ends before it starts:
/// the one running (or, when that one ended just as the question was
/// sent, the one the actor had already picked). Every piece's end is
/// recorded before the actor hears of it, so a piece that ended before
/// `submit` returned is never counted against the question.
#[test]
fn a_question_behind_a_full_background_queue_waits_for_one_piece_at_most() {
    let rig = rig(60);
    let mut pieces: Vec<Ticket> = (0..20)
        .map(|n| {
            rig.client
                .submit(ask(AiJob::Feed, &format!("p-{n}"), BG_OUTPUT_MAX))
        })
        .collect();
    pieces.extend((0..5).map(|n| {
        rig.client
            .submit(ask(AiJob::Review, &format!("r-{n}"), BG_OUTPUT_MAX))
    }));
    until(|| rig.fake.gens.load(Ordering::SeqCst) >= 1);
    for n in 0..5 {
        let question = format!("q-{n}");
        let ticket = rig.client.submit(ask(AiJob::Bot, &question, 200));
        let before = rig.fake.ended().len();
        ticket.wait().unwrap();
        let ended = rig.fake.ended();
        let at = ended.iter().position(|p| *p == question).unwrap();
        let between: Vec<&String> = ended
            .get(before..at)
            .unwrap_or_default()
            .iter()
            .filter(|p| !p.starts_with("q-"))
            .collect();
        assert!(between.len() <= 1, "{question} waited for {between:?}");
        // A piece is running again before the next question.
        let gens = rig.fake.gens.load(Ordering::SeqCst);
        until(|| rig.fake.gens.load(Ordering::SeqCst) > gens);
    }
    // The queue was never drained: the questions met it full.
    let pieces_run = rig
        .fake
        .seen()
        .iter()
        .filter(|p| !p.starts_with("q-"))
        .count();
    assert!(pieces_run < pieces.len(), "{pieces_run}");
    assert_eq!(rig.fake.most_in_flight.load(Ordering::SeqCst), 1);
    for ticket in pieces {
        ticket.cancel();
        let _ = ticket.wait();
    }
}

/// ADR-0041 §11, on the pure rule with the clock passed in: an agent
/// submits one step at a time for 10 simulated minutes (1 s a step)
/// while a question arrives every 20 s; each question waits at most one
/// generation.
#[test]
fn an_agent_lets_questions_through() {
    const STEP: u64 = 1_000;
    let mut q = Queue::new();
    let mut now: u64 = 0;
    let mut next_question: u64 = 0;
    let mut id = 0;
    let mut most_wait = 0;
    let mut questions = 0;
    // The agent's first step waits.
    q.push(Entry {
        id,
        lane: Lane::Agent,
        owner: Some("agent".to_owned()),
        model: Some("m".to_owned()),
        since_ms: 0,
        deadline_ms: u64::MAX,
    });
    while now < 600_000 {
        while next_question <= now {
            id += 1;
            q.push(Entry {
                id,
                lane: Lane::Interactive,
                owner: None,
                model: Some("m".to_owned()),
                since_ms: next_question,
                deadline_ms: u64::MAX,
            });
            next_question += 20_000;
        }
        let picked = q.pick(now, Some("m"), &|_| false).unwrap();
        if picked.lane == Lane::Interactive {
            most_wait = most_wait.max(now - picked.since_ms);
            questions += 1;
        }
        now += STEP;
        if picked.lane == Lane::Agent {
            // The agent submits its next step when the last one ends.
            id += 1;
            q.push(Entry {
                id,
                lane: Lane::Agent,
                owner: Some("agent".to_owned()),
                model: Some("m".to_owned()),
                since_ms: now,
                deadline_ms: u64::MAX,
            });
        }
    }
    assert_eq!(questions, 30);
    assert!(most_wait <= STEP, "{most_wait}");
}

#[test]
fn an_agent_lets_questions_through_on_the_actor() {
    let rig = rig(15);
    let client = Arc::clone(&rig.client);
    let done = Arc::new(AtomicBool::new(false));
    let agent_done = Arc::clone(&done);
    let agent = thread::spawn(move || {
        let mut steps = 0;
        while !agent_done.load(Ordering::SeqCst) {
            client
                .submit(
                    ask(AiJob::Bot, "step", 50)
                        .in_lane(Lane::Agent)
                        .owned_by("agent"),
                )
                .wait()
                .unwrap();
            steps += 1;
        }
        steps
    });
    until(|| rig.fake.gens.load(Ordering::SeqCst) >= 2);
    for _ in 0..10 {
        let asked = Instant::now();
        rig.client
            .submit(ask(AiJob::Bot, "question", 50))
            .wait()
            .unwrap();
        // At most one step (15 ms) before it, its own (15 ms), and slack.
        assert!(
            asked.elapsed() < Duration::from_millis(15 + 15 + 40),
            "{:?}",
            asked.elapsed()
        );
        thread::sleep(Duration::from_millis(30));
    }
    done.store(true, Ordering::SeqCst);
    assert!(agent.join().unwrap() > 10);
}

#[test]
fn busy_mac_pauses_lanes_three_and_four_on_the_actor() {
    let rig = rig(10);
    *rig.host.facts.lock().unwrap() = Facts {
        low_power: true,
        ..Facts::default()
    };
    let feed = rig.client.submit(ask(AiJob::Feed, "feed", 100));
    let review = rig.client.submit(ask(AiJob::Review, "review", 100));
    rig.client
        .submit(ask(AiJob::Bot, "question", 100))
        .wait()
        .unwrap();
    until(|| rig.broker.status().paused.len() == 2);
    let status = rig.broker.status();
    assert_eq!(
        status.paused,
        vec![
            (Lane::Attention, PauseWhy::LowPower),
            (Lane::Background, PauseWhy::LowPower)
        ]
    );
    assert_eq!(status.waiting_total, 2);
    assert_eq!(rig.fake.seen(), ["question"]);
    // Power back: the next look (within 5 s) runs them.
    *rig.host.facts.lock().unwrap() = Facts::default();
    rig.broker.engines_changed();
    review.wait().unwrap();
    feed.wait().unwrap();
    assert_eq!(rig.fake.seen(), ["question", "review", "feed"]);
}

#[test]
fn stop_during_generation_reaches_the_engine() {
    let rig = rig(3_000);
    let stop = Stop::at(Instant::now() + Duration::from_secs(60));
    let presser = stop.clone();
    let fake = Arc::clone(&rig.fake);
    thread::spawn(move || {
        until(|| fake.gens.load(Ordering::SeqCst) == 1);
        presser.stop();
    });
    let pressed = Instant::now();
    let answer = rig
        .client
        .submit(ask(AiJob::Bot, "long", 50))
        .wait_or_stop(&stop);
    assert_eq!(answer.err(), Some(BrokerError::Failed(AiFailure::TimedOut)));
    assert!(pressed.elapsed() < Duration::from_secs(1));
    assert_eq!(rig.fake.stops_seen.load(Ordering::SeqCst), 1);
    // Stopped is not failed (AJ-E3804 R3).
    until(|| !rig.broker.busy());
    let run = rig.broker.run();
    assert_eq!(run.failure, None);
    assert!(!run.answering);
    let logged = rig
        .host
        .logs
        .lock()
        .unwrap()
        .iter()
        .any(|(_, what, _)| *what == "answer_stopped");
    assert!(logged);
}

#[test]
fn every_generation_is_counted_once() {
    let rig = rig(5);
    let start = AiRequest::new(
        AiJob::Bot,
        Work::Start,
        Instant::now() + Duration::from_secs(5),
    );
    rig.client.submit(start).wait().unwrap();
    assert_eq!(rig.fake.starts.load(Ordering::SeqCst), 1);
    // A start of a running engine is answered at once, starting nothing.
    let again = AiRequest::new(
        AiJob::Bot,
        Work::Start,
        Instant::now() + Duration::from_secs(5),
    );
    rig.client.submit(again).wait().unwrap();
    assert_eq!(rig.fake.starts.load(Ordering::SeqCst), 1);
    for (n, job) in [
        AiJob::Bot,
        AiJob::Feed,
        AiJob::Review,
        AiJob::Digest,
        AiJob::Watches,
    ]
    .into_iter()
    .enumerate()
    {
        rig.client
            .submit(ask(job, &format!("g-{n}"), 100))
            .wait()
            .unwrap();
    }
    assert_eq!(rig.host.counted.load(Ordering::SeqCst), 5);
    assert_eq!(rig.fake.gens.load(Ordering::SeqCst), 5);
}

#[test]
fn a_pinned_model_the_router_no_longer_picks_fails_never_switches() {
    let rig = rig(5);
    let mut pinned = ask(AiJob::Bot, "pinned", 50);
    pinned.model = ModelChoice::Pinned("gone".to_owned());
    assert_eq!(
        rig.client.submit(pinned).wait().err(),
        Some(BrokerError::Failed(AiFailure::HelperDidntStart))
    );
    let mut kept = ask(AiJob::Bot, "kept", 50);
    kept.model = ModelChoice::Pinned("m".to_owned());
    rig.client.submit(kept).wait().unwrap();
    assert_eq!(rig.fake.seen(), ["kept"]);
}

#[test]
fn broker_log_holds_no_text() {
    let rig = rig(20);
    let running = rig.client.submit(ask(AiJob::Bot, "secret words", 50));
    until(|| rig.fake.gens.load(Ordering::SeqCst) == 1);
    let gone = rig.client.submit(ask(AiJob::Feed, "more secret words", 50));
    gone.cancel();
    let _ = gone.wait();
    let mut late = ask(AiJob::Review, "late words", 50);
    late.within_ms = 1;
    let _ = rig.client.submit(late).wait();
    running.wait().unwrap();
    let codes = [
        "chat",
        "feed",
        "review",
        "digest",
        "watches",
        "",
        "apple_builtin",
        "gguf_local",
        "ok",
        "started",
        "stopped",
        "cancelled",
        "deadline",
        "off",
        "not_downloaded",
        "helper_didnt_start",
        "timed_out",
        "refused",
        "too_long",
        "not_this_mac",
        "unknown",
    ];
    let logs = rig.host.logs.lock().unwrap();
    let broker: Vec<_> = logs
        .iter()
        .filter(|(s, _, _)| *s == LogStream::Broker)
        .collect();
    assert!(broker.len() >= 3, "{broker:?}");
    for (_, what, payload) in broker {
        for (key, value) in payload.as_object().unwrap() {
            let ok = match value {
                serde_json::Value::Number(_) => true,
                serde_json::Value::String(code) => codes.contains(&code.as_str()),
                _ => false,
            };
            assert!(ok, "{what}.{key} = {value:?}: only codes and numbers");
        }
    }
}

#[test]
fn release_stops_what_runs_and_lets_the_engine_go() {
    let rig = rig(2_000);
    let long = rig.client.submit(ask(AiJob::Bot, "long", 50));
    until(|| rig.fake.gens.load(Ordering::SeqCst) == 1);
    let began = Instant::now();
    rig.broker.release();
    assert!(began.elapsed() < Duration::from_secs(1));
    assert!(!rig.fake.running());
    assert_eq!(
        long.wait().err(),
        Some(BrokerError::Failed(AiFailure::TimedOut))
    );
    // Never started: release goes straight to the engines.
    let idle = self::rig(5);
    idle.fake.running.store(true, Ordering::SeqCst);
    idle.broker.release();
    assert!(!idle.fake.running());
}

#[test]
fn the_status_names_what_runs_and_what_waits() {
    let rig = rig(150);
    let rx = rig.broker.subscribe();
    let running = rig.client.submit(ask(AiJob::Bot, "running", 50));
    until(|| rig.fake.gens.load(Ordering::SeqCst) == 1);
    let feed = rig.client.submit(ask(AiJob::Feed, "feed", 50));
    let digest = rig.client.submit(ask(AiJob::Digest, "digest", 50));
    until(|| rig.broker.status().waiting_total == 2);
    let status = rig.broker.status();
    let run = status.running.unwrap();
    assert_eq!((run.job, run.lane), (AiJob::Bot, Lane::Interactive));
    let waiting: Vec<AiJob> = status.waiting.iter().map(|w| w.job).collect();
    assert_eq!(waiting, [AiJob::Feed, AiJob::Digest]);
    assert!(rx.recv_timeout(Duration::from_secs(1)).is_ok());
    running.wait().unwrap();
    feed.cancel();
    digest.cancel();
    let _ = (feed.wait(), digest.wait());
    until(|| rig.broker.status().running.is_none() && rig.broker.status().waiting_total == 0);
}

#[test]
fn idle_waits_for_lanes_one_to_three_never_for_lane_four() {
    let rig = rig(80);
    assert!(!rig.broker.holds_idle() && !rig.broker.foreground());
    // Lane 4 waiting alone (held by Low Power Mode) doesn't hold idle.
    *rig.host.facts.lock().unwrap() = Facts {
        low_power: true,
        ..Facts::default()
    };
    let feed = rig.client.submit(ask(AiJob::Feed, "feed", 50));
    until(|| rig.broker.status().running.is_none() && rig.broker.status().waiting_by_lane[3] == 1);
    assert!(!rig.broker.holds_idle(), "{:?}", rig.broker.status());
    // A question running is the user's own work.
    let question = rig.client.submit(ask(AiJob::Bot, "question", 50));
    until(|| {
        rig.broker
            .status()
            .running
            .as_ref()
            .is_some_and(|r| r.lane == Lane::Interactive)
    });
    assert!(rig.broker.holds_idle() && rig.broker.foreground());
    question.wait().unwrap();
    // A feed line running holds idle (a generation runs), not the user's.
    *rig.host.facts.lock().unwrap() = Facts::default();
    rig.broker.engines_changed();
    // The paused lane's next look is within PAUSE_RECHECK (5 s).
    let end = Instant::now() + Duration::from_secs(12);
    while !rig
        .broker
        .status()
        .running
        .as_ref()
        .is_some_and(|r| r.lane == Lane::Background)
    {
        assert!(Instant::now() < end, "the feed line never ran");
        thread::sleep(Duration::from_millis(1));
    }
    assert!(rig.broker.holds_idle());
    assert!(!rig.broker.foreground());
    feed.wait().unwrap();
    until(|| !rig.broker.holds_idle());
}

/// ADR-0041 §6, amended: a 50-piece lane 4 burst inside the burst
/// allowance runs back to back (the old duty cycle rested three times
/// each piece's length between them: at least 50 × 20 + 49 × 60 ms).
#[test]
fn a_burst_inside_the_allowance_runs_at_full_rate() {
    let rig = rig(20);
    let began = Instant::now();
    let tickets: Vec<Ticket> = (0..50)
        .map(|n| {
            rig.client
                .submit(ask(AiJob::Feed, &format!("line {n}"), 100))
        })
        .collect();
    for ticket in tickets {
        ticket.wait().unwrap();
    }
    let took = began.elapsed();
    assert_eq!(rig.fake.gens.load(Ordering::SeqCst), 50);
    assert!(
        took < Duration::from_millis(50 * 20 + 49 * 60),
        "the burst rested: {took:?}"
    );
}
