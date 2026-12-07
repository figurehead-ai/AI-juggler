//! ADR-0034 §3.3–3.4 (AJ-E3802): the one query, "which AI jobs are
//! available now", per job with the model chosen and why. Every AI
//! surface shows or hides itself through it, never by a check of its own.
//!
//! **What it combines, per job:** the job's flag (compiled default and the
//! remote kill, D-130), the user's own switch for it (D-157: on by
//! default, Bot's Beta off by default), the `models`
//! section's verdicts (ADR-0035 §11; the built-in list when the section
//! isn't read), every engine's card, and the recommendation for this Mac
//! as the Automatic default (AJ-E3811).
//!
//! **An engine's own stop** (`local_models_on`, ADR-0035 §11.4): a
//! stopped engine gives no card and isn't probed, its models are left out
//! of what is offered, recommended and picked, and a helper it still runs
//! is let go at the next answer.
//!
//! **Lazy, and no timer.** Nothing exists until the first query: then the
//! engines are made and probed (the Apple helper says hello and exits; no
//! model is loaded). A later query probes again only when the last probe
//! is older than [`FRESH_FOR`]; the window asks when it is shown, so
//! turning Apple Intelligence on or off in System Settings is seen when
//! the user comes back. A change to the configuration or a Beta switch
//! re-answers without a probe. Whenever the answer changes, the window is
//! told (`AppEvent::AiJobsChanged`).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::broker::host::AppHost;
use super::broker::{Broker, BrokerApi};
use super::dto::{AiJob, AiJobInfo, AiJobWhy};
use super::engines::{Registry, runnable};
use super::jobs::{self, JobSpec};
use super::models::recommend::{MacFacts, Recommendation, recommend};
use super::models::{self, Job, ModelEntry};
use super::router::{self, Inputs, Switches};
use crate::error::{AppError, AppResult};
use crate::features::flags::{self, Flag};
use crate::features::remote_config::Snapshot;
use crate::state::AppState;

/// How long a probe's answer stands before a query asks the engines again.
pub const FRESH_FOR: Duration = Duration::from_secs(30);

/// What the router reads at dispatch (ADR-0041 §3): the engines' cards
/// and the last probe's facts, shared with the broker's requests.
#[derive(Debug, Clone)]
pub struct Core {
    engines: Arc<Registry>,
    probed: Arc<Mutex<Option<(Instant, MacFacts)>>>,
}

/// The engines, what the last probe and answer were, and the broker that
/// alone calls an engine (ADR-0041).
#[derive(Debug)]
pub struct Service {
    core: Core,
    last: Mutex<Option<Vec<AiJobInfo>>>,
    broker: Broker,
}

/// Whether an answer may ask the engines again first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Probe {
    /// When the last probe is older than [`FRESH_FOR`] (a query).
    IfStale,
    /// Now (a test, or after the user said something changed).
    Now,
    /// Never: re-answer from what is known (a switch or the
    /// configuration changed).
    Never,
}

impl Service {
    /// A service over `engines`, nothing probed, the broker not started.
    #[must_use]
    pub fn new(engines: Registry) -> Self {
        let engines = Arc::new(engines);
        Self {
            broker: Broker::new(Arc::clone(&engines) as Arc<dyn super::broker::Engines>),
            core: Core {
                engines,
                probed: Arc::new(Mutex::new(None)),
            },
            last: Mutex::new(None),
        }
    }

    /// The engines: their cards and probes (ADR-0041 §8: private to the
    /// AI features; generation goes through [`Service::client`]).
    #[must_use]
    pub(in crate::features::ai) fn engines(&self) -> &Registry {
        &self.core.engines
    }

    /// The broker (its status, its release).
    #[must_use]
    pub const fn broker(&self) -> &Broker {
        &self.broker
    }

    /// A broker handle whose requests route with `state`'s settings.
    #[must_use]
    pub fn client(&self, state: &Arc<AppState>) -> Arc<dyn BrokerApi> {
        self.broker
            .client(Arc::new(AppHost::new(self.core.clone(), Arc::clone(state))))
    }

    /// Lets every engine go of what it holds, through the broker (a
    /// running generation is stopped first).
    pub fn release(&self) {
        self.broker.release();
    }

