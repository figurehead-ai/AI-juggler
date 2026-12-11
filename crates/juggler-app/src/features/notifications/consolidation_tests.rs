//! ADR-0036 §1.7 through the real path: session statuses become due in
//! the engine, go through the batch, and reach the sink as one
//! notification; quiet hours release as one; nothing while AI Juggler is
//! in front. The clock is the test's ([`super::show_due_at`]).

use std::sync::{Arc, Mutex};

use super::batch::{BATCH_MS, Opens};
use super::{Outgoing, prefs, session_status, show_due_at};
use crate::state::AppState;

/// A state with an account, an App and seven running sessions, each in a
/// folder named for it (`s1` is api … `s7` is cli); every kind on.
fn lab(dir: &std::path::Path) -> Arc<AppState> {
    let state = crate::test_support::seven_sessions(dir);
    crate::test_support::name_seven(&state);
    // A wait is news at once here (AJ-E2904's threshold is the user's).
    state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set("notify.wait_after_min", "0")
        .unwrap();
    prefs::notifications_set_impl(
        &state,
        prefs::SystemNotificationsInfo {
            waiting: true,
            stuck: true,
            limit: true,
            finished: true,
            watch: true,
            ..Default::default()
        },
    )
    .unwrap();
    state
}

/// Now, seen as noon local time (no quiet hours).
fn at_noon(state: &AppState) -> i64 {
    let base = crate::commands::now_millis();
    state.notifier.local_hour_seen(Some(12), base);
    base
}

fn sink(state: &AppState) -> Arc<Mutex<Vec<Outgoing>>> {
    let list = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&list);
    state.notifier.set_sink(Box::new(move |out: &Outgoing| {
        into.lock().unwrap().push(out.clone())
    }));
    list
}

#[test]
fn seven_finishes_in_a_minute_reach_the_system_as_one_notification() {
    let dir = tempfile::tempdir().unwrap();
    let state = lab(dir.path());
    let base = at_noon(&state);
    // Statuses first (no sink yet: due, not sent), then the path runs on
    // the test's clock.
    for i in 1..=7 {
        session_status(&state, &format!("s{i}"), "finished");
    }
    let list = sink(&state);
    let next = show_due_at(&state, base);
    assert!(
        list.lock().unwrap().is_empty(),
        "calm finishes wait for the batch"
    );
    assert_eq!(next, Some(base + BATCH_MS));
    assert_eq!(
        show_due_at(&state, base + BATCH_MS),
        None,
        "the burst is out"
    );
    let sent = list.lock().unwrap().clone();
    assert_eq!(sent.len(), 1, "one notification, not seven: {sent:?}");
    assert_eq!(sent[0].title, "api finished · 6 more");
    assert_eq!(sent[0].body, "web, docs, infra, ui and 2 more finished");
    assert_eq!(state.notifier.target_of(sent[0].id), Some(Opens::Feed));
}

#[test]
fn a_need_goes_at_once_and_quiet_hours_release_what_they_held_as_one() {
    let dir = tempfile::tempdir().unwrap();
    let state = lab(dir.path());
    let list = sink(&state);
    let base = at_noon(&state);
    session_status(&state, "s1", "waiting_user");
    show_due_at(&state, base);
    assert_eq!(list.lock().unwrap().len(), 1, "the first need at once");
    // Night: two more needs, held.
    state.notifier.local_hour_seen(Some(23), base);
    session_status(&state, "s2", "stuck");
    session_status(&state, "s3", "quota_blocked");
    show_due_at(&state, base + 2 * BATCH_MS);
    assert_eq!(list.lock().unwrap().len(), 1, "held through quiet hours");
    // Morning: one notification for everything held.
    state.notifier.local_hour_seen(Some(8), base);
    show_due_at(&state, base + 3 * BATCH_MS);
    let sent = list.lock().unwrap().clone();
    assert_eq!(sent.len(), 2, "{sent:?}");
    assert_eq!(sent[1].title, "web looks stuck · 1 more");
    assert_eq!(sent[1].body, "docs hit its usage limit");
    assert_eq!(state.notifier.target_of(sent[1].id), Some(Opens::Centre));
}

