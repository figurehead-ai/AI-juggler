//! What the world model's tests share (0.5.10): a world held in memory
//! for the write gate, the candidates the tests write most, writing them
//! through the gate onto a real store, and a limit notice.

#![allow(
    clippy::unwrap_used,
    reason = "a test helper: a failed step fails the test"
)]

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use gyrus::{Batch, Op};
use jiff::tz::TimeZone;
use juggler_core::storage::{NewNotice, Storage};
use serde_json::Value;

use super::gate::{Candidate, Live, Provenance, Stored, What, Words, Writer, Written};
use super::pack::NoAliases;
use crate::state::AppState;

/// What a test's world holds: entity keys, and the props written.
#[derive(Default)]
pub(crate) struct Held {
    pub entities: HashSet<String>,
    pub props: HashMap<String, Value>,
}

impl Stored for Held {
    fn has(&self, key: &str) -> bool {
        self.entities.contains(key) || self.props.contains_key(key)
    }

    fn props(&self, key: &str) -> Option<Value> {
        self.props.get(key).cloned()
    }

    fn states_about(&self, subject: &str) -> Vec<(String, Value)> {
        self.props
            .iter()
            .filter(|(k, p)| k.starts_with("state:") && p["subject"] == subject)
            .map(|(k, p)| (k.clone(), p.clone()))
            .collect()
    }
}

impl Held {
    /// A world holding the entities `keys`.
    pub(crate) fn with(keys: &[&str]) -> Self {
        Self {
            entities: keys.iter().map(|k| (*k).to_owned()).collect(),
            props: HashMap::new(),
        }
    }

    /// Takes a written batch in, as the store would.
    pub(crate) fn take(&mut self, batch: &Batch) {
        for op in &batch.ops {
            if let Op::Upsert(node) = op {
                self.props.insert(node.key.clone(), node.props.clone());
            }
        }
    }
}

/// `session` stopped with an error at `at`, the failed notice `id` saying
/// so.
pub(crate) fn session_failed(session: &str, id: i64, at: i64) -> Candidate {
    Candidate {
        what: What::Event {
            kind: "session_failed".to_owned(),
            roles: vec![("session".to_owned(), session.to_owned())],
            qualities: Vec::new(),
            fields: Vec::new(),
        },
        at_ms: at,
        provenance: Provenance::Notice {
            kind: "failed".to_owned(),
            key: format!("failed:{session}:{id}"),
            id,
        },
    }
}

/// The user `me` did something, said by `fields`.
pub(crate) fn user_action(fields: Vec<(String, Words)>) -> What {
    What::Event {
        kind: "action_observed".to_owned(),
        roles: vec![("user".to_owned(), "me".to_owned())],
        qualities: Vec::new(),
        fields,
    }
}

/// `candidates` written through the write gate (no aliases, UTC) onto
/// `state`'s store, the batch stored at `at`: what each became.
pub(crate) fn write_through_gate(
    state: &Arc<AppState>,
    candidates: &[Candidate],
    at: i64,
) -> Vec<Written> {
    let storage = state.storage.lock().unwrap();
    let snap = state.world.ready(state, &storage).unwrap();
    let live = Live {
        snap: &snap,
        reader: storage.world(),
    };
    let utc = TimeZone::UTC;
    let mut writer = Writer::new(&live, &NoAliases, &utc);
    let written = candidates.iter().map(|c| writer.write(c)).collect();
    let batch = writer.finish();
    drop(snap);
    state.world.write(state, &storage, &batch, at).unwrap();
    written
}

/// A limit notice `key` on the folder `folder`, recorded at `at`.
pub(crate) fn limit_notice(storage: &Storage, key: String, folder: &str, at: i64) {
    notice_on(storage, key, "limit", folder, at);
}

/// A notice `key` of `kind` on the folder `folder`, recorded at `at`, as
/// the watchers record it.
pub(crate) fn notice_on(storage: &Storage, key: String, kind: &str, folder: &str, at: i64) {
    storage
        .notices()
        .record(
            &NewNotice {
                key,
                kind: kind.to_owned(),
                origin: "app".to_owned(),
                title: "a generic line".to_owned(),
                data: format!(r#"{{"target": {{"account_id": "{folder}"}}}}"#),
                ..Default::default()
            },
            at,
        )
        .unwrap();
}
