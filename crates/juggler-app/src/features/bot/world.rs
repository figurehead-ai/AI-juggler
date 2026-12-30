//! What Bot looks things up in (ADR-0034 §6.2): AI Juggler's own read
//! models, read once per question into rows: sessions (AI Juggler's, their
//! state as the rail reads it; and, 0.5.2 G45, the conversation-index ones,
//! from the conversation index, `sessions::seen`), tasks (the tasks store, with their pools)
//! and Accounts (the room the usage pipeline shows). Read-only: nothing
//! here writes, sends, switches or stops anything, and no transcript is
//! read. Agent-written names pass the guard ([`super::guard`]).

use std::collections::HashMap;
use std::hash::BuildHasher;
use std::sync::Arc;

use juggler_core::storage::TaskQuery;
use juggler_core::tasks::TaskStatus;

use super::dto::{BotRowInfo, BotRowKind, BotState};
use super::guard::guard_name;
use crate::error::{AppError, AppResult};
use crate::features::sessions::shown;
use crate::state::AppState;

/// The records, read now.
#[derive(Clone, Debug, Default)]
pub struct World {
    /// Now, epoch ms.
    pub now_ms: i64,
    /// Local time minus UTC, hours.
    pub offset_hours: i64,
    /// Every session the sessions read model holds, then (0.5.2 G45) the
    /// conversation-index sessions that the window's working set
    /// holds (`sessions::seen::outside`).
    pub sessions: Vec<BotRowInfo>,
    /// The tasks, newest first (the newest [`TASKS_READ`]).
    pub tasks: Vec<BotRowInfo>,
    /// 0.5.6: how many tasks there are beyond those read (a count of every
    /// task adds them; the Tasks screen's own column counts are its source).
    pub tasks_beyond: u32,
    /// Every Account, with its room.
    pub accounts: Vec<BotRowInfo>,
    /// What the guard removed from the records' names (for the echo check).
    pub removed: Vec<String>,
    /// 0.5.5 J16: every project the user hasn't forgotten, by name, for a
    /// count ([`super::count`]).
    pub projects: Vec<Named>,
    /// 0.5.5 J16: every pool, as a row its link opens, for a count.
    pub pools: Vec<BotRowInfo>,
    /// 0.5.5 J16, J21: what a question counts beyond the records (the
    /// user's Apps, watches, reminders, moves, processes, paired Macs),
    /// read only for a question that counts it ([`listed`]), `None` until
    /// then.
    pub listed: Option<Listed>,
}

/// 0.5.5 J16, J21: a count read from its own page's source: how many,
/// and their names where the page names them.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    /// What was counted.
    pub of: super::count::Of,
    /// How many.
    pub total: u32,
    /// Their names, through the guard (none where only a number is kept).
    pub names: Vec<String>,
    /// Processes only: how many are stuck or left behind (the Processes
    /// page's to-clean count: left behind or didn't stop).
    pub stuck: u32,
    /// Processes only: of `stuck`, how many were left behind and how many
    /// didn't stop (J22's follow-up: said apart, never as "stuck").
    pub left_behind: u32,
    /// Processes only: see `left_behind`.
    pub didnt_stop: u32,
    /// J22's follow-up (which and when answered with a list): the record
    /// that changed last and when, where the kind keeps a time (a move, a
    /// watch, a reminder, an App by its newest session); `None` where it
    /// keeps none.
    pub newest: Option<(String, i64)>,
    /// 0.5.5 J22: Apps only: each as a row an answer cites and links (its
    /// page), in `names`' order.
    pub rows: Vec<BotRowInfo>,
}

/// A thing counted by its name only (a project, an App): no row of its
/// own in Bot's answers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Named {
    /// Its id.
    pub id: String,
    /// Its name, through the guard.
    pub name: String,
}

/// The longest name a row keeps, in characters.
pub const NAME_MAX: usize = 300;

/// The most tasks read for one question.
pub const TASKS_READ: u32 = 400;

impl World {
    /// A project's name, from any row in it.
    #[must_use]
    pub fn project_name(&self, id: &str) -> Option<String> {
        self.sessions
            .iter()
            .chain(&self.tasks)
            .find(|r| r.project_id.as_deref() == Some(id))
            .and_then(|r| r.project.clone())
    }

    /// A pool's name, from any task in it.
    #[must_use]
    pub fn pool_name(&self, id: &str) -> Option<String> {
        self.tasks
            .iter()
            .find(|r| r.pool_id.as_deref() == Some(id))
            .and_then(|r| r.pool.clone())
    }

    /// The rows whose names may be said: every Account, session, task and
    /// pool the guard didn't hide.
    pub fn named_rows(&self) -> impl Iterator<Item = &BotRowInfo> {
        self.accounts
            .iter()
            .chain(&self.sessions)
            .chain(&self.tasks)
            .chain(&self.pools)
            .filter(|row| !row.name_hidden)
    }

    /// Every row, by kind and id.
    #[must_use]
    pub fn find(&self, kind: BotRowKind, id: &str) -> Option<&BotRowInfo> {
        let rows = match kind {
            BotRowKind::Session => &self.sessions,
            BotRowKind::Task => &self.tasks,
            BotRowKind::Account => &self.accounts,
            BotRowKind::Pool => &self.pools,
            // Memories aren't records the world reads (bot::memory does);
            // an App or a project is a count's row, read again with it.
            BotRowKind::Memory | BotRowKind::FeedItem | BotRowKind::App | BotRowKind::Project => {
                return None;
            }
        };
        rows.iter().find(|row| row.id == id)
    }
}

/// A session's state from its status word.
#[must_use]
pub fn session_state(status: &str) -> Option<BotState> {
    Some(match status {
        "starting" | "running" => BotState::Working,
        "waiting_user" => BotState::AsksYou,
        "stuck" => BotState::Stuck,
        "quota_blocked" => BotState::Limit,
        "finished" => BotState::Finished,
        "stopped" | "handed_over" => BotState::Ended,
        "failed" => BotState::Failed,
        _ => return None,
    })
}

