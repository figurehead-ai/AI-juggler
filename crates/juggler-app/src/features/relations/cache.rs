//! AJ-E3102: the relation counts as one of D-58's local caches: named in
//! Settings › Advanced › Local cache with its size, emptied by Clear
//! cache and by turning the cache off (nothing is kept while it's off),
//! and trimmed whole like any entry when the budget asks. It lives in
//! memory, so it writes no file and survives no restart; the next read
//! builds it again from the records.

use std::sync::Arc;

use crate::features::cache::memory::InMemory;
use crate::features::cache::{About, LocalCache, Trim};
use crate::state::AppState;

/// Its key.
pub const ID: &str = "relation-counts";

/// The cache to register.
#[must_use]
pub fn local_cache(state: &Arc<AppState>) -> Arc<dyn LocalCache> {
    let (held, forget) = (Arc::downgrade(state), Arc::downgrade(state));
    Arc::new(InMemory::new(
        About {
            id: ID,
            name: "Counts on pages",
            speeds_up: "Every page's counts (a project's sessions, an app's, an account's) show at once, however many sessions you have.",
            slower: "Counts are worked out again from AI Juggler's records and the tools' files, a moment after a page opens.",
            trim: Trim::Partly,
            own_switch: None,
            max_entries: None,
            shaped_by: &[],
        },
        state.data_dir.clone(),
        Box::new(move || held.upgrade().and_then(|state| state.relations.kept())),
        Box::new(move || forget.upgrade().map_or(0, |state| state.relations.clear())),
    ))
}
