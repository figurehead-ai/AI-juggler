//! AJ-E1705 (D-32) over the real link: two app instances (two data
//! dirs, one process) paired over loopback, as AJ-E708's sync test does.
//! Proves R3 and R5 end to end: nothing of a pool travels until it's
//! switched on; then the owner's rules reach the paired Mac, the paired
//! Mac decides which of its sessions are in and its roster comes back, and
//! a message reaches it; switching off withdraws the pool at once, the
//! paired Mac forgets it, and nothing sent after travels. The two-Mac run
//! on real hardware is the maintainer's (step M6, AJ-E710).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::pedantic,
    reason = "a test: a failed step fails the test"
)]

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use juggler_adapter::AdapterRegistry;
use juggler_app::features::pools::across_macs::{self, MESSAGE, ROSTER, sync};
use juggler_app::state::AppState;
use juggler_app::{commands, link};
use juggler_core::model::{
    Account, AccountId, InstanceKind, InstanceRecord, LaunchRecipe, MachineId, ProfileId,
    SessionId, SessionStatus, Timestamp,
};
use juggler_core::storage::{MemberRef, PoolRole, Scope};
use juggler_link::{Permission, proto};

/// An app on its own Mac: two made in one second would otherwise get
/// the same generated machine id.
fn app_state(dir: &Path, machine: &str) -> Arc<AppState> {
    let state = Arc::new(
        AppState::init_with_registry(dir.join("app-data"), AdapterRegistry::new()).unwrap(),
    );
    state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set("local_machine_id", machine)
        .unwrap();
    link::link_disable_discovery_for_test(&state);
    state
}

fn wait_for<T>(what: &str, mut probe: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        if let Some(value) = probe() {
            return value;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(25));
    }
}

fn phase(info: link::PairingStateInfo, phase: &str) -> Option<()> {
    (info.phase == phase).then_some(())
}

fn pair(a: &Arc<AppState>, b: &Arc<AppState>) {
    let code = link::pairing_host_open_impl(a).unwrap().code.unwrap();
    let address = format!("127.0.0.1:{}", link::link_status_impl(a).port.unwrap());
    link::pairing_join_start_impl(b, None, Some(&address), &code).unwrap();
    wait_for("joiner confirm", || {
        phase(link::pairing_join_state_impl(b).unwrap(), "confirm")
    });
    wait_for("host confirm", || {
        phase(link::pairing_host_state_impl(a).unwrap(), "confirm")
    });
    // View both ways: a pool's content travels at View (what a message
    // may do on arrival is the receiving Mac's own decision).
    link::pairing_join_decide_impl(b, true, Permission::View).unwrap();
    link::pairing_host_decide_impl(a, true, Permission::View).unwrap();
    wait_for("paired", || {
        (phase(link::pairing_join_state_impl(b).unwrap(), "paired").is_some()
            && phase(link::pairing_host_state_impl(a).unwrap(), "paired").is_some())
        .then_some(())
    });
}

/// A running Claude Code session `id` on `state`'s own Mac.
fn session(state: &Arc<AppState>, dir: &Path, id: &str) {
    let mac = commands::local_machine_id(state);
    let storage = state.storage.lock().unwrap();
    if storage.accounts().list().unwrap().is_empty() {
        storage
            .accounts()
            .insert(&Account {
                id: AccountId::new("acc-work"),
                harness: juggler_core::model::HarnessId::new("claude-code"),
                label: "Work".into(),
                plan: None,
                state_dir: dir.join("state-work"),
                cleanup_opt_in: false,
                renewal_date: None,
                preview_opt_in: false,
                import_source_path: None,
                import_origin: None,
                imported_at: None,
                in_place: false,
            })
            .unwrap();
        storage
            .profiles()
            .insert(&LaunchRecipe {
                id: ProfileId::new("rec-work"),
                name: "Work".into(),
                account: AccountId::new("acc-work"),
                settings_overlay: Default::default(),
                default_cwd: None,
            })
            .unwrap();
    }
    storage
        .sessions()
        .insert(&InstanceRecord {
            id: SessionId::new(id),
            conversation: None,
            profile: ProfileId::new("rec-work"),
            machine: mac,
            kind: InstanceKind::Terminal,
            project: None,
            cwd: dir.join(format!("project-{id}")),
            status: SessionStatus::Running,
            started_at: Timestamp::now(),
            last_activity: Some(Timestamp::now()),
            usage: Default::default(),
            attention: None,
            running: None,
            transcript_ref: None,
            window: None,
        })
        .unwrap();
}

