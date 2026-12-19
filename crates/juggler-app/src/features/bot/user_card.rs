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
//! its counts and dates, then the Accounts by tool, this week's projects
//! and the last notable events.

use super::world::World;

/// The heading the card is given under (Bot v3 §3.1's `<user>` block).
pub const HEADING: &str = "<user>";
/// The line that closes it.
pub const CLOSING: &str = "</user>";
// Every line a plain third-person sentence, never `key=value` or a
// "Label: value" line (the gate on slices 2-4: Apple's model copied such
// lines into answers as they stood, and turned a subject-less "acted on
// …" into "I acted on …").
/// A told thing's line starts with this (the quote follows).
pub const TOLD_LEAD: &str = "- The user told Bot, in their own words, ";
/// A thing Bot noticed starts with this.
pub const NOTICED_LEAD: &str = "- Bot noticed from what happened that ";
/// The name's line starts with this.
pub const NAME_LEAD: &str = "- The user told Bot their name is ";
/// The reply language's line starts with this.
pub const LANG_LEAD: &str = "- The user asked for answers and reports in ";
/// The Accounts' line starts with this.
const ACCOUNTS_LEAD: &str = "- The user has ";
/// This week's projects' line starts with this.
const PROJECTS_LEAD: &str = "- This week the user worked in ";
/// A notable event's line starts with this.
const HAPPENED_LEAD: &str = "- Lately, ";

/// The most told things the card quotes (the newest first).
pub const TOLD_MAX: usize = 3;
/// The most things Bot noticed the card names (the strongest first).
pub const NOTICED_MAX: usize = 3;
/// The most notable events the card names (the latest first).
pub const HAPPENED_MAX: usize = 3;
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

/// 0.5.10 (Bot memory v2 §10a): what the user told Bot, for the card:
/// their name and language from the States on their own node (functional
/// predicates: the current one), the record as it was kept before 0.5.10
/// when no State says it yet; the newest `facts_max` other things they
/// told Bot to keep.
#[must_use]
pub fn told(storage: &juggler_core::storage::Storage, facts_max: usize) -> Told {
    use super::memory::{LANG_KEY, LANGUAGE_IS, NAME_IS, NAME_KEY, lang_of_state};
    use crate::features::ai::world::{link::USER_KEY, memories, pack::Sort};
    use juggler_core::storage::memory::Kind;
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
    let Ok(records) = storage.memory().current_of_kind(Kind::Note, None, 12) else {
        return out;
    };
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
        } else if record.subject_key == super::setup::KEY {
            // AJ-E3871: the setup walk's own line, never a told thing.
        } else if out.facts.len() < facts_max {
            out.facts
                .push((super::about::told_words(record), record.as_of_ms));
        }
    }
    out
}

/// One quoted name, neutral (as every listing says a record's name).
fn quoted(name: &str) -> String {
    format!("\u{201c}{}\u{201d}", super::written::neutral(name))
}

/// "7 Claude, 4 Codex and 2 others": the Accounts by their tool.
fn by_tool(world: &World) -> Option<String> {
    let mut tools: Vec<(String, usize)> = Vec::new();
    for account in &world.accounts {
        let tool = account
            .provider
            .clone()
            .filter(|p| !p.trim().is_empty())
            .unwrap_or_else(|| "other".to_owned());
        match tools.iter_mut().find(|(t, _)| *t == tool) {
            Some((_, n)) => *n += 1,
            None => tools.push((tool, 1)),
        }
    }
    if tools.is_empty() {
        return None;
    }
    tools.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let said: Vec<String> = tools.iter().map(|(t, n)| format!("{n} {t}")).collect();
    Some(super::cost::joined(&said))
}

/// The projects with a session in the last week, most sessions first.
fn active_projects(world: &World) -> Vec<String> {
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
    seen.into_iter()
        .take(PROJECTS_MAX)
        .map(|(p, _, _)| quoted(&p))
        .collect()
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

/// What Bot noticed (Bot memory v2 §9): the things learned from what the
/// user does (`on_device` only), then the strongest Patterns, each said
/// with how often and since when; the latest Events. Counted and named by
/// code.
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
        learned.extend(records.into_iter().map(|r| {
            format!(
                "\u{201c}{}\u{201d} ({})",
                super::written::neutral(&r.text),
                crate::features::ai::world::resolve::age_words(now, r.as_of_ms)
            )
        }));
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
        memories::said(row, &name_of, now, &zone).map(|said| memories::line(&said, now))
    };
    if let Some(kind) = Sort::Pattern.node_kind() {
        let mut rows = reader
            .between(kind, (0, now), PATTERNS_READ)
            .unwrap_or_default();
        rows.sort_by(|a, b| pattern::by_strength(b, a, now));
        for row in &rows {
            if out.items.len() >= NOTICED_MAX {
                break;
            }
            out.items.extend(said(row));
        }
    }
    out.items.extend(learned);
    out.happened = memories::happened(&reader, (0, now), HAPPENED_MAX)
        .iter()
        .filter_map(said)
        .collect();
    out
}

/// The card's lines (Bot v3 §3.1's `<user>` block): the name and
/// language, what was told (quoted, marked as the user's own words), what
/// Bot noticed, the Accounts by tool, this week's projects and the last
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
        out.push(format!("{NOTICED_LEAD}{}.", clause(item)));
    }
    if let Some(tools) = by_tool(world) {
        let n = world.accounts.len();
        let accounts = if n == 1 { "account" } else { "accounts" };
        out.push(format!("{ACCOUNTS_LEAD}{n} {accounts}: {tools}."));
    }
    let projects = active_projects(world);
    if !projects.is_empty() {
        out.push(format!(
            "{PROJECTS_LEAD}{}.",
            super::cost::joined(&projects)
        ));
    }
    for event in noticed.happened.iter().take(HAPPENED_MAX) {
        out.push(format!("{HAPPENED_LEAD}{}.", clause(event)));
    }
    out
}

/// A memory's sentence in the third person, no stop at its end: "You
/// acted on …" (the user node's word) as "The user acted on …", "(you
/// said, …)" as "(the user said, …)".
pub(crate) fn third_person(sentence: &str) -> String {
    let sentence = sentence.trim().trim_end_matches('.');
    sentence
        .strip_prefix("You ")
        .map_or_else(|| sentence.to_owned(), |rest| format!("The user {rest}"))
        .replace("(you said,", "(the user said,")
}

/// [`third_person`] as a clause after a lead: a capital lowered unless
/// the next letter is one too ("Account “Work” hit …" as "account “Work”
/// hit …").
pub(crate) fn clause(sentence: &str) -> String {
    let sentence = third_person(sentence);
    let mut chars = sentence.chars();
    match (chars.next(), chars.clone().next()) {
        (Some(first), Some(second)) if first.is_uppercase() && !second.is_uppercase() => {
            first.to_lowercase().chain(chars).collect()
        }
        _ => sentence,
    }
}

/// [`block`] with nothing noticed (a test's card, or Bot's memory off).
#[must_use]
pub fn lines(told: &Told, world: &World) -> Vec<String> {
    block(told, &Noticed::default(), world)
}

/// The card's lines within `share` tokens with its heading and closing
/// line: never stripped, only shortened. The lines give way from the
/// least needed (the events, then the projects, Accounts, what Bot
/// noticed and what was told, each from its last), never the name, the
/// language or the setup walk's line.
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
