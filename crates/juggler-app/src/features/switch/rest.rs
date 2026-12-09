//! 0.5.7 (the maintainer's ruling, 2026-12-06: every session alike): a
//! switch's original rests as an AI Juggler session's does (`HandedOver`:
//! the lists show its continuation), whichever app it is in.
//!
//! A conversation the index holds has no row to mark, so it rests by AI
//! Juggler's own archive (`conversations::archive`: hidden here, History
//! keeps it; the app's records are never written):
//!
//! - at once when it has closed;
//! - one still open in its app keeps running there (a Desktop app's
//!   session can't be stopped from outside, and a session in the user's
//!   own terminal is the user's), so it rests when it closes
//!   ([`on_closed`]);
//! - one that opens again in its app after resting is back in the lists
//!   ([`on_opened`]), as a resumed session is;
//! - undoing the switch takes the rest away ([`unrest_original`]).
//!
//! Kept as one setting: the keys waiting to close and the keys rested
//! (`conversations::archive::key_of`), at most [`MOST`] each, the oldest
//! dropped. A conversation the user archived is never unarchived here: only
//! a rest this module made is undone.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::commands::lock_storage_arc;
use crate::features::conversations::archive;
use crate::state::AppState;

/// The setting.
const KEY: &str = "switch.originals_resting";
/// The most kept in each list.
const MOST: usize = 500;

/// The originals a switch handed over.
#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
struct Rests {
    /// Still open in their app: each rests once it closes.
    #[serde(default)]
    open: Vec<String>,
    /// Rested (archived here) by a switch.
    #[serde(default)]
    rested: Vec<String>,
}

impl Rests {
    fn take(list: &mut Vec<String>, key: &str) -> bool {
        let had = list.iter().any(|kept| kept == key);
        list.retain(|kept| kept != key);
        had
    }

    fn put(list: &mut Vec<String>, key: String) {
        Self::take(list, &key);
        list.push(key);
        let extra = list.len().saturating_sub(MOST);
        list.drain(..extra);
    }
}

