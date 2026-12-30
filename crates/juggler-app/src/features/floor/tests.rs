//! The Floor's snapshot rules (AJ-E3505), from plain inputs.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use juggler_core::storage::App;
use juggler_floor::snapshot::FloorAppKind;
use juggler_floor::state::FloorState;

use super::feed::{
    FolderUsage, HOT_AFTER_MS, Inputs, OwnRow, assemble, initials, machine_of, users_apps,
};
use crate::features::conversations::dto::ConversationInfo;

const NOW: i64 = 1_800_000_000_000;

fn app(id: &str, kind: &str, tool: &str, folder: Option<&str>) -> App {
    App {
        id: id.into(),
        kind: kind.into(),
        tool: tool.into(),
        host_app_id: None,
        instance_dir: (kind == "desktop").then(|| "/x/b-work".to_owned()),
        folder_id: folder.map(Into::into),
        label: None,
        hidden: false,
        keep_alive: false,
        paused_json: None,
        launch_json: None,
        sessions_json: None,
        first_seen: 1,
        last_seen: NOW - 1000,
        added: false,
    }
}

fn own(id: &str, status: &str, started: i64) -> OwnRow {
    OwnRow {
        id: id.into(),
        status: status.into(),
        title: format!("Task {id}"),
        folder: Some("f-work".into()),
        started_ms: started,
        last_ms: Some(started + 10),
        ..OwnRow::default()
    }
}

fn talk(id: &str, state: &str, last: i64) -> ConversationInfo {
    ConversationInfo {
        tool: "tool-a".into(),
        account_id: "f-work".into(),
        account_label: "Work".into(),
        cwd: Some("/w/shop".into()),
        git_branch: Some("main".into()),
        started_ms: Some(last - 100),
        last_activity_ms: Some(last),
        live: true,
        state: Some(state.into()),
        subtask_count: Some(2),
        started_work: None,
        still_running: None,
        ..crate::test_support::conversation(id)
    }
}

fn inputs() -> Inputs {
    Inputs {
        apps: vec![
            app("cli:f-work", "cli", "tool-a", Some("f-work")),
            app("app:host:/x/b-work", "desktop", "tool-a", Some("f-work")),
        ],
        colour_slots: BTreeMap::from([("cli:f-work".into(), 3)]),
        tool_names: BTreeMap::from([("tool-a".into(), "Tool A".into())]),
        families: BTreeMap::from([(
            "tool-a".into(),
            (Some("workshop".into()), Some("studio".into())),
        )]),
        folder_names: BTreeMap::from([
            ("f-work".into(), "Work Max".into()),
            ("f-home".into(), "Home".into()),
        ]),
        folder_accounts: BTreeMap::from([
            ("f-work".into(), "acct:1".into()),
            ("f-home".into(), "acct:1".into()),
        ]),
        account_names: BTreeMap::from([("acct:1".into(), "Studio Pro".into())]),
        cores: 8,
        ..Inputs::default()
    }
}

fn by_id<'a>(
    snap: &'a juggler_floor::snapshot::FloorSnapshot,
    id: &str,
) -> &'a juggler_floor::snapshot::FloorApp {
    snap.apps.iter().find(|a| a.id == id).expect("the App")
}

