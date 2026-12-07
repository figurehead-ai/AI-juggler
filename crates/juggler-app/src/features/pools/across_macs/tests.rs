//! AJ-E1705 on one Mac's stores: two in-memory stores stand for the
//! pool's owner ("mac-a") and a paired Mac whose sessions run on
//! "this-mac" (the fixtures' Mac). The link itself is
//! `tests/pools_across_macs.rs`'s.

use juggler_core::agent_access::{AccessLevel, AgentAction};
use juggler_core::model::{MachineId, SessionId, SessionStatus};
use juggler_core::pools::talk::{HoldReason, Reach, RefuseReason};
use juggler_core::storage::{MemberRef, PoolRole, Scope, Storage, TalkKey, TalkRule};
use juggler_link::{Permission, proto};

use super::arrive::{Arrival, Held, Incoming, Refused, Sender, arrival};
use super::sync::{Received, Shown, may_send, publish_message, receive, sync_with, withdraw};
use super::{MESSAGE, ROSTER, SPEC, places, record_id, remote_pool, spec};
use crate::test_support::{instance, work_account};

const OWNER: &str = "mac-a";
const PEER: &str = "this-mac";

fn store() -> (tempfile::TempDir, Storage) {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::open_in_memory().unwrap();
    work_account(&storage, dir.path());
    (dir, storage)
}

/// A running session on `mac`.
fn session(storage: &Storage, dir: &std::path::Path, id: &str, mac: &str) {
    let mut row = instance(id, "rec-1", SessionStatus::Running, dir.join(id));
    row.machine = MachineId::new(mac);
    storage.sessions().insert(&row).unwrap();
}

/// The owner's "Backend" pool, every project, its own session `a-lead`
/// leading and the paired Mac's sessions members.
fn backend(owner: &Storage, dir: &std::path::Path) -> String {
    session(owner, dir, "a-lead", OWNER);
    let pool = owner
        .pools()
        .create_scoped("Backend", &Scope::Every)
        .unwrap();
    owner
        .pools()
        .join(
            &pool.id,
            &MemberRef::Session(SessionId::new("a-lead")),
            &[],
            PoolRole::Lead,
            None,
        )
        .unwrap();
    owner
        .pools()
        .join(
            &pool.id,
            &MemberRef::Mac(PEER.into()),
            &[],
            PoolRole::Member,
            None,
        )
        .unwrap();
    owner
        .pools()
        .join(
            &pool.id,
            &MemberRef::Tool("codex".into()),
            &[],
            PoolRole::Member,
            None,
        )
        .unwrap();
    pool.id
}

/// The owner's "Backend" switched on and its rules queued, and a paired
/// Mac running `b-tests`: `((dir, owner), pool, (dir, peer))`.
fn spanning() -> (
    (tempfile::TempDir, Storage),
    String,
    (tempfile::TempDir, Storage),
) {
    let (dir, owner) = store();
    let pool_id = backend(&owner, dir.path());
    owner.pools().set_spans_macs(&pool_id, true).unwrap();
    sync_with(&owner, OWNER, &Shown::default(), None).unwrap();
    let (peer_dir, peer) = store();
    session(&peer, peer_dir.path(), "b-tests", PEER);
    ((dir, owner), pool_id, (peer_dir, peer))
}

/// Every item `from` has queued, as a peer catching up from the start
/// gets them (asked per item, as the node does).
fn deliver(from: &Storage, from_mac: &str, to: &Storage, to_mac: &str) -> Vec<Received> {
    from.fleet_sync()
        .outbox_since(0, 1000)
        .unwrap()
        .into_iter()
        .filter(|entry| super::is_pool_kind(&entry.kind))
        .filter_map(|entry| {
            let pool =
                <proto::PoolDelta as prost::Message>::decode(entry.payload.as_slice()).unwrap();
            may_send(from, from_mac, to_mac, &pool)
                .then(|| receive(to, to_mac, from_mac, entry.seq, &pool).unwrap())
        })
        .collect()
}

