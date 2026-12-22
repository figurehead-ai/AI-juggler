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
/// This week's projects' line starts with this.
const PROJECTS_LEAD: &str = "- This week you worked in ";
/// A notable event's line starts with this.
const HAPPENED_LEAD: &str = "- Lately, ";

/// The most told things the card quotes (the newest first).
pub const TOLD_MAX: usize = 3;
/// The most things Bot noticed the card names (the strongest first).
pub const NOTICED_MAX: usize = 3;
/// The most notable events the card names (the latest first).
pub const HAPPENED_MAX: usize = 3;
/// The latest events read to pick them from (those a Pattern said on the
/// card already counts are left out).
const HAPPENED_READ: usize = 12;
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
}

/// What Bot noticed, for the card: the strongest Patterns and what it
/// learned from what the user does, each a sentence with its counts and
/// dates; and the latest notable events.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Noticed {
    /// The strongest first.
    pub items: Vec<String>,
    /// The latest first.
    pub happened: Vec<String>,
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
    if tools.is_empty() || world.accounts.len() <= ACCOUNTS_NAMED {
        return None;
    }
    tools.sort_by(|a, b| b.1.cmp(&a.1));
    let said: Vec<String> = tools.iter().map(|(t, n)| format!("{n} {t}")).collect();
    Some(super::cost::joined(&said))
}

/// The projects with a session in the last week, the first
/// [`PROJECTS_MAX`] by most sessions, and how many there are in all.
fn active(world: &World) -> (Vec<String>, usize) {
    let mut seen: Vec<(String, usize, i64)> = Vec::new();
    for session in &world.sessions {
        let (Some(project), Some(at)) = (session.project.as_ref(), session.at_ms) else {
            continue;
        };
        if world.now_ms.saturating_sub(at) > ACTIVE_MS || project.trim().is_empty() {
            continue;
        }
        match seen.iter_mut().find(|(p, _, _)| p == project) {
            Some((_, n, newest)) => {
                *n += 1;
                *newest = (*newest).max(at);
            }
            None => seen.push((project.clone(), 1, at)),
        }
    }
    seen.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.cmp(&a.2)));
    let all = seen.len();
    (
        seen.into_iter()
            .take(PROJECTS_MAX)
            .map(|(p, _, _)| quoted(&p))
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
    let mut learned: Vec<String> = Vec::new();
    if on_device
        && crate::features::learning::enabled(storage)
        && let Ok(records) = storage
            .memory()
            .current_of_kind(Kind::Observed, None, OBSERVED_READ)
    {
        learned.extend(records.iter().map(|r| learned_line(r, now)));
    }
    // The newest thing learned leads, the strongest Patterns follow, the
    // rest of what was learned after them.
    let mut learned = learned.into_iter();
    out.items.extend(learned.next());
    let reader = storage.world();
    if !reader.installed() {
        out.items.extend(learned);
        return out;
    }
    let zone = crate::features::schedule::zone::local();
    let name_of = |key: &str| memories::name_of(storage, world, key);
    let said = |row: &gyrus::NodeRow| {
        memories::said(row, &name_of, now, &zone)
            .filter(|said| said.source != memories::Source::User)
            .map(|said| memories::line(&said, now))
    };
    let mut counted: Vec<String> = Vec::new();
    if let Some(kind) = Sort::Pattern.node_kind() {
        let mut rows = reader
            .between(kind, (0, now), PATTERNS_READ)
            .unwrap_or_default();
        rows.sort_by(|a, b| pattern::by_strength(b, a, now));
        for row in &rows {
            if out.items.len() >= NOTICED_MAX {
                break;
            }
            if let Some(line) = said(row) {
                out.items.push(with_sure(&line, row.confidence));
                counted.push(row.key.clone());
            }
        }
    }
    out.items.extend(learned);
    // 0.5.11 (the control run: "22 times on 19 days" and "twice today"
    // said one act twice): an event whose Pattern is said above is
    // counted there.
    let of_counted = |row: &gyrus::NodeRow| {
        row.props
            .get("pattern")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|key| counted.iter().any(|c| c == key))
    };
    out.happened = memories::happened(&reader, (0, now), HAPPENED_READ)
        .iter()
        .filter(|row| !of_counted(row))
        .filter_map(said)
        .take(HAPPENED_MAX)
        .collect();
    out
}

