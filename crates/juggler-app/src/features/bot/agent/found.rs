//! Bot v3 (principle 1: the model writes every answer): **the records a
//! run found, as handles, never as code's sentences.** When no draft of a
//! question passes, Bot shows the records it found as linked rows under
//! one neutral lead line (`super::resort`); code writes no sentence about
//! them. This module reads the handle out of a smart context line the
//! question or the screen points at ("project “web” [r2], …"): its
//! record, when its kind is one the run's own calls asked for. 0.5.11 (no
//! keyword routing): no kind's listing is in the context any more.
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
    "here's", "here", "is", "are", "they", "these", "what", "i", "found", "your", "the", "and",
    "das", "habe", "ich", "gefunden", "und", "deine",
];

/// Whether `text` is a lead-in over bare names and nothing else: "Here's
/// what I found: “Grok”." (run 13) says no fact about them.
pub(super) fn bare_names(text: &str) -> bool {
    let segments = quote_segments(text);
    // 0.5.11 (the gate's 0.5.73 run, must 29: Bot quoting its own last
    // report, "“Team is near its weekly limit.”", was dropped as a bare
    // name): a quote holding a whole sentence is something said.
    if segments
        .iter()
        .filter_map(|(quoted, _)| quoted.as_deref())
        .any(said_sentence)
    {
        return false;
    }
    let named = segments.iter().any(|(quoted, _)| quoted.is_some());
    let own = segments
        .iter()
        .map(|(_, own)| own.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    named && words(&own).iter().all(|w| LEAD.contains(&w.as_str()))
}

/// Whether a quote holds a whole sentence: three words or more, ended by
/// its own stop.
fn said_sentence(quoted: &str) -> bool {
    let quoted = quoted.trim();
    quoted.ends_with(['.', '!', '?']) && words(quoted).len() >= 3
}

/// Whether `text` is only lead words ("Here they are:"), saying no fact.
#[must_use]
pub fn only_lead_words(text: &str) -> bool {
    words(text).iter().all(|w| LEAD.contains(&w.as_str()))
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
        // 0.5.11 (the gate's 0.5.73 run, must 29): a quoted sentence is
        // something said, never a bare name.
        assert!(!lead_in_only([
            "\u{201c}Team is near its weekly limit.\u{201d}"
        ]));
        assert!(!lead_in_only([
            "Here's what I found: \u{201c}The deploy finished at noon.\u{201d}"
        ]));
        assert!(!lead_in_only(["\u{201c}web\u{201d} is working."]));
        assert!(!lead_in_only(["The newest is \u{201c}api\u{201d}."]));
        assert!(!lead_in_only([
            "You have 2 projects: \u{201c}api\u{201d} and \u{201c}web\u{201d}."
        ]));
    }
}
