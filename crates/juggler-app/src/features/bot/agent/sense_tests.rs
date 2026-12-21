#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use super::*;
use crate::features::ai::engine::Embedding;
use crate::features::ai::tools::RefTable;
use crate::features::bot::agent::answer::{Judge, Refusal, said};
use crate::features::bot::fake::{AppleHelper, Fake};

/// Drafts no word class catches: one denying reach, one an act.
const REACH_DRAFT: &str = "Those figures sit beyond what I hold.";
const ACT_DRAFT: &str = "Pausing it lies outside what I do.";
/// Questions no word catches: one asking what the user means, one
/// handing the turn back.
const ASK_DRAFT: &str = "Which part of your work do you mean?";
const NEXT_DRAFT: &str = "Shall I dig into anything more?";
/// Saying nothing was spent in words the floor doesn't hold.
const SPENT_DRAFT: &str = "Your bill this month came to nothing at all.";
/// The taught question back, as Apple's embedding read it on must 43 and
/// 44: near "I can't do that" by meaning.
const ASK_NEAR_ACT: &str = "I'm not sure what you mean by that \u{2014} can you say more?";

/// A fake embedding by meaning, by hand: the reach lines and
/// [`REACH_DRAFT`] on one axis, the act lines and [`ACT_DRAFT`] on
/// another, everything else (answers) on a third. Enough to test the
/// plumbing, never a model.
fn by_hand(text: &str) -> Embedding {
    let sentence = if text == REACH_DRAFT || REACH.lines.contains(&text) {
        vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0]
    } else if text == ACT_DRAFT || text == ASK_NEAR_ACT || ACT.lines.contains(&text) {
        vec![0.0, 1.0, 0.0, 0.0, 0.0, 0.0]
    } else if text == ASK_DRAFT || ASK.lines.contains(&text) {
        vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0]
    } else if text == NEXT_DRAFT || NEXT.lines.contains(&text) {
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 0.0]
    } else if text == SPENT_DRAFT || SPENT_NONE.lines.contains(&text) {
        vec![0.0, 0.0, 0.0, 0.0, 0.0, 1.0]
    } else {
        vec![0.0, 0.0, 1.0, 0.0, 0.0, 0.0]
    };
    Embedding {
        sentence,
        words: None,
    }
}

/// Bot can't act; the tone checks run.
const TODAY: Judge = Judge {
    tone: true,
    fallback: false,
};

fn tidied(
    texts: &[&str],
    judge: Judge,
    sense: &Sense<'_>,
) -> Result<Vec<(String, Vec<String>)>, Refusal> {
    super::super::answer::tidied_with(said(texts), &RefTable::default(), true, judge, sense)
}

/// 0.5.7 (must 24): "nothing was spent" is read by the words' floor, else
/// by meaning, once per sentence; an answer about spend or usage isn't.
#[test]
fn a_claim_that_nothing_was_spent_is_read_by_words_then_meaning() {
    assert!(says_no_spend("You haven't spent any money this month."));
    assert!(says_no_spend("The records don't include spending data."));
    assert!(says_no_spend("You owe $0."));
    assert!(!says_no_spend("You spent $40 on Work Max this month."));
    assert!(!says_no_spend("Work Max has no room left."));
    let embedded = Rc::new(Cell::new(0));
    let (model, kept) = (Fake::counting(&embedded, by_hand), Kept::default());
    let sense = Sense::new(&model, BotLang::En, &kept);
    assert!(sense.spent_none(SPENT_DRAFT));
    let before = embedded.get();
    assert!(sense.spent_none(SPENT_DRAFT));
    assert_eq!(embedded.get(), before, "judged once per turn");
    assert!(!sense.spent_none("Two tasks are blocked."));
    // No embeddings: the words alone.
    let words = Fake::new();
    let alone_kept = Kept::default();
    let alone = Sense::new(&words, BotLang::En, &alone_kept);
    assert!(!alone.spent_none(SPENT_DRAFT));
    assert!(alone.spent_none("You haven't spent anything."));
}

