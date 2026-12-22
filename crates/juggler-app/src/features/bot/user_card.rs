//! 0.5.9 (AJ-E3873, the north star §1 and §2): **the user's card**, a
//! core section at the top of every model call's context, beside where
//! they are. What Bot knows about the person it talks to: the name they
//! gave, what they told Bot to keep, the Accounts they use and the
//! projects they are working on. Read by code, never a model's words.
//!
//! The maintainer's complaint (0.5.8): "What do you know about me?" was
//! answered "I don't have a memory of you…" while Bot held 13 Accounts and
//! their projects, and "My name is …" was answered with a count of
//! sessions. The card is always there, so neither can happen again.
//!
//! Bot v3 §3.1 (the `<user>` block, about 250 tokens, always there and
//! never stripped, only shortened): one fact a line, as data. What the
//! user told Bot is quoted and marked as theirs (2026-12-18: "how are
//! things" opened with "I'm away next Friday, my dog is called Biscuit",
//! the user's own words said as Bot's), what Bot noticed is named with
//! its counts and dates and how sure Bot is, then the Accounts by name
//! (each with its tool), this week's projects and the last notable
//! events. The user's own acts are said to "you" under a lead that names
//! them theirs (the control run: "The user acted on …" came back as "they
//! acted on …").
//!
//! 0.5.11 (the control run on Bot's memory rows 1–3 and 42): **one
//! voice**, the user "you" and Bot "Bot" on every line (the request said
//! "The user told Bot" here and "You told Bot" in the context); no "in
//! their own words"; an event its Pattern already counts isn't said again
//! (`noticed`); and when Bot's memory topic is in the context, what was
//! told and noticed is said there only, every item once
//! ([`without_memory`]).

use super::keyed::Keyed;
use super::world::World;

/// The heading the card is given under (Bot v3 §3.1's `<user>` block).
pub const HEADING: &str = "<user>";
/// The line that closes it.
pub const CLOSING: &str = "</user>";
// Every line a plain sentence, never `key=value` or a "Label: value"
// line (the gate on slices 2-4: Apple's model copied such lines into
// answers as they stood, and turned a subject-less "acted on …" into "I
// acted on …"); the user's own acts said to "you" ("You acted on …"),
// as Bot speaks to them, under [`ACTS_LEAD`].
/// A told thing's line starts with this (the quote follows).
pub const TOLD_LEAD: &str = "- You told Bot: ";
/// A thing Bot noticed starts with this.
pub const NOTICED_LEAD: &str = "- Bot noticed from what happened that ";
/// A thing Bot noticed of the user's own acts starts with this, the act
/// said to "you" ("You acted on project “web” 18 times …").
pub const ACTS_LEAD: &str = "- Your own acts, as Bot noticed them: ";
/// The name's line starts with this.
pub const NAME_LEAD: &str = "- You told Bot your name is ";
/// The reply language's line starts with this.
pub const LANG_LEAD: &str = "- You asked for answers and reports in ";
/// The Accounts' line starts with this.
const ACCOUNTS_LEAD: &str = "- You have ";
/// 0.5.11: the most used Accounts' line starts with this.
const USED_LEAD: &str = "- The accounts you used most this week: ";
/// This week's projects' line starts with this.
const PROJECTS_LEAD: &str = "- The projects you worked in most this week: ";
/// A notable event's line started with this before 0.5.11 (the card no
/// longer says the latest events; a stored card is read with it).
const HAPPENED_LEAD: &str = "- Lately, ";
/// 0.5.11: the sessions running now start with this.
const RUNNING_LEAD: &str = "- Running now: ";
/// 0.5.11: what waits for the user starts with this.
const WAITING_LEAD: &str = "- Waiting on you: ";
/// 0.5.11: a habit of the user's in the feed starts with this.
pub const FEED_LEAD: &str = "- Your own acts in the feed, as Bot noticed them: ";
/// 0.5.11 (the reviewers' q1 to q5: "you mentioned …" over an empty
/// memory): the line said when the user has told Bot nothing.
pub const NOTHING_TOLD: &str = "- You haven't told Bot anything to keep yet; saying \u{201c}remember \u{2026}\u{201d} keeps something.";

