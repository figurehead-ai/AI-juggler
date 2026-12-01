//! ADR-0041 §2 and §5: one worker thread per engine, started when its
//! engine is first asked. It runs one job at a time: the start when the
//! engine isn't running (the helper's hello, the model loaded, counted in
//! the request's wait), then the generation. Only here are an engine's
//! `start` and `respond` called, so one model never loads twice.

use std::sync::Arc;
use std::sync::mpsc;
use std::time::Instant;

use super::actor::{Msg, low_priority};
use super::{Engines, SEAL, START_WAIT, TicketId, Work};
use crate::features::ai::engine::{Card, Stop};

/// One request for the worker.
pub(super) struct Job {
    pub(super) ticket: TicketId,
    pub(super) card: Card,
    pub(super) work: Work,
    pub(super) stop: Stop,
}

/// Starts engine `engine`'s worker; its results go to `actor`.
pub(super) fn spawn(
    engine: usize,
    engines: Arc<dyn Engines>,
    actor: mpsc::Sender<Msg>,
) -> mpsc::Sender<Job> {
    let (tx, rx) = mpsc::channel::<Job>();
    let spawned = std::thread::Builder::new()
        .name(format!("ai-broker-engine-{engine}"))
        .spawn(move || {
            low_priority();
            while let Ok(job) = rx.recv() {
                let msg = run(engines.as_ref(), &job, &actor);
                if actor.send(msg).is_err() {
                    return;
                }
            }
        });
    if let Err(error) = spawned {
        tracing::warn!(target: "ai_broker", %error, "worker didn't start");
    }
    tx
}

/// One job: the start when needed, then the generation.
fn run(engines: &dyn Engines, job: &Job, actor: &mpsc::Sender<Msg>) -> Msg {
    let began = Instant::now();
    let ms = || u64::try_from(began.elapsed().as_millis()).unwrap_or(u64::MAX);
    // Only here is the engine asked whether it runs: the actor never
    // waits on an engine's lock.
    if !engines.running(&job.card) {
        let _ = actor.send(Msg::Starting(job.ticket));
        let start_stop = job.stop.until(Instant::now() + START_WAIT);
        let started = engines.start(&job.card, &start_stop, &SEAL);
        let failed = started.as_ref().err().copied();
        let _ = actor.send(Msg::Started {
            ticket: job.ticket,
            result: started,
        });
        if let Some(error) = failed {
            return Msg::Finished {
                ticket: job.ticket,
                result: Err(error),
                ms: ms(),
            };
        }
    }
    match &job.work {
        Work::Start => Msg::Finished {
            ticket: job.ticket,
            result: Ok(None),
            ms: ms(),
        },
        Work::Generate(request) => {
            let generating = Instant::now();
            let result = engines.respond(&job.card, request, &job.stop, &SEAL);
            Msg::Finished {
                ticket: job.ticket,
                result: result.map(Some),
                ms: u64::try_from(generating.elapsed().as_millis()).unwrap_or(u64::MAX),
            }
        }
    }
}
