//! AJ-E3871: setting AI Juggler up with Bot, its reads and writes. The
//! walk is one note in Bot's memory ([`super::setup::KEY`]): user tier,
//! the user its authority, shown in What Bot remembers and forgettable.
//! It changes only by the user: a click here (a card's button marks its
//! topic done; Skip this, Skip setup, the offer's Not now, Set up again)
//! or their words in a turn (`run_turn` applies the turn's `draft`).

use std::sync::Arc;

use super::setup::{BotSetupInfo, BotSetupState, SetupAct, Walk, info, topic};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// Now, epoch ms.
fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
        .unwrap_or_default()
}

/// The walk as kept (none: never offered).
#[must_use]
pub fn walk_of(storage: &juggler_core::storage::Storage) -> Option<Walk> {
    let record = storage.memory().current(super::setup::KEY).ok().flatten()?;
    serde_json::from_value(record.payload.get("walk")?.clone()).ok()
}

/// Whether the user's name is kept (the walk's first topic then counts as
/// done).
#[must_use]
pub fn name_known(storage: &juggler_core::storage::Storage) -> bool {
    storage
        .memory()
        .current(super::memory::NAME_KEY)
        .ok()
        .flatten()
        .is_some()
}

/// The walk and whether the name is known, read now.
#[must_use]
pub fn read(state: &AppState) -> (Option<Walk>, bool) {
    state.storage.lock().map_or((None, false), |storage| {
        (walk_of(&storage), name_known(&storage))
    })
}

/// Keeps `walk` (from the chat turn `turn` when a turn's draft set it).
fn keep(state: &Arc<AppState>, walk: &Walk, turn: Option<&str>) -> AppResult<()> {
    super::memory::keep_note(
        state,
        (super::setup::KEY, walk.said()),
        serde_json::json!({ "slot": "setup", "walk": walk }),
        turn,
        walk.at_ms,
    )?;
    Ok(())
}

/// A turn's setup draft applied once the turn is kept: the walk after it.
///
/// # Errors
///
/// Storage failures.
pub fn apply(state: &Arc<AppState>, act: &SetupAct, turn: &str, now: i64) -> AppResult<Walk> {
    let (walk, name) = read(state);
    let next = walk.unwrap_or_default().applied(act, now, name);
    keep(state, &next, Some(turn))?;
    Ok(next)
}

/// The card a turn's setup draft shows, from the walk before the turn: the
/// topic proposed, or the one after the topic skipped; none for a skip or
/// pause of the whole walk, or when nothing is left.
#[must_use]
pub fn card_for(
    state: &AppState,
    world: &super::world::World,
    act: &SetupAct,
) -> Option<super::dto::BotCard> {
    let (walk, name) = read(state);
    let shown = walk.unwrap_or_default().shown(act, world.now_ms, name)?;
    Some(super::setup::card(
        shown,
        super::setup::blocked(shown, world),
    ))
}

/// The walk as the window shows it.
#[must_use]
pub fn get_impl(state: &Arc<AppState>) -> BotSetupInfo {
    let (walk, name) = read(state);
    info(walk.as_ref(), name)
}

/// The offer was shown (Bot's empty state, or the wizard's Meet Bot
/// step): kept, so it is offered once either way (§5, §10).
///
/// # Errors
///
/// Storage failures.
pub fn offered_impl(state: &Arc<AppState>) -> AppResult<BotSetupInfo> {
    let (walk, name) = read(state);
    if walk.is_none() {
        let offered = Walk {
            state: BotSetupState::Offered,
            at_ms: now_ms(),
            ..Walk::default()
        };
        keep(state, &offered, None)?;
        return Ok(info(Some(&offered), name));
    }
    Ok(info(walk.as_ref(), name))
}

/// The user's click on a card: its topic done (its button opened the
/// flow) or skipped (Skip this).
///
/// # Errors
///
/// A topic that doesn't exist, an act that isn't `done` or `skip`;
/// storage failures.
pub fn mark_impl(state: &Arc<AppState>, topic_id: &str, act: &str) -> AppResult<BotSetupInfo> {
    let Some(topic) = topic(topic_id) else {
        return Err(AppError::Validation {
            subject: "setup",
            message: "unknown_topic".to_owned(),
        });
    };
    let (walk, name) = read(state);
    let walk = walk.unwrap_or_default();
    let now = now_ms();
    let next = match act {
        "done" => walk.marked_done(topic.id, now, name),
        "skip" => walk.applied(&SetupAct::SkipTopic(topic.id.to_owned()), now, name),
        _ => {
            return Err(AppError::Validation {
                subject: "setup",
                message: "unknown_act".to_owned(),
            });
        }
    };
    keep(state, &next, None)?;
    Ok(info(Some(&next), name))
}

/// Skip setup (a card's, or the offer's Not now): the whole walk.
///
/// # Errors
///
/// Storage failures.
pub fn skip_impl(state: &Arc<AppState>) -> AppResult<BotSetupInfo> {
    let (walk, name) = read(state);
    let next = walk
        .unwrap_or_default()
        .applied(&SetupAct::SkipAll, now_ms(), name);
    keep(state, &next, None)?;
    Ok(info(Some(&next), name))
}

/// Set up again (Settings): the walk forgotten, every version, so it
/// starts from the first topic (the window then asks Bot to begin).
///
/// # Errors
///
/// Storage failures.
pub fn again_impl(state: &Arc<AppState>) -> AppResult<BotSetupInfo> {
    let (walk, name) = read(state);
    if walk.is_some() {
        super::memory::forget(state, super::setup::KEY)?;
    }
    Ok(info(None, name))
}

/// AJ-E3871: the walk as the window shows it.
///
/// # Errors
///
/// As [`get_impl`] (none).
#[tauri::command]
pub async fn bot_setup_get(state: tauri::State<'_, Arc<AppState>>) -> AppResult<BotSetupInfo> {
    crate::ipc::blocking(state.inner(), "Bot setup", |state| Ok(get_impl(state))).await
}

/// AJ-E3871: the offer was shown; kept so it is offered once.
///
/// # Errors
///
/// As [`offered_impl`].
#[tauri::command]
pub async fn bot_setup_offered(state: tauri::State<'_, Arc<AppState>>) -> AppResult<BotSetupInfo> {
    crate::ipc::blocking(state.inner(), "Bot setup", offered_impl).await
}

/// AJ-E3871: a card's click: its topic `done` or `skip`.
///
/// # Errors
///
/// As [`mark_impl`].
#[tauri::command]
pub async fn bot_setup_mark(
    state: tauri::State<'_, Arc<AppState>>,
    topic: String,
    act: String,
) -> AppResult<BotSetupInfo> {
    crate::ipc::blocking(state.inner(), "Bot setup", move |state| {
        mark_impl(state, &topic, &act)
    })
    .await
}

/// AJ-E3871: Skip setup.
///
/// # Errors
///
/// As [`skip_impl`].
#[tauri::command]
pub async fn bot_setup_skip(state: tauri::State<'_, Arc<AppState>>) -> AppResult<BotSetupInfo> {
    crate::ipc::blocking(state.inner(), "Bot setup", skip_impl).await
}

/// AJ-E3871: Set up again.
///
/// # Errors
///
/// As [`again_impl`].
#[tauri::command]
pub async fn bot_setup_again(state: tauri::State<'_, Arc<AppState>>) -> AppResult<BotSetupInfo> {
    crate::ipc::blocking(state.inner(), "Bot setup", again_impl).await
}
