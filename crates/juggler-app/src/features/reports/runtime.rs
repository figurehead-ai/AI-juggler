//! A report at run time (ADR-0042 §4): when the trigger state makes a
//! report due and the report job runs (an engine routed for it and Bot's
//! agent loop on), the report is written through the loop
//! ([`AgentDrafter`]) and checked ([`super::writer`]); otherwise the
//! digest's rollup is posted under All as AI Juggler's summary (§3.1):
//! no engine routes the report job (none set up, the user's switch off, or
//! the model's verdict). Nothing compiled turns the loop off (D-175).
//!
//! The run: a background run's kind (no Draft tools, never started by a
//! model), its goal the app's own words for the window, its steps in lane
//! 4 (lane 3 for an Important report), its first step seeded by code with
//! the window's records (issued as refs) and their facts, so every report
//! starts from the facts the rollup used.

use std::cell::RefCell;
use std::sync::Arc;
use std::time::{Duration, Instant};

use juggler_core::error::CoreError;

use super::briefer::Briefer;
use super::briefing::{self, Project};
use super::check::Sentence;
use super::groups::{Group, GroupKey};
use super::writer::{Draft, Drafted, Drafter, Seed, Written};
use crate::features::ai::broker::Lane;
use crate::features::ai::engine::Stop;
use crate::features::ai::tools::{RefTable, Row};
use crate::features::bot::agent::budget::RunKind;
use crate::features::bot::agent::{Carried, Goal, NoSink, Outcome, RunCx, run_from};
use crate::features::bot::model::BotModel;
use crate::features::digest::rollup::DigestInfo;
use crate::features::digest::scheduler::Due;
use crate::state::AppState;

/// The most work one report run may take (§4.1's budget row: 5 minutes).
pub const RUN_WAIT: Duration = Duration::from_mins(5);

/// Whether reports are written now: the report job is routed (the
/// digest's verdict and the user's switch, ADR-0042 §3, amended: the
/// single-shot writer needs no agent loop).
#[must_use]
pub fn writes(state: &AppState) -> bool {
    crate::features::ai::service::route_on(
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
    /// Each project's checked "left" sentence, for the report drafted
    /// again (a briefer lives for one draft).
    lefts: super::briefer::Lefts,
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
            lefts: super::briefer::Lefts::default(),
        }
    }

    /// The same drafter in `zone` (the user's own by default).
    #[must_use]
    pub fn in_zone(mut self, zone: jiff::tz::TimeZone) -> Self {
        self.zone = zone;
        self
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
    /// A briefing per project (docs/design/bot-briefings.md, D-196): each
    /// project's loop run first, on every engine (D-175: never switched
    /// off); when it gives nothing that holds, or on the retry, the same
    /// model briefs it in one structured call; code's line for its most
    /// urgent record stands in only after that ([`Briefer`]).
    fn draft(&self, seed: &Seed, told: Option<&str>) -> Drafted {
        self.routed(seed, told).0
    }
}

/// Which route wrote a draft, and what the loop gave when it was tried.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    /// `loop` when the loop briefed any project, `single` when the
    /// structured call did, `code` when code's lines stood alone.
    pub route: &'static str,
    /// The loop's outcome: `answered` when it briefed any project, else
    /// its first: `empty`, `unchecked`, `budget`, `engine`; `none` on a
    /// retry (the loop isn't tried again).
    pub looped: &'static str,
    /// 0.5.10 (AJ-E3878, the maintainer's 7:00 report: `looped="unchecked"`
    /// with no why): each project's loop answers as its check judged them,
    /// in order (`answer` or the refusal's code), for the log and the gate.
    pub judged: Vec<String>,
    /// The groups briefed, and how many of them the loop briefed.
    pub groups: usize,
    /// Of [`Self::groups`], the loop's.
    pub groups_by_loop: usize,
}

