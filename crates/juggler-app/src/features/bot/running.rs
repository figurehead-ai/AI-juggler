//! AJ-E3804 R3: Stop for a running answer. Each ask the window can stop
//! carries its own id (actions target by id); while it runs, its
//! [`Stop`] is kept here under that id, and `bot_stop` sets it. The
//! model Bot answers through is wrapped in [`Stoppable`], so every
//! generation of the ask (a retry, the grounded route after a general
//! reply) shares the flag: the engine ends the one running (the Apple
//! helper is let go, a local model's request is cancelled), and none
//! starts after it.
//!
//! A stopped ask keeps only its question, marked Stopped: nothing the
//! model wrote is shown or kept as an answer.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::features::ai::engine::{Draft, Request, Stop};
use crate::features::ai::run::{AiEngineStatusInfo, AiFailure, Generated, JobModel};

use super::model::BotModel;

/// The longest an ask is kept here: past every generation's own
/// deadline (each still has its own, [`Stop::until`]).
const KEPT_FOR: Duration = Duration::from_secs(600);

/// The asks running now, by id.
#[derive(Default)]
pub struct Running {
    asks: Mutex<HashMap<String, Stop>>,
}

/// The app's one list.
#[must_use]
pub fn shared() -> &'static Running {
    static RUNNING: OnceLock<Running> = OnceLock::new();
    RUNNING.get_or_init(Running::default)
}

/// One ask while it runs: its stop, taken off the list when it ends.
pub struct Asking<'a> {
    running: &'a Running,
    id: Option<String>,
    stop: Stop,
}

impl Asking<'_> {
    /// The ask's stop.
    #[must_use]
    pub const fn stop(&self) -> &Stop {
        &self.stop
    }
}

impl Drop for Asking<'_> {
    fn drop(&mut self) {
        if let Some(id) = &self.id
            && let Ok(mut asks) = self.running.asks.lock()
        {
            asks.remove(id);
        }
    }
}

impl Running {
    /// Starts an ask: kept under `id` when it has one (an ask with none
    /// can't be stopped from the window, a check's or a test's).
    #[must_use]
    pub fn begin(&self, id: Option<&str>) -> Asking<'_> {
        let stop = Stop::at(Instant::now() + KEPT_FOR);
        let id = id.filter(|id| !id.is_empty()).map(str::to_owned);
        if let (Some(id), Ok(mut asks)) = (&id, self.asks.lock()) {
            asks.insert(id.clone(), stop.clone());
        }
        Asking {
            running: self,
            id,
            stop,
        }
    }

    /// Stops the ask `id`: whether it was running.
    pub fn stop(&self, id: &str) -> bool {
        let Ok(asks) = self.asks.lock() else {
            return false;
        };
        asks.get(id).map(Stop::stop).is_some()
    }
}

/// A model whose every generation also ends on the ask's stop; once it
/// is stopped, none starts.
pub struct Stoppable<'a, M: ?Sized> {
    /// The model.
    pub inner: &'a M,
    /// The ask's stop.
    pub stop: &'a Stop,
}

impl<M: ?Sized> Stoppable<'_, M> {
    /// The generation's own deadline, with the ask's flag.
    fn both(&self, stop: &Stop) -> Result<Stop, AiFailure> {
        if self.stop.stopped() {
            // Never reaches the engine; the ask reads its own flag and
            // says Stopped, never this failure.
            return Err(AiFailure::TimedOut);
        }
        Ok(self.stop.until(stop.deadline()))
    }
}

impl BotModel for Stoppable<'_, dyn BotModel + '_> {
    fn status(&self) -> AiEngineStatusInfo {
        self.inner.status()
    }

    fn generate(&self, request: &Request, stop: &Stop) -> Result<Generated, AiFailure> {
        let both = self.both(stop)?;
        self.inner.generate(request, &both)
    }

    fn generate_in(
        &self,
        request: &Request,
        stop: &Stop,
        lane: Option<crate::features::ai::broker::Lane>,
    ) -> Result<Generated, AiFailure> {
        let both = self.both(stop)?;
        self.inner.generate_in(request, &both, lane)
    }

    fn tool_protocol(&self) -> crate::features::ai::engine::ToolProtocol {
        self.inner.tool_protocol()
    }

    fn runs_steps(&self) -> bool {
        self.inner.runs_steps()
    }
}

impl JobModel for Stoppable<'_, dyn JobModel + '_> {
    fn generate(&self, request: &Request, stop: &Stop) -> Result<Draft, AiFailure> {
        let both = self.both(stop)?;
        self.inner.generate(request, &both)
    }
}

#[cfg(test)]
#[path = "running_tests.rs"]
mod ask_tests;

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

    use super::*;

    #[test]
    fn an_ask_is_stopped_by_its_own_id_and_leaves_the_list_when_it_ends() {
        let running = Running::default();
        let one = running.begin(Some("ask-1"));
        let two = running.begin(Some("ask-2"));
        assert!(running.stop("ask-1"));
        assert!(one.stop().stopped(), "the one named");
        assert!(!two.stop().stopped(), "never another ask");
        assert!(!running.stop("ask-3"), "an id not running");
        drop(one);
        assert!(!running.stop("ask-1"), "gone once it ended");
        let none = running.begin(None);
        assert!(!none.stop().stopped());
        assert!(!running.stop(""), "an ask with no id can't be named");
    }

    #[test]
    fn a_stopped_ask_starts_no_generation_and_each_keeps_its_deadline() {
        let running = Running::default();
        let asking = running.begin(Some("ask"));
        let wrapped = Stoppable {
            inner: &(),
            stop: asking.stop(),
        };
        let soon = Instant::now() + Duration::from_secs(3);
        let both = wrapped.both(&Stop::at(soon)).unwrap();
        assert_eq!(both.deadline(), soon, "the generation's own deadline");
        running.stop("ask");
        assert!(both.stopped(), "the flag is the ask's");
        assert!(wrapped.both(&Stop::at(soon)).is_err(), "none after a stop");
    }
}
