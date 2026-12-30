//! AJ-E2502, D-49 — Needs you, worked out in the backend: the one list
//! every view reads (the rail, Home, the bell, the app badge, the menu-bar
//! item, the system notifications), on the backend's own tick, so it holds
//! with no window open.
//!
//! What needs the user:
//! - AI Juggler's sessions that wait, may be stuck, hit their limit or
//!   stopped with an error (not parked, archived or in a forgotten project);
//! - sessions other apps run that ask, or finished something not yet looked
//!   at (the seen marks AI Juggler keeps, `conversation_seen`, and the
//!   app's own last view), in apps not turned off in Settings, and not
//!   archived in AI Juggler;
//! - an account that needs its sign-in;
//! - this computer under pressure (its alerts), a session working it hard,
//!   processes left running;
//! - a monthly cap reached, an agent's message or task that waits;
//! - (the model's own) an account almost out of room.
//!
//! A snoozed subject leaves the count until its snooze ends; the tick ends
//! it, and the views follow ([`super::changed`]).

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use super::centre::{self, NeedInput, NoticeFacts, NoticeTarget};
use super::views::{OpenApp, OpenNowInput};
use crate::features::account::dto::AccountInfo;
use crate::features::conversations::dto::ConversationInfo;
use crate::features::messages::dto::MessageNeedInfo;
use crate::features::sessions::dto::InstanceInfo;
use crate::features::sessions::{need, shown};
use crate::features::tasks::dto::TaskNeedInfo;
use crate::machine_health::ThisMacInfo;
use crate::state::AppState;

mod kept;
pub use kept::LastReads;

/// AI Juggler's own place, as the rail names it.
pub const OWN_APP: &str = "AI Juggler";

/// Whether saving the app setting `key` changes what Needs you holds
/// (the seen marks, an app's sessions shown or not): its save refreshes
/// the list at once rather than on the next tick.
#[must_use]
pub fn reads_setting(key: &str) -> bool {
    key == need::SEEN_KEY || key.starts_with("show_sessions_from.")
}
/// How long an account's sign-in check is reused (a Keychain lookup each).
pub(crate) const SIGN_INS_FRESH_MS: i64 = 30_000;

/// What the needs are worked out from, read once per tick.
#[derive(Default)]
pub struct NeedSources {
    /// AI Juggler's working set of sessions.
    pub sessions: Vec<InstanceInfo>,
    /// Other apps' sessions (the working set).
    pub conversations: Vec<ConversationInfo>,
    /// The accounts in use.
    pub accounts: Vec<AccountInfo>,
    /// Project id → name, and the forgotten ones.
    pub projects: HashMap<String, String>,
    /// Projects the user forgot (their sessions leave the list).
    pub forgotten: HashSet<String>,
    /// Apps turned off in Settings › Desktop apps (their ids).
    pub hidden_apps: HashSet<String>,
    /// When each session was last looked at here, by its key
    /// (`sessions::need::SEEN_KEY`).
    pub seen: HashMap<String, i64>,
    /// The sessions in other apps the no-output rule calls stuck, by their
    /// key (`sessions::seen::key_of`).
    pub stuck: HashSet<String>,
    /// Storage or AI Juggler's sessions couldn't be read: the list stands
    /// as it was rather than say nothing needs the user. A source read
    /// before that fails stands as last read instead ([`LastReads`]).
    pub unread: bool,
    /// The look at other apps' sessions hasn't been read once yet: their
    /// lines stand as stored, and the rest updates.
    pub others_unread: bool,
    /// The stuck verdicts haven't been read once yet: the "probably stuck"
    /// lines stand as stored, and the rest updates.
    pub stuck_unread: bool,
    /// The sessions the crash restarter is trying again now
    /// (`sessions::restart::restarting`): a failure is no need meanwhile.
    pub restarting: HashSet<String>,
    /// This computer, as last sampled.
    pub this_mac: Option<ThisMacInfo>,
    /// Monthly caps that need a look.
    pub caps: Vec<crate::features::budgets::BudgetInfo>,
    /// Agents' messages and tasks that wait on the user.
    pub messages: Vec<MessageNeedInfo>,
    /// …and their tasks.
    pub tasks: Vec<TaskNeedInfo>,
    /// The words a tool uses for its own sign-in, by tool id.
    pub sign_in_words: HashMap<String, String>,
    /// Each tool's name, by tool id ("OpenCode"): a sign-in whose folder
    /// label another one shares is named by its whole App.
    pub tool_names: HashMap<String, String>,
    /// 0.4: the folders a desktop app profile signs in for (a Claude app
    /// profile used in its Code tab). You sign in inside that app, never
    /// in a terminal, so their terminal tool not being signed in isn't a
    /// need (`handoff::folders_signed_in_through_apps`).
    pub through_app: std::collections::BTreeSet<String>,
    /// This system's name for the computer ("Mac").
    pub computer: &'static str,
    /// When the sources were read: an untitled session's name says when
    /// it started from here ("started yesterday 1:14 AM", D-96).
    pub now_ms: i64,
    /// 0.5.5 J25: of what was left behind (This Mac's leftovers), the
    /// sessions paused at a usage limit that keep theirs.
    pub paused_sessions: u32,
}

