//! Bot v3 (principle 1: the model writes every answer): **the records a
//! run found, as handles, never as code's sentences.** When no draft of a
//! question passes, Bot shows the records it found as linked rows under
//! one neutral lead line (`super::resort`); code writes no sentence about
//! them. This module reads the handles out of the smart context's own
//! lines:
//!
//! - an asked kind's complete listing ("Every one of your tasks (read by
//!   code, complete: 3; …): “Tag the release” [r1], …"): every record it
//!   names (run 12: "List my tasks." showed 2 of the 3 tasks);
//! - a line the question or the screen points at ("project “web” [r2],
//!   …"): its record, when its kind is the one asked.
//!
//! It also knows a reply that says nothing but a lead-in.

use crate::features::ai::kinds::{self, Kind};
use crate::features::bot::check::{quote_segments, words};

/// The handle right after a name in our line ("[r1], ready" → `r1`).
fn handle_after(after: &str) -> Option<String> {
    let rest = after.trim_start().strip_prefix('[')?;
    let (handle, _) = rest.split_once(']')?;
    (handle.starts_with('r') && handle[1..].chars().all(|c| c.is_ascii_digit()) && handle.len() > 1)
        .then(|| handle.to_owned())
}

/// 0.5.10 (run 11, then run 12): the handles of a complete listing of a
/// kind in `asked` ("Every one of your tasks (read by code, complete: 3;
/// …): “Tag the release” [r1], ready, in pool “Release”, …"), in order;
/// a pool a task is in is no record of the list. `None` for any other
/// line.
#[must_use]
pub fn listing(line: &str, asked: &[Kind]) -> Option<Vec<String>> {
    let rest = line
        .trim_start_matches("- ")
        .strip_prefix("Every one of your ")?;
    let (noun, rest) = rest.split_once(" (read by code, complete: ")?;
    // The listing's noun is the kind's own ("paired computers"), else a
    // word naming it.
    kinds::KINDS
        .iter()
        .find(|s| [s.en.0, s.en.1, s.de.0, s.de.1].contains(&noun))
        .map(|s| s.kind)
        .or_else(|| kinds::named(&words(noun)).first().copied())
        .filter(|k| asked.contains(k))?;
    let (_, body) = rest.split_once("): ")?;
    let first = body.split("; ").next().unwrap_or_default();
    let mut handles = Vec::new();
    let mut before = String::new();
    for (name, after) in quote_segments(first) {
        if name.is_some() && !before.trim_end().ends_with(" pool") {
            handles.extend(handle_after(&after));
        }
        before = after;
    }
    Some(handles)
}

/// The handle of a smart-context line pointed at by the question or the
/// screen ("project “web” [r2], its 1 session: … (why: named in your
/// question)") when its kind is one `asked` names (any, when none is
/// asked); `None` for any other line, or one whose record has no handle.
#[must_use]
pub fn pointed(line: &str, asked: &[Kind]) -> Option<String> {
    let line = line.trim_start_matches("- ");
    let segments = quote_segments(line);
    let (_, head) = segments.first()?;
    let (Some(_), after) = segments.get(1)? else {
        return None;
    };
    let kind = kinds::named(&words(head)).first().copied()?;
    if !asked.is_empty() && !asked.contains(&kind) {
        return None;
    }
    handle_after(after)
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

    /// Run 12: every task of the listing, never the pool it is in.
    #[test]
    fn every_listed_task_is_found_never_its_pool() {
        assert_eq!(
            listing(TASKS, &[Kind::Task]).unwrap_or_default(),
            ["r1", "r2", "r3"]
        );
        // Another kind's listing finds nothing for tasks.
        assert!(listing(APPS, &[Kind::Task]).is_none());
        assert_eq!(listing(POOLS, &[Kind::Pool]).unwrap_or_default().len(), 5);
        // A listing with no handles (Apps) or no records finds none.
        assert_eq!(listing(APPS, &[Kind::App]), Some(Vec::new()));
        assert_eq!(listing(MACS, &[Kind::Mac]), Some(Vec::new()));
    }

    #[test]
    fn a_pointed_line_is_found_for_the_asked_kind() {
        let line = "- project \u{201c}web\u{201d} [r2], its 1 session: \u{201c}web \u{b7} started 1:19 PM\u{201d} [r1] working, 1 of its sessions working now (why: named in your question)";
        assert_eq!(pointed(line, &[Kind::App]), None);
        assert_eq!(pointed(line, &[Kind::Project]).as_deref(), Some("r2"));
        assert!(pointed(line, &[]).is_some());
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
}
