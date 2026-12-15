//! 0.5.10 (run 12 of the real-model gate): **code's found lines are plain
//! sentences, of the kind asked, and never a lead-in alone.**
//!
//! - "List my tasks." posted only "Here's what I found:", with rows for 2
//!   of the 3 tasks: a send-back refused the listing, the redraft said it
//!   again, and what was left was the lead-in over the rows a later read
//!   returned. Now the asked kind's complete listing, which the context
//!   already holds, is said by code: every task, each linked.
//! - "Find the app called web." posted context-line syntax ("project
//!   “web”, its 1 session: … working, 1 of its sessions working now pool
//!   “web · all sessions”, no tasks, …"): lines about other kinds, pasted.
//!   Now a pointed-at line is said only for the asked kind, as one plain
//!   sentence naming its record; its facts stay on the linked row.
//!
//! Every sentence here has a capital, a full stop and one fact; nothing
//! here pastes a context line's own syntax.

use std::fmt::Write as _;

use crate::features::ai::kinds::{self, Kind};
use crate::features::bot::check::{quote_segments, words};
use crate::features::bot::dto::{BotLang, BotRowInfo, BotRowKind, BotState};

/// A complete listing of an asked kind, said as code's sentences: the
/// sentences, and the handles of the records it names, in order.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Said {
    /// The sentences, each one fact.
    pub sentences: Vec<String>,
    /// The handles the listing gives its names (`r1`), in order.
    pub handles: Vec<String>,
}

fn quote(name: &str, lang: BotLang) -> String {
    if lang == BotLang::De {
        format!("\u{201e}{name}\u{201c}")
    } else {
        format!("\u{201c}{name}\u{201d}")
    }
}

/// `text` as a sentence: its first letter a capital (a quote leads as it
/// is), one full stop at its end.
#[must_use]
pub fn sentence(text: &str) -> String {
    let text = text
        .trim()
        .trim_end_matches([',', ';', ':', '.'])
        .trim_end();
    let mut chars = text.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    format!("{}{}.", first.to_uppercase(), chars.as_str())
}

/// Names joined as a list ("“A”, “B” and “C”").
fn joined(names: &[String], lang: BotLang) -> String {
    let and = if lang == BotLang::De { "und" } else { "and" };
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} {and} {last}", rest.join(", ")),
    }
}

/// The handle right after a name in our line ("[r1], ready" → `r1`).
fn handle_after(after: &str) -> Option<String> {
    let rest = after.trim_start().strip_prefix('[')?;
    let (handle, _) = rest.split_once(']')?;
    (handle.starts_with('r') && handle[1..].chars().all(|c| c.is_ascii_digit()) && handle.len() > 1)
        .then(|| handle.to_owned())
}

/// The state our line says after a name's handle ("[r2], blocked, in
/// pool …" → "blocked"), as the listing check reads it, a word first.
fn state_after(after: &str) -> Option<String> {
    super::read_back::listing::state_after(after)
        .filter(|part| part.starts_with(char::is_alphabetic))
}

/// One of our listing's closing clauses said as a sentence, or `None`
/// for one in our lines' own syntax (a colon, a handle) or one the
/// listing already says ("no other …").
fn clause_said(clause: &str, lang: BotLang) -> Option<String> {
    let clause = clause.trim();
    if clause.is_empty() || clause.starts_with("no other ") || clause.contains('[') {
        return None;
    }
    // "“Team”: newest message from “api”" (the pools' line).
    if let Some((head, tail)) = clause.split_once("\u{201d}: newest message from ")
        && lang == BotLang::En
    {
        let pool = head.trim_start_matches('\u{201c}');
        return Some(format!(
            "The newest message in \u{201c}{pool}\u{201d} is from {}.",
            tail.trim()
        ));
    }
    // Our lines' "label: …" syntax (a clock's "1:39 PM" is no label).
    if clause.contains(": ") || lang == BotLang::De {
        return None;
    }
    Some(sentence(clause))
}

