//! ADR-0042 §9 on the real engine, through the route reports take at run
//! time since 0.5.6: Bot's agent loop ([`super::runtime::AgentDrafter`]),
//! not the single-shot writer the other real-model case drives. Found on
//! Dev (0.5.7, item 1): the loop's drafts were refused by the report's
//! check (`no_refs`, `claim`) and no model-written report posted.
//!
//! The one-day synthetic fleet ([`super::fleet`]), replayed through the
//! real triggers; each draft printed with its sentences, the records each
//! cites and the check's verdict, each report as one JSON line, and the
//! count of reports the model wrote against those code wrote (D-182's
//! fallback). The gate: at least half the reports with news are the
//! model's own.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::print_stdout,
    reason = "a test: a failed step fails the test; it prints each draft"
)]

use std::cell::RefCell;

use juggler_core::storage::Storage;

use super::fleet::{Day, replay};
use super::runtime::AgentDrafter;
use super::writer::{Draft, Drafted, Drafter, Seed, Written};
use crate::features::ai::broker::Lane;

/// The loop's drafter at each window's end, as the runtime drafts it,
/// keeping each draft for the reader.
struct Kept<'a> {
    state: &'a std::sync::Arc<crate::state::AppState>,
    model: &'a dyn crate::features::bot::model::BotModel,
    drafts: RefCell<Vec<Draft>>,
    /// Each draft's window end and route.
    routes: RefCell<Vec<(i64, super::runtime::Route)>>,
}

impl Drafter for Kept<'_> {
    fn draft(&self, seed: &Seed, told: Option<&str>) -> Drafted {
        let (drafted, route) =
            AgentDrafter::new(self.state, self.model, Lane::Background, seed.due.end_ms)
                .in_zone(jiff::tz::TimeZone::UTC)
                .routed(seed, told);
        self.routes.borrow_mut().push((seed.due.end_ms, route));
        if let Drafted::Draft(draft) = &drafted {
            self.drafts.borrow_mut().push(draft.clone());
        }
        drafted
    }
}

fn print_drafts(drafts: &[Draft]) {
    for (n, draft) in drafts.iter().enumerate() {
        println!(
            "draft {n}: {} sentences, unchecked {}",
            draft.sentences.len(),
            draft.unchecked
        );
        for sentence in &draft.sentences {
            let rows: Vec<String> = sentence
                .rows
                .iter()
                .map(|row| format!("{}:{:?}", row.id, row.state))
                .collect();
            println!("  - {:?} cites {rows:?}", sentence.text);
        }
    }
}

/// How many posted reports the model wrote, and how many code wrote.
fn authors(storage: &Storage, made: &[super::fleet::Made]) -> (usize, usize) {
    let mut model = 0;
    let mut code = 0;
    for m in made {
        if !matches!(m.written, Written::Posted(_)) {
            continue;
        }
        let row = storage.bot_reports().get(&m.id).unwrap().unwrap();
        if row.engine.is_some() {
            model += 1;
        } else {
            code += 1;
        }
        println!(
            "{}",
            serde_json::json!({
                "id": m.id,
                "by": if row.engine.is_some() { "model" } else { "code" },
                "sentences": serde_json::from_str::<serde_json::Value>(&row.sentences).unwrap(),
            })
        );
    }
    (model, code)
}

#[test]
#[ignore = "needs the built helper and Apple Intelligence on; scripts/qa/bot_real_model.sh runs it"]
fn bot_writes_reports_through_the_loop_on_the_real_model() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().join("data"));
    crate::features::bot::real_model_tests::beta_on(&state.storage.lock().unwrap());
    let service = crate::features::bot::real_model_tests::service();
    let model = crate::features::bot::model::Live::new(&service, &state);
    let storage = Storage::open_in_memory().unwrap();
    let kept = Kept {
        state: &state,
        model: &model,
        drafts: RefCell::new(Vec::new()),
        routes: RefCell::new(Vec::new()),
    };
    let made = replay(&storage, &kept, &Day::default());
    print_drafts(&kept.drafts.borrow());
    for event in storage.ai_log().read(None, 0, 500).unwrap() {
        if event.verb == "refused" {
            println!("refused: {}", event.payload);
        }
    }
    let refused = made
        .iter()
        .filter(|m| !matches!(m.written, Written::Posted(_) | Written::Nothing))
        .count();
    let (by_model, by_code) = authors(&storage, &made);
    // 0.5.7: each posted report's route, so the retry never hides a loop
    // that gives nothing; and what the loop gave on every first try.
    let routes = kept.routes.borrow();
    let mut by_route: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for m in made
        .iter()
        .filter(|m| matches!(m.written, Written::Posted(_)))
    {
        let engine = storage.bot_reports().get(&m.id).unwrap().unwrap().engine;
        let route = if engine.is_none() {
            "code"
        } else {
            routes
                .iter()
                .rev()
                .find(|(end, _)| *end == m.seed.due.end_ms)
                .map_or("?", |(_, r)| r.route)
        };
        *by_route.entry(route).or_default() += 1;
    }
    let mut looped: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for (_, r) in routes.iter().filter(|(_, r)| r.looped != "none") {
        *looped.entry(r.looped).or_default() += 1;
    }
    println!("routes of posted reports: {by_route:?}; the loop on first tries: {looped:?}");
    println!(
        "loop: windows {}, by model {by_model}, by code {by_code}, refused {refused}",
        made.len()
    );
    assert!(
        by_model * 2 >= by_model + by_code + refused,
        "the model wrote {by_model} of {} reports with news",
        by_model + by_code + refused
    );
}
