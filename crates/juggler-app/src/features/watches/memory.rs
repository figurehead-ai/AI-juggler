//! A watch as Bot's memory (Bot memory v2 §3, §10a, 0.5.10): a
//! **Commitment** of the user's, the registry's `watch` form ("You asked
//! to be told: when a session finishes. Until it ends."), written through
//! the write path with the user's authority whenever the user saves,
//! edits, pauses, resumes, removes or restores it ([`sync`]), and closed
//! when it ends ([`ended`]). Its words are the watch's echo with every
//! target by its kind (as the store keeps them: a target's name is read
//! live, never kept), its trigger the conditions' codes.
//!
//! A watch that isn't asked for now (removed, paused, ended) has no
//! current Commitment; one asked for again is current again.

use std::sync::Arc;

use juggler_core::storage::Storage;

use super::conditions::Registry;
use super::echo::{self, LocalClock, Unnamed};
use super::model::{Watch, WatchId};
use super::store::{self, Stored, WatchStore};
use super::words::{self, Lang};
use crate::features::ai::world::pack::Sort;
use crate::features::ai::world::stated::{self, Saved};
use crate::state::AppState;

/// The module whose settings these are (the evidence's first part).
const MODULE: &str = "watches";
/// The registry's form a watch is.
const FORM: &str = "watch";
/// What a watch does when it hears its condition.
const ACTION: &str = "tell you";

/// A watch's words, trigger and action, as its Commitment says them.
#[must_use]
pub fn fields(registry: &Registry, watch: &Watch, now_ms: i64) -> (String, String, String) {
    let said = echo::echo(
        registry,
        watch,
        &Unnamed,
        Lang::En,
        LocalClock {
            now_ms,
            offset_hours: 0,
        },
    );
    // "Tell you when …": the form's sentence already says who is told.
    let head = words::frame(Lang::En).head;
    let text = head
        .strip_suffix("when ")
        .and_then(|lead| said.strip_prefix(lead))
        .unwrap_or(&said)
        .trim()
        .to_owned();
    let trigger = watch
        .conditions
        .iter()
        .map(|c| c.code.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    (text, trigger, ACTION.to_owned())
}

fn saved(record: &str, version: i64, at_ms: i64) -> Saved<'_> {
    Saved {
        module: MODULE,
        record,
        version,
        at_ms,
    }
}

/// Writes `stored`'s Commitment as the user asks for it now: current while
/// the watch is asked for (`ended`: the engine ended it), closed when it
/// was removed, paused or ended.
pub fn sync(
    state: &Arc<AppState>,
    storage: &Storage,
    registry: &Registry,
    stored: &Stored,
    ended: bool,
    now_ms: i64,
) {
    let record = store::subject_key(&stored.watch.id);
    let saved = saved(&record, stored.version, now_ms);
    if stored.removed || stored.watch.paused || ended {
        stated::unsay(state, storage, Sort::Commitment, &saved);
        return;
    }
    let (text, trigger, action) = fields(registry, &stored.watch, now_ms);
    let candidate = stated::form(
        FORM,
        &[("text", &text), ("trigger", &trigger), ("action", &action)],
        &saved,
    );
    stated::say(state, storage, &candidate, &saved);
}

/// The engine ended watch `id` at `at_ms`: its Commitment is closed.
pub fn ended(state: &Arc<AppState>, storage: &Storage, id: &WatchId, at_ms: i64) {
    let record = store::subject_key(id);
    stated::unsay(state, storage, Sort::Commitment, &saved(&record, 0, at_ms));
}

/// Every watch the user asks for now, written as its Commitment (the
/// one-time pass over the watches kept before 0.5.10); how many.
pub fn all(state: &Arc<AppState>, storage: &Storage) -> usize {
    let registry = Registry::shipped();
    let store = WatchStore::new(storage, &registry);
    let Ok(active) = store.active() else {
        return 0;
    };
    let mut n = 0;
    for stored in active.iter().filter(|s| !s.watch.paused) {
        sync(state, storage, &registry, stored, false, stored.updated_ms);
        n += 1;
    }
    n
}