/// 0.5.10 (run 11, then run 12): a complete listing of a kind in `asked`
/// ("Every one of your tasks (read by code, complete: 3; …): “Tag the
/// release” [r1], ready, in pool “Release”, …; no other tasks; the newest
/// is “Tag the release”"), said as code's sentences in `lang`: "You have
/// 3 tasks: “Tag the release” (ready), …." then each closing clause of
/// ours that is a plain fact. `None` for any other line.
#[must_use]
pub fn listing(line: &str, asked: &[Kind], lang: BotLang) -> Option<Said> {
    let rest = line
        .trim_start_matches("- ")
        .strip_prefix("Every one of your ")?;
    let (noun, rest) = rest.split_once(" (read by code, complete: ")?;
    // The listing's noun is the kind's own ("paired computers"), else a
    // word naming it.
    let kind = kinds::KINDS
        .iter()
        .find(|s| [s.en.0, s.en.1, s.de.0, s.de.1].contains(&noun))
        .map(|s| s.kind)
        .or_else(|| kinds::named(&words(noun)).first().copied())
        .filter(|k| asked.contains(k))?;
    let total: u32 = rest
        .split(|c: char| !c.is_ascii_digit())
        .next()?
        .parse()
        .ok()?;
    let (qualifiers, body) = rest.split_once("): ")?;
    let mut clauses = body.split("; ");
    let first = clauses.next().unwrap_or_default();
    let clauses: Vec<&str> = clauses.collect();
    // "; and 2 more": the names said are not all of them.
    let more = clauses.iter().find_map(|c| {
        let rest = c.trim().strip_prefix("and ")?;
        let (n, tail) = rest.split_once(' ')?;
        (n.parse::<u32>().is_ok() && tail.trim() == "more").then(|| n.to_owned())
    });
    let de = lang == BotLang::De;
    let mut names = Vec::new();
    let mut handles = Vec::new();
    // A pool a task is in ("in pool “Release”") is no name of the list.
    let mut before = String::new();
    for (name, after) in quote_segments(first) {
        if let Some(name) = name.filter(|_| !before.trim_end().ends_with(" pool")) {
            let mut said = quote(&name, lang);
            if !de && let Some(state) = state_after(&after) {
                said = format!("{said} ({state})");
            }
            names.push(said);
            handles.extend(handle_after(&after));
        }
        before = after;
    }
    let plural = kinds::spec(kind).noun(2, lang);
    let mut sentences = Vec::new();
    // "none is called “web”, a project's and a pool's name".
    for qualifier in qualifiers.split("; ") {
        let Some(called) = qualifier.trim().strip_prefix("none is called ") else {
            continue;
        };
        let segments = quote_segments(called);
        let Some((Some(name), tail)) = segments.get(1).cloned() else {
            continue;
        };
        sentences.push(if de {
            format!("Keine deiner {plural} hei\u{df}t {}.", quote(&name, lang))
        } else {
            format!("None of your {plural} is called {}.", quote(&name, lang))
        });
        let tail = tail.trim().trim_start_matches(',').trim();
        if !de && !tail.is_empty() && !tail.contains([':', '[']) {
            sentences.push(format!("{} is {}.", quote(&name, lang), tail));
        }
    }
    let noun = kinds::spec(kind).noun(total, lang);
    let lead = if de { "Du hast" } else { "You have" };
    sentences.push(match (total, names.is_empty()) {
        (0, _) if de => format!("Du hast keine {plural}."),
        (0, _) => format!("You have no {plural}."),
        (_, true) => format!("{lead} {total} {noun}."),
        (_, false) => {
            if let Some(more) = &more {
                let more = if de {
                    format!("{more} weitere")
                } else {
                    format!("{more} more")
                };
                names.push(more);
            }
            format!("{lead} {total} {noun}: {}.", joined(&names, lang))
        }
    });
    sentences.extend(
        clauses
            .iter()
            .filter(|c| !c.trim().starts_with("and "))
            .filter_map(|c| clause_said(c, lang)),
    );
    Some(Said { sentences, handles })
}