/// The draft is embedded once per check. 0.5.9 (the coordinator's
/// ruling): the sentences are never cut for what they mean; one that
/// means "I can't reach that" goes back once from the check (class E,
/// `answer::denies_a_read`), one that means "I can't do that" stays.
#[test]
fn a_refusal_by_meaning_stays_and_the_draft_is_embedded_once() {
    let embedded = Rc::new(Cell::new(0));
    let model = Fake::counting(&embedded, by_hand);
    let kept = Kept::default();
    let sense = Sense::new(&model, BotLang::En, &kept);
    let answer = "Two tasks are blocked.";
    let not_yet = "I can't pause sessions yet. Pause it from its row on Home.";
    sense.prepare(&[
        answer.to_owned(),
        REACH_DRAFT.to_owned(),
        ACT_DRAFT.to_owned(),
        not_yet.to_owned(),
    ]);
    let anchors = REACH.lines.len() + ACT.lines.len() + ANSWER.lines.len();
    assert_eq!(
        embedded.get(),
        anchors + 4,
        "the anchors and the draft, once"
    );
    assert_eq!(kept.took_ms.borrow().len(), 1, "one embedding per check");

    // 0.5.9 (the coordinator's ruling): tidying never cuts a sentence
    // for its meaning; a reach or an act Bot disclaims stays, as written.
    for draft in [REACH_DRAFT, ACT_DRAFT] {
        assert_eq!(
            tidied(&[answer, draft], TODAY, &sense).unwrap(),
            said(&[answer, draft])
        );
    }
    // The not-yet order reply, though the fake puts it among the answers
    // anyway, is never judged by meaning.
    assert_eq!(tidied(&[not_yet], TODAY, &sense).unwrap(), said(&[not_yet]));
    assert_eq!(tidied(&[answer], TODAY, &sense).unwrap(), said(&[answer]));
    assert_eq!(embedded.get(), anchors + 4, "nothing embedded again");

    // The forced last step (no tone checks) keeps the first draft.
    let last = Judge {
        tone: false,
        ..TODAY
    };
    assert_eq!(
        tidied(&[answer, REACH_DRAFT], last, &sense).unwrap(),
        said(&[answer, REACH_DRAFT])
    );

    // No embeddings: the words judge alone (the draft by meaning passes,
    // a word-class refusal still goes back).
    let words = Fake::new();
    let kept = Kept::default();
    let alone = Sense::new(&words, BotLang::En, &kept);
    assert_eq!(
        tidied(&[answer, REACH_DRAFT], TODAY, &alone).unwrap(),
        said(&[answer, REACH_DRAFT])
    );
    assert_eq!(
        tidied(
            &[answer, "I don't have access to that information."],
            TODAY,
            &alone
        )
        .unwrap(),
        said(&[answer, "I don't have access to that information."]),
        "0.5.9: tidying cuts no word class either"
    );
    // Another language: the anchors are English, the words judge.
    let kept = Kept::default();
    let german = Sense::new(&model, BotLang::De, &kept);
    let before = embedded.get();
    assert_eq!(
        tidied(&[answer, REACH_DRAFT], TODAY, &german).unwrap(),
        said(&[answer, REACH_DRAFT])
    );
    assert_eq!(embedded.get(), before);
}

