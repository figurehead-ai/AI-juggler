//! 0.5.11 (no keyword routing, `docs/design/bot-north-star.md` §4): the
//! record tools take what the question's words once supplied as typed
//! arguments (an `open` state, several states, this week, listed or all),
//! and a find says its total, the names past its rows and the names no
//! record of its kind has.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use serde_json::{Value, json};

use super::tests::{Fixture, NOW, cx, stop, world};
use crate::features::ai::tools::registry::register_all;
use crate::features::ai::tools::{RefTable, ToolOutput};
use crate::features::bot::dto::{BotRowKind, BotState};
use crate::features::bot::world::tests_support::row;

const MIN: i64 = 60_000;

/// The fixture's world with `more` sessions added.
fn with_sessions(more: Vec<crate::features::bot::dto::BotRowInfo>) -> Fixture {
    let mut w = world();
    w.sessions.extend(more);
    Fixture {
        world: Arc::new(w),
        ..Fixture::new()
    }
}

fn call_on(fixture: &Fixture, name: &str, args: &Value) -> ToolOutput {
    let refs = RefTable::default();
    let stop = stop();
    register_all()
        .unwrap()
        .get(name)
        .unwrap()
        .call(args, &cx(fixture, &refs, &stop, true))
        .unwrap_or_else(|e| panic!("{name} {args}: {e:?}"))
}

fn titles(out: &ToolOutput) -> Vec<&str> {
    out.rows.iter().map(|r| r.title.as_str()).collect()
}

/// `open` keeps what isn't over; `states` keeps any of several; a find's
/// grouped state ("finished") is the count's own (finished or done).
#[test]
fn open_and_several_states_are_typed() {
    let mut done = row(BotRowKind::Session, "release", Some(BotState::Done));
    done.at_ms = Some(NOW - 90 * MIN);
    let fixture = with_sessions(vec![done]);
    let open = call_on(
        &fixture,
        "search_records",
        &json!({"kinds": ["session"], "state": "open"}),
    );
    assert_eq!(titles(&open), ["web", "api"]);
    let several = call_on(
        &fixture,
        "search_records",
        &json!({"kinds": ["session"], "states": ["finished", "done"]}),
    );
    assert_eq!(titles(&several), ["release", "docs"]);
    let find = call_on(
        &fixture,
        "records",
        &json!({"action": "find", "kind": "sessions", "state": "finished"}),
    );
    assert_eq!(titles(&find), ["release", "docs"]);
    let open = call_on(
        &fixture,
        "records",
        &json!({"action": "find", "kind": "sessions", "state": "open"}),
    );
    assert_eq!(titles(&open), ["web", "api"]);
}

/// `this_week` runs from Monday's midnight; `listed` leaves out what its
/// screen doesn't list, `all` (the default) keeps it.
#[test]
fn this_week_and_listed_are_typed() {
    // NOW is a Tuesday noon (UTC): Monday's midnight is 1.5 days back.
    let mut monday = row(BotRowKind::Session, "monday-run", Some(BotState::Idle));
    monday.at_ms = Some(NOW - 24 * 60 * MIN);
    let mut last_week = row(BotRowKind::Session, "old-run", Some(BotState::Idle));
    last_week.at_ms = Some(NOW - 2 * 24 * 60 * MIN);
    let mut archived = row(
        BotRowKind::Session,
        "archived-run",
        Some(BotState::Finished),
    );
    archived.at_ms = Some(NOW - 60 * MIN);
    archived.unlisted = Some("archived".to_owned());
    let fixture = with_sessions(vec![monday, last_week, archived]);
    let week = call_on(
        &fixture,
        "records",
        &json!({"action": "find", "kind": "sessions", "since": "this_week"}),
    );
    assert!(titles(&week).contains(&"monday-run"), "{:?}", titles(&week));
    assert!(!titles(&week).contains(&"old-run"), "{:?}", titles(&week));
    let listed = call_on(
        &fixture,
        "records",
        &json!({"action": "find", "kind": "sessions", "listed": "listed"}),
    );
    assert!(!titles(&listed).contains(&"archived-run"));
    let all = call_on(
        &fixture,
        "records",
        &json!({"action": "find", "kind": "sessions"}),
    );
    assert!(titles(&all).contains(&"archived-run"));
}

