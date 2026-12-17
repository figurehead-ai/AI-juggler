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
pub fn reports_react_impl(
    state: &Arc<AppState>,
    id: &str,
    reaction: Option<&str>,
) -> AppResult<bool> {
    acted(state, id, reaction, |repo, now| {
        repo.react(id, reaction, now)
    })
}

/// Runs one act on report `id`; when it took, it is observed as `signal`
/// (§7.1) and the views are told.
fn acted(
    state: &Arc<AppState>,
    id: &str,
    signal: Option<&str>,
    act: impl FnOnce(
        &juggler_core::storage::memory::reports::BotReportsRepo<'_>,
        i64,
    ) -> Result<bool, juggler_core::error::CoreError>,
) -> AppResult<bool> {
    bad_id(id)?;
    let now = crate::commands::now_millis();
    let done = {
        let storage = crate::commands::lock_storage_arc(state)?;
        let done = act(&storage.bot_reports(), now)?;
        if done && let Some(signal) = signal {
            observe(&storage, signal, id, now);
        }
        done
    };
    crate::features::notifications::changed(state);
    Ok(done)
}

/// ADR-0042 §7.1: a report's reaction is also an observation, about the
/// reports' group.
fn observe(storage: &juggler_core::storage::Storage, signal: &str, id: &str, now: i64) {
    crate::features::learning::record_in(
        storage,
        &crate::features::learning::Act {
            signal,
            surface: "report",
            subject_kind: "group",
            subject_id: "report",
            grp: Some("report"),
            report_id: Some(id),
        },
        now,
    );
}

/// Pinned or not.
///
/// # Errors
///
/// A bad id; storage.
pub fn reports_pin_impl(state: &Arc<AppState>, id: &str, pinned: bool) -> AppResult<bool> {
    let signal = if pinned { "pinned" } else { "unpinned" };
    acted(state, id, Some(signal), |repo, now| {
        repo.set_pinned(id, pinned, now)
    })
}

/// A report's cite (or a need's session) opened: the report counts as
/// opened, and the act is observed about the record (§7.1).
///
/// # Errors
///
/// A bad id; storage.
pub fn reports_opened_impl(
    state: &Arc<AppState>,
    id: &str,
    kind: &str,
    record: &str,
) -> AppResult<bool> {
    bad_id(id)?;
    // Briefings §2: a group's heading opens its project, or its App.
    let kinds = ["session", "task", "account", "pool", "project", "app"];
    if !kinds.contains(&kind) || !juggler_core::storage::memory::code_like(record, 128) {
        return Err(AppError::Validation {
            subject: "report",
            message: "That record isn't one a report cites.".to_owned(),
        });
    }
    let now = crate::commands::now_millis();
    let storage = crate::commands::lock_storage_arc(state)?;
    let opened = storage.bot_reports().mark_opened(id, now)?;
    crate::features::learning::record_in(
        &storage,
        &crate::features::learning::Act {
            signal: "opened",
            surface: "report",
            subject_kind: kind,
            subject_id: record,
            grp: Some("report"),
            report_id: Some(id),
        },
        now,
    );
    Ok(opened)
}

/// See [`reports_opened_impl`].
///
/// # Errors
///
/// As [`reports_opened_impl`].
#[tauri::command]
pub async fn reports_opened(
    state: tauri::State<'_, Arc<AppState>>,
    id: String,
    kind: String,
    record: String,
) -> AppResult<bool> {
    crate::ipc::blocking(state.inner(), "report", move |state| {
        reports_opened_impl(state, &id, &kind, &record)
    })
    .await
}

