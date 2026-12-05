//! 0.5.5 J25: why a session's processes were left behind, from facts the
//! graph already holds (its stop at a usage limit, how it ended, their
//! parent), so the user can decide: keep them for work that will go on,
//! or clean them up. The graph ([`super::model`]) sets it on each session
//! that left any, and keeps a paused session's out of what to clean up.

use std::collections::HashSet;

use super::model::{Inputs, ProcNode, SessionNode};

/// 0.5.5 J25: why a session's processes were left behind, from facts
/// already known (its last stop, how it ended, their parent), so the user
/// can decide: keep them for work that will go on, or clean them up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LeftWhy {
    /// Its account ran out of usage mid-task; the work can go on after
    /// the reset (keep them).
    Paused,
    /// The user stopped the session; these weren't stopped with it.
    StoppedByYou,
    /// The session crashed or ended on an error.
    Crashed,
    /// Their parent is gone and nothing says the session finished:
    /// nothing will use them.
    Orphaned,
    /// The session finished (or their parent still runs); these weren't
    /// stopped.
    Ended,
}

impl LeftWhy {
    /// The stable word the UI reads.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Paused => "paused",
            Self::StoppedByYou => "stopped",
            Self::Crashed => "crashed",
            Self::Orphaned => "orphaned",
            Self::Ended => "ended",
        }
    }
}

/// What is known of how a session stopped (0.5.5 J25): its pause at a
/// usage limit, and how AI Juggler's own session ended (another app's
/// reader sees it close, never how).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionEnd {
    /// Paused at a usage limit, not carried on since.
    pub paused: Option<crate::features::sessions::paused::PausedInfo>,
    /// How its process ended (AI Juggler's own sessions only).
    pub how: Option<juggler_core::model::Ending>,
}

/// 0.5.5 J25: why what `session` left behind still runs, when it left
/// any, from what is known, first that applies: paused at its usage limit
/// (the work goes on after the reset); stopped by the user; crashed or
/// ended on an error; finished (how AI Juggler's own session ended);
/// then their parent: gone (macOS gives an orphan to launchd, pid 1),
/// nothing will use them; still running, the session ended without them.
#[must_use]
pub fn left_why(
    session: &SessionNode,
    end: Option<&SessionEnd>,
    inputs: &Inputs,
) -> Option<LeftWhy> {
    use juggler_core::model::Ending;
    let left: Vec<&ProcNode> = session
        .processes
        .iter()
        .filter(|node| node.state.to_clean() && !node.role.ours_internal())
        .collect();
    if left.is_empty() || session.is_shared() {
        return None;
    }
    if end.is_some_and(|end| end.paused.is_some()) {
        return Some(LeftWhy::Paused);
    }
    match end.and_then(|end| end.how) {
        Some(Ending::StoppedByYou) => return Some(LeftWhy::StoppedByYou),
        Some(Ending::Crashed | Ending::Error) => return Some(LeftWhy::Crashed),
        Some(Ending::Finished | Ending::Switched | Ending::WithApp) => return Some(LeftWhy::Ended),
        None => {}
    }
    let held: HashSet<u32> = left.iter().map(|node| node.pid).collect();
    let parent_gone = left
        .iter()
        .filter_map(|node| {
            // Its parent now (the table's), else as first seen.
            let parent = inputs
                .live
                .get(&node.pid)
                .and_then(|live| live.parent_pid)
                .or(node.parent_pid);
            match parent {
                Some(parent) if held.contains(&parent) => None,
                Some(parent) => Some(parent <= 1),
                None => Some(true),
            }
        })
        .all(|gone| gone);
    Some(if parent_gone {
        LeftWhy::Orphaned
    } else {
        LeftWhy::Ended
    })
}