/// The most told things the card quotes (the newest first).
pub const TOLD_MAX: usize = 3;
/// The most things Bot noticed the card names (the most counted first).
pub const NOTICED_MAX: usize = 5;
/// 0.5.11: the most habits in the feed the card names (strong ones only,
/// [`FEED_STRONG`]).
pub const FEED_MAX: usize = 2;
/// 0.5.11: a habit in the feed is strong from this many acts.
const FEED_STRONG: i64 = 5;
/// 0.5.11: the most sessions the running and waiting lines name.
const SESSIONS_NAMED: usize = 3;
/// 0.5.11: the most used Accounts the card names.
const USED_MAX: usize = 3;
/// The most characters of one told thing.
const TOLD_CHARS: usize = 90;
/// The most projects the card names.
const PROJECTS_MAX: usize = 3;
/// What "working on" means: a session in the project within a week.
const ACTIVE_MS: i64 = 7 * 24 * 60 * 60_000;

/// What the user told Bot, for the card: their name, their language, and
/// the newest
/// other things kept (in Bot's words to them, "You like short answers").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Told {
    /// The name they asked to be called.
    pub name: Option<String>,
    /// 0.5.9: the language they asked Bot to answer and report in, a
    /// BCP-47 tag (its one key, `lang:user`).
    pub lang: Option<String>,
    /// The newest other things kept, newest first, each with when it
    /// was said (epoch ms).
    pub facts: Vec<(String, i64)>,
    /// 0.5.11 (item 7): each fact's node key, in `facts`' order (Bot's
    /// last resort links it).
    pub keys: Vec<String>,
}

/// What Bot noticed, for the card: the strongest Patterns and what it
/// learned from what the user does, each a sentence with its counts and
/// dates, the feed's habits apart; each carries its node's key (0.5.11,
/// item 7: the last resort links it).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Noticed {
    /// The most counted first: the user's habits and their Accounts'
    /// limits, the feed's left out.
    pub items: Vec<Keyed>,
    /// 0.5.11: the user's strong habits in the feed, the most counted
    /// first (said last on the card).
    pub feed: Vec<Keyed>,
}

/// The most memories about the user read for the card.
const ABOUT_READ: usize = 20;

/// The most things told read at once (the store is read, never loaded
/// whole; far more than anyone tells Bot).
pub const TOLD_READ: u32 = 200;

/// Every thing the user told Bot to keep (notes and preferences, their
/// name and language among them), newest first, the setup walk's own
/// record left out: the one read the card and Bot's memory topic both
/// say told items from. At most `most`.
#[must_use]
pub fn told_records(
    storage: &juggler_core::storage::Storage,
    most: u32,
) -> Vec<juggler_core::storage::memory::Record> {
    use juggler_core::storage::memory::Kind;
    let store = storage.memory();
    let mut records: Vec<juggler_core::storage::memory::Record> = [Kind::Note, Kind::Preference]
        .into_iter()
        .flat_map(|kind| store.current_of_kind(kind, None, most).unwrap_or_default())
        .filter(|record| record.subject_key != super::setup::KEY)
        .collect();
    records.sort_by_key(|record| std::cmp::Reverse(record.created_ms));
    records.truncate(usize::try_from(most).unwrap_or(usize::MAX));
    records
}

