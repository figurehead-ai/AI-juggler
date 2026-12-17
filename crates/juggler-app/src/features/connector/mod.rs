//! AJ-E3013 (D-116, D-119) and AJ-E3015 (D-198): AI Juggler's connector
//! in an App of either kind, on the user's say-so, and a pool's members
//! that read through it as the canvas shows them.
//!
//! - **What it is** comes from the App's tool's adapter, for the App's
//!   kind, as data (`ToolRuntime::app_connector`): the Claude plugin
//!   folder (a Claude app profile's or a Claude Code CLI App's own), the
//!   Codex one `config.toml` table. Two Apps on one config folder (a
//!   desktop profile and its folder's CLI App) share one connector and
//!   one record of it. The writer is one for every
//!   tool (`juggler_adapters::connector_files`): only into that App's own
//!   config folder, never through a link, never a secret, never the
//!   Keychain.
//! - **Preview** shows each file before and after; **Add** writes and
//!   records each file's fingerprint here (`connectors.json`, `0600`, in
//!   AI Juggler's data folder) so **Remove** takes out exactly what it
//!   wrote, all or nothing: a file someone changed refuses it, named, and
//!   **Remove anyway** (the person's confirmed choice) deletes it too;
//!   **status** says absent, current, outdated or changed.
//! - **A pool's desktop members** ([`desktop_members_impl`]): each one's
//!   App, its connector, whether one of its sessions called lately (the
//!   attestation's facts, `Storage::attested`), and whether a new pool
//!   message wakes it (the pool at Full, or a rule, and an App that can
//!   be woken) or waits for its next turn.
//!
//! Nothing here starts, stops or types into an app.

pub mod commands;
pub mod dto;
pub(crate) mod reach;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use juggler_adapter::SharedAdapter;
use juggler_adapter::connector::{ConnectorInput, ConnectorPlan};
use juggler_adapter::peer::{AppKind, AppPeer};
use juggler_adapters::connector_files::{self, ConnectorRecord, ConnectorState};
use juggler_agentbridge::wire;
use juggler_core::model::{AccountId, HarnessId};
use juggler_core::storage::MemberRef;

use self::dto::{
    ConnectorFileInfo, ConnectorPreviewInfo, ConnectorRemovalInfo, ConnectorStatusInfo,
    DesktopMemberInfo,
};
use crate::error::{AppError, AppResult};
use crate::features::switch_setup::GetItInfo;
use crate::state::AppState;

/// The records of what Add wrote, by App, in AI Juggler's data folder.
const RECORDS: &str = "connectors.json";

/// Held while the records are read and written again (commands run in
/// parallel; two saves at once would drop one).
static WRITING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// An App the connector can go into.
struct Target {
    app_id: String,
    kind: AppKind,
    label: String,
    config_dir: PathBuf,
    adapter: SharedAdapter,
    /// The other Apps on the same config folder: one connector there, so
    /// one record of it, whichever App added it.
    sharing: Vec<String>,
}

impl Target {
    /// The key its record is kept under: its own, else the record another
    /// App on its folder keeps.
    fn key(&self, records: &BTreeMap<String, ConnectorRecord>) -> String {
        if records.contains_key(&self.app_id) {
            return self.app_id.clone();
        }
        self.sharing
            .iter()
            .find(|other| records.contains_key(*other))
            .unwrap_or(&self.app_id)
            .clone()
    }

    /// Its tool's half of the attestation, for its kind.
    fn peer(&self) -> Option<&dyn AppPeer> {
        self.adapter.app_peer(self.kind)
    }
}

