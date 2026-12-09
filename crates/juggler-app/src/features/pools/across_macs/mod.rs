//! AJ-E1705 (D-32): pools across your Macs. What of a pool travels over
//! the Fleet link, to which Mac, and what the Mac that runs a session
//! decides about it.
//!
//! - **A pool is named by its owner** (the Mac it was made on) and its id
//!   there. Only a pool its owner switched on to span Macs (`spans_macs`,
//!   off by default) sends anything, and only to paired Macs.
//! - **One writer per record** (ADR-0013): the owner writes the pool's
//!   rules ([`spec`]); each Mac writes its own sessions in the pool (its
//!   roster, [`sync`]) and the messages they send. Each rides the sender's
//!   durable outbox (v22's tables, no schema of its own) and sits in the
//!   receiver's replica, so a Mac that's offline gets what it missed when
//!   it's back, and nothing more.
//! - **Switching off stops it at once**: the owner sends one withdrawal
//!   (the pool's name and id, no content), drops whatever of the pool was
//!   still queued, and the node asks [`sync::may_send`] for every item it
//!   sends, so nothing already on its way leaves after the switch. A Mac
//!   receiving the withdrawal forgets everything it held of the pool.
//! - **Every decision about a session is made on the Mac that runs it**
//!   (R4): whether it's in a peer's pool (its own resolver over the
//!   owner's rules, seals included, [`places`]), and whether a message
//!   reaches it ([`arrive::arrival`]: this Mac's Fleet permission for the
//!   sender's Mac, the pool's delivery stop and hop limit, the talk rules).
//!   A peer never decides for another Mac's sessions.
//! - Nothing here starts, stops or types into a session.

pub mod arrive;
pub mod spec;
pub mod sync;

#[cfg(test)]
mod tests;

use std::collections::HashMap;

use juggler_core::model::{ProjectId, SessionId};
use juggler_core::pools::{Memberships, Placement, SessionFacts};
use juggler_core::storage::Storage;
use juggler_link::proto;
use prost::Message as _;

use crate::error::AppResult;

/// The replica and outbox kind of a pool's rules.
pub const SPEC: &str = "pool_spec";
/// The kind of one Mac's sessions in a pool.
pub const ROSTER: &str = "pool_roster";
/// The kind of one message sent in a pool.
pub const MESSAGE: &str = "pool_message";
/// Every kind a pool's content travels as.
pub const KINDS: [&str; 3] = [SPEC, ROSTER, MESSAGE];

/// A pool's record id: its owner and its id there. A message's is under
/// it (`<owner>/<pool>/<message>`), so a pool's records go together.
#[must_use]
pub fn record_id(owner: &str, pool_id: &str) -> String {
    format!("{owner}/{pool_id}")
}

/// A peer's pool as this Mac's resolver names it, apart from its own
/// pools: `peer:<owner>/<pool>`.
#[must_use]
pub fn local_id(owner: &str, pool_id: &str) -> String {
    format!("peer:{}", record_id(owner, pool_id))
}

/// Whether a stored kind is a pool's content.
#[must_use]
pub fn is_pool_kind(kind: &str) -> bool {
    KINDS.contains(&kind)
}

/// The record a pool delta is kept under, and its kind; `None` for a
/// delta with no item.
#[must_use]
pub fn keyed(delta: &proto::PoolDelta) -> Option<(&'static str, String)> {
    let pool = record_id(&delta.owner_machine_id, &delta.pool_id);
    Some(match delta.item.as_ref()? {
        proto::pool_delta::Item::Spec(_) => (SPEC, pool),
        proto::pool_delta::Item::Roster(_) => (ROSTER, pool),
        proto::pool_delta::Item::Message(message) => {
            (MESSAGE, format!("{pool}/{}", message.message_id))
        }
    })
}

/// A peer's pool this Mac holds the rules of.
#[derive(Clone, Debug, PartialEq)]
pub struct RemotePool {
    /// The Mac it was made on.
    pub owner: String,
    /// Its id there.
    pub pool_id: String,
    /// Its rules, as the owner sent them (always spanning: a withdrawn
    /// pool isn't held).
    pub spec: proto::PoolSpec,
}

