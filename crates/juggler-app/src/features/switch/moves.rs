//! ADR-0031 (D-93): the Move to account commands (the switch screen's
//! How choice); the move itself is `features::handover::moving`.

use std::sync::Arc;

use juggler_adapter::moving::NotesChoice;

use crate::error::AppResult;
use crate::features::handover::moving::{
    MoveDoneInfo, MoveOfferInfo, MoveRecordInfo, execute, moves, offer, undo,
};
use crate::paging::{Page, PageRequest, SortKey};
use crate::state::AppState;

/// Tauri: the Move offer for the switch screen, into the App the user
/// picked (`target_place_id`, AJ-E2317; none: a terminal's folder).
///
/// # Errors
///
/// As [`offer`].
#[tauri::command]
pub async fn switch_move_offer(
    state: tauri::State<'_, Arc<AppState>>,
    session_id: String,
    target_profile_id: String,
    target_place_id: Option<String>,
) -> AppResult<MoveOfferInfo> {
    crate::ipc::blocking(state.inner(), "check the move", move |state| {
        offer(
            state,
            &session_id,
            &target_profile_id,
            target_place_id.as_deref(),
        )
    })
    .await
}

/// Tauri: moves the conversation (the user's click on Move) into the App
/// the user picked (`target_place_id`, AJ-E2317: by its id end to end).
///
/// # Errors
///
/// As [`execute`].
#[tauri::command]
pub async fn switch_move_execute(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
    session_id: String,
    target_profile_id: String,
    target_place_id: Option<String>,
    take_notes: Option<bool>,
    anyway: Option<bool>,
) -> AppResult<MoveDoneInfo> {
    let notes = if take_notes == Some(true) {
        NotesChoice::TakeSource
    } else {
        NotesChoice::KeepTarget
    };
    crate::ipc::blocking(state.inner(), "move", move |state| {
        // 0.4.9: the switch screen shows how far it is.
        let steps = app.clone();
        let tell: crate::features::handover::moving::Tell = Box::new(move |progress| {
            use crate::events::{AppEvent, EmitEvent as _};
            steps.emit_event(AppEvent::MoveProgress, progress.clone());
        });
        let target = (
            session_id.as_str(),
            target_profile_id.as_str(),
            target_place_id.as_deref(),
        );
        // D-179 / 1h: "Move anyway", the person's informed choice.
        let done = execute(state, target, (notes, anyway == Some(true)), tell)?;
        let _ = crate::features::sessions::read_model::emit_sessions(&app, state);
        Ok(done)
    })
    .await
}

/// Tauri: undoes a move (the user's click on Undo).
///
/// # Errors
///
/// As [`undo`].
#[tauri::command]
pub async fn switch_move_undo(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
    move_id: String,
) -> AppResult<crate::features::handover::moving::MoveUndoneInfo> {
    crate::ipc::blocking(state.inner(), "undo the move", move |state| {
        let said = undo(state, &move_id)?;
        let _ = crate::features::sessions::read_model::emit_sessions(&app, state);
        Ok(said)
    })
    .await
}

/// Tauri: AJ-E2321, Finish (the Moves door, by the move's id): a move
/// that stopped after its checks passed is checked once more and kept.
///
/// # Errors
///
/// As [`crate::features::handover::moving::recover::finish`].
#[tauri::command]
pub async fn switch_move_finish(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
    move_id: String,
) -> AppResult<crate::features::handover::moving::recover::MoveFinishedInfo> {
    crate::ipc::blocking(state.inner(), "finish the move", move |state| {
        let said = crate::features::handover::moving::recover::finish(state, &move_id)?;
        let _ = crate::features::sessions::read_model::emit_sessions(&app, state);
        Ok(said)
    })
    .await
}

/// Tauri: AJ-E2325, Delete backup (the Moves door, by the move's id, after
/// its sheet says the move can no longer be undone).
///
/// # Errors
///
/// As [`crate::features::handover::moving::retention::delete_backup`].
#[tauri::command]
pub async fn switch_move_delete_backup(
    state: tauri::State<'_, Arc<AppState>>,
    move_id: String,
) -> AppResult<String> {
    crate::ipc::blocking(state.inner(), "delete the move's backup", move |state| {
        crate::features::handover::moving::retention::delete_backup(state, &move_id)
    })
    .await
}

