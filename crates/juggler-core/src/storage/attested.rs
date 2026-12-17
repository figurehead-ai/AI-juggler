//! AJ-E3013 (D-116, ADR-0020's D-116 addendum) and AJ-E3015 (D-198): the
//! sessions the agent bridge attested, of a Desktop or a CLI App alike,
//! kept in memory so every pool decision sees them as it sees a session
//! with a row in `instances`.
//!
//! - A session the bridge attests (a Claude app profile's Code tab, a
//!   Claude Code CLI App's terminal session) has no row in `instances`
//!   and holds no key. When its bridge's call is fully attested (its
//!   process chain, the tool's session registry, and the second witness
//!   for its App's kind; `juggler-app`'s `features/agent_bridge/attest`),
//!   its facts are kept here under a minted id, [`ATTESTED_PREFIX`], its
//!   config folder and its conversation, which no real session can have
//!   ([`super::SessionsRepo::insert`] refuses it). One session kind for
//!   both App kinds: the id never says which kind of App it came from
//!   (0.4.6–0.5.9 minted `desktop:…`, [`LEGACY_PREFIX`]; V67 rewrites
//!   kept rows).
//! - [`super::SessionsRepo::pool_facts_of`] reads them for such an id, so
//!   `allowed`, the resolver, `refs_of` and `role_in` treat the session as
//!   they treat any other, and `pool_facts()` (every session) lists the
//!   fresh ones too, so the pools' tallies count them (AJ-E3013).
//! - An entry lives [`TTL`] after the last attested call that put it; a
//!   read never extends it. The attestation path drops one at once when a
//!   later call or its liveness sweep finds its session's record stale or
//!   its process ended ([`AttestedSessions::forget`]), and keeps one fresh
//!   while that sweep finds its process running and its records naming it
//!   ([`AttestedSessions::renew`]): it's open exactly while it runs, and
//!   the ten minutes only bound what can't be confirmed (run 3).
//! - Only the attestation path writes here: a guard test in `juggler-app`
//!   holds every `attested().put(` and `attested().renew(` to that one
//!   file.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::model::SessionId;
use crate::pools::SessionFacts;

/// The prefix of every attested session's id.
pub const ATTESTED_PREFIX: &str = "attested:";

/// The prefix 0.4.6–0.5.9 minted (`desktop:`), for the V67 rewrite and
/// for refusing it as a real session's id; never minted now.
pub const LEGACY_PREFIX: &str = "desktop:";

/// How long an entry lives after the last attested call.
pub const TTL: Duration = Duration::from_mins(10);

/// Whether `id` is an attested session's (minted) id.
#[must_use]
pub fn is_attested_id(id: &str) -> bool {
    id.starts_with(ATTESTED_PREFIX)
}

/// Whether `id` is minted, now or by an earlier edition: never a real
/// session's.
#[must_use]
pub fn is_minted(id: &str) -> bool {
    is_attested_id(id) || id.starts_with(LEGACY_PREFIX)
}

/// The id an attested session gets for `conversation` in the config
/// folder (row) `folder` (L3: both, so two folders' conversations can
/// never share one).
#[must_use]
pub fn attested_id(folder: &str, conversation: &str) -> SessionId {
    SessionId::new(format!("{ATTESTED_PREFIX}{folder}/{conversation}"))
}

/// V67 (AJ-E3015): kept rows that name a session by the id 0.4.6–0.5.9
/// minted (`desktop:<folder>/<conversation>`) name it by today's
/// (`attested:…`): a task's sessions, its asks, and a pool member named
/// by such a session.
pub(super) const V67: &str = "
UPDATE task_sessions SET session_id = 'attested:' || substr(session_id, 9)
    WHERE session_id LIKE 'desktop:%';
UPDATE task_needs SET session_id = 'attested:' || substr(session_id, 9)
    WHERE session_id LIKE 'desktop:%';
UPDATE pool_members SET member_ref = 'session:attested:' || substr(member_ref, 17)
    WHERE member_ref LIKE 'session:desktop:%';
";

/// The attested sessions, in memory only.
#[derive(Debug, Default)]
pub struct AttestedSessions {
    entries: Mutex<HashMap<SessionId, (SessionFacts, Instant)>>,
}

impl AttestedSessions {
    /// Keeps `facts` (their session id must be an attested one) as seen
    /// now. Only the attestation path calls this, after a full
    /// attestation on the same call.
    pub fn put(&self, facts: SessionFacts) {
        self.put_at(facts, Instant::now());
    }

    fn put_at(&self, facts: SessionFacts, at: Instant) {
        if !is_attested_id(facts.session.as_str()) {
            return;
        }
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        entries.retain(|_, (_, seen)| at.saturating_duration_since(*seen) < TTL);
        entries.insert(facts.session.clone(), (facts, at));
    }

    /// The facts kept for `id`, while they're fresh. Never extends them.
    #[must_use]
    pub fn get(&self, id: &SessionId) -> Option<SessionFacts> {
        self.get_at(id, Instant::now())
    }

    fn get_at(&self, id: &SessionId, now: Instant) -> Option<SessionFacts> {
        if !is_attested_id(id.as_str()) {
            return None;
        }
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match entries.get(id) {
            Some((facts, seen)) if now.saturating_duration_since(*seen) < TTL => {
                Some(facts.clone())
            }
            Some(_) => {
                entries.remove(id);
                None
            }
            None => None,
        }
    }

