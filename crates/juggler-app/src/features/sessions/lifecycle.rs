//! The lifecycle forwarder: what the supervisor says of each session it
//! runs (started, exited, a helper left behind) becomes the session's
//! stored status, with what follows from it: AJ-E405's exit
//! classification (a rate-limit signature is
//! [`SessionStatus::QuotaBlocked`](juggler_core::model::SessionStatus),
//! not a crash), AJ-E410's snapshot of what it left running, AJ-E1510's
//! notification and AJ-E1509's restart.
//!
//! One thread reads the events for as long as AI Juggler runs. A quiet
//! spell never ends it: it ended after its first quiet half-second until
//! 0.1.8 (2026-10-26 lab), and every exit after that went unrecorded.

use std::sync::Arc;
use std::time::Duration;

use juggler_supervisor::{ExitKind, LifecycleEvent};

use crate::state::AppState;

/// How long one wait for an event lasts before it waits again.
const WAIT: Duration = Duration::from_millis(500);

/// Starts the forwarder: every lifecycle event goes through [`forward`],
/// for as long as the app runs.
pub fn spawn_forwarder(state: Arc<AppState>) {
    // None is a quiet spell, not an end: wait again. An event whose
    // handling panics is that event's loss only (`ticks::once`).
    crate::ticks::every_from_now("lifecycle", Duration::ZERO, move || {
        if let Some(event) = state.supervisor.recv_timeout(WAIT) {
            forward(&state, event);
        }
    });
}

/// One lifecycle event, stored with everything that follows from it.
pub fn forward(state: &Arc<AppState>, event: LifecycleEvent) {
    // F-rc3g-4: an ended process holds nothing open, before its ending is stored.
    crate::features::conversations::after_exit(state, &event);
    // AJ-E1607: an ended session (a crash too) lets go of its session host.
    super::hosts::release_at_exit(state, &event);
    // 0.4.1 (the rc27 P1 walk): a switch's stop is the switch's, not the
    // user's ("Stopped by you" on the original). Taken once, at its exit.
    let by_switch =
        matches!(event, LifecycleEvent::Exited { .. }) && state.take_switch_stop(event.session());
    // F-rc3f-3: nor is the stop of a start without a terminal that failed.
    let by_failed_start = matches!(event, LifecycleEvent::Exited { .. })
        && !by_switch
        && state.take_failed_start(event.session());
    let stopped_by_user =
        by_switch || by_failed_start || state.supervisor.was_stopped(event.session());
    // AJ-E2405: a helper left behind shows in the Processes view at once,
    // and the user hears of it once per session.
    if let LifecycleEvent::HelperOrphaned { session, pid } = &event {
        crate::features::processes::helper_orphaned(state, session, *pid);
    }
    // AJ-E405: classify non-zero exits against the captured
    // output tail BEFORE the status mapping runs — a rate-limit
    // signature is QuotaBlocked (immediate), not a crash.
    let quota_session = event.session().clone();
    let quota_blocked = match &event {
        LifecycleEvent::Exited { kind, session, .. } => {
            if stopped_by_user || kind.is_success() {
                None
            } else if let ExitKind::Code(code) = kind {
                let tail = state
                    .supervisor
                    .output_tail(session, 4096)
                    .unwrap_or_default();
                state
                    .heuristics
                    .classify_exit(*code, &tail, crate::commands::now_millis(), None)
            } else {
                None
            }
        }
        LifecycleEvent::Started { .. } | LifecycleEvent::HelperOrphaned { .. } => None,
    };
    // 0.3: a session marked open at its limit that now ends (the user
    // quit the tool) ended at its limit, whatever its exit code; a Stop
    // from AI Juggler is still a stop.
    let quota_blocked = match &event {
        LifecycleEvent::Exited { session, .. } => {
            let held = super::limits::at_exit(state, session);
            quota_blocked.or_else(|| {
                held.filter(|_| !stopped_by_user).map(|reason| {
                    juggler_supervisor::AttentionTransition {
                        status: juggler_core::model::SessionStatus::QuotaBlocked,
                        reason,
                    }
                })
            })
        }
        _ => quota_blocked,
    };
    // AJ-E1509: how it ended, for the restarter (after the status
    // is stored, with storage free again).
    let ending = match &event {
        LifecycleEvent::Exited { kind, session, pid } => {
            // AJ-E410: freeze the pre-exit descendant rows into the
            // orphan tracker + journal the durable allow-list BEFORE
            // the status mapping consumes the event.
            crate::features::processes::tick::record_exit_snapshot(state, session, *pid, kind);
            let tail = if kind.is_success() {
                String::new()
            } else {
                state
                    .supervisor
                    .output_tail(session, 4096)
                    .unwrap_or_default()
            };
            Some(super::restart::Ending::of(
                kind,
                stopped_by_user,
                quota_blocked.is_some(),
                &tail,
            ))
        }
        _ => None,
    };
    let mut now = None;
    if let Ok(storage) = state.storage.lock() {
        use crate::features::sessions::attention::Stop;
        now = crate::features::sessions::attention::apply_lifecycle_event_as(
            &storage,
            event,
            if by_switch {
                Stop::BySwitch
            } else if by_failed_start {
                Stop::FailedStart
            } else if stopped_by_user {
                Stop::ByYou
            } else {
                Stop::None
            },
            quota_blocked.as_ref().map(|transition| &transition.reason),
        );
        // A quota exit ends the process — forget debounce.
        if quota_blocked.is_some() {
            state.heuristics.forget(&quota_session);
        }
    }
    // AJ-E1510: finished or at its limit, as a notification when
    // asked for.
    if let Some(record) = now {
        crate::features::notifications::session_status(
            state,
            record.id.as_str(),
            record.status.as_str(),
        );
    }
    if let Some(ending) = ending {
        // AJ-E3704 G7: the files its turns changed, set on its ending once,
        // off this thread.
        super::ended::count_edits_later_for(state, &quota_session);
        // rc20: an ask its hooks (or the overdue first report) opened ends
        // with its process, and the UI hears of it.
        state.runtime.process_ended(quota_session.as_str());
        state.runtime.notify(quota_session.as_str(), true);
        super::restart::after_exit(state, &quota_session, ending);
    }
}
