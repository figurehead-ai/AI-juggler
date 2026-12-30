//! The conversations feature's commands.

use std::collections::HashMap;
use std::sync::Arc;

use super::dto::{ConversationInfo, GoToOutcomeInfo, PlaceInfo, StartedSessionInfo};
use crate::commands::lock_storage_arc;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// Every account's conversations, newest first: each with its account,
/// project (worktrees folded into their repository), title, tokens,
/// whether a running session is on it, and its session id when it has
/// one.
///
/// # Errors
///
/// Storage errors; a poisoned lock.
pub fn list_impl(state: &Arc<AppState>) -> AppResult<Vec<ConversationInfo>> {
    // The first ask after a start reads the files itself, unless the
    // background pass already is.
    super::read_if_cold(state)?;
    let rows = list_indexed(state)?;
    Ok(crate::features::subagents::count::counted_conversations(
        state, rows,
    ))
}

/// The window's working set ([`working`] of [`list_impl`]), made from
/// the conversations that can be in it alone (open, idle in an app, or
/// active in the last [`RECENT_MS`]): AJ-E805, the list and Needs you
/// made every conversation on the Mac into a row on each change, and
/// every 5 s, to keep a few hundred.
///
/// # Errors
///
/// As [`list_impl`].
pub fn working_impl(state: &Arc<AppState>, now_ms: i64) -> AppResult<Vec<ConversationInfo>> {
    working_read(state, now_ms).map(|(rows, _)| rows)
}

/// [`working_impl`]'s rows, and whether every open one's pause could be
/// read (`sessions::paused::attach`): Needs you keeps what it last knew
/// when one couldn't, never reading it as nothing.
///
/// # Errors
///
/// As [`list_impl`].
pub fn working_read(
    state: &Arc<AppState>,
    now_ms: i64,
) -> AppResult<(Vec<ConversationInfo>, bool)> {
    super::read_if_cold(state)?;
    let index = &state.conversations;
    let open: Vec<super::live::Live> = index
        .live_keys()
        .into_iter()
        .chain(index.inactive_keys())
        .collect();
    let open: std::collections::HashSet<(&str, &str, &str)> = open
        .iter()
        .map(|(account, tool, id)| (account.as_str(), tool.as_str(), id.as_str()))
        .collect();
    let rows = rows_of(
        state,
        index.all_where(|c| {
            c.summary
                .last_ms
                .or(c.summary.started_ms)
                .is_some_and(|at| at >= now_ms - RECENT_MS)
                || open.contains(&(
                    c.account_id.as_str(),
                    c.tool.as_str(),
                    c.summary.id.as_str(),
                ))
        })?,
    )?;
    let mut rows = working(
        crate::features::subagents::count::counted_conversations(state, rows),
        now_ms,
    );
    // 0.5.5 J25: a row stopped at a usage limit says it's paused.
    let read = crate::features::sessions::paused::attach(state, &mut rows, now_ms);
    Ok((rows, read))
}

/// 0.5.11: the conversations `keep` holds of that are open now, or
/// active in the last [`RECENT_MS`], every one (no [`RECENT`] cap: a chat
/// paused at a weekly limit days ago is one), each paused one said so.
/// For a guard that must see every chat on an Account or in a project
/// (`sessions::open_now`), never the window's working set.
///
/// # Errors
///
/// As [`list_impl`].
pub fn scoped_impl(
    state: &Arc<AppState>,
    now_ms: i64,
    keep: &dyn Fn(&super::Conversation) -> bool,
) -> AppResult<Vec<ConversationInfo>> {
    super::read_if_cold(state)?;
    let index = &state.conversations;
    let live: std::collections::HashSet<super::live::Live> =
        index.live_keys().into_iter().collect();
    let mut rows = rows_of(
        state,
        index.all_where(|c| {
            keep(c)
                && (c
                    .summary
                    .last_ms
                    .or(c.summary.started_ms)
                    .is_some_and(|at| at >= now_ms - RECENT_MS)
                    || live.contains(&(c.account_id.clone(), c.tool.clone(), c.summary.id.clone())))
        })?,
    )?;
    crate::features::sessions::paused::attach(state, &mut rows, now_ms);
    Ok(rows)
}

/// [`list_impl`]'s rows as the index has them now, without reading any
/// file or counting subagents (AJ-E3102: the relation counts are made
/// from these, so they and the lists agree).
///
/// # Errors
///
/// Storage errors; a poisoned lock.
pub fn list_indexed(state: &Arc<AppState>) -> AppResult<Vec<ConversationInfo>> {
    rows_of(state, state.conversations.all()?)
}

/// D-118 (AJ-E3702, AJ-E3705): the activity feed's rows of
/// `conversations` (the feed picks them from the index), in their order,
/// named as the list names them; `None` for one AI Juggler runs (its
/// turns and endings are the feed's own items). Nothing is read from disk
/// here: what the index holds now.
///
/// # Errors
///
/// Storage errors; a poisoned lock.
pub fn feed_rows(
    state: &Arc<AppState>,
    conversations: Vec<super::Conversation>,
) -> AppResult<Vec<Option<ConversationInfo>>> {
    Ok(rows_of(state, conversations)?
        .into_iter()
        .map(|row| row.session_id.is_none().then_some(row))
        .collect())
}

/// 0.5.2 G45: the rows of these conversations (`(account, id)`), made as
/// the list makes them, from what the index holds now (nothing read from
/// disk): a session another app runs, read by its key where a session id
/// goes (`switch_source::source_key`).
///
/// # Errors
///
/// Storage errors; a poisoned lock.
pub fn rows_by_key(
    state: &Arc<AppState>,
    keys: &[(String, String)],
) -> AppResult<Vec<ConversationInfo>> {
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let wanted: std::collections::HashSet<(&str, &str)> = keys
        .iter()
        .map(|(account, id)| (account.as_str(), id.as_str()))
        .collect();
    rows_of(
        state,
        state
            .conversations
            .all_where(|c| wanted.contains(&(c.account_id.as_str(), c.summary.id.as_str())))?,
    )
}

