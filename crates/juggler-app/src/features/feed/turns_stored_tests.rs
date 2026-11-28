#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::disallowed_methods,
    reason = "a test: it writes a fixture store as the tool does; a failed step fails the test"
)]

//! AJ-E3705 Part C: a conversation a tool keeps in a store (`ZCode`'s
//! `cli/db/db.sqlite`) is its turns in the feed, each a post with what
//! the turn was, read by the same reader a transcript's are (its link
//! taken as a file is): a fixture store built here, indexed by the real
//! adapter. Lab files only (a temporary folder), never a real store.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use rusqlite::{Connection, params};
use serde_json::{Value, json};

use crate::features::feed::dto::{FeedFiltersInfo, FeedItemInfo};
use crate::paging::PageRequest;
use crate::state::AppState;

fn add(conn: &Connection, id: &str, at: i64, data: &Value, parts: &[Value]) {
    conn.execute(
        "INSERT INTO message (id, session_id, time_created, time_updated, data)
         VALUES (?1, 'sess_lab', ?2, ?2, ?3)",
        params![id, at, data.to_string()],
    )
    .unwrap();
    for (n, part) in parts.iter().enumerate() {
        conn.execute(
            "INSERT INTO part (id, message_id, session_id, time_created, time_updated, data)
             VALUES (?1, ?2, 'sess_lab', ?3, ?3, ?4)",
            params![format!("{id}_{n}"), id, at, part.to_string()],
        )
        .unwrap();
    }
}

fn user(conn: &Connection, id: &str, at: i64, words: &str) {
    add(
        conn,
        id,
        at,
        &json!({"role": "user", "time": {"created": at},
                "semantics": {"kind": "user_prompt", "uiVisibility": "visible"}}),
        &[json!({"type": "text", "text": words})],
    );
}

fn answer(conn: &Connection, id: &str, at: i64, parts: &[Value]) {
    add(
        conn,
        id,
        at,
        &json!({"role": "assistant", "time": {"created": at, "completed": at + 1_000},
                "modelId": "glm-5.3", "finish": "stop",
                "semantics": {"kind": "assistant_response", "uiVisibility": "visible"}}),
        parts,
    );
}

fn tool(name: &str, input: &Value, metadata: &Value) -> Value {
    json!({"type": "tool", "tool": name, "callID": "c",
           "state": {"status": "completed", "input": input, "metadata": metadata,
                     "output": "never read", "time": {"start": 1, "end": 2}}})
}

const T0: i64 = 1_795_000_000_000;

/// A `ZCode` App's folder whose store holds one session of two turns: a
/// fix (an edit of 4 lines added and 1 removed, `cargo test` passing, the
/// reply), then a question back.
fn store(state_dir: &Path, cwd: &Path) -> PathBuf {
    let db = juggler_adapters::zcode::db_path_of(state_dir);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    let conn = Connection::open(&db).unwrap();
    conn.pragma_update(None, "journal_mode", "WAL").unwrap();
    conn.execute_batch(
        "CREATE TABLE session (id TEXT PRIMARY KEY, project_id TEXT, parent_id TEXT,
             directory TEXT NOT NULL, title TEXT, version TEXT, time_created INTEGER NOT NULL,
             time_updated INTEGER NOT NULL, time_archived INTEGER, task_type TEXT);
         CREATE TABLE model_usage (id TEXT PRIMARY KEY, session_id TEXT, model_id TEXT,
             status TEXT, started_at INTEGER, input_tokens INTEGER, output_tokens INTEGER,
             reasoning_tokens INTEGER, cache_creation_input_tokens INTEGER,
             cache_read_input_tokens INTEGER);
         CREATE TABLE message (id TEXT PRIMARY KEY, session_id TEXT NOT NULL,
             time_created INTEGER NOT NULL, time_updated INTEGER NOT NULL, data TEXT NOT NULL,
             sequence INTEGER);
         CREATE TABLE part (id TEXT PRIMARY KEY, message_id TEXT NOT NULL, session_id TEXT NOT NULL,
             time_created INTEGER NOT NULL, time_updated INTEGER NOT NULL, data TEXT NOT NULL,
             sequence INTEGER);",
    )
    .unwrap();
    conn.execute(
        "INSERT INTO session (id, directory, title, version, time_created, time_updated, task_type)
         VALUES ('sess_lab', ?1, 'Cart total', '0.16.9', ?2, ?3, 'interactive')",
        params![cwd.to_string_lossy(), T0, T0 + 3_600_000],
    )
    .unwrap();
    let file = cwd.join("src/cart.rs");
    user(&conn, "m1", T0, "Fix the cart total");
    answer(
        &conn,
        "m2",
        T0 + 10_000,
        &[
            tool(
                "Edit",
                &json!({"file_path": file, "old_string": "a", "new_string": "b"}),
                &json!({"display": {"additions": 4, "deletions": 1}}),
            ),
            tool("Bash", &json!({"command": "cargo test"}), &json!({})),
            json!({"type": "text", "text": "Fixed the cart total. The tests pass."}),
        ],
    );
    user(&conn, "m3", T0 + 1_800_000, "Round the tax too");
    answer(
        &conn,
        "m4",
        T0 + 1_810_000,
        &[json!({"type": "text", "text": "Should tax round per line or on the total?"})],
    );
    db
}

