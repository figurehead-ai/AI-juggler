//! D-62, rc22 (A3), ADR-0032 and D-159: which App a session is filed
//! under. The desktop Apps' own records, a folder's one holder, and
//! [`session_app`], the one rule every list, count and the rail read
//! (split from the places module, which keeps what is remembered and run).

use std::sync::Arc;

use super::book::{self, Book, KnownPlace};
use super::with_book;
use crate::state::AppState;

/// D-62 (AJ-E3204): the desktop App each session was last seen open in
/// (`<tool>/<id>` → App id), as [`DesktopApps::of`] reads the book. Empty
/// when the book can't be read.
pub fn desktop_app_by_session(state: &Arc<AppState>) -> std::collections::BTreeMap<String, String> {
    with_book(state, |book| DesktopApps::of(book).by_session).unwrap_or_default()
}

/// Between a folder and a `<tool>/<id>` key in [`desktop_app_by_session`].
pub const IN_FOLDER: char = '\u{1f}';

pub(super) fn in_folder(folder: &str, key: &str) -> String {
    format!("{folder}{IN_FOLDER}{key}")
}

/// rc22 (A3): of `(App, its folder, it's its app's default instance)`
/// triples, each folder exactly one App holds → that App. A desktop
/// profile's Claude Code folder (brought in when it was added) is where its
/// Code sessions run: they are that profile's, not a terminal's (the rail's
/// `|<folder>` rule, `lib/rail-apps.ts`'s `appByFolder`). A folder two
/// profiles share names neither, unless exactly one of them is its app's
/// default instance (ADR-0032: a test profile linked to `~/.claude` beside
/// the default Claude app filed the default's own sessions under a CLI App,
/// "Claude Code CLI · Default", on the real data): the default instance
/// uses the tool's default folder, so it's that folder's.
#[must_use]
pub fn sole_holders<'a>(
    apps: impl IntoIterator<Item = (&'a str, Option<&'a str>, bool)>,
) -> std::collections::BTreeMap<String, String> {
    let mut held: std::collections::BTreeMap<String, Vec<(&'a str, bool)>> =
        std::collections::BTreeMap::new();
    for (app, folder, default) in apps {
        let Some(folder) = folder else { continue };
        let holders = held.entry(folder.to_owned()).or_default();
        if !holders.iter().any(|(one, _)| *one == app) {
            holders.push((app, default));
        }
    }
    held.into_iter()
        .filter_map(|(folder, holders)| {
            if let [(app, _)] = holders.as_slice() {
                return Some((folder, (*app).to_owned()));
            }
            let mut defaults = holders.iter().filter(|(_, default)| *default);
            let (app, _) = defaults.next()?;
            defaults
                .next()
                .is_none()
                .then(|| (folder, (*app).to_owned()))
        })
        .collect()
}

/// Where the user's desktop Apps put sessions ([`app_of`] reads it).
#[derive(Clone, Debug, Default)]
pub struct DesktopApps {
    /// The user's desktop Apps: a session AI Juggler launched in one of
    /// them is that one's.
    pub apps: std::collections::BTreeSet<String>,
    /// The App whose own records hold a conversation (`<tool>/<id>`, or
    /// [`IN_FOLDER`]-qualified by the folder the place runs on: a switch
    /// copies a conversation into another profile's folder under the same
    /// id, and only that folder's copy is the profile's), the most
    /// recently seen App first.
    pub by_session: std::collections::BTreeMap<String, String>,
    /// A folder one desktop App holds → that App ([`sole_holders`]).
    pub by_folder: std::collections::BTreeMap<String, String>,
}

impl DesktopApps {
    /// The book's.
    #[must_use]
    pub fn of(book: &Book) -> Self {
        let mut places: Vec<(&String, &KnownPlace)> = book.places.iter().collect();
        places.sort_by_key(|(_, place)| std::cmp::Reverse(place.seen_ms));
        let mut by_session = std::collections::BTreeMap::new();
        for (id, place) in &places {
            for key in &place.conversations {
                let key = place
                    .account_id
                    .as_deref()
                    .map_or_else(|| key.clone(), |folder| in_folder(folder, key));
                by_session.entry(key).or_insert_with(|| (*id).clone());
            }
        }
        let users = || places.iter().filter(|(_, place)| place.users);
        Self {
            apps: users().map(|(id, _)| (*id).clone()).collect(),
            by_session,
            by_folder: sole_holders(users().map(|(id, place)| {
                (
                    id.as_str(),
                    place.account_id.as_deref(),
                    place.instance.is_none() && place.instance_dir.is_some(),
                )
            })),
        }
    }
}

/// [`DesktopApps`] as the book stands.
pub fn desktop_apps(state: &Arc<AppState>) -> DesktopApps {
    with_book(state, |book| DesktopApps::of(book)).unwrap_or_default()
}

/// D-62 (AJ-E3204), rc22 (A3): the App a session is in. One order for
/// every list, count and the rail (`lib/rail-apps.ts`'s `appKeyOf`, the
/// session page's `recordPlaceOf`), so a session's chip leads to the App
/// that counts it:
/// 1. AI Juggler's own desktop session: the profile it was launched in
///    (`launched_in`, stored at launch), while that is one of the user's;
/// 2. a conversation another app ran (`key`: `<tool>/<id>`, `folder` the
///    folder its files are in): the profile whose own records hold it;
/// 3. one its tool says a desktop app started (`in_terminal` false): the
///    one profile that holds its folder;
/// 4. its folder's CLI App.
///
/// 0.4.3: owning is not listing. A desktop App whose own records were read
/// lists and counts only what they list ([`RecordIndex::leaves_out`](super::RecordIndex::leaves_out));
/// one of its ended sessions they don't list is still its here (History's
/// chip) but in no App's list.
///
/// ADR-0032: for an ended session only. An open one is the App its
/// process runs in (`features::presence::live_owner`); the conversation
/// list carries the answer (`ConversationInfo::app`).
#[must_use]
pub fn app_of(
    desktop: &DesktopApps,
    launched_in: Option<&str>,
    folder: Option<&str>,
    key: Option<&str>,
    in_terminal: bool,
) -> String {
    launched_in
        .filter(|app| desktop.apps.contains(*app))
        .map(str::to_owned)
        .or_else(|| {
            key.and_then(|key| {
                folder
                    .and_then(|folder| desktop.by_session.get(&in_folder(folder, key)))
                    .or_else(|| desktop.by_session.get(key))
                    .cloned()
            })
        })
        .or_else(|| {
            folder
                .filter(|_| !in_terminal)
                .and_then(|folder| desktop.by_folder.get(folder).cloned())
        })
        .unwrap_or_else(|| juggler_core::storage::cli_app_id(folder.unwrap_or_default()))
}

/// D-159 (AJ-E2113): one of AI Juggler's own sessions, as
/// [`session_app`] files it.
#[derive(Clone, Copy, Debug, Default)]
pub struct OwnSession<'a> {
    /// The desktop App AI Juggler launched it in (stored at launch).
    pub launched_in: Option<&'a str>,
    /// The tool folder its launch settings run on.
    pub folder: Option<&'a str>,
    /// Its tool's adapter id (`claude-code`): with `conversation`, the
    /// `<tool>/<id>` key a desktop App's records name it by.
    pub tool: &'a str,
    /// Its conversation's id, once known.
    pub conversation: Option<&'a str>,
    /// It runs (or ran) in a terminal, not in a desktop app.
    pub in_terminal: bool,
    /// It has ended: no process of it runs its conversation now.
    pub ended: bool,
}

