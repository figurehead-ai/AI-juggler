#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

//! AJ-E3712: turn ends, tests and excerpts as the digest's input. Each
//! fact maps without a count or a cause the turn doesn't hold; a digest
//! over fixture Claude Code transcripts (lab files in a temporary folder,
//! never a real profile) reads each agent's turns in its window through
//! the feed's reading; Last messages off reads none.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use juggler_core::model::{SessionId, SessionStatus, TranscriptRef};
use serde_json::{Value, json};

use super::*;
use crate::features::digest::rollup::{AgentFacts, rollup};
use crate::features::feed::dto::FeedTasksInfo;
use crate::features::observe::{Observed, SessionState};
use crate::state::AppState;

fn end(at_ms: i64, last: bool, on_words: bool, facts: FeedTurnInfo) -> TurnEnd {
    TurnEnd {
        offset: u64::try_from(at_ms).unwrap(),
        at_ms,
        last,
        on_words,
        facts,
        pending: false,
    }
}

#[test]
fn a_turns_facts_map_to_the_rollups_turn_without_a_guessed_count() {
    let facts = FeedTurnInfo {
        excerpt: Some("Added mul to calc.rs.".into()),
        said: Some("Added mul to calc.rs.".into()),
        tests: Some("passed".into()),
        // The words' count is never the runner's.
        tests_count: Some(4),
        ..FeedTurnInfo::default()
    };
    let turn = turn_of(10, true, &facts);
    assert_eq!(turn.tests, Tests::Passed, "a result, no count");
    assert_eq!(turn.outcome, Some(TurnOutcome::Completed));
    assert_eq!(turn.words.as_deref(), Some("Added mul to calc.rs."));
    assert_eq!(turn.caveat, None);
    assert_eq!(
        turn_of(10, false, &facts).outcome,
        None,
        "a turn another request came after says nothing of how it ended"
    );
    for (key, tests) in [
        (Some("failed"), Tests::Failed),
        (Some("not_run"), Tests::NotRun),
        (None, Tests::Unknown),
    ] {
        let facts = FeedTurnInfo {
            tests: key.map(str::to_owned),
            ..FeedTurnInfo::default()
        };
        assert_eq!(turn_of(1, true, &facts).tests, tests, "{key:?}");
    }
}

#[test]
fn a_caveat_comes_from_the_agents_own_sentence_or_its_task_list_only() {
    let not_done = FeedTurnInfo {
        excerpt: Some("Added div.".into()),
        not_done: Some("I couldn't wire it into the CLI yet.".into()),
        tasks: Some(FeedTasksInfo { done: 3, total: 7 }),
        ..FeedTurnInfo::default()
    };
    assert_eq!(turn_of(1, true, &not_done).caveat, Some(Caveat::NotDone));
    let some_ticked = FeedTurnInfo {
        tasks: Some(FeedTasksInfo { done: 3, total: 7 }),
        ..FeedTurnInfo::default()
    };
    assert_eq!(turn_of(1, true, &some_ticked).caveat, Some(Caveat::Partial));
    for (done, total) in [(0, 7), (7, 7), (0, 0)] {
        let tasks = FeedTurnInfo {
            tasks: Some(FeedTasksInfo { done, total }),
            ..FeedTurnInfo::default()
        };
        assert_eq!(turn_of(1, true, &tasks).caveat, None, "{done} of {total}");
    }
}

#[test]
fn a_failed_turns_quote_is_its_failure_excerpt_and_undone_carries() {
    let facts = FeedTurnInfo {
        excerpt: Some("Tried the new pool size.".into()),
        excerpt_failed: Some("The migration failed: orders already exists.".into()),
        question: Some("Should I drop it first?".into()),
        undone: true,
        ..FeedTurnInfo::default()
    };
    let turn = turn_of(1, true, &facts);
    assert_eq!(
        turn.failure.as_deref(),
        Some("The migration failed: orders already exists.")
    );
    assert_eq!(turn.question.as_deref(), Some("Should I drop it first?"));
    assert!(turn.undone);
    let same = FeedTurnInfo {
        excerpt: Some("The build failed: missing module auth.".into()),
        ..FeedTurnInfo::default()
    };
    assert_eq!(
        turn_of(1, true, &same).failure.as_deref(),
        Some("The build failed: missing module auth."),
        "the excerpt already opens on the failure"
    );
}