/// A task's state from its status.
#[must_use]
pub const fn task_state(status: TaskStatus) -> BotState {
    match status {
        TaskStatus::Ready => BotState::Ready,
        TaskStatus::InProgress => BotState::Working,
        TaskStatus::InReview => BotState::InReview,
        TaskStatus::Blocked => BotState::Blocked,
        TaskStatus::Todo => BotState::Todo,
        TaskStatus::Done => BotState::Done,
        TaskStatus::Cancelled => BotState::Cancelled,
    }
}

pub(crate) fn empty_row(kind: BotRowKind, id: String, title: String) -> BotRowInfo {
    BotRowInfo {
        kind,
        id,
        title,
        name_hidden: false,
        state: None,
        at_ms: None,
        started_ms: None,
        provider: None,
        app_id: None,
        app_label: None,
        desktop: false,
        project: None,
        project_id: None,
        pool: None,
        pool_id: None,
        holder: None,
        files_changed: None,
        branch: None,
        used_percent: None,
        window: None,
        resets_at_ms: None,
        blocked_by: None,
        quote: None,
        then_state: None,
        gone: false,
        made_by_app: false,
        unlisted: None,
        about: None,
        memory_key: None,
        noticed: false,
        need: None,
        probably: false,
        windows: Vec::new(),
        used_note: None,
        sign_in: None,
        account_key: None,
        folders: Vec::new(),
        folder_names: Vec::new(),
    }
}

/// A name through the guard: the cleaned words, and whether it was all
/// an order; what was removed goes to `removed`.
pub(crate) fn guarded_into(name: &str, removed: &mut Vec<String>) -> (String, bool) {
    use juggler_core::storage::memory::SecretScan as _;
    // A name is cut to what a row shows before the guard reads it (the Bot
    // review's I3: no long text is read twice under the storage lock).
    let mut name: String = name.chars().take(NAME_MAX).collect();
    // D-160 (AJ-E3829): a key, token or password pasted into a prompt
    // that became a session's title never reaches any engine; names that
    // identify the user's things do (an on-device engine may see them).
    let secrets = crate::features::ai::memory::RedactionSecrets;
    if secrets.finds_secret(&name) {
        name = secrets.mask(&name);
    }
    let guarded = guard_name(&name);
    let hidden = !guarded.removed.is_empty() && guarded.cleaned.is_empty();
    removed.extend(guarded.removed);
    (guarded.cleaned, hidden)
}

/// A session row from the read model's row, at `now_ms`.
///
/// 0.5.2 G57: named by the one naming rule (`needs::session_name`, the
/// rail's: its label, its title's words, a telling branch, else its facts,
/// "web · started 2:54 AM"), never by its folder alone: an untitled
/// session was "web", its project's name, and Bot's answers read
/// "“web” is ended in project “web”".
#[must_use]
pub fn session_row<S: BuildHasher>(
    row: &crate::features::sessions::dto::InstanceInfo,
    projects: &HashMap<String, String, S>,
    now_ms: i64,
    removed: &mut Vec<String>,
) -> BotRowInfo {
    let raw = crate::features::notifications::needs::session_name(row, now_ms);
    let (title, name_hidden) = guarded_into(&raw, removed);
    // G18: D-117's one rule, Home's Needs you: the row's own need (seen
    // marks and the restarter's try counted) names its state ("may be
    // stuck" while its status still reads running).
    let need = row
        .need
        .as_deref()
        .and_then(crate::features::sessions::need::kind);
    let status = session_state(&row.status);
    // 0.5.2 G45 (G34's rule): while it runs, the state its tool itself
    // reports (its hooks, its protocol), as the rail reads it: an idle
    // session between turns is Idle, never "working" by its status.
    let exact = row
        .runtime
        .as_ref()
        .and_then(|runtime| runtime.state.as_deref())
        .filter(|_| status == Some(BotState::Working));
    let said = need.and_then(need_state);
    let state = match said {
        Some(state) => Some(state),
        // 0.5.2 G73: the rail's rule (`sessionItem`): its tool's own word
        // while it runs, a turn that ended Idle, an ask Asks you.
        None => match exact {
            Some("idle" | "done_review") => Some(BotState::Idle),
            Some("asks_you") => Some(BotState::AsksYou),
            Some("working") => Some(BotState::Working),
            Some("ended") => Some(BotState::Ended),
            _ => status,
        },
    };
    // 0.5.11: open by the one rule Home and the rail read
    // (`sessions::shown::session_open`): a parked session is Parked, never
    // open (it waits for its limit's reset), and one that rule calls
    // closed is in no open state of Bot's.
    // A state its need says stands: Needs you shows it so.
    let state = if row.parked.is_some() {
        Some(BotState::Parked)
    } else if said.is_some() {
        said
    } else {
        state.map(|s| {
            if super::check::OPEN.contains(&s) && !shown::session_open(row) {
                BotState::Ended
            } else {
                s
            }
        })
    };
    let at_ms = match state {
        Some(BotState::AsksYou | BotState::Stuck) => row
            .attention
            .as_ref()
            .map(|a| a.since_ms)
            .or(row.last_activity_ms),
        Some(BotState::Working) => Some(row.started_at_ms),
        _ => row
            .lifecycle_at_ms
            .or(row.last_activity_ms)
            .or(Some(row.started_at_ms)),
    };
    BotRowInfo {
        name_hidden,
        state,
        need,
        at_ms,
        started_ms: Some(row.started_at_ms),
        provider: Some(row.provider.clone()),
        app_id: row.app_id.clone(),
        app_label: Some(guarded_into(&row.account_label, removed).0).filter(|l| !l.is_empty()),
        desktop: row.kind == "desktop",
        project: row
            .project_id
            .as_ref()
            .and_then(|id| projects.get(id).cloned()),
        project_id: row.project_id.clone(),
        files_changed: row
            .git_dirty_count
            .and_then(|n| u32::try_from(n).ok())
            .filter(|&n| n > 0),
        // Every string from a record passes the guard, names included: an
        // agent can name a branch (the Bot review's M1).
        branch: row
            .git_branch
            .as_deref()
            .map(|b| guarded_into(b, removed).0)
            .filter(|b| !b.is_empty()),
        // 0.5.10 (AJ-E3886): the folder it signs in with, so the world
        // model links it to that folder's Account (`uses_account`).
        folders: row.account_id.clone().into_iter().collect(),
        ..empty_row(BotRowKind::Session, row.id.clone(), title)
    }
}