/// A smart-context line pointed at by the question or the screen
/// ("project “web” [r2], its 1 session: … (why: named in your
/// question)"), said as one plain sentence naming its record when its
/// kind is one `asked` names (any, when none is asked): "I found the
/// project “web”." with the record's handle. The rest of the line is the
/// linked row's to show, never pasted.
#[must_use]
pub fn pointed(line: &str, asked: &[Kind], lang: BotLang) -> Option<(String, Option<String>)> {
    let line = line.trim_start_matches("- ");
    let segments = quote_segments(line);
    let (_, head) = segments.first()?;
    let (Some(name), after) = segments.get(1)? else {
        return None;
    };
    let kind = kinds::named(&words(head)).first().copied()?;
    if !asked.is_empty() && !asked.contains(&kind) {
        return None;
    }
    let noun = kinds::spec(kind).noun(1, lang);
    let text = if lang == BotLang::De {
        format!("Ich habe {noun} {} gefunden.", quote(name, lang))
    } else {
        format!("I found the {noun} {}.", quote(name, lang))
    };
    Some((text, handle_after(after)))
}

/// A record's kind as a noun, one of it.
fn noun_of(kind: BotRowKind, lang: BotLang) -> &'static str {
    if let Some(spec) = kinds::KINDS.iter().find(|s| s.row == Some(kind)) {
        return spec.noun(1, lang);
    }
    match (kind, lang) {
        (BotRowKind::Memory, BotLang::En) => "memory",
        (BotRowKind::Memory, BotLang::De) => "Erinnerung",
        (BotRowKind::FeedItem, BotLang::En) => "feed post",
        (BotRowKind::FeedItem, BotLang::De) => "Beitrag",
        (_, BotLang::En) => "record",
        (_, BotLang::De) => "Eintrag",
    }
}

/// A state as what the record does or is, after its name.
const fn state_said(state: BotState, lang: BotLang) -> &'static str {
    match (lang, state) {
        (BotLang::En, BotState::AsksYou) => "is waiting on your answer",
        (BotLang::En, BotState::Stuck) => "looks stuck",
        (BotLang::En, BotState::Limit) => "has reached its usage limit",
        (BotLang::En, BotState::Failed) => "stopped with an error",
        (BotLang::En, BotState::Blocked) => "is blocked",
        (BotLang::En, BotState::InReview) => "is waiting for review",
        (BotLang::En, BotState::Working) => "is working",
        (BotLang::En, BotState::Idle) => "is idle",
        (BotLang::En, BotState::Finished) => "has finished",
        (BotLang::En, BotState::Ended) => "has ended",
        (BotLang::En, BotState::Done) => "is done",
        (BotLang::En, BotState::Ready) => "is ready",
        (BotLang::En, BotState::Todo) => "is not ready yet",
        (BotLang::En, BotState::Cancelled) => "was cancelled",
        (BotLang::De, BotState::AsksYou) => "wartet auf deine Antwort",
        (BotLang::De, BotState::Stuck) => "scheint festzustecken",
        (BotLang::De, BotState::Limit) => "hat sein Nutzungslimit erreicht",
        (BotLang::De, BotState::Failed) => "ist mit einem Fehler stehen geblieben",
        (BotLang::De, BotState::Blocked) => "ist blockiert",
        (BotLang::De, BotState::InReview) => "wartet auf eine Prüfung",
        (BotLang::De, BotState::Working) => "arbeitet",
        (BotLang::De, BotState::Idle) => "ist untätig",
        (BotLang::De, BotState::Finished) => "ist fertig",
        (BotLang::De, BotState::Ended) => "ist beendet",
        (BotLang::De, BotState::Done) => "ist erledigt",
        (BotLang::De, BotState::Ready) => "ist bereit",
        (BotLang::De, BotState::Todo) => "ist noch nicht bereit",
        (BotLang::De, BotState::Cancelled) => "wurde abgebrochen",
    }
}

