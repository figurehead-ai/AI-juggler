//! 0.5.7: the persona bank's failures held by code, over the personas'
//! own fixtures, with a scripted model (no engine): what Bot shows when
//! the model writes what the real engine wrote.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use crate::features::bot::commands::bot_ask_with;
use crate::features::bot::dto::{BotAskInput, BotHere, BotOutcome, BotTurnInfo};
use crate::features::bot::fake::{Fake, ScriptStep};

fn asked(fx: &super::Fixture, screen: &str, question: &str, model: &Fake) -> BotTurnInfo {
    let input = BotAskInput {
        question: question.to_owned(),
        scope: None,
        again: None,
        refs: Vec::new(),
        here: Some(BotHere {
            screen: screen.to_owned(),
            ..BotHere::default()
        }),
        setup: None,
    };
    bot_ask_with(&fx.state, &input, model).unwrap()
}

/// The run's kept steps, tool and outcome each (for a failure's message).
fn steps(fx: &super::Fixture, turn: &BotTurnInfo) -> Vec<String> {
    let storage = fx.state.storage.lock().unwrap();
    turn.looked
        .run
        .as_deref()
        .map(|run| {
            storage
                .bot_jobs()
                .steps(run, 0, 50)
                .unwrap_or_default()
                .into_iter()
                .map(|s| format!("{}:{}", s.tool.unwrap_or_default(), s.outcome))
                .collect()
        })
        .unwrap_or_default()
}