/// 0.5.2 G45: the conversations a running session is on now, as rows
/// ([`rows_by_key`] of the live keys), each open by the one rule
/// (`sessions::shown::conversation_open`): a few, never the working set.
///
/// # Errors
///
/// As [`rows_by_key`].
pub fn live_rows(state: &Arc<AppState>) -> AppResult<Vec<ConversationInfo>> {
    let keys: Vec<(String, String)> = state
        .conversations
        .live_keys()
        .into_iter()
        .map(|(account, _, id)| (account, id))
        .collect();
    let mut rows = rows_by_key(state, &keys)?;
    rows.retain(crate::features::sessions::shown::conversation_open);
    Ok(rows)
}

#[allow(
    clippy::too_many_lines,
    reason = "one row per conversation, every field in one literal"
)]
fn rows_of(
    state: &Arc<AppState>,
    conversations: Vec<super::Conversation>,
) -> AppResult<Vec<ConversationInfo>> {
    let ListInputs {
        labels,
        folders,
        projects,
        sessions,
        names,
        homes,
        closed_mid_turn,
    } = ListInputs::read(state)?;
    // One project lookup per folder: many conversations share one.
    let mut roots: HashMap<std::path::PathBuf, std::path::PathBuf> = HashMap::new();
    let marks = Marks::read(state);
    let desktop = crate::features::places::desktop_apps(state);
    // 0.5.11: the apps turned off in Settings, for each row's `unlisted`.
    let hidden_apps = lock_storage_arc(state)
        .map(|storage| crate::features::notifications::needs::hidden_apps(&storage))
        .unwrap_or_default();
    let mut hosts: HashMap<String, Vec<String>> = HashMap::new();
    let mut rows: Vec<ConversationInfo> = conversations
        .into_iter()
        .map(|conversation| {
            let summary = &conversation.summary;
            let root = conversation.folder.as_deref().map(|folder| {
                roots
                    .entry(folder.to_path_buf())
                    .or_insert_with(|| juggler_core::storage::project_root_with(folder, &homes))
                    .clone()
            });
            let mut info = ConversationInfo {
                live: false,
                places: Vec::new(),
                pid: None,
                state: None,
                probably: false,
                viewed_ms: None,
                background: false,
                inactive: state.conversations.is_inactive(
                    &conversation.account_id,
                    &conversation.tool,
                    &summary.id,
                ),
                session_id: None,
                project_id: root.and_then(|root| projects.get(&root).cloned()),
                account_label: labels
                    .get(&conversation.account_id)
                    .cloned()
                    .unwrap_or_default(),
                id: summary.id.clone(),
                tool: conversation.tool.clone(),
                account_id: conversation.account_id.clone(),
                cwd: summary
                    .cwd
                    .as_ref()
                    .map(|cwd| cwd.to_string_lossy().into_owned()),
                title: row_title(state, &conversation.account_id, &conversation.tool, summary),
                git_branch: summary.git_branch.clone(),
                started_in: summary.started_in.clone(),
                started_from: marks.parent(&conversation.tool, &summary.id),
                app: None,
                started_ms: summary.started_ms,
                // D-196: a progress note's turn is the note's, never the
                // session's news: its last activity (the list's unread mark,
                // Home's "review" need) is what it did before the ask.
                last_activity_ms: summary
                    .last_ms
                    .map(|at| state.notes.activity_before(&summary.id, at)),
                tokens: crate::features::sessions::read_model::tokens_info(summary.tokens),
                // AJ-E1520: `features::subagents::count` fills it; null until read.
                subtask_count: None,
                app_archived: marks.app_archived(
                    &conversation.account_id,
                    &conversation.tool,
                    &summary.id,
                ),
                archived_here: marks.here(&conversation.account_id, &summary.id),
                app_unlisted: false,
                resume_refusal: crate::features::launch::resume_gate::refusal_info(
                    state,
                    &conversation.tool,
                    &summary.id,
                ),
                paused: None, // 0.5.5 J25: the working set's rows only (`working_impl`)
                open: false,
                unlisted: None,
                need: None,
                ended_how: None,
            };
            let live = state.conversations.live_entry(
                &conversation.account_id,
                &conversation.tool,
                &summary.id,
            );
            let run = sessions.get(&(conversation.account_id.clone(), summary.id.clone()));
            info.session_id = stands_for(run, live.as_ref());
            let app = owner(state, &mut hosts, &desktop, &conversation, live.as_ref());
            // 0.4.3: closed, and its desktop App's own records don't list it;
            // (D-102) or a script's run, open or closed.
            info.app_unlisted = (live.is_none()
                && marks.unlisted(
                    &app,
                    &conversation.account_id,
                    &conversation.tool,
                    &summary.id,
                ))
                || marks.script_only(
                    summary,
                    run.is_some(),
                    &conversation.account_id,
                    &conversation.tool,
                );
            info.app = Some(app);
            if let Some(entry) = &live {
                with_live(&mut info, entry, &folders);
            } else if closed_mid_turn
                .contains(&(conversation.account_id.clone(), summary.id.clone()))
            {
                info.ended_how = Some("closed_mid_turn".to_owned());
            }
            named(&mut info, &names);
            info
        })
        .collect();
    // 0.5.11: whether the rail lists it and whether it's open, by the one
    // rule (`sessions::shown`), once its live state is in.
    crate::features::sessions::shown::stamp_conversations(&mut rows, &hidden_apps);
    // Its need, by the one rule (stamped again once a pause is in:
    // `sessions::paused::attach`).
    crate::features::sessions::need::stamp_conversations(
        state,
        &mut rows,
        crate::commands::now_millis(),
    );
    Ok(rows)
}

/// F-rc3g-4: the name the person gave a session of AI Juggler's on the
/// conversation (`names`, as [`ListInputs`] reads them) names its row,
/// over its app's title and its transcript's.
fn named(info: &mut ConversationInfo, names: &HashMap<String, HashMap<String, String>>) {
    if let Some(name) = names
        .get(info.account_id.as_str())
        .and_then(|named| named.get(info.id.as_str()))
    {
        info.title = Some(name.clone());
    }
}

