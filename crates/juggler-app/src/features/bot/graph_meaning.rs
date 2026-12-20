//! 0.5.7 whole-prompt search over the world model
//! (`docs/design/bot-north-star.md` §1: "keyword, phrase and whole-prompt
//! search over the world model and memories"): each node's label is
//! embedded once by the engine Bot runs on (Apple's sentence embeddings
//! on this Mac, through its helper; never a download) and kept in the
//! graph's own vector table, so a question's embedding
//! ([`super::meaning::Meaning::vector`]) seeds the walk by meaning beside
//! its words ([`gyrus::ops::seed`], fused by rank).
//!
//! - **Bounded:** at most [`FILL_PER_TURN`] nodes a turn, newest first,
//!   embedded in one call before the run, and only on a turn whose
//!   records changed (0.5.10); the rest in the upkeep.
//!   Two minutes after launch every node due is embedded off any turn
//!   ([`fill_all`], from the first world sync), so a turn rarely embeds.
//! - **Kept by its words:** a vector is stored once and kept while its
//!   record's words stay the same; a renamed record is embedded again
//!   (checked once a launch, the key held in memory).
//! - **What is embedded:** a node is a pointer to its record (ADR-0038
//!   §2: no label), so its record's own words are: an entity's kind and
//!   name ("account Work Max"), a memory's or a noticed habit's text
//!   ([`embedded`]). Never an agent's own words (an untrusted record has
//!   no node), never a turn.
//! - **Forgotten with the node:** forgetting a node drops its vector
//!   (`gyrus::store::forget_in`).
//! - **A floor and a band:** a node seeds by meaning only at
//!   [`NEAR_FLOOR`] or nearer and within [`NEAR_BAND`] of the nearest, so
//!   a question about nothing in the graph ("thx") seeds nothing by
//!   meaning and one name said plainly seeds its own node.
//!
//! Where the engine has no embeddings, nothing is embedded and the words
//! seed alone, as before.

use std::sync::Arc;

use super::model::BotModel;
use crate::state::AppState;

/// The most nodes embedded a turn.
pub const FILL_PER_TURN: usize = 64;

/// The node kinds embedded: the entities, and what the user said or Bot
/// noticed (never a turn's summary or a topic): the registry's
/// `embedded` kinds (Bot memory v2 §4).
#[must_use]
pub fn embedded() -> &'static [&'static str] {
    crate::features::ai::world::pack::embedded_kinds()
}

/// The kinds named with their kind word, so "how many pools" is near a
/// pool ("pool Nightly batch"): the embedded entities; a memory is its
/// own words.
fn entities() -> &'static [&'static str] {
    crate::features::ai::world::pack::embedded_entity_kinds()
}

/// The least cosine (Apple's sentence embeddings) a node's words need to
/// seed by meaning. Set on phrasings written for it, none from the bank
/// (`personas::near_calibration`, the coordinator's ruling, as
/// [`super::seed::MEANS`]): over the five personas' graphs, 60 chit-chat
/// and off-topic phrasings peak at 0.46 ("recommend a good science
/// fiction novel"), so at 0.50 none seeds; a record said by its name
/// seeds in 19 of 25 (the rest, 0.42 to 0.50, its words find).
pub const NEAR_FLOOR: f32 = 0.50;

/// How far below the nearest a node may be and still seed by meaning:
/// a record's own pool and session seed together ("house-budget", 0.70
/// and 0.69), a look-alike a step away doesn't (3 extra nodes over the
/// 25 named phrasings, against 20 with no band).
pub const NEAR_BAND: f32 = 0.06;

/// Embeds up to `most` nodes with `model` and stores their vectors:
/// first the nodes with no vector yet (their records' words,
/// [`embedded`]), then the records whose words changed since their vector
/// was made (a renamed session; checked once a launch, then on each
/// change, by their words' hash). Returns how many were stored (0 when the engine
/// has no embeddings, the graph isn't installed or nothing is due).
pub fn fill(state: &Arc<AppState>, model: &dyn BotModel, most: usize) -> usize {
    if most == 0 || state.world.graph().is_none() {
        return 0;
    }
    let Ok(world) = super::world::gather(state) else {
        return 0;
    };
    fill_in(state, model, &world, most)
}

