//! A report at run time (ADR-0042 §4): when the trigger state makes a
//! report due and the report job runs (an engine routed for it and Bot's
//! agent loop on), the report is written through the loop
//! ([`AgentDrafter`]) and checked ([`super::writer`]); otherwise the
//! digest's rollup is posted under All as AI Juggler's summary (§3.1),
//! which is what happens while the loop's compiled default is off.
//!
//! The run: a background run's kind (no Draft tools, never started by a
//! model), its goal the app's own words for the window, its steps in lane
//! 4 (lane 3 for an Important report), its first step seeded by code with
//! the window's records (issued as refs) and their facts, so every report
//! starts from the facts the rollup used.

use std::sync::Arc;
use std::time::{Duration, Instant};

use juggler_core::error::CoreError;

use super::check::Sentence;
use super::writer::{Draft, Drafted, Drafter, Seed, Written};
use crate::features::ai::broker::Lane;
use crate::features::ai::engine::Stop;
use crate::features::ai::tools::RefTable;
use crate::features::bot::agent::budget::RunKind;
use crate::features::bot::agent::{Carried, Goal, NoSink, Outcome, RunCx, run_from};
use crate::features::bot::model::BotModel;
use crate::features::digest::rollup::DigestInfo;
use crate::features::digest::scheduler::Due;
use crate::state::AppState;

/// The most work one report run may take (§4.1's budget row: 5 minutes).
pub const RUN_WAIT: Duration = Duration::from_mins(5);

/// Whether reports are written now: Bot's agent loop is on and the report
/// job is routed (the digest's verdict and the user's switch, ADR-0042 §3).
#[must_use]
pub fn writes(state: &AppState) -> bool {
    crate::features::flags::is_on(&crate::features::bot::agent::BOT_AGENT)
        && crate::features::ai::service::route_on(
            crate::features::ai::service::shared(),
            state,
            crate::features::ai::dto::AiJob::Report.job(),
        )
        .is_ok()
}

/// The report run through Bot's agent loop.
pub struct AgentDrafter<'a> {
    state: &'a Arc<AppState>,
    model: &'a dyn BotModel,
    lane: Lane,
    zone: jiff::tz::TimeZone,
    now_ms: i64,
}

impl<'a> AgentDrafter<'a> {
    /// A drafter on `model` for a report in `lane`.
    #[must_use]
    pub fn new(state: &'a Arc<AppState>, model: &'a dyn BotModel, lane: Lane, now_ms: i64) -> Self {
        Self {
            state,
            model,
            lane,
            zone: crate::features::schedule::zone::local(),
            now_ms,
        }
    }
}

/// The window's facts as code writes them for the run's first step: one
/// line per changed agent (its state, turns, tests), needs first.
#[must_use]
pub fn facts_summary(rollup: &DigestInfo) -> String {
    let mut lines = vec![format!(
        "window_facts: {} agents changed, {} quiet",
        rollup.lines.len(),
        rollup.quiet
    )];
    for line in &rollup.lines {
        let mut facts = vec![format!("state {}", line.state)];
        if let Some(turns) = line.turns {
            facts.push(format!("{turns} turns"));
        }
        if let Some(tests) = &line.tests {
            facts.push(format!("tests {tests}"));
        }
        if let Some(files) = line.files {
            facts.push(format!("{files} files changed"));
        }
        if let Some(task) = line.task {
            facts.push(format!("task {task:?}").to_lowercase());
        }
        lines.push(format!("{}: {}", line.session_id, facts.join(", ")));
    }
    lines.join("\n")
}