/// What the list reads from storage once: each folder's name (by id and
/// by its canonical path), the projects by root, the newest session on
/// each conversation, the name the person last gave a session on each,
/// and the worktree homes.
struct ListInputs {
    labels: HashMap<String, String>,
    folders: HashMap<std::path::PathBuf, String>,
    projects: HashMap<std::path::PathBuf, String>,
    sessions: HashMap<(String, String), juggler_core::storage::ConversationLink>,
    /// F-rc3g-4 (the 0.4.6 rc3g walk: after Stop, g-turn's row read its
    /// first prompt while it stood as its own row): account →
    /// conversation → the name the person gave the newest of AI
    /// Juggler's sessions on it that has one. Every row of it says that
    /// name, as the cost table does, over its app's and its transcript's.
    names: HashMap<String, HashMap<String, String>>,
    homes: Vec<juggler_core::storage::WorktreeHome>,
    /// The conversations that last closed during a turn, by (Account, id).
    closed_mid_turn: std::collections::HashSet<(String, String)>,
}

/// The AI Juggler session a conversation's row is (`run`: the newest on
/// it), as every list, count and the rail read it: they show that session
/// instead of the conversation. Not while an ended session's conversation
/// is open now (`live`): no process of that session runs it, so another
/// app does (the 0.4.6 rc2 walk: continued in AI Juggler's terminal and
/// stopped there, then opened in its Claude app profile, it showed only
/// as the ended terminal run under the CLI App, and the profile said
/// "nothing open"). Then the row is the conversation's own, in the App its
/// process runs in (ADR-0032); once that process ends, the session is it
/// again (0.4.6's rule for an ended conversation).
pub(crate) fn stands_for(
    run: Option<&juggler_core::storage::ConversationLink>,
    live: Option<&super::scan::LiveEntry>,
) -> Option<String> {
    run.filter(|run| !(run.ended && live.is_some()))
        .map(|run| run.session.clone())
}

impl ListInputs {
    fn read(state: &Arc<AppState>) -> AppResult<Self> {
        let storage = lock_storage_arc(state)?;
        let homes = storage.projects().worktree_homes()?;
        let accounts = storage.accounts().list()?;
        let folders: HashMap<std::path::PathBuf, String> = accounts
            .iter()
            .map(|account| {
                (
                    std::fs::canonicalize(&account.state_dir)
                        .unwrap_or_else(|_| account.state_dir.clone()),
                    account.label.clone(),
                )
            })
            .collect();
        let labels: HashMap<String, String> = accounts
            .into_iter()
            .map(|account| (account.id.to_string(), account.label))
            .collect();
        let projects =
            crate::features::projects::by_root(&storage, |project| project.id.to_string())?;
        // The newest session on each account's conversation (a later one
        // replaces an earlier in the map).
        let sessions: HashMap<(String, String), juggler_core::storage::ConversationLink> = storage
            .sessions()
            .conversation_links()?
            .into_iter()
            .map(|link| ((link.account.clone(), link.conversation.clone()), link))
            .collect();
        // Oldest first: the newest name stays in the map.
        let mut names: HashMap<String, HashMap<String, String>> = HashMap::new();
        for (account, conversation, label) in storage.sessions().conversation_labels()? {
            names
                .entry(account)
                .or_default()
                .insert(conversation, label);
        }
        Ok(Self {
            labels,
            folders,
            projects,
            sessions,
            names,
            homes,
            closed_mid_turn: storage.sightings().closed_mid_turn()?.into_iter().collect(),
        })
    }
}

/// F94 (the AJ-E2317 class): the App `account_id`'s conversation `id` is
/// in, decided as its row's ([`owner`]): a switch's source is that App,
/// by its id, never its folder's CLI App found again from the account.
///
/// # Errors
///
/// [`AppError::Refused`](crate::error::AppError) when the conversation
/// isn't there any more.
pub(crate) fn app_of_conversation(
    state: &Arc<AppState>,
    account_id: &str,
    id: &str,
) -> AppResult<String> {
    let conversation = super::find(state, account_id, id)?;
    let live = state
        .conversations
        .live_entry(account_id, &conversation.tool, id);
    let desktop = crate::features::places::desktop_apps(state);
    Ok(owner(
        state,
        &mut HashMap::new(),
        &desktop,
        &conversation,
        live.as_ref(),
    ))
}

/// ADR-0032: a conversation's App, from its process while it's open,
/// else where it was last seen (`hosts`: each tool's host apps, read once).
fn owner(
    state: &Arc<AppState>,
    hosts: &mut HashMap<String, Vec<String>>,
    desktop: &crate::features::places::DesktopApps,
    conversation: &super::Conversation,
    live: Option<&super::scan::LiveEntry>,
) -> String {
    match live {
        Some(entry) => crate::features::presence::live_owner(
            hosts.entry(conversation.tool.clone()).or_insert_with(|| {
                crate::features::presence::tool_hosts(&state.registry, &conversation.tool)
            }),
            entry.places.first(),
            &conversation.account_id,
        ),
        None => crate::features::places::app_of(
            desktop,
            None,
            Some(&conversation.account_id),
            Some(&crate::features::places::book::conversation_key(
                &conversation.tool,
                &conversation.summary.id,
            )),
            conversation.summary.started_in.is_none(),
        ),
    }
}

/// A row's title: a desktop profile's own copy goes by the app's title
/// for it (what its sidebar shows, as the live view gives an open one;
/// the go sitting's rerun named rows by their first prompt), else the
/// transcript's.
fn row_title(
    state: &Arc<AppState>,
    folder: &str,
    tool: &str,
    summary: &juggler_adapter::conversation::ConversationSummary,
) -> Option<String> {
    let key = crate::features::places::book::conversation_key(tool, &summary.id);
    crate::features::places::record_title(state, folder, &key).or_else(|| summary.title.clone())
}

/// What a row carries besides its conversation, read once for the list:
/// who started it, whether its app archived it, whether it's archived
/// here (0.4.1), whether its desktop App's records list it (0.4.3).
struct Marks {
    parents: HashMap<(String, String), String>,
    app_archived: std::collections::HashSet<(String, String)>,
    here: std::collections::HashSet<String>,
    records: Arc<crate::features::places::RecordIndex>,
}