/// Tauri: AJ-E2325, the backups kept for Undo together: the Moves door's
/// total, the header's "N to clean up", and whether room is short (the
/// offer to clear the older ones). Reads only.
///
/// # Errors
///
/// None of its own (the blocking pool's).
#[tauri::command]
pub async fn switch_move_backups(
    state: tauri::State<'_, Arc<AppState>>,
) -> AppResult<crate::features::handover::moving::retention::MoveBackupsInfo> {
    crate::ipc::blocking(state.inner(), "count move backups", move |state| {
        Ok(crate::features::handover::moving::retention::backups(
            state,
            crate::commands::now_millis(),
        ))
    })
    .await
}

/// Tauri: AJ-E2325, the low-disk offer accepted: clears the backups of
/// moves made more than a day ago (after its sheet says those moves can no
/// longer be undone). Returns the words.
///
/// # Errors
///
/// As [`crate::features::handover::moving::retention::clear_old`].
#[tauri::command]
pub async fn switch_move_clear_old(state: tauri::State<'_, Arc<AppState>>) -> AppResult<String> {
    crate::ipc::blocking(state.inner(), "clear old move backups", move |state| {
        crate::features::handover::moving::retention::clear_old(
            state,
            crate::commands::now_millis(),
        )
    })
    .await
}

/// Tauri: the moves AI Juggler knows of (Undo, and one left part way),
/// newest first, a page at a time; `conversation`'s only when given
/// (0.5.5 J20: a conversation's page read the newest 50 of every
/// conversation and filtered them, so its older moves never showed).
///
/// # Errors
///
/// A cursor this app didn't make.
#[tauri::command]
pub async fn switch_moves(
    state: tauri::State<'_, Arc<AppState>>,
    page: Option<PageRequest>,
    conversation: Option<String>,
) -> AppResult<Page<MoveRecordInfo>> {
    let page = page.unwrap_or_default();
    crate::ipc::blocking(state.inner(), "list moves", move |state| {
        crate::paging::page(
            moves_of(state, conversation.as_deref()),
            |row| SortKey::new(vec![-row.at_ms], row.move_id.clone()),
            &page,
        )
    })
    .await
}

/// Tauri: AJ-E2328, the ownership check for Settings › Desktop apps: each
/// app's version and whether moves were checked on it, the conversations
/// whose worktree another profile owns (each with what Repair quits), and
/// the worktrees another profile's cleanup has seen. Reads only.
///
/// # Errors
///
/// None of its own (the blocking pool's).
#[tauri::command]
pub async fn switch_ownership(
    state: tauri::State<'_, Arc<AppState>>,
) -> AppResult<crate::features::handover::moving::repair::OwnershipInfo> {
    crate::ipc::blocking(state.inner(), "check worktree ownership", move |state| {
        Ok(crate::features::handover::moving::repair::findings(
            state,
            &crate::features::handover::moving::Real::quiet(),
        ))
    })
    .await
}

/// Tauri: AJ-E2328, Repair (the user's click, after the sheet naming the
/// profiles it quits): the worktree's ownership moved to the profile that
/// holds the conversation, by the move's own path.
///
/// # Errors
///
/// As [`crate::features::handover::moving::repair::repair`].
#[tauri::command]
pub async fn switch_ownership_repair(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
    key: String,
) -> AppResult<crate::features::handover::moving::repair::OwnershipRepairedInfo> {
    crate::ipc::blocking(state.inner(), "repair worktree ownership", move |state| {
        let done = crate::features::handover::moving::repair::repair(state, &key)?;
        let _ = crate::features::sessions::read_model::emit_sessions(&app, state);
        Ok(done)
    })
    .await
}

/// The moves `conversation` took part in (every move when `None`).
pub(crate) fn moves_of(state: &Arc<AppState>, conversation: Option<&str>) -> Vec<MoveRecordInfo> {
    let all = moves(state);
    match conversation {
        Some(id) => all
            .into_iter()
            .filter(|row| row.conversation == id)
            .collect(),
        None => all,
    }
}