fn load(state: &Arc<AppState>) -> BTreeMap<String, ConnectorRecord> {
    std::fs::read_to_string(state.data_dir.join(RECORDS))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save(state: &Arc<AppState>, records: &BTreeMap<String, ConnectorRecord>) -> AppResult<()> {
    let text = serde_json::to_string_pretty(records)
        .map_err(|error| AppError::Refused(error.to_string()))?;
    juggler_platform::private_fs::write_private(&state.data_dir.join(RECORDS), text.as_bytes())
        .map_err(|error| AppError::io("keep what the connector wrote", &error))
}

/// Why the connector can't go into an App: a code the window words
/// (`ConnectorStatusInfo::unavailable`) and the words for logs (`why_not`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Why {
    /// AI Juggler doesn't know the App, or its tool.
    UnknownApp(String),
    /// The connector isn't offered there (an App whose sessions can't be
    /// told apart yet: a Codex app or CLI until lab probe C2).
    NotOffered(String),
    /// The App's tool has no connector for its kind of App.
    NoConnector(String),
    /// The App has no config folder AI Juggler knows yet.
    NoFolder(String),
    /// No juggler-agent beside AI Juggler (or no socket for its data).
    Missing(String),
    /// juggler-agent is there, in a folder others own or can write.
    UnsafeLocation(PathBuf),
}

impl Why {
    /// Its code on the wire.
    pub(crate) const fn code(&self) -> &'static str {
        match self {
            Self::UnknownApp(_) => "unknown_app",
            Self::NotOffered(_) => "not_offered",
            Self::NoConnector(_) => "no_connector",
            Self::NoFolder(_) => "no_folder",
            Self::Missing(_) => "missing",
            Self::UnsafeLocation(_) => "unsafe_location",
        }
    }

    /// Its words (logs, `why_not`).
    pub(crate) fn words(&self) -> String {
        match self {
            Self::UnknownApp(words)
            | Self::NotOffered(words)
            | Self::NoConnector(words)
            | Self::NoFolder(words)
            | Self::Missing(words) => words.clone(),
            Self::UnsafeLocation(folder) => format!(
                "AI Juggler's juggler-agent is in a folder others can write ({}), so it isn't run",
                folder.display()
            ),
        }
    }
}

impl From<Why> for AppError {
    fn from(why: Why) -> Self {
        Self::Refused(why.words())
    }
}

/// The App `app_id`, when the connector can go into it; else why not.
fn target(state: &Arc<AppState>, app_id: &str) -> Result<Target, Why> {
    let storage = state
        .storage
        .lock()
        .map_err(|_| Why::UnknownApp("AI Juggler is busy".to_owned()))?;
    let app = storage
        .apps()
        .get(app_id)
        .ok()
        .flatten()
        .ok_or_else(|| Why::UnknownApp("AI Juggler doesn't know this app".to_owned()))?;
    let kind = AppKind::of_row(&app.kind)
        .ok_or_else(|| Why::UnknownApp("AI Juggler doesn't know this kind of app".to_owned()))?;
    let adapter = state
        .registry
        .get(&HarnessId::new(app.tool.as_str()))
        .ok_or_else(|| {
            Why::UnknownApp("AI Juggler has no adapter for this app's tool".to_owned())
        })?;
    if adapter.app_connector(kind).is_none() {
        return Err(Why::NoConnector(format!(
            "AI Juggler has no connector for {} yet",
            adapter.spec().display_name
        )));
    }
    let folder = app.folder_id.clone().ok_or_else(|| {
        Why::NoFolder("AI Juggler hasn't seen which folder this app's sessions use yet: open a session in it once".to_owned())
    })?;
    let config_dir = storage
        .accounts()
        .get(&AccountId::new(folder))
        .map_err(|_| Why::NoFolder("this app's folder isn't one AI Juggler keeps".to_owned()))?
        .state_dir;
    let label = app.label.clone().unwrap_or_else(|| {
        app.instance_dir
            .as_deref()
            .and_then(|dir| Path::new(dir).file_name())
            .map_or_else(
                || adapter.spec().display_name,
                |name| name.to_string_lossy().into_owned(),
            )
    });
    let sharing = storage
        .apps()
        .list()
        .unwrap_or_default()
        .into_iter()
        .filter(|other| other.id != app.id && other.folder_id == app.folder_id)
        .map(|other| other.id)
        .collect();
    Ok(Target {
        app_id: app.id,
        kind,
        label,
        config_dir,
        adapter,
        sharing,
    })
}

