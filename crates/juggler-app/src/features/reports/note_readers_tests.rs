#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines,
    reason = "a test: a failed step fails the test"
)]

//! D-196 (briefings §6, step 6): a progress note is never fed back. One
//! session in the user's own Claude app (the same for any session) holds
//! a real turn, then Bot's note turn (its question and the agent's
//! answer). Every activity reader reads it, and each one ignores the note
//! turn: one assertion per reader, by name.

use std::time::{Duration, Instant};

use juggler_core::storage::memory::Writers;
use serde_json::json;

use super::*;
use crate::features::ai::memory::RedactionSecrets;
use crate::features::observe::{Observed, SessionState, TurnOutcome};
use crate::features::sessions::seen::source_key;
use crate::features::watches::conditions::Registry;
use crate::features::watches::model::{Condition, Lifetime, Matching, Watch, WatchId, WatchTarget};
use crate::features::watches::store::{Origin, WatchStore};

const ANSWER: &str = "Done: retries. Left: docs. Blocking: none.";

fn stamp(ms: i64) -> String {
    jiff::Timestamp::from_millisecond(ms).unwrap().to_string()
}

fn line(kind: &str, at: i64, content: &serde_json::Value, tokens: Option<u64>) -> String {
    let mut line = json!({
        "type": kind,
        "timestamp": stamp(at),
        "message": {"role": kind, "content": content},
    });
    if let Some(tokens) = tokens {
        line["usage"] = json!({"input_tokens": tokens, "output_tokens": 1});
    }
    line.to_string()
}