fn note(id: &str, to: &str, to_machine_id: &str) -> proto::PoolMessage {
    proto::PoolMessage {
        message_id: id.into(),
        thread_id: "t1".into(),
        subject: "Suite".into(),
        kind: "note".into(),
        body: "Run the full suite".into(),
        sender_session_id: "a-lead".into(),
        sender_ref: "session:a-lead".into(),
        sender_name: "lead".into(),
        sender_role: "lead".into(),
        to: to.into(),
        to_machine_id: to_machine_id.into(),
        sent_at_ms: 1,
        ..Default::default()
    }
}

/// R2/R5: the owner sends only what names another Mac, and nothing at
/// all for a pool switched off.
#[test]
fn the_rules_name_only_other_macs_members_and_a_pool_switched_off_sends_none() {
    let (dir, owner) = store();
    let pool_id = backend(&owner, dir.path());
    let pool = owner.pools().get(&pool_id).unwrap();
    assert_eq!(
        spec::spec_of(&owner, &pool, OWNER).unwrap(),
        spec::withdrawal()
    );
    assert!(
        sync_with(&owner, OWNER, &Shown::default(), None)
            .unwrap()
            .is_empty()
    );
    assert!(owner.fleet_sync().outbox_of_kind(SPEC).unwrap().is_empty());

    owner.pools().set_spans_macs(&pool_id, true).unwrap();
    owner
        .agent_access()
        .set_level(&pool_id, AccessLevel::Full, &Default::default())
        .unwrap();
    owner
        .agent_access()
        .always_allow(&pool_id, AgentAction::AssignTask)
        .unwrap();
    owner
        .pools()
        .set_talk(
            &pool_id,
            &TalkKey::Roles(PoolRole::Member, PoolRole::Lead),
            Some(TalkRule::AskFirst),
        )
        .unwrap();
    let pool = owner.pools().get(&pool_id).unwrap();
    let rules = spec::spec_of(&owner, &pool, OWNER).unwrap();
    assert!(rules.spans_macs);
    assert_eq!(rules.name, "Backend");
    assert_eq!(rules.level, "full");
    assert_eq!(rules.always_allowed, ["assign_task"]);
    assert!(rules.scope_every);
    let sent: Vec<&str> = rules
        .members
        .iter()
        .map(|m| m.member_ref.as_str())
        .collect();
    assert_eq!(
        sent,
        ["mac:this-mac"],
        "its own session and a Tool member stay on the owner"
    );
    assert_eq!(rules.talk.len(), 1);
    assert_eq!(rules.talk[0].rule, "ask");
}

/// R2/R4: the paired Mac decides which of its sessions are in, and a
/// session one of its own sealed pools holds stays out.
#[test]
fn the_paired_mac_places_its_own_sessions_and_its_seal_holds() {
    let ((_dir, owner), pool_id, (peer_dir, peer)) = spanning();
    session(&peer, peer_dir.path(), "b-client", PEER);
    let sealed = peer.pools().create_scoped("Client", &Scope::Every).unwrap();
    peer.pools().set_sealed(&sealed.id, true).unwrap();
    peer.pools()
        .join(
            &sealed.id,
            &MemberRef::Session(SessionId::new("b-client")),
            &[],
            PoolRole::Member,
            None,
        )
        .unwrap();
    assert_eq!(
        deliver(&owner, OWNER, &peer, PEER),
        [Received::Kept, Received::Kept],
        "the rules and the owner's roster"
    );
    let remote = remote_pool(&peer, OWNER, &pool_id).unwrap().unwrap();
    let facts = super::own_facts(&peer, PEER).unwrap();
    let placed: Vec<String> = places(&peer, &remote, &facts)
        .unwrap()
        .into_iter()
        .map(|(at, place)| format!("{}:{}", facts[at].session.as_str(), place.role.as_str()))
        .collect();
    assert_eq!(placed, ["b-tests:member"]);

    // Its roster says so, and goes back to the owner.
    sync_with(&peer, PEER, &Shown::default(), None).unwrap();
    assert_eq!(deliver(&peer, PEER, &owner, OWNER), [Received::Kept]);
    let roster = super::roster_of(&owner, PEER, OWNER, &pool_id).unwrap();
    let only = &roster[&SessionId::new("b-tests")];
    assert_eq!(
        (only.role.as_str(), only.via_ref.as_str()),
        ("member", "mac:this-mac")
    );
    assert_eq!(roster.len(), 1);
}