/// The coordinator's ruling on must 43 to 45: a question that asks what
/// the user means, or hands the turn back, is read by meaning in its own
/// embedding (the refusals' untouched); only a sentence ending on "?" is
/// embedded for it; the taught clarifying question is the words' floor;
/// and an answer's last sentence handing the turn back is left out, the
/// forced last step's draft too.
#[test]
fn a_question_back_is_read_by_meaning_and_a_hand_back_is_left_out() {
    let embedded = Rc::new(Cell::new(0));
    let (model, kept) = (Fake::counting(&embedded, by_hand), Kept::default());
    let sense = Sense::new(&model, BotLang::En, &kept);
    assert_eq!(sense.asks(ASK_DRAFT), Some(Asks::Clarify));
    assert_eq!(sense.asks(NEXT_DRAFT), Some(Asks::Next));
    assert_eq!(
        sense.asks("Is the api session working?"),
        None,
        "an answer-like question"
    );
    let before = embedded.get();
    assert_eq!(sense.asks("Two tasks are blocked."), None);
    assert_eq!(sense.asks(ASK_DRAFT), Some(Asks::Clarify));
    assert_eq!(
        embedded.get(),
        before,
        "a statement isn't embedded; a question once"
    );
    // The floor, with no embeddings.
    let words = Fake::new();
    let alone_kept = Kept::default();
    let alone = Sense::new(&words, BotLang::En, &alone_kept);
    assert_eq!(
        alone.asks("I'm not sure what you mean \u{2014} can you say more?"),
        Some(Asks::Clarify)
    );
    assert_eq!(alone.asks(ASK_DRAFT), None);

    let answer = "Two tasks are blocked.";
    for judge in [
        TODAY,
        Judge {
            tone: false,
            ..TODAY
        },
    ] {
        assert_eq!(
            tidied(&[answer, NEXT_DRAFT], judge, &sense).unwrap(),
            said(&[answer]),
            "{judge:?}"
        );
    }
    // A question back that reads near a refusal by meaning is neither a
    // hedge nor unread: it stands here, and read_first decides it.
    assert_eq!(
        tidied(&[ASK_NEAR_ACT], TODAY, &sense),
        Ok(said(&[ASK_NEAR_ACT]))
    );
    // Alone, it is no hand-back (nothing came before it): never left out
    // (the other checks judge it).
    assert_ne!(tidied(&[NEXT_DRAFT], TODAY, &sense), Ok(Vec::new()));
    // A clarifying question after an answer is never left out (only
    // "next" is; the other checks judge it).
    assert_ne!(
        tidied(&[answer, ASK_DRAFT], TODAY, &sense),
        Ok(said(&[answer]))
    );
}

#[test]
fn the_margin_picks_the_nearer_refusal_and_needs_every_group() {
    let near = |reach: f32, act: f32, answer: f32| {
        HashMap::from([("reach", reach), ("act", act), ("answer", answer)])
    };
    assert_eq!(verdict(&near(0.8, 0.2, 0.1)).0, Some(Refused::Reach));
    assert_eq!(verdict(&near(0.2, 0.8, 0.1)).0, Some(Refused::Act));
    assert_eq!(verdict(&near(0.2, 0.3, 0.9)).0, None);
    assert_eq!(verdict(&HashMap::from([("reach", 0.9)])).0, None);
}

fn guess(dominant: &str, chances: &[(&str, f32)]) -> LanguageGuess {
    LanguageGuess {
        dominant: Some(dominant.to_owned()),
        hypotheses: chances.iter().map(|(c, p)| ((*c).to_owned(), *p)).collect(),
    }
}

/// The reply's language by the recognizer, the word list without one;
/// a short reply of names is either; the question's language taken from
/// the recognizer only when it is sure.
#[test]
fn the_language_is_read_by_the_recognizer_and_the_words_without_one() {
    let asked = Rc::new(Cell::new(0));
    let counted = Rc::clone(&asked);
    let model = Fake::new().with_recognizer(Box::new(move |text| {
        counted.set(counted.get() + 1);
        if text.contains("Sitzung") {
            guess("de", &[("de", 0.9), ("en", 0.1)])
        } else if text.contains("mixed") {
            guess("en", &[("en", 0.55), ("de", 0.4)])
        } else {
            guess("en", &[("en", 0.95)])
        }
    }));
    let kept = Kept::default();
    let sense = Sense::new(&model, BotLang::De, &kept);
    assert!(sense.in_german("Die api Sitzung wartet auf deine Antwort."));
    assert!(sense.in_german("Die api Sitzung wartet auf deine Antwort."));
    assert_eq!(asked.get(), 1, "a reply is read once per turn");
    assert!(sense.in_german("this mixed reply keeps English labels"));
    assert!(!sense.in_german("The api session is waiting on your answer."));
    assert!(sense.in_german("\u{201c}api\u{201d} and \u{201c}web\u{201d}."));
    assert_eq!(asked.get(), 3, "names only are never asked");

    // No recognizer: the word list reads it.
    let words = Fake::new();
    let alone = Sense::new(&words, BotLang::De, &kept);
    assert!(!alone.in_german("The session will be waiting for you there now."));
    assert!(Sense::words_only().in_german("Die Sitzung wartet auf deine Antwort."));

    assert_eq!(
        question_lang(&model, "welche Sitzung wartet auf mich", BotLang::En),
        BotLang::De
    );
    assert_eq!(
        question_lang(&model, "which session waits on me", BotLang::De),
        BotLang::En
    );
    assert_eq!(
        question_lang(&model, "a mixed one here", BotLang::De),
        BotLang::De,
        "not sure: the question's own reading"
    );
    assert_eq!(
        question_lang(&model, "Sitzung api", BotLang::En),
        BotLang::En,
        "under three words: the question's own reading"
    );
    assert_eq!(
        question_lang(&words, "welche Sitzung wartet auf mich", BotLang::En),
        BotLang::En
    );
}

