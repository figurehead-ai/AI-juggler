#![allow(clippy::unwrap_used)]

use super::*;

#[path = "every_session_tests.rs"]
mod every_session;

#[test]
fn a_plain_branch_names_no_work() {
    // The shared short name (juggler_core::naming::short_name).
    use juggler_core::naming::telling_branch as telling;
    assert_eq!(telling(Some("main")), None);
    assert_eq!(telling(Some("Master")), None);
    assert_eq!(telling(Some("fix/limits")), Some("fix/limits"));
    assert_eq!(telling(None), None);
}

#[test]
fn a_need_quotes_its_session_as_the_rail_does() {
    assert_eq!(
        quoted("asks", "payments-api"),
        "“payments-api” needs your reply"
    );
    assert_eq!(quoted("stuck", "web"), "“web” may be stuck");
    assert_eq!(quoted("limit", "web"), "“web” hit its usage limit");
    assert_eq!(quoted("failed", "web"), "“web” stopped with an error");
    assert_eq!(quoted("review", "web"), "“web” is done — review it");
}

#[test]
fn reasons_read_as_one_sentence() {
    assert_eq!(
        reason_sentence(&["memory is low".to_owned(), "swap is busy".to_owned()]),
        "Memory is low; swap is busy"
    );
    assert_eq!(
        reason_sentence(&["macOS is compressing memory".to_owned()]),
        "macOS is compressing memory"
    );
    assert_eq!(reason_sentence(&[]), "");
}

#[test]
fn the_month_starts_on_the_local_first() {
    let day = 86_400_000;
    // 2027-03-15 12:00 UTC: 20_892 days after 1970-01-01.
    let mid_march = 20_892 * day + 12 * 3_600_000;
    let first = month_start(mid_march, 0);
    assert_eq!(first, (20_892 - 14) * day);
    // Two hours ahead of UTC: local midnight is 22:00 UTC the day before.
    assert_eq!(
        month_start(mid_march, 2),
        (20_892 - 14) * day - 2 * 3_600_000
    );
}

#[test]
fn with_nothing_to_read_nothing_needs_the_user() {
    let (needs, open) = work_out(&NeedSources::default());
    assert!(needs.is_empty());
    assert_eq!(open, OpenNowInput::default());
}

#[test]
fn saving_a_seen_mark_or_a_shown_app_refreshes_needs_you_at_once() {
    assert!(reads_setting("conversation_seen"));
    assert!(reads_setting("show_sessions_from.claude-desktop"));
    assert!(
        !reads_setting("rail_order"),
        "other settings wait for the tick"
    );
    assert!(!reads_setting("conversation_seen_extra"));
}

/// The rc29 walk: an answered ask's "Asks you" stayed in Needs you about
/// 1.5 min while the session's row read Idle (its tool's own word). What
/// the tool says now wins: it asks only while it says it asks.
#[test]
fn a_session_its_tool_calls_idle_asks_nothing() {
    use crate::features::sessions::dto::NeedsAttention;
    let asks = Some(NeedsAttention::WaitingUser);
    assert_eq!(kind_of(asks, "waiting_user", Some("idle")), None);
    assert_eq!(kind_of(asks, "waiting_user", Some("working")), None);
    assert_eq!(
        kind_of(asks, "waiting_user", Some("asks_you")),
        Some("asks")
    );
    // No word of its own (a terminal without hooks): its stored state.
    assert_eq!(kind_of(asks, "waiting_user", None), Some("asks"));
    assert_eq!(kind_of(None, "waiting_user", None), Some("asks"));
    // Other needs stand whatever it says.
    assert_eq!(
        kind_of(
            Some(NeedsAttention::QuotaBlocked),
            "quota_blocked",
            Some("idle")
        ),
        Some("limit")
    );
}

/// The 0.4.6 RC walk P8: two tools' folders both labelled "default", both
/// not signed in, read "default needs its sign-in" twice on Home, the rail
/// and the bell. Each is named by its whole App then; one alone stays short.
#[test]
fn sign_ins_sharing_a_label_are_named_by_their_app() {
    let folder = |id: &str, provider: &str, label: &str| AccountInfo {
        id: id.to_owned(),
        provider: provider.to_owned(),
        label: label.to_owned(),
        plan: None,
        login_state: "logged_out".to_owned(),
        cleanup_opt_in: false,
        renewal_date: None,
        preview_opt_in: false,
        import_source_path: None,
        import_origin: None,
        imported_at: None,
        in_place: false,
        is_default: None,
        service: None,
        subscription_id: None,
        app_colour_slot: None,
        account_colour_slot: None,
        agent_tools_why: None,
    };
    let mut sources = NeedSources::default();
    sources
        .tool_names
        .insert("opencode".to_owned(), "OpenCode".to_owned());
    sources
        .tool_names
        .insert("kimi-code".to_owned(), "Kimi Code".to_owned());
    sources
        .tool_names
        .insert("claude-code".to_owned(), "Claude Code".to_owned());
    sources.accounts = vec![
        folder("oc", "opencode", "default"),
        folder("kimi", "kimi-code", "default"),
        folder("w", "claude-code", "Work Max"),
    ];
    let (needs, _) = work_out(&sources);
    let titles: Vec<&str> = needs
        .iter()
        .filter(|need| need.kind == "signin")
        .map(|need| need.title.as_str())
        .collect();
    assert_eq!(
        titles,
        [
            "OpenCode CLI · default needs its sign-in",
            "Kimi Code CLI · default needs its sign-in",
            "Work Max needs its sign-in"
        ],
        "{titles:?}"
    );
}
