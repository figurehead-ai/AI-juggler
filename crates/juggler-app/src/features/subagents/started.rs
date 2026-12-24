//! The sessions a session started, and those they started, at any depth:
//! who started whom as a running app records it
//! (`conversations::scan::StartedLink`), with what the tree says of each
//! (its title, its account, its state, its tokens).
//!
//! One session starting another is the app's own record, for the sessions
//! of any app, however any of them was opened (the project's rule of
//! 2026-12-06). A link is never guessed: no record, no row.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::dto::{StartedSessionInfo, StartedWorkInfo};
use super::standing::{self, Need, Needs, Standing, own_works};
use crate::error::AppResult;
use crate::features::conversations::Conversation;
use crate::features::conversations::dto::ConversationInfo;
use crate::features::conversations::scan::{LiveEntry, LiveModel, StartedLink, State};
use crate::features::sessions::dto::InstanceInfo;
use crate::state::AppState;

use juggler_core::model::SessionId;

/// AJ-E3106 R5: the most started sessions one page lists.
pub const STARTED_MAX: usize = 100;

/// A session by its tool and the tool's id for it.
pub type SessionKey = (String, String);

/// One session of a page's tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// Which session.
    pub key: SessionKey,
    /// The one that started it, among the places before it.
    pub parent: Option<usize>,
    /// Which of the page's own sessions it is, when it is one.
    pub root: Option<usize>,
    /// Its place among the links, when a session started it.
    link: Option<usize>,
}

/// Who started whom, as the apps record it.
pub struct Links<'a> {
    links: &'a [StartedLink],
    by_parent: HashMap<(&'a str, &'a str), Vec<usize>>,
}

impl<'a> Links<'a> {
    /// `links`, the newest first under each session.
    #[must_use]
    pub fn new(links: &'a [StartedLink]) -> Self {
        let mut by_parent: HashMap<(&str, &str), Vec<usize>> = HashMap::new();
        for (n, link) in links.iter().enumerate() {
            by_parent
                .entry((link.tool.as_str(), link.parent.as_str()))
                .or_default()
                .push(n);
        }
        for list in by_parent.values_mut() {
            list.sort_by_key(|n| std::cmp::Reverse(links[*n].last_activity_ms));
        }
        Self { links, by_parent }
    }

    /// `roots` and every session they started, each once and after the one
    /// that started it. A root another root started hangs from that one; a
    /// loop in the records is cut where it closes. At most
    /// [`STARTED_MAX`] besides the roots.
    #[must_use]
    pub fn under(&self, roots: &[SessionKey]) -> Vec<Place> {
        let root_of: HashMap<(&str, &str), usize> = roots
            .iter()
            .enumerate()
            .rev()
            .map(|(n, key)| ((key.0.as_str(), key.1.as_str()), n))
            .collect();
        let nested: HashSet<(&str, &str)> = self
            .links
            .iter()
            .filter(|link| link.parent != link.session_id)
            .filter(|link| root_of.contains_key(&(link.tool.as_str(), link.parent.as_str())))
            .map(|link| (link.tool.as_str(), link.session_id.as_str()))
            .collect();
        let mut out: Vec<Place> = Vec::new();
        let mut seen: HashSet<SessionKey> = HashSet::new();
        let mut others = 0;
        // The roots nothing here started, then any a loop left out.
        for loose in [true, false] {
            for (n, key) in roots.iter().enumerate() {
                if (loose && nested.contains(&(key.0.as_str(), key.1.as_str())))
                    || !seen.insert(key.clone())
                {
                    continue;
                }
                let mut at = out.len();
                out.push(Place {
                    key: key.clone(),
                    parent: None,
                    root: Some(n),
                    link: None,
                });
                while at < out.len() {
                    let (tool, id) = out[at].key.clone();
                    let started = self.by_parent.get(&(tool.as_str(), id.as_str()));
                    for &link in started.into_iter().flatten() {
                        let key = (tool.clone(), self.links[link].session_id.clone());
                        let root = root_of.get(&(key.0.as_str(), key.1.as_str())).copied();
                        if (root.is_none() && others >= STARTED_MAX) || !seen.insert(key.clone()) {
                            continue;
                        }
                        others += usize::from(root.is_none());
                        out.push(Place {
                            key,
                            parent: Some(at),
                            root,
                            link: Some(link),
                        });
                    }
                    at += 1;
                }
            }
        }
        out
    }

