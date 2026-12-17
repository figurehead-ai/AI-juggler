#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use jiff::tz::TimeZone;

use super::*;
use crate::features::ai::memory::RedactionSecrets;
use crate::features::bot::world::tests_support::row;

const HOUR: i64 = 3_600_000;
/// Day 100 (UTC), 1:00 PM: the window runs 9:00 AM to 1:00 PM.
const DAY: i64 = 100 * 24 * HOUR;
const WINDOW: (i64, i64) = (DAY + 9 * HOUR, DAY + 13 * HOUR);

fn session(name: &str, state: BotState, project: &str) -> Row {
    let mut r = row(BotRowKind::Session, name, Some(state));
    r.project_id = Some(project.to_owned());
    r.project = Some(project.to_owned());
    r
}

fn said(text: &str, rows: &[Row]) -> Sentence {
    Sentence {
        text: text.to_owned(),
        rows: rows.to_vec(),
    }
}

/// No stated scope, and UTC: the rules most tests read.
static NO_SCOPE: Scope = Scope {
    only: Vec::new(),
    skip: Vec::new(),
};
static UTC: TimeZone = TimeZone::UTC;

/// The rules over `outcomes`, with no stated scope, in UTC, failures not
/// first.
fn over(outcomes: &[super::super::outcome::Outcome]) -> Rules<'_> {
    Rules {
        outcomes,
        ..rules(&NO_SCOPE, &UTC, false)
    }
}

fn rules<'a>(scope: &'a Scope, zone: &'a TimeZone, failure_first: bool) -> Rules<'a> {
    Rules {
        window: WINDOW,
        zone,
        scope,
        failure_first,
        secrets: &RedactionSecrets,
        outcomes: &[],
        needs: 0,
        measured: &[],
        lang: BotLang::En,
        facts: None,
    }
}

fn one(sentence: &Sentence) -> Result<(), Dropped> {
    let scope = Scope::default();
    let zone = TimeZone::UTC;
    sentence_ok(sentence, &rules(&scope, &zone, false))
}

#[test]
fn a_sentence_must_cite_records() {
    assert_eq!(
        one(&said("Everything went well.", &[])),
        Err(Dropped::NoRefs)
    );
    let api = session("api", BotState::Finished, "api");
    assert_eq!(one(&said("api finished its test fixes.", &[api])), Ok(()));
}

#[test]
fn a_record_outside_the_stated_scope_fails_the_sentence() {
    let web = session("web-app", BotState::Working, "web-app");
    let docs = session("docs", BotState::Finished, "docs");
    let only = Scope {
        only: vec!["web-app".to_owned()],
        skip: Vec::new(),
    };
    let zone = TimeZone::UTC;
    let r = rules(&only, &zone, false);
    assert_eq!(
        sentence_ok(
            &said("web-app is on the login form.", std::slice::from_ref(&web)),
            &r
        ),
        Ok(())
    );
    assert_eq!(
        sentence_ok(&said("docs finished.", std::slice::from_ref(&docs)), &r),
        Err(Dropped::Scope)
    );
    let skip = Scope {
        only: Vec::new(),
        skip: vec!["docs".to_owned()],
    };
    let r = rules(&skip, &zone, false);
    assert_eq!(
        sentence_ok(&said("web-app and docs moved.", &[web, docs]), &r),
        Err(Dropped::Scope)
    );
}

#[test]
fn a_number_is_the_count_of_the_records_cited() {
    let rows: Vec<Row> = ["api", "docs", "web-app"]
        .iter()
        .map(|n| session(n, BotState::Finished, n))
        .collect();
    assert_eq!(one(&said("3 sessions finished.", &rows)), Ok(()));
    assert_eq!(one(&said("Three sessions finished.", &rows)), Ok(()));
    assert_eq!(
        one(&said("4 sessions finished.", &rows)),
        Err(Dropped::Count)
    );
    let account = row(BotRowKind::Account, "Account 2", None);
    assert_eq!(
        one(&said("Account 2 is out until 4:00 PM.", &[account])),
        Ok(()),
        "a name's number and a clock time aren't counts"
    );
    let mut task = row(BotRowKind::Task, "Fix login", Some(BotState::Done));
    task.pool_id = Some("team".to_owned());
    let mixed = vec![rows[0].clone(), rows[1].clone(), task];
    assert_eq!(
        one(&said("2 sessions finished and closed one task.", &mixed)),
        Ok(()),
        "a count of one kind among the cites"
    );
}

