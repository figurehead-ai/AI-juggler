//! AJ-E1702: pools — the user groups sessions, names the groups, and says
//! who leads. AJ-E1703: each pool's context cards ([`cards`]).
//!
//! - The user owns every pool: these commands are the only way to change
//!   pools, members, roles and access levels, and only the app's UI calls
//!   them (D-28).
//!   Nothing an agent runs can reach them.
//! - D-33: each project has its own default pool, "`<project>` · all
//!   sessions", holding every session of that project on any account;
//!   sessions with no project are in "No project · all sessions". A
//!   default pool always exists and can't be renamed or deleted, so its
//!   level, rules and hop limit are set per project.
//! - A pool can be for one project; a session from elsewhere is refused.
//! - Pool operations only read and write the pool tables. They never
//!   start, stop or type into a session (`tests/pools.rs` holds that).
//! - What they answer never grows with the history (I6): the pools with
//!   their counts and the working set's places; a pool's members come a
//!   page at a time ([`members`]).

pub mod access;
pub mod across_macs;
pub mod canvas;
pub mod canvas_words;
pub mod cards;
pub mod commands;
pub mod dto;
pub mod lead_next;
pub mod members;
pub mod model;
pub mod said;
pub mod sign_in;
pub mod switching;
pub mod watched;

use std::collections::HashMap;
use std::sync::Arc;

use crate::commands::lock_storage_arc;
use crate::error::{AppError, AppResult};
use crate::state::AppState;
pub use dto::{
    AccessInfo, AgentRuleInfo, CanvasEdgeInfo, CardField, ContextCard, NodeAskInfo,
    NodePositionInfo, PendingInfo, PoolCanvasInfo, PoolCards, PoolInfo, PoolMemberInfo,
    PoolMemberRow, PoolPreviewInfo, PoolsInfo, StreamLineInfo,
};
use juggler_core::model::{ProjectId, SessionId};
use juggler_core::storage::{
    MemberRef, Pool, PoolKind, PoolRole, Scope, Storage, default_pool_name,
};

/// The longest pool name accepted (a name, not a note).
const NAME_MAX: usize = 48;

/// A pool name, trimmed, or a refusal in words. `except` is the pool
/// being renamed (its own name is fine).
fn checked_name(storage: &Storage, name: &str, except: Option<&str>) -> AppResult<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::Refused("Give the pool a name".to_owned()));
    }
    if name.chars().count() > NAME_MAX {
        return Err(AppError::Refused(format!(
            "A pool's name is at most {NAME_MAX} characters"
        )));
    }
    let lower = name.to_lowercase();
    let projects = project_names(storage)?;
    if let Some(other) = storage
        .pools()
        .list()?
        .into_iter()
        .map(|pool| (pool.id.clone(), shown_name(&pool, &projects)))
        .find(|(id, shown)| Some(id.as_str()) != except && shown.to_lowercase() == lower)
    {
        return Err(AppError::Refused(format!(
            "There's already a pool called “{}” — pick another name",
            other.1
        )));
    }
    Ok(name.to_owned())
}

/// A pool that isn't deleted, or a refusal in words.
fn live_pool(storage: &Storage, pool_id: &str) -> AppResult<juggler_core::storage::Pool> {
    storage
        .pools()
        .get(pool_id)
        .map_err(|_| AppError::Refused("That pool isn't there any more".to_owned()))
}

/// Each project's name as it is now, by id.
fn project_names(storage: &Storage) -> AppResult<HashMap<String, String>> {
    Ok(storage
        .projects()
        .list()?
        .into_iter()
        .map(|project| (project.id.as_str().to_owned(), project.name))
        .collect())
}

/// A pool's name on screen: the user's for theirs; for a default pool,
/// its project's name now (a renamed project renames it) and what it is.
fn shown_name(pool: &Pool, projects: &HashMap<String, String>) -> String {
    match pool.kind {
        PoolKind::User => pool.name.clone(),
        PoolKind::Default => default_pool_name(pool.project.as_ref().map(|project| {
            projects
                .get(project.as_str())
                .map_or(pool.name.as_str(), String::as_str)
        })),
    }
}