impl Marks {
    fn read(state: &Arc<AppState>) -> Self {
        Self {
            parents: started_from(state),
            app_archived: state
                .conversations
                .live_model()
                .archived
                .into_iter()
                .collect(),
            here: super::archive::archived(state),
            records: crate::features::places::record_index(state),
        }
    }

    fn parent(&self, tool: &str, id: &str) -> Option<String> {
        self.parents.get(&(tool.to_owned(), id.to_owned())).cloned()
    }

    /// An open app's sidebar hides it, or (0.4.3) its records archive it,
    /// the app open or closed.
    fn app_archived(&self, folder: &str, tool: &str, id: &str) -> bool {
        self.app_archived
            .contains(&(tool.to_owned(), id.to_owned()))
            || self.records.archived(
                folder,
                &crate::features::places::book::conversation_key(tool, id),
            )
    }

    /// 0.4.3: App `app` is a desktop App whose own records don't list it.
    fn unlisted(&self, app: &str, folder: &str, tool: &str, id: &str) -> bool {
        self.records.leaves_out(
            app,
            folder,
            &crate::features::places::book::conversation_key(tool, id),
        )
    }

    fn here(&self, account: &str, id: &str) -> bool {
        self.here.contains(&super::archive::key_of(account, id))
    }

    /// 0.4.3 (D-102): a script's run (`claude -p`, `codex exec`) is History
    /// only, as its tool's own pickers leave it out: no App lists or counts
    /// it, so none makes or keeps a CLI App. Kept: one AI Juggler ran
    /// (`ours`, an AI Juggler session is on it: its own Claude sessions run
    /// as `claude -p` and count once, as that session), and one a desktop
    /// App's own records list in `folder` (the Claude app adopted it: its
    /// sidebar has it).
    fn script_only(
        &self,
        summary: &juggler_adapter::conversation::ConversationSummary,
        ours: bool,
        folder: &str,
        tool: &str,
    ) -> bool {
        summary.by_script
            && !ours
            && !self.records.listed(
                folder,
                &crate::features::places::book::conversation_key(tool, &summary.id),
            )
    }
}

/// 0.3.9: who started whom, as the running apps record it (a Claude app
/// side session's parent), `(tool, conversation)` → the one it was started
/// from: read once for every row.
pub(crate) fn started_from(state: &Arc<AppState>) -> HashMap<(String, String), String> {
    state
        .conversations
        .live_model()
        .started
        .into_iter()
        .map(|link| ((link.tool, link.session_id), link.parent))
        .collect()
}

/// AJ-E2101: what the live view says of an open conversation: where it's
/// open, its state, when it was last viewed, and the app's own title (what
/// its sidebar shows).
fn with_live(
    info: &mut ConversationInfo,
    entry: &super::scan::LiveEntry,
    folders: &HashMap<std::path::PathBuf, String>,
) {
    info.live = true;
    info.inactive = false;
    info.places = entry
        .places
        .iter()
        .map(|place| place_info(place, folders))
        .collect();
    info.pid = info.places.first().map(|place| place.pid);
    info.state = entry.state.map(|state| state.word().to_owned());
    info.probably = entry.probably && info.state.is_some();
    info.viewed_ms = entry.viewed_ms;
    info.background = entry.background;
    if let Some(title) = &entry.app_title {
        info.title = Some(title.clone());
    }
}

/// One place in words: the app, then its instance or the profile.
fn place_info(
    place: &super::scan::Place,
    folders: &HashMap<std::path::PathBuf, String>,
) -> PlaceInfo {
    let profile = place.profile.as_ref().map(|dir| {
        folders.get(dir).cloned().unwrap_or_else(|| {
            dir.file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default()
        })
    });
    let app = place
        .host
        .as_ref()
        .map(|host| host.name.clone())
        .unwrap_or_default();
    let shown = place
        .host
        .as_ref()
        .map(|host| host.shown.clone())
        .unwrap_or_default();
    let instance = place.host.as_ref().and_then(|host| host.instance.clone());
    let label = [Some(shown.clone()), instance.clone()]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    PlaceInfo {
        app_id: place.host.as_ref().and_then(|host| host.app_id.clone()),
        app,
        shown,
        profile,
        instance,
        pid: place.pid,
        kind: place.host.as_ref().and_then(|host| host.kind).map(|kind| {
            match kind {
                juggler_adapter::live::HostKind::Desktop => "desktop",
                juggler_adapter::live::HostKind::Terminal => "terminal",
                juggler_adapter::live::HostKind::Editor => "editor",
            }
            .to_owned()
        }),
        app_pid: place.host.as_ref().map(|host| host.pid),
        label,
    }
}

/// Whether the conversation list is still being built for the first time
/// ([`super::building`]), how far it is, and whether its last pass
/// failed: the window shows a quiet line until it's built.
///
/// # Errors
///
/// None: an `AppResult` for the IPC's shape.
#[tauri::command]
pub async fn conversations_building(
    state: tauri::State<'_, Arc<AppState>>,
) -> AppResult<super::list_build::ListBuildInfo> {
    Ok(super::list_build::info(state.inner()))
}

/// The first build's Try again: one pass now, off the IPC thread (the
/// background pass would try again within 15 s anyway); the window is
/// told how it went.
///
/// # Errors
///
/// None: an `AppResult` for the IPC's shape.
#[tauri::command]
pub async fn conversations_build_again(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
) -> AppResult<()> {
    use crate::events::{AppEvent, EmitEvent};
    let state = Arc::clone(state.inner());
    state.conversations.build.retry();
    tauri::async_runtime::spawn_blocking(move || {
        let tell = || app.emit_event(AppEvent::ConversationsChanged, super::CHANGED_INDEX);
        super::list_build::tick_and_tell(&state, super::PROGRESS_EVERY, &tell);
    });
    Ok(())
}

