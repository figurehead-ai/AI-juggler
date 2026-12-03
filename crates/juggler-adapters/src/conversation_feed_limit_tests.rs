//! 0.5.5 J18: a turn its tool stopped at a limit is a stop, never the
//! agent's reply. The lines are shaped as each tool writes them (Claude
//! Code's `error: "rate_limit"` line, the same in the Claude app's Code
//! tab; read from real transcripts' shapes, every value here invented).

use super::*;
use crate::transcript_tail::TailLog as _;
use juggler_core::quota::WindowKind;

/// Epoch seconds of the invented reset (2026-12-06 16:00 UTC).
const RESET_S: i64 = 1_796_572_800;

fn feed(lines: &[String]) -> TurnLog {
    let bytes = (lines.join("\n") + "\n").into_bytes();
    let mut log = TurnLog::new(Lines::Session);
    log.feed_at(&bytes, 0);
    log
}

fn prompt(uuid: &str, words: &str, at: &str) -> String {
    serde_json::json!({
        "type": "user", "uuid": uuid, "sessionId": "s-1", "timestamp": at,
        "message": {"role": "user", "content": words},
    })
    .to_string()
}

fn reply(uuid: &str, words: &str, at: &str) -> String {
    serde_json::json!({
        "type": "assistant", "uuid": uuid, "sessionId": "s-1", "timestamp": at,
        "message": {"id": format!("m-{uuid}"), "role": "assistant", "model": "claude-test", "content": [{"type": "text", "text": words}]},
    })
    .to_string()
}

/// The line Claude Code writes when a limit refuses a request (its shape
/// from real transcripts: `entrypoint` `cli` in a terminal,
/// `claude-desktop` in the Claude app's Code tab).
fn limit_line(uuid: &str, entrypoint: &str, kind: &str, words: &str, at: &str) -> String {
    let info = serde_json::json!({"status": "rejected", "rateLimitType": kind, "resetsAt": RESET_S, "isUsingOverage": false, "overageStatus": "rejected", "overageDisabledReason": "org_level_disabled"});
    serde_json::json!({
        "parentUuid": "p", "isSidechain": false, "userType": "external", "cwd": "/w/p", "sessionId": "s-1",
        "version": "2.1.302", "gitBranch": "main", "entrypoint": entrypoint, "type": "assistant", "uuid": uuid, "timestamp": at,
        "message": {"id": format!("m-{uuid}"), "model": "<synthetic>", "role": "assistant", "stop_reason": "stop_sequence", "type": "message",
            "usage": {"input_tokens": 0, "output_tokens": 0, "cache_creation_input_tokens": 0, "cache_read_input_tokens": 0},
            "content": [{"type": "text", "text": words}]},
        "requestId": "r1", "error": "rate_limit", "isApiErrorMessage": true, "apiErrorStatus": 429, "apiError": "limit",
        "apiErrorParams": {"rate_limit_info": info},
        "quotaLimits": info,
    })
    .to_string()
}

const WEEKLY: &str = "You've hit your weekly limit · resets Dec 6 at 11am (America/New_York)";
const SESSION: &str = "You've hit your session limit · resets 3:40pm (America/New_York)";

#[test]
fn a_limit_line_in_a_terminal_and_in_the_claude_app_is_a_stop_with_its_window_and_reset() {
    for (entrypoint, kind, words, window) in [
        (
            "cli",
            "seven_day",
            WEEKLY,
            WindowKind::Weekly { anchor_ms: None },
        ),
        (
            "claude-desktop",
            "seven_day",
            WEEKLY,
            WindowKind::Weekly { anchor_ms: None },
        ),
        ("cli", "five_hour", SESSION, WindowKind::FiveHour),
        ("claude-desktop", "five_hour", SESSION, WindowKind::FiveHour),
    ] {
        let log = feed(&[
            prompt("u1", "go on with the parser", "2026-12-03T09:00:00Z"),
            limit_line("a1", entrypoint, kind, words, "2026-12-03T09:00:02Z"),
        ]);
        let turns = log.turns();
        assert_eq!(turns.len(), 2, "{entrypoint} {kind}");
        let agent = &turns[1];
        assert_eq!(agent.speaker, Speaker::Assistant);
        assert!(
            agent.blocks.is_empty(),
            "the limit's words are no reply: {entrypoint}"
        );
        assert_eq!(agent.text(), "");
        let hit = agent.limit.expect("a stop");
        assert_eq!(hit.window, Some(window));
        assert_eq!(
            hit.resets_at_ms,
            Some(RESET_S * 1000),
            "epoch seconds, as written"
        );
        assert_eq!(
            Some(hit.at_ms),
            juggler_core::time::timestamp_ms("2026-12-03T09:00:02Z")
        );
    }
}