/// The pools that aren't deleted, each with its name on screen, in the
/// UI's order: the user's (oldest first), then each project's default
/// pool (by name, "No project" last). Never reads a session: what looks
/// a pool up by its id (its name, its project) reads this.
///
/// # Errors
///
/// Returns the typed [`AppError`] on storage failures.
pub fn shown_pools(storage: &Storage) -> AppResult<Vec<(Pool, String)>> {
    let projects = project_names(storage)?;
    let mut listed: Vec<(Pool, String)> = storage
        .pools()
        .list()?
        .into_iter()
        .map(|pool| {
            let name = shown_name(&pool, &projects);
            (pool, name)
        })
        .collect();
    told_apart(storage, &mut listed)?;
    listed.sort_by_key(|(pool, name)| match pool.kind {
        PoolKind::User => (0, pool.created_at, String::new()),
        PoolKind::Default if pool.project.is_none() => (2, 0, String::new()),
        PoolKind::Default => (1, 0, name.to_lowercase()),
    });
    Ok(listed)
}

/// A pool as the Pools screen reads it: its name on screen, how many
/// sessions its card counts, and whether the screen lists it.
#[derive(Debug, Clone)]
pub struct OnScreen {
    /// The pool.
    pub pool: Pool,
    /// Its name on screen ([`shown_pools`]).
    pub name: String,
    /// The sessions its card counts (archived ones aside, watched ones in).
    pub members: u32,
    /// The Pools screen lists it ([`is_listed`]).
    pub listed: bool,
}

/// 0.5.11 (the maintainer's ruling: Bot's counts match the screens): the
/// one read behind the Pools screen's list ([`pools_info`], the
/// `pools_list` command) and Bot's ([`listed_pools`], [`pools_on_screen`]):
/// every pool that isn't deleted, in the screen's order, each saying
/// whether the screen lists it.
fn on_screen(storage: &Storage, counted: &Members) -> AppResult<Vec<OnScreen>> {
    Ok(shown_pools(storage)?
        .into_iter()
        .map(|(pool, name)| {
            let members = counted.of(&pool.id);
            OnScreen {
                listed: is_listed(&pool, members),
                members,
                name,
                pool,
            }
        })
        .collect())
}

/// Every pool as the Pools screen reads it ([`on_screen`]): what a look-up
/// by name reads (a pool the screen doesn't list is found only by its
/// name, never listed or counted).
///
/// # Errors
///
/// Returns the typed [`AppError`] on storage failures.
pub fn pools_on_screen(storage: &Storage) -> AppResult<Vec<OnScreen>> {
    on_screen(storage, &Members::read(storage)?)
}

/// 0.5.6 (finding 4a): the pools the Pools screen lists, the one rule
/// Bot and the screen share ([`on_screen`]): the user's own pools, and a
/// project's pool only while it holds a session (archived ones aside) or
/// a watched session. Each project's "· all sessions" pool exists from
/// the start, so a Mac with 82 projects has 82 of them, empty; the
/// screen never showed those, and Bot counted them ("82 pools"). 0.5.11:
/// Bot's pools are these alone; a pool looked up by its id (a task's, a
/// session's) still reads [`shown_pools`].
///
/// # Errors
///
/// Returns the typed [`AppError`] on storage failures.
pub fn listed_pools(storage: &Storage) -> AppResult<Vec<(Pool, String)>> {
    Ok(pools_on_screen(storage)?
        .into_iter()
        .filter(|p| p.listed)
        .map(|p| (p.pool, p.name))
        .collect())
}

/// Whether a pool with `members` sessions is listed ([`listed_pools`]).
#[must_use]
pub fn is_listed(pool: &Pool, members: u32) -> bool {
    pool.kind == PoolKind::User || members > 0
}

/// Each pool's sessions as its card counts them: its sessions, archived
/// ones aside, and the sessions it watches.
struct Members {
    memberships: Arc<juggler_core::pools::Memberships>,
    tally: members::Tally,
    watched: HashMap<String, u32>,
}

impl Members {
    fn read(storage: &Storage) -> AppResult<Self> {
        let memberships = members::memberships(storage)?;
        Ok(Self {
            tally: members::Tally::read(storage, &memberships)?,
            watched: watched::counts(storage)?,
            memberships,
        })
    }

    fn of(&self, pool_id: &str) -> u32 {
        self.tally.members(pool_id) + self.watched.get(pool_id).copied().unwrap_or(0)
    }
}

