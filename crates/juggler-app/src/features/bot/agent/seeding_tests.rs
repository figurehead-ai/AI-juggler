//! 0.5.8's smart context seeding (the real-model gate's fix round): an
//! asked kind's records through the model's own find (0.5.11: no listing
//! by its name), and an aside turn's card. Split from
//! `tests.rs` (the size budget); its helpers are shared.

use super::budget::RunKind;
use super::tests::{
    ASIDES, STUFF, aside_or_work, ask, ask_saying, ended_on, goal, home, records, tool_outcomes,
    web_asks,
};
use super::{Goal, Outcome, StepKind};
use crate::features::bot::fake::{Fake, ScriptStep};

/// 0.5.8 (the gate: "List my accounts." answered "You have 4 accounts."
/// with the names refused). 0.5.11 (no keyword routing): the kind's word
/// brings in no listing; the model calls `records(find)` for the kind, and
/// its result, every record by name with its handle, is the listing, in
/// any language.
#[test]
fn an_asked_kind_is_the_models_find_and_the_loop_still_answers() {
    for question in ["List my sessions.", "Zeige meine Sitzungen."] {
        let fake = Fake::steps(vec![
            ScriptStep::call(
                "records",
                serde_json::json!({"action": "find", "kind": "sessions", "state": "any"}),
            ),
            web_asks(),
        ]);
        let end = ask(&goal(question), &fake, RunKind::Turn);
        let first = fake.requests.borrow()[0].prompt.clone();
        assert!(
            !first.contains("(read by code, complete: "),
            "{question}: no listing by the kind's word: {first}"
        );
        assert!(
            !end.steps.iter().any(|s| s.line.key == "seeded_listing"),
            "{question}"
        );
        let second = fake.requests.borrow()[1].prompt.clone();
        assert!(
            second.contains("\u{201c}web\u{201d}"),
            "{question}: {second}"
        );
        assert!(
            end.steps.iter().any(|s| s.kind == Some(StepKind::Answer)),
            "the model still answers"
        );
    }
}

/// 0.5.8 (the gate: "what is 3+5" drafted "You have 4 accounts." off the
/// card, and the failed run ended on "You have 1 account."): a turn whose
/// meaning is aside keeps only the card's model line, and its failed run
/// never ends on a record count. Bot v3 §3.6: nor does a work turn's: no
/// turn ends on a count code wrote, and the loop runs either way.
#[test]
fn an_aside_turn_never_becomes_a_record_count() {
    let miscounts = || {
        Fake::steps(vec![
            ScriptStep::Text("You have 4321 pools.".to_owned()),
            ScriptStep::Text("You have 4321 pools.".to_owned()),
        ])
        .with_embedder(Box::new(aside_or_work))
    };
    let aside = miscounts();
    let end = ask(&goal(ASIDES[1]), &aside, RunKind::Turn);
    let told = aside.requests.borrow()[0].prompt.clone();
    assert!(
        !told.contains("<counts>"),
        "no counts beside an aside turn: {told}"
    );
    assert!(
        end.steps.iter().any(|s| s.kind == Some(StepKind::Answer)),
        "the model still answers"
    );
    if let Outcome::Answered(checked) = &end.outcome {
        assert!(
            !checked.parts.iter().any(|p| p.text.contains("pools")),
            "{:?}",
            checked.parts
        );
    }
    let work = miscounts();
    let end = ask(&goal(STUFF), &work, RunKind::Turn);
    // The gate on slices 2-4 (the counts read out for "What needs me?"):
    // a work turn not asking how many has no counts, by its meaning.
    assert!(!work.requests.borrow()[0].prompt.contains("<counts>"));
    assert_eq!(
        ended_on(&end),
        super::resort::unanswered(crate::features::bot::dto::BotLang::En)
    );
    // A turn asking how many has them, as data (its meaning beside the
    // counting lines').
    let how_many = super::sense::COUNTS.lines[0];
    let counting = Fake::steps(vec![ScriptStep::Text("You have 4321 pools.".to_owned())])
        .with_embedder(Box::new(crate::features::bot::fake_embeddings::by_words));
    let _ = ask(&goal(how_many), &counting, RunKind::Turn);
    let told = counting.requests.borrow()[0].prompt.clone();
    assert!(told.contains(super::asked::COUNTS), "{told}");
    assert!(told.contains(super::asked::COUNTS_END), "{told}");
}