/// Every pool record `state` holds from its peers, as `kind:record`.
fn pool_records(state: &Arc<AppState>) -> Vec<String> {
    let storage = state.storage.lock().unwrap();
    across_macs::KINDS
        .iter()
        .flat_map(|kind| {
            storage
                .fleet_sync()
                .replica_of_kind(kind)
                .unwrap()
                .into_iter()
                .map(|(_, entry)| format!("{kind}:{}", entry.record_id))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn remote(
    state: &Arc<AppState>,
    owner: &MachineId,
    pool_id: &str,
) -> Option<across_macs::RemotePool> {
    across_macs::remote_pool(&state.storage.lock().unwrap(), owner.as_str(), pool_id).unwrap()
}

fn note(id: &str) -> proto::PoolMessage {
    proto::PoolMessage {
        message_id: id.into(),
        thread_id: "t1".into(),
        subject: "Suite".into(),
        kind: "note".into(),
        body: "Run the full suite on the mini".into(),
        sender_session_id: "a-lead".into(),
        sender_ref: "session:a-lead".into(),
        sender_name: "lead".into(),
        sender_role: "lead".into(),
        to: "pool".into(),
        sent_at_ms: Timestamp::now().millis(),
        ..Default::default()
    }
}

#[test]
fn a_pool_spans_two_macs_only_while_switched_on_and_off_stops_it_at_once() {
    let work = tempfile::tempdir().unwrap();
    let a = app_state(&work.path().join("a"), "machine-macbook");
    let b = app_state(&work.path().join("b"), "machine-mini");
    let (mac_a, mac_b) = (
        commands::local_machine_id(&a),
        commands::local_machine_id(&b),
    );
    session(&a, work.path(), "a-lead");
    session(&b, work.path(), "b-tests");
    // The MacBook's "Backend" pool: its lead here, the Mac mini's
    // sessions as members (R2), still switched off (D-32's default).
    let pool_id = {
        let storage = a.storage.lock().unwrap();
        let pool = storage
            .pools()
            .create_scoped("Backend", &Scope::Every)
            .unwrap();
        storage
            .pools()
            .join(
                &pool.id,
                &MemberRef::Session(SessionId::new("a-lead")),
                &[],
                PoolRole::Lead,
                None,
            )
            .unwrap();
        storage
            .pools()
            .join(
                &pool.id,
                &MemberRef::Mac(mac_b.to_string()),
                &[],
                PoolRole::Member,
                None,
            )
            .unwrap();
        pool.id
    };
    link::link_set_enabled_impl(&a, true).unwrap();
    link::link_set_enabled_impl(&b, true).unwrap();
    pair(&a, &b);
    // Both Macs hear each other's sessions (the Fleet as before) ...
    wait_for("the Fleet's first sync", || {
        let storage = b.storage.lock().unwrap();
        (!storage
            .fleet_sync()
            .replica_list(mac_a.as_str(), "instance")
            .unwrap()
            .is_empty())
        .then_some(())
    });
    // ... and nothing of the pool, switched off, travels (R5), even a
    // message the owner tries to send in it.
    assert!(!sync::send_message(
        &a,
        mac_a.as_str(),
        &pool_id,
        note("m0")
    ));
    link::link_sync_now_for_test(&a);
    link::publish_pools(&a);
    std::thread::sleep(Duration::from_millis(2500));
    assert_eq!(pool_records(&b), Vec::<String>::new());

    // Switched on: the rules reach the mini, which places its own session
    // and sends its roster back.
    juggler_app::features::pools::pool_set_spans_macs_impl(&a, &pool_id, true).unwrap();
    let held = wait_for("the rules on the mini", || remote(&b, &mac_a, &pool_id));
    assert_eq!(held.spec.name, "Backend");
    let sent: Vec<&str> = held
        .spec
        .members
        .iter()
        .map(|rule| rule.member_ref.as_str())
        .collect();
    assert_eq!(sent, [format!("mac:{mac_b}").as_str()]);
    let roster = wait_for("the mini's roster on the MacBook", || {
        let storage = a.storage.lock().unwrap();
        let roster =
            across_macs::roster_of(&storage, mac_b.as_str(), mac_a.as_str(), &pool_id).unwrap();
        (!roster.is_empty()).then_some(roster)
    });
    let tests = &roster[&SessionId::new("b-tests")];
    assert_eq!(tests.role, "member");
    assert_eq!(tests.via_ref, format!("mac:{mac_b}"));
    // And the MacBook's own roster reaches the mini.
    wait_for("the MacBook's roster on the mini", || {
        let storage = b.storage.lock().unwrap();
        let roster =
            across_macs::roster_of(&storage, mac_a.as_str(), mac_a.as_str(), &pool_id).unwrap();
        roster.contains_key(&SessionId::new("a-lead")).then_some(())
    });

    // A message to the whole pool reaches the mini within the budget.
    let started = Instant::now();
    assert!(sync::send_message(&a, mac_a.as_str(), &pool_id, note("m1")));
    let arrived = wait_for("the message on the mini", || {
        let storage = b.storage.lock().unwrap();
        let messages = sync::messages_of(&storage, &held).unwrap();
        (!messages.is_empty()).then_some(messages)
    });
    let took = started.elapsed();
    println!("[perf] a pool message reached the paired Mac in {took:?}");
    assert!(
        took < Duration::from_secs(1),
        "under 1 s on the local network: {took:?}"
    );
    assert_eq!(arrived[0].1.body, "Run the full suite on the mini");
    assert_eq!(
        arrived[0].0,
        mac_a.as_str(),
        "kept as the MacBook's own record"
    );

    // Switched off: withdrawn at once; the mini forgets everything of it.
    juggler_app::features::pools::pool_set_spans_macs_impl(&a, &pool_id, false).unwrap();
    wait_for("the mini forgets the pool", || {
        let gone = remote(&b, &mac_a, &pool_id).is_none()
            && !pool_records(&b)
                .iter()
                .any(|record| record.starts_with(MESSAGE) || record.starts_with(ROSTER));
        gone.then_some(())
    });
    // Nothing sent after it travels, and nothing of it is left queued.
    assert!(!sync::send_message(
        &a,
        mac_a.as_str(),
        &pool_id,
        note("m2")
    ));
    link::publish_pools(&a);
    std::thread::sleep(Duration::from_millis(2500));
    let left = pool_records(&b);
    assert!(
        left.iter().all(|record| record.starts_with("pool_spec:")),
        "only the withdrawal is held: {left:?}"
    );
    assert!(remote(&b, &mac_a, &pool_id).is_none());
    let queued = a
        .storage
        .lock()
        .unwrap()
        .fleet_sync()
        .outbox_of_kind(MESSAGE)
        .unwrap();
    assert!(queued.is_empty(), "nothing of it stays queued: {queued:?}");

    link::link_set_enabled_impl(&a, false).unwrap();
    link::link_set_enabled_impl(&b, false).unwrap();
}
