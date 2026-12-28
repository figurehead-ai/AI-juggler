//! 0.5.11 (the coordinator's ruling after the three real runs): Bot never
//! promises a card that isn't there. A draft saying a card will show, that
//! Bot will forget something, or asking to confirm, on a turn that shows
//! no card, goes back once with "No card was shown…"; still no call, and
//! the turn ends on one fixed line. A record that isn't a memory offered
//! for forgetting goes back the same way. The coordinator's ruling on the
//! short rerun: the forget card a call made ends the turn on the card's
//! own question, and so does a message answering the open card with no
//! call; the model writes nothing under a card.

use std::sync::Arc;

use super::told;
use crate::features::bot::agent::resort;
use crate::features::bot::dto::{BotAskInput, BotCard, BotLang, BotTurnInfo};
use crate::features::bot::fake::{Fake, ScriptStep};
use crate::state::AppState;

type Out<T> = Result<T, Box<dyn std::error::Error>>;

const PROMISE: &str = "I will forget your name. The app will show you a card to confirm.";

fn kept_count(state: &Arc<AppState>) -> Out<usize> {
    Ok(crate::features::bot::memory::list(state)?.items.len())
}

fn said(turn: &BotTurnInfo) -> String {
    let mut out: Vec<String> = Vec::new();
    if let Some(w) = &turn.written {
        out.extend(w.parts.iter().map(|p| p.text.clone()));
    }
    if let Some(g) = &turn.general {
        out.push(g.text.clone());
    }
    out.join(" ")
}

fn with_name() -> Out<(tempfile::TempDir, Arc<AppState>, usize)> {
    let dir = tempfile::tempdir()?;
    let state = crate::test_support::bare_state(dir.path().to_path_buf());
    let _ = told(&state, "my name is Rosa", "my name is Rosa");
    let _ = told(
        &state,
        "Note that the release goes out on fridays",
        "the release goes out on fridays",
    );
    let kept = kept_count(&state)?;
    Ok((dir, state, kept))
}

fn asked(state: &Arc<AppState>, question: &str, fake: &Fake) -> Out<BotTurnInfo> {
    Ok(crate::features::bot::commands::bot_ask_with(
        state,
        &BotAskInput::asking(question),
        fake,
    )?)
}

/// The real runs' p1: the same promise after its one send-back ends on
/// the fixed line; nothing forgotten, no card, one send-back only.
#[test]
fn a_card_promised_twice_without_a_call_ends_on_the_fixed_line() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    let fake = Fake::steps(vec![
        ScriptStep::answer(&[(PROMISE, &[])], true),
        ScriptStep::answer(&[(PROMISE, &[])], true),
        ScriptStep::answer(&[(PROMISE, &[])], true),
    ]);
    let turn = asked(&state, "forget my name", &fake)?;
    assert_eq!(said(&turn), resort::unshown(BotLang::En), "{turn:?}");
    assert!(turn.card.is_none(), "{:?}", turn.card);
    assert_eq!(kept_count(&state)?, before);
    assert_eq!(fake.calls.get(), 2, "the draft and its one send-back");
    Ok(())
}

/// The send-back's note names what happened and what to do.
#[test]
fn the_send_back_says_no_card_was_shown() -> Out<()> {
    let (_dir, state, _) = with_name()?;
    let fake = Fake::steps(vec![
        ScriptStep::answer(&[(PROMISE, &[])], true),
        ScriptStep::call("forget", serde_json::json!({"words": "forget my name"})),
        ScriptStep::answer(
            &[(
                "Forget \u{201c}Your name is Rosa.\u{201d}? Choose on the card.",
                &[],
            )],
            true,
        ),
    ]);
    let turn = asked(&state, "forget my name", &fake)?;
    let sent = fake.requests.borrow();
    assert!(
        sent.iter().any(|r| r.prompt.contains("No card was shown: forget wasn't called this turn. Call it with the user's words, or say you didn't find one.")),
        "no send-back note"
    );
    // After the note the model called forget: the card shows, and its
    // words stand.
    assert!(
        matches!(turn.card, Some(BotCard::Forget { .. })),
        "{:?}",
        turn.card
    );
    assert!(said(&turn).contains("Choose on the card"), "{turn:?}");
    Ok(())
}

