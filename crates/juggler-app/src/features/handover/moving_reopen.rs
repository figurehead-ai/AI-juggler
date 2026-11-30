//! AJ-E2326 R2: a refused or undone move leaves the conversation where it
//! was, open. Before, a refused move started the source profile again but
//! didn't reopen the conversation, so it read as not live there, and the
//! very panel the person retried from offered "Continue in AI Juggler" (a
//! terminal session on the source account) in place of the move.
//!
//! The source profile is started again (when the move had quit it) and
//! the conversation is opened in it by the link the move sends the target
//! (the tool's own resume link, to the profile's own process); then the
//! conversation's own evidence that it opened there is waited for
//! (AJ-E2322's check: its session in the profile's tree, or the app adding
//! to its history), capped, woken by file events.

use std::path::PathBuf;
use std::sync::Arc;

use juggler_adapter::moving::{InPlaceMove, MoveRequest};

use super::quit::Writing;
use super::{KnownPlace, MoveSystem, open_in, timeline};
use crate::state::AppState;

/// 0.5.4 H25: how the reopen went. Only a link that went to the App
/// was expected to show it there; the PL1 walk's Undo, after Not now to
/// its link's sheet, sent none and still said AI Juggler "couldn't see it
/// open".
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Reopened {
    /// Seen open there: what showed it, in words.
    Seen(String),
    /// Its link went to the App, but it didn't show open within the cap.
    NotSeen,
    /// No link was sent: AI Juggler may not send links to apps yet (Not
    /// now to the link's sheet).
    NotSent,
    /// It couldn't be opened there: why (the App didn't start, the send
    /// failed).
    Failed(String),
    /// The tool has no link to open it by.
    NoLink,
}

impl Reopened {
    /// What showed it open, when it was seen.
    pub(super) fn seen(&self) -> Option<&str> {
        match self {
            Self::Seen(evidence) => Some(evidence),
            _ => None,
        }
    }

    /// The journal's line for it: `seen` (the evidence, or null) and how
    /// it went.
    pub(super) fn line(&self) -> serde_json::Value {
        let how = match self {
            Self::Seen(_) => "seen",
            Self::NotSeen => "not_seen",
            Self::NotSent => "not_sent",
            Self::Failed(_) => "failed",
            Self::NoLink => "no_link",
        };
        serde_json::json!({ "seen": self.seen(), "how": how })
    }
}

/// Opens `request`'s conversation again in the source profile `(id,
/// place)` and waits for it to show open there: what came of it.
pub(super) fn reopen_where_it_was(
    state: &Arc<AppState>,
    (id, place): (&str, &KnownPlace),
    request: &MoveRequest,
    mover: &dyn InPlaceMove,
    system: &dyn MoveSystem,
) -> Reopened {
    let Some(link) = mover.resume_link(&request.conversation) else {
        return Reopened::NoLink;
    };
    let pid = match open_in(state, (id, place), &link, request, (system, &mut || {})) {
        Ok(pid) => pid,
        Err(why) if why == super::prompts::LINKS_WAIT => return Reopened::NotSent,
        Err(why) => {
            tracing::warn!(target: "juggler::move", "the conversation wasn't opened again where it was: {why}");
            return Reopened::Failed(why);
        }
    };
    let source = Writing {
        mover,
        dirs: vec![request.source.tool_dir.clone()],
        conversations: vec![request.conversation.clone()],
    };
    let folders: Vec<PathBuf> = std::iter::once(request.source.tool_dir.clone())
        .chain(request.source.host_dir.clone())
        .collect();
    let seen = system.wait_open(&folders, timeline::OPEN_CAP, &mut || {
        timeline::seen_open(state, (pid, place), &source, None, system)
    });
    seen.map_or_else(
        || {
            tracing::info!(target: "juggler::move", "the conversation was sent to the source again but not seen open there");
            Reopened::NotSeen
        },
        Reopened::Seen,
    )
}
