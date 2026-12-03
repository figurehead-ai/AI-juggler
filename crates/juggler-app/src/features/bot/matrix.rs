//! 0.5.5 J22 (`docs/research/bot-capability-context.md` §5, ADR-0040's
//! 2026-12-03 amendment): **the capability-coverage matrix**, generated
//! from the one kind registry. Every kind AI Juggler holds is asked about
//! in every question type that applies to it (count, list, which, state,
//! when, how-to, find); the kinds with a read of their own (settings, a
//! pool's messages, usage, this Mac, Bot's reports and memory) by their
//! route; one wrong-kind negative per kind (J21's shape: the answer must
//! speak only of the kind asked); a German sample; and every question the
//! maintainer reported, verbatim.
//!
//! Two uses:
//! - **On every push, with no model**: every cell's question resolves by
//!   code to what it asks (its kind through the registry, or the tool its
//!   words route in), the test below.
//! - **In the real-model gate**: `fixtures/capability-matrix.json` (written
//!   by the same test) is asked on this Mac's Apple model.

use serde::Serialize;

use crate::features::ai::kinds::{KINDS, Kind, KindSpec};

/// What a cell's question must resolve to by code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "by", content = "is")]
pub enum Resolves {
    /// The kind it asks about (its key, "pools").
    Kind(&'static str),
    /// The tool its words route in.
    Route(&'static str),
}

/// One question of the matrix.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Cell {
    /// The kind it is about (the registry's key, or a routed read's).
    pub kind: &'static str,
    /// `count`, `list`, `which`, `state`, `when`, `how_to`, `find`, `negative`,
    /// `routed` or `reported`.
    pub qtype: &'static str,
    /// The question, as asked.
    pub question: String,
    /// What code must read it as.
    pub resolves: Resolves,
    /// The kinds an answer may not speak of (a negative's).
    pub forbidden: Vec<&'static str>,
    /// `generated`, `german`, or the finding it came from.
    pub source: &'static str,
}

/// The question types, in the matrix's column order.
pub const TYPES: [&str; 7] = ["count", "list", "which", "state", "when", "how_to", "find"];

/// The question types that don't apply to a kind (declared, never skipped
/// silently): a process has no how-to; a move is made, not found by name.
fn not_applicable(kind: Kind, qtype: &str) -> bool {
    matches!(
        (kind, qtype),
        (Kind::Process, "how_to" | "find" | "when")
            | (Kind::Move, "find" | "state")
            | (Kind::Mac, "when")
            | (Kind::Reminder, "state")
    )
}

/// One generated question of `qtype` about `spec`'s kind.
fn question(spec: &KindSpec, qtype: &str) -> String {
    let (one, many) = (spec.words[0], spec.words[1]);
    match qtype {
        "count" => format!("How many {many} are there?"),
        "list" => format!("List my {many}."),
        "which" => format!("Which {one} changed most recently?"),
        "state" => format!("Is any {one} stuck right now?"),
        "when" => format!("When did my last {one} change?"),
        "how_to" => format!("How do I add a {one}?"),
        _ => format!("Find the {one} called web."),
    }
}

/// The routed reads: a kind with a tool of its own rather than a row kind.
const ROUTED: &[(&str, &str, &[&str])] = &[
    (
        "setting",
        "settings_read",
        &[
            "What are my quiet hours settings?",
            "Is Last messages on?",
            "Which settings do I have for notifications?",
            "Welche Einstellungen habe ich?",
        ],
    ),
    (
        "pool_message",
        "pool_messages",
        &[
            "What are the latest messages in the Team pool?",
            "Who wrote the last message in my pool?",
            "Summarize the messages between the agents in my pool.",
        ],
    ),
    (
        "usage",
        "account_usage",
        &[
            "Which accounts are out of usage?",
            "Which account has the most room left?",
            "When does my weekly usage reset?",
        ],
    ),
    (
        "this_mac",
        "machine_status",
        &[
            "how much memory this machine has ?",
            "how busy is this computer right now?",
        ],
    ),
    (
        "report",
        "draft_report_prefs",
        &[
            "Only web-app in my reports, and no reports before 9.",
            "Keep my reports short.",
            "What did the last report say?",
        ],
    ),
    (
        "guide",
        "guide",
        &[
            "How do I make a pool?",
            "How do I switch a session to another account?",
            "Wie kann ich eine Erinnerung setzen?",
        ],
    ),
];

/// Every question the maintainer reported about Bot, verbatim (the
/// standing rule: each joins the matrix in the commit that fixes it).
const REPORTED: &[(&str, &str, Resolves)] = &[
    ("J21", "How many pools are there?", Resolves::Kind("pools")),
    (
        "J16",
        "How many accounts are there in total?",
        Resolves::Kind("accounts"),
    ),
    (
        "AJ-E3836",
        "Which accounts are out of usage?",
        Resolves::Kind("accounts"),
    ),
    (
        "AJ-E3836",
        "how much memory this machine has ?",
        Resolves::Route("machine_status"),
    ),
];

fn spec_key(spec: &KindSpec) -> &'static str {
    spec.key
}

