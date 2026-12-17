//! What links the world model to AI Juggler's records (ADR-0038 §2):
//!
//! - **A memory record** (ADR-0037) is a `memory` node named by its
//!   subject's random id, linked `about` the entities it names; a
//!   preference's alias (the user's own name for a session) is the memory
//!   node's alias, so it is found by exactly those words and forgotten
//!   with it. Nothing moves: the record stays where it is.
//! - **The entities** (sessions, Apps, projects, pools, tasks, Accounts)
//!   are pointer nodes linked as the records relate them (the registry's
//!   predicates, `from_records`): a session `part_of` its project, `runs_in`
//!   its App, `uses_account` the Account its folder signs in to,
//!   `member_of` its pools and `works_on` the tasks it worked; a task
//!   `part_of` its pool and project, a pool `part_of` its project. A
//!   relation the records no longer hold is unlinked (a task moved between
//!   pools keeps one `part_of`). Each node's label is its name snapshot,
//!   in the keyword index ([`super::sync`]; 0.5.10, AJ-E3886).
//! - **A memory node's label** is its record's words (trusted records
//!   only: an agent's never get a node), in the keyword index too, so
//!   phrase search over the graph reaches what the user said.
//! - **A Chat turn** is a `turn_summary` node `part_of` its `topic`,
//!   `asked_about` the records its answer rested on.
//!
//! The one-time pass ([`link_existing`]) links the records written before
//! this version, in bounded batches; later records are linked as they are
//! written (Bot's remember flow, [`record_batch`]).

use std::collections::BTreeSet;

use gyrus::{Authority as GAuthority, Batch, Label, NewLink, NewNode, Tier as GTier};
use juggler_core::storage::Storage;
use juggler_core::storage::memory::world::{
    self as stored, memory_key, observed_key, topic_key, turn_key,
};
use juggler_core::storage::memory::{Authority, EntityKind, EntityRef, Kind, Record, Tier};

use crate::features::bot::dto::BotRowKind;
use crate::features::bot::world::World;

/// The setting that says the one-time pass is done (v2, 0.5.10: once more,
/// so every memory node gets its record's words as its label).
pub const LINKED_SETTING: &str = "world.linked_v2";
/// The most records one batch of the one-time pass links (one short hold).
pub const LINK_BATCH: u32 = 100;

/// An entity's node key (`key_of`).
#[must_use]
pub fn entity_key(kind: EntityKind, id: &str) -> String {
    key_of(kind.as_str(), id)
}

/// Entity `kind` `id`'s node key through the registry's one key function
/// ([`super::pack::entity_key`]); an empty id (which names nothing) keeps
/// the stored encoding it always had.
fn key_of(kind: &str, id: &str) -> String {
    super::pack::entity_key(kind, id).unwrap_or_else(|| stored::entity_key(kind, id))
}

/// A pointer node (no label, no state) for entity `kind` `id`, keyed by
/// [`key_of`]; a hashed key's node keeps the real id in its props.
/// (Where an embedding would go, `vector` stays `None`: no on-device
/// embedder yet, ADR-0038 §3.)
pub(super) fn pointer(kind: &str, id: &str, now: i64) -> NewNode {
    NewNode {
        tier: GTier::Long,
        props: stored::entity_props(kind, id),
        ..NewNode::new(kind, &key_of(kind, id), Label::none(), now)
    }
}

/// The most characters of a label (gyrus's bound).
const LABEL_CHARS: usize = gyrus::types::LABEL_MAX;

/// `text` cut to a label's bound, on one line.
pub(super) fn label_of(text: &str) -> String {
    let one: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    one.chars().take(LABEL_CHARS).collect()
}

const fn tier_of(tier: Tier) -> GTier {
    match tier {
        Tier::Short => GTier::Short,
        Tier::Mid => GTier::Mid,
        Tier::Long => GTier::Long,
    }
}

