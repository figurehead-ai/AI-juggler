//! The live resolvers (ADR-0038 §5 step 4, ADR-0037 §3): a node a walk
//! picked becomes one plain line, read **now** from the module that owns
//! what it points at. An entity node holds no state, so what a session is
//! doing, an Account's room or a task's state is never a remembered one.
//! A memory node's line is the record's own words, said as the user's
//! ("You said …", "You call … …") with its age composed by code. A turn's
//! line is the ledger's (ADR-0037 §5.4): the question in the user's words
//! and when, never the answer shown then. Agent-written names come from
//! the records already through the guard; a line whose source is gone is
//! no line ("no longer here" is never invented).

use std::fmt::Write as _;

use juggler_core::storage::Storage;
use juggler_core::storage::memory::Kind;
use juggler_core::storage::memory::world::entity_matches;

use crate::features::bot::dto::{BotRowInfo, BotRowKind, BotState};
use crate::features::bot::features::Facet;
use crate::features::bot::world::World;
use crate::features::bot::written::{neutral, state_words};

/// What a node is, in the user's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plain {
    /// A session.
    Session,
    /// A project.
    Project,
    /// An App or profile.
    App,
    /// An Account.
    Account,
    /// A pool.
    Pool,
    /// A task.
    Task,
    /// Something the user said or set.
    Memory,
    /// An earlier question.
    Earlier,
    /// A fact, rule or question node's own label.
    Note,
}

impl Plain {
    /// The word.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Session => "session",
            Self::Project => "project",
            Self::App => "App",
            Self::Account => "Account",
            Self::Pool => "pool",
            Self::Task => "task",
            Self::Memory => "memory",
            Self::Earlier => "earlier question",
            Self::Note => "note",
        }
    }
}

/// A node as one line, read now.
#[derive(Clone, Debug, PartialEq)]
pub struct Resolved {
    /// What it is.
    pub plain: Plain,
    /// Its short name (for "connected to …").
    pub name: String,
    /// The line for the model's context.
    pub line: String,
    /// For a memory: the record's kind and subject key (the breakdown
    /// counts by kind, once per subject).
    pub record: Option<(Kind, String)>,
    /// For an earlier question: its topic (another topic's stays there).
    pub topic: Option<String>,
    /// 0.5.9 (AJ-E3872): the records the line names, its own first, then
    /// those it says it holds (a project's sessions, a pool's tasks), so
    /// each is cited by its handle.
    pub rows: Vec<BotRowInfo>,
    /// The facets its line holds (what ranks it by the question).
    pub holds: Vec<Facet>,
}

impl Resolved {
    /// How much the question asks about what this line holds: its best
    /// facet's score.
    #[must_use]
    pub fn score(&self, scores: FacetScores<'_>) -> f32 {
        self.holds
            .iter()
            .map(|f| score_of(scores, Some(*f)))
            .fold(0.0, f32::max)
    }
}

/// How much the question asks about each facet ([`Facet`]), from the
/// smart context's ranking; empty: none known (a line keeps its order).
pub type FacetScores<'a> = &'a [(Facet, f32)];

/// A facet's score from this much leads its line.
pub const LEADS: f32 = 0.3;

/// The most records a project's or a pool's line names.
const HOLDS_NAMED: usize = 5;

/// "2 days ago", composed by code (ADR-0037 §3).
#[must_use]
pub fn age_words(now_ms: i64, then_ms: i64) -> String {
    let minutes = now_ms.saturating_sub(then_ms).max(0) / 60_000;
    match minutes {
        0 => "just now".to_owned(),
        1 => "a minute ago".to_owned(),
        m if m < 60 => format!("{m} minutes ago"),
        m if m < 120 => "an hour ago".to_owned(),
        m if m < 60 * 24 => format!("{} hours ago", m / 60),
        m if m < 60 * 48 => "yesterday".to_owned(),
        m => format!("{} days ago", m / (60 * 24)),
    }
}

/// The first 20 words, in curly quotes, neutralised (a record's words as
/// data).
#[must_use]
pub fn quoted(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().take(20).collect();
    format!("\u{201c}{}\u{201d}", neutral(&words.join(" ")))
}

