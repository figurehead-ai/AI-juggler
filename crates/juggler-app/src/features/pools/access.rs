//! D-28: what agents may do in each pool.
//!
//! - The user sets each pool's level and takes back rules, in the app;
//!   those are the only writes here, and only the app's own commands call
//!   them. An agent's request goes through [`allowed`] alone, which only
//!   decides (and writes the audit).
//! - Above the level is an ask: the user answers it with [`answer_impl`]
//!   (Allow once, Always allow in this pool, Deny); from the second
//!   identical approval the ask offers the rule.
//!
//! The hard lines are in what this module can't do: no action in the
//! catalog changes a pool, a level or a rule, starts a session, picks an
//! account or reads a credential (`tests/pools.rs` checks the source).

use std::collections::BTreeSet;
use std::sync::Arc;

use juggler_core::agent_access::{AccessLevel, AgentAction, Decision};
use juggler_core::model::SessionId;
use juggler_core::storage::{PoolRole, Storage};

use super::{AccessInfo, AgentRuleInfo, PoolsInfo, listed};
use crate::commands::lock_storage_arc;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// D-62 decision 12: `pool`'s access as a member at its own `level` sees
/// it (the pool's hop limit and stop-all stay).
#[must_use]
pub fn at_level(pool: &AccessInfo, own: &juggler_core::storage::MemberLevel) -> AccessInfo {
    let level = AccessLevel::parse(&own.level).unwrap_or(AccessLevel::Read);
    let custom = own
        .custom_actions
        .split(',')
        .filter_map(AgentAction::parse)
        .collect();
    let allowed = level.actions(&custom);
    AccessInfo {
        level: level.as_str().to_owned(),
        actions: AgentAction::ALL
            .into_iter()
            .filter(|action| allowed.contains(action))
            .map(|action| action.as_str().to_owned())
            .collect(),
        hop_limit: pool.hop_limit,
        delivery_stopped: pool.delivery_stopped,
    }
}

/// A pool's level and rules, as the app shows them.
///
/// # Errors
///
/// Storage failures.
pub fn info(storage: &Storage, pool_id: &str) -> AppResult<(AccessInfo, Vec<AgentRuleInfo>)> {
    let access = storage.agent_access().access(pool_id)?;
    let level = access.level.unwrap_or(AccessLevel::Read);
    let allowed = level.actions(&access.custom);
    let rules = storage
        .agent_access()
        .rules(Some(pool_id))?
        .into_iter()
        .map(|rule| AgentRuleInfo {
            id: rule.id,
            pool_id: rule.pool_id,
            action: rule.action.as_str().to_owned(),
            created_at: rule.created_at,
            made_by: rule.made_by,
        })
        .collect();
    Ok((
        AccessInfo {
            level: level.as_str().to_owned(),
            actions: AgentAction::ALL
                .into_iter()
                .filter(|action| allowed.contains(action))
                .map(|action| action.as_str().to_owned())
                .collect(),
            hop_limit: access.hop_limit,
            delivery_stopped: access.delivery_stopped,
        },
        rules,
    ))
}

fn action_of(word: &str) -> AppResult<AgentAction> {
    AgentAction::parse(word).ok_or_else(|| AppError::Validation {
        subject: "action",
        message: format!("{word} isn't something an agent can do"),
    })
}

/// The user sets a pool's level; `actions` is the Custom set (ignored
/// for a named level).
///
/// # Errors
///
/// [`AppError::Validation`] for an unknown level or action;
/// [`AppError::Refused`] for a missing pool.
pub fn set_level_impl(
    state: &Arc<AppState>,
    pool_id: &str,
    level: &str,
    actions: &[String],
) -> AppResult<PoolsInfo> {
    let level = AccessLevel::parse(level).ok_or_else(|| AppError::Validation {
        subject: "level",
        message: format!("{level} isn't a level (read, work together, full or custom)"),
    })?;
    let custom: BTreeSet<AgentAction> = actions
        .iter()
        .map(|word| action_of(word))
        .collect::<AppResult<_>>()?;
    let storage = lock_storage_arc(state)?;
    storage
        .agent_access()
        .set_level(pool_id, level, &custom)
        .map_err(|_| AppError::Refused("That pool isn't there any more".to_owned()))?;
    listed(state, storage)
}

