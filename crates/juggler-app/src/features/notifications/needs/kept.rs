//! What Needs you keeps when one of its reads fails, by that read's own
//! scope: the look at other apps' sessions failing keeps those sessions
//! as last read, the stuck verdicts unreadable keep the last verdicts,
//! and everything that was read updates. So one unreadable source never
//! holds back a new need anywhere else. (An open session's transcript
//! that can't be read keeps its own last known pause:
//! `sessions::paused::attach`.) Only storage, or AI Juggler's sessions,
//! unreadable leave the whole list as it was.
//!
//! A source never read yet (since the app started) keeps its own lines as
//! stored instead ([`with_stored`]).
//!
//! It also names the seen marks that still hold a need back, so they are
//! never let go (`sessions::need::trim_marks`).

use std::collections::HashSet;

use super::super::centre::{self, NeedInput};
use super::NeedSources;
use crate::features::conversations::dto::ConversationInfo;
use crate::features::sessions::need;

/// The last good read of each source that fails on its own.
#[derive(Debug, Default)]
pub struct LastReads {
    /// The other apps' sessions (the working set).
    conversations: Option<Vec<ConversationInfo>>,
    /// The no-output rule's verdicts.
    stuck: Option<HashSet<String>>,
}

impl LastReads {
    /// The other apps' sessions read now, or as last read when the look
    /// failed (`None`: never read).
    pub fn conversations(
        &mut self,
        read: Option<Vec<ConversationInfo>>,
    ) -> Option<Vec<ConversationInfo>> {
        or_last(&mut self.conversations, read)
    }

    /// The stuck verdicts read now, or as last read when they couldn't be
    /// (`None`: never read).
    pub fn stuck(&mut self, read: Option<HashSet<String>>) -> Option<HashSet<String>> {
        or_last(&mut self.stuck, read)
    }
}

/// `read`, kept in `last`; or, when it failed, what `last` holds.
fn or_last<T: Clone>(last: &mut Option<T>, read: Option<T>) -> Option<T> {
    match read {
        Some(read) => {
            *last = Some(read.clone());
            Some(read)
        }
        None => last.clone(),
    }
}

/// The seen marks that hold a need back now: without its mark, the
/// session would need the user again (a failure looked at, room again
/// looked at, finished work reviewed).
pub fn held_marks(sources: &NeedSources) -> HashSet<String> {
    let own = sources.sessions.iter().filter_map(|row| {
        let key = need::session_key(&row.id);
        let looked = sources.seen.get(&key).copied()?;
        let restarting = sources.restarting.contains(&row.id);
        (need::of_session(row, Some(looked), restarting).is_none()
            && need::of_session(row, None, restarting).is_some())
        .then_some(key)
    });
    let theirs = sources.conversations.iter().filter_map(|c| {
        let key = need::conversation_key(&c.account_id, &c.id);
        let looked = sources.seen.get(&key).copied()?;
        let stuck = sources
            .stuck
            .contains(&crate::features::sessions::seen::key_of(c));
        (need::of_conversation(c, stuck, Some(looked), sources.now_ms).is_none()
            && need::of_conversation(c, stuck, None, sources.now_ms).is_some())
        .then_some(key)
    });
    own.chain(theirs).collect()
}

/// Needs you with each source never read yet keeping its own lines as
/// stored: the other apps' sessions' (a line on one of them, or a group
/// holding one), or the "probably stuck" ones on them. The rest is as
/// worked out now.
pub fn with_stored(
    storage: &juggler_core::storage::Storage,
    needs: Vec<NeedInput>,
    sources: &NeedSources,
) -> Vec<NeedInput> {
    if !sources.others_unread && !sources.stuck_unread {
        return needs;
    }
    let theirs = |need: &NeedInput| {
        need.key.starts_with("c:") || need.target.sessions.iter().any(|key| key.starts_with("c:"))
    };
    let mut out: Vec<NeedInput> = needs
        .into_iter()
        .filter(|need| !(sources.others_unread && theirs(need)))
        .collect();
    for line in centre::stored_needs(storage) {
        let keep = (sources.others_unread && theirs(&line))
            || (sources.stuck_unread && line.kind == need::STUCK && line.key.starts_with("c:"));
        if keep && !out.iter().any(|one| one.key == line.key) {
            out.push(line);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_read_keeps_the_last_good_one_and_a_good_one_replaces_it() {
        let mut last = LastReads::default();
        assert_eq!(last.stuck(None), None, "never read: not known");
        let one = HashSet::from(["a".to_owned()]);
        assert_eq!(last.stuck(Some(one.clone())), Some(one.clone()));
        assert_eq!(last.stuck(None), Some(one), "failed: as last read");
        assert_eq!(last.stuck(Some(HashSet::new())), Some(HashSet::new()));
        assert_eq!(last.stuck(None), Some(HashSet::new()), "read empty stays");
        assert!(last.conversations(None).is_none());
        let rows = vec![crate::test_support::conversation("c")];
        assert_eq!(
            last.conversations(Some(rows)).map(|rows| rows.len()),
            Some(1)
        );
        assert_eq!(last.conversations(None).map(|rows| rows.len()), Some(1));
    }
}