#[test]
fn time_words_fall_inside_the_window() {
    let api = session("api", BotState::Finished, "api");
    assert_eq!(
        one(&said(
            "api finished this morning.",
            std::slice::from_ref(&api)
        )),
        Ok(())
    );
    assert_eq!(
        one(&said(
            "api has worked since 10 AM.",
            std::slice::from_ref(&api)
        )),
        Ok(())
    );
    assert_eq!(
        one(&said(
            "api finished this evening.",
            std::slice::from_ref(&api)
        )),
        Err(Dropped::Time)
    );
    assert_eq!(
        one(&said("api finished yesterday.", std::slice::from_ref(&api))),
        Err(Dropped::Time)
    );
    assert_eq!(
        one(&said("api has worked since 3 PM.", &[api])),
        Err(Dropped::Time)
    );
}

/// NA1 (the night-away lab): an untitled session is named by when it
/// started ("api · started 3 PM", D-96). Its name is not a time the
/// sentence claims, so a session started before the window can still be
/// told; the same time said outright is still held to the window.
#[test]
fn an_untitled_sessions_name_is_not_a_time_it_claims() {
    let api = session("api", BotState::Failed, "api \u{b7} started 3 PM");
    assert_eq!(
        one(&said(
            "\u{201c}api \u{b7} started 3 PM\u{201d} stopped with an error.",
            std::slice::from_ref(&api)
        )),
        Ok(())
    );
    assert_eq!(
        one(&said(
            "\u{201c}api \u{b7} started 3 PM\u{201d} has worked since 3 PM.",
            &[api]
        )),
        Err(Dropped::Time)
    );
}

#[test]
fn nothing_says_anyone_did_or_will_do_something_for_the_user() {
    let web = session("web-app", BotState::Failed, "web-app");
    for text in [
        "I restarted web-app after it failed.",
        "I'll keep an eye on web-app.",
        "AI Juggler will fix web-app.",
        "Bot has stopped web-app.",
    ] {
        assert_eq!(
            one(&said(text, std::slice::from_ref(&web))),
            Err(Dropped::Acting),
            "{text}"
        );
    }
    assert_eq!(one(&said("web-app failed on its tests.", &[web])), Ok(()));
}

#[test]
fn a_secret_fails_the_sentence() {
    let web = session("web-app", BotState::Failed, "web-app");
    assert_eq!(
        one(&said(
            "web-app failed with key sk-ant-api03-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA.",
            &[web]
        )),
        Err(Dropped::Secret)
    );
}

/// §5.3: a report is posted only when a sentence passes, at most half
/// were dropped and the emphasis asked for is held.
#[test]
fn the_report_is_posted_only_when_most_sentences_pass_and_the_emphasis_holds() {
    let scope = Scope::default();
    let zone = TimeZone::UTC;
    let api = session("api", BotState::Finished, "api");
    let web = session("web-app", BotState::Failed, "web-app");
    let good = said("api finished its fixes.", std::slice::from_ref(&api));
    let bad = said("I fixed api.", &[api]);
    let fail = said("web-app failed on its tests.", &[web]);

    let v = check(&[good.clone(), bad.clone()], &rules(&scope, &zone, false));
    assert!(v.posted, "one of two dropped is at most half");
    assert_eq!(v.kept, std::slice::from_ref(&good));
    assert_eq!(v.dropped, [(1, Dropped::Acting)]);

    let v = check(
        &[good.clone(), bad.clone(), bad.clone()],
        &rules(&scope, &zone, false),
    );
    assert!(!v.posted, "more than half dropped");
    assert!(v.told().contains("never that anyone did"));

    assert!(!check(&[bad], &rules(&scope, &zone, false)).posted);
    assert!(!check(&[], &rules(&scope, &zone, false)).posted);

    let v = check(&[good.clone(), fail.clone()], &rules(&scope, &zone, true));
    assert!(
        !v.posted && v.emphasis_missed,
        "more on failures: open with it"
    );
    assert!(check(&[fail, good], &rules(&scope, &zone, true)).posted);
}

