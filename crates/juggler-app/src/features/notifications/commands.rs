//! AJ-E2501 — the notification model over IPC: where it stands, its lists
//! a page at a time (Needs you among them: the backend works it out, D-49),
//! and the user's marks (read, snooze, dismiss, mute). Every write answers with the summary
//! and brings the views along ([`super::changed`]). None of these acts on
//! a session: a notice's own action is the window's, on the user's click.

use std::sync::Arc;

use super::centre::{self, NeedSnoozeInfo, NoticeInfo, NoticeMuteInfo, NoticeSummaryInfo};
use crate::error::{AppError, AppResult};
use crate::paging::{Page, PageRequest};
use crate::state::AppState;

fn locked<T>(
    state: &Arc<AppState>,
    body: impl FnOnce(&juggler_core::storage::Storage) -> AppResult<T>,
) -> AppResult<T> {
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    body(&storage)
}

/// Writes through `body`, then brings every view along and answers with
/// the summary.
fn write(
    state: &Arc<AppState>,
    body: impl FnOnce(&juggler_core::storage::Storage, i64) -> AppResult<()>,
) -> AppResult<NoticeSummaryInfo> {
    let now = crate::commands::now_millis();
    locked(state, |storage| body(storage, now))?;
    super::changed(state);
    Ok(super::views::summary_now(state))
}

/// ADR-0042 §7.1: what the user did with a notice, as an observation
/// (its project or its kind's group; ids and codes only).
fn observe(storage: &juggler_core::storage::Storage, signal: &str, id: i64, now: i64) {
    if let Ok(Some(notice)) = storage.notices().get(id) {
        crate::features::learning::record_about(
            storage,
            signal,
            "notification",
            &notice.kind,
            notice.project_id.as_deref(),
            now,
        );
    }
}

/// Where the model stands (the bell, the centre's header).
///
/// # Errors
///
/// The typed storage error.
#[tauri::command]
pub async fn notifications_summary(
    state: tauri::State<'_, Arc<AppState>>,
) -> AppResult<NoticeSummaryInfo> {
    crate::ipc::blocking(state.inner(), "notifications", |state| {
        let clock = state.notifier.clock();
        locked(state, |storage| centre::summary(storage, clock))
    })
    .await
}

/// One page of a list: `needs`, `earlier` or `banners`.
///
/// # Errors
///
/// An unknown list or cursor; the typed storage error.
#[tauri::command]
pub async fn notifications_page(
    state: tauri::State<'_, Arc<AppState>>,
    section: String,
    request: PageRequest,
) -> AppResult<Page<NoticeInfo>> {
    crate::ipc::blocking(state.inner(), "notifications", move |state| {
        let now = crate::commands::now_millis();
        let mut page = locked(state, |storage| {
            centre::page(storage, &section, &request, now)
        })?;
        // 0.5.2 G57: each entry about a session by its name now (the
        // storage lock is released first).
        super::renamed(state, &mut page.items);
        Ok(page)
    })
    .await
}

/// Marks one notice read, or (no id) all of them.
///
/// # Errors
///
/// The typed storage error.
#[tauri::command]
pub async fn notifications_read(
    state: tauri::State<'_, Arc<AppState>>,
    id: Option<i64>,
) -> AppResult<NoticeSummaryInfo> {
    crate::ipc::blocking(state.inner(), "notifications", move |state| {
        write(state, |storage, now| {
            // ADR-0042 §7.1: a notice opened is an observation.
            if let Some(id) = id {
                observe(storage, "opened", id, now);
            }
            centre::read(storage, id, now)
        })
    })
    .await
}