#[test]
fn nothing_goes_out_while_ai_juggler_is_in_front() {
    let dir = tempfile::tempdir().unwrap();
    let state = lab(dir.path());
    let list = sink(&state);
    let base = at_noon(&state);
    state.notifier.set_in_front(true);
    session_status(&state, "s1", "waiting_user");
    session_status(&state, "s2", "finished");
    show_due_at(&state, base);
    show_due_at(&state, base + BATCH_MS);
    assert!(list.lock().unwrap().is_empty(), "the user sees it there");
    // Leaving the window doesn't tell it late.
    state.notifier.set_in_front(false);
    show_due_at(&state, base + 2 * BATCH_MS);
    assert!(list.lock().unwrap().is_empty());
}

/// AJ-E3615: past a failure's hold.
const PAST_HOLD: i64 = super::engine::FAILED_HOLD_MS + 1_000;

/// AJ-E3615: `lab`, its crash switch ("A session crashes or stops with
/// an error") as `crash`, a sink, and noon; `s1` (api) stopped with an
/// error.
fn api_failed(
    dir: &std::path::Path,
    crash: bool,
) -> (Arc<AppState>, Arc<Mutex<Vec<Outgoing>>>, i64) {
    let state = lab(dir);
    let kinds = prefs::read(&state.storage.lock().unwrap());
    prefs::notifications_set_impl(&state, prefs::SystemNotificationsInfo { crash, ..kinds })
        .unwrap();
    let list = sink(&state);
    let base = at_noon(&state);
    session_status(&state, "s1", "failed");
    (state, list, base)
}

/// AJ-E3615 (D-117): a session that stopped with an error reaches the
/// user (it never could) after a moment, with the system's sound; a need
/// that waits is silent.
#[test]
fn a_session_that_breaks_is_told_after_a_moment_with_the_sound() {
    let dir = tempfile::tempdir().unwrap();
    let (state, list, base) = api_failed(dir.path(), true);
    show_due_at(&state, base);
    assert!(list.lock().unwrap().is_empty(), "held a moment");
    show_due_at(&state, base + PAST_HOLD);
    let sent = list.lock().unwrap().clone();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0].title, "api");
    assert!(
        sent[0].body.starts_with("Stopped with an error"),
        "{}",
        sent[0].body
    );
    assert!(sent[0].sound, "what broke plays the sound");
    // A wait, after the burst: told at once, silent.
    session_status(&state, "s2", "waiting_user");
    show_due_at(&state, base + 2 * BATCH_MS);
    let sent = list.lock().unwrap().clone();
    assert_eq!(sent.len(), 2, "{sent:?}");
    assert!(!sent[1].sound, "a wait is silent");
}

/// AJ-E3615: a crash AI Juggler starts again is told once, as the
/// restart, never first as a failure; one whose restart couldn't start
/// is news after all. With the crash switch off (the default), a failure
/// stays inside AI Juggler (Needs you, the bell, the icon's red mark).
#[test]
fn a_crash_restarted_in_the_moment_is_not_told_as_a_failure() {
    let dir = tempfile::tempdir().unwrap();
    let (state, list, base) = api_failed(dir.path(), true);
    super::failure_restarting(&state, "s1");
    show_due_at(&state, base + PAST_HOLD);
    assert!(list.lock().unwrap().is_empty(), "the restart is the news");
    super::failure_stays(&state, "s1");
    show_due_at(&state, base + 2 * PAST_HOLD);
    assert_eq!(list.lock().unwrap().len(), 1, "it stayed stopped");

    let off = tempfile::tempdir().unwrap();
    let (state, list, base) = api_failed(off.path(), false);
    show_due_at(&state, base + PAST_HOLD);
    assert!(list.lock().unwrap().is_empty(), "the crash switch off");
}

