//! Who works for a session, as one tree's rows: its subagents, the
//! sessions it started and theirs, at any depth, for one query. What works
//! now comes first, then the subagents left running, then the sessions
//! waiting on the user, then the paused ones, then what has finished, a day
//! at a time (the newest open). A project's page is the same over its own
//! sessions, each a row.
//!
//! Pure: it takes what the readers and the app's records found
//! (`mod.rs`, `started.rs`) and reads nothing. Who started whom is the
//! records' (a subagent's parent, a session's link); a parent that isn't
//! recorded is said, never guessed.
//!
//! - **Working now** holds everything working at any depth, once, under
//!   what started it; a parent that isn't working itself is shown for the
//!   ones under it (`context`).
//! - **Finished** goes by the day each ended. A subagent whose parent still
//!   works says who started it (`by`).
//! - A started session's finished subagents are listed under it when the
//!   user opens it, and are never part of this session's counts or tokens:
//!   they are its own.
//!
//! The UI's preview answers with the same rules
//! (`ui/src/preview/subagents.ts`).

use std::collections::{HashMap, HashSet};

use jiff::tz::TimeZone;
use juggler_adapter::subagents::{
    SubagentConversations, SubagentSupport, SubagentTokens, TokensCounted,
};

use super::dto::{
    StartedSessionInfo, SubagentKindInfo, SubagentRowInfo, SubagentSectionInfo,
    SubagentSessionInfo, SubagentsInfo, SubagentsQuery, SubagentsSummaryInfo,
};
use super::standing::Standing;
use super::view::{Found, Node, Tree, counted_word, share};
use crate::error::AppResult;
use crate::paging::{PageRequest, SortKey};

/// The type filter's value for the subagents whose type isn't recorded
/// (0.3.4: they could not be picked).
pub const NO_KIND: &str = "-";
/// The type filter's value for the sessions started.
pub const SESSION_KIND: &str = "+session";

/// One session of the tree. A session comes after the one that started it.
pub struct Part {
    /// The session, as its row says it.
    pub session: StartedSessionInfo,
    /// What its readers found; `None` when its subagents weren't read (its
    /// tool lists none, no record, or nobody asked yet).
    pub found: Option<Found>,
    /// The session that started it, among the parts before it.
    pub parent: Option<usize>,
    /// It is the page's own: the tree's root, drawn by the page.
    pub own: bool,
    /// Its subagents are in the page's counts and tokens (its own, or one
    /// of a project's sessions).
    pub counted: bool,
}

/// A subagent or a session of the tree.
struct Item {
    part: usize,
    /// Its place in its session's [`Tree`]; `None`: the session itself.
    node: Option<usize>,
    /// What started it, among the items.
    parent: Option<usize>,
    kids: Vec<usize>,
    /// `None`: one of a project's own sessions, only what others hang from.
    section: Option<Standing>,
    /// When it ended, else its last activity, else its start.
    at: Option<i64>,
    /// A started session's finished subagent: under it, on asking.
    tucked: bool,
    matched: bool,
    key: String,
}

/// What a query asks.
struct Filter<'a> {
    query: &'a SubagentsQuery,
    attention: bool,
    kind: Option<&'a str>,
    terms: Vec<String>,
}

impl<'a> Filter<'a> {
    fn of(query: &'a SubagentsQuery) -> Self {
        Self {
            query,
            attention: query.view.as_deref() == Some("attention"),
            kind: query.kind.as_deref().filter(|kind| !kind.is_empty()),
            terms: query
                .search
                .as_deref()
                .unwrap_or_default()
                .split_whitespace()
                .map(str::to_lowercase)
                .filter(|term| term != "type:" && term != "file:")
                .collect(),
        }
    }

    fn active(&self) -> bool {
        self.attention || seeks(self.query)
    }

    fn agent(&self, node: &Node<'_>, tucked: bool) -> bool {
        // Another session's failures need attention on its own page.
        if self.attention && (tucked || !matches!(node.status, "failed" | "stopped" | "unknown")) {
            return false;
        }
        self.kind
            .is_none_or(|kind| node.agent.kind.as_deref().unwrap_or(NO_KIND) == kind)
            && self.terms.iter().all(|term| {
                if let Some(kind) = term.strip_prefix("type:") {
                    node.clean.kind_lc.contains(kind)
                } else if let Some(file) = term.strip_prefix("file:") {
                    node.clean.files_lc.contains(file)
                } else {
                    node.clean.hay.contains(term.as_str())
                }
            })
    }

