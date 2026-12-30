//! 0.5.11: what is open now on this Mac, in one read, for every reader
//! that must not miss a session: the guards that remove an Account (and
//! may move its folder to the Trash) and forget a project, and later "On
//! it now", the volumes watched for room, the cards and the dashboard.
//!
//! Every session counts alike, whichever App it is in (the entity model:
//! a Session of a Desktop app or of a CLI app):
//! - a stored session that is open, stuck, or paused at its usage limit;
//! - a chat in the conversation index that a process runs now
//!   (interactive or in the background) or that stopped at its usage
//!   limit and can carry on;
//! - a chat a process runs that the index hasn't read yet (the live look's
//!   own record of it);
//! - an App running on a tool folder with no chat open: a desktop App on
//!   that folder, or a terminal tool process using it.
//!
//! One chat is one item however many readers know it: a stored session
//! and the index's row of its conversation are deduplicated on the tool
//! folder (Account) and the conversation; an App is listed on its own only
//! when none of its chats is.
//!
//! Every read looks afresh: the process table, every session folder and
//! the desktop Apps running are looked at as it reads (on the caller's
//! thread, never the window's), never the live thread's last look, which
//! can be seconds old. It reads every chat in its scope (an Account, or a
//! project) of the last week, not the window's capped working set: a chat
//! paused at a weekly limit days ago counts.
//!
//! When the index can't be read, or hasn't been read whole yet, or a look
//! fails, the read says so ([`Unchecked`]) instead of answering "nothing
//! open": a guard then keeps what it guards.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use juggler_core::model::{Account, SessionStatus};

use crate::commands::lock_storage_arc;
use crate::features::conversations::dto::ConversationInfo;
use crate::features::conversations::procs::sees;
use crate::features::conversations::scan::{LiveEntry, LiveModel, Os};
use crate::features::places::DesktopApps;
use crate::features::places::book::KnownPlace;
use crate::state::AppState;

/// One thing open now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenItem {
    /// The Account (tool folder) it runs on, when known.
    pub account_id: Option<String>,
    /// The project it is in, when known.
    pub project_id: Option<String>,
    /// The folder it works in, when known.
    pub cwd: Option<PathBuf>,
    /// The App it is in, by id (`app:…` or `cli:…`).
    pub app_id: String,
    /// That App's name as the rail says it.
    pub app: String,
    /// The chat's name (its title, else its branch, else its folder);
    /// `None` for an App open with no chat open in it.
    pub chat: Option<String>,
    /// It is paused at its usage limit (it can carry on once it resets).
    pub paused: bool,
    /// It runs in the background (a script's run), not interactively.
    pub background: bool,
}

impl OpenItem {
    /// It in the user's words: `“Tidy the build script” in Claude Code
    /// CLI · Work`, `… (paused at its usage limit)`, or `Claude app · Work
    /// is open`.
    #[must_use]
    pub fn words(&self) -> String {
        let Some(chat) = &self.chat else {
            return format!("{} is open", self.app);
        };
        let mut words = format!("“{chat}” in {}", self.app);
        if self.paused {
            words.push_str(" (paused at its usage limit)");
        } else if self.background {
            words.push_str(" (running in the background)");
        }
        words
    }

    /// Whether it is in project `project` (by its id, else by its folder
    /// under the project's `root`).
    #[must_use]
    pub fn in_project(&self, project: &str, root: &Path) -> bool {
        self.project_id.as_deref() == Some(project)
            || self.cwd.as_deref().is_some_and(|cwd| cwd.starts_with(root))
    }
}

/// Why what is open couldn't be checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unchecked {
    /// The chats haven't all been read yet since AI Juggler started.
    StillReading,
    /// A look at what runs failed, or the chats, the apps or the stored
    /// sessions couldn't be read.
    Unreadable,
}

impl Unchecked {
    /// Why, in the user's words.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Self::StillReading => "AI Juggler is still reading your chats",
            Self::Unreadable => "what is open couldn't be read",
        }
    }
}

/// What is open now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenNow {
    /// Each thing open, once.
    pub items: Vec<OpenItem>,
}

impl OpenNow {
    /// What is open on Account `account`.
    #[must_use]
    pub fn on_account(&self, account: &str) -> Vec<&OpenItem> {
        self.items
            .iter()
            .filter(|item| item.account_id.as_deref() == Some(account))
            .collect()
    }