/// 0.5.10 (Bot memory v2 §10a): what the user told Bot, for the card:
/// their name and language from the States on their own node (functional
/// predicates: the current one), the record as it was kept before 0.5.10
/// when no State says it yet; the newest `facts_max` other things they
/// told Bot to keep.
#[must_use]
pub fn told(storage: &juggler_core::storage::Storage, facts_max: usize) -> Told {
    use super::memory::{LANG_KEY, LANGUAGE_IS, NAME_IS, NAME_KEY, lang_of_state};
    use crate::features::ai::world::{link::USER_KEY, memories, pack::Sort};
    let mut out = Told::default();
    if storage.world().installed() {
        let state_kind = Sort::State.node_kind().unwrap_or_default();
        for row in memories::about(&storage.world(), USER_KEY, ABOUT_READ)
            .into_iter()
            .filter(|row| row.kind == state_kind && row.authority == gyrus::Authority::User)
        {
            let predicate = row
                .props
                .get("predicate")
                .and_then(serde_json::Value::as_str);
            let Some(value) = row.props.get("object").and_then(serde_json::Value::as_str) else {
                continue;
            };
            if predicate == Some(NAME_IS) && out.name.is_none() {
                out.name = Some(value.to_owned());
            } else if predicate == Some(LANGUAGE_IS) && out.lang.is_none() {
                out.lang = lang_of_state(value);
            }
        }
    }
    let records = told_records(storage, TOLD_READ);
    let prefs = crate::features::reports::prefs::read(storage).unwrap_or_default();
    let value = |record: &juggler_core::storage::memory::Record| {
        record
            .payload
            .get("value")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    };
    for record in &records {
        if record.subject_key == NAME_KEY {
            out.name = out.name.take().or_else(|| value(record));
        } else if record.subject_key == LANG_KEY {
            out.lang = out.lang.take().or_else(|| value(record));
        } else if out.facts.len() < facts_max {
            out.facts
                .push((super::about::told_said(record, &prefs), record.as_of_ms));
            out.keys
                .push(juggler_core::storage::memory::world::memory_key(
                    &record.subject_id,
                ));
        }
    }
    out
}

/// One quoted name, neutral (as every listing says a record's name).
fn quoted(name: &str) -> String {
    format!("\u{201c}{}\u{201d}", super::written::neutral(name))
}

/// The most Accounts the card names; past it, "and N more".
const ACCOUNTS_NAMED: usize = 8;

/// "“Work Max” (Claude), “Personal Max” (Claude) and “Plus” (Codex)":
/// the Accounts by their own names, each with its tool's word
/// in brackets, the first [`ACCOUNTS_NAMED`], then how many more.
/// 0.5.11 (the gate, must 54 on every fixture: "You have 3 accounts: 2
/// claude-code and 1 codex" when the card said the Accounts only by
/// their tool ids, read back as their names): the name is the name, and
/// the tool is marked as the tool. Question-independent data, on every
/// call. A hidden name is counted with the rest, never said.
fn by_name(world: &World) -> Option<String> {
    if world.accounts.is_empty() {
        return None;
    }
    let mut said: Vec<String> = world
        .accounts
        .iter()
        .filter(|account| !account.name_hidden && !account.title.trim().is_empty())
        .take(ACCOUNTS_NAMED)
        .map(|account| {
            let tool = account
                .provider
                .as_deref()
                .and_then(super::ready::tool_word)
                .map(|tool| format!(" ({tool})"))
                .unwrap_or_default();
            format!("{}{tool}", quoted(&account.title))
        })
        .collect();
    let more = world.accounts.len() - said.len();
    if more > 0 {
        said.push(if said.is_empty() {
            format!("{more} not named here")
        } else {
            format!("{more} more")
        });
    }
    Some(super::cost::joined(&said))
}

/// 0.5.11 (the maintainer's "What do you know about me ?" on an install
/// with 12 Accounts: the card named 8 and said "and 4 more", so which
/// tools the user has was never whole): the Accounts by tool, the most
/// first, each tool's word with its count ("6 Claude, 3 Codex and 1
/// Grok"), from the kind's own data (each Account's provider). `None`
/// when every Account is named (each name says its tool).
fn by_tool(world: &World) -> Option<String> {
    let mut tools: Vec<(String, usize)> = Vec::new();
    for account in &world.accounts {
        let Some(tool) = account
            .provider
            .as_deref()
            .and_then(super::ready::tool_word)
        else {
            continue;
        };
        match tools.iter_mut().find(|(t, _)| *t == tool) {
            Some((_, n)) => *n += 1,
            None => tools.push((tool, 1)),
        }
    }
    if tools.is_empty() {
        return None;
    }
    tools.sort_by_key(|a| std::cmp::Reverse(a.1));
    let said: Vec<String> = tools.iter().map(|(t, n)| format!("{n} {t}")).collect();
    Some(super::cost::joined(&said))
}