fn folder(cwd: Option<&str>) -> Option<String> {
    let name = std::path::Path::new(cwd?)
        .file_name()?
        .to_string_lossy()
        .into_owned();
    (!name.is_empty()).then_some(name)
}

/// A session's place as This Mac names it: its project (else its folder),
/// and its branch and account.
fn place_of(row: &InstanceInfo, projects: &HashMap<String, String>) -> (String, String) {
    let title = row
        .project_id
        .as_ref()
        .and_then(|id| projects.get(id).cloned())
        .or_else(|| folder(Some(&row.cwd)))
        .unwrap_or_else(|| row.account_label.clone());
    let detail = join([row.git_branch.clone(), Some(row.account_label.clone())]);
    (title, detail)
}

/// A session's name as its rail row says it: the shared short name (the
/// rc15 cleanup: Needs you said "“main” stopped with an error"); untitled,
/// its facts (D-96, D-103.8: "“billing · started 1:14 AM” needs your
/// reply"), its Account in the notice's detail, never in its name.
pub(crate) fn session_name(row: &InstanceInfo, now_ms: i64) -> String {
    name_of(&Named::of(row), now_ms)
}

/// What a session's short name is made of (its row's fields).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Named<'a> {
    pub(crate) label: Option<&'a str>,
    pub(crate) title: Option<&'a str>,
    pub(crate) branch: Option<&'a str>,
    pub(crate) cwd: &'a str,
    pub(crate) started_ms: i64,
}

impl<'a> Named<'a> {
    pub(crate) fn of(row: &'a InstanceInfo) -> Self {
        Self {
            label: row.label.as_deref(),
            title: row.title.as_deref(),
            branch: row.git_branch.as_deref(),
            cwd: &row.cwd,
            started_ms: row.started_at_ms,
        }
    }
}

/// [`session_name`] over its parts.
pub(crate) fn name_of(named: &Named<'_>, now_ms: i64) -> String {
    let folder = folder(Some(named.cwd));
    let started = started_words(Some(named.started_ms), now_ms);
    juggler_core::naming::short_name(
        named.label,
        named.title,
        named.branch,
        &juggler_core::naming::Facts {
            folder: folder.as_deref(),
            started: started.as_deref(),
        },
    )
}

/// Another app's session's name as its rail row says it (the same rule).
pub(crate) fn conversation_name(c: &ConversationInfo, now_ms: i64) -> String {
    let folder = folder(c.cwd.as_deref());
    let started = started_words(c.started_ms, now_ms);
    juggler_core::naming::short_name(
        None,
        c.title.as_deref(),
        c.git_branch.as_deref(),
        &juggler_core::naming::Facts {
            folder: folder.as_deref(),
            started: started.as_deref(),
        },
    )
}

/// When a session started, in the user's words; nothing before the
/// sources were read (`now_ms` 0) or when it's unknown.
fn started_words(started_ms: Option<i64>, now_ms: i64) -> Option<String> {
    let started = started_ms.filter(|ms| *ms > 0)?;
    (now_ms > 0)
        .then(|| juggler_platform::clock::started_words(started, now_ms))
        .flatten()
}

/// SK48-8 (the 0.5.0 re-walk, F3's rest): an AI Juggler session's App as
/// the rail and the Apps list name it, its tool and its folder ("Claude
/// Code CLI · Personal · personal"): the bell's rows read "AI Juggler ·
/// Personal · personal", so twin Accounts of two tools couldn't be told
/// apart there. A session in a desktop App, or a tool not known, keeps
/// "AI Juggler" and its folder.
fn own_app_words(row: &InstanceInfo, tools: &HashMap<String, String>) -> String {
    match tools.get(&row.provider) {
        Some(tool) if row.app_id.is_none() => {
            crate::features::presence::cli_label(tool, &row.account_label)
        }
        _ => join([Some(OWN_APP.to_owned()), Some(row.account_label.clone())]),
    }
}

fn quoted(kind: &str, name: &str) -> String {
    match kind {
        "asks" => format!("“{name}” needs your reply"),
        "stuck" => format!("“{name}” may be stuck"),
        "limit" => format!("“{name}” hit its usage limit"),
        "resume" => format!("“{name}” can carry on: its limit has reset"),
        "failed" => format!("“{name}” stopped with an error"),
        _ => format!("“{name}” is done — review it"),
    }
}

fn join(parts: impl IntoIterator<Item = Option<String>>) -> String {
    parts
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

/// A session's need (`sessions::need`), as Bot reads it until it reads
/// the row's own `need`: the one rule, with no seen mark.
pub(crate) fn session_kind(row: &InstanceInfo) -> Option<&'static str> {
    need::of_session(row, None, false)
}

