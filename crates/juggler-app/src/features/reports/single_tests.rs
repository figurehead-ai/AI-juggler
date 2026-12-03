#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use jiff::tz::TimeZone;
use juggler_core::storage::Storage;

use super::*;
use crate::features::ai::memory::RedactionSecrets;
use crate::features::bot::dto::BotRowKind;
use crate::features::bot::fake::Fake;
use crate::features::bot::world::tests_support::row;
use crate::features::digest::rollup::DigestInfo;
use crate::features::digest::scheduler::{Due, Trigger};
use crate::features::reports::check::Scope;
use crate::features::reports::writer::{Written, write};

const HOUR: i64 = 3_600_000;
const DAY: i64 = 100 * 24 * HOUR;

fn session(name: &str, state: BotState, project: &str) -> Row {
    let mut r = row(BotRowKind::Session, name, Some(state));
    r.project_id = Some(project.to_owned());
    r
}

fn seed(rows: Vec<Row>, cared: Vec<String>) -> Seed {
    Seed {
        due: Due {
            start_ms: DAY + 9 * HOUR,
            end_ms: DAY + 13 * HOUR,
            agents: rows.iter().map(|r| r.id.clone()).collect(),
            trigger: Trigger::Scheduled,
            important: Vec::new(),
            long: false,
        },
        rollup: DigestInfo::default(),
        rows,
        scope: Scope::default(),
        more_on_failures: false,
        sentences: 3,
        prefs_lines: vec!["Reports only about web-app".to_owned()],
        cared,
        digest_subject: None,
        folders: std::collections::HashMap::new(),
    }
}

/// The records lead with what needs the user, then the cared-about
/// project's, at most eight.
#[test]
fn the_records_lead_with_needs_then_the_cared_about_project() {
    let mut rows: Vec<Row> = (0..10)
        .map(|i| session(&format!("docs-{i}"), BotState::Working, "docs"))
        .collect();
    rows.push(session("web-login", BotState::Finished, "web-app"));
    rows.push(session("api-fix", BotState::AsksYou, "api"));
    let picked = records(&seed(rows, vec!["web-app".to_owned()]));
    assert_eq!(picked.len(), RECORDS_MAX);
    assert_eq!(picked[0].title, "api-fix", "a need leads");
    assert_eq!(
        picked[1].title, "web-login",
        "then the project the user follows"
    );
}

/// One call a draft, in the report's lane, within lanes 3 and 4's output
/// cap.
#[test]
fn one_call_writes_a_checked_cited_report() {
    let storage = Storage::open_in_memory().unwrap();
    let rows = vec![
        session("api", BotState::Finished, "api"),
        session("web", BotState::Working, "web-app"),
    ];
    let fake = Fake::with(Box::new(|_| {
        Ok(
            r#"{"sentences":[{"text":"“api” finished and “web” is working.","records":[1,2]}]}"#
                .to_owned(),
        )
    }));
    let drafter = SingleShot::new(&fake, Lane::Background);
    let written = write(
        &storage,
        &drafter,
        &seed(rows, Vec::new()),
        &TimeZone::UTC,
        &RedactionSecrets,
        "r1",
        DAY + 13 * HOUR,
    )
    .unwrap();
    assert_eq!(written, Written::Posted("r1".into()));
    assert_eq!(fake.calls.get(), 1);
    assert_eq!(*fake.lanes.borrow(), [Some(Lane::Background)]);
    let request = &fake.requests.borrow()[0];
    assert!(request.max_tokens <= BG_OUTPUT_MAX);
    // The preferences are applied by code (the scope, the order), never
    // handed to the model as lines it could echo.
    assert!(!request.instructions.contains("Reports only about web-app"));
    assert!(request.instructions.contains("one record to a sentence"));
    let kept = storage.bot_reports().get("r1").unwrap().unwrap();
    assert!(kept.sentences.contains("finished"), "{}", kept.sentences);
    assert!(kept.cites.contains("\"api\"") && kept.cites.contains("\"web\""));
}

/// A draft Bot's check refuses (a state the records don't hold) is
/// retried once with the reasons; refused again, nothing is posted.
#[test]
fn a_draft_that_fails_is_retried_once_then_refused() {
    let storage = Storage::open_in_memory().unwrap();
    let rows = vec![session("api", BotState::Working, "api")];
    let fake = Fake::with(Box::new(|_| {
        Ok(r#"{"sentences":[{"text":"“api” failed.","records":[1]}]}"#.to_owned())
    }));
    let drafter = SingleShot::new(&fake, Lane::Attention);
    let written = write(
        &storage,
        &drafter,
        &seed(rows, Vec::new()),
        &TimeZone::UTC,
        &RedactionSecrets,
        "r2",
        DAY + 13 * HOUR,
    )
    .unwrap();
    assert_eq!(written, Written::Refused("r2".into(), "check"));
    assert_eq!(fake.calls.get(), 2);
    let retry = &fake.requests.borrow()[1];
    assert!(
        retry.prompt.contains("didn't check out"),
        "{}",
        retry.prompt
    );
    assert_ne!(
        retry.decoding,
        fake.requests.borrow()[0].decoding,
        "sampled"
    );
    let kept = storage.bot_reports().get("r2").unwrap().unwrap();
    assert_eq!(kept.sentences, "[]");
}
