//! AJ-E1619: Hermes Agent's turns from its store, read-only, as the feed,
//! the turn review and the summary read them. A store in the schema of
//! Hermes' MIT source at 422ad186 (`hermes_fixture`, schema 33), its rows
//! as `append_message` writes them and its tools' results as
//! `tools/terminal_tool_result.py` and `tools/file_tools.py` give them;
//! Hermes isn't installed on this Mac, so the sign-in sitting (AJ-E1612,
//! after the install) confirms them on a lab session. Every value made up.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    clippy::disallowed_methods,
    reason = "test crates are pragmatic by policy (QUALITY.md §2); it writes Hermes' store as Hermes does"
)]

mod hermes_fixture;

use std::path::Path;

use juggler_adapter::stored_turns::{
    StoredCall, StoredPart, StoredSpeaker, StoredTurns, StoredWindow,
};
use juggler_adapter::{Capabilities, ToolIdentity, ToolTranscripts};
use juggler_adapters::{HermesAdapter, hermes_sessions, stored_turns};
use rusqlite::{Connection, params};
use serde_json::json;

const T0: f64 = 1_795_000_000.0;

fn row(
    conn: &Connection,
    role: &str,
    content: Option<&str>,
    calls: Option<&serde_json::Value>,
    call_id: Option<&str>,
    at: f64,
) {
    conn.execute(
        "INSERT INTO messages (session_id, role, content, tool_calls, tool_call_id, timestamp)
         VALUES ('s1', ?1, ?2, ?3, ?4, ?5)",
        params![role, content, calls.map(ToString::to_string), call_id, at],
    )
    .unwrap();
}

fn call(id: &str, name: &str, args: serde_json::Value) -> serde_json::Value {
    json!({"id": id, "type": "function", "function": {"name": name, "arguments": args.to_string()}})
}

fn result(conn: &Connection, id: &str, content: serde_json::Value, at: f64) {
    row(conn, "tool", Some(&content.to_string()), None, Some(id), at);
}

/// A session: the fixture's first prompt, a fix (a build that exits 1, a
/// patch, a test run, a task list, a commit), then a push.
fn session(home: &Path) -> std::path::PathBuf {
    hermes_fixture::add_session_at(home, "s1", Path::new("/w"), "Cart", T0, None);
    let conn = Connection::open(hermes_fixture::store(home)).unwrap();
    row(&conn, "assistant", Some("Hello."), None, None, T0 + 1.0);
    row(
        &conn,
        "user",
        Some("Fix the cart total"),
        None,
        None,
        T0 + 10.0,
    );
    row(
        &conn,
        "assistant",
        Some(""),
        Some(&json!([call(
            "c1",
            "terminal",
            json!({"command": "cargo build"})
        )])),
        None,
        T0 + 11.0,
    );
    result(
        &conn,
        "c1",
        json!({"output": "error[E0425]", "exit_code": 1, "error": null}),
        T0 + 12.0,
    );
    row(
        &conn,
        "assistant",
        None,
        Some(&json!([
            call(
                "c2",
                "patch",
                json!({"path": "/w/src/cart.rs", "old_string": "a", "new_string": "b"})
            ),
            call("c3", "terminal", json!({"command": "cargo test"})),
            call(
                "c4",
                "todo_list",
                json!({"todos": [
                {"id": "1", "content": "fix", "status": "completed"},
                {"id": "2", "content": "push", "status": "pending"}]})
            ),
        ])),
        None,
        T0 + 13.0,
    );
    result(
        &conn,
        "c2",
        json!({"success": true, "diff": "--- a/src/cart.rs\n+++ b/src/cart.rs\n@@ -1 +1,2 @@\n-a\n+b\n+c\n",
               "files_modified": ["/w/src/cart.rs"]}),
        T0 + 14.0,
    );
    result(
        &conn,
        "c3",
        json!({"output": "test result: ok", "exit_code": 0, "error": null}),
        T0 + 15.0,
    );
    result(&conn, "c4", json!({"todos": [], "revision": 1}), T0 + 16.0);
    row(
        &conn,
        "assistant",
        Some("Fixed the cart total."),
        Some(&json!([call(
            "c5",
            "terminal",
            json!({"command": "git commit -m 'Fix the cart total'"})
        )])),
        None,
        T0 + 17.0,
    );
    result(
        &conn,
        "c5",
        json!({"output": "[main a1b2c3d] Fix the cart total\n 1 file changed", "exit_code": 0, "error": null}),
        T0 + 18.0,
    );
    // The engine's own row, and a rewound one: neither is the conversation.
    row(&conn, "session_meta", Some("{}"), None, None, T0 + 19.0);
    row(&conn, "user", Some("rewound away"), None, None, T0 + 20.0);
    conn.execute(
        "UPDATE messages SET active = 0 WHERE content = 'rewound away'",
        [],
    )
    .unwrap();
    row(&conn, "user", Some("Push it"), None, None, T0 + 100.0);
    row(
        &conn,
        "assistant",
        None,
        Some(&json!([call(
            "c6",
            "terminal",
            json!({"command": "git push"})
        )])),
        None,
        T0 + 101.0,
    );
    hermes_sessions::session_ref(&hermes_fixture::store(home), "s1")
}

fn said(read: &StoredTurns) -> Vec<(StoredSpeaker, String)> {
    read.turns
        .iter()
        .map(|turn| {
            let text = turn
                .parts
                .iter()
                .map(|part| match part {
                    StoredPart::Words(words) => words.clone(),
                    StoredPart::Call(call) => format!(
                        "[{}{}]",
                        call.line,
                        if call.failed { " failed" } else { "" }
                    ),
                    StoredPart::Limit(_) => "[limit]".to_owned(),
                })
                .collect::<Vec<_>>()
                .join(" ");
            (turn.speaker, text)
        })
        .collect()
}

