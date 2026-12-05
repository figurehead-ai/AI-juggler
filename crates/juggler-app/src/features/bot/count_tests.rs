//! 0.5.5 J16 and J21: counts are code's, over every record, for every
//! kind; the model only says them, and a reply is shown only when its
//! number is the one code counted. Generic names only.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use super::*;
use crate::features::bot::check::{Absent, Verified, says_none_in, says_only_verified};
use crate::features::bot::question::read;
use crate::features::bot::world::tests_support::row;
use crate::features::bot::world::{Listed, Named};

/// A list read of `of`: `total` in all, `names` named, none stuck, left
/// behind or not stopped.
fn listed(of: Of, total: u32, names: Vec<String>) -> Listed {
    Listed {
        of,
        stuck: 0,
        left_behind: 0,
        didnt_stop: 0,
        newest: None,
        rows: Vec::new(),
        total,
        names,
    }
}

fn ask(question: &str) -> Ask {
    let asked = ask_of(question, &read(question));
    assert!(asked.is_some(), "not a count: {question}");
    asked.unwrap()
}

fn counted(question: &str, world: &World) -> Count {
    let made = count(&ask(question), world, None);
    assert!(made.is_some(), "not counted: {question}");
    made.unwrap()
}

/// Twelve Accounts, more than an answer shows (8) or names (5).
fn accounts(n: usize) -> Vec<BotRowInfo> {
    (1..=n)
        .map(|i| row(BotRowKind::Account, &format!("acct-{i:02}"), None))
        .collect()
}

fn world() -> World {
    World {
        sessions: vec![
            row(BotRowKind::Session, "web", Some(BotState::Working)),
            row(BotRowKind::Session, "api", Some(BotState::AsksYou)),
            row(BotRowKind::Session, "docs", Some(BotState::Idle)),
            row(BotRowKind::Session, "old", Some(BotState::Ended)),
            row(BotRowKind::Session, "fix", Some(BotState::Finished)),
        ],
        tasks: vec![
            row(BotRowKind::Task, "Add retries", Some(BotState::Blocked)),
            row(BotRowKind::Task, "Ship docs", Some(BotState::Blocked)),
            row(BotRowKind::Task, "Review totals", Some(BotState::InReview)),
            row(BotRowKind::Task, "Clean up", Some(BotState::Done)),
        ],
        accounts: accounts(3),
        projects: vec![
            Named {
                id: "p-shop".into(),
                name: "shop".into(),
            },
            Named {
                id: "p-docs".into(),
                name: "docs-site".into(),
            },
        ],
        pools: vec![
            row(BotRowKind::Pool, "Release", None),
            row(BotRowKind::Pool, "Team", None),
        ],
        ..World::default()
    }
}

/// A reply saying `count`'s own sentence, citing what it names.
fn says(count: &Count) -> Vec<BotWrittenPart> {
    vec![BotWrittenPart {
        text: count.sentence.clone(),
        cites: count.cites.clone(),
    }]
}

/// The maintainer's questions (and one per kind J21 names) are read as
/// counts of the kind they name; a how-many of something no record is,
/// or a question that isn't a count, is not.
#[test]
fn each_kind_s_how_many_is_read_as_its_count() {
    for (question, of, said) in [
        (
            "How many accounts are there in total?",
            Of::Accounts,
            Said::Any,
        ),
        ("how many sessions are open", Of::Sessions, Said::Open),
        ("how many apps do I have", Of::Apps, Said::Any),
        ("how many tasks are blocked", Of::Tasks, Said::Blocked),
        (
            "how many sessions are waiting on me",
            Of::Sessions,
            Said::WaitingOnYou,
        ),
        ("How many pools are there?", Of::Pools, Said::Any),
        ("how many projects do I have", Of::Projects, Said::Any),
        ("how many watches do I have", Of::Watches, Said::Any),
        ("how many reminders do I have", Of::Reminders, Said::Any),
        ("how many moves have I made", Of::Moves, Said::Any),
        (
            "how many processes are running",
            Of::Processes,
            Said::Working,
        ),
        ("how many Macs are paired", Of::Macs, Said::Any),
        (
            "how many things are waiting on me",
            Of::Records,
            Said::WaitingOnYou,
        ),
        ("Wie viele Konten habe ich?", Of::Accounts, Said::Any),
    ] {
        let asked = ask(question);
        assert_eq!((asked.of, asked.said), (of, said), "{question}");
        assert!(asked.subject.is_empty(), "{question}: {:?}", asked.subject);
    }
    for not_a_count in [
        "how many tokens did I use this week",
        "what is 3+5",
        "which accounts are out of usage",
        "how many apps and pools do I have",
    ] {
        let r = read(not_a_count);
        assert!(ask_of(not_a_count, &r).is_none(), "{not_a_count}");
    }
}