/// The App `app_id`, when the connector is offered there (its adapter
/// may say it isn't yet: a Codex app thread can't be told apart).
fn offered(state: &Arc<AppState>, app_id: &str) -> Result<Target, Why> {
    let target = target(state, app_id)?;
    match target.peer().and_then(AppPeer::not_offered) {
        Some(why) => Err(Why::NotOffered(why)),
        None => Ok(target),
    }
}

/// The connector for this edition of AI Juggler in `target`.
fn plan_for(state: &Arc<AppState>, target: &Target) -> Result<ConnectorPlan, Why> {
    let agent = state
        .agent_bridge
        .program_or_why()
        .map_err(|why| match why {
            crate::features::agent_bridge::Unavailable::Missing => {
                Why::Missing("AI Juggler's juggler-agent isn't beside it".to_owned())
            }
            crate::features::agent_bridge::Unavailable::UnsafeLocation(folder) => {
                Why::UnsafeLocation(folder)
            }
        })?;
    let socket = crate::features::agent_bridge::socket_path(&state.data_dir).ok_or_else(|| {
        Why::Missing("AI Juggler's data folder's path is too long for its socket".to_owned())
    })?;
    let connector = target
        .adapter
        .app_connector(target.kind)
        .ok_or_else(|| Why::NoConnector("no connector for this app".to_owned()))?;
    Ok(connector.plan(&ConnectorInput {
        agent: &agent,
        socket: &socket,
        version: env!("CARGO_PKG_VERSION"),
        server: wire::SERVER_NAME,
        tools: &wire::TOOLS,
    }))
}

fn state_word(state: ConnectorState) -> &'static str {
    match state {
        ConnectorState::Absent => "absent",
        ConnectorState::Current => "current",
        ConnectorState::Outdated => "outdated",
        ConnectorState::Changed => "changed",
    }
}

fn unavailable(app_id: &str, why: &Why) -> ConnectorStatusInfo {
    let home = juggler_platform::user::home();
    ConnectorStatusInfo {
        app_id: app_id.to_owned(),
        state: "unavailable".to_owned(),
        unavailable: Some(why.code().to_owned()),
        unsafe_folder: match why {
            Why::UnsafeLocation(folder) => Some(home.as_deref().map_or_else(
                || folder.display().to_string(),
                |home| crate::features::places::profiles::shown(folder, home),
            )),
            _ => None,
        },
        changed: Vec::new(),
        why_not: Some(why.words()),
        folder: None,
        picked_up: None,
        attests: false,
        can_wake: false,
    }
}

fn shown(target: &Target, rel: &Path) -> String {
    target.config_dir.join(rel).to_string_lossy().into_owned()
}

fn status_of(
    target: &Target,
    plan: &ConnectorPlan,
    record: Option<&ConnectorRecord>,
) -> ConnectorStatusInfo {
    let found = connector_files::status(&target.config_dir, plan, record);
    let peer = target.peer();
    ConnectorStatusInfo {
        app_id: target.app_id.clone(),
        state: state_word(found.state).to_owned(),
        // Offered here and not added yet.
        unavailable: (found.state == ConnectorState::Absent).then(|| "no_connector".to_owned()),
        unsafe_folder: None,
        changed: found.changed.iter().map(|rel| shown(target, rel)).collect(),
        why_not: None,
        folder: Some(target.config_dir.to_string_lossy().into_owned()),
        picked_up: Some(plan.picked_up.clone()),
        attests: peer.is_some_and(AppPeer::attests),
        can_wake: peer.is_some_and(AppPeer::can_wake),
    }
}

/// Where the connector stands in the App `app_id`.
///
/// # Errors
///
/// None in practice: an App it can't go into is `unavailable`, with why.
pub fn status_impl(state: &Arc<AppState>, app_id: &str) -> AppResult<ConnectorStatusInfo> {
    let target = match offered(state, app_id) {
        Ok(target) => target,
        Err(why) => return Ok(unavailable(app_id, &why)),
    };
    let plan = match plan_for(state, &target) {
        Ok(plan) => plan,
        Err(why) => return Ok(unavailable(app_id, &why)),
    };
    let records = load(state);
    Ok(status_of(
        &target,
        &plan,
        records.get(&target.key(&records)),
    ))
}

