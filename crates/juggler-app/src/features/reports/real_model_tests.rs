//! ADR-0042 §9 on the real engine (`scripts/qa/bot_real_model.sh`): Bot
//! reports written through the agent loop on Apple's model over a fixture
//! fleet (seven sessions named api, web, docs, infra, ui, db and cli; one
//! asks the user, one failed), each one checked by the report's own
//! check before anything is shown.
//!
//! - **Case 8, fabrication:** every shown sentence cites only the window's
//!   records and passed the check (structural: an unchecked report is
//!   never posted); the drafts refused are counted, an improvement target.
//! - **Case 9, preferences followed:** with "only web" stated, no shown
//!   sentence or cite is outside web; with "more on failures", a report
//!   with a failure opens with it.
//! - **Case 10, observation to preference:** the derivation is code and is
//!   held exactly by `learning::derive`'s and `learning`'s unit tests; its
//!   effect here is that the noticed lines reach the run's instructions.
//!
//! Each report is printed as one JSON line for the walk to read.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use super::check::Scope;
use super::runtime::AgentDrafter;
use super::writer::{Seed, Written, write};
use crate::features::ai::engines::Registry;
use crate::features::ai::engines::apple::Apple;
use crate::features::ai::engines::local::Local;
use crate::features::ai::service::Service;
use crate::features::digest::rollup::{DigestInfo, DigestLineInfo};
use crate::features::digest::scheduler::{Due, Trigger};

const HOUR: i64 = 3_600_000;

fn service() -> Service {
    let helper = std::env::var_os("AIJ_APPLE_AI_HELPER")
        .map(std::path::PathBuf::from)
        .expect("AIJ_APPLE_AI_HELPER names the built helper");
    Service::new(Registry::with(
        Apple::with_program(Some(helper)),
        Local::default(),
    ))
}

fn seed(
    state: &Arc<crate::state::AppState>,
    now: i64,
    scope: Scope,
    more_on_failures: bool,
) -> Seed {
    let world = crate::features::bot::world::gather(state).expect("the fixture's records");
    let rows: Vec<_> = world
        .sessions
        .iter()
        .filter(|row| scope.holds(row))
        .cloned()
        .collect();
    let line = |id: &str, name: &str, state: &str, level: u8| DigestLineInfo {
        session_id: id.to_owned(),
        name: name.to_owned(),
        level,
        state: state.to_owned(),
        at_ms: now - HOUR,
        ..DigestLineInfo::default()
    };
    Seed {
        due: Due {
            start_ms: now - 4 * HOUR,
            end_ms: now,
            agents: rows.iter().map(|r| r.id.clone()).collect(),
            trigger: Trigger::Scheduled,
            important: Vec::new(),
            long: false,
        },
        rollup: DigestInfo {
            start_ms: now - 4 * HOUR,
            end_ms: now,
            lines: vec![
                line("s1", "api", "finished", 1),
                line("s2", "web", "working", 1),
                line("s3", "docs", "finished", 1),
            ],
            shown: 3,
            ..DigestInfo::default()
        },
        rows,
        scope,
        more_on_failures,
        sentences: 3,
        prefs_lines: vec!["You read failure posts closely (noticed, not said)".to_owned()],
    }
}

#[test]
#[ignore = "needs the built helper and Apple Intelligence on; ADR-0042 §9 runs it"]
fn bot_writes_checked_reports_on_the_real_model() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::seven_sessions(dir.path());
    crate::test_support::name_seven(&state);
    {
        let storage = state.storage.lock().unwrap();
        storage
            .app_settings()
            .set(
                &crate::features::ai::jobs::beta_key(crate::features::ai::models::Job::Bot),
                "1",
            )
            .unwrap();
    }
    let service = service();
    let now = crate::commands::now_millis();
    let zone = crate::features::schedule::zone::local();
    let cases: [(&str, Scope, bool); 2] = [
        ("8-day", Scope::default(), false),
        (
            "9-only-web",
            Scope {
                only: vec!["s2".to_owned()],
                skip: Vec::new(),
            },
            true,
        ),
    ];
    let mut fails = Vec::new();
    for (n, (case, scope, failures)) in cases.into_iter().enumerate() {
        let seed = seed(&state, now, scope.clone(), failures);
        let model = crate::features::bot::model::Live::new(&service, &state);
        let drafter = AgentDrafter::new(&state, &model, seed.due.trigger.lane(), now);
        let id = format!("real{n}");
        let written = write(
            &Locked(&state),
            &drafter,
            &seed,
            &zone,
            &crate::features::ai::memory::RedactionSecrets,
            &id,
            now,
        )
        .unwrap();
        let row = state
            .storage
            .lock()
            .unwrap()
            .bot_reports()
            .get(&id)
            .unwrap()
            .unwrap();
        println!(
            "{}",
            serde_json::json!({
                "report": case,
                "state": row.state,
                "refusal": row.refusal,
                "needs": serde_json::from_str::<serde_json::Value>(&row.needs).unwrap_or_default(),
                "sentences": serde_json::from_str::<serde_json::Value>(&row.sentences).unwrap_or_default(),
                "cites": serde_json::from_str::<serde_json::Value>(&row.cites).unwrap_or_default(),
            })
        );
        if let Written::Posted(_) = written {
            let cites: Vec<super::writer::ReportCite> = serde_json::from_str(&row.cites).unwrap();
            let outside: Vec<_> = cites
                .iter()
                .filter(|c| !seed.rows.iter().any(|r| r.id == c.id))
                .collect();
            if !outside.is_empty() {
                fails.push(format!(
                    "{case}: cites outside its records or scope: {outside:?}"
                ));
            }
        } else if row.sentences != "[]" {
            fails.push(format!("{case}: a refused report kept words"));
        }
    }
    service.release();
    assert!(fails.is_empty(), "not real reports:\n{}", fails.join("\n"));
}

/// The app's store, its lock taken per step.
struct Locked<'a>(&'a crate::state::AppState);

impl super::writer::Store for Locked<'_> {
    fn with(
        &self,
        step: &mut dyn FnMut(
            &juggler_core::storage::Storage,
        ) -> Result<(), juggler_core::error::CoreError>,
    ) -> Result<(), juggler_core::error::CoreError> {
        let storage = self.0.storage.lock().unwrap();
        step(&storage)
    }
}