#[test]
fn sessions_sit_in_their_apps_live_first_then_by_start() {
    let mut i = inputs();
    i.own = vec![
        (own("late", "running", NOW - 10), "cli:f-work".into()),
        (own("gone", "finished", NOW - 900), "cli:f-work".into()),
        (
            OwnRow {
                needs_attention: Some("waiting_user"),
                ..own("early", "running", NOW - 500)
            },
            "cli:f-work".into(),
        ),
    ];
    i.other = vec![(
        talk("t1", "done_review", NOW - 5),
        "app:host:/x/b-work".into(),
    )];
    i.tasks = BTreeMap::from([("late".into(), 2)]);
    let snap = assemble(&i, NOW, &mut BTreeMap::new());
    let cli = by_id(&snap, "cli:f-work");
    let keys: Vec<&str> = cli.sessions.iter().map(|s| s.key.as_str()).collect();
    assert_eq!(keys, ["s:early", "s:late", "s:gone"]);
    assert_eq!(
        (cli.sessions[0].state, cli.sessions[0].word.as_str()),
        (FloorState::Asks, "Asks you")
    );
    assert_eq!(cli.sessions[1].tasks, 2);
    assert_eq!(cli.sessions[2].state, FloorState::Ended);
    assert_eq!(
        (
            cli.name.as_str(),
            cli.family.as_str(),
            cli.colour_slot,
            cli.initials.as_str()
        ),
        ("Tool A CLI · Work Max", "workshop", 3, "SP")
    );
    assert!(cli.open);

    let desktop = by_id(&snap, "app:host:/x/b-work");
    assert_eq!(
        (desktop.kind, desktop.family.as_str(), desktop.name.as_str()),
        (FloorAppKind::Desktop, "studio", "Tool A app · b-work")
    );
    let s = &desktop.sessions[0];
    assert_eq!(
        (s.key.as_str(), s.state, s.word.as_str(), s.subagents),
        ("c:f-work/t1", FloorState::Done, "Done, review it", 2)
    );
    // D-96: by its folder and when it started (the area is its App).
    // (Where the system can't say a time, its folder alone.)
    let words = if cfg!(target_os = "macos") {
        "shop · started "
    } else {
        "shop"
    };
    assert!(s.title.starts_with(words), "never a bare main: {}", s.title);
    assert_eq!(snap.waiting().len(), 1);
}

/// Its turn ended at a usage limit: paused, as the rail says it, never
/// done to review.
#[test]
fn a_session_stopped_at_its_limit_is_paused_never_done() {
    let mut paused = talk("t1", "done_review", NOW - 5);
    paused.paused = Some(crate::features::sessions::paused::PausedInfo::default());
    let mut i = inputs();
    i.other = vec![(paused, "app:host:/x/b-work".into())];
    let snap = assemble(&i, NOW, &mut BTreeMap::new());
    let seat = &by_id(&snap, "app:host:/x/b-work").sessions[0];
    assert_eq!(
        (seat.state, seat.word.as_str()),
        (FloorState::Idle, "Paused: out of usage")
    );
}

/// AJ-E2312 item 7: a session that stopped at its limit, its limit reset
/// since (`limit_reset`), read "Room again" in its header, the rail, Home
/// and the bell, and sat idle on the Floor. It reads the same there: up
/// and ready to go on, waiting on you (N finds it), never asleep or idle.
#[test]
fn a_session_whose_limit_reset_is_ready_to_go_on_not_idle() {
    let mut i = inputs();
    i.own = vec![
        (
            OwnRow {
                needs_attention: Some("limit_reset"),
                ..own("reset", "quota_blocked", NOW - 600)
            },
            "cli:f-work".into(),
        ),
        (
            OwnRow {
                needs_attention: Some("quota_blocked"),
                ..own("out", "quota_blocked", NOW - 900)
            },
            "cli:f-work".into(),
        ),
    ];
    let snap = assemble(&i, NOW, &mut BTreeMap::new());
    let cli = by_id(&snap, "cli:f-work");
    let seat = |key: &str| cli.sessions.iter().find(|s| s.key == key).unwrap();
    assert_eq!(
        (seat("s:reset").state, seat("s:reset").word.as_str()),
        (FloorState::Ready, "Room again")
    );
    assert_eq!(
        (seat("s:out").state, seat("s:out").word.as_str()),
        (FloorState::Limit, "Limit reached")
    );
    let waiting: Vec<&str> = snap.waiting().iter().map(|s| s.key.as_str()).collect();
    assert!(waiting.contains(&"s:reset"), "it waits on you: {waiting:?}");
}

/// 0.4.3: an ended session its desktop App's own records don't list
/// (deleted in the app) sits in no App on the Floor, as in no App's list.
#[test]
fn one_its_desktop_apps_records_dont_list_sits_nowhere() {
    let mut i = inputs();
    let ended = |id: &str, unlisted: bool| ConversationInfo {
        live: false,
        state: None,
        app_unlisted: unlisted,
        ..talk(id, "idle", NOW - 50)
    };
    i.other = vec![
        (ended("kept", false), "app:host:/x/b-work".into()),
        (ended("deleted", true), "app:host:/x/b-work".into()),
    ];
    let snap = assemble(&i, NOW, &mut BTreeMap::new());
    let keys: Vec<&str> = snap
        .apps
        .iter()
        .flat_map(|app| app.sessions.iter().map(|s| s.key.as_str()))
        .collect();
    assert_eq!(keys, ["c:f-work/kept"]);
}

