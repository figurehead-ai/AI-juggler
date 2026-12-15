//! AJ-E3804 R3 through Bot's ask: Stop by the ask's id ends its running
//! generation, starts no other (a retry, the grounded route), and keeps
//! only the question, marked Stopped; an ask nobody stops answers as
//! before and leaves the list.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::features::ai::engine::{Draft, Finish, Request, Stop, Usage};
use crate::features::ai::run::{AiEngineStatusInfo, AiFailure, Generated};
use crate::features::bot::commands::{bot_ask_until, bot_page_impl, bot_stop_impl};
use crate::features::bot::dto::{BotAskInput, BotOutcome, BotTurnInfo};
use crate::features::bot::fake::{Fake, default_rule};
use crate::features::bot::model::BotModel;
use crate::features::bot::tests::{seed_session, state};
use crate::state::AppState;

/// A model that writes its first draft only after `wait` (an engine
/// busy answering) and ends early when its stop is set, as the engines do.
struct Slow {
    wait: Duration,
    calls: Cell<u32>,
    stops_seen: Cell<u32>,
    /// Set once a generation is running (the engine is busy).
    busy: Arc<AtomicBool>,
    fake: Fake,
}

impl Slow {
    fn new(wait: Duration) -> Self {
        Self {
            wait,
            calls: Cell::new(0),
            stops_seen: Cell::new(0),
            busy: Arc::new(AtomicBool::new(false)),
            fake: Fake::with(Box::new(default_rule)),
        }
    }
}

impl BotModel for Slow {
    fn status(&self) -> AiEngineStatusInfo {
        self.fake.status()
    }

    fn generate(&self, request: &Request, stop: &Stop) -> Result<Generated, AiFailure> {
        self.calls.set(self.calls.get() + 1);
        self.busy.store(true, Ordering::Release);
        let until = Instant::now() + self.wait;
        while Instant::now() < until {
            if stop.stopped() {
                self.stops_seen.set(self.stops_seen.get() + 1);
                return Err(AiFailure::TimedOut);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let text = default_rule(request)?;
        Ok(Generated {
            draft: Draft {
                text,
                finish: Finish::Stop,
                usage: Usage::default(),
                calls: Vec::new(),
            },
            model_name: "Apple's on-device model".to_owned(),
            version: None,
            context_tokens: 4096,
            ms: 1,
        })
    }
}

fn input(question: &str) -> BotAskInput {
    BotAskInput {
        question: question.into(),
        scope: None,
        again: None,
        refs: Vec::new(),
        here: None,
        setup: None,
    }
}

/// Presses Stop for `ask` once its model is answering (as the window
/// does, by the id it sent with the ask).
fn press_stop(ask: &'static str, busy: &Arc<AtomicBool>) -> std::thread::JoinHandle<bool> {
    let busy = Arc::clone(busy);
    std::thread::spawn(move || {
        let until = Instant::now() + Duration::from_secs(20);
        while Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
            if busy.load(Ordering::Acquire) && bot_stop_impl(ask) {
                return true;
            }
        }
        false
    })
}

fn stopped_as_kept(state: &Arc<AppState>, turn: &BotTurnInfo) {
    assert_eq!(turn.outcome, BotOutcome::Stopped);
    assert!(turn.written.is_none() && turn.general.is_none());
    assert!(turn.rows.is_empty(), "no records stand as its answer");
    let kept = bot_page_impl(state, &crate::paging::PageRequest::first(5)).unwrap();
    let newest = &kept.turns.items[0];
    assert_eq!(newest.id, turn.id);
    assert_eq!(newest.outcome, BotOutcome::Stopped, "read back as Stopped");
    assert!(newest.written.is_none() && newest.general.is_none());
    assert!(newest.rows.is_empty() && newest.details.is_none());
}

#[test]
fn stop_ends_a_general_answer_and_keeps_only_the_question() {
    let (_dir, state) = state();
    let slow = Slow::new(Duration::from_secs(10));
    let pressed = press_stop("ask-general", &slow.busy);
    let began = Instant::now();
    let turn = bot_ask_until(&state, &input("what is 3+5"), &slow, Some("ask-general")).unwrap();
    assert!(pressed.join().unwrap(), "the ask was running under its id");
    assert!(
        began.elapsed() < Duration::from_secs(9),
        "ended at the stop, not after the 10 s draft"
    );
    assert_eq!(slow.stops_seen.get(), 1, "the generation saw the stop");
    assert_eq!(slow.calls.get(), 1, "none started after it");
    assert_eq!(turn.question, "what is 3+5");
    stopped_as_kept(&state, &turn);
    assert!(!bot_stop_impl("ask-general"), "off the list once it ended");
}

#[test]
fn stop_ends_a_grounded_answer_before_any_retry() {
    let (dir, state) = state();
    seed_session(&state, dir.path(), "s-web", "web", "main");
    let slow = Slow::new(Duration::from_secs(10));
    let pressed = press_stop("ask-grounded", &slow.busy);
    let turn = bot_ask_until(
        &state,
        &input("what is web doing?"),
        &slow,
        Some("ask-grounded"),
    )
    .unwrap();
    assert!(pressed.join().unwrap());
    assert_eq!(slow.calls.get(), 1, "no retry once stopped");
    stopped_as_kept(&state, &turn);
}

#[test]
fn an_ask_nobody_stops_answers_as_before() {
    let (_dir, state) = state();
    let quick = Slow::new(Duration::from_millis(1));
    let turn = bot_ask_until(&state, &input("what is 3+5"), &quick, Some("ask-quick")).unwrap();
    assert_eq!(turn.outcome, BotOutcome::General);
    assert_eq!(turn.general.as_ref().unwrap().text, "8.");
    assert!(!bot_stop_impl("ask-quick"), "nothing left to stop");
}