fn calls(read: &StoredTurns, turn: usize) -> Vec<&StoredCall> {
    read.turns[turn]
        .parts
        .iter()
        .filter_map(|part| match part {
            StoredPart::Call(call) => Some(&**call),
            StoredPart::Words(_) | StoredPart::Limit(_) => None,
        })
        .collect()
}

#[test]
fn a_hermes_sessions_turns_come_from_its_store_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let reference = session(dir.path());
    let store = hermes_fixture::store(dir.path());
    let before = std::fs::read(&store).unwrap();
    let adapter = HermesAdapter::new();
    assert!(adapter.capabilities().contains(Capabilities::STORED_TURNS));
    let read = adapter
        .stored_turns(&reference, StoredWindow::Last)
        .unwrap();
    assert_eq!(
        said(&read),
        [
            (StoredSpeaker::You, "first prompt of s1".to_owned()),
            (StoredSpeaker::Assistant, "Hello.".to_owned()),
            (StoredSpeaker::You, "Fix the cart total".to_owned()),
            (
                StoredSpeaker::Assistant,
                "[ran \"cargo build\" failed] [Edit src/cart.rs] [ran \"cargo test\"] [updated the task list] Fixed the cart total. [ran \"git commit -m 'Fix the cart total'\"]"
                    .to_owned()
            ),
            (StoredSpeaker::You, "Push it".to_owned()),
            (StoredSpeaker::Assistant, "[ran \"git push\"]".to_owned()),
        ],
        "the engine's row and a rewound one aren't read"
    );
    let fix = calls(&read, 3);
    assert!(fix[0].failed && fix[0].done, "exit_code 1");
    assert_eq!(fix[1].changed, ["/w/src/cart.rs"]);
    assert_eq!(
        fix[1].lines.map(|l| (l.added, l.removed)),
        Some((2, 1)),
        "its diff's lines"
    );
    assert!(
        fix[2].done && !fix[2].failed && !fix[2].outcome_unknown,
        "exit_code 0"
    );
    assert_eq!(fix[3].tasks.map(|t| (t.done, t.total)), Some((1, 2)));
    assert_eq!(fix[4].shipped.len(), 1, "the commit, by the one parser");
    assert!(!calls(&read, 5)[0].done, "still running");
    assert_eq!(
        read.turns[3].at_ms,
        Some(1_795_000_018_000),
        "its last result"
    );
    assert_eq!(read.earlier, None);
    let stamp = adapter.stored_turns_stamp(&reference).unwrap();
    assert_eq!(stamp, read.stamp);
    assert_eq!(
        stored_turns::read(&reference, StoredWindow::Last),
        Some(read.clone())
    );
    let from = adapter
        .stored_turns(&reference, StoredWindow::From(read.turns[4].key))
        .unwrap();
    assert_eq!(from.turns.len(), 2);
    assert_eq!(from.earlier, Some(read.turns[4].key));
    let earlier = adapter
        .stored_turns(&reference, StoredWindow::Before(read.turns[2].key))
        .unwrap();
    assert_eq!(earlier.turns.len(), 2);
    assert_eq!(std::fs::read(&store).unwrap(), before, "read-only");
    // A result settles the push: the stamp moves.
    let conn = Connection::open(&store).unwrap();
    result(
        &conn,
        "c6",
        json!({"output": "", "exit_code": 0, "error": null}),
        T0 + 102.0,
    );
    assert_ne!(adapter.stored_turns_stamp(&reference).unwrap(), stamp);
}

#[test]
fn a_hermes_row_or_store_in_another_shape_is_refused_whole() {
    let dir = tempfile::tempdir().unwrap();
    let reference = session(dir.path());
    let conn = Connection::open(hermes_fixture::store(dir.path())).unwrap();
    row(
        &conn,
        "assistant",
        None,
        Some(&json!({"not": "a list"})),
        None,
        T0 + 200.0,
    );
    assert_eq!(stored_turns::read(&reference, StoredWindow::Last), None);
    conn.execute("DELETE FROM messages WHERE timestamp = ?1", [T0 + 200.0])
        .unwrap();
    row(
        &conn,
        "assistant",
        None,
        Some(&json!([{"function": {"name": "terminal"}}])),
        None,
        T0 + 200.0,
    );
    assert_eq!(
        stored_turns::read(&reference, StoredWindow::Last),
        None,
        "a call without its id"
    );
    // A store older than the schema read is no Hermes store here.
    let old = tempfile::tempdir().unwrap();
    drop(hermes_fixture::create_with(old.path(), 31));
    let old_ref = hermes_sessions::session_ref(&hermes_fixture::store(old.path()), "s1");
    assert_eq!(stored_turns::read(&old_ref, StoredWindow::Last), None);
}

#[test]
fn hermes_declares_its_history_task_list_and_what_it_shipped() {
    use juggler_adapter::excerpts::ExcerptSources;
    let adapter = HermesAdapter::new();
    assert!(
        adapter.excerpt_sources().contains(
            ExcerptSources::HISTORY | ExcerptSources::TASK_LIST | ExcerptSources::SHIPPED
        )
    );
    let replace = json!({"todos": [{"id": "1", "content": "a", "status": "completed"}]});
    assert!(adapter.task_tally("todo_list", &replace).is_some());
    let merge =
        json!({"merge": true, "todos": [{"id": "1", "content": "a", "status": "completed"}]});
    assert_eq!(
        adapter.task_tally("todo_list", &merge),
        None,
        "a merge is part of the list"
    );
}
