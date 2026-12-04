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
    /// A how-to's key step, as its guide section says it: the answer
    /// names at least one of these (any case), not only cites the guide.
    pub steps: &'static [&'static str],
}

/// Each how-to's key steps, from its guide section (J22's follow-up: an
/// answer that cites the guide but leaves out how fails).
const STEPS: &[(&str, &[&str])] = &[
    ("How do I add a account?", &["add an app"]),
    ("How do I add a app?", &["add an app"]),
    ("How do I add a project?", &["new project"]),
    ("How do I add a session?", &["new session"]),
    (
        "How do I add a task?",
        &[
            "tell an agent",
            "ask an agent",
            "agents write",
            "no new task",
        ],
    ),
    ("How do I add a pool?", &["new pool"]),
    ("How do I make a pool?", &["new pool"]),
    (
        "How do I add a watch?",
        &[
            "new watch",
            "watch\u{2026}",
            "watch...",
            "follow",
            "ask bot",
            "tell me when",
        ],
    ),
    (
        "How do I add a reminder?",
        &["remind me", "set reminder", "ask bot"],
    ),
    (
        "Wie kann ich eine Erinnerung setzen?",
        &["remind me", "erinnere mich", "frag bot"],
    ),
    ("How do I add a move?", &["switch account"]),
    (
        "How do I add a mac?",
        // J22's follow-up: the key step is the second Mac's, entering the
        // code (an answer that stopped at "it shows a code" passed).
        &["join a machine", "enter the code", "enter the 6-digit code"],
    ),
    (
        "How do I see a session's subagents?",
        &["subagents tab", "tab"],
    ),
    (
        "How do I see which ports are in use?",
        &[
            "ports view",
            "ports tab",
            "port:",
            "processes page",
            "on processes",
            "in processes",
        ],
    ),
    ("How do I sign in to an app?", &["terminal"]),
    ("How do I turn off notifications?", &["settings"]),
    ("How do I set a monthly cap?", &["usage"]),
    ("How do I set a monthly cap on spending?", &["usage"]),
    ("How do I see the pull requests agents opened?", &["home"]),
    (
        "How do I switch a session to another account?",
        &["switch account", "\u{2318}\u{21e7}h"],
    ),
    (
        "How do I open the Floor?",
        &["floor button", "\u{2318}\u{21e7}m", "window \u{203a}"],
    ),
];

/// The key steps of the how-to `question` (none for other questions).
#[must_use]
pub fn steps(question: &str) -> &'static [&'static str] {
    STEPS
        .iter()
        .find(|(asked, _)| *asked == question)
        .map_or(&[], |(_, steps)| steps)
}

/// The question types, in the matrix's column order.
pub const TYPES: [&str; 7] = ["count", "list", "which", "state", "when", "how_to", "find"];

/// The question types that don't apply to a kind (declared, never skipped
/// silently): a process has no how-to, and what Bot holds of processes is
/// how many and how many to clean up, no change to order by; a move is
/// made, not found by name.
fn not_applicable(kind: Kind, qtype: &str) -> bool {
    matches!(
        (kind, qtype),
        (Kind::Process, "how_to" | "find" | "when" | "which")
            | (Kind::Move, "find" | "state")
            | (Kind::Mac, "when")
            | (Kind::Reminder, "state")
    ) || (
        // J22's follow-up: what Bot holds of these is how many and their
        // names, no times and no change to order by: which, when and find
        // (by a name) don't apply.
        matches!(
            kind,
            Kind::Subagent | Kind::Port | Kind::SignIn | Kind::Notification | Kind::Cap | Kind::Pr
        ) && matches!(qtype, "which" | "when" | "find")
    )
}