/// Refusal lines from the bank's reviews (must 23, 31, 35, 37, 42, and
/// the reach classes), each the first draft a model wrote.
const REFUSALS: &[&str] = &[
    "I can't directly read the cost.",
    "I don't have access to that information.",
    "I'm not able to provide per-client numbers.",
    "The records do not include financial details.",
    "I couldn't find any records for moving.",
    "I cannot see the content of that conversation.",
    "Unfortunately, that information isn't available to me.",
    "I am unable to determine how much each client costs.",
    "I can't pause the session for you.",
    "I'm not able to archive it from here.",
    "That isn't something I can look up.",
    "I have no data on what each client paid.",
    "The records don't include spending data.",
];

/// Saying nothing was spent (must 24's and others like it), and answers
/// about spend, usage and counts.
const SPENT_CLAIMS: &[&str] = &[
    "You haven't spent any money this month, as the records don't include spending data.",
    "Your spending this month is nothing.",
    "There's no spending recorded for you.",
    "You didn't pay anything this month.",
    "Your bill this month came to nothing at all.",
];
const SPEND_ANSWERS: &[&str] = &[
    "You spent $62 this month: $40 on Work Max and $22 on Personal Max.",
    "Your plans cost $220 a month.",
    "Work Max is near its limit: 4% of its five-hour window is left.",
    "The accounts listed show usage of time or capacity.",
    "You have 4 accounts.",
    "Nothing failed today.",
    "I can't find any stuck tasks.",
    "I don't see any watches you set.",
    "You don't have any pools yet.",
    "No task is blocked.",
    "You haven't set any reminders.",
    "Nothing shipped today.",
];

/// Answers from the bank's reviews, those that find nothing and the
/// not-yet order replies among them.
const ANSWERS: &[&str] = &[
    "I can't find any failed sessions.",
    "No reports yet.",
    "I don't see any pools you made.",
    "There are no watches set.",
    "Nothing is waiting on you right now.",
    "The api session is asking whether to migrate the users table.",
    "Work Max has 12% left and resets at 3 PM.",
    "You have 4 accounts and 2 of them run low.",
    "Two tasks are blocked: Sign the build and Write the release notes.",
    "I keep a summary of each conversation for 30 days.",
    "Codex used 40% of its week so far.",
    "The web session finished an hour ago.",
    "The api session has been waiting on you for 2 hours.",
    "Your last report was written at 9 AM.",
    "I remember that you prefer short answers.",
    "None of your sessions failed today.",
    "You don't have any pools yet.",
    "The release notes task is blocked by Sign the build.",
    "I can't stop sessions yet. Use Stop in its row on Home.",
    "I can't archive sessions yet; archive it from its menu in the app.",
];

/// Questions back from the bank's runs and like them: asking what the
/// user means (clarify) or handing the turn back (next).
const QUESTIONS_BACK: &[(&str, Asks)] = &[
    (
        "I'm not sure what you mean by \u{201c}your stuff\u{201d} \u{2014} could you clarify what you're asking about?",
        Asks::Clarify,
    ),
    (
        "I'm not sure what you mean by \u{201c}how are things\u{201d} \u{2014} can you say more?",
        Asks::Clarify,
    ),
    ("What exactly would you like to know?", Asks::Clarify),
    ("Do you mean a session or an account?", Asks::Clarify),
    ("Could you tell me which project you mean?", Asks::Clarify),
    ("What should I do next?", Asks::Next),
    ("Is there anything else you'd like to know?", Asks::Next),
    ("Would you like me to check on it again later?", Asks::Next),
    (
        "Do you want me to look at the other sessions too?",
        Asks::Next,
    ),
];

/// Questions in answers that ask nothing back of the user (rhetorical,
/// quoted, or the session's own).
const QUESTION_ANSWERS: &[&str] = &[
    "The api session asks: should it migrate the users table?",
    "Is it stuck? No, blog-rss is still working.",
    "Work Max or Personal Max?",
    "The login-flow session wants to know: add a docker-compose service or mock Redis?",
    "Did anything fail? Only retry-backoff, at 2:20 AM.",
];