/// A session's need, with what groups it.
struct SessionNeed {
    /// Its Account's id (none: an AI Juggler session with no Account).
    account: Option<String>,
    /// That Account's name.
    account_label: String,
    /// The session's short name.
    name: String,
    need: NeedInput,
}

/// The sessions' needs, a limit's grouped: an Account's limit (or its
/// room again) on two or more sessions, of any kind, is one cause and so
/// one line, where the first of them stood. It names the Account, how many
/// and which; its target holds the Account and every session's key.
/// One session keeps its own line.
fn by_account(sessions: Vec<SessionNeed>) -> Vec<NeedInput> {
    let group_of = |one: &SessionNeed| {
        matches!(one.need.kind.as_str(), need::LIMIT | need::RESUME)
            .then(|| one.account.clone())
            .flatten()
            .map(|account| (one.need.kind.clone(), account))
    };
    let mut members: HashMap<(String, String), Vec<usize>> = HashMap::new();
    for (at, one) in sessions.iter().enumerate() {
        if let Some(group) = group_of(one) {
            members.entry(group).or_default().push(at);
        }
    }
    let mut out = Vec::new();
    for (at, one) in sessions.iter().enumerate() {
        let Some(group) = group_of(one).filter(|group| members[group].len() >= 2) else {
            out.push(one.need.clone());
            continue;
        };
        let held = &members[&group];
        if held[0] != at {
            continue;
        }
        let all: Vec<&SessionNeed> = held.iter().map(|at| &sessions[*at]).collect();
        let (kind, account) = group;
        let project_id = all[0].need.project_id.clone().filter(|id| {
            all.iter()
                .all(|one| one.need.project_id.as_ref() == Some(id))
        });
        let project = project_id.as_ref().and(all[0].need.project.clone());
        out.push(NeedInput {
            key: format!("{kind}:{account}"),
            title: group_title(&kind, &one.account_label, all.len()),
            detail: all
                .iter()
                .map(|one| format!("“{}”", one.name))
                .collect::<Vec<_>>()
                .join(", "),
            target: NoticeTarget {
                account_id: Some(account),
                project_id: project_id.clone(),
                sessions: all.iter().map(|one| one.need.key.clone()).collect(),
                ..NoticeTarget::default()
            },
            action: Some(if kind == need::LIMIT { "limit" } else { "open" }.to_owned()),
            kind,
            project_id,
            project,
            facts: NoticeFacts::default(),
        });
    }
    out
}

/// A grouped line's words: `count` sessions on the Account `label`.
fn group_title(kind: &str, label: &str, count: usize) -> String {
    if kind == need::RESUME {
        format!("{label} has room again: {count} sessions can carry on")
    } else {
        format!("{label} hit its usage limit: {count} sessions wait")
    }
}

fn reason_sentence(words: &[String]) -> String {
    let joined = words.join("; ");
    if joined.starts_with("macOS") {
        return joined;
    }
    let mut chars = joined.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + chars.as_str()
    })
}

/// Who a machine alert is about, and what of theirs is high.
fn alert_subject(
    alert: &crate::machine_alerts::OverloadAlertInfo,
    name_of: &dyn Fn(&str) -> Option<String>,
) -> Option<String> {
    use juggler_supervisor::machine::memory_words;
    if !alert.other_apps.is_empty() {
        let apps: Vec<String> = alert
            .other_apps
            .iter()
            .map(|app| {
                format!(
                    "{} {}{}",
                    app.name,
                    if app.processes > 1 { "about " } else { "" },
                    memory_words(app.rss_bytes)
                )
            })
            .collect();
        return Some(format!(
            "Other apps are using most of the memory: {}",
            apps.join(", ")
        ));
    }
    let who = match (&alert.session_id, &alert.place) {
        (Some(id), _) => Some(name_of(id).unwrap_or_else(|| "a session".to_owned())),
        (None, Some(_)) => alert.subject_name.clone(),
        (None, None) => None,
    }?;
    let figures: Vec<String> = [
        alert.subject_cpu.map(|cpu| format!("CPU {cpu:.0}%")),
        alert.subject_bytes.map(|bytes| {
            format!(
                "{}{}",
                if alert.subject_estimate { "about " } else { "" },
                memory_words(bytes)
            )
        }),
    ]
    .into_iter()
    .flatten()
    .collect();
    if figures.is_empty() {
        return None;
    }
    let unit = if alert
        .place
        .as_deref()
        .is_some_and(|place| place.starts_with("app:"))
    {
        "sessions"
    } else {
        "windows"
    };
    let across = alert
        .subject_windows
        .filter(|count| *count > 1)
        .map_or_else(String::new, |count| format!(" across {count} {unit}"));
    Some(format!("{who} is using {}{across}", figures.join(" and ")))
}