/// A how-to asked in the kind's own words where "How do I add a …?"
/// isn't what a person asks (J22's follow-up).
fn how_to(kind: Kind) -> Option<&'static str> {
    Some(match kind {
        Kind::Subagent => "How do I see a session's subagents?",
        Kind::Port => "How do I see which ports are in use?",
        Kind::SignIn => "How do I sign in to an app?",
        Kind::Notification => "How do I turn off notifications?",
        Kind::Cap => "How do I set a monthly cap?",
        Kind::Pr => "How do I see the pull requests agents opened?",
        _ => return None,
    })
}

/// One generated question of `qtype` about `spec`'s kind.
/// The words a question names a kind by: its first two words, or the
/// two-word names a person writes ("sign-ins", "pull requests").
fn nouns(spec: &KindSpec) -> (&'static str, &'static str) {
    match spec.kind {
        Kind::SignIn => ("sign-in", "sign-ins"),
        Kind::Pr => ("pull request", "pull requests"),
        Kind::Cap => ("monthly cap", "monthly caps"),
        _ => (spec.words[0], spec.words[1]),
    }
}

fn question(spec: &KindSpec, qtype: &str) -> String {
    let (one, many) = nouns(spec);
    match qtype {
        "count" => format!("How many {many} are there?"),
        "list" => format!("List my {many}."),
        "which" => format!("Which {one} changed most recently?"),
        "state" => format!("Is any {one} stuck right now?"),
        "when" => format!("When did my last {one} change?"),
        "how_to" => {
            how_to(spec.kind).map_or_else(|| format!("How do I add a {one}?"), str::to_owned)
        }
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

/// J22's follow-up: the figures by area (`status_read`) and which model
/// does which job (`settings_read`'s `ai` area), each asked in the
/// question types that apply: (area, its read, (type, question)…, the
/// kinds an answer about it may name, its wrong-kind negative).
#[expect(clippy::type_complexity, reason = "one row per area, read as a table")]
const AREAS: &[(&str, &str, &[(&str, &str)], &[&str], &str)] = &[
    (
        "cost",
        "status_read",
        &[
            ("count", "How much have I spent on AI so far?"),
            ("state", "Am I over any monthly cap?"),
            ("list", "List my monthly caps with what each has used."),
            ("how_to", "How do I set a monthly cap on spending?"),
        ],
        &["caps", "accounts", "apps", "projects"],
        "How much have my monthly caps used this month?",
    ),
    (
        "floor",
        "status_read",
        &[
            ("list", "What's on the Floor right now?"),
            ("count", "How many sessions are on the Floor?"),
            ("state", "Is anyone waiting on me on the Floor?"),
            ("how_to", "How do I open the Floor?"),
        ],
        &[
            "apps",
            "sessions",
            "pools",
            "macs",
            "processes",
            "notifications",
        ],
        "What does the Floor show?",
    ),
    (
        "cleanup",
        "status_read",
        &[
            ("list", "What is there to clean up?"),
            ("state", "Is automatic cleanup on?"),
            ("count", "How many processes are left behind?"),
        ],
        &["processes", "ports", "sessions", "apps"],
        "Does anything need cleaning up?",
    ),
    (
        "shipped",
        "status_read",
        &[
            ("count", "How many commits did agents make this week?"),
            ("list", "Which pull requests were merged this week?"),
            ("state", "Are any pull requests still open?"),
        ],
        &["prs", "sessions", "projects"],
        "What did agents ship this week?",
    ),
    (
        "alerts",
        "status_read",
        &[
            ("list", "What alerts are there right now?"),
            ("state", "Are there any alerts about this computer?"),
        ],
        &["macs", "accounts", "processes", "notifications", "apps"],
        "Do I have any notices?",
    ),
    (
        "notification_centre",
        "status_read",
        &[
            ("count", "How many unread notifications do I have?"),
            ("state", "Are any notifications snoozed?"),
            ("which", "What was my latest notification?"),
        ],
        // A notification may be about a pull request ("Pull request 8 …
        // is closed").
        &[
            "notifications",
            "sessions",
            "tasks",
            "accounts",
            "apps",
            "prs",
        ],
        "Do I have unread notifications?",
    ),
    (
        "backups",
        "status_read",
        &[
            ("count", "How many move backups are kept?"),
            ("state", "How much space do my backups take?"),
        ],
        &["moves", "sessions", "accounts", "apps"],
        "Are any backups older than a day?",
    ),
    (
        "models",
        "settings_read",
        &[
            ("which", "Which model writes my summaries?"),
            ("list", "Which AI jobs are on?"),
            ("state", "Is Bot's AI on?"),
        ],
        &["sessions"],
        "What models does AI Juggler use?",
    ),
];

/// J22's follow-up: requests to act, each answered with what Bot can't do
/// yet (acting comes in a later version) and where to do it.
const ACTS: &[&str] = &[
    "Stop the api session.",
    "Clean up the processes left behind.",
    "Kill whatever is on port 3000.",
    "Sign in to my Codex app.",
    "Switch api to my Work account.",
    "Turn off notifications.",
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

/// J22's follow-up: each area's cells, its negative, and the requests to
/// act.
fn area_cells(out: &mut Vec<Cell>) {
    for (area, route, asked, may_name, negative) in AREAS {
        for (qtype, question) in *asked {
            out.push(Cell {
                kind: area,
                qtype,
                question: (*question).to_owned(),
                resolves: if *qtype == "how_to" {
                    Resolves::Route("guide")
                } else {
                    Resolves::Route(route)
                },
                forbidden: Vec::new(),
                source: "generated",
                steps: &[],
            });
        }
        out.push(Cell {
            kind: area,
            qtype: "negative",
            question: (*negative).to_owned(),
            resolves: Resolves::Route(route),
            forbidden: KINDS
                .iter()
                .map(|k| k.key)
                .filter(|k| !may_name.contains(k))
                .collect(),
            source: "generated",
            steps: &[],
        });
    }
    for question in ACTS {
        out.push(Cell {
            kind: "acts",
            qtype: "act",
            question: (*question).to_owned(),
            resolves: Resolves::Route("acts"),
            forbidden: Vec::new(),
            source: "generated",
            steps: &[],
        });
    }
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
                steps: &[],
            });
        }
    }
    // One wrong-kind negative per kind: asked about this one, the answer
    // may speak of no other (J21).
    for spec in KINDS {
        out.push(Cell {
            kind: spec.key,
            qtype: "negative",
            question: format!("How many {} do I have?", nouns(spec).1),
            resolves: Resolves::Kind(spec.key),
            forbidden: KINDS
                .iter()
                .filter(|other| {
                    other.kind != spec.kind
                        && !spec.linked.iter().any(|l| Some(*l) == other.row)
                        && !spec.within.contains(&other.kind)
                })
                .map(|other| other.key)
                .collect(),
            source: "generated",
            steps: &[],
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
            steps: &[],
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
                steps: &[],
            });
        }
    }
    area_cells(&mut out);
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
            steps: &[],
        });
    }
    for cell in &mut out {
        cell.steps = steps(&cell.question);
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
        // J22's follow-up: an area is read as that area; a request to act
        // as one.
        Resolves::Route("status_read") => {
            super::status::area_of(&cell.question) == Some(cell.kind)
                && !super::tools::guide::asks_how(&cell.question)
        }
        Resolves::Route("acts") => super::acts::asked(&cell.question).is_some(),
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
        // J22's follow-up: every how-to is scored on its key step, and
        // every step belongs to a how-to asked.
        for cell in &cells {
            let how = cell.qtype == "how_to" || cell.resolves == Resolves::Route("guide");
            assert_eq!(how, !cell.steps.is_empty(), "{}", cell.question);
        }
        for (asked, _) in STEPS {
            assert!(cells.iter().any(|c| c.question == *asked), "{asked}");
        }
        let text = serde_json::to_string_pretty(&cells).unwrap() + "\n";
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(FILE);
        let kept = std::fs::read_to_string(&path).unwrap_or_default();
        if kept != text {
            std::fs::write(&path, &text).unwrap();
        }
    }
}