/// 0.5.8 (the gate: "what is 3+5", its card cut to the model line, was
/// still told "say these numbers as they are", drafted "You have 8
/// accounts.", and read-back made it "You have 1 account."): an aside
/// turn's card asks for no numbers, and read-back corrects only a count
/// the card gave the step. A work turn's bare account total is still read
/// back against the Accounts.
#[test]
fn read_back_corrects_only_a_count_the_card_gave() {
    let says_eight = || {
        Fake::steps(vec![
            ScriptStep::Text("You have 8 accounts.".to_owned()),
            ScriptStep::Text("You have 8 accounts.".to_owned()),
        ])
        .with_embedder(Box::new(aside_or_work))
    };
    let aside = says_eight();
    let end = ask(&goal(ASIDES[1]), &aside, RunKind::Turn);
    let told = aside.requests.borrow()[0].prompt.clone();
    assert!(
        !told.contains("say these numbers"),
        "an aside card asks for no numbers: {told}"
    );
    if let Outcome::Answered(checked) = &end.outcome {
        let said: String = checked.parts.iter().map(|p| p.text.as_str()).collect();
        assert!(
            !said.contains("account") || said.contains("8 accounts"),
            "read-back rewrote an aside turn's number: {said}"
        );
    }
    let work = says_eight();
    let end = ask(&goal(STUFF), &work, RunKind::Turn);
    // Not asking how many: no counts given (the gate on slices 2-4).
    assert!(!work.requests.borrow()[0].prompt.contains("<counts>"));
    assert!(
        !ended_on(&end).contains("8 accounts"),
        "a work turn's total is read back: {}",
        ended_on(&end)
    );
}

/// 0.5.8 (the gate: "Zeige meine Sitzungen." showed the English first
/// draft after the German redraft failed another check): a draft sent back
/// for its language is never the fallback, so the turn never ends on it.
#[test]
fn a_draft_in_the_wrong_language_is_never_shown() {
    const ENGLISH: &str = "You have no sessions right now.";
    let fake = Fake::steps(vec![
        ScriptStep::Text(ENGLISH.to_owned()),
        ScriptStep::Text("Du hast 4321 Pools.".to_owned()),
    ]);
    let mut asked = goal("Zeige meine Sitzungen.");
    asked.lang = crate::features::bot::dto::BotLang::De;
    let end = ask(&asked, &fake, RunKind::Turn);
    assert!(
        end.steps.iter().any(|s| s.outcome == "language"),
        "the English draft went back: {:?}",
        end.steps
            .iter()
            .map(|s| s.outcome.clone())
            .collect::<Vec<_>>()
    );
    assert_ne!(ended_on(&end), ENGLISH);
}

/// 0.5.8 (the gate on ac55ea2ad, agent 24 → 22: "How many accounts are
/// there?" read out each account's room, no count): a count question
/// about a kind of work brings in no other screen's status by that
/// kind's name, so the card's count stays the answer; the notices'
/// own questions still bring theirs in.
#[test]
fn a_count_of_work_brings_in_no_other_screens_status() {
    use crate::features::bot::{ready, seed};
    for asked in [
        "How many accounts are there?",
        "how many sessions do I have",
        "how many apps do I have",
    ] {
        for section in crate::features::bot::features::FEATURES
            .iter()
            .map(|f| &f.section)
            .filter(|s| ready::SECTIONS.iter().any(|r| r.key == s.key))
        {
            assert!(
                seed::seeded_by(section, asked, seed::Here::default(), None).is_none(),
                "{asked:?} brought in {}",
                section.key
            );
        }
    }
    for asked in [
        "how many notifications are unread?",
        "what alerts are there?",
    ] {
        assert!(
            seed::seeded_by(
                &ready::NOTIFICATION_CENTRE,
                asked,
                seed::Here::default(),
                None
            )
            .is_some(),
            "{asked:?}"
        );
    }
}

/// 0.5.8 (the probe: "How many accounts are there?" ended its plain
/// draft on "You have 4 accounts.", past the four sentences a plain reply
/// kept). 0.5.11 (D-200): a plain reply is never cut to a count of
/// sentences: the model's words post whole, or a draft refused twice ends
/// on the last resort, never a part of it.
#[test]
fn a_long_plain_reply_is_never_cut() {
    let draft = "I read the accounts, and here\u{2019}s what I found:\n\n- One account has the most room left this week.\n- Another account is close to its limit for now.\n- A third account has run out of its usage.\n- The last account has no usage reading at all.\n\nYou have 2 accounts.";
    let fake = Fake::steps(vec![
        ScriptStep::Text(draft.to_owned()),
        ScriptStep::Text(draft.to_owned()),
    ])
    .with_embedder(Box::new(aside_or_work));
    let end = ask(&goal("How many accounts are there?"), &fake, RunKind::Turn);
    let said = ended_on(&end);
    let lang = crate::features::bot::dto::BotLang::En;
    let whole = [
        "most room left",
        "close to its limit",
        "run out",
        "no usage reading",
        "You have 2 accounts.",
    ]
    .iter()
    .all(|part| said.contains(part));
    assert!(
        whole
            || said == super::resort::unanswered(lang)
            || said.starts_with(super::resort::lead(lang)),
        "a part of the draft: {said}"
    );
}

