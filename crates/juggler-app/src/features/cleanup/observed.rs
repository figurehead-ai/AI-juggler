//! Automatic cleanup for every session alike: Tier 1 tidies what a closed
//! session in the user's own Desktop or CLI app left running, as it tidies a
//! ledger session's (ADR-0010's tiers, D-41b's identity check).
//!
//! Only when every one of these holds:
//!
//! - the session's Account turned on automatic cleanup (Tier 1); Tier 2
//!   never applies here: how such a session ended can't be read, so a crash
//!   is never known;
//! - the session closed between turns (the live look saw it idle, or done
//!   and waiting for review, just before it closed). A close during a turn
//!   is listed only, with its reason ([`MID_TURN_WORDS`]);
//! - the same gates as the ledger's: the global pause and the crash hold
//!   (checked by the sweep before this), a session paused at its usage
//!   limit, a heavy process, the user's Keep;
//! - the same rule: [`juggler_supervisor::tree::evaluate_tier`] (a dev
//!   server or a watcher, never a root);
//! - its grace passed since the session's last sighting or its close;
//! - the full identity check (pid, start time, program, boot; never an
//!   app, a bundle's process, AI Juggler or its hooks; its session's own
//!   process ended) before the notice and again at the time of the stop;
//! - the same notice as the ledger's automatic stop after a crash: a
//!   notice, then 30 s, then Undo or Keep.
//!
//! Then [`crate::features::processes::stop::execute_as`], audited as
//! `auto:tier-1`.

use std::collections::HashSet;
use std::sync::Arc;

use crate::features::processes::model::{LeftWhy, Origin, ProcState, SessionNode, StopPath};
use crate::features::processes::stop;
use crate::state::AppState;

/// Why a leftover of a session that closed during a turn is listed, not
/// tidied (the dry run's reason on its row).
pub const MID_TURN_WORDS: &str = "AI Juggler saw this session close during a turn and can't tell how it ended, so it lists these for you instead of tidying them.";

/// What [`tidy`] decides for one session, before any process.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SessionFacts {
    /// Its Account, when it can be read.
    pub account: Option<String>,
    /// `Some(true)` when it closed between turns (Tier 1's premise);
    /// `None` when it closed during a turn or no close was seen (listed
    /// only). Never `Some(false)`: a crash can't be read.
    pub root_exit_clean: Option<bool>,
    /// When it ended: the later of its close and its last sighting.
    pub ended_ms: Option<i64>,
}

/// A closed session in the user's own apps whose leftovers a rule may
/// look at: never one paused at its usage limit (its processes are kept
/// for its work, the user's choice alone).
pub(crate) fn may_tidy(session: &SessionNode) -> bool {
    session.origin == Origin::Theirs
        && !session.alive
        && !session.is_shared()
        && session.likely.is_none()
        && session.paused.is_none()
        && session.left != Some(LeftWhy::Paused)
}

/// The facts of one session [`tidy`] decides on.
pub(crate) fn session_facts(state: &AppState, session: &SessionNode) -> SessionFacts {
    let account = session.account_id.clone().or_else(|| {
        let wanted = HashSet::from([(session.tool.clone(), session.session_id.clone())]);
        state
            .conversations
            .files_of(&wanted)
            .into_values()
            .next()
            .map(|(account, _)| account)
    });
    let close = state.processes.close_of(&session.tool, &session.session_id);
    let last_seen = state
        .processes
        .session_last_seen(&session.tool, &session.session_id);
    SessionFacts {
        account,
        root_exit_clean: close.and_then(|(between_turns, _)| between_turns.then_some(true)),
        ended_ms: close.map(|(_, at)| at).max(last_seen),
    }
}

/// Tier 1 over the leftovers of closed sessions in the user's own apps
/// (see the module's rules). `hog_pids`: the processes the hog rules flag
/// (never a rule's). `now`: the sweep's clock.
pub fn tidy<S: std::hash::BuildHasher>(
    state: &Arc<AppState>,
    now: i64,
    hog_pids: &HashSet<u32, S>,
) {
    let graph = state.processes.graph();
    for session in graph
        .apps
        .iter()
        .flat_map(|app| app.sessions.iter())
        .filter(|session| may_tidy(session))
    {
        let facts = session_facts(state, session);
        let Some(ended_ms) = facts.ended_ms else {
            continue;
        };
        if now - ended_ms < juggler_supervisor::AUTO_CLEANUP_GRACE_MS {
            continue;
        }
        let settings = super::sweep::account_tier_settings(state, facts.account.as_deref());
        let key = facts.account.as_deref().map_or_else(
            || session.session_id.clone(),
            |account| crate::features::sessions::seen::source_key(account, &session.session_id),
        );
        for node in &session.processes {
            if node.origin != Origin::Theirs
                || node.state != ProcState::LeftBehind
                || node.stop != StopPath::Observed
                || node.heavy
                || hog_pids.contains(&node.pid)
                || state.processes.is_kept(node.pid, node.start_time)
            {
                continue;
            }
            let candidate = juggler_supervisor::tree::TierCandidate {
                pid: node.pid,
                role_guess: node.role.cleanup_word().to_owned(),
                is_root: false,
                state: "orphaned".to_owned(),
                escaped_group: false,
                group_is_sessions: false,
                root_exit_clean: facts.root_exit_clean,
                machine_local: true,
                tier1_opt_in: settings.tier1_opt_in,
                tier2_opt_in: false,
            };
            if juggler_supervisor::tree::evaluate_tier(&candidate)
                != juggler_supervisor::tree::TierVerdict::Signal(1)
            {
                continue;
            }
            // The identity check before the notice: never one for a
            // process that would be refused.
            let start = Some(node.start_time);
            if stop::check(node.pid, &stop::facts_now(state, node.pid, start)).is_err() {
                continue;
            }
            match super::sweep::notice_window(state, node.pid, &key, &node.name, now) {
                super::sweep::NoticeWindow::Open | super::sweep::NoticeWindow::Kept => continue,
                super::sweep::NoticeWindow::Elapsed => (),
            }
            // The full check again at the time of the stop, then the audit
            // intent, then the ladder (`execute_as`).
            let flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let _ = stop::execute_as(
                state,
                state.audit.as_ref(),
                juggler_core::storage::ACTOR_AUTO_TIER1,
                node.pid,
                start,
                &flag,
            );
        }
    }
}

#[cfg(test)]
#[path = "observed_tests.rs"]
mod tests;