/// [`row_line`], for tests elsewhere.
#[cfg(test)]
#[must_use]
pub fn row_line_for_tests(row: &BotRowInfo) -> String {
    row_line(row, 0, &[])
}

/// A facet's score in `scores` (0 when none is known).
fn score_of(scores: FacetScores<'_>, facet: Option<Facet>) -> f32 {
    facet
        .and_then(|f| scores.iter().find(|(g, _)| *g == f).map(|(_, s)| *s))
        .unwrap_or(0.0)
}

/// `head` and its facts, the facts the question asks about first (from
/// [`LEADS`]), the rest in their own order.
fn ranked_line(
    head: String,
    mut facts: Vec<(Option<Facet>, String)>,
    scores: FacetScores<'_>,
) -> String {
    facts.sort_by(|a, b| {
        let lead = |f: Option<Facet>| {
            let s = score_of(scores, f);
            if s >= LEADS { s } else { 0.0 }
        };
        lead(b.0).total_cmp(&lead(a.0))
    });
    let mut line = head;
    for (_, fact) in facts {
        let _ = write!(line, ", {fact}");
    }
    line
}

/// A record's facts, each with its facet: its state, branch, project, App,
/// start, last activity, pool and usage (each window's, the reading's age,
/// the resets).
fn row_facts(row: &BotRowInfo, now_ms: i64) -> Vec<(Option<Facet>, String)> {
    let mut facts: Vec<(Option<Facet>, String)> = Vec::new();
    if let Some(state) = row.state {
        facts.push((Some(Facet::State), format!("{} now", state_words(state))));
    }
    // A session's need its state doesn't say, in Needs you's words.
    if let Some(words) = crate::features::bot::written::need_unsaid(row) {
        facts.push((Some(Facet::State), words.to_owned()));
    }
    // 214 (the misses audit: "what branch is web on" had no branch).
    if let Some(branch) = &row.branch {
        facts.push((Some(Facet::Branch), format!("on branch {}", quoted(branch))));
    }
    if let Some(project) = &row.project {
        facts.push((
            Some(Facet::Project),
            format!("in project {}", quoted(project)),
        ));
    }
    if let Some(app) = &row.app_label {
        facts.push((Some(Facet::App), format!("in {}", quoted(app))));
    }
    if let Some(pool) = &row.pool {
        facts.push((Some(Facet::Pool), format!("pool {}", quoted(pool))));
    }
    // 213: when it started, so "which started first" is read, not worked
    // out from its name.
    if let Some(at) = row.started_ms.filter(|_| now_ms > 0) {
        facts.push((
            Some(Facet::Started),
            format!("started {}", age_words(now_ms, at)),
        ));
    }
    // 0.5.11 (the gate, must 17: "last active 35 minutes ago" of a
    // session active 2 minutes ago): a working session's time is when it
    // began working (`world::session_row`), never its last activity, so
    // none is said for it.
    if row.kind != BotRowKind::Account
        && row.state != Some(crate::features::bot::dto::BotState::Working)
        && let Some(at) = row.at_ms.filter(|_| now_ms > 0)
    {
        facts.push((
            Some(Facet::Active),
            format!("last active {}", age_words(now_ms, at)),
        ));
    }
    if let Some(used) = row.used_percent {
        // The window's reset beside its own figure, so it can't read as
        // another window's.
        facts.push((
            Some(Facet::Usage),
            format!(
                "{}{}",
                usage_words(row, used),
                resets_words(now_ms, row.resets_at_ms)
            ),
        ));
        // Each other window it tracks, with when it resets.
        for window in row
            .windows
            .iter()
            .filter(|w| Some(w.window) != row.window.as_deref())
        {
            let name = if window.window == "weekly" {
                "weekly"
            } else {
                "five-hour"
            };
            let left = 100_u32.saturating_sub(window.used_percent);
            facts.push((
                Some(Facet::Usage),
                format!(
                    "its {name} window {left}% left ({}% used){}",
                    window.used_percent,
                    resets_words(now_ms, window.resets_at_ms)
                ),
            ));
        }
    }
    // AJ-E3875: an Account signed in through several apps or profiles
    // says which ("signed in through “Work Max” and “Claude app”").
    if let [rest @ .., last] = row.folder_names.as_slice()
        && !rest.is_empty()
    {
        let rest: Vec<String> = rest.iter().map(|n| quoted(n)).collect();
        facts.push((
            None,
            format!("signed in through {} and {}", rest.join(", "), quoted(last)),
        ));
    }
    // 0.5.7 (must 7): an Account that can't run for its sign-in.
    if let Some(sign_in) = &row.sign_in {
        facts.push((None, sign_in.clone()));
    }
    facts
}

