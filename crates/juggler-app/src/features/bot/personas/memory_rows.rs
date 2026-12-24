//! Bot memory v2's must-pass rows (0.5.10, AJ-E3888, `bot-memory-v2.md`
//! §11), read from their own file
//! (`docs/qa/bot-personas/must-pass-memory.md`), verbatim, beside
//! `must-pass.md`: the standing bank grows by them (set `memory`), and
//! never shrinks.
//!
//! Offline, by code (the pipeline's half of D-188, before any model
//! writes a word): each row on its fixture and screen gets Bot's first
//! request through the real turn (a fake model reads it), and the context
//! it carries must hold every fact the answer needs (in one record's own
//! line: the named subject with its count and dates) and no claim the row
//! forbids (a made-up dog, Grok's limit hits, "A account", Personal as
//! the current usual Account). The model's half is the real-model run's
//! (`real_model_memory_tests`), judged by the blind scorer.

use super::bank::{Case, Screen};

pub(crate) const ROWS: &str =
    include_str!("../../../../../../docs/qa/bot-personas/must-pass-memory.md");

/// The fixture a row's word names ("Maintainer", "Sam").
fn fixture_of(word: &str) -> Option<&'static str> {
    match word.trim().to_lowercase().as_str() {
        "maintainer" => Some("maintainer"),
        "sam" => Some("sam"),
        "install" => Some("install"),
        "install (old conversation)" => Some(super::install::IN_OLD_CONVERSATION),
        _ => None,
    }
}

/// The rows as cases: each on each fixture and screen its cell names;
/// one asked "(right after Vn)" gets Vn's turns first, in its topic.
#[must_use]
pub(crate) fn cases() -> Vec<Case> {
    let mut turns_of: Vec<(String, Vec<String>)> = Vec::new();
    let mut out = Vec::new();
    for row in ROWS.lines().filter_map(super::bank::cells) {
        let [id, question, places, rest @ ..] = row.as_slice() else {
            continue;
        };
        if !id.starts_with('V') || id[1..].parse::<u32>().is_err() {
            continue;
        }
        let mut turns = Vec::new();
        let asked = match question.split_once(" (right after ") {
            Some((asked, before)) => {
                let before = before.trim_end_matches(')');
                if let Some((_, earlier)) = turns_of.iter().find(|(i, _)| i == before) {
                    turns.extend(earlier.iter().cloned());
                }
                asked
            }
            None => question.as_str(),
        };
        turns.push(asked.trim().to_owned());
        turns_of.push((id.clone(), turns.clone()));
        for part in places.split(". ") {
            let Some((who, screens)) = part.split_once(" \u{b7} ") else {
                continue;
            };
            let Some(persona) = fixture_of(who) else {
                continue;
            };
            for screen in screens.split(',') {
                out.push(Case {
                    set: "memory",
                    id: id.clone(),
                    persona,
                    screen: Screen::parse(screen),
                    turns: turns.clone(),
                    stored: None,
                    key: Some(super::bank::Key::of(id, rest, &[])),
                });
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "memory_rows_tests.rs"]
mod tests;
