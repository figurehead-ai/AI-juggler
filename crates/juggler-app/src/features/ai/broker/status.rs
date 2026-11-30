//! ADR-0041 §7: what runs and what waits, for the window, and the
//! broker's log events. The snapshot is published by the actor after
//! every change, behind its own short lock, so the window's polls never
//! queue behind the actor. Lanes are never shown: the window's words
//! name jobs and pause reasons.
//!
//! **The log** (stream `broker`, ADR-0037 §6's no-text rule): `broker.ran`
//! (job, lane, engine, waited ms, ran ms, outcome code) and `broker.left`
//! (job, lane, why: `cancelled` or `deadline`, waited ms), codes and
//! numbers only. They carry the measured waits D-163's proof asks for.

use serde::{Deserialize, Serialize};

use super::Lane;
use super::pause::PauseWhy;
use crate::features::ai::dto::AiJob;
use crate::features::ai::engine::Started;
use crate::features::ai::models::Engine as ModelEngine;
use crate::features::ai::run::AiFailure;

/// The request on the model now.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunView {
    /// Its job.
    pub job: AiJob,
    /// Its run, when it has one.
    pub owner: Option<String>,
    /// Its lane.
    pub lane: Lane,
    /// The model it runs on.
    pub model: Option<String>,
    /// Its engine is starting (the helper's hello, the model's load).
    pub starting: bool,
    /// When it was handed to the engine, epoch ms.
    pub started_ms: i64,
    /// How long it waited first.
    pub waited_ms: u64,
}

/// A request waiting.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitView {
    /// Its job.
    pub job: AiJob,
    /// Its run, when it has one.
    pub owner: Option<String>,
    /// Its lane.
    pub lane: Lane,
    /// The model it would run on now.
    pub model: Option<String>,
    /// When it was submitted, epoch ms.
    pub since_ms: i64,
}

/// What runs and what waits now.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrokerStatus {
    /// The request on the model, if any.
    pub running: Option<RunView>,
    /// What waits, at most 20, in pick order.
    pub waiting: Vec<WaitView>,
    /// How many wait in all.
    pub waiting_total: u32,
    /// How many wait in each lane, 1 to 4 (idle and the maintenance's
    /// busy read them).
    pub waiting_by_lane: [u32; 4],
    /// Lanes with waiters that are paused now, and why.
    pub paused: Vec<(Lane, PauseWhy)>,
    /// The models loaded now.
    pub warm: Vec<String>,
}

/// A change to the status (the window reads the status then).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrokerEvent {
    /// Something ran, waited, left or paused.
    Changed,
}

/// The broker as the window reads it (`ai_broker_status`, ADR-0041 §7):
/// what runs and what waits by job, and why background work waits. Never
/// a lane, an engine's or a model's internal name: the window's words
/// name jobs and reasons.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct AiBrokerInfo {
    /// The job on the model now.
    pub running: Option<AiBrokerRunInfo>,
    /// What waits, at most 20, in the order it will run.
    pub waiting: Vec<AiBrokerWaitInfo>,
    /// How many wait in all.
    pub waiting_total: u32,
    /// Why background work waits now, when it does.
    pub paused: Vec<PauseWhy>,
}

/// The job on the model.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct AiBrokerRunInfo {
    /// Its job.
    pub job: AiJob,
    /// Its model is starting first.
    pub starting: bool,
    /// When it began, epoch ms.
    #[ts(type = "number")]
    pub since_ms: i64,
}

/// A job waiting.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct AiBrokerWaitInfo {
    /// Its job.
    pub job: AiJob,
    /// Since when, epoch ms.
    #[ts(type = "number")]
    pub since_ms: i64,
}

impl From<&BrokerStatus> for AiBrokerInfo {
    fn from(status: &BrokerStatus) -> Self {
        let mut paused: Vec<PauseWhy> = Vec::new();
        for (_, why) in &status.paused {
            if !paused.contains(why) {
                paused.push(*why);
            }
        }
        Self {
            running: status.running.as_ref().map(|run| AiBrokerRunInfo {
                job: run.job,
                starting: run.starting,
                since_ms: run.started_ms,
            }),
            waiting: status
                .waiting
                .iter()
                .map(|wait| AiBrokerWaitInfo {
                    job: wait.job,
                    since_ms: wait.since_ms,
                })
                .collect(),
            waiting_total: status.waiting_total,
            paused,
        }
    }
}

/// The engines' run state, as `ai_engine_status` reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunNow {
    /// A start is under way.
    pub starting: bool,
    /// A generation runs.
    pub answering: bool,
    /// The last generation or start failed: why (until the next succeeds).
    pub failure: Option<AiFailure>,
    /// What the last start said.
    pub started: Option<Started>,
    /// When it last started, epoch ms.
    pub started_ms: Option<i64>,
    /// When it last answered, epoch ms.
    pub answered_ms: Option<i64>,
}

/// The AI log's streams the broker writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogStream {
    /// Engine events (`engine_started`, `engine_failed`, `answer_stopped`).
    Chat,
    /// The broker's own (`broker.ran`, `broker.left`).
    Broker,
}

/// `broker.ran`'s payload: codes and numbers only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Ran {
    /// The job.
    pub job: AiJob,
    /// The lane, 1 to 4.
    pub lane: u8,
    /// The engine's code (`apple_builtin`, `gguf_local`), or empty.
    pub engine: &'static str,
    /// How long it waited.
    pub waited_ms: u64,
    /// How long it ran (the start included).
    pub ran_ms: u64,
    /// `ok`, `started`, `stopped`, or the failure's code.
    pub outcome: &'static str,
}

/// `broker.left`'s payload: codes and numbers only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Left {
    /// The job.
    pub job: AiJob,
    /// The lane, 1 to 4.
    pub lane: u8,
    /// `cancelled` or `deadline`.
    pub why: &'static str,
    /// How long it waited.
    pub waited_ms: u64,
}

/// `broker.ran`'s payload as JSON.
#[must_use]
pub fn ran(
    job: AiJob,
    lane: Lane,
    engine: Option<ModelEngine>,
    waited_ms: u64,
    ran_ms: u64,
    outcome: &'static str,
) -> serde_json::Value {
    serde_json::to_value(Ran {
        job,
        lane: lane.number(),
        engine: engine.map_or("", ModelEngine::name),
        waited_ms,
        ran_ms,
        outcome,
    })
    .unwrap_or_default()
}

/// `broker.left`'s payload as JSON.
#[must_use]
pub fn left(job: AiJob, lane: Lane, why: &'static str, waited_ms: u64) -> serde_json::Value {
    serde_json::to_value(Left {
        job,
        lane: lane.number(),
        why,
        waited_ms,
    })
    .unwrap_or_default()
}