    /// The chats open in project `project` (its folder `root`).
    ///
    /// # Errors
    ///
    /// [`Unchecked::StillReading`] while a chat runs that the index hasn't
    /// read yet: its folder isn't known, so it may be in the project.
    pub fn in_project(&self, project: &str, root: &Path) -> Result<Vec<&OpenItem>, Unchecked> {
        let chats = || self.items.iter().filter(|item| item.chat.is_some());
        if chats().any(|item| item.cwd.is_none() && item.project_id.is_none()) {
            return Err(Unchecked::StillReading);
        }
        Ok(chats()
            .filter(|item| item.in_project(project, root))
            .collect())
    }
}

/// What a [`read`] reads every chat of.
#[derive(Clone, Copy, Debug)]
pub enum Scope<'a> {
    /// Account `0`'s.
    Account(&'a str),
    /// Project `id`'s, in folder `root`.
    Project {
        /// Its id.
        id: &'a str,
        /// Its folder.
        root: &'a Path,
    },
}

impl Scope<'_> {
    /// Whether conversation `c` is in it (a project's: by the folder it
    /// ran in, under the project's).
    fn holds(&self, c: &crate::features::conversations::Conversation) -> bool {
        match self {
            Self::Account(account) => c.account_id == *account,
            Self::Project { root, .. } => c
                .summary
                .cwd
                .as_deref()
                .or(c.folder.as_deref())
                .is_some_and(|cwd| cwd.starts_with(root)),
        }
    }
}

/// This Mac's processes as the places read them: the real table, or a
/// made-up Mac's in a test (`places::MadeUpMac`).
pub struct ThisMac<'a> {
    state: &'a AppState,
    /// A table it gave lacked this app: the listing failed.
    blind: std::cell::Cell<bool>,
}

impl<'a> ThisMac<'a> {
    /// `state`'s Mac.
    #[must_use]
    pub const fn of(state: &'a AppState) -> Self {
        Self {
            state,
            blind: std::cell::Cell::new(false),
        }
    }

    /// Its user's home.
    #[must_use]
    pub fn home(&self) -> PathBuf {
        self.state.places.home()
    }
}

impl Os for ThisMac<'_> {
    fn table(&self) -> crate::features::conversations::procs::Table {
        let table = self.state.places.table();
        if self.state.places.made_up.get().is_none() && !sees(&table, std::process::id()) {
            self.blind.set(true);
        }
        table
    }

    fn some(&self, pids: &[u32]) -> crate::features::conversations::procs::Table {
        self.state.places.some(pids)
    }

    /// The real Mac's read asks for this app too, as the live look's
    /// ([`crate::features::conversations::scan::some_with_me`]); a made-up
    /// table can't hold it.
    fn some_read(&self, pids: &[u32]) -> Option<crate::features::conversations::procs::Table> {
        if self.state.places.made_up.get().is_some() {
            return Some(self.some(pids));
        }
        crate::features::conversations::scan::some_with_me(|asked| self.some(asked), pids)
    }

    fn open_files(&self, pid: u32) -> Option<Vec<PathBuf>> {
        if self.state.places.made_up.get().is_some() {
            return None;
        }
        crate::features::conversations::scan::open_files(pid)
    }

    fn blind(&self) -> bool {
        self.blind.get()
    }
}

/// The items' words, joined (`a; b`): the chats first, then the Apps
/// open with none.
#[must_use]
pub fn listed(items: &[&OpenItem]) -> String {
    let mut words: Vec<(bool, String)> = items
        .iter()
        .map(|item| (item.chat.is_none(), item.words()))
        .collect();
    // Chats first, then the Apps open with none; each in order of words.
    words.sort();
    words
        .into_iter()
        .map(|(_, words)| words)
        .collect::<Vec<_>>()
        .join("; ")
}

/// A stored session that is open: running, waiting on the user, stuck, or
/// paused at its usage limit.
#[must_use]
pub const fn stored_open(status: SessionStatus) -> bool {
    matches!(
        status,
        SessionStatus::Starting
            | SessionStatus::Running
            | SessionStatus::WaitingUser
            | SessionStatus::Stuck
            | SessionStatus::QuotaBlocked
    )
}

/// A chat's name: its title, else its branch, else its folder's name.
fn chat_name(title: Option<&str>, branch: Option<&str>, cwd: Option<&Path>) -> Option<String> {
    let title = title.map(str::trim).filter(|title| !title.is_empty());
    title.or(branch).map(str::to_owned).or_else(|| {
        let cwd = cwd?;
        Some(
            cwd.file_name()
                .map_or_else(|| cwd.to_string_lossy(), |name| name.to_string_lossy())
                .into_owned(),
        )
    })
}

