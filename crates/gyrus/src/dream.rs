//! The idle pass, "dreaming" (ADR-0038 §4): tiers, decay, archive,
//! duplicates, folds and weak links, planned from a snapshot as one
//! bounded [`Batch`] a host writes through its own gate in one short hold.
//! It never deletes what the user stated: an archived node is kept, out of
//! every walk, and a later use brings it back.
//!
//! **What the user stated is permanent** (the maintainer's rule,
//! 2026-12-06): a node with [`Authority::User`] is never merged, folded,
//! archived, demoted or lowered in priority, whatever its idle time or
//! use. Only the user changes or removes it. Its salience is still
//! recomputed, floored at the highest of its kind's other nodes, so it
//! never ranks below what Bot made for an equal match. Two near-duplicates
//! involving one are proposed as `same_as`, for the user to resolve; they
//! are never merged. The store refuses those ops on a User node too.
//!
//! Per node, in id order from a cursor, until the batch holds `max_ops`
//! (the score and its lines: [`crate::score`], 0.5.7):
//! - **Engrain** by the strength of its outcome: intensity
//!   [`ENGRAIN_MID`](crate::score::ENGRAIN_MID) puts a node in mid at once,
//!   [`ENGRAIN_LONG`](crate::score::ENGRAIN_LONG) in long, while it is
//!   within its stretched demote time.
//! - **Promote** by the score: short → mid at `UP_MID` once used the kind's
//!   `promote_short_after` times; mid → long at `UP_LONG` once used
//!   `promote_mid_after` times (priority one step up, never to pinned).
//! - **Decay** when idle past the demote time, stretched by its intensity
//!   (× 1 + 2 × intensity) and doubled when it is important: priority one
//!   step down (pinned never decays); long → mid below `DOWN_LONG`, mid →
//!   short below `DOWN_MID` (the gap to the promote lines is the
//!   hysteresis). Never what the user stated.
//! - **Salience** is the score, written when it moved by 0.05.
//! - **Archive** a low-priority node idle its archive time, stretched the
//!   same way (never what the user stated).
//! - **Fold** a child idle the fold's days into its parent.
//! - **Duplicates** of a mergeable kind, both trusted and neither an
//!   agent's: two nodes with the same neighbours (Jaccard ≥ 0.8) and the
//!   same label or vectors at cosine ≥ 0.92 are proposed as a `same_as`
//!   link; a `same_as` pair with the same label, or cosine ≥ 0.95, is
//!   merged (the less used into the more used).
//! - **Prune** a link weaker than `prune_below` whose ends are both idle.
//! - **Outcomes fade** (Bot memory v2, 0.5.10): an outcome that has
//!   calmed below [`SETTLED`](crate::score::SETTLED) as of now is cleared
//!   ([`Op::Settle`]), and so is any outcome on a pointer.
//! - **Pointers keep their tier** (a session, an account: its host reads
//!   it live and says when it is gone): the score moves only memories,
//!   so a pointer is never promoted, decayed, archived or rated here.

use std::collections::{BTreeSet, HashMap};

use rusqlite::Connection;

use crate::error::Result;
use crate::index::{NodeEntry, Snapshot};
use crate::ops::cosine;
use crate::pack::Pack;
use crate::types::{Authority, Batch, NewLink, NodeId, Op, Tier, normalise};

/// Neighbour overlap for a proposed duplicate.
pub const SAME_NEIGHBOURS: f32 = 0.8;
/// Vector similarity for a proposed duplicate.
pub const PROPOSE_COSINE: f32 = 0.92;
/// Vector similarity for a merge.
pub const MERGE_COSINE: f32 = 0.95;
/// The most candidates one node's duplicate search reads.
const CANDIDATES: usize = 64;

/// How a pass runs.
#[derive(Clone, Copy, Debug)]
pub struct DreamOpts {
    /// Now.
    pub now: i64,
    /// The most writes in the batch.
    pub max_ops: usize,
    /// Continue after this node id (0: from the start).
    pub after: NodeId,
    /// Links weaker than this, between idle nodes, are pruned.
    pub prune_below: f32,
}

impl DreamOpts {
    /// At `now`, at most `max_ops` writes, from the start.
    #[must_use]
    pub const fn new(now: i64, max_ops: usize) -> Self {
        Self {
            now,
            max_ops,
            after: 0,
            prune_below: 0.05,
        }
    }
}

