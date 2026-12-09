#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use super::*;
use crate::features::reports::check::Sentence;
use crate::features::reports::writer::{Draft, Drafted};

/// A drafter that writes each draft line as it stands: true of its
/// records by construction (the triggers and the delta are what is tested
/// here).
pub(crate) struct Example;

impl Drafter for Example {
    fn draft(&self, seed: &Seed, _told: Option<&str>) -> Drafted {
        let news = crate::features::reports::single::records(seed);
        let sentences: Vec<Sentence> =
            crate::features::reports::single::lines(seed, &news, &TimeZone::UTC)
                .into_iter()
                .map(|line| Sentence {
                    text: line.text,
                    rows: line
                        .cites
                        .iter()
                        .map(|n| news[usize::try_from(*n).unwrap() - 1].1.clone())
                        .collect(),
                })
                .collect();
        Drafted::Draft(Draft {
            fallbacks: sentences.clone(),
            sentences,
            records_checked: u32::try_from(news.len()).unwrap(),
            ..Draft::default()
        })
    }
}

fn hhmm(made: &Made) -> i64 {
    (made.seed.due.end_ms - DAY) / MIN
}

/// §2 over a whole day: the times of day, the Important events, progress;
/// a burst is one report; within the cap; every Important event is in the
/// next report's needs lines; every shown cite is its own report's.
#[test]
fn the_day_reports_by_its_triggers() {
    let storage = Storage::open_in_memory().unwrap();
    let made = replay(&storage, &Example, &Day::default());
    let times: Vec<i64> = made.iter().map(hhmm).collect();
    assert!(made.len() >= 6 && made.len() <= 16, "{times:?}");
    assert!(
        times.iter().any(|t| (8 * 60..=9 * 60).contains(t)),
        "a report by 9:00 (the 9:00 time folds into one within 45 minutes): {times:?}"
    );
    let burst = times
        .iter()
        .filter(|t| (17 * 60..17 * 60 + 20).contains(*t))
        .count();
    assert!(burst <= 1, "the burst is one report: {times:?}");
    let calm = made
        .iter()
        .filter(|m| {
            !matches!(
                m.seed.due.trigger,
                crate::features::digest::scheduler::Trigger::Important
            )
        })
        .count();
    assert!(calm <= 12, "the cap: {times:?}");
    for ((agent, next), (_, at)) in next_after(&made).into_iter().zip(IMPORTANT) {
        let next = next.unwrap();
        assert!(
            next.seed.needs().iter().any(|n| n.session_id == agent),
            "{agent} in the needs of the {} report",
            hhmm(next)
        );
        assert!(
            hhmm(next) <= at + 15,
            "{agent} told within minutes: {}",
            hhmm(next)
        );
    }
    let posted = made
        .iter()
        .filter(|m| matches!(m.written, Written::Posted(_)))
        .count();
    let written = made
        .iter()
        .filter(|m| m.written != Written::Nothing)
        .count();
    assert!(posted == written && posted > 0, "{posted} of {written}");
    assert!(cites_outside(&storage, &made).is_empty());
    assert!(
        gate(&storage, &made).is_empty(),
        "{:?}",
        gate(&storage, &made)
    );
}

/// §9 case 9's rules in code: "only web-app" and "no reports before 9".
#[test]
fn the_preferences_hold_over_the_day() {
    let storage = Storage::open_in_memory().unwrap();
    let day = Day {
        scope: only_web_app(),
        not_before_hour: Some(9),
        ..Day::default()
    };
    let made = replay(&storage, &Example, &day);
    assert!(!made.is_empty());
    assert!(made.iter().all(|m| hhmm(m) >= 9 * 60), "none before 9");
    assert!(made.iter().all(|m| {
        m.seed
            .rows
            .iter()
            .all(|r| r.project_id.as_deref() == Some("p-web"))
    }));
    assert!(cites_outside(&storage, &made).is_empty());
}