#[test]
fn an_app_is_hot_only_after_two_minutes_over_half_the_mac() {
    let mut i = inputs();
    i.own = vec![(own("busy", "running", NOW - 10), "cli:f-work".into())];
    i.cpu = BTreeMap::from([("s:busy".into(), 450.0)]);
    let mut hot = BTreeMap::new();
    let first = assemble(&i, NOW, &mut hot);
    assert_eq!(by_id(&first, "cli:f-work").hot_since_ms, None, "not yet");
    assert!((by_id(&first, "cli:f-work").cpu_pct - 450.0).abs() < f32::EPSILON);
    let later = assemble(&i, NOW + HOT_AFTER_MS, &mut hot);
    assert_eq!(by_id(&later, "cli:f-work").hot_since_ms, Some(NOW));
    i.cpu = BTreeMap::from([("s:busy".into(), 100.0)]);
    assert_eq!(
        by_id(
            &assemble(&i, NOW + HOT_AFTER_MS + 1, &mut hot),
            "cli:f-work"
        )
        .hot_since_ms,
        None
    );
    assert!(hot.is_empty(), "the clock starts again");
}

#[test]
fn an_account_shows_its_tightest_folder_and_its_last_use() {
    let mut i = inputs();
    i.usage = BTreeMap::from([
        (
            "f-work".into(),
            FolderUsage {
                left_pct: Some(62.0),
                resets_ms: Some(NOW + 9),
                out: false,
            },
        ),
        (
            "f-home".into(),
            FolderUsage {
                left_pct: Some(14.0),
                resets_ms: Some(NOW + 5),
                out: true,
            },
        ),
    ]);
    i.own = vec![(own("a", "running", NOW - 50), "cli:f-work".into())];
    i.other = vec![(talk("t", "idle", NOW - 20), "cli:f-work".into())];
    let account = &assemble(&i, NOW, &mut BTreeMap::new()).accounts[0];
    assert_eq!(
        (account.id.as_str(), account.label.as_str()),
        ("acct:1", "Studio Pro")
    );
    assert_eq!(
        (account.left_pct, account.resets_ms, account.out),
        (Some(14.0), Some(NOW + 5), true)
    );
    assert_eq!(account.last_used_ms, Some(NOW - 20));
    // when it resets, in the user's own words (the Floor's OUT · RESETS)
    if cfg!(target_os = "macos") {
        assert!(
            account
                .resets_words
                .as_deref()
                .is_some_and(|w| !w.is_empty())
        );
    }
}

#[test]
fn initials_take_two_words() {
    assert_eq!(initials("Work Max"), "WM");
    assert_eq!(initials("acme-max"), "AM");
    assert_eq!(initials("solo"), "S");
    assert_eq!(initials(""), "");
}

/// AJ-E3505's budget: a snapshot of 20 Apps and 150 sessions ≤ 2 ms on a
/// release build (a debug build gets ten times as long).
#[test]
fn building_twenty_apps_and_a_hundred_and_fifty_sessions_is_quick() {
    let scale = if cfg!(debug_assertions) { 10 } else { 1 };
    let mut i = inputs();
    i.apps = (0..20)
        .map(|n| app(&format!("cli:f{n}"), "cli", "tool-a", Some("f-work")))
        .collect();
    for n in 0..150 {
        let app = format!("cli:f{}", n % 20);
        if n % 2 == 0 {
            i.own.push((own(&format!("s{n}"), "running", NOW - n), app));
        } else {
            i.other
                .push((talk(&format!("c{n}"), "working", NOW - n), app));
        }
        i.cpu.insert(format!("s:s{n}"), 3.0);
    }
    // The first frame on a thread loads the system's date formats once
    // (D-96: an untitled seat says when it started); the budget is a frame's.
    let _ = assemble(&i, NOW, &mut BTreeMap::new());
    let started = std::time::Instant::now();
    let snap = assemble(&i, NOW, &mut BTreeMap::new());
    let took = started.elapsed();
    assert_eq!(
        snap.apps.iter().map(|a| a.sessions.len()).sum::<usize>(),
        150
    );
    assert!(took.as_micros() <= 2_000 * scale, "{took:?}");
}

