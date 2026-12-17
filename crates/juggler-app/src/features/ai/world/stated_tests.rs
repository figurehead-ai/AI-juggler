//! Bot memory v2 §10a (AJ-E3885): the user's own settings as Bot's
//! memory. A watch is a Commitment ("You asked to be told: …"), current
//! while it is asked for and closed when removed, paused or ended; a feed
//! lean and a report preference are States on the user's node, closed
//! when taken back; the one-time pass writes the settings kept before,
//! once.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use gyrus::{Authority, NodeRow};
use juggler_core::storage::memory::Writers;

use super::link::USER_KEY;
use super::tests::state;
use crate::features::ai::memory::RedactionSecrets;
use crate::features::watches::conditions::Registry;
use crate::features::watches::model::{Condition, Lifetime, Matching, Watch, WatchId, WatchTarget};
use crate::features::watches::store::{Origin, WatchStore};
use crate::state::AppState;

/// 2026-12-14 12:00 UTC.
const NOW: i64 = 1_797_249_600_000;

/// The memories of node kind `kind` about the user, as stored.
fn about_user(state: &Arc<AppState>, kind: &str) -> Vec<NodeRow> {
    let storage = state.storage.lock().unwrap();
    storage
        .world()
        .linked_to(USER_KEY, "involves", kind, 100)
        .unwrap()
}

fn current(rows: &[NodeRow]) -> Vec<&NodeRow> {
    rows.iter().filter(|r| r.valid_to.is_none()).collect()
}

/// A memory's sentence as Bot says it (the user is "You").
fn said(row: &NodeRow) -> String {
    let you = |k: &str| (k == USER_KEY).then(|| "You".to_owned());
    super::memories::sentence(row, &you, NOW, &jiff::tz::TimeZone::UTC).unwrap()
}

fn watch(id: &str, code: &str) -> Watch {
    Watch {
        id: WatchId(id.into()),
        targets: vec![WatchTarget::Session("s-web".into())],
        matching: Matching::Each,
        conditions: vec![Condition {
            code: code.into(),
            param: None,
        }],
        lifetime: Lifetime::Always,
        paused: false,
        even_in_quiet_hours: false,
        created_ms: NOW,
    }
}

/// R-watch: a watch saved is one Commitment of the user's, said in the
/// watch's own words with the user's authority; edited, the old words
/// close and the new hold; paused, removed or ended, none holds; asked
/// for again, it holds again.
#[test]
fn a_watch_is_a_commitment_while_it_is_asked_for() {
    let (_dir, state) = state();
    let registry = Registry::shipped();
    let writer = Writers::for_tests().watches;
    let sync = |stored: &crate::features::watches::store::Stored, ended: bool, at: i64| {
        let storage = state.storage.lock().unwrap();
        crate::features::watches::memory::sync(&state, &storage, &registry, stored, ended, at);
    };
    let first = {
        let storage = state.storage.lock().unwrap();
        WatchStore::new(&storage, &registry)
            .create(
                &writer,
                &RedactionSecrets,
                &watch("w-a1", "finishes"),
                &Origin::WatchesView,
                NOW,
            )
            .unwrap()
    };
    sync(&first, false, NOW);
    let rows = about_user(&state, "commitment");
    let held = current(&rows);
    assert_eq!(held.len(), 1, "one Commitment");
    let line = said(held[0]);
    assert!(
        line.starts_with("You asked to be told: when a session finishes"),
        "{line}"
    );
    assert_eq!(held[0].authority, Authority::User);
    assert_eq!(held[0].label, line, "its sentence is its label");

    // Edited: the new words hold, the old are closed (kept in history).
    let edited = {
        let storage = state.storage.lock().unwrap();
        WatchStore::new(&storage, &registry)
            .update(
                &writer,
                &RedactionSecrets,
                &watch("w-a1", "stuck"),
                &Origin::WatchesView,
                NOW + 1_000,
            )
            .unwrap()
    };
    sync(&edited, false, NOW + 1_000);
    let rows = about_user(&state, "commitment");
    assert_eq!(rows.len(), 2);
    let held = current(&rows);
    assert_eq!(held.len(), 1);
    assert!(said(held[0]).contains("stuck"), "{}", said(held[0]));

    // Paused: none holds; resumed: it holds again, with its words.
    let paused = {
        let storage = state.storage.lock().unwrap();
        WatchStore::new(&storage, &registry)
            .set_paused(
                &writer,
                &RedactionSecrets,
                &WatchId("w-a1".into()),
                true,
                &Origin::WatchesView,
                NOW + 2_000,
            )
            .unwrap()
    };
    sync(&paused, false, NOW + 2_000);
    assert!(current(&about_user(&state, "commitment")).is_empty());
    let resumed = {
        let storage = state.storage.lock().unwrap();
        WatchStore::new(&storage, &registry)
            .set_paused(
                &writer,
                &RedactionSecrets,
                &WatchId("w-a1".into()),
                false,
                &Origin::WatchesView,
                NOW + 3_000,
            )
            .unwrap()
    };
    sync(&resumed, false, NOW + 3_000);
    let rows = about_user(&state, "commitment");
    let held = current(&rows);
    assert_eq!(held.len(), 1, "current again");
    assert_eq!(held[0].label, said(held[0]), "its words kept on a re-say");

    // Removed: closed.
    let removed = {
        let storage = state.storage.lock().unwrap();
        WatchStore::new(&storage, &registry)
            .remove(
                &writer,
                &RedactionSecrets,
                &WatchId("w-a1".into()),
                &Origin::WatchesView,
                NOW + 4_000,
            )
            .unwrap()
    };
    sync(&removed, false, NOW + 4_000);
    assert!(current(&about_user(&state, "commitment")).is_empty());

    // Another watch, ended by the engine: closed.
    let other = {
        let storage = state.storage.lock().unwrap();
        WatchStore::new(&storage, &registry)
            .create(
                &writer,
                &RedactionSecrets,
                &watch("w-b2", "fails"),
                &Origin::WatchesView,
                NOW + 5_000,
            )
            .unwrap()
    };
    sync(&other, false, NOW + 5_000);
    assert_eq!(current(&about_user(&state, "commitment")).len(), 1);
    {
        let storage = state.storage.lock().unwrap();
        crate::features::watches::memory::ended(
            &state,
            &storage,
            &WatchId("w-b2".into()),
            NOW + 6_000,
        );
    }
    assert!(current(&about_user(&state, "commitment")).is_empty());
}

