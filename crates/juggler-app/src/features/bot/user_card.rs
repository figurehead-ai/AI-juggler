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

use super::world::World;

/// The heading the card is given under.
pub const HEADING: &str = "About you, the person Bot talks to:";

/// The most told things the card quotes (the newest first).
pub const TOLD_MAX: usize = 3;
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
    /// The newest other things kept, newest first.
    pub facts: Vec<String>,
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

/// A told thing cut to the card's length at a word.
fn short(fact: &str) -> String {
    let fact = fact.trim().trim_end_matches('.');
    if fact.chars().count() <= TOLD_CHARS {
        return fact.to_owned();
    }
    let cut: String = fact.chars().take(TOLD_CHARS).collect();
    let at = cut.rfind(' ').unwrap_or(cut.len());
    format!("{}\u{2026}", cut[..at].trim_end())
}

/// The card's lines: the name, what was told, what they use, what they
/// work on. Never empty while there is anything to say; a line per fact.
#[must_use]
pub fn lines(told: &Told, world: &World) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(name) = told.name.as_deref().filter(|n| !n.trim().is_empty()) {
        out.push(format!(
            "- Your name is {} (you asked me to call you that).",
            name.trim()
        ));
    }
    if let Some(tag) = told.lang.as_deref().filter(|t| !t.trim().is_empty()) {
        out.push(format!(
            "- You want my answers and reports in {} (you asked me to).",
            super::memory::lang_name(tag.trim())
        ));
    }
    let facts: Vec<String> = told
        .facts
        .iter()
        .take(TOLD_MAX)
        .map(|f| format!("\u{201c}{}\u{201d}", short(f)))
        .collect();
    if !facts.is_empty() {
        out.push(format!("- You told me to keep: {}.", facts.join("; ")));
    }
    if let Some(tools) = by_tool(world) {
        let n = world.accounts.len();
        let noun = if n == 1 { "Account" } else { "Accounts" };
        out.push(format!("- You use {n} {noun}: {tools}."));
    }
    let projects = active_projects(world);
    if !projects.is_empty() {
        out.push(format!(
            "- This week you worked in {}.",
            super::cost::joined(&projects)
        ));
    }
    out
}