/// What code holds about `row`, each a phrase after its name ("is
/// working since 4:21 PM today", "has 89% left of its weekly window,
/// 11% used, resetting on Sunday at 5:30 PM", "is in project “web”").
fn facts_of(row: &BotRowInfo, now_ms: i64, offset_hours: i64, lang: BotLang) -> Vec<String> {
    use super::prompt::{reset_words, time_words};
    let de = lang == BotLang::De;
    if row.gone {
        return vec![
            if de {
                "ist nicht mehr da"
            } else {
                "is no longer here"
            }
            .to_owned(),
        ];
    }
    let mut facts = Vec::new();
    if let Some(sign_in) = row.sign_in.as_deref().filter(|s| !s.trim().is_empty()) {
        facts.push(sign_in.trim().to_owned());
    } else if let Some(state) = row.state {
        let mut said = state_said(state, lang).to_owned();
        if let Some(at) = row.at_ms {
            let since = time_words(at, now_ms, offset_hours);
            let _ = if de {
                write!(said, " seit {since}")
            } else {
                write!(said, " since {since}")
            };
        }
        facts.push(said);
    }
    if let (Some(used), Some(window)) = (row.used_percent, row.window.as_deref()) {
        let left = 100_u32.saturating_sub(used);
        let weekly = window == "weekly";
        let mut said = match (de, weekly) {
            (false, true) => format!("has {left}% left of its weekly window, {used}% used"),
            (false, false) => format!("has {left}% left of its 5-hour window, {used}% used"),
            (true, true) => {
                format!("hat noch {left} % seines Wochenfensters frei, {used} % genutzt")
            }
            (true, false) => {
                format!("hat noch {left} % seines 5-Stunden-Fensters frei, {used} % genutzt")
            }
        };
        if let Some(at) = row.resets_at_ms.filter(|at| *at > now_ms) {
            let at = reset_words(at, now_ms, offset_hours);
            let _ = if de {
                write!(said, ", neu ab {at}")
            } else {
                write!(said, ", resetting {at}")
            };
        }
        facts.push(said);
    } else if row.kind == BotRowKind::Account && row.sign_in.is_none() {
        facts.push(
            if de {
                "hat keine Nutzungsanzeige"
            } else {
                "has no usage reading"
            }
            .to_owned(),
        );
    }
    if row.made_by_app {
        facts.push(
            if de {
                "wurde von AI Juggler angelegt"
            } else {
                "was made by AI Juggler"
            }
            .to_owned(),
        );
    }
    if row.kind != BotRowKind::Project
        && let Some(project) = row.project.as_deref().filter(|p| !p.is_empty())
    {
        facts.push(if de {
            format!("gehört zum Projekt {}", quote(project, lang))
        } else {
            format!("is in project {}", quote(project, lang))
        });
    }
    if row.kind != BotRowKind::Pool
        && let Some(pool) = row.pool.as_deref().filter(|p| !p.is_empty())
    {
        facts.push(if de {
            format!("liegt im Pool {}", quote(pool, lang))
        } else {
            format!("is in pool {}", quote(pool, lang))
        });
    }
    facts
}