/// Two projects' default pools with one name (two folders called `app`)
/// are told apart by the folders each project is in, as few as tell them
/// apart: "app · all sessions (in work)", "egret · all sessions (in
/// lab12/.wt)" (the 0.2 walk, F10: three pairs of identical names). The
/// user's own pools keep their names (a name is refused when taken).
fn told_apart(storage: &Storage, listed: &mut [(Pool, String)]) -> AppResult<()> {
    use std::fmt::Write as _;
    let mut groups: HashMap<String, Vec<usize>> = HashMap::new();
    for (at, (pool, name)) in listed.iter().enumerate() {
        if pool.kind == PoolKind::Default && pool.project.is_some() {
            groups.entry(name.to_lowercase()).or_default().push(at);
        }
    }
    groups.retain(|_, members| members.len() > 1);
    if groups.is_empty() {
        return Ok(());
    }
    // Each project's folders above it, nearest first.
    let above: HashMap<String, Vec<String>> = storage
        .projects()
        .list()?
        .into_iter()
        .map(|project| {
            let folders = project
                .root
                .ancestors()
                .skip(1)
                .filter_map(|folder| folder.file_name())
                .map(|folder| folder.to_string_lossy().into_owned())
                .collect();
            (project.id.as_str().to_owned(), folders)
        })
        .collect();
    for members in groups.values() {
        let folders: Vec<&[String]> = members
            .iter()
            .map(|at| {
                listed[*at]
                    .0
                    .project
                    .as_ref()
                    .and_then(|project| above.get(project.as_str()))
                    .map_or(&[][..], Vec::as_slice)
            })
            .collect();
        let deepest = folders.iter().map(|list| list.len()).max().unwrap_or(0);
        // The fewest folders that tell every one apart (all, at most).
        let depth = (1..=deepest)
            .find(|depth| {
                let mut said = std::collections::HashSet::new();
                folders
                    .iter()
                    .all(|list| said.insert(where_words(list, *depth)))
            })
            .unwrap_or(deepest);
        for (at, list) in members.iter().zip(folders) {
            if !list.is_empty() {
                let _ = write!(listed[*at].1, " (in {})", where_words(list, depth));
            }
        }
    }
    Ok(())
}

/// The `depth` nearest folders above a project, outermost first
/// ("lab12/.wt").
fn where_words(above: &[String], depth: usize) -> String {
    let mut parts: Vec<&str> = above.iter().take(depth).map(String::as_str).collect();
    parts.reverse();
    parts.join("/")
}

/// One pool that isn't deleted, with its name on screen (as the list says
/// it, told apart from a namesake).
///
/// # Errors
///
/// [`AppError::Refused`] for a pool that isn't there; storage failures.
pub fn named_pool(storage: &Storage, pool_id: &str) -> AppResult<(Pool, String)> {
    let pool = live_pool(storage, pool_id)?;
    let name = shown_pools(storage)?
        .into_iter()
        .find(|(listed, _)| listed.id == pool.id)
        .map_or_else(|| shown_name(&pool, &HashMap::new()), |(_, name)| name);
    Ok((pool, name))
}

/// Each pool's name on screen, by id.
///
/// # Errors
///
/// Returns the typed [`AppError`] on storage failures.
pub fn pool_names(storage: &Storage) -> AppResult<HashMap<String, String>> {
    Ok(shown_pools(storage)?
        .into_iter()
        .map(|(pool, name)| (pool.id, name))
        .collect())
}

/// Builds what the UI holds of the pools: every pool with its level,
/// rules and how many sessions it holds, and the places of the working
/// set's sessions that aren't their project's default (bounded by what
/// the rail holds, never the whole history: [`members`]).
///
/// # Errors
///
/// Returns the typed [`AppError`] on storage failures.
pub fn pools_info(storage: &Storage) -> AppResult<PoolsInfo> {
    let counted = Members::read(storage)?;
    let mut pools = Vec::new();
    for OnScreen {
        pool,
        name,
        members,
        listed,
    } in on_screen(storage, &counted)?
    {
        let (access, rules) = access::info(storage, &pool.id)?;
        pools.push(PoolInfo {
            name,
            // How many projects its sessions come from (D-33).
            scopes: counted.tally.scopes(&pool.id),
            members,
            listed,
            kind: pool.kind.as_str().to_owned(),
            project_id: pool.project.map(|project| project.as_str().to_owned()),
            access,
            rules,
            spans_macs: pool.spans_macs,
            scope_all: pool.scope == Scope::Every,
            scope: match &pool.scope {
                Scope::Every => Vec::new(),
                Scope::These(projects) => projects
                    .iter()
                    .map(|project| project.as_ref().map(|id| id.as_str().to_owned()))
                    .collect(),
            },
            sealed: pool.sealed,
            skip_held: pool.skip_held,
            id: pool.id,
        });
    }
    Ok(PoolsInfo {
        pools,
        placements: members::placements(storage, &counted.memberships)?,
    })
}