/// The conversations the window holds (AJ-E1529: the rail, a project's
/// page, Accounts' running counts, the go-to palette): every one open now
/// or in an app's sidebar, and the newest [`RECENT`] of the last week
/// (0.1.5 review: it sent every conversation ever had, every few
/// seconds). History and the Sessions tabs page the rest
/// (`sessions_page`).
///
/// # Errors
///
/// As [`list_impl`].
#[tauri::command]
pub async fn conversations_list(
    state: tauri::State<'_, Arc<AppState>>,
) -> AppResult<Vec<ConversationInfo>> {
    crate::ipc::blocking(state.inner(), "the conversations", |state| {
        working_impl(state, crate::commands::now_millis())
    })
    .await
}

/// One conversation, by its account and id, as [`conversations_list`]
/// has it: a page opened for one past the window's working set (an old
/// one, from History or a project's Sessions). `None` when it's gone.
///
/// # Errors
///
/// As [`list_impl`].
#[tauri::command]
pub async fn conversations_get(
    state: tauri::State<'_, Arc<AppState>>,
    account_id: String,
    conversation_id: String,
) -> AppResult<Option<ConversationInfo>> {
    crate::ipc::blocking(state.inner(), "the conversation", move |state| {
        Ok(list_impl(state)?
            .into_iter()
            .find(|c| c.account_id == account_id && c.id == conversation_id))
    })
    .await
}

/// 0.3.4: the sessions `conversation_id` (of `tool`) started, newest
/// first, as a running app records them; none when no app does (a tool
/// that records no such link, or its app isn't open). Read from what the
/// live refresher last saw: no file is read here.
#[must_use]
pub fn started_impl(
    state: &Arc<AppState>,
    tool: &str,
    conversation_id: &str,
) -> Vec<StartedSessionInfo> {
    let mut started: Vec<StartedSessionInfo> = state
        .conversations
        .live_model()
        .started
        .into_iter()
        .filter(|link| link.tool == tool && link.parent == conversation_id)
        .map(|link| StartedSessionInfo {
            tool: link.tool,
            conversation_id: link.session_id,
            title: link.title,
            last_activity_ms: link.last_activity_ms,
        })
        .collect();
    newest_started(&mut started);
    started
}

/// AJ-E3106 R5: the most sessions one session's list holds (the page
/// shows them ten at a time).
pub const STARTED_MAX: usize = 100;

/// The newest first (no activity yet last), at most [`STARTED_MAX`].
fn newest_started(started: &mut Vec<StartedSessionInfo>) {
    started.sort_by_key(|row| std::cmp::Reverse(row.last_activity_ms));
    started.truncate(STARTED_MAX);
}

#[cfg(test)]
mod started_tests {
    use super::{STARTED_MAX, StartedSessionInfo, newest_started};

    #[test]
    fn the_sessions_it_started_come_newest_first_and_bounded() {
        let mut started: Vec<StartedSessionInfo> = (0..(STARTED_MAX + 20))
            .map(|n| StartedSessionInfo {
                tool: "claude-desktop".into(),
                conversation_id: format!("c{n}"),
                title: Some(format!("Session {n}")),
                last_activity_ms: (n % 7 != 0).then_some(i64::try_from(n).unwrap()),
            })
            .collect();
        newest_started(&mut started);
        assert_eq!(started.len(), STARTED_MAX);
        let newest = (0..(STARTED_MAX + 20)).rev().find(|n| n % 7 != 0).unwrap();
        assert_eq!(started[0].conversation_id, format!("c{newest}"));
        let times: Vec<Option<i64>> = started.iter().map(|s| s.last_activity_ms).collect();
        assert!(
            times.windows(2).all(|pair| pair[0] >= pair[1]),
            "newest first"
        );
    }
}

/// The sessions a session started ([`started_impl`]).
///
/// # Errors
///
/// None today; a `Result` for the IPC contract.
#[tauri::command]
pub async fn conversations_started(
    state: tauri::State<'_, Arc<AppState>>,
    tool: String,
    conversation_id: String,
) -> AppResult<Vec<StartedSessionInfo>> {
    Ok(started_impl(state.inner(), &tool, &conversation_id))
}

/// How many recent conversations (not open) the window holds.
pub const RECENT: usize = 200;
/// How far back they go.
pub const RECENT_MS: i64 = 7 * 24 * 3_600_000;

/// The working set of `all` (newest first, as [`list_impl`] gives it):
/// open or in a sidebar, and the newest [`RECENT`] of the last week.
#[must_use]
pub fn working(all: Vec<ConversationInfo>, now_ms: i64) -> Vec<ConversationInfo> {
    let mut recent = 0;
    all.into_iter()
        .filter(|conversation| {
            if conversation.live || conversation.inactive {
                return true;
            }
            let at = conversation.last_activity_ms.or(conversation.started_ms);
            // Every one of the last day: the rail's "ended today" stays true.
            if at.is_some_and(|at| at >= now_ms - crate::features::sessions::read_model::DAY_MS) {
                return true;
            }
            let fresh = at.is_some_and(|at| at >= now_ms - RECENT_MS);
            if fresh && recent < RECENT {
                recent += 1;
                return true;
            }
            false
        })
        .collect()
}

/// The copyable resume line for a conversation-index session
/// (its account's and its own ids; nothing else from the UI).
///
/// # Errors
///
/// As [`super::resume_command_impl`].
#[tauri::command]
pub async fn conversations_resume_command(
    state: tauri::State<'_, Arc<AppState>>,
    account_id: String,
    conversation_id: String,
) -> AppResult<String> {
    crate::ipc::blocking(state.inner(), "the resume command", move |state| {
        super::resume_command_impl(state, &account_id, &conversation_id)
    })
    .await
}

/// "Continue as CLI" on a conversation started outside it.
///
/// # Errors
///
/// As [`super::continue_impl`].
#[tauri::command]
pub async fn conversations_continue(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
    account_id: String,
    conversation_id: String,
) -> AppResult<crate::features::launch::dto::LaunchResult> {
    let result = crate::ipc::blocking(state.inner(), "continuing the conversation", move |state| {
        super::continue_impl(state, &account_id, &conversation_id)
    })
    .await?;
    crate::features::sessions::read_model::emit_sessions(&app, state.inner())?;
    Ok(result)
}