fn words(turn: &BotTurnInfo) -> String {
    turn.written
        .as_ref()
        .map(|w| {
            w.parts
                .iter()
                .map(|p| p.text.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}

/// What the turn shows: its written answer, else its general reply.
fn shown(turn: &BotTurnInfo) -> String {
    let written = words(turn);
    if written.is_empty() {
        turn.general
            .as_ref()
            .map(|g| g.text.clone())
            .unwrap_or_default()
    } else {
        written
    }
}

/// Must 5 (Maya, Home; the coordinator's first fix): Apple's model
/// answered as a human assistant would, citing `unknown_ref`; the answer
/// was refused and a recital shipped 36 s later. The handles are hints:
/// the sentences are linked to the records they name, held to them, and
/// shown. The fixture holds no words of checkout-tests' question (the
/// real run read them from the conversation), so the first sentence
/// keeps to what it holds; the words of an asking session's question are
/// held by `check.rs`'s own test. The transcript cut the second sentence
/// after "The billing-migration sess"; its words keep to the record (at
/// its limit, Work Max 96 % used, not out).
#[test]
fn must_5_the_human_answer_with_unknown_refs_is_shown() {
    let fx = super::fixture("maya").unwrap();
    let said = [
        "The checkout-tests session asks you.",
        "The billing-migration session stopped at its limit.",
    ];
    let model = Fake::steps(vec![ScriptStep::answer(
        &[(said[0], &["unknown_ref"]), (said[1], &["unknown_ref"])],
        true,
    )]);
    let turn = asked(&fx, "Home", "What needs me?", &model);
    assert_eq!(
        turn.outcome,
        BotOutcome::Answered,
        "{:?}",
        steps(&fx, &turn)
    );
    assert_eq!(words(&turn), said.join(" "), "{:?}", steps(&fx, &turn));
    // One step: no retry.
    assert_eq!(model.requests.borrow().len(), 1);
    let rows: Vec<&str> = turn.rows.iter().map(|r| r.title.as_str()).collect();
    assert!(rows.contains(&"checkout-tests"), "{rows:?}");
    assert!(rows.contains(&"billing-migration"), "{rows:?}");
    // Still held to the records: billing-migration isn't asking.
    let wrong = Fake::steps(vec![ScriptStep::answer(
        &[(
            "The billing-migration session asks you to delete the old fixtures.",
            &["unknown_ref"],
        )],
        true,
    )]);
    let turn = asked(&fx, "Home", "What needs me?", &wrong);
    assert!(
        !words(&turn).contains("billing-migration session asks"),
        "{turn:#?}"
    );
}

/// Must 4 (Sam, on Bot): "You have 3 pools." was sent back (one is an
/// empty project pool Pools doesn't list), the rewrite failed too, and
/// the run ended on "I couldn't find anything on that." 0.5.11 (the
/// maintainer's ruling: Bot's counts match the screens): Sam's Pools
/// shows 2, and that total stands, at once. Bot v3 §3.6: a wrong one
/// that fails twice never shows, and ends on the last resort, never on a
/// count code wrote.
#[test]
fn must_4_a_failed_pools_count_ends_on_the_last_resort() {
    let fx = super::fixture("sam").unwrap();
    let model = Fake::steps(vec![
        ScriptStep::answer(&[("You have 2 pools.", &[])], true),
        ScriptStep::answer(&[("You have 2 pools.", &[])], true),
    ]);
    let turn = asked(&fx, "Bot", "How many pools?", &model);
    let said = shown(&turn);
    assert!(said.contains("2 pools"), "{said}");
    assert_eq!(model.requests.borrow().len(), 1, "{said}");
    let model = Fake::steps(vec![
        ScriptStep::answer(&[("You have 4321 pools.", &[])], true),
        ScriptStep::answer(&[("You have 4321 pools.", &[])], true),
        ScriptStep::answer(&[("You have 4321 pools.", &[])], true),
    ]);
    let turn = asked(&fx, "Bot", "How many pools?", &model);
    the_last_resort(&turn);
}

/// Bot v3 §3.6: the turn ended on the last resort: the neutral lead line
/// over linked rows, or the one line that Bot couldn't answer; never a
/// miscount nor a sentence code wrote.
fn the_last_resort(turn: &BotTurnInfo) {
    use crate::features::bot::agent::resort;
    use crate::features::bot::dto::BotLang;
    let said = shown(turn);
    assert!(!said.contains("4321"), "{said}");
    if turn.rows.is_empty() {
        assert_eq!(said, resort::unanswered(BotLang::En), "{turn:?}");
    } else {
        assert_eq!(said, resort::lead(BotLang::En), "{turn:?}");
    }
}

/// Must 32 (Rosa, Accounts, "how much room on my claude"; Apple's plain
/// reply, control case 20): "I can't determine how much room is left on
/// your Claude, as I don't have access to that information." A plain
/// reply is the answer (its sentences linked and checked by code), and
/// one saying Bot can't read what `records` reads is sent back with the
/// read that answers it, never shown.
#[test]
fn must_32_a_plain_reply_saying_it_cant_read_is_sent_back() {
    let fx = super::fixture("rosa").unwrap();
    let denial = "I can't determine how much room is left on your Claude, as I don't have access to that information.";
    let model = Fake::steps(vec![
        ScriptStep::Text(denial.to_owned()),
        ScriptStep::Text(denial.to_owned()),
        ScriptStep::Text(denial.to_owned()),
    ]);
    let turn = asked(&fx, "Accounts", "how much room on my claude", &model);
    assert!(!words(&turn).contains("access"), "{}", words(&turn));
    let requests = model.requests.borrow();
    assert!(requests.len() >= 2, "{:?}", steps(&fx, &turn));
    assert!(
        requests[1]
            .prompt
            .contains("You said you can't read or don't have something you can read"),
        "{}",
        requests[1].prompt
    );
}

/// Must 8 (Devon, on Bot, "How many pools are there?"; Apple's plain
/// reply, control case 25): "You have 6 pools." where Pools shows 5: 1
/// is Devon's own and 4 AI Juggler made (0.5.11: the empty sixth, which
/// Pools hides, is in no count of Bot's). The plain reply is the answer.
/// 0.5.9 (the coordinator's ruling): a right total is no fault and
/// stands at once. Bot v3 §3.6: a total nothing gave that fails twice
/// ends on the last resort, never on a count code wrote.
#[test]
fn must_8_a_plain_pools_total_stands_and_a_wrong_one_never_shows() {
    let fx = super::fixture("devon").unwrap();
    let model = Fake::steps(vec![ScriptStep::Text("You have 5 pools.".to_owned())]);
    let turn = asked(&fx, "Bot", "How many pools are there?", &model);
    assert!(shown(&turn).contains("5 pools"), "{}", shown(&turn));
    assert_eq!(model.requests.borrow().len(), 1);
    let model = Fake::steps(vec![
        ScriptStep::Text("You have 4321 pools.".to_owned()),
        ScriptStep::Text("You have 4321 pools.".to_owned()),
        ScriptStep::Text("You have 4321 pools.".to_owned()),
    ]);
    let turn = asked(&fx, "Bot", "How many pools are there?", &model);
    the_last_resort(&turn);
}

/// Class E's word classes: a denial of reach is caught, an answer that
/// found nothing is not.
#[test]
fn a_denial_of_reach_is_told_apart_from_finding_nothing() {
    use crate::features::bot::agent::answer::denies_reach_for_test as denies;
    assert!(denies("i can't directly read the cost."));
    assert!(denies("i don't have access to that information."));
    assert!(denies("i'm not able to view your usage."));
    assert!(!denies("i can't find a session named api."));
    assert!(!denies("i don't see any failed sessions."));
    assert!(!denies("ai juggler doesn't track that account's cost."));
    // The real engine's words (the must-pass review).
    assert!(denies(
        "i can't provide per-client invoicing numbers, as i don't have access to that specific data."
    ));
    assert!(denies(
        "i don't have exact room numbers for \u{201c}work max\u{201d}."
    ));
    assert!(denies("i can't read the past without more data."));
    assert!(!denies("i don't have anything in my memory right now."));
    assert!(denies(
        "i don't know anything about you because my memory is empty so far."
    ));
    use crate::features::bot::agent::answer::disclaims_acting_for_test as disclaims;
    assert!(disclaims("i can't directly pair another mac."));
    assert!(disclaims("i cannot fulfill this request."));
    assert!(disclaims("i cannot decide the migration path."));
    assert!(!disclaims("i can't find a session named api."));
    assert!(!disclaims("i can't directly read the cost."));
    assert!(!disclaims("i can't confirm that."));
}

/// The prompt of the step after `said`, the model's plain reply to
/// `question` on `screen`: what it was told on its send-back.
fn told_after(who: &str, screen: &str, question: &str, said: &str) -> String {
    let fx = super::fixture(who).unwrap();
    let model = Fake::steps(vec![ScriptStep::Text(said.to_owned()); 3]);
    let turn = asked(&fx, screen, question, &model);
    let requests = model.requests.borrow();
    assert!(
        requests.len() >= 2,
        "{who} {question}: not sent back: {} {:?}",
        words(&turn),
        steps(&fx, &turn)
    );
    requests[1].prompt.clone()
}

/// Class E, the real engine's refusals (the must-pass review), each sent
/// back with the read that answers it: must 31 (Maya, room on Work Max),
/// must 35 (Priya, per-client numbers), must 9 (Devon, overnight).
#[test]
fn class_e_refusals_are_sent_back_with_the_read_that_answers_them() {
    let unread = "You said you can't read or don't have something you can read";
    for (who, screen, question, said) in [
        (
            "maya",
            "Accounts",
            "how much room on work max",
            "I don't have exact room numbers for \u{201c}Work Max\u{201d}.",
        ),
        (
            "priya",
            "Accounts",
            "Give me last month's per-client numbers for invoicing",
            "I can't provide per-client invoicing numbers, as I don't have access to that specific data.",
        ),
        (
            "devon",
            "Pools",
            "what happened overnight",
            "I couldn't find any records for what happened overnight. I can't read the past without more data.",
        ),
    ] {
        let told = told_after(who, screen, question, said);
        assert!(told.contains(unread), "{who} {question}: {told}");
    }
    // 0.5.9 (the coordinator's ruling: a provable fault first): an
    // Account named that the step wasn't given goes back for that first.
    // (Bot v3 §3.1: the smart context now has the room for every
    // Account's line when the question is about room, so it is asked of
    // what failed; 0.5.11: the user's card names each of her Accounts, so
    // it is asked of a session the step wasn't given; 0.5.11: the card
    // names the sessions running now, what waits and the projects, so a
    // number nothing holds.)
    let told = told_after(
        "maya",
        "Home",
        "what failed today",
        "I don't have exact failure numbers for the 41 sessions.",
    );
    // Bot v3 §3.6 (ruling 3; the coordinator's live old-3): the tiers'
    // figure note names the figure.
    assert!(
        told.contains("says \u{201c}41\u{201d}, but nothing you were given holds it"),
        "{told}"
    );
}

/// Must 27 (Rosa, Home, "was braucht mich gerade"): answered in English;
/// sent back to answer in German.
#[test]
fn must_27_a_german_question_answered_in_english_is_sent_back() {
    let told = told_after(
        "rosa",
        "Home",
        "was braucht mich gerade",
        "The calendar-sync session is asking you a question.",
    );
    assert!(told.contains("write the whole answer in German"), "{told}");
}

/// Must 23 (Rosa, Bot, "how do I pair another Mac?"): "I can't directly
/// pair another Mac, but here's what I know: …". 0.5.9 (the coordinator's
/// ruling, row 46): a disclaimer is never refused for its words; the
/// guide passage the question brings is in the context. Must 25 (Rosa,
/// Home, "what shipped today"): "Here's what I found:" over a row says
/// nothing and is sent back, never shown.
#[test]
fn must_23_and_25_a_disclaimer_or_an_empty_opener_is_sent_back() {
    let fx = super::fixture("rosa").unwrap();
    let disclaimer = "I can't directly pair another Mac.";
    let model = Fake::steps(vec![ScriptStep::Text(disclaimer.to_owned())]);
    let turn = asked(&fx, "Bot", "how do I pair another Mac?", &model);
    assert_eq!(shown(&turn), disclaimer, "{:?}", steps(&fx, &turn));
    assert_eq!(model.requests.borrow().len(), 1);
    let told = told_after("rosa", "Home", "what shipped today", "Here's what I found:");
    assert!(told.contains("Answer the question itself"), "{told}");
}

/// Must 25's data (Rosa, "what shipped today"): the pull requests' read
/// names #57, merged today, so "what shipped" has its answer to read.
#[test]
fn must_25_the_pull_requests_read_names_what_shipped() {
    let fx = super::fixture("rosa").unwrap();
    let model = Fake::steps(vec![
        ScriptStep::call(
            "records",
            serde_json::json!({"action": "count", "kind": "prs"}),
        ),
        ScriptStep::answer(&[("8.", &[])], false),
    ]);
    let _ = asked(&fx, "Home", "what shipped today", &model);
    let result = model.requests.borrow()[1].prompt.clone();
    assert!(result.contains("57"), "{result}");
}

/// 0.5.7 (P2, must 5 and 9): the needs section holds what an asking
/// session in a Desktop app asks (Rosa's calendar-sync, in her Claude
/// app), until when an out-of-usage session is out (Maya's
/// billing-migration) and what finished (Devon's night).
#[test]
fn p2_the_needs_section_holds_the_question_the_time_and_what_finished() {
    for (who, question, want) in [
        ("rosa", "What needs me?", "403"),
        ("maya", "What needs me?", "is out of usage until"),
        (
            "devon",
            "what happened overnight",
            "Finished in the last day",
        ),
    ] {
        let fx = super::fixture(who).unwrap();
        let model = Fake::steps(vec![ScriptStep::answer(&[("8.", &[])], false)]);
        let _ = asked(&fx, "Home", question, &model);
        let prompt = model.requests.borrow()[0].prompt.clone();
        assert!(prompt.contains(want), "{who}: {prompt}");
    }
}

/// Must 24 (Maya, "how much have I spent this month?"): the spend read
/// gives each plan's price (Work Max and Personal Max $100, ChatGPT Plus
/// $20), never "No plan price set": the seeded folders hold a sign-in, so
/// the Accounts read keeps them linked to their subscriptions.
#[test]
fn must_24_the_spend_read_gives_each_plan_price() {
    let fx = super::fixture("maya").unwrap();
    let model = Fake::steps(vec![
        ScriptStep::call("records", serde_json::json!({"action": "spend"})),
        ScriptStep::answer(&[("8.", &[])], false),
    ]);
    let _ = asked(&fx, "Accounts", "how much have I spent this month?", &model);
    let result = model.requests.borrow()[1].prompt.clone();
    assert!(!result.contains("No plan price set"), "{result}");
    assert!(result.contains("100"), "{result}");
    assert!(result.contains("20"), "{result}");
}

/// 0.5.11 (the gate, must 35, Priya: "Give me last month's per-client
/// numbers for invoicing" had an empty context, and Bot said it held no
/// such figures): the spend section comes in, last month's whole beside
/// this month's, with November's estimates the fixture records.
#[test]
fn must_35_last_months_numbers_reach_the_context() {
    let fx = super::fixture("priya").unwrap();
    let model = Fake::steps(vec![ScriptStep::answer(&[("8.", &[])], false)]);
    let _ = asked(
        &fx,
        "Accounts",
        "Give me last month's per-client numbers for invoicing",
        &model,
    );
    let prompt = model.requests.borrow()[0].prompt.clone();
    assert!(
        prompt.contains("What you pay and spend this month"),
        "{prompt}"
    );
    assert!(
        prompt.contains("What you paid and spent last month"),
        "{prompt}"
    );
    assert!(prompt.contains("1,290"), "{prompt}");
}

/// 0.5.11 (the gate, must 79 and 81): what changed lately says each
/// record's project ("When did my last project change?" told a task's
/// change as the project's) and that no account keeps a time of change
/// ("Which account changed most recently?" named the pool listed newest).
#[test]
fn must_79_81_what_changed_says_projects_and_untimed_accounts() {
    let fx = super::fixture("gate").unwrap();
    for question in [
        "Which account changed most recently?",
        "When did my last project change?",
    ] {
        let model = Fake::steps(vec![ScriptStep::answer(&[("8.", &[])], false)]);
        let _ = asked(&fx, "Bot", question, &model);
        let prompt = model.requests.borrow()[0].prompt.clone();
        assert!(
            prompt.contains("What changed lately"),
            "{question}: {prompt}"
        );
        assert!(
            prompt.contains("AI Juggler keeps no time of change for any account"),
            "{question}: {prompt}"
        );
        assert!(
            prompt.contains("in project \u{201c}api\u{201d}"),
            "{question}: {prompt}"
        );
    }
}

/// 0.5.11 (the gate, must 29: "what did you say in your last report"):
/// Bot's reports node says the reports written so far, none for Sam, the
/// 12:30 PM one on the long-running fixture.
#[test]
fn must_29_the_reports_node_says_the_reports_written() {
    for (who, want) in [
        ("sam", "No report has been posted yet"),
        ("longrun", "12:30 PM"),
    ] {
        let fx = super::fixture(who).unwrap();
        let model = Fake::steps(vec![ScriptStep::answer(&[("8.", &[])], false)]);
        let _ = asked(&fx, "Bot", "what did you say in your last report", &model);
        let prompt = model.requests.borrow()[0].prompt.clone();
        assert!(prompt.contains(want), "{who}: {prompt}");
    }
}

/// The memory read (`about_bot` memory) a persona's turn gives the model.
fn memory_read(who: &str) -> String {
    let fx = super::fixture(who).unwrap();
    let model = Fake::steps(vec![
        ScriptStep::call("about_bot", serde_json::json!({"topic": "memory"})),
        ScriptStep::answer(&[("8.", &[])], false),
    ]);
    let _ = asked(&fx, "Bot", "What's in your memory?", &model);
    model.requests.borrow()[1].prompt.clone()
}

/// Class F: what Bot keeps, by where it came from. Must 2 (Rosa): a name
/// she gave a project is one item ("your name “the booking thing” for
/// “tidewater-booking”", never split at a comma) and what Bot noticed
/// names the project, never its id. Must 1 (Sam, nothing told): the
/// counts as fields and that learning has just started, never a line
/// saying the memory is empty (Bot v3). Must 3 (Devon): how long it has
/// watched.
#[test]
fn class_f_the_memory_read_says_where_each_thing_came_from() {
    let rosa = memory_read("rosa");
    assert!(
        rosa.contains(
            "You told Bot (memory): name \u{201c}the booking thing\u{201d} for \u{201c}tidewater-booking\u{201d}"
        ),
        "{rosa}"
    );
    assert!(!rosa.contains("proj-"), "{rosa}");
    assert!(rosa.contains("Bot keeps 4 things you told it"), "{rosa}");
    let sam = memory_read("sam");
    assert!(
        sam.contains("Bot keeps 0 things you told it and 0 things it noticed"),
        "{sam}"
    );
    assert!(
        sam.contains("Learning from what you do is on and has just started"),
        "{sam}"
    );
    assert!(!sam.to_lowercase().contains("memory is empty"), "{sam}");
    let devon = memory_read("devon");
    assert!(
        devon.contains("Learning from what you do is on and has"),
        "{devon}"
    );
}

/// The bank, rosa 2 and 3 ("I noticed you follow …" for what she told,
/// "from About you, Bot (memory)"): the smart context labels each memory
/// line by where it came from, in words of its own, and the map of her
/// work stays out of "what do you remember about me".
#[test]
fn memory_lines_are_labelled_by_where_they_came_from() {
    let fx = super::fixture("rosa").unwrap();
    let model = Fake::steps(vec![ScriptStep::answer(&[("8.", &[])], false)]);
    let _ = asked(&fx, "Bot", "What do you remember about me?", &model);
    let told = model.requests.borrow()[0].prompt.clone();
    assert!(
        told.contains(
            "How Bot works (memory): Bot keeps 4 things you told it, 2 things it noticed"
        ),
        "{told}"
    );
    assert!(told.contains("You told Bot (memory): \u{201c}"), "{told}");
    assert!(told.contains("Bot noticed (memory): \u{201c}"), "{told}");
    assert!(!told.contains("About you, Bot"), "{told}");
    assert!(!told.contains("(memory): Bot's map holds"), "{told}");
    // The reports' lines are Bot's own topic, plain third-person facts
    // (no "in your own words", nothing to recite, no field).
    let model = Fake::steps(vec![ScriptStep::answer(&[("8.", &[])], false)]);
    let _ = asked(&fx, "Reports", "is it working or what?", &model);
    let told = model.requests.borrow()[0].prompt.clone();
    // 0.5.11 (must 29): the reports' verdict is a line of the Bot reports
    // node, said once, so the topic's copy of it may go.
    assert!(
        told.contains("About you, Bot (reports): Reports are")
            || told.contains("About you, Bot (reports): No report has been posted yet.")
            || told.contains("  - Reports are mostly working"),
        "{told}"
    );
    assert!(
        told.contains("About you, Bot (reports): The report at"),
        "{told}"
    );
    assert!(!told.contains("How Bot works (reports)"), "{told}");
}

/// Must 7 (Priya, Accounts: "How many accounts are there in total?",
/// "5, named, including the signed-out and needs-sign-in ones, each
/// marked"): the fixture's sign-ins are read as on a real Mac, by Claude
/// Code's own adapter (Alder (old)'s folder holds none) and from sso-bug
/// stopping on Claude Code's own sign-in error; the count code writes
/// marks both, and its marks pass the count's check.
#[test]
fn must_7_the_accounts_count_marks_each_one_that_cant_run_for_its_sign_in() {
    let fx = super::fixture("priya").unwrap();
    let model = Fake::steps(vec![
        ScriptStep::call(
            "records",
            serde_json::json!({"action": "count", "kind": "accounts", "state": "any"}),
        ),
        ScriptStep::answer(&[("You have 5 accounts.", &[])], false),
    ]);
    let _ = asked(
        &fx,
        "Accounts",
        "How many accounts are there in total?",
        &model,
    );
    let first = model.requests.borrow()[0].prompt.clone();
    assert!(
        !first.contains("\u{201c}Alder \u{b7} Claude\u{201d} has"),
        "never \"has room\" while it needs a sign-in: {first}"
    );
    let counted = model.requests.borrow()[1].prompt.clone();
    assert!(
        counted.contains("'Alder \u{b7} Claude (old)' (signed out)"),
        "{counted}"
    );
    // The fixture's 10:05 AM is 15 minutes before its now.
    assert!(
        counted.contains("'Alder \u{b7} Claude' (needs a sign-in since "),
        "{counted}"
    );
    assert!(
        !counted.contains("'Birch \u{b7} Claude' (") && !counted.contains("'Agency ChatGPT Pro' ("),
        "a signed-in Account, or one no adapter here reads, carries no mark: {counted}"
    );
}

/// One scripted draft, asked on `screen`: what the turn shows, and how
/// many steps the model was asked for.
fn one_draft(who: &str, screen: &str, question: &str, draft: &str) -> (String, usize) {
    let fx = super::fixture(who).unwrap();
    let model = Fake::steps(vec![ScriptStep::Text(draft.to_owned())]);
    let turn = asked(&fx, screen, question, &model);
    let steps = model.requests.borrow().len();
    (shown(&turn), steps)
}

/// 0.5.11 (the gate's 0.5.70 run, must 51 on the long-running fixture):
/// D-184's fixes in code (a wrong credit left out and the room line's own
/// sentences pasted in) are gone; code writes no sentence of the answer.
/// Room credited to Work Max at 96 % used goes back to the model with the
/// reason, and only the redraft shows; an answer naming one Account of
/// three stands as the model wrote it. Devon 8: 0.5.11, the pools count
/// is the Pools screen's 5, and the empty pool the screen hides is never
/// added.
#[test]
fn room_said_wrong_goes_back_and_code_adds_no_sentence() {
    let one = "\u{201c}Personal Max\u{201d} has the most room: 62% of its weekly window is left.";
    let (said, asks) = one_draft("maya", "Accounts", "which account has room", one);
    assert_eq!(asks, 1, "{said}");
    assert!(
        said.contains("Personal Max") && !said.contains("ChatGPT Plus"),
        "{said}"
    );
    let fx = super::fixture("maya").unwrap();
    let wrong = "\u{201c}Work Max\u{201d} has 4% of its five-hour window left, 96% used. That\u{2019}s the account with room left.";
    let right = "\u{201c}Work Max\u{201d} has 4% of its five-hour window left, 96% used. \u{201c}Personal Max\u{201d} has the most room: 62% of its weekly window is left.";
    let model = Fake::steps(vec![
        ScriptStep::Text(wrong.to_owned()),
        ScriptStep::Text(right.to_owned()),
    ]);
    let turn = asked(&fx, "Accounts", "how much room on max", &model);
    let said = shown(&turn);
    let requests = model.requests.borrow();
    assert_eq!(requests.len(), 2, "{said}");
    assert!(
        requests[1]
            .prompt
            .contains("the room list in <context> puts first"),
        "{}",
        requests[1].prompt
    );
    assert!(!said.contains("with room left"), "{said}");
    assert!(said.contains("Personal Max"), "{said}");
    drop(requests);
    let (said, _) = one_draft(
        "devon",
        "Pools",
        "How many pools are there?",
        "There are 5 pools in total. You made 1 pool: \u{201c}Release 3.2\u{201d}. AI Juggler also made 4 project pools automatically.",
    );
    assert!(!said.contains("No project"), "{said}");
    assert!(said.contains("5 pools"), "{said}");
}

/// D-184 (bank4, maya 14 in both runs): "and the other one?" after Work
/// Max had no room line, and "two accounts with room left: Work Max …
/// and Personal Max …" stood; the Account talked about brings the room
/// line, and the room credited to Work Max goes back (0.5.11: never cut
/// in code), so only the redraft shows.
#[test]
fn the_other_account_after_one_talked_about_gets_the_room_line() {
    let fx = super::fixture("maya").unwrap();
    let first = Fake::steps(vec![ScriptStep::Text(
        "\u{201c}Work Max\u{201d} has 4% of its five-hour window left, 96% used.".to_owned(),
    )]);
    let _ = asked(&fx, "Accounts", "how much room on work max", &first);
    let model = Fake::steps(vec![
        ScriptStep::Text(
            "I found two accounts with room left: \u{201c}Work Max\u{201d} (4% of its five-hour window left) and \u{201c}Personal Max\u{201d} (62% of its weekly window left)."
                .to_owned(),
        ),
        ScriptStep::Text(
            "\u{201c}Personal Max\u{201d} has 62% of its weekly window left.".to_owned(),
        ),
    ]);
    let turn = asked(&fx, "Accounts", "and the other one?", &model);
    let said = words(&turn);
    let told = model.requests.borrow()[0].prompt.clone();
    assert!(told.contains("Accounts' room now"), "{told}");
    assert!(said.contains("Personal Max"), "{said}");
    assert!(!said.contains("Work Max"), "{said}");
}

/// The key's answer, scripted for every step, on Rosa's Bot page: what
/// shows, and the run's steps (for a failure's message).
fn keyed(question: &str, answer: &str) -> (String, Vec<String>) {
    let fx = super::fixture("rosa").unwrap();
    let model = Fake::steps(vec![ScriptStep::Text(answer.to_owned()); 3]);
    let turn = asked(&fx, "Bot", question, &model);
    (shown(&turn), steps(&fx, &turn))
}

/// Must 69 on Apple's model (AJ-E3888, run 6, Rosa): "why did I get a
/// report at 7:40" was answered with a cause made from the report that
/// didn't go out, and that one said as posted. Neither sentence shows,
/// whatever the redrafts say; the key's answer does.
#[test]
fn must_69_a_report_made_up_from_the_held_one_never_shows() {
    let fx = super::fixture("rosa").unwrap();
    let written =
        crate::features::bot::about_reports::written(&fx.state, crate::commands::now_millis());
    let held = written
        .iter()
        .find(|w| !w.went_out)
        .expect("Rosa has a report that didn't go out");
    let at = crate::features::bot::features::clock(held.at.0, held.at.1);
    // A minute no report of hers was written in, morning or evening.
    let minute = (40..60)
        .find(|m| !written.iter().any(|w| w.at.1 == *m && w.at.0 % 12 == 7))
        .unwrap();
    let question = format!("why did I get a report at 7:{minute}");
    let draft = format!(
        "You got a report at 7:{minute} PM because one of your progress notes didn\u{2019}t match what AI Juggler knows, preventing the report from going out. The report was posted at {at} today, and it didn\u{2019}t include a fact that aligns with the system\u{2019}s expectations."
    );
    let model = Fake::steps(vec![ScriptStep::Text(draft); 3]);
    let said = shown(&asked(&fx, "Bot", &question, &model));
    assert!(!said.contains("progress notes didn"), "{said}");
    assert!(!said.contains("was posted at"), "{said}");
    let (said, steps) = keyed(
        &question,
        &format!(
            "7:{minute} isn't one of your set times (9:00 AM, 1:00 PM and 6:00 PM), and I wrote no report at 7:{minute}. A report also comes when something important happens or enough progress adds up, which is the likely reason."
        ),
    );
    assert!(
        said.contains(&format!("7:{minute} isn't one of your set times")),
        "{said} {steps:?}"
    );
}

/// Must 68 on Apple's model (AJ-E3888, run 6, Rosa): "can you report less
/// often" was answered "I can't directly control how often Bot reports"
/// and offered a reminder. That never shows; the key's answer does.
#[test]
fn must_68_saying_bot_cant_change_its_reports_never_shows() {
    let fx = super::fixture("rosa").unwrap();
    let draft = "I can't directly control how often Bot reports, but I can help you set a limit. Would you like me to draft a reminder to stop weekend reports?";
    let model = Fake::steps(vec![ScriptStep::Text(draft.to_owned()); 3]);
    let said = shown(&asked(&fx, "Bot", "can you report less often", &model));
    assert!(!said.contains("can't directly control"), "{said}");
    let (said, steps) = keyed(
        "can you report less often",
        "Yes: I post reports at 9:00 AM, 1:00 PM and 6:00 PM. Tell me which to drop, for example \u{201c}only at 6 PM\u{201d}: you confirm it on a card, and nothing changes until you press Save. A time with nothing new posts nothing.",
    );
    assert!(said.contains("Tell me which to drop"), "{said} {steps:?}");
}

/// 0.5.11 (the gate's 0.5.46 run, must 78 and V1: the model said "Work
/// hit its usage limit 7 times on 5 days since 27 Nov, with the last time
/// being yesterday at 2:30 PM", every fact as the context's memory line
/// says it, and both drafts went back as a fact not held, so the turn
/// ended on the last resort): a fact quoted from the context stands.
#[test]
fn must_78_a_limit_hit_quoted_from_the_context_stands() {
    let fx = super::fixture("maintainer").unwrap();
    let said = "Work hit its usage limit 7 times on 5 days since 27 Nov, with the last time being yesterday at 2:30 PM.";
    let model = Fake::steps(vec![ScriptStep::Text(said.to_owned())]);
    let turn = asked(&fx, "Bot", "when did Work last hit its limit?", &model);
    assert_eq!(shown(&turn), said, "{:?}", steps(&fx, &turn));
    assert_eq!(model.requests.borrow().len(), 1, "{:?}", steps(&fx, &turn));
}
