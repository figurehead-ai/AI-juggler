//! 0.5.7 (the maintainer's ruling, 2026-12-06: every session alike): a
//! paired console sees every session on this Mac. A session in the user's
//! own Desktop or CLI app crosses the link as the same row an AI Juggler
//! session does (`SessionDelta`, through the same outbox), keyed by its key
//! (`sessions::seen::key_of`).
//!
//! What crosses, and only that (as `durable_delta` sends for any session):
//! the tool, the account's label, a status word, the folder's NAME, when it
//! started and was last active, and the App kind ("terminal" | "desktop").
//! Never its title, its folder's path, its transcript or a message. The key
//! carries AI Juggler's own account id and the tool's id for the
//! conversation, as an AI Juggler session's id is AI Juggler's own.
//!
//! Which: the window's working set (open, idle in an app, or active this
//! week), newest first, at most [`MOST`]; a headless run (D-102) never.

use std::sync::Arc;

use juggler_link::proto;

use crate::features::conversations::dto::ConversationInfo;
use crate::state::AppState;

/// The most sent in one pass (the working set's own bound).
const MOST: usize = 200;

/// The status word a console reads (`SessionStatus::as_str`'s), for a
/// session in the user's own app: open, by its state; closed, finished, or
/// handed over when a switch rested it (`switch::rest`).
fn status_of(row: &ConversationInfo, stuck: bool, rested: bool) -> &'static str {
    if crate::features::sessions::shown::conversation_open(row) {
        match row.state.as_deref() {
            Some("asks_you") => "waiting_user",
            _ if stuck => "stuck",
            _ => "running",
        }
    } else if rested {
        "handed_over"
    } else {
        "finished"
    }
}

/// Whether a console gets this row: not one a session of the app's own
/// records runs (that session's row crosses), not a script's run, and not
/// a run in the background while it runs. The link has no status for it,
/// and "finished" would say it ended (0.5.11), so it crosses once it ends.
fn crosses(row: &ConversationInfo) -> bool {
    row.session_id.is_none()
        && !row.app_unlisted
        && !crate::features::sessions::shown::conversation_running_headless(row)
}

/// The durable rows of the sessions in the user's own apps, as
/// `durable_delta` makes one for an AI Juggler session. Takes the storage
/// lock for a moment; the caller holds none.
pub(super) fn durable(state: &Arc<AppState>, now_ms: i64) -> Vec<proto::SessionDelta> {
    let mut rows: Vec<ConversationInfo> =
        crate::features::conversations::commands::working_impl(state, now_ms)
            .unwrap_or_default()
            .into_iter()
            .filter(crosses)
            .collect();
    rows.sort_by_key(|row| std::cmp::Reverse(row.last_activity_ms.or(row.started_ms).unwrap_or(0)));
    rows.truncate(MOST);
    let rested = crate::features::switch::rest::rested(state);
    rows.iter()
        .map(|row| {
            let key = crate::features::sessions::seen::key_of(row);
            let stuck = crate::features::sessions::attention::conversation_stuck(state, &key);
            let resting = rested.contains(&crate::features::conversations::archive::key_of(
                &row.account_id,
                &row.id,
            ));
            delta_of(row, key, status_of(row, stuck, resting))
        })
        .collect()
}

fn delta_of(row: &ConversationInfo, key: String, status: &str) -> proto::SessionDelta {
    // The folder's name, as `durable_delta` sends it (never the path).
    let project_name = row
        .cwd
        .as_deref()
        .map(std::path::Path::new)
        .and_then(std::path::Path::file_name)
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| !name.is_empty());
    let started = row.started_ms.or(row.last_activity_ms).unwrap_or(0);
    proto::SessionDelta {
        instance_id: key,
        provider_id: row.tool.clone(),
        account_label: row.account_label.clone(),
        status: status.to_owned(),
        updated_at_ms: row.last_activity_ms.unwrap_or(started),
        model: None,
        model_source: "unknown".to_owned(),
        project_name,
        started_at_ms: started,
        last_activity_ms: row.last_activity_ms,
        cpu_percent: None,
        rss_bytes: None,
        process_count: None,
        kind: if row.in_a_terminal() {
            "terminal"
        } else {
            "desktop"
        }
        .to_owned(),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test (QUALITY.md §2)")]
    use super::{crosses, delta_of, status_of};
    use crate::features::conversations::dto::ConversationInfo;

    fn row(live: bool, state: Option<&str>) -> ConversationInfo {
        ConversationInfo {
            tool: "claude-code".into(),
            account_id: "acct-work".into(),
            account_label: "Work".into(),
            cwd: Some("/work/space/blog".into()),
            title: Some("Tidy the build script".into()),
            started_ms: Some(1_000),
            last_activity_ms: Some(2_000),
            live,
            state: state.map(str::to_owned),
            ..crate::test_support::conversation("c-1")
        }
    }

    /// 0.5.11 (the one-rule ruling): a console reads a session in the
    /// user's own app as open (running, asking or stuck) exactly where Bot
    /// does (its `outside_row`), by `sessions::shown::conversation_open`:
    /// a live headless run crosses as finished.
    #[test]
    fn a_console_reads_open_where_bot_does() {
        for live in [false, true] {
            for background in [false, true] {
                let mut r = row(live, Some("working"));
                r.background = background;
                // A run in the background never crosses while it runs, so
                // no console reads it as finished (0.5.11).
                assert_eq!(
                    crosses(&r),
                    !(live && background),
                    "live {live}, background {background}"
                );
                let bot = crate::features::bot::world::outside_row(
                    &r,
                    &std::collections::HashMap::new(),
                    2_000,
                    &mut Vec::new(),
                );
                let console_open = status_of(&r, false, false) != "finished";
                assert_eq!(
                    console_open,
                    bot.state
                        .is_some_and(|s| crate::features::bot::check::OPEN.contains(&s)),
                    "live {live}, background {background}"
                );
            }
        }
    }

    /// The ruling: a session in the user's own app crosses as an AI
    /// Juggler session's row does, by its state, and nothing private.
    #[test]
    fn a_session_in_the_users_own_app_crosses_as_any_session_does() {
        assert_eq!(
            status_of(&row(true, Some("working")), false, false),
            "running"
        );
        assert_eq!(status_of(&row(true, Some("idle")), false, false), "running");
        assert_eq!(
            status_of(&row(true, Some("asks_you")), true, false),
            "waiting_user"
        );
        assert_eq!(status_of(&row(true, Some("working")), true, false), "stuck");
        assert_eq!(status_of(&row(false, None), false, false), "finished");
        assert_eq!(status_of(&row(false, None), false, true), "handed_over");

        let sent = delta_of(
            &row(true, Some("working")),
            "conversation:acct-work:c-1".into(),
            "running",
        );
        assert_eq!(sent.instance_id, "conversation:acct-work:c-1");
        assert_eq!(
            sent.project_name.as_deref(),
            Some("blog"),
            "the folder's name only"
        );
        assert_eq!(
            (sent.started_at_ms, sent.last_activity_ms),
            (1_000, Some(2_000))
        );
        let bytes = format!("{sent:?}");
        assert!(!bytes.contains("Tidy the build script"), "never its title");
        assert!(!bytes.contains("/work/space"), "never its path");
    }
}