/// AJ-E2102: Go to it, for any session open now (AI Juggler's or not):
/// brings its app forward by the app's own process, then what the app
/// allows, within 1.5 s, off the main thread. Never raises a permission
/// prompt, except with `ask`: the user's own "Open the session itself",
/// after a Go to it said macOS would ask once (0.4.1). `pid` picks one
/// place when it's open in several.
///
/// # Errors
///
/// As [`super::goto::go_to_impl`].
#[tauri::command]
pub async fn conversations_go_to(
    state: tauri::State<'_, Arc<AppState>>,
    app: tauri::AppHandle,
    account_id: String,
    conversation_id: String,
    pid: Option<u32>,
    ask: Option<bool>,
) -> AppResult<GoToOutcomeInfo> {
    crate::ipc::blocking(state.inner(), "going to the session", move |state| {
        super::goto::go_to_impl(
            state,
            &account_id,
            &conversation_id,
            pid,
            ask.unwrap_or(false),
            Arc::new(super::goto::MacDesktop),
            Some(super::goto::tell_window(app)),
        )
    })
    .await
}

/// AJ-E2104: a place's Open: brings the app whose process is `app_pid`
/// forward when an open session runs in it (never launches it), off the
/// main thread, within 1.5 s.
///
/// # Errors
///
/// As [`super::goto::bring_forward_impl`].
#[tauri::command]
pub async fn conversations_bring_forward(
    state: tauri::State<'_, Arc<AppState>>,
    app: tauri::AppHandle,
    app_pid: u32,
) -> AppResult<GoToOutcomeInfo> {
    crate::ipc::blocking(state.inner(), "bringing the app forward", move |state| {
        super::goto::bring_forward_impl(
            state,
            app_pid,
            Arc::new(super::goto::MacDesktop),
            Some(super::goto::tell_window(app)),
        )
    })
    .await
}

/// AJ-E2108: a session's last messages (up to 30 turns), read from the
/// end of its transcript while its page shows, with keys and tokens taken
/// out; kept nowhere. Deprecated in 0.3.5 for [`conversations_follow`]
/// (ADR-0024); kept for the read-only preview callers until its removal
/// in 0.4.0. `before` pages back, `from` follows along, `known`
/// (the stamp the page shows) answers `unchanged` without a read. Nothing
/// is read when the setting is off.
///
/// # Errors
///
/// As [`super::last_messages::last_messages_impl`].
#[tauri::command]
pub async fn conversations_last_messages(
    state: tauri::State<'_, Arc<AppState>>,
    account_id: String,
    conversation_id: String,
    known: Option<String>,
    before: Option<u64>,
    from: Option<u64>,
    max: Option<u32>,
) -> AppResult<super::last_messages::LastMessagesInfo> {
    let ask = super::last_messages::Ask {
        known,
        before,
        from,
        max: max.and_then(|max| usize::try_from(max).ok()),
    };
    crate::ipc::blocking(state.inner(), "the last messages", move |state| {
        super::last_messages::last_messages_impl(state, &account_id, &conversation_id, &ask)
    })
    .await
}

/// 0.3.5 (ADR-0024): follows a conversation while its page shows it:
/// its latest turns now (up to `max`, at most 60), redacted, then each
/// change on `channel` (turns new or grown, under stable ids), until the
/// page unfollows or stops saying it follows ([`conversations_keep`]).
/// Kept in memory only. Nothing is read when the setting is off.
///
/// # Errors
///
/// None today; the snapshot says what it couldn't read.
#[tauri::command]
pub async fn conversations_follow(
    state: tauri::State<'_, Arc<AppState>>,
    feeds: tauri::State<'_, Arc<super::feed::Feeds>>,
    account_id: String,
    conversation_id: String,
    max: Option<u32>,
    channel: tauri::ipc::Channel<super::feed::dto::ConversationDeltaInfo>,
) -> AppResult<super::feed::dto::ConversationSnapshotInfo> {
    let feeds = Arc::clone(feeds.inner());
    crate::ipc::blocking(state.inner(), "the conversation", move |state| {
        let path = state.conversations.path_of(&account_id, &conversation_id);
        let key = super::feed::FeedKey {
            account: account_id,
            conversation: conversation_id,
            subagent: None,
        };
        Ok(super::feed::follow_impl(
            state,
            &feeds,
            key,
            path,
            max,
            Arc::new(channel),
        ))
    })
    .await
}

/// 0.3.5: stops following (the page closed or was hidden).
///
/// # Errors
///
/// None today.
#[tauri::command]
pub async fn conversations_unfollow(
    state: tauri::State<'_, Arc<AppState>>,
    feeds: tauri::State<'_, Arc<super::feed::Feeds>>,
    subscription: u64,
) -> AppResult<()> {
    let feeds = Arc::clone(feeds.inner());
    crate::ipc::blocking(state.inner(), "the conversation", move |_| {
        super::feed::unfollow_impl(&feeds, subscription);
        Ok(())
    })
    .await
}

/// 0.3.5: the page still follows `subscriptions` (every half minute):
/// their leases go on. Answers those that ended, to follow again.
///
/// # Errors
///
/// None today.
#[tauri::command]
pub async fn conversations_keep(
    state: tauri::State<'_, Arc<AppState>>,
    feeds: tauri::State<'_, Arc<super::feed::Feeds>>,
    subscriptions: Vec<u64>,
) -> AppResult<Vec<u64>> {
    let feeds = Arc::clone(feeds.inner());
    crate::ipc::blocking(state.inner(), "the conversation", move |_| {
        let asked: Vec<u64> = subscriptions.into_iter().take(64).collect();
        Ok(feeds.keep(&asked, std::time::Instant::now()))
    })
    .await
}