/// ", resets in …" for a window whose reset is still ahead; nothing for
/// one already past or unknown.
fn resets_words(now_ms: i64, resets_at_ms: Option<i64>) -> String {
    resets_at_ms
        .filter(|at| *at > now_ms && now_ms > 0)
        .map(|at| format!(", resets in {}", until_words(now_ms, at)))
        .unwrap_or_default()
}

/// [`until_words`], for the judge's tests of every form a reset is
/// written in.
#[cfg(test)]
pub(crate) fn until_words_of(now_ms: i64, at_ms: i64) -> String {
    until_words(now_ms, at_ms)
}

/// "in 2 hours", "in 40 minutes": how long until `at_ms`.
fn until_words(now_ms: i64, at_ms: i64) -> String {
    let minutes = at_ms.saturating_sub(now_ms).max(0) / 60_000;
    match minutes {
        0 | 1 => "a minute".to_owned(),
        m if m < 60 => format!("{m} minutes"),
        m if m < 120 => "an hour".to_owned(),
        m if m < 60 * 48 => format!("{} hours", m / 60),
        m => format!("{} days", m / (60 * 24)),
    }
}

/// An Account's room on its window: what is left, then what is used, and
/// an old reading's age (D-181: a figure from an old reading never reads
/// as now; 0.5.7 class D: room said as what is left).
fn usage_words(row: &BotRowInfo, used: u32) -> String {
    let window = match row.window.as_deref() {
        Some("five_hour") => " of its five-hour window",
        Some("weekly") => " of its weekly window",
        _ => "",
    };
    let left = 100_u32.saturating_sub(used);
    match row.used_note.as_deref() {
        Some(note) if note.starts_with("estimated") => {
            format!("about {left}% left{window} now ({used}% used, {note})")
        }
        Some(note) => format!("{left}% left{window} ({used}% used) {note}"),
        None => format!("{left}% left{window} now ({used}% used)"),
    }
}

fn kind_word(kind: BotRowKind) -> &'static str {
    match kind {
        BotRowKind::Session => "session",
        BotRowKind::Task => "task",
        BotRowKind::Account => "Account",
        BotRowKind::Memory => "memory",
        BotRowKind::FeedItem => "feed post",
        BotRowKind::Pool => "pool",
        BotRowKind::App => "App",
        BotRowKind::Project => "project",
    }
}

#[cfg(test)]
fn row_line(row: &BotRowInfo, now_ms: i64, scores: FacetScores<'_>) -> String {
    ranked_line(
        format!("{} {}", kind_word(row.kind), quoted(&row.title)),
        row_facts(row, now_ms),
        scores,
    )
}

/// 0.5.11 (the gate, must 17): a working session's line says when it
/// started, never a "last active" that is its start; an idle one keeps
/// its last activity.
#[test]
fn a_working_session_says_no_last_activity_from_its_start() {
    use crate::features::bot::dto::BotState;
    let now = 1_800_000_000_000;
    let mut working = crate::features::bot::world::tests_support::row(
        BotRowKind::Session,
        "blog-rss",
        Some(BotState::Working),
    );
    working.started_ms = Some(now - 35 * 60_000);
    working.at_ms = working.started_ms;
    let line = row_line(&working, now, &[]);
    assert!(line.contains("started 35 minutes ago"), "{line}");
    assert!(!line.contains("last active"), "{line}");
    let idle = BotRowInfo {
        state: Some(BotState::Idle),
        ..working
    };
    assert!(row_line(&idle, now, &[]).contains("last active"));
}

/// A record's own node, its line ranked by `scores`.
fn record(plain: Plain, row: &BotRowInfo, now_ms: i64, scores: FacetScores<'_>) -> Resolved {
    let facts = row_facts(row, now_ms);
    Resolved {
        rows: vec![row.clone()],
        holds: facts.iter().filter_map(|(f, _)| *f).collect(),
        ..named(
            plain,
            &row.title,
            ranked_line(
                format!("{} {}", kind_word(row.kind), quoted(&row.title)),
                facts,
                scores,
            ),
        )
    }
}