    fn session(&self, session: &StartedSessionInfo) -> bool {
        // Snoozed, it still waits: under its heading, and in no count.
        if self.attention && (session.standing != Standing::Waiting || session.snoozed) {
            return false;
        }
        let title = session.title.as_deref().unwrap_or_default().to_lowercase();
        self.kind.is_none_or(|kind| kind == SESSION_KIND)
            && self.terms.iter().all(|term| {
                if let Some(kind) = term.strip_prefix("type:") {
                    "session".contains(kind)
                } else {
                    !term.starts_with("file:")
                        && (title.contains(term.as_str()) || "session".contains(term.as_str()))
                }
            })
    }

    /// Whether the heading or row `key` is open.
    fn open(&self, key: &str, first: bool) -> bool {
        let named = |list: &[String]| list.iter().any(|k| k == key);
        !named(&self.query.closed) && (first || self.active() || named(&self.query.open))
    }
}

/// Whether `query` looks for something by words or a type: then every
/// started session's subagents are read, not only the open ones'.
#[must_use]
pub fn seeks(query: &SubagentsQuery) -> bool {
    let said = |text: &Option<String>| text.as_deref().is_some_and(|t| !t.trim().is_empty());
    said(&query.search) || said(&query.kind)
}

/// The order siblings take.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Newest,
    Tokens,
    Longest,
}

impl Sort {
    fn of(word: Option<&str>) -> Self {
        match word {
            Some("tokens") => Self::Tokens,
            Some("longest") => Self::Longest,
            _ => Self::Newest,
        }
    }
}

/// Every subagent and session of the page.
struct Forest<'a> {
    parts: &'a [Part],
    trees: Vec<Option<Tree<'a>>>,
    items: Vec<Item>,
}

impl<'a> Forest<'a> {
    fn new(parts: &'a [Part], filter: &Filter<'_>) -> Self {
        let trees: Vec<Option<Tree<'a>>> = parts
            .iter()
            .map(|part| part.found.as_ref().map(Tree::new))
            .collect();
        let mut items: Vec<Item> = Vec::new();
        let mut heads: Vec<Option<usize>> = Vec::with_capacity(parts.len());
        for (at, part) in parts.iter().enumerate() {
            let head = (!part.own).then(|| {
                let section = part.session.started.then_some(part.session.standing);
                items.push(Item {
                    part: at,
                    node: None,
                    parent: part.parent.and_then(|p| heads.get(p).copied().flatten()),
                    kids: Vec::new(),
                    section,
                    at: part.session.last_activity_ms,
                    tucked: false,
                    matched: section.is_some() && filter.session(&part.session),
                    key: format!("s:{}", part.session.conversation_id),
                });
                items.len() - 1
            });
            heads.push(head);
            let Some(tree) = &trees[at] else { continue };
            let base = items.len();
            for (n, node) in tree.nodes.iter().enumerate() {
                let agent = node.agent;
                let on = match node.status {
                    "running" => Some(Standing::Working),
                    "left" => Some(Standing::Left),
                    _ => None,
                };
                let tucked = on.is_none() && !part.counted;
                let section = if on.is_some() {
                    on
                } else if tucked {
                    // Where its session is.
                    head.and_then(|head| items[head].section)
                } else {
                    Some(Standing::Finished)
                };
                items.push(Item {
                    part: at,
                    node: Some(n),
                    parent: node.parent.map(|parent| base + parent).or(head),
                    kids: Vec::new(),
                    section,
                    at: agent
                        .ended_ms
                        .filter(|_| agent.status.is_final())
                        .or(agent.details.last_activity_ms)
                        .or(agent.started_ms),
                    tucked,
                    matched: section.is_some() && filter.agent(node, tucked),
                    key: if part.own {
                        format!("a:{}", agent.id)
                    } else {
                        format!("a:{}/{}", part.session.conversation_id, agent.id)
                    },
                });
            }
        }
        for n in 0..items.len() {
            if let Some(parent) = items[n].parent {
                items[parent].kids.push(n);
            }
        }
        Self {
            parts,
            trees,
            items,
        }
    }