    /// What works now in the sessions each session started, by the session
    /// that started them (one with nothing working is left out). `open`
    /// says whether each open session works; `running`, how many subagents
    /// one has running.
    #[must_use]
    pub fn work(
        &self,
        open: &HashMap<SessionKey, bool>,
        running: &dyn Fn(&SessionKey) -> u64,
    ) -> HashMap<SessionKey, StartedWorkInfo> {
        self.by_parent
            .keys()
            .filter_map(|(tool, parent)| {
                let key = ((*tool).to_owned(), (*parent).to_owned());
                let mut work = StartedWorkInfo::default();
                for place in self.under(std::slice::from_ref(&key)).iter().skip(1) {
                    // Not open now: nothing of it works.
                    let Some(&working) = open.get(&place.key) else {
                        continue;
                    };
                    work.sessions += u32::from(working);
                    work.subagents = work
                        .subagents
                        .saturating_add(u32::try_from(running(&place.key)).unwrap_or(u32::MAX));
                }
                (work != StartedWorkInfo::default()).then_some((key, work))
            })
            .collect()
    }
}

/// Every session open now and whether it works, as its row in the tree
/// says it ([`Standing::Working`]). `own`: AI Juggler's sessions that
/// haven't ended, by the conversation each is on.
#[must_use]
pub fn open_now(
    state: &Arc<AppState>,
    model: &LiveModel,
    own: &[(&SessionKey, &str)],
) -> HashMap<SessionKey, bool> {
    // Only one another session started is asked about: the rest have no
    // place in any count of started ones.
    let started: HashSet<(&str, &str)> = model
        .started
        .iter()
        .map(|link| (link.tool.as_str(), link.session_id.as_str()))
        .collect();
    // Read only when such a one's row can say it needs you over its work.
    let needs = std::cell::OnceCell::new();
    let needs = || needs.get_or_init(|| Needs::read(state));
    let works = |account: Option<&str>, entry: &LiveEntry| {
        let need = match (account, entry.state) {
            _ if !standing::works(entry) => return false,
            (_, Some(State::Working)) => None,
            _ if !started.contains(&(&entry.tool, &entry.session_id)) => None,
            (Some(account), _) => needs().about(account, &entry.session_id).cloned(),
            (None, _) => Need::of_state(Some(entry)),
        };
        Standing::of(need.as_ref(), true, false) == Standing::Working
    };
    let mut open: HashMap<SessionKey, bool> = HashMap::new();
    for (account, tool, id) in state.conversations.live_keys() {
        if let Some(entry) = state.conversations.live_entry(&account, &tool, &id) {
            *open.entry((tool, id)).or_default() |= works(Some(&account), &entry);
        }
    }
    for entry in &model.entries {
        open.entry((entry.tool.clone(), entry.session_id.clone()))
            .or_insert_with(|| works(None, entry));
    }
    let own: HashMap<&str, &SessionKey> = own
        .iter()
        .filter(|(key, _)| started.contains(&(key.0.as_str(), key.1.as_str())))
        .map(|(key, session)| (*session, *key))
        .collect();
    if own.is_empty() {
        return open;
    }
    let ids: Vec<String> = own.keys().map(|id| (*id).to_owned()).collect();
    for row in own_rows(state, &ids).unwrap_or_default() {
        if let Some(key) = own.get(row.id.as_str()) {
            let standing = Standing::of(needs().own(&row).as_ref(), own_works(&row), false);
            open.insert((*key).clone(), standing == Standing::Working);
        }
    }
    open
}

/// The rows of these sessions of AI Juggler's list.
fn own_rows(state: &Arc<AppState>, ids: &[String]) -> AppResult<Vec<InstanceInfo>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let records = {
        let storage = crate::commands::lock_storage_arc(state)?;
        ids.iter()
            .filter_map(|id| storage.sessions().get(&SessionId::new(id.as_str())).ok())
            .collect()
    };
    crate::features::sessions::list::instances_of(state, records)
}