/// "“web · started 10:03 PM” working": a record a project or a pool holds,
/// said in its line.
fn held(row: &BotRowInfo) -> String {
    let state = row
        .state
        .map(|s| format!(" {}", state_words(s)))
        .unwrap_or_default();
    format!("{}{state}", quoted(&row.title))
}

/// 215 (the misses audit: the project line named none of its sessions):
/// a project's line, its sessions by name with their states, and how many
/// work now.
fn project_line(world: &World, id: &str, name: &str, scores: FacetScores<'_>) -> Resolved {
    let sessions: Vec<&BotRowInfo> = world
        .sessions
        .iter()
        .filter(|r| r.project_id.as_deref() == Some(id) && !r.name_hidden)
        .collect();
    let running = sessions
        .iter()
        .filter(|r| r.state == Some(BotState::Working))
        .count();
    let mut facts = Vec::new();
    if !sessions.is_empty() {
        let said: Vec<String> = sessions.iter().take(HOLDS_NAMED).map(|r| held(r)).collect();
        let more = sessions.len().saturating_sub(HOLDS_NAMED);
        facts.push((
            Some(Facet::Project),
            format!(
                "its {} {}: {}{}",
                sessions.len(),
                if sessions.len() == 1 {
                    "session"
                } else {
                    "sessions"
                },
                said.join("; "),
                if more > 0 {
                    format!("; and {more} more")
                } else {
                    String::new()
                }
            ),
        ));
    }
    facts.push((
        Some(Facet::State),
        format!("{running} of its sessions working now"),
    ));
    let own =
        crate::features::bot::world::empty_row(BotRowKind::Project, id.to_owned(), name.to_owned());
    let mut rows = vec![own];
    rows.extend(sessions.into_iter().take(HOLDS_NAMED).cloned());
    Resolved {
        rows,
        holds: vec![Facet::Project, Facet::State],
        ..named(
            Plain::Project,
            name,
            ranked_line(format!("project {}", quoted(name)), facts, scores),
        )
    }
}

