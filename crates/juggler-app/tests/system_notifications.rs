//! AJ-E1510: system notifications through the app's own notifier — off
//! until a kind is turned on; quiet hours hold them and accounts left out
//! of the digest stay quiet; each state is told once; nothing while AI
//! Juggler is in front; a click opens that session. The system itself is
//! never asked (tests never grant the macOS permission): the notifier's
//! sink is a list here.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use std::path::Path;
use std::sync::{Arc, Mutex};

use juggler_adapter::AdapterRegistry;
use juggler_adapters::{CLAUDE_CODE_ID, ClaudeCodeAdapter};
use juggler_app::features::notifications::batch::Opens;
use juggler_app::features::notifications::engine::Target;
use juggler_app::features::notifications::prefs::{self, SystemNotificationsInfo};
use juggler_app::features::notifications::{self, OpenRequest, Outgoing};
use juggler_app::state::AppState;
use juggler_core::model::{
    InstanceKind, InstanceRecord, MachineId, ProfileId, SessionId, SessionStatus, Timestamp,
};
use tauri::Listener;

/// 0.5.2 (PR #257 CI): the untitled session `id`'s name by its facts as
/// this system says it (D-96, the rail's one rule): "<folder> · started
/// <time>" where the system's clock gives the words (macOS), the folder
/// alone where it can't (`juggler_platform::clock::started_words` is
/// `None` there). Built from the same platform words the naming uses.
fn facts_name(state: &Arc<AppState>, id: &str, folder: &str) -> String {
    let started = state
        .storage
        .lock()
        .unwrap()
        .sessions()
        .get(&SessionId::new(id))
        .unwrap()
        .started_at
        .millis();
    juggler_platform::clock::started_words(started, Timestamp::now().millis())
        .map_or_else(|| folder.to_owned(), |words| format!("{folder} · {words}"))
}

fn now_ms() -> i64 {
    Timestamp::now().millis()
}

fn app_state(dir: &Path) -> Arc<AppState> {
    // The adapter is only named here: nothing is launched.
    let mut registry = AdapterRegistry::new();
    registry.register(Arc::new(ClaudeCodeAdapter::with_bin(dir.join("no-claude"))));
    Arc::new(AppState::init_with_registry(dir.join("app-data"), registry).unwrap())
}

/// Everything shown, in order.
fn shown(state: &Arc<AppState>) -> Arc<Mutex<Vec<Outgoing>>> {
    let list = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&list);
    // The rules before the batch (ADR-0036 §1.7 has its own tests): each
    // item as it falls due.
    state.notifier.set_batch_ms(0);
    state
        .notifier
        .set_sink(Box::new(move |outgoing: &Outgoing| {
            sink.lock().unwrap().push(outgoing.clone())
        }));
    list
}

/// An account, its launch settings and a session in `folder`; the
/// session's id and the account's.
fn session(state: &Arc<AppState>, folder: &Path, id: &str, account: &str) -> (String, String) {
    let account =
        juggler_app::features::account::create_account(state, CLAUDE_CODE_ID, account, None)
            .unwrap();
    let recipe =
        juggler_app::features::profile::create_profile(state, &account.id, "Default", None, None)
            .unwrap();
    let record = InstanceRecord {
        id: SessionId::new(id),
        conversation: None,
        profile: ProfileId::new(recipe.id),
        machine: MachineId::new("this-mac"),
        kind: InstanceKind::Terminal,
        project: None,
        cwd: folder.to_path_buf(),
        status: SessionStatus::Running,
        started_at: Timestamp::now(),
        last_activity: None,
        usage: Default::default(),
        attention: None,
        running: None,
        window: None,
        transcript_ref: None,
    };
    state
        .storage
        .lock()
        .unwrap()
        .sessions()
        .insert(&record)
        .unwrap();
    (id.to_owned(), account.id)
}

fn turn_on(state: &Arc<AppState>, kinds: SystemNotificationsInfo) {
    prefs::notifications_set_impl(state, kinds).unwrap();
    // These tests are about the other rules: a wait is told right away
    // (AJ-E2904's threshold has its own test).
    state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set("notify.wait_after_min", "0")
        .unwrap();
}

const ALL: SystemNotificationsInfo = SystemNotificationsInfo {
    waiting: true,
    stuck: true,
    limit: true,
    finished: true,
    this_mac: true,
    left_behind: true,
    quota: true,
    crash: true,
    reset: true,
    watch: true,
    digest: false,
};

/// A local hour outside the default quiet hours (22–7), so nothing is
/// held unless a test asks.
fn daytime(state: &Arc<AppState>) {
    state.notifier.local_hour_seen(Some(12), now_ms());
}

#[test]
fn off_by_default_nothing_is_shown() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let list = shown(&state);
    daytime(&state);
    let (id, _) = session(&state, &dir.path().join("payments-api"), "s-1", "Work Max");
    let stored = prefs::read(&state.storage.lock().unwrap());
    assert_eq!(
        stored,
        SystemNotificationsInfo::default(),
        "every kind starts off"
    );
    for status in ["waiting_user", "stuck", "quota_blocked", "finished"] {
        notifications::session_status(&state, &id, status);
    }
    assert!(list.lock().unwrap().is_empty());
}