/// What a memory record's node is made from.
#[derive(Clone, Copy, Debug)]
pub struct MemoryFacts<'a> {
    /// The subject's random id (the node's key).
    pub subject_id: &'a str,
    /// Its kind.
    pub kind: Kind,
    /// Its tier.
    pub tier: Tier,
    /// Its priority, 0..=3.
    pub priority: i64,
    /// Whose words.
    pub authority: Authority,
    /// It holds agent words.
    pub untrusted: bool,
    /// When it was said.
    pub as_of_ms: i64,
    /// The user's own name for an entity (an alias preference's label).
    pub alias: Option<&'a str>,
    /// Its words (0.5.10: the node's label, in the keyword index).
    pub text: &'a str,
    /// The entities it names.
    pub entities: &'a [EntityRef],
}

/// The record's node and its links, or `None` for a record the world
/// model never holds: one with agent words (untrusted rows are never
/// recalled, ADR-0037 §1.2), or a kind that isn't the user's or the app's
/// memory (a digest).
#[must_use]
pub fn record_batch(facts: &MemoryFacts<'_>) -> Option<Batch> {
    let MemoryFacts {
        subject_id,
        kind,
        tier,
        priority,
        authority,
        untrusted,
        as_of_ms,
        alias,
        text,
        entities,
    } = *facts;
    if untrusted || matches!(kind, Kind::Digest) {
        return None;
    }
    let authority = match authority {
        Authority::User => GAuthority::User,
        Authority::App => GAuthority::App,
        Authority::Model => GAuthority::Model,
        Authority::Agent | Authority::Bot => return None,
    };
    let key = memory_key(subject_id);
    // 0.5.10 (AJ-E3886, Bot memory v2 §13.8): the record's words are the
    // node's label, in the keyword index, so the north star's phrase
    // search reaches what the user said (a trusted record only: above).
    let label = if super::ablation::on(super::ablation::Piece::Index) {
        Label::Trusted(label_of(text))
    } else {
        Label::none()
    };
    let mut batch = Batch::new();
    batch.node(NewNode {
        tier: tier_of(tier),
        priority: u8::try_from(priority.clamp(0, 3)).unwrap_or(1),
        authority,
        aliases: alias.map(|a| vec![a.to_owned()]).unwrap_or_default(),
        props: serde_json::json!({ "record": kind.as_str() }),
        ..NewNode::new("memory", &key, label, as_of_ms)
    });
    let mut seen = BTreeSet::new();
    for entity in entities {
        let node = entity_key(entity.kind, &entity.id);
        if !seen.insert(node.clone()) {
            continue;
        }
        batch
            .node(pointer(entity.kind.as_str(), &entity.id, as_of_ms))
            .link(NewLink::new(&key, "about", &node, "record"));
    }
    Some(batch)
}

/// [`record_batch`] for a stored record and its entities.
#[must_use]
pub fn stored_batch(record: &Record, entities: &[EntityRef]) -> Option<Batch> {
    let alias = (record.kind == Kind::Preference && record.subject_key.starts_with("alias:"))
        .then_some(record.text.as_str());
    record_batch(&MemoryFacts {
        subject_id: &record.subject_id,
        kind: record.kind,
        tier: record.tier,
        priority: record.priority.as_i64(),
        authority: record.authority,
        untrusted: record.untrusted,
        as_of_ms: record.as_of_ms,
        alias,
        text: &record.text,
        entities,
    })
}

/// 0.5.10 (AJ-E3886): the records' names and relations as one number, so
/// a turn tells at once whether the sync has anything to write
/// ([`super::maintain::sync_if_changed`]); a state, a time or a reading
/// changing (what is read live) never moves it.
#[must_use]
pub fn fingerprint(world: &World) -> u64 {
    use std::hash::{Hash as _, Hasher as _};
    let mut hasher = std::hash::DefaultHasher::new();
    for project in &world.projects {
        (&project.id, &project.name).hash(&mut hasher);
    }
    for row in world
        .pools
        .iter()
        .chain(&world.sessions)
        .chain(&world.tasks)
        .chain(&world.accounts)
    {
        (
            row.kind.wire(),
            &row.id,
            &row.title,
            row.name_hidden,
            &row.project_id,
            &row.app_id,
            &row.pool_id,
            &row.folders,
            &row.folder_names,
        )
            .hash(&mut hasher);
    }
    hasher.finish()
}

