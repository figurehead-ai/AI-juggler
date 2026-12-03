//! AJ-E1618: Grok Build's turns from its session updates, read-only, as
//! the feed, the turn review and the summary read them. Update files
//! built here in the lines of Grok Build's source (xai-org/grok-build,
//! `SessionUpdateEnvelope`, `acp_conversion.rs`) and the Agent Client
//! Protocol's tool calls; no session with a real model ever ran on this
//! Mac, so the sign-in sitting (AJ-E1612) confirms them on a lab session.
//! Every value made up.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    reason = "test crates are pragmatic by policy (QUALITY.md §2)"
)]

mod grok_fixture;

use std::path::{Path, PathBuf};

use juggler_adapter::stored_turns::{
    StoredCall, StoredPart, StoredSpeaker, StoredTurns, StoredWindow,
};
use juggler_adapter::{Capabilities, ToolIdentity, ToolTranscripts};
use juggler_adapters::{GrokBuildAdapter, stored_turns};
use serde_json::json;

const T0: i64 = 1_795_000_000; // seconds, as Grok Build stamps a line

fn acp(at: i64, update: serde_json::Value) -> String {
    json!({"timestamp": at, "method": "session/update",
           "params": {"sessionId": "s1", "update": update}})
    .to_string()
}

fn xai(at: i64, update: serde_json::Value) -> String {
    json!({"timestamp": at, "method": "_x.ai/session/update",
           "params": {"sessionId": "s1", "update": update}})
    .to_string()
}

fn user(at: i64, text: &str) -> String {
    acp(
        at,
        json!({"sessionUpdate": "user_message_chunk", "content": {"type": "text", "text": text},
               "_meta": {"promptIndex": 0}}),
    )
}

fn agent(at: i64, text: &str) -> String {
    acp(
        at,
        json!({"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": text}}),
    )
}

fn shell(at: i64, id: &str, command: &str) -> String {
    acp(
        at,
        json!({"sessionUpdate": "tool_call", "toolCallId": id, "title": "run_terminal_cmd",
               "kind": "execute", "status": "pending", "rawInput": {"command": command}}),
    )
}

fn shell_done(at: i64, id: &str, output: &str, exit: Option<i64>) -> String {
    let mut raw = json!({"type": "Bash", "output": [104, 105], "command": "x",
                         "truncated": false, "timed_out": false});
    if let Some(exit) = exit {
        raw["exit_code"] = json!(exit);
    }
    acp(
        at,
        json!({"sessionUpdate": "tool_call_update", "toolCallId": id, "status": "completed",
               "content": [{"type": "content", "content": {"type": "text", "text": output}}],
               "rawOutput": raw}),
    )
}

fn turn_done(at: i64) -> String {
    xai(
        at,
        json!({"sessionUpdate": "turn_completed", "prompt_id": "p", "stop_reason": "end_turn"}),
    )
}