/// On screen 2 s or more (the window says so once).
///
/// # Errors
///
/// A bad id; storage.
pub fn reports_seen_impl(state: &Arc<AppState>, id: &str) -> AppResult<bool> {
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
pub fn reports_wrong_impl(
    state: &Arc<AppState>,
    id: &str,
    sentence: u32,
    text: &str,
    wrong: bool,
) -> AppResult<()> {
    bad_id(id)?;
    if wrong {
        let storage = crate::commands::lock_storage_arc(state)?;
        observe(&storage, "wrong", id, crate::commands::now_millis());
    }
    crate::features::review::commands::record_wrong(
        state,
        "report_sentence",
        &format!("r:{id}:{sentence}"),
        text,
        wrong,
    )
}

/// See [`reports_react_impl`].
///
/// # Errors
///
/// As [`reports_react_impl`].
#[tauri::command]
pub async fn reports_react(
    state: tauri::State<'_, Arc<AppState>>,
    id: String,
    reaction: Option<String>,
) -> AppResult<bool> {
    crate::ipc::blocking(state.inner(), "report", move |state| {
        reports_react_impl(state, &id, reaction.as_deref())
    })
    .await
}

/// See [`reports_pin_impl`].
///
/// # Errors
///
/// As [`reports_pin_impl`].
#[tauri::command]
pub async fn reports_pin(
    state: tauri::State<'_, Arc<AppState>>,
    id: String,
    pinned: bool,
) -> AppResult<bool> {
    crate::ipc::blocking(state.inner(), "report", move |state| {
        reports_pin_impl(state, &id, pinned)
    })
    .await
}

/// See [`reports_seen_impl`].
///
/// # Errors
///
/// As [`reports_seen_impl`].
#[tauri::command]
pub async fn reports_seen(state: tauri::State<'_, Arc<AppState>>, id: String) -> AppResult<bool> {
    crate::ipc::blocking(state.inner(), "report", move |state| {
        reports_seen_impl(state, &id)
    })
    .await
}

/// See [`reports_wrong_impl`].
///
/// # Errors
///
/// As [`reports_wrong_impl`].
#[tauri::command]
pub async fn reports_wrong(
    state: tauri::State<'_, Arc<AppState>>,
    id: String,
    sentence: u32,
    text: String,
    wrong: Option<bool>,
) -> AppResult<()> {
    crate::ipc::blocking(state.inner(), "report", move |state| {
        reports_wrong_impl(state, &id, sentence, &text, wrong.unwrap_or(true))
    })
    .await
}

/// One stated report preference as Settings and What Bot remembers show
/// it (How Bot reports).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ReportPrefInfo {
    /// Its key (Forget names it).
    pub key: String,
    /// Its setting name ("Reports only about web-app").
    pub label: String,
}

fn prefs_of(storage: &juggler_core::storage::Storage) -> AppResult<Vec<ReportPrefInfo>> {
    Ok(super::prefs::read(storage)
        .map_err(|error| AppError::Io {
            context: "report preferences",
            message: error.to_string(),
        })?
        .rows
        .into_iter()
        .map(|(key, label)| ReportPrefInfo { key, label })
        .collect())
}

/// The report times and triggers follow what was saved.
fn follow(state: &Arc<AppState>) {
    super::slots::ensure_from_prefs(state, &crate::features::schedule::handlers());
    crate::features::digest::runtime::publish(state);
}

/// Saves report preferences (ADR-0042 §6.2: only the user's Save writes;
/// every field is checked first; all or nothing).
///
/// # Errors
///
/// A field that doesn't fit; storage.
pub fn reports_prefs_save_impl(
    state: &Arc<AppState>,
    changes: &[super::prefs::ReportPrefChange],
) -> AppResult<Vec<ReportPrefInfo>> {
    let now = crate::commands::now_millis();
    let rows = {
        let storage = crate::commands::lock_storage_arc(state)?;
        let keys = state
            .memory_writers
            .with_memory(|writer| {
                super::prefs::save(
                    &storage,
                    writer,
                    changes,
                    juggler_core::storage::memory::SourceKind::Settings,
                    now,
                )
            })
            .ok_or_else(|| AppError::Validation {
                subject: "memory",
                message: "unavailable".to_owned(),
            })?
            .map_err(|why| AppError::Validation {
                subject: "report preference",
                message: why,
            })?;
        // 0.5.10 (Bot memory v2 §10a): each saved preference as Bot's
        // memory of it.
        for key in &keys {
            super::prefs::memory_of(state, &storage, key);
        }
        prefs_of(&storage)?
    };
    follow(state);
    Ok(rows)
}