/// Each pool's name on screen and its project's id, by the pool's id.
type PoolNames<S> = HashMap<String, (String, Option<String>), S>;

/// Each pool's name on screen (through the guard) and its project's id.
fn pool_names(
    pools: impl IntoIterator<Item = (juggler_core::storage::Pool, String)>,
    removed: &mut Vec<String>,
) -> PoolNames<std::collections::hash_map::RandomState> {
    pools
        .into_iter()
        .map(|(p, shown)| {
            (
                p.id,
                (
                    guarded_into(&shown, removed).0,
                    p.project.map(|id| id.to_string()),
                ),
            )
        })
        .collect()
}

/// A task's row: its pool by the name on screen, its project, its need
/// by Home's rule.
fn task_row<S: BuildHasher, T: BuildHasher>(
    task: &juggler_core::storage::Task,
    (pools, projects): (&PoolNames<S>, &HashMap<String, String, T>),
    task_needs: &HashMap<String, &'static str>,
    removed: &mut Vec<String>,
) -> BotRowInfo {
    let (title, name_hidden) = guarded_into(&task.title, removed);
    let (pool, pool_project) = pools.get(&task.pool_id).cloned().unwrap_or_default();
    let project_id = task.project.clone().or(pool_project);
    BotRowInfo {
        name_hidden,
        state: Some(task_state(task.status)),
        need: task_needs.get(&task.id).copied(),
        at_ms: Some(task.updated_at),
        project: project_id.as_ref().and_then(|id| projects.get(id).cloned()),
        project_id,
        pool: Some(pool).filter(|p| !p.is_empty()),
        pool_id: Some(task.pool_id.clone()),
        holder: task
            .assignee_name
            .clone()
            .map(|h| guarded_into(&h, removed).0)
            .filter(|h: &String| !h.is_empty()),
        blocked_by: u32::try_from(task.blocked_by.len()).ok().filter(|&n| n > 0),
        ..empty_row(BotRowKind::Task, task.id.clone(), title)
    }
}

/// 0.5.5: one task's row by its id, read alone (its pool's and project's
/// names, its need), as [`gather`] makes it. `None`: no such task.
#[must_use]
pub fn task_one(state: &Arc<AppState>, id: &str) -> Option<BotRowInfo> {
    let task_needs = task_needs(state);
    let (task, projects, pools) = {
        let storage = state.storage.lock().ok()?;
        (
            storage.tasks().get(id).ok()??,
            storage.projects().list().unwrap_or_default(),
            crate::features::pools::shown_pools(&storage).unwrap_or_default(),
        )
    };
    let mut removed = Vec::new();
    let (projects, _) = projects_named(projects, &mut removed);
    let pools = pool_names(
        pools.into_iter().filter(|(p, _)| p.id == task.pool_id),
        &mut removed,
    );
    Some(task_row(
        &task,
        (&pools, &projects),
        &task_needs,
        &mut removed,
    ))
}

/// 0.5.5 (AJ-E3805 R7's finding: `get_record` read every session the app
/// holds, 2,007 rows on the 5,000-event fixture, for one id): one stored
/// session's row by its id, read alone through the session list's own
/// read (`sessions::list::instances_of`: its joins, its runtime's words,
/// its title) and named by [`session_row`]. `None`: no stored session has
/// that id (a conversation-index session is in the snapshot only).
#[must_use]
pub fn session_one(state: &Arc<AppState>, id: &str) -> Option<BotRowInfo> {
    let now_ms = state.notifier.clock().now;
    let (record, projects) = {
        let storage = state.storage.lock().ok()?;
        (
            storage
                .sessions()
                .get(&juggler_core::model::SessionId::new(id))
                .ok()?,
            storage.projects().list().unwrap_or_default(),
        )
    };
    let rows = crate::features::sessions::list::instances_of(state, vec![record]).ok()?;
    let mut removed = Vec::new();
    let (projects, _) = projects_named(projects, &mut removed);
    rows.first()
        .map(|row| session_row(row, &projects, now_ms, &mut removed))
}

/// 0.5.2 G45 (RW1 W3): a conversation-index session (`sessions::seen`:
/// one started in the user's own terminal, a Codex thread, a Claude app's
/// session), by its key where a session id goes, named and in the state
/// its rail row says: open, working, idle or asking; a live headless run,
/// running in the background; closed, ended (how isn't known). Its need
/// is its row's own (`sessions::need`, Needs you's one rule), and names
/// its state where it says one: asks, stuck, at its limit, failed.
#[must_use]
pub fn outside_row<S: BuildHasher>(
    row: &crate::features::conversations::dto::ConversationInfo,
    projects: &HashMap<String, String, S>,
    now_ms: i64,
    removed: &mut Vec<String>,
) -> BotRowInfo {
    use crate::features::sessions::seen;
    let raw = crate::features::notifications::needs::conversation_name(row, now_ms);
    let (title, name_hidden) = guarded_into(&raw, removed);
    let need = row
        .need
        .as_deref()
        .and_then(crate::features::sessions::need::kind);
    // 0.5.11: a live headless run is running in the background: not
    // open, and never ended while its process runs.
    let state = if let Some(state) = need.and_then(need_state) {
        state
    } else if shown::conversation_open(row) {
        match row.state.as_deref() {
            Some("working") => BotState::Working,
            Some("asks_you") => BotState::AsksYou,
            _ => BotState::Idle,
        }
    } else if shown::conversation_running_headless(row) {
        BotState::Background
    } else {
        BotState::Ended
    };
    BotRowInfo {
        name_hidden,
        state: Some(state),
        need,
        probably: need == Some(crate::features::sessions::need::ASKS) && row.probably,
        // At its limit, back when the stop it ended on says.
        resets_at_ms: row
            .paused
            .as_ref()
            .and_then(|paused| paused.resets_at_ms)
            .filter(|_| need == Some(crate::features::sessions::need::LIMIT)),
        at_ms: row.last_activity_ms.or(row.started_ms),
        started_ms: row.started_ms,
        provider: Some(row.tool.clone()),
        app_id: row.app.clone(),
        app_label: Some(guarded_into(&row.account_label, removed).0).filter(|l| !l.is_empty()),
        desktop: row
            .app
            .as_deref()
            .is_some_and(|app| !app.starts_with("cli:")),
        project: row
            .project_id
            .as_ref()
            .and_then(|id| projects.get(id).cloned()),
        project_id: row.project_id.clone(),
        branch: row
            .git_branch
            .as_deref()
            .map(|b| guarded_into(b, removed).0)
            .filter(|b| !b.is_empty()),
        folders: Some(row.account_id.clone())
            .filter(|f| !f.is_empty())
            .into_iter()
            .collect(),
        ..empty_row(BotRowKind::Session, seen::key_of(row), title)
    }
}