/// Two turns of the person's: a fix (a build that exits 101, an edit, a
/// test run, the reply in chunks, a commit), then a push still running.
fn session(home: &Path) -> (PathBuf, PathBuf) {
    let record = grok_fixture::add_session(home, "s1", Path::new("/w"), "Cart");
    let updates = record.with_file_name("updates.jsonl");
    let lines = [
        user(T0, "Fix the cart"),
        user(T0, " total"),
        acp(
            T0 + 1,
            json!({"sessionUpdate": "agent_thought_chunk", "content": {"type": "text", "text": "hm"}}),
        ),
        shell(T0 + 2, "c1", "cargo build"),
        shell_done(T0 + 3, "c1", "error[E0425]", Some(101)),
        acp(
            T0 + 4,
            json!({"sessionUpdate": "tool_call", "toolCallId": "c2", "title": "StrReplace",
                   "kind": "edit", "status": "in_progress",
                   "rawInput": {"file_path": "/w/src/cart.rs", "old_string": "a", "new_string": "b"}}),
        ),
        acp(
            T0 + 5,
            json!({"sessionUpdate": "tool_call_update", "toolCallId": "c2", "status": "completed",
                   "content": [{"type": "diff", "path": "/w/src/cart.rs", "oldText": "a", "newText": "b"}]}),
        ),
        shell(T0 + 6, "c3", "cargo test"),
        shell_done(T0 + 7, "c3", "test result: ok", Some(0)),
        agent(T0 + 8, "Fixed the cart"),
        agent(T0 + 8, " total."),
        shell(T0 + 9, "c4", "git commit -m 'Fix the cart total'"),
        shell_done(
            T0 + 10,
            "c4",
            "[main a1b2c3d] Fix the cart total\n 1 file changed\n",
            Some(0),
        ),
        xai(
            T0 + 11,
            json!({"sessionUpdate": "turn_usage", "inputTokens": 10}),
        ),
        turn_done(T0 + 12),
        acp(
            T0 + 20,
            json!({"sessionUpdate": "user_message_chunk", "content": {"type": "text", "text": "<host>"},
                   "_meta": {"hostTurn": true}}),
        ),
        user(T0 + 100, "Push it"),
        shell(T0 + 101, "c5", "git push"),
    ];
    std::fs::write(&updates, lines.join("\n") + "\n").unwrap();
    (record, updates)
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
fn a_grok_sessions_turns_come_from_its_updates_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let (record, updates) = session(dir.path());
    let before = std::fs::read(&updates).unwrap();
    let adapter = GrokBuildAdapter::new();
    assert!(adapter.capabilities().contains(Capabilities::STORED_TURNS));
    let read = adapter.stored_turns(&record, StoredWindow::Last).unwrap();
    assert_eq!(
        said(&read),
        [
            (StoredSpeaker::You, "Fix the cart total".to_owned()),
            (
                StoredSpeaker::Assistant,
                "[ran \"cargo build\" failed] [Edit src/cart.rs] [ran \"cargo test\"] Fixed the cart total. [ran \"git commit -m 'Fix the cart total'\"]"
                    .to_owned()
            ),
            (StoredSpeaker::You, "Push it".to_owned()),
            (StoredSpeaker::Assistant, "[ran \"git push\"]".to_owned()),
        ],
        "chunks join; thinking and a host's turn mark aren't read"
    );
    let fix = calls(&read, 1);
    assert!(fix[0].failed && fix[0].done, "its exit, 101, in rawOutput");
    assert_eq!(fix[1].changed, ["/w/src/cart.rs"]);
    assert_eq!(fix[1].lines, None, "files only");
    assert!(
        fix[2].done && !fix[2].failed && !fix[2].outcome_unknown,
        "exit 0"
    );
    assert_eq!(fix[3].shipped.len(), 1, "the commit, by the one parser");
    assert!(!calls(&read, 3)[0].done, "still running");
    assert_eq!(read.turns[1].at_ms, Some((T0 + 12) * 1_000), "its end");
    assert_eq!(read.turns[0].key, 0);
    assert_eq!(read.earlier, None);
    let stamp = adapter.stored_turns_stamp(&record).unwrap();
    assert_eq!(stamp, read.stamp);
    assert_eq!(
        stored_turns::read(&record, StoredWindow::Last),
        Some(read.clone())
    );
    assert_eq!(
        juggler_adapters::last_turns::stamp(&record).unwrap(),
        stamp.text()
    );
    let from = adapter
        .stored_turns(&record, StoredWindow::From(read.turns[2].key))
        .unwrap();
    assert_eq!(from.turns.len(), 2);
    let earlier = adapter
        .stored_turns(&record, StoredWindow::Before(read.turns[2].key))
        .unwrap();
    assert_eq!(earlier.turns.len(), 2);
    assert_eq!(std::fs::read(&updates).unwrap(), before, "read-only");
}

#[test]
fn a_command_without_its_exit_is_unknown_and_a_bad_line_refuses_the_read() {
    let dir = tempfile::tempdir().unwrap();
    let record = grok_fixture::add_session(dir.path(), "s2", Path::new("/w"), "x");
    let updates = record.with_file_name("updates.jsonl");
    let lines = [
        user(T0, "Test it"),
        shell(T0 + 1, "c1", "npm test"),
        acp(
            T0 + 2,
            json!({"sessionUpdate": "tool_call_update", "toolCallId": "c1", "status": "completed"}),
        ),
    ];
    std::fs::write(&updates, lines.join("\n") + "\n").unwrap();
    let read = stored_turns::read(&record, StoredWindow::Last).unwrap();
    let call = calls(&read, 1)[0];
    assert!(call.done && !call.failed && call.outcome_unknown);
    // A tool call without its id: not the shape read.
    std::fs::write(
        &updates,
        [
            lines[0].clone(),
            acp(T0 + 1, json!({"sessionUpdate": "tool_call", "title": "x"})),
        ]
        .join("\n")
            + "\n",
    )
    .unwrap();
    assert_eq!(stored_turns::read(&record, StoredWindow::Last), None);
    // A line that isn't JSON.
    std::fs::write(&updates, format!("{}\nnot json\n", lines[0])).unwrap();
    assert_eq!(stored_turns::read(&record, StoredWindow::Last), None);
}

#[test]
fn grok_declares_its_history_and_what_its_commands_shipped() {
    use juggler_adapter::excerpts::ExcerptSources;
    let adapter = GrokBuildAdapter::new();
    let sources = adapter.excerpt_sources();
    assert!(sources.contains(ExcerptSources::HISTORY | ExcerptSources::SHIPPED));
    assert!(!sources.contains(ExcerptSources::TASK_LIST));
}