/// J16: the maintainer's question over more Accounts than an answer
/// shows: the total is every Account, the sentence names five and "7
/// more", the rows are the first eight, and the sentence cites the five
/// it names.
#[test]
fn a_total_over_more_than_shown_names_the_first_and_counts_the_rest() {
    let world = World {
        accounts: accounts(12),
        ..World::default()
    };
    let c = counted("How many accounts are there in total?", &world);
    assert_eq!(c.total, 12);
    assert_eq!(c.rows.len(), SHOWN);
    assert_eq!(c.cites, [1, 2, 3, 4, 5]);
    assert_eq!(
        c.sentence,
        "You have 12 accounts: \u{201c}acct-01\u{201d}, \u{201c}acct-02\u{201d}, \u{201c}acct-03\u{201d}, \u{201c}acct-04\u{201d}, \u{201c}acct-05\u{201d} and 7 more."
    );
    // The old rule refused it: a count only of the rows cited, all of
    // them. The count's own check shows it.
    assert!(
        crate::features::bot::check::check(
            &says(&c),
            &c.rows,
            "How many accounts are there in total?",
            &[]
        )
        .is_err()
    );
    assert!(check(&says(&c), &c, "How many accounts are there in total?", &[]).is_ok());
    // "Looked at" says what was counted, never an age.
    let found = c.found();
    assert_eq!(found.total, 12);
    assert_eq!(found.looked.reach, "counted");
    assert_eq!(found.looked.counted.as_deref(), Some("accounts"));
}

/// Each count kind over the records: sessions open (working, idle,
/// asking), waiting on the user (Home's rule), tasks blocked, what waits
/// on the user across sessions and tasks, Apps, projects and pools.
#[test]
fn each_count_kind_is_counted_by_code() {
    let mut world = world();
    let c = counted("how many sessions are open", &world);
    assert_eq!(c.total, 3, "{c:?}");
    assert!(
        c.sentence.starts_with("You have 3 sessions open: "),
        "{}",
        c.sentence
    );
    let c = counted("how many sessions are waiting on me", &world);
    assert_eq!(c.total, 1);
    assert_eq!(
        c.sentence,
        "You have 1 session waiting on you: \u{201c}api\u{201d}."
    );
    let c = counted("how many sessions do I have", &world);
    assert_eq!(c.total, 5, "every session, not only the open ones");
    let c = counted("how many tasks are blocked", &world);
    assert_eq!(c.total, 2);
    assert!(
        c.sentence.starts_with("You have 2 tasks blocked: "),
        "{}",
        c.sentence
    );
    let c = counted("how many things are waiting on me", &world);
    assert_eq!(c.total, 2, "{c:?}");
    assert_eq!(c.by_kind, [(BotRowKind::Session, 1), (BotRowKind::Task, 1)]);
    assert!(
        c.sentence
            .starts_with("You have 1 session and 1 task waiting on you: "),
        "{}",
        c.sentence
    );
    let c = counted("How many pools are there?", &world);
    assert_eq!(c.total, 2);
    assert_eq!(c.rows.len(), 2, "a pool is a row its link opens");
    assert_eq!(
        c.sentence,
        "You have 2 pools: \u{201c}Release\u{201d} and \u{201c}Team\u{201d}."
    );
    let c = counted("how many projects do I have", &world);
    assert_eq!(c.total, 2);
    // 0.5.5 J22: a project is a row an answer cites and links (its page).
    assert_eq!(c.cites, [1, 2]);
    assert!(
        c.rows
            .iter()
            .all(|r| r.kind == crate::features::bot::dto::BotRowKind::Project)
    );
    assert_eq!(
        c.sentence,
        "You have 2 projects: \u{201c}docs-site\u{201d} and \u{201c}shop\u{201d}."
    );
    // What isn't a record is read only when asked for, from its page's
    // own source: not read, not counted.
    assert!(count(&ask("how many apps do I have"), &world, None).is_none());
    world.listed = Some(listed(
        Of::Apps,
        3,
        vec![
            "Claude Code · work".into(),
            "Codex · team-a".into(),
            "Grok".into(),
        ],
    ));
    let c = counted("how many apps do I have", &world);
    assert_eq!(c.total, 3);
    assert!(
        c.sentence.starts_with("You have 3 Apps: "),
        "{}",
        c.sentence
    );
    world.listed = Some(listed(Of::Watches, 4, Vec::new()));
    assert_eq!(
        counted("how many watches do I have", &world).sentence,
        "You have 4 watches."
    );
    // None: said with "no", and a reply saying so passes.
    let c = counted(
        "how many reminders do I have",
        &World {
            listed: Some(listed(Of::Reminders, 0, Vec::new())),
            ..World::default()
        },
    );
    assert_eq!(c.sentence, "You have no reminders.");
    assert!(check(&says(&c), &c, "how many reminders do I have", &[]).is_ok());
}