fn watch_told(state: &Arc<AppState>) -> usize {
    let storage = state.storage.lock().unwrap();
    storage
        .raw_conn()
        .query_row(
            "SELECT COUNT(*) FROM notices WHERE kind = 'watch'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .unwrap()
        .try_into()
        .unwrap()
}

/// Waits (5 s at most) until `done`.
fn until(done: impl Fn() -> bool) -> bool {
    let started = Instant::now();
    while !done() {
        if started.elapsed() > Duration::from_secs(5) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    true
}

#[test]
fn a_note_turn_is_ignored_by_every_activity_reader() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::claude_state(dir.path(), false);
    let now = crate::commands::now_millis();
    let (real, asked, answered) = (now - 30 * 60_000, now - 60_000, now - 55_000);
    let cwd = dir.path().join("shop-api");
    std::fs::create_dir_all(&cwd).unwrap();
    crate::test_support::own_app_sessions(&state, dir.path(), &cwd, answered);
    let [_, (desk, desk_id)] = crate::test_support::OWN_APP_SESSIONS;
    let key = source_key(desk, desk_id);
    let path = cwd
        .join(".lab-transcripts")
        .join(format!("{desk_id}.jsonl"));
    let lines = [
        line("user", real, &json!("Add retries to the sync client"), None),
        line(
            "assistant",
            real + 5_000,
            &json!([{"type": "text", "text": "Added retries; the 4 tests pass."}]),
            Some(100),
        ),
        line(
            "user",
            asked,
            &json!([{"type": "text", "text": note_turns::question("7:58 PM")}]),
            None,
        ),
        line(
            "assistant",
            answered,
            &json!([{"type": "text", "text": ANSWER}]),
            Some(7),
        ),
    ];
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    // The note, as the report marked it before it asked.
    state.notes.mark(NoteTurn {
        id: "n1".into(),
        session: key.clone(),
        conversation: Some(desk_id.into()),
        route: "connector".into(),
        asked_ms: asked,
        answered_ms: Some(answered),
        project: None,
        answer: Some(ANSWER.into()),
        worked: false,
        woken: true,
        since: "7:58 PM".into(),
    });
    let is_note = |text: &str| note_turns::is_note_request(text) || text.contains("Left: docs");

    // Feed: the session's turn ends are its own turn's only.
    let ends =
        crate::features::feed::turns::ends_of(&path, &crate::features::feed::turns::Budget::page())
            .unwrap();
    assert_eq!(
        ends.iter().map(|e| e.at_ms).collect::<Vec<_>>(),
        [real + 5_000],
        "feed"
    );

    // Digest: the window's turns are its own turn's only.
    let window = crate::features::digest::rollup::Window {
        start_ms: real - 1,
        end_ms: now,
    };
    let turns = crate::features::digest::turn_facts::read(
        &path,
        window,
        false,
        &crate::features::feed::turns::Budget::page(),
    );
    assert!(
        turns.len() == 1 && !turns[0].words.as_deref().is_some_and(is_note),
        "digest: {turns:?}"
    );

    // Reports (the next report's what-changed): the turn read is the
    // user's own request and its reply.
    let read = crate::features::review::turn::read(&path, None).unwrap();
    assert!(
        read.request.as_deref() == Some("Add retries to the sync client")
            && !read.reply.as_deref().is_some_and(is_note),
        "reports: {read:?}"
    );

    // Bot context: the turns quoted to Bot leave the note out.
    let shown = crate::features::conversations::last_messages::shown_turns(&path, 12).unwrap();
    assert!(
        shown
            .iter()
            .all(|t| !is_note(&crate::features::conversations::last_messages::words_of(t))),
        "Bot context"
    );

    // Search: no searchable line holds the question or the answer.
    let bytes = std::fs::read(&path).unwrap();
    let searchable = crate::transcript_text::lines_of(&bytes, 0);
    assert!(
        !searchable.is_empty() && searchable.iter().all(|(_, _, text)| !is_note(text)),
        "search: {searchable:?}"
    );

    // Quality: one turn, its own.
    let scan = crate::features::quality::transcript::scan_file(Some(&path), now);
    assert_eq!(scan.turns, 1, "quality");

    // Usage attribution: the session's tokens are its own turn's.
    let input: u64 = scan.events.iter().map(|e| e.tokens.input).sum();
    assert_eq!(input, 100, "usage attribution");

    // Unread counts: the list's last activity is before the ask.
    let rows = crate::features::conversations::commands::rows_by_key(
        &state,
        &[(desk.to_owned(), desk_id.to_owned())],
    )
    .unwrap();
    let row = rows.into_iter().next().unwrap();
    assert!(
        row.last_activity_ms.is_some_and(|at| at < asked),
        "unread counts: {:?}",
        row.last_activity_ms
    );

    // Needs: Home's sources carry the same last activity (a reviewed
    // session's "review" need never opens again for a note).
    let sources = crate::features::notifications::needs::read_sources(&state, now);
    assert!(
        sources
            .conversations
            .iter()
            .filter(|c| c.id == desk_id)
            .all(|c| c.last_activity_ms.is_some_and(|at| at < asked)),
        "needs"
    );

    // Notifications: the note's turn working, then idle, is no turn
    // that finished.
    crate::features::notifications::conversation_moved(
        &state,
        &key,
        Some(&row),
        &[Observed::StateEntered {
            state: SessionState::Working,
        }],
    );
    assert!(
        !state.notifier.working_for_test(&key),
        "notifications: a note's turn is never a turn under way"
    );

    // Mark reviewed: a session that ended (the only kind marked reviewed)
    // is never asked, so its review never opens again.
    let mut ended = crate::features::bot::world::tests_support::row(
        crate::features::bot::dto::BotRowKind::Session,
        "ended",
        Some(crate::features::bot::dto::BotState::Ended),
    );
    ended.desktop = true;
    let facts = Facts {
        row: &ended,
        route: Ok(Route::Connector),
        typed_lately: false,
        near_limit: false,
        last_asked: None,
    };
    assert_eq!(decide(&facts, now), Err(Skip::NotOpen), "Mark reviewed");

    // Watches and report triggers: what the note's turn does is never
    // published; the same session's real turn end is (the control).
    let writers = Writers::for_tests();
    {
        let storage = state.storage.lock().unwrap();
        WatchStore::new(&storage, &Registry::shipped())
            .create(
                &writers.watches,
                &RedactionSecrets,
                &Watch {
                    id: WatchId("w-f9".into()),
                    targets: vec![WatchTarget::Any],
                    matching: Matching::Each,
                    conditions: vec![Condition {
                        code: "finishes".into(),
                        param: None,
                    }],
                    lifetime: Lifetime::Always,
                    paused: false,
                    even_in_quiet_hours: true,
                    created_ms: real - 60_000,
                },
                &Origin::WatchesView,
                real - 60_000,
            )
            .unwrap();
    }
    crate::features::watches::runtime::start(&state);
    let ended_turn = || {
        vec![Observed::TurnEnded {
            outcome: TurnOutcome::Completed,
        }]
    };
    crate::features::observe::publish_for_session(&state, &key, ended_turn(), answered);
    std::thread::sleep(Duration::from_millis(300));
    let (watched, triggered) = (watch_told(&state), state.digests.changed());
    // The control: the real turn's end, outside the note's span.
    crate::features::observe::publish_for_session(&state, &key, ended_turn(), real + 5_000);
    let heard = until(|| state.digests.changed() > triggered || watch_told(&state) > watched);
    assert!(heard, "the control is heard: the bus runs");
    assert_eq!(watched, 0, "watches");
    assert_eq!(triggered, 0, "report triggers");
}
