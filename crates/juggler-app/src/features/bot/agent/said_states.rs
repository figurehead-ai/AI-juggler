//! 0.5.10 (run 8, 218: "which project is api in?" answered "The project
//! “api” is in the project named “api.” It is not working now, as it is
//! stuck." of a project whose one session asks the user): a plain reply's
//! state word held to the records it names. A plain reply returned before
//! `written::decide_parts`, so its states were never checked.
//!
//! Keyed on the records: a state said of the records a sentence names
//! (or, opening on "it", the sentence before it named) must be held by
//! one of them or the records in them (a project's sessions, a pool's
//! tasks, and the records sharing its name). Lenient by design: a state
//! any of those holds stands, a clause with a negation stands, and a
//! sentence naming no record is never judged here.

use crate::features::ai::tools::{RefTable, Row};
use crate::features::bot::check::{split_quotes, state_word, words};
use crate::features::bot::dto::BotRowKind;

/// The state words held here: each says how work stands now, in no other
/// sense ("open its page", "your answer", "finished its turn at 1:41").
const HELD: [&str; 6] = ["stuck", "blocked", "working", "waiting", "asks", "asking"];

/// The states that need the user, each waiting on them.
const NEEDS: [crate::features::bot::dto::BotState; 3] = [
    crate::features::bot::dto::BotState::Failed,
    crate::features::bot::dto::BotState::Limit,
    crate::features::bot::dto::BotState::Stuck,
];

/// A clause with one of these says what isn't so; it is left alone.
const NEGATION: [&str; 17] = [
    "not", "no", "never", "none", "nothing", "isn't", "aren't", "wasn't", "weren't", "neither",
    "nor", "without", "doesn't", "don't", "didn't", "hasn't", "haven't",
];

/// A title's first part ("api" of "api · started 2:20 AM").
fn first_part(title: &str) -> String {
    title
        .split(" \u{b7} ")
        .next()
        .unwrap_or(title)
        .trim()
        .to_lowercase()
}

/// `subject` and the records in them or sharing their name.
fn related<'r>(subject: &[Row], refs: &'r RefTable) -> Vec<&'r Row> {
    let names: Vec<String> = subject.iter().map(|r| first_part(&r.title)).collect();
    let titles: Vec<String> = subject.iter().map(|r| r.title.to_lowercase()).collect();
    let within = |of: Option<&String>| of.is_some_and(|name| titles.contains(&name.to_lowercase()));
    refs.rows()
        .filter(|row| {
            subject.iter().any(|s| s.kind == row.kind && s.id == row.id)
                || names.contains(&first_part(&row.title))
                || within(row.project.as_ref())
                || within(row.pool.as_ref())
                || within(row.app_label.as_ref())
        })
        .collect()
}

/// The first state word `sentences` say of the records they name that
/// none of those records, nor the records in them, holds now; `None`
/// when each is held or no sentence names a record. Each sentence comes
/// with the handles it cites.
pub(super) fn unheld(sentences: &[(String, Vec<String>)], refs: &RefTable) -> Option<String> {
    let mut subject: Vec<Row> = Vec::new();
    for (text, cites) in sentences {
        let named: Vec<Row> = cites
            .iter()
            .filter_map(|h| refs.row(h).cloned())
            .filter(|r| r.kind != BotRowKind::Memory)
            .collect();
        if !named.is_empty() {
            subject = named;
        } else if !crate::features::bot::agent::mend::leans_back(text) {
            subject.clear();
        }
        if subject.is_empty() {
            continue;
        }
        let held = related(&subject, refs);
        let (_, own) = split_quotes(text);
        let own = own
            .replace(" and ", ", ")
            .replace(" but ", ", ")
            .replace(" while ", ", ");
        for clause in own.split([',', ';', ':']) {
            let said = words(clause);
            // A clause of another kind than the records held ("2 tasks are
            // waiting" beside a session) is about records not named here.
            let other_kind = said.iter().any(|w| {
                super::super::counted::kind_of_noun(w)
                    .is_some_and(|kind| !held.iter().any(|r| r.kind == kind))
            });
            if other_kind || said.iter().any(|w| NEGATION.contains(&w.as_str())) {
                continue;
            }
            for word in said.iter().filter(|w| HELD.contains(&w.as_str())) {
                let Some(claim) = state_word(word) else {
                    continue;
                };
                // 0.5.10 (run 11, priya's world: "“sso-bug” is waiting on
                // you" of a session that failed, refused twice): a session
                // that needs the user (failed, at its limit, stuck) waits
                // on them, as the briefing's own facts say ("waits on the
                // user") and the Needs list shows it.
                let waits = matches!(word.as_str(), "waiting" | "waits");
                if !held.iter().any(|r| {
                    r.state
                        .is_some_and(|s| claim.contains(&s) || (waits && NEEDS.contains(&s)))
                }) {
                    return Some(word.clone());
                }
            }
        }
    }
    None
}

/// The words that say when a record last changed.
const CHANGED: [&str; 5] = ["since", "updated", "changed", "modified", "edited"];

/// 0.5.10 (run 8, 10: "Which app changed most recently?" ended on "The
/// account “Work” was updated since 2:01 AM today." of an Account with no
/// time of change): a sentence saying when the records it cites changed,
/// a clock time with it, where none of them keeps a time of change. A
/// provable fault, so the fallback drops the sentence too.
pub(super) fn untimed_change(text: &str, cites: &[String], refs: &RefTable) -> bool {
    let (_, own) = split_quotes(text);
    let said = words(&own);
    let clock = own
        .chars()
        .collect::<Vec<_>>()
        .windows(3)
        .any(|w| w[0].is_ascii_digit() && w[1] == ':' && w[2].is_ascii_digit());
    if !clock || !said.iter().any(|w| CHANGED.contains(&w.as_str())) {
        return false;
    }
    let rows: Vec<&Row> = cites.iter().filter_map(|h| refs.row(h)).collect();
    !rows.is_empty() && rows.iter().all(|r| r.at_ms.is_none())
}
