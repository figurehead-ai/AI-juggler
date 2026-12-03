//! ADR-0040 §6 and §10 (AJ-E3836 step 19): **the background jobs the
//! user started, for the window.** Bot's header says "1 job running"
//! only while one runs, and each job shows in its topic under the turn it
//! was started from, with its progress, Paused and Stop. Its steps come
//! live by `bot://run-changed` and a page at a time by `bot_run_steps`;
//! this lists which are live. A report run (ADR-0042 §4.1) is a
//! background run too, but no turn started it: it isn't listed here.

use std::sync::Arc;

use super::dto::BotJobInfo;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// The most live jobs listed (each needs the user's Start; more than a
/// few at once is unusual, the rest wait their turn on the scheduler).
pub const LIVE_LISTED: usize = 20;

/// The model steps a job's budget allows, from its kept budget row.
fn steps_max(budget: &str) -> u32 {
    serde_json::from_str::<super::agent::budget::Budget>(budget).map_or(0, |budget| budget.steps)
}

/// The live background jobs the user started, oldest first (at most
/// [`LIVE_LISTED`]).
///
/// # Errors
///
/// Storage.
pub fn live(state: &Arc<AppState>) -> AppResult<Vec<BotJobInfo>> {
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let rows = storage
        .bot_jobs()
        .live(super::agent::budget::RunKind::Background.word())
        .map_err(AppError::from)?;
    Ok(rows
        .into_iter()
        .filter_map(|job| {
            let turn = job.turn_id.clone()?;
            Some(BotJobInfo {
                steps_max: steps_max(&job.budget),
                id: job.id,
                turn,
                conversation_id: job.conversation_id,
                goal: super::question::after_post(&job.goal).to_owned(),
                state: job.state,
                started_ms: job.created_ms,
                steps: u32::try_from(job.used_steps).unwrap_or(0),
                records: u32::try_from(job.records_checked).unwrap_or(0),
            })
        })
        .take(LIVE_LISTED)
        .collect())
}

/// The live background jobs (see [`live`]).
///
/// # Errors
///
/// As [`live`].
#[tauri::command]
pub async fn bot_jobs_live(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
) -> AppResult<Vec<BotJobInfo>> {
    super::commands::listening(app);
    crate::ipc::blocking(state.inner(), "Bot", live).await
}
