//! 0.5.5 J22's follow-up ("tools for Bot for all the features AI Juggler
//! has"): what Bot's count reads for the kinds beyond the records, each
//! from the read its own screen uses, read-only, never a table of its own:
//!
//! - subagents: the rail's running count (`subagents::Readers::running_now`),
//!   over the live sessions, named by session ("web", "api (2 running)"); unknown
//!   before its first pass;
//! - ports: This Mac's port list (`port::port_inventory_inner`), the ports
//!   an AI session's process listens on (another app's are left out), by
//!   the program's name, never its folder;
//! - Apps to sign in: the Accounts page's sign-in state
//!   (`subscriptions::list_impl`: an Account read as not signed in) and the
//!   sign-ins AI Juggler is waiting on or that ended before it read signed
//!   in (`sign_ins`): only each App's name,
//!   never a code, a page, a line of its output or anything of the sign-in;
//! - notifications: the notification centre (`notifications::centre`):
//!   what needs you, then the earlier ones, newest first;
//! - monthly caps: Usage's caps (`budgets::list_impl`), this month;
//! - pull requests: Home's feed's pull request posts (one per pull
//!   request), newest first.

use std::sync::Arc;

use super::count::Of;
use super::world::guarded_into;
use crate::paging::PageRequest;
use crate::state::AppState;

/// The most names one count keeps (its sentence says the first few).
const NAMES_MAX: usize = 20;

/// How many of `of` there are now and their names, read from its own
/// screen's source (`None`: not one of these kinds, or it can't be read).
#[must_use]
pub fn listed(state: &Arc<AppState>, of: Of, now_ms: i64) -> Option<(u32, Vec<String>)> {
    let (total, names) = match of {
        Of::Subagents => subagents(state)?,
        Of::Ports => ports(state)?,
        Of::Signins => signins(state),
        Of::Notifications => notifications(state, now_ms)?,
        Of::Caps => caps(state, now_ms)?,
        Of::Prs => prs(state, now_ms)?,
        _ => return None,
    };
    let mut removed = Vec::new();
    let names = names
        .iter()
        .map(|n| guarded_into(n, &mut removed).0)
        .filter(|n| !n.trim().is_empty())
        .take(NAMES_MAX)
        .collect();
    Some((u32::try_from(total).unwrap_or(u32::MAX), names))
}

/// The subagents running now, and by session: "web: 2 running", the
/// session as Bot names it ("a session in another app" when it isn't
/// one of Bot's records).
fn subagents(state: &Arc<AppState>) -> Option<(u64, Vec<String>)> {
    use crate::features::subagents::count::Row;
    let total = state.subagents.running_now()?;
    let rows = state.subagents.running_by_row().unwrap_or_default();
    let sessions = super::world::gather(state)
        .map(|world| world.sessions)
        .unwrap_or_default();
    let titled: Vec<(String, u64)> = rows
        .iter()
        .map(|(row, n)| {
            let id = match row {
                Row::Session(id) => id.clone(),
                Row::Conversation(account, id) => format!("{account}:{id}"),
            };
            let name = sessions
                .iter()
                .find(|s| s.id == id || s.id.ends_with(&format!(":{id}")))
                .map_or_else(
                    || "a session in another app".to_owned(),
                    |s| s.title.clone(),
                );
            (name, *n)
        })
        .collect();
    // The session's own name ("web", not "web · started 4:51 PM") unless
    // two share it, and the number only when it is more than one: a name
    // with a time and a colon in it came back mangled from the model.
    let own = |title: &str| {
        title
            .split(" \u{b7} ")
            .next()
            .unwrap_or(title)
            .trim()
            .to_owned()
    };
    let mut names: Vec<String> = titled
        .iter()
        .map(|(title, n)| {
            let short = own(title);
            let shared = titled.iter().filter(|(t, _)| own(t) == short).count() > 1;
            let name = if shared { title.clone() } else { short };
            if *n > 1 {
                format!("{name} ({n} running)")
            } else {
                name
            }
        })
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    Some((total, names))
}

/// The ports AI sessions' processes listen on, each as "3000 · node, held
/// by web".
fn ports(state: &Arc<AppState>) -> Option<(u64, Vec<String>)> {
    // J22's follow-up: each with the session that holds it, by its own
    // name ("3000 · node, held by web").
    let sessions = super::world::gather(state)
        .map(|world| world.sessions)
        .unwrap_or_default();
    let holder = |id: &str| {
        sessions
            .iter()
            .find(|s| s.id == id || s.id.ends_with(&format!(":{id}")))
            .map(|s| {
                s.title
                    .split(" \u{b7} ")
                    .next()
                    .unwrap_or(&s.title)
                    .trim()
                    .to_owned()
            })
    };
    let page = crate::features::port::port_inventory_inner(state, &PageRequest::first(200)).ok()?;
    let mut ours: Vec<_> = page
        .rows
        .items
        .into_iter()
        .filter(|row| row.class != "not-managed")
        .collect();
    ours.sort_by_key(|row| row.port);
    ours.dedup_by_key(|row| row.port);
    let names = ours
        .iter()
        .map(
            // The program's name, never its folder ("node", not
            // "/opt/…/bin/node").
            |row| {
                let named = match row
                    .name
                    .as_deref()
                    .and_then(|path| std::path::Path::new(path).file_name())
                    .and_then(|name| name.to_str())
                    .filter(|n| !n.trim().is_empty())
                {
                    Some(name) => format!("{} \u{b7} {name}", row.port),
                    None => row.port.to_string(),
                };
                match row.session.as_deref().and_then(holder) {
                    Some(session) => format!("{named}, held by {session}"),
                    None => named,
                }
            },
        )
        .collect::<Vec<_>>();
    Some((names.len() as u64, names))
}

