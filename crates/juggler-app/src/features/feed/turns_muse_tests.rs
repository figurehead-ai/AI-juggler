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

use super::stored_tests::{Lab, lab_of, review_and_summary, two_posts, two_turns};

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

fn lab() -> Lab {
    lab_of(
        Arc::new(juggler_adapters::MuseAdapter::new()),
        juggler_adapters::MUSE_ID,
        "acc-m",
        |folder, cwd| juggler_adapters::muse_sessions::session_ref(&log(folder, cwd), SID),
    )
}

const DONE_MS: i64 = (T0 + 11 * S) / 1_000;

#[test]
fn a_muse_sessions_turns_have_their_facts_as_a_transcripts_do() {
    // R2: the run counted, no command called failed, and with its exit
    // not read and the words not saying, never "passed".
    two_turns(&lab(), None, &[("edit_file", 1), ("bash", 1)], DONE_MS);
}

#[test]
fn a_muse_session_is_turn_posts_with_their_facts_and_diff_stat() {
    two_posts(&lab(), SID, "muse-code", DONE_MS);
}

#[test]
fn the_review_and_the_summary_read_a_muse_turn_too() {
    review_and_summary(&lab(), "acc-m", SID, DONE_MS);
}
