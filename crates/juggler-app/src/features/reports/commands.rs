//! A report's reactions (ADR-0042 §5.4): Useful or Not useful (one per
//! report), Pin (kept on top of Bot reports, no expiry), seen on screen
//! (for `ignored`, §7.1) and This is wrong on a sentence (kept on this
//! Mac, in the feedback log with the digest's). Each tells the views.

use std::sync::Arc;

use crate::error::{AppError, AppResult};
use crate::state::AppState;

fn bad_id(id: &str) -> AppResult<()> {
    if juggler_core::storage::memory::code_like(id, 64) {
        Ok(())
    } else {
        Err(AppError::Validation {
            subject: "report",
            message: "That report isn't there any more.".to_owned(),
        })
    }
}

/// Useful, Not useful, or neither.
///
/// # Errors
///
/// A bad id or reaction; storage.
pub fn report_react_impl(
    state: &Arc<AppState>,
    id: &str,
    reaction: Option<&str>,
) -> AppResult<bool> {
    bad_id(id)?;
    let now = crate::commands::now_millis();
    let done = {
        let storage = crate::commands::lock_storage_arc(state)?;
        storage.bot_reports().react(id, reaction, now)?
    };
    crate::features::notifications::changed(state);
    Ok(done)
}

/// Pinned or not.
///
/// # Errors
///
/// A bad id; storage.
pub fn report_pin_impl(state: &Arc<AppState>, id: &str, pinned: bool) -> AppResult<bool> {
    bad_id(id)?;
    let now = crate::commands::now_millis();
    let done = {
        let storage = crate::commands::lock_storage_arc(state)?;
        storage.bot_reports().set_pinned(id, pinned, now)?
    };
    crate::features::notifications::changed(state);
    Ok(done)
}

/// On screen 2 s or more (the window says so once).
///
/// # Errors
///
/// A bad id; storage.
pub fn report_seen_impl(state: &Arc<AppState>, id: &str) -> AppResult<bool> {
    bad_id(id)?;
    let now = crate::commands::now_millis();
    let storage = crate::commands::lock_storage_arc(state)?;
    Ok(storage.bot_reports().mark_seen(id, now)?)
}

/// This is wrong (or its Undo) about one sentence of a report.
///
/// # Errors
///
/// A bad id; storage.
pub fn report_wrong_impl(
    state: &Arc<AppState>,
    id: &str,
    sentence: u32,
    text: &str,
    wrong: bool,
) -> AppResult<()> {
    bad_id(id)?;
    crate::features::review::commands::record_wrong(
        state,
        "report_sentence",
        &format!("r:{id}:{sentence}"),
        text,
        wrong,
    )
}

/// See [`report_react_impl`].
///
/// # Errors
///
/// As [`report_react_impl`].
#[tauri::command]
pub async fn report_react(
    state: tauri::State<'_, Arc<AppState>>,
    id: String,
    reaction: Option<String>,
) -> AppResult<bool> {
    crate::ipc::blocking(state.inner(), "report", move |state| {
        report_react_impl(state, &id, reaction.as_deref())
    })
    .await
}

/// See [`report_pin_impl`].
///
/// # Errors
///
/// As [`report_pin_impl`].
#[tauri::command]
pub async fn report_pin(
    state: tauri::State<'_, Arc<AppState>>,
    id: String,
    pinned: bool,
) -> AppResult<bool> {
    crate::ipc::blocking(state.inner(), "report", move |state| {
        report_pin_impl(state, &id, pinned)
    })
    .await
}

/// See [`report_seen_impl`].
///
/// # Errors
///
/// As [`report_seen_impl`].
#[tauri::command]
pub async fn report_seen(state: tauri::State<'_, Arc<AppState>>, id: String) -> AppResult<bool> {
    crate::ipc::blocking(state.inner(), "report", move |state| {
        report_seen_impl(state, &id)
    })
    .await
}

/// See [`report_wrong_impl`].
///
/// # Errors
///
/// As [`report_wrong_impl`].
#[tauri::command]
pub async fn report_wrong(
    state: tauri::State<'_, Arc<AppState>>,
    id: String,
    sentence: u32,
    text: String,
    wrong: Option<bool>,
) -> AppResult<()> {
    crate::ipc::blocking(state.inner(), "report", move |state| {
        report_wrong_impl(state, &id, sentence, &text, wrong.unwrap_or(true))
    })
    .await
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test")]

    use juggler_core::storage::memory::reports::{NewReport, PostedReport};

    use super::*;

    /// §5.4: a reaction, a pin and the first sighting are kept on the
    /// report; an id that isn't one is refused.
    #[test]
    fn reactions_pins_and_sightings_are_kept() {
        let dir = tempfile::tempdir().unwrap();
        let state = crate::test_support::seven_sessions(dir.path());
        let now = crate::commands::now_millis();
        {
            let storage = state.storage.lock().unwrap();
            let topic = storage.chat().reports_topic(now).unwrap();
            storage
                .bot_reports()
                .insert_writing(&NewReport {
                    id: "r1",
                    conversation_id: &topic,
                    trigger: "scheduled",
                    trigger_ids: "[]",
                    window_start_ms: now - 1_000,
                    window_end_ms: now,
                    prompt_version: 1,
                    now_ms: now,
                    ..NewReport::default()
                })
                .unwrap();
            storage
                .bot_reports()
                .post(
                    "r1",
                    &PostedReport {
                        now_ms: now,
                        needs: "[]",
                        sentences: "[]",
                        cites: "[]",
                        ..PostedReport::default()
                    },
                )
                .unwrap();
        }
        assert!(report_react_impl(&state, "r1", Some("useful")).unwrap());
        assert!(report_pin_impl(&state, "r1", true).unwrap());
        assert!(report_seen_impl(&state, "r1").unwrap());
        assert!(
            !report_seen_impl(&state, "r1").unwrap(),
            "the first time only"
        );
        assert!(report_react_impl(&state, "not an id", None).is_err());
        let row = state
            .storage
            .lock()
            .unwrap()
            .bot_reports()
            .get("r1")
            .unwrap()
            .unwrap();
        assert_eq!(row.reaction.as_deref(), Some("useful"));
        assert!(row.pinned);
        assert!(row.seen_ms.is_some() && row.opened_ms.is_some());
        report_wrong_impl(&state, "r1", 0, "api finished.", true).unwrap();
    }
}