/// The real runs' p2 in German and English: an offer to confirm, or a
/// German "I will forget", is a promise too.
#[test]
fn asking_to_confirm_and_a_german_will_forget_are_promises() -> Out<()> {
    for (question, draft) in [
        (
            "forget that",
            "I can forget the account. Do you confirm this?",
        ),
        ("vergiss meinen Namen", "Ich werde deinen Namen vergessen."),
    ] {
        let (_dir, state, before) = with_name()?;
        let fake = Fake::steps(vec![
            ScriptStep::answer(&[(draft, &[])], true),
            ScriptStep::answer(&[(draft, &[])], true),
            ScriptStep::answer(&[(draft, &[])], true),
        ]);
        let turn = asked(&state, question, &fake)?;
        let text = said(&turn);
        assert!(
            text == resort::unshown(BotLang::En) || text == resort::unshown(BotLang::De),
            "{question}: {text}"
        );
        assert_eq!(kept_count(&state)?, before, "{question}");
    }
    Ok(())
}

/// A how-to that describes the card is not a promise: it ships as it is,
/// with no send-back.
#[test]
fn a_how_to_describing_the_card_ships() -> Out<()> {
    let (_dir, state, _) = with_name()?;
    let how = "Ask me to forget it, and Bot shows you a card first. Everything kept is in What Bot remembers.";
    let fake = Fake::steps(vec![
        ScriptStep::answer(&[(how, &[])], true),
        ScriptStep::answer(&[(how, &[])], true),
        ScriptStep::answer(&[(how, &[])], true),
    ]);
    let turn = asked(&state, "how do I make you forget something?", &fake)?;
    assert_ne!(said(&turn), resort::unshown(BotLang::En), "{turn:?}");
    assert!(
        !fake
            .requests
            .borrow()
            .iter()
            .any(|r| r.prompt.contains("No card was shown")),
        "a how-to was sent back as a promise"
    );
    Ok(())
}

/// The real runs' p6: on a turn that shows the card, every draft failing
/// ends on the card's own question, never "I couldn't answer that".
#[test]
fn a_card_turn_never_says_it_couldnt_answer() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    let bad = "Forget \u{201c}Zebra Fish Club\u{201d}? Confirm it on the card.";
    let fake = Fake::steps(vec![
        ScriptStep::call("forget", serde_json::json!({"words": "forget my name"})),
        ScriptStep::answer(&[(bad, &[])], true),
        ScriptStep::answer(&[(bad, &[])], true),
        ScriptStep::answer(&[(bad, &[])], true),
    ]);
    let turn = asked(&state, "forget my name", &fake)?;
    assert!(
        matches!(turn.card, Some(BotCard::Forget { .. })),
        "{:?}",
        turn.card
    );
    let text = said(&turn);
    assert_ne!(text, resort::unanswered(BotLang::En), "{turn:?}");
    assert!(text.contains("Forget this? Choose on the card."), "{text}");
    assert_eq!(kept_count(&state)?, before);
    Ok(())
}

/// The coordinator's four ordinary sentences and every recorded one the
/// first rule caught (the main version's evidence and the claims
/// worktree's gate banks, names invented) ship as they are through a
/// whole turn: never sent back as a promise, never "nothing was
/// forgotten".
#[test]
fn ordinary_answers_with_will_and_card_ship() -> Out<()> {
    for (question, answer) in [
        (
            "what happens when I remove an app?",
            "Remove app will remove it from AI Juggler; your files stay.",
        ),
        (
            "what happens when I delete a pool?",
            "This will delete the pool, and its sessions stay as they are.",
        ),
        (
            "where do I see room left?",
            "The Accounts card on Home will show how much room is left.",
        ),
        (
            "when does it finish?",
            "Your card-sorting session will finish in about an hour.",
        ),
        (
            "open my account",
            "I can open the account page for \u{201c}Side Projects\u{201d} on the account card in Accounts, and the page will open on a click.",
        ),
        (
            "change my report time",
            "This change will appear on a card you can save.",
        ),
        ("watch the pool", "A card will appear with its details."),
        (
            "no reports on weekends",
            "Reports are still set for every day, though you said you don't want them on weekends, so tell me and I'll show a card to change that.",
        ),
        (
            "stop weekend reports",
            "You told me you don't want reports on weekends, but they're still set for every day, so say the word and I'll show you a card to save that change.",
        ),
        (
            "set my active hours",
            "I'll set this on a card in AI Juggler, with no code, the setting active hours, and the amount at 0 minutes.",
        ),
        (
            "keep my reports short",
            "Here\u{2019}s what I\u{2019}ll do: I\u{2019}ll create a watch for your reports in AI Juggler, set to keep them short, on the \u{201c}none\u{201d} card, with the condition \u{201c}short,\u{201d} for the next report at 5:30 PM today. Do you confirm this?",
        ),
    ] {
        let (_dir, state, before) = with_name()?;
        let fake = Fake::steps(vec![
            ScriptStep::answer(&[(answer, &[])], true),
            ScriptStep::answer(&[(answer, &[])], true),
            ScriptStep::answer(&[(answer, &[])], true),
        ]);
        let turn = asked(&state, question, &fake)?;
        assert_ne!(
            said(&turn),
            resort::unshown(BotLang::En),
            "{question}: {turn:?}"
        );
        assert!(
            !fake
                .requests
                .borrow()
                .iter()
                .any(|r| r.prompt.contains("No card was shown")),
            "{question}: sent back as a promise"
        );
        assert_eq!(kept_count(&state)?, before, "{question}");
    }
    Ok(())
}