/// What is open now in `scope` (see the module), looked at on this Mac
/// ([`ThisMac`]).
///
/// # Errors
///
/// As [`read_on`].
pub fn read(state: &Arc<AppState>, now_ms: i64, scope: Scope<'_>) -> Result<OpenNow, Unchecked> {
    let mac = ThisMac::of(state);
    read_on(state, now_ms, scope, &mac, &mac.home())
}

/// [`read`] over `os`'s processes, `home` the user's. Takes the storage
/// lock, the conversation index's and the live scanner's for moments; the
/// caller holds none.
///
/// # Errors
///
/// [`Unchecked`] when a look fails, the chats, the apps or the stored
/// sessions couldn't be read, or the chats haven't all been read yet.
pub fn read_on(
    state: &Arc<AppState>,
    now_ms: i64,
    scope: Scope<'_>,
    os: &dyn Os,
    home: &Path,
) -> Result<OpenNow, Unchecked> {
    // The index first (a first read when it has none), so the look below
    // joins what it sees to the chats it read.
    crate::features::conversations::read_if_cold(state).map_err(|_| Unchecked::Unreadable)?;
    // A look now: the desktop Apps running, then the sessions open.
    let running = crate::features::presence::watch::look_now(state, &os.table(), home, now_ms)
        .map_err(|_| Unchecked::Unreadable)?;
    crate::features::conversations::live_look_now(state, os, home)
        .map_err(|_| Unchecked::Unreadable)?;
    // An empty look at the real Mac is no look, never "nothing runs".
    if os.blind() {
        return Err(Unchecked::Unreadable);
    }
    let rows = scoped_rows(state, now_ms, scope)?;
    let model = state
        .conversations
        .live_model_checked()
        .map_err(|_| Unchecked::Unreadable)?;
    let (desktop, running_places) = crate::features::places::with_book(state, |book| {
        (
            DesktopApps::of(book),
            book.places
                .iter()
                .filter(|(id, _)| running.contains(*id))
                .map(|(id, place)| (id.clone(), place.clone()))
                .collect::<Vec<_>>(),
        )
    })
    .map_err(|_| Unchecked::Unreadable)?;
    let stored = Stored::read(state).map_err(|_| Unchecked::Unreadable)?;
    let mut reader = Reader {
        state,
        names: crate::features::subscriptions::app_accounts::app_names(state),
        folders: Folders::of(&stored.accounts),
        desktop,
        items: Vec::new(),
        chats: HashSet::new(),
        unplaced: BTreeSet::new(),
    };
    reader.stored(&stored, &rows);
    for row in rows.iter().filter(|row| row.live || row.paused.is_some()) {
        if reader
            .chats
            .insert((row.account_id.clone(), row.id.clone()))
        {
            let item = reader.row_item(row);
            reader.items.push(item);
        }
    }
    for entry in &model.entries {
        reader.live_entry(entry, &rows);
    }
    reader.apps(&running_places, &model);
    // A running chat on no folder known could be on any of its tool's
    // Accounts, and in any project: not checked, never "nothing open".
    match scope {
        Scope::Account(id) => {
            let tool = stored
                .accounts
                .iter()
                .find(|account| account.id.as_str() == id)
                .map(|account| account.harness.as_str());
            if tool.is_some_and(|tool| reader.unplaced.contains(tool)) {
                return Err(Unchecked::Unreadable);
            }
        }
        Scope::Project { .. } if !reader.unplaced.is_empty() => {
            return Err(Unchecked::StillReading);
        }
        Scope::Project { .. } => {}
    }
    Ok(OpenNow {
        items: reader.items,
    })
}

/// The index's chats in `scope`, every one of the last week and every
/// open one, each paused one said so; a project's with the window's
/// working set too (a worktree outside its folder is its by the project
/// the index found for it).
fn scoped_rows(
    state: &Arc<AppState>,
    now_ms: i64,
    scope: Scope<'_>,
) -> Result<Vec<ConversationInfo>, Unchecked> {
    use crate::features::conversations::commands;
    let mut rows = commands::scoped_impl(state, now_ms, &|c| scope.holds(c))
        .map_err(|_| Unchecked::Unreadable)?;
    if matches!(scope, Scope::Project { .. }) {
        let known: HashSet<(String, String)> = rows
            .iter()
            .map(|row| (row.account_id.clone(), row.id.clone()))
            .collect();
        let working = commands::working_impl(state, now_ms).map_err(|_| Unchecked::Unreadable)?;
        rows.extend(
            working
                .into_iter()
                .filter(|row| !known.contains(&(row.account_id.clone(), row.id.clone()))),
        );
    }
    if !state.conversations.first_pass_done() {
        return Err(Unchecked::StillReading);
    }
    Ok(rows)
}

