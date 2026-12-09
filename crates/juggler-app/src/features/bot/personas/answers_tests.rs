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
/// the run ended on "I couldn't find anything on that." It ends on code's
/// own count of pools instead.
#[test]
fn must_4_a_failed_pools_count_ends_on_codes_own_count() {
    let fx = super::fixture("sam").unwrap();
    let model = Fake::steps(vec![
        ScriptStep::answer(&[("You have 3 pools.", &[])], true),
        ScriptStep::answer(&[("You have 3 pools.", &[])], true),
        ScriptStep::answer(&[("You have 3 pools.", &[])], true),
    ]);
    let turn = asked(&fx, "Bot", "How many pools?", &model);
    let said = words(&turn);
    assert!(!said.contains("couldn't find"), "{said}");
    assert!(said.contains("You haven't made any pools."), "{said}");
    assert!(said.contains("automatically"), "{said}");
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
/// reply, control case 25): "You have 6 pools." where 1 is Devon's own
/// and 5 AI Juggler made, one of them empty. The plain reply is the
/// answer, sent back for the split; a failed retry ends on code's count,
/// in Pools' own words.
#[test]
fn must_8_a_plain_pools_total_ends_on_who_made_them() {
    let fx = super::fixture("devon").unwrap();
    let model = Fake::steps(vec![
        ScriptStep::Text("You have 6 pools.".to_owned()),
        ScriptStep::Text("You have 6 pools.".to_owned()),
        ScriptStep::Text("You have 6 pools.".to_owned()),
    ]);
    let turn = asked(&fx, "Bot", "How many pools are there?", &model);
    let said = words(&turn);
    assert!(
        said.contains("automatically"),
        "{said} {:?}",
        steps(&fx, &turn)
    );
    assert!(!said.contains("6 pools"), "{said}");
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
            "I don't have exact room numbers for \u{201c}Work Max\u{201d} or \u{201c}Personal Max\u{201d}.",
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
/// pair another Mac, but here's what I know: …" is sent back toward the
/// guide; must 25 (Rosa, Home, "what shipped today"): "Here's what I
/// found:" over a row says nothing and is sent back, never shown.
#[test]
fn must_23_and_25_a_disclaimer_or_an_empty_opener_is_sent_back() {
    let told = told_after(
        "rosa",
        "Bot",
        "how do I pair another Mac?",
        "I can't directly pair another Mac, but here's what I know: you have 3 projects.",
    );
    assert!(told.contains("read the guide"), "{told}");
    let told = told_after("rosa", "Home", "what shipped today", "Here's what I found:");
    assert!(told.contains("Lead with what you found"), "{told}");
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
/// names the project, never its id. Must 1 (Sam, memory empty) says why:
/// learning has just started. Must 3 (Devon): how long it has watched.
#[test]
fn class_f_the_memory_read_says_where_each_thing_came_from() {
    let rosa = memory_read("rosa");
    assert!(
        rosa.contains(
            "your name \u{201c}the booking thing\u{201d} for \u{201c}tidewater-booking\u{201d}"
        ),
        "{rosa}"
    );
    assert!(!rosa.contains("proj-"), "{rosa}");
    assert!(rosa.contains("You told me"), "{rosa}");
    let sam = memory_read("sam");
    assert!(sam.contains("My memory is empty so far"), "{sam}");
    assert!(sam.contains("Learning from what you do is on"), "{sam}");
    let devon = memory_read("devon");
    assert!(devon.contains("Learning from what you do is on"), "{devon}");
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
        told.contains("You told Bot (memory): You told me 4 things"),
        "{told}"
    );
    assert!(
        told.contains("Bot noticed (memory): I noticed 2 things"),
        "{told}"
    );
    assert!(!told.contains("About you, Bot"), "{told}");
    assert!(!told.contains("I keep a map"), "{told}");
    // The bank3 ablation, rosa 6: the reports' lines are Bot's own words.
    let model = Fake::steps(vec![ScriptStep::answer(&[("8.", &[])], false)]);
    let _ = asked(&fx, "Reports", "is it working or what?", &model);
    let told = model.requests.borrow()[0].prompt.clone();
    assert!(
        told.contains("About you, Bot (reports), in your own words: My reports are"),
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