    fn node(&self, item: &Item) -> Option<&Node<'a>> {
        self.trees[item.part].as_ref()?.nodes.get(item.node?)
    }

    fn status(&self, item: &Item) -> Option<&'static str> {
        self.node(item).map(|node| node.status)
    }

    fn counted(&self, item: &Item) -> bool {
        self.parts[item.part].counted
    }

    /// What is above `n`, nearest first. A session's part comes after the
    /// one that started it and a `Tree` cuts loops, so this ends.
    fn above(&self, n: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(self.items[n].parent, |up| self.items[*up].parent)
    }

    /// The session `n` is in.
    fn head(&self, n: usize) -> Option<usize> {
        self.above(n).find(|up| self.items[*up].node.is_none())
    }
}

/// The rows of one query.
struct Rows<'a, 'q> {
    forest: &'a Forest<'a>,
    filter: &'q Filter<'q>,
    sort: Sort,
    out: Vec<SubagentRowInfo>,
}

impl Rows<'_, '_> {
    /// Listed: it matches, and a started session's finished subagent only
    /// once that session is opened.
    fn listed(&self, n: usize) -> bool {
        let item = &self.forest.items[n];
        item.matched
            && (!item.tucked
                || self.filter.active()
                || self
                    .forest
                    .head(n)
                    .is_some_and(|head| self.filter.open(&self.forest.items[head].key, false)))
    }

    /// In its heading's count: it matches, and isn't another session's own
    /// (unless it was looked for).
    fn counts(&self, n: usize) -> bool {
        let item = &self.forest.items[n];
        item.matched && (!item.tucked || self.filter.active())
    }

    /// Its rank among its siblings (larger first).
    fn rank(&self, n: usize) -> i64 {
        let item = &self.forest.items[n];
        let node = self.forest.node(item);
        match self.sort {
            Sort::Tokens => match node {
                Some(node) => node.subtree,
                None => self.forest.parts[item.part].session.tokens,
            }
            .map_or(-1, |t| i64::try_from(t).unwrap_or(i64::MAX)),
            Sort::Longest => match node {
                Some(node) => node.duration,
                None => self.forest.parts[item.part].session.duration_ms,
            }
            .unwrap_or(-1),
            // What works: the sessions first, then the latest started.
            Sort::Newest if item.section == Some(Standing::Working) => {
                node.map_or(i64::MAX, |node| node.agent.started_ms.unwrap_or(i64::MIN))
            }
            Sort::Newest => item.at.unwrap_or(i64::MIN),
        }
    }

    fn order(&self, list: &mut [usize]) {
        list.sort_by_cached_key(|&n| {
            (
                std::cmp::Reverse(self.rank(n)),
                self.forest.items[n].key.clone(),
            )
        });
    }

    /// A heading over `members`; whether it is open.
    fn heading(
        &mut self,
        what: &str,
        key: &str,
        members: &[usize],
        first: bool,
        at: Option<i64>,
    ) -> bool {
        let forest = self.forest;
        let counted: Vec<&Item> = members
            .iter()
            .filter(|n| self.counts(**n))
            .map(|n| &forest.items[*n])
            .collect();
        let with = |word: &str| {
            count(
                counted
                    .iter()
                    .filter(|item| forest.status(item) == Some(word)),
            )
        };
        let open = self.filter.open(key, first);
        let section = SubagentSectionInfo {
            key: key.to_owned(),
            what: what.to_owned(),
            at_ms: at,
            count: count(counted.iter()),
            sessions: count(counted.iter().filter(|item| item.node.is_none())),
            done: with("done"),
            failed: with("failed"),
            tokens: counted
                .iter()
                .filter(|item| forest.counted(item))
                .filter_map(|item| forest.node(item)?.own)
                .reduce(u64::saturating_add),
            open,
        };
        self.out.push(SubagentRowInfo {
            section: Some(section),
            open: Some(open),
            ..blank(format!("g:{key}"), "section")
        });
        open
    }