#[test]
fn only_the_turns_that_ended_in_the_window_are_read() {
    let words = |w: &str| FeedTurnInfo {
        excerpt: Some(w.into()),
        ..FeedTurnInfo::default()
    };
    let ends = vec![
        end(5, false, true, words("before the window")),
        end(15, false, true, words("first")),
        end(25, true, true, words("second")),
    ];
    let window = Window {
        start_ms: 10,
        end_ms: 30,
    };
    let path = Path::new("/nowhere");
    let kept = |_: &Path, end: &TurnEnd| Some(end.facts.clone());
    let turns = in_window(path, &ends, window, false, kept);
    let said: Vec<_> = turns.iter().map(|t| t.words.as_deref()).collect();
    assert_eq!(said, [Some("first"), Some("second")]);
    assert_eq!(turns[1].outcome, Some(TurnOutcome::Completed));
    // At work, its last turn isn't over yet.
    let at_work = in_window(path, &ends, window, true, kept);
    assert_eq!(at_work.len(), 1);
    // A last turn ending on its calls is at work whatever the status says.
    let open = vec![end(25, true, false, words("open"))];
    assert!(in_window(path, &open, window, false, kept).is_empty());
}

// ---------- end to end: fixture transcripts through the feed's reading ----------

fn line(kind: &str, at: &str, content: &Value, cwd: &Path) -> String {
    json!({
        "type": kind,
        "sessionId": "0a1b2c3d-0000-4000-8000-00000000d712",
        "cwd": cwd,
        "entrypoint": "cli",
        "timestamp": at,
        "message": {"role": kind, "content": content},
    })
    .to_string()
}

fn at(text: &str) -> i64 {
    juggler_core::time::timestamp_ms(text).unwrap()
}

/// "api": "Add mul" (an edit, `cargo test` passing, the reply), then
/// "Now add div" (an edit, a reply saying a part isn't done).
fn api_turns(cwd: &Path) -> Vec<String> {
    let file = cwd.join("src/calc.rs");
    vec![
        line(
            "user",
            "2026-11-26T10:00:00Z",
            &json!("Add a mul function to calc"),
            cwd,
        ),
        line(
            "assistant",
            "2026-11-26T10:00:05Z",
            &json!([{"type": "tool_use", "id": "e1", "name": "Edit", "input": {"file_path": file, "old_string": "fn add", "new_string": "fn mul\nfn add"}}]),
            cwd,
        ),
        line(
            "user",
            "2026-11-26T10:00:06Z",
            &json!([{"type": "tool_result", "tool_use_id": "e1", "content": "ok"}]),
            cwd,
        ),
        line(
            "assistant",
            "2026-11-26T10:00:08Z",
            &json!([{"type": "tool_use", "id": "b1", "name": "Bash", "input": {"command": "cargo test"}}]),
            cwd,
        ),
        line(
            "user",
            "2026-11-26T10:00:20Z",
            &json!([{"type": "tool_result", "tool_use_id": "b1", "content": "test result: ok. 4 passed", "is_error": false}]),
            cwd,
        ),
        line(
            "assistant",
            "2026-11-26T10:00:25Z",
            &json!([{"type": "text", "text": "Added mul to calc.rs. The 4 tests pass."}]),
            cwd,
        ),
        line("user", "2026-11-26T10:10:00Z", &json!("Now add div"), cwd),
        line(
            "assistant",
            "2026-11-26T10:10:04Z",
            &json!([{"type": "tool_use", "id": "e2", "name": "Edit", "input": {"file_path": file, "old_string": "fn mul", "new_string": "fn div\nfn mul"}}]),
            cwd,
        ),
        line(
            "user",
            "2026-11-26T10:10:05Z",
            &json!([{"type": "tool_result", "tool_use_id": "e2", "content": "ok"}]),
            cwd,
        ),
        line(
            "assistant",
            "2026-11-26T10:10:09Z",
            &json!([{"type": "text", "text": "Added div to calc.rs. I couldn't wire it into the CLI yet."}]),
            cwd,
        ),
    ]
}

/// "web": one turn that undid its change.
fn web_turns(cwd: &Path) -> Vec<String> {
    vec![
        line(
            "user",
            "2026-11-26T10:05:00Z",
            &json!("Switch to the new date library"),
            cwd,
        ),
        line(
            "assistant",
            "2026-11-26T10:06:00Z",
            &json!([{"type": "text", "text": "The new date library broke two callers, so I reverted the whole change. Nothing else changed."}]),
            cwd,
        ),
    ]
}

struct Lab {
    _dir: tempfile::TempDir,
    state: Arc<AppState>,
}

fn write(path: &Path, lines: &[String]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, lines.join("\n") + "\n").unwrap();
}

