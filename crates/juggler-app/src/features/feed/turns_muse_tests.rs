#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::disallowed_methods,
    reason = "a test: it writes a fixture log and index as Muse does; a failed step fails the test"
)]

//! AJ-E1616: a Muse Code session (its log, `sessions/…/<id>/session.jsonl`,
//! listed in its `session-index.db`) is its turns in the feed, each a post
//! with what the turn was, read by the same reader a transcript's are:
//! a fixture log in Muse 1.4.25's envelope, indexed by the real adapter.
//! Lab files only (a temporary folder), never a real log.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value, json};

use crate::features::feed::dto::{FeedFiltersInfo, FeedItemInfo};
use crate::paging::PageRequest;
use crate::state::AppState;

const SID: &str = "01a2f000-0000-7000-8000-00000000lab1";
/// Epoch µs, as Muse records.
const T0: i64 = 1_796_000_000_000_000;
const S: i64 = 1_000_000;

fn envelope(seq: u64, at_us: i64, payload_type: &str, payload: Value) -> String {
    json!({
        "schema_version": 1, "id": format!("rec-{seq}"),
        "stream": {"kind": "session", "id": SID}, "sequence": seq, "recorded_at": at_us,
        "record_type": "event", "durability": "durable", "causation_id": null,
        "payload_type": payload_type, "payload_schema_version": 1, "payload": payload,
    })
    .to_string()
}

fn request(seq: u64, at_us: i64, words: &str) -> String {
    envelope(
        seq,
        at_us,
        "runtime.user_intent.accepted",
        json!({"intent_id": format!("i{seq}"), "source_session_id": SID, "surface": "main",
               "semantic_kind": {"kind": "chat"},
               "refill_blocks": [{"kind": "text", "text": words}],
               "model_messages": [{"content": [{"kind": "text", "text": words}]}],
               "bindings": [], "delivery_policy": "session_current", "wake_policy": "start_once"}),
    )
}

fn event(seq: u64, at_us: i64, kind: &str, event: Value) -> String {
    envelope(
        seq,
        at_us,
        "runtime.session",
        json!({"kind": kind, "run_id": "run-1", "task_id": format!("t{seq}"), "event": event}),
    )
}

/// A Muse App's folder whose log holds one session of two turns: a fix
/// (an edit of 4 lines added and 1 removed, `cargo test` run, the reply),
/// then a question back.
fn log(state_dir: &Path, cwd: &Path) -> PathBuf {
    let data = juggler_adapters::muse::data_of(state_dir);
    let path = data.join(format!("sessions/2026/11/30/{SID}/session.jsonl"));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let file = cwd.join("src/cart.rs");
    let lines = [
        request(1, T0, "Fix the cart total"),
        event(
            2,
            T0 + S,
            "run",
            json!({"kind": "assistant_tool_calls_committed", "tool_presentations": [], "tool_calls": [
                {"id": "call_e1", "call_id": "call_e1", "name": "edit_file",
                 "args": json!({"path": file, "old_text": "a", "new_text": "b"}).to_string()},
                {"id": "call_b1", "call_id": "call_b1", "name": "bash",
                 "args": json!({"command": "cargo test"}).to_string()}]}),
        ),
        event(
            3,
            T0 + 2 * S,
            "task",
            json!({"kind": "tool_output_ref", "availability": "available", "output_ref": {
                "id": "o1", "kind": "tool_patch", "uri": null, "media_type": "application/json",
                "byte_len": 412, "digest": "sha256:00", "path": "/made/up/call_e1-tool_patch.json",
                "patch_summary": {"files": 1, "added": 4, "removed": 1}}}),
        ),
        event(
            4,
            T0 + 3 * S,
            "run",
            json!({"kind": "tool_result_batch_committed", "batch_id": "b1", "last_primary": null,
                   "results": [{"tool_call_id": "call_e1", "tool_call_index": 0, "text": "never read"},
                               {"tool_call_id": "call_b1", "tool_call_index": 1, "text": "never read"}]}),
        ),
        event(
            5,
            T0 + 10 * S,
            "run",
            json!({"kind": "assistant_message_committed", "message_id": "m1", "response_id": "r1",
                   "text": "Fixed the cart total."}),
        ),
        event(
            6,
            T0 + 11 * S,
            "run",
            json!({"kind": "terminal", "terminal": "completed", "reason": null, "turn_duration_ms": 11000}),
        ),
        request(7, T0 + 1_800 * S, "Round the tax too"),
        event(
            8,
            T0 + 1_810 * S,
            "run",
            json!({"kind": "assistant_message_committed", "message_id": "m2", "response_id": "r2",
                   "text": "Should tax round per line or on the total?"}),
        ),
        event(
            9,
            T0 + 1_811 * S,
            "run",
            json!({"kind": "terminal", "terminal": "completed", "reason": null, "turn_duration_ms": 1000}),
        ),
    ];
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    // The index, in the schema read (version 1, the columns read).
    let index = juggler_adapters::muse_sessions::index_of(&data);
    let conn = rusqlite::Connection::open(&index).unwrap();
    conn.execute_batch(
        "CREATE TABLE schema_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
         INSERT INTO schema_meta VALUES ('schema_version', '1');
         CREATE TABLE sessions (session_id TEXT PRIMARY KEY, session_log_path TEXT NOT NULL,
             workspace_root TEXT, title TEXT NOT NULL, first_user_prompt TEXT,
             created_at_us INTEGER, updated_at_us INTEGER, status TEXT NOT NULL,
             msp_kind TEXT, msp_parent_session_id TEXT);",
    )
    .unwrap();
    conn.execute(
        "INSERT INTO sessions VALUES (?1, ?2, ?3, 'Cart total', 'Fix the cart total', ?4, ?5, 'valid', 'root', NULL)",
        rusqlite::params![SID, path.to_string_lossy(), cwd.to_string_lossy(), T0, T0 + 1_811 * S],
    )
    .unwrap();
    index
}