/// One project worked in this week: its name, its sessions in the week
/// and its node's key (none without its id).
type Active = (String, usize, Option<String>);

/// The projects with a session in the last week, the first
/// [`PROJECTS_MAX`] by most sessions, and how many there are in all.
fn active(world: &World) -> (Vec<Active>, usize) {
    use crate::features::ai::world::pack;
    let kind = pack::entity_of_row(super::dto::BotRowKind::Project.wire());
    let mut seen: Vec<(Active, i64)> = Vec::new();
    for session in &world.sessions {
        let (Some(project), Some(at)) = (session.project.as_ref(), session.at_ms) else {
            continue;
        };
        if world.now_ms.saturating_sub(at) > ACTIVE_MS || project.trim().is_empty() {
            continue;
        }
        if let Some(((_, n, _), newest)) = seen.iter_mut().find(|((p, _, _), _)| p == project) {
            *n += 1;
            *newest = (*newest).max(at);
        } else {
            let key = kind
                .zip(session.project_id.as_deref())
                .and_then(|(kind, id)| pack::entity_key(kind.name, id));
            seen.push(((project.clone(), 1, key), at));
        }
    }
    seen.sort_by(|a, b| b.0.1.cmp(&a.0.1).then(b.1.cmp(&a.1)));
    let all = seen.len();
    (
        seen.into_iter()
            .take(PROJECTS_MAX)
            .map(|(project, _)| project)
            .collect(),
        all,
    )
}

/// A told thing cut to the card's length at a word, its quotation mark
/// closed.
fn short(fact: &str) -> String {
    let fact = fact.trim().trim_end_matches('.');
    if fact.chars().count() <= TOLD_CHARS {
        return fact.to_owned();
    }
    let cut: String = fact.chars().take(TOLD_CHARS).collect();
    let at = cut.rfind(' ').unwrap_or(cut.len());
    let mut out = format!("{}\u{2026}", cut[..at].trim_end());
    if out.matches('\u{201c}').count() > out.matches('\u{201d}').count() {
        out.push('\u{201d}');
    }
    out
}

/// A noticed thing's line with how sure Bot is of it, in a plain word
/// ([`crate::features::ai::world::memories::sure_words`]), inside its
/// closing parenthesis when it has one.
fn with_sure(line: &str, confidence: f32) -> String {
    let sure = crate::features::ai::world::memories::sure_words(confidence);
    match line.strip_suffix(')') {
        Some(open) => format!("{open}, Bot is {sure})"),
        None => format!("{line} (Bot is {sure})"),
    }
}

/// One thing Bot learned from what the user does (an `observed` record),
/// in its words, why (its counts, in plain numbers), how long ago and how
/// sure Bot is: "“You skip usage posts”, because you dismissed 6 in the
/// last 2 weeks (3 days ago, Bot is fairly sure)". The card and Bot's
/// memory topic both say it so.
#[must_use]
pub fn learned_line(record: &juggler_core::storage::memory::Record, now_ms: i64) -> String {
    let mut line = format!("\u{201c}{}\u{201d}", super::written::neutral(&record.text));
    if let Some(why) = record
        .payload
        .get("why")
        .and_then(serde_json::Value::as_str)
        .map(|why| why.trim().trim_end_matches('.'))
        .filter(|why| !why.is_empty())
    {
        let why = why
            .strip_prefix("You ")
            .map_or_else(|| why.to_owned(), |rest| format!("you {rest}"));
        line = format!("{line}, because {}", super::written::neutral(&why));
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a confidence of 0..=1: f32 holds it"
    )]
    let confidence = record
        .payload
        .get("confidence")
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(0.0) as f32;
    with_sure(
        &format!(
            "{line} ({})",
            crate::features::ai::world::resolve::age_words(now_ms, record.as_of_ms)
        ),
        confidence,
    )
}

