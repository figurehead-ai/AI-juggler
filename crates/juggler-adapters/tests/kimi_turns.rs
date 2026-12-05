//! AJ-E1617: Kimi Code's turns from its event log, read-only, as the
//! feed, the turn review and the summary read them. Logs built here in
//! the records of Kimi Code's MIT source at e2ad1dcf (`packages/
//! agent-core-v2/docs/wire-manifest.d.ts`, protocol 1.5; the loop events
//! of `src/agent/contextMemory/loopEventFold.ts`); no session was ever
//! run on this Mac, so the sign-in sitting (AJ-E1612) confirms them on a
//! lab session. Every value made up.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    reason = "test crates are pragmatic by policy (QUALITY.md §2)"
)]

mod kimi_fixture;

use std::path::{Path, PathBuf};

use juggler_adapter::stored_turns::{
    StoredCall, StoredPart, StoredSpeaker, StoredTurns, StoredWindow,
};
use juggler_adapter::{Capabilities, ToolIdentity, ToolTranscripts};
use juggler_adapters::{KimiCodeAdapter, stored_turns};
use kimi_fixture::{WIRE_META, add_session, append_wire, record};
use serde_json::json;

const T0: i64 = 1_795_000_000_000;

fn event(time: i64, event: serde_json::Value) -> String {
    record(
        "context.append_loop_event",
        time,
        json!({"agentId": "main", "event": event}),
    )
}

fn prompt(time: i64, origin: &str, words: &str) -> String {
    record(
        "turn.prompt",
        time,
        json!({"agentId": "main", "input": [{"type": "text", "text": words}], "origin": origin}),
    )
}

fn call(
    time: i64,
    id: &str,
    name: &str,
    args: serde_json::Value,
    display: serde_json::Value,
) -> String {
    event(
        time,
        json!({"type": "tool.call", "stepUuid": "s", "toolCallId": id, "name": name,
               "args": args, "display": display}),
    )
}

fn result(time: i64, id: &str, output: &str, error: bool) -> String {
    event(
        time,
        json!({"type": "tool.result", "toolCallId": id,
               "result": {"output": output, "isError": error}}),
    )
}

fn words(time: i64, text: &str) -> String {
    event(
        time,
        json!({"type": "content.part", "stepUuid": "s", "part": {"type": "text", "text": text}}),
    )
}

fn shell(time: i64, id: &str, command: &str) -> String {
    call(
        time,
        id,
        "Shell",
        json!({"command": command}),
        json!({"kind": "command", "command": command}),
    )
}