struct Lab {
    _dir: tempfile::TempDir,
    state: Arc<AppState>,
    reference: PathBuf,
}

fn lab() -> Lab {
    let (dir, root, cwd) = crate::test_support::lab_folder();
    let folder = root.join("muse-lab");
    let index = log(&folder, &cwd);
    let state = crate::test_support::state_with(
        root.join("data"),
        vec![Arc::new(juggler_adapters::MuseAdapter::new())],
    );
    state
        .storage
        .lock()
        .unwrap()
        .accounts()
        .insert(&crate::test_support::account(
            "acc-m",
            juggler_adapters::MUSE_ID,
            "Muse lab",
            folder,
        ))
        .unwrap();
    crate::features::conversations::refresh_impl(&state).unwrap();
    Lab {
        _dir: dir,
        state,
        reference: juggler_adapters::muse_sessions::session_ref(&index, SID),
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
        .filter(|item| item.target.conversation_id.as_deref() == Some(SID))
        .collect()
}

const DONE_MS: i64 = (T0 + 11 * S) / 1_000;

#[test]
fn a_muse_sessions_turns_have_their_facts_as_a_transcripts_do() {
    let lab = lab();
    let ends = super::whole(&lab.reference).expect("the log's link reads as a transcript");
    assert_eq!(ends.len(), 2);
    let fix = &ends[0].facts;
    assert_eq!(fix.request.as_deref(), Some("Fix the cart total"));
    assert_eq!(fix.said.as_deref(), Some("Fixed the cart total."));
    assert_eq!(
        (fix.commands, fix.commands_failed, fix.test_runs),
        (1, 0, 1),
        "the run counted, no command called failed (R2)"
    );
    assert_eq!(
        fix.tests, None,
        "the exit isn't read and the words don't say: never 'passed'"
    );
    let tools: Vec<(&str, u32)> = fix
        .tools
        .iter()
        .map(|t| (t.tool.as_str(), t.calls))
        .collect();
    assert_eq!(tools, [("edit_file", 1), ("bash", 1)]);
    assert_eq!(ends[0].at_ms, DONE_MS, "its terminal");
    assert_eq!(
        ends[1].facts.question.as_deref(),
        Some("Should tax round per line or on the total?")
    );
    assert!(ends[1].last && ends[1].on_words);
}

#[test]
fn a_muse_session_is_turn_posts_with_their_facts_and_diff_stat() {
    let lab = lab();
    let posts = posts(&lab.state);
    assert_eq!(posts.len(), 2, "one post per turn that ended: {posts:#?}");
    let (ask, fix) = (&posts[0], &posts[1]);
    for post in [ask, fix] {
        assert_eq!(post.kind, "finished");
        assert!(post.author.turn_ends, "its adapter declares them");
        assert_eq!(post.author.provider.as_deref(), Some("muse-code"));
    }
    assert_eq!(fix.at_ms, DONE_MS);
    let changes = fix.facts.changes.as_ref().expect("the diff stat");
    assert_eq!(changes.names, ["src/cart.rs"]);
    assert_eq!((changes.added, changes.removed), (Some(4), Some(1)));
    assert!(ask.facts.turn.as_ref().unwrap().question.is_some());
}

#[test]
fn the_review_and_the_summary_read_a_muse_turn_too() {
    let lab = lab();
    let ask = crate::features::review::dto::ReviewAsk {
        account_id: Some("acc-m".into()),
        conversation_id: Some(SID.into()),
        until_ms: Some(DONE_MS),
        ..crate::features::review::dto::ReviewAsk::default()
    };
    let read = crate::features::review::read::read(&lab.state, &ask);
    assert_eq!(read.review.state, "shown", "{:?}", read.review);
    assert!(read.reply.starts_with("Fixed the cart total"));
    let view = crate::features::feed::line::read_at(&lab.reference, Some(DONE_MS), None, None)
        .expect("the summary's reading of it");
    assert_eq!(view.request, "Fix the cart total");
}
