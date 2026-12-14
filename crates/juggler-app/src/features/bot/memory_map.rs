//! The memory screen's map (0.5.6): Bot's world model around one node, a
//! few steps at a time, never the whole graph. Each step keeps the
//! strongest [`PER_HOP_MAX`] links of each node at most (gyrus's groups
//! are strongest first, so a hub with thousands of links is read no
//! further than that), at most [`HOPS_MAX`] steps and [`NODES_MAX`]
//! nodes; what is left out is counted, so the screen can say "and 9 more"
//! and step out from there.
//!
//! Read from the in-memory index (a consistent snapshot): no SQL per
//! node. Names and words are read for the drawn nodes in one go
//! ([`Namer`]): an entity by its name snapshot, a memory by the sentence
//! the list shows; a link's words and a node's word when it has no name
//! come from the registry (kinds are data).

use std::collections::{BTreeSet, HashMap};

use gyrus::{NodeId, Pack, Snapshot};
use juggler_core::storage::Storage;
use serde::Serialize;

use super::memory_screen::{self, Names};
use crate::features::ai::world::pack::{self, Sort};

/// The most steps out from the focus.
pub const HOPS_MAX: u32 = 3;
/// The most links kept per node per step.
pub const PER_HOP_MAX: u32 = 12;
/// The most nodes one map holds.
pub const NODES_MAX: usize = 60;
/// A detail's "Connected to": one step, the closest six.
pub const DETAIL_NEIGHBOURS: u32 = 6;

/// One node on the map.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMapNodeInfo {
    /// Its key (opening it reads its detail; stepping out from it, the map
    /// around it).
    pub key: String,
    /// Its kind (`session`, `project`, `memory`, `turn_summary`, …).
    pub kind: String,
    /// Its name, read now.
    pub name: String,
    /// Steps from the focus (0: the focus).
    pub hop: u32,
    /// `short`, `mid` or `long`.
    pub tier: String,
    /// One of the list's items (it has a detail of its own).
    pub item: bool,
    /// The upkeep put it away.
    pub away: bool,
    /// Its links not on the map.
    pub more: u32,
}

/// One link on the map.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMapEdgeInfo {
    /// The source's key.
    pub from: String,
    /// The target's key.
    pub to: String,
    /// The link kind.
    pub kind: String,
    /// The link in words, read from source to target ("about", "runs in").
    pub words: String,
}

/// The map around one node.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMemoryMapInfo {
    /// The focus's key (empty: nothing to show).
    pub focus: String,
    /// The nodes, the focus first, then by step.
    pub nodes: Vec<BotMapNodeInfo>,
    /// The links between them.
    pub edges: Vec<BotMapEdgeInfo>,
    /// Links of the map's nodes not drawn, in all (each node's own `more`
    /// summed).
    pub more: u32,
    /// The index is built (false: it is still being built after start;
    /// the list shows everything meanwhile).
    pub ready: bool,
}

/// Reads the names of the nodes a map draws, in one go: an entity by its
/// name snapshot, a memory by its sentence, anything else by its kind's
/// word ("A session").
pub struct Namer<'a> {
    /// The store.
    pub storage: &'a Storage,
    /// Now (a pattern's "since" and "today").
    pub now_ms: i64,
}

impl Namer<'_> {
    /// The names of `keys` that can be said.
    fn names(&self, keys: &[&str]) -> HashMap<String, String> {
        let rows = self.storage.memory_screen().items(keys).unwrap_or_default();
        let mut wanted = BTreeSet::new();
        for row in &rows {
            if pack::kind(&row.kind).is_some_and(|k| k.sort == Sort::Entity) {
                wanted.insert(row.key.clone());
            }
            memory_screen::named_in(&row.props, &mut wanted);
        }
        let names = Names::read(self.storage, &wanted);
        rows.iter()
            .filter_map(|row| {
                let name = match names.chip(&row.key) {
                    Some(chip) => chip.name,
                    None => memory_screen::sentence(self.storage, &names, row, self.now_ms)?,
                };
                Some((row.key.clone(), name))
            })
            .collect()
    }
}

/// A node's word when it can't be named ("A session").
fn kind_name(kind: &str) -> String {
    pack::kind(kind).map_or_else(|| "A memory".to_owned(), |k| k.a_word.to_owned())
}

/// A node of this kind is one of the list's memories (it opens a
/// detail of its own).
fn is_item(kind: &str) -> bool {
    pack::listed_kinds().any(|k| k.name == kind)
}