impl AgentDrafter<'_> {
    /// [`Drafter::draft`], with the route that wrote it (0.5.7: counted
    /// per report, so a single-call retry never hides a loop that gives
    /// nothing).
    #[must_use]
    pub fn routed(&self, seed: &Seed, told: Option<&str>) -> (Drafted, Route) {
        let about = |group: &Group| match &group.key {
            GroupKey::Project { id: Some(id), .. } => {
                seed.docs.get(id).cloned().unwrap_or_default()
            }
            _ => Vec::new(),
        };
        let outcomes = RefCell::new(Vec::new());
        let judged = RefCell::new(Vec::new());
        let ask_loop = |project: &Project<'_>| {
            let (drafted, looped, said) = self.project_loop(seed, project);
            outcomes.borrow_mut().push(looped);
            judged.borrow_mut().extend(said);
            match drafted {
                Drafted::Draft(draft) if !draft.sentences.is_empty() => Some(draft),
                _ => None,
            }
        };
        let briefer = Briefer::new(self.model, self.lane)
            .in_zone(self.zone.clone())
            .with_loop(&ask_loop)
            .with_about(&about)
            .keeping(&self.lefts);
        let drafted = briefer.draft(seed, told);
        let routes = briefer.routes.borrow();
        let any = |r: &str| routes.iter().any(|(_, route)| *route == r);
        let route = if any("loop") {
            "loop"
        } else if any("model") {
            "single"
        } else {
            "code"
        };
        let outcomes = outcomes.borrow();
        let looped = if any("loop") {
            "answered"
        } else {
            outcomes.first().copied().unwrap_or("none")
        };
        let judged = judged.into_inner();
        tracing::info!(target: "juggler::reports", route, looped, judged = judged.join(","), groups = routes.len(), retry = told.is_some(), "report drafted");
        (
            drafted,
            Route {
                route,
                looped,
                judged,
                groups: routes.len(),
                groups_by_loop: routes.iter().filter(|(_, r)| *r == "loop").count(),
            },
        )
    }

    /// One project briefed through Bot's agent loop: its goal the
    /// project's reasoning questions (and the user's preferences), its
    /// first step's smart context the project's facts with each record
    /// named by the handle this run issued.
    fn project_loop(
        &self,
        seed: &Seed,
        project: &Project<'_>,
    ) -> (Drafted, &'static str, Vec<String>) {
        use crate::features::ai::tools::RefKind;
        let mut refs = RefTable::default();
        for (_, row) in &project.records {
            refs.issue(row);
        }
        let context = briefing::loop_facts(project, &|row: &Row| {
            refs.handle_of(RefKind::of_row(row.kind), &row.id)
        });
        let goal = seed.goal(&self.zone);
        let prefs = goal
            .split_once(" The user: ")
            .map_or(String::new(), |(_, rest)| format!(" The user: {rest}"));
        let question = format!("{}{prefs}", briefing::loop_question(project));
        self.run_loop(question, context, refs, project.lang)
    }

    /// A report run through Bot's agent loop on `question`, its first step
    /// seeded with `context` and the records issued in `refs`.
    fn run_loop(
        &self,
        question: String,
        context: Vec<String>,
        refs: RefTable,
        lang: crate::features::bot::dto::BotLang,
    ) -> (Drafted, &'static str, Vec<String>) {
        let reads = crate::features::bot::tools::app_reads::AppReads::new(self.state, self.now_ms);
        let registry = crate::features::ai::tools::registry::shared();
        let stop = Stop::at(Instant::now() + RUN_WAIT);
        let status = self.model.status();
        let cx = RunCx {
            reads: &reads,
            registry: &registry,
            kind: RunKind::Background,
            lane: Some(self.lane),
            on_device: status.on_this_computer(),
            last_messages: crate::features::conversations::last_messages::enabled(self.state),
            now_ms: self.now_ms,
            stop: &stop,
            user_words: &[],
            drafts: false,
            budget: Some(if status.on_this_computer() {
                crate::features::bot::agent::budget::REPORT_ON_DEVICE
            } else {
                crate::features::bot::agent::budget::REPORT
            }),
            waited_ms: 0,
        };
        // AJ-E3878: the reader's language, as a question's is told.
        let goal = Goal {
            question,
            lang,
            context,
            ..Goal::default()
        };
        let carried = Carried {
            refs,
            ..Carried::default()
        };
        let end = run_from(&cx, &goal, self.model, &mut NoSink, carried, None);
        let has_agent_words = end.steps.iter().any(|step| step.untrusted);
        let judged = judged_of(&end.steps);
        let (drafted, looped) = match end.outcome {
            Outcome::Answered(checked) if checked.parts.is_empty() => {
                (Drafted::Draft(Draft::default()), "empty")
            }
            Outcome::Answered(checked) => (
                Drafted::Draft(Draft {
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
                    unchecked: 0,
                    fallbacks: Vec::new(),
                }),
                "answered",
            ),
            // The loop's own check refused it twice: nothing to show.
            Outcome::Unchecked(_) => (Drafted::Draft(Draft::default()), "unchecked"),
            Outcome::Budget(_) => (Drafted::Failed("budget"), "budget"),
            _ => (Drafted::Failed("engine"), "engine"),
        };
        (drafted, looped, judged)
    }
}