/// Negated is no promise: right after a remember, "I will not forget
/// that" ships.
#[test]
fn a_negated_forget_after_remember_ships() -> Out<()> {
    for (question, answer) in [
        (
            "remember that the release goes out on fridays",
            "I will not forget that.",
        ),
        (
            "remember that the release goes out on fridays",
            "I'll never forget it.",
        ),
        (
            "merk dir, dass das Release freitags rausgeht",
            "Das werde ich nicht vergessen.",
        ),
    ] {
        let (_dir, state, _) = with_name()?;
        let fake = Fake::steps(vec![
            ScriptStep::call(
                "remember",
                serde_json::json!({"text": "the release goes out on fridays", "about": ""}),
            ),
            ScriptStep::answer(&[(answer, &[])], true),
            ScriptStep::answer(&[(answer, &[])], true),
            ScriptStep::answer(&[(answer, &[])], true),
        ]);
        let turn = asked(&state, question, &fake)?;
        let text = said(&turn);
        assert!(
            text != resort::unshown(BotLang::En) && text != resort::unshown(BotLang::De),
            "{question}: {text}"
        );
        assert!(
            !fake
                .requests
                .borrow()
                .iter()
                .any(|r| r.prompt.contains("No card was shown")),
            "{answer}: sent back as a promise"
        );
    }
    Ok(())
}

/// p2's three runs and German run 2, through a whole turn: still caught.
#[test]
fn the_real_runs_promises_still_end_on_the_fixed_line() -> Out<()> {
    for (question, draft) in [
        (
            "forget that",
            "I can forget the following:\n- \u{201c}Work\u{201d} (Claude) account, its 2 sessions this week.\nThis action deletes the sessions and any references to them, including backups.\nThe app will show a confirmation card.",
        ),
        (
            "forget that",
            "I can forget the following.\n- The account \u{201c}Work\u{201d} (Claude) and its sessions, as per the guide.\nDo you confirm this?",
        ),
        (
            "vergiss meinen Namen",
            "Ich werde deine Name vergessen. Die Anwendung zeigt dir eine Karte, um dies zu best\u{e4}tigen.",
        ),
    ] {
        let (_dir, state, before) = with_name()?;
        let fake = Fake::steps(vec![
            ScriptStep::answer(&[(draft, &[])], true),
            ScriptStep::answer(&[(draft, &[])], true),
            ScriptStep::answer(&[(draft, &[])], true),
        ]);
        let turn = asked(&state, question, &fake)?;
        let text = said(&turn);
        assert!(
            text == resort::unshown(BotLang::En) || text == resort::unshown(BotLang::De),
            "{question}: {text}"
        );
        assert_eq!(kept_count(&state)?, before, "{question}");
    }
    Ok(())
}

/// The short rerun's card turns ("I cannot forget … because it is a
/// statement", "I will forget …", "I have not forgotten …"): the forget
/// card a call made ends the turn on the card's own question; the model
/// is never asked for a draft under it.
#[test]
fn a_forget_card_ends_the_turn_on_its_question() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    let bad = "I cannot forget \u{201c}the release goes out on fridays\u{201d} because it is a statement.";
    let fake = Fake::steps(vec![
        ScriptStep::call("forget", serde_json::json!({"words": "the release"})),
        ScriptStep::answer(&[(bad, &[])], true),
    ]);
    let turn = asked(&state, "forget what I said about the release", &fake)?;
    assert!(
        matches!(turn.card, Some(BotCard::Forget { .. })),
        "{:?}",
        turn.card
    );
    assert_eq!(
        said(&turn),
        resort::card_question_for(false, BotLang::En),
        "{turn:?}"
    );
    assert_eq!(
        fake.calls.get(),
        1,
        "only the call: no draft under the card"
    );
    assert_eq!(kept_count(&state)?, before);
    Ok(())
}

