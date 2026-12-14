//! The memory score's outcomes (0.5.7, ADR-0038, 2026-12-07 amendment): how strong
//! each thing that happened to the user's work was, written as the
//! intensity of the nodes it happened to. A session that stopped with an
//! error, a limit that stopped the work, a pull request merged: each is
//! one [`gyrus::Op::Reinforce`] on its session, Account or project node,
//! so a strong outcome engrains its node at once and a repeat engrains it
//! further, while trivial ones never add up.
//!
//! - **Read from the notices** AI Juggler already keeps (the Needs you
//!   list and Earlier), each once, by a cursor (app setting
//!   [`AFTER`]), [`PER_READ`] at a time until caught up, inside the idle
//!   upkeep (a question or the pass's write budget stops it).
//! - **Rules, no model call:** [`outcome`]'s table, the registry's event
//!   kinds (Bot memory v2 §4), over the kinds the notices really hold (checked on Dev's database,
//!   read-only, 2026-12-07: failed, limit, pr, stuck, finished, quota).
//!   Failures and successes are weighed alike by their strength; the sign
//!   (valence) is kept for questions only.
//! - **Every session alike**, however it was started: a notice names its
//!   session, Account and project by id, and only nodes the world model
//!   already holds are reinforced.

use gyrus::{Batch, Op, Snapshot};
use juggler_core::storage::Notice;

use crate::features::notifications::centre::NoticeTarget;

/// Where the reader is (the last notice row read).
pub const AFTER: &str = "world.outcomes_after";
/// Notices read at a time (the upkeep reads on until caught up).
pub const PER_READ: usize = 500;

/// How strong a notice's outcome is, and its sign; `None` for a notice
/// that records no outcome (a reminder, a digest, a sign-in). Bot memory
/// v2 §4: the table is the registry's event kinds (`pack/events.rs`): the
/// event a notice is, its `importance` and its outcome's sign.
#[must_use]
pub fn outcome(kind: &str, key: &str) -> Option<(f32, i8)> {
    let event = super::pack::event_for_notice(kind, key)?;
    let valence = super::pack::valence("outcome", event.outcome?)?;
    Some((event.importance, valence))
}

fn target_of(notice: &Notice) -> NoticeTarget {
    serde_json::from_str::<serde_json::Value>(&notice.data)
        .ok()
        .and_then(|data| data.get("target").cloned())
        .and_then(|target| serde_json::from_value(target).ok())
        .unwrap_or_default()
}

/// The world-model keys a notice's outcome lands on (its event kind's
/// roles the notice names: its session, Account and project), each with
/// its strength there (the role's share) and the sign; empty for a
/// notice that records no outcome.
#[must_use]
pub fn ends(notice: &Notice) -> Vec<(String, f32, i8)> {
    let Some(event) = super::pack::event_for_notice(&notice.kind, &notice.key) else {
        return Vec::new();
    };
    let Some((strength, valence)) = outcome(&notice.kind, &notice.key) else {
        return Vec::new();
    };
    let named = role_ids(notice);
    event
        .roles
        .iter()
        .filter_map(|role| {
            let id = named
                .iter()
                .find(|(name, _)| *name == role.name)
                .and_then(|(_, id)| id.as_deref())
                .filter(|id| !id.is_empty())?;
            let key = super::pack::entity_key(role.kind, id)?;
            Some((key, strength * role.share, valence))
        })
        .collect()
}

/// The ids a notice names, by the role they fill: its session (a
/// session in the user's own app is named by its Account and
/// conversation, as the world's rows name it), its Account and its
/// project.
fn role_ids(notice: &Notice) -> [(&'static str, Option<String>); 3] {
    let target = target_of(notice);
    let project = target
        .project_id
        .clone()
        .or_else(|| notice.project_id.clone());
    let session = crate::features::feed::page::session_of(&target);
    [
        (SESSION_ROLE, session),
        (ACCOUNT_ROLE, target.account_id),
        (PROJECT_ROLE, project),
    ]
}

/// The roles a notice's target fills (`pack/events.rs`'s outcome roles).
const SESSION_ROLE: &str = "session";
/// See [`SESSION_ROLE`].
const ACCOUNT_ROLE: &str = "account";
/// See [`SESSION_ROLE`].
const PROJECT_ROLE: &str = "project";

/// The reinforcements for `notices` over the nodes `snap` holds, and the
/// last row read.
#[must_use]
pub fn batch(notices: &[Notice], snap: &Snapshot) -> (Batch, Option<i64>) {
    let mut out = Batch::new();
    for notice in notices {
        for (key, intensity, valence) in ends(notice) {
            if snap.id_of(&key).is_some() {
                out.op(Op::Reinforce {
                    key,
                    intensity,
                    valence,
                    at: Some(notice.created_at),
                });
            }
        }
    }
    (out, notices.last().map(|n| n.id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use juggler_core::storage::memory::world::entity_key;

    fn notice(id: i64, kind: &str, data: &str) -> Notice {
        Notice {
            id,
            key: format!("{kind}:{id}"),
            kind: kind.to_owned(),
            data: data.to_owned(),
            ..Notice::default()
        }
    }

    #[test]
    fn the_table_weighs_failures_and_successes_by_their_strength() {
        assert_eq!(outcome("limit", "limit:a"), Some((0.6, -1)));
        assert_eq!(outcome("failed", "failed:s"), Some((0.5, -1)));
        assert_eq!(outcome("pr", "pr:gh/web#4:merged"), Some((0.4, 1)));
        assert_eq!(outcome("pr", "pr:gh/web#4:closed"), None);
        assert_eq!(outcome("finished", "f"), Some((0.2, 1)));
        assert_eq!(outcome("digest", "d"), None);
        assert_eq!(outcome("signin", "s"), None);
    }

    /// A failure in a session AI Juggler launched and one in the user's own
    /// app reinforce alike, each on its own session node.
    #[test]
    fn every_session_is_reinforced_alike_however_it_started() {
        let pack = super::super::pack::pack().unwrap();
        let graph = gyrus::Graph::new(pack);
        #[allow(clippy::disallowed_methods, reason = "a test's in-memory database")]
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        gyrus::schema::install(&conn).unwrap();
        graph.build(&conn).unwrap();
        let own = crate::features::sessions::seen::source_key("acct-cli", "c-1");
        let mut b = Batch::new();
        for key in [entity_key("session", "s-run"), entity_key("session", &own)] {
            b.node(gyrus::NewNode::new(
                "session",
                &key,
                gyrus::Label::none(),
                1,
            ));
        }
        graph.write(&conn, &b, 1).unwrap();
        let snap = graph.snapshot().unwrap();
        let notices = [
            notice(1, "failed", r#"{"target": {"session_id": "s-run"}}"#),
            notice(
                2,
                "failed",
                r#"{"target": {"account_id": "acct-cli", "conversation_id": "c-1"}}"#,
            ),
            notice(3, "digest", r#"{"target": {"session_id": "s-run"}}"#),
        ];
        let (batch, last) = batch(&notices, &snap);
        assert_eq!(last, Some(3));
        let keys: Vec<String> = batch
            .ops
            .iter()
            .filter_map(|op| match op {
                Op::Reinforce { key, .. } => Some(key.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(
            keys,
            vec![entity_key("session", "s-run"), entity_key("session", &own)],
            "the account node isn't in this graph, so only the sessions"
        );
    }
}