/// A session of two turns of the person's: a fix (a failed build, an edit,
/// a test run, the reply in two parts, a commit), then a push still
/// running; a hook's prompt between them is no request.
fn session(home: &Path) -> (PathBuf, PathBuf) {
    let state = add_session(home, "ses-1", Path::new("/w"), "Cart");
    let lines = vec![
        WIRE_META.to_owned(),
        prompt(T0, "user", "Fix the cart total"),
        event(T0 + 1, json!({"type": "step.begin", "uuid": "s"})),
        event(
            T0 + 2,
            json!({"type": "content.part", "stepUuid": "s", "part": {"type": "think", "think": "hm"}}),
        ),
        shell(T0 + 10, "c1", "cargo build"),
        result(T0 + 20, "c1", "error[E0425]: not found", true),
        call(
            T0 + 30,
            "c2",
            "StrReplaceFile",
            json!({"path": "/w/src/cart.rs"}),
            json!({"kind": "diff", "path": "/w/src/cart.rs", "before": "a", "after": "b"}),
        ),
        result(T0 + 40, "c2", "ok", false),
        shell(T0 + 50, "c3", "cargo test"),
        result(T0 + 60, "c3", "test result: ok. 3 passed", false),
        words(T0 + 70, "Fixed the cart"),
        words(T0 + 71, " total."),
        shell(T0 + 80, "c4", "git commit -m 'Fix the cart total'"),
        result(
            T0 + 90,
            "c4",
            "[main a1b2c3d] Fix the cart total\n 1 file changed, 4 insertions(+)\n",
            false,
        ),
        kimi_fixture::usage_line("kimi-k3", T0 + 95, 1000, 120, 30),
        record(
            "turn.ended",
            T0 + 100,
            json!({"agentId": "main", "turnId": 1, "reason": "completed"}),
        ),
        prompt(T0 + 200, "hook_result", "a hook's note"),
        prompt(T0 + 10_000, "user", "Push it"),
        words(T0 + 10_010, "Pushing."),
        shell(T0 + 10_020, "c5", "git push"),
    ];
    let log = append_wire(&state, "main", &lines);
    (state, log)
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
fn a_kimi_sessions_turns_come_from_its_event_log_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let (state, log) = session(dir.path());
    let before = std::fs::read(&log).unwrap();
    let adapter = KimiCodeAdapter::new();
    assert!(adapter.capabilities().contains(Capabilities::STORED_TURNS));
    let read = adapter.stored_turns(&state, StoredWindow::Last).unwrap();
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
            (StoredSpeaker::Assistant, "Pushing. [ran \"git push\"]".to_owned()),
        ],
        "a hook's prompt is no request; thinking isn't read; a step's text parts are one block"
    );
    let fix = calls(&read, 1);
    assert!(fix[0].failed && fix[0].done, "its result says isError");
    assert_eq!(fix[1].changed, ["/w/src/cart.rs"]);
    assert_eq!(
        fix[1].lines, None,
        "files only: before and after are no counts"
    );
    assert!(
        fix[2].done && !fix[2].failed && fix[2].outcome_unknown,
        "a command's exit isn't a field: unknown, never passed"
    );
    assert_eq!(fix[3].shipped.len(), 1, "the commit, by the one parser");
    assert!(!calls(&read, 3)[0].done, "a call still running");
    assert_eq!(read.turns[1].at_ms, Some(T0 + 100), "the turn's end");
    // Keys are where each turn's first record starts in the log.
    let text = String::from_utf8(before.clone()).unwrap();
    assert_eq!(read.turns[0].key, (WIRE_META.len() + 1) as u64);
    let line = text[read.turns[2].key as usize..].lines().next().unwrap();
    assert!(
        line.contains("turn.prompt") && line.contains("Push it"),
        "{line}"
    );
    assert_eq!(
        &text[read.turns[2].key as usize - 1..read.turns[2].key as usize],
        "\n"
    );
    assert_eq!(read.earlier, None);
    // The adapter, the shared reader and a transcript's stamp agree.
    let stamp = adapter.stored_turns_stamp(&state).unwrap();
    assert_eq!(stamp, read.stamp);
    assert_eq!(
        stored_turns::read(&state, StoredWindow::Last),
        Some(read.clone())
    );
    assert_eq!(
        juggler_adapters::last_turns::stamp(&state).unwrap(),
        stamp.text(),
        "its record is stamped by its log"
    );
    let changes = stored_turns::changes(&state, Some(T0 + 100))
        .unwrap()
        .unwrap();
    assert_eq!(changes.names, ["src/cart.rs"]);
    // From and before a turn's key.
    let from = adapter
        .stored_turns(&state, StoredWindow::From(read.turns[2].key))
        .unwrap();
    assert_eq!(from.turns.len(), 2);
    assert_eq!(from.earlier, Some(read.turns[2].key));
    let earlier = adapter
        .stored_turns(&state, StoredWindow::Before(read.turns[2].key))
        .unwrap();
    assert_eq!(earlier.turns.len(), 2);
    assert_eq!(earlier.earlier, None);
    assert_eq!(std::fs::read(&log).unwrap(), before, "read-only");

    // The push settles and the log grows: the stamp moves.
    append_wire(&state, "main", &[result(T0 + 10_030, "c5", "done", false)]);
    assert_ne!(adapter.stored_turns_stamp(&state).unwrap(), stamp);
    let read = adapter.stored_turns(&state, StoredWindow::Last).unwrap();
    assert!(calls(&read, 3)[0].done);
}