/// A find carries its total, the names past the rows it shows, and the
/// names no record of its kind has (crossed from the records they name).
#[test]
fn a_find_says_its_total_its_names_and_none_is_called() {
    let more: Vec<_> = (0..11)
        .map(|n| {
            let mut r = row(
                BotRowKind::Session,
                &format!("batch-{n:02}"),
                Some(BotState::Idle),
            );
            r.at_ms = Some(NOW - (100 + n) * MIN);
            r
        })
        .collect();
    let fixture = with_sessions(more);
    let all = call_on(
        &fixture,
        "records",
        &json!({"action": "find", "kind": "sessions"}),
    );
    assert_eq!(all.rows.len(), 8);
    assert!(
        all.facts.contains(&"in all: 14".to_owned()),
        "{:?}",
        all.facts
    );
    let past = all
        .facts
        .iter()
        .find(|f| f.starts_with("past these: "))
        .unwrap();
    assert!(
        past.contains("\u{201c}batch-06\u{201d}") && past.ends_with("and 2 more"),
        "{past}"
    );
    // "team" is an Account's name: no session is called that.
    let team = call_on(
        &fixture,
        "records",
        &json!({"action": "find", "kind": "sessions", "words": "team"}),
    );
    assert!(
        team.facts.iter().any(
            |f| f.starts_with("none is called \u{201c}team\u{201d}") && f.contains("Account's")
        ),
        "{:?}",
        team.facts
    );
}

/// `draft_watch` (and `draft`'s watch) takes the condition as structured
/// fields, checked against the Watches' closed set and the target.
#[test]
fn a_watch_takes_its_condition_as_fields() {
    use crate::features::ai::tools::ConfirmDraft;
    use crate::features::watches::model::Param;
    let fixture = Fixture::new();
    let mut refs = RefTable::default();
    let api = refs.issue(&fixture.world.sessions[1]);
    let stop = stop();
    let registry = register_all().unwrap();
    let mut words = cx(&fixture, &refs, &stop, true);
    let said = ["tell me when api is stuck for 10 minutes".to_owned()];
    words.user_words = &said;
    let draft = registry.get("draft").unwrap();
    let out = draft
        .call(
            &json!({"what": "watch", "ref": api, "words": "stuck for 10 minutes", "code": "stuck", "amount": 10}),
            &words,
        )
        .unwrap();
    let Some(ConfirmDraft::Watch { chosen, .. }) = out.draft else {
        panic!("{:?}", out.draft)
    };
    let chosen = chosen.unwrap();
    assert_eq!(chosen.code, "stuck");
    assert_eq!(chosen.param, Some(Param::Minutes(10)));
    // A code the target's kind isn't offered, or no code, as asked.
    for (code, ok) in [("runway_below", false), ("none", true), ("nonsense", false)] {
        let out = draft.call(
            &json!({"what": "watch", "ref": api, "words": "stuck for 10 minutes", "code": code, "amount": 0}),
            &words,
        );
        assert_eq!(out.is_ok(), ok, "{code}: {out:?}");
    }
}

/// `about_bot`'s `at` reads a time against the reports' schedule as data
/// lines, never a sentence to copy.
#[test]
fn a_report_time_is_read_as_fields() {
    use crate::features::ai::tools::reads::{ReportSchedule, WrittenReport};
    let schedule = ReportSchedule {
        times: vec![(9, 0), (13, 0), (18, 0)],
        every_day: true,
        written: vec![
            WrittenReport {
                at: (16, 53),
                went_out: true,
            },
            WrittenReport {
                at: (13, 2),
                went_out: false,
            },
        ],
    };
    let facts = super::about::report_at("7:40", Some(&schedule));
    assert_eq!(facts[0], "asked time: 7:40");
    assert!(
        facts.contains(&"a set report time: no".to_owned()),
        "{facts:?}"
    );
    assert!(
        facts.contains(&"report written at 7:40: none".to_owned()),
        "{facts:?}"
    );
    assert!(
        facts
            .iter()
            .any(|f| f.starts_with("latest reports: 4:53 PM went out")),
        "{facts:?}"
    );
    let at_one = super::about::report_at("1:00 PM", Some(&schedule));
    assert!(
        at_one.contains(&"a set report time: yes".to_owned()),
        "{at_one:?}"
    );
    assert!(super::about::report_at("", Some(&schedule)).is_empty());
    // 0.5.11: the smart context's line for a time found in the question
    // says the same in one plain sentence, without the set times.
    let asked = super::about::report_asked("why did I get a report at 7:40", Some(&schedule), None);
    assert_eq!(
        asked.as_deref(),
        Some(
            "- No report was written at 7:40, and 7:40 isn't one of the set report times (the latest reports: 4:53 PM went out, 1:02 PM written but didn't go out)."
        )
    );
    // 0.5.11 (must 69): what else posts a report stands beside the time.
    let also = "when something important happens or enough progress adds up";
    assert_eq!(
        super::about::report_asked(
            "why did I get a report at 7:40",
            Some(&schedule),
            Some(also)
        )
        .as_deref(),
        Some(
            "- No report was written at 7:40, and 7:40 isn't one of the set report times; a report also comes outside them when something important happens or enough progress adds up, and none came at 7:40 (the latest reports: 4:53 PM went out, 1:02 PM written but didn't go out)."
        )
    );
    assert_eq!(
        super::about::report_asked("at 1:02 PM?", Some(&schedule), None).as_deref(),
        Some(
            "- A report was written at 1:02 PM: 1:02 PM written but didn't go out, and 1:02 PM isn't one of the set report times."
        )
    );
    assert!(super::about::report_asked("how are things", Some(&schedule), None).is_none());
    assert!(super::about::report_asked("at 7:40", None, None).is_none());
    assert!(
        super::about::report_at("7:40", None)
            .iter()
            .any(|f| f.starts_with("set report times: none"))
    );
}