/// This computer's own need: its overload alerts, or one already under
/// pressure.
fn room_need(
    mac: &ThisMacInfo,
    computer: &str,
    name_of: &dyn Fn(&str) -> Option<String>,
) -> Option<(String, String)> {
    if !mac.machine.sampled {
        return None;
    }
    let alerts: Vec<_> = mac
        .alerts
        .iter()
        .filter(|alert| alert.kind != "heavy")
        .collect();
    if let Some(first) = alerts.first() {
        let details: Vec<String> = alerts.iter().map(|alert| alert.detail.clone()).collect();
        let detail = [
            Some(reason_sentence(&details)),
            alert_subject(first, name_of),
        ]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(". ");
        return Some((first.title.clone(), detail));
    }
    (mac.machine.summary.level == "pressure").then(|| {
        let reasons: Vec<String> = mac
            .machine
            .summary
            .reasons
            .iter()
            .take(2)
            .map(|reason| reason.words.clone())
            .collect();
        (
            format!("Your {computer} is under pressure"),
            reason_sentence(&reasons),
        )
    })
}

/// Needs you, and what is open now, from `sources` (pure: the tests drive
/// it with no window and no tick). 0.5.11: open by the one rule
/// (`sessions::shown`); a snooze quiets a need, it never closes a session.
#[must_use]
#[allow(clippy::too_many_lines)] // one list, kind by kind
pub fn work_out(sources: &NeedSources) -> (Vec<NeedInput>, OpenNowInput) {
    let project = |id: Option<&String>| id.and_then(|id| sources.projects.get(id)).cloned();
    let mut needs = Vec::new();
    let mut listed_sessions = HashSet::new();
    let mut open = OpenNowInput::default();
    let mut by_app: HashMap<String, u32> = HashMap::new();
    // Each session's need, by the one rule (`sessions::need`), with what
    // groups it: its Account and that Account's name.
    let mut sessions: Vec<SessionNeed> = Vec::new();
    for row in &sources.sessions {
        // 0.5.11: what the rail and Home leave out, by their one rule.
        if shown::session_unlisted(row, &sources.forgotten).is_some() {
            continue;
        }
        let key = need::session_key(&row.id);
        // D-117: a parked one has no need (its level is 0, the shared
        // table).
        let kind = need::of_session(
            row,
            sources.seen.get(&key).copied(),
            sources.restarting.contains(&row.id),
        );
        // 0.5.11: open now by the one rule Home, the rail and Bot read
        // (`shown::session_open`): a session that needs you is open too
        // (D-47), a parked one isn't, a pin never opens one (ADR-0032).
        if shown::session_open(row) {
            open.total += 1;
            open.working += u32::from(row.status == "running");
            *by_app.entry(OWN_APP.to_owned()).or_default() += 1;
        }
        if let Some(kind) = kind {
            listed_sessions.insert(row.id.clone());
            let name = session_name(row, sources.now_ms);
            sessions.push(SessionNeed {
                account: row.account_id.clone(),
                account_label: row.account_label.clone(),
                name: name.clone(),
                need: NeedInput {
                    kind: kind.to_owned(),
                    title: quoted(kind, &name),
                    detail: join([
                        project(row.project_id.as_ref()),
                        Some(own_app_words(row, &sources.tool_names)),
                    ]),
                    project_id: row.project_id.clone(),
                    project: project(row.project_id.as_ref()),
                    target: NoticeTarget {
                        session_id: Some(row.id.clone()),
                        project_id: row.project_id.clone(),
                        ..NoticeTarget::default()
                    },
                    action: Some(if kind == need::LIMIT { "limit" } else { "open" }.to_owned()),
                    key,
                    // H36: a stuck state is worked out, never reported, so
                    // every view says "Probably stuck", as the rail does.
                    facts: NoticeFacts {
                        probably: need::worked_out(kind).then_some(true),
                        ..NoticeFacts::default()
                    },
                },
            });
        }
    }
    for c in &sources.conversations {
        // 0.4.1: one archived in AI Juggler is out, as an archived
        // instance is.
        if shown::conversation_unlisted(c, &sources.hidden_apps).is_some()
            || c.session_id.is_some()
            || c.archived_here
        {
            continue;
        }
        let key = need::conversation_key(&c.account_id, &c.id);
        let place = c.places.first();
        let stuck = sources
            .stuck
            .contains(&crate::features::sessions::seen::key_of(c));
        if let Some(kind) =
            need::of_conversation(c, stuck, sources.seen.get(&key).copied(), sources.now_ms)
        {
            let profile =
                place.and_then(|place| place.profile.clone().or_else(|| place.instance.clone()));
            // H37: an ask AI Juggler inferred (from the transcript's tail,
            // AJ-E2107), not one its tool reported, says so everywhere;
            // H36: so does a stuck one.
            let probably = (kind == need::ASKS && c.probably) || need::worked_out(kind);
            let name = conversation_name(c, sources.now_ms);
            sessions.push(SessionNeed {
                account: Some(c.account_id.clone()),
                account_label: c.account_label.clone(),
                name: name.clone(),
                need: NeedInput {
                    kind: kind.to_owned(),
                    title: if probably && kind == need::ASKS {
                        format!("“{name}” probably needs your reply")
                    } else {
                        quoted(kind, &name)
                    },
                    detail: join([
                        project(c.project_id.as_ref()).or_else(|| folder(c.cwd.as_deref())),
                        place.map(|place| place.app.clone()),
                        profile.clone(),
                        Some(c.account_label.clone())
                            .filter(|label| Some(label) != profile.as_ref()),
                    ]),
                    project_id: c.project_id.clone(),
                    project: project(c.project_id.as_ref()),
                    target: NoticeTarget {
                        conversation_id: Some(c.id.clone()),
                        account_id: Some(c.account_id.clone()),
                        project_id: c.project_id.clone(),
                        ..NoticeTarget::default()
                    },
                    action: Some("open".to_owned()),
                    key,
                    // H37: as the rail says it ("Probably asks you").
                    facts: NoticeFacts {
                        probably: probably.then_some(true),
                        ..NoticeFacts::default()
                    },
                },
            });
        }
        // D-47: open now holds what asks you too (0.5.11: the one rule).
        if shown::conversation_open(c) {
            open.total += 1;
            open.working += u32::from(c.state.as_deref() == Some("working"));
            *by_app
                .entry(place.map_or_else(|| "An app".to_owned(), |place| place.app.clone()))
                .or_default() += 1;
        }
    }
    needs.extend(by_account(sessions));
    let signing_in: Vec<&AccountInfo> = sources
        .accounts
        .iter()
        // A key it holds is its sign-in (the UI's `signedIn`, the same rule).
        .filter(|account| {
            !matches!(
                account.login_state.as_str(),
                "signed_in" | "logged_in" | "api_key"
            )
        })
        .filter(|account| !sources.through_app.contains(&account.id))
        .collect();
    for account in signing_in.iter().copied() {
        // Short, by its label ("lab A needs its sign-in"), unless another
        // one reads the same: then by its whole App, as the Apps list names
        // it (the 0.4.6 RC walk P8: OpenCode's and Kimi Code's both read
        // "default needs its sign-in" on Home, the rail and the bell).
        let shared = signing_in
            .iter()
            .filter(|other| other.label == account.label)
            .count()
            > 1;
        let name = match sources.tool_names.get(&account.provider) {
            Some(tool) if shared => crate::features::presence::cli_label(tool, &account.label),
            _ => account.label.clone(),
        };
        let own = sources
            .sign_in_words
            .get(&account.provider)
            .cloned()
            .unwrap_or_else(|| "Its own sign-in".to_owned());
        needs.push(NeedInput {
            key: format!("signin:{}", account.id),
            kind: "signin".to_owned(),
            title: format!("{name} needs its sign-in"),
            detail: format!("{own}, in a terminal here — about thirty seconds. AI Juggler never sees your password."),
            target: NoticeTarget {
                account_id: Some(account.id.clone()),
                ..NoticeTarget::default()
            },
            action: Some("sign-in".to_owned()),
            ..NeedInput::default()
        });
    }
    if let Some(mac) = &sources.this_mac {
        let names: HashMap<&str, String> = sources
            .sessions
            .iter()
            .map(|row| (row.id.as_str(), place_of(row, &sources.projects).0))
            .collect();
        let name_of = |id: &str| names.get(id).cloned();
        if let Some((title, detail)) = room_need(mac, sources.computer, &name_of) {
            needs.push(NeedInput {
                key: "room".to_owned(),
                kind: "room".to_owned(),
                title,
                detail,
                target: NoticeTarget {
                    page: Some("this_mac".to_owned()),
                    ..NoticeTarget::default()
                },
                action: Some("this-computer".to_owned()),
                // H33: under pressure it is broken (L3), as the top bar
                // and This Mac read the same summary; tight, it waits (L2).
                facts: NoticeFacts {
                    critical: Some(mac.machine.summary.level == "pressure"),
                    ..NoticeFacts::default()
                },
                ..NeedInput::default()
            });
        }
        for tree in &mac.heavy {
            let Some(id) = tree
                .session_id
                .as_ref()
                .filter(|id| !listed_sessions.contains(*id))
            else {
                continue;
            };
            let Some(row) = sources.sessions.iter().find(|row| row.id == *id) else {
                continue;
            };
            let helpers = match tree.helpers {
                0 => None,
                1 => Some("1 more process".to_owned()),
                n => Some(format!("{n} more processes")),
            };
            needs.push(NeedInput {
                key: format!("heavy:{id}"),
                kind: "heavy".to_owned(),
                title: format!(
                    "Working your {} hard — {}",
                    sources.computer,
                    tree.heavy_note
                        .clone()
                        .unwrap_or_else(|| "a lot of memory or CPU".to_owned())
                ),
                detail: {
                    let (title, detail) = place_of(row, &sources.projects);
                    join([Some(title), Some(detail), helpers])
                },
                project_id: row.project_id.clone(),
                project: project(row.project_id.as_ref()),
                target: NoticeTarget {
                    session_id: Some(id.clone()),
                    ..NoticeTarget::default()
                },
                action: Some("open".to_owned()),
                ..NeedInput::default()
            });
        }
        if mac.leftover_processes > 0 {
            let n = mac.leftover_processes;
            needs.push(NeedInput {
                key: "leftovers".to_owned(),
                kind: "leftovers".to_owned(),
                title: left_behind_title(n),
                // 0.5.5 J25: why, before Processes is opened.
                detail: left_behind_detail(sources.paused_sessions),
                target: NoticeTarget {
                    page: Some("processes".to_owned()),
                    ..NoticeTarget::default()
                },
                action: Some("clean-up".to_owned()),
                ..NeedInput::default()
            });
        }
    }
    for cap in sources
        .caps
        .iter()
        .filter(|cap| cap.level != "under" && !cap.seen)
    {
        #[allow(clippy::cast_possible_truncation)] // a percentage, whole
        let percent = if cap.monthly_usd > 0.0 {
            (cap.spent_usd.unwrap_or(0.0) / cap.monthly_usd * 100.0).floor() as i64
        } else {
            0
        };
        needs.push(NeedInput {
            key: format!("cap:{}", cap.id),
            kind: "cap".to_owned(),
            title: if cap.level == "over" {
                format!("{} is over its monthly cap", cap.name)
            } else {
                format!("{} is at {percent}% of its monthly cap", cap.name)
            },
            target: NoticeTarget {
                page: Some("usage".to_owned()),
                ..NoticeTarget::default()
            },
            action: Some("usage".to_owned()),
            ..NeedInput::default()
        });
    }
    for message in &sources.messages {
        needs.push(NeedInput {
            key: format!("message:{}", message.key),
            kind: "message".to_owned(),
            // A held message's line: who wants to message whom, short
            // enough for the rail's row, and why it waits on you on the
            // second line (the rc19 walk).
            title: message
                .line
                .as_ref()
                .map_or_else(|| message.title.clone(), |line| line.title.clone()),
            detail: message.line.as_ref().map_or_else(
                || {
                    join([
                        Some(message.pool_name.clone()),
                        Some(message.detail.clone()),
                    ])
                },
                |line| format!("{} in “{}”", line.reason, message.pool_name),
            ),
            target: NoticeTarget {
                pool_id: Some(message.pool_id.clone()),
                session_id: message.session_id.clone(),
                thread_id: message.thread_id.clone(),
                ..NoticeTarget::default()
            },
            action: Some("pool".to_owned()),
            ..NeedInput::default()
        });
    }
    for task in &sources.tasks {
        needs.push(NeedInput {
            key: format!("task:{}", task.id),
            kind: "task".to_owned(),
            title: task.title.clone(),
            detail: join([Some(task.pool_name.clone()), Some(task.detail.clone())]),
            project_id: task.project_id.clone(),
            target: NoticeTarget {
                pool_id: Some(task.pool_id.clone()),
                task_id: task.task_id.clone(),
                project_id: task.project_id.clone(),
                ..NoticeTarget::default()
            },
            action: Some("pool".to_owned()),
            ..NeedInput::default()
        });
    }
    let mut apps: Vec<OpenApp> = by_app
        .into_iter()
        .map(|(app, count)| OpenApp { app, count })
        .collect();
    apps.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.app.cmp(&b.app)));
    open.apps = apps;
    (needs, open)
}