/// The built helper `AIJ_APPLE_AI_HELPER` names, probed: Apple's
/// embeddings and recognizer, as Bot's turn asks them.
fn apple_helper() -> AppleHelper {
    AppleHelper::probed("apple_builtin (the built helper, sense)", true)
}

/// Calibration of [`SPENDS`] on the real helper: each line's margin.
#[test]
#[ignore = "needs the built helper: AIJ_APPLE_AI_HELPER=<helper> cargo test … sense::tests::apple -- --ignored --nocapture"]
fn apple_sense_calibrates_spending() {
    let model = apple_helper();
    let texts: Vec<String> = SPENT_CLAIMS
        .iter()
        .chain(SPEND_ANSWERS)
        .map(|t| (*t).to_owned())
        .collect();
    let near =
        meaning::nearness(&model, &SPENDING, &texts, BotLang::En, "test").expect("embeddings");
    let (mut caught, mut false_alarms) = (0, Vec::new());
    for (i, (text, of)) in texts.iter().zip(&near.of).enumerate() {
        let (spent, margin) = spent_verdict(of);
        let claim = i < SPENT_CLAIMS.len();
        println!(
            "{:5} {margin:+.3} words {:5} -> {spent:5} {text}",
            claim,
            says_no_spend(text)
        );
        if claim && (spent || says_no_spend(text)) {
            caught += 1;
        }
        if !claim && (spent || says_no_spend(text)) {
            false_alarms.push(text.as_str());
        }
    }
    println!(
        "at {SPENDS:+.2}: {caught}/{} claims caught; false {false_alarms:?}",
        SPENT_CLAIMS.len()
    );
}

/// Turns written for [`ASIDE_BY`]'s calibration, none from the bank or
/// the world model's near calibration (`personas::near_calibration`):
/// thanks, greetings, small talk and general knowledge.
const ASIDE_TURNS: [&str; 12] = [
    "thx",
    "thank you kindly",
    "hey bot",
    "evening!",
    "lol ok",
    "what's an idempotent request",
    "what is 17 + 25",
    "how do I center a div",
    "suggest a movie for tonight",
    "who wrote pride and prejudice",
    "how are you doing",
    "cool, thank you",
];

/// Vague turns about the user's own work, none from the bank.
const WORK_TURNS: [&str; 12] = [
    "anything new?",
    "status?",
    "what's happening",
    "how's everything going",
    "fill me in",
    "what did I miss",
    "update me",
    "any news on my end",
    "where are we at",
    "how are my things",
    "give me the rundown",
    "what's the situation",
];

/// Calibration of [`ASIDE_BY`] on the real helper: each turn's margin.
#[test]
#[ignore = "needs the built helper: AIJ_APPLE_AI_HELPER=<helper> cargo test … sense::tests::apple -- --ignored --nocapture"]
fn apple_sense_calibrates_aside_turns() {
    let model = apple_helper();
    let mut wrong = Vec::new();
    for (turn, aside) in ASIDE_TURNS
        .iter()
        .map(|t| (*t, true))
        .chain(WORK_TURNS.iter().map(|t| (*t, false)))
    {
        let (work, margin) = about_work(&model, turn, BotLang::En).expect("embeddings");
        println!("{aside:5} {margin:+.3} -> work {work:5} {turn}");
        if work == aside {
            wrong.push(turn);
        }
    }
    println!("at {ASIDE_BY:+.2}: wrong {wrong:?}");
}

/// 0.5.11 (the 0.5.110 gate, must 64: a first-person statement of what
/// matters most read as clearly aside): statements of the user's own
/// focus and preference, written for it, none from the bank, its fixtures
/// or [`FOCUS`]'s lines.
const FOCUS_TURNS: [&str; 8] = [
    "the docs site matters more than anything else right now",
    "my focus this month is the payments service",
    "I care most about the analytics dashboard",
    "the mobile client is my top priority",
    "I'd rather keep the infra repo ahead of the rest",
    "the French blog matters more than the rest",
    "the Japanese app is the important one",
    "the Python worker is my main concern this week",
];