/// The row a session's rail row is made from.
enum RailRow {
    /// A session of AI Juggler's list.
    Own(Box<InstanceInfo>),
    /// A conversation another app runs.
    Theirs(Box<ConversationInfo>),
}

/// Each of `wanted`'s (its account, and which session) as the rail has it.
fn rail_rows(
    state: &Arc<AppState>,
    wanted: &[(String, SessionKey)],
) -> AppResult<HashMap<(String, SessionKey), RailRow>> {
    let keys: Vec<(String, String)> = wanted
        .iter()
        .map(|(account, key)| (account.clone(), key.1.clone()))
        .collect();
    let mut rows = crate::features::conversations::commands::rows_by_key(state, &keys)?;
    crate::features::sessions::paused::attach(state, &mut rows);
    let ids: Vec<String> = rows
        .iter()
        .filter_map(|row| row.session_id.clone())
        .collect();
    let mut own: HashMap<String, InstanceInfo> = own_rows(state, &ids)?
        .into_iter()
        .map(|row| (row.id.clone(), row))
        .collect();
    Ok(rows
        .into_iter()
        .map(|row| {
            let key = (row.account_id.clone(), (row.tool.clone(), row.id.clone()));
            let instance = row.session_id.as_deref().and_then(|id| own.remove(id));
            (
                key,
                instance.map_or_else(
                    || RailRow::Theirs(Box::new(row)),
                    |row| RailRow::Own(Box::new(row)),
                ),
            )
        })
        .collect())
}

/// One of a page's own sessions.
pub struct Root {
    /// Its account.
    pub account: String,
    /// Which session.
    pub key: SessionKey,
    /// What the index knows of it.
    pub conversation: Option<Conversation>,
}

/// `roots` and every session they started, each as its row says it, with
/// its place in the tree.
///
/// # Errors
///
/// The conversation index can't be read.
pub fn sessions(
    state: &Arc<AppState>,
    roots: &[Root],
) -> AppResult<Vec<(Place, StartedSessionInfo)>> {
    let model = state.conversations.live_model();
    let keys: Vec<SessionKey> = roots.iter().map(|root| root.key.clone()).collect();
    let places = Links::new(&model.started).under(&keys);
    let wanted: HashSet<(&str, &str)> = places
        .iter()
        .filter(|place| place.root.is_none())
        .map(|place| (place.key.0.as_str(), place.key.1.as_str()))
        .collect();
    let mut known: HashMap<SessionKey, Vec<Conversation>> = HashMap::new();
    if !wanted.is_empty() {
        for one in state
            .conversations
            .all_where(|c| wanted.contains(&(c.tool.as_str(), c.summary.id.as_str())))?
        {
            known
                .entry((one.tool.clone(), one.summary.id.clone()))
                .or_default()
                .push(one);
        }
    }
    // Each one's account and what the index knows of it: a started one's
    // goes by the account of the one that started it.
    let mut found: Vec<(Option<String>, Option<&Conversation>)> = Vec::with_capacity(places.len());
    for place in &places {
        found.push(if let Some(root) = place.root.map(|n| &roots[n]) {
            (Some(root.account.clone()), root.conversation.as_ref())
        } else {
            let above = place.parent.and_then(|parent| found[parent].0.as_deref());
            let among = known.get(&place.key).map_or(&[][..], Vec::as_slice);
            let conversation = on_account(state, among, above);
            let account = conversation
                .map(|c| c.account_id.clone())
                .or_else(|| open_on(&model, &place.key));
            (account, conversation)
        });
    }
    let wanted: Vec<(String, SessionKey)> = places
        .iter()
        .zip(&found)
        .filter_map(|(place, (account, _))| Some((account.clone()?, place.key.clone())))
        .collect();
    let mut rows = rail_rows(state, &wanted)?;
    let needs = Needs::read(state);
    Ok(places
        .into_iter()
        .zip(found)
        .map(|(place, (account, conversation))| {
            let link = place.link.map(|n| &model.started[n]);
            let row = account
                .clone()
                .and_then(|account| rows.remove(&(account, place.key.clone())));
            let known = Known {
                account,
                conversation,
                link,
                row,
            };
            let info = info(state, &model, &needs, &place.key, known);
            (place, info)
        })
        .collect())
}

