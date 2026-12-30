//! Sessions as a feature module (ADR-0019 §3). AJ-E1537: what a
//! session's menu needs from the backend that no other command gives.

pub mod attention;
pub mod commands;
pub mod dto;
pub mod ended;
pub mod facets;
pub mod history;
pub mod hosts;
pub mod lifecycle;
pub mod limits;
pub mod linking;
pub mod list;
pub mod names;
pub mod need;
pub mod open_now;
pub mod paused;
pub mod read_model;
pub mod restart;
pub mod rows;
pub mod seen;
pub mod shown;
pub mod spawn;

use std::sync::Arc;

use juggler_core::model::SessionId;

use crate::commands::lock_storage_arc;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// The storage, held, and `session`'s row read under it; `None` when the
/// lock is poisoned or the row is gone. For a check-then-write on one row.
pub(crate) fn locked_row<'a>(
    state: &'a AppState,
    session: &juggler_core::model::SessionId,
) -> Option<(
    crate::held::HeldGuard<'a, juggler_core::storage::Storage>,
    juggler_core::model::InstanceRecord,
)> {
    let storage = state.storage.lock().ok()?;
    let record = storage.sessions().get(session).ok()?;
    Some((storage, record))
}

/// The copyable line that resumes session `session_id`'s conversation in
/// a terminal, on its own account, from its own folder. Built by the
/// tool's adapter (no tool's command is written here or in the UI).
///
/// # Errors
///
/// [`AppError::Refused`] when the session has no conversation to resume,
/// or its tool can't resume from a terminal; lookups as storage reports.
pub fn resume_command_impl(state: &Arc<AppState>, session_id: &str) -> AppResult<String> {
    let (record, account) = {
        let storage = lock_storage_arc(state)?;
        let record = storage.sessions().get(&SessionId::new(session_id))?;
        let profile = storage.profiles().get(&record.profile)?;
        let account = storage.accounts().get(&profile.account)?;
        (record, account)
    };
    let conversation = record.conversation.as_ref().ok_or_else(|| {
        AppError::Refused("this session has no conversation to resume yet".to_owned())
    })?;
    // rc21: no command handed out that its tool won't open.
    crate::features::launch::resume_gate::resume_command(
        state,
        &account,
        conversation.as_str(),
        &record.cwd,
    )
}