/// The state a session's need says, where it says one: room again and
/// finished work to review say none (the session is idle, between turns).
fn need_state(kind: &str) -> Option<BotState> {
    use crate::features::sessions::need;
    match kind {
        need::ASKS => Some(BotState::AsksYou),
        need::STUCK => Some(BotState::Stuck),
        need::LIMIT => Some(BotState::Limit),
        need::FAILED => Some(BotState::Failed),
        _ => None,
    }
}

/// 0.5.2 G37: each task that waits on the user by Home's Needs you
/// (`tasks::needs::needs`, the one rule Home and the bell read): `review`,
/// `ask` or `launch`, by task id.
fn task_needs(state: &Arc<AppState>) -> HashMap<String, &'static str> {
    crate::features::tasks::needs::needs(state)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|need| {
            let kind = match need.kind.as_str() {
                "review" => "review",
                "launch" => "launch",
                _ => "ask",
            };
            let task = need
                .task_id
                .or_else(|| need.id.strip_prefix("review:").map(str::to_owned))?;
            Some((task, kind))
        })
        .collect()
}

/// 0.5.5 J16: every project's name by id (through the guard), and the
/// ones the user hasn't forgotten, for a count.
///
/// 0.5.11: forgotten by the Projects screen's own rule
/// (`manage::is_forgotten`, which `projects_list` marks rows by): a
/// project forgotten and worked in since is back on the screen, so it is
/// back in Bot's count and its sessions back on the rail.
fn projects_named(
    projects: Vec<juggler_core::model::ProjectRecord>,
    removed: &mut Vec<String>,
) -> (HashMap<String, String>, Vec<Named>) {
    let kept: Vec<String> = projects
        .iter()
        .filter(|p| !crate::manage::is_forgotten(p))
        .map(|p| p.id.to_string())
        .collect();
    let named: HashMap<String, String> = projects
        .into_iter()
        .map(|p| (p.id.to_string(), guarded_into(&p.name, removed).0))
        .collect();
    let listed = kept
        .into_iter()
        .map(|id| Named {
            name: named.get(&id).cloned().unwrap_or_default(),
            id,
        })
        .collect();
    (named, listed)
}

/// 0.5.5 J21: each pool as a row of its own (its link opens its board).
///
/// 0.5.11 (the maintainer's ruling: Bot's counts match the screens): the
/// pools the Pools screen lists (`pools::listed_pools`, the screen's own
/// read), each saying who made it. An empty project pool the screen
/// doesn't list is in no count or list of Bot's; a look-up by its name
/// still finds it (`search_records`' pools).
fn pool_rows<S: BuildHasher>(
    pools: &[(juggler_core::storage::Pool, String)],
    projects: &HashMap<String, String, S>,
    removed: &mut Vec<String>,
) -> Vec<BotRowInfo> {
    pools
        .iter()
        .map(|(p, shown)| {
            let (name, name_hidden) = guarded_into(shown, removed);
            let project_id = p.project.as_ref().map(ToString::to_string);
            BotRowInfo {
                name_hidden,
                made_by_app: p.kind == juggler_core::storage::PoolKind::Default,
                // A pool kept from the start has no time of its own (0): none
                // is said ("20795 days ago", the persona bank).
                at_ms: (p.created_at > 0).then_some(p.created_at),
                project: project_id.as_ref().and_then(|id| projects.get(id).cloned()),
                project_id,
                ..empty_row(BotRowKind::Pool, p.id.clone(), name)
            }
        })
        .collect()
}

/// Every session the conversation index holds that the window lists as a
/// row of its own (`sessions::seen::listed`), open ones first, then the
/// newest. The first read after a start reads the tools' files itself,
/// unless the background pass already is. Takes the storage lock for a
/// moment; the caller holds none.
fn all_listed(
    state: &Arc<AppState>,
    now_ms: i64,
) -> Vec<crate::features::conversations::dto::ConversationInfo> {
    use crate::features::sessions::seen;
    let _ = crate::features::conversations::read_if_cold(state);
    let mut rows: Vec<_> = crate::features::conversations::commands::list_indexed(state)
        .unwrap_or_default()
        .into_iter()
        .filter(seen::listed)
        .collect();
    rows.sort_by_key(|row| {
        (
            std::cmp::Reverse(seen::open(row)),
            std::cmp::Reverse(row.last_activity_ms.or(row.started_ms).unwrap_or(0)),
        )
    });
    // The open ones (first) with the limit stop each ended on, and so
    // their need, as the window's rows have it: a closed one needs
    // nothing, so its transcript isn't read.
    let open = rows.iter().take_while(|row| seen::open(row)).count();
    crate::features::sessions::paused::attach(state, &mut rows[..open], now_ms);
    rows
}