/// The card's lines (Bot v3 §3.1's `<user>` block): the name and
/// language, what was told (quoted, marked as the user's own words), what
/// Bot noticed, the Accounts by name, this week's projects and the last
/// notable events. One fact a line, never joined by "; "; never empty
/// while there is anything to say.
#[must_use]
pub fn block(told: &Told, noticed: &Noticed, world: &World) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(name) = told.name.as_deref().filter(|n| !n.trim().is_empty()) {
        out.push(format!("{NAME_LEAD}{}.", name.trim()));
    }
    if let Some(tag) = told.lang.as_deref().filter(|t| !t.trim().is_empty()) {
        out.push(format!(
            "{LANG_LEAD}{}.",
            super::memory::lang_name(tag.trim())
        ));
    }
    for (fact, at) in told.facts.iter().take(TOLD_MAX) {
        out.push(format!(
            "{TOLD_LEAD}{} ({}).",
            short(fact),
            crate::features::ai::world::resolve::age_words(world.now_ms, *at)
        ));
    }
    for item in noticed.items.iter().take(NOTICED_MAX) {
        out.push(noticed_said(item, NOTICED_LEAD));
    }
    if let Some(names) = by_name(world) {
        let n = world.accounts.len();
        let accounts = if n == 1 { "account" } else { "accounts" };
        let tools = by_tool(world)
            .map(|tools| format!(" ({tools})"))
            .unwrap_or_default();
        out.push(format!("{ACCOUNTS_LEAD}{n} {accounts}{tools}: {names}."));
    }
    // 0.5.11: how many projects this week, when the card names only the
    // busiest.
    let (projects, all) = active(world);
    if all > projects.len() {
        out.push(format!(
            "{PROJECTS_LEAD}{all} projects, the most in {}.",
            super::cost::joined(&projects)
        ));
    } else if !projects.is_empty() {
        out.push(format!(
            "{PROJECTS_LEAD}{}.",
            super::cost::joined(&projects)
        ));
    }
    for event in noticed.happened.iter().take(HAPPENED_MAX) {
        out.push(noticed_said(event, HAPPENED_LEAD));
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
pub fn without_memory(card: &[String]) -> Vec<String> {
    let memory = [TOLD_LEAD, NOTICED_LEAD, ACTS_LEAD, HAPPENED_LEAD];
    let mut out: Vec<String> = Vec::new();
    let mut said = false;
    for line in card {
        if memory.iter().any(|lead| line.starts_with(lead)) {
            if !said {
                out.push(IN_CONTEXT.to_owned());
                said = true;
            }
            continue;
        }
        out.push(line.clone());
    }
    if !said {
        out.push(IN_CONTEXT.to_owned());
    }
    out
}

/// [`block`] with nothing noticed (a test's card, or Bot's memory off).
#[must_use]
pub fn lines(told: &Told, world: &World) -> Vec<String> {
    block(told, &Noticed::default(), world)
}

/// The card's lines within `share` tokens with its heading and closing
/// line: never stripped, only shortened. The lines give way from the
/// least needed (the events, then the projects, Accounts, the user's own
/// acts, what else Bot noticed and what was told, each from its last),
/// never the name, the language or the setup walk's line.
#[must_use]
pub fn fitted(card: &[String], share: u32) -> Vec<String> {
    use crate::features::ai::run::estimate;
    let tokens =
        |lines: &[String]| estimate(&format!("{HEADING}\n{}\n{CLOSING}", lines.join("\n")));
    let mut out = card.to_vec();
    let order = [
        HAPPENED_LEAD,
        PROJECTS_LEAD,
        ACCOUNTS_LEAD,
        ACTS_LEAD,
        NOTICED_LEAD,
        TOLD_LEAD,
    ];
    for lead in order {
        while tokens(&out) > share {
            let Some(at) = out.iter().rposition(|l| l.starts_with(lead)) else {
                break;
            };
            out.remove(at);
        }
    }
    out
}