/// D-29: the user sets a pool's hop limit and its delivery stop-all.
///
/// # Errors
///
/// [`AppError::Refused`] for a hop limit out of range or a missing pool.
pub fn set_delivery_impl(
    state: &Arc<AppState>,
    pool_id: &str,
    hop_limit: u32,
    stopped: bool,
) -> AppResult<PoolsInfo> {
    let storage = lock_storage_arc(state)?;
    storage
        .agent_access()
        .set_delivery(pool_id, hop_limit, stopped)
        .map_err(|error| match error {
            juggler_core::error::CoreError::Validation { .. } => {
                AppError::Refused("A hop limit is 1 to 20".to_owned())
            }
            _ => AppError::Refused("That pool isn't there any more".to_owned()),
        })?;
    listed(state, storage)
}

/// The user takes back an "always allow" rule.
///
/// # Errors
///
/// [`AppError::Refused`] for a rule that's gone already.
pub fn revoke_impl(state: &Arc<AppState>, rule_id: i64) -> AppResult<PoolsInfo> {
    let storage = lock_storage_arc(state)?;
    storage
        .agent_access()
        .revoke(rule_id)
        .map_err(|_| AppError::Refused("That rule isn't there any more".to_owned()))?;
    listed(state, storage)
}

/// The user's answer to an agent's ask: `once` (counted: the next
/// identical ask offers a rule), `always` (a rule for this action in this
/// pool) or `deny` (nothing is kept).
///
/// # Errors
///
/// [`AppError::Validation`] for an unknown action or answer;
/// [`AppError::Refused`] for a missing pool.
pub fn answer_impl(
    state: &Arc<AppState>,
    pool_id: &str,
    action: &str,
    answer: &str,
) -> AppResult<PoolsInfo> {
    let action = action_of(action)?;
    let storage = lock_storage_arc(state)?;
    let repo = storage.agent_access();
    if repo.access(pool_id)?.level.is_none() {
        return Err(AppError::Refused(
            "That pool isn't there any more".to_owned(),
        ));
    }
    match answer {
        "once" => repo.allow_once(pool_id, action)?,
        "always" => {
            repo.always_allow(pool_id, action)?;
        }
        "deny" => {}
        other => {
            return Err(AppError::Validation {
                subject: "answer",
                message: format!("{other} isn't an answer (once, always or deny)"),
            });
        }
    }
    listed(state, storage)
}

/// The one decision point for an agent's request (D-28): may the agent in
/// `session_id` do `action` in `pool_id`? It is a member when its session
/// is in that pool; an observer may only read without an ask. `hop` is a
/// delivery's thread hop (D-29: the pool's limit pauses it; its stop-all
/// denies it). Every request is audited. A failure to decide is a deny,
/// never an allow.
#[must_use]
pub fn allowed(
    state: &Arc<AppState>,
    session_id: &str,
    pool_id: &str,
    action: AgentAction,
    hop: Option<u32>,
) -> Decision {
    let Ok(storage) = lock_storage_arc(state) else {
        return Decision::Deny;
    };
    // D-62: a member of any of its pools; its place in this one decides,
    // at its own level where its member carries one.
    let resolution = super::members::resolution_of(&storage, &SessionId::new(session_id))
        .ok()
        .flatten();
    let place = resolution
        .as_ref()
        .and_then(|resolution| resolution.in_pool(pool_id));
    let observer = place.is_some_and(|place| place.role == PoolRole::Observer);
    storage
        .agent_access()
        .allowed_at(
            pool_id,
            &format!("session:{session_id}"),
            (place.is_some(), observer),
            place.and_then(|place| place.level.as_ref()),
            action,
            hop,
        )
        .unwrap_or(Decision::Deny)
}
