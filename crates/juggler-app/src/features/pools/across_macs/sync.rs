//! R3/R5: what this Mac sends of its spanning pools, what it lets go to
//! each peer, and what it keeps of what arrives.
//!
//! - [`sync`] (each link tick, and at once when a pool's switch changes):
//!   the owner's rules for each of its pools switched on, a withdrawal for
//!   each it switched off or deleted, and this Mac's own sessions in every
//!   spanning pool it knows, each only when it changed.
//! - [`may_send`] (the node, for every item, to every peer): a pool's
//!   content only while that pool spans Macs; a message only to the Mac
//!   its recipient is on, or every Mac for a pool-wide one. A withdrawal
//!   always goes (it carries nothing but the pool's id).
//! - [`receive`] (the console, for every item): the owner's word alone on
//!   its pool's rules; anything else only for a pool that spans Macs here.
//!   A withdrawal forgets everything of the pool, here and in what this
//!   Mac still had queued for it.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use juggler_core::pools::{Placement, SessionFacts};
use juggler_core::storage::{Storage, SyncEntry};
use juggler_link::proto;

use crate::features::conversations::by_relation::ByRelation;
use prost::Message as _;

use super::{MESSAGE, ROSTER, RemotePool, SPEC, keyed, record_id, spans, spec};
use crate::error::AppResult;
use crate::state::AppState;

fn now_ms() -> i64 {
    juggler_core::model::Timestamp::now().millis()
}

fn delta(origin: &str, sequence: u64, pool: proto::PoolDelta) -> proto::TelemetryDelta {
    proto::TelemetryDelta {
        origin_machine_id: origin.to_owned(),
        sequence,
        hlc_ms: now_ms(),
        hlc_counter: 0,
        payload: Some(proto::telemetry_delta::Payload::Pool(pool)),
    }
}

/// Appends a pool item to the outbox unless it's already the latest
/// there; returns it sequenced.
fn record(
    storage: &Storage,
    this_mac: &str,
    pool: proto::PoolDelta,
) -> AppResult<Option<proto::TelemetryDelta>> {
    let Some((kind, id)) = keyed(&pool) else {
        return Ok(None);
    };
    let bytes = pool.encode_to_vec();
    let sync = storage.fleet_sync();
    if sync
        .outbox_latest(kind, &id)?
        .is_some_and(|latest| latest.payload == bytes)
    {
        return Ok(None);
    }
    let seq = sync.outbox_append(kind, &id, &bytes, now_ms())?;
    Ok(Some(delta(this_mac, seq, pool)))
}

fn decoded(entry: &SyncEntry) -> Option<proto::PoolDelta> {
    proto::PoolDelta::decode(entry.payload.as_slice()).ok()
}

/// What this Mac's sessions are called and the account each runs on,
/// for its rosters, and (0.5.7, D-TBD) the sessions in the user's own
/// apps here, from the conversation index (read before the store is
/// locked).
#[derive(Default)]
pub struct Shown {
    names: HashMap<String, (String, String)>,
    index: Arc<ByRelation>,
}

impl Shown {
    /// The sessions as the rail names them, however each started.
    #[must_use]
    pub fn read(state: &Arc<AppState>) -> Self {
        let rows =
            crate::features::sessions::list::instances_shared_snapshot(state).unwrap_or_default();
        let mut names: HashMap<String, (String, String)> = rows
            .iter()
            .map(|row| {
                (
                    row.id.clone(),
                    (
                        crate::features::pools::cards::name_of(row),
                        row.account_label.clone(),
                    ),
                )
            })
            .collect();
        let index = crate::features::relations::conversation_index(state).unwrap_or_default();
        let keys: Vec<(String, String)> = index
            .facets()
            .iter()
            .map(|facet| (facet.folder.clone(), facet.id.clone()))
            .collect();
        let ids: Vec<String> = keys
            .iter()
            .map(|(folder, id)| crate::features::sessions::seen::source_key(folder, id))
            .collect();
        let rail =
            crate::features::sessions::names::names_of(state, &ids, crate::commands::now_millis());
        for row in
            crate::features::conversations::commands::rows_by_key(state, &keys).unwrap_or_default()
        {
            let key = crate::features::sessions::seen::key_of(&row);
            let name = rail.get(&key).cloned().unwrap_or_else(|| row.id.clone());
            names.insert(key, (name, row.account_label));
        }
        Self { names, index }
    }