#[test]
fn each_retry_at_the_limit_is_one_stop_and_a_reply_after_it_clears_it() {
    // The maintainer's 0.5.4 Nightly: the limit's words three times over,
    // read as one reply. Now: one stop, no words.
    let log = feed(&[
        prompt("u1", "continue", "2026-12-03T09:00:00Z"),
        limit_line(
            "a1",
            "claude-desktop",
            "seven_day",
            WEEKLY,
            "2026-12-03T09:00:01Z",
        ),
        limit_line(
            "a2",
            "claude-desktop",
            "seven_day",
            WEEKLY,
            "2026-12-03T09:00:05Z",
        ),
        limit_line(
            "a3",
            "claude-desktop",
            "seven_day",
            WEEKLY,
            "2026-12-03T09:00:09Z",
        ),
        // The same line again (a resumed file repeats it): read once.
        limit_line(
            "a3",
            "claude-desktop",
            "seven_day",
            WEEKLY,
            "2026-12-03T09:00:09Z",
        ),
    ]);
    assert_eq!(log.turns().len(), 2);
    let agent = &log.turns()[1];
    assert!(agent.blocks.is_empty());
    assert!(agent.limit.is_some());
    assert_eq!(
        agent.at_ms,
        juggler_core::time::timestamp_ms("2026-12-03T09:00:09Z")
    );

    // The model answered after the stop (a retry got through): it carried on.
    let log = feed(&[
        prompt("u1", "continue", "2026-12-03T09:00:00Z"),
        limit_line("a1", "cli", "five_hour", SESSION, "2026-12-03T09:00:01Z"),
        reply("a2", "Rewrote the parser.", "2026-12-03T14:00:00Z"),
    ]);
    let agent = &log.turns()[1];
    assert_eq!(agent.limit, None);
    assert_eq!(agent.text(), "Rewrote the parser.");
}

#[test]
fn a_stop_after_work_keeps_the_work_and_a_subagents_stop_is_not_the_sessions() {
    let log = feed(&[
        prompt("u1", "fix the build", "2026-12-03T09:00:00Z"),
        reply(
            "a1",
            "Looking at the failing step first.",
            "2026-12-03T09:00:02Z",
        ),
        limit_line("a2", "cli", "five_hour", SESSION, "2026-12-03T09:00:09Z"),
    ]);
    let agent = &log.turns()[1];
    assert_eq!(agent.text(), "Looking at the failing step first.");
    assert!(agent.limit.is_some());

    let mut sub: serde_json::Value = serde_json::from_str(&limit_line(
        "a3",
        "cli",
        "five_hour",
        SESSION,
        "2026-12-03T09:00:09Z",
    ))
    .unwrap();
    sub["isSidechain"] = serde_json::Value::Bool(true);
    let log = feed(&[
        prompt("u1", "fix the build", "2026-12-03T09:00:00Z"),
        reply("a1", "Done: the build passes.", "2026-12-03T09:00:02Z"),
        sub.to_string(),
    ]);
    assert_eq!(log.turns()[1].limit, None);
    assert_eq!(log.turns()[1].text(), "Done: the build passes.");
}

#[test]
fn a_rate_limit_line_naming_no_window_is_still_a_stop_and_other_errors_stay_words() {
    let mut line: serde_json::Value = serde_json::from_str(&limit_line(
        "a1",
        "cli",
        "seven_day",
        WEEKLY,
        "2026-12-03T09:00:02Z",
    ))
    .unwrap();
    line.as_object_mut().unwrap().remove("quotaLimits");
    line.as_object_mut().unwrap().remove("apiErrorParams");
    let log = feed(&[prompt("u1", "go", "2026-12-03T09:00:00Z"), line.to_string()]);
    let hit = log.turns()[1].limit.expect("a stop");
    assert_eq!((hit.window, hit.resets_at_ms), (None, None));

    let mut other: serde_json::Value = line.clone();
    other["error"] = serde_json::Value::String("server_error".into());
    let log = feed(&[
        prompt("u1", "go", "2026-12-03T09:00:00Z"),
        other.to_string(),
    ]);
    assert_eq!(log.turns()[1].limit, None);
    assert_eq!(log.turns()[1].text(), WEEKLY);
}

#[test]
fn the_same_words_said_again_right_after_are_kept_once() {
    let log = feed(&[
        prompt("u1", "go", "2026-12-03T09:00:00Z"),
        reply(
            "a1",
            "API Error: Server error mid-response.",
            "2026-12-03T09:00:01Z",
        ),
        reply(
            "a2",
            "API Error: Server error mid-response.",
            "2026-12-03T09:00:03Z",
        ),
        reply("a3", "Retried: it went through.", "2026-12-03T09:00:05Z"),
    ]);
    assert_eq!(
        log.turns()[1].text(),
        "API Error: Server error mid-response.\n\nRetried: it went through."
    );
}