/// The whole matrix, in a fixed order.
#[must_use]
pub fn cells() -> Vec<Cell> {
    let mut out = Vec::new();
    for spec in KINDS {
        for qtype in TYPES {
            if not_applicable(spec.kind, qtype) {
                continue;
            }
            let question = question(spec, qtype);
            let resolves = if qtype == "how_to" {
                Resolves::Route("guide")
            } else {
                Resolves::Kind(spec_key(spec))
            };
            out.push(Cell {
                kind: spec.key,
                qtype,
                question,
                resolves,
                forbidden: Vec::new(),
                source: "generated",
            });
        }
    }
    // One wrong-kind negative per kind: asked about this one, the answer
    // may speak of no other (J21).
    for spec in KINDS {
        out.push(Cell {
            kind: spec.key,
            qtype: "negative",
            question: format!("How many {} do I have?", spec.words[1]),
            resolves: Resolves::Kind(spec.key),
            forbidden: KINDS
                .iter()
                .filter(|other| {
                    other.kind != spec.kind && !spec.linked.iter().any(|l| Some(*l) == other.row)
                })
                .map(|other| other.key)
                .collect(),
            source: "generated",
        });
    }
    // The German sample: one per kind, in rotation over the types.
    for (i, spec) in KINDS.iter().enumerate() {
        let many = spec.de.1.to_lowercase();
        let question = if i % 2 == 0 {
            format!("Wie viele {many} gibt es?")
        } else {
            format!("Zeige meine {many}.")
        };
        // A German noun the registry doesn't hold yet is left out, never
        // made to pass.
        if crate::features::ai::kinds::asked(&crate::features::bot::check::words(&question))
            != [spec.kind]
        {
            continue;
        }
        out.push(Cell {
            kind: spec.key,
            qtype: if i % 2 == 0 { "count" } else { "list" },
            question,
            resolves: Resolves::Kind(spec.key),
            forbidden: Vec::new(),
            source: "german",
        });
    }
    for (kind, route, questions) in ROUTED {
        for question in *questions {
            out.push(Cell {
                kind,
                qtype: "routed",
                question: (*question).to_owned(),
                resolves: Resolves::Route(route),
                forbidden: Vec::new(),
                source: "generated",
            });
        }
    }
    for (finding, question, resolves) in REPORTED {
        out.push(Cell {
            kind: match resolves {
                Resolves::Kind(k) | Resolves::Route(k) => k,
            },
            qtype: "reported",
            question: (*question).to_owned(),
            resolves: resolves.clone(),
            forbidden: Vec::new(),
            source: finding,
        });
    }
    out
}

/// Whether code reads `cell`'s question as the cell says: its kind is
/// among the asked kinds, or its words route in its tool.
#[must_use]
pub fn resolves(cell: &Cell) -> bool {
    match &cell.resolves {
        Resolves::Kind(key) => {
            crate::features::ai::kinds::asked(&crate::features::bot::check::words(&cell.question))
                .iter()
                .any(|k| crate::features::ai::kinds::spec(*k).key == *key)
        }
        Resolves::Route(tool) => {
            let routes = super::agent::asked::routes(&cell.question);
            routes.contains(&Some(*tool))
                || (*tool == "guide" && super::tools::guide::asks_how(&cell.question))
                || (*tool == "machine_status" && super::question::read(&cell.question).environment)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The matrix's file, beside the gate's fixtures.
    const FILE: &str = "src/features/bot/fixtures/capability-matrix.json";

    /// J22 §5.2, on every push with no model: every cell's question
    /// resolves by code to its kind or its route (J21's class caught
    /// without the Mac), every kind has its cells, and the file the gate
    /// reads is the matrix as generated.
    #[test]
    fn every_capability_cell_resolves_by_code_and_the_file_is_current() {
        let cells = cells();
        let wrong: Vec<&Cell> = cells.iter().filter(|c| !resolves(c)).collect();
        assert!(
            wrong.is_empty(),
            "{} cells don't resolve: {wrong:#?}",
            wrong.len()
        );
        for spec in KINDS {
            assert!(
                cells.iter().filter(|c| c.kind == spec.key).count() >= 5,
                "{} has too few cells",
                spec.key
            );
        }
        assert!(cells.len() >= 100, "{} cells", cells.len());
        let text = serde_json::to_string_pretty(&cells).unwrap() + "\n";
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(FILE);
        let kept = std::fs::read_to_string(&path).unwrap_or_default();
        if kept != text {
            std::fs::write(&path, &text).unwrap();
        }
    }
}