#[test]
fn a_reading_that_wiggles_between_drawn_steps_is_not_news() {
    let base = assemble(&inputs(), NOW, &mut BTreeMap::new());
    let mut wiggle = base.clone();
    wiggle.at_ms += 2_000;
    wiggle.machine.load = base.machine.load + 0.01;
    for app in &mut wiggle.apps {
        if app.hot_since_ms.is_none() {
            app.cpu_pct += 3.0;
        }
    }
    assert!(super::same(&base, &wiggle), "no new step: nothing to draw");
    let (mut edge_a, mut edge_b) = (base.clone(), base.clone());
    edge_a.machine.load = 0.349;
    edge_b.machine.load = 0.351;
    assert!(
        super::same(&edge_a, &edge_b),
        "a reading on a step's edge doesn't flap"
    );
    let mut rack = base.clone();
    rack.machine.load = base.machine.load + 0.3;
    assert!(!super::same(&base, &rack), "the rack's lights change");
    let mut state = base.clone();
    if let Some(session) = state
        .apps
        .iter_mut()
        .flat_map(|a| a.sessions.iter_mut())
        .next()
    {
        session.word = "Asks you".into();
        assert!(!super::same(&base, &state), "a state change is news");
    }
}

/// 0.4.1 bug (a): a desktop profile is named as the rail names it, its
/// app ("Claude app") and its profile, never as the tool's CLI.
#[test]
fn a_desktop_app_is_named_by_its_app_never_its_tool() {
    let mut i = inputs();
    i.tool_names.insert("tool-a".into(), "Desk Code".into());
    i.desktop_apps.insert("tool-a".into(), "Desk".into());
    let snap = assemble(&i, NOW, &mut BTreeMap::new());
    assert_eq!(by_id(&snap, "app:host:/x/b-work").name, "Desk app · b-work");
    // ADR-0032: a CLI App's name says it's the terminal tool
    assert_eq!(by_id(&snap, "cli:f-work").name, "Desk Code CLI · Work Max");
    i.desktop_words
        .insert("app:host:/x/b-work".into(), "Desk app".into());
    i.desktop_apps.insert("tool-a".into(), "Other".into());
    let snap = assemble(&i, NOW, &mut BTreeMap::new());
    assert_eq!(
        by_id(&snap, "app:host:/x/b-work").name,
        "Desk app · b-work",
        "the places book's word wins"
    );
}

/// 0.4.2 (the maintainer's shot: "CLAUDE APP · B-NORTH" where the rail
/// said "acme-north", "CLAUDE APP · CLAUDE" for the default one):
/// ADR-0032's one identity names a desktop App on the Floor as on the
/// rail (its Account, none for the default instance); the user's own name
/// still wins; a running App's office is lit with no session open.
#[test]
fn the_floor_names_apps_by_the_rails_identity_and_lights_what_runs() {
    use crate::features::presence::AppIdentity;
    let mut i = inputs();
    let mut default = app("app:host:/x/claude", "desktop", "tool-a", None);
    default.instance_dir = Some("/x/claude".into());
    i.apps.push(default);
    i.identities = BTreeMap::from([
        (
            "app:host:/x/b-work".to_owned(),
            AppIdentity {
                id: "app:host:/x/b-work".into(),
                desktop: true,
                word: "Desk app".into(),
                profile: Some("work-account".into()),
                label: "Desk app · work-account".into(),
            },
        ),
        (
            "app:host:/x/claude".to_owned(),
            AppIdentity {
                id: "app:host:/x/claude".into(),
                desktop: true,
                word: "Desk app".into(),
                profile: None,
                label: "Desk app".into(),
            },
        ),
    ]);
    let snap = assemble(&i, NOW, &mut BTreeMap::new());
    assert_eq!(
        by_id(&snap, "app:host:/x/b-work").name,
        "Desk app · work-account"
    );
    assert_eq!(
        by_id(&snap, "app:host:/x/claude").name,
        "Desk app",
        "no profile"
    );
    // nothing runs and nothing is open there: dark
    assert!(!by_id(&snap, "app:host:/x/claude").open);
    i.running.insert("app:host:/x/claude".into());
    if let Some(a) = i.apps.iter_mut().find(|a| a.id == "app:host:/x/b-work") {
        a.label = Some("My desk".into());
    }
    let snap = assemble(&i, NOW, &mut BTreeMap::new());
    assert!(
        by_id(&snap, "app:host:/x/claude").open,
        "running: lit, as in Open now"
    );
    assert_eq!(
        by_id(&snap, "app:host:/x/b-work").name,
        "My desk",
        "the user's name wins"
    );
    // each App once
    let mut ids: Vec<&str> = snap.apps.iter().map(|a| a.id.as_str()).collect();
    let n = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), n);
}