/// What a pass planned, by kind of change.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DreamCounts {
    /// Nodes read.
    pub scanned: usize,
    /// Tier moves up.
    pub promoted: usize,
    /// Priority or tier moves down.
    pub decayed: usize,
    /// Salience rewritten (alone).
    pub salience: usize,
    /// Archived.
    pub archived: usize,
    /// Folded into a parent.
    pub folded: usize,
    /// `same_as` links proposed.
    pub proposed: usize,
    /// Duplicates merged.
    pub merged: usize,
    /// Weak links pruned.
    pub pruned: usize,
    /// Of the promotions, by the strength of an outcome (the memory score).
    pub engrained: usize,
    /// Outcomes cleared: calmed down, or on a pointer (0.5.10).
    pub settled: usize,
}

/// A planned pass: the batch, where the next one starts (`None`: the
/// whole graph was read), and the counts (for a log: numbers only).
#[derive(Clone, Debug, Default)]
pub struct Dreamed {
    /// The writes.
    pub batch: Batch,
    /// The cursor for the next batch.
    pub next: Option<NodeId>,
    /// What it holds.
    pub counts: DreamCounts,
}

use crate::score::{
    DOWN_LONG, DOWN_MID, SETTLED, UP_LONG, UP_MID, engrained, hold_days, idle_days, intensity_now,
    score as salience,
};

/// Per kind, the highest salience of a node the user didn't state (its
/// stored or its fresh one): a permanent node's salience never falls
/// below it.
fn floors(pack: &Pack, snap: &Snapshot, now: i64) -> HashMap<u16, f32> {
    let mut out: HashMap<u16, f32> = HashMap::new();
    for entry in snap.ids().filter_map(|id| snap.node(id)) {
        if entry.authority == Authority::User || entry.archived {
            continue;
        }
        let high = entry.salience.max(salience(pack, entry, now));
        let floor = out.entry(entry.kind).or_insert(0.0);
        *floor = floor.max(high);
    }
    out
}

fn mergeable(pack: &Pack, entry: &NodeEntry) -> bool {
    !entry.untrusted
        && entry.authority != Authority::Agent
        && !entry.archived
        && pack.kind(entry.kind).is_some_and(|k| k.mergeable)
}

fn neighbours(snap: &Snapshot, id: NodeId) -> BTreeSet<(u16, NodeId)> {
    snap.out_groups(id)
        .iter()
        .flat_map(|g| g.edges.iter().map(move |e| (g.link, e.other)))
        .collect()
}

#[expect(clippy::cast_precision_loss, reason = "set sizes are small")]
fn jaccard(a: &BTreeSet<(u16, NodeId)>, b: &BTreeSet<(u16, NodeId)>) -> f32 {
    let union = a.union(b).count();
    if union == 0 {
        return 0.0;
    }
    a.intersection(b).count() as f32 / union as f32
}

/// How alike two nodes' words are: 1 for the same label, else their
/// vectors' cosine (0 without vectors).
fn alike(conn: &Connection, a: NodeId, b: NodeId) -> Result<f32> {
    let labels = crate::store::labels(conn, &[a, b])?;
    let (la, lb) = (labels.get(&a), labels.get(&b));
    if let (Some(la), Some(lb)) = (la, lb)
        && !la.trim().is_empty()
        && normalise(la) == normalise(lb)
    {
        return Ok(1.0);
    }
    match (
        crate::store::vector_of(conn, a)?,
        crate::store::vector_of(conn, b)?,
    ) {
        (Some(va), Some(vb)) => Ok(cosine(&va, &vb)),
        _ => Ok(0.0),
    }
}