    /// Every routed job's answer, and whether it differs from the last
    /// one given. `beta` reads a job's own switch, its default applied
    /// (D-157), `picks` the user's own model per job; `data_dir` is where
    /// AI files would live (the recommendation's free disk).
    pub fn answer(
        &self,
        snapshot: &Snapshot,
        beta: &dyn Fn(Job) -> bool,
        picks: &BTreeMap<Job, String>,
        data_dir: &Path,
        probe: Probe,
    ) -> (Vec<AiJobInfo>, bool) {
        let on = |flag: &Flag| flags::on_in(&snapshot.effective, flag);
        let mac = self.mac_facts(data_dir, probe, &on);
        self.core.engines.release_stopped(&on);
        let listing = models::listing(&snapshot.lists);
        let offered = models::offered(&listing);
        let installed = models::installed_entries(&models::store::shared_installed(), &listing);
        let jobs = answer_for(
            &self.core.engines,
            &offered,
            &installed,
            mac.as_ref(),
            snapshot,
            beta,
            picks,
        );
        let changed = self.last.lock().is_ok_and(|mut last| {
            let changed = last.as_ref() != Some(&jobs);
            *last = Some(jobs.clone());
            changed
        });
        (jobs, changed)
    }

    /// Probes once, when nothing was ever probed (AJ-E3825: Bot's engine
    /// status and start never route on a card no one has asked about).
    pub fn ensure_probed(&self, data_dir: &Path) {
        let never = self.core.probed.lock().is_ok_and(|probed| probed.is_none());
        if never {
            let _ = self.mac_facts(data_dir, Probe::IfStale, &flags::is_on);
        }
    }

    /// This Mac's facts, probing first when `probe` says so (`on` reads
    /// the engines' own stops).
    fn mac_facts(
        &self,
        data_dir: &Path,
        probe: Probe,
        on: &dyn Fn(&Flag) -> bool,
    ) -> Option<MacFacts> {
        let mut probed = self.core.probed.lock().ok()?;
        let stale = probed
            .as_ref()
            .is_none_or(|(at, _)| at.elapsed() >= FRESH_FOR);
        if probe == Probe::Now || (probe == Probe::IfStale && stale) {
            self.core.engines.probe(on);
            *probed = Some((Instant::now(), self.core.engines.mac_facts(data_dir)));
        }
        probed.as_ref().map(|(_, mac)| *mac)
    }
}

/// The models a job may run on: the `offered` ones, then each
/// `installed` copy the list no longer has (it keeps working from its
/// copy, ADR-0035 §11.4).
#[must_use]
pub fn usable(offered: &[ModelEntry], installed: &[ModelEntry]) -> Vec<ModelEntry> {
    let mut usable = offered.to_vec();
    for model in installed {
        if !usable.iter().any(|known| known.id == model.id) {
            usable.push(model.clone());
        }
    }
    usable
}

/// The recommendation for `mac` among the `usable` models that aren't
/// withdrawn (AJ-E3811): Automatic's model, and the Models screen's
/// Recommended. One function, so the two never disagree.
#[must_use]
pub fn recommendation(
    mac: &MacFacts,
    usable: &[ModelEntry],
    installed: &[ModelEntry],
) -> Recommendation {
    let installed_ids: Vec<&str> = installed.iter().map(|m| m.id.as_str()).collect();
    let listed: Vec<ModelEntry> = usable.iter().filter(|m| !m.withdrawn).cloned().collect();
    recommend(mac, &listed, &installed_ids)
}