/// Each answer step's verdict, in order: `answer` when it passed, else
/// the check's refusal code (the step keeps it as its outcome).
fn judged_of(steps: &[crate::features::bot::agent::StepRecord]) -> Vec<String> {
    use crate::features::bot::agent::StepKind;
    steps
        .iter()
        .filter(|step| step.kind == Some(StepKind::Answer))
        .map(|step| step.outcome.clone())
        .collect()
}

/// Writes the report for `due` through the agent loop (0.5.6: on every
/// engine); `true` when one was posted (a
/// refused one leaves its gap line). The window's rollup is kept as the
/// report's evidence (its digest record, linked by `digest_subject`) and
/// a posted report is told through the notifications' own path, in
/// code's words ("Bot report · 3 agents finished").
pub fn report(
    state: &Arc<AppState>,
    writer: &juggler_core::storage::memory::KindWriter,
    due: &Due,
    rollup: DigestInfo,
) -> bool {
    let service = crate::features::ai::service::shared();
    let model = crate::features::bot::model::Live::new(service, state);
    let runner = Runner {
        model: &model,
        asker: &super::notes::Live,
        wait: super::notes::WAIT,
        now_ms: crate::commands::now_millis(),
    };
    report_on(state, writer, due, rollup, &runner)
}

/// What a report run uses besides the app's data: the model it drafts
/// with, how the agents are asked for their notes, how long it waits
/// for them, and now. The app's own ([`report`]): the engine service, the
/// sessions' own routes, 90 s, the clock. AJ-E3870's night-away lab
/// replays a night through the same writers on its own clock, with a
/// model that drafts nothing (code's lines per project) and agents that
/// answer at once.
pub struct Runner<'a> {
    /// The model.
    pub model: &'a dyn BotModel,
    /// The agents' routes for their progress notes.
    pub asker: &'a dyn super::notes::Asker,
    /// The longest wait for the notes.
    pub wait: Duration,
    /// Now, epoch ms.
    pub now_ms: i64,
}

/// [`report`] with its [`Runner`] given.
pub fn report_on(
    state: &Arc<AppState>,
    writer: &juggler_core::storage::memory::KindWriter,
    due: &Due,
    mut rollup: DigestInfo,
    runner: &Runner<'_>,
) -> bool {
    let now = runner.now_ms;
    let id = crate::features::schedule::store::fresh_id(now).replacen("s-", "r", 1);
    rollup.report_id = Some(id.clone());
    let digest_subject = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| {
            crate::features::digest::store::remember(
                &storage,
                writer,
                &crate::features::ai::memory::RedactionSecrets,
                &rollup,
                crate::features::digest::store::Why::Verdict,
                now,
            )
            .ok()
        })
        .map(|()| crate::features::digest::store::subject_key(rollup.end_ms));
    let mut seed = seed_for(state, due, rollup, digest_subject);
    // AJ-E3878 (0.5.10): each written project's docs, read once with the
    // storage free: the briefing's facts and the words a sentence may tell.
    seed.docs = docs_of(state, &seed.groups());
    // §6 (D-196): each idle agent of the window asked for its note, behind
    // the user's setting; the report waits for them at most 90 s.
    seed.notes = super::notes::gather_with(
        state,
        &seed,
        now,
        runner.asker,
        runner.wait,
        &crate::features::schedule::zone::local(),
    );
    seed.notes_next = super::notes::asked_next(state, &seed);
    let lane = due.trigger.lane();
    // 0.5.6: a report is drafted through Bot's loop on every engine.
    let agent = AgentDrafter::new(state, runner.model, lane, now);
    let drafter: &dyn Drafter = &agent;
    let written = super::writer::write(
        &Locked(state),
        drafter,
        &seed,
        &crate::features::schedule::zone::local(),
        &crate::features::ai::memory::RedactionSecrets,
        &id,
        now,
    )
    .inspect_err(|error| tracing::warn!(%error, "reports: the report wasn't kept"));
    crate::features::notifications::changed(state);
    let posted = matches!(written, Ok(Written::Posted(_)));
    if matches!(written, Ok(Written::Nothing)) {
        crate::features::digest::runtime::nothing_new(state, due.end_ms);
    } else if !posted {
        // 0.5.7: refused or failed, never shown: the next report covers
        // this window again.
        crate::features::digest::runtime::unshown(state, due);
    }
    if posted {
        tell(state, &seed.rollup, &id);
    }
    posted
}