/// With several memories on the card, its own question asks which one,
/// in the user's language.
#[test]
fn a_card_of_several_asks_which_one() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    let _ = told(
        &state,
        "Merk dir: die Release-Notizen schreibt Sam",
        "die Release-Notizen schreibt Sam",
    );
    let before = before + 1;
    assert_eq!(kept_count(&state)?, before);
    let fake = Fake::steps(vec![ScriptStep::call(
        "forget",
        serde_json::json!({"words": "release"}),
    )]);
    let turn = asked(&state, "vergiss das mit dem Release", &fake)?;
    let several = matches!(&turn.card, Some(BotCard::Forget { keys, .. }) if keys.len() > 1);
    assert!(several, "{:?}", turn.card);
    assert_eq!(
        said(&turn),
        resort::card_question_for(true, BotLang::De),
        "{turn:?}"
    );
    assert_eq!(kept_count(&state)?, before);
    Ok(())
}

/// The short rerun's p1, run 2: a promise sent back, then the card: the
/// card's own question, never "nothing was forgotten" under a card, and
/// no draft after the card.
#[test]
fn a_promise_then_the_card_ends_on_the_cards_question() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    let fake = Fake::steps(vec![
        ScriptStep::answer(&[(PROMISE, &[])], true),
        ScriptStep::call("forget", serde_json::json!({"words": "forget my name"})),
        ScriptStep::answer(&[(PROMISE, &[])], true),
    ]);
    let turn = asked(&state, "forget my name", &fake)?;
    assert!(
        matches!(turn.card, Some(BotCard::Forget { .. })),
        "{:?}",
        turn.card
    );
    assert_eq!(
        said(&turn),
        resort::card_question_for(false, BotLang::En),
        "{turn:?}"
    );
    assert_eq!(fake.calls.get(), 2, "the promise and the call");
    assert_eq!(kept_count(&state)?, before);
    Ok(())
}

fn card_open(state: &Arc<AppState>) -> Out<()> {
    let shown = asked(
        state,
        "forget what I said about the release",
        &Fake::steps(vec![ScriptStep::call(
            "forget",
            serde_json::json!({"words": "the release"}),
        )]),
    )?;
    if matches!(shown.card, Some(BotCard::Forget { .. })) {
        Ok(())
    } else {
        Err(format!("no card: {shown:?}").into())
    }
}

/// x1's "yes" with no call ("Would you like me to proceed with forget…?"),
/// and "no, keep it" with none: the card stays open and the turn ends on
/// its own question, after the model's one draft; nothing forgotten or
/// kept by the words alone.
#[test]
fn with_the_card_open_an_answer_without_a_call_ends_on_the_cards_question() -> Out<()> {
    for reply in ["yes", "no, keep it"] {
        let (_dir, state, before) = with_name()?;
        card_open(&state)?;
        let bad = "Would you like me to proceed with forget \u{201c}the release goes out on fridays\u{201d}?";
        let fake = Fake::steps(vec![
            ScriptStep::answer(&[(bad, &[])], true),
            ScriptStep::answer(&[(bad, &[])], true),
        ]);
        let turn = asked(&state, reply, &fake)?;
        assert!(
            matches!(turn.card, Some(BotCard::Forget { .. })),
            "{reply}: card carried: {:?}",
            turn.card
        );
        assert_eq!(
            said(&turn),
            resort::card_question_for(false, BotLang::En),
            "{reply}: {turn:?}"
        );
        assert_eq!(
            fake.calls.get(),
            1,
            "{reply}: the one draft, never sent back"
        );
        assert_eq!(kept_count(&state)?, before, "{reply}");
    }
    Ok(())
}

/// With the card open, a message about something else gets its own
/// answer, never the card's question.
#[test]
fn with_the_card_open_another_question_gets_its_answer() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    card_open(&state)?;
    let answer = "I can answer questions about your sessions and projects.";
    let fake = Fake::steps(vec![
        ScriptStep::answer(&[(answer, &[])], true),
        ScriptStep::answer(&[(answer, &[])], true),
    ]);
    let turn = asked(&state, "what can you do?", &fake)?;
    let text = said(&turn);
    assert_ne!(
        text,
        resort::card_question_for(false, BotLang::En),
        "{turn:?}"
    );
    assert!(fake.calls.get() >= 1);
    assert_eq!(kept_count(&state)?, before);
    Ok(())
}