/// AJ-E3615 (N6, N10): a notification's level is the one table's, from
/// the notice's or the room's own facts: low room nothing runs on is a
/// note, This Mac at critical pressure is broken; something that
/// happened (a finish, a reset) is a note.
#[test]
fn a_notifications_level_comes_from_its_own_facts() {
    use super::engine::{Due, Kind, Target};
    let dir = tempfile::tempdir().unwrap();
    let state = lab(dir.path());
    let due = |kind, target| Due {
        kind,
        target,
        held: false,
    };
    let now = crate::commands::now_millis();
    let level = |d: Due| super::item_of(&state, d, now).level;
    assert_eq!(level(due(Kind::MacTight, Target::ThisMac)), 2, "tight");
    state
        .notifier
        .mac_critical
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(level(due(Kind::MacTight, Target::ThisMac)), 3, "critical");
    let account = Target::Account("a".into());
    state.notifier.told.lock().unwrap().insert(
        (account.clone(), Kind::Quota),
        ("Personal is low".into(), String::new(), 1),
    );
    assert_eq!(
        level(due(Kind::Quota, account)),
        1,
        "the notice's own level"
    );
    assert_eq!(level(due(Kind::Finished, Target::Session("s1".into()))), 1);
    assert_eq!(level(due(Kind::Reset, Target::Account("b".into()))), 1);
    assert_eq!(level(due(Kind::Failed, Target::Session("s1".into()))), 3);
    assert_eq!(level(due(Kind::Waiting, Target::Session("s1".into()))), 2);
}

/// 0.5.7 (D-176): a session in the user's own apps (a terminal, a Claude
/// app profile) that asks, or whose turn ends, is told as one AI Juggler
/// runs, under the same switches: once, by its row's name; an Account
/// left out holds it; closed, nothing more.
#[test]
fn a_session_in_the_users_own_app_is_told_like_any() {
    use crate::features::observe::{EndKind, Observed, SessionState};
    let dir = tempfile::tempdir().unwrap();
    let state = lab(dir.path());
    let base = at_noon(&state);
    crate::test_support::own_app_sessions(&state, dir.path(), dir.path(), base - 30_000);
    let [(cli, cli_id), (desk, desk_id)] = crate::test_support::OWN_APP_SESSIONS;
    let told = |account: &str, id: &str, events: &[Observed]| {
        let key = crate::features::sessions::seen::source_key(account, id);
        let row = crate::features::conversations::commands::rows_by_key(
            &state,
            &[(account.to_owned(), id.to_owned())],
        )
        .unwrap()
        .into_iter()
        .next();
        super::conversation_moved(&state, &key, row.as_ref(), events);
        key
    };
    let entered = |state| [Observed::StateEntered { state }];
    let list = sink(&state);
    // It asks: told at once, as an own session's wait is.
    told(cli, cli_id, &entered(SessionState::Working));
    let key = told(cli, cli_id, &entered(SessionState::AsksYou));
    show_due_at(&state, base);
    let sent = list.lock().unwrap().clone();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert!(
        sent[0].title.contains(cli_id),
        "by its row's name: {sent:?}"
    );
    assert!(sent[0].body.contains("Waiting for your reply"), "{sent:?}");
    assert_eq!(
        state.notifier.target_of(sent[0].id),
        Some(Opens::Target(super::Target::Session(key)))
    );
    // Asking still: told once.
    told(cli, cli_id, &entered(SessionState::AsksYou));
    show_due_at(&state, base + BATCH_MS);
    assert_eq!(list.lock().unwrap().len(), 1, "once per ask");
    // An Account left out of notifications holds the Claude app's too.
    let mutes = |accounts: &str| {
        state
            .storage
            .lock()
            .unwrap()
            .app_settings()
            .set(crate::features::alerts::ALERT_MUTES_KEY, accounts)
            .unwrap();
    };
    mutes(&format!("[\"{desk}\"]"));
    told(desk, desk_id, &entered(SessionState::Working));
    told(desk, desk_id, &entered(SessionState::AsksYou));
    show_due_at(&state, base + 2 * BATCH_MS);
    assert_eq!(list.lock().unwrap().len(), 1, "left out");
    // Its turn ends (working, then idle): finished, as an own session's.
    mutes("[]");
    told(desk, desk_id, &entered(SessionState::Working));
    told(desk, desk_id, &entered(SessionState::Idle));
    show_due_at(&state, base + 3 * BATCH_MS);
    show_due_at(&state, base + 4 * BATCH_MS);
    let sent = list.lock().unwrap().clone();
    assert_eq!(sent.len(), 2, "{sent:?}");
    assert!(sent[1].title.contains(desk_id), "{sent:?}");
    assert!(
        sent[1].title.contains("finished") || sent[1].body.contains("Finished"),
        "{sent:?}"
    );
    // Idle with no turn before it isn't a finish; closed, nothing more.
    told(cli, cli_id, &entered(SessionState::Idle));
    let key = told(
        cli,
        cli_id,
        &[Observed::Ended {
            how: EndKind::Unknown,
        }],
    );
    show_due_at(&state, base + 5 * BATCH_MS);
    show_due_at(&state, base + 6 * BATCH_MS);
    assert_eq!(list.lock().unwrap().len(), 2);
    assert!(!state.notifier.keyed.lock().unwrap().contains_key(&key));
}