/// The keys a turn checks are still in the index before it trusts the
/// fingerprint: every Account and project, and the 20 newest sessions.
pub fn spot_keys(world: &World) -> impl Iterator<Item = String> + '_ {
    world
        .projects
        .iter()
        .map(|p| key_of("project", &p.id))
        .chain(
            world
                .accounts
                .iter()
                .chain(world.sessions.iter().take(20))
                .filter_map(|row| {
                    let kind = super::pack::entity_of_row(row.kind.wire())?;
                    Some(key_of(kind.name, &row.id))
                }),
        )
}

/// A confidence of 0..=1 as gyrus keeps it.
#[expect(
    clippy::cast_possible_truncation,
    reason = "clamped to 0..=1 first: f32 holds it"
)]
fn unit(x: f64) -> f32 {
    x.clamp(0.0, 1.0) as f32
}

/// The `user` node's key: the one user of this Mac's AI Juggler.
pub const USER_KEY: &str = "user:me";

/// ADR-0042 §7.2 (0.5.7): what an `observed` record says, as world nodes
/// beside its `memory` node: a `behaviour` node (the aggregate: score,
/// counts, days), `behaves` from the user and `about` its project; a
/// `preference` node (its stance) `prefers` from the user and `about` its
/// project, or for the timing rule a `rule` node `prefers` from the user;
/// each `derived_from` the record's `memory` node, so forgetting the
/// record forgets them in the same transaction. Ids, codes and numbers
/// only (no label: they resolve to the record's words, read now). `None`
/// for any other record.
#[must_use]
pub fn observed_batch(record: &Record) -> Option<Batch> {
    use crate::features::learning::derive::{Derived, Stance};
    if record.kind != Kind::Observed {
        return None;
    }
    let derived: Derived = serde_json::from_value(record.payload.clone()).ok()?;
    let memory = memory_key(&record.subject_id);
    let at = record.as_of_ms;
    let tier = tier_of(record.tier);
    let learned = |kind: &str, props: serde_json::Value| NewNode {
        tier,
        authority: GAuthority::App,
        confidence: unit(derived.confidence),
        props,
        ..NewNode::new(
            kind,
            &observed_key(kind, &record.subject_id),
            Label::none(),
            at,
        )
    };
    let stance = serde_json::to_value(derived.stance).ok()?;
    let behaviour = observed_key("behaviour", &record.subject_id);
    let stated = if derived.stance == Stance::Rule {
        "rule"
    } else {
        "preference"
    };
    let preference = observed_key(stated, &record.subject_id);
    let mut batch = Batch::new();
    batch
        .node(NewNode {
            tier: GTier::Long,
            authority: GAuthority::App,
            ..NewNode::new("user", USER_KEY, Label::none(), at)
        })
        .node(learned(
            "behaviour",
            serde_json::json!({
                "of": "observed",
                "score": derived.score,
                "counts": derived.counts,
                "days": derived.days,
                "first": derived.first_ms,
                "last": derived.last_ms,
            }),
        ))
        .node(learned(
            stated,
            serde_json::json!({ "of": "observed", "stance": stance, "part": derived.part }),
        ))
        .link(NewLink::new(USER_KEY, "behaves", &behaviour, "observed"))
        .link(NewLink::new(USER_KEY, "prefers", &preference, "observed"))
        .link(NewLink::new(
            &behaviour,
            "derived_from",
            &memory,
            "observed",
        ))
        .link(NewLink::new(
            &preference,
            "derived_from",
            &memory,
            "observed",
        ));
    if derived.subject_kind == "project" {
        let project = key_of("project", &derived.subject_id);
        batch
            .node(pointer("project", &derived.subject_id, at))
            .link(NewLink::new(&behaviour, "about", &project, "observed"))
            .link(NewLink::new(&preference, "about", &project, "observed"));
    }
    Some(batch)
}

