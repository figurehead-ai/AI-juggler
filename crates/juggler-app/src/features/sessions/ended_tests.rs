#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]
//! AJ-E3704 G7: every ending through one helper, the files it left only
//! from a cached status (never 0 for unknown), and its edited count set
//! once, only for a tool whose transcripts are read.

use std::sync::Arc;

use juggler_core::model::{Ending, SessionId, SessionStatus, TranscriptRef};

use super::*;
use crate::test_support::{account, instance, launch_settings, state_with};

/// Every ending is written through [`record`]: no other non-test source in
/// this crate builds an ending's event.
#[test]
fn every_ending_goes_through_the_helper() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut outside = Vec::new();
    for path in crate::test_support::rust_files(&src) {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let test = name == "tests.rs"
            || name.ends_with("_tests.rs")
            || path.components().any(|part| part.as_os_str() == "tests");
        if test || path.ends_with("features/sessions/ended.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        if text.contains("ending_event(") || text.contains(".record_ending(") {
            outside.push(path.strip_prefix(&src).unwrap().display().to_string());
        }
    }
    assert!(
        outside.is_empty(),
        "an ending recorded outside features/sessions/ended.rs: {outside:?}"
    );
}

/// A state knowing Claude Code (or no tool), with session `s-1` of the
/// Account `work` in `dir/w`, its transcript at `dir/s-1.jsonl`.
fn state(dir: &std::path::Path, claude: bool) -> Arc<crate::state::AppState> {
    let adapters: Vec<juggler_adapter::SharedAdapter> = if claude {
        vec![Arc::new(juggler_adapters::ClaudeCodeAdapter::new())]
    } else {
        Vec::new()
    };
    let state = state_with(dir.join("data"), adapters);
    {
        let storage = state.storage.lock().unwrap();
        storage
            .accounts()
            .insert(&account("work", "claude-code", "work", dir.join("acc")))
            .unwrap();
        storage
            .profiles()
            .insert(&launch_settings("p-work", "work", "work"))
            .unwrap();
        let mut record = instance("s-1", "p-work", SessionStatus::Finished, dir.join("w"));
        record.transcript_ref = Some(TranscriptRef {
            path: dir.join("s-1.jsonl"),
            native_id: None,
        });
        storage.sessions().insert(&record).unwrap();
    }
    state
}

/// Two turns of the session, editing three files between them.
fn transcript(dir: &std::path::Path) {
    let line = |at: &str, body: serde_json::Value| {
        let mut line = body;
        line["timestamp"] = serde_json::json!(at);
        line.to_string()
    };
    let asked = |at: &str| {
        line(
            at,
            serde_json::json!({"type": "user", "message": {"role": "user", "content": "go on"}}),
        )
    };
    let edit = |at: &str, id: &str, file: &str| {
        line(
            at,
            serde_json::json!({"type": "assistant", "message": {"role": "assistant", "content": [
                {"type": "tool_use", "id": id, "name": "Edit",
                 "input": {"file_path": file, "old_string": "a", "new_string": "b"}}
            ]}}),
        )
    };
    // The fixture session starts at 2023-11-14T22:13:20Z (test_support).
    let lines = [
        asked("2023-11-14T22:14:00.000Z"),
        edit("2023-11-14T22:14:01.000Z", "e1", "/w/app/src/a.rs"),
        edit("2023-11-14T22:14:02.000Z", "e2", "/w/app/src/b.rs"),
        asked("2023-11-14T22:15:00.000Z"),
        edit("2023-11-14T22:15:01.000Z", "e3", "/w/app/src/a.rs"),
        edit("2023-11-14T22:15:02.000Z", "e4", "/w/app/src/c.rs"),
    ];
    std::fs::write(dir.join("s-1.jsonl"), lines.join("\n") + "\n").unwrap();
}

/// `s-1` ends now, finished, through the helper.
fn ended_now(state: &crate::state::AppState) -> Recorded {
    let storage = state.storage.lock().unwrap();
    record(&storage, &SessionId::new("s-1"), Ending::Finished, None).unwrap()
}

#[test]
fn no_cached_status_keeps_the_files_left_unset_never_zero() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path(), false);
    let storage = state.storage.lock().unwrap();
    // A folder never read: nothing is cached, and the ending doesn't wait.
    let recorded = record(&storage, &SessionId::new("s-1"), Ending::Finished, None).unwrap();
    assert_eq!(storage.sessions().end_facts(recorded.rowid).unwrap(), None);
    let events = storage
        .sessions()
        .lifecycle_events(&SessionId::new("s-1"))
        .unwrap();
    assert_eq!(events.last().unwrap().0, "ended: finished");
}

#[test]
fn the_files_left_are_kept_with_the_ending() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path(), false);
    let storage = state.storage.lock().unwrap();
    let facts = EndFacts {
        dirty_files: Some(3),
        ..EndFacts::default()
    };
    let recorded = record_with(
        &storage,
        &SessionId::new("s-1"),
        Ending::Error,
        Some("exit code 1"),
        &facts,
    )
    .unwrap();
    let kept = EndFacts::read(
        storage
            .sessions()
            .end_facts(recorded.rowid)
            .unwrap()
            .as_deref(),
    );
    assert_eq!(kept.dirty_files, Some(3));
    assert_eq!(kept.edited_files, None);
}

#[test]
fn the_edited_count_is_set_once_from_the_transcript() {
    let dir = tempfile::tempdir().unwrap();
    transcript(dir.path());
    let state = state(dir.path(), true);
    let recorded = ended_now(&state);
    assert!(count_edits(&state, &recorded));
    assert!(!count_edits(&state, &recorded), "set once");
    let storage = state.storage.lock().unwrap();
    let kept = EndFacts::read(
        storage
            .sessions()
            .end_facts(recorded.rowid)
            .unwrap()
            .as_deref(),
    );
    assert_eq!(kept.edited_files, Some(3), "a.rs, b.rs and c.rs, each once");
}

#[test]
fn a_tool_whose_turns_arent_read_keeps_the_edited_count_unset() {
    let dir = tempfile::tempdir().unwrap();
    transcript(dir.path());
    // No adapter declares its transcripts read for this tool.
    let state = state(dir.path(), false);
    let recorded = ended_now(&state);
    assert!(!count_edits(&state, &recorded));
    let storage = state.storage.lock().unwrap();
    assert_eq!(storage.sessions().end_facts(recorded.rowid).unwrap(), None);
}

#[test]
fn facts_a_later_build_wrote_are_kept() {
    let raw = r#"{"dirty_files":2,"commits":4}"#;
    let facts = EndFacts::read(Some(raw));
    assert_eq!(facts.dirty_files, Some(2));
    let stored: serde_json::Value = serde_json::from_str(&facts.stored().unwrap()).unwrap();
    assert_eq!(stored, serde_json::json!({"dirty_files": 2, "commits": 4}));
    assert_eq!(EndFacts::default().stored(), None);
}