/// Every peer's pool this Mac holds the rules of, that still spans Macs.
///
/// # Errors
///
/// Storage failures.
pub fn remote_pools(storage: &Storage) -> AppResult<Vec<RemotePool>> {
    Ok(storage
        .fleet_sync()
        .replica_of_kind(SPEC)?
        .into_iter()
        .filter_map(|(origin, entry)| {
            let delta = proto::PoolDelta::decode(entry.payload.as_slice()).ok()?;
            let Some(proto::pool_delta::Item::Spec(spec)) = delta.item else {
                return None;
            };
            // One writer: only the owner's own word on its pool counts.
            (spec.spans_macs && delta.owner_machine_id == origin).then_some(RemotePool {
                owner: origin,
                pool_id: delta.pool_id,
                spec,
            })
        })
        .collect())
}

/// A peer's pool held here, by its owner and id.
///
/// # Errors
///
/// Storage failures.
pub fn remote_pool(storage: &Storage, owner: &str, pool_id: &str) -> AppResult<Option<RemotePool>> {
    Ok(remote_pools(storage)?
        .into_iter()
        .find(|pool| pool.owner == owner && pool.pool_id == pool_id))
}

/// Whether the pool `(owner, pool_id)` spans Macs as this Mac knows it:
/// its own pool switched on, or a peer's whose rules it holds.
///
/// # Errors
///
/// Storage failures.
pub fn spans(storage: &Storage, this_mac: &str, owner: &str, pool_id: &str) -> AppResult<bool> {
    if owner == this_mac {
        return Ok(storage
            .pools()
            .list()?
            .iter()
            .any(|pool| pool.id == pool_id && pool.spans_macs));
    }
    Ok(remote_pool(storage, owner, pool_id)?.is_some())
}

/// This Mac's projects by the digest of their root (what a scope names).
///
/// # Errors
///
/// Storage failures.
pub fn projects_by_digest(storage: &Storage) -> AppResult<HashMap<String, ProjectId>> {
    Ok(storage
        .projects()
        .list()?
        .into_iter()
        .map(|project| (crate::crossmachine::root_digest(&project.root), project.id))
        .collect())
}

/// This Mac's sessions as the resolver sees them, each on this Mac.
///
/// # Errors
///
/// Storage failures.
pub fn own_facts(storage: &Storage, this_mac: &str) -> AppResult<Vec<SessionFacts>> {
    Ok(storage
        .sessions()
        .pool_facts()?
        .into_iter()
        .filter(|facts| facts.mac.as_deref().is_none_or(|mac| mac == this_mac))
        .map(|mut facts| {
            facts.mac = Some(this_mac.to_owned());
            facts
        })
        .collect())
}

/// R2/R4: this Mac's sessions in a peer's pool, and how each got in,
/// decided here: the owner's member rules, read with this Mac's own pools
/// beside them, so a seal on either side holds (a session one of this
/// Mac's sealed pools holds isn't in the peer's, and the other way).
/// `facts`: this Mac's sessions, however each started; the answer holds
/// each one's place in `facts`.
///
/// # Errors
///
/// Storage failures.
pub fn places(
    storage: &Storage,
    pool: &RemotePool,
    facts: &[SessionFacts],
) -> AppResult<Vec<(usize, Placement)>> {
    let digests = projects_by_digest(storage)?;
    let (peer_pool, peer_members) = spec::as_local(pool, &digests);
    let mut pools = storage.pools().list()?;
    let mut members = storage.pools().members()?;
    pools.push(peer_pool);
    members.extend(peer_members);
    let resolver = Memberships::new(&pools, &members, storage.switch_graph().works_by_session()?);
    let id = local_id(&pool.owner, &pool.pool_id);
    Ok(facts
        .iter()
        .enumerate()
        .filter_map(|(at, facts)| {
            let place = resolver.resolve(facts).in_pool(&id).cloned()?;
            Some((at, place))
        })
        .collect())
}

/// The roster a Mac sent for a pool: its sessions there, by session id.
///
/// # Errors
///
/// Storage failures.
pub fn roster_of(
    storage: &Storage,
    origin: &str,
    owner: &str,
    pool_id: &str,
) -> AppResult<HashMap<SessionId, proto::PoolRosterEntry>> {
    let Some((entry, _)) =
        storage
            .fleet_sync()
            .replica_get(origin, ROSTER, &record_id(owner, pool_id))?
    else {
        return Ok(HashMap::new());
    };
    let Ok(delta) = proto::PoolDelta::decode(entry.payload.as_slice()) else {
        return Ok(HashMap::new());
    };
    let Some(proto::pool_delta::Item::Roster(roster)) = delta.item else {
        return Ok(HashMap::new());
    };
    Ok(roster
        .members
        .into_iter()
        .map(|member| (SessionId::new(member.session_id.as_str()), member))
        .collect())
}