/// Two finished Claude Code sessions AI Juggler ran, "api" and "web",
/// each linked to its own fixture transcript; Claude Code's adapter
/// registered (it declares its terminal sessions' turn ends).
fn lab() -> Lab {
    let (dir, root, cwd) = crate::test_support::lab_folder();
    let state = crate::test_support::state_with(
        root.join("data"),
        vec![Arc::new(juggler_adapters::ClaudeCodeAdapter::with_bin(
            "/bin/true",
        ))],
    );
    let transcript = |name: &str| -> PathBuf { root.join(format!("transcripts/{name}.jsonl")) };
    write(&transcript("api"), &api_turns(&cwd));
    write(&transcript("web"), &web_turns(&cwd));
    {
        let storage = state.storage.lock().unwrap();
        storage
            .accounts()
            .insert(&crate::test_support::account(
                "acct-1",
                juggler_adapters::CLAUDE_CODE_ID,
                "Lab",
                root.join("acct"),
            ))
            .unwrap();
        storage
            .profiles()
            .insert(&crate::test_support::launch_settings("p1", "Lab", "acct-1"))
            .unwrap();
        for (id, name) in [("s1", "api"), ("s2", "web")] {
            let mut record =
                crate::test_support::instance(id, "p1", SessionStatus::Finished, cwd.clone());
            record.transcript_ref = Some(TranscriptRef {
                path: transcript(name),
                native_id: None,
            });
            storage.sessions().insert(&record).unwrap();
            storage
                .sessions()
                .set_label(&SessionId::new(id), Some(name))
                .unwrap();
        }
    }
    Lab { _dir: dir, state }
}

fn finished(at_ms: i64) -> Vec<(i64, Observed)> {
    vec![(
        at_ms,
        Observed::StateEntered {
            state: SessionState::Finished,
        },
    )]
}

fn events() -> BTreeMap<String, Vec<(i64, Observed)>> {
    BTreeMap::from([
        ("s1".to_owned(), finished(at("2026-11-26T10:10:30Z"))),
        ("s2".to_owned(), finished(at("2026-11-26T10:06:30Z"))),
    ])
}

fn agent<'a>(agents: &'a [AgentFacts], session: &str) -> &'a AgentFacts {
    agents.iter().find(|a| a.session == session).unwrap()
}

const WINDOW: (&str, &str) = ("2026-11-26T09:50:00Z", "2026-11-26T10:20:00Z");

fn window() -> Window {
    Window {
        start_ms: at(WINDOW.0),
        end_ms: at(WINDOW.1),
    }
}

#[test]
fn a_digest_reads_each_agents_turns_tests_and_words_from_its_transcript() {
    let lab = lab();
    let (agents, _) = crate::features::digest::runtime::gather(&lab.state, events(), window());
    let api = agent(&agents, "s1");
    assert_eq!(api.turns.len(), 2, "both turns ended in the window");
    assert_eq!(api.turns[0].tests, Tests::Passed, "cargo test passed");
    assert_eq!(api.turns[1].caveat, Some(Caveat::NotDone));
    let digest = rollup(window(), &agents, 0);
    let line = digest.lines.iter().find(|l| l.session_id == "s1").unwrap();
    assert_eq!(line.name, "api");
    assert_eq!(line.state, "finished");
    assert_eq!(line.turns, Some(2));
    assert_eq!(line.tests.as_deref(), Some("passed"));
    assert_eq!((line.passed, line.failed), (None, None), "no count guessed");
    assert_eq!(line.caveat, Some(Caveat::NotDone));
    assert_eq!(line.quote_kind.as_deref(), Some("last"));
    assert!(
        line.quote
            .as_deref()
            .is_some_and(|q| q.contains("couldn't wire it into the CLI")),
        "its own words lead with what isn't done: {:?}",
        line.quote
    );
    let web = digest.lines.iter().find(|l| l.session_id == "s2").unwrap();
    assert!(web.reverted, "said as reverted");
    assert_eq!(web.caveat, None, "never partly done beside reverted");
    assert_eq!(web.tests, None, "no tests ran, none said");
}

#[test]
fn a_window_takes_only_its_own_turns() {
    let lab = lab();
    let later = Window {
        start_ms: at("2026-11-26T10:05:00Z"),
        end_ms: at(WINDOW.1),
    };
    let (agents, _) = crate::features::digest::runtime::gather(&lab.state, events(), later);
    let api = agent(&agents, "s1");
    assert_eq!(api.turns.len(), 1, "the first turn was the last digest's");
    assert_eq!(api.turns[0].tests, Tests::Unknown);
}

#[test]
fn with_last_messages_off_no_turn_is_read() {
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
    let (agents, _) = crate::features::digest::runtime::gather(&lab.state, events(), window());
    assert!(agents.iter().all(|a| a.turns.is_empty()));
    let digest = rollup(window(), &agents, 0);
    assert!(
        digest
            .lines
            .iter()
            .all(|l| l.quote.is_none() && l.tests.is_none())
    );
}