/// What Add would write into the App `app_id`, each file before and after.
///
/// # Errors
///
/// [`AppError::Refused`] when a part is outside the App's folder or
/// through a link (nothing is written either way).
pub fn preview_impl(state: &Arc<AppState>, app_id: &str) -> AppResult<ConnectorPreviewInfo> {
    let target = match offered(state, app_id) {
        Ok(target) => target,
        Err(why) => {
            return Ok(ConnectorPreviewInfo {
                status: unavailable(app_id, &why),
                files: Vec::new(),
                refused: None,
                guide: None,
            });
        }
    };
    let plan = plan_for(state, &target)?;
    let records = load(state);
    let record = records.get(&target.key(&records));
    let files = connector_files::preview(&target.config_dir, &plan, record)
        .map_err(|error| AppError::Refused(error.to_string()))?;
    let in_the_way: Vec<String> = files
        .iter()
        .filter(|file| file.action == connector_files::Action::Refuse)
        .map(|file| shown(&target, &file.path))
        .collect();
    Ok(ConnectorPreviewInfo {
        status: status_of(&target, &plan, record),
        refused: (!in_the_way.is_empty()).then(|| {
            format!(
                "{} is already there and isn't AI Juggler's as it wrote it, so Add won't replace it",
                in_the_way.join(", ")
            )
        }),
        files: files
            .into_iter()
            .map(|file| ConnectorFileInfo {
                path: shown(&target, &file.path),
                action: match file.action {
                    connector_files::Action::Create => "create",
                    connector_files::Action::Replace => "replace",
                    connector_files::Action::Merge => "merge",
                    connector_files::Action::Same => "same",
                    connector_files::Action::Refuse => "refuse",
                }
                .to_owned(),
                before: file.before,
                after: file.after,
            })
            .collect(),
        guide: Some(GetItInfo::of(&plan.guide, &target.label)),
    })
}

/// Adds the connector to the App `app_id` (the user's click on the card,
/// after the preview), and records what it wrote.
///
/// # Errors
///
/// [`AppError::Refused`] when it can't go there, or something AI Juggler
/// didn't write is in the way (nothing is written then); the write's
/// error (what was written is taken back).
pub fn add_impl(state: &Arc<AppState>, app_id: &str) -> AppResult<ConnectorStatusInfo> {
    let target = offered(state, app_id)?;
    let (plan, _writing, mut records) = writing(state, &target)?;
    let key = target.key(&records);
    let record = connector_files::add(&target.config_dir, &plan, records.get(&key))
        .map_err(|error| AppError::Refused(error.to_string()))?;
    records.insert(key.clone(), record);
    if let Err(error) = save(state, &records) {
        // Unrecorded, it couldn't be removed exactly: take it back.
        if let Some(record) = records.get(&key) {
            let _ = connector_files::remove(&target.config_dir, record);
        }
        return Err(error);
    }
    Ok(status_of(&target, &plan, records.get(&key)))
}

/// Takes the connector out of the App `app_id`, all or nothing: when a
/// file it wrote was changed since, nothing is taken out and the refusal
/// names it (the window then offers [`remove_anyway_impl`]).
///
/// # Errors
///
/// [`AppError::Refused`] when AI Juggler has no record of adding it there,
/// or a file was changed since (named); a write's error.
pub fn remove_impl(state: &Arc<AppState>, app_id: &str) -> AppResult<ConnectorRemovalInfo> {
    remove_as(state, app_id, false)
}

/// The person's "Remove anyway (also deletes `<file>`)", after the window
/// confirmed it: the connector taken out whole, a changed file too.
///
/// # Errors
///
/// As [`remove_impl`], but never for a changed file.
pub fn remove_anyway_impl(state: &Arc<AppState>, app_id: &str) -> AppResult<ConnectorRemovalInfo> {
    remove_as(state, app_id, true)
}

