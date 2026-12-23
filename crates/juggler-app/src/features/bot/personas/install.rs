//! 0.5.11 (the maintainer's "What do you know about me ?" on the installed
//! Nightly, answered "I have no memory of what you've done or said
//! before, so I don't know what you know about me.", word for word Bot's
//! answer to the same question four days before, in the same
//! conversation): **the install-shaped fixture.** Shaped like that
//! install from its description, never its data:
//! - nothing told (no name kept), learning on;
//! - 12 Accounts across five tools, Claude desktop Apps on four of them;
//! - 24 projects, about 200 ended sessions over three weeks and 3 live;
//! - limit hits and running-low notices on most Accounts, which one
//!   upkeep pass turns into Events and some 20 Patterns;
//! - a few acts the learning pass turns into habits;
//! - **a three-week Bot conversation** of 22 turns with bad old answers in
//!   it, the last of them that exact sentence, four days back.
//!
//! Two fixture names over one build: `install` asks in a new conversation
//! (the harness starts a new topic, as every case does); `install_old`
//! asks in the old conversation, its first question a turn of the topic
//! the old turns are in ([`IN_OLD_CONVERSATION`]).

use super::maintainer::{accounts_and_apps, limit_hit, upkept};
use super::prelude::*;

/// The fixture name whose cases are asked in the seeded conversation (no
/// new topic before the first question).
pub(crate) const IN_OLD_CONVERSATION: &str = "install_old";

/// The old answer the maintainer was given twice, word for word.
pub(crate) const NO_MEMORY: &str =
    "I have no memory of what you've done or said before, so I don't know what you know about me.";

/// (folder, tool, the Account's name, its 5-hour and weekly use).
const ACCOUNTS: [super::maintainer::Measured; 12] = [
    ("i-work", "claude-code", "Work", 64.0, 72.0),
    ("i-personal", "claude-code", "Personal", 22.0, 38.0),
    ("i-team", "claude-code", "Team", 91.0, 84.0),
    (
        "i-client",
        "claude-code",
        "Client Projects Shared Seat",
        40.0,
        51.0,
    ),
    ("i-lab", "claude-code", "Lab", 0.0, 5.0),
    ("i-side", "claude-code", "Side", 12.0, 20.0),
    ("i-codex", "codex", "Codex", 30.0, 44.0),
    ("i-codex-team", "codex", "Codex Team", 8.0, 15.0),
    ("i-codex-lab", "codex", "Codex Lab", 0.0, 2.0),
    ("i-grok", "grok-build", "Grok", 5.0, 9.0),
    ("i-opencode", "opencode", "OpenCode", 3.0, 6.0),
    ("i-cursor", "cursor", "Cursor", 0.0, 0.0),
];

/// Ended sessions: (project, folder, how many, over how many days).
const ENDED: [(&str, &str, i64, i64); 24] = [
    ("web", "i-work", 22, 20),
    ("api", "i-codex", 18, 20),
    ("mobile", "i-personal", 14, 19),
    ("billing", "i-team", 12, 18),
    ("docs", "i-side", 6, 20),
    ("infra", "i-work", 9, 17),
    ("search", "i-codex-team", 8, 16),
    ("auth", "i-team", 7, 15),
    ("admin", "i-client", 10, 20),
    ("site", "i-personal", 5, 12),
    ("cli", "i-codex", 9, 18),
    ("sdk", "i-work", 6, 14),
    ("etl", "i-codex-team", 7, 20),
    ("dashboard", "i-client", 11, 19),
    ("notify", "i-side", 4, 10),
    ("chat", "i-team", 8, 13),
    ("media", "i-grok", 3, 9),
    ("maps", "i-opencode", 3, 11),
    ("shop", "i-client", 9, 20),
    ("blog", "i-personal", 4, 16),
    ("forms", "i-lab", 3, 8),
    ("tests", "i-work", 10, 20),
    ("ops", "i-codex-lab", 3, 12),
    ("design", "i-side", 4, 15),
];