#[test]
fn a_waiting_session_is_told_once_with_its_name_folder_and_account() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let list = shown(&state);
    daytime(&state);
    turn_on(
        &state,
        SystemNotificationsInfo {
            waiting: true,
            ..Default::default()
        },
    );
    let (id, _) = session(&state, &dir.path().join("payments-api"), "s-1", "Work Max");

    notifications::session_status(&state, &id, "waiting_user");
    notifications::session_status(&state, &id, "waiting_user");
    notifications::show_due(&state);
    // Only waiting is on: a finish isn't told.
    notifications::session_status(&state, &id, "finished");

    let list = list.lock().unwrap();
    assert_eq!(list.len(), 1, "{list:?}");
    // 0.5.2 G27: named by the rail's one rule; untitled, so by its facts
    // (D-96).
    assert_eq!(list[0].title, facts_name(&state, &id, "payments-api"));
    assert_eq!(list[0].body, "Waiting for your reply · Work Max");
    assert_eq!(
        state.notifier.target_of(list[0].id),
        Some(Opens::Target(Target::Session(id)))
    );
}

/// AJ-E2405: a session that left processes running is told once, with how
/// many, when its kind is on; with it off, nothing is.
#[test]
fn a_session_that_left_processes_running_is_told_once() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let list = shown(&state);
    daytime(&state);
    let (id, _) = session(&state, &dir.path().join("web-app"), "s-left", "Work Max");
    // Off by default: not told.
    notifications::left_behind(&state, &id, 2);
    assert!(list.lock().unwrap().is_empty());
    turn_on(
        &state,
        SystemNotificationsInfo {
            left_behind: true,
            ..Default::default()
        },
    );
    let (other, _) = session(&state, &dir.path().join("api"), "s-left-2", "Personal");
    notifications::left_behind(&state, &other, 3);
    let told = list.lock().unwrap().clone();
    assert_eq!(told.len(), 1, "{told:?}");
    // 0.5.2 G27: the untitled session by its facts (D-96).
    assert_eq!(told[0].title, facts_name(&state, &other, "api"));
    assert_eq!(told[0].body, "Left 3 processes running · Personal");
    assert_eq!(
        state.notifier.target_of(told[0].id),
        Some(Opens::Target(Target::Session(other)))
    );
}

#[test]
fn each_kind_says_what_happened() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let list = shown(&state);
    daytime(&state);
    turn_on(&state, ALL);
    for (n, status) in ["waiting_user", "stuck", "quota_blocked", "finished"]
        .into_iter()
        .enumerate()
    {
        let (id, _) = session(
            &state,
            &dir.path().join(format!("repo-{n}")),
            &format!("s-{n}"),
            &format!("Account {n}"),
        );
        notifications::session_status(&state, &id, status);
    }
    let bodies: Vec<String> = list
        .lock()
        .unwrap()
        .iter()
        .map(|o| o.body.clone())
        .collect();
    assert_eq!(
        bodies,
        [
            "Waiting for your reply · Account 0",
            "No output for a while · Account 1",
            "Hit its usage limit · Account 2",
            "Finished · Account 3",
        ]
    );
}

#[test]
fn quiet_hours_hold_it_until_they_end() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let list = shown(&state);
    turn_on(&state, ALL);
    let now = now_ms();
    // 23:00 local: inside the default quiet hours (22–7).
    state.notifier.local_hour_seen(Some(23), now);
    let (waiting, _) = session(&state, &dir.path().join("a"), "s-a", "Work Max");
    let (stuck, _) = session(&state, &dir.path().join("b"), "s-b", "Personal");
    notifications::session_status(&state, &waiting, "waiting_user");
    notifications::session_status(&state, &stuck, "stuck");
    notifications::show_due(&state);
    assert!(list.lock().unwrap().is_empty(), "held in quiet hours");
    // The stuck one got going again overnight.
    notifications::session_status(&state, &stuck, "running");
    // Morning: the webview's tick says 08:00.
    state.notifier.local_hour_seen(Some(8), now_ms());
    notifications::show_due(&state);
    let list = list.lock().unwrap();
    assert_eq!(list.len(), 1, "{list:?}");
    assert_eq!(
        state.notifier.target_of(list[0].id),
        Some(Opens::Target(Target::Session(waiting)))
    );
}

#[test]
fn an_unknown_hour_holds_it_as_the_digest_does() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let list = shown(&state);
    turn_on(&state, ALL);
    let (id, _) = session(&state, &dir.path().join("a"), "s-a", "Work Max");
    notifications::session_status(&state, &id, "waiting_user");
    assert!(list.lock().unwrap().is_empty());
    daytime(&state);
    notifications::show_due(&state);
    assert_eq!(list.lock().unwrap().len(), 1);
}

