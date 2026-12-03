//! D-157: "This is wrong" about a line a model wrote (a digest line kept
//! from before ADR-0042 retired the map step, or a report's sentence), or
//! its Undo: kept on this Mac
//! only, in the AI log's feedback stream as `digest_line`, the line in a
//! sidecar for the next accuracy round ([`crate::features::review::wrong_cases`]).

use std::sync::Arc;

use crate::error::AppResult;
use crate::features::review::commands::record_wrong;
use crate::state::AppState;

/// The report's subject: the digest's feed item and the line's session,
/// as one code (`d:12:<session>`); hashed when the session's id isn't
/// one.
#[must_use]
pub fn subject_of(digest: &str, session: &str) -> String {
    let key = format!("{digest}:{session}");
    if juggler_core::storage::memory::code_like(&key, 96) {
        return key;
    }
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in key.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("dl:{hash:016x}")
}

/// See the module.
///
/// # Errors
///
/// Storage failures.
pub fn digest_line_wrong_impl(
    state: &Arc<AppState>,
    digest: &str,
    session: &str,
    line: &str,
    wrong: bool,
) -> AppResult<()> {
    record_wrong(
        state,
        "digest_line",
        &subject_of(digest, session),
        line,
        wrong,
    )
}

/// "This is wrong" (see [`digest_line_wrong_impl`]).
///
/// # Errors
///
/// As [`digest_line_wrong_impl`].
#[tauri::command]
pub async fn digest_line_wrong(
    state: tauri::State<'_, Arc<AppState>>,
    digest: String,
    session: String,
    line: String,
    wrong: Option<bool>,
) -> AppResult<()> {
    crate::ipc::blocking(state.inner(), "digest", move |state| {
        digest_line_wrong_impl(state, &digest, &session, &line, wrong.unwrap_or(true))
    })
    .await
}