/// Forgets one stated report preference.
///
/// # Errors
///
/// A key that isn't a report preference's; storage.
pub fn reports_prefs_forget_impl(
    state: &Arc<AppState>,
    key: &str,
) -> AppResult<Vec<ReportPrefInfo>> {
    if !key.starts_with("report:") || !juggler_core::storage::memory::code_like(key, 200) {
        return Err(AppError::Validation {
            subject: "report preference",
            message: "That isn't a report preference.".to_owned(),
        });
    }
    let now = crate::commands::now_millis();
    let rows = {
        let storage = crate::commands::lock_storage_arc(state)?;
        super::prefs::memory_forgot(state, &storage, key, now);
        storage
            .memory()
            .forget(key, &juggler_core::storage::memory::Actor::User, now)
            .map_err(|error| AppError::Io {
                context: "report preferences",
                message: error.to_string(),
            })?;
        crate::features::learning::record_in(
            &storage,
            &crate::features::learning::Act {
                signal: "pref_removed",
                surface: "settings",
                subject_kind: "group",
                subject_id: "report",
                grp: Some("report"),
                report_id: None,
            },
            now,
        );
        prefs_of(&storage)?
    };
    follow(state);
    Ok(rows)
}

/// How Bot reports: the stated report preferences.
///
/// # Errors
///
/// Storage.
#[tauri::command]
pub async fn reports_prefs_get(
    state: tauri::State<'_, Arc<AppState>>,
) -> AppResult<Vec<ReportPrefInfo>> {
    crate::ipc::blocking(state.inner(), "report", move |state| {
        let storage = crate::commands::lock_storage_arc(state)?;
        prefs_of(&storage)
    })
    .await
}

/// See [`reports_prefs_save_impl`].
///
/// # Errors
///
/// As [`reports_prefs_save_impl`].
#[tauri::command]
pub async fn reports_prefs_save(
    state: tauri::State<'_, Arc<AppState>>,
    changes: Vec<super::prefs::ReportPrefChange>,
) -> AppResult<Vec<ReportPrefInfo>> {
    crate::ipc::blocking(state.inner(), "report", move |state| {
        reports_prefs_save_impl(state, &changes)
    })
    .await
}

/// See [`reports_prefs_forget_impl`].
///
/// # Errors
///
/// As [`reports_prefs_forget_impl`].
#[tauri::command]
pub async fn reports_prefs_forget(
    state: tauri::State<'_, Arc<AppState>>,
    key: String,
) -> AppResult<Vec<ReportPrefInfo>> {
    crate::ipc::blocking(state.inner(), "report", move |state| {
        reports_prefs_forget_impl(state, &key)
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
        assert!(reports_react_impl(&state, "r1", Some("useful")).unwrap());
        assert!(reports_pin_impl(&state, "r1", true).unwrap());
        assert!(reports_seen_impl(&state, "r1").unwrap());
        assert!(
            !reports_seen_impl(&state, "r1").unwrap(),
            "the first time only"
        );
        assert!(reports_react_impl(&state, "not an id", None).is_err());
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
        reports_wrong_impl(&state, "r1", 0, "api finished.", true).unwrap();
    }

    /// §6.2: a saved preference is read back and moves the report times;
    /// a bad field saves nothing; Forget removes it.
    #[test]
    fn report_preferences_are_saved_checked_and_forgotten() {
        use super::super::prefs::ReportPrefChange;
        let dir = tempfile::tempdir().unwrap();
        let state = crate::test_support::seven_sessions(dir.path());
        let times = ReportPrefChange {
            slot: "times".into(),
            subject: None,
            value: serde_json::json!({"at": ["08:00", "17:00"]}),
        };
        let rows = reports_prefs_save_impl(&state, &[times]).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].label, "Reports at 8 AM, 5 PM");
        {
            let storage = state.storage.lock().unwrap();
            let slots = storage
                .schedules()
                .of_handler(super::super::slots::OWNER, super::super::slots::HANDLER)
                .unwrap();
            assert_eq!(slots.len(), 2, "the report times follow the preference");
        }
        let bad = ReportPrefChange {
            slot: "daily_cap".into(),
            subject: None,
            value: serde_json::json!(40),
        };
        assert!(reports_prefs_save_impl(&state, &[bad]).is_err());
        assert!(reports_prefs_forget_impl(&state, "not-a-key").is_err());
        assert!(
            reports_prefs_forget_impl(&state, &rows[0].key)
                .unwrap()
                .is_empty()
        );
    }
}
