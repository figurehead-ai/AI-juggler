#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

//! D-196: the note turn's marks: the one fixed question, the turns and
//! raw lines it covers, and the time span the live readers skip.

use serde_json::json;

use super::*;
use crate::features::conversations::feed::dto::{TurnBlockInfo, TurnInfo};

pub(crate) fn turn(speaker: &str, text: &str, at_ms: i64) -> TurnInfo {
    TurnInfo {
        id: format!("t{at_ms}"),
        revision: 0,
        offset: 0,
        open: false,
        speaker: speaker.to_owned(),
        blocks: vec![TurnBlockInfo {
            kind: "text".to_owned(),
            text: text.to_owned(),
            ..TurnBlockInfo::default()
        }],
        blocks_hidden: 0,
        at_ms: Some(at_ms),
        model: None,
        redacted: 0,
        usage: None,
        linked_prs: Vec::new(),
        limit: None,
    }
}

pub(crate) fn note(id: &str, session: &str, asked_ms: i64) -> NoteTurn {
    NoteTurn {
        id: id.to_owned(),
        session: session.to_owned(),
        conversation: None,
        route: "driven".to_owned(),
        asked_ms,
        answered_ms: None,
        project: Some("shop-api".to_owned()),
        answer: None,
        worked: false,
        woken: false,
        since: "7:58 PM".to_owned(),
    }
}

#[test]
fn the_question_is_the_one_fixed_question_with_its_time() {
    let q = question("7:58 PM");
    assert!(q.starts_with("AI Juggler asks for your briefing: in 2\u{2013}3 lines, what's done since 7:58 PM, what's left, and anything blocking. Reply only; don't start new work."), "{q}");
    assert!(is_note_request(&q));
    assert!(!is_note_request("Add a briefing page to the docs"));
}

#[test]
fn a_transcripts_note_turn_is_left_out_up_to_the_next_request() {
    let turns = vec![
        turn("you", "Add retries to the sync client", 1),
        turn("assistant", "Added retries; tests pass.", 2),
        turn("you", &question("7:58 PM"), 3),
        turn("assistant", "Done: retries. Left: docs. Blocking: none.", 4),
        turn("you", "Now the docs", 5),
        turn("assistant", "Docs written.", 6),
    ];
    let kept: Vec<i64> = without_notes(turns)
        .iter()
        .map(|t| t.at_ms.unwrap())
        .collect();
    assert_eq!(kept, [1, 2, 5, 6]);
}

#[test]
fn raw_lines_of_a_note_turn_are_skipped_claude_and_codex_alike() {
    let lines = [
        json!({"type": "user", "message": {"role": "user", "content": "Add retries"}}),
        json!({"type": "assistant", "message": {"content": [{"type": "text", "text": "Added."}]}}),
        json!({"type": "user", "message": {"role": "user", "content": [{"type": "text", "text": question("7:58 PM")}]}}),
        json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "progress_note"}]}}),
        // A tool's result is no request: still the note's.
        json!({"type": "user", "message": {"content": [{"type": "tool_result", "content": "ok"}]}}),
        json!({"type": "assistant", "message": {"content": [{"type": "text", "text": "Noted."}]}}),
        json!({"type": "user", "message": {"role": "user", "content": "Next: the docs"}}),
    ];
    let mut skip = LineSkip::default();
    let skipped: Vec<bool> = lines
        .iter()
        .map(|l| skip.skips(l.to_string().as_bytes()))
        .collect();
    assert_eq!(skipped, [false, false, true, true, true, true, false]);
    let codex = [
        json!({"type": "event_msg", "payload": {"type": "user_message", "message": "Fix the build"}}),
        json!({"type": "event_msg", "payload": {"type": "user_message", "message": question("8:00 AM")}}),
        json!({"type": "response_item", "payload": {"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "Done."}]}}),
        json!({"type": "response_item", "payload": {"type": "message", "role": "user", "content": [{"type": "input_text", "text": "Thanks, go on"}]}}),
    ];
    let mut skip = LineSkip::default();
    let skipped: Vec<bool> = codex.iter().map(|l| skip.skips_value(l)).collect();
    assert_eq!(skipped, [false, true, true, false]);
}

#[test]
fn a_note_covers_its_span_by_any_key_of_its_session() {
    let notes = NoteTurns::default();
    let mut asked = note("n1", "c:acct-1:conv-9", 1_000_000);
    asked.route = "connector".to_owned();
    asked.conversation = Some("conv-9".to_owned());
    notes.mark(asked);
    for key in ["c:acct-1:conv-9", "desktop:conv-9", "conv-9"] {
        assert!(notes.covers(key, 1_000_000 + 5_000), "{key}");
        assert!(notes.open_ask(key, 1_000_000 + 5_000).is_some(), "{key}");
    }
    assert!(!notes.covers("other", 1_000_000 + 5_000));
    assert!(
        !notes.covers("desktop:conv-9", 1_000_000 - 10_000),
        "before it"
    );
    // What happened in it counts as just before the ask.
    assert_eq!(
        notes.activity_before("desktop:conv-9", 1_000_000 + 5_000),
        1_000_000 - SLACK_MS - 1
    );
    assert_eq!(notes.activity_before("other", 7), 7);
    // Its connector is woken once.
    let due = notes.wake_due("desktop:conv-9", 1_000_000 + 1).unwrap();
    notes.woke(&due.id);
    assert!(notes.wake_due("desktop:conv-9", 1_000_000 + 2).is_none());
    // Answered: kept, closed, and its span ends a grace after.
    let answered = notes
        .answered("desktop:conv-9", 1_030_000, Some("Done.".into()), false)
        .unwrap();
    assert_eq!(answered.answered_ms, Some(1_030_000));
    assert!(notes.open_ask("desktop:conv-9", 1_030_001).is_none());
    assert!(notes.covers("conv-9", 1_030_000 + GRACE_MS));
    assert!(!notes.covers("conv-9", 1_030_000 + GRACE_MS + 1));
    assert!(
        notes
            .answered("desktop:conv-9", 1_040_000, Some("Again".into()), false)
            .is_none(),
        "one answer per ask"
    );
    assert_eq!(notes.answers_since("conv-9", 1_000_000).len(), 1);
    assert_eq!(notes.last_asked("c:acct-1:conv-9"), Some(1_000_000));
    // An answer after LATE_MAX_MS isn't the note's.
    notes.mark(note("n2", "s2", 0));
    assert!(notes.answered("s2", LATE_MAX_MS + 1, None, false).is_none());
    notes.drop_mark("n2");
    assert!(notes.get("n2").is_none());
}

#[test]
fn the_marks_are_kept_without_words_and_read_once() {
    let storage = juggler_core::storage::Storage::open_in_memory().unwrap();
    let notes = NoteTurns::default();
    notes.mark(note("n1", "s1", 5_000));
    notes.answered("s1", 6_000, Some("token-ish words".into()), false);
    notes.save(&storage);
    let raw = storage.app_settings().get(STORE_KEY).unwrap().unwrap();
    assert!(raw.contains("\"n1\""), "{raw}");
    assert!(!raw.contains("token-ish"), "never the words: {raw}");
    let again = NoteTurns::default();
    again.load(&storage);
    assert_eq!(again.all().len(), 1);
    assert_eq!(again.all()[0].answered_ms, Some(6_000));
    assert!(again.covers("s1", 5_500));
}