/// 0.3.5: a page of the turns before `before` (a shown turn's offset)
/// in a followed conversation (up to `max`, at most 60). An answer with
/// no turns and an `earlier` passed a long stretch with none: read on.
///
/// # Errors
///
/// None today; the page says what it couldn't read.
#[tauri::command]
pub async fn conversations_earlier(
    state: tauri::State<'_, Arc<AppState>>,
    feeds: tauri::State<'_, Arc<super::feed::Feeds>>,
    subscription: u64,
    before: u64,
    max: Option<u32>,
) -> AppResult<super::feed::dto::EarlierPageInfo> {
    let feeds = Arc::clone(feeds.inner());
    let max = max
        .and_then(|max| usize::try_from(max).ok())
        .unwrap_or(super::feed::PAGE_DEFAULT);
    crate::ipc::blocking(state.inner(), "earlier messages", move |_| {
        Ok(feeds.earlier(subscription, before, max))
    })
    .await
}

/// AJ-E3402: find `query` in the conversation the read `subscription`
/// was given (`generation`): the lines whose shown words hold it, newest
/// first, before `before` (its end when `None`); bounded, with where to
/// go on from. Read when asked, kept nowhere, redacted as shown.
///
/// # Errors
///
/// None today; the answer says what it couldn't read.
#[tauri::command]
pub async fn conversations_find(
    state: tauri::State<'_, Arc<AppState>>,
    feeds: tauri::State<'_, Arc<super::feed::Feeds>>,
    subscription: u64,
    generation: u32,
    query: String,
    before: Option<u64>,
) -> AppResult<super::feed::find::FindPageInfo> {
    let feeds = Arc::clone(feeds.inner());
    crate::ipc::blocking(state.inner(), "find in the conversation", move |state| {
        Ok(super::feed::find::find_impl(
            state,
            &feeds,
            subscription,
            generation,
            &query,
            before,
        ))
    })
    .await
}

/// AJ-E3401: a call's detail (what it printed, what it changed, the plan
/// it wrote, what a web call found), read again by its lines' offsets in
/// the read `subscription` was given (`generation`), redacted, kept
/// nowhere.
///
/// # Errors
///
/// None today; the answer says what it couldn't read.
#[tauri::command]
#[allow(
    clippy::too_many_arguments,
    reason = "the reference, as the page holds it"
)]
pub async fn conversations_call_detail(
    state: tauri::State<'_, Arc<AppState>>,
    feeds: tauri::State<'_, Arc<super::feed::Feeds>>,
    subscription: u64,
    generation: u32,
    kind: String,
    call_line: Option<u64>,
    result_line: Option<u64>,
    call_id: String,
) -> AppResult<super::feed::media::CallDetailInfo> {
    let feeds = Arc::clone(feeds.inner());
    crate::ipc::blocking(state.inner(), "the call's detail", move |state| {
        Ok(super::feed::media::detail_impl(
            state,
            &feeds,
            subscription,
            generation,
            &kind,
            call_line,
            result_line,
            &call_id,
        ))
    })
    .await
}

/// AJ-E3401: picture `nth` of the line at `line` in the read
/// `subscription` was given: checked (PNG, JPEG, GIF or WebP, at most
/// 20 MB, never a web address) and kept in the "Conversation images"
/// cache.
///
/// # Errors
///
/// None today; the answer says why it isn't shown.
#[tauri::command]
pub async fn conversations_image(
    state: tauri::State<'_, Arc<AppState>>,
    feeds: tauri::State<'_, Arc<super::feed::Feeds>>,
    subscription: u64,
    generation: u32,
    line: u64,
    nth: u16,
) -> AppResult<super::feed::media::ConversationImageInfo> {
    let feeds = Arc::clone(feeds.inner());
    crate::ipc::blocking(state.inner(), "the picture", move |state| {
        Ok(super::feed::media::image_impl(
            state,
            &feeds,
            subscription,
            generation,
            line,
            nth,
        ))
    })
    .await
}

/// AJ-E3401: saves a picture where the user picks in the Mac's own save
/// panel (opened here, never a path from the page). True when saved,
/// false when they cancelled.
///
/// # Errors
///
/// [`AppError::Validation`] when the picture can't be given;
/// [`AppError::Io`] when the file can't be written.
#[tauri::command]
pub async fn conversations_image_save(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
    feeds: tauri::State<'_, Arc<super::feed::Feeds>>,
    subscription: u64,
    generation: u32,
    line: u64,
    nth: u16,
) -> AppResult<bool> {
    use tauri_plugin_dialog::DialogExt as _;
    let feeds = Arc::clone(feeds.inner());
    let (bytes, name) = crate::ipc::blocking(state.inner(), "the picture", move |state| {
        super::feed::media::picture_to_save(state, &feeds, subscription, generation, line, nth)
            .map_err(|why| AppError::Validation {
                subject: "picture",
                message: format!("The picture can't be saved ({why})."),
            })
    })
    .await?;
    let picked = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_file_name(name)
            .blocking_save_file()
            .and_then(|path| path.into_path().ok())
    })
    .await
    .map_err(|error| AppError::Io {
        context: "open the save panel",
        message: error.to_string(),
    })?;
    let Some(path) = picked else {
        return Ok(false);
    };
    std::fs::write(&path, bytes).map_err(|error| AppError::Io {
        context: "save the picture",
        message: error.to_string(),
    })?;
    Ok(true)
}