/// 220, 221 (the misses audit: a pool's line had no contents): a pool's
/// line, its tasks by name with their states, how many in each state.
fn pool_line(
    storage: &Storage,
    world: &World,
    id: &str,
    name: &str,
    scores: FacetScores<'_>,
) -> Resolved {
    let tasks: Vec<&BotRowInfo> = world
        .tasks
        .iter()
        .filter(|r| r.pool_id.as_deref() == Some(id) && !r.name_hidden)
        .collect();
    let mut facts = Vec::new();
    if tasks.is_empty() {
        facts.push((Some(Facet::Pool), "no tasks".to_owned()));
    } else {
        let mut tally: Vec<(&'static str, usize)> = Vec::new();
        for task in &tasks {
            if let Some(state) = task.state {
                let label = state_words(state);
                match tally.iter_mut().find(|(w, _)| *w == label) {
                    Some((_, n)) => *n += 1,
                    None => tally.push((label, 1)),
                }
            }
        }
        let by_state: Vec<String> = tally.iter().map(|(w, n)| format!("{n} {w}")).collect();
        let said: Vec<String> = tasks.iter().take(HOLDS_NAMED).map(|r| held(r)).collect();
        let more = tasks.len().saturating_sub(HOLDS_NAMED);
        facts.push((
            Some(Facet::Pool),
            format!(
                "{} {} ({}): {}{}",
                tasks.len(),
                if tasks.len() == 1 { "task" } else { "tasks" },
                by_state.join(", "),
                said.join("; "),
                if more > 0 {
                    format!("; and {more} more")
                } else {
                    String::new()
                }
            ),
        ));
    }
    // 0.5.10 (run 8, case 130: "What are the latest messages in the
    // Team pool?" got a made-up message): whether its members wrote, who
    // wrote last and when. The words stay with `pool_messages`, read on
    // this computer's engine while Last messages is on.
    if let Ok(newest) = crate::features::messages::views::peek_in(storage, id, 1) {
        facts.push((
            Some(Facet::Pool),
            newest.first().map_or_else(
                || "no messages".to_owned(),
                |m| {
                    format!(
                        "newest message from {}, {} (its words aren't here)",
                        quoted(&crate::features::bot::guard::guard_name(&m.sender).cleaned),
                        age_words(world.now_ms, m.at_ms)
                    )
                },
            ),
        ));
    }
    // 0.5.11 (the gate, must 18: "the pool “blog · all sessions” has
    // multiple sessions, some finished", read from its name and its
    // project's line): how many sessions its card on Pools counts, as data.
    if let Some(members) = crate::features::pools::pools_on_screen(storage)
        .ok()
        .and_then(|all| all.into_iter().find(|p| p.pool.id == id))
        .map(|p| p.members)
    {
        facts.push((
            Some(Facet::Pool),
            match members {
                0 => "holds no sessions".to_owned(),
                1 => "holds 1 session".to_owned(),
                n => format!("holds {n} sessions"),
            },
        ));
    }
    let own = world.pools.iter().find(|p| p.id == id);
    if own.is_some_and(|p| p.made_by_app) {
        facts.push((None, "made by AI Juggler".to_owned()));
    }
    let mut rows: Vec<BotRowInfo> = own.cloned().into_iter().collect();
    rows.extend(tasks.into_iter().take(HOLDS_NAMED).cloned());
    Resolved {
        rows,
        holds: vec![Facet::Pool],
        ..named(
            Plain::Pool,
            name,
            ranked_line(format!("pool {}", quoted(name)), facts, scores),
        )
    }
}

fn named(plain: Plain, name: &str, line: String) -> Resolved {
    Resolved {
        plain,
        name: name.to_owned(),
        line,
        record: None,
        topic: None,
        rows: Vec::new(),
        holds: Vec::new(),
    }
}

/// The node with this key as one line, read now; `None` when what it
/// points at is gone (or is only structure, like a topic).
///
/// 0.5.7: an entity is found by [`entity_matches`], the one encoding's
/// read-back, so a key that holds a hashed id (a Claude Desktop app's
/// folder, with its space) resolves like any other.
#[must_use]
pub fn resolve(
    storage: &Storage,
    world: &World,
    key: &str,
    label: Option<&str>,
) -> Option<Resolved> {
    resolve_ranked(storage, world, key, label, &[])
}

/// [`resolve`], each line's facts in the order the question asks about
/// them (`scores`, [`crate::features::bot::features::facet_scores`]).
#[must_use]
pub fn resolve_ranked(
    storage: &Storage,
    world: &World,
    key: &str,
    label: Option<&str>,
    scores: FacetScores<'_>,
) -> Option<Resolved> {
    let row = super::pack::kind_of_key(key)?;
    let (_, id) = key.split_once(':')?;
    // Bot memory v2 (§10a, 0.5.10): an Event, Pattern, State, Note,
    // Commitment or Procedure node is said by its sort's sentence, read
    // from its stored values (the registry's templates); no module owns
    // it.
    if row.name_from.is_empty() && super::memories::memory_sort(row.name).is_some() {
        return memory_sort_line(storage, world, key);
    }
    let resolver = NAME_FROM
        .iter()
        .find(|(name, _)| !row.name_from.is_empty() && *name == row.name_from)?
        .1;
    resolver(&Ask {
        storage,
        world,
        kind: row.name,
        key,
        id,
        label,
        scores,
    })
}

/// A v2 memory node's line (Bot memory v2 §10a): its sentence with whose
/// it is and when ([`super::memories::line`]); `None` when it can't be
/// said whole, is closed, or holds words that aren't trusted.
fn memory_sort_line(storage: &Storage, world: &World, key: &str) -> Option<Resolved> {
    let row = storage.world().node(key).ok().flatten()?;
    if row.untrusted {
        return None;
    }
    let zone = crate::features::schedule::zone::local();
    let name_of = |k: &str| super::memories::name_of(storage, world, k);
    let said = super::memories::said(&row, &name_of, world.now_ms, &zone)?;
    let mut line = super::memories::line(&said, world.now_ms);
    // 0.5.10 (AJ-E3888, §11.5): a Pattern's line says its last week and
    // its last time first, so "when last" and "how often this week" are
    // answered from its dates.
    if said.sort == super::pack::Sort::Pattern {
        line = super::memories::recent_first(&line, &row.props, world.now_ms, &zone);
    }
    let plain = if said.source == super::memories::Source::User {
        Plain::Memory
    } else {
        Plain::Note
    };
    Some(Resolved {
        plain,
        name: said.sentence.clone(),
        line,
        record: None,
        topic: None,
        rows: Vec::new(),
        holds: Vec::new(),
    })
}

/// What a resolver is asked: the node, and what reads it.
struct Ask<'a> {
    storage: &'a Storage,
    world: &'a World,
    /// The node's kind (the registry's name).
    kind: &'a str,
    key: &'a str,
    /// The key after its prefix.
    id: &'a str,
    label: Option<&'a str>,
    scores: FacetScores<'a>,
}

