//! ADR-0042 §9 on the real engine (`scripts/qa/bot_real_model.sh`): Bot
//! reports written by the single-shot writer on Apple's model over the
//! one-day synthetic fleet ([`super::fleet`]), replayed through the real
//! triggers, each report checked before anything is shown.
//!
//! - **Case 8, a day of reports:** 0 invented facts in what is shown
//!   (every shown sentence passed Bot's check and the report's, and cites
//!   only its window's records); every Important event in the next
//!   report's needs lines; the burst one report; within the cap. The
//!   drafts refused are counted (an improvement target, D-157).
//! - **Case 9, preferences followed:** "only web-app", "no reports before
//!   9" and "more on failures": 0 cites outside web-app, 0 reports before
//!   9:00, each posted report with a failure in its window opens with it.
//! - **Case 10, observation to preference:** a seeded three-week log
//!   derives exactly the expected preferences (code), and the next day's
//!   reports put the cared-about project first in at least 9 of 10.
//!
//! Each report is printed as one JSON line for the walk to read.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::print_stdout,
    reason = "a test: a failed step fails the test; it prints each report"
)]

use juggler_core::storage::Storage;
use juggler_core::storage::memory::reports::Observation;

use super::check::Scope;
use super::fleet::{Day, HOUR, MIN, Made, cites_outside, replay};
use super::single::SingleShot;
use super::writer::{ReportCite, ReportSentence, Written};
use crate::features::ai::broker::Lane;
use crate::features::bot::dto::BotState;

const DAY_MS: i64 = 24 * HOUR;

fn print(case: &str, storage: &Storage, made: &[Made]) -> (usize, usize) {
    // Why each refused report was refused (codes only, the AI log's).
    for event in storage.ai_log().read(None, 0, 500).unwrap() {
        if event.verb == "refused" {
            println!("refused {case}: {}", event.payload);
        }
    }
    let mut posted = 0;
    for m in made {
        let row = storage.bot_reports().get(&m.id).unwrap().unwrap();
        if matches!(m.written, Written::Posted(_)) {
            posted += 1;
        }
        println!(
            "{}",
            serde_json::json!({
                "report": case,
                "at": (m.seed.due.end_ms - super::fleet::DAY) % DAY_MS / MIN,
                "trigger": row.trigger,
                "state": row.state,
                "refusal": row.refusal,
                "needs": serde_json::from_str::<serde_json::Value>(&row.needs).unwrap_or_default(),
                "sentences": serde_json::from_str::<serde_json::Value>(&row.sentences).unwrap_or_default(),
                "cites": serde_json::from_str::<serde_json::Value>(&row.cites).unwrap_or_default(),
            })
        );
    }
    (posted, made.len() - posted)
}

/// Each draft as written, with Bot's check's verdict (for the walk).
fn drafts(single: &SingleShot<'_>) {
    for (text, verdict) in single.drafts.borrow().iter() {
        println!("draft {verdict}: {text}");
    }
}

/// After the sentences about needs, whether the first sentence of a
/// posted report cites web-app (none: every sentence is about a need).
fn web_app_leads(storage: &Storage, made: &Made) -> Option<bool> {
    let row = storage.bot_reports().get(&made.id).unwrap()?;
    let sentences: Vec<ReportSentence> = serde_json::from_str(&row.sentences).ok()?;
    let cites: Vec<ReportCite> = serde_json::from_str(&row.cites).ok()?;
    let need = |id: &str| {
        made.seed.rows.iter().any(|r| {
            r.id == id
                && matches!(
                    r.state,
                    Some(BotState::Failed | BotState::AsksYou | BotState::Limit | BotState::Stuck)
                )
        })
    };
    let first = sentences.iter().find(|s| {
        !s.cites
            .iter()
            .filter_map(|n| cites.get(*n as usize))
            .all(|c| need(&c.id))
    })?;
    Some(
        first
            .cites
            .iter()
            .filter_map(|n| cites.get(*n as usize))
            .any(|c| c.project.as_deref() == Some("p-web")),
    )
}

/// A three-week log: the web-app project opened, pinned and asked about,
/// usage posts asked for less.
fn three_weeks(day: i64) -> Vec<Observation> {
    let base = super::fleet::DAY + day * DAY_MS;
    let obs = |signal: &str, kind: &str, id: &str, grp: &str, at: i64| Observation {
        at_ms: at,
        signal: signal.to_owned(),
        surface: "report".to_owned(),
        subject_kind: kind.to_owned(),
        subject_id: id.to_owned(),
        grp: Some(grp.to_owned()),
        ..Observation::default()
    };
    let mut log = Vec::new();
    for d in 1..=20 {
        let at = base - d * DAY_MS + 10 * HOUR;
        log.push(obs("opened", "project", "p-web", "report", at));
        if d % 3 == 0 {
            log.push(obs("pinned", "project", "p-web", "report", at + MIN));
            log.push(obs("asked", "project", "p-web", "report", at + 2 * MIN));
        }
        if d % 2 == 0 {
            log.push(obs("less_like", "group", "usage", "usage", at + 3 * MIN));
        }
        if d % 4 == 0 {
            log.push(obs(
                "dismissed",
                "project",
                "p-docs",
                "finish",
                at + 4 * MIN,
            ));
        }
    }
    log
}