/// Every pool, and the working set's places.
///
/// # Errors
///
/// Returns the typed [`AppError`] on storage failures.
pub fn pools_list_impl(state: &Arc<AppState>) -> AppResult<PoolsInfo> {
    listed(state, lock_storage_arc(state)?)
}

/// [`pools_info`], each pool counting every session it holds: the ones
/// AI Juggler stores and the ones in the user's own Desktop and CLI apps
/// (0.5.7: one count, however a session started, as the relation counts
/// say it). Lets go of `storage` before reading the counts' cache.
///
/// # Errors
///
/// Returns the typed [`AppError`] on storage failures.
pub fn listed(
    state: &Arc<AppState>,
    storage: crate::held::HeldGuard<'_, Storage>,
) -> AppResult<PoolsInfo> {
    let mut info = pools_info(&storage)?;
    drop(storage);
    let ids: Vec<&str> = info.pools.iter().map(|pool| pool.id.as_str()).collect();
    // A count that can't be read leaves the stored members as they are.
    let outside = super::relations::outside_pool_members(state, &ids).unwrap_or_default();
    for pool in &mut info.pools {
        if let Some(more) = outside.get(&pool.id) {
            pool.members = pool.members.saturating_add(*more);
            pool.listed = pool.listed || pool.members > 0;
        }
    }
    Ok(info)
}

/// Makes a pool, optionally for one project.
///
/// # Errors
///
/// [`AppError::Refused`] for an empty, too long or taken name, or an
/// unknown project; storage failures otherwise.
pub fn pool_create_impl(
    state: &Arc<AppState>,
    name: &str,
    project_id: Option<&str>,
) -> AppResult<PoolsInfo> {
    let storage = lock_storage_arc(state)?;
    let name = checked_name(&storage, name, None)?;
    let project = match project_id {
        Some(id) => {
            let project = ProjectId::new(id);
            storage
                .projects()
                .get(&project)
                .map_err(|_| AppError::Refused("That project isn't there any more".to_owned()))?;
            Some(project)
        }
        None => None,
    };
    storage.pools().create(&name, project.as_ref())?;
    super::relations::changed(state, super::relations::Change::PoolsChanged);
    listed(state, storage)
}

/// Renames a pool (a project's default pool keeps its name: the
/// project's).
///
/// # Errors
///
/// [`AppError::Refused`] for the default pool, a bad name or a missing
/// pool.
pub fn pool_rename_impl(state: &Arc<AppState>, pool_id: &str, name: &str) -> AppResult<PoolsInfo> {
    let storage = lock_storage_arc(state)?;
    let pool = live_pool(&storage, pool_id)?;
    if pool.kind == PoolKind::Default {
        return Err(AppError::Refused(format!(
            "“{}” keeps its name: rename its project instead",
            shown_name(&pool, &project_names(&storage)?)
        )));
    }
    let name = checked_name(&storage, name, Some(pool_id))?;
    storage.pools().rename(pool_id, &name)?;
    listed(state, storage)
}

/// Deletes a pool; its sessions go back to their projects' default
/// pools. Nothing else changes: the sessions keep running as they were.
///
/// # Errors
///
/// [`AppError::Refused`] for the default pool or a missing pool.
pub fn pool_delete_impl(state: &Arc<AppState>, pool_id: &str) -> AppResult<PoolsInfo> {
    let storage = lock_storage_arc(state)?;
    let pool = live_pool(&storage, pool_id)?;
    if pool.kind == PoolKind::Default {
        return Err(AppError::Refused(format!(
            "“{}” can't be deleted — it holds every session of its project that isn't in another pool",
            shown_name(&pool, &project_names(&storage)?)
        )));
    }
    storage.pools().delete(pool_id)?;
    // Its holds and notices close with it (the delete's own words: its
    // sessions go back, its messages and tasks stay as history), so Needs
    // you keeps nothing of it (the rc32 walk).
    storage.messages().close_with_pool(pool_id)?;
    storage.tasks().close_needs_of_pool(pool_id)?;
    super::relations::changed(state, super::relations::Change::PoolsChanged);
    super::relations::changed(state, super::relations::Change::MessagesChanged);
    super::relations::changed(state, super::relations::Change::TasksChanged);
    state.messages.notify(pool_id);
    state.tasks.notify(pool_id);
    listed(state, storage)
}