/// The answer over `offered` models and the `installed` ones (pure but
/// for the engines' last probe): the router per job over both (an
/// installed model keeps working from its copy, listed or not, ADR-0035
/// §11.4), the recommendation among the offered ones as Automatic, and
/// the user's own `picks` first.
#[must_use]
pub fn answer_for(
    engines: &Registry,
    offered: &[ModelEntry],
    installed: &[ModelEntry],
    mac: Option<&MacFacts>,
    snapshot: &Snapshot,
    beta: &dyn Fn(Job) -> bool,
    picks: &BTreeMap<Job, String>,
) -> Vec<AiJobInfo> {
    let on = |flag: &Flag| flags::on_in(&snapshot.effective, flag);
    let stopped = engines.stopped(&on);
    let installed = runnable(installed, &stopped);
    let installed = installed.as_slice();
    let usable = usable(&runnable(offered, &stopped), installed);
    let offered = usable.as_slice();
    let cards = engines.cards(offered, &on);
    let automatic = mac.and_then(|mac| match recommendation(mac, offered, installed) {
        Recommendation::Model { id, .. } => Some(id),
        Recommendation::Nothing(_) => None,
    });
    let inputs = Inputs {
        cards: &cards,
        models: offered,
        automatic: automatic.as_deref(),
        picks,
    };
    let switches = |spec: &JobSpec| Switches {
        on: flags::on_in(&snapshot.effective, spec.flag),
        user: beta(spec.job),
    };
    router::routes(&jobs::JOBS, switches, &inputs)
        .into_iter()
        .filter_map(|(spec, route)| {
            let job = AiJob::of(spec.job)?;
            let info = AiJobInfo::new(
                job,
                route,
                beta(spec.job),
                |card| cards.get(card).map(|card| card.model.clone()),
                |id| offered.iter().find(|m| m.id == id).map(|m| m.name.clone()),
            );
            // AJ-E3826 (D-149): a job whose flag is off by default isn't
            // built in this version yet, and Models says so; one stopped
            // by the remote file is just off.
            let why = if route == router::Route::Off && !spec.flag.default {
                Some(AiJobWhy::NotBuilt)
            } else {
                info.why
            };
            Some(AiJobInfo {
                pick: picks.get(&spec.job).cloned(),
                why,
                ..info
            })
        })
        .collect()
}

static SERVICE: OnceLock<Service> = OnceLock::new();

/// The app's service, made at the first query.
fn service() -> &'static Service {
    SERVICE.get_or_init(|| Service::new(Registry::new()))
}

/// J22's follow-up: a real-model test's own service as the app's, so
/// Settings › AI › Models reads the engine that answers (the gate's
/// "No AI is set up" while Apple's model answered). The first call wins.
#[cfg(test)]
pub(crate) fn share_for_test(made: Service) {
    let _ = SERVICE.set(made);
}

/// The app's one service (AJ-E3825: Bot's engine runs on it; a test
/// makes its own over fake helpers).
#[must_use]
pub fn shared() -> &'static Service {
    service()
}

/// Each job's own switch, as stored, its default applied (D-157: on
/// unless the user turned it off; Bot's Beta off unless turned on).
fn beta_switches(state: &AppState) -> AppResult<BTreeMap<Job, bool>> {
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let settings = storage.app_settings();
    jobs::JOBS
        .iter()
        .map(|spec| {
            let stored = settings.get(&jobs::beta_key(spec.job))?;
            Ok((spec.job, jobs::switch_on(spec, stored.as_deref())))
        })
        .collect()
}

/// The user's own model per job, as stored (empty is Automatic).
fn picks(state: &AppState) -> AppResult<BTreeMap<Job, String>> {
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let settings = storage.app_settings();
    let mut picks = BTreeMap::new();
    for spec in jobs::JOBS {
        if let Some(id) = settings.get(&jobs::pick_key(spec.job))?
            && !id.is_empty()
        {
            picks.insert(spec.job, id);
        }
    }
    Ok(picks)
}

fn answer_now(state: &AppState, probe: Probe) -> AppResult<(Vec<AiJobInfo>, bool)> {
    let switches = beta_switches(state)?;
    let picks = picks(state)?;
    let beta = |job: Job| switches.get(&job).copied().unwrap_or(false);
    let snapshot = crate::features::remote_config::current();
    let (mut jobs, changed) = service().answer(&snapshot, &beta, &picks, &state.data_dir, probe);
    with_covers(state, &mut jobs);
    with_watch_help(&mut jobs);
    with_report(&mut jobs);
    Ok((jobs, changed))
}

/// ADR-0042 §3 (amended 2026-12-03): Bot reports are written by one
/// model call a report (the single-shot writer; the agent-loop drafter
/// is the other route), on the digest's verdict and the user's
/// switch for it, so the `report` job follows the digest's route: ready
/// or waiting wherever an engine can write reports, and the window then
/// offers the Bot reports filter (D-127: not before).
pub fn with_report(jobs: &mut Vec<AiJobInfo>) {
    let Some(digest) = jobs.iter().find(|info| info.job == AiJob::Digest).cloned() else {
        return;
    };
    jobs.push(AiJobInfo {
        job: AiJob::Report,
        ..digest
    });
}

