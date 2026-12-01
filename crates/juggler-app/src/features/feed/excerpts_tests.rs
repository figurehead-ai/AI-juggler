#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

//! AJ-E3708: a turn's excerpt from the sources its adapter declares: the
//! turn-end hook's words quoted for the turn they came for (and no other),
//! the task list read with the call that wrote it or beside the session,
//! and the one registered local cache that keeps them. Lab files only (a
//! temporary folder), never a real profile.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::super::dto::FeedTasksInfo;
use super::super::turns::{Budget, ends_of};
use super::{forget, forget_heard, heard, hook_words};

const SESSION: &str = "0a1b2c3d-0000-4000-8000-0000000000f8";

fn line(kind: &str, at: &str, content: &Value) -> String {
    json!({
        "type": kind, "sessionId": SESSION, "cwd": "/w/app", "timestamp": at,
        "message": {"role": kind, "content": content},
    })
    .to_string()
}

/// A Claude Code session's transcript where its tool keeps it
/// (`<config>/projects/<folder>/<session>.jsonl`): "Add mul" (a task list
/// of 3 written, 2 done, then the reply), then "Now add div" (a question).
fn transcript(root: &Path) -> PathBuf {
    let path = root.join(format!("claude-work/projects/-w-app/{SESSION}.jsonl"));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let lines = [
        line("user", "2026-11-30T10:00:00Z", &json!("Add a mul function")),
        line(
            "assistant",
            "2026-11-30T10:00:05Z",
            &json!([{"type": "tool_use", "id": "t1", "name": "TodoWrite", "input": {"todos": [
                {"content": "write mul", "status": "completed", "activeForm": "Writing mul"},
                {"content": "test mul", "status": "completed", "activeForm": "Testing mul"},
                {"content": "doc mul", "status": "pending", "activeForm": "Documenting mul"},
            ]}}]),
        ),
        line(
            "user",
            "2026-11-30T10:00:06Z",
            &json!([{"type": "tool_result", "tool_use_id": "t1", "content": "ok"}]),
        ),
        line(
            "assistant",
            "2026-11-30T10:00:10Z",
            &json!([{"type": "text", "text": "Added mul. The 4 tests pass."}]),
        ),
        line("user", "2026-11-30T10:30:00Z", &json!("Now add div")),
        line(
            "assistant",
            "2026-11-30T10:30:09Z",
            &json!([{"type": "text", "text": "Added div. Should dividing by zero return an error or panic?"}]),
        ),
    ];
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    path
}

fn at(text: &str) -> i64 {
    juggler_core::time::timestamp_ms(text).unwrap()
}

/// The lab transcript, read once, holding the reads' side of the feed's
/// memory lock (a test that clears it holds the other).
fn lab() -> (
    std::sync::RwLockReadGuard<'static, ()>,
    tempfile::TempDir,
    PathBuf,
    std::sync::Arc<Vec<super::super::turns::TurnEnd>>,
) {
    let kept = super::super::turns::FORGETTING
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let dir = tempfile::tempdir().unwrap();
    let path = transcript(dir.path());
    let ends = ends_of(&path, &Budget::page()).unwrap();
    (kept, dir, path, ends)
}