impl Drafter for AgentDrafter<'_> {
    fn draft(&self, seed: &Seed, told: Option<&str>) -> Drafted {
        let reads = crate::features::bot::tools::app_reads::AppReads::new(self.state, self.now_ms);
        let registry = crate::features::ai::tools::registry::shared();
        let stop = Stop::at(Instant::now() + RUN_WAIT);
        let status = self.model.status();
        let cx = RunCx {
            reads: &reads,
            registry: &registry,
            kind: RunKind::Background,
            lane: Some(self.lane),
            on_device: crate::features::ai::models::Engine::named_on_this_computer(
                status.engine.as_deref(),
            ),
            last_messages: crate::features::conversations::last_messages::enabled(self.state),
            now_ms: self.now_ms,
            stop: &stop,
            user_words: &[],
            drafts: false,
        };
        let mut refs = RefTable::default();
        for row in &seed.rows {
            refs.issue(row);
        }
        let mut question = seed.goal(&self.zone);
        if let Some(told) = told {
            question.push(' ');
            question.push_str(told);
        }
        let goal = Goal {
            question,
            ..Goal::default()
        };
        let carried = Carried {
            refs,
            earlier: vec![facts_summary(&seed.rollup)],
            ..Carried::default()
        };
        let end = run_from(&cx, &goal, self.model, &mut NoSink, carried, None);
        let has_agent_words = end.steps.iter().any(|step| step.untrusted);
        match end.outcome {
            Outcome::Answered(checked) => Drafted::Draft(Draft {
                sentences: checked
                    .parts
                    .iter()
                    .map(|part| Sentence {
                        text: part.text.clone(),
                        rows: part
                            .cites
                            .iter()
                            .filter_map(|n| {
                                checked.rows.get(usize::try_from(*n).ok()?.checked_sub(1)?)
                            })
                            .cloned()
                            .collect(),
                    })
                    .collect(),
                records_checked: end.records_checked,
                model: status.model_id,
                has_agent_words,
                job_id: None,
            }),
            // The loop's own check refused it twice: nothing to show.
            Outcome::Unchecked(_) => Drafted::Draft(Draft::default()),
            Outcome::Budget(_) => Drafted::Failed("budget"),
            _ => Drafted::Failed("engine"),
        }
    }
}

/// Writes the report for `due` through the loop; `true` when one was
/// posted (a refused one leaves its gap line).
pub fn report(state: &Arc<AppState>, due: &Due, rollup: DigestInfo) -> bool {
    let now = crate::commands::now_millis();
    let rows: Vec<crate::features::ai::tools::Row> = crate::features::bot::world::gather(state)
        .map(|world| {
            world
                .sessions
                .into_iter()
                .filter(|row| due.agents.contains(&row.id))
                .collect()
        })
        .unwrap_or_default();
    // §4.2: what code enforces is never left to the model: the stated
    // scope filters the records the run is given.
    let prefs = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| super::prefs::read(&storage).ok())
        .unwrap_or_default();
    let rows: Vec<_> = rows
        .into_iter()
        .filter(|row| prefs.scope.holds(row))
        .collect();
    let mut prefs_lines: Vec<String> = prefs.rows.iter().map(|(_, label)| label.clone()).collect();
    if let Some(noticed) = noticed_lines(state) {
        prefs_lines.extend(noticed);
    }
    let seed = Seed {
        due: due.clone(),
        rollup,
        rows,
        more_on_failures: prefs.more.iter().any(|m| m == "failures"),
        sentences: prefs.sentences(),
        scope: prefs.scope,
        prefs_lines,
    };
    let service = crate::features::ai::service::shared();
    let model = crate::features::bot::model::Live::new(service, state);
    let drafter = AgentDrafter::new(state, &model, due.trigger.lane(), now);
    let id = crate::features::schedule::store::fresh_id(now).replacen("s-", "r", 1);
    let written = super::writer::write(
        &Locked(state),
        &drafter,
        &seed,
        &crate::features::schedule::zone::local(),
        &crate::features::ai::memory::RedactionSecrets,
        &id,
        now,
    )
    .inspect_err(|error| tracing::warn!(%error, "reports: the report wasn't kept"));
    crate::features::notifications::changed(state);
    matches!(written, Ok(Written::Posted(_)))
}

/// The top observed preferences (Clear pattern first), labels only, while
/// learning is on (§4.2: at most two lines).
fn noticed_lines(state: &AppState) -> Option<Vec<String>> {
    let storage = state.storage.lock().ok()?;
    if !crate::features::learning::enabled(&storage) {
        return None;
    }
    let mut records = storage
        .memory()
        .current_of_kind(juggler_core::storage::memory::Kind::Observed, None, 50)
        .ok()?;
    records.sort_by(|a, b| b.confidence.total_cmp(&a.confidence));
    Some(
        records
            .into_iter()
            .take(2)
            .map(|r| format!("{} (noticed, not said)", r.text))
            .collect(),
    )
}

/// The app's store, its lock taken for each short step only.
struct Locked<'a>(&'a AppState);

impl super::writer::Store for Locked<'_> {
    fn with(
        &self,
        step: &mut dyn FnMut(&juggler_core::storage::Storage) -> Result<(), CoreError>,
    ) -> Result<(), CoreError> {
        let storage = self
            .0
            .storage
            .lock()
            .map_err(|_| CoreError::Io("the store is poisoned".to_owned()))?;
        step(&storage)
    }
}