/// AJ-E3830 (0.5.2): Bot pre-fills the Watches form on Bot's own model,
/// whatever the Watches verdict (it stays `not_yet`: Bot doesn't draft a
/// whole watch by default), so the Watches row says Bot's state and model;
/// its switch is Bot's confirm card, on by default (D-157) and never
/// labelled Beta, offered while Bot's AI runs. A Watches job switched off
/// by an update stays off.
fn with_watch_help(jobs: &mut [AiJobInfo]) {
    let Some(bot) = jobs.iter().find(|info| info.job == AiJob::Bot).cloned() else {
        return;
    };
    for info in jobs.iter_mut().filter(|info| info.job == AiJob::Watches) {
        if info.state == super::dto::AiJobState::Off {
            continue;
        }
        info.state = bot.state;
        info.model_id.clone_from(&bot.model_id);
        info.model_name.clone_from(&bot.model_name);
        info.why = bot.why;
        info.pick = None;
        info.beta = false;
    }
}

/// AJ-E3820 R5: the query says which turns the review covers (only those
/// whose end AI Juggler sees), so no surface promises one it can't write;
/// the feed's summaries (AJ-E3831, D-154) read the same turns.
fn with_covers(state: &AppState, jobs: &mut [AiJobInfo]) {
    for info in jobs
        .iter_mut()
        .filter(|info| matches!(info.job, AiJob::Review | AiJob::Feed))
    {
        info.covers = crate::features::review::read::covered_tools(state);
    }
}

/// This Mac's facts as the recommendation reads them, probing the
/// engines first when the last probe is stale (the Models screen).
#[must_use]
pub fn mac_now(state: &AppState) -> Option<MacFacts> {
    service().mac_facts(&state.data_dir, Probe::IfStale, &flags::is_on)
}

/// This Mac's facts after asking the engines again now (Check again,
/// AJ-E3823).
#[must_use]
pub fn mac_checked(state: &AppState) -> Option<MacFacts> {
    service().mac_facts(&state.data_dir, Probe::Now, &flags::is_on)
}

/// The query: every routed job's answer, probing the engines when the
/// last probe is stale; and whether the answer changed.
///
/// # Errors
///
/// The Beta switches can't be read.
pub fn jobs_now(state: &AppState) -> AppResult<(Vec<AiJobInfo>, bool)> {
    answer_now(state, Probe::IfStale)
}

/// Turns `job`'s own switch on or off (its Beta, for an opt-in job),
/// then answers again.
///
/// # Errors
///
/// Settings that can't be written or read.
pub fn set_beta(state: &AppState, job: AiJob, on: bool) -> AppResult<(Vec<AiJobInfo>, bool)> {
    {
        let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
        storage
            .app_settings()
            .set(&jobs::beta_key(job.job()), if on { "1" } else { "0" })?;
    }
    service().broker.engines_changed();
    answer_now(state, Probe::Never)
}

/// Whether `model_id` may be picked for `job`: a model the app offers or
/// one on this Mac, whose verdict for the job passed (D-127: the picker
/// offers nothing else, and the command takes nothing else).
#[must_use]
pub fn may_pick(usable: &[ModelEntry], job: Job, model_id: &str) -> bool {
    usable
        .iter()
        .any(|model| model.id == model_id && model.verdict(job).passed())
}

/// Sets the user's own model for `job` (`None`: back to Automatic), then
/// answers again (AJ-E3812's per-job override).
///
/// # Errors
///
/// A model that may not serve the job, or settings that can't be written.
pub fn set_pick(
    state: &AppState,
    job: AiJob,
    model_id: Option<&str>,
) -> AppResult<(Vec<AiJobInfo>, bool)> {
    if let Some(id) = model_id {
        let snapshot = crate::features::remote_config::current();
        let listing = models::listing(&snapshot.lists);
        let installed = models::installed_entries(&models::store::shared_installed(), &listing);
        let stopped = service().core.engines.stopped(&flags::is_on);
        if !may_pick(
            &usable(
                &runnable(&models::offered(&listing), &stopped),
                &runnable(&installed, &stopped),
            ),
            job.job(),
            id,
        ) {
            return Err(AppError::Validation {
                subject: "model",
                message: "that model can't do this job".to_owned(),
            });
        }
    }
    {
        let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
        storage
            .app_settings()
            .set(&jobs::pick_key(job.job()), model_id.unwrap_or(""))?;
    }
    service().broker.engines_changed();
    answer_now(state, Probe::Never)
}