/// Reads the records now.
///
/// # Errors
///
/// The storage lock is poisoned.
pub fn gather(state: &Arc<AppState>) -> AppResult<World> {
    let clock = state.notifier.clock();
    let now_ms = clock.now;
    let rows = {
        let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
        crate::features::sessions::read_model::session_infos_snapshot(&storage).unwrap_or_default()
    };
    // 0.5.2 G73 (RW1 Part T, T4): each row with its runtime, as the
    // window's list has it (`runtime::described`): without it no row ever
    // carried its tool's own word, and a session whose turn had ended read
    // "working" by its stored status while the rail read it Idle.
    let rows = crate::features::runtime::described(state, rows);
    let rows = crate::features::conversations::titled(state, rows).unwrap_or_default();
    // Each with its need by the one rule (seen marks, the restarter's
    // try), as the window's rows have it.
    let rows = crate::features::sessions::shown::stamp_sessions(state, rows);
    // 0.5.2 G45: and the sessions in the user's own apps (the window's
    // other list), read before the store's lock below. 0.5.7 (D-176): one
    // rule for every session: each one the Mac holds, as every stored one
    // is, never only this week's (the ones an AI Juggler session runs are
    // its row above).
    let outside = all_listed(state, now_ms);
    // 0.5.2 G37: a task's need by Home's one rule (its Needs you:
    // a task in review, an agent's change or new session held for the
    // user), never Bot's own waiting states.
    let task_needs = task_needs(state);
    // AJ-E3875: the Accounts as the Accounts screen lists them, its own
    // read (it takes the store's lock: before ours).
    let screen_accounts = super::accounts::listed(state);
    // Read under the lock, guarded after it (I3).
    let (projects, pools, listed_pools, tasks, accounts, hidden_apps, forgotten) = {
        let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
        (
            storage.projects().list().unwrap_or_default(),
            // 0.5.5 J22: each pool by its name on screen (a default pool is
            // "api · all sessions", never its bare group label).
            crate::features::pools::shown_pools(&storage).unwrap_or_default(),
            // 0.5.11: the pools Bot counts and lists are the ones the
            // Pools screen lists, by the screen's own read.
            crate::features::pools::listed_pools(&storage).unwrap_or_default(),
            (
                storage
                    .tasks()
                    .list(&TaskQuery::default(), TASKS_READ)
                    .unwrap_or_default(),
                storage
                    .tasks()
                    .counts_where(&TaskQuery::default())
                    .map_or(0, |counts| counts.iter().map(|(_, n)| *n).sum::<u32>()),
            ),
            super::accounts::rows(state, &storage, &screen_accounts, now_ms),
            // 0.5.11: the apps whose sessions the user turned off in
            // Settings, which the rail and Home leave out.
            crate::features::notifications::needs::hidden_apps(&storage),
            // 0.5.11: and the projects forgotten now, by the same rule.
            shown::forgotten_projects(&storage),
        )
    };
    let mut removed = Vec::new();
    let (projects, listed) = projects_named(projects, &mut removed);
    let pool_rows = pool_rows(&listed_pools, &projects, &mut removed);
    let pools = pool_names(pools, &mut removed);
    // 0.5.6: what the rail leaves out is still known, and says so. 0.5.11:
    // by the one rule the rail and Home read (`sessions::shown`): an
    // archived session, a forgotten project's, one in an app turned off.
    let mut sessions: Vec<BotRowInfo> = rows
        .iter()
        .map(|row| BotRowInfo {
            unlisted: shown::session_unlisted(row, &forgotten).map(str::to_owned),
            ..session_row(row, &projects, now_ms, &mut removed)
        })
        .collect();
    sessions.extend(outside.iter().map(|row| BotRowInfo {
        unlisted: shown::conversation_unlisted(row, &hidden_apps).map(str::to_owned),
        ..outside_row(row, &projects, now_ms, &mut removed)
    }));
    let (tasks, tasks_total) = tasks;
    let tasks_beyond = tasks_total.saturating_sub(u32::try_from(tasks.len()).unwrap_or(u32::MAX));
    let tasks = tasks
        .into_iter()
        .map(|task| task_row(&task, (&pools, &projects), &task_needs, &mut removed))
        .collect();
    let mut accounts: Vec<BotRowInfo> = accounts
        .into_iter()
        .map(|row| BotRowInfo {
            title: guarded_into(&row.title, &mut removed).0,
            ..row
        })
        .collect();
    mark_sign_ins(state, &mut accounts, &rows, now_ms);
    // 0.5.7 (P2, must 5 and 10: "billing-migration out until 3:10 PM"):
    // a session out of usage is back when its record's window resets,
    // else when its Account's fullest window does.
    for (session, row) in sessions.iter_mut().zip(&rows) {
        if session.state == Some(BotState::Limit) {
            session.resets_at_ms = row
                .quota
                .as_ref()
                .and_then(|quota| quota.resets_at_ms)
                .filter(|at| *at > now_ms)
                .or_else(|| {
                    row.account_id
                        .as_deref()
                        .and_then(|id| accounts.iter().find(|a| a.folders.iter().any(|f| f == id)))
                        .and_then(|account| back_at(account, now_ms))
                });
        }
    }
    Ok(World {
        now_ms,
        offset_hours: clock.utc_offset_hours.unwrap_or(0),
        sessions,
        tasks,
        tasks_beyond,
        accounts,
        removed,
        projects: listed,
        pools: pool_rows,
        listed: None,
    })
}

/// When an Account at its limit has room again: the reset of its fullest
/// window still ahead (`None` when no window says).
fn back_at(account: &BotRowInfo, now_ms: i64) -> Option<i64> {
    account
        .windows
        .iter()
        .filter(|w| w.resets_at_ms.is_some_and(|at| at > now_ms))
        .max_by_key(|w| (w.used_percent, w.resets_at_ms))
        .and_then(|w| w.resets_at_ms)
        .or(account.resets_at_ms.filter(|at| *at > now_ms))
}