/// Case 8's posted sentences on Apple's model before the 2026-12-04
/// rework (`reports-fleet-0.5.5.txt` at 7efdd3414): facts right, one
/// formula throughout.
const CASE_8_BEFORE: [&str; 20] = [
    "Since 8:10 AM, 2 sessions moved forward across \u{201c}Account 1\u{201d} and \u{201c}Account 3\u{201d}: 1 finished and 1 closed a task.",
    "In \u{201c}api\u{201d}, \u{201c}Port the settings parser\u{201d} closed a task.",
    "All 40 tests pass on \u{201c}Docs search\u{201d}, which finished in \u{201c}docs\u{201d} and changed 2 files.",
    "\u{201c}Release checks\u{201d} in \u{201c}web-app\u{201d} closed a task, with all 64 tests passing, changing 2 files.",
    "\u{201c}Fix the login redirect\u{201d} in \u{201c}web-app\u{201d} closed a task, with all 212 tests passing, changing 2 files.",
    "\u{201c}Port the settings parser\u{201d} in \u{201c}api\u{201d} stopped with an error, with all 148 tests passing, changing 2 files.",
    "\u{201c}Cart endpoints\u{201d} in \u{201c}api\u{201d} closed a task, with all 96 tests passing, changing 2 files.",
    "All 96 tests pass on \u{201c}Cart endpoints\u{201d}, which restarted after a crash in \u{201c}api\u{201d} and changed 2 files.",
    "Since 11:16 AM, 2 sessions moved forward across \u{201c}Account 1\u{201d} and \u{201c}Account 3\u{201d}: 1 finished and 1 closed a task, while 1 needs you.",
    "In \u{201c}web-app\u{201d}, \u{201c}Fix the login redirect\u{201d} finished, with all 212 tests passing, changing 2 files.",
    "\u{201c}Docs search\u{201d} closed a task in \u{201c}docs\u{201d}.",
    "\u{201c}Weekly notes\u{201d} in \u{201c}docs\u{201d} closed a task, changing 2 files.",
    "\u{201c}Fix the login redirect\u{201d} in \u{201c}web-app\u{201d} is waiting on you with a question, with all 212 tests passing, changing 2 files.",
    "All 64 tests pass on \u{201c}Release checks\u{201d}, which closed its task in \u{201c}web-app\u{201d}.",
    "\u{201c}Billing webhooks\u{201d} in \u{201c}api\u{201d} reached its usage limit, with all 131 tests passing, changing 2 files.",
    "All 131 tests pass on \u{201c}Billing webhooks\u{201d}, which closed its task in \u{201c}api\u{201d}.",
    "Since 3:52 PM, 2 sessions moved forward across \u{201c}Account 1\u{201d} and \u{201c}Account 2\u{201d}: 1 closed a task and 1 had a pull request merged, while 3 need you.",
    "In \u{201c}api\u{201d}, \u{201c}Port the settings parser\u{201d} closed a task, with all 148 tests passing, changing 12 files.",
    "In \u{201c}web-app\u{201d}, \u{201c}Release checks\u{201d} had its pull request merged, with all 64 tests passing, changing 10 files.",
    "\u{201c}Account 2\u{201d} is out of usage: \u{201c}Billing webhooks\u{201d} reached its usage limit.",
];

/// (a) Repetition: a day whose sentences share one clause of eight words
/// or more (names and numbers taken out) in more than 30% of them fails;
/// the sentences of the rework's shapes pass.
#[test]
fn a_day_of_one_formula_fails_the_repetition_check() {
    let before: Vec<String> = CASE_8_BEFORE.iter().map(|t| (*t).to_owned()).collect();
    let (clause, n) = repeated(&before).unwrap();
    assert_eq!(clause, "with all _ tests passing changing _ files");
    assert_eq!(n, 9, "9 of 20");
    let after: Vec<String> = [
        "Since 8:10 AM, 2 of your sessions moved forward in \u{201c}Account 1\u{201d} and \u{201c}Account 3\u{201d}: one finished and one closed a task.",
        "\u{201c}Docs search\u{201d} is done in \u{201c}docs\u{201d}, with 2 files changed and all 40 tests passing.",
        "\u{201c}Release checks\u{201d} in \u{201c}web-app\u{201d} closed a task.",
        "Over in \u{201c}web-app\u{201d}, \u{201c}Fix the login redirect\u{201d} closed a task.",
        "\u{201c}Port the settings parser\u{201d} in \u{201c}api\u{201d} stopped with an error.",
        "\u{201c}Cart endpoints\u{201d} restarted after a crash in \u{201c}api\u{201d}.",
        "In \u{201c}web-app\u{201d}, \u{201c}Fix the login redirect\u{201d} finished, with all 212 tests passing and 2 files changed.",
        "\u{201c}Fix the login redirect\u{201d} is waiting on your answer.",
        "\u{201c}Billing webhooks\u{201d} reached its usage limit in \u{201c}api\u{201d}.",
        "Merged: \u{201c}Release checks\u{201d} had its pull request merged, with all 64 tests passing and 10 files changed.",
    ]
    .iter()
    .map(|t| (*t).to_owned())
    .collect();
    assert_eq!(repeated(&after), None, "{:?}", most_repeated(&after));
}