    /// `members`' rows as trees, each under the nearest thing above it that
    /// is shown: every session, and in Working now every subagent too.
    fn trees(&mut self, members: &[usize], place: &str, working: bool) {
        let forest = self.forest;
        let own: HashSet<usize> = members.iter().copied().collect();
        let listed: Vec<usize> = members
            .iter()
            .copied()
            .filter(|n| self.listed(*n))
            .collect();
        let mut shown: HashSet<usize> = listed.iter().copied().collect();
        for &n in &listed {
            shown.extend(
                forest
                    .above(n)
                    .filter(|up| working || forest.items[*up].node.is_none()),
            );
        }
        let mut kids: HashMap<Option<usize>, Vec<usize>> = HashMap::new();
        for &n in &shown {
            kids.entry(forest.above(n).find(|up| shown.contains(up)))
                .or_default()
                .push(n);
        }
        for list in kids.values_mut() {
            self.order(list);
        }
        // Depth first, without recursion: (item, its guides, the last of
        // its siblings).
        let mut stack: Vec<(usize, Vec<bool>, bool)> = Vec::new();
        push_kids(&mut stack, kids.get(&None), &[]);
        while let Some((n, guides, last)) = stack.pop() {
            let parent = forest.above(n).find(|up| shown.contains(up));
            let below: Vec<bool> = guides.iter().copied().chain([!last]).collect();
            let row = self.row(n, parent, own.contains(&n), place);
            self.out.push(SubagentRowInfo {
                guides,
                last,
                ..row
            });
            push_kids(&mut stack, kids.get(&Some(n)), &below);
        }
    }

    /// One item's row, hanging from `parent`.
    fn row(&self, n: usize, parent: Option<usize>, member: bool, place: &str) -> SubagentRowInfo {
        let forest = self.forest;
        let item = &forest.items[n];
        let part = &forest.parts[item.part];
        let here = member && item.matched;
        let key = if here {
            item.key.clone()
        } else {
            format!("{}@{place}", item.key)
        };
        let row = SubagentRowInfo {
            // One of a project's own sessions is what its rows hang from,
            // not a row shown for another's sake.
            context: !here && item.section.is_some(),
            ..blank(
                key,
                if item.node.is_some() {
                    "agent"
                } else {
                    "session"
                },
            )
        };
        let Some((tree, at)) = forest.trees[item.part].as_ref().zip(item.node) else {
            let folds = part.session.started
                && !part.counted
                && (part.found.is_none() || item.kids.iter().any(|kid| forest.items[*kid].tucked));
            return SubagentRowInfo {
                session: Some(part.session.clone()),
                open: folds.then(|| self.filter.open(&item.key, false)),
                ..row
            };
        };
        let session = (!part.own).then(|| SubagentSessionInfo {
            account_id: part.session.account_id.clone().unwrap_or_default(),
            conversation_id: part.session.conversation_id.clone(),
            title: part.session.title.clone(),
        });
        let conversations = part
            .found
            .as_ref()
            .is_some_and(|found| unread_note(found).is_none());
        SubagentRowInfo {
            agent: Some(tree.info(at, conversations, session)),
            by: tree.nodes[at]
                .parent
                .filter(|_| item.parent != parent)
                .and_then(|up| {
                    tree.nodes[up]
                        .clean
                        .task
                        .clone()
                        .or_else(|| tree.nodes[up].agent.kind.clone())
                }),
            ..row
        }
    }