/// 0.5.11: whether an observed thing (`observed:<kind>:…`, the learning
/// record's subject and its Patterns' `about`) is a group of feed posts:
/// its kind as the observation kept it.
fn in_feed(about: &str) -> bool {
    about.split(':').nth(1) == Some("group")
}

/// What Bot noticed (Bot memory v2 §9): the things learned from what the
/// user does (`on_device` only), then the strongest Patterns, each said
/// with how often and since when and how sure Bot is; the latest Events.
/// Counted and named by code. What the user told (a memory of their own
/// authority) is never said as noticed.
#[must_use]
pub fn noticed(
    storage: &juggler_core::storage::Storage,
    world: &World,
    on_device: bool,
) -> Noticed {
    use crate::features::ai::world::{memories, pack::Sort, pattern};
    use juggler_core::storage::memory::Kind;
    /// The Patterns read to pick the strongest from.
    const PATTERNS_READ: usize = 30;
    /// The things learned from what the user does read.
    const OBSERVED_READ: u32 = 3;
    let mut out = Noticed::default();
    let now = world.now_ms;
    // What Bot learned from what the user does goes to an engine on this
    // computer only (ADR-0042 §7.5).
    let mut learned: Vec<(Keyed, bool)> = Vec::new();
    if on_device
        && crate::features::learning::enabled(storage)
        && let Ok(records) = storage
            .memory()
            .current_of_kind(Kind::Observed, None, OBSERVED_READ)
    {
        learned.extend(records.iter().map(|r| {
            let key = juggler_core::storage::memory::world::memory_key(&r.subject_id);
            (
                Keyed::new(learned_line(r, now), vec![key]),
                in_feed(&r.subject_key),
            )
        }));
    }
    // 0.5.11 (the reviewers): the most counted Patterns first, then
    // what was learned; the feed's habits apart, said last.
    let reader = storage.world();
    if !reader.installed() {
        for (line, feed) in learned {
            if feed {
                out.feed.push(line);
            } else {
                out.items.push(line);
            }
        }
        return out;
    }
    let zone = crate::features::schedule::zone::local();
    let name_of = |key: &str| memories::name_of(storage, world, key);
    // 0.5.11 (the reviewers: each habit with its true span): a Pattern's
    // line says its last week and last time with its span, as Bot's
    // memory says it (`memories::recent_first`).
    let said = |row: &gyrus::NodeRow| {
        memories::said(row, &name_of, now, &zone)
            .filter(|said| said.source != memories::Source::User)
            .map(|said| memories::recent_first(&memories::line(&said, now), &row.props, now, &zone))
    };
    if let Some(kind) = Sort::Pattern.node_kind() {
        let mut rows = reader
            .between(kind, (0, now), PATTERNS_READ)
            .unwrap_or_default();
        let count = |row: &gyrus::NodeRow| {
            row.props
                .get("count")
                .and_then(serde_json::Value::as_i64)
                .unwrap_or(0)
        };
        rows.sort_by(|a, b| {
            count(b)
                .cmp(&count(a))
                .then_with(|| pattern::by_strength(b, a, now))
        });
        for row in &rows {
            let feed = row
                .props
                .pointer("/same/about")
                .and_then(serde_json::Value::as_str)
                .is_some_and(in_feed);
            let (list, most) = if feed {
                (&mut out.feed, FEED_MAX)
            } else {
                (&mut out.items, NOTICED_MAX)
            };
            if list.len() >= most || (feed && count(row) < FEED_STRONG) {
                continue;
            }
            if let Some(line) = said(row) {
                list.push(Keyed::new(
                    with_sure(&line, row.confidence),
                    vec![row.key.clone()],
                ));
            }
        }
    }
    for (line, feed) in learned {
        if feed {
            if out.feed.len() < FEED_MAX {
                out.feed.push(line);
            }
        } else if out.items.len() < NOTICED_MAX {
            out.items.push(line);
        }
    }
    out
}