/// A module's resolver: its node as one line, read now.
type Resolver = fn(&Ask<'_>) -> Option<Resolved>;

/// Bot memory v2 §4: the resolvers, keyed by the `name_from` the
/// registry's kinds name (one function per module that owns what they
/// point at). A kind with none (a topic, the user, a v2 memory until its
/// sentence resolver) is structure only, no line.
const NAME_FROM: &[(&str, Resolver)] = &[
    ("sessions", sessions),
    ("tasks", tasks),
    ("accounts", accounts),
    ("projects", projects),
    ("apps", apps),
    ("pools", pools),
    ("memories", memories),
    ("turns", turns),
    ("observed", observed_said),
    ("habits", observed_done),
    ("rules", rules),
    ("labels", labels),
];

/// The resolver names `NAME_FROM` holds (the registry's test checks
/// every kind's `name_from` is one).
#[must_use]
pub fn resolvers() -> Vec<&'static str> {
    NAME_FROM.iter().map(|(name, _)| *name).collect()
}

fn sessions(ask: &Ask<'_>) -> Option<Resolved> {
    find(&ask.world.sessions, ask.kind, ask.key)
        .map(|r| record(Plain::Session, r, ask.world.now_ms, ask.scores))
}

fn tasks(ask: &Ask<'_>) -> Option<Resolved> {
    find(&ask.world.tasks, ask.kind, ask.key)
        .map(|r| record(Plain::Task, r, ask.world.now_ms, ask.scores))
}

fn accounts(ask: &Ask<'_>) -> Option<Resolved> {
    find(&ask.world.accounts, ask.kind, ask.key)
        .map(|r| record(Plain::Account, r, ask.world.now_ms, ask.scores))
}

fn projects(ask: &Ask<'_>) -> Option<Resolved> {
    let world = ask.world;
    let id = world
        .projects
        .iter()
        .map(|p| p.id.as_str())
        .chain(
            world
                .sessions
                .iter()
                .filter_map(|r| r.project_id.as_deref()),
        )
        .chain(world.tasks.iter().filter_map(|r| r.project_id.as_deref()))
        .find(|p| entity_matches(ask.kind, p, ask.key))?;
    let name = world.project_name(id).or_else(|| {
        world
            .projects
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.name.clone())
    })?;
    Some(project_line(world, id, &name, ask.scores))
}

fn apps(ask: &Ask<'_>) -> Option<Resolved> {
    ask.world
        .sessions
        .iter()
        .find(|r| {
            r.app_id
                .as_deref()
                .is_some_and(|a| entity_matches(ask.kind, a, ask.key))
        })
        .and_then(|r| r.app_label.clone())
        .map(|name| named(Plain::App, &name, format!("App {}", quoted(&name))))
}

fn pools(ask: &Ask<'_>) -> Option<Resolved> {
    let world = ask.world;
    let id = world
        .pools
        .iter()
        .map(|p| p.id.as_str())
        .chain(world.tasks.iter().filter_map(|r| r.pool_id.as_deref()))
        .find(|p| entity_matches(ask.kind, p, ask.key))?;
    world
        .pool_name(id)
        .or_else(|| {
            world
                .pools
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.title.clone())
        })
        .map(|name| pool_line(ask.storage, world, id, &name, ask.scores))
}

fn memories(ask: &Ask<'_>) -> Option<Resolved> {
    memory_line(ask.storage, ask.world, ask.id)
}