/// (b) Progress honesty: a session that needs the user, counted as moved
/// forward or told as "closed a task" alone, fails; named in its state,
/// it passes.
#[test]
fn a_session_that_needs_you_is_never_told_as_progress_alone() {
    // Case 8 at 6:00 PM: the failed parser counted as moved forward.
    assert_eq!(
        unnamed_need(CASE_8_BEFORE[16], &["failed", "working"]),
        Some("failed")
    );
    assert_eq!(unnamed_need(CASE_8_BEFORE[17], &["failed"]), Some("failed"));
    // Case 9 at 6:19 PM: the login redirect asks, and its line said only
    // that it closed a task.
    let asks = "\u{201c}Fix the login redirect\u{201d} in \u{201c}web-app\u{201d} closed a task, with all 212 tests passing, changing 2 files.";
    assert_eq!(unnamed_need(asks, &["asks"]), Some("asks"));
    for (text, state) in [
        (
            "In \u{201c}api\u{201d}, \u{201c}Port the settings parser\u{201d} closed a task and is now stopped with an error.",
            "failed",
        ),
        (
            "\u{201c}Fix the login redirect\u{201d} closed a task, but now it is waiting on your answer.",
            "asks",
        ),
        (
            "\u{201c}Billing webhooks\u{201d} closed its task and is now at its usage limit.",
            "limit",
        ),
    ] {
        assert_eq!(unnamed_need(text, &[state, "working"]), None, "{text}");
    }
}

/// Case 8's posted sentences after the facts-first rework (7fea53cf7):
/// varied clauses, but 11 of 19 start "In “…”," and 3 "Over in".
const CASE_8_FACTS_FIRST: [&str; 19] = [
    "Since 8:10 AM, 2 sessions moved forward across \u{201c}Account 1\u{201d} and \u{201c}Account 3\u{201d}: 1 finished and 1 closed a task.",
    "In \u{201c}api\u{201d}, \u{201c}Port the settings parser\u{201d} closed a task.",
    "In \u{201c}docs\u{201d}, \u{201c}Docs search\u{201d} finished with 2 files changed and all 40 tests passing.",
    "In \u{201c}web-app\u{201d}, \u{201c}Release checks\u{201d} closed a task.",
    "In \u{201c}web-app\u{201d}, \u{201c}Fix the login redirect\u{201d} closed a task.",
    "\u{201c}Port the settings parser\u{201d} in \u{201c}api\u{201d} stopped with an error.",
    "In \u{201c}api\u{201d}, \u{201c}Cart endpoints\u{201d} closed a task.",
    "\u{201c}Cart endpoints\u{201d} in \u{201c}api\u{201d} restarted after a crash.",
    "Two sessions in \u{201c}Account 1\u{201d} and \u{201c}Account 3\u{201d} moved forward, with one finished and one task closed, and one still needs your input.",
    "In \u{201c}web-app\u{201d}, the \u{201c}Fix the login redirect\u{201d} session finished after changing two files and passing all 212 tests.",
    "In \u{201c}docs\u{201d}, \u{201c}Docs search\u{201d} closed a task.",
    "In \u{201c}docs\u{201d}, \u{201c}Weekly notes\u{201d} closed a task.",
    "In \u{201c}web-app\u{201d}, \u{201c}Fix the login redirect\u{201d} is waiting on you with a question.",
    "In \u{201c}web-app\u{201d}, \u{201c}Release checks\u{201d} closed a task.",
    "Over in \u{201c}api\u{201d}, \u{201c}Billing webhooks\u{201d} reached its usage limit.",
    "Over in \u{201c}api\u{201d}, \u{201c}Billing webhooks\u{201d} closed a task and is now at its usage limit.",
    "In \u{201c}api\u{201d}, \u{201c}Port the settings parser\u{201d} closed a task and is now stopped with an error.",
    "Over in \u{201c}web-app\u{201d}, \u{201c}Release checks\u{201d} had its pull request merged and all 64 tests passed.",
    "\u{201c}Account 2\u{201d} is out of usage: \u{201c}Billing webhooks\u{201d} reached its usage limit.",
];