/// One [`read`] as it goes.
struct Reader<'a> {
    state: &'a Arc<AppState>,
    /// Each App's name as the rail says it, by id.
    names: BTreeMap<String, String>,
    folders: Folders,
    desktop: DesktopApps,
    items: Vec<OpenItem>,
    /// (Account, conversation) already listed.
    chats: HashSet<(String, String)>,
    /// The tools of running chats on no folder known (no Account's).
    unplaced: BTreeSet<String>,
}

impl Reader<'_> {
    /// App `id`'s name, else `fallback`'s.
    fn app_name(&self, id: &str, fallback: impl FnOnce() -> String) -> String {
        self.names.get(id).cloned().unwrap_or_else(fallback)
    }

    /// Tool `tool`'s name on screen.
    fn tool_name(&self, tool: &str) -> String {
        crate::features::tools::display_name(&self.state.registry, tool)
    }

    /// The stored sessions that are open.
    fn stored(&mut self, stored: &Stored, rows: &[ConversationInfo]) {
        for record in stored
            .records
            .iter()
            .filter(|record| stored_open(record.status))
        {
            let account = stored.account_of.get(record.profile.as_str());
            let folder = account.map(|account| account.id.as_str());
            if let (Some(folder), Some(conversation)) = (folder, &record.conversation) {
                self.chats
                    .insert((folder.to_owned(), conversation.as_str().to_owned()));
            }
            let tool = account.map_or("", |account| account.harness.as_str());
            let app_id = crate::features::places::session_app(
                &self.desktop,
                &crate::features::places::OwnSession::of(
                    record,
                    stored
                        .launched_in
                        .get(record.id.as_str())
                        .map(String::as_str),
                    folder,
                    tool,
                ),
            );
            // Its conversation's title, as the index has it.
            let title = folder
                .zip(record.conversation.as_ref())
                .and_then(|(folder, id)| {
                    rows.iter()
                        .find(|row| row.account_id == folder && row.id == id.as_str())
                        .and_then(|row| row.title.clone())
                });
            let branch = crate::worktree::branch_of(&record.cwd);
            let item = OpenItem {
                account_id: folder.map(str::to_owned),
                project_id: record.project.as_ref().map(|id| id.as_str().to_owned()),
                cwd: Some(record.cwd.clone()),
                app: self.app_name(&app_id, || self.tool_name(tool)),
                app_id,
                chat: chat_name(title.as_deref(), branch.as_deref(), Some(&record.cwd)),
                paused: record.status == SessionStatus::QuotaBlocked,
                background: false,
            };
            self.items.push(item);
        }
    }

    /// An index row as an item.
    fn row_item(&self, row: &ConversationInfo) -> OpenItem {
        let app_id = row.owner(&self.desktop);
        let cwd = row.cwd.as_deref().map(PathBuf::from);
        OpenItem {
            account_id: Some(row.account_id.clone()),
            project_id: row.project_id.clone(),
            app: self.app_name(&app_id, || {
                row.places
                    .first()
                    .map_or_else(|| self.tool_name(&row.tool), |place| place.label.clone())
            }),
            app_id,
            chat: chat_name(
                row.title.as_deref(),
                row.git_branch.as_deref(),
                cwd.as_deref(),
            ),
            cwd,
            paused: !row.live && row.paused.is_some(),
            background: row.background,
        }
    }

    /// A chat a process runs that no row above listed as open (the index
    /// hasn't read it yet, or read it only after the look): by the live
    /// look's own record of it, named by its row when there is one.
    fn live_entry(&mut self, entry: &LiveEntry, rows: &[ConversationInfo]) {
        let account = entry.account_id.clone().or_else(|| {
            entry
                .places
                .iter()
                .find_map(|place| self.folders.account_of(place.profile.as_deref()?))
        });
        let Some(account) = account else {
            // A folder known and no Account's is no Account's chat; no
            // folder known could be any of its tool's.
            if entry.places.iter().all(|place| place.profile.is_none()) {
                self.unplaced.insert(entry.tool.clone());
            }
            return;
        };
        if !self
            .chats
            .insert((account.clone(), entry.session_id.clone()))
        {
            return;
        }
        let host = entry
            .places
            .iter()
            .find_map(|place| place.host.as_ref())
            .filter(|host| host.kind == Some(juggler_adapter::live::HostKind::Desktop));
        let (app_id, app) = if let Some(host) = host {
            let id = crate::features::places::book::place_id(
                host.app_id.as_deref().unwrap_or(&host.name),
                host.instance_dir.as_deref(),
            );
            let words = [Some(host.shown.clone()), host.instance.clone()]
                .into_iter()
                .flatten()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
            let name = self.app_name(&id, || words);
            (id, name)
        } else {
            let cli = juggler_core::storage::cli_app_id(&account);
            let name = self.app_name(&cli, || self.tool_name(&entry.tool));
            (cli, name)
        };
        // The index's row of it, when the index read it after the look.
        let row = rows
            .iter()
            .find(|row| row.account_id == account && row.id == entry.session_id);
        let mut item = OpenItem {
            account_id: Some(account),
            project_id: None,
            cwd: None,
            app_id,
            app,
            chat: Some(
                entry
                    .app_title
                    .clone()
                    .filter(|title| !title.trim().is_empty())
                    .unwrap_or_else(|| "a chat with no title yet".to_owned()),
            ),
            paused: false,
            background: entry.background,
        };
        if let Some(row) = row {
            let from_row = self.row_item(row);
            item.project_id = from_row.project_id;
            item.cwd = from_row.cwd;
            item.chat = from_row.chat.or(item.chat);
        }
        self.items.push(item);
    }

    /// Apps open with no chat listed: a desktop App on an Account's
    /// folder, and a tool process in a terminal using one.
    fn apps(&mut self, running: &[(String, KnownPlace)], model: &LiveModel) {
        let mut listed: HashSet<(String, String)> = self
            .items
            .iter()
            .filter_map(|item| Some((item.account_id.clone()?, item.app_id.clone())))
            .collect();
        for (id, place) in running {
            let Some(account) = place.account_id.clone() else {
                continue;
            };
            if !listed.insert((account.clone(), id.clone())) {
                continue;
            }
            let app = self.app_name(id, || crate::features::places::named(self.state, place));
            self.items.push(app_open(account, id.clone(), app));
        }
        let with_chat: HashSet<u32> = model
            .entries
            .iter()
            .flat_map(|entry| entry.places.iter().map(|place| place.pid))
            .collect();
        for (pid, dir) in &model.pid_dirs {
            if with_chat.contains(pid) {
                continue;
            }
            let Some(account) = self.folders.account_of(dir) else {
                continue;
            };
            let cli = juggler_core::storage::cli_app_id(&account);
            if !listed.insert((account.clone(), cli.clone())) {
                continue;
            }
            let tool = self.folders.tool_of(&account);
            let app = self.app_name(&cli, || self.tool_name(&tool));
            self.items.push(app_open(account, cli, app));
        }
    }
}