/// The local first of this month, epoch ms (budgets count from it).
fn month_start(now: i64, offset_hours: i64) -> i64 {
    let offset = offset_hours * 3_600_000;
    let local = now + offset;
    let day = local.div_euclid(86_400_000);
    // Howard Hinnant's civil-from-days, for the day of the month.
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dom = doy - (153 * mp + 2) / 5; // 0-based
    (day - dom) * 86_400_000 - offset
}

/// How long Needs you keeps AI Juggler's session rows while nothing they
/// are made from has told of a change: the net under a time window that
/// moved (an ended session leaving the working set) or a write that told
/// no one.
pub const ROWS_SWEEP_MS: i64 = 60_000;

/// AI Juggler's session rows as Needs you last read them from storage,
/// with where their sources stood then.
#[derive(Clone, Debug)]
pub struct KeptRows {
    events: crate::features::relations::Snapshot,
    stored: Option<juggler_core::storage::StoredStamps>,
    at_ms: i64,
    pub(super) rows: Vec<InstanceInfo>,
}

impl KeptRows {
    /// Whether nothing they are made from moved since (the sessions, their
    /// Accounts and launch settings, the projects: the change stamps and
    /// the database's own) and the sweep isn't due.
    fn fresh(
        &self,
        events: &crate::features::relations::Snapshot,
        stored: Option<&juggler_core::storage::StoredStamps>,
        now: i64,
    ) -> bool {
        use crate::features::relations::Source;
        now - self.at_ms < ROWS_SWEEP_MS
            && stored.is_some_and(|stored| Some(stored) == self.stored.as_ref())
            && !crate::features::relations::stamps::moved(
                &[Source::Sessions, Source::Folders, Source::Projects],
                &self.events,
                events,
            )
    }
}