fn turns(ask: &Ask<'_>) -> Option<Resolved> {
    let turn = ask.storage.chat().turn(ask.id).ok().flatten()?;
    // A forgotten turn, or one whose answer the user marked wrong
    // (AJ-E1548 #2: never sent back), is no line.
    let flagged = serde_json::from_str::<serde_json::Value>(&turn.entities)
        .ok()
        .and_then(|meta| meta.get("flagged").and_then(serde_json::Value::as_bool))
        .unwrap_or(false);
    if turn.redacted || flagged || turn.question.trim().is_empty() {
        return None;
    }
    Some(Resolved {
        plain: Plain::Earlier,
        name: quoted(&turn.question),
        line: format!(
            "earlier you asked {} ({})",
            quoted(&turn.question),
            age_words(ask.world.now_ms, turn.at_ms)
        ),
        record: None,
        topic: Some(turn.topic),
        rows: Vec::new(),
        holds: Vec::new(),
    })
}

/// A preference learned with an observed record: the record's words.
fn observed_said(ask: &Ask<'_>) -> Option<Resolved> {
    let record = observed(ask.storage, ask.id)?;
    observed_line(ask.storage, ask.world, &record, false)
}

/// A behaviour learned with an observed record: what the user did.
fn observed_done(ask: &Ask<'_>) -> Option<Resolved> {
    let record = observed(ask.storage, ask.id)?;
    observed_line(ask.storage, ask.world, &record, true)
}

/// A rule: learned with an observed record, else its own label.
fn rules(ask: &Ask<'_>) -> Option<Resolved> {
    match observed(ask.storage, ask.id) {
        Some(record) => observed_line(ask.storage, ask.world, &record, false),
        None => note(ask.label),
    }
}

/// A fact or question node's own label.
fn labels(ask: &Ask<'_>) -> Option<Resolved> {
    note(ask.label)
}

/// 0.5.9 (AJ-E3872): `line` with each of its records' `handles` after
/// that record's quoted name, its own first ("pool “Release” \[r1\]: 3
/// tasks …: “Tag the release” \[r4\] ready"); its own record, when the
/// line doesn't quote its name, before the line's why, else at its end.
#[must_use]
pub fn cite(line: &str, rows: &[BotRowInfo], handles: &[String]) -> String {
    let mut out = line.to_owned();
    let mut from = 0usize;
    for (at_row, (row, handle)) in rows.iter().zip(handles).enumerate() {
        let name = quoted(&row.title);
        let tag = format!(" [{handle}]");
        if let Some(at) = out.get(from..).and_then(|rest| rest.find(&name)) {
            let end = from + at + name.len();
            out.insert_str(end, &tag);
            from = end + tag.len();
        } else if at_row == 0 {
            let at = out.find(" (why: ").unwrap_or(out.len());
            out.insert_str(at, &tag);
        }
    }
    out
}

/// A module's records as Bot rows.
type RowsOf = fn(&World) -> &[BotRowInfo];

/// The records a module lists as Bot rows, keyed by the registry's
/// `name_from` (the kinds Bot cites with a handle).
const ROWS: &[(&str, RowsOf)] = &[
    ("sessions", |w| &w.sessions),
    ("tasks", |w| &w.tasks),
    ("accounts", |w| &w.accounts),
    ("pools", |w| &w.pools),
];

/// The record a node key names, when it is one Bot cites with a handle (a
/// session, task, Account or pool).
#[must_use]
pub fn row_of<'a>(world: &'a World, key: &str) -> Option<&'a BotRowInfo> {
    let row = super::pack::kind_of_key(key)?;
    let rows = ROWS.iter().find(|(name, _)| *name == row.name_from)?.1;
    find(rows(world), row.name, key)
}

/// 0.5.10: a row by its own id, or, for a kind whose folders are aliases
/// (an Account, the registry's `alias_keys`), by one of its folders: an
/// outcome lands on `account:<folder>` (a session's account id is its
/// folder), and the maintainer's memory screen read "A account" for
/// every one of them.
fn find<'a>(rows: &'a [BotRowInfo], kind: &str, key: &str) -> Option<&'a BotRowInfo> {
    let by_folder = super::pack::entity(kind).is_some_and(|k| k.alias_keys.contains(&FOLDER_ALIAS));
    rows.iter()
        .find(|r| entity_matches(kind, &r.id, key))
        .or_else(|| {
            rows.iter()
                .find(|r| by_folder && r.folders.iter().any(|f| entity_matches(kind, f, key)))
        })
}