#[test]
fn an_account_left_out_of_the_digest_stays_quiet() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let list = shown(&state);
    daytime(&state);
    turn_on(&state, ALL);
    let (muted, muted_account) = session(&state, &dir.path().join("a"), "s-a", "Personal");
    let (heard, _) = session(&state, &dir.path().join("b"), "s-b", "Work Max");
    let mut digest = juggler_app::settings_policy::notification_prefs_get_impl(&state).unwrap();
    digest.digest_muted_accounts = vec![muted_account];
    juggler_app::settings_policy::notification_prefs_set_impl(&state, &digest).unwrap();
    notifications::session_status(&state, &muted, "finished");
    notifications::session_status(&state, &heard, "finished");
    let list = list.lock().unwrap();
    assert_eq!(list.len(), 1, "{list:?}");
    assert_eq!(
        state.notifier.target_of(list[0].id),
        Some(Opens::Target(Target::Session(heard)))
    );
}

#[test]
fn nothing_while_ai_juggler_is_in_front() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let list = shown(&state);
    daytime(&state);
    turn_on(&state, ALL);
    let (id, _) = session(&state, &dir.path().join("a"), "s-a", "Work Max");
    state.notifier.set_in_front(true);
    notifications::session_status(&state, &id, "waiting_user");
    // Seen in the window: not told later either.
    state.notifier.set_in_front(false);
    notifications::show_due(&state);
    assert!(list.lock().unwrap().is_empty());
}

#[test]
fn this_mac_getting_tight_says_why_and_opens_this_mac() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let list = shown(&state);
    daytime(&state);
    turn_on(
        &state,
        SystemNotificationsInfo {
            this_mac: true,
            ..Default::default()
        },
    );
    let room = |level: &str, words: &str, why: &str| juggler_app::machine_health::RoomSummaryInfo {
        level: level.into(),
        words: words.into(),
        reasons: if why.is_empty() {
            Vec::new()
        } else {
            vec![juggler_app::machine_health::RoomReasonInfo {
                kind: "memory".into(),
                level: level.into(),
                words: why.into(),
            }]
        },
        cause: None,
        counts: juggler_supervisor::machine::RoomThresholds::default().counts(),
        measures: juggler_supervisor::machine::RoomThresholds::default().measures(),
    };
    notifications::this_mac_room(&state, &room("plenty", "Plenty of room", ""));
    notifications::this_mac_room(&state, &room("tight", "Getting tight", "Memory 88% used"));
    notifications::this_mac_room(
        &state,
        &room("pressure", "Under pressure", "Memory pressure"),
    );
    let list = list.lock().unwrap();
    assert_eq!(list.len(), 1, "tight then pressure is one state: {list:?}");
    assert_eq!(list[0].title, "This Mac: getting tight");
    assert_eq!(list[0].body, "Memory 88% used");
    assert_eq!(
        state.notifier.target_of(list[0].id),
        Some(Opens::Target(Target::ThisMac))
    );
}

#[test]
fn a_click_brings_ai_juggler_forward_on_that_session() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let list = shown(&state);
    daytime(&state);
    turn_on(&state, ALL);
    let (id, _) = session(&state, &dir.path().join("a"), "s-a", "Work Max");
    notifications::session_status(&state, &id, "waiting_user");
    let clicked = list.lock().unwrap()[0].id;

    let app = tauri::test::mock_app();
    let opened = Arc::new(Mutex::new(Vec::<OpenRequest>::new()));
    let sink = Arc::clone(&opened);
    app.listen(notifications::EVENT_OPEN, move |event| {
        sink.lock()
            .unwrap()
            .push(serde_json::from_str(event.payload()).unwrap());
    });
    notifications::clicked(app.handle(), &state, clicked);
    // An id from before a restart opens nothing but the window.
    notifications::clicked(app.handle(), &state, 9_999);
    assert_eq!(
        *opened.lock().unwrap(),
        vec![OpenRequest {
            session_id: Some(id),
            // AJ-E3405: the click asks for the quick reply; the window opens
            // it only while the session still waits with no open ask, else its
            // page (`quick-reply.test.tsx`: "…a waiting session asks for the
            // sheet, else its page").
            page: Some("reply".to_owned()),
            machine_id: None,
            id: None,
        }]
    );
}

/// AJ-E2904: Send test goes the same way real notifications go, even with
/// every kind off, in the quiet hours and with AI Juggler in front, and
/// says where to allow them.
#[test]
fn send_test_reaches_the_system_whatever_holds_the_others_back() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let list = shown(&state);
    state.notifier.local_hour_seen(Some(23), now_ms());
    state.notifier.set_in_front(true);
    let words = notifications::send_test(&state).unwrap();
    let list = list.lock().unwrap();
    assert_eq!(list.len(), 1, "{list:?}");
    assert!(list[0].title.ends_with(" test"), "{:?}", list[0].title);
    assert_eq!(list[0].body, "Notifications reach you.");
    assert!(
        words.starts_with("Sent. If nothing appeared, allow "),
        "{words}"
    );
    // R3: in this system's own words, from the platform seam.
    assert!(
        words.ends_with(&format!(
            " in {}.",
            juggler_platform::system::notification_settings_words()
        )),
        "{words}"
    );
}