/// AI Juggler's sessions as Needs you reads them (D-49): their rows are read
/// from storage again only when a change was told of the sessions, their
/// Accounts or the projects (`KeptRows::fresh`), or every
/// [`ROWS_SWEEP_MS`]; what moves on its own (titles, the tools' runtime
/// words, subagent counts, resume refusals) is joined fresh every time.
/// AJ-E805 (round 4): the whole read ran every 5 s, 3 ms with nothing
/// changed, the largest part of Needs you's CPU.
pub fn session_rows(state: &Arc<AppState>, now: i64) -> Vec<InstanceInfo> {
    read_session_rows(state, now).unwrap_or_default()
}

/// [`session_rows`]; `None` when they couldn't be read.
fn read_session_rows(state: &Arc<AppState>, now: i64) -> Option<Vec<InstanceInfo>> {
    let events = state.relations.snapshot();
    let stored = crate::features::relations::stored_now(state).ok();
    let read = || {
        let records = crate::features::sessions::read_model::working_records(
            &*crate::commands::lock_storage_arc(state).ok()?,
        )
        .ok()?;
        // Needs you reads no resource figure: no live stats.
        let rows = crate::features::sessions::list::stored_rows(
            state,
            records,
            &crate::features::sessions::read_model::LiveStatsMap::new(),
        )
        .ok()?;
        Some(KeptRows {
            events,
            stored,
            at_ms: now,
            rows,
        })
    };
    state
        .notifier
        .session_rows(|kept| kept.fresh(&events, stored.as_ref(), now), read)
        .and_then(|rows| crate::features::sessions::list::joined(state, rows).ok())
}