    /// Every row of the query.
    fn all(mut self, zone: &TimeZone) -> Vec<SubagentRowInfo> {
        let forest = self.forest;
        let of = |section: Standing| -> Vec<usize> {
            (0..forest.items.len())
                .filter(|n| forest.items[*n].section == Some(section))
                .collect()
        };
        let finished = of(Standing::Finished);
        for section in [
            Standing::Working,
            Standing::Left,
            Standing::Waiting,
            Standing::Paused,
        ] {
            let members = of(section);
            let word = section.word();
            if members.iter().any(|n| self.listed(*n))
                && self.heading(word, word, &members, true, None)
            {
                self.trees(&members, word, true);
            }
        }
        let word = Standing::Finished.word();
        if !finished.iter().any(|n| self.listed(*n))
            || !self.heading(word, word, &finished, true, None)
        {
            return self.out;
        }
        if self.sort != Sort::Newest {
            self.trees(&finished, word, false);
            return self.out;
        }
        // By day, the newest first; the ones with no time recorded last.
        let mut days: HashMap<Option<jiff::civil::Date>, Vec<usize>> = HashMap::new();
        for n in finished {
            // What is tucked under a session is where that session is.
            let at = if self.forest.items[n].tucked {
                self.forest
                    .head(n)
                    .and_then(|head| self.forest.items[head].at)
            } else {
                self.forest.items[n].at
            };
            days.entry(at.and_then(|at| day(at, zone)))
                .or_default()
                .push(n);
        }
        let mut days: Vec<_> = days
            .into_iter()
            .filter(|(_, members)| members.iter().any(|n| self.listed(*n)))
            .collect();
        days.sort_by_key(|(day, _)| std::cmp::Reverse(*day));
        for (place, (day, members)) in days.into_iter().enumerate() {
            let key = day.map_or_else(|| "day:none".to_owned(), |day| format!("day:{day}"));
            let at = day.and_then(|_| {
                members
                    .iter()
                    .map(|n| &self.forest.items[*n])
                    .filter(|item| !item.tucked)
                    .filter_map(|item| item.at)
                    .max()
            });
            if self.heading("day", &key, &members, place == 0, at) {
                self.trees(&members, &key, false);
            }
        }
        self.out
    }
}

/// The day `at` (epoch ms) is on, in `zone`.
fn day(at: i64, zone: &TimeZone) -> Option<jiff::civil::Date> {
    jiff::Timestamp::from_millisecond(at)
        .ok()
        .map(|at| at.to_zoned(zone.clone()).date())
}

/// A row with nothing on it yet.
fn blank(key: String, row: &str) -> SubagentRowInfo {
    SubagentRowInfo {
        key,
        row: row.to_owned(),
        section: None,
        agent: None,
        session: None,
        guides: Vec::new(),
        last: false,
        context: false,
        open: None,
        by: None,
    }
}

/// Puts `kids` on the stack so the first comes off first.
fn push_kids(
    stack: &mut Vec<(usize, Vec<bool>, bool)>,
    kids: Option<&Vec<usize>>,
    guides: &[bool],
) {
    let kids = kids.map_or(&[][..], Vec::as_slice);
    for (i, &kid) in kids.iter().enumerate().rev() {
        stack.push((kid, guides.to_vec(), i + 1 == kids.len()));
    }
}

fn count(items: impl Iterator) -> u32 {
    u32::try_from(items.count()).unwrap_or(u32::MAX)
}

/// Counts over everything, whatever the query.
fn summary(forest: &Forest<'_>) -> SubagentsSummaryInfo {
    let own = || {
        forest
            .items
            .iter()
            .filter(|item| forest.counted(item))
            .filter_map(|item| forest.node(item))
    };
    let started = || {
        forest
            .items
            .iter()
            .filter(|item| item.node.is_none() && forest.parts[item.part].session.started)
    };
    let with = |word: &str| count(own().filter(|node| node.status == word));
    let stand = |section: Standing| count(started().filter(|item| item.section == Some(section)));
    let counted = || {
        forest
            .parts
            .iter()
            .filter(|part| part.counted)
            .filter_map(|part| part.found.as_ref())
    };
    let tokens = own()
        .filter_map(|node| node.own)
        .reduce(u64::saturating_add);
    let sessions_own = counted()
        .filter_map(|found| found.session_tokens)
        .reduce(SubagentTokens::plus);
    let how = counted()
        .map(|found| found.counted)
        .find(|how| *how != TokensCounted::NotRecorded)
        .unwrap_or(TokensCounted::NotRecorded);
    // Started by the page's session itself, or by one of a project's own.
    let direct = count(started().filter(|item| {
        forest.parts[item.part]
            .parent
            .is_some_and(|parent| forest.parts[parent].parent.is_none())
    }));
    let (failed, stopped, unknown) = (with("failed"), with("stopped"), with("unknown"));
    let waiting = count(started().filter(|item| {
        item.section == Some(Standing::Waiting) && !forest.parts[item.part].session.snoozed
    }));
    // Every subagent the headings list: a started session's at work too,
    // never its finished ones (listed under it only when it is opened).
    let listed = count(
        forest
            .items
            .iter()
            .filter(|item| item.node.is_some() && !item.tucked),
    );
    SubagentsSummaryInfo {
        total: listed,
        running: with("running"),
        failed,
        stopped,
        unknown,
        attention: failed + stopped + unknown + waiting,
        tokens,
        share_pct: tokens
            .zip(sessions_own)
            .and_then(|(part, rest)| share(part, part.saturating_add(rest.total()))),
        counted: counted_word(how).to_owned(),
        working: count(
            forest
                .items
                .iter()
                .filter(|item| item.section == Some(Standing::Working) && !item.tucked),
        ),
        sessions: direct,
        sessions_further: count(started()) - direct,
        sessions_working: stand(Standing::Working),
        sessions_waiting: waiting,
    }
}