/// The Apps whose Account reads not signed in, and the ones whose sign-in
/// AI Juggler is waiting on or that ended before they read signed in, by
/// the App's name only.
fn signins(state: &Arc<AppState>) -> (u64, Vec<String>) {
    let mut names: Vec<String> = crate::features::subscriptions::list_impl(state)
        .unwrap_or_default()
        .into_iter()
        .filter(|account| account.state == "signed_out")
        .flat_map(|account| account.profiles.into_iter().map(|p| p.label))
        .collect();
    for waiting in state
        .sign_ins
        .list(state)
        .into_iter()
        .filter(|s| s.state != crate::features::sign_ins::SignInState::SignedIn)
    {
        let app = waiting
            .title
            .split_once(" \u{b7} ")
            .map_or(waiting.title.as_str(), |(_, app)| app)
            .to_owned();
        if !names.contains(&app) {
            names.push(app);
        }
    }
    names.sort_by_key(|n| n.to_lowercase());
    (names.len() as u64, names)
}

/// The notification centre's notifications: what needs you, then the
/// earlier ones; the newest named first.
fn notifications(state: &Arc<AppState>, now_ms: i64) -> Option<(u64, Vec<String>)> {
    use crate::features::notifications::centre;
    let storage = state.storage.lock().ok()?;
    let needs = centre::page(&storage, "needs", &PageRequest::first(200), now_ms).ok()?;
    let earlier = centre::page(&storage, "earlier", &PageRequest::first(5), now_ms).ok()?;
    drop(storage);
    let open = needs.items.len() as u64;
    let total = open.saturating_add(earlier.total.unwrap_or(earlier.items.len() as u64));
    let mut newest: Vec<_> = needs.items.into_iter().chain(earlier.items).collect();
    newest.sort_by_key(|n| std::cmp::Reverse(n.created_ms));
    Some((
        total,
        newest
            .into_iter()
            // 0.5.10 (run 8, cases 165 and 168): each unread one says so,
            // the way a pull request says its state.
            .map(|n| {
                let name = without_marks(&n.title);
                if n.unread {
                    format!("{name} \u{b7} unread")
                } else {
                    name
                }
            })
            .collect(),
    ))
}

/// The first moment of this calendar month, in this computer's zone.
#[must_use]
pub fn month_start_ms(now_ms: i64) -> Option<i64> {
    let zone = crate::features::schedule::zone::local();
    let now = jiff::Timestamp::from_millisecond(now_ms)
        .ok()?
        .to_zoned(zone.clone());
    now.date()
        .first_of_month()
        .to_zoned(zone)
        .ok()
        .map(|z| z.timestamp().as_millisecond())
}

/// Usage's monthly caps, by name.
fn caps(state: &Arc<AppState>, now_ms: i64) -> Option<(u64, Vec<String>)> {
    let caps = crate::features::budgets::list_impl(state, month_start_ms(now_ms)?).ok()?;
    // J22's follow-up: each with what it holds, its use against the cap.
    let mut names: Vec<String> = caps
        .into_iter()
        .map(|cap| {
            let level = match cap.level.as_str() {
                "over" => "over its cap",
                "near" => "near its cap",
                _ => "under its cap",
            };
            format!("{} \u{b7} {level}", cap.name)
        })
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    Some((names.len() as u64, names))
}

/// `name` as Bot may say it: a "#" before a number is a mark Bot's
/// replies never carry (it reads as a heading), so "Pull request #8" is
/// "Pull request 8".
#[must_use]
pub fn without_marks(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut chars = name.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '#' && chars.peek().is_some_and(char::is_ascii_digit) {
            if !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
            continue;
        }
        out.push(c);
    }
    out
}

/// A pull request's name without its state: "web PR 12 Fix the login".
#[must_use]
pub fn pr_base_name(pr: &crate::features::feed::dto::FeedPrInfo) -> String {
    // "owner/web" names its repository "web" (a GitHub name, not a path).
    let repo = pr
        .repo
        .split_once('/')
        .map_or(pr.repo.as_str(), |(_, name)| name);
    match pr.title.as_deref().filter(|t| !t.trim().is_empty()) {
        Some(title) => format!("{repo} PR {} {}", pr.number, without_marks(title)),
        None => format!("{repo} PR {}", pr.number),
    }
}

/// A pull request's name: "web PR 12 Fix the login · open".
#[must_use]
pub fn pr_name(pr: &crate::features::feed::dto::FeedPrInfo) -> String {
    // J22's follow-up: its state with it ("web-app PR 12 · open").
    let state = match pr.state.as_deref() {
        Some("merged") => " \u{b7} merged",
        Some("closed") => " \u{b7} closed without a merge",
        // No state yet is open, as what shipped counts it.
        _ => " \u{b7} open",
    };
    format!("{}{state}", pr_base_name(pr))
}

/// Home's feed's pull requests, one per pull request, newest first.
fn prs(state: &Arc<AppState>, now_ms: i64) -> Option<(u64, Vec<String>)> {
    let reads = super::tools::app_reads::AppReads::new(state, now_ms);
    let mut seen: Vec<String> = Vec::new();
    let mut names = Vec::new();
    reads
        .walk(None, |item| {
            if let Some(pr) = item.facts.pr.as_ref().filter(|_| item.kind == "pr")
                && !seen.contains(&pr.url)
            {
                seen.push(pr.url.clone());
                names.push(pr_name(pr));
            }
            true
        })
        .ok()?;
    Some((names.len() as u64, names))
}