/// 0.5.5 J25: what was left behind, counted: "37 processes left behind".
#[must_use]
pub fn left_behind_title(processes: u32) -> String {
    if processes == 1 {
        "1 process left behind".to_owned()
    } else {
        format!("{processes} processes left behind")
    }
}

/// 0.5.5 J25: why it runs, in a few words: "1 paused session (out of
/// usage)" when a session paused at its usage limit keeps some, else
/// "after their sessions closed".
#[must_use]
pub fn left_behind_detail(paused_sessions: u32) -> String {
    match paused_sessions {
        0 => "after their sessions closed".to_owned(),
        1 => "1 paused session (out of usage)".to_owned(),
        n => format!("{n} paused sessions (out of usage)"),
    }
}

/// What the tick reads that can fail on its own; `None` where it couldn't.
pub(crate) struct Reads {
    /// AI Juggler's sessions.
    pub sessions: Option<Vec<InstanceInfo>>,
    /// The look at the other apps' sessions.
    pub conversations: Option<Vec<ConversationInfo>>,
    /// The no-output rule's verdicts.
    pub stuck: Option<HashSet<String>>,
}

/// Reads the sources now (the storage lock is held only to read).
pub(crate) fn read_sources(state: &Arc<AppState>, now: i64) -> NeedSources {
    let reads = Reads {
        sessions: read_session_rows(state, now),
        conversations: crate::features::conversations::commands::working_impl(state, now).ok(),
        stuck: crate::features::sessions::attention::stuck_verdicts(state),
    };
    sources_from(state, now, reads)
}