/// A Codex rollout line (`{timestamp, type, payload}`).
fn rollout(at: &str, kind: &str, payload: serde_json::Value) -> String {
    serde_json::json!({"timestamp": at, "type": kind, "payload": payload}).to_string()
}

/// A `token_count` reading as Codex writes it: the 5-hour window
/// (`primary`, 300 minutes) and the week (`secondary`, 10080), each its
/// percent used and reset in epoch seconds.
fn reading(at: &str, five: f64, week: f64) -> String {
    rollout(
        at,
        "event_msg",
        serde_json::json!({"type": "token_count",
            "info": {"last_token_usage": {"input_tokens": 1200, "cached_input_tokens": 200, "output_tokens": 300, "reasoning_output_tokens": 40}},
            "rate_limits": {"limit_id": "codex", "limit_name": null, "individual_limit": null, "plan_type": "plus", "credits": null, "spend_control_reached": null, "rate_limit_reached_type": null,
                "primary": {"used_percent": five, "window_minutes": 300, "resets_at": RESET_S - 3 * 24 * 3600},
                "secondary": {"used_percent": week, "window_minutes": 10080, "resets_at": RESET_S}}}),
    )
}

/// A turn Codex ended at its limit: `task_complete` with its error (the
/// shape from real rollouts; the message is the tool's).
fn codex_limit(at: &str) -> String {
    rollout(
        at,
        "event_msg",
        serde_json::json!({"type": "task_complete", "turn_id": "t-2", "started_at": 1, "completed_at": 2, "duration_ms": 900, "last_agent_message": null,
            "error": {"codex_error_info": "usage_limit_exceeded", "message": "You’ve hit your usage limit. Visit https://example.invalid/usage to purchase more credits or try again at Dec 6th, 2026 11:00 AM."}}),
    )
}

fn codex_ask(at: &str, words: &str) -> String {
    rollout(
        at,
        "response_item",
        serde_json::json!({"type": "message", "role": "user", "content": [{"type": "input_text", "text": words}]}),
    )
}

#[test]
fn a_codex_turn_ended_at_its_limit_is_a_stop_its_window_and_reset_from_the_reading_before_it() {
    let log = feed(&[
        rollout(
            "2026-12-03T09:00:00Z",
            "session_meta",
            serde_json::json!({"id": "t-1", "originator": "codex_cli_rs"}),
        ),
        rollout(
            "2026-12-03T09:00:00Z",
            "turn_context",
            serde_json::json!({"model": "gpt-test"}),
        ),
        codex_ask("2026-12-03T09:00:01Z", "carry on with the release notes"),
        reading("2026-12-03T09:00:03Z", 41.0, 100.0),
        codex_limit("2026-12-03T09:00:03Z"),
    ]);
    let turns = log.turns();
    assert_eq!(turns.len(), 2);
    let agent = &turns[1];
    assert_eq!(agent.speaker, Speaker::Assistant);
    assert!(agent.blocks.is_empty(), "the limit's message is no reply");
    let hit = agent.limit.expect("a stop");
    assert_eq!(hit.window, Some(WindowKind::Weekly { anchor_ms: None }));
    assert_eq!(hit.resets_at_ms, Some(RESET_S * 1000));

    // As real rollouts have it: the reading at the stop is empty (its
    // windows null), so the stop names no window (the app asks the
    // Account's runway); an earlier full reading isn't taken for it.
    let empty = rollout(
        "2026-12-03T09:00:03Z",
        "event_msg",
        serde_json::json!({"type": "token_count", "info": null,
            "rate_limits": {"limit_id": "codex", "primary": null, "secondary": null, "credits": null, "plan_type": null, "rate_limit_reached_type": null}}),
    );
    let log = feed(&[
        codex_ask("2026-12-03T08:00:01Z", "go"),
        reading("2026-12-03T08:00:03Z", 41.0, 100.0),
        codex_ask("2026-12-03T09:00:01Z", "go on"),
        empty,
        codex_limit("2026-12-03T09:00:03Z"),
    ]);
    let hit = log.turns().back().unwrap().limit.expect("a stop");
    assert_eq!((hit.window, hit.resets_at_ms), (None, None));
    assert_eq!(
        Some(hit.at_ms),
        juggler_core::time::timestamp_ms("2026-12-03T09:00:03Z")
    );

    // Another error ends a turn as before: no stop.
    let other = rollout(
        "2026-12-03T09:00:03Z",
        "event_msg",
        serde_json::json!({"type": "task_complete", "last_agent_message": null, "error": {"codex_error_info": "server_overloaded", "message": "Selected model is at capacity."}}),
    );
    let log = feed(&[codex_ask("2026-12-03T09:00:01Z", "go"), other]);
    assert!(log.turns().iter().all(|turn| turn.limit.is_none()));
}