/// The session's member ref now, and every active row that stands for
/// the same member (its own, a row from before it switched).
pub(super) fn member_of(
    storage: &Storage,
    session: &SessionId,
) -> AppResult<(MemberRef, Vec<MemberRef>)> {
    let works = storage.switch_graph().works_by_session()?;
    let member = MemberRef::of_session(session, works.get(session));
    let replaces = storage
        .pools()
        .members()?
        .into_iter()
        .map(|row| row.member)
        .filter(|row| row.anchor(&works) == member)
        .collect();
    Ok((member, replaces))
}

/// Moves a session into a pool, as a member (0.3's move: it leaves the
/// pools it was named in). A pool takes only the sessions its scope holds
/// (D-62 decision 8), and none a sealed pool holds.
///
/// # Errors
///
/// [`AppError::Refused`] for a session its scope doesn't hold or a sealed
/// pool holds; for a missing session or pool too.
pub fn pool_move_impl(
    state: &Arc<AppState>,
    session_id: &str,
    pool_id: &str,
) -> AppResult<PoolsInfo> {
    let storage = lock_storage_arc(state)?;
    let session = SessionId::new(session_id);
    let pool = live_pool(&storage, pool_id)?;
    model::may_join(&storage, &pool, &session)?;
    let (member, replaces) = member_of(&storage, &session)?;
    storage
        .pools()
        .place(&member, &replaces, &pool.id, PoolRole::Member)?;
    model::membership_step(state, "moved", &pool.id, &member, Some(PoolRole::Member));
    listed(state, storage)
}

/// Sets a session's role in `pool_id` (else the pool it's shown in
/// first). D-62: its rows in its other pools stay.
///
/// # Errors
///
/// [`AppError::Validation`] for an unknown role; [`AppError::Refused`]
/// for a missing session or one that isn't in that pool.
pub fn pool_set_role_impl(
    state: &Arc<AppState>,
    session_id: &str,
    role: &str,
    pool_id: Option<&str>,
) -> AppResult<PoolsInfo> {
    let role = PoolRole::parse(role).ok_or_else(|| AppError::Validation {
        subject: "role",
        message: format!("{role} isn't a role (lead, member, reviewer or observer)"),
    })?;
    let storage = lock_storage_arc(state)?;
    let session = SessionId::new(session_id);
    let resolution = members::resolution_of(&storage, &session)?
        .ok_or_else(|| AppError::Refused("That session isn't there any more".to_owned()))?;
    let place = match pool_id {
        Some(pool_id) => resolution.in_pool(pool_id),
        None => resolution.primary(),
    }
    .ok_or_else(|| AppError::Refused("That session isn't in this pool any more".to_owned()))?;
    let pool_id = place.pool_id.clone();
    let (member, replaces) = member_of(&storage, &session)?;
    let here: Vec<MemberRef> = storage
        .pools()
        .members()?
        .into_iter()
        .filter(|row| row.pool_id == pool_id && replaces.contains(&row.member))
        .map(|row| row.member)
        .collect();
    // Named on its own here, with this role (its own level kept).
    let level = place
        .level
        .clone()
        .filter(|_| place.via() == juggler_core::storage::MemberKind::Session);
    storage
        .pools()
        .join(&pool_id, &member, &here, role, level.as_ref())?;
    if role == PoolRole::Lead {
        // AJ-E3011: a Lead picked by hand ends the wait for a next one.
        lead_next::picked(&storage, &pool_id)?;
    }
    let step = if role == PoolRole::Lead {
        "lead"
    } else {
        "role"
    };
    model::membership_step(state, step, &pool_id, &member, Some(role));
    listed(state, storage)
}

/// D-32: lets a pool span the user's paired Macs, or not.
///
/// # Errors
///
/// [`AppError::Refused`] for a missing pool.
pub fn pool_set_spans_macs_impl(
    state: &Arc<AppState>,
    pool_id: &str,
    spans: bool,
) -> AppResult<PoolsInfo> {
    let storage = lock_storage_arc(state)?;
    live_pool(&storage, pool_id)?;
    storage.pools().set_spans_macs(pool_id, spans)?;
    drop(storage);
    // AJ-E1705 R3: its rules go out now, or its withdrawal does and
    // nothing it queued is sent: switching off stops it at once.
    crate::link::publish_pools(state);
    listed(state, lock_storage_arc(state)?)
}
