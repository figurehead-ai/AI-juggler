//! The registry's UI-facing part (Bot memory v2 §10a: "one registry,
//! shipped to the UI through ts-rs"): each kind's words, family and sort,
//! the sorts' words, and the event, predicate, quality and form names.
//!
//! The types are ts-rs exports; the data itself is written as
//! `ui/src/types/generated/memoryRegistry.ts` by this module's test (as
//! `commands.ts` is, AJ-E2019), so the UI reads the same rows with no
//! call, and `scripts/ts_types_fresh.sh` fails when it isn't committed.
//! `scripts/check_kinds_as_data.py` reads the registered names from it.

use serde::Serialize;

use super::types::{Bucket, Family, Sort};
use super::{events, forms, kinds, predicates, qualities};

/// A node kind as the UI says it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct RegistryKindInfo {
    /// Its name (the node kind).
    pub name: String,
    /// Its sort.
    pub sort: Sort,
    /// The word for one ("Session").
    pub word: String,
    /// The word for many ("sessions").
    pub plural: String,
    /// One, as a sentence starts ("A session").
    pub a_word: String,
    /// Its colour group on the map.
    pub family: Family,
}

/// A sort and the word its rows say.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct RegistrySortInfo {
    /// The sort.
    pub sort: Sort,
    /// Its word ("Pattern", "You said").
    pub word: String,
    /// Its memories are the memory screen's rows (§9).
    pub listed: bool,
}

/// An event kind as the UI needs it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct RegistryEventInfo {
    /// Its name.
    pub name: String,
    /// The entity kind its subject is.
    pub subject_kind: String,
    /// The span one node covers.
    pub bucket: Bucket,
}

/// Any other named row (a predicate, a quality dimension, a Note,
/// Commitment or Procedure kind), with its sort.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct RegistryNameInfo {
    /// Its name.
    pub name: String,
    /// Its sort.
    pub sort: Sort,
}

/// The registry as the UI reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct MemoryRegistryInfo {
    /// The sorts, in the screen's order.
    pub sorts: Vec<RegistrySortInfo>,
    /// The word a reflection's row says.
    pub reflection_word: String,
    /// The screen's code for a reflection (its sort filter).
    pub reflection: String,
    /// The node kinds.
    pub kinds: Vec<RegistryKindInfo>,
    /// The event kinds.
    pub events: Vec<RegistryEventInfo>,
    /// The predicates.
    pub predicates: Vec<RegistryNameInfo>,
    /// The quality dimensions.
    pub qualities: Vec<RegistryNameInfo>,
    /// The Note, Commitment and Procedure kinds.
    pub forms: Vec<RegistryNameInfo>,
}

/// The registry's UI-facing part.
#[must_use]
pub fn registry_info() -> MemoryRegistryInfo {
    let named = |name: &str, sort: Sort| RegistryNameInfo {
        name: name.to_owned(),
        sort,
    };
    MemoryRegistryInfo {
        sorts: Sort::ALL
            .iter()
            .map(|s| RegistrySortInfo {
                sort: *s,
                word: s.word().to_owned(),
                listed: s.listed(),
            })
            .collect(),
        reflection_word: super::types::REFLECTION_WORD.to_owned(),
        reflection: super::types::REFLECTION.to_owned(),
        kinds: kinds()
            .iter()
            .map(|k| RegistryKindInfo {
                name: k.name.to_owned(),
                sort: k.sort,
                word: k.word.to_owned(),
                plural: k.plural.to_owned(),
                a_word: k.a_word.to_owned(),
                family: k.family,
            })
            .collect(),
        events: events()
            .iter()
            .map(|e| RegistryEventInfo {
                name: e.name.to_owned(),
                subject_kind: e
                    .roles
                    .iter()
                    .find(|r| r.name == e.subject_role)
                    .map_or_else(String::new, |r| r.kind.to_owned()),
                bucket: e.bucket,
            })
            .collect(),
        predicates: predicates()
            .iter()
            .map(|p| named(p.name, Sort::State))
            .collect(),
        qualities: qualities()
            .iter()
            .map(|q| named(q.name, Sort::Quality))
            .collect(),
        forms: forms().iter().map(|f| named(f.name, f.sort)).collect(),
    }
}

/// `memoryRegistry.ts`'s text.
///
/// # Errors
///
/// Serialising failed (it can't: plain strings and enums).
pub fn registry_ts() -> serde_json::Result<String> {
    let json = serde_json::to_string_pretty(&registry_info())?;
    Ok(format!(
        "// Generated from Bot memory's registry (crates/juggler-app/src/features/ai/world/)\n\
         // (docs/design/bot-memory-v2.md §4). Do not edit: `cargo test -p juggler-app --lib memory_registry_ts` writes it.\n\n\
         import type {{ MemoryRegistryInfo }} from \"./MemoryRegistryInfo\";\n\n\
         /** Every kind Bot's memory knows, with its words, family and sort. */\n\
         export const MEMORY_REGISTRY: MemoryRegistryInfo = {json};\n"
    ))
}

#[cfg(test)]
mod tests {
    /// Writes `memoryRegistry.ts` (like ts-rs's `export_bindings` tests);
    /// `scripts/ts_types_fresh.sh` fails when it isn't committed.
    #[test]
    fn memory_registry_ts_is_written() {
        let text = super::registry_ts().unwrap();
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../ui/src/types/generated/memoryRegistry.ts");
        if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
            std::fs::write(&path, text).unwrap();
        }
    }
}
