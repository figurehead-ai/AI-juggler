//! More projects commands (AJ-E2017: moved from commands.rs).

use std::sync::Arc;

use crate::error::AppResult;
use crate::features::projects::ProjectInfo;
use crate::features::projects::backfill::projects_backfill_impl;
use crate::features::projects::list::projects_list_impl;
use crate::paging::{Page, PageRequest, SortKey};
use crate::state::AppState;

/// Backfills the projects rail with the user's REAL history: every folder
/// any account's conversations ran in (AJ-E1529: both tools, read by
/// their adapters into the conversation index), folded into its project
/// (worktrees present, removed or pruned into their repository), with the
/// accounts that worked there, how many conversations, and when last.
/// Idempotent; safe to run at every startup.
#[tauri::command]
///
/// # Errors
///
/// Returns the typed [`AppError`](crate::error::AppError) message on failure.
pub async fn projects_backfill(state: tauri::State<'_, Arc<AppState>>) -> AppResult<u32> {
    crate::ipc::blocking(state.inner(), "projects backfill", move |state| {
        projects_backfill_impl(state)
    })
    .await
}

/// Lists tracked projects with their live instance, account history, and
/// totals — the juggling view (ADR-0007).
#[tauri::command]
///
/// # Errors
///
/// Returns the typed [`AppError`](crate::error::AppError) message on failure.
pub async fn projects_list(state: tauri::State<'_, Arc<AppState>>) -> AppResult<Vec<ProjectInfo>> {
    crate::ipc::blocking(state.inner(), "list the projects", projects_list_impl).await
}

/// 0.5.5 J20 (W20): a page of the projects not forgotten, the most
/// recently worked first, those whose name or folder holds `words` (none:
/// all), for a list that draws them a page at a time (the agent tools'
/// switches). The rail still reads them all ([`projects_list`]).
///
/// # Errors
///
/// As [`projects_list`]; validation for a cursor this app didn't make.
pub fn projects_page_impl(
    state: &Arc<AppState>,
    words: Option<&str>,
    page: &PageRequest,
) -> AppResult<Page<ProjectInfo>> {
    let needle = words
        .map(|words| words.trim().to_lowercase())
        .unwrap_or_default();
    let rows: Vec<ProjectInfo> = projects_list_impl(state)?
        .into_iter()
        .filter(|project| project.forgotten != Some(true))
        .filter(|project| {
            needle.is_empty()
                || project.name.to_lowercase().contains(&needle)
                || project.root.to_lowercase().contains(&needle)
        })
        .collect();
    crate::paging::page(
        rows,
        |project| {
            let worked = project
                .history_last_used_ms
                .or(project.last_activity_ms)
                .unwrap_or(0);
            SortKey::new([worked.saturating_neg()], project.id.clone())
        },
        page,
    )
}

/// A page of the projects (see [`projects_page_impl`]).
///
/// # Errors
///
/// As [`projects_page_impl`].
#[tauri::command]
pub async fn projects_page(
    state: tauri::State<'_, Arc<AppState>>,
    words: Option<String>,
    page: PageRequest,
) -> AppResult<Page<ProjectInfo>> {
    crate::ipc::blocking(state.inner(), "list the projects", move |state| {
        projects_page_impl(state, words.as_deref(), &page)
    })
    .await
}