    /// When `id` was last attested, while it's fresh.
    #[must_use]
    pub fn seen(&self, id: &SessionId) -> Option<Instant> {
        let entries = self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        entries
            .get(id)
            .map(|(_, seen)| *seen)
            .filter(|seen| seen.elapsed() < TTL)
    }

    /// Every session kept and fresh now.
    #[must_use]
    pub fn fresh(&self) -> Vec<SessionFacts> {
        let entries = self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        entries
            .values()
            .filter(|(_, seen)| seen.elapsed() < TTL)
            .map(|(facts, _)| facts.clone())
            .collect()
    }

    /// Keeps `id` fresh from now, when it's kept and fresh: only the
    /// attestation path's liveness sweep calls this, having found the
    /// session's tool process running (the same pid, the same start) and
    /// its registry entry and app record still naming it. Never brings
    /// back one that ran out.
    pub fn renew(&self, id: &SessionId) {
        self.renew_at(id, Instant::now());
    }

    fn renew_at(&self, id: &SessionId, now: Instant) {
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((_, seen)) = entries.get_mut(id)
            && now.saturating_duration_since(*seen) < TTL
        {
            *seen = now;
        }
    }

    /// Forgets `id` (its session's record went stale).
    pub fn forget(&self, id: &SessionId) {
        self.entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(id: &str) -> SessionFacts {
        SessionFacts::bare(SessionId::new(id), None)
    }

    /// AJ-E3015 R3: one session kind for both App kinds: the id says
    /// neither, and V67 rewrites what an earlier edition kept.
    #[test]
    fn the_minted_id_names_no_app_kind_and_v67_rewrites_kept_rows() {
        let id = attested_id("cli-folder", "conv-1");
        assert_eq!(id.as_str(), "attested:cli-folder/conv-1");
        assert!(!id.as_str().contains("desktop") && !id.as_str().contains("cli:"));
        assert!(is_attested_id(id.as_str()) && is_minted(id.as_str()));
        assert!(!is_attested_id("desktop:f/c") && is_minted("desktop:f/c"));
        assert!(!is_minted("sess-1"));
        let db = rusqlite::Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE task_sessions (session_id TEXT NOT NULL);
             CREATE TABLE task_needs (session_id TEXT);
             CREATE TABLE pool_members (member_ref TEXT NOT NULL);
             INSERT INTO task_sessions VALUES ('desktop:f/conv-1'), ('sess-9');
             INSERT INTO task_needs VALUES ('desktop:f/conv-1'), (NULL);
             INSERT INTO pool_members VALUES ('session:desktop:f/conv-1'), ('conversation:f/conv-1'), ('app:app:claude-app:');",
        )
        .unwrap();
        db.execute_batch(V67).unwrap();
        let column = |sql: &str| -> Vec<Option<String>> {
            let mut statement = db.prepare(sql).unwrap();
            statement
                .query_map([], |row| row.get(0))
                .unwrap()
                .map(Result::unwrap)
                .collect()
        };
        assert_eq!(
            column("SELECT session_id FROM task_sessions"),
            [Some("attested:f/conv-1".into()), Some("sess-9".into())]
        );
        assert_eq!(
            column("SELECT session_id FROM task_needs"),
            [Some("attested:f/conv-1".into()), None]
        );
        assert_eq!(
            column("SELECT member_ref FROM pool_members"),
            [
                Some("session:attested:f/conv-1".into()),
                Some("conversation:f/conv-1".into()),
                Some("app:app:claude-app:".into())
            ]
        );
    }

    #[test]
    fn only_attested_ids_are_kept_and_reads_never_extend_them() {
        let kept = AttestedSessions::default();
        let start = Instant::now();
        kept.put_at(facts("sess-1"), start);
        assert_eq!(kept.get_at(&SessionId::new("sess-1"), start), None);
        let id = attested_id("f", "c-1");
        kept.put_at(facts(id.as_str()), start);
        let half = start + TTL / 2;
        assert!(kept.get_at(&id, half).is_some());
        // The read at half-time didn't extend it.
        assert_eq!(kept.get_at(&id, start + TTL), None);
        assert_eq!(
            kept.get_at(&id, start + TTL / 4),
            None,
            "dropped, not hidden"
        );
    }

    #[test]
    fn a_new_attestation_refreshes_and_forget_drops() {
        let kept = AttestedSessions::default();
        let start = Instant::now();
        let id = attested_id("f", "c-2");
        kept.put_at(facts(id.as_str()), start);
        kept.put_at(facts(id.as_str()), start + TTL / 2);
        assert!(kept.get_at(&id, start + TTL).is_some());
        kept.forget(&id);
        assert_eq!(kept.get_at(&id, start + TTL / 2), None);
    }

    /// Run 3: renewed while its process runs, it stays past the ten
    /// minutes; one that ran out isn't brought back.
    #[test]
    fn a_renewal_keeps_it_while_one_that_ran_out_stays_gone() {
        let kept = AttestedSessions::default();
        let start = Instant::now();
        let id = attested_id("f", "c-3");
        kept.put_at(facts(id.as_str()), start);
        kept.renew_at(&id, start + TTL / 2);
        kept.renew_at(&id, start + TTL);
        assert!(kept.get_at(&id, start + TTL + TTL / 2).is_some());
        let late = attested_id("f", "c-4");
        kept.put_at(facts(late.as_str()), start);
        kept.renew_at(&late, start + TTL + TTL / 4);
        assert_eq!(kept.get_at(&late, start + TTL + TTL / 2), None);
    }
}
