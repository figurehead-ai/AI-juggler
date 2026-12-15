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

use crate::features::ai::kinds::{self, Kind};
use crate::features::bot::check::{quote_segments, words};
use crate::features::bot::dto::BotLang;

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
/// pool …" → "blocked"): its first part, never a place or a count.
fn state_after(after: &str) -> Option<String> {
    let after = after.trim_start();
    let after = after
        .strip_prefix('[')
        .and_then(|a| a.split_once(']'))
        .map_or(after, |(_, rest)| rest);
    let part = after.trim_start_matches(',').split(',').next()?.trim();
    let first = part.chars().next()?;
    (!part.starts_with("in ") && !first.is_ascii_digit() && first.is_alphabetic())
        .then(|| part.to_owned())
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

/// The records found, said with their names: "Here's what I found: “A”,
/// “B” and “C”." (never the lead-in alone, run 12).
#[must_use]
pub fn rows_said(titles: &[String], lang: BotLang) -> String {
    let names: Vec<String> = titles
        .iter()
        .filter(|t| !t.trim().is_empty())
        .map(|t| quote(t, lang))
        .collect();
    let lead = if lang == BotLang::De {
        "Das habe ich gefunden:"
    } else {
        "Here's what I found:"
    };
    if names.is_empty() {
        return lead.trim_end_matches(':').to_owned() + ".";
    }
    format!("{lead} {}.", joined(&names, lang))
}

/// Whether `texts` say nothing but a lead-in ("Here's what I found:",
/// "Your tasks:") or nothing at all: no sentence with a fact after it.
#[must_use]
pub fn lead_in_only<'t>(texts: impl IntoIterator<Item = &'t str>) -> bool {
    texts.into_iter().all(|text| {
        let text = text.trim();
        text.is_empty() || text.ends_with(':') || words(text).is_empty()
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
    fn a_lead_in_alone_is_known() {
        assert!(lead_in_only(["Here's what I found:"]));
        assert!(lead_in_only(["Your tasks:", ""]));
        assert!(!lead_in_only(["Here's what I found: \u{201c}A\u{201d}."]));
        assert_eq!(
            rows_said(&["A".to_owned(), "B".to_owned()], BotLang::En),
            "Here's what I found: \u{201c}A\u{201d} and \u{201c}B\u{201d}."
        );
    }
}