/// Plans one bounded pass (see the module).
///
/// # Errors
///
/// SQLite errors (labels and vectors of duplicate candidates are read).
#[expect(
    clippy::too_many_lines,
    reason = "one pass, each rule a short block in order"
)]
pub fn plan(conn: &Connection, snap: &Snapshot, pack: &Pack, opts: &DreamOpts) -> Result<Dreamed> {
    let mut out = Dreamed::default();
    let mut ids: Vec<NodeId> = snap.ids().filter(|id| *id > opts.after).collect();
    ids.sort_unstable();
    let same_as = pack.same_as_link();
    let mut merging: BTreeSet<NodeId> = BTreeSet::new();
    let mut proposed: HashMap<NodeId, usize> = HashMap::new();
    let floors = floors(pack, snap, opts.now);
    // The node before: where its writes began, and the counts before it,
    // so one that overflows the batch is left whole for the next pass.
    let mut last: Option<(NodeId, usize, DreamCounts)> = None;
    for id in ids {
        if let Some(over) = overflow(&mut out, last, opts.max_ops) {
            out.next = Some(over);
            return Ok(out);
        }
        if out.batch.ops.len() >= opts.max_ops {
            out.next = Some(id - 1);
            return Ok(out);
        }
        last = Some((id, out.batch.ops.len(), out.counts));
        out.counts.scanned += 1;
        let Some(entry) = snap.node(id) else {
            continue;
        };
        if merging.contains(&id) {
            continue;
        }
        let Some(spec) = pack.kind(entry.kind) else {
            continue;
        };
        let idle = idle_days(entry, opts.now);
        let key = entry.key.to_string();
        let pointer = spec.pointer;
        if (entry.intensity > 0.0 || entry.valence != 0)
            && (pointer || intensity_now(pack, entry, opts.now) < SETTLED)
        {
            out.batch.op(Op::Settle { key: key.clone() });
            out.counts.settled += 1;
        }
        if !entry.archived && !pointer {
            let rules = spec.tiers;
            let uses = u32::try_from(entry.use_count.max(0)).unwrap_or(u32::MAX);
            let (mut tier, mut priority) = (entry.tier, entry.priority);
            let permanent = entry.authority == Authority::User;
            let mut moved = false;
            let score = salience(pack, entry, opts.now);
            let holding = idle < hold_days(pack, entry, rules.demote_after_days, opts.now);
            // An outcome strong enough engrains its node while it holds.
            let engrain = engrained(pack, entry, opts.now).filter(|to| holding && *to > tier);
            let by_score =
                (tier == Tier::Short && uses >= rules.promote_short_after && score >= UP_MID)
                    || (tier == Tier::Mid && uses >= rules.promote_mid_after && score >= UP_LONG);
            if let Some(to) = engrain {
                tier = if by_score { to.max(tier.up()) } else { to };
                if priority < 2 {
                    priority += 1;
                }
                out.counts.promoted += 1;
                out.counts.engrained += 1;
                moved = true;
            } else if by_score {
                tier = tier.up();
                if priority < 2 {
                    priority += 1;
                }
                out.counts.promoted += 1;
                moved = true;
            } else if !holding && !permanent {
                if (1..=2).contains(&priority) {
                    priority -= 1;
                    moved = true;
                }
                if (tier == Tier::Long && score < DOWN_LONG)
                    || (tier == Tier::Mid && score < DOWN_MID)
                {
                    tier = if tier == Tier::Long {
                        Tier::Mid
                    } else {
                        Tier::Short
                    };
                    moved = true;
                }
                if moved {
                    out.counts.decayed += 1;
                }
            }
            let mut fresh = score;
            if permanent {
                fresh = fresh.max(floors.get(&entry.kind).copied().unwrap_or(0.0));
            }
            if moved || (fresh - entry.salience).abs() >= 0.05 {
                if !moved {
                    out.counts.salience += 1;
                }
                out.batch.op(Op::Maintain {
                    key: key.clone(),
                    tier,
                    priority,
                    salience: fresh,
                });
            }
            if priority == 0
                && !permanent
                && rules
                    .archive_after_days
                    .is_some_and(|days| idle >= hold_days(pack, entry, days, opts.now))
            {
                out.batch.op(Op::Archive { key: key.clone() });
                out.counts.archived += 1;
            } else {
                for (child, link, parent, after) in pack.folds() {
                    if entry.kind != *child || idle < *after || permanent {
                        continue;
                    }
                    if let Some(edge) = snap.out(id, *link).iter().find(|e| {
                        snap.node(e.other)
                            .is_some_and(|p| p.kind == *parent && !p.archived)
                    }) && let Some(p) = snap.node(edge.other)
                    {
                        out.batch.op(Op::Fold {
                            child: key.clone(),
                            parent: p.key.to_string(),
                        });
                        out.counts.folded += 1;
                        break;
                    }
                }
            }
        }
        if let Some(same) = same_as
            && mergeable(pack, entry)
        {
            // A `same_as` pair the words agree on is merged.
            for edge in snap.out(id, same) {
                let Some(other) = snap.node(edge.other) else {
                    continue;
                };
                if !mergeable(pack, other)
                    || other.kind != entry.kind
                    || merging.contains(&edge.other)
                    // What the user stated is never merged away: the
                    // `same_as` stays for the user to resolve.
                    || entry.authority == Authority::User
                    || other.authority == Authority::User
                {
                    continue;
                }
                if alike(conn, id, edge.other)? >= MERGE_COSINE {
                    let (from, into) = if (entry.use_count, edge.other) <= (other.use_count, id) {
                        (id, edge.other)
                    } else {
                        (edge.other, id)
                    };
                    let key_of =
                        |n: NodeId| snap.node(n).map(|e| e.key.to_string()).unwrap_or_default();
                    out.batch.op(Op::Merge {
                        from: key_of(from),
                        into: key_of(into),
                    });
                    merging.insert(from);
                    merging.insert(into);
                    out.counts.merged += 1;
                    break;
                }
            }
            if merging.contains(&id) {
                continue;
            }
            // Near-duplicates: the same neighbours and alike words.
            let mine = neighbours(snap, id);
            if let Some(&(link, first)) = mine.iter().next() {
                let have: BTreeSet<NodeId> = snap.out(id, same).iter().map(|e| e.other).collect();
                for edge in snap.inward(first, link).iter().take(CANDIDATES) {
                    let c = edge.other;
                    if c <= id || have.contains(&c) || proposed.get(&c) == Some(&1) {
                        continue;
                    }
                    let Some(other) = snap.node(c) else {
                        continue;
                    };
                    if other.kind != entry.kind || !mergeable(pack, other) {
                        continue;
                    }
                    let overlap = jaccard(&mine, &neighbours(snap, c));
                    if overlap < SAME_NEIGHBOURS || alike(conn, id, c)? < PROPOSE_COSINE {
                        continue;
                    }
                    let mut link = NewLink::new(&key, pack.link_name(same), &other.key, "dream");
                    link.weight = overlap;
                    out.batch.link(link);
                    proposed.insert(c, 1);
                    out.counts.proposed += 1;
                    break;
                }
            }
        }
        if idle >= spec.tiers.demote_after_days {
            for group in snap.out_groups(id) {
                for edge in &group.edges {
                    let weak = edge.weight < opts.prune_below;
                    let other_idle = snap
                        .node(edge.other)
                        .is_some_and(|o| idle_days(o, opts.now) >= spec.tiers.demote_after_days);
                    if weak && other_idle && Some(group.link) != same_as {
                        out.batch.op(Op::Unlink {
                            src: key.clone(),
                            kind: pack.link_name(group.link).to_owned(),
                            dst: snap
                                .node(edge.other)
                                .map(|o| o.key.to_string())
                                .unwrap_or_default(),
                        });
                        out.counts.pruned += 1;
                    }
                }
            }
        }
    }
    if let Some(over) = overflow(&mut out, last, opts.max_ops) {
        out.next = Some(over);
    }
    Ok(out)
}

