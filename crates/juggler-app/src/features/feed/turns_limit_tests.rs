#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

//! 0.5.5 J18: a Claude app conversation whose turns its tool stopped at
//! the weekly limit (the maintainer's 0.5.4 Nightly: three turns, each
//! ended by the limit's line, posted as "replied "You've hit your weekly
//! limit · …" Finished; nothing waits on you"). Read by the real adapter
//! from a lab transcript in the Claude app's shape: each turn is a stop,
//! its facts carry the limit (window and reset), never the limit's words;
//! the newest waits on the user (L2), the older ones are history (L1).

use std::path::Path;

use juggler_core::model::Confidence;
use juggler_core::quota::{QuotaSample, WindowKind};
use serde_json::json;

use super::tests::{lab, line, mine, page};

/// Epoch seconds of the invented reset: far ahead, so it still waits.
const RESET_S: i64 = 4_102_444_800;

/// The line Claude Code writes in the Claude app's Code tab when the
/// weekly limit refuses a request (its shape from real transcripts; every
/// value invented). `with_record`: its `quotaLimits` and
/// `apiErrorParams` (a line without them names no window or reset).
fn limit_line(uuid: &str, at: &str, cwd: &Path, with_record: bool) -> String {
    let info = json!({"status": "rejected", "rateLimitType": "seven_day", "resetsAt": RESET_S, "isUsingOverage": false});
    let mut line = json!({
        "type": "assistant", "uuid": uuid, "sessionId": super::tests::SESSION, "cwd": cwd,
        "entrypoint": "claude-desktop", "timestamp": at,
        "message": {"id": format!("m-{uuid}"), "model": "<synthetic>", "role": "assistant", "stop_reason": "stop_sequence", "type": "message",
            "usage": {"input_tokens": 0, "output_tokens": 0},
            "content": [{"type": "text", "text": "You've hit your weekly limit · resets Dec 6 at 11am (America/New_York)"}]},
        "error": "rate_limit", "isApiErrorMessage": true,
    });
    if with_record {
        line["quotaLimits"] = info.clone();
        line["apiErrorParams"] = json!({"rate_limit_info": info});
    }
    line.to_string()
}

fn stopped_three_times(cwd: &Path, with_record: bool) -> Vec<String> {
    vec![
        line(
            "user",
            "2026-11-26T09:00:00Z",
            &json!("Ship the release notes"),
            cwd,
        ),
        limit_line("l1", "2026-11-26T09:00:02Z", cwd, with_record),
        line("user", "2026-11-26T09:20:00Z", &json!("continue"), cwd),
        limit_line("l2", "2026-11-26T09:20:01Z", cwd, with_record),
        line("user", "2026-11-26T09:40:00Z", &json!("continue"), cwd),
        // Two retries at the limit: one stop.
        limit_line("l3", "2026-11-26T09:40:01Z", cwd, with_record),
        limit_line("l4", "2026-11-26T09:40:04Z", cwd, with_record),
    ]
}

#[test]
fn each_turn_the_limit_stopped_is_a_stop_the_newest_waiting_none_a_reply() {
    let lab = lab(|cwd| stopped_three_times(cwd, true));
    let feed = page(&lab.state, None, 30);
    let posts = mine(&feed.items);
    assert_eq!(posts.len(), 3, "one post per turn: {posts:#?}");
    for post in &posts {
        let turn = post.facts.turn.as_ref().expect("its facts");
        let limit = turn.limit.as_ref().expect("a stop");
        assert_eq!(limit.window.as_deref(), Some("weekly"));
        assert_eq!(limit.resets_at_ms, Some(RESET_S * 1000));
        assert_eq!(
            (turn.said.as_deref(), turn.excerpt.as_deref()),
            (None, None),
            "the limit's words are no reply"
        );
        let words = serde_json::to_string(post).unwrap();
        assert!(
            !words.contains("hit your"),
            "nothing of the limit's message: {words}"
        );
    }
    assert_eq!(posts[0].level, 2, "the newest stop waits on you");
    assert_eq!(
        (posts[1].level, posts[2].level),
        (1, 1),
        "older stops are history"
    );
    assert!(
        posts[0]
            .rollup
            .as_deref()
            .is_some_and(|key| key.ends_with(":L2"))
    );
}

#[test]
fn a_stop_whose_line_names_no_reset_takes_the_accounts_runway() {
    let lab = lab(|cwd| stopped_three_times(cwd, false));
    let stopped = juggler_core::time::timestamp_ms("2026-11-26T09:40:04Z").unwrap();
    {
        let storage = lab.state.storage.lock().unwrap();
        let reading = |ts: i64, used_pct: f64, resets: i64| QuotaSample {
            ts,
            used_pct,
            resets_at: Some(resets),
            confidence: Confidence::Measured,
            held_until: None,
        };
        let usage = storage.usage();
        // The week used up a minute before the stop; the 5 hours not.
        usage
            .insert_sample(
                &lab.account,
                WindowKind::Weekly { anchor_ms: None },
                &reading(stopped - 60_000, 100.0, RESET_S * 1000),
            )
            .unwrap();
        usage
            .insert_sample(
                &lab.account,
                WindowKind::FiveHour,
                &reading(stopped - 60_000, 30.0, stopped + 3_600_000),
            )
            .unwrap();
    }
    let feed = page(&lab.state, None, 30);
    let posts = mine(&feed.items);
    let limit = posts[0]
        .facts
        .turn
        .as_ref()
        .and_then(|turn| turn.limit.as_ref())
        .expect("a stop");
    assert_eq!(
        limit.window.as_deref(),
        Some("weekly"),
        "the window the runway read used up"
    );
    assert_eq!(limit.resets_at_ms, Some(RESET_S * 1000));
    // An older stop isn't looked up (only a waiting one).
    let older = posts[2]
        .facts
        .turn
        .as_ref()
        .and_then(|turn| turn.limit.as_ref())
        .unwrap();
    assert_eq!((older.window.as_deref(), older.resets_at_ms), (None, None));
}

#[test]
fn a_long_reply_is_cut_at_a_word_with_an_ellipsis() {
    let long = format!("{} ends here", "word ".repeat(80).trim_end());
    let lab = lab(|cwd| {
        vec![
            line("user", "2026-11-26T09:00:00Z", &json!("Write it out"), cwd),
            line(
                "assistant",
                "2026-11-26T09:00:05Z",
                &json!([{"type": "text", "text": long}]),
                cwd,
            ),
        ]
    });
    let feed = page(&lab.state, None, 30);
    let said = mine(&feed.items)[0]
        .facts
        .turn
        .as_ref()
        .and_then(|turn| turn.said.clone())
        .expect("its words");
    assert!(said.ends_with("word…"), "cut at a word: {said}");
    assert!(said.chars().count() <= 240);
}