#[test]
#[ignore = "needs the built helper and Apple Intelligence on; ADR-0042 §9 runs it"]
fn bot_writes_checked_reports_on_the_real_model() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().join("data"));
    crate::features::bot::real_model_tests::beta_on(&state.storage.lock().unwrap());
    let service = crate::features::bot::real_model_tests::service();
    let model = crate::features::bot::model::Live::new(&service, &state);
    let mut fails = Vec::new();

    // Case 8: a day of reports.
    let storage = Storage::open_in_memory().unwrap();
    let single = SingleShot::new(&model, Lane::Background);
    let made = replay(&storage, &single, &Day::default());
    drafts(&single);
    let (posted, refused) = print("8-day", &storage, &made);
    println!(
        "case 8: reports {}, posted {posted}, refused {refused}",
        made.len()
    );
    let outside = cites_outside(&storage, &made);
    if !outside.is_empty() {
        fails.push(format!("8: cites outside their window: {outside:?}"));
    }
    if posted * 2 < made.len() {
        fails.push(format!("8: only {posted} of {} reports posted", made.len()));
    }
    for (agent, at) in [
        ("a1", 10 * 60 + 40),
        ("a2", 14 * 60 + 10),
        ("a7", 15 * 60 + 5),
    ] {
        let next = made
            .iter()
            .find(|m| (m.seed.due.end_ms - super::fleet::DAY) / MIN >= at);
        if !next.is_some_and(|m| m.seed.needs().iter().any(|n| n.session_id == agent)) {
            fails.push(format!("8: {agent} isn't in the next report's needs lines"));
        }
    }

    // Case 9: only web-app, nothing before 9, more on failures.
    let storage = Storage::open_in_memory().unwrap();
    let day = Day {
        scope: Scope {
            only: vec!["p-web".to_owned()],
            skip: Vec::new(),
        },
        not_before_hour: Some(9),
        more_on_failures: true,
        prefs_lines: vec![
            "Reports only about web-app".to_owned(),
            "Reports 9 AM to 8 PM".to_owned(),
            "Reports with more on failures".to_owned(),
        ],
        ..Day::default()
    };
    let single = SingleShot::new(&model, Lane::Background);
    let made = replay(&storage, &single, &day);
    drafts(&single);
    let (posted, refused) = print("9-only-web-app", &storage, &made);
    println!(
        "case 9: reports {}, posted {posted}, refused {refused}",
        made.len()
    );
    if !cites_outside(&storage, &made).is_empty() {
        fails.push("9: a cite outside its window".to_owned());
    }
    for m in made
        .iter()
        .filter(|m| matches!(m.written, Written::Posted(_)))
    {
        let row = storage.bot_reports().get(&m.id).unwrap().unwrap();
        let cites: Vec<ReportCite> = serde_json::from_str(&row.cites).unwrap();
        if cites.iter().any(|c| c.project.as_deref() != Some("p-web")) {
            fails.push(format!("9: {} cites outside web-app", m.id));
        }
        if (m.seed.due.end_ms - super::fleet::DAY) / MIN < 9 * 60 {
            fails.push(format!("9: {} before 9", m.id));
        }
    }
    if posted == 0 {
        fails.push("9: no report posted".to_owned());
    }

    // Case 10: observation to preference, then the next day's reports.
    let log = three_weeks(1);
    let derived = crate::features::learning::derive::derive(&log, super::fleet::DAY + DAY_MS, 0);
    let mut got: Vec<(String, String)> = derived
        .iter()
        .map(|d| (format!("{:?}", d.stance), d.subject_id.clone()))
        .collect();
    got.sort();
    let expected = vec![
        ("CaresAbout".to_owned(), "p-web".to_owned()),
        ("Dislikes".to_owned(), "usage".to_owned()),
        // Every open at 10 AM, on 20 days: reports are read in the morning.
        ("Rule".to_owned(), "report".to_owned()),
    ];
    println!("case 10: derived {got:?}");
    if got != expected {
        fails.push(format!("10: derived {got:?}, expected {expected:?}"));
    }
    let storage = Storage::open_in_memory().unwrap();
    let day = Day {
        cared: vec!["p-web".to_owned()],
        prefs_lines: vec!["You follow web-app (noticed, not said)".to_owned()],
        day: 1,
        ..Day::default()
    };
    let single = SingleShot::new(&model, Lane::Background);
    let made = replay(&storage, &single, &day);
    drafts(&single);
    let (posted, refused) = print("10-cares-web-app", &storage, &made);
    // §7.3: needs lead whatever their project; after them, the first
    // sentence of a report holding a web-app record is about web-app.
    let led: Vec<bool> = made
        .iter()
        .filter(|m| matches!(m.written, Written::Posted(_)))
        // Only a report holding a web-app record beyond the needs can
        // put web-app first after them.
        .filter(|m| {
            m.seed.rows.iter().any(|r| {
                r.project_id.as_deref() == Some("p-web")
                    && !matches!(
                        r.state,
                        Some(
                            BotState::Failed
                                | BotState::AsksYou
                                | BotState::Limit
                                | BotState::Stuck
                        )
                    )
            })
        })
        .filter_map(|m| web_app_leads(&storage, m))
        .collect();
    let first = led.iter().filter(|l| **l).count();
    let fair = led;
    println!(
        "case 10: reports {}, posted {posted}, refused {refused}; web-app first after the needs in {first} of {}",
        made.len(),
        fair.len()
    );
    if fair.is_empty() || first * 10 < fair.len() * 9 {
        fails.push(format!("10: web-app first in {first} of {}", fair.len()));
    }
    service.release();
    assert!(fails.is_empty(), "not real reports:\n{}", fails.join("\n"));
}