/// The check: the number is code's, the names are the counted things',
/// the words the sentence's, the question's or plain grammar; anything
/// else is refused, and so is a reply that never says the total.
#[test]
fn a_reply_is_shown_only_with_code_s_number() {
    let world = World {
        accounts: accounts(12),
        ..World::default()
    };
    let q = "How many accounts are there in total?";
    let c = counted(q, &world);
    let part = |text: &str, cites: &[u32]| {
        vec![BotWrittenPart {
            text: text.to_owned(),
            cites: cites.to_vec(),
        }]
    };
    // As said, in other plain words, or with a number word.
    for ok in [
        "There are 12 accounts in total.",
        "You have twelve accounts.",
        "You have 12 accounts in total: \u{201c}acct-01\u{201d}, \u{201c}acct-02\u{201d} and 10 more. (1)",
    ] {
        assert!(check(&part(ok, &[1]), &c, q, &[]).is_ok(), "{ok}");
    }
    for (refused, why) in [
        ("You have 8 accounts.", "a number the model added up"),
        ("You have 5 accounts.", "the names said, not the total"),
        ("You have accounts.", "no number at all"),
        ("You have 12 sessions.", "another kind"),
        (
            "You have 12 accounts, all out of usage.",
            "a claim code didn't make",
        ),
        (
            "You have 12 accounts: \u{201c}acct-99\u{201d}.",
            "a name not counted",
        ),
        (
            "You have 12 accounts and 7 more.",
            "more, with nothing named",
        ),
    ] {
        assert!(
            check(&part(refused, &[]), &c, q, &[]).is_err(),
            "{why}: {refused}"
        );
    }
    assert!(
        check(&part("You have 12 accounts.", &[9]), &c, q, &[]).is_err(),
        "a cite to a row not given"
    );
}