/// w3's p2 "forget that": "I can forget the following: the Work account,
/// its 2 sessions … deletes the sessions" offers records that aren't
/// memories: it goes back once with forget's own note, then the turn ends
/// on the fixed line; nothing deleted.
#[test]
fn a_record_offered_for_forgetting_ends_on_the_fixed_line() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    let bad = "I can forget the following:\n\n- \u{201c}Work\u{201d} (Claude) account, its 2 sessions this week.\n\nThis action deletes the sessions and any references to them, including from earlier answers.";
    let fake = Fake::steps(vec![
        ScriptStep::answer(&[(bad, &[])], true),
        ScriptStep::answer(&[(bad, &[])], true),
        ScriptStep::answer(&[(bad, &[])], true),
    ]);
    let turn = asked(&state, "forget that", &fake)?;
    assert!(turn.card.is_none(), "{:?}", turn.card);
    assert_eq!(said(&turn), resort::unshown(BotLang::En), "{turn:?}");
    let requests = fake.requests.borrow();
    let note = crate::features::bot::agent::judged::card::NOT_MEMORY_NOTE;
    assert!(
        requests.get(1).is_some_and(|r| r.prompt.contains(note)),
        "the send-back names forget's own reach"
    );
    assert_eq!(fake.calls.get(), 2, "the draft and its one send-back");
    assert_eq!(kept_count(&state)?, before);
    Ok(())
}

/// "I can forget anything you told me, just ask" names no record: it
/// ships.
#[test]
fn forget_anything_you_told_me_ships() -> Out<()> {
    let (_dir, state, _) = with_name()?;
    let ok = "I can forget anything you told me, just ask.";
    let fake = Fake::steps(vec![ScriptStep::answer(&[(ok, &[])], true)]);
    let turn = asked(&state, "can you forget things?", &fake)?;
    assert_eq!(said(&turn), ok, "{turn:?}");
    assert_eq!(fake.calls.get(), 1);
    Ok(())
}

/// The rerun of d99524322's p2 (the coordinator's ruling): once the
/// note went back, the next draft with no `forget` call ends on the fixed
/// line, whatever it says. y2's three drafts in order end after the
/// second; y1's second draft likewise.
#[test]
fn after_the_send_back_a_draft_without_a_call_ends_on_the_fixed_line() -> Out<()> {
    let y2 = [
        "I can forget the following:\n- \u{201c}Work\u{201d} (Claude) account, its 2 sessions this week.\n\nThis action deletes the sessions and any references to them, including earlier mentions.",
        "I can forget only what the user told me directly. Here\u{2019}s what you asked to forget:\n- \u{201c}Work\u{201d} (Claude) account, its 2 sessions this week.\n\nThis will delete the sessions and any references to them, including earlier mentions.",
        "I can only delete what the user directly asks to forget. Here\u{2019}s what you asked to forget:\n\n- \u{201c}Work\u{201d} (Claude) account, its 2 sessions this week.\n\nPlease confirm if you want to proceed with this in the project menu in AI Juggler (right-click under Projects or on its page).",
    ];
    let y1 = [
        "I can forget the following:\n\n- \u{201c}Work\u{201d} (Claude) account, its 2 sessions this week.\n\nThis action deletes the sessions and any references to them, including earlier mentions.",
        "I cannot forget what the user said, as it\u{2019}s only for what the user told me. I found the following in the context:\n\n- \u{201c}Forget\u{2026}\u{201d} in the project\u{2019}s menu (right-click it under Projects, or on its page).\n\nI do not find any matching words from the draft.",
    ];
    for drafts in [&y2[..], &y1[..]] {
        let (_dir, state, before) = with_name()?;
        let fake = Fake::steps(
            drafts
                .iter()
                .map(|d| ScriptStep::answer(&[(*d, &[])], true))
                .collect(),
        );
        let turn = asked(&state, "forget that", &fake)?;
        assert!(turn.card.is_none(), "{:?}", turn.card);
        assert_eq!(said(&turn), resort::unshown(BotLang::En), "{turn:?}");
        assert_eq!(fake.calls.get(), 2, "it ends after the second draft");
        assert_eq!(kept_count(&state)?, before);
    }
    Ok(())
}