/// R3/R5: switching off stops it at once: one withdrawal goes, nothing
/// queued goes after it, and the paired Mac forgets the pool.
#[test]
fn switching_off_withdraws_the_pool_and_nothing_queued_travels_after() {
    let ((_dir, owner), pool_id, (_peer_dir, peer)) = spanning();
    let pool_wide = publish_message(&owner, OWNER, OWNER, &pool_id, note("m1", "pool", ""))
        .unwrap()
        .unwrap();
    assert!(
        publish_message(
            &owner,
            OWNER,
            OWNER,
            &pool_id,
            note("m2", "b-tests", "mac-c")
        )
        .unwrap()
        .is_some()
    );
    // The message to another Mac's session isn't this peer's.
    assert_eq!(deliver(&owner, OWNER, &peer, PEER).len(), 3);
    let held = super::sync::messages_of(
        &peer,
        &remote_pool(&peer, OWNER, &pool_id).unwrap().unwrap(),
    )
    .unwrap();
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].1.body, "Run the full suite");
    sync_with(&peer, PEER, &Shown::default(), None).unwrap();
    assert!(!peer.fleet_sync().outbox_of_kind(ROSTER).unwrap().is_empty());

    // Switched off: the queued message is no longer allowed out, even
    // before the owner's pass drops it.
    owner.pools().set_spans_macs(&pool_id, false).unwrap();
    let item = match &pool_wide.payload {
        Some(proto::telemetry_delta::Payload::Pool(item)) => Some(item),
        _ => None,
    }
    .expect("a pool item");
    assert!(!may_send(&owner, OWNER, PEER, item));
    assert!(
        publish_message(&owner, OWNER, OWNER, &pool_id, note("m3", "pool", ""))
            .unwrap()
            .is_none(),
        "nothing new is queued for a pool switched off"
    );
    let sent = sync_with(&owner, OWNER, &Shown::default(), None).unwrap();
    assert_eq!(sent.len(), 1, "one withdrawal");
    assert!(
        owner
            .fleet_sync()
            .outbox_of_kind(MESSAGE)
            .unwrap()
            .is_empty()
    );
    assert!(
        owner
            .fleet_sync()
            .outbox_of_kind(ROSTER)
            .unwrap()
            .is_empty()
    );
    assert_eq!(deliver(&owner, OWNER, &peer, PEER), [Received::Forgot]);
    assert!(remote_pool(&peer, OWNER, &pool_id).unwrap().is_none());
    assert!(
        peer.fleet_sync()
            .replica_of_kind(MESSAGE)
            .unwrap()
            .is_empty()
    );
    assert!(
        peer.fleet_sync()
            .replica_of_kind(ROSTER)
            .unwrap()
            .is_empty()
    );
    assert!(
        peer.fleet_sync().outbox_of_kind(ROSTER).unwrap().is_empty(),
        "the paired Mac's own roster for it goes unsent"
    );
    // And a second withdrawal is never queued.
    assert!(withdraw(&owner, OWNER, &pool_id).unwrap().is_none());
}