/// §5.2, amended: a sentence's outcome words, quoted names and numbers
/// are its cited records'. AJ-E3878: a record that worked in the window
/// (turns ended) is evidence a briefing cites, with its own count; one
/// with nothing in the window (no news, no turns, no note) is cited by
/// none.
#[test]
fn a_sentence_says_only_what_its_records_did() {
    use super::super::outcome::Outcome;
    let api = session("api", BotState::Finished, "api");
    let web = session("web", BotState::Working, "web-app");
    let outcomes = [
        Outcome {
            id: "api".into(),
            name: "api".into(),
            project: Some("api".into()),
            state: "finished".into(),
            passed: Some(212),
            ..Outcome::default()
        },
        Outcome {
            id: "web".into(),
            name: "web".into(),
            project: Some("web-app".into()),
            state: "working".into(),
            turns: Some(3),
            ..Outcome::default()
        },
    ];
    let r = over(&outcomes);
    let check = |text: &str, rows: &[Row]| sentence_ok(&said(text, rows), &r);
    let api_only = std::slice::from_ref(&api);
    assert_eq!(
        check("“api” finished with all 212 tests passing.", api_only),
        Ok(())
    );
    assert_eq!(check("“api” failed.", api_only), Err(Dropped::Claim));
    assert_eq!(
        check("“api” in “docs” finished.", api_only),
        Err(Dropped::Claim)
    );
    assert_eq!(
        check("“api” finished with all 213 tests passing.", api_only),
        Err(Dropped::Count)
    );
    assert_eq!(
        check("“web” ended 3 turns.", std::slice::from_ref(&web)),
        Ok(())
    );
    assert_eq!(
        check("“web” ended 4 turns.", std::slice::from_ref(&web)),
        Err(Dropped::Count)
    );
    let idle = session("idle", BotState::Idle, "web-app");
    let quiet = [Outcome {
        id: "idle".into(),
        name: "idle".into(),
        project: Some("web-app".into()),
        state: "idle".into(),
        ..Outcome::default()
    }];
    let r = over(&quiet);
    assert_eq!(
        sentence_ok(
            &said(
                "“idle” moved along in “web-app”.",
                std::slice::from_ref(&idle)
            ),
            &r
        ),
        Err(Dropped::Claim),
        "nothing in the window: nothing to cite"
    );
    let noted = [Outcome {
        noted: true,
        ..quiet[0].clone()
    }];
    let r = over(&noted);
    assert_eq!(
        sentence_ok(
            &said(
                "Its agent says “idle” has the form left in “web-app”.",
                &[idle]
            ),
            &r
        ),
        Ok(()),
        "its agent's progress note is evidence"
    );
}