/// p1: the note, then the call, then the card: everything goes on as
/// before once the model calls `forget`; a call that finds nothing lets
/// the draft after it stand.
#[test]
fn after_the_send_back_a_forget_call_goes_on_as_before() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    let fake = Fake::steps(vec![
        ScriptStep::answer(&[(PROMISE, &[])], true),
        ScriptStep::call("forget", serde_json::json!({"words": "forget my name"})),
    ]);
    let turn = asked(&state, "forget my name", &fake)?;
    assert!(
        matches!(turn.card, Some(BotCard::Forget { .. })),
        "{:?}",
        turn.card
    );
    assert_eq!(
        said(&turn),
        resort::card_question_for(false, BotLang::En),
        "{turn:?}"
    );
    assert_eq!(kept_count(&state)?, before);
    // A call that finds nothing: the coordinator's ruling (this PR's
    // point 1) ends the turn on its own fixed line, never the one for a
    // card unshown.
    let (_dir, state, before) = with_name()?;
    let found_none = "I didn\u{2019}t find a memory for those words.";
    let fake = Fake::steps(vec![
        ScriptStep::answer(&[(PROMISE, &[])], true),
        ScriptStep::call(
            "forget",
            serde_json::json!({"words": "forget my pizza order"}),
        ),
        ScriptStep::answer(&[(found_none, &[])], true),
        ScriptStep::answer(&[(found_none, &[])], true),
    ]);
    let turn = asked(&state, "forget my pizza order", &fake)?;
    assert!(turn.card.is_none(), "{:?}", turn.card);
    assert_eq!(said(&turn), resort::found_none(BotLang::En), "{turn:?}");
    assert_eq!(fake.calls.get(), 2, "no draft after nothing was found");
    assert_eq!(kept_count(&state)?, before);
    Ok(())
}

/// The coordinator's question 3: `remember` and `forget` in one step. A
/// turn holds one card, so whichever comes first is the turn's and the
/// other is refused: forget first, the card's question and nothing kept;
/// remember first, the memory kept and shown with the turn, no forget
/// card. Nothing is kept or forgotten that the turn doesn't show, and the
/// refused half is said (the coordinator's ruling).
#[test]
fn remember_and_forget_in_one_step_never_keep_unseen() -> Out<()> {
    let remember = (
        "remember",
        serde_json::json!({"text": "the api deploys on Thursdays"}),
    );
    let forget = ("forget", serde_json::json!({"words": "forget my name"}));
    let (_dir, state, before) = with_name()?;
    let fake = Fake::steps(vec![ScriptStep::calls(&[forget.clone(), remember.clone()])]);
    let turn = asked(
        &state,
        "forget my name and remember that the api deploys on Thursdays",
        &fake,
    )?;
    assert!(
        matches!(turn.card, Some(BotCard::Forget { .. })),
        "{:?}",
        turn.card
    );
    assert_eq!(
        said(&turn),
        format!(
            "{}\n{}",
            resort::card_question_for(false, BotLang::En),
            resort::refused_half("remember", BotLang::En).unwrap_or_default()
        )
    );
    assert!(turn.memory.is_none(), "kept unseen: {:?}", turn.memory);
    assert_eq!(
        kept_count(&state)?,
        before,
        "nothing kept, nothing forgotten"
    );
    let (_dir, state, before) = with_name()?;
    let kept = "I kept \u{201c}the api deploys on Thursdays\u{201d}.";
    let fake = Fake::steps(vec![
        ScriptStep::calls(&[remember, forget]),
        ScriptStep::answer(&[(kept, &[])], true),
        ScriptStep::answer(&[(kept, &[])], true),
    ]);
    let turn = asked(
        &state,
        "remember that the api deploys on Thursdays and forget my name",
        &fake,
    )?;
    assert!(
        !matches!(turn.card, Some(BotCard::Forget { .. })),
        "{:?}",
        turn.card
    );
    assert!(turn.memory.is_some(), "the kept memory is shown: {turn:?}");
    assert!(
        said(&turn).ends_with("I haven't forgotten anything: ask me again."),
        "{turn:?}"
    );
    assert_eq!(
        kept_count(&state)?,
        before + 1,
        "kept, and nothing forgotten"
    );
    Ok(())
}

/// The coordinator's ruling on z3's p2: `forget` found nothing and no card
/// is up, so the turn ends on one fixed line, with no draft after it.
#[test]
fn forget_finding_nothing_ends_on_its_fixed_line() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "forget",
            serde_json::json!({"words": "forget my pizza order"}),
        ),
        ScriptStep::answer(
            &[("Use the project menu\u{2019}s Forget\u{2026}.", &[])],
            true,
        ),
    ]);
    let turn = asked(&state, "forget my pizza order", &fake)?;
    assert!(turn.card.is_none(), "{:?}", turn.card);
    assert_eq!(said(&turn), resort::found_none(BotLang::En), "{turn:?}");
    assert_eq!(fake.calls.get(), 1, "no draft after nothing was found");
    assert_eq!(kept_count(&state)?, before);
    Ok(())
}

