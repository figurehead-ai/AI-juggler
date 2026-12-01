#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::disallowed_methods,
    reason = "a test: it writes a fixture store as the tool does; a failed step fails the test"
)]

//! AJ-E1620: a conversation a tool keeps in a store (`ZCode`'s
//! `cli/db/db.sqlite`, the `OpenCode` family's reader) is followed by its
//! page as a transcript is: its newest turns at once, then only the turns
//! new or grown when its stamp moves, under the same ids; earlier turns by
//! their keys; a store rewritten read again (`reset`), one gone said so.
//! A fixture store in a temporary folder, never a real one.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use rusqlite::Connection;
use serde_json::json;

use super::test_kit::Quiet;
use super::*;
use crate::features::feed::turns::stored_tests::{T0, answer, store, user};

struct Lab {
    _dir: tempfile::TempDir,
    db: PathBuf,
    link: PathBuf,
}

/// A `ZCode` store of one session, two turns of the person's and two of
/// the agent's.
fn lab() -> Lab {
    let dir = tempfile::tempdir().unwrap();
    let cwd = dir.path().join("project");
    std::fs::create_dir_all(&cwd).unwrap();
    let db = store(&dir.path().join("app-lab"), &cwd);
    let link = juggler_adapters::zcode_sessions::session_ref(&db, "sess_lab");
    Lab {
        _dir: dir,
        db,
        link,
    }
}

fn key() -> FeedKey {
    FeedKey {
        account: "acc-z".to_owned(),
        conversation: "sess_lab".to_owned(),
        subagent: None,
    }
}

fn same(path: &Path) -> impl Fn(&FeedKey, &Path) -> Option<PathBuf> + '_ {
    move |_, _| Some(path.to_path_buf())
}

fn words(turn: &dto::TurnInfo) -> String {
    turn.blocks
        .iter()
        .flat_map(|block| std::iter::once(block.text.clone()).chain(block.steps.iter().cloned()))
        .collect::<Vec<_>>()
        .join("\n")
}

fn follow(lab: &Lab, feeds: &Feeds, sink: &Arc<Quiet>) -> ConversationSnapshotInfo {
    feeds.follow(
        key(),
        &lab.link,
        30,
        Arc::clone(sink) as Arc<dyn DeltaSink>,
        8,
        Instant::now(),
    )
}

fn taken(sink: &Quiet) -> Vec<ConversationDeltaInfo> {
    std::mem::take(&mut *sink.0.lock().unwrap())
}

#[test]
fn a_stores_conversation_is_shown_then_followed_by_its_stamp() {
    let lab = lab();
    let feeds = Feeds::default();
    let sink = Arc::new(Quiet::default());
    let snapshot = follow(&lab, &feeds, &sink);
    assert_eq!(snapshot.state, "shown", "{snapshot:?}");
    let speakers: Vec<&str> = snapshot.turns.iter().map(|t| t.speaker.as_str()).collect();
    assert_eq!(speakers, ["you", "assistant", "you", "assistant"]);
    assert!(words(&snapshot.turns[0]).contains("Fix the cart total"));
    assert!(words(&snapshot.turns[3]).contains("round per line"));
    assert_eq!(snapshot.earlier, None, "the session's start");
    assert!(snapshot.turns[3].open, "the last turn may still grow");
    let last = snapshot.turns[3].clone();

    // Nothing written: nothing read, nothing sent.
    feeds.pass(Instant::now(), true, &same(&lab.link));
    assert!(taken(&sink).is_empty());

    // The agent writes on in its turn: that turn, grown, under its id.
    let conn = Connection::open(&lab.db).unwrap();
    answer(
        &conn,
        "m5",
        T0 + 1_820_000,
        &[json!({"type": "text", "text": "Per line, I think: say if not."})],
    );
    feeds.pass(Instant::now(), true, &same(&lab.link));
    let got = taken(&sink);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].kind, "append");
    assert_eq!(got[0].revision, snapshot.revision + 1);
    assert_eq!(got[0].upserts.len(), 1);
    let grown = &got[0].upserts[0];
    assert_eq!(grown.id, last.id, "the same turn");
    assert_eq!(grown.revision, last.revision + 1, "written to once more");
    assert!(words(grown).contains("Per line, I think"));

    // A new request and its answer: two turns, after it.
    user(&conn, "m6", T0 + 1_900_000, "Per line. Go ahead");
    answer(
        &conn,
        "m7",
        T0 + 1_910_000,
        &[json!({"type": "text", "text": "Done: tax rounds per line."})],
    );
    feeds.pass(Instant::now(), true, &same(&lab.link));
    let got = taken(&sink);
    assert_eq!(got.len(), 1, "{got:?}");
    let new: Vec<&str> = got[0].upserts.iter().map(|t| t.speaker.as_str()).collect();
    assert_eq!(new, ["you", "assistant"]);
    assert!(got[0].upserts.iter().all(|t| t.offset > last.offset));
    assert!(got[0].upserts[1].open && !got[0].upserts[0].open);

    // A page that follows it now sees all six, at once.
    let again = follow(&lab, &feeds, &Arc::new(Quiet::default()));
    assert_eq!(again.turns.len(), 6);
    assert_eq!(again.generation, snapshot.generation, "the same ids");
}