    /// The sessions in the user's own apps on this Mac, as the resolver
    /// reads them (`relations::build::facts_of`), but for one the
    /// connector already holds as an attested session (in `stored`).
    fn index_facts(
        &self,
        storage: &Storage,
        this_mac: &str,
        stored: &[SessionFacts],
    ) -> AppResult<Vec<SessionFacts>> {
        let attested: HashSet<(String, String)> = stored
            .iter()
            .filter_map(|facts| facts.conversation.clone())
            .collect();
        let accounts: HashMap<String, String> = storage
            .subscriptions()
            .folders()?
            .into_iter()
            .filter_map(|(folder, account)| Some((folder, account?)))
            .collect();
        Ok(self
            .index
            .facets()
            .iter()
            .filter(|facet| !attested.contains(&(facet.folder.clone(), facet.id.clone())))
            .map(|facet| {
                crate::features::relations::build::facts_of(
                    facet,
                    accounts.get(&facet.folder).cloned(),
                    this_mac,
                )
            })
            .collect())
    }
}

/// What a roster entry's session is addressed by, and whether AI
/// Juggler's tools reach it (one the store holds: a session AI Juggler
/// runs, or one its connector attested): a capability, never who started
/// it. One only the conversation index holds is addressed by its
/// conversation, as a pool names it.
fn reach(facts: &SessionFacts, stored: bool) -> (juggler_core::storage::MemberRef, bool) {
    match (&facts.conversation, stored) {
        (Some((folder, id)), false) => (
            juggler_core::storage::MemberRef::Conversation {
                folder: folder.clone(),
                id: id.clone(),
            },
            false,
        ),
        _ => (facts.session_ref(), true),
    }
}

/// One roster entry: a session of this Mac and how it's in the pool
/// (`stored`: the store holds it, [`reach`]).
fn entry(
    shown: &Shown,
    state: Option<&Arc<AppState>>,
    (facts, stored): (&SessionFacts, bool),
    place: &Placement,
) -> proto::PoolRosterEntry {
    let (anchor, agent_tools) = reach(facts, stored);
    let anchor = anchor.to_wire();
    let (name, account_label) = shown
        .names
        .get(facts.session.as_str())
        .cloned()
        .unwrap_or_else(|| (facts.session.as_str().to_owned(), String::new()));
    proto::PoolRosterEntry {
        session_id: facts.session.as_str().to_owned(),
        // The status line its agent set (kept in memory by the bridge).
        status_line: state
            .and_then(|state| state.agent_bridge.status_of(&anchor))
            .map(|said| said.text)
            .unwrap_or_default(),
        member_ref: anchor,
        via_ref: place.member.to_wire(),
        role: place.role.as_str().to_owned(),
        name,
        tool_id: facts.tool.clone().unwrap_or_default(),
        account_label,
        agent_tools,
    }
}

/// One sync pass over the store: see the module's notes. Returns what it
/// appended, sequenced, for the live stream.
///
/// # Errors
///
/// Storage failures.
pub fn sync_with(
    storage: &Storage,
    this_mac: &str,
    shown: &Shown,
    state: Option<&Arc<AppState>>,
) -> AppResult<Vec<proto::TelemetryDelta>> {
    let mut sent = Vec::new();
    let own: Vec<_> = storage.pools().list()?;
    let spanning: HashSet<&str> = own
        .iter()
        .filter(|pool| pool.spans_macs)
        .map(|pool| pool.id.as_str())
        .collect();
    // The owner's rules, for each pool switched on.
    for pool in own.iter().filter(|pool| pool.spans_macs) {
        let item = proto::PoolDelta {
            owner_machine_id: this_mac.to_owned(),
            pool_id: pool.id.clone(),
            item: Some(proto::pool_delta::Item::Spec(spec::spec_of(
                storage, pool, this_mac,
            )?)),
        };
        sent.extend(record(storage, this_mac, item)?);
    }
    // A withdrawal for each it said spans and no longer does (switched
    // off, or deleted).
    for said in storage.fleet_sync().outbox_of_kind(SPEC)? {
        let Some(pool) = decoded(&said) else { continue };
        let Some(proto::pool_delta::Item::Spec(spec)) = &pool.item else {
            continue;
        };
        if pool.owner_machine_id == this_mac
            && spec.spans_macs
            && !spanning.contains(pool.pool_id.as_str())
        {
            sent.extend(withdraw(storage, this_mac, &pool.pool_id)?);
        }
    }
    // This Mac's sessions in every spanning pool it knows, however each
    // started (0.5.7, D-TBD): the store's, then the conversation index's.
    let mut rostered = HashSet::new();
    let resolver = storage.memberships()?;
    let mut facts = super::own_facts(storage, this_mac)?;
    let stored = facts.len();
    let indexed = shown.index_facts(storage, this_mac, &facts)?;
    facts.extend(indexed);
    let of = |at: usize| (&facts[at], at < stored);
    for pool in own.iter().filter(|pool| pool.spans_macs) {
        let members = (0..facts.len())
            .filter_map(|at| {
                let place = resolver.resolve(&facts[at]).in_pool(&pool.id).cloned()?;
                Some(entry(shown, state, of(at), &place))
            })
            .collect();
        rostered.insert(record_id(this_mac, &pool.id));
        sent.extend(roster(storage, this_mac, this_mac, &pool.id, members)?);
    }
    for pool in super::remote_pools(storage)? {
        let members = super::places(storage, &pool, &facts)?
            .iter()
            .map(|(at, place)| entry(shown, state, of(*at), place))
            .collect();
        rostered.insert(record_id(&pool.owner, &pool.pool_id));
        sent.extend(roster(
            storage,
            this_mac,
            &pool.owner,
            &pool.pool_id,
            members,
        )?);
    }
    // A roster for a pool that no longer spans goes unsent.
    for said in storage.fleet_sync().outbox_of_kind(ROSTER)? {
        if !rostered.contains(&said.record_id) {
            storage.fleet_sync().outbox_drop(ROSTER, &said.record_id)?;
        }
    }
    Ok(sent)
}

