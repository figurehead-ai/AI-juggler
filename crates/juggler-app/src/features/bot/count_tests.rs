//! 0.5.5 J16 and J21: counts are code's, over every record, for every
//! kind; the model only says them, and a reply is shown only when its
//! number is the one code counted. Generic names only.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use super::*;
use crate::features::bot::commands::bot_ask_with;
use crate::features::bot::dto::{BotAskInput, BotOutcome};
use crate::features::bot::fake::{Fake, ScriptStep};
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

/// The `records` tool's count of `of` in state `said`, in English.
fn asked(of: Of, said: Said) -> Ask {
    Ask {
        of,
        said,
        when: crate::features::bot::question::When::Any,
        subject: Vec::new(),
        lang: BotLang::En,
    }
}

fn counted(of: Of, said: Said, world: &World) -> Count {
    let made = count(&asked(of, said), world, None);
    assert!(made.is_some(), "not counted: {of:?} {said:?}");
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
    let c = counted(Of::Accounts, Said::Any, &world);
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
    let c = counted(Of::Sessions, Said::Open, &world);
    assert_eq!(c.total, 3, "{c:?}");
    assert!(
        c.sentence.starts_with("You have 3 sessions open: "),
        "{}",
        c.sentence
    );
    let c = counted(Of::Sessions, Said::WaitingOnYou, &world);
    assert_eq!(c.total, 1);
    assert_eq!(
        c.sentence,
        "You have 1 session waiting on you: \u{201c}api\u{201d}."
    );
    let c = counted(Of::Sessions, Said::Any, &world);
    assert_eq!(c.total, 5, "every session, not only the open ones");
    let c = counted(Of::Tasks, Said::Blocked, &world);
    assert_eq!(c.total, 2);
    assert!(
        c.sentence.starts_with("You have 2 tasks blocked: "),
        "{}",
        c.sentence
    );
    let c = counted(Of::Records, Said::WaitingOnYou, &world);
    assert_eq!(c.total, 2, "{c:?}");
    assert_eq!(c.by_kind, [(BotRowKind::Session, 1), (BotRowKind::Task, 1)]);
    assert!(
        c.sentence
            .starts_with("You have 1 session and 1 task waiting on you: "),
        "{}",
        c.sentence
    );
    let c = counted(Of::Pools, Said::Any, &world);
    assert_eq!(c.total, 2);
    assert_eq!(c.rows.len(), 2, "a pool is a row its link opens");
    assert_eq!(
        c.sentence,
        "You have 2 pools: \u{201c}Release\u{201d} and \u{201c}Team\u{201d}."
    );
    let c = counted(Of::Projects, Said::Any, &world);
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
    assert!(count(&asked(Of::Apps, Said::Any), &world, None).is_none());
    world.listed = Some(listed(
        Of::Apps,
        3,
        vec![
            "Claude Code · work".into(),
            "Codex · team-a".into(),
            "Grok".into(),
        ],
    ));
    let c = counted(Of::Apps, Said::Any, &world);
    assert_eq!(c.total, 3);
    assert!(
        c.sentence.starts_with("You have 3 Apps: "),
        "{}",
        c.sentence
    );
    world.listed = Some(listed(Of::Watches, 4, Vec::new()));
    assert_eq!(
        counted(Of::Watches, Said::Any, &world).sentence,
        "You have 4 watches."
    );
    // None: said with "no", and a reply saying so passes.
    let c = counted(
        Of::Reminders,
        Said::Any,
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
    let c = counted(Of::Accounts, Said::Any, &world);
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

/// The loop: a model that says code's number is shown, answered and
/// cited; one that adds its own number is refused.
#[test]
fn a_count_is_answered_through_the_model_with_code_s_number() {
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
        here: None,
        setup: None,
    };
    // The loop's `records` count, then the model's answer.
    let counts = |said: &str| {
        Fake::steps(vec![
            ScriptStep::call(
                "records",
                serde_json::json!({"action": "count", "kind": "accounts"}),
            ),
            ScriptStep::answer(&[(said, &["r1"])], true),
        ])
    };
    let right = counts("You have 10 accounts.");
    let turn = bot_ask_with(
        &state,
        &input("How many accounts are there in total?"),
        &right,
    )
    .unwrap();
    assert_eq!(turn.outcome, BotOutcome::Answered, "{turn:?}");
    let words = turn.written.as_ref().unwrap().parts[0].text.clone();
    assert_eq!(words, "You have 10 accounts.");
    assert_eq!(turn.looked.reach, "run");
    // A model that counts for itself is never shown (0.5.7: nor a
    // refusal box: what it read, as rows).
    let adds = counts("You have 8 accounts.");
    let turn = bot_ask_with(
        &state,
        &input("How many accounts are there in total?"),
        &adds,
    )
    .unwrap();
    let words = turn.written.as_ref().unwrap().parts[0].text.clone();
    // Bot v3 §3.6: never the model's 8, and never a count code wrote: the
    // records counted, as linked rows under the neutral lead line.
    assert_eq!(
        words,
        crate::features::bot::agent::resort::lead(crate::features::bot::dto::BotLang::En),
        "{turn:?}"
    );
    assert!(!words.contains('8'), "{turn:?}");
    assert!(!turn.rows.is_empty());
}

/// The gate's run (2026-12-03): "how many watches do I have" and "how
/// many reminders do I have" drafted a watch, and the capability matrix's
/// run "How do I add a watch?". A count question is counted and a how-to
/// answered, never drafted.
#[test]
fn a_count_question_never_drafts_a_watch() {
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
                here: None,
                setup: None,
            },
            &Fake::new(),
        )
        .unwrap();
        assert_ne!(turn.outcome, BotOutcome::WatchDraft, "{question}");
    }
}