/// 0.4.1 bug (b), D-84: the Floor's Apps are the rail's. An app only
/// seen running (not added, kept alive or named) is an offer, never an
/// area, even one linked to a folder (AJ-E1552); a CLI App leaves with
/// its folder.
#[test]
fn the_floor_shows_only_the_users_apps() {
    let mut seen = app("app:host:/tmp/lab", "desktop", "tool-a", None);
    seen.instance_dir = Some("/tmp/lab".into());
    let added = App {
        added: true,
        ..app("app:host:/x/added", "desktop", "tool-a", None)
    };
    let hidden = App {
        hidden: true,
        ..app("cli:f-home", "cli", "tool-a", Some("f-home"))
    };
    let all = vec![
        app("cli:f-work", "cli", "tool-a", Some("f-work")),
        app("cli:f-gone", "cli", "tool-a", Some("f-gone")),
        App {
            added: true,
            ..app("app:host:/x/b-work", "desktop", "tool-a", Some("f-work"))
        },
        app("app:host:/x/b-linked", "desktop", "tool-a", Some("f-work")),
        seen,
        added,
        hidden,
    ];
    let in_use = ["f-work".to_owned(), "f-home".to_owned()].into();
    // f-work ran a terminal session: a CLI App beside its profile.
    let terminal = ["f-work".to_owned()].into();
    let ids: Vec<String> = users_apps(all, &in_use, &terminal)
        .into_iter()
        .map(|a| a.id)
        .collect();
    assert_eq!(
        ids,
        ["cli:f-work", "app:host:/x/b-work", "app:host:/x/added"]
    );
}

/// AJ-E3505 R3: an App's last active time is its newest session's, else
/// when it was last seen; never a zero.
#[test]
fn an_app_is_last_active_at_its_newest_session_or_when_last_seen() {
    let mut i = inputs();
    i.own = vec![(own("a", "running", NOW - 50), "cli:f-work".into())];
    let snap = assemble(&i, NOW, &mut BTreeMap::new());
    // the session's last move (started + 10) is newer than last seen
    assert_eq!(by_id(&snap, "cli:f-work").last_active_ms, Some(NOW - 40));
    // no sessions: when it was last seen
    assert_eq!(
        by_id(&snap, "app:host:/x/b-work").last_active_ms,
        Some(NOW - 1000)
    );
    // never seen and no sessions: nothing, not 1970
    i.own.clear();
    for app in &mut i.apps {
        app.last_seen = 0;
    }
    let snap = assemble(&i, NOW, &mut BTreeMap::new());
    assert_eq!(by_id(&snap, "cli:f-work").last_active_ms, None);
}

/// AJ-E3505 R3: the overload alert on the Floor is the one on longest,
/// with since when; the load is a fraction of the whole Mac.
#[test]
fn the_mac_shows_its_oldest_overload_alert_and_since_when() {
    let mac = machine_of(
        Some(250.0),
        [(NOW - 5, "Memory is short"), (NOW - 90, "The Mac is busy")].into_iter(),
    );
    assert_eq!(mac.alert_since_ms, Some(NOW - 90));
    assert_eq!(mac.alert.as_deref(), Some("The Mac is busy"));
    assert!(
        (mac.load - 1.0).abs() < f32::EPSILON,
        "clamped to the whole Mac"
    );
    let calm = machine_of(Some(40.0), std::iter::empty());
    assert_eq!((calm.alert_since_ms, calm.alert), (None, None));
    assert!((calm.load - 0.4).abs() < 1e-6);
    assert!(machine_of(None, std::iter::empty()).load.abs() < f32::EPSILON);
}