struct Lab {
    _dir: tempfile::TempDir,
    state: Arc<AppState>,
    reference: PathBuf,
}

fn lab() -> Lab {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let cwd = root.join("Dev/shop");
    std::fs::create_dir_all(&cwd).unwrap();
    let folder = root.join("zcode-lab");
    let db = store(&folder, &cwd);
    let state = crate::test_support::state_with(
        root.join("data"),
        vec![Arc::new(juggler_adapters::ZCodeAdapter::new())],
    );
    state
        .storage
        .lock()
        .unwrap()
        .accounts()
        .insert(&crate::test_support::account(
            "acc-z",
            juggler_adapters::ZCODE_ID,
            "ZCode lab",
            folder,
        ))
        .unwrap();
    crate::features::conversations::refresh_impl(&state).unwrap();
    Lab {
        _dir: dir,
        state,
        reference: juggler_adapters::zcode_sessions::session_ref(&db, "sess_lab"),
    }
}

fn posts(state: &Arc<AppState>) -> Vec<FeedItemInfo> {
    let request = PageRequest {
        cursor: None,
        limit: Some(30),
    };
    super::super::commands::feed_page_impl(state, &request, &FeedFiltersInfo::default())
        .unwrap()
        .items
        .into_iter()
        .filter(|item| item.target.conversation_id.as_deref() == Some("sess_lab"))
        .collect()
}

#[test]
fn a_stores_turns_have_their_facts_as_a_transcripts_do() {
    let lab = lab();
    let ends = super::whole(&lab.reference).expect("the store's link reads as a transcript");
    assert_eq!(ends.len(), 2);
    let fix = &ends[0].facts;
    assert_eq!(fix.request.as_deref(), Some("Fix the cart total"));
    assert_eq!(fix.said.as_deref(), Some("Fixed the cart total."));
    assert_eq!(
        fix.tests.as_deref(),
        Some("passed"),
        "a runner's exit, results first"
    );
    assert_eq!(
        (fix.commands, fix.commands_failed, fix.test_runs),
        (1, 0, 1)
    );
    let tools: Vec<(&str, u32)> = fix
        .tools
        .iter()
        .map(|t| (t.tool.as_str(), t.calls))
        .collect();
    assert_eq!(tools, [("Edit", 1), ("Bash", 1)]);
    assert_eq!(ends[0].at_ms, T0 + 11_000, "the answer's own completion");
    let ask = &ends[1].facts;
    assert_eq!(
        ask.question.as_deref(),
        Some("Should tax round per line or on the total?")
    );
    assert!(ends[1].last && ends[1].on_words);
}

#[test]
fn a_zcode_session_is_turn_posts_with_their_facts_and_diff_stat() {
    let lab = lab();
    let posts = posts(&lab.state);
    assert_eq!(posts.len(), 2, "one post per turn that ended: {posts:#?}");
    let (ask, fix) = (&posts[0], &posts[1]);
    for post in [ask, fix] {
        assert_eq!(post.kind, "finished");
        assert!(post.author.turn_ends, "its adapter declares them");
        assert_eq!(post.author.provider.as_deref(), Some("zcode"));
    }
    assert_eq!(fix.at_ms, T0 + 11_000);
    let turn = fix.facts.turn.as_ref().expect("the turn's facts");
    assert_eq!(turn.tests.as_deref(), Some("passed"));
    let changes = fix.facts.changes.as_ref().expect("the diff stat");
    assert_eq!(changes.names, ["src/cart.rs"]);
    assert_eq!((changes.added, changes.removed), (Some(4), Some(1)));
    assert!(ask.facts.turn.as_ref().unwrap().question.is_some());
}

#[test]
fn the_review_reads_a_stores_turn_too() {
    let lab = lab();
    let ask = crate::features::review::dto::ReviewAsk {
        account_id: Some("acc-z".into()),
        conversation_id: Some("sess_lab".into()),
        until_ms: Some(T0 + 11_000),
        ..crate::features::review::dto::ReviewAsk::default()
    };
    let read = crate::features::review::read::read(&lab.state, &ask);
    assert_eq!(read.review.state, "shown", "{:?}", read.review);
    assert!(read.reply.starts_with("Fixed the cart total"));
    let view = crate::features::feed::line::read_at(&lab.reference, Some(T0 + 11_000), None, None)
        .expect("the summary's reading of it");
    assert_eq!(view.request, "Fix the cart total");
}

#[test]
fn with_last_messages_off_no_store_is_read_for_its_words() {
    let _alone = super::FORGETTING
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let lab = lab();
    lab.state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set(
            crate::features::conversations::last_messages::SETTING_KEY,
            "0",
        )
        .unwrap();
    let posts = posts(&lab.state);
    assert_eq!(posts.len(), 1, "the honest fallback: {posts:#?}");
    assert_eq!(posts[0].kind, "worked");
    assert!(posts[0].facts.turn.is_none());
}
