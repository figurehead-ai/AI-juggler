//! The memory screen's commands (0.5.6; 0.5.10): the tiles and filters,
//! a page of the list, a page of its subjects, one memory opened or
//! forgotten, the map around a node, the upkeep log, Forget everything. Each reads under the storage lock once and is bounded
//! (see [`super::memory_screen`], [`super::memory_map`],
//! [`super::dream_log`]).

use std::sync::Arc;

use super::dream_log::{self, BotDreamInfo};
use super::memory_map::{self, BotMemoryMapInfo, Namer};
use super::memory_screen::{
    self, BotForgotAllInfo, BotMemoryDetailInfo, BotMemoryItemInfo, BotMemorySubjectInfo,
    BotMemorySummaryInfo,
};
use crate::error::{AppError, AppResult};
use crate::paging::{Page, PageRequest};
use crate::state::AppState;

/// Now, on the app's clock.
fn now(state: &Arc<AppState>) -> i64 {
    state.notifier.clock().now
}

/// The map around `focus` (empty: the first memory of the list), read
/// from the index when it is ready; names from the stored snapshots.
fn map_of(
    state: &Arc<AppState>,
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
    let now_ms = now(state);
    let focus = if focus.is_empty() {
        let first = memory_screen::page(
            &storage,
            &memory_screen::filter_of(None, None, None, None)?,
            &PageRequest::first(1),
            now_ms,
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
        now_ms,
    };
    Ok(memory_map::around(
        &snap,
        graph.pack(),
        &namer,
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

/// One page of what Bot keeps, grouped by what it is about, newest use
/// first in each: one tier (`short`, `mid`, `long`, `away`) or all, one
/// sort (`pattern`, `state`, `note`, `commitment`, `procedure`,
/// `reflection`) or all, one subject (an entity's key) or all, the words
/// a memory holds.
///
/// # Errors
///
/// A tier, sort, subject or cursor this screen doesn't have; storage
/// failures.
#[tauri::command]
pub async fn bot_memory_page(
    state: tauri::State<'_, Arc<AppState>>,
    tier: Option<String>,
    sort: Option<String>,
    subject: Option<String>,
    words: Option<String>,
    page: PageRequest,
) -> AppResult<Page<BotMemoryItemInfo>> {
    crate::ipc::blocking(state.inner(), "Bot memory", move |state| {
        let filter = memory_screen::filter_of(
            tier.as_deref(),
            sort.as_deref(),
            subject.as_deref(),
            words.as_deref(),
        )?;
        let storage = crate::commands::lock_storage_arc(state)?;
        memory_screen::page(&storage, &filter, &page, now(state))
    })
    .await
}

/// One page of the things the filtered memories are about, most first
/// (the side column).
///
/// # Errors
///
/// A tier, sort or cursor this screen doesn't have; storage failures.
#[tauri::command]
pub async fn bot_memory_subjects(
    state: tauri::State<'_, Arc<AppState>>,
    tier: Option<String>,
    sort: Option<String>,
    words: Option<String>,
    page: PageRequest,
) -> AppResult<Page<BotMemorySubjectInfo>> {
    crate::ipc::blocking(state.inner(), "Bot memory", move |state| {
        let filter =
            memory_screen::filter_of(tier.as_deref(), sort.as_deref(), None, words.as_deref())?;
        let storage = crate::commands::lock_storage_arc(state)?;
        memory_screen::subjects(&storage, &filter, &page)
    })
    .await
}

/// One memory opened: where it came from, why it's kept, how it moves,
/// the dated events it rests on, its uses and versions, and what it is
/// connected to. `None`: it is gone.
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
        let map = map_of(state, &key, 1, memory_map::DETAIL_NEIGHBOURS)?;
        let storage = crate::commands::lock_storage_arc(state)?;
        let pack = state.world.graph().map(gyrus::Graph::pack);
        memory_screen::detail(&storage, pack, &key, map, now(state))
    })
    .await
}

/// Forgets one memory Bot keeps (see
/// [`super::memory_screen::forget_item`]).
///
/// # Errors
///
/// As [`super::memory_screen::forget_item`].
#[tauri::command]
pub async fn bot_memory_forget_item(
    state: tauri::State<'_, Arc<AppState>>,
    key: String,
) -> AppResult<()> {
    crate::ipc::blocking(state.inner(), "Bot memory", move |state| {
        memory_screen::forget_item(state, &key)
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
        map_of(state, &focus, hops.unwrap_or(2), per_hop.unwrap_or(6))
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
        dream_log::page(&storage, changes, &page, now(state))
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
