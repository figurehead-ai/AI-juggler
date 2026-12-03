#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use super::*;
use crate::features::bot::dto::BotLang;
use crate::features::reports::check::Sentence;
use crate::features::reports::writer::{Draft, Drafted};

/// A drafter that writes the sentence Bot's own example would: true of
/// the records by construction (the triggers are what is tested here).
pub(crate) struct Example;

impl Drafter for Example {
    fn draft(&self, seed: &Seed, _told: Option<&str>) -> Drafted {
        let rows = crate::features::reports::single::records(seed);
        let sentences = crate::features::bot::written::example(&rows, BotLang::En)
            .map(|(text, cites)| {
                vec![Sentence {
                    text,
                    rows: cites
                        .iter()
                        .map(|n| rows[usize::try_from(*n).unwrap() - 1].clone())
                        .collect(),
                }]
            })
            .unwrap_or_default();
        Drafted::Draft(Draft {
            sentences,
            records_checked: u32::try_from(rows.len()).unwrap(),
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
    for (agent, at) in [
        ("a1", 10 * 60 + 40),
        ("a2", 14 * 60 + 10),
        ("a7", 15 * 60 + 5),
    ] {
        let next = made.iter().find(|m| hhmm(m) >= at).unwrap();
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
    assert!(posted > made.len() / 2, "{posted} of {}", made.len());
    assert!(cites_outside(&storage, &made).is_empty());
}

/// §9 case 9's rules in code: "only web-app" and "no reports before 9".
#[test]
fn the_preferences_hold_over_the_day() {
    let storage = Storage::open_in_memory().unwrap();
    let day = Day {
        scope: Scope {
            only: vec!["p-web".to_owned()],
            skip: Vec::new(),
        },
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