/// The sessions running now and what waits for the user (0.5.11, the
/// reviewers: the card's first facts after who the user is): each line
/// the sessions' count in that state, then the first
/// [`SESSIONS_NAMED`] by name with their project.
fn current(world: &World) -> Vec<String> {
    use super::dto::BotState;
    let named = |rows: &[&super::dto::BotRowInfo], with_state: bool| {
        let mut said: Vec<String> = rows
            .iter()
            .take(SESSIONS_NAMED)
            .map(|row| {
                let name = row.title.split(" \u{b7} ").next().unwrap_or(&row.title);
                let project = row
                    .project
                    .as_deref()
                    .filter(|p| !p.trim().is_empty())
                    .map(|p| format!(" in project {}", quoted(p)))
                    .unwrap_or_default();
                let state = row
                    .need
                    .filter(|_| with_state)
                    .map(|need| format!(" ({})", needs_words(need)))
                    .unwrap_or_default();
                format!("{}{project}{state}", quoted(name))
            })
            .collect();
        if rows.len() > said.len() {
            said.push(format!("{} more", rows.len() - said.len()));
        }
        super::cost::joined(&said)
    };
    let of = |states: &[BotState]| -> Vec<&super::dto::BotRowInfo> {
        world
            .sessions
            .iter()
            .filter(|r| !r.gone && r.state.is_some_and(|s| states.contains(&s)))
            .collect()
    };
    let mut out = Vec::new();
    let running = of(&[BotState::Working, BotState::Background]);
    if !running.is_empty() {
        let n = running.len();
        out.push(format!(
            "{RUNNING_LEAD}{n} {}: {}.",
            if n == 1 { "session" } else { "sessions" },
            named(&running, false)
        ));
    }
    // The reviewer on a33fdc8fd: what waits is Home's Needs you, by its
    // one rule (the row's `need`, `notifications::needs::session_kind`),
    // never every session whose state once asked or failed.
    let waiting: Vec<&super::dto::BotRowInfo> = world
        .sessions
        .iter()
        .filter(|r| !r.gone && r.need.is_some())
        .collect();
    if !waiting.is_empty() {
        let n = waiting.len();
        out.push(format!(
            "{WAITING_LEAD}{n} {}: {}.",
            if n == 1 { "session" } else { "sessions" },
            named(&waiting, true)
        ));
    }
    out
}

/// What a session needs of the user, by Home's Needs you's kind
/// (`notifications::needs::session_kind`), said to them (one voice:
/// never "the user").
fn needs_words(need: &str) -> &'static str {
    match need {
        "asks" => "asks you",
        "stuck" => "may be stuck",
        "limit" => "reached its limit",
        "resume" => "waits to be resumed",
        "failed" => "failed",
        _ => "needs you",
    }
}

/// 0.5.11 (the reviewers): the Accounts the user used most this week, by
/// their sessions in the week, each with its tool and count.
fn used_most(world: &World) -> Option<String> {
    let mut used: Vec<(&super::dto::BotRowInfo, usize)> = world
        .accounts
        .iter()
        .filter(|a| !a.name_hidden && !a.title.trim().is_empty())
        .map(|account| {
            // By the folder the session signs in with, one of the
            // Account's own (two Accounts may share a name).
            let n = world
                .sessions
                .iter()
                .filter(|s| {
                    s.folders.iter().any(|f| account.folders.contains(f))
                        && s.at_ms
                            .is_some_and(|at| world.now_ms.saturating_sub(at) <= ACTIVE_MS)
                })
                .count();
            (account, n)
        })
        .filter(|(_, n)| *n > 0)
        .collect();
    used.sort_by_key(|a| std::cmp::Reverse(a.1));
    let said: Vec<String> = used
        .iter()
        .take(USED_MAX)
        .map(|(account, n)| {
            let tool = account
                .provider
                .as_deref()
                .and_then(super::ready::tool_word)
                .map(|tool| format!("{tool}, "))
                .unwrap_or_default();
            format!(
                "{} ({tool}{n} {})",
                quoted(&account.title),
                if *n == 1 { "session" } else { "sessions" }
            )
        })
        .collect();
    (!said.is_empty()).then(|| super::cost::joined(&said))
}

