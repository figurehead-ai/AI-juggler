//! The processes a session left running, told once per session, for every
//! session alike: one in the spawn ledger, and one in the user's own
//! Desktop or CLI app whose leftovers its sightings show.
//!
//! Each session is told under one key, the one every list uses for it:
//!
//! - a ledger session: its id;
//! - a conversation with a session record: that record's id (one
//!   conversation, one key, as `conversations::commands::stands_for` reads
//!   it);
//! - any other conversation: its source key (`conversation:<account>:<id>`).
//!
//! A key is told once while its session still leaves processes, and may be
//! told again only after they are gone. A session paused at its usage
//! limit keeps its leftovers for its work: they aren't told (Needs you's
//! line says why they run).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::model::{Graph, Origin, SessionNode};
use crate::state::AppState;

/// What one session key leaves: how many processes to clean up (not
/// counting a paused session's), and whether its session closed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Left {
    /// Processes to clean up.
    pub count: u32,
    /// Its session's own process ended.
    pub closed: bool,
}

/// The processes to clean up a session left (a paused session's kept).
fn left_of(session: &SessionNode) -> u32 {
    session
        .rollup
        .to_clean
        .saturating_sub(session.rollup.paused)
}

/// Every session that leaves processes to clean up, by the key it is told
/// under. A conversation whose Account can't be read is left out (it has
/// no key to tell it by).
#[must_use]
pub fn resolve(state: &AppState, graph: &Graph) -> HashMap<String, Left> {
    let sessions: Vec<&SessionNode> = graph
        .apps
        .iter()
        .flat_map(|app| app.sessions.iter())
        .filter(|session| !session.is_shared() && session.likely.is_none())
        .filter(|session| left_of(session) > 0)
        .collect();
    let mut out: HashMap<String, Left> = HashMap::new();
    if sessions.is_empty() {
        return out;
    }
    let conversations: HashSet<(String, String)> = sessions
        .iter()
        .filter(|session| session.origin == Origin::Theirs && session.account_id.is_none())
        .map(|session| (session.tool.clone(), session.session_id.clone()))
        .collect();
    let files = state.conversations.files_of(&conversations);
    let links: HashMap<(String, String), juggler_core::storage::ConversationLink> =
        if sessions.iter().any(|s| s.origin == Origin::Theirs) {
            state
                .storage
                .lock()
                .ok()
                .and_then(|storage| storage.sessions().conversation_links().ok())
                .unwrap_or_default()
                .into_iter()
                .map(|link| ((link.account.clone(), link.conversation.clone()), link))
                .collect()
        } else {
            HashMap::new()
        };
    for session in sessions {
        let key = match session.origin {
            Origin::Ours => session.session_id.clone(),
            Origin::Theirs => {
                let account = session.account_id.clone().or_else(|| {
                    files
                        .get(&(session.tool.clone(), session.session_id.clone()))
                        .map(|(account, _)| account.clone())
                });
                let Some(account) = account else { continue };
                let link = links.get(&(account.clone(), session.session_id.clone()));
                crate::features::conversations::commands::stands_for(link, None).unwrap_or_else(
                    || crate::features::sessions::seen::source_key(&account, &session.session_id),
                )
            }
        };
        let entry = out.entry(key).or_default();
        entry.count = entry.count.saturating_add(left_of(session));
        entry.closed |= !session.alive;
    }
    out
}

/// Notes this tick's leftovers in `inner` and returns the keys due to be
/// told now: a closed session's key is noted once (and kept while it still
/// leaves processes), and told once its leftovers have settled for
/// [`super::NOTIFY_AFTER_MS`].
fn note(inner: &mut super::Inner, left: &HashMap<String, Left>, now_ms: i64) -> Vec<String> {
    for (key, what) in left {
        if what.closed && inner.left_told.insert(key.clone()) {
            inner.orphaned.entry(key.clone()).or_insert((now_ms, 0));
        }
    }
    // Gone (stopped, kept, or ended): its next leftovers are news again.
    inner
        .left_told
        .retain(|key| left.contains_key(key) || inner.orphaned.contains_key(key));
    let due: Vec<String> = inner
        .orphaned
        .iter()
        .filter(|(_, (at, _))| now_ms - at >= super::NOTIFY_AFTER_MS)
        .map(|(key, _)| key.clone())
        .collect();
    for key in &due {
        inner.orphaned.remove(key);
        inner.left_told.insert(key.clone());
    }
    due
}

/// One tick's leftovers, told: each key due now with processes still to
/// clean up gets one notification. Returns the keys told (tests).
pub fn tell(state: &Arc<AppState>, graph: &Graph, now_ms: i64) -> Vec<(String, u32)> {
    let left = resolve(state, graph);
    let due = {
        let Ok(mut inner) = state.processes.inner.lock() else {
            return Vec::new();
        };
        note(&mut inner, &left, now_ms)
    };
    let mut told = Vec::new();
    for key in due {
        let count = left.get(&key).map_or(0, |what| what.count);
        if count > 0 {
            crate::features::notifications::left_behind(state, &key, count);
            told.push((key, count));
        }
    }
    told
}

#[cfg(test)]
#[path = "left_told_tests.rs"]
mod tests;