/// [`read_sources`] from what was read. A source that failed stands as it
/// was last read ([`LastReads`]), and every other one updates, so a new
/// need elsewhere still shows. A source never read yet keeps its own
/// stored lines; only storage or AI Juggler's sessions unread keep the
/// whole list. On a whole read the seen marks past their cap are trimmed
/// here, never one that still holds a need back ([`need::trim_marks`]).
pub(crate) fn sources_from(state: &Arc<AppState>, now: i64, reads: Reads) -> NeedSources {
    let clock = state.notifier.clock();
    // Read before storage is locked (the book loads from storage).
    let through_app = crate::features::places::handoff::folders_signed_in_through_apps(state);
    let (conversations, stuck) = state.notifier.last_reads(|last| {
        (
            last.conversations(reads.conversations),
            last.stuck(reads.stuck),
        )
    });
    let unread = reads.sessions.is_none();
    let (others_unread, stuck_unread) = (conversations.is_none(), stuck.is_none());
    let (sessions, conversations, stuck) = (
        reads.sessions,
        conversations.unwrap_or_default(),
        stuck.unwrap_or_default(),
    );
    let mut sources = NeedSources {
        through_app,
        sessions: sessions.unwrap_or_default(),
        conversations,
        stuck,
        unread,
        others_unread,
        stuck_unread,
        restarting: crate::features::sessions::restart::restarting(state),
        accounts: state.notifier.sign_ins(now, SIGN_INS_FRESH_MS, || {
            crate::features::account::accounts_info(state).unwrap_or_default()
        }),
        this_mac: state.notifier.this_mac(),
        caps: crate::features::budgets::list_impl(
            state,
            month_start(now, clock.utc_offset_hours.unwrap_or(0)),
        )
        .unwrap_or_default(),
        messages: crate::features::messages::needs::needs(state).unwrap_or_default(),
        tasks: crate::features::tasks::needs::needs(state).unwrap_or_default(),
        computer: juggler_platform::system::computer_noun().0,
        now_ms: now,
        ..NeedSources::default()
    };
    // SK48-14: what's left to clean up is the Processes graph's count, the
    // one the tile and the top bar read, never This Mac's last sample (up
    // to a 5 s tick older): a stopped leftover leaves every count at once.
    // 0.5.5 J25: Needs you counts every process left behind, a paused
    // session's too, and says how many sessions are paused.
    if let (Some(mac), Some((left, paused))) =
        (sources.this_mac.as_mut(), state.processes.left_behind())
    {
        mac.leftover_processes = left;
        sources.paused_sessions = paused;
    }
    for id in state.registry.ids() {
        if let Some(adapter) = state.registry.get(&id) {
            let spec = adapter.spec();
            sources
                .tool_names
                .insert(spec.id.clone(), spec.display_name.clone());
            sources.sign_in_words.insert(spec.id, spec.sign_in.own);
        }
    }
    if let Ok(storage) = state.storage.lock() {
        for project in storage.projects().list().unwrap_or_default() {
            sources
                .projects
                .insert(project.id.as_str().to_owned(), project.name.clone());
        }
        // 0.5.11: forgotten by the Projects screen's rule (a project
        // worked in since shows again, its needs with it).
        sources.forgotten = shown::forgotten_projects(&storage);
        sources.seen = need::seen_marks(&storage);
        // Only on a whole read: a look whose session wasn't read can't be
        // seen to hold its need back.
        if !(sources.unread || sources.others_unread || sources.stuck_unread) {
            need::trim_marks(&storage, &sources.seen, &kept::held_marks(&sources));
        }
        sources.hidden_apps = hidden_apps(&storage);
    } else {
        sources.unread = true;
    }
    sources
}

/// The apps turned off in Settings › Desktop apps, by id (each one's
/// `show_sessions_from.<app>` set to "0", as `lib/desktop-apps.ts` saves
/// it): what Needs you, and Bot's sessions, leave out ([`hidden`]).
pub(crate) fn hidden_apps(storage: &juggler_core::storage::Storage) -> HashSet<String> {
    storage
        .app_settings()
        .list()
        .unwrap_or_default()
        .into_iter()
        .filter(|(key, value)| key.starts_with("show_sessions_from.") && value == "0")
        .filter_map(|(key, _)| key.strip_prefix("show_sessions_from.").map(str::to_owned))
        .collect()
}

/// The tick: works Needs you out, keeps the model in step, ends the
/// snoozes whose time has come, and tells the views when anything they
/// show changed (a snoozed need back in the count included). `true` when
/// it did.
pub fn refresh(state: &Arc<AppState>) -> bool {
    let now = crate::commands::now_millis();
    let sources = read_sources(state, now);
    refresh_from(state, &sources, now)
}

/// AJ-E1612: a sign-in's terminal ended. Its App's sign-in is read again
/// at once (the adapters read files only), not when the last check ages
/// out, and Needs you is worked out from it: Home, the rail and the bell
/// follow on the change event, with no polling. `true` when it changed.
pub fn sign_in_ended(state: &Arc<AppState>) -> bool {
    state.notifier.forget_sign_ins();
    refresh(state)
}

/// [`refresh`] from sources already read (the tests drive it).
pub fn refresh_from(state: &Arc<AppState>, sources: &NeedSources, now: i64) -> bool {
    let (changed, open) = {
        let Ok(storage) = state.storage.lock() else {
            return false;
        };
        let ended = storage.notices().end_snoozes(now).unwrap_or(0);
        let (needs, open) = work_out(sources);
        let needs = kept::with_stored(&storage, needs, sources);
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        for need in &needs {
            // H33: a level change alone (tight to under pressure) syncs too.
            (
                &need.key,
                &need.kind,
                &need.title,
                &need.detail,
                need.facts.critical,
                // H36, H37: so is the state's source (worked out or reported).
                need.facts.probably,
            )
                .hash(&mut hasher);
        }
        open.total.hash(&mut hasher);
        open.working.hash(&mut hasher);
        for app in &open.apps {
            (&app.app, app.count).hash(&mut hasher);
        }
        let signature = hasher.finish();
        // A read that failed never says nothing needs the user: the list
        // stands as it was until a read succeeds.
        let same = sources.unread || state.notifier.needs_signature(signature);
        if !same {
            let _ = centre::sync_needs(&storage, &needs, now);
        }
        (!same || ended > 0, open)
    };
    if !sources.unread {
        state.notifier.set_open_now(open);
    }
    if changed {
        super::changed(state);
    }
    changed
}

#[cfg(test)]
mod tests;