/// SPEC §9.7's time limits are news when the clock alone passes them:
/// a done session 15 minutes on is drawn idle, though nothing else
/// changed in the snapshot.
#[test]
fn a_limit_the_clock_passes_is_news() {
    let mut i = inputs();
    i.other = vec![(
        talk("t", "done_review", NOW - 14 * 60_000),
        "cli:f-work".into(),
    )];
    let base = assemble(&i, NOW, &mut BTreeMap::new());
    let state = |snap: &juggler_floor::snapshot::FloorSnapshot| {
        snap.apps
            .iter()
            .flat_map(|a| &a.sessions)
            .map(|s| s.state)
            .collect::<Vec<_>>()
    };
    assert!(state(&base).contains(&FloorState::Done));
    let mut later = base.clone();
    later.at_ms = NOW + 30_000;
    assert!(super::same(&base, &later), "still done: nothing to draw");
    later.at_ms = NOW + 2 * 60_000;
    assert!(!super::same(&base, &later), "15 minutes on: drawn idle");
}

/// FL1 step 4 (rc32): a session another app runs in a terminal (a Lab
/// Claude Code session) with 2 subagents running draws 2 helpers: the
/// Floor takes the rail's count for its conversation's row, as its page
/// does. The index's own rows carry no count.
#[test]
fn another_apps_session_brings_its_running_subagents_to_the_floor() {
    use crate::features::subagents::count::{Row, publish_for_test};
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().join("data"));
    let mut row = talk("lab-1", "working", NOW - 1000);
    row.subtask_count = None;
    let mut own = talk("own-1", "working", NOW - 1000);
    own.session_id = Some("s-own".into());
    publish_for_test(
        &state,
        Row::Conversation("f-work".into(), "lab-1".into()),
        2,
    );
    let rows = super::feed::others(&state, vec![row, own]);
    assert_eq!(rows.len(), 1, "AI Juggler's own are its sessions' rows");
    assert_eq!(rows[0].subtask_count, Some(2));
    let mut i = inputs();
    i.other = rows
        .into_iter()
        .map(|c| (c, "cli:f-work".to_owned()))
        .collect();
    let snap = assemble(&i, NOW, &mut BTreeMap::new());
    let seat = snap
        .apps
        .iter()
        .flat_map(|a| a.sessions.iter())
        .find(|s| s.key == "c:f-work/lab-1")
        .expect("its desk");
    assert_eq!(seat.subagents, 2, "2 helpers by its desk");
}

/// AJ-E3616 (D-117): every seat carries its level by the one rule, the
/// rail's: a question or a guess at one 2, stuck 2 (worked out, so a
/// ring), at a limit 2, ready again 2, stopped with an error 3, done to
/// review 1, working or ended 0; parked until its reset calm (0) and
/// "Parked", as the rail says it.
#[test]
fn every_seat_carries_the_one_rules_level() {
    let mut i = inputs();
    let need = |id: &str, status: &str, word: &'static str| {
        (
            OwnRow {
                needs_attention: Some(word),
                ..own(id, status, NOW - 100)
            },
            "cli:f-work".to_owned(),
        )
    };
    i.own = vec![
        need("asks", "waiting_user", "waiting_user"),
        need("stuck", "running", "stuck"),
        need("limit", "quota_blocked", "quota_blocked"),
        need("ready", "quota_blocked", "limit_reset"),
        need("failed", "failed", "failed"),
        (
            OwnRow {
                needs_attention: Some("quota_blocked"),
                parked: true,
                ..own("parked", "quota_blocked", NOW - 100)
            },
            "cli:f-work".to_owned(),
        ),
        (own("busy", "running", NOW - 100), "cli:f-work".into()),
        (own("gone", "finished", NOW - 900), "cli:f-work".into()),
    ];
    i.other = vec![
        (
            talk("t-asks", "asks_you", NOW - 5),
            "app:host:/x/b-work".into(),
        ),
        (
            talk("t-done", "done_review", NOW - 5),
            "app:host:/x/b-work".into(),
        ),
        (
            talk("t-work", "working", NOW - 5),
            "app:host:/x/b-work".into(),
        ),
    ];
    let snap = assemble(&i, NOW, &mut BTreeMap::new());
    let seat = |key: &str| {
        snap.apps
            .iter()
            .flat_map(|a| &a.sessions)
            .find(|s| s.key == key)
            .unwrap_or_else(|| panic!("{key}"))
    };
    for (key, level, probably) in [
        ("s:asks", 2, false),
        ("s:stuck", 2, true),
        ("s:limit", 2, false),
        ("s:ready", 2, false),
        ("s:failed", 3, false),
        ("s:parked", 0, false),
        ("s:busy", 0, false),
        ("s:gone", 0, false),
        ("c:f-work/t-asks", 2, false),
        ("c:f-work/t-done", 1, false),
        ("c:f-work/t-work", 0, false),
    ] {
        assert_eq!(
            (seat(key).level, seat(key).probably),
            (level, probably),
            "{key}"
        );
    }
    // parked: asleep at its desk, in the rail's word, with no flag
    assert_eq!(seat("s:parked").state, FloorState::Limit);
    assert_eq!(seat("s:parked").word, "Parked");
}