/// 0.5.5 J16, J21: what `of` counts beyond the records, read now from
/// the source its own page reads, read-only (`None`: not such a count,
/// or its source can't be read):
///
/// - Apps: `apps::users_apps` (the user's own, not hidden, a CLI App only
///   while its folder is in use), each by the name the rail gives it (the
///   Apps page's own list also makes missing CLI rows; this never writes);
/// - watches: the Watches page's count (watching and paused);
/// - reminders: the user's reminders (active and paused);
/// - moves: every move AI Juggler knows of;
/// - processes: the Processes page's shown count;
/// - Macs: the paired Macs in Fleet, by name;
/// - the rest: [`super::listed_more`].
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one read per kind of the registry, each its own page's, in one match"
)]
pub fn listed(state: &Arc<AppState>, of: super::count::Of) -> Option<Listed> {
    use super::count::Of;
    let mut removed = Vec::new();
    let mut guarded = |names: Vec<String>| -> Vec<String> {
        let mut out: Vec<String> = names
            .iter()
            .map(|n| guarded_into(n, &mut removed).0)
            .filter(|n| !n.trim().is_empty())
            .collect();
        out.sort_by_key(|n| n.to_lowercase());
        out
    };
    let mut stuck = 0;
    let mut left_behind = 0;
    let mut didnt_stop = 0;
    let mut newest: Option<(String, i64)> = None;
    let mut rows = Vec::new();
    let (total, names) = match of {
        Of::Apps => {
            let apps = app_rows(state);
            let total = apps.len();
            let mut cut = Vec::new();
            rows = apps
                .into_iter()
                .map(|(id, name)| empty_row(BotRowKind::App, id, guarded_into(&name, &mut cut).0))
                .filter(|row| !row.title.trim().is_empty())
                .collect();
            rows.sort_by_key(|row| row.title.to_lowercase());
            // An App's last change is its newest session's.
            if let Ok(world) = gather(state) {
                newest = rows
                    .iter()
                    .filter_map(|row| {
                        world
                            .sessions
                            .iter()
                            .filter(|s| s.app_id.as_deref() == Some(row.id.as_str()))
                            .filter_map(|s| s.at_ms)
                            .max()
                            .map(|at| (row.title.clone(), at))
                    })
                    .max_by_key(|(_, at)| *at);
            }
            (total, rows.iter().map(|row| row.title.clone()).collect())
        }
        Of::Watches => {
            let summary = crate::features::watches::commands::watches_summary_impl(state).ok()?;
            // The newest change first, as the Watches page lists them.
            let page = crate::features::watches::commands::watches_list_impl(
                state,
                &crate::paging::PageRequest::first(1),
                crate::features::watches::words::Lang::En,
            )
            .ok();
            let mut cut = Vec::new();
            newest = page
                .and_then(|p| p.items.into_iter().next())
                .map(|w| (guarded_into(&w.words, &mut cut).0, w.changed_ms))
                .filter(|(name, _)| !name.trim().is_empty());
            (
                usize::try_from(summary.watching.saturating_add(summary.paused)).ok()?,
                Vec::new(),
            )
        }
        Of::Reminders => {
            let summary = crate::features::schedule::commands::schedule_summary_impl(state).ok()?;
            let page = crate::features::schedule::commands::schedule_list_impl(
                state,
                &crate::paging::PageRequest::first(50),
                crate::features::schedule::commands::ScheduleListWhich::Yours,
            )
            .ok();
            let mut cut = Vec::new();
            newest = page
                .and_then(|p| {
                    p.items
                        .into_iter()
                        .map(|r| {
                            (
                                r.title,
                                r.last_run_ms.unwrap_or(r.created_ms).max(r.created_ms),
                            )
                        })
                        .max_by_key(|(_, at)| *at)
                })
                .map(|(title, at)| (guarded_into(&title, &mut cut).0, at))
                .filter(|(name, _)| !name.trim().is_empty());
            (
                usize::try_from(summary.active.saturating_add(summary.paused)).ok()?,
                Vec::new(),
            )
        }
        // J22's follow-up: each move by what moved and where, newest
        // first ("“Fix the parser” · A → B").
        Of::Moves => {
            let mut moves = crate::features::handover::moving::moves(state);
            let mut cut = Vec::new();
            moves.sort_by_key(|m| std::cmp::Reverse(m.at_ms));
            // Where it moved from and to: the App's name, else the Account
            // whose folder it is (J22's second read: "acc-work →
            // acc-personal" said the folders' ids), else the folder's own
            // name, never its full path.
            let accounts: Vec<(std::path::PathBuf, String)> =
                crate::features::account::every_account(state)
                    .into_iter()
                    .map(|account| (account.state_dir, account.label))
                    .collect();
            let side = |name: &str| {
                let path = std::path::Path::new(name);
                if let Some((_, label)) = accounts.iter().find(|(dir, _)| dir.as_path() == path) {
                    return label.clone();
                }
                path.file_name()
                    .filter(|_| name.contains('/'))
                    .map_or_else(|| name.to_owned(), |f| f.to_string_lossy().into_owned())
            };
            let names: Vec<String> = moves
                .iter()
                .map(|m| {
                    let way = format!("{} \u{2192} {}", side(&m.from), side(&m.to));
                    match m.title.as_deref().filter(|t| !t.trim().is_empty()) {
                        Some(title) => format!("{title} \u{b7} {way}"),
                        None => way,
                    }
                })
                .map(|n| guarded_into(&n, &mut cut).0)
                .filter(|n| !n.trim().is_empty())
                .collect();
            newest = names.first().cloned().zip(moves.first().map(|m| m.at_ms));
            (moves.len(), names)
        }
        Of::Processes => {
            let graph = state.processes.graph();
            stuck = graph.counts.to_clean;
            left_behind = graph.counts.left_behind;
            didnt_stop = graph.counts.didnt_stop;
            // J22's follow-up: each process by its program and state
            // ("node · left behind"), so a stuck or list answer says which
            // records they are.
            (
                usize::try_from(graph.counts.processes).ok()?,
                guarded(process_names(&graph)),
            )
        }
        Of::Macs => {
            let peers = crate::fleet::fleet_peers_impl(state).ok()?;
            let names: Vec<String> = peers.into_iter().map(|p| p.label).collect();
            (names.len(), guarded(names))
        }
        // 0.5.5 J22's follow-up: subagents, ports, Apps to sign in,
        // notifications, monthly caps, pull requests.
        other => {
            let (total, names) =
                super::listed_more::listed(state, other, state.notifier.clock().now)?;
            (usize::try_from(total).ok()?, names)
        }
    };
    Some(Listed {
        of,
        total: u32::try_from(total).unwrap_or(u32::MAX),
        names,
        stuck,
        left_behind,
        didnt_stop,
        newest,
        rows,
    })
}