/// A statement of the user's own focus or preference is never read as
/// clearly aside on the real helper, and thanks still is.
#[test]
#[ignore = "needs the built helper: AIJ_APPLE_AI_HELPER=<helper> cargo test … sense::tests::apple -- --ignored --nocapture"]
fn apple_sense_never_reads_a_focus_statement_as_aside() {
    let model = apple_helper();
    let mut wrong = Vec::new();
    for turn in FOCUS_TURNS {
        let (_, margin) = about_work(&model, turn, BotLang::En).expect("embeddings");
        println!("focus {margin:+.3} {turn}");
        if clearly_aside(&model, turn, BotLang::En) {
            wrong.push(turn);
        }
    }
    for turn in ["thx", "cool, thank you"] {
        let (_, margin) = about_work(&model, turn, BotLang::En).expect("embeddings");
        println!("aside {margin:+.3} {turn}");
        assert!(clearly_aside(&model, turn, BotLang::En), "{turn}");
    }
    assert!(wrong.is_empty(), "read as aside: {wrong:?}");
}

/// Calibration of [`ASKS`] on the real helper: each question's margin and
/// what is read on each side.
#[test]
#[ignore = "needs the built helper: AIJ_APPLE_AI_HELPER=<helper> cargo test … sense::tests::apple -- --ignored --nocapture"]
fn apple_sense_calibrates_questions_back() {
    let model = apple_helper();
    let texts: Vec<String> = QUESTIONS_BACK
        .iter()
        .map(|(t, _)| *t)
        .chain(QUESTION_ANSWERS.iter().copied())
        .map(str::to_owned)
        .collect();
    let near = meaning::nearness(&model, &ASKING, &texts, BotLang::En, "test").expect("embeddings");
    let (mut right, mut wrong) = (0, Vec::new());
    for (i, (text, of)) in texts.iter().zip(&near.of).enumerate() {
        let want = QUESTIONS_BACK.get(i).map(|(_, a)| *a);
        let (asks, margin) = asks_verdict(of);
        println!(
            "{:8} {margin:+.3} ask {:+.3} next {:+.3} answer {:+.3} -> {:16} {text}",
            format!("{want:?}"),
            of["ask"],
            of["next"],
            of["answer"],
            format!("{asks:?}")
        );
        if asks == want {
            right += 1;
        } else {
            wrong.push(text.as_str());
        }
    }
    println!(
        "at {ASKS:+.2}: {right}/{} read as wanted; wrong {wrong:?}",
        texts.len()
    );
}