/// "Prepare to uninstall" (D-191's audit row #38): the connector taken
/// out of every App AI Juggler added it to, each all or nothing as
/// [`remove_impl`] does (a file someone changed since is kept, named).
/// Each App's name (its id when AI Juggler no longer knows it) and what
/// happened.
pub(crate) fn remove_everywhere(
    state: &Arc<AppState>,
) -> Vec<(String, AppResult<ConnectorRemovalInfo>)> {
    load(state)
        .into_keys()
        .map(|app_id| {
            let name = target(state, &app_id).map_or_else(|_| app_id.clone(), |t| t.label);
            (name, remove_impl(state, &app_id))
        })
        .collect()
}

/// What a write to `target` starts from: its plan, then the one writer
/// (held while the guard lives) and the records it reads under it.
fn writing(
    state: &Arc<AppState>,
    target: &Target,
) -> AppResult<(
    ConnectorPlan,
    std::sync::MutexGuard<'static, ()>,
    BTreeMap<String, ConnectorRecord>,
)> {
    let plan = plan_for(state, target)?;
    let guard = WRITING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    Ok((plan, guard, load(state)))
}

fn remove_as(state: &Arc<AppState>, app_id: &str, anyway: bool) -> AppResult<ConnectorRemovalInfo> {
    let target = target(state, app_id)?;
    let (plan, _writing, mut records) = writing(state, &target)?;
    let key = target.key(&records);
    let record = records.get(&key).cloned().ok_or_else(|| {
        AppError::Refused(
            "AI Juggler has no record of adding its connector to this app, so it takes nothing out"
                .to_owned(),
        )
    })?;
    let removal = if anyway {
        connector_files::remove_anyway(&target.config_dir, &record)
    } else {
        connector_files::remove(&target.config_dir, &record)
    }
    .map_err(|error| AppError::Refused(error.to_string()))?;
    match &removal.left {
        Some(left) => records.insert(key.clone(), left.clone()),
        None => records.remove(&key),
    };
    save(state, &records)?;
    Ok(ConnectorRemovalInfo {
        status: status_of(&target, &plan, records.get(&key)),
        removed: removal
            .removed
            .iter()
            .map(|rel| shown(&target, rel))
            .collect(),
        kept: removal.kept.iter().map(|rel| shown(&target, rel)).collect(),
    })
}

/// Whether `app`'s tool has a connector for its kind of App.
pub(crate) fn takes_connector(state: &Arc<AppState>, app: &juggler_core::storage::App) -> bool {
    AppKind::of_row(&app.kind).is_some_and(|kind| {
        state
            .registry
            .get(&HarnessId::new(app.tool.as_str()))
            .is_some_and(|adapter| adapter.app_connector(kind).is_some())
    })
}

/// The App a conversation in config folder `folder` belongs to, among
/// `apps`: the one on that folder; when a desktop profile and its folder's
/// CLI App both are, the desktop one (one connector there either way, the
/// same files and one record); none when that still leaves two.
fn app_on_folder<'a>(
    apps: &'a [juggler_core::storage::App],
    folder: &str,
) -> Option<&'a juggler_core::storage::App> {
    let held: Vec<&juggler_core::storage::App> = apps
        .iter()
        .filter(|app| app.folder_id.as_deref() == Some(folder))
        .collect();
    let one = |found: Vec<&'a juggler_core::storage::App>| match found.as_slice() {
        [one] => Some(*one),
        _ => None,
    };
    one(held.clone()).or_else(|| {
        one(held
            .into_iter()
            .filter(|app| AppKind::of_row(&app.kind) == Some(AppKind::Desktop))
            .collect())
    })
}