struct Candidate {
    other: NodeId,
    link: u16,
    outward: bool,
    weight: f32,
}

/// A node's links, strongest first, at most `cap` read from each group;
/// with how many it has in all.
fn links_of(snap: &Snapshot, id: NodeId, cap: usize) -> (Vec<Candidate>, usize) {
    let mut out = Vec::new();
    let mut all = 0;
    for (groups, outward) in [(snap.out_groups(id), true), (snap.in_groups(id), false)] {
        for group in groups {
            all += group.edges.len();
            out.extend(group.edges.iter().take(cap).map(|e| Candidate {
                other: e.other,
                link: group.link,
                outward,
                weight: e.weight,
            }));
        }
    }
    out.sort_by(|a, b| {
        b.weight
            .total_cmp(&a.weight)
            .then_with(|| a.other.cmp(&b.other))
    });
    (out, all)
}

/// The map around `focus`, `hops` steps out (1..=[`HOPS_MAX`]), keeping
/// the strongest `per_hop` links (1..=[`PER_HOP_MAX`]) of each node per
/// step, at most [`NODES_MAX`] nodes. An unknown focus is an empty map.
#[must_use]
pub fn around(
    snap: &Snapshot,
    pack: &Pack,
    namer: &Namer<'_>,
    focus: &str,
    hops: u32,
    per_hop: u32,
) -> BotMemoryMapInfo {
    let mut map = BotMemoryMapInfo {
        ready: true,
        ..BotMemoryMapInfo::default()
    };
    let Some(start) = snap.id_of(focus) else {
        return map;
    };
    let hops = hops.clamp(1, HOPS_MAX);
    let per_hop = usize::try_from(per_hop.clamp(1, PER_HOP_MAX)).unwrap_or(1);
    let mut order: Vec<(NodeId, u32)> = vec![(start, 0)];
    let mut seen = std::collections::HashSet::from([start]);
    let mut edges: Vec<(NodeId, u16, NodeId)> = Vec::new();
    let mut frontier = vec![start];
    for hop in 1..=hops {
        let mut next = Vec::new();
        for &id in &frontier {
            let (links, _) = links_of(snap, id, per_hop * 2);
            let mut kept = 0;
            for c in links {
                let Some(other) = snap.node(c.other) else {
                    continue;
                };
                if other.untrusted {
                    continue;
                }
                let new = !seen.contains(&c.other);
                if new && (kept >= per_hop || order.len() >= NODES_MAX) {
                    continue;
                }
                let edge = if c.outward {
                    (id, c.link, c.other)
                } else {
                    (c.other, c.link, id)
                };
                if !edges.contains(&edge) {
                    edges.push(edge);
                }
                kept += 1;
                if new {
                    seen.insert(c.other);
                    order.push((c.other, hop));
                    next.push(c.other);
                }
            }
        }
        frontier = next;
    }
    let keys: Vec<String> = order
        .iter()
        .filter_map(|(id, _)| snap.node(*id).map(|e| e.key.to_string()))
        .collect();
    let said = namer.names(&keys.iter().map(String::as_str).collect::<Vec<_>>());
    for (id, hop) in order {
        let Some(entry) = snap.node(id) else {
            continue;
        };
        let kind = pack.kind_name(entry.kind).to_owned();
        // Its links in all, less those drawn.
        let drawn = edges
            .iter()
            .filter(|(src, _, dst)| *src == id || *dst == id)
            .count();
        let more = links_of(snap, id, 0).1.saturating_sub(drawn);
        map.nodes.push(BotMapNodeInfo {
            key: entry.key.to_string(),
            name: said
                .get(&entry.key.to_string())
                .cloned()
                .unwrap_or_else(|| kind_name(&kind)),
            item: is_item(&kind),
            hop,
            tier: entry.tier.as_str().to_owned(),
            away: entry.archived,
            more: u32::try_from(more).unwrap_or(u32::MAX),
            kind,
        });
    }
    let key = |id: NodeId| snap.node(id).map(|e| e.key.to_string());
    for (src, link, dst) in edges {
        if let (Some(from), Some(to)) = (key(src), key(dst)) {
            let kind = pack.link_name(link);
            map.edges.push(BotMapEdgeInfo {
                from,
                to,
                kind: kind.to_owned(),
                words: pack::link_words(kind).to_owned(),
            });
        }
    }
    map.more = map.nodes.iter().map(|n| n.more).sum();
    focus.clone_into(&mut map.focus);
    map
}