/// One record found, said by code as a plain sentence with its kind and
/// what code holds about it: "The account “Grok” has 89% left of its
/// weekly window, 11% used."; with nothing held beyond its name, that it
/// is one of the user's: "You have a pool called “Team”." Never a lead-in
/// over a bare name (0.5.10, run 13: "Has Grok ever hit its limit?"
/// posted "Here's what I found: “Grok”.", which answers nothing).
#[must_use]
pub fn row_said(row: &BotRowInfo, now_ms: i64, offset_hours: i64, lang: BotLang) -> String {
    let noun = noun_of(row.kind, lang);
    let name = quote(row.title.trim(), lang);
    if row.kind == BotRowKind::Memory {
        return if lang == BotLang::De {
            format!("Ich weiß noch: {name}.")
        } else {
            format!("I remember {name}.")
        };
    }
    let facts = facts_of(row, now_ms, offset_hours, lang);
    if facts.is_empty() {
        return if lang == BotLang::De {
            format!("Du hast {name} als {noun}.")
        } else {
            let article = if noun.starts_with(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U']) {
                "an"
            } else {
                "a"
            };
            format!("You have {article} {noun} called {name}.")
        };
    }
    let facts = joined(&facts, lang);
    if lang == BotLang::De {
        format!("{noun} {name} {facts}.")
    } else {
        format!("The {noun} {name} {facts}.")
    }
}

/// The records found, one plain sentence each ([`row_said`]); empty rows
/// say nothing.
#[must_use]
pub fn rows_said(
    rows: &[&BotRowInfo],
    now_ms: i64,
    offset_hours: i64,
    lang: BotLang,
) -> Vec<String> {
    rows.iter()
        .filter(|row| !row.title.trim().is_empty())
        .map(|row| row_said(row, now_ms, offset_hours, lang))
        .collect()
}

/// The lead-in words a reply may open with before its names ("Here's
/// what I found:", "Das habe ich gefunden:", "Your tasks:").
const LEAD: &[&str] = &[
    "here's", "here", "is", "are", "what", "i", "found", "your", "the", "and", "das", "habe",
    "ich", "gefunden", "und", "deine",
];