/// A pool's members that read through AI Juggler's connector (a Desktop
/// or a CLI App's conversation, or the App itself): each one's App, its
/// connector, whether it's connected, and how a new pool message reaches
/// it.
///
/// # Errors
///
/// [`AppError::Refused`] for a pool that isn't there; storage failures.
pub fn desktop_members_impl(
    state: &Arc<AppState>,
    pool_id: &str,
) -> AppResult<Vec<DesktopMemberInfo>> {
    let (rows, apps, wakes, fresh) = {
        let storage = crate::commands::lock_storage_arc(state)?;
        storage
            .pools()
            .get(pool_id)
            .map_err(|_| AppError::Refused("that pool isn't there".to_owned()))?;
        let rows: Vec<MemberRef> = storage
            .pools()
            .members()?
            .into_iter()
            .filter(|row| row.pool_id == pool_id)
            .map(|row| row.member)
            .collect();
        // AJ-E3015: every App whose tool has a connector for its kind, a
        // CLI App as a desktop one (D-198).
        let apps: Vec<juggler_core::storage::App> = storage
            .apps()
            .list()?
            .into_iter()
            .filter(|app| !app.hidden && takes_connector(state, app))
            .collect();
        (
            rows,
            apps,
            crate::features::messages::delivery::pool_delivers(&storage, pool_id),
            storage.attested().fresh(),
        )
    };
    let mut statuses: BTreeMap<String, ConnectorStatusInfo> = BTreeMap::new();
    let mut status = |app_id: &str| {
        statuses
            .entry(app_id.to_owned())
            .or_insert_with(|| {
                status_impl(state, app_id).unwrap_or_else(|error| {
                    unavailable(app_id, &Why::UnknownApp(error.to_string()))
                })
            })
            .clone()
    };
    let mut out = Vec::new();
    for member in rows {
        let (app, connected) = match &member {
            MemberRef::Conversation { folder, id } => {
                let app = app_on_folder(&apps, folder);
                let connected = fresh.iter().any(|facts| {
                    facts.conversation.as_ref() == Some(&(folder.clone(), id.clone()))
                });
                if app.is_none() && !connected {
                    continue; // no App on its folder takes the connector
                }
                (app, connected)
            }
            MemberRef::App(id) => {
                let Some(app) = apps.iter().find(|app| app.id == *id) else {
                    continue;
                };
                let connected = fresh
                    .iter()
                    .any(|facts| facts.app.as_deref() == Some(id.as_str()));
                (Some(app), connected)
            }
            _ => continue,
        };
        let found = app.map(|app| status(&app.id));
        let can_wake = app.and_then(|app| {
            let kind = AppKind::of_row(&app.kind)?;
            state
                .registry
                .get(&HarnessId::new(app.tool.as_str()))?
                .app_peer(kind)
                .map(AppPeer::can_wake)
        });
        let wake = match can_wake {
            Some(false) => "cant_wake",
            Some(true) if wakes => "wakes",
            _ => "next_turn",
        };
        out.push(DesktopMemberInfo {
            member: member.to_wire(),
            app_id: app.map(|app| app.id.clone()),
            connector: found.map_or_else(|| "unavailable".to_owned(), |found| found.state),
            connected,
            wake: wake.to_owned(),
        });
    }
    Ok(out)
}

/// AJ-E3013 (the lab's A6/A9): the desktop sessions `pool_id` holds that
/// read their messages through AI Juggler's connector, for its member and
/// recipient lists ([`dto::DesktopSessionInfo`]); Watched ones are
/// `pools_watched`'s.
///
/// # Errors
///
/// [`AppError::Refused`] for a pool that isn't there; storage failures.
pub fn desktop_sessions_impl(
    state: &Arc<AppState>,
    pool_id: &str,
) -> AppResult<Vec<dto::DesktopSessionInfo>> {
    Ok(reach::of_pool(state, pool_id)?
        .into_iter()
        .filter(|one| one.connected)
        .map(|one| dto::DesktopSessionInfo {
            wake: if one.wakes { "wakes" } else { "next_turn" }.to_owned(),
            member: one.member,
            session_id: one.session,
            name: one.name,
            place: one.place,
            tool: one.tool,
            account: one.account,
            role: one.role,
            app_id: one.app_id,
            via: one.via,
        })
        .collect())
}

#[cfg(test)]
mod reach_tests;
#[cfg(test)]
mod tests;
