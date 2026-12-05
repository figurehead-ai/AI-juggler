//! 0.5.5 J26 (D-171): the limit hits linked to no Account, for History and
//! Usage's "Not linked to an account". A hit two folders held that no move
//! record attributes is kept once, linked to no Account: it counts on no
//! card, runway, notice or answer, and is listed here, newest first, a page
//! at a time.

use std::sync::Arc;

use crate::commands::lock_storage_arc;
use crate::error::AppResult;
use crate::paging::{Page, PageRequest, page_by_seq};
use crate::state::AppState;

/// A page's rows unless asked.
const PAGE: usize = 20;

/// One limit hit linked to no Account.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct UnlinkedHitInfo {
    /// When the limit was hit, epoch ms.
    #[ts(type = "number")]
    pub at_ms: i64,
    /// Which limit: `five_hour` or `weekly`.
    pub window: String,
    /// When the vendor said that limit resets, epoch ms.
    #[ts(type = "number | null")]
    pub resets_at_ms: Option<i64>,
}

/// One page of the limit hits linked to no Account, newest first.
///
/// # Errors
///
/// [`crate::error::AppError::Validation`] for a cursor this app didn't
/// make; storage failures.
pub fn unlinked_page(
    state: &Arc<AppState>,
    page: &PageRequest,
) -> AppResult<Page<UnlinkedHitInfo>> {
    let (before, limit) = page.before_seq(PAGE)?;
    let storage = lock_storage_arc(state)?;
    let rows = storage
        .usage()
        .unlinked_limit_hits(before, limit.saturating_add(1))?;
    Ok(page_by_seq(
        rows,
        limit,
        |hit| hit.ts,
        |hit| UnlinkedHitInfo {
            at_ms: hit.ts,
            window: hit.window,
            resets_at_ms: hit.resets_at,
        },
    ))
}

/// D-171: a page of the limit hits linked to no Account.
///
/// # Errors
///
/// Per [`unlinked_page`].
#[tauri::command]
pub async fn quota_unlinked_hits(
    state: tauri::State<'_, Arc<AppState>>,
    page: PageRequest,
) -> AppResult<Page<UnlinkedHitInfo>> {
    crate::ipc::blocking(
        state.inner(),
        "limits not linked to an account",
        move |state| unlinked_page(state, &page),
    )
    .await
}