fn roster(
    storage: &Storage,
    this_mac: &str,
    owner: &str,
    pool_id: &str,
    members: Vec<proto::PoolRosterEntry>,
) -> AppResult<Option<proto::TelemetryDelta>> {
    record(
        storage,
        this_mac,
        proto::PoolDelta {
            owner_machine_id: owner.to_owned(),
            pool_id: pool_id.to_owned(),
            item: Some(proto::pool_delta::Item::Roster(proto::PoolRoster {
                members,
            })),
        },
    )
}

/// Whether a pass has anything to do: a pool of this Mac's spans Macs, a
/// peer's pool is held here, or something this Mac said of a pool may
/// need withdrawing. Most Macs have none: the pass then costs one look.
fn any_pool_work(storage: &Storage) -> AppResult<bool> {
    let sync = storage.fleet_sync();
    Ok(storage.pools().list()?.iter().any(|pool| pool.spans_macs)
        || !super::remote_pools(storage)?.is_empty()
        || !sync.outbox_of_kind(ROSTER)?.is_empty()
        || sync
            .outbox_of_kind(SPEC)?
            .iter()
            .filter_map(decoded)
            .any(|pool| {
                matches!(pool.item, Some(proto::pool_delta::Item::Spec(spec)) if spec.spans_macs)
            }))
}

/// One sync pass now, with this Mac's names and status lines.
#[must_use]
pub fn sync(state: &Arc<AppState>) -> Vec<proto::TelemetryDelta> {
    let this_mac = crate::commands::local_machine_id(state).to_string();
    let idle = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| any_pool_work(&storage).ok())
        .is_none_or(|work| !work);
    if idle {
        return Vec::new();
    }
    let shown = Shown::read(state);
    let Ok(storage) = state.storage.lock() else {
        return Vec::new();
    };
    sync_with(&storage, &this_mac, &shown, Some(state)).unwrap_or_default()
}

/// R3: the owner switched a pool off (or deleted it): one withdrawal,
/// and nothing it queued of the pool is sent. Returns the withdrawal,
/// sequenced.
///
/// # Errors
///
/// Storage failures.
pub fn withdraw(
    storage: &Storage,
    this_mac: &str,
    pool_id: &str,
) -> AppResult<Option<proto::TelemetryDelta>> {
    let id = record_id(this_mac, pool_id);
    let sync = storage.fleet_sync();
    sync.outbox_drop(ROSTER, &id)?;
    sync.outbox_drop(MESSAGE, &id)?;
    record(
        storage,
        this_mac,
        proto::PoolDelta {
            owner_machine_id: this_mac.to_owned(),
            pool_id: pool_id.to_owned(),
            item: Some(proto::pool_delta::Item::Spec(spec::withdrawal())),
        },
    )
}

/// R3: a message a session here (or the person) sent in a spanning pool,
/// to the whole pool or to a session on another Mac. `None` when the pool
/// doesn't span Macs: then nothing of it travels.
///
/// # Errors
///
/// Storage failures.
pub fn publish_message(
    storage: &Storage,
    this_mac: &str,
    owner: &str,
    pool_id: &str,
    message: proto::PoolMessage,
) -> AppResult<Option<proto::TelemetryDelta>> {
    if !spans(storage, this_mac, owner, pool_id)? {
        return Ok(None);
    }
    record(
        storage,
        this_mac,
        proto::PoolDelta {
            owner_machine_id: owner.to_owned(),
            pool_id: pool_id.to_owned(),
            item: Some(proto::pool_delta::Item::Message(message)),
        },
    )
}