#[test]
fn a_stores_earlier_turns_page_back_by_their_keys() {
    let lab = lab();
    let feeds = Feeds::default();
    let sink = Arc::new(Quiet::default());
    let snapshot = feeds.follow(
        key(),
        &lab.link,
        2,
        Arc::clone(&sink) as Arc<dyn DeltaSink>,
        8,
        Instant::now(),
    );
    assert_eq!(snapshot.turns.len(), 2);
    let before = snapshot.earlier.expect("earlier turns are left");
    assert_eq!(before, snapshot.turns[0].offset);
    let page = feeds.earlier(snapshot.subscription.unwrap(), before, 30);
    assert_eq!(page.state, "shown");
    assert_eq!(page.generation, snapshot.generation);
    let speakers: Vec<&str> = page.turns.iter().map(|t| t.speaker.as_str()).collect();
    assert_eq!(speakers, ["you", "assistant"]);
    assert!(page.turns.iter().all(|turn| turn.offset < before));
    assert!(words(&page.turns[0]).contains("Fix the cart total"));
    assert_eq!(page.earlier, None, "the session's start");
}

#[test]
fn a_store_rewritten_is_read_again_and_one_gone_says_so() {
    let lab = lab();
    let feeds = Feeds::default();
    let sink = Arc::new(Quiet::default());
    let snapshot = follow(&lab, &feeds, &sink);
    assert_eq!(snapshot.turns.len(), 4);

    // The engine rewrote the session (its last two messages replaced):
    // the turn read from is no longer there, so it's read again.
    let conn = Connection::open(&lab.db).unwrap();
    conn.execute_batch(
        "DELETE FROM part WHERE message_id IN ('m3', 'm4');
         DELETE FROM message WHERE id IN ('m3', 'm4');",
    )
    .unwrap();
    user(&conn, "m8", T0 + 2_000_000, "Start over on tax");
    feeds.pass(Instant::now(), true, &same(&lab.link));
    let got = taken(&sink);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].kind, "reset");
    let speakers: Vec<&str> = got[0].upserts.iter().map(|t| t.speaker.as_str()).collect();
    assert_eq!(speakers, ["you", "assistant", "you"]);
    assert_ne!(got[0].generation, snapshot.generation, "a new read");

    // The store deleted: what the page shows stays, and it says so.
    drop(conn);
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", lab.db.display()));
    }
    feeds.pass(Instant::now(), true, &same(&lab.link));
    let got = taken(&sink);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].status.as_deref(), Some("gone"));
    assert!(got[0].upserts.is_empty());
}

#[test]
fn a_key_in_a_stores_turn_is_shown_redacted() {
    let lab = lab();
    let conn = Connection::open(&lab.db).unwrap();
    user(
        &conn,
        "m9",
        T0 + 3_000_000,
        "Use the key sk-ant-api03-abcdefghijklmnop for it",
    );
    drop(conn);
    let snapshot = follow(&lab, &Feeds::default(), &Arc::new(Quiet::default()));
    let last = snapshot.turns.last().unwrap();
    let text = words(last);
    // The message never prints the value (CodeQL: a secret in a log).
    assert!(
        !text.contains("abcdefghijklmnop"),
        "a test secret leaked into the shown text"
    );
    assert!(last.redacted >= 1);
}

#[test]
fn a_store_link_wakes_on_its_store_and_log_by_name() {
    let names = watch::watched_names(Path::new("/w/.zcode/cli/db/db.sqlite#sess_1"));
    assert_eq!(names, ["db.sqlite", "db.sqlite-wal"]);
    let names = watch::watched_names(Path::new("/w/s.jsonl"));
    assert_eq!(names, ["s.jsonl"]);
}

#[test]
fn find_on_a_stores_page_finds_in_its_turns_newest_first() {
    let lab = lab();
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().join("data"));
    let feeds = Feeds::default();
    let snapshot = follow(&lab, &feeds, &Arc::new(Quiet::default()));
    let (subscription, generation) = (snapshot.subscription.unwrap(), snapshot.generation);
    let page = find::find_impl(&state, &feeds, subscription, generation, "tax", None);
    assert_eq!(page.state, "shown");
    let offsets: Vec<u64> = page.hits.iter().map(|hit| hit.offset).collect();
    // "Round the tax too" and the question back: the newest first, each
    // at its turn's key.
    assert_eq!(
        offsets,
        [snapshot.turns[3].offset, snapshot.turns[2].offset]
    );
    assert_eq!(page.hits[1].snippet, "Round the tax too");
    assert_eq!(page.further, None, "the session's start");
    // A call's line is searched too ("ran \"cargo test\"").
    let calls = find::find_impl(&state, &feeds, subscription, generation, "cargo test", None);
    assert_eq!(calls.hits.len(), 1);
    assert_eq!(calls.hits[0].offset, snapshot.turns[1].offset);
    // Before a turn: only the earlier ones.
    let earlier = find::find_impl(
        &state,
        &feeds,
        subscription,
        generation,
        "tax",
        Some(snapshot.turns[3].offset),
    );
    let offsets: Vec<u64> = earlier.hits.iter().map(|hit| hit.offset).collect();
    assert_eq!(offsets, [snapshot.turns[2].offset]);
}