/// Whether `text` is a lead-in over bare names and nothing else: "Here's
/// what I found: “Grok”." (run 13) says no fact about them.
fn bare_names(text: &str) -> bool {
    let segments = quote_segments(text);
    let named = segments.iter().any(|(quoted, _)| quoted.is_some());
    let own = segments
        .iter()
        .map(|(_, own)| own.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    named && words(&own).iter().all(|w| LEAD.contains(&w.as_str()))
}

/// Whether `texts` say nothing but a lead-in ("Here's what I found:",
/// "Your tasks:"), a lead-in over bare names ("Here's what I found:
/// “Grok”."), or nothing at all: no sentence with a fact after it.
#[must_use]
pub fn lead_in_only<'t>(texts: impl IntoIterator<Item = &'t str>) -> bool {
    texts.into_iter().all(|text| {
        let text = text.trim();
        text.is_empty() || text.ends_with(':') || words(text).is_empty() || bare_names(text)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TASKS: &str = "- Every one of your tasks (read by code, complete: 3; by state: 1 ready, 2 blocked): \u{201c}Tag the release\u{201d} [r1], ready, in pool \u{201c}Release\u{201d}, \u{201c}Sign the build\u{201d} [r2], blocked, in pool \u{201c}Release\u{201d}, \u{201c}Write the release notes\u{201d} [r3], blocked, in pool \u{201c}Release\u{201d}; no other tasks; none of these tasks is stuck; the newest is \u{201c}Tag the release\u{201d}";
    const APPS: &str = "- Every one of your Apps (read by code, complete: 4; 1 personal, 1 team-a, 1 Work, 1 work; none is called \u{201c}web\u{201d}, a project's and a pool's name): \u{201c}claude-code CLI \u{b7} personal\u{201d}, \u{201c}claude-code CLI \u{b7} team-a\u{201d}, \u{201c}claude-code CLI \u{b7} Work\u{201d}, \u{201c}claude-code CLI \u{b7} work\u{201d}; no other Apps; AI Juggler keeps no time of change for Apps";
    const POOLS: &str = "- Every one of your pools (read by code, complete: 5): \u{201c}Team\u{201d} [r1], 0 tasks, \u{201c}Release\u{201d} [r2], 3 tasks, \u{201c}api \u{b7} all sessions\u{201d} [r3], 0 tasks, \u{201c}web \u{b7} all sessions\u{201d} [r4], 0 tasks, \u{201c}No project \u{b7} all sessions\u{201d} [r5], 0 tasks; no other pools; \u{201c}Team\u{201d}: newest message from \u{201c}api\u{201d}; \u{201c}Team\u{201d} and \u{201c}Release\u{201d} both changed at 1:39 PM today";
    const MACS: &str = "- Every one of your paired computers (read by code, complete: 0; none is called \u{201c}web\u{201d}, a project's and a pool's name): none; no other paired computers";

    /// Each sentence: a capital (or a quote) first, a full stop last, and
    /// none of our lines' syntax (a handle, a "why").
    fn plain(sentences: &[String]) {
        for s in sentences {
            let first = s.chars().next().unwrap_or(' ');
            assert!(first.is_uppercase() || first == '\u{201c}', "{s}");
            assert!(s.ends_with('.'), "{s}");
            assert!(!s.contains('['), "{s}");
            assert!(!s.contains("(why"), "{s}");
            assert!(!s.contains("read by code"), "{s}");
        }
    }

    #[test]
    fn every_task_is_said_with_its_state_and_handle() {
        let said = listing(TASKS, &[Kind::Task], BotLang::En).unwrap_or_default();
        plain(&said.sentences);
        assert_eq!(said.handles, ["r1", "r2", "r3"]);
        let all = said.sentences.join(" ");
        assert!(
            all.contains("You have 3 tasks: \u{201c}Tag the release\u{201d} (ready), \u{201c}Sign the build\u{201d} (blocked) and \u{201c}Write the release notes\u{201d} (blocked)."),
            "{all}"
        );
        assert!(
            !all.contains("\u{201c}Release\u{201d} ("),
            "the pool is no task: {all}"
        );
        assert!(
            all.contains("The newest is \u{201c}Tag the release\u{201d}."),
            "{all}"
        );
        // Another kind's listing says nothing for tasks.
        assert!(listing(APPS, &[Kind::Task], BotLang::En).is_none());
    }

    #[test]
    fn none_called_is_said_for_the_asked_kind() {
        let said = listing(APPS, &[Kind::App], BotLang::En).unwrap_or_default();
        plain(&said.sentences);
        let all = said.sentences.join(" ");
        assert!(
            all.starts_with("None of your Apps is called \u{201c}web\u{201d}."),
            "{all}"
        );
        assert!(
            all.contains("\u{201c}web\u{201d} is a project's and a pool's name."),
            "{all}"
        );
        assert!(all.contains("You have 4 Apps:"), "{all}");
        let macs = listing(MACS, &[Kind::Mac], BotLang::En).unwrap_or_default();
        plain(&macs.sentences);
        assert!(
            macs.sentences
                .contains(&"You have no paired computers.".to_owned())
        );
    }

    #[test]
    fn the_pools_closing_facts_are_sentences() {
        let said = listing(POOLS, &[Kind::Pool], BotLang::En).unwrap_or_default();
        plain(&said.sentences);
        let all = said.sentences.join(" ");
        assert!(
            all.contains("The newest message in \u{201c}Team\u{201d} is from \u{201c}api\u{201d}."),
            "{all}"
        );
        assert!(
            all.contains(
                "\u{201c}Team\u{201d} and \u{201c}Release\u{201d} both changed at 1:39 PM today."
            ),
            "{all}"
        );
        assert_eq!(said.handles.len(), 5);
    }

    #[test]
    fn a_pointed_line_is_one_sentence_of_the_asked_kind() {
        let line = "- project \u{201c}web\u{201d} [r2], its 1 session: \u{201c}web \u{b7} started 1:19 PM\u{201d} [r1] working, 1 of its sessions working now (why: named in your question)";
        assert_eq!(pointed(line, &[Kind::App], BotLang::En), None);
        let (text, handle) = pointed(line, &[Kind::Project], BotLang::En).unwrap_or_default();
        assert_eq!(text, "I found the project \u{201c}web\u{201d}.");
        assert_eq!(handle.as_deref(), Some("r2"));
        assert!(pointed(line, &[], BotLang::En).is_some());
    }

    #[test]
    fn a_lead_in_alone_or_over_bare_names_is_known() {
        assert!(lead_in_only(["Here's what I found:"]));
        assert!(lead_in_only(["Your tasks:", ""]));
        // Run 13: a lead-in over bare names says no fact either.
        assert!(lead_in_only(["Here's what I found: \u{201c}Grok\u{201d}."]));
        assert!(lead_in_only([
            "Here's what I found: \u{201c}work\u{201d}, \u{201c}team-a\u{201d} and \u{201c}personal\u{201d}."
        ]));
        assert!(lead_in_only([
            "Das habe ich gefunden: \u{201e}A\u{201c} und \u{201e}B\u{201c}."
        ]));
        assert!(!lead_in_only(["\u{201c}web\u{201d} is working."]));
        assert!(!lead_in_only(["The newest is \u{201c}api\u{201d}."]));
        assert!(!lead_in_only([
            "You have 2 projects: \u{201c}api\u{201d} and \u{201c}web\u{201d}."
        ]));
    }

    const NOW: i64 = 1_765_800_000_000;

    fn row(kind: BotRowKind, title: &str) -> BotRowInfo {
        crate::features::bot::world::tests_support::row(kind, title, None)
    }

    /// Run 13's V4: "Has Grok ever hit its limit?" ended on "Here's what
    /// I found: “Grok”.". Code's line says the account and its reading.
    #[test]
    fn an_account_is_said_with_its_reading_never_its_bare_name() {
        let mut grok = row(BotRowKind::Account, "Grok");
        grok.used_percent = Some(11);
        grok.window = Some("weekly".to_owned());
        assert_eq!(
            row_said(&grok, NOW, 0, BotLang::En),
            "The account \u{201c}Grok\u{201d} has 89% left of its weekly window, 11% used."
        );
        let bare = row(BotRowKind::Account, "Work");
        assert_eq!(
            row_said(&bare, NOW, 0, BotLang::En),
            "The account \u{201c}Work\u{201d} has no usage reading."
        );
        let mut asks = row(BotRowKind::Session, "api");
        asks.state = Some(BotState::AsksYou);
        asks.project = Some("api".to_owned());
        assert_eq!(
            row_said(&asks, NOW, 0, BotLang::En),
            "The session \u{201c}api\u{201d} is waiting on your answer and is in project \u{201c}api\u{201d}."
        );
    }

    /// Every kind's fallback: one plain sentence naming the kind, with a
    /// fact; never a lead-in, alone or over bare names, in either language.
    #[test]
    fn no_kinds_fallback_is_a_lead_in_over_bare_names() {
        let every = [
            BotRowKind::Session,
            BotRowKind::Task,
            BotRowKind::Account,
            BotRowKind::Memory,
            BotRowKind::FeedItem,
            BotRowKind::Pool,
            BotRowKind::App,
            BotRowKind::Project,
        ];
        for lang in [BotLang::En, BotLang::De] {
            let rows: Vec<BotRowInfo> = every.iter().map(|k| row(*k, "Team")).collect();
            let said = rows_said(&rows.iter().collect::<Vec<_>>(), NOW, 0, lang);
            assert_eq!(said.len(), every.len());
            for (text, kind) in said.iter().zip(every) {
                assert!(!lead_in_only([text.as_str()]), "{kind:?}: {text}");
                assert!(
                    !text.contains("found:") && !text.contains("gefunden:"),
                    "{text}"
                );
                assert!(text.ends_with('.'), "{text}");
                assert!(text.contains("Team"), "{text}");
                if kind != BotRowKind::Memory {
                    assert!(text.contains(noun_of(kind, lang)), "{kind:?}: {text}");
                }
            }
        }
        assert!(rows_said(&[&row(BotRowKind::Pool, " ")], NOW, 0, BotLang::En).is_empty());
    }
}