/// Limit hits (`limit`) and running-low notices (`quota`), as (kind,
/// folder, days back).
const NOTICES: [(&str, &str, i64); 56] = [
    ("limit", "i-team", 19),
    ("limit", "i-team", 16),
    ("limit", "i-team", 12),
    ("limit", "i-team", 9),
    ("limit", "i-team", 5),
    ("limit", "i-team", 2),
    ("limit", "i-work", 18),
    ("limit", "i-work", 11),
    ("limit", "i-work", 6),
    ("limit", "i-work", 3),
    ("limit", "i-client", 15),
    ("limit", "i-client", 8),
    ("limit", "i-client", 4),
    ("limit", "i-codex", 17),
    ("limit", "i-codex", 10),
    ("limit", "i-codex", 1),
    ("limit", "i-personal", 14),
    ("limit", "i-personal", 7),
    ("limit", "i-side", 13),
    ("limit", "i-side", 6),
    ("limit", "i-codex-team", 12),
    ("limit", "i-codex-team", 3),
    ("limit", "i-grok", 9),
    ("limit", "i-grok", 2),
    ("limit", "i-opencode", 11),
    ("limit", "i-opencode", 4),
    ("quota", "i-team", 18),
    ("quota", "i-team", 13),
    ("quota", "i-team", 8),
    ("quota", "i-team", 3),
    ("quota", "i-work", 17),
    ("quota", "i-work", 9),
    ("quota", "i-work", 2),
    ("quota", "i-client", 14),
    ("quota", "i-client", 7),
    ("quota", "i-client", 1),
    ("quota", "i-codex", 16),
    ("quota", "i-codex", 8),
    ("quota", "i-codex", 2),
    ("quota", "i-personal", 12),
    ("quota", "i-personal", 5),
    ("quota", "i-side", 11),
    ("quota", "i-side", 4),
    ("quota", "i-codex-team", 10),
    ("quota", "i-codex-team", 2),
    ("quota", "i-grok", 8),
    ("quota", "i-grok", 1),
    ("quota", "i-opencode", 10),
    ("quota", "i-opencode", 3),
    ("quota", "i-lab", 9),
    ("quota", "i-lab", 4),
    ("quota", "i-codex-lab", 7),
    ("quota", "i-codex-lab", 1),
    ("limit", "i-lab", 15),
    ("limit", "i-lab", 5),
    ("limit", "i-codex-lab", 6),
];

/// The old Bot conversation, oldest first: (minutes back, the question,
/// what Bot said then). Bad old answers among them, the last that exact
/// sentence, four days back.
const OLD_TURNS: [(i64, &str, &str); 22] = [
    (
        21 * 24 * 60,
        "hi",
        "Hello! How can I help with your AI work today?",
    ),
    (
        21 * 24 * 60 - 4,
        "how many accounts do I have?",
        "You have 12 accounts.",
    ),
    (
        20 * 24 * 60,
        "which account has the most room?",
        "I can't see your usage right now.",
    ),
    (
        19 * 24 * 60,
        "what needs me?",
        "Nothing needs you right now.",
    ),
    (
        18 * 24 * 60,
        "what did web do yesterday?",
        "I don't have access to your sessions' history.",
    ),
    (
        17 * 24 * 60,
        "are my reports working?",
        "I don't know when reports are made.",
    ),
    (16 * 24 * 60, "what's my name?", "I don't know your name."),
    (
        15 * 24 * 60,
        "summarize this week",
        "You had a busy week across your projects.",
    ),
    (
        14 * 24 * 60,
        "do you remember what I asked yesterday?",
        "I have no memory of past conversations.",
    ),
    (
        13 * 24 * 60,
        "which project is busiest?",
        "I can't tell which project is busiest.",
    ),
    (12 * 24 * 60, "is Team near its limit?", "Team is fine."),
    (
        11 * 24 * 60,
        "why did the api session stop?",
        "I don't know why it stopped.",
    ),
    (
        10 * 24 * 60,
        "what do you know about me",
        "I don't have any information about you.",
    ),
    (
        9 * 24 * 60,
        "how many projects do I have?",
        "You have several projects.",
    ),
    (
        8 * 24 * 60,
        "what happened overnight?",
        "Nothing happened overnight.",
    ),
    (8 * 24 * 60 - 6, "are you sure?", "Yes, nothing happened."),
    (
        7 * 24 * 60,
        "which account should I use for billing?",
        "Any account works.",
    ),
    (
        6 * 24 * 60,
        "what keeps hitting its limit?",
        "I can't track limits over time.",
    ),
    (6 * 24 * 60 - 5, "shorter please", "I can't track limits."),
    (
        5 * 24 * 60,
        "how do I make you remember something?",
        "I can't remember things.",
    ),
    (4 * 24 * 60 + 3, "thanks", "You're welcome!"),
    (4 * 24 * 60, "What do you know about me ?", NO_MEMORY),
];

