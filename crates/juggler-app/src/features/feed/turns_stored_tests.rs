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

pub(crate) fn add(conn: &Connection, id: &str, at: i64, data: &Value, parts: &[Value]) {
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

pub(crate) fn user(conn: &Connection, id: &str, at: i64, words: &str) {
    add(
        conn,
        id,
        at,
        &json!({"role": "user", "time": {"created": at},
                "semantics": {"kind": "user_prompt", "uiVisibility": "visible"}}),
        &[json!({"type": "text", "text": words})],
    );
}

pub(crate) fn answer(conn: &Connection, id: &str, at: i64, parts: &[Value]) {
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

pub(crate) fn tool(name: &str, input: &Value, metadata: &Value) -> Value {
    json!({"type": "tool", "tool": name, "callID": "c",
           "state": {"status": "completed", "input": input, "metadata": metadata,
                     "output": "never read", "time": {"start": 1, "end": 2}}})
}

pub(crate) const T0: i64 = 1_795_000_000_000;

/// A `ZCode` App's folder whose store holds one session of two turns: a
/// fix (an edit of 4 lines added and 1 removed, `cargo test` passing, the
/// reply), then a question back. AJ-E1620's followed-page tests share it.
pub(crate) fn store(state_dir: &Path, cwd: &Path) -> PathBuf {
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

pub(super) struct Lab {
    _dir: tempfile::TempDir,
    pub(super) state: Arc<AppState>,
    pub(super) reference: PathBuf,
}

/// A lab of one App, `account` of `adapter`'s tool `harness`, whose folder
/// `make` fills (given it and the project folder) and returns the
/// conversation's link; the App's conversations indexed by the real
/// adapter. AJ-E1616's Muse tests share it.
pub(super) fn lab_of(
    adapter: juggler_adapter::SharedAdapter,
    harness: &str,
    account: &str,
    make: impl FnOnce(&Path, &Path) -> PathBuf,
) -> Lab {
    let (dir, root, cwd) = crate::test_support::lab_folder();
    let folder = root.join("app-lab");
    let reference = make(&folder, &cwd);
    let state = crate::test_support::state_with(root.join("data"), vec![adapter]);
    state
        .storage
        .lock()
        .unwrap()
        .accounts()
        .insert(&crate::test_support::account(
            account, harness, "Lab App", folder,
        ))
        .unwrap();
    crate::features::conversations::refresh_impl(&state).unwrap();
    Lab {
        _dir: dir,
        state,
        reference,
    }
}

fn lab() -> Lab {
    lab_of(
        Arc::new(juggler_adapters::ZCodeAdapter::new()),
        juggler_adapters::ZCODE_ID,
        "acc-z",
        |folder, cwd| {
            juggler_adapters::zcode_sessions::session_ref(&store(folder, cwd), "sess_lab")
        },
    )
}

/// The feed's posts of conversation `id`.
pub(super) fn posts_of(state: &Arc<AppState>, id: &str) -> Vec<FeedItemInfo> {
    let request = PageRequest {
        cursor: None,
        limit: Some(30),
    };
    super::super::commands::feed_page_impl(state, &request, &FeedFiltersInfo::default())
        .unwrap()
        .items
        .into_iter()
        .filter(|item| item.target.conversation_id.as_deref() == Some(id))
        .collect()
}

fn posts(state: &Arc<AppState>) -> Vec<FeedItemInfo> {
    posts_of(state, "sess_lab")
}

/// What both labs' two turns say, read as a transcript's: the fix
/// (`Fix the cart total`, its reply, one command that ran tests, `tools`,
/// its tests fact `tests`, ending at `done_ms`), then the question back.
pub(super) fn two_turns(lab: &Lab, tests: Option<&str>, tools: &[(&str, u32)], done_ms: i64) {
    let ends = super::whole(&lab.reference).expect("the link reads as a transcript");
    assert_eq!(ends.len(), 2);
    let fix = &ends[0].facts;
    assert_eq!(fix.request.as_deref(), Some("Fix the cart total"));
    assert_eq!(fix.said.as_deref(), Some("Fixed the cart total."));
    assert_eq!(fix.tests.as_deref(), tests);
    assert_eq!(
        (fix.commands, fix.commands_failed, fix.test_runs),
        (1, 0, 1)
    );
    let have: Vec<(&str, u32)> = fix
        .tools
        .iter()
        .map(|t| (t.tool.as_str(), t.calls))
        .collect();
    assert_eq!(have, tools);
    assert_eq!(ends[0].at_ms, done_ms, "the answer's own completion");
    let ask = &ends[1].facts;
    assert_eq!(
        ask.question.as_deref(),
        Some("Should tax round per line or on the total?")
    );
    assert!(ends[1].last && ends[1].on_words);
}

/// Both labs' posts: two finished turns of `provider`, the fix's at
/// `done_ms` with its diff stat (`src/cart.rs`, 4 added, 1 removed).
pub(super) fn two_posts(lab: &Lab, id: &str, provider: &str, done_ms: i64) {
    let posts = posts_of(&lab.state, id);
    assert_eq!(posts.len(), 2, "one post per turn that ended: {posts:#?}");
    let (ask, fix) = (&posts[0], &posts[1]);
    for post in [ask, fix] {
        assert_eq!(post.kind, "finished");
        assert!(post.author.turn_ends, "its adapter declares them");
        assert_eq!(post.author.provider.as_deref(), Some(provider));
    }
    assert_eq!(fix.at_ms, done_ms);
    assert!(fix.facts.turn.is_some(), "the turn's facts");
    let changes = fix.facts.changes.as_ref().expect("the diff stat");
    assert_eq!(changes.names, ["src/cart.rs"]);
    assert_eq!((changes.added, changes.removed), (Some(4), Some(1)));
    assert!(ask.facts.turn.as_ref().unwrap().question.is_some());
}

/// The review and the summary read the fix that ended at `done_ms`.
pub(super) fn review_and_summary(lab: &Lab, account: &str, id: &str, done_ms: i64) {
    let ask = crate::features::review::dto::ReviewAsk {
        account_id: Some(account.into()),
        conversation_id: Some(id.into()),
        until_ms: Some(done_ms),
        ..crate::features::review::dto::ReviewAsk::default()
    };
    let read = crate::features::review::read::read(&lab.state, &ask);
    assert_eq!(read.review.state, "shown", "{:?}", read.review);
    assert!(read.reply.starts_with("Fixed the cart total"));
    let view = crate::features::feed::line::read_at(&lab.reference, Some(done_ms), None, None)
        .expect("the summary's reading of it");
    assert_eq!(view.request, "Fix the cart total");
}

#[test]
fn a_stores_turns_have_their_facts_as_a_transcripts_do() {
    // A runner's exit, results first.
    two_turns(
        &lab(),
        Some("passed"),
        &[("Edit", 1), ("Bash", 1)],
        T0 + 11_000,
    );
}

#[test]
fn a_zcode_session_is_turn_posts_with_their_facts_and_diff_stat() {
    let lab = lab();
    two_posts(&lab, "sess_lab", "zcode", T0 + 11_000);
    let fix = &posts(&lab.state)[1];
    assert_eq!(
        fix.facts.turn.as_ref().unwrap().tests.as_deref(),
        Some("passed")
    );
}

#[test]
fn the_review_reads_a_stores_turn_too() {
    review_and_summary(&lab(), "acc-z", "sess_lab", T0 + 11_000);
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