/// [`fill`] against records already read (`world`): a turn's own read,
/// or the upkeep pass's one (0.5.10, AJ-E3886: never a second gather).
pub fn fill_in(
    state: &Arc<AppState>,
    model: &dyn BotModel,
    world: &super::world::World,
    most: usize,
) -> usize {
    if most == 0 || state.world.graph().is_none() {
        return 0;
    }
    let skip = state.world.unembeddable();
    let keyed = state.world.embedded_as();
    let mut due: Vec<(gyrus::NodeId, String, u64)> = Vec::new();
    let mut unnamed = Vec::new();
    {
        let Ok(storage) = state.storage.lock() else {
            return 0;
        };
        let reader = storage.world();
        let missing = reader
            .by_vector(embedded(), most, &skip, gyrus::store::Vectored::Missing)
            .unwrap_or_default();
        let room = most.saturating_sub(missing.len());
        // A memory's words never change (an edit is a new record); a
        // record's name does.
        let changed = if room == 0 {
            Vec::new()
        } else {
            reader
                .by_vector(
                    entities(),
                    usize::MAX,
                    &skip,
                    gyrus::store::Vectored::Stored,
                )
                .unwrap_or_default()
        };
        for (id, key) in missing {
            match words_of(&storage, world, &key) {
                Some(text) => {
                    let at = words_key(&text);
                    due.push((id, text, at));
                }
                None => unnamed.push(id),
            }
        }
        for (id, key) in changed {
            if due.len() >= most {
                break;
            }
            if let Some(text) = words_of(&storage, world, &key) {
                let at = words_key(&text);
                if keyed.get(&id) != Some(&at) {
                    due.push((id, text, at));
                }
            }
        }
    }
    let mut none = unnamed;
    let mut vectors = Vec::new();
    let mut marked = Vec::new();
    if !due.is_empty() {
        let texts: Vec<String> = due.iter().map(|(_, text, _)| text.clone()).collect();
        let Ok(embedded) = model.embed(&texts, "en") else {
            return 0;
        };
        if embedded.len() != texts.len() {
            return 0;
        }
        for ((id, _, at), embedding) in due.into_iter().zip(embedded) {
            if embedding.sentence.is_empty() {
                none.push(id);
            } else {
                vectors.push((id, embedding.sentence));
                marked.push((id, at));
            }
        }
    }
    state.world.not_embeddable(none);
    let Ok(storage) = state.storage.lock() else {
        return 0;
    };
    let stored = storage.memory().put_world_vectors(&vectors).unwrap_or(0);
    drop(storage);
    state.world.mark_embedded(marked);
    stored
}

/// `text`'s English sentence embedding on `model`, as the graph's nodes
/// are embedded ([`fill`]), so a lookup's words meet them by meaning;
/// `None` when the engine gives none.
#[must_use]
pub fn sentence(model: &dyn BotModel, text: &str) -> Option<Vec<f32>> {
    model
        .embed(&[text.to_owned()], "en")
        .ok()?
        .into_iter()
        .next()
        .map(|embedding| embedding.sentence)
        .filter(|vector| !vector.is_empty())
}

/// The key a vector is kept by: its words' hash (in memory only, so the
/// hasher's fixed keys are enough).
fn words_key(text: &str) -> u64 {
    use std::hash::{Hash as _, Hasher as _};
    let mut hasher = std::hash::DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

/// Every node due embedded, a batch at a time, up to `batches` batches of
/// [`FILL_PER_TURN`] (the first sync after launch and the upkeep, off any
/// turn), against one read of the records (`world`).
pub fn fill_all(
    state: &Arc<AppState>,
    model: &dyn BotModel,
    world: &super::world::World,
    batches: usize,
) -> usize {
    let mut stored = 0;
    for _ in 0..batches {
        let now = fill_in(state, model, world, FILL_PER_TURN);
        if now == 0 {
            break;
        }
        stored += now;
    }
    stored
}

/// The words a node `key` is embedded by: its record's, as the world
/// model resolves it (`None` for a record gone or never named).
pub(crate) fn words_of(
    storage: &juggler_core::storage::Storage,
    world: &super::world::World,
    key: &str,
) -> Option<String> {
    let resolved = crate::features::ai::world::resolve::resolve(storage, world, key, None)?;
    let kind = key.split_once(':').map_or("", |(kind, _)| kind);
    let name = resolved.name.trim();
    // 0.5.7 (the near calibration: "what is 12 times 19" came nearest to
    // sessions named "… · started yesterday 5:38 PM"): a session's or a
    // pool's label carries detail after " · " (its start, "all
    // sessions"), never its name; an account's " · " is its real name
    // ("Alder · Claude").
    let name = if matches!(kind, "session" | "pool") {
        name.split(" \u{b7} ").next().unwrap_or(name).trim()
    } else {
        name
    };
    if name.is_empty() {
        return None;
    }
    Some(if entities().contains(&kind) {
        format!("{kind} {name}")
    } else {
        name.to_owned()
    })
}