/// The gate (2026-12-03): "which account has the most room" was shown
/// ending in the model's own citation mark ("… 9:19 AM. (1)"); the chips
/// carry the citations. The reviewer's ruling (2026-12-23): the mark is a
/// note. The first draft is sent back with it; a redraft without it ships
/// without it, and one that repeats it ships as written.
#[test]
fn a_citation_mark_is_never_in_the_words_shown() {
    let (dir, state) = crate::features::bot::tests::state();
    crate::features::bot::usage::tests::seed_usage(&state, dir.path());
    // What `records` most_room reads: code's sentence about the Account.
    let world = crate::features::bot::world::gather(&state).unwrap();
    let env = crate::features::bot::environment::Environment::gather(&state, world.now_ms);
    let verdict = crate::features::bot::usage::account_usage(
        crate::features::bot::question::Usage::MostRoom,
        crate::features::bot::dto::BotLang::En,
        &world.accounts,
        &env.clock,
    );
    let sentence = verdict.sentences[0].0.clone();
    for mark in ["(1)", "[1]", "(record 1)"] {
        let marked = format!("{sentence} {mark}");
        for redraft in [sentence.as_str(), marked.as_str()] {
            let fake = Fake::steps(vec![
                ScriptStep::call(
                    "records",
                    serde_json::json!({"action": "most_room", "kind": "accounts"}),
                ),
                ScriptStep::answer(&[(&marked, &["r1"])], true),
                ScriptStep::answer(&[(redraft, &["r1"])], true),
            ]);
            let turn = bot_ask_with(
                &state,
                &BotAskInput {
                    question: "which account has the most room".to_owned(),
                    scope: None,
                    again: None,
                    refs: Vec::new(),
                    here: None,
                    setup: None,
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
            let requests = fake.requests.borrow();
            let noted = requests.iter().any(|r| {
                r.prompt.contains(&format!(
                    "the mark \u{201c}{mark}\u{201d} points to nothing the user can see; say the name instead"
                ))
            });
            if mark == "[1]" {
                // Read as the citation it is ("[r1]"'s form): never in the
                // words, so nothing to note.
                assert!(!words.contains(mark), "{mark}: {words}");
                continue;
            }
            assert!(noted, "{mark}: never sent back with the note");
            assert_eq!(words.contains(mark), redraft == marked, "{mark}: {words}");
        }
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
    let c = counted(Of::Sessions, Said::Working, &world());
    assert!(c.sentence.contains(" working"), "{}", c.sentence);
}

/// The capability matrix, tightened (2026-12-03), and J22's follow-up: a
/// state asked of a kind that holds none says only that ("AI Juggler
/// doesn't record whether your 2 projects are stuck."), never "None of
/// your 2 … is stuck", and its own sentence passes the count's check.
#[test]
fn a_state_a_kind_doesnt_hold_is_answered_as_none() {
    let world = world();
    let stuck = counted(Of::Projects, Said::Stuck, &world);
    assert_eq!(
        stuck.sentence,
        "AI Juggler doesn't record whether your 2 projects are stuck."
    );
    assert!(check(&says(&stuck), &stuck, "how many projects are stuck", &[]).is_ok());
    let accounts = counted(Of::Accounts, Said::Stuck, &world);
    assert!(
        accounts
            .sentence
            .starts_with("AI Juggler doesn't record whether your 3 accounts are stuck"),
        "the accounts' stuck answer says AI Juggler doesn't record it"
    );
}

/// 0.5.10 (run 9, 93 and 160: "AI Juggler doesn't record whether your 3
/// pull requests are open" beside “web-app PR 12 · open”): a state the
/// names carry is counted from them; one they don't carry is said as
/// before.
#[test]
fn a_state_the_names_carry_is_counted_from_them() {
    let mut world = world();
    world.listed = Some(listed(
        Of::Prs,
        3,
        vec![
            "web-app PR 12 \u{b7} open".to_owned(),
            "web-app PR 7 \u{b7} merged".to_owned(),
            "web-app PR 8 \u{b7} closed without a merge".to_owned(),
        ],
    ));
    let open = counted(Of::Prs, Said::Open, &world);
    assert_eq!(
        open.sentence,
        "1 of your 3 pull requests is open: \u{201c}web-app PR 12 \u{b7} open\u{201d}."
    );
    let stuck = counted(Of::Prs, Said::Stuck, &world);
    assert!(
        stuck
            .sentence
            .starts_with("AI Juggler doesn't record whether your 3"),
        "{}",
        stuck.sentence
    );
}

/// 0.5.6 (finding 4a), 0.5.7 (class C, must-pass 4, Devon): the user's
/// pool and AI Juggler's project pools on Pools, each said with its
/// names. 0.5.11: the empty project pool Pools doesn't list is never in
/// Bot's records (`world::gather` reads `pools::listed_pools`), so it is
/// never said.
#[test]
fn pools_are_said_by_who_made_them() {
    let kept = |name: &str| BotRowInfo {
        made_by_app: true,
        ..row(BotRowKind::Pool, name, None)
    };
    let sam = World {
        pools: vec![
            kept("lab \u{b7} all sessions"),
            kept("web \u{b7} all sessions"),
        ],
        ..World::default()
    };
    let c = counted(Of::Pools, Said::Any, &sam);
    assert_eq!(c.total, 2);
    assert_eq!(
        c.sentence,
        "You haven't made any pools. AI Juggler made 2 project pools automatically, on Pools: \u{201c}lab \u{b7} all sessions\u{201d} and \u{201c}web \u{b7} all sessions\u{201d}."
    );
    let devon = World {
        pools: vec![
            row(BotRowKind::Pool, "Release 3.2", None),
            kept("api \u{b7} all sessions"),
            kept("web \u{b7} all sessions"),
        ],
        ..World::default()
    };
    let c = counted(Of::Pools, Said::Any, &devon);
    assert_eq!(c.rows[0].title, "api \u{b7} all sessions", "by name");
    assert_eq!(c.cites, [1, 2, 3]);
    assert_eq!(
        c.sentence,
        "You made 1 pool: \u{201c}Release 3.2\u{201d}. AI Juggler also made 2 project pools automatically, on Pools: \u{201c}api \u{b7} all sessions\u{201d} and \u{201c}web \u{b7} all sessions\u{201d}."
    );
    let says = |text: &str| {
        vec![BotWrittenPart {
            text: text.to_owned(),
            cites: Vec::new(),
        }]
    };
    let checked = check(&says(&c.sentence), &c, "How many pools?", &[]);
    assert!(checked.is_ok(), "{checked:?}");
}

/// The final bank, must 4 and 8: the card said "1 made by you" and the
/// answer never named "Release 3.2". The user's own pools are named on
/// the card (up to three); a hidden name never is.
#[test]
fn the_card_names_the_users_own_pools() {
    use crate::features::bot::tools::count::pools_beside;
    let kept = |name: &str| BotRowInfo {
        made_by_app: true,
        ..row(BotRowKind::Pool, name, None)
    };
    let mut world = World {
        pools: vec![
            row(BotRowKind::Pool, "Release 3.2", None),
            kept("api \u{b7} all sessions"),
        ],
        ..World::default()
    };
    assert_eq!(
        pools_beside(&world).as_deref(),
        Some(
            " (1 made by the user: \u{201c}Release 3.2\u{201d}, 1 project pool made automatically and shown on Pools)"
        )
    );
    world.pools.push(row(BotRowKind::Pool, "Hotfix", None));
    assert_eq!(
        pools_beside(&world).as_deref(),
        Some(
            " (2 made by the user: \u{201c}Release 3.2\u{201d} and \u{201c}Hotfix\u{201d}, 1 project pool made automatically and shown on Pools)"
        )
    );
    world.pools[2].name_hidden = true;
    assert_eq!(
        pools_beside(&world).as_deref(),
        Some(" (2 made by the user, 1 project pool made automatically and shown on Pools)")
    );
}