/// The card's lines (Bot v3 §3.1's `<user>` block; 0.5.11, the
/// reviewers' order), each built from the records' fields, never written
/// as an answer: the name and language; what was told, first when there
/// is any; the sessions running now and what waits for the user; the
/// projects worked in most, each called a project; the Accounts by tool
/// and the most used; the strongest habits and limits, the most counted
/// first, each with its true span; one short line when nothing was told,
/// with how to tell Bot; the strong habits in the feed last. One fact a
/// line, never joined by "; "; never empty while there is anything to
/// say.
#[must_use]
pub fn block(told: &Told, noticed: &Noticed, world: &World) -> Vec<String> {
    super::keyed::texts(&block_keyed(told, noticed, world))
}

/// [`block`]'s lines, each with the nodes it names (0.5.11, item 7): a
/// habit's line its Pattern's or learned record's key, the projects' line
/// each project's, in its order; the rest none yet.
#[must_use]
pub fn block_keyed(told: &Told, noticed: &Noticed, world: &World) -> Vec<Keyed> {
    let mut out: Vec<Keyed> = Vec::new();
    if let Some(name) = told.name.as_deref().filter(|n| !n.trim().is_empty()) {
        out.push(format!("{NAME_LEAD}{}.", name.trim()).into());
    }
    if let Some(tag) = told.lang.as_deref().filter(|t| !t.trim().is_empty()) {
        out.push(format!("{LANG_LEAD}{}.", super::memory::lang_name(tag.trim())).into());
    }
    for (n, (fact, at)) in told.facts.iter().take(TOLD_MAX).enumerate() {
        out.push(Keyed::new(
            format!(
                "{TOLD_LEAD}{} ({}).",
                short(fact),
                crate::features::ai::world::resolve::age_words(world.now_ms, *at)
            ),
            told.keys.get(n).cloned().into_iter().collect(),
        ));
    }
    out.extend(current(world).into_iter().map(Keyed::from));
    let (projects, all) = active(world);
    if !projects.is_empty() {
        let said: Vec<String> = projects
            .iter()
            .map(|(p, n, _)| {
                format!(
                    "project {} ({n} {})",
                    quoted(p),
                    if *n == 1 { "session" } else { "sessions" }
                )
            })
            .collect();
        let of_all = if all > projects.len() {
            format!(", of {all} projects")
        } else {
            String::new()
        };
        out.push(Keyed::new(
            format!("{PROJECTS_LEAD}{}{of_all}.", super::cost::joined(&said)),
            projects
                .iter()
                .filter_map(|(_, _, key)| key.clone())
                .collect(),
        ));
    }
    if !world.accounts.is_empty() {
        let n = world.accounts.len();
        let accounts = if n == 1 { "account" } else { "accounts" };
        let tools = by_tool(world);
        let line = match (by_name(world).filter(|_| n <= ACCOUNTS_NAMED), tools) {
            (Some(names), Some(tools)) => format!("{n} {accounts} ({tools}): {names}"),
            (Some(names), None) => format!("{n} {accounts}: {names}"),
            (None, Some(tools)) => format!("{n} {accounts}: {tools}"),
            (None, None) => format!("{n} {accounts}"),
        };
        out.push(format!("{ACCOUNTS_LEAD}{line}.").into());
        if let Some(used) = used_most(world) {
            out.push(format!("{USED_LEAD}{used}.").into());
        }
    }
    for item in noticed.items.iter().take(NOTICED_MAX) {
        out.push(Keyed::new(
            noticed_said(&item.text, NOTICED_LEAD),
            item.nodes.clone(),
        ));
    }
    if !out.is_empty() && told.facts.is_empty() && told.name.is_none() && told.lang.is_none() {
        out.push(NOTHING_TOLD.into());
    }
    for habit in noticed.feed.iter().take(FEED_MAX) {
        let text = habit.text.trim().trim_end_matches('.');
        out.push(Keyed::new(
            format!("{FEED_LEAD}{text}."),
            habit.nodes.clone(),
        ));
    }
    out
}

/// Whether a memory's sentence is the user's own act: its subject is the
/// user, said "You" (the user node's word: "You acted on …").
#[must_use]
pub fn own_act(sentence: &str) -> bool {
    sentence.trim_start().starts_with("You ")
}

