//! The memory screen's commands (0.5.6): the tiles, a page of the list,
//! one item opened, the map around a node, the upkeep log, Forget
//! everything. Each reads under the storage lock once and is bounded
//! (see [`super::memory_screen`], [`super::memory_map`],
//! [`super::dream_log`]).

use std::sync::Arc;

use super::dream_log::{self, BotDreamInfo};
use super::memory_map::{self, BotMemoryMapInfo, Namer};
use super::memory_screen::{
    self, BotForgotAllInfo, BotMemoryDetailInfo, BotMemoryItemInfo, BotMemorySummaryInfo,
};
use crate::error::{AppError, AppResult};
use crate::paging::{Page, PageRequest};
use crate::state::AppState;

/// The map around `focus` (empty: the item Bot used last), read from the
/// index when it is ready; with names read live from the records.
fn map_of(
    state: &Arc<AppState>,
    world: Option<&crate::features::bot::world::World>,
    focus: &str,
    hops: u32,
    per_hop: u32,
) -> AppResult<BotMemoryMapInfo> {
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let Some(graph) = state.world.graph() else {
        return Ok(BotMemoryMapInfo::default());
    };
    let Some(snap) = state.world.ready(state, &storage) else {
        return Ok(BotMemoryMapInfo::default());
    };
    let focus = if focus.is_empty() {
        let first = memory_screen::page(
            &storage,
            &memory_screen::filter_of(None, None, None)?,
            &PageRequest::first(1),
            world,
        )?;
        match first.items.into_iter().next() {
            Some(item) => item.key,
            None => {
                return Ok(BotMemoryMapInfo {
                    ready: true,
                    ..BotMemoryMapInfo::default()
                });
            }
        }
    } else {
        focus.to_owned()
    };
    let namer = Namer {
        storage: &storage,
        world,
    };
    let reader = storage.world();
    let labels = |ids: &[gyrus::NodeId]| reader.labels(ids).unwrap_or_default();
    Ok(memory_map::around(
        &snap,
        graph.pack(),
        &namer,
        &labels,
        &focus,
        hops,
        per_hop,
    ))
}

/// The tiles and segments.
///
/// # Errors
///
/// Storage failures.
#[tauri::command]
pub async fn bot_memory_summary(
    state: tauri::State<'_, Arc<AppState>>,
) -> AppResult<BotMemorySummaryInfo> {
    crate::ipc::blocking(state.inner(), "Bot memory", |state| {
        let storage = crate::commands::lock_storage_arc(state)?;
        memory_screen::summary(&storage)
    })
    .await
}

/// One page of what Bot keeps, newest use first: one tier (`short`,
/// `mid`, `long`, `away`) or all, one origin (where it came from: `told`, `noticed`, `asked`,
/// `facts`) or all, the words an item holds.
///
/// # Errors
///
/// A tier, source or cursor this screen doesn't have; storage failures.
#[tauri::command]
pub async fn bot_memory_page(
    state: tauri::State<'_, Arc<AppState>>,
    tier: Option<String>,
    origin: Option<String>,
    words: Option<String>,
    page: PageRequest,
) -> AppResult<Page<BotMemoryItemInfo>> {
    crate::ipc::blocking(state.inner(), "Bot memory", move |state| {
        let filter =
            memory_screen::filter_of(tier.as_deref(), origin.as_deref(), words.as_deref())?;
        let first = {
            let storage = crate::commands::lock_storage_arc(state)?;
            memory_screen::page(&storage, &filter, &page, None)?
        };
        // 0.5.7: an entity kept for an outcome is named from the records,
        // read (outside the storage lock: gather takes it) only when this
        // page holds one.
        if !first.items.iter().any(memory_screen::named_live) {
            return Ok(first);
        }
        let world = crate::features::bot::world::gather(state).ok();
        let storage = crate::commands::lock_storage_arc(state)?;
        memory_screen::page(&storage, &filter, &page, world.as_ref())
    })
    .await
}

/// One item opened: where it came from, why it's kept, how it moves, its
/// uses and versions, and what it is connected to. `None`: it is gone.
///
/// # Errors
///
/// Storage failures.
#[tauri::command]
pub async fn bot_memory_detail(
    state: tauri::State<'_, Arc<AppState>>,
    key: String,
) -> AppResult<Option<BotMemoryDetailInfo>> {
    crate::ipc::blocking(state.inner(), "Bot memory", move |state| {
        let key = {
            let storage = crate::commands::lock_storage_arc(state)?;
            memory_screen::node_key(&storage, &key)
        };
        // The records' names, read before the storage lock (gather takes it).
        let world = crate::features::bot::world::gather(state).ok();
        let map = map_of(
            state,
            world.as_ref(),
            &key,
            1,
            memory_map::DETAIL_NEIGHBOURS,
        )?;
        let storage = crate::commands::lock_storage_arc(state)?;
        let pack = state.world.graph().map(gyrus::Graph::pack);
        memory_screen::detail(&storage, pack, &key, map, world.as_ref())
    })
    .await
}

/// The map around a node (empty `focus`: the item Bot used last), `hops`
/// steps out (at most 3), the strongest `per_hop` links of each node per
/// step (at most 12), at most 60 nodes.
///
/// # Errors
///
/// Storage failures.
#[tauri::command]
pub async fn bot_world_neighbourhood(
    state: tauri::State<'_, Arc<AppState>>,
    focus: String,
    hops: Option<u32>,
    per_hop: Option<u32>,
) -> AppResult<BotMemoryMapInfo> {
    crate::ipc::blocking(state.inner(), "Bot memory", move |state| {
        let world = crate::features::bot::world::gather(state).ok();
        map_of(
            state,
            world.as_ref(),
            &focus,
            hops.unwrap_or(2),
            per_hop.unwrap_or(6),
        )
    })
    .await
}

/// One page of the upkeep log, newest first (only the passes that changed
/// something when `changes`).
///
/// # Errors
///
/// A cursor this app didn't make; storage failures.
#[tauri::command]
pub async fn bot_dream_log_page(
    state: tauri::State<'_, Arc<AppState>>,
    changes: bool,
    page: PageRequest,
) -> AppResult<Page<BotDreamInfo>> {
    crate::ipc::blocking(state.inner(), "Bot memory", move |state| {
        let storage = crate::commands::lock_storage_arc(state)?;
        dream_log::page(&storage, changes, &page)
    })
    .await
}

/// Forget everything (see [`super::memory_screen::forget_everything`]).
///
/// # Errors
///
/// As [`super::memory_screen::forget_everything`].
#[tauri::command]
pub async fn bot_memory_forget_all(
    state: tauri::State<'_, Arc<AppState>>,
) -> AppResult<BotForgotAllInfo> {
    crate::ipc::blocking(
        state.inner(),
        "Bot memory",
        super::memory_screen::forget_everything,
    )
    .await
}