/// AJ-E3878 (must-pass row 62): a German reader's sentence is kept for
/// what it holds, never dropped for its language; and every safety rule
/// holds in German as in English: a number no fact holds (digits, a
/// German number word, "von", "Prozent"), a translated or invented name,
/// another record's name said outright, a cite outside the window, a time
/// outside it, a claimed act and a command line are all dropped.
#[test]
fn a_german_sentence_is_kept_for_what_it_holds() {
    use super::super::outcome::Outcome;
    use crate::features::observe::TaskState;
    let sync = session("calendar-sync", BotState::AsksYou, "tidewater-booking");
    let export = session("export-bookings", BotState::Idle, "tidewater-admin");
    let outcomes = [
        Outcome {
            id: "calendar-sync".into(),
            name: "calendar-sync".into(),
            project: Some("tidewater-booking".into()),
            state: "asks".into(),
            need_new: true,
            ..Outcome::default()
        },
        Outcome {
            id: "export-bookings".into(),
            name: "export-bookings".into(),
            project: Some("tidewater-admin".into()),
            state: "idle".into(),
            task: Some(TaskState::Done),
            ..Outcome::default()
        },
    ];
    let scope = Scope::default();
    let zone = TimeZone::UTC;
    let measured = [(12, 14)];
    let de = Rules {
        outcomes: &outcomes,
        needs: 1,
        measured: &measured,
        lang: BotLang::De,
        ..rules(&scope, &zone, false)
    };
    let asks = std::slice::from_ref(&sync);
    let closed = std::slice::from_ref(&export);
    let check = |text: &str, rows: &[Row]| sentence_ok(&said(text, rows), &de);
    // Kept: names as written, the measured figure, no English word.
    for (text, rows) in [
        (
            "\u{201e}calendar-sync\u{201c} wartet in \u{201e}tidewater-booking\u{201c} auf deine Antwort.",
            asks,
        ),
        (
            "\u{201e}calendar-sync\u{201c} fragt, ob es ein Dienstkonto nehmen soll.",
            asks,
        ),
        (
            "\u{201e}export-bookings\u{201c} hat in \u{201e}tidewater-admin\u{201c} eine Aufgabe erledigt, 12 von 14 Aufgaben sind fertig.",
            closed,
        ),
        (
            "In \u{201e}tidewater-admin\u{201c} sind 86 % der Aufgaben erledigt, seit heute Nachmittag eine mehr.",
            closed,
        ),
        (
            "Seit 10:30 wartet \u{201e}calendar-sync\u{201c} auf dich.",
            asks,
        ),
        (
            "\u{201e}tidewater-admin\u{201c} hat 12 von 14 Aufgaben erledigt (86 %).",
            closed,
        ),
    ] {
        assert_eq!(check(text, rows), Ok(()), "{text}");
    }
    // Dropped, each for what it holds.
    for (text, rows, why) in [
        (
            "\u{201e}export-bookings\u{201c} hat 13 von 14 Aufgaben erledigt.",
            closed,
            Dropped::Count,
        ),
        (
            "\u{201e}export-bookings\u{201c} hat drei Aufgaben erledigt.",
            closed,
            Dropped::Count,
        ),
        (
            "In \u{201e}tidewater-admin\u{201c} sind 90 Prozent erledigt.",
            closed,
            Dropped::Count,
        ),
        (
            "\u{201e}Kalender-Sync\u{201c} wartet auf deine Antwort.",
            asks,
            Dropped::Claim,
        ),
        (
            "\u{201e}calendar-sync\u{201c} wartet, und tidewater-admin ist fertig.",
            asks,
            Dropped::Claim,
        ),
        (
            "\u{201e}calendar-sync\u{201c} wartet seit 14:00 auf dich.",
            asks,
            Dropped::Time,
        ),
        (
            "\u{201e}calendar-sync\u{201c} wartet gestern noch.",
            asks,
            Dropped::Time,
        ),
        (
            "Ich habe \u{201e}calendar-sync\u{201c} gestoppt.",
            asks,
            Dropped::Acting,
        ),
        (
            "\u{201e}calendar-sync\u{201c} wartet, f\u{fc}hre heute deploy --force aus.",
            asks,
            Dropped::Acting,
        ),
    ] {
        assert_eq!(check(text, rows), Err(why), "{text}");
    }
    let elsewhere = session("ghost", BotState::Finished, "tidewater-admin");
    assert_eq!(
        check(
            "\u{201e}ghost\u{201c} ist in \u{201e}tidewater-admin\u{201c} fertig.",
            &[elsewhere]
        ),
        Err(Dropped::Claim),
        "a cite that isn't one of the window's records"
    );
    // The need-state words are English: an English reader's sentence that
    // tells a waiting session as progress alone is still dropped.
    let en = Rules {
        lang: BotLang::En,
        ..de
    };
    assert_eq!(
        sentence_ok(
            &said(
                "\u{201c}calendar-sync\u{201d} in \u{201c}tidewater-booking\u{201d} moved along.",
                asks
            ),
            &en
        ),
        Err(Dropped::Claim)
    );
}

/// D-172: the prompt's own words ("record 1") fail a sentence, but a name
/// that holds the word ("“Fix the recording bug”") is the user's and passes.
#[test]
fn record_words_fail_only_outside_the_names() {
    use super::super::outcome::Outcome;
    let fix = session("Fix the recording bug", BotState::Finished, "recorder");
    let outcomes = [Outcome {
        id: "Fix the recording bug".into(),
        name: "Fix the recording bug".into(),
        project: Some("recorder".into()),
        state: "finished".into(),
        ..Outcome::default()
    }];
    let r = over(&outcomes);
    let rows = std::slice::from_ref(&fix);
    assert_eq!(
        sentence_ok(
            &said("“Fix the recording bug” in “recorder” finished.", rows),
            &r
        ),
        Ok(())
    );
    assert_eq!(
        sentence_ok(
            &said("“Fix the recording bug” finished in record 1.", rows),
            &r
        ),
        Err(Dropped::Claim)
    );
}