/// AJ-E3401: opens a link from a conversation in the browser, after the
/// page showed its whole address and the user confirmed (http and https
/// only, `webview_guard::Opened::ByUser`).
///
/// # Errors
///
/// [`AppError::Validation`] for an address that isn't a web address.
#[tauri::command]
pub async fn conversations_open_link(app: tauri::AppHandle, url: String) -> AppResult<()> {
    crate::webview_guard::open_web(&app, url, crate::webview_guard::Opened::ByUser)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conversation(id: &str, last_ms: i64, live: bool, inactive: bool) -> ConversationInfo {
        ConversationInfo {
            started_ms: Some(last_ms),
            last_activity_ms: Some(last_ms),
            live,
            inactive,
            ..crate::test_support::conversation(id)
        }
    }

    #[test]
    fn the_window_holds_what_is_open_and_the_newest_of_the_last_week() {
        let now = 100 * RECENT_MS;
        let mut all = vec![
            conversation("old-but-open", 0, true, false),
            conversation("in-a-sidebar", 0, false, true),
        ];
        // Newest first, as the index gives them: 10 today, 300 this week, older.
        let day = crate::features::sessions::read_model::DAY_MS;
        all.extend((0..10).map(|n| conversation(&format!("today-{n}"), now - n, false, false)));
        all.extend(
            (0..300).map(|n| conversation(&format!("week-{n}"), now - day - 1 - n, false, false)),
        );
        all.push(conversation(
            "last-month",
            now - 2 * RECENT_MS,
            false,
            false,
        ));
        let kept = working(all, now);
        let ids: Vec<&str> = kept.iter().map(|c| c.id.as_str()).collect();
        assert!(ids.contains(&"old-but-open") && ids.contains(&"in-a-sidebar"));
        assert_eq!(
            kept.len(),
            2 + 10 + RECENT,
            "all of today's, 200 of the week's"
        );
        assert!(
            ids.contains(&"week-0") && !ids.contains(&"week-250") && !ids.contains(&"last-month")
        );
    }

    /// AJ-E805: the working set made from its candidates alone (open, idle
    /// in an app, active this week) is the one made from every
    /// conversation: the list and Needs you made every conversation on the
    /// Mac into a row, on each change and every 5 s, to keep a few hundred.
    #[test]
    fn the_working_set_from_its_candidates_is_the_whole_lists() {
        let dir = tempfile::tempdir().unwrap();
        let state = crate::test_support::bare_state(dir.path().join("data"));
        let now = crate::commands::now_millis();
        let day = crate::features::sessions::read_model::DAY_MS;
        let add = |path: String, id: &str, last: i64| {
            let summary = juggler_adapter::conversation::ConversationSummary {
                id: id.to_owned(),
                started_ms: Some(last - 1),
                last_ms: Some(last),
                ..juggler_adapter::conversation::ConversationSummary::default()
            };
            let conversation = super::super::Conversation {
                summary,
                account_id: "a".to_owned(),
                tool: "t".to_owned(),
                path: std::path::PathBuf::from(&path),
                folder: None,
            };
            state.conversations.files.lock().unwrap().insert(
                std::path::PathBuf::from(path),
                super::super::Entry {
                    len: 1,
                    modified: None,
                    conversation: Some(conversation),
                    complete: true,
                },
            );
        };
        for n in 0..30 {
            add(format!("/x/today-{n}"), &format!("today-{n}"), now - n);
        }
        for n in 0..250 {
            add(
                format!("/x/week-{n}"),
                &format!("week-{n}"),
                now - day - 1 - n * 1000,
            );
        }
        for n in 0..80 {
            add(
                format!("/x/old-{n}"),
                &format!("old-{n}"),
                now - 3 * RECENT_MS - n,
            );
        }
        // A thread in two files: its old one gives its start.
        add("/x/thread-1".to_owned(), "thread", now - 2 * RECENT_MS);
        add("/x/thread-2".to_owned(), "thread", now - 1000);
        // An old one idle in an app's sidebar.
        state.conversations.inactive.lock().unwrap().insert((
            "a".to_owned(),
            "t".to_owned(),
            "old-3".to_owned(),
        ));
        let key =
            |c: &ConversationInfo| (c.id.clone(), c.started_ms, c.last_activity_ms, c.inactive);
        let whole: Vec<_> = working(list_impl(&state).unwrap(), now)
            .iter()
            .map(key)
            .collect();
        let fast: Vec<_> = working_impl(&state, now).unwrap().iter().map(key).collect();
        assert_eq!(fast, whole);
        assert!(fast.iter().any(|row| row.0 == "old-3" && row.3));
        assert!(
            fast.iter()
                .any(|row| row.0 == "thread" && row.1 == Some(now - 2 * RECENT_MS - 1))
        );
        assert_eq!(fast.len(), 30 + RECENT + 2, "{}", fast.len());
    }

    /// 0.3.9 (the maintainer's walk of 2026-11-04): a Claude app side
    /// session showed as a sibling of the session that started it. Each
    /// row says what it was started from, as the app recorded it.
    #[test]
    fn a_session_started_from_another_says_which() {
        use crate::features::conversations::scan::{LiveModel, StartedLink};
        let work = tempfile::tempdir().unwrap();
        let root = work.path().canonicalize().unwrap();
        let repo = root.join("Dev/app");
        std::fs::create_dir_all(repo.join(".git")).unwrap();
        let config = root.join("setup");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(config.join("settings.json"), "{}").unwrap();
        let dir = config
            .join("projects")
            .join(repo.to_string_lossy().replace(['/', '.'], "-"));
        std::fs::create_dir_all(&dir).unwrap();
        for id in ["plan", "ws-a", "alone"] {
            std::fs::write(
                dir.join(format!("{id}.jsonl")),
                format!(
                    "{{\"type\":\"user\",\"sessionId\":\"{id}\",\"cwd\":\"{}\",\"timestamp\":\"2026-10-21T10:00:00.000Z\",\"message\":{{\"role\":\"user\",\"content\":\"{id}\"}}}}\n",
                    repo.display()
                ),
            )
            .unwrap();
        }
        let mut registry = juggler_adapter::AdapterRegistry::new();
        registry.register(Arc::new(juggler_adapters::ClaudeCodeAdapter::with_bin(
            "/bin/true",
        )));
        let state = Arc::new(
            crate::state::AppState::init_with_registry(root.join("app-data"), registry).unwrap(),
        );
        crate::test_support::claude_in_place(&state, &config, "Work");
        state.conversations.set_live_model(LiveModel {
            started: vec![StartedLink {
                tool: "claude-code".into(),
                parent: "plan".into(),
                session_id: "ws-a".into(),
                title: None,
                last_activity_ms: None,
            }],
            ..LiveModel::default()
        });
        let listed = list_impl(&state).unwrap();
        let from = |id: &str| {
            listed
                .iter()
                .find(|row| row.id == id)
                .unwrap()
                .started_from
                .clone()
        };
        assert_eq!(from("ws-a").as_deref(), Some("plan"));
        assert_eq!(from("plan"), None);
        assert_eq!(from("alone"), None);
    }
}