/// `remember` takes the memory's kind: an alias or a focus needs the
/// record it is about; a note is kept as the user's words.
#[test]
fn remember_takes_its_kind() {
    use crate::features::ai::tools::ConfirmDraft;
    let fixture = Fixture::new();
    let mut refs = RefTable::default();
    let web = refs.issue(&fixture.world.sessions[0]);
    let stop = stop();
    let registry = register_all().unwrap();
    let mut words = cx(&fixture, &refs, &stop, true);
    let said = ["call web the shop agent".to_owned()];
    words.user_words = &said;
    let remember = registry.get("remember").unwrap();
    let out = remember
        .call(
            &json!({"text": "the shop agent", "about": web, "kind": "alias", "reply_language": "none"}),
            &words,
        )
        .unwrap();
    let Some(ConfirmDraft::Remember {
        slot, about, text, ..
    }) = out.draft
    else {
        panic!("{:?}", out.draft)
    };
    assert_eq!(slot.as_deref(), Some("alias"));
    assert_eq!(about.unwrap().name, "web");
    assert_eq!(text, "the shop agent");
    let refused = remember.call(
        &json!({"text": "the shop agent", "about": "", "kind": "alias", "reply_language": "none"}),
        &words,
    );
    assert!(refused.is_err(), "{refused:?}");
}

/// Step 3 (the known example): the record tools read their words as
/// names only; the typed kinds, state and time decide, whatever the
/// words say ("running" with `state: any` keeps every state).
#[test]
fn the_words_never_choose_the_state_or_the_time() {
    let fixture = Fixture::new();
    let all = call_on(&fixture, "search_records", &json!({"kinds": ["session"]}));
    let states: std::collections::HashSet<_> = all.rows.iter().map(|r| r.state).collect();
    assert!(states.len() > 1, "{:?}", titles(&all));
    for query in ["running sessions", "finished today", "stuck this week"] {
        let read = call_on(
            &fixture,
            "search_records",
            &json!({"query": query, "kinds": ["session"], "state": "any"}),
        );
        assert_eq!(titles(&read), titles(&all), "{query}");
        assert!(
            read.facts
                .iter()
                .any(|f| f.starts_with("words naming no record: ")),
            "{query}: {:?}",
            read.facts
        );
        let find = call_on(
            &fixture,
            "records",
            &json!({"action": "find", "kind": "sessions", "words": query}),
        );
        assert_eq!(titles(&find), titles(&all), "{query}");
    }
    // No state word, and `state: open` chosen: the open ones.
    let open = call_on(
        &fixture,
        "records",
        &json!({"action": "find", "kind": "sessions", "words": "what's up", "state": "open"}),
    );
    assert_eq!(titles(&open), ["web", "api"]);
    // A name still finds its record.
    let web = call_on(
        &fixture,
        "search_records",
        &json!({"query": "the web session"}),
    );
    assert_eq!(titles(&web), ["web"]);
    assert!(web.facts.is_empty(), "{:?}", web.facts);
}

/// Step 8: `remember` vetoes nothing by its words. What the model chose
/// to keep is kept when it is the user's words and no question: "forget"
/// first, a kind of record named, a whole message without keeping words,
/// all as a note; only a question ("?", or the user's question repeated
/// whole) is refused.
#[test]
fn remember_vetoes_nothing_by_its_words() {
    use crate::features::ai::tools::ConfirmDraft;
    let fixture = Fixture::new();
    let refs = RefTable::default();
    let stop = stop();
    let registry = register_all().unwrap();
    let remember = registry.get("remember").unwrap();
    let keep = |said: &str, text: &str| {
        let mut words = cx(&fixture, &refs, &stop, true);
        let said = [said.to_owned()];
        words.user_words = &said;
        remember.call(
            &json!({"text": text, "about": "", "kind": "note", "reply_language": "none"}),
            &words,
        )
    };
    for (said, text) in [
        (
            "forget that shop matters most",
            "forget that shop matters most",
        ),
        ("my pools are for releases", "my pools are for releases"),
        (
            "I review pull requests on Fridays",
            "I review pull requests on Fridays",
        ),
    ] {
        let out = keep(said, text).unwrap_or_else(|e| panic!("{said}: {e:?}"));
        let Some(ConfirmDraft::Remember { slot, .. }) = out.draft else {
            panic!("{said}: {:?}", out.draft)
        };
        assert_eq!(slot.as_deref(), Some("note"), "{said}");
    }
    assert!(keep("what needs me?", "what needs me").is_err());
    assert!(keep("is api done?", "is api done?").is_err());
    // Not the user's words: refused, as before.
    assert!(keep("hello", "you like long answers").is_err());
}
