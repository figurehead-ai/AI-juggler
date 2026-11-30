//! AJ-E3403: the composer's IPC commands. `reply_send` is the one way a
//! message the user wrote here reaches a session (their click or ⌘↩).

use std::sync::Arc;

use super::dto::{FileHitInfo, ReplyCapsInfo, ReplyImageInput, ReplySentInfo};
use crate::error::AppResult;
use crate::state::AppState;

/// How `session_id` can be answered here now, and what a message takes.
///
/// # Errors
///
/// Storage errors.
#[tauri::command]
pub async fn reply_caps(
    state: tauri::State<'_, Arc<AppState>>,
    session_id: String,
) -> AppResult<ReplyCapsInfo> {
    crate::ipc::blocking(state.inner(), "how to answer it", move |state| {
        super::caps_impl(state, &session_id)
    })
    .await
}

/// Sends the user's message (and pictures) to `session_id`: run by their
/// own Send, never by anything else.
///
/// # Errors
///
/// In words, when it can't go now.
#[tauri::command]
pub async fn reply_send(
    state: tauri::State<'_, Arc<AppState>>,
    session_id: String,
    text: String,
    images: Vec<ReplyImageInput>,
) -> AppResult<ReplySentInfo> {
    crate::ipc::blocking(state.inner(), "send the message", move |state| {
        super::send_impl(state, &session_id, &text, &images)
    })
    .await
}

/// The project's files for the `@` list, narrowed by `query`.
///
/// # Errors
///
/// Storage errors.
#[tauri::command]
pub async fn reply_files(
    state: tauri::State<'_, Arc<AppState>>,
    session_id: String,
    query: String,
) -> AppResult<Vec<FileHitInfo>> {
    crate::ipc::blocking(state.inner(), "the project's files", move |state| {
        let cwd = crate::commands::lock_storage_arc(state)?
            .sessions()
            .get(&juggler_core::model::SessionId::new(session_id))
            .map(|record| record.cwd)
            .ok();
        Ok(cwd
            .map(|cwd| super::files::files_in(&cwd, &query))
            .unwrap_or_default())
    })
    .await
}