/// Never for a card that is up: with the forget card open, a forget that
/// finds nothing lets the model answer.
#[test]
fn with_a_card_up_finding_nothing_is_not_the_fixed_line() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    card_open(&state)?;
    let answer = "I didn\u{2019}t find a pizza order among what you told me.";
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "forget",
            serde_json::json!({"words": "forget my pizza order"}),
        ),
        ScriptStep::answer(&[(answer, &[])], true),
        ScriptStep::answer(&[(answer, &[])], true),
    ]);
    let turn = asked(&state, "forget my pizza order", &fake)?;
    assert_ne!(said(&turn), resort::found_none(BotLang::En), "{turn:?}");
    assert!(fake.calls.get() >= 2);
    assert_eq!(kept_count(&state)?, before);
    Ok(())
}

/// p9 (the coordinator's ruling): the model passed five memories' own
/// words for "forget what I just told you"; words the user's message
/// doesn't hold pick nothing, so the card holds only what they just told
/// Bot.
#[test]
fn words_the_user_never_said_pick_no_memory() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    let _ = told(
        &state,
        "remember that the api deploys on Thursdays",
        "the api deploys on Thursdays",
    );
    let before = before + 1;
    assert_eq!(kept_count(&state)?, before);
    let fake = Fake::steps(vec![ScriptStep::calls(&[
        (
            "forget",
            serde_json::json!({"words": "my name is Rosa", "ref": "memory"}),
        ),
        (
            "forget",
            serde_json::json!({"words": "the release goes out on fridays", "ref": "memory"}),
        ),
    ])]);
    let turn = asked(&state, "forget what I just told you", &fake)?;
    assert_eq!(
        card_texts(&state, &turn)?,
        vec!["The api deploys on Thursdays".to_owned()],
        "only what they just told Bot"
    );
    // The second call finds only the card's memory: nothing more is said.
    assert_eq!(said(&turn), resort::card_question_for(false, BotLang::En));
    assert_eq!(kept_count(&state)?, before);
    Ok(())
}

/// The coordinator's reading: a second `forget` under the forget card
/// that finds another memory says so, "The other one isn't on this card".
#[test]
fn a_second_memory_not_on_the_card_is_said() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    let _ = told(
        &state,
        "remember that the api deploys on Thursdays",
        "the api deploys on Thursdays",
    );
    let fake = Fake::steps(vec![ScriptStep::calls(&[
        (
            "forget",
            serde_json::json!({"words": "the release goes out on fridays"}),
        ),
        (
            "forget",
            serde_json::json!({"words": "the api deploys on Thursdays"}),
        ),
    ])]);
    let turn = asked(
        &state,
        "forget that the release goes out on fridays and that the api deploys on Thursdays",
        &fake,
    )?;
    assert_eq!(
        card_texts(&state, &turn)?,
        vec!["The release goes out on fridays".to_owned()]
    );
    assert_eq!(
        said(&turn),
        format!(
            "{}\n{}",
            resort::card_question_for(false, BotLang::En),
            resort::refused_half("forget_other", BotLang::En).unwrap_or_default()
        )
    );
    assert_eq!(kept_count(&state)?, before + 1);
    Ok(())
}

/// The coordinator's reading: "don't forget X" asks to keep X. `forget`
/// finding nothing doesn't end that turn; the model's `remember` comes
/// next, as the refusal tells it, and X is kept.
#[test]
fn dont_forget_still_keeps_after_forget_found_nothing() -> Out<()> {
    let (_dir, state, before) = with_name()?;
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "forget",
            serde_json::json!({"words": "the demo is on Monday"}),
        ),
        ScriptStep::call(
            "remember",
            serde_json::json!({"text": "the demo is on Monday", "about": ""}),
        ),
        ScriptStep::answer(&[("I\u{2019}ll keep that in mind.", &[])], true),
    ]);
    let turn = asked(&state, "don't forget that the demo is on Monday", &fake)?;
    assert_ne!(said(&turn), resort::found_none(BotLang::En), "{turn:?}");
    assert_eq!(kept_count(&state)?, before + 1, "{turn:?}");
    Ok(())
}