/// 0.5.9 (AJ-E3873, the maintainer's "My name is …" answered with a count
/// of sessions): a count of records said to a turn that wasn't about them
/// (aside by its meaning, or one that kept a memory) with nothing read
/// goes back once; the redraft answers what they said. A work turn's
/// count stands.
#[test]
fn a_count_said_to_small_talk_goes_back_once() {
    // The card's own count ("sessions 3"), so only this check refuses it.
    const COUNTED: &str = "Hello there. You have 3 sessions.";
    let kept = Fake::steps(vec![
        ScriptStep::call(
            "remember",
            serde_json::json!({"text": "I prefer short answers", "about": ""}),
        ),
        ScriptStep::Text(COUNTED.to_owned()),
        ScriptStep::Text("Short answers it is.".to_owned()),
    ]);
    let end = ask_saying(&goal("I prefer short answers"), &kept);
    assert!(
        end.steps.iter().any(|s| s.outcome == "unasked"),
        "{:?}",
        end.steps
            .iter()
            .map(|s| (&s.outcome, &s.tool))
            .collect::<Vec<_>>()
    );
    assert_eq!(ended_on(&end), "Short answers it is.");
    let work = Fake::steps(vec![ScriptStep::Text(COUNTED.to_owned())])
        .with_embedder(Box::new(aside_or_work));
    let end = ask(&goal(STUFF), &work, RunKind::Turn);
    assert!(
        !end.steps.iter().any(|s| s.outcome == "unasked"),
        "a work turn's count stands: {}",
        ended_on(&end)
    );
}

/// 0.5.9 (the real model: "thx" was refused twice for its counts, then the
/// first draft shipped, the user card read back): a draft the check
/// refused for a claim never ships. Bot v3 §3.6: no blind second call and
/// no fixed reply picked by the question's words; an aside turn with
/// nothing to show ends on the model's own draft when it passes the hard
/// checks, else on the one line that Bot couldn't answer.
#[test]
fn a_refused_draft_never_ships() {
    let counts = "You have 4321 sessions and 4321 tasks.";
    let fake = Fake::steps(vec![
        ScriptStep::Text(counts.to_owned()),
        ScriptStep::Text(counts.to_owned()),
        ScriptStep::Text("Any time, glad to help.".to_owned()),
    ])
    .with_embedder(Box::new(aside_or_work));
    let end = ask(&goal(ASIDES[0]), &fake, RunKind::Turn);
    let said = ended_on(&end);
    assert_eq!(
        said,
        super::resort::unanswered(crate::features::bot::dto::BotLang::En)
    );
    assert_eq!(
        end.steps.last().map(|s| s.outcome.as_str()),
        Some("answer_none")
    );
    assert!(!said.contains("4321"));
    assert_eq!(
        fake.calls.get(),
        2,
        "the draft and its redraft, no third call"
    );
}

/// 0.5.9 (the real model: "tell me a joke" read a blocked task the smart
/// context put beside it). 0.5.11 (no keyword routing): no turn is set
/// aside, so a turn read as small talk keeps the records its caller gave,
/// as a work turn does; the instructions keep a joke short.
#[test]
fn no_turn_drops_its_records_by_meaning() {
    let line =
        "task \u{201c}Write the release notes\u{201d} [r1], blocked now (why: close in meaning)";
    let told = |question: &str| {
        let fake = Fake::steps(vec![ScriptStep::Text("Sure.".to_owned())])
            .with_embedder(Box::new(aside_or_work));
        let mut asked = goal(question);
        asked.context = vec![line.to_owned()];
        ask(&asked, &fake, RunKind::Turn);
        fake.requests.borrow()[0].prompt.clone()
    };
    assert!(told(ASIDES[0]).contains("release notes"));
    assert!(told(STUFF).contains("release notes"));
}