impl<'a> OwnSession<'a> {
    /// `record` as filed: launched in `launched_in` (stored at launch), on
    /// tool folder `folder`, its tool `tool`.
    #[must_use]
    pub fn of(
        record: &'a juggler_core::model::InstanceRecord,
        launched_in: Option<&'a str>,
        folder: Option<&'a str>,
        tool: &'a str,
    ) -> Self {
        Self {
            launched_in,
            folder,
            tool,
            conversation: record
                .conversation
                .as_ref()
                .map(juggler_core::model::ConversationId::as_str),
            in_terminal: record.kind != juggler_core::model::InstanceKind::Desktop,
            ended: crate::features::sessions::read_model::is_terminal(record.status),
        }
    }
}

/// D-159 (AJ-E2113): the App one of AI Juggler's own sessions is filed
/// under, for every list, count and the window (`InstanceInfo::app`):
/// - **running**: the App it runs in, as before ([`app_of`] without its
///   conversation: the profile it was launched in, else the one profile on
///   its folder unless it runs in a terminal, else its folder's CLI App);
/// - **ended**: the App whose own list shows it: the desktop App whose
///   own records name its conversation (read by its tool's adapter into
///   [`DesktopApps::by_session`]), even when AI Juggler ran it last in a
///   terminal; otherwise the App it ran in.
///
/// No tool is named here: the key is the tool's own conversation key
/// ([`book::conversation_key`]) and the records are what its adapter read.
#[must_use]
pub fn session_app(desktop: &DesktopApps, session: &OwnSession<'_>) -> String {
    let key = session
        .conversation
        .filter(|_| session.ended)
        .map(|id| book::conversation_key(session.tool, id));
    app_of(
        desktop,
        session.launched_in,
        session.folder,
        key.as_deref(),
        session.in_terminal,
    )
}

/// D-159: `rows` with each one's App ([`session_app`]), read once; the
/// window reads it and never works it out again (`lib/rail-apps.ts`'s
/// `appKeyOf`).
#[must_use]
pub fn with_apps(
    state: &Arc<AppState>,
    rows: Vec<crate::features::sessions::dto::InstanceInfo>,
) -> Vec<crate::features::sessions::dto::InstanceInfo> {
    let desktop = desktop_apps(state);
    filed(&desktop, rows)
}

/// [`with_apps`] over `desktop`.
#[must_use]
pub fn filed(
    desktop: &DesktopApps,
    rows: Vec<crate::features::sessions::dto::InstanceInfo>,
) -> Vec<crate::features::sessions::dto::InstanceInfo> {
    rows.into_iter()
        .map(|row| {
            let ended = juggler_core::model::SessionStatus::parse(&row.status)
                .is_some_and(crate::features::sessions::read_model::is_terminal);
            let app = session_app(
                desktop,
                &OwnSession {
                    launched_in: row.app_id.as_deref(),
                    folder: row.account_id.as_deref(),
                    tool: &row.provider,
                    conversation: row.conversation_id.as_deref(),
                    in_terminal: row.kind != juggler_core::model::InstanceKind::Desktop.as_str(),
                    ended,
                },
            );
            crate::features::sessions::dto::InstanceInfo {
                app: Some(app),
                ..row
            }
        })
        .collect()
}
