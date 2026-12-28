//! AI Juggler's kind pack (ADR-0038 §2), grown into Bot memory's
//! **registry** (`docs/design/bot-memory-v2.md` §3–§4; the contract the
//! other workstreams code against: `docs/design/bot-memory-v2-registry-api.md`).
//! gyrus is generic; this is what makes it Bot's map of the user's work.
//!
//! **Kinds are data.** The eight sorts are fixed in code ([`Sort`]); every
//! kind is a row: node kinds and link kinds ([`kinds`], [`links`]), event
//! kinds ([`events`]), predicates ([`predicates`]), quality dimensions
//! ([`qualities`]), and Note, Commitment and Procedure kinds ([`forms`]).
//! Code reads a kind's rules here ([`kind`],
//! [`event`], [`sort_of`] …) and keys every node with [`entity_key_in`]
//! and its siblings, never with a `match` over kind names of its own
//! (`scripts/check_kinds_as_data.py` keeps it that way).
//!
//! **Entity nodes are pointers.** A `session`, `app`, `profile`,
//! `project`, `account`, `pool` or `task` node holds the entity's id (its
//! key) and its links, never its state: what it is doing, its name and its
//! usage are read live at assembly from the owning module
//! ([`super::resolve`]). A `memory` node points at an ADR-0037 record by
//! its random subject id; a `turn_summary` at a Chat turn; a `topic` at a
//! Chat topic. None of them holds words: only `fact`, `rule` and
//! `question` nodes carry a label of their own.
//!
//! **The memory score's rules per kind** (0.5.7, ADR-0038, 2026-12-07 amendment):
//! how much a node of each kind matters until the model judges it, from
//! the design's table: the user 1; what the user prefers, rules and
//! Accounts (money and limits) 0.6; projects and tasks (the user's work)
//! 0.5; memories, facts and behaviour 0.4; apps, profiles, sessions,
//! pools, topics and questions 0.3 (the default); a turn's summary 0.2.
//! Rated by the model while dreaming: preferences, behaviour, patterns,
//! memories, facts and rules (what has words to judge).
//!
//! **Reasoning questions** (v2, D-186; 0.5.10, AJ-E3886): one or more per
//! kind, a template whose `{name}` is the node's own name, filled in at
//! assembly ([`super::assemble`]) and sent to every engine: "What state
//! is “blog-rss” in now, by its record?". No step words ("read its live
//! state"): the model said them back; no options either (run 8 took
//! "stuck" from a list of states).

mod events;
mod facts;
mod kinds;
mod lookup;
mod types;
mod ui;

#[cfg(test)]
mod tests;

use gyrus::{Fold, KindSpec, LinkSpec, Pack};

pub use kinds::{MEMORY_WORDS_DE, MEMORY_WORDS_EN};
pub use lookup::{
    AliasMap, Aliases, NoAliases, about_you, alias_kind, alias_kinds, bucket_key,
    embedded_entity_kinds, embedded_kinds, entity, entity_key, entity_key_in, entity_kinds,
    entity_of_row, event, event_for_notice, event_key, event_key_split, events, form, form_key,
    forms, is_entity, kind, kind_of_key, kinds, link_words, links, listed_kinds, names,
    pattern_key, pattern_key_split, pattern_sentence, placeholders, predicate, predicates,
    qualities, quality, record_links, record_sort, records, rekey, render, sort_of, state_key,
    times_words, valence,
};
pub use types::{
    ASKED, ActForms, AliasKind, Bucket, Cardinality, EventKind, Family, Field, FormKind, KEEP,
    LinkKind, NodeKind, Object, Predicate, QualityDim, REFLECTION, REFLECTION_WORD, RecordKind,
    Role, Said, Scale, Sort, Source, Walk,
};
pub use ui::{
    MemoryRegistryInfo, RegistryEventInfo, RegistryKindInfo, RegistryNameInfo, RegistrySortInfo,
    registry_info, registry_ts,
};

/// A node kind's row as gyrus takes it.
fn spec(row: &NodeKind) -> KindSpec {
    let mut spec = KindSpec::new(row.name)
        .half_life(row.half_life)
        .importance(row.importance)
        .tiers(row.tiers);
    if row.rated {
        spec = spec.rated();
    }
    if row.mergeable {
        spec = spec.mergeable();
    }
    // Bot memory v2 §7.6: an entity is a pointer: no outcome, no score of
    // its own; what happened to it is an Event or Pattern linked to it.
    if row.sort == Sort::Entity {
        spec = spec.pointer();
    }
    if !row.searchable {
        spec = spec.not_searchable();
    }
    for walk in row.walk {
        spec = spec.walk(walk.rule());
    }
    for (link, n) in row.max_links {
        spec = spec.max_links(link, *n);
    }
    for question in row.questions {
        spec = spec.question(question);
    }
    spec
}

/// The pack gyrus runs on, built from the registry's node and link kinds.
///
/// # Errors
///
/// A pack that doesn't hold together (a test builds it, so a build that
/// ships has one that does).
pub fn pack() -> gyrus::Result<Pack> {
    let mut builder = Pack::builder();
    for row in kinds() {
        builder = builder.kind(spec(row));
    }
    for link in links() {
        builder = builder.link(LinkSpec::new(link.name, link.from, link.to));
    }
    // 0.5.10 (AJ-E3886, Bot memory v2 §13.7): no `governs` link: nothing
    // writes one, and no Procedure uses it.
    builder
        .same_as("same_as")
        .fold(Fold {
            child: "turn_summary".into(),
            link: "part_of".into(),
            parent: "topic".into(),
            after_days: 14.0,
        })
        .build()
}