/// Before a model's file is removed: every engine lets go of what it
/// holds, so a loaded helper exits (its drop kills and reaps it) and the
/// file's space is free the moment Remove says so (AJ-E3821; the Qwen
/// check found an idle helper pinning the deleted file for minutes).
/// Nothing to do when no job has asked yet.
pub fn release_engines() {
    if let Some(service) = SERVICE.get() {
        service.release();
    }
}

/// After `model_id` was removed: every job picked for it goes back to
/// Automatic, as the Remove confirmation says.
///
/// # Errors
///
/// Settings that can't be read or written.
pub fn clear_picks_of(state: &AppState, model_id: &str) -> AppResult<()> {
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let settings = storage.app_settings();
    for spec in jobs::JOBS {
        let key = jobs::pick_key(spec.job);
        if settings.get(&key)?.as_deref() == Some(model_id) {
            settings.set(&key, "")?;
        }
    }
    Ok(())
}

/// After the configuration changed: the new answer when it differs from
/// the last one given. Nothing when no one has asked yet (lazy).
#[must_use]
pub fn recheck(state: &AppState) -> Option<Vec<AiJobInfo>> {
    SERVICE.get()?.broker.engines_changed();
    match answer_now(state, Probe::Never) {
        Ok((jobs, true)) => Some(jobs),
        _ => None,
    }
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;

/// The card the router picks now for `job`, with its model's display
/// name and engine (ADR-0034 §3: one engine, never a chain). The job's
/// flag, its Beta switch and the user's pick hold as they do for the
/// query: a job that isn't `Run` doesn't run.
#[derive(Debug, Clone)]
pub struct Routed {
    /// The card.
    pub card: super::engine::Card,
    /// Its model's display name.
    pub name: String,
    /// Its model's short name (Bot's header).
    pub short_name: String,
    /// The engine that runs it, when its model is listed.
    pub engine: Option<models::Engine>,
    /// ADR-0040 §4.2: how Bot's agent steps are offered tools on it (the
    /// `models` entry's `tools`; JSON when unlisted).
    pub tools: super::engine::ToolProtocol,
}

/// See [`Routed`].
///
/// # Errors
///
/// [`super::engine::EngineError::NotHere`] with why the job doesn't run
/// now (the card's reason when it waits or can't serve);
/// [`super::engine::EngineError::Unsupported`] when no AI is chosen for it.
pub fn route_on(
    service: &Service,
    state: &AppState,
    job: Job,
) -> Result<Routed, super::engine::EngineError> {
    // 0.5.7 (item 1): a job asked for before anyone opened Bot or its AI
    // settings (a report slot, the feed's lines, a turn's review) read
    // every engine as "not asked yet" and never ran: the maintainer's
    // Nightly had Bot's helper primed and no report in its history. The
    // one probe is the helper's hello, and the helper's start gate (its
    // `helper` prompt primed) still decides whether it may start.
    service.ensure_probed(&state.data_dir);
    route_in(&service.core, state, job)
}

/// The engine `job` routes to, with its card's engine, for [`embed_on`]
/// and [`languages_on`]: a macro, so neither names the engine's type
/// (ADR-0041 §8's lint) and the lookup is written once.
macro_rules! routed_engine {
    ($service:expr, $state:expr, $job:expr) => {{
        let routed = route_on($service, $state, $job).map_err(|e| (e, None))?;
        let engine = $service
            .core
            .engines
            .engines()
            .get(routed.card.engine)
            .copied()
            .ok_or((super::engine::EngineError::Unsupported, routed.engine))?;
        (engine, routed.engine)
    }};
}

/// 0.5.7 (smart context's whole-prompt ranking): `texts`' embeddings
/// from the engine `job` runs on now, on this Mac. Outside the broker on
/// purpose: an engine busy with a generation says so at once
/// ([`super::engine::EngineError::TimedOut`]) and the caller ranks by
/// words alone, so a turn never waits on another job for it. The engine
/// that answered (or couldn't) is named for the caller's one log line.
///
/// # Errors
///
/// As [`route_on`], or the engine's [`super::engine::AiEngine::embed`].
pub fn embed_on(
    service: &Service,
    state: &AppState,
    job: Job,
    texts: &[String],
    language: &str,
    stop: &super::engine::Stop,
) -> Result<Vec<super::engine::Embedding>, (super::engine::EngineError, Option<models::Engine>)> {
    let (engine, on) = routed_engine!(service, state, job);
    engine.embed(texts, language, stop).map_err(|e| (e, on))
}

/// 0.5.7: `texts`' languages from the engine `job` runs on, outside the
/// broker ([`embed_on`]'s path).
///
/// # Errors
///
/// As [`embed_on`].
pub fn languages_on(
    service: &Service,
    state: &AppState,
    job: Job,
    texts: &[String],
    stop: &super::engine::Stop,
) -> Result<Vec<super::engine::LanguageGuess>, (super::engine::EngineError, Option<models::Engine>)>
{
    let (engine, on) = routed_engine!(service, state, job);
    engine.languages(texts, stop).map_err(|e| (e, on))
}

/// [`route_on`] over the router's `core` (the broker's dispatch).
///
/// # Errors
///
/// As [`route_on`].
pub fn route_in(
    core: &Core,
    state: &AppState,
    job: Job,
) -> Result<Routed, super::engine::EngineError> {
    use super::engine::{EngineError, Reason};
    let not_here = EngineError::NotHere(Reason::Unknown);
    let switches = beta_switches(state).map_err(|_| not_here)?;
    let picks = picks(state).map_err(|_| not_here)?;
    let snapshot = crate::features::remote_config::current();
    let on = |flag: &Flag| flags::on_in(&snapshot.effective, flag);
    let mac = core
        .probed
        .lock()
        .ok()
        .and_then(|probed| probed.as_ref().map(|(_, mac)| *mac));
    let listing = models::listing(&snapshot.lists);
    let stopped = core.engines.stopped(&on);
    let offered = runnable(&models::offered(&listing), &stopped);
    let installed = runnable(
        &models::installed_entries(&models::store::shared_installed(), &listing),
        &stopped,
    );
    let usable = usable(&offered, &installed);
    let cards = core.engines.cards(&usable, &on);
    let automatic = mac
        .as_ref()
        .and_then(|mac| match recommendation(mac, &usable, &installed) {
            Recommendation::Model { id, .. } => Some(id),
            Recommendation::Nothing(_) => None,
        });
    let inputs = Inputs {
        cards: &cards,
        models: &usable,
        automatic: automatic.as_deref(),
        picks: &picks,
    };
    let spec = jobs::JOBS
        .iter()
        .copied()
        .find(|spec| spec.job == job)
        .ok_or(not_here)?;
    let on = Switches {
        on: flags::on_in(&snapshot.effective, spec.flag),
        user: switches.get(&job).copied().unwrap_or(false),
    };
    let card = match router::route(spec, on, &inputs) {
        router::Route::Run { card, .. } => card,
        router::Route::Waiting { why, .. } | router::Route::NoEngine(Some(why)) => {
            return Err(EngineError::NotHere(why));
        }
        // No AI chosen for the job (its flag or Beta off, nothing that
        // could serve it): not a failure.
        router::Route::Off | router::Route::BetaOff | router::Route::NoEngine(None) => {
            return Err(EngineError::Unsupported);
        }
    };
    let card = cards.get(card).ok_or(not_here)?.clone();
    let entry = usable.iter().find(|m| m.id == card.model);
    Ok(Routed {
        name: entry.map_or_else(|| card.model.clone(), |m| m.name.clone()),
        short_name: entry.map_or_else(|| card.model.clone(), ModelEntry::short_name),
        engine: entry.map(|m| m.engine),
        tools: entry.map_or(super::engine::ToolProtocol::Json, |m| m.tools),
        card,
    })
}