/// R-prefs: a feed lean is a `feed_leaning` State of the user's; turned
/// around on its scope, the old closes; taken back, none holds. A report
/// preference saved is a `report_pref` State; forgotten, it closes.
#[test]
fn a_feed_lean_and_a_report_preference_are_states_of_the_user() {
    use crate::features::feed::commands::prefs::{FeedLeanAsk, memory_of, prefer_in};
    let (_dir, state) = state();
    let writers = Writers::for_tests();
    let lean = |lean: &str, at: i64| {
        let storage = state.storage.lock().unwrap();
        let kept = prefer_in(
            &storage,
            &writers.memory,
            &FeedLeanAsk {
                lean: lean.to_owned(),
                group: "switch".to_owned(),
                folder: None,
                project: Some("proj-web".to_owned()),
                about: Some("web-app".to_owned()),
            },
            at,
        )
        .unwrap()
        .unwrap();
        memory_of(&state, &storage, &kept);
        kept
    };
    let kept = lean("less", NOW);
    let rows = about_user(&state, "state");
    let held = current(&rows);
    assert_eq!(held.len(), 1);
    assert_eq!(
        said(held[0]),
        "You want \u{201c}Fewer switch posts in web-app\u{201d} in the feed"
    );
    assert_eq!(held[0].authority, Authority::User);
    lean("more", NOW + 1_000);
    let rows = about_user(&state, "state");
    let held = current(&rows);
    assert_eq!(held.len(), 1, "one per scope");
    assert!(said(held[0]).contains("More switch posts"));
    assert_eq!(rows.len(), 2, "the old one kept, closed");
    // Undo: the lean's memory closes.
    {
        let storage = state.storage.lock().unwrap();
        super::stated::unsay(
            &state,
            &storage,
            super::pack::Sort::State,
            &super::stated::Saved {
                module: "feed",
                record: &kept.key,
                version: NOW + 2_000,
                at_ms: NOW + 2_000,
            },
        );
    }
    assert!(current(&about_user(&state, "state")).is_empty());

    // A report preference, through the command the Save calls.
    let change = crate::features::reports::prefs::ReportPrefChange {
        slot: "length".to_owned(),
        subject: None,
        value: serde_json::json!("short"),
    };
    let rows =
        crate::features::reports::commands::reports_prefs_save_impl(&state, &[change]).unwrap();
    let key = rows[0].key.clone();
    let states = about_user(&state, "state");
    let held = current(&states);
    assert_eq!(held.len(), 1);
    let line = said(held[0]);
    assert!(line.starts_with("You asked for \u{201c}"), "{line}");
    assert!(line.ends_with("\u{201d} in reports"), "{line}");
    crate::features::reports::commands::reports_prefs_forget_impl(&state, &key).unwrap();
    assert!(current(&about_user(&state, "state")).is_empty());
}

/// The one-time pass: the watches and preferences kept before 0.5.10 are
/// written once (a second pass writes nothing more).
#[test]
fn the_settings_kept_before_are_written_once() {
    use crate::features::feed::commands::prefs::{FeedLeanAsk, prefer_in};
    let (_dir, state) = state();
    let registry = Registry::shipped();
    let writers = Writers::for_tests();
    {
        let storage = state.storage.lock().unwrap();
        let store = WatchStore::new(&storage, &registry);
        store
            .create(
                &writers.watches,
                &RedactionSecrets,
                &watch("w-c3", "finishes"),
                &Origin::WatchesView,
                NOW,
            )
            .unwrap();
        // A paused watch isn't asked for now: no Commitment.
        store
            .create(
                &writers.watches,
                &RedactionSecrets,
                &watch("w-d4", "stuck"),
                &Origin::WatchesView,
                NOW,
            )
            .unwrap();
        store
            .set_paused(
                &writers.watches,
                &RedactionSecrets,
                &WatchId("w-d4".into()),
                true,
                &Origin::WatchesView,
                NOW + 1,
            )
            .unwrap();
        prefer_in(
            &storage,
            &writers.memory,
            &FeedLeanAsk {
                lean: "more".to_owned(),
                group: "usage".to_owned(),
                folder: None,
                project: None,
                about: None,
            },
            NOW,
        )
        .unwrap()
        .unwrap();
    }
    let ran = super::stated::migrate(&state);
    assert!(ran.ran);
    assert_eq!((ran.watches, ran.prefs), (1, 1));
    assert_eq!(current(&about_user(&state, "commitment")).len(), 1);
    assert_eq!(current(&about_user(&state, "state")).len(), 1);
    let again = super::stated::migrate(&state);
    assert!(!again.ran, "once");
    assert_eq!(about_user(&state, "commitment").len(), 1);
}