/// A noticed thing's card line: the user's own act said to "you" under
/// [`ACTS_LEAD`] ("- Your own acts, as Bot noticed them: You acted on
/// …."), anything else under `lead` as a clause ("- Bot noticed from
/// what happened that account “Work” hit …."). Never "The user acted"
/// (the control run: Apple's model said it back as "they acted"), never
/// a bare "acted on" (said back as "I acted on").
fn noticed_said(sentence: &str, lead: &str) -> String {
    let sentence = sentence.trim().trim_end_matches('.');
    if own_act(sentence) {
        format!("{ACTS_LEAD}{sentence}.")
    } else {
        format!("{lead}{}.", clause(sentence))
    }
}

/// A memory's sentence as a clause after a lead, no stop at its end: a
/// capital lowered unless the next letter is one too ("Account “Work” hit
/// …" as "account “Work” hit …").
pub(crate) fn clause(sentence: &str) -> String {
    let sentence = sentence.trim().trim_end_matches('.').to_owned();
    let mut chars = sentence.chars();
    match (chars.next(), chars.clone().next()) {
        (Some(first), Some(second)) if first.is_uppercase() && !second.is_uppercase() => {
            first.to_lowercase().chain(chars).collect()
        }
        _ => sentence,
    }
}

/// The line that stands for what was told and noticed when Bot's memory
/// topic is in the context ([`without_memory`]).
pub const IN_CONTEXT: &str =
    "- What else you told Bot, and what Bot noticed, is listed under Bot's memory in <context>.";

/// 0.5.11 (the control run on Bot's memory rows: the card quoted the
/// newest three told items and three things noticed, the memory topic all
/// of them again, and Apple's model answered "What's in your memory?"
/// from the card's three alone): with Bot's memory topic in the context,
/// the card keeps who the user is (the name, the language, the setup
/// walk's line, the Accounts, this week's projects) and one line saying
/// where the rest is; what was told and noticed is said there only, every
/// item once.
#[must_use]
pub fn without_memory(card: &[Keyed]) -> Vec<Keyed> {
    let memory = [
        TOLD_LEAD,
        NOTICED_LEAD,
        ACTS_LEAD,
        HAPPENED_LEAD,
        FEED_LEAD,
        NOTHING_TOLD,
    ];
    let mut out: Vec<Keyed> = Vec::new();
    let mut said = false;
    for line in card {
        if memory.iter().any(|lead| line.text.starts_with(lead)) {
            if !said {
                out.push(IN_CONTEXT.into());
                said = true;
            }
            continue;
        }
        out.push(line.clone());
    }
    if !said {
        out.push(IN_CONTEXT.into());
    }
    out
}

/// [`block`] with nothing noticed (a test's card, or Bot's memory off).
#[must_use]
pub fn lines(told: &Told, world: &World) -> Vec<String> {
    block(told, &Noticed::default(), world)
}

/// The card's lines within `share` tokens with its heading and closing
/// line: never stripped, only shortened, from the bottom (0.5.11, the
/// reviewers: the card's order is its order of need), never the name,
/// the language or a line the card didn't write (the setup walk's).
#[must_use]
pub fn fitted(card: &[String], share: u32) -> Vec<String> {
    use crate::features::ai::run::estimate;
    let tokens =
        |lines: &[String]| estimate(&format!("{HEADING}\n{}\n{CLOSING}", lines.join("\n")));
    let leads = [
        TOLD_LEAD,
        RUNNING_LEAD,
        WAITING_LEAD,
        PROJECTS_LEAD,
        ACCOUNTS_LEAD,
        USED_LEAD,
        NOTICED_LEAD,
        ACTS_LEAD,
        NOTHING_TOLD,
        FEED_LEAD,
        HAPPENED_LEAD,
    ];
    let mut out = card.to_vec();
    while tokens(&out) > share {
        let Some(at) = out
            .iter()
            .rposition(|l| leads.iter().any(|lead| l.starts_with(lead)))
        else {
            break;
        };
        out.remove(at);
    }
    out
}
