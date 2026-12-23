//! The tests of `install.rs` (0.5.11: kept apart, so the fixture file is the
//! same on every head the gate compares).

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