/// R1, R2: the hook's closing words are quoted for the turn they came
/// for, in place of the transcript's (the documented route first), and
/// for no other turn: not one that ended before them by more than the
/// clock's slack, nor one that started after them.
#[test]
fn the_hooks_words_quote_the_turn_they_came_for_and_no_other() {
    let (_kept, dir, path, ends) = lab();
    assert_eq!(ends.len(), 2);
    // A's opening skips a sentence under three words ("Added mul.": the
    // harness's rule, AJ-E3708 R5 to R6).
    assert_eq!(ends[0].facts.excerpt.as_deref(), Some("The 4 tests pass."));
    // The hook's words for the first turn, two seconds after its last
    // answer: they lead its excerpt once heard, and the file's read is
    // let go so the next read quotes them.
    heard(
        &path,
        "Added mul to calc.rs, with its doc still to write. All 4 tests pass.",
        at("2026-11-30T10:00:12Z"),
    );
    let ends = ends_of(&path, &Budget::page()).unwrap();
    assert_eq!(
        ends[0].facts.excerpt.as_deref(),
        Some("Added mul to calc.rs, with its doc still to write.")
    );
    assert_eq!(
        ends[1].facts.question.as_deref(),
        Some("Should dividing by zero return an error or panic?"),
        "the next turn keeps its own words"
    );
    assert_eq!(
        hook_words(&path, at("2026-11-30T10:30:09Z"), None),
        None,
        "words heard before a turn began are never its"
    );
    assert_eq!(
        hook_words(
            &path,
            at("2026-11-30T09:00:00Z"),
            Some(at("2026-11-30T09:10:00Z"))
        ),
        None,
        "nor a turn's that ended long before"
    );
    // Another transcript hears nothing; the canonical path finds them.
    assert_eq!(
        hook_words(
            &dir.path().join("other.jsonl"),
            at("2026-11-30T10:00:10Z"),
            None
        ),
        None
    );
    let linked = path.canonicalize().unwrap();
    assert!(hook_words(&linked, at("2026-11-30T10:00:10Z"), None).is_some());
    forget_heard();
}

/// R1, R3: the task list comes from the call that wrote it in the turn;
/// a conversation's newest turn whose calls wrote none takes the list its
/// tool keeps beside the session; with neither, none (never guessed).
#[test]
fn a_turns_task_list_comes_from_its_call_else_from_beside_the_session() {
    let (_kept, dir, path, ends) = lab();
    assert_eq!(
        ends[0].facts.tasks,
        Some(FeedTasksInfo { done: 2, total: 3 })
    );
    assert_eq!(ends[1].facts.tasks, None, "no list anywhere: none");
    let list = dir.path().join(format!("claude-work/tasks/{SESSION}"));
    std::fs::create_dir_all(&list).unwrap();
    for (n, status) in [(1, "completed"), (2, "in_progress")] {
        std::fs::write(
            list.join(format!("{n}.json")),
            json!({"id": n.to_string(), "subject": "s", "description": "", "status": status, "blocks": [], "blockedBy": []}).to_string(),
        )
        .unwrap();
    }
    // A new turn (the file grew) is read with the list beside it.
    crate::test_support::append_lines(
        &path,
        &[
            line("user", "2026-11-30T11:00:00Z", &json!("Use the task list")),
            line(
                "assistant",
                "2026-11-30T11:00:09Z",
                &json!([{"type": "text", "text": "Started on the list."}]),
            ),
        ],
    );
    let ends = ends_of(&path, &Budget::page()).unwrap();
    assert_eq!(
        ends.last().unwrap().facts.tasks,
        Some(FeedTasksInfo { done: 1, total: 2 })
    );
    assert_eq!(
        ends[0].facts.tasks,
        Some(FeedTasksInfo { done: 2, total: 3 })
    );
}

/// R4: the feed's excerpts are one registered local cache (D-58): named
/// in Settings with what it holds, and Clear cache empties it (the kept
/// reads and the heard words alike).
#[test]
fn the_excerpts_are_one_registered_cache_that_clear_cache_empties() {
    let _alone = super::super::turns::FORGETTING
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().join("data"));
    crate::features::cache::register_defaults(&state);
    let path = transcript(dir.path());
    ends_of(&path, &Budget::page()).unwrap();
    heard(&path, "Added mul.", at("2026-11-30T10:00:12Z"));
    let row = |state: &std::sync::Arc<crate::state::AppState>| {
        crate::features::cache::status_impl(state)
            .unwrap()
            .caches
            .into_iter()
            .find(|row| row.key == super::ID)
    };
    state.cache.pass(state.cache.disk_space());
    let listed = row(&state).expect("registered");
    assert_eq!(listed.name, "Feed excerpts");
    assert!(listed.bytes > 0, "it says what it holds: {listed:?}");
    ends_of(&path, &Budget::page()).unwrap();
    assert!(super::super::turns::kept_of(&path), "its read is kept");
    state.cache.clear().unwrap();
    // Its own transcript's: tests running beside it keep reads of theirs.
    assert!(!super::super::turns::kept_of(&path), "the kept reads went");
    assert_eq!(
        hook_words(&path, at("2026-11-30T10:00:10Z"), None),
        None,
        "the heard words went"
    );
    forget();
}