/// Snoozes a subject (D-49: out of the Needs you count until it wakes):
/// until a time ahead, until woken (`forever`), or wakes it (neither).
///
/// # Errors
///
/// A time already past, an empty subject; the typed storage error.
#[tauri::command]
pub async fn notifications_snooze(
    state: tauri::State<'_, Arc<AppState>>,
    subject: String,
    until_ms: Option<i64>,
    forever: bool,
) -> AppResult<NoticeSummaryInfo> {
    let how = match (until_ms, forever) {
        (Some(until), _) => centre::Snooze::Until(until),
        (None, true) => centre::Snooze::UntilWoken,
        (None, false) => centre::Snooze::Wake,
    };
    crate::ipc::blocking(state.inner(), "notifications", move |state| {
        write(state, |storage, now| {
            centre::snooze(storage, &subject, how, now)
        })
    })
    .await
}

/// The snoozes on now, a page at a time (the rail marks its rows).
///
/// # Errors
///
/// A bad cursor; the typed storage error.
#[tauri::command]
pub async fn notifications_snoozes(
    state: tauri::State<'_, Arc<AppState>>,
    request: PageRequest,
) -> AppResult<Page<NeedSnoozeInfo>> {
    crate::ipc::blocking(state.inner(), "notifications", move |state| {
        let now = crate::commands::now_millis();
        locked(state, |storage| centre::snoozes(storage, &request, now))
    })
    .await
}

/// Closes a banner (the notice stays in the centre).
///
/// # Errors
///
/// The typed storage error.
#[tauri::command]
pub async fn notifications_dismiss(
    state: tauri::State<'_, Arc<AppState>>,
    id: i64,
) -> AppResult<NoticeSummaryInfo> {
    crate::ipc::blocking(state.inner(), "notifications", move |state| {
        write(state, |storage, now| {
            observe(storage, "dismissed", id, now);
            centre::dismiss(storage, id, now)
        })
    })
    .await
}

/// Mutes a project or a kind: it stops interrupting (still counted).
///
/// # Errors
///
/// An unknown scope or kind; the typed storage error.
#[tauri::command]
pub async fn notifications_mute(
    state: tauri::State<'_, Arc<AppState>>,
    scope: String,
    value: String,
    label: String,
) -> AppResult<NoticeSummaryInfo> {
    crate::ipc::blocking(state.inner(), "notifications", move |state| {
        write(state, |storage, now| {
            centre::mute(storage, &scope, &value, &label, now)
        })
    })
    .await
}

/// Lets a project or a kind interrupt again.
///
/// # Errors
///
/// The typed storage error.
#[tauri::command]
pub async fn notifications_unmute(
    state: tauri::State<'_, Arc<AppState>>,
    scope: String,
    value: String,
) -> AppResult<NoticeSummaryInfo> {
    crate::ipc::blocking(state.inner(), "notifications", move |state| {
        write(state, |storage, _| centre::unmute(storage, &scope, &value))
    })
    .await
}

/// The mutes, a page at a time (Settings › Notifications).
///
/// # Errors
///
/// A bad cursor; the typed storage error.
#[tauri::command]
pub async fn notifications_mutes(
    state: tauri::State<'_, Arc<AppState>>,
    request: PageRequest,
) -> AppResult<Page<NoticeMuteInfo>> {
    crate::ipc::blocking(state.inner(), "notifications", move |state| {
        locked(state, |storage| centre::mutes(storage, &request))
    })
    .await
}

/// AJ-E2904: Send test — one system notification now (Settings ›
/// Notifications), and what to check if none appeared.
///
/// # Errors
///
/// As [`super::send_test`].
#[tauri::command]
pub async fn notifications_send_test(state: tauri::State<'_, Arc<AppState>>) -> AppResult<String> {
    crate::ipc::blocking_with(
        state.inner(),
        "send a test notification",
        crate::ipc::Wait::Person,
        |state| {
            // AJ-E1547: a first notification may make the system ask, so
            // the sheet comes first; Not now sends nothing (the next Send
            // test asks again).
            if !crate::os_prompts::notify::may_send_test() {
                return Ok("Nothing was sent: the system wasn't asked.".to_owned());
            }
            super::send_test(state)
        },
    )
    .await
}
