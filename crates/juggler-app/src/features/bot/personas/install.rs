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
    storage
        .notices()
        .record(
            &juggler_core::storage::NewNotice {
                key: format!("{kind}:{folder}:{at}"),
                kind: kind.to_owned(),
                origin: "app".to_owned(),
                title: "a generic line".to_owned(),
                data: format!(r#"{{"target": {{"account_id": "{folder}"}}}}"#),
                ..Default::default()
            },
            at,
        )
        .unwrap();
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
        if let Ok(summary) = crate::features::bot::memory_screen::summary(&storage) {
            let sorts: Vec<String> = summary
                .sorts
                .iter()
                .map(|s| format!("{} {}", s.word, s.count))
                .collect();
            let _ = writeln!(
                out,
                "- Bot's memory: short {}, mid {}, long {}, away {}; {}; told {}, noticed {}.",
                summary.short,
                summary.mid,
                summary.long,
                summary.away,
                sorts.join(", "),
                summary.told,
                summary.noticed
            );
        }
    }
    let _ = writeln!(out, "- Seeding notes:");
    for note in &fx.notes {
        let _ = writeln!(out, "  - {note}");
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::features::bot::fake::{Fake, ScriptStep};
    use crate::features::bot::real_model_tests as rm;

    /// The prompts of one ask in a new conversation on the Bot page, the
    /// model's steps scripted.
    fn prompts(question: &str, steps: Vec<ScriptStep>) -> Vec<String> {
        let fx = super::build("install");
        crate::features::bot::commands::bot_new_topic_impl(&fx.state).unwrap();
        let fake = Fake::steps(steps);
        let mut input = rm::input(question, None);
        input.here = Some(super::super::here_of(&fx, &super::super::bank::Screen::Bot));
        crate::features::bot::commands::bot_ask_with(&fx.state, &input, &fake).unwrap();
        fake.requests
            .borrow()
            .iter()
            .map(|r| r.prompt.clone())
            .collect()
    }

    /// 0.5.11 (the coordinator: the tools and the context must hold the
    /// same facts for "What do you know about me ?"): what `about_bot`
    /// (memory) returns, each line, is in the first step's context already;
    /// the map of the user's work it adds is in `<user>` as the Accounts by
    /// tool and this week's projects. So no tool call is the right first
    /// step. `AIJ_SHOW_PROMPT=1` prints the three prompts.
    #[test]
    fn the_context_holds_what_the_memory_tools_return() {
        let got = prompts(
            "What do you know about me ?",
            vec![
                ScriptStep::call("about_bot", serde_json::json!({"topic": "memory"})),
                ScriptStep::call("world", serde_json::json!({"words": "me"})),
                ScriptStep::answer(&[("Noted.", &[])], false),
            ],
        );
        if std::env::var_os("AIJ_SHOW_PROMPT").is_some() {
            for (n, prompt) in got.iter().enumerate() {
                println!("=== step {}\n{prompt}", n + 1);
            }
        }
        let context = &got[0];
        let about = got.get(1).expect("the about_bot step");
        let user = |line: &str| context.lines().any(|l| l.starts_with(line));
        assert!(
            user("- You have 12 accounts: 6 Claude, 3 Codex, "),
            "{context}"
        );
        assert!(
            user("- The projects you worked in most this week: project "),
            "{context}"
        );
        // Each memory line about_bot returned (between its result's
        // heading and the next section) is in the context, said once.
        let result: Vec<&str> = about
            .lines()
            .skip_while(|l| !l.contains("about_bot"))
            .filter(|l| l.starts_with("- ") && !l.contains("Bot's map holds"))
            .collect();
        assert!(!result.is_empty(), "{about}");
        // A tool's result quotes with plain marks.
        let plain = |t: &str| t.replace(['\u{201c}', '\u{201d}'], "'");
        let said = plain(context);
        for line in result {
            let fact = line.trim_start_matches("- ");
            assert!(
                said.contains(fact),
                "missing from the context: {fact}\n{context}"
            );
        }
        // The map line's facts are the `<user>` block's and `<counts>`'.
        assert!(context.contains("sessions 198"), "{context}");
        // Nothing told comes after what Bot noticed.
        let at = |words: &str| context.find(words).unwrap_or(usize::MAX);
        assert!(
            at("hit its usage limit") < at("haven't told Bot anything"),
            "{context}"
        );
        assert!(!context.contains("keeps nothing about you"), "{context}");
    }

    /// The fixture is what it says: nothing told, 12 Accounts, many
    /// projects and sessions, Patterns from the notices, and the old
    /// conversation as the current topic, its last answer that sentence.
    #[test]
    fn the_install_shaped_fixture_holds_what_it_says() {
        let fx = super::build("install");
        let storage = fx.state.storage.lock().unwrap();
        let summary = crate::features::bot::memory_screen::summary(&storage).unwrap();
        assert_eq!(summary.told, 0, "{summary:?}");
        let patterns = summary
            .sorts
            .iter()
            .find(|s| s.sort == "pattern")
            .map_or(0, |s| s.count);
        assert!((15..=30).contains(&patterns), "{summary:?}");
        assert!(storage.accounts().list().unwrap().len() >= 12);
        assert!(storage.projects().list().unwrap().len() >= 24);
        assert!(storage.sessions().list(None).unwrap().len() >= 190);
        let turns = storage.chat().recent(30).unwrap();
        assert_eq!(turns.len(), super::OLD_TURNS.len());
        assert_eq!(
            turns.last().and_then(|t| t.shown.as_deref()),
            Some(super::NO_MEMORY)
        );
        assert!(
            !fx.notes.iter().any(|n| n.contains("NOT")),
            "{:#?}",
            fx.notes
        );
    }

    /// The first prompt of one ask on the Bot page, in a new conversation
    /// or (`old`) in the three-week one.
    fn first_prompt(question: &str, old: bool) -> String {
        let fx = super::build("install");
        if !old {
            crate::features::bot::commands::bot_new_topic_impl(&fx.state).unwrap();
        }
        let fake = Fake::steps(vec![ScriptStep::answer(&[("Noted.", &[])], false)]);
        let mut input = rm::input(question, None);
        input.here = Some(super::super::here_of(&fx, &super::super::bank::Screen::Bot));
        crate::features::bot::commands::bot_ask_with(&fx.state, &input, &fake).unwrap();
        let requests = fake.requests.borrow();
        requests[0].prompt.clone()
    }

    /// A prompt as its conversation part (the thread above the first
    /// blank line, when it opens with one, and the ledger's "Earlier in
    /// this conversation" block) and the rest, its record handles said as
    /// one ("[r]": the conversation's records are issued theirs first).
    fn halves(prompt: &str) -> (String, String) {
        const LEDGER: &str = "Earlier in this conversation:";
        let heads = [
            "This conversation so far",
            "Talked about, newest first",
            "The others of those kinds",
        ];
        let (thread, rest) = if heads.iter().any(|h| prompt.starts_with(h)) {
            prompt.split_once("\n\n").unwrap_or((prompt, ""))
        } else {
            ("", prompt)
        };
        let mut thread = thread.to_owned();
        let rest = match rest.find(LEDGER) {
            Some(at) => {
                let end = rest[at..].find("\n\n").map_or(rest.len(), |e| at + e + 2);
                thread.push_str(&rest[at..end]);
                format!("{}{}", &rest[..at], &rest[end..])
            }
            None => rest.to_owned(),
        };
        let mut out = String::new();
        let mut chars = rest.chars().peekable();
        while let Some(c) = chars.next() {
            out.push(c);
            if c == '[' && chars.peek() == Some(&'r') {
                out.push(chars.next().unwrap());
                while chars.peek().is_some_and(char::is_ascii_digit) {
                    chars.next();
                }
            }
        }
        (thread, out)
    }

    /// 0.5.11 (the reviewer on try 1's pages: in the old conversation
    /// "What do you know about me?" got 4 to 8 more context lines, an
    /// earlier question's guide lines and Account "Team"'s records with the
    /// Accounts' room): turns of an older sitting name their records in
    /// the conversation part only, and never join the smart context's
    /// search. The same question in a new conversation and in an old one
    /// is given the same lines; only the conversation part differs.
    #[test]
    fn an_old_conversation_changes_only_the_conversation_part() {
        for question in [
            "What do you know about me?",
            "How well do you know me by now?",
            "What have you figured out about me so far?",
        ] {
            let (new_thread, new_rest) = halves(&first_prompt(question, false));
            let (old_thread, old_rest) = halves(&first_prompt(question, true));
            assert!(new_thread.is_empty(), "{question}: {new_thread}");
            assert!(
                old_thread.contains("The user asked: "),
                "{question}: {old_thread}"
            );
            assert_eq!(new_rest, old_rest, "{question}");
        }
    }

    /// 0.5.11 (the reviewer on a33fdc8fd): on an install of 198 sessions,
    /// the card's "Waiting on you" counts what Home's Needs you counts of
    /// the sessions (its one rule, `session_kind`), as Bot's own needs line
    /// for "what needs me?" does, never every session that once asked or
    /// failed.
    #[test]
    fn the_card_waits_on_what_homes_needs_counts() {
        use crate::features::ai::tools::reads::Reads as _;
        let fx = super::build("install");
        let world = crate::features::bot::world::gather(&fx.state).unwrap();
        let reads = crate::features::bot::tools::app_reads::AppReads::new(&fx.state, world.now_ms);
        let card = crate::features::bot::keyed::texts(&reads.user_card(true));
        let waiting = card
            .iter()
            .find_map(|l| l.strip_prefix("- Waiting on you: "))
            .map_or(0, |rest| {
                rest.split_whitespace()
                    .next()
                    .and_then(|n| n.parse::<usize>().ok())
                    .unwrap()
            });
        let sources = crate::features::notifications::needs::read_sources(&fx.state, world.now_ms);
        let (needs, _) = crate::features::notifications::needs::work_out(&sources);
        let home = needs
            .iter()
            .filter(|n| n.key.starts_with("s:") || n.key.starts_with("c:"))
            .count();
        let bot = crate::features::bot::tools::count::needing(&reads, true)
            .iter()
            .filter(|r| r.kind == crate::features::bot::dto::BotRowKind::Session)
            .count();
        assert!(home > 0, "the fixture has sessions that need the user");
        assert_eq!(waiting, home, "{card:#?}");
        assert_eq!(bot, home);
    }
}