#[test]
fn a_log_of_another_version_or_shape_is_refused_whole() {
    let dir = tempfile::tempdir().unwrap();
    let state = add_session(dir.path(), "ses-2", Path::new("/w"), "x");
    // No version line (the fixture's placeholder): unknown, never a guess.
    assert_eq!(stored_turns::read(&state, StoredWindow::Last), None);
    let log = append_wire(
        &state,
        "main",
        &[
            r#"{"type":"metadata","protocol_version":"9.9","created_at":1}"#.to_owned(),
            prompt(T0, "user", "hi"),
        ],
    );
    assert_eq!(
        stored_turns::read(&state, StoredWindow::Last),
        None,
        "another version"
    );
    std::fs::write(&log, format!("{WIRE_META}\n{}\n", prompt(T0, "user", "hi"))).unwrap();
    assert_eq!(
        stored_turns::read(&state, StoredWindow::Last)
            .unwrap()
            .turns
            .len(),
        1
    );
    // A call without its id: not the shape read.
    append_wire(
        &state,
        "main",
        &[event(T0 + 1, json!({"type": "tool.call", "name": "Shell"}))],
    );
    assert_eq!(stored_turns::read(&state, StoredWindow::Last), None);
    // A record of a kind not read passes whatever its shape.
    std::fs::write(
        &log,
        format!(
            "{WIRE_META}\n{}\n{}\n",
            prompt(T0, "user", "hi"),
            record("plan.revision", T0 + 1, json!({"odd": [1, 2]}))
        ),
    )
    .unwrap();
    assert!(stored_turns::read(&state, StoredWindow::Last).is_some());
    // A record that isn't the session's (a subagent's log) is never read.
    let sub = state.parent().unwrap().join("agents/sub-1/wire.jsonl");
    std::fs::create_dir_all(sub.parent().unwrap()).unwrap();
    assert!(stored_turns::read(&sub, StoredWindow::Last).is_none());
}

#[test]
fn kimi_declares_its_history_and_what_its_commands_shipped() {
    use juggler_adapter::excerpts::ExcerptSources;
    let adapter = KimiCodeAdapter::new();
    let sources = adapter.excerpt_sources();
    assert!(sources.contains(ExcerptSources::HISTORY | ExcerptSources::SHIPPED));
    assert!(!sources.contains(ExcerptSources::TASK_LIST));
}

/// 0.5.5 J18: a turn Kimi Code ended at its plan's limit (`turn.ended`
/// failed with the quota error, its shape as `kimi_limits` reads it) is a
/// stop with its window, the turn's last part: never words, and the feed's
/// turn says it as its limit.
#[test]
fn a_turn_ended_at_the_limit_is_a_stop_never_words() {
    let dir = tempfile::tempdir().unwrap();
    let state = add_session(dir.path(), "ses-3", Path::new("/w"), "Notes");
    append_wire(
        &state,
        "main",
        &[
            WIRE_META.to_owned(),
            prompt(T0, "user", "Write the release notes"),
            record(
                "turn.ended",
                T0 + 120,
                json!({"agentId": "main", "turnId": 1, "reason": "failed",
                       "error": {"code": "provider.api_error", "message": "You've reached your weekly (7-day) usage limit.",
                                 "name": "APIProviderQuotaExhaustedError", "details": {"statusCode": 429, "requestId": null}, "retryable": false}}),
            ),
        ],
    );
    let read = stored_turns::read(&state, StoredWindow::Last).unwrap();
    let agent = read.turns.last().unwrap();
    assert_eq!(agent.speaker, StoredSpeaker::Assistant);
    let [StoredPart::Limit(hit)] = agent.parts.as_slice() else {
        panic!("one stop: {:?}", agent.parts);
    };
    assert_eq!(
        hit.window,
        Some(juggler_core::quota::WindowKind::Weekly { anchor_ms: None })
    );
    assert_eq!(hit.at_ms, T0 + 120);

    let log = juggler_adapters::conversation_feed::TurnLog::new(
        juggler_adapters::conversation_feed::Lines::Session,
    );
    let turns = juggler_adapters::conversation_feed::stored_feed_turns(&read, &log);
    let turn = turns.last().unwrap();
    assert!(turn.blocks.is_empty());
    assert_eq!(turn.limit.map(|hit| hit.window), Some(hit.window));
}