/// The report's seed: the window's records in the stated scope, the
/// preferences, the cared-about projects.
pub(super) fn seed_for(
    state: &Arc<AppState>,
    due: &Due,
    rollup: DigestInfo,
    digest_subject: Option<String>,
) -> Seed {
    let world = crate::features::bot::world::gather(state).ok();
    let rows: Vec<crate::features::ai::tools::Row> = world
        .as_ref()
        .map(|world| {
            world
                .sessions
                .iter()
                .filter(|row| due.agents.contains(&row.id))
                .cloned()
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
    // AJ-E3878: the reader's language, once for the report: the language
    // they asked Bot for (its one key, the model's structured tag), their
    // questions to Bot, the Mac's language.
    let reader = super::reader::of_app(state);
    let Noticed {
        lines: noticed,
        cared,
        dislikes,
    } = noticed(state);
    prefs_lines.extend(noticed);
    // §1 (amended): what each record did, from the window's facts.
    let mut outcomes: Vec<super::outcome::Outcome> = rollup
        .lines
        .iter()
        .map(|line| {
            let row = rows.iter().find(|row| row.id == line.session_id);
            super::outcome::Outcome::of(line, row)
        })
        .collect();
    // Bot memory v2 §10a: what Bot remembers of the window (its events,
    // each new or a repeat by its pattern), on the records it is about.
    super::remembered::remember_into(
        state,
        world.as_ref(),
        (due.start_ms, due.end_ms),
        &rows,
        &mut outcomes,
    );
    let progress = progress_for(state, &rows);
    Seed {
        due: due.clone(),
        rollup,
        rows,
        more_on_failures: prefs.more.iter().any(|m| m == "failures"),
        sentences: prefs.sentences(),
        scope: prefs.scope,
        prefs_lines,
        cared,
        dislikes,
        // Filled by the writer from the store.
        openers: Vec::new(),
        digest_subject,
        folders: crate::features::conversations::titled_snapshot(state)
            .into_iter()
            .filter_map(|row| Some((row.id, row.account_id?)))
            // D-175: a session in the user's own apps, by its key's account.
            .chain(due.agents.iter().filter_map(|key| {
                let (account, _) = crate::features::sessions::seen::parse_source_key(key)?;
                Some((key.clone(), account.to_owned()))
            }))
            .collect(),
        progress,
        outcomes,
        before: Vec::new(),
        notes: Vec::new(),
        reader,
        docs: std::collections::HashMap::new(),
        notes_next: 0,
    }
}

/// The most tasks read for one project's figure: a project with more gets
/// no task figure (one over part of its tasks would be wrong), only its plan's.
const TASKS_READ_MAX: u32 = 2_000;

/// Each project's measured progress (briefings §5): our tasks done of
/// total when it has tasks, else its plan files' checklist (read only
/// where the system lets AI Juggler read its folder, cached five minutes).
/// A project with neither has none.
fn progress_for(
    state: &Arc<AppState>,
    rows: &[crate::features::ai::tools::Row],
) -> std::collections::HashMap<String, super::groups::Progress> {
    use super::groups::Progress;
    let mut ids: Vec<&str> = rows
        .iter()
        .filter_map(|r| r.project_id.as_deref())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    let mut out = std::collections::HashMap::new();
    let mut roots: Vec<(String, std::path::PathBuf)> = Vec::new();
    {
        let Ok(storage) = state.storage.lock() else {
            return out;
        };
        for id in ids {
            let query = juggler_core::storage::TaskQuery {
                project: Some(id),
                ..Default::default()
            };
            let tasks = storage
                .tasks()
                .list(&query, TASKS_READ_MAX)
                .unwrap_or_default();
            if (tasks.len() as u64) < u64::from(TASKS_READ_MAX)
                && let Some(p) = Progress::of_tasks(tasks.iter().map(|t| t.status))
            {
                out.insert(id.to_owned(), p);
                continue;
            }
            if let Ok(project) = storage
                .projects()
                .get(&juggler_core::model::ProjectId::new(id))
            {
                roots.push((id.to_owned(), project.root));
            }
        }
    }
    // Files are read with the storage free.
    for (id, root) in roots {
        if let Some(p) = Progress::of_plan(&crate::features::projects::docs::docs(&root)) {
            out.insert(id, p);
        }
    }
    out
}

/// What each written project's docs say it is for and where it is going
/// (§3: the docs reader's digests, About and Plan only), by project id,
/// read with the storage free.
pub(super) fn docs_of(
    state: &AppState,
    groups: &[Group],
) -> std::collections::HashMap<String, Vec<String>> {
    use crate::features::projects::docs::DocKind;
    let mut roots = Vec::new();
    {
        let Ok(storage) = state.storage.lock() else {
            return std::collections::HashMap::new();
        };
        for group in groups.iter().filter(|g| g.written) {
            if let GroupKey::Project { id: Some(id), .. } = &group.key
                && let Ok(project) = storage
                    .projects()
                    .get(&juggler_core::model::ProjectId::new(id.as_str()))
            {
                roots.push((id.clone(), project.root));
            }
        }
    }
    roots
        .into_iter()
        .map(|(id, root)| {
            let about = crate::features::projects::docs::docs(&root)
                .docs
                .into_iter()
                .filter(|doc| matches!(doc.kind, DocKind::About | DocKind::Plan))
                .map(|doc| doc.digest)
                .collect();
            (id, about)
        })
        .collect()
}

/// The notification for a posted report, code-composed (§3: never Bot's
/// words), through the existing path ("Bot reports", off by default).
fn tell(state: &Arc<AppState>, rollup: &DigestInfo, id: &str) {
    use crate::features::notifications::batch::Item;
    use crate::features::notifications::engine::{Kind, Target};
    let Some((_, body)) = crate::features::digest::rollup::notice_words(rollup) else {
        return;
    };
    let title = "Bot report".to_owned();
    crate::features::notifications::hand_over(
        state,
        vec![Item {
            name: title.clone(),
            title,
            body,
            ..Item::new(format!("report:{id}"), Kind::Digest, Target::Feed, 1)
        }],
    );
}

/// The top observed preferences, while learning is on (§7): their labels
/// for the instructions (Clear pattern first, §4.2: at most two lines),
/// the projects the user cares about (§7.3), the feed groups the user
/// skips (code leaves their lines out).
#[derive(Default)]
struct Noticed {
    lines: Vec<String>,
    cared: Vec<String>,
    dislikes: Vec<String>,
}

fn noticed(state: &AppState) -> Noticed {
    let Some(mut records) = state.storage.lock().ok().and_then(|storage| {
        crate::features::learning::enabled(&storage).then(|| {
            storage
                .memory()
                .current_of_kind(juggler_core::storage::memory::Kind::Observed, None, 50)
                .unwrap_or_default()
        })
    }) else {
        return Noticed::default();
    };
    records.sort_by(|a, b| b.confidence.total_cmp(&a.confidence));
    let of = |stance: &str, kind: &str| -> Vec<String> {
        records
            .iter()
            .filter(|r| r.payload["stance"] == stance && r.payload["subject_kind"] == kind)
            .filter_map(|r| r.payload["subject_id"].as_str().map(str::to_owned))
            .collect()
    };
    Noticed {
        cared: of("cares_about", "project"),
        dislikes: of("dislikes", "group"),
        lines: records
            .iter()
            .take(2)
            .map(|r| format!("{} (noticed, not said)", r.text))
            .collect(),
    }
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