/// The Processes page's processes, AI Juggler's own helpers left out (as
/// its count leaves them).
pub(super) fn shown_processes(
    graph: &crate::features::processes::model::Graph,
) -> impl Iterator<Item = &crate::features::processes::model::ProcNode> {
    graph
        .apps
        .iter()
        .flat_map(|app| app.sessions.iter())
        .flat_map(|session| session.processes.iter())
        .filter(|node| !node.role.ours_internal())
}

/// The Processes page's processes ([`shown_processes`]), each
/// "program · state".
fn process_names(graph: &crate::features::processes::model::Graph) -> Vec<String> {
    use crate::features::processes::model::ProcState;
    shown_processes(graph)
        .map(|node| {
            let state = match node.state {
                ProcState::LeftBehind | ProcState::LeftBehindClosed => "left behind",
                ProcState::DidntStop => "didn't stop",
                ProcState::Zombie => "finished, not collected",
                ProcState::WontTouch => "left alone: not verified safe to stop",
                ProcState::Ended => "ended",
                ProcState::Idle => "idle",
                ProcState::Working | ProcState::PickedUp => "running",
            };
            format!("{} \u{b7} {state}", node.name)
        })
        .collect()
}

/// 0.5.10 (run 9, 17: "Which project changed most recently?" answered
/// "web" while the projects' listing said nothing of when; api's session
/// had changed last): the projects changed last, by their newest
/// session's time (as an App's is), every one of them on a tie; none when
/// no project's session keeps a time.
#[must_use]
pub fn newest_projects(world: &World) -> Vec<String> {
    let timed: Vec<(i64, &str)> = world
        .projects
        .iter()
        .filter_map(|p| {
            world
                .sessions
                .iter()
                .filter(|s| s.project.as_deref() == Some(p.name.as_str()))
                .filter_map(|s| s.at_ms)
                .max()
                .map(|at| (at, p.name.as_str()))
        })
        .collect();
    let top = timed.iter().map(|(at, _)| *at).max();
    timed
        .into_iter()
        .filter(|(at, _)| Some(*at) == top)
        .map(|(_, name)| name.to_owned())
        .collect()
}

/// The user's Apps, each by its id and the name the rail gives it.
///
/// 0.5.11 (the maintainer's ruling: Bot's counts match the screens): read
/// by the Apps screen's own read (`apps::list_impl`, the `apps_list`
/// command), never a copy of its filter: a folder added since the last
/// read gets its App there before it is counted, as on the screen.
pub fn app_rows(state: &Arc<AppState>) -> Vec<(String, String)> {
    let names = crate::features::subscriptions::app_accounts::app_names(state);
    crate::features::apps::list_impl(state)
        .unwrap_or_default()
        .into_iter()
        .map(|app| {
            let name = app
                .label
                .clone()
                .filter(|l| !l.trim().is_empty())
                .or_else(|| names.get(&app.id).cloned())
                .unwrap_or_else(|| app.tool.clone());
            (app.id, name)
        })
        .collect()
}

/// The window that limits an Account, by the share used of each tracked
/// one: the weekly window when it is fuller, else the five-hour one.
pub(super) fn limiting(five_hour: Option<f64>, weekly: Option<f64>) -> Option<&'static str> {
    match (five_hour, weekly) {
        (Some(five), Some(week)) if week > five => Some("weekly"),
        (Some(_), _) => Some("five_hour"),
        (None, Some(_)) => Some("weekly"),
        (None, None) => None,
    }
}

/// The control run, must 10: the window an Account's row shows is the one
/// that limits it.
#[cfg(test)]
#[test]
fn the_row_shows_the_limiting_window() {
    assert_eq!(limiting(Some(22.0), Some(38.0)), Some("weekly"));
    assert_eq!(limiting(Some(96.0), Some(40.0)), Some("five_hour"));
    assert_eq!(limiting(None, Some(10.0)), Some("weekly"));
    assert_eq!(limiting(None, None), None);
}