/// AJ-E3616: the feed's level for each reason a seat needs you is the
/// one table's (`ui/src/lib/fixtures/attention-levels.json`, which the
/// window's `attentionLevel()` and the backend's `attention_level()` are
/// both held to), and so is its level for a state with no need.
#[test]
fn a_seats_level_is_the_one_tables() {
    use juggler_floor::state::{Need, RailState, Seen};

    use super::feed::seen_level;
    let table: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../ui/src/lib/fixtures/attention-levels.json"
    ))
    .unwrap();
    let want = |key: &str, word: &str| -> u8 {
        let case = table["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| {
                c[key].as_str() == Some(word)
                    && c.get("left").is_none()
                    && c.get("noRoom").is_none()
                    && c.get("critical").is_none()
                    && c.get("parked").is_none()
            })
            .unwrap_or_else(|| panic!("the table has {key} {word}"));
        u8::try_from(case["level"].as_u64().unwrap()).unwrap()
    };
    let seen = |need: Option<Need>, rail: RailState| Seen {
        rail,
        need,
        snoozed: None,
        probably: false,
    };
    for (need, kind) in [
        (Need::Asks, "asks"),
        (Need::Stuck, "stuck"),
        (Need::Limit, "limit"),
        (Need::Resume, "resume"),
        (Need::Failed, "failed"),
        (Need::Review, "review"),
    ] {
        assert_eq!(
            seen_level(&seen(Some(need), RailState::AsksYou), false),
            want("need", kind),
            "{kind}"
        );
    }
    for (rail, word) in [
        (RailState::AsksYou, "asks_you"),
        (RailState::DoneReview, "done_review"),
        (RailState::Working, "working"),
        (RailState::Idle, "idle"),
        (RailState::Ended, "ended"),
    ] {
        assert_eq!(
            seen_level(&seen(None, rail), false),
            want("state", word),
            "{word}"
        );
    }
    // parked: calm whatever its need
    assert_eq!(
        seen_level(&seen(Some(Need::Limit), RailState::AsksYou), true),
        0
    );
}

/// AJ-E3616: an Account's room level by the one rule (`quota`): out with
/// a session on it 3; at 10 % or less under live work 2; low or out with
/// nothing running on it, or plenty left, a note (1); unmeasured 0.
#[test]
fn an_accounts_room_level_follows_the_sessions_on_it() {
    use super::feed::room_level;
    assert_eq!(room_level(Some(0.0), true, 1), 3);
    assert_eq!(room_level(Some(40.0), true, 2), 3);
    assert_eq!(room_level(Some(0.0), true, 0), 1);
    assert_eq!(room_level(Some(8.0), false, 1), 2);
    assert_eq!(room_level(Some(10.0), false, 1), 2);
    assert_eq!(room_level(Some(8.0), false, 0), 1);
    assert_eq!(room_level(Some(20.0), false, 3), 1);
    assert_eq!(room_level(None, false, 3), 0);
    // through the feed: 8 % left with a session at work on it
    let mut i = inputs();
    i.usage = BTreeMap::from([(
        "f-work".into(),
        FolderUsage {
            left_pct: Some(8.0),
            ..FolderUsage::default()
        },
    )]);
    i.own = vec![(own("busy", "running", NOW - 100), "cli:f-work".into())];
    let snap = assemble(&i, NOW, &mut BTreeMap::new());
    assert_eq!(snap.accounts[0].level, 2);
    i.own = vec![(own("gone", "finished", NOW - 900), "cli:f-work".into())];
    let snap = assemble(&i, NOW, &mut BTreeMap::new());
    assert_eq!(snap.accounts[0].level, 1);
}