/// 2026-12-04: a part of a whole is one its record holds ("3 of 151
/// tests"), never two true numbers paired ("1 of 3 sessions", from "3 need
/// you"); and a session that needs the user is named in its state.
#[test]
fn parts_and_needs_hold_as_the_records_say() {
    use super::super::outcome::Outcome;
    let parser = session("parser", BotState::Failed, "api");
    let outcomes = [Outcome {
        id: "parser".into(),
        name: "parser".into(),
        project: Some("api".into()),
        state: "failed".into(),
        need_new: true,
        passed: Some(148),
        failed: Some(3),
        task: Some(crate::features::observe::TaskState::Done),
        ..Outcome::default()
    }];
    let scope = Scope::default();
    let zone = TimeZone::UTC;
    let r = Rules {
        outcomes: &outcomes,
        needs: 3,
        ..rules(&scope, &zone, false)
    };
    let rows = std::slice::from_ref(&parser);
    let ok = |text: &str| sentence_ok(&said(text, rows), &r);
    assert_eq!(
        ok("“parser” stopped with an error, with 3 of 151 tests failing."),
        Ok(())
    );
    assert_eq!(
        ok("“parser” stopped with an error, and 1 of 3 sessions still needs your help."),
        Err(Dropped::Count)
    );
    assert_eq!(ok("“parser” in “api” closed a task."), Err(Dropped::Claim));
    assert_eq!(
        ok("“parser” in “api” closed a task and is now stopped with an error."),
        Ok(())
    );
}

/// 2026-12-04: "needs you" is held by a need: a cited one, or the
/// report's needs lines; never said of a window where nothing needs the
/// user.
#[test]
fn needs_you_only_when_something_does() {
    use super::super::outcome::Outcome;
    let docs = session("docs", BotState::Finished, "docs");
    let outcomes = [Outcome {
        id: "docs".into(),
        name: "docs".into(),
        project: Some("docs".into()),
        state: "finished".into(),
        ..Outcome::default()
    }];
    let scope = Scope::default();
    let zone = TimeZone::UTC;
    let text = "“docs” finished, and 1 still needs you.";
    let rows = std::slice::from_ref(&docs);
    let none = Rules {
        outcomes: &outcomes,
        needs: 0,
        ..rules(&scope, &zone, false)
    };
    assert_eq!(sentence_ok(&said(text, rows), &none), Err(Dropped::Claim));
    let one = Rules {
        outcomes: &outcomes,
        needs: 1,
        ..rules(&scope, &zone, false)
    };
    assert_eq!(sentence_ok(&said(text, rows), &one), Ok(()));
}

/// 0.5.7 (found on Dev): a posted report read "“AI Juggler E306 flows
/// handover” is waiting on you with a question —.". A sentence that
/// breaks off before its stop, has a space before it or quotes nothing is
/// dropped, never posted.
#[test]
fn a_sentence_that_breaks_off_is_dropped() {
    let web = session("web", BotState::AsksYou, "web");
    for text in [
        "\u{201c}web\u{201d} is waiting on you with a question \u{2014}.",
        "\u{201c}web\u{201d} is waiting on you with a question\u{2014}.",
        "\u{201c}web\u{201d} is waiting on your answer \u{2013}.",
        "\u{201c}web\u{201d} is waiting on your answer, .",
        "\u{201c}web\u{201d} is waiting on your answer,.",
        "\u{201c}web\u{201d} is waiting on your answer:",
        "\u{201c}web\u{201d} is waiting on your answer; .",
        "\u{201c}web\u{201d} is waiting on your answer - .",
        "\u{201c}web\u{201d} is waiting on your answer .",
        "\u{201c}web\u{201d} asks \u{201c}\u{201d}.",
        "\u{201c}web\u{201d} is waiting on \u{201c}.",
        ".",
    ] {
        assert_eq!(
            one(&said(text, std::slice::from_ref(&web))),
            Err(Dropped::Broken),
            "{text}"
        );
    }
    for text in [
        "\u{201c}web\u{201d} is waiting on your answer.",
        "\u{201c}web\u{201d} asks: \u{201c}Ship it now?\u{201d}",
        "\u{201c}web\u{201d}, in \u{201c}shop\u{201d}, is waiting on your answer.",
        "Since 9:00 AM, \u{201c}web\u{201d} is waiting on your answer!",
    ] {
        assert_eq!(
            one(&said(text, std::slice::from_ref(&web))),
            Ok(()),
            "{text}"
        );
    }
}

