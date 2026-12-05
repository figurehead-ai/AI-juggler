//! The memory screen's map (0.5.6): Bot's world model around one node, a
//! few steps at a time, never the whole graph. Each step keeps the
//! strongest [`PER_HOP_MAX`] links of each node at most (gyrus's groups
//! are strongest first, so a hub with thousands of links is read no
//! further than that), at most [`HOPS_MAX`] steps and [`NODES_MAX`]
//! nodes; what is left out is counted, so the screen can say "and 9 more"
//! and step out from there.
//!
//! Read from the in-memory index (a consistent snapshot): no SQL per
//! node. Names are read live ([`crate::features::ai::world::resolve`]):
//! a pointer holds no name of its own.

use gyrus::{NodeId, Pack, Snapshot};
use juggler_core::storage::Storage;
use serde::Serialize;

use crate::features::ai::world::resolve::resolve;
use crate::features::bot::world::World;

/// The most steps out from the focus.
pub const HOPS_MAX: u32 = 3;
/// The most links kept per node per step.
pub const PER_HOP_MAX: u32 = 12;
/// The most nodes one map holds.
pub const NODES_MAX: usize = 60;
/// A detail's "Connected to": one step, the closest six.
pub const DETAIL_NEIGHBOURS: u32 = 6;

/// Nodes' stored labels, by id (what [`around`] asks for the nodes it drew).
pub type Labels<S> = std::collections::HashMap<NodeId, String, S>;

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

/// A link kind in words, from source to target.
#[must_use]
pub fn link_words(kind: &str) -> &'static str {
    match kind {
        "about" => "about",
        "part_of" => "part of",
        "runs_in" => "runs in",
        "profile_of" => "profile of",
        "uses_account" => "uses",
        "member_of" => "in pool",
        "asked_about" => "asked about",
        "derived_from" => "comes from",
        "contradicts" => "contradicts",
        "supersedes" => "replaces",
        "governs" => "applies to",
        "same_as" => "same as",
        "prefers" => "prefers",
        "behaves" => "does",
        "works_on" => "works on",
        _ => "linked to",
    }
}

/// The kinds the list holds (their nodes open a detail).
fn is_item(kind: &str) -> bool {
    juggler_core::storage::memory::screen::ITEM_KINDS.contains(&kind)
}

/// A node's name when what it points at has none to read now.
fn kind_name(kind: &str) -> &'static str {
    match kind {
        "user" => "You",
        "topic" => "A topic of the conversation",
        "conversation" => "The conversation",
        "session" => "A session",
        "project" => "A project",
        "app" => "An App",
        "profile" => "A profile",
        "account" => "An Account",
        "pool" => "A pool",
        "task" => "A task",
        "turn_summary" => "A question",
        "memory" => "A memory",
        _ => "A note",
    }
}

/// Reads names: live records for pointers, the record's words for a
/// memory, the question for a turn, the label for a fact.
pub struct Namer<'a> {
    /// The store.
    pub storage: &'a Storage,
    /// The records, read once for the whole map (None: names by kind).
    pub world: Option<&'a World>,
}

impl Namer<'_> {
    fn name(&self, key: &str, kind: &str, label: Option<&str>) -> String {
        let read = self
            .world
            .and_then(|world| resolve(self.storage, world, key, label))
            .map(|r| r.name);
        read.filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| kind_name(kind).to_owned())
    }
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
pub fn around<S: std::hash::BuildHasher>(
    snap: &Snapshot,
    pack: &Pack,
    namer: &Namer<'_>,
    labels: &dyn Fn(&[NodeId]) -> Labels<S>,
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
    let ids: Vec<NodeId> = order.iter().map(|(id, _)| *id).collect();
    let labels = labels(&ids);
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
            name: namer.name(&entry.key, &kind, labels.get(&id).map(String::as_str)),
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
                words: link_words(kind).to_owned(),
            });
        }
    }
    map.more = map.nodes.iter().map(|n| n.more).sum();
    focus.clone_into(&mut map.focus);
    map
}