/// 0.5.7 (must 7, "How many accounts": each one that can't run marked):
/// each Account's sign-in, in code's words, when it can't run for it. Its
/// folder first, as its tool's adapter reads it, the same check Home's
/// Needs you reuses: no sign-in there is "signed out", one that didn't
/// finish "needs a sign-in" (a folder a desktop App signs its own
/// sessions in through is neither, Needs you's rule; nor is one whose
/// tool has no adapter here to read it). A folder whose
/// sign-in reads as there (Claude Code's expiry can't be told from it,
/// ADR-0003) needs one again when its newest session stopped on its
/// tool's own sign-in error ([`stopped_on_sign_in`]).
fn mark_sign_ins(
    state: &Arc<AppState>,
    accounts: &mut [BotRowInfo],
    rows: &[crate::features::sessions::dto::InstanceInfo],
    now_ms: i64,
) {
    let read = state.notifier.sign_ins(
        crate::commands::now_millis(),
        crate::features::notifications::needs::SIGN_INS_FRESH_MS,
        || crate::features::account::accounts_info(state).unwrap_or_default(),
    );
    let through_app = crate::features::places::handoff::folders_signed_in_through_apps(state);
    let reads_words = crate::features::conversations::last_messages::enabled(state);
    // One folder's mark, and when it began.
    let mark_of = |folder: &str, tool: Option<&str>| -> Option<(String, Option<i64>)> {
        let login = read
            .iter()
            .find(|a| a.id == folder)
            .map(|a| a.login_state.as_str())
            .filter(|_| !through_app.contains(folder))
            // A tool with no adapter here can't be read: never "signed out".
            .filter(|_| {
                tool.is_some_and(|tool| {
                    state
                        .registry
                        .get(&juggler_core::model::HarnessId::new(tool.to_owned()))
                        .is_some()
                })
            });
        match login {
            Some("logged_out") => Some(("signed out".to_owned(), None)),
            Some("partial" | "expired" | "sso_pending") => {
                Some(("needs a sign-in".to_owned(), None))
            }
            _ if reads_words => stopped_on_sign_in(state, rows, folder).map(|at| {
                (
                    format!(
                        "needs a sign-in since {}",
                        super::environment::time_words(at, now_ms)
                    ),
                    Some(at),
                )
            }),
            _ => None,
        }
    };
    // AJ-E3875: an Account can't run only when none of its folders can;
    // it is said as its first folder's.
    for account in accounts.iter_mut() {
        let marks: Option<Vec<(String, Option<i64>)>> = account
            .folders
            .iter()
            .map(|folder| mark_of(folder, account.provider.as_deref()))
            .collect();
        if let Some((words, at)) = marks.and_then(|marks| marks.into_iter().next()) {
            account.sign_in = Some(words);
            if at.is_some() {
                account.at_ms = at;
            }
        }
    }
}

/// When `account`'s newest session stopped, when it stopped with an error
/// and its last turn says its sign-in ended, by the
/// supervisor's own sign-in signature (the words a crash is never
/// restarted on). Read only while Last messages is on, only to tell that:
/// none of its words are kept or said.
fn stopped_on_sign_in(
    state: &Arc<AppState>,
    rows: &[crate::features::sessions::dto::InstanceInfo],
    account: &str,
) -> Option<i64> {
    use crate::features::conversations::last_messages;
    let newest = rows
        .iter()
        .filter(|row| row.account_id.as_deref() == Some(account))
        .max_by_key(|row| row.last_activity_ms.unwrap_or(row.started_at_ms))?;
    if crate::features::notifications::needs::session_kind(newest) != Some("failed") {
        return None;
    }
    let path = state
        .storage
        .lock()
        .ok()?
        .sessions()
        .get(&juggler_core::model::SessionId::new(newest.id.clone()))
        .ok()?
        .transcript_ref?
        .path;
    let said = last_messages::words_of(last_messages::shown_turns(&path, 1)?.last()?);
    if !juggler_supervisor::signin_signature(&said) {
        return None;
    }
    newest.lifecycle_at_ms.or(newest.last_activity_ms)
}

/// D-181: the words after an Account's figure when it comes from an old
/// reading: the estimate since it says so and names the reading ("estimated;
/// last reading 71% used, yesterday"), an old reading says how old ("as of
/// yesterday"). `None` for a fresh one.
pub(crate) fn used_note(head: &crate::features::quota::Headline, now_ms: i64) -> Option<String> {
    let ago = crate::features::ai::world::resolve::age_words(now_ms, head.old_at_ms?);
    Some(if head.estimated {
        format!(
            "estimated; last reading {}% used, {ago}",
            whole_percent(head.read)
        )
    } else {
        format!("as of {ago}")
    })
}

/// A share as a whole percent, 0 to 100.
pub(super) fn whole_percent(p: f64) -> u32 {
    let p = p.clamp(0.0, 100.0).round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to 0..=100 first"
    )]
    let whole = p as u32;
    whole
}

/// Rows and kept turns for tests.
#[cfg(test)]
pub mod tests_support {
    use super::{BotRowInfo, BotRowKind, BotState, empty_row};

    /// A row of `kind` named `title`, its id the title; a session in a
    /// state Home's Needs you counts (asks, stuck, limit, failed) needs
    /// the user, as [`super::session_row`] reads one that isn't parked.
    #[must_use]
    pub fn row(kind: BotRowKind, title: &str, state: Option<BotState>) -> BotRowInfo {
        BotRowInfo {
            state,
            need: match (kind, state) {
                (BotRowKind::Session, Some(BotState::AsksYou)) => Some("asks"),
                (BotRowKind::Session, Some(BotState::Stuck)) => Some("stuck"),
                (BotRowKind::Session, Some(BotState::Limit)) => Some("limit"),
                (BotRowKind::Session, Some(BotState::Failed)) => Some("failed"),
                // G37: a task in review waits on the user (Home's rule).
                (BotRowKind::Task, Some(BotState::InReview)) => Some("review"),
                _ => None,
            },
            ..empty_row(kind, title.to_owned(), title.to_owned())
        }
    }

    /// An Account named `title`, `used_percent` of its window used.
    #[must_use]
    pub fn account(title: &str, used_percent: u32) -> BotRowInfo {
        BotRowInfo {
            used_percent: Some(used_percent),
            ..row(BotRowKind::Account, title, None)
        }
    }

    /// A kept turn in `topic-1`, newest first by `n` (a minute apart): its
    /// question, outcome code, the rows it cited and the words it showed.
    #[must_use]
    #[allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]
    pub fn kept_turn(
        n: usize,
        question: &str,
        outcome: &str,
        rows: &[BotRowInfo],
        shown: &str,
    ) -> juggler_core::storage::memory::Turn {
        juggler_core::storage::memory::Turn {
            id: format!("t{n}"),
            topic: "topic-1".into(),
            at_ms: 1_800_000_000_000 - i64::try_from(n).unwrap() * 60_000,
            question: question.into(),
            outcome: outcome.into(),
            shown: Some(shown.into()),
            cites: crate::features::bot::history::cites_json(rows),
            entities: "{}".into(),
            has_agent_words: false,
            redacted: false,
        }
    }
}