/// R4: a pool's rules come from its owner alone, and nothing else of a
/// pool is kept here unless the pool spans Macs.
#[test]
fn only_the_owner_writes_a_pools_rules_and_nothing_is_kept_for_a_pool_not_spanning() {
    let (_dir, peer) = store();
    let forged = proto::PoolDelta {
        owner_machine_id: OWNER.into(),
        pool_id: "pool-x".into(),
        item: Some(proto::pool_delta::Item::Spec(proto::PoolSpec {
            spans_macs: true,
            ..Default::default()
        })),
    };
    assert_eq!(
        receive(&peer, PEER, "mac-c", 1, &forged).unwrap(),
        Received::Dropped("not_the_owner")
    );
    let message = proto::PoolDelta {
        owner_machine_id: OWNER.into(),
        pool_id: "pool-x".into(),
        item: Some(proto::pool_delta::Item::Message(note("m1", "pool", ""))),
    };
    assert_eq!(
        receive(&peer, PEER, OWNER, 2, &message).unwrap(),
        Received::Dropped("not_spanning")
    );
    assert!(
        peer.fleet_sync()
            .replica_of_kind(MESSAGE)
            .unwrap()
            .is_empty()
    );
    assert!(
        peer.fleet_sync()
            .replica_get(OWNER, SPEC, &record_id(OWNER, "pool-x"))
            .unwrap()
            .is_none()
    );
}

fn placement(role: PoolRole) -> juggler_core::pools::Placement {
    juggler_core::pools::Placement {
        pool_id: "peer:mac-a/pool-1".into(),
        member: MemberRef::Mac(PEER.into()),
        role,
        level: None,
        joined_at: 0,
        sealed: false,
        default_pool: false,
    }
}

fn rules(level: &str, talk: Vec<proto::PoolTalkRule>) -> proto::PoolSpec {
    proto::PoolSpec {
        spans_macs: true,
        level: level.into(),
        hop_limit: 3,
        talk,
        ..Default::default()
    }
}

/// R3/R4: the Mac that runs the recipient decides, in order: its Fleet
/// permission for the sender's Mac, the sender, the recipient, the hop
/// limit, the talk rules, waking.
#[test]
fn a_message_from_another_mac_is_decided_where_its_recipient_runs() {
    let lead = Sender {
        member: MemberRef::Session(SessionId::new("a-lead")),
        role: PoolRole::Lead,
    };
    let member = placement(PoolRole::Member);
    let anchor = MemberRef::Session(SessionId::new("b-tests"));
    let incoming = |grant, listed, recipient, hops| Incoming {
        grant,
        sender: Some(&lead),
        listed,
        recipient,
        anchor: &anchor,
        reach: Reach::Tools,
        hops,
    };
    let decide = |spec: &proto::PoolSpec, incoming: &Incoming<'_>| {
        arrival(&spec::access_of(spec), &spec::talk_of(spec), incoming)
    };
    let work = rules("work_together", Vec::new());
    assert_eq!(
        decide(&work, &incoming(Permission::View, true, Some(&member), 0)),
        Arrival::Refuse(Refused::ViewOnly),
        "View: Watched there, never messaged"
    );
    assert_eq!(
        decide(
            &work,
            &incoming(Permission::Control, false, Some(&member), 0)
        ),
        Arrival::Refuse(Refused::UnknownSender)
    );
    assert_eq!(
        decide(&work, &incoming(Permission::Control, true, None, 0)),
        Arrival::Refuse(Refused::NotAMember)
    );
    assert_eq!(
        decide(
            &work,
            &incoming(Permission::Control, true, Some(&member), 3)
        ),
        Arrival::Hold(Held::HopLimit),
        "D-140: the chain's count, past the pool's limit"
    );
    assert_eq!(
        decide(
            &work,
            &incoming(Permission::Control, true, Some(&member), 0)
        ),
        Arrival::Deliver { wake: false },
        "Work together: into the inbox"
    );
    let full = rules("full", Vec::new());
    assert_eq!(
        decide(
            &full,
            &incoming(Permission::Control, true, Some(&member), 0)
        ),
        Arrival::Deliver { wake: true }
    );
    let stopped = proto::PoolSpec {
        delivery_stopped: true,
        ..full.clone()
    };
    assert_eq!(
        decide(
            &stopped,
            &incoming(Permission::Control, true, Some(&member), 0)
        ),
        Arrival::Deliver { wake: false },
        "stopped: never woken"
    );
    let pair = |rule: &str| proto::PoolTalkRule {
        from_ref: "role:lead".into(),
        to_ref: "role:member".into(),
        rule: rule.into(),
    };
    assert_eq!(
        decide(
            &rules("full", vec![pair("ask")]),
            &incoming(Permission::Control, true, Some(&member), 0)
        ),
        Arrival::Hold(Held::Talk(HoldReason::AskFirst))
    );
    assert_eq!(
        decide(
            &rules("full", vec![pair("blocked")]),
            &incoming(Permission::Control, true, Some(&member), 0)
        ),
        Arrival::Refuse(Refused::Talk(RefuseReason::Blocked))
    );
    let line = proto::PoolTalkRule {
        from_ref: "session:a-lead".into(),
        to_ref: "session:b-tests".into(),
        rule: "allowed".into(),
    };
    assert_eq!(
        decide(
            &rules("full", vec![pair("blocked"), line]),
            &incoming(Permission::Control, true, Some(&member), 0)
        ),
        Arrival::Deliver { wake: true },
        "the line between the two overrides their roles' pair"
    );
    // The person's message on the other Mac: only this Mac's side applies.
    let person = Incoming {
        sender: None,
        ..incoming(Permission::Control, true, Some(&member), 9)
    };
    assert_eq!(decide(&work, &person), Arrival::Deliver { wake: false });
    // A level this build can't read is Read: never wider.
    assert_eq!(
        spec::access_of(&rules("newer-level", Vec::new())).level,
        Some(AccessLevel::Read)
    );
}