/// App `app_id` (named `app`) open on Account `account`, no chat open.
const fn app_open(account: String, app_id: String, app: String) -> OpenItem {
    OpenItem {
        account_id: Some(account),
        project_id: None,
        cwd: None,
        app_id,
        app,
        chat: None,
        paused: false,
        background: false,
    }
}

/// What storage holds that the read needs, read under one lock.
struct Stored {
    accounts: Vec<Account>,
    /// Launch settings id → its Account.
    account_of: HashMap<String, Account>,
    records: Vec<juggler_core::model::InstanceRecord>,
    /// Session id → the desktop App it was launched in.
    launched_in: HashMap<String, String>,
}

impl Stored {
    fn read(state: &Arc<AppState>) -> crate::error::AppResult<Self> {
        let storage = lock_storage_arc(state)?;
        let accounts = storage.accounts().list()?;
        let mut account_of = HashMap::new();
        for account in &accounts {
            for recipe in storage.profiles().list_all_by_account(&account.id)? {
                account_of.insert(recipe.id.as_str().to_owned(), account.clone());
            }
        }
        Ok(Self {
            account_of,
            records: storage.sessions().list(None)?,
            launched_in: storage.apps().session_apps()?,
            accounts,
        })
    }
}

/// Each Account's folder, however it is spelled.
struct Folders(BTreeMap<PathBuf, (String, String)>);

impl Folders {
    fn of(accounts: &[Account]) -> Self {
        Self(
            accounts
                .iter()
                .map(|account| {
                    (
                        juggler_platform::real_path::canonical(&account.state_dir),
                        (
                            account.id.as_str().to_owned(),
                            account.harness.as_str().to_owned(),
                        ),
                    )
                })
                .collect(),
        )
    }

    /// The Account whose folder `dir` is.
    fn account_of(&self, dir: &Path) -> Option<String> {
        self.0
            .get(&juggler_platform::real_path::canonical(dir))
            .map(|(id, _)| id.clone())
    }

    /// Account `account`'s tool.
    fn tool_of(&self, account: &str) -> String {
        self.0
            .values()
            .find(|(id, _)| id == account)
            .map(|(_, tool)| tool.clone())
            .unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "open_now_tests.rs"]
mod tests;