/// The real path: a model that says code's sentence is shown, answered
/// and cited; one that adds its own number is refused (asked twice).
#[test]
fn a_count_is_answered_through_the_model_with_code_s_number() {
    use crate::features::bot::commands::bot_ask_with;
    use crate::features::bot::dto::{BotAskInput, BotOutcome};
    use crate::features::bot::fake::Fake;
    let (dir, state) = crate::features::bot::tests::state();
    {
        let storage = state.storage.lock().unwrap();
        for i in 1..=10 {
            let id = format!("acct-{i:02}");
            storage
                .accounts()
                .insert(&crate::test_support::account(
                    &id,
                    "claude-code",
                    &id,
                    dir.path().join(&id),
                ))
                .unwrap();
        }
    }
    let input = |question: &str| BotAskInput {
        question: question.to_owned(),
        scope: None,
        again: None,
        refs: Vec::new(),
    };
    // Says the sentence it was given, citing the first five rows.
    let echo = Fake::with(Box::new(|request| {
        let prompt = &request.prompt;
        let start = prompt.find("over every record: \u{201c}").unwrap()
            + "over every record: \u{201c}".len();
        let end = prompt.find("\u{201d} Say exactly").unwrap();
        Ok(serde_json::json!({"sentences": [{"text": &prompt[start..end], "records": [1, 2, 3, 4, 5]}]}).to_string())
    }));
    let turn = bot_ask_with(
        &state,
        &input("How many accounts are there in total?"),
        &echo,
    )
    .unwrap();
    assert_eq!(turn.outcome, BotOutcome::Answered, "{turn:?}");
    let words = turn.written.as_ref().unwrap().parts[0].text.clone();
    assert!(words.starts_with("You have 10 accounts: "), "{words}");
    assert!(words.ends_with(" and 5 more."), "{words}");
    assert_eq!(turn.rows.len(), SHOWN);
    assert_eq!(turn.looked.reach, "counted");
    assert_eq!(turn.looked.counted.as_deref(), Some("accounts"));
    // A model that counts for itself is never shown: code's sentence is
    // (J22's second read), with no retry.
    let adds = Fake::with(Box::new(|_| {
        Ok(r#"{"sentences":[{"text":"You have 8 accounts.","records":[]}]}"#.to_owned())
    }));
    let turn = bot_ask_with(
        &state,
        &input("How many accounts are there in total?"),
        &adds,
    )
    .unwrap();
    assert_eq!(turn.outcome, BotOutcome::Answered, "{turn:?}");
    let shown = turn.written.as_ref().unwrap().parts[0].text.clone();
    assert!(shown.starts_with("You have 10 accounts: "), "{shown}");
    assert!(!shown.contains(" 8 "), "{shown}");
    assert_eq!(adds.calls.get(), 1, "the reply, never retried");
}

/// J21: "How many pools are there?" was answered "You have no tasks.": a
/// sentence about a kind the question didn't ask about is never what code
/// verified, the absence path included; and an absence is said only when
/// the store holds none (no false "no tasks" while there are tasks).
#[test]
fn an_absence_of_another_kind_is_refused() {
    let none_stored = Verified {
        no_tasks: true,
        no_sessions: true,
        ..Verified::default()
    };
    assert!(!says_only_verified(
        "You have no tasks.",
        "How many pools are there?",
        &none_stored
    ));
    assert!(says_only_verified(
        "You have no tasks.",
        "what are my tasks",
        &none_stored
    ));
    // Tasks there: "no tasks" is never verified.
    let tasks_there = Verified {
        no_tasks: false,
        ..none_stored
    };
    assert!(!says_only_verified(
        "You have no tasks.",
        "what are my tasks",
        &tasks_there
    ));
    let absent = Absent {
        states: vec![BotState::Blocked],
        nothing_needs: false,
    };
    let pools_words = crate::features::bot::check::words("How many pools are there?");
    assert!(!says_none_in("No task is blocked.", &absent, &pools_words));
}

/// J22 §5's model-free check, in CI: every counting question of the
/// real-model gate resolves, by code alone, to the kind it asks about
/// (the maintainer's verbatim ones included).
#[test]
fn every_gate_question_resolves_to_its_kind() {
    for (question, of) in crate::features::bot::real_model_tests::COUNT_QUESTIONS {
        assert_eq!(ask(question).of, of, "{question}");
    }
}

/// The gate's run (2026-12-03): "how many watches do I have" and "how
/// many reminders do I have" drafted a watch, and the capability matrix's
/// run "How do I add a watch?". A count question is counted and a how-to
/// answered, never drafted.
#[test]
fn a_count_question_never_drafts_a_watch() {
    use crate::features::bot::commands::bot_ask_with;
    use crate::features::bot::dto::{BotAskInput, BotOutcome};
    use crate::features::bot::fake::Fake;
    let (_dir, state) = crate::features::bot::tests::state();
    // 0.5.5 J22's matrix run: a how-to question asks the guide.
    for question in [
        "how many watches do I have",
        "how many reminders do I have",
        "How do I add a watch?",
    ] {
        let turn = bot_ask_with(
            &state,
            &BotAskInput {
                question: question.to_owned(),
                scope: None,
                again: None,
                refs: Vec::new(),
            },
            &Fake::new(),
        )
        .unwrap();
        assert_ne!(turn.outcome, BotOutcome::WatchDraft, "{question}");
    }
}

/// The gate (2026-12-03): "which account has the most room" was shown
/// ending in the model's own citation mark ("… 9:19 AM. (1)"); the chips
/// carry the citations, so no mark is ever in the words shown.
#[test]
fn a_citation_mark_is_never_in_the_words_shown() {
    use crate::features::bot::commands::bot_ask_with;
    use crate::features::bot::dto::{BotAskInput, BotOutcome};
    use crate::features::bot::fake::Fake;
    let (dir, state) = crate::features::bot::tests::state();
    crate::features::bot::usage::tests::seed_usage(&state, dir.path());
    for mark in ["(1)", "[1]", "(record 1)"] {
        let fake = Fake::with(Box::new(move |request| {
            let name = crate::features::bot::fake::first_record(request).unwrap_or_default();
            Ok(serde_json::json!({"sentences": [{
                "text": format!("\u{201c}{name}\u{201d} has the most room: 12% of its weekly window is used. {mark}"),
                "records": [1],
            }]})
            .to_string())
        }));
        let turn = bot_ask_with(
            &state,
            &BotAskInput {
                question: "which account has the most room".to_owned(),
                scope: None,
                again: None,
                refs: Vec::new(),
            },
            &fake,
        )
        .unwrap();
        let words: String = turn
            .written
            .as_ref()
            .map(|w| w.parts.iter().map(|p| p.text.clone()).collect())
            .unwrap_or_default();
        assert_eq!(turn.outcome, BotOutcome::Answered, "{mark}: {turn:?}");
        assert!(
            !words.contains('(') && !words.contains('['),
            "{mark}: {words}"
        );
    }
}

/// The gate (2026-12-03): "how many processes are running" was answered
/// "You have no processes working." Each kind's sentence says the
/// registry's own noun, and a kind at work the registry's own verb.
#[test]
fn each_kind_s_sentence_uses_its_registry_words() {
    use crate::features::bot::dto::BotLang;
    let ask = |of: Of, said: Said| Ask {
        of,
        said,
        when: When::Any,
        subject: Vec::new(),
        lang: BotLang::En,
    };
    for spec in crate::features::ai::kinds::KINDS {
        let of = Of::of_kind(spec.kind);
        let mut counted_in = world();
        if of.kinds_read().is_none() && !matches!(of, Of::Projects | Of::Pools) {
            counted_in.listed = Some(listed(of, 2, Vec::new()));
        }
        let made = count(&ask(of, Said::Any), &counted_in, None);
        assert!(made.is_some(), "{:?}", spec.kind);
        let c = made.unwrap();
        assert!(
            c.sentence.contains(spec.noun(c.total, BotLang::En)),
            "{:?}: {}",
            spec.kind,
            c.sentence
        );
    }
    let none_running = World {
        listed: Some(listed(Of::Processes, 0, Vec::new())),
        ..World::default()
    };
    let c = count(&ask(Of::Processes, Said::Working), &none_running, None).unwrap();
    assert_eq!(c.sentence, "You have no processes running.");
    // "Is any process stuck?": the Processes page's words, with the count.
    let c = count(&ask(Of::Processes, Said::Stuck), &none_running, None).unwrap();
    assert_eq!(
        c.sentence,
        "No process is running, so none needs cleaning up."
    );
    let mut some_left = none_running.clone();
    some_left.listed = Some(Listed {
        stuck: 2,
        left_behind: 1,
        didnt_stop: 1,
        ..listed(
            Of::Processes,
            12,
            vec![
                "node · left behind".to_owned(),
                "vite · didn't stop".to_owned(),
                "zsh · running".to_owned(),
            ],
        )
    });
    let c = count(&ask(Of::Processes, Said::Stuck), &some_left, None).unwrap();
    assert_eq!(
        c.sentence,
        "AI Juggler doesn't mark processes stuck. 2 of your 12 processes need cleaning up: \
         1 left behind and 1 that didn't stop. They are “node · left behind” and \
         “vite · didn't stop”. The Processes page offers to clean them up."
    );
    let c = counted("how many sessions are working", &world());
    assert!(c.sentence.contains(" working"), "{}", c.sentence);
}

/// The capability matrix, tightened (2026-12-03), and J22's follow-up: a
/// state asked of a kind that holds none says only that ("AI Juggler
/// doesn't record whether your 2 projects are stuck."), never "None of
/// your 2 … is stuck", and its own sentence passes the count's check.
#[test]
fn a_state_a_kind_doesnt_hold_is_answered_as_none() {
    let world = world();
    let stuck = counted("how many projects are stuck", &world);
    assert_eq!(
        stuck.sentence,
        "AI Juggler doesn't record whether your 2 projects are stuck."
    );
    assert!(check(&says(&stuck), &stuck, "how many projects are stuck", &[]).is_ok());
    let accounts = counted("how many accounts are stuck", &world);
    assert!(
        accounts
            .sentence
            .starts_with("AI Juggler doesn't record whether your 3 accounts are stuck"),
        "the accounts' stuck answer says AI Juggler doesn't record it"
    );
}

/// The coordinator's read of the J22 gate: "There are no sign-ins." for
/// code's "You have no Apps to sign in." passes the word check but means
/// something else; it is told apart, and code's sentence kept.
#[test]
fn a_rewording_that_changes_the_kind_is_told_apart() {
    let mut world = world();
    world.listed = Some(listed(Of::Signins, 0, Vec::new()));
    let count = counted("How many sign-ins are there?", &world);
    assert!(
        count.sentence.contains("Apps to sign in"),
        "{}",
        count.sentence
    );
    let part = |text: &str| BotWrittenPart {
        text: text.to_owned(),
        cites: Vec::new(),
    };
    assert!(!keeps_meaning(&[part("There are no sign-ins.")], &count));
    assert!(keeps_meaning(
        &[part("You have no Apps to sign in.")],
        &count
    ));
    assert!(keeps_meaning(
        &[part("There are no apps to sign in.")],
        &count
    )); // A state the kind doesn't record, said as a fact without code's
    // "doesn't record", changes what code's sentence means.
    world.listed = Some(listed(Of::Signins, 1, vec!["team-a".to_owned()]));
    let stuck = counted("How many sign-ins are stuck?", &world);
    assert!(
        stuck.sentence.contains("doesn't record"),
        "{}",
        stuck.sentence
    );
    assert!(!keeps_meaning(
        &[part("None of your 1 app to sign in is stuck.")],
        &stuck
    ));
    assert!(keeps_meaning(&[part(&stuck.sentence)], &stuck));
    // What a sign-in does hold is said: it waits on its sign-in.
    assert!(
        stuck.sentence.ends_with("“team-a” needs a sign-in."),
        "{}",
        stuck.sentence
    );
    assert!(!stuck.sentence.contains("None of"), "{}", stuck.sentence);
}

/// 0.5.6 (finding 4a): the empty pools AI Juggler keeps per project are
/// counted and said apart, never as the user's ("82 pools: aij-lab-0.2 ·
/// all sessions, …" where the Pools screen showed none).
#[test]
fn empty_project_pools_are_said_apart_from_the_users() {
    let empty = |name: &str| BotRowInfo {
        made_by_app: true,
        unlisted: Some(crate::features::bot::world::EMPTY_PROJECT_POOL.to_owned()),
        ..row(BotRowKind::Pool, name, None)
    };
    let mut world = World {
        pools: vec![empty("lab · all sessions"), empty("web · all sessions")],
        ..World::default()
    };
    let c = counted("How many pools are there?", &world);
    assert_eq!((c.total, c.unlisted), (2, 2));
    assert!(c.cites.is_empty(), "no empty pool is named as the user's");
    assert_eq!(
        c.sentence,
        "You haven't made any pools. AI Juggler keeps 2 empty project pools (one per project); they show on Pools once a session joins."
    );
    world.pools.push(row(BotRowKind::Pool, "Release", None));
    let c = counted("How many pools are there?", &world);
    assert_eq!(c.rows[0].title, "Release", "the listed pools come first");
    assert_eq!(c.cites, [1]);
    assert_eq!(
        c.sentence,
        "You have 1 pool: \u{201c}Release\u{201d}. AI Juggler also keeps 2 empty project pools (one per project); they show on Pools once a session joins."
    );
}