/// R3: [`publish_message`] from this Mac, sent at once to the Macs
/// connected now. Returns whether it travels (the pool spans Macs).
#[must_use]
pub fn send_message(
    state: &Arc<AppState>,
    owner: &str,
    pool_id: &str,
    message: proto::PoolMessage,
) -> bool {
    let this_mac = crate::commands::local_machine_id(state).to_string();
    let queued = state.storage.lock().ok().and_then(|storage| {
        publish_message(&storage, &this_mac, owner, pool_id, message)
            .ok()
            .flatten()
    });
    let travels = queued.is_some();
    crate::link::send_live(state, queued);
    travels
}

/// R3/R5: whether a pool item may go to `peer` now. Asked by the node for
/// every item, so a pool switched off stops at its next one.
#[must_use]
pub fn may_send(storage: &Storage, this_mac: &str, peer: &str, pool: &proto::PoolDelta) -> bool {
    let spanning =
        || spans(storage, this_mac, &pool.owner_machine_id, &pool.pool_id).unwrap_or(false);
    match &pool.item {
        // A withdrawal carries nothing but the pool's id: every Mac that
        // may have held the pool hears it.
        Some(proto::pool_delta::Item::Spec(spec)) if !spec.spans_macs => true,
        Some(proto::pool_delta::Item::Spec(_)) => pool.owner_machine_id == this_mac && spanning(),
        Some(proto::pool_delta::Item::Roster(_)) => spanning(),
        Some(proto::pool_delta::Item::Message(message)) => {
            (message.to == "pool" || message.to_machine_id == peer) && spanning()
        }
        None => false,
    }
}

/// What became of an item that arrived.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Received {
    /// Kept in the replica.
    Kept,
    /// The owner withdrew the pool: everything of it here was forgotten.
    Forgot,
    /// Dropped, with why (a plain code for the log).
    Dropped(&'static str),
}

/// R3/R4: keeps (or drops) one pool item `origin` sent, sequenced `seq`.
///
/// # Errors
///
/// Storage failures.
pub fn receive(
    storage: &Storage,
    this_mac: &str,
    origin: &str,
    seq: u64,
    pool: &proto::PoolDelta,
) -> AppResult<Received> {
    let Some((kind, id)) = keyed(pool) else {
        return Ok(Received::Dropped("empty"));
    };
    let sync = storage.fleet_sync();
    let keep = |wall_ms: i64| {
        sync.replica_apply(
            origin,
            &SyncEntry {
                seq,
                kind: kind.to_owned(),
                record_id: id.clone(),
                payload: pool.encode_to_vec(),
                wall_ms,
            },
            now_ms(),
        )
    };
    match &pool.item {
        Some(proto::pool_delta::Item::Spec(spec)) => {
            // One writer: a pool's rules come from its owner alone.
            if pool.owner_machine_id != origin {
                return Ok(Received::Dropped("not_the_owner"));
            }
            keep(now_ms())?;
            if spec.spans_macs {
                return Ok(Received::Kept);
            }
            let pool_id = record_id(&pool.owner_machine_id, &pool.pool_id);
            for kind in [ROSTER, MESSAGE] {
                sync.replica_drop(kind, &pool_id)?;
                sync.outbox_drop(kind, &pool_id)?;
            }
            Ok(Received::Forgot)
        }
        Some(proto::pool_delta::Item::Roster(_) | proto::pool_delta::Item::Message(_)) => {
            if !spans(storage, this_mac, &pool.owner_machine_id, &pool.pool_id)? {
                return Ok(Received::Dropped("not_spanning"));
            }
            let wall_ms = match &pool.item {
                Some(proto::pool_delta::Item::Message(message)) => message.sent_at_ms,
                _ => now_ms(),
            };
            keep(wall_ms)?;
            Ok(Received::Kept)
        }
        None => Ok(Received::Dropped("empty")),
    }
}

/// The messages this Mac holds of a spanning pool, from every Mac,
/// oldest first.
///
/// # Errors
///
/// Storage failures.
pub fn messages_of(
    storage: &Storage,
    pool: &RemotePool,
) -> AppResult<Vec<(String, proto::PoolMessage)>> {
    let prefix = format!("{}/", record_id(&pool.owner, &pool.pool_id));
    let mut messages: Vec<(String, proto::PoolMessage)> = storage
        .fleet_sync()
        .replica_of_kind(MESSAGE)?
        .into_iter()
        .filter(|(_, entry)| entry.record_id.starts_with(&prefix))
        .filter_map(|(origin, entry)| match decoded(&entry)?.item? {
            proto::pool_delta::Item::Message(message) => Some((origin, message)),
            _ => None,
        })
        .collect();
    messages.sort_by_key(|(_, message)| message.sent_at_ms);
    Ok(messages)
}