/// The alias key a row's folders are (an Account's, §5).
const FOLDER_ALIAS: &str = "folder";

/// A fact, rule or question node's own label as a note.
fn note(label: Option<&str>) -> Option<Resolved> {
    label
        .filter(|l| !l.trim().is_empty())
        .map(|l| named(Plain::Note, l, format!("note {}", quoted(l))))
}

/// 0.5.7: what was learned with an observed record (ADR-0042 §7.2): its
/// preference or rule says the record's words, its behaviour what the
/// user did, both read now; flagged as observed (`record`), so an engine
/// off the Mac, or learning switched off, never gets them.
fn observed_line(
    storage: &Storage,
    world: &World,
    record: &juggler_core::storage::memory::Record,
    done: bool,
) -> Option<Resolved> {
    let mut line = memory_line(storage, world, &record.subject_id)?;
    if done {
        let why = record
            .payload
            .get("why")
            .and_then(serde_json::Value::as_str)?;
        line.line = format!(
            "what you do: {} ({})",
            neutral(why),
            age_words(world.now_ms, record.as_of_ms)
        );
    }
    Some(line)
}

/// The current `observed` record of subject id `subject_id`, if any.
fn observed(storage: &Storage, subject_id: &str) -> Option<juggler_core::storage::memory::Record> {
    storage
        .memory()
        .current_by_subject(subject_id)
        .ok()
        .flatten()
        .filter(|r| r.kind == Kind::Observed && !r.untrusted)
}

fn memory_line(storage: &Storage, world: &World, subject_id: &str) -> Option<Resolved> {
    let now_ms = world.now_ms;
    let record = storage
        .memory()
        .current_by_subject(subject_id)
        .ok()
        .flatten()?;
    if record.untrusted {
        return None;
    }
    let age = age_words(now_ms, record.as_of_ms);
    let about = record
        .payload
        .get("about")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    let line = match record.kind {
        Kind::Preference if record.subject_key.starts_with("alias:") => format!(
            "you call {} {} (you said, {age})",
            quoted(about.as_deref().unwrap_or("it")),
            quoted(&record.text)
        ),
        Kind::Preference => format!(
            "what matters most to you: {} (you said, {age})",
            quoted(&record.text)
        ),
        // AJ-E3888: the setup walk's note is Bot's own words to the user
        // ("I offered to set AI Juggler up with you."), never the user's.
        Kind::Note if record.subject_key.starts_with("setup:") => {
            format!(
                "Bot's note on setting AI Juggler up: {} ({age})",
                quoted(&record.text)
            )
        }
        Kind::Note => format!("you said: {} ({age})", quoted(&record.text)),
        Kind::Asked => format!("you asked {} ({age})", quoted(&record.text)),
        Kind::StandingRequest => format!("you asked to be told: {} ({age})", quoted(&record.text)),
        // 0.5.6 (the coordinator's proof): what Bot noticed from what the
        // user does, its project by name (the record keeps ids only). Only
        // an on-device engine is given it (`assemble`, §7.5).
        Kind::Observed => {
            let derived: crate::features::learning::derive::Derived =
                serde_json::from_value(record.payload.clone()).ok()?;
            let name = (derived.subject_kind == "project")
                .then(|| {
                    world.project_name(&derived.subject_id).or_else(|| {
                        world
                            .projects
                            .iter()
                            .find(|p| p.id == derived.subject_id)
                            .map(|p| p.name.clone())
                    })
                })
                .flatten()
                .unwrap_or_else(|| derived.subject_id.clone());
            format!(
                "noticed from what you do: {} ({age})",
                quoted(&crate::features::learning::derive::label(&derived, &name))
            )
        }
        _ => return None,
    };
    Some(Resolved {
        plain: Plain::Memory,
        name: quoted(&record.text),
        line,
        record: Some((record.kind, record.subject_key.clone())),
        topic: None,
        rows: Vec::new(),
        holds: Vec::new(),
    })
}
