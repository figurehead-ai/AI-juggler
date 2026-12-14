//! Bot memory v2 (§10a, 0.5.10): every sort is really deleted. A canary
//! in an Event's field, a Pattern's props, a State's value, a Note and a
//! Watch, written through the write path on a database file; Forget what
//! Bot learned and forgetting the user's own entity leave no byte of it in
//! any file of the data folder.

#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

use juggler_core::storage::memory::Actor;

use crate::features::ai::world::gate::{Candidate, Named, Provenance, What, Words, Written};
use crate::features::ai::world::link::USER_KEY;

const CANARY: &str = "qzxwvsortcanary";
const NOW: i64 = 1_797_249_600_000;

/// The thing the learned act was on (its observed record's subject key).
const ABOUT: &str = "feed:release";

fn said(text: &str) -> Words {
    Words::trusted(&format!("{text} {CANARY} here"))
}

fn user() -> Named {
    Named::key(USER_KEY)
}

fn kinds(state: &std::sync::Arc<crate::state::AppState>) -> Vec<(String, String)> {
    let storage = state.storage.lock().unwrap();
    let mut stmt = storage
        .raw_conn()
        .prepare("SELECT kind, key FROM gyrus_nodes ORDER BY key")
        .unwrap();
    stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn every_sort_is_really_deleted() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().to_path_buf();
    let state = crate::test_support::bare_state(data.clone());
    let learned = Candidate {
        what: What::Event {
            kind: "action_observed".to_owned(),
            roles: vec![("user".to_owned(), "me".to_owned())],
            qualities: Vec::new(),
            fields: vec![
                ("what".to_owned(), said("opened")),
                // The thing acted on: `action_observed` splits by it.
                ("about".to_owned(), Words::trusted(ABOUT)),
            ],
        },
        at_ms: NOW,
        provenance: Provenance::Module {
            name: crate::features::learning::MODULE.to_owned(),
            id: "o1".to_owned(),
        },
    };
    let stated = |predicate: &str, words: &str| Candidate {
        what: What::State {
            predicate: predicate.to_owned(),
            subject: user(),
            object: None,
            value: Some(said(words)),
        },
        at_ms: NOW,
        provenance: Provenance::User {
            turn: "t1".to_owned(),
        },
    };
    let form = |form: &str, fields: &[&str]| Candidate {
        what: What::Form {
            form: form.to_owned(),
            subject: user(),
            fields: fields.iter().map(|f| ((*f).to_owned(), said(f))).collect(),
        },
        at_ms: NOW,
        provenance: Provenance::User {
            turn: "t2".to_owned(),
        },
    };
    let written = {
        let storage = state.storage.lock().unwrap();
        let mut out = crate::features::ai::world::memories::write(
            &state,
            &storage,
            &[
                learned,
                stated("name_is", "Ada"),
                form("said", &["text"]),
                form("watch", &["text", "trigger", "action"]),
            ],
            NOW,
        );
        // Bot's reflection on the pattern, citing it.
        let pattern = crate::features::ai::world::pack::pattern_key_split(
            "action_observed",
            USER_KEY,
            &[ABOUT],
        )
        .unwrap();
        out.extend(crate::features::ai::world::memories::write(
            &state,
            &storage,
            &[Candidate {
                what: What::State {
                    predicate: "insight".to_owned(),
                    subject: user(),
                    object: None,
                    value: Some(said("you open")),
                },
                at_ms: NOW,
                provenance: Provenance::Model {
                    cites: vec![pattern],
                },
            }],
            NOW,
        ));
        out
    };
    assert!(
        written.iter().all(|w| matches!(w, Written::Added(_))),
        "{written:?}"
    );
    let sorts: Vec<String> = kinds(&state).into_iter().map(|(k, _)| k).collect();
    for sort in ["event", "pattern", "state", "note", "commitment"] {
        assert!(sorts.iter().any(|k| k == sort), "no {sort}: {sorts:?}");
    }
    {
        // Forget what Bot learned: learning's event and pattern, and Bot's
        // reflection; what the user stated stays.
        let storage = state.storage.lock().unwrap();
        crate::features::learning::forget_learned(&storage, NOW).unwrap();
    }
    let left = kinds(&state);
    let of = |sort: &str| left.iter().filter(|(k, _)| k == sort).count();
    assert_eq!((of("event"), of("pattern")), (0, 0), "{left:?}");
    assert_eq!(of("state"), 1, "only the name the user stated: {left:?}");
    assert_eq!((of("note"), of("commitment")), (1, 1), "{left:?}");
    // The user forgets their own entity's memories: the rest goes.
    let gone = super::forget_entity(&state, USER_KEY, &Actor::User).unwrap();
    assert_eq!(gone.nodes, 3, "{:?}", kinds(&state));
    let storage = state.storage.lock().unwrap();
    storage
        .raw_conn()
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        .unwrap();
    drop(storage);
    let holding = crate::test_support::holding(&data, CANARY);
    assert!(holding.is_empty(), "these still hold it: {holding:?}");
}