/// (a) Repetition, its openers: a day where more than 25% of the
/// sentences start with the same two words (names and numbers taken out)
/// fails; the same day turned by leads passes.
#[test]
fn a_day_of_one_opener_fails_the_opener_check() {
    let day: Vec<String> = CASE_8_FACTS_FIRST.iter().map(|t| (*t).to_owned()).collect();
    assert_eq!(opener_overused(&day), Some(("in _".to_owned(), 11)));
    assert_eq!(openers(&day)[1], ("over in".to_owned(), 3));
    let turned: Vec<String> = [
        "Since 8:10 AM, 2 sessions moved forward: 1 finished and 1 closed a task.",
        "\u{201c}Port the settings parser\u{201d} closed a task in \u{201c}api\u{201d}.",
        "With all 40 tests passing and 2 files changed, \u{201c}Docs search\u{201d} finished in \u{201c}docs\u{201d}.",
        "In \u{201c}web-app\u{201d}, \u{201c}Release checks\u{201d} closed a task.",
        "\u{201c}Fix the login redirect\u{201d} in \u{201c}web-app\u{201d} closed a task.",
        "In \u{201c}api\u{201d}, \u{201c}Port the settings parser\u{201d} stopped with an error.",
        "\u{201c}Cart endpoints\u{201d} restarted after a crash in \u{201c}api\u{201d}.",
        "All 212 tests passed as \u{201c}Fix the login redirect\u{201d} finished in \u{201c}web-app\u{201d}.",
    ]
    .iter()
    .map(|t| (*t).to_owned())
    .collect();
    assert_eq!(opener_overused(&turned), None, "{:?}", openers(&turned));
}

/// 0.5.7 (D-175, the coordinator's away case): the user leaves the Mac at
/// 9:30 AM and comes back at 5:30 PM while the agents work on: the three
/// Important events, the 1:00 PM time of day, two sessions finishing and
/// a merge all fall in the absence. Nothing is written for no one; on the
/// return one report, at once, covers the whole absence (its window opens
/// where the last report before it closed), cites the records that
/// changed while the user was away, and is not followed by a second one
/// slicing the same span.
#[test]
fn coming_back_after_hours_away_is_one_report_spanning_the_absence() {
    use crate::features::digest::scheduler::MIN_GAP_MS;
    let storage = Storage::open_in_memory().unwrap();
    let (from, back) = (9 * 60 + 30, 17 * 60 + 30);
    let day = Day {
        away: Some((from, back)),
        ..Day::default()
    };
    let made = replay(&storage, &Example, &day);
    let times: Vec<i64> = made.iter().map(hhmm).collect();
    assert!(
        !times.iter().any(|t| (from..back).contains(t)),
        "nothing written while away: {times:?}"
    );
    let before = made.iter().rfind(|m| hhmm(m) < from);
    let report = made
        .iter()
        .find(|m| hhmm(m) >= back)
        .expect("a report on the return");
    assert_eq!(hhmm(report), back, "at once on the return: {times:?}");
    // Its trigger is the earliest that fired meanwhile (the 1:00 PM time
    // of day, an Important event or the return itself): any is one report.
    // The whole absence, from where the last report closed.
    let start = before.map_or(DAY + 7 * HOUR, |m| m.seed.due.end_ms);
    assert_eq!(report.seed.due.start_ms, start, "the window isn't cut");
    assert!(report.seed.due.start_ms <= DAY + from * MIN);
    // Every agent that did something while away is in it.
    let away_agents: std::collections::BTreeSet<&str> = timeline()
        .into_iter()
        .filter(|(m, ..)| (from..back).contains(m))
        .map(|(_, i, _)| AGENTS[i].0)
        .collect();
    for agent in &away_agents {
        assert!(
            report.seed.due.agents.iter().any(|a| a == agent),
            "{agent} changed while away and is in the report"
        );
    }
    // Posted, and it cites the away period's records: the failure at
    // 10:40, the question at 2:10 PM, the Account out at 3:05 PM.
    assert!(
        matches!(report.written, Written::Posted(_)),
        "{:?}",
        report.written
    );
    let cited = cited_states(&storage, &report.id).unwrap();
    for (agent, state) in [("a1", "failed"), ("a2", "asks"), ("a7", "limit")] {
        assert!(
            cited.iter().any(|(id, s)| id == agent && s == state),
            "{agent} cited as {state}: {cited:?}"
        );
    }
    assert!(cites_outside(&storage, &made).is_empty());
    // One report, not a dozen: the next waits the usual gap at least.
    if let Some(next) = made.iter().find(|m| hhmm(m) > back) {
        assert!(
            next.seed.due.end_ms - report.seed.due.end_ms >= MIN_GAP_MS,
            "a second report slicing the return: {times:?}"
        );
    }
    let in_span = made
        .iter()
        .filter(|m| (from..=back).contains(&hhmm(m)))
        .count();
    assert_eq!(in_span, 1, "{times:?}");
}