/// Each type and how many: the ones with no type recorded after them, when
/// there are any besides typed ones, then the sessions started.
fn kinds(forest: &Forest<'_>) -> Vec<SubagentKindInfo> {
    let mut counts: HashMap<&str, u32> = HashMap::new();
    let mut untyped: u32 = 0;
    for node in forest.items.iter().filter_map(|item| forest.node(item)) {
        match node.agent.kind.as_deref() {
            Some(kind) => *counts.entry(kind).or_default() += 1,
            None => untyped = untyped.saturating_add(1),
        }
    }
    let mut out: Vec<SubagentKindInfo> = counts
        .into_iter()
        .map(|(kind, count)| SubagentKindInfo {
            kind: kind.to_owned(),
            count,
        })
        .collect();
    out.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.kind.cmp(&b.kind)));
    let untyped = if out.is_empty() { 0 } else { untyped };
    let sessions = count(
        forest
            .items
            .iter()
            .filter(|item| item.node.is_none() && forest.parts[item.part].session.started),
    );
    for (kind, count) in [(NO_KIND, untyped), (SESSION_KIND, sessions)] {
        if count > 0 {
            out.push(SubagentKindInfo {
                kind: kind.to_owned(),
                count,
            });
        }
    }
    out
}

/// Why its subagents' conversations can't be opened, when its tool keeps
/// none AI Juggler reads.
fn unread_note(found: &Found) -> Option<&'static str> {
    match found.support {
        SubagentSupport::Supported {
            conversations: SubagentConversations::NotRead(why),
            ..
        } => Some(why),
        _ => None,
    }
}

/// The page of rows `query` and `request` ask for, over `parts` (each
/// after the one that started it), its days those of `zone`.
///
/// # Errors
///
/// A cursor this app didn't make.
pub fn listed(
    parts: &[Part],
    query: &SubagentsQuery,
    request: &PageRequest,
    zone: &TimeZone,
) -> AppResult<SubagentsInfo> {
    let filter = Filter::of(query);
    let forest = Forest::new(parts, &filter);
    let rows = Rows {
        forest: &forest,
        filter: &filter,
        sort: Sort::of(query.sort.as_deref()),
        out: Vec::new(),
    }
    .all(zone);
    let indexed: Vec<(usize, SubagentRowInfo)> = rows.into_iter().enumerate().collect();
    let page = crate::paging::page(
        indexed,
        |(at, row)| SortKey::new([i64::try_from(*at).unwrap_or(i64::MAX)], row.key.clone()),
        request,
    )?
    .map(|(_, row)| row);
    let summary = summary(&forest);
    let roots = || parts.iter().filter(|part| part.counted);
    let mut tools: Vec<&str> = Vec::new();
    for found in roots().filter_map(|part| part.found.as_ref()) {
        if !tools.contains(&found.tool.as_str()) {
            tools.push(&found.tool);
        }
    }
    Ok(SubagentsInfo {
        state: "listed".to_owned(),
        reason: None,
        page,
        running: summary.running,
        summary,
        kinds: kinds(&forest),
        matched: count(forest.items.iter().filter(|item| item.matched)),
        reading: parts
            .iter()
            .filter_map(|part| part.found.as_ref())
            .any(|found| found.reading),
        live: roots().any(|part| part.session.live),
        conversations_note: roots()
            .filter_map(|part| part.found.as_ref())
            .find_map(unread_note)
            .map(str::to_owned),
        tool: tools.join(", "),
    })
}