/// The entities an `observed` record is about, for its `memory` node's
/// `about` link: its project.
#[must_use]
pub fn observed_entities(record: &Record) -> Vec<EntityRef> {
    let Ok(derived) = serde_json::from_value::<crate::features::learning::derive::Derived>(
        record.payload.clone(),
    ) else {
        return Vec::new();
    };
    if derived.subject_kind == "project" {
        vec![EntityRef {
            kind: EntityKind::Project,
            id: derived.subject_id,
        }]
    } else {
        Vec::new()
    }
}

/// A Chat turn's nodes: the turn, its topic, and what it was about (the
/// records its answer rested on, by kind and id).
#[must_use]
pub fn turn_batch(
    turn_id: &str,
    topic_id: &str,
    about: &[(BotRowKind, String)],
    now: i64,
) -> Batch {
    let mut batch = Batch::new();
    let turn = turn_key(turn_id);
    let topic = topic_key(topic_id);
    batch
        .node(NewNode {
            tier: GTier::Long,
            ..NewNode::new("topic", &topic, Label::none(), now)
        })
        .node(NewNode::new("turn_summary", &turn, Label::none(), now))
        .link(NewLink::new(&turn, "part_of", &topic, "turn"));
    let mut seen = BTreeSet::new();
    for (row, id) in about.iter().take(8) {
        // The registry's kinds an answer's citation links (0.5.5 J22: an
        // App or a project too). A memory's own node is the user's
        // (written with its record); a turn never writes it, and its link
        // waits for the upkeep; a pool an agent's tool read is linked
        // later.
        let Some(kind) = super::pack::entity_of_row(row.wire())
            .filter(|k| k.cited_by_turns)
            .map(|k| k.name)
        else {
            continue;
        };
        let key = key_of(kind, id);
        if seen.insert(key.clone()) {
            batch.node(pointer(kind, id, now)).link(NewLink::new(
                &turn,
                "asked_about",
                &key,
                "turn",
            ));
        }
    }
    batch
}

/// The current records the one-time pass links: trusted only, at most
/// `limit` after the cursor, with their entities.
fn unlinked(storage: &Storage, after: i64, limit: u32) -> Vec<(i64, Record, Vec<EntityRef>)> {
    let store = storage.memory();
    store
        .current_page(after, limit)
        .unwrap_or_default()
        .into_iter()
        .map(|(seq, record)| {
            let entities = store.entities(&record.id).unwrap_or_default();
            (seq, record, entities)
        })
        .collect()
}

/// One batch of the one-time pass: the records after `after` linked as
/// `memory` nodes. Returns the next cursor, `None` when every record is
/// linked (the pass is then marked done).
pub fn link_existing(
    storage: &Storage,
    graph: &gyrus::Graph,
    writer: &juggler_core::storage::memory::KindWriter,
    after: i64,
    now: i64,
) -> Option<i64> {
    let rows = unlinked(storage, after, LINK_BATCH);
    let mut batch = Batch::new();
    let mut last = after;
    for (seq, record, entities) in &rows {
        last = *seq;
        if let Some(part) = stored_batch(record, entities) {
            batch.ops.extend(part.ops);
        }
    }
    if !batch.is_empty() {
        // Bot memory v2 §5: an old record's Account by its folder lands on
        // the Account.
        let batch = super::identity::canonical_for(storage, &batch).unwrap_or(batch);
        let _ = storage.memory().write_world(
            writer,
            &crate::features::ai::memory::RedactionSecrets,
            graph,
            &batch,
            now,
        );
    }
    if rows.len() < usize::try_from(LINK_BATCH).unwrap_or(usize::MAX) {
        let _ = storage.app_settings().set(LINKED_SETTING, "1");
        return None;
    }
    Some(last)
}