fn read(state: &Arc<AppState>) -> Rests {
    lock_storage_arc(state)
        .ok()
        .and_then(|storage| storage.app_settings().get(KEY).ok().flatten())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn write(state: &Arc<AppState>, rests: &Rests) {
    if let (Ok(raw), Ok(storage)) = (serde_json::to_string(rests), lock_storage_arc(state))
        && let Err(error) = storage.app_settings().set(KEY, &raw)
    {
        crate::error_log::record("switch_rest", &error.to_string());
    }
}

fn archive_here(state: &Arc<AppState>, account: &str, conversation: &str, on: bool) {
    if let Err(error) = archive::set(state, account, conversation, on) {
        crate::error_log::record("switch_rest", &error.to_string());
    }
}

/// The originals a switch rested (`conversations::archive::key_of` keys):
/// handed over, as an AI Juggler session's `HandedOver` says.
#[must_use]
pub(crate) fn rested(state: &Arc<AppState>) -> std::collections::HashSet<String> {
    read(state).rested.into_iter().collect()
}

/// A switch from `source` landed: a conversation the index holds rests,
/// at once when closed, else once it closes. A source with a row rests by
/// `HandedOver` (`edges::land`), so nothing here. Takes the storage lock
/// for a moment; the caller holds none.
pub(crate) fn rest_original(state: &Arc<AppState>, source: &juggler_core::model::InstanceRecord) {
    if super::edges::source_row(source).is_some() {
        return;
    }
    let rows = crate::features::sessions::seen::outside_of(state, [source.id.as_str()]);
    let Some(row) = rows.get(source.id.as_str()) else {
        return;
    };
    let key = archive::key_of(&row.account_id, &row.id);
    let mut rests = read(state);
    if row.live {
        Rests::take(&mut rests.rested, &key);
        Rests::put(&mut rests.open, key);
        write(state, &rests);
    } else {
        Rests::take(&mut rests.open, &key);
        Rests::put(&mut rests.rested, key);
        write(state, &rests);
        archive_here(state, &row.account_id, &row.id, true);
    }
}

/// A conversation closed in its app: if a switch handed it over while it
/// was open, it rests now.
pub(crate) fn on_closed(state: &Arc<AppState>, account: &str, conversation: &str) {
    let key = archive::key_of(account, conversation);
    let mut rests = read(state);
    if !Rests::take(&mut rests.open, &key) {
        return;
    }
    Rests::put(&mut rests.rested, key);
    write(state, &rests);
    archive_here(state, account, conversation, true);
}

/// A conversation opened in its app: one a switch rested is in use again,
/// so it is back in the lists.
pub(crate) fn on_opened(state: &Arc<AppState>, account: &str, conversation: &str) {
    let key = archive::key_of(account, conversation);
    let mut rests = read(state);
    if !Rests::take(&mut rests.rested, &key) {
        return;
    }
    write(state, &rests);
    archive_here(state, account, conversation, false);
}

/// Undoing a switch from a conversation the index holds: it no longer
/// rests (back in the lists, and not rested once it closes).
pub(crate) fn unrest_original(state: &Arc<AppState>, account: &str, conversation: &str) {
    let key = archive::key_of(account, conversation);
    let mut rests = read(state);
    let waited = Rests::take(&mut rests.open, &key);
    let rested = Rests::take(&mut rests.rested, &key);
    if waited || rested {
        write(state, &rests);
    }
    if rested {
        archive_here(state, account, conversation, false);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test (QUALITY.md §2)")]
    use super::{Rests, read};

    #[test]
    fn each_list_keeps_a_key_once_and_drops_the_oldest() {
        let mut list = Vec::new();
        for n in 0..(super::MOST + 2) {
            Rests::put(&mut list, format!("a/{n}"));
        }
        Rests::put(&mut list, "a/3".to_owned());
        assert_eq!(list.len(), super::MOST);
        // a/0 and a/1 dropped; a/3 moved to the end (the newest).
        assert_eq!(list.first().map(String::as_str), Some("a/2"));
        assert_eq!(list.last().map(String::as_str), Some("a/3"));
        assert!(Rests::take(&mut list, "a/3"));
        assert!(!Rests::take(&mut list, "a/3"));
    }

    /// The maintainer's ruling (2026-12-06): a switch's original in the
    /// user's own app rests as an AI Juggler session's does: while open it
    /// goes on in its app, once closed it rests, opened again it is back,
    /// and undo takes the rest away.
    #[test]
    fn an_original_in_the_users_own_app_rests_as_a_handed_over_session_does() {
        use crate::features::conversations::scan::State;
        let dir = tempfile::tempdir().unwrap();
        let (state, repo, _) = crate::test_support::with_own_session(dir.path(), 5_000);
        let key = crate::features::sessions::seen::source_key("acct-work", "c-1");
        let source = crate::test_support::instance(
            &key,
            "p-1",
            juggler_core::model::SessionStatus::Finished,
            repo.clone(),
        );
        let rests = || crate::features::conversations::archive::archived(&state);
        let open = || crate::test_support::own_session_is(&state, "acct-work", State::Idle);

        // Open in its app: it goes on there, and rests once it closes.
        open();
        super::rest_original(&state, &source);
        assert!(rests().is_empty(), "still open: not rested yet");
        crate::test_support::live_look(&state, &[]);
        super::on_closed(&state, "acct-work", "c-1");
        assert!(rests().contains("acct-work/c-1"), "closed: it rests");

        // Opened again in its app: back in the lists.
        open();
        super::on_opened(&state, "acct-work", "c-1");
        assert!(rests().is_empty(), "in use again: back");

        // Closed when the switch lands: rests at once; undo takes it away.
        crate::test_support::live_look(&state, &[]);
        super::rest_original(&state, &source);
        assert!(rests().contains("acct-work/c-1"));
        super::unrest_original(&state, "acct-work", "c-1");
        assert!(rests().is_empty(), "undone: back");
        assert_eq!(read(&state), Rests::default());

        // An AI Juggler session rests by its row (`HandedOver`), not here.
        let own = crate::test_support::instance(
            "s-1",
            "p-1",
            juggler_core::model::SessionStatus::Finished,
            repo,
        );
        super::rest_original(&state, &own);
        assert_eq!(read(&state), Rests::default());
    }

    #[test]
    fn a_user_archive_is_never_undone_here() {
        let dir = tempfile::tempdir().unwrap();
        let state = crate::test_support::bare_state(dir.path().join("data"));
        crate::features::conversations::archive::set(&state, "acc", "c-1", true).unwrap();
        super::on_opened(&state, "acc", "c-1");
        super::unrest_original(&state, "acc", "c-1");
        assert!(
            crate::features::conversations::archive::archived(&state).contains("acc/c-1"),
            "only a switch's own rest is taken away"
        );
        assert_eq!(read(&state), Rests::default());
    }
}
