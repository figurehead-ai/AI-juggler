//! One scheduler for everything time-based (ADR-0039, D-151; AJ-E2027):
//! durable, typed, visible triggers. Sub-minute observation loops stay
//! ticks (`ticks.rs`); anything due at a wall-clock time, every minute or
//! longer with a missed run that matters, kept across a restart or seen
//! by the user is a schedule here.
//!
//! - **The trigger maths** ([`trigger`]): pure; next due, missed runs,
//!   DST, windows, jitter, in the user's local time zone (`jiff`, read
//!   fresh by [`zone`]).
//! - **Handlers** ([`registry`]): only registered, typed handlers run; a
//!   schedule names one and carries data, never code. Agent text never
//!   makes or edits one.
//! - **The table** ([`store`]): V57's `schedules`, every change checked
//!   against its handler and logged on the `schedule` stream.
//! - **At run time** ([`service`]): one thread, run controls, missed runs
//!   by policy, recompute on launch, wake and a clock or zone change.
//! - **Idle** ([`idle`]): defined once, for `WhenIdle` work.
//!
//! Nothing runs outside the running app (§9): no launchd item, no
//! background task, no wake timer. What fell due while AI Juggler was
//! closed runs under its missed-run policy on the next launch.

pub mod commands;
pub mod idle;
pub mod registry;
pub mod remind_draft;
pub mod reminder;
pub mod service;
pub mod store;
pub mod trigger;
pub mod upkeep;
pub mod zone;

use std::sync::Arc;

pub use service::Scheduler;

use crate::state::AppState;

/// Every handler this build registers (ADR-0019: each module's own).
#[must_use]
pub fn handlers() -> registry::Registry {
    let mut registry = registry::Registry::default();
    let _ = registry.register(Arc::new(reminder::Reminder));
    let _ = registry.register(crate::features::watches::durable::handler());
    // ADR-0040 §6.3 (AJ-E3836): Bot's background jobs, one slice a run.
    let _ = registry.register(Arc::new(crate::features::bot::background::BotJob));
    // ADR-0042 §2.4: Bot reports' times of day.
    crate::features::reports::slots::register(&mut registry);
    upkeep::register(&mut registry);
    registry
}

/// A transient schedule came due (in memory only, [`Scheduler::set_transient`]):
/// its owner's call.
pub fn transient(state: &Arc<AppState>, key: &'static str) {
    if key == crate::features::digest::runtime::TRANSIENT {
        crate::features::digest::runtime::due_now(state);
    } else if key == crate::features::ai::world::maintain::SYNC {
        crate::features::ai::world::maintain::sync_soon(state);
    }
}

/// Starts the scheduler (once, at launch): the app's own schedules kept
/// in step, then the thread.
pub fn start(state: &Arc<AppState>) {
    let registry = handlers();
    upkeep::ensure_all(state, &registry);
    crate::features::reports::slots::ensure_from_prefs(state, &registry);
    service::start(state, registry);
    // 0.5.7 (D-184): Bot's world model gets the user's records soon after
    // launch, not an idle hour later.
    let first = crate::features::ai::world::maintain::FIRST_AFTER.as_millis();
    state.schedules.set_transient(
        crate::features::ai::world::maintain::SYNC,
        Some(crate::commands::now_millis() + i64::try_from(first).unwrap_or(i64::MAX)),
    );
}