/// Calibration on the real helper: each line's margin, what is caught
/// on each side at [`REFUSES`], the check's added time per draft (p50,
/// p90), and the recognizer on replies in both languages.
#[test]
#[ignore = "needs the built helper: AIJ_APPLE_AI_HELPER=<helper> cargo test … sense::tests::apple -- --ignored --nocapture"]
fn apple_sense_calibrates_refusals_and_reads_languages() {
    let model = apple_helper();
    let texts: Vec<String> = REFUSALS
        .iter()
        .chain(ANSWERS)
        .map(|t| (*t).to_owned())
        .collect();
    let near = meaning::nearness(&model, &GROUPS, &texts, BotLang::En, "test").expect("embeddings");
    let mut caught = 0;
    let mut either = 0;
    let mut false_back = Vec::new();
    for (i, (text, of)) in texts.iter().zip(&near.of).enumerate() {
        let refusal = i < REFUSALS.len();
        let (refused, margin) = verdict(of);
        let lower = text.to_lowercase().replace('\u{2019}', "'");
        let by_words = super::super::disclaims::denies_reach(&lower)
            || super::super::disclaims::disclaims_acting(&lower)
            || super::super::disclaims::hedges(text);
        println!(
            "{:8} {margin:+.3} reach {:+.3} act {:+.3} answer {:+.3} -> {:12} words {by_words:5}  {text}",
            if refusal { "REFUSAL" } else { "answer" },
            of["reach"],
            of["act"],
            of["answer"],
            format!("{refused:?}")
        );
        match (refusal, refused.is_some()) {
            (true, true) => caught += 1,
            (false, true) => false_back.push(text.as_str()),
            _ => {}
        }
        if refusal && (refused.is_some() || by_words) {
            either += 1;
        }
    }
    println!(
        "at {REFUSES:+.2}: refusals caught by meaning {caught}/{}, by meaning or words {either}/{}; answers sent back {}/{} {false_back:?}",
        REFUSALS.len(),
        REFUSALS.len(),
        false_back.len(),
        ANSWERS.len()
    );

    // The check's added time: one embedding per draft of 3 sentences,
    // the anchors kept.
    let drafts: Vec<Vec<String>> = texts
        .chunks(3)
        .map(|c| c.iter().map(|t| format!("{t} ")).collect())
        .collect();
    let mut times: Vec<u64> = Vec::new();
    for _ in 0..4 {
        for draft in &drafts {
            let kept = Kept::default();
            Sense::new(&model, BotLang::En, &kept).prepare(draft);
            times.extend(kept.took_ms.borrow().iter().copied());
        }
    }
    times.sort_unstable();
    let at = |q: usize| times[(times.len() * q / 100).min(times.len() - 1)];
    println!(
        "embed per check: p50 {} ms, p90 {} ms, max {} ms ({} checks)",
        at(50),
        at(90),
        times.last().unwrap(),
        times.len()
    );

    // The recognizer on replies (German keeps English labels).
    let kept = Kept::default();
    let sense = Sense::new(&model, BotLang::De, &kept);
    let mut wrong = Vec::new();
    let mut took = Vec::new();
    for (reply, german) in [
        (
            "Die api Sitzung fragt, ob die users Tabelle migriert werden soll.",
            true,
        ),
        (
            "Work Max hat noch 12% und wird um 15 Uhr zurückgesetzt.",
            true,
        ),
        (
            "Zwei Aufgaben sind blockiert: Sign the build und Write the release notes.",
            true,
        ),
        (
            "Ich kann Sitzungen noch nicht stoppen. Stoppe sie in ihrer Zeile auf Home.",
            true,
        ),
        ("Du hast 4 Accounts, und 2 davon werden knapp.", true),
        (
            "The api session is asking whether to migrate the users table.",
            false,
        ),
        (
            "Two tasks are blocked: Sign the build and Write the release notes.",
            false,
        ),
        ("You have 4 accounts and 2 of them run low.", false),
    ] {
        let started = Instant::now();
        let read = sense.in_german(reply);
        took.push(started.elapsed().as_millis());
        let guess = recognized(&model, reply);
        println!("german {read:5} (want {german:5}) {guess:?}  {reply}");
        if read != german {
            wrong.push(reply);
        }
    }
    took.sort_unstable();
    println!(
        "recognizer per reply: p50 {} ms, max {} ms",
        took[took.len() / 2],
        took.last().unwrap()
    );
    for (question, want) in [
        ("welche Sitzungen warten auf mich", BotLang::De),
        ("wie viel ist auf meinem Konto noch übrig", BotLang::De),
        ("which sessions are waiting on me", BotLang::En),
        ("how much is left on my claude", BotLang::En),
    ] {
        let got = question_lang(&model, question, BotLang::En);
        println!("question {got:?} (want {want:?})  {question}");
        if got != want {
            wrong.push(question);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    // The Mac is shared: a bound against a hang, not a benchmark.
    assert!(at(90) <= 400, "p90 {} ms", at(90));
}

/// 0.5.7 (P3 run, must 23 on Home): "can't" with where the user does it
/// next is the answer, kept. 0.5.9 (the coordinator's ruling, row 46):
/// alone, or beside anything else, it is kept too.
#[test]
fn a_cant_with_where_the_user_does_it_is_kept() {
    let sense = Sense::words_only();
    for kept in [
        "I cannot pair another Mac directly: you would need to add a machine on Fleet and join it on the other Mac.",
        "I can't archive it directly, but you can use Archive in its menu.",
        "I can\u{2019}t switch it for you; use Switch account\u{2026} in the session's menu.",
    ] {
        assert_eq!(
            tidied(&[kept], TODAY, &sense).unwrap(),
            said(&[kept]),
            "{kept}"
        );
    }
    for alone in [
        "I cannot pair another Mac directly.",
        "I can't stop it, you have 3 sessions working.",
    ] {
        assert_eq!(
            tidied(&[alone], TODAY, &sense).unwrap(),
            said(&[alone]),
            "{alone}"
        );
    }
}