/// When the last node's writes took the batch past `max`: they are taken
/// back (the next pass starts at that node), or, for a first node that
/// alone overflows, cut to `max` (the rest is found again next pass).
/// Returns where the next pass starts.
fn overflow(
    out: &mut Dreamed,
    last: Option<(NodeId, usize, DreamCounts)>,
    max: usize,
) -> Option<NodeId> {
    let (id, start, counts) = last?;
    if out.batch.ops.len() <= max {
        return None;
    }
    if start == 0 {
        out.batch.ops.truncate(max);
        return Some(id);
    }
    out.batch.ops.truncate(start);
    out.counts = counts;
    Some(id - 1)
}

/// Up to `max` nodes for the model to rate while dreaming (the memory
/// score's second step), after the node id `after`, in id order: of a
/// kind the pack marks rated (never a pointer), never rated before, not archived, trusted,
/// and neither the user's (they matter fully) nor an agent's. Returns
/// them and where the next look starts (`None`: none left).
#[must_use]
pub fn to_rate(
    snap: &Snapshot,
    pack: &Pack,
    after: NodeId,
    max: usize,
) -> (Vec<NodeId>, Option<NodeId>) {
    let mut ids: Vec<NodeId> = snap
        .ids()
        .filter(|id| *id > after)
        .filter(|id| {
            snap.node(*id).is_some_and(|e| {
                !e.rated
                    && !e.archived
                    && !e.untrusted
                    && !matches!(e.authority, Authority::User | Authority::Agent)
                    && pack.kind(e.kind).is_some_and(|k| k.rated && !k.pointer)
            })
        })
        .collect();
    ids.sort_unstable();
    let more = ids.len() > max;
    ids.truncate(max);
    let next = if more { ids.last().copied() } else { None };
    (ids, next)
}
