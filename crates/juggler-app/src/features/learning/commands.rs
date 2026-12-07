//! What Bot noticed (ADR-0042 §7.4, §7.5): the observed preferences with
//! their why and confidence words, one item's Forget, Forget what Bot
//! learned, and the Learn from what I do switch.

use std::sync::Arc;

use juggler_core::storage::Storage;
use juggler_core::storage::memory::Kind;

use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// One observed preference as What Bot noticed shows it.
#[derive(Clone, Debug, PartialEq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ObservedItemInfo {
    /// Its key (Forget names it).
    pub key: String,
    /// Code's label ("You skip usage posts").
    pub label: String,
    /// Why, in plain numbers.
    pub why: String,
    /// `clear` (Clear pattern) or `early` (Early sign).
    pub band: String,
    /// `likes`, `dislikes`, `cares_about`, `rule`.
    pub stance: String,
    /// When it was last derived, epoch ms.
    #[ts(type = "number")]
    pub at_ms: i64,
}

/// Learning's state and what Bot noticed.
#[derive(Clone, Debug, PartialEq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct LearningInfo {
    /// Learn from what I do is on.
    pub on: bool,
    /// The observed preferences, newest first.
    pub items: Vec<ObservedItemInfo>,
}

/// The state and the items.
///
/// # Errors
///
/// Storage.
pub fn learning_in(storage: &Storage) -> AppResult<LearningInfo> {
    let records = storage
        .memory()
        .current_of_kind(Kind::Observed, None, 200)
        .map_err(|error| AppError::Io {
            context: "learning",
            message: error.to_string(),
        })?;
    let field = |payload: &serde_json::Value, name: &str| {
        payload
            .get(name)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    Ok(LearningInfo {
        on: super::enabled(storage),
        items: records
            .into_iter()
            .map(|record| ObservedItemInfo {
                why: field(&record.payload, "why"),
                band: field(&record.payload, "band"),
                stance: field(&record.payload, "stance"),
                key: record.subject_key,
                label: record.text,
                at_ms: record.as_of_ms,
            })
            .collect(),
    })
}

fn valid_key(key: &str) -> AppResult<()> {
    if key.starts_with("observed:") && juggler_core::storage::memory::code_like(key, 200) {
        Ok(())
    } else {
        Err(AppError::Validation {
            subject: "memory",
            message: "That isn't something Bot noticed.".to_owned(),
        })
    }
}

/// A feed post's target opened (§7.1): an observation about its project,
/// else its group. Nothing is kept while learning is off.
///
/// # Errors
///
/// Storage.
#[tauri::command]
pub async fn learning_opened(
    state: tauri::State<'_, Arc<AppState>>,
    kind: String,
    project: Option<String>,
) -> AppResult<bool> {
    crate::ipc::blocking(state.inner(), "learning", move |state| {
        let storage = crate::commands::lock_storage_arc(state)?;
        Ok(super::record_about(
            &storage,
            "opened",
            "feed",
            &kind,
            project.as_deref(),
            crate::commands::now_millis(),
        ))
    })
    .await
}

/// 0.5.7 (§7.1): a session or a project opened from the rail (`rail`),
/// or a session gone to in its app (`goto`): an observation about it and
/// its project. Nothing is kept while learning is off. How many acts were
/// recorded.
///
/// # Errors
///
/// A kind or a surface this doesn't take; storage.
#[tauri::command]
pub async fn learning_opened_record(
    state: tauri::State<'_, Arc<AppState>>,
    kind: String,
    id: String,
    project: Option<String>,
    surface: String,
) -> AppResult<u32> {
    crate::ipc::blocking(state.inner(), "learning", move |state| {
        opened_record(state, &kind, &id, project.as_deref(), &surface)
    })
    .await
}

/// See [`learning_opened_record`].
///
/// # Errors
///
/// A kind or a surface this doesn't take; storage.
pub fn opened_record(
    state: &Arc<AppState>,
    kind: &str,
    id: &str,
    project: Option<&str>,
    surface: &str,
) -> AppResult<u32> {
    if !["session", "project"].contains(&kind) || !["rail", "goto"].contains(&surface) {
        return Err(AppError::Validation {
            subject: "learning",
            message: "That isn't something Bot learns from.".to_owned(),
        });
    }
    let storage = crate::commands::lock_storage_arc(state)?;
    let n = super::record_entity(
        &storage,
        "opened",
        surface,
        (kind, id),
        project,
        crate::commands::now_millis(),
    );
    Ok(u32::try_from(n).unwrap_or(u32::MAX))
}

/// What Bot noticed, and whether it learns.
///
/// # Errors
///
/// Storage.
#[tauri::command]
pub async fn learning_get(state: tauri::State<'_, Arc<AppState>>) -> AppResult<LearningInfo> {
    crate::ipc::blocking(state.inner(), "learning", move |state| {
        let storage = crate::commands::lock_storage_arc(state)?;
        learning_in(&storage)
    })
    .await
}

/// Forgets one observed preference: "Bot will stop using this and won't
/// learn it again for 90 days."
///
/// # Errors
///
/// A key that isn't an observed preference's; storage.
#[tauri::command]
pub async fn learning_forget(
    state: tauri::State<'_, Arc<AppState>>,
    key: String,
) -> AppResult<LearningInfo> {
    crate::ipc::blocking(state.inner(), "learning", move |state| {
        valid_key(&key)?;
        let storage = crate::commands::lock_storage_arc(state)?;
        super::forget_one(&storage, &key, crate::commands::now_millis())?;
        learning_in(&storage)
    })
    .await
}

/// Forget what Bot learned: every observation and observed preference.
///
/// # Errors
///
/// Storage.
#[tauri::command]
pub async fn learning_forget_all(
    state: tauri::State<'_, Arc<AppState>>,
) -> AppResult<LearningInfo> {
    crate::ipc::blocking(state.inner(), "learning", move |state| {
        let storage = crate::commands::lock_storage_arc(state)?;
        super::forget_learned(&storage, crate::commands::now_millis())?;
        learning_in(&storage)
    })
    .await
}

/// Learn from what I do on or off; off with `forget` also forgets what
/// Bot learned.
///
/// # Errors
///
/// Storage.
#[tauri::command]
pub async fn learning_set(
    state: tauri::State<'_, Arc<AppState>>,
    on: bool,
    forget: bool,
) -> AppResult<LearningInfo> {
    crate::ipc::blocking(state.inner(), "learning", move |state| {
        let storage = crate::commands::lock_storage_arc(state)?;
        super::set_on(&storage, on, forget, crate::commands::now_millis())?;
        learning_in(&storage)
    })
    .await
}