/// Which of the conversations with one id a link names: on the account of
/// the session that started it, else the only one (the open ones first: a
/// switch leaves a copy behind). Two on other accounts: not known, never
/// guessed.
fn on_account<'a>(
    state: &AppState,
    found: &'a [Conversation],
    above: Option<&str>,
) -> Option<&'a Conversation> {
    let open: Vec<&Conversation> = found
        .iter()
        .filter(|c| {
            state
                .conversations
                .is_live(&c.account_id, &c.tool, &c.summary.id)
        })
        .collect();
    let all: Vec<&Conversation> = found.iter().collect();
    [open, all].into_iter().find_map(|among| {
        among
            .iter()
            .find(|c| Some(c.account_id.as_str()) == above)
            .or(match among.as_slice() {
                [only] => Some(only),
                _ => None,
            })
            .copied()
    })
}

/// The account `key` is open on, when it is on one alone.
fn open_on(model: &LiveModel, key: &SessionKey) -> Option<String> {
    let mut on = model
        .entries
        .iter()
        .filter(|entry| entry.tool == key.0 && entry.session_id == key.1)
        .filter_map(|entry| entry.account_id.clone());
    let first = on.next()?;
    on.all(|other| other == first).then_some(first)
}

/// What is known of a session.
struct Known<'a> {
    account: Option<String>,
    conversation: Option<&'a Conversation>,
    link: Option<&'a StartedLink>,
    row: Option<RailRow>,
}

fn info(
    state: &Arc<AppState>,
    model: &LiveModel,
    needs: &Needs,
    key: &SessionKey,
    known: Known<'_>,
) -> StartedSessionInfo {
    let (tool, id) = key;
    let Known {
        account,
        conversation,
        link,
        row,
    } = known;
    let entry = match account.as_deref() {
        Some(account) => state.conversations.live_entry(account, tool, id),
        // On no account this Mac knows: as open as the app says it is.
        None => model
            .entries
            .iter()
            .find(|entry| &entry.tool == tool && &entry.session_id == id)
            .cloned(),
    };
    let summary = conversation.map(|c| &c.summary);
    let word = entry.as_ref().and_then(LiveEntry::word);
    let probably = entry.as_ref().is_some_and(|entry| entry.probably);
    let (instance, theirs) = match row {
        Some(RailRow::Own(row)) => (Some(row), None),
        Some(RailRow::Theirs(row)) => (None, Some(row)),
        None => (None, None),
    };
    // What its rail row says, from the row that one is made from.
    let (need, works, paused) = match (&instance, &theirs) {
        (Some(row), _) => (needs.own(row), own_works(row), row.parked.is_some()),
        (None, Some(row)) => (needs.theirs(row), row.at_work(), row.pause().is_some()),
        (None, None) => (
            Need::of_state(entry.as_ref()),
            entry.as_ref().is_some_and(standing::works),
            false,
        ),
    };
    let last_activity_ms = link
        .and_then(|link| link.last_activity_ms)
        .max(summary.and_then(|summary| summary.last_ms));
    let until = if works {
        Some(crate::commands::now_millis())
    } else {
        last_activity_ms
    };
    // Its name in the rail, else the one its app has for it.
    let title = match (&instance, &theirs) {
        (Some(row), _) => row.label.clone().or_else(|| row.title.clone()),
        (None, Some(row)) => row.title.clone(),
        (None, None) => None,
    };
    StartedSessionInfo {
        tool: tool.clone(),
        conversation_id: id.clone(),
        title: title
            .or_else(|| link.and_then(|link| link.title.clone()))
            .or_else(|| entry.as_ref().and_then(|entry| entry.app_title.clone()))
            .or_else(|| summary.and_then(|summary| summary.title.clone())),
        duration_ms: ran(summary.and_then(|summary| summary.started_ms), until),
        last_activity_ms,
        state: word.map(str::to_owned),
        probably,
        live: entry.is_some() || instance.as_ref().is_some_and(|row| row.open),
        inactive: account
            .as_deref()
            .is_some_and(|account| state.conversations.is_inactive(account, tool, id)),
        started: link.is_some(),
        tokens: summary
            .map(|summary| {
                let t = &summary.tokens;
                t.input + t.output + t.cache_read + t.cache_write + t.reasoning
            })
            .filter(|tokens| *tokens > 0),
        account_id: account,
        standing: Standing::of(need.as_ref(), works, paused),
        need_probably: need.as_ref().is_some_and(|need| need.probably),
        snoozed: need.as_ref().is_some_and(|need| need.snoozed),
        need: need.map(|need| need.kind),
        instance,
        conversation: theirs,
    }
}

