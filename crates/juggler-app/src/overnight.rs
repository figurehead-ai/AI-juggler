//! D-118 (AJ-E3702 R5): when the user last looked at Home, the boundary
//! of Home's "While you were away". What happened since is the feed's own
//! cards (every session, in every app), rolled up by the window
//! (`ui/src/lib/feed-rollup.ts`, `splitAway`); this keeps the look only.
//!
//! 0.5.7 (D-176): the morning summary's rows are gone. They were built
//! from the runs AI Juggler had launched (its instance journal), which a
//! user working in their own Desktop and CLI apps never has, and nothing
//! showed them any more: Home read the boundary alone. The look is kept
//! whenever Home is looked at, so "While you were away" can show at all
//! (the maintainer's Nightly never kept one: only the away card wrote
//! it, and the card needs it to show).

// Tauri command signatures take State by value (as in commands.rs).
#![allow(clippy::needless_pass_by_value)]

use std::sync::Arc;

use juggler_core::model::Timestamp;

use crate::error::AppResult;
use crate::state::AppState;

/// The app setting holding when the user last looked at Home.
const SEEN_KEY: &str = "summary_seen_at_ms";
/// Without a last look, the window reaches this far back.
const DEFAULT_WINDOW_MS: i64 = 12 * 3_600_000;

/// The last look.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct OvernightSummaryInfo {
    /// The window's start (the last look), epoch ms.
    #[ts(type = "number")]
    pub since_ms: i64,
    /// D-97 (5): true when no last look was kept (and none was asked
    /// for), so the window is the 12 h default: Home shows no away
    /// boundary then, never "since you last looked".
    pub default_window: bool,
    /// When this was read, epoch ms (the return).
    #[ts(type = "number")]
    pub generated_ms: i64,
}

/// Core: the last look (`since_ms` when asked for one).
///
/// # Errors
///
/// Returns the typed [`AppError`](crate::error::AppError) on storage
/// failures.
pub fn overnight_summary_impl(
    state: &Arc<AppState>,
    since_ms: Option<i64>,
) -> AppResult<OvernightSummaryInfo> {
    let now = Timestamp::now().millis();
    let storage = crate::commands::lock_storage_arc(state)?;
    let asked_or_seen = since_ms.or_else(|| {
        storage
            .app_settings()
            .get(SEEN_KEY)
            .ok()
            .flatten()
            .and_then(|raw| raw.parse().ok())
    });
    Ok(OvernightSummaryInfo {
        since_ms: asked_or_seen.unwrap_or(now - DEFAULT_WINDOW_MS),
        default_window: asked_or_seen.is_none(),
        generated_ms: now,
    })
}

/// Core: the user looked: the next window starts from now.
///
/// # Errors
///
/// Returns the typed [`AppError`](crate::error::AppError) on storage
/// failures.
pub fn overnight_summary_seen_impl(state: &Arc<AppState>) -> AppResult<()> {
    overnight_summary_seen_at(state, Timestamp::now().millis())
}

/// [`overnight_summary_seen_impl`] at `at_ms` (AJ-E3870's night-away lab
/// sets the last look 10 hours or more back through it).
///
/// # Errors
///
/// As [`overnight_summary_seen_impl`].
pub fn overnight_summary_seen_at(state: &Arc<AppState>, at_ms: i64) -> AppResult<()> {
    crate::commands::lock_storage_arc(state)?
        .app_settings()
        .set(SEEN_KEY, &at_ms.to_string())?;
    Ok(())
}

/// When the user last looked at Home.
///
/// # Errors
///
/// Returns the typed [`AppError`](crate::error::AppError) per
/// [`overnight_summary_impl`].
#[tauri::command]
pub async fn overnight_summary(
    state: tauri::State<'_, Arc<AppState>>,
    since_ms: Option<i64>,
) -> AppResult<OvernightSummaryInfo> {
    crate::ipc::blocking(state.inner(), "overnight summary", move |state| {
        overnight_summary_impl(state, since_ms)
    })
    .await
}

/// The user looked at Home.
///
/// # Errors
///
/// Returns the typed [`AppError`](crate::error::AppError) per
/// [`overnight_summary_seen_impl`].
#[tauri::command]
pub async fn overnight_summary_seen(state: tauri::State<'_, Arc<AppState>>) -> AppResult<()> {
    crate::ipc::blocking(state.inner(), "overnight summary seen", move |state| {
        overnight_summary_seen_impl(state)
    })
    .await
}