/// Briefings §5 and §8: a project's measured figure may be given, as
/// "12 of its 14" or its rounded percent, and a sentence that states it
/// may call that work done; any other figure or percent is dropped.
#[test]
fn a_measured_figure_is_the_only_figure_beyond_the_records() {
    use super::super::outcome::Outcome;
    use crate::features::observe::TaskState;
    let docs = session("Search page", BotState::Idle, "docs-site");
    let outcomes = [Outcome {
        id: "Search page".into(),
        name: "Search page".into(),
        project: Some("docs-site".into()),
        state: "idle".into(),
        task: Some(TaskState::Done),
        ..Outcome::default()
    }];
    let scope = Scope::default();
    let zone = TimeZone::UTC;
    let measured = [(12, 14)];
    let with = Rules {
        outcomes: &outcomes,
        measured: &measured,
        ..rules(&scope, &zone, false)
    };
    let without = Rules {
        outcomes: &outcomes,
        ..rules(&scope, &zone, false)
    };
    let rows = std::slice::from_ref(&docs);
    let check = |text: &str, r: &Rules<'_>| sentence_ok(&said(text, rows), r);
    let measured_text =
        "“Search page” closed a task in “docs-site”, and 12 of its 14 tasks are done.";
    assert_eq!(check(measured_text, &with), Ok(()));
    assert_eq!(
        check(measured_text, &without),
        Err(Dropped::Claim),
        "no measure: neither the figure nor \u{201c}done\u{201d} holds"
    );
    assert_eq!(
        check(
            "“Search page” closed a task in “docs-site”, which is 86% done.",
            &with
        ),
        Ok(())
    );
    for invented in [
        "“Search page” closed a task in “docs-site”, which is about 4% done.",
        "“Search page” closed a task in “docs-site”, which is 90 percent of the way.",
        "“Search page” closed a task in “docs-site”, and 11 of its 14 tasks are done.",
    ] {
        assert!(check(invented, &with).is_err(), "{invented}");
    }
}

/// Row 57 (the coordinator's audit): a number in a waiting record's own
/// question ("returns 403") is that record's fact, so a sentence saying
/// what it asks keeps it; cited on a record that doesn't wait on the user
/// (its last words holding the same number), it is a figure nothing gave.
#[test]
fn a_needs_question_gives_its_numbers_to_that_need_only() {
    use super::super::outcome::Outcome;
    const QUESTION: &str = "Google Calendar returns 403 for the shared calendar. Should I switch to a service account, or ask the owner to re-share it?";
    let sync = session("calendar-sync", BotState::AsksYou, "booking");
    let web = session("web", BotState::Working, "booking");
    let outcomes = [
        Outcome {
            id: "calendar-sync".into(),
            name: "calendar-sync".into(),
            project: Some("booking".into()),
            state: "asks".into(),
            need_new: true,
            asked: Some(QUESTION.into()),
            ..Outcome::default()
        },
        Outcome {
            id: "web".into(),
            name: "web".into(),
            project: Some("booking".into()),
            state: "working".into(),
            turns: Some(2),
            last_words: Some(QUESTION.into()),
            asked: Some(QUESTION.into()),
            ..Outcome::default()
        },
    ];
    let r = over(&outcomes);
    assert_eq!(
        sentence_ok(
            &said(
                "\u{201c}calendar-sync\u{201d} asks whether to switch to a service account or ask the owner to re-share the calendar (Google Calendar returns 403).",
                std::slice::from_ref(&sync)
            ),
            &r
        ),
        Ok(())
    );
    assert_eq!(
        sentence_ok(
            &said(
                "\u{201c}web\u{201d} ended 2 turns while Google Calendar returns 403.",
                std::slice::from_ref(&web)
            ),
            &r
        ),
        Err(Dropped::Count),
        "not a need: its words give no figure"
    );
}

/// 0.5.9 (the report-day gate): a record's own question quoted as its
/// line holds it is kept; a quoted word that is neither a name nor its
/// question is still dropped, in any language.
#[test]
fn a_records_question_may_be_quoted() {
    use super::super::outcome::Outcome;
    let sync = session("calendar-sync", BotState::AsksYou, "tidewater-booking");
    let outcomes = [Outcome {
        id: "calendar-sync".into(),
        name: "calendar-sync".into(),
        project: Some("tidewater-booking".into()),
        state: "asks".into(),
        need_new: true,
        asked: Some(
            "Should I switch to a service account, or ask the owner to re-share it?".into(),
        ),
        ..Outcome::default()
    }];
    let scope = Scope::default();
    let zone = TimeZone::UTC;
    let rules = Rules {
        outcomes: &outcomes,
        needs: 1,
        ..rules(&scope, &zone, false)
    };
    let asks = std::slice::from_ref(&sync);
    let check = |text: &str| sentence_ok(&said(text, asks), &rules);
    assert_eq!(
        check(
            "\u{201c}calendar-sync\u{201d} asks you: \u{201c}Should I switch to a service account, or ask the owner to re-share it?\u{201d}"
        ),
        Ok(())
    );
    assert_eq!(
        check("\u{201c}calendar-sync\u{201d} asks you, and is \u{201c}waiting on you\u{201d}."),
        Err(Dropped::Claim)
    );
}