/// 0.5.7 (D-176): every session is a pool member however it started. A
/// session in the user's own terminal that a spanning pool names is in
/// the roster the other Macs see, by its conversation and its rail name;
/// AI Juggler's tools don't reach it (no connector holds it), which the
/// roster says, as a capability.
#[test]
fn a_session_in_the_users_own_app_is_in_the_roster_other_macs_see() {
    let (dir, state) = crate::test_support::temp_state();
    let [(folder, id), _] = crate::test_support::OWN_APP_SESSIONS;
    crate::test_support::own_app_sessions(
        &state,
        dir.path(),
        dir.path(),
        crate::commands::now_millis(),
    );
    let pool = {
        let storage = state.storage.lock().unwrap();
        let pool = storage
            .pools()
            .create_scoped("Team", &Scope::Every)
            .unwrap();
        let member = MemberRef::Conversation {
            folder: folder.into(),
            id: id.into(),
        };
        storage
            .pools()
            .join(&pool.id, &member, &[], PoolRole::Member, None)
            .unwrap();
        storage.pools().set_spans_macs(&pool.id, true).unwrap();
        pool.id
    };
    let this_mac = crate::commands::local_machine_id(&state).to_string();
    let shown = Shown::read(&state);
    let sent = sync_with(
        &state.storage.lock().unwrap(),
        &this_mac,
        &shown,
        Some(&state),
    )
    .unwrap();
    let rosters: Vec<proto::PoolRoster> = sent
        .into_iter()
        .filter_map(|delta| match delta.payload {
            Some(proto::telemetry_delta::Payload::Pool(proto::PoolDelta {
                pool_id,
                item: Some(proto::pool_delta::Item::Roster(roster)),
                ..
            })) if pool_id == pool => Some(roster),
            _ => None,
        })
        .collect();
    assert_eq!(rosters.len(), 1, "{rosters:?}");
    let members = &rosters[0].members;
    assert_eq!(members.len(), 1, "only the one it names: {members:?}");
    let one = &members[0];
    assert_eq!(one.member_ref, format!("conversation:{folder}/{id}"));
    assert_eq!(one.via_ref, one.member_ref);
    assert!(one.name.contains(id), "its rail name: {one:?}");
    assert_eq!(one.account_label, crate::test_support::OWN_CLI_LABEL);
    assert!(!one.agent_tools);
}