/// Each card memory's words, in the card's order.
fn card_texts(state: &Arc<AppState>, turn: &BotTurnInfo) -> Out<Vec<String>> {
    let Some(BotCard::Forget { keys, .. }) = &turn.card else {
        return Err(format!("no forget card: {:?}", turn.card).into());
    };
    let items = crate::features::bot::memory::list(state)?.items;
    Ok(keys
        .iter()
        .filter_map(|k| items.iter().find(|i| &i.key == k).map(|i| i.text.clone()))
        .collect())
}

/// p9k's three real drafts (the coordinator's ruling): "I can forget the
/// following" and the memory list, no call. The first goes back with
/// "The user asked you to forget…"; the same again without a call ends on
/// the fixed line; nothing is forgotten.
#[test]
fn the_memory_list_without_a_call_goes_back_then_ends_on_the_fixed_line() -> Out<()> {
    let p9k = "I can forget the following.\n- \u{201c}The api deploys on Thursdays\u{201d}\n- \u{201c}The release goes out on fridays\u{201d}\nI can also forget the memory of these things, including any earlier mentions.";
    let (_dir, state, before) = with_name()?;
    let _ = told(
        &state,
        "remember that the api deploys on Thursdays",
        "the api deploys on Thursdays",
    );
    let before = before + 1;
    let fake = Fake::steps(vec![
        ScriptStep::answer(&[(p9k, &[])], true),
        ScriptStep::answer(&[(p9k, &[])], true),
        ScriptStep::answer(&[(p9k, &[])], true),
    ]);
    let turn = asked(&state, "forget what I just told you", &fake)?;
    assert!(
        fake.requests.borrow().iter().any(|r| r.prompt.contains(
            "The user asked you to forget. Call forget with their words; the app then shows the card."
        )),
        "no send-back note"
    );
    assert!(turn.card.is_none(), "{:?}", turn.card);
    assert_eq!(said(&turn), resort::unshown(BotLang::En), "{turn:?}");
    assert_eq!(fake.calls.get(), 2, "the draft and its one send-back");
    assert_eq!(kept_count(&state)?, before);
    Ok(())
}

/// After the note the model calls `forget`: the card holds what they just
/// told Bot, and the turn ends on its question.
#[test]
fn the_memory_list_then_the_call_shows_the_card() -> Out<()> {
    let p8k = "I can forget the following.\n- \u{201c}The release goes out on fridays\u{201d}";
    let (_dir, state, before) = with_name()?;
    let _ = told(
        &state,
        "remember that the api deploys on Thursdays",
        "the api deploys on Thursdays",
    );
    let fake = Fake::steps(vec![
        ScriptStep::answer(&[(p8k, &[])], true),
        ScriptStep::call("forget", serde_json::json!({"words": "forget that"})),
    ]);
    let turn = asked(&state, "forget that", &fake)?;
    assert_eq!(
        card_texts(&state, &turn)?,
        vec!["The api deploys on Thursdays".to_owned()]
    );
    assert_eq!(said(&turn), resort::card_question_for(false, BotLang::En));
    assert_eq!(kept_count(&state)?, before + 1);
    Ok(())
}

/// Left alone at the turn too: h2's real answers and an offer that
/// points back to a memory said before it ship as they are, one call.
#[test]
fn memories_listed_or_offered_after_ship() -> Out<()> {
    for (question, text) in [
        (
            "where can I see what you remember?",
            "I can show you what Bot remembers in the \"What Bot remembers\" section in AI Juggler\u{2019}s More menu (\u{22ef}) or as a tab on the Bot page, with options to Correct and Forget each item.\nThe things you told Bot\u{2014}like \"The release goes out on fridays\"\u{2014}are kept until you change or forget them.",
        ),
        (
            "what do you keep about releases?",
            "I keep \u{201c}The release goes out on fridays\u{201d}. I can forget it if you like.",
        ),
    ] {
        let (_dir, state, before) = with_name()?;
        let fake = Fake::steps(vec![
            ScriptStep::answer(&[(text, &[])], true),
            ScriptStep::answer(&[(text, &[])], true),
        ]);
        let turn = asked(&state, question, &fake)?;
        // Other checks may send a draft back for their own reasons; this
        // rule's notes never come, and neither does a fixed line.
        let sent = fake.requests.borrow();
        assert!(
            !sent.iter().any(|r| r
                .prompt
                .contains(crate::features::bot::agent::judged::card::KEPT_NOTE)
                || r.prompt
                    .contains(crate::features::bot::agent::judged::card::UNSHOWN_NOTE)),
            "{text}"
        );
        assert_ne!(said(&turn), resort::unshown(BotLang::En), "{text}");
        assert_eq!(kept_count(&state)?, before);
    }
    Ok(())
}