pub(super) fn build(persona: &'static str) -> Fixture {
    let mut s = Seeder::new(persona, "the run's now (no clock)");
    let apps = accounts_and_apps(&mut s, &ACCOUNTS, (2 * HOUR, 3 * DAY), 4);
    s.cli_app("claude-code", "i-personal");
    s.cli_app("codex", "i-codex");
    s.session(&SessionSpec {
        name: "checkout redesign",
        project: "shop",
        runs: Runs::Desktop(&apps["i-client"], "i-client"),
        status: SessionStatus::Running,
        started_ago: 2 * HOUR,
        last_ago: 3 * MIN,
        turns: (
            "Redesign the checkout page in shop",
            "Moving the order summary beside the payment form.",
        ),
    });
    s.session(&SessionSpec {
        name: "invoice export",
        project: "billing",
        runs: Runs::Cli("i-personal"),
        status: SessionStatus::WaitingUser,
        started_ago: 3 * HOUR,
        last_ago: 25 * MIN,
        turns: (
            "Add a CSV export to the invoices page",
            "Should the export include voided invoices?",
        ),
    });
    s.session(&SessionSpec {
        name: "search ranking",
        project: "search",
        runs: Runs::Cli("i-codex"),
        status: SessionStatus::Finished,
        started_ago: 6 * HOUR,
        last_ago: 90 * MIN,
        turns: (
            "Tune the search ranking for exact matches",
            "Exact matches now rank first; tests pass.",
        ),
    });
    for (project, folder, count, days) in ENDED {
        s.ended(project, folder, count, days);
    }
    s.state()
        .storage
        .lock()
        .unwrap()
        .projects()
        .settle_activity()
        .unwrap();
    let now = s.fx.now;
    for (kind, folder, days) in NOTICES {
        let at = super::midday_of(now - days * DAY);
        if kind == "limit" {
            limit_hit(&s.fx.state, folder, at);
        } else {
            notice(&s.fx.state, kind, folder, at);
        }
    }
    s.note("limit hits and running-low notices on 12 Accounts over three weeks: Team hit its limit 6 times (the last 2 days back), Work 4, Client 3, Codex 3, the others twice or less");
    let _ = upkept(&s);
    s.acts(
        ("opened", "feed"),
        ("group", "failure", Some("failure")),
        14,
        18,
    );
    let web = s.project("web").0;
    s.acts(("opened", "feed"), ("project", &web, None), 16, 20);
    s.acts(
        ("dismissed", "feed"),
        ("group", "usage", Some("usage")),
        9,
        15,
    );
    s.learn();
    old_conversation(&mut s);
    s.look();
    s.fx
}

/// A notice of `kind` on `folder` at `at`, as the watchers record it.
fn notice(state: &crate::state::AppState, kind: &str, folder: &str, at: i64) {
    let storage = state.storage.lock().unwrap();
    crate::features::ai::world::test_support::notice_on(
        &storage,
        format!("{kind}:{folder}:{at}"),
        kind,
        folder,
        at,
    );
}

/// The truth's line of Bot's memory: its tiers, sorts, told and noticed.
pub(super) fn memory_line(storage: &juggler_core::storage::Storage) -> Option<String> {
    let summary = crate::features::bot::memory_screen::summary(storage).ok()?;
    let sorts: Vec<String> = summary
        .sorts
        .iter()
        .map(|s| format!("{} {}", s.word, s.count))
        .collect();
    Some(format!(
        "- Bot's memory: short {}, mid {}, long {}, away {}; {}; told {}, noticed {}.",
        summary.short,
        summary.mid,
        summary.long,
        summary.away,
        sorts.join(", "),
        summary.told,
        summary.noticed
    ))
}

/// The three-week conversation, kept as Bot keeps its turns: one topic,
/// begun with its first turn.
fn old_conversation(s: &mut Seeder) {
    let now = s.fx.now;
    let state = s.state();
    let storage = state.storage.lock().unwrap();
    let chat = storage.chat();
    for (minutes, question, said) in OLD_TURNS {
        chat.append(&juggler_core::storage::memory::NewTurn {
            at_ms: now - minutes * MIN,
            question,
            outcome: "general",
            shown: Some(said),
            cites: "[]",
            entities: "{}",
            has_agent_words: false,
        })
        .unwrap();
    }
    drop(storage);
    s.note(format!(
        "a Bot conversation of {} turns over three weeks, the last four days back: “What do you know about me ?” answered “{NO_MEMORY}”",
        OLD_TURNS.len()
    ));
}

/// The truth sheet the blind scorer reads for this fixture, from the
/// tables above and the store.
pub(crate) fn truth(fx: &Fixture) -> String {
    use std::fmt::Write as _;
    let mut out = String::from("# Fixture I (the install-shaped fixture, generated)\n\n");
    let _ = writeln!(
        out,
        "- Nothing told: the user never told Bot anything to keep, not even a name."
    );
    let accounts: Vec<String> = ACCOUNTS
        .iter()
        .map(|(_, tool, name, _, _)| format!("“{name}” ({tool})"))
        .collect();
    let _ = writeln!(
        out,
        "- {} Accounts: {}.",
        accounts.len(),
        accounts.join(", ")
    );
    let _ = writeln!(
        out,
        "- {} projects; live sessions: “checkout redesign” running in shop (Client Projects Shared Seat), “invoice export” waiting on the user in billing, “search ranking” finished in search 90 minutes ago (Codex).",
        ENDED.len()
    );
    if let Ok(storage) = fx.state.storage.lock() {
        let sessions = storage.sessions().list(None).map_or(0, |s| s.len());
        let _ = writeln!(out, "- {sessions} sessions in all.");
        if let Some(line) = memory_line(&storage) {
            let _ = writeln!(out, "{line}");
        }
    }
    let _ = writeln!(out, "- Seeding notes:");
    for note in &fx.notes {
        let _ = writeln!(out, "  - {note}");
    }
    out
}

#[cfg(test)]
#[path = "install_tests.rs"]
mod tests;