/// The tool's own record of a turn stopped at a usage limit, as Claude
/// Code writes it (its shape from real transcripts, every value invented):
/// the prompt, then the limit's line, resetting at `reset_s` (epoch s).
fn stopped_at_limit(path: &std::path::Path, reset_s: i64) {
    let info = serde_json::json!({"status": "rejected", "rateLimitType": "five_hour", "resetsAt": reset_s, "isUsingOverage": false});
    let user = serde_json::json!({
        "type": "user", "uuid": "u1", "timestamp": "2026-12-01T09:00:00Z",
        "message": {"role": "user", "content": "Ship the notes"},
    });
    let limit = serde_json::json!({
        "type": "assistant", "uuid": "l1", "timestamp": "2026-12-01T09:00:02Z",
        "message": {"id": "m-l1", "model": "<synthetic>", "role": "assistant", "stop_reason": "stop_sequence", "type": "message",
            "usage": {"input_tokens": 0, "output_tokens": 0},
            "content": [{"type": "text", "text": "You've hit your limit"}]},
        "error": "rate_limit", "isApiErrorMessage": true,
        "quotaLimits": info.clone(), "apiErrorParams": {"rate_limit_info": info},
    });
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, format!("{user}\n{limit}\n")).unwrap();
}

/// A session in the user's own apps whose turn ends at a usage limit (the
/// tool's own record of the stop, read from its transcript) is told "Hit
/// its usage limit", never "Finished"; one whose limit already reset just
/// finished. Both through the live look, as every session's.
#[test]
fn a_session_in_the_users_own_app_at_its_limit_is_told_so_not_finished() {
    use crate::features::conversations::scan::State;
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::claude_state(dir.path(), false);
    prefs::notifications_set_impl(
        &state,
        prefs::SystemNotificationsInfo {
            limit: true,
            finished: true,
            ..Default::default()
        },
    )
    .unwrap();
    let base = at_noon(&state);
    let cwd = dir.path().join("repo");
    crate::test_support::own_app_sessions(&state, dir.path(), &cwd, base - 30_000);
    let [(cli, cli_id), (desk, desk_id)] = crate::test_support::OWN_APP_SESSIONS;
    let transcripts = cwd.join(".lab-transcripts");
    let ahead = base / 1000 + 3 * 3_600;
    stopped_at_limit(&transcripts.join(format!("{cli_id}.jsonl")), ahead);
    stopped_at_limit(
        &transcripts.join(format!("{desk_id}.jsonl")),
        base / 1000 - 60,
    );
    let list = sink(&state);
    let tool = juggler_adapters::CLAUDE_CODE_ID;
    let look = |now: State| {
        crate::test_support::live_look(
            &state,
            &[(cli, tool, cli_id, now), (desk, tool, desk_id, now)],
        );
    };
    // A first look over nothing open (the one before it tells nothing).
    crate::test_support::live_look(&state, &[]);
    look(State::Working);
    look(State::Idle);
    for step in 0..4 {
        show_due_at(&state, base + step * BATCH_MS);
    }
    let sent = list.lock().unwrap().clone();
    let words = |id: &str| {
        sent.iter()
            .filter(|out| out.title.contains(id) || out.body.contains(id))
            .map(|out| format!("{} | {}", out.title, out.body))
            .collect::<Vec<_>>()
    };
    let at_limit = words(cli_id);
    assert!(
        at_limit
            .iter()
            .any(|line| line.contains("Hit its usage limit")),
        "{sent:?}"
    );
    assert!(
        !at_limit
            .iter()
            .any(|line| line.to_lowercase().contains("finished")),
        "{sent:?}"
    );
    let reset = words(desk_id);
    assert!(
        reset
            .iter()
            .any(|line| line.to_lowercase().contains("finished")),
        "{sent:?}"
    );
    assert!(
        !reset.iter().any(|line| line.contains("usage limit")),
        "{sent:?}"
    );
}