/// How long something that began at `start` had run by `until`.
fn ran(start: Option<i64>, until: Option<i64>) -> Option<i64> {
    Some(until?.saturating_sub(start?).max(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_long_it_ran_needs_both_its_ends() {
        assert_eq!(ran(Some(1_000), Some(61_000)), Some(60_000));
        assert_eq!(ran(Some(2_000), Some(1_000)), Some(0), "a clock set back");
        assert_eq!(ran(None, Some(1_000)), None, "never guessed");
        assert_eq!(ran(Some(1_000), None), None);
    }

    fn link(parent: &str, id: &str, at: i64) -> StartedLink {
        StartedLink {
            tool: "any-tool".to_owned(),
            parent: parent.to_owned(),
            session_id: id.to_owned(),
            title: Some(format!("Session {id}")),
            last_activity_ms: Some(at),
        }
    }

    fn key(id: &str) -> SessionKey {
        ("any-tool".to_owned(), id.to_owned())
    }

    /// Each place as "its session < the one that started it".
    fn said(places: &[Place]) -> Vec<String> {
        places
            .iter()
            .map(|place| match place.parent {
                Some(parent) => format!("{} < {}", place.key.1, places[parent].key.1),
                None => place.key.1.clone(),
            })
            .collect()
    }

    #[test]
    fn the_sessions_it_started_come_newest_first_with_theirs_at_any_depth() {
        let links = [
            link("m", "a", 1),
            link("m", "b", 5),
            link("a", "c", 9),
            link("x", "y", 9),
        ];
        let links = Links::new(&links);
        assert_eq!(
            said(&links.under(&[key("m")])),
            ["m", "b < m", "a < m", "c < a"]
        );
    }

    #[test]
    fn a_loop_in_the_records_ends_and_each_session_is_there_once() {
        let links = [
            link("a", "b", 1),
            link("b", "a", 1),
            link("b", "b", 1),
            link("a", "c", 0),
            link("b", "c", 0),
        ];
        let links = Links::new(&links);
        assert_eq!(said(&links.under(&[key("a")])), ["a", "b < a", "c < a"]);
        // Both the page's own, each started by the other: still both there.
        assert_eq!(
            said(&links.under(&[key("a"), key("b")])),
            ["a", "b < a", "c < a"]
        );
    }

    #[test]
    fn a_projects_session_another_started_hangs_from_it_whatever_their_order() {
        let links = [link("old", "new", 1)];
        let places = Links::new(&links).under(&[key("new"), key("old")]);
        assert_eq!(said(&places), ["old", "new < old"]);
        assert_eq!(places[1].root, Some(0), "still one of the project's own");
    }

    #[test]
    fn at_most_a_hundred_are_listed() {
        let links: Vec<StartedLink> = (0..150).map(|n| link("m", &format!("c{n}"), n)).collect();
        let places = Links::new(&links).under(&[key("m")]);
        assert_eq!(places.len(), 1 + STARTED_MAX);
        assert_eq!(places[1].key.1, "c149", "the newest");
    }

    #[test]
    fn what_works_in_the_started_sessions_is_counted_at_any_depth() {
        let links = [link("m", "a", 1), link("a", "b", 1), link("m", "shut", 1)];
        let open = HashMap::from([(key("m"), false), (key("a"), false), (key("b"), true)]);
        let running = |key: &SessionKey| {
            if key.1 == "a" {
                2
            } else {
                u64::from(key.1 == "shut")
            }
        };
        let work = Links::new(&links).work(&open, &running);
        assert_eq!(
            work.get(&key("m")),
            Some(&StartedWorkInfo {
                sessions: 1,
                subagents: 2
            }),
            "b works, a's two subagents run; the closed one has nothing"
        );
        assert_eq!(
            work.get(&key("a")),
            Some(&StartedWorkInfo {
                sessions: 1,
                subagents: 0
            })
        );
        assert_eq!(work.len(), 2);
    }
}