/// 0.5.9 (the report-day gate: a project's briefing read "accounts 0",
/// "What needs you now: nothing" for a project waiting on its user, and
/// "The Floor shows 0 sessions running", and wrote them): a run its caller
/// gave its facts holds those facts only.
#[test]
fn a_run_given_its_facts_reads_nothing_else() {
    let fake = Fake::steps(vec![ScriptStep::answer(&[("Done.", &[])], false)]);
    let goal = Goal {
        context: vec![
            "- {\"project\": \"\u{201c}web\u{201d}\", \"as it stands\": \"waiting on you\"}"
                .to_owned(),
        ],
        ..goal(
            "Brief me on 'web' for this window: is anything waiting on me? Give a number only from its measured progress.",
        )
    };
    let _ = ask(&goal, &fake, RunKind::Background);
    let prompt = fake.requests.borrow()[0].prompt.clone();
    assert!(prompt.contains("as it stands"), "{prompt}");
    for chat in [
        "<counts>",
        "What needs you now",
        "The Floor, a feature of AI Juggler",
        "What the user can do",
        "<user>",
    ] {
        assert!(!prompt.contains(chat), "{chat}: {prompt}");
    }
}

/// The coordinator's ruling: what needs the user is a smart context
/// section ranked like every other (0.5.7: on the whole question, Home
/// adding to it), each record with its handle and why it came in (a step
/// What Bot looked at shows); a question it doesn't rank for gets one line
/// in brief, and its records stay context, never records checked.
#[test]
fn what_needs_the_user_is_seeded_by_words_or_home_with_handles() {
    let needs_line = format!(
        "What needs you now (read by code, complete): The session \u{201c}web\u{201d} [r1] is waiting on you. {} The account \u{201c}work\u{201d} [r2] runs low.",
        crate::features::bot::tests::web_waited()
    );
    let fake = Fake::steps(vec![ScriptStep::Text("3+5 equals 8.".to_owned())]);
    let end = ask(&goal("what is 3+5"), &fake, RunKind::Turn);
    assert!(
        !fake.requests.borrow()[0]
            .prompt
            .contains("What needs you now (read by code")
    );
    assert_eq!(end.records_checked, 0);
    let fake = Fake::steps(vec![web_asks()]);
    let end = ask(&goal("what needs me"), &fake, RunKind::Turn);
    let told = &fake.requests.borrow()[0].prompt;
    // 0.5.7 (P2): what finished in the last day follows the needs.
    assert!(
        told.contains(&format!(
            "{needs_line} (why: the question says \u{201c}needs\u{201d})\n  - finished in the last day: 1\n  - failed now: 0\n- Finished in the last day (1, newest first; 1 of them today): the session \u{201c}docs\u{201d} [r3] ("
        )),
        "{told}"
    );
    assert!(
        told.contains("). (why: the question says \u{201c}needs\u{201d})"),
        "{told}"
    );
    assert_eq!(tool_outcomes(&end).first().copied(), Some("ok"));
    assert_eq!(end.steps[0].tool.as_deref(), Some("smart_context"));
    assert_eq!(
        end.steps[0].line.args,
        ["the question says \u{201c}needs\u{201d}"]
    );
    // From Home: whole for a question about what waits ("anything for me
    // to look at?"), not at all for any other ("thx").
    let fake = Fake::steps(vec![web_asks()]);
    let end = ask(&home("anything for me to look at?"), &fake, RunKind::Turn);
    assert!(
        fake.requests.borrow()[0]
            .prompt
            .contains(&format!("{needs_line} (why: "))
            && fake.requests.borrow()[0]
                .prompt
                .contains("\n- Finished in the last day")
    );
    assert_eq!(end.steps[0].tool.as_deref(), Some("smart_context"));
    // The control run, must 11: what finished, asked in its own words,
    // gets the finished line. 0.5.11 (no keyword routing): its words never
    // cut the needs away; whatever ranks comes, with the count as data.
    let fake = Fake::steps(vec![web_asks()]);
    let _ = ask(&goal("what finished today?"), &fake, RunKind::Turn);
    let told = &fake.requests.borrow()[0].prompt;
    assert!(
        told.contains("- Finished in the last day (1, newest first; 1 of them today): the session \u{201c}docs\u{201d} [r3] ("),
        "{told}"
    );
    let fake = Fake::steps(vec![web_asks()]);
    let _ = ask(&home("thx"), &fake, RunKind::Turn);
    let told = &fake.requests.borrow()[0].prompt;
    assert!(!told.contains("What needs you now (read by code"), "{told}");
    assert!(!told.contains("wait on you now"), "{told}");
    let fake = Fake::steps(vec![
        records(serde_json::json!({"action": "find", "words": "web"})),
        web_asks(),
    ]);
    let _ = ask(&goal("what is web up to?"), &fake, RunKind::Turn);
    let told = &fake.requests.borrow()[1].prompt;
    assert!(!told.contains("What needs you now (read by code"), "{told}");
    assert!(told.contains(", needs you"), "{told}");
}
