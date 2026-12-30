//! D-39 (SETTLED 2026-10-25, option A): asking the tool
//! itself for a profile's limits, when its own records are old. For Claude
//! that is Claude Code's own `/usage`, run headless in the profile
//! (`juggler_adapter::ToolQuota::limits_probe_spec`): a local command, so no model turn
//! and no quota; no transcript kept, no MCP server started, no hook run.
//! Claude Code asks Anthropic with its own sign-in (AI Juggler never sees
//! it, and no macOS prompt is shown: the item is Claude Code's own) and
//! leaves the answer in its state file, which `records` reads.
//!
//! - On by default (the ruling): every profile is asked when its reading
//!   is old. Each profile can be turned off from its page, and
//!   [`ALLOWED_KEY`] set to `off` turns it off everywhere.
//! - While on, it runs at most every [`EVERY_MS`] per profile, when its
//!   Account's newest reading (from any of the Account's folders) is older
//!   than that, the stalest Account first; or once when asked ("Measure
//!   now"). 0.5.9 (usage freshness, the maintainer's ruling 2026-12-11):
//!   every Account's reading is kept under 15 minutes old, used lately or
//!   not, so the "in use" gate is gone.
//! - 0.5.9 (the never-a-prompt guard, [`super::probe_guard`]): a run whose
//!   counters say it reached the model (`reached_model`) stops that build
//!   of the tool from being asked again.
//! - A run's output is never kept or logged: only how it ended. D-181
//!   (item 1g: a profile's `/usage` ran every 15 minutes for five weeks
//!   and said "it answered" while no reading came in): the outcome says
//!   whether a newer reading arrived (`refreshed`), the run left none
//!   (`no_change`), or the tool's own sign-in in the folder has ended
//!   (`signed_out`, from its error output, read only to tell that), beside
//!   `failed`, `timed_out` and `not_started`. It shows on the profile's
//!   page, and each change of a profile's outcome is one log line.
//! - D-106 (AJ-E1603 R3): a tool with no usage command but a service of
//!   its own that reports the plan (Kimi Code's `kimi web`,
//!   [`juggler_adapter::ToolQuota::plan_usage`]) is asked the same way, on
//!   the same cadence and settings: the adapter asks (attaching to the
//!   user's server, or starting one briefly and stopping it before it
//!   returns) and the windows it names are kept as Measured readings from
//!   the tool's local server. Only the readings are kept, never the answer.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use juggler_core::model::AccountId;

use crate::commands::lock_storage_arc;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// `off` turns the probe off everywhere; anything else (or unset) is on.
pub const ALLOWED_KEY: &str = "limits_probe_allowed";
/// Per profile: `off` when its owner turned it off; otherwise on.
const ACCOUNT_KEY_PREFIX: &str = "limits_probe:";
/// The least time between two runs for one profile, and the age a
/// reading must reach before a background run.
pub const EVERY_MS: i64 = 15 * 60_000;
/// A run past this is stopped.
const TIMEOUT: Duration = Duration::from_secs(30);

/// Where a profile's "ask the tool" stands.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ProbeStatusInfo {
    /// Offered at all: ruled on, and the tool has a usage command.
    pub offered: bool,
    /// `off` or `on`.
    pub state: String,
    /// When it last ran here, epoch ms (this run of AI Juggler).
    #[ts(type = "number | null")]
    pub last_run_ms: Option<i64>,
    /// How that run ended (D-181): `refreshed` (a newer reading came in),
    /// `no_change` (it ran and left none), `signed_out` (the tool's own
    /// sign-in here has ended), `failed`, `timed_out`, `not_started`,
    /// `folder_in_use` (0.5.9: the tool runs on this folder now, so it is
    /// asked once it's closed), and
    /// `reached_model` (0.5.9: the run went to the model, so this build of
    /// the tool isn't asked again).
    pub last_outcome: Option<String>,
}

fn runs() -> &'static Mutex<HashMap<String, (i64, &'static str)>> {
    static RUNS: OnceLock<Mutex<HashMap<String, (i64, &'static str)>>> = OnceLock::new();
    RUNS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// A test's folder whose last run ended `outcome`, as a run leaves it.
#[cfg(test)]
pub(crate) fn ran_as(account_id: &str, outcome: &'static str) {
    if let Ok(mut runs) = runs().lock() {
        runs.insert(account_id.to_owned(), (0, outcome));
    }
}

fn account_key(account_id: &str) -> String {
    format!("{ACCOUNT_KEY_PREFIX}{account_id}")
}

/// On unless turned `off` (D-39: on by default).
fn setting_on(state: &Arc<AppState>, key: &str) -> AppResult<bool> {
    Ok(lock_storage_arc(state)?
        .app_settings()
        .get(key)?
        .is_none_or(|value| value != "off"))
}

/// How a tool is asked for an account's limits.
enum Ask {
    /// Its own usage command, run headless; the answer lands in its
    /// records (in `state_dir`, whose reading time the adapter tells).
    Command {
        spec: juggler_adapter::LaunchSpec,
        adapter: juggler_adapter::SharedAdapter,
        state_dir: std::path::PathBuf,
    },
    /// D-106: its own service, asked by its adapter; the answer comes back.
    Service(juggler_adapter::SharedAdapter, juggler_core::model::Account),
}

/// The ask for an account, when it is ruled on and its tool has one.
fn spec_for(state: &Arc<AppState>, account_id: &str) -> AppResult<Option<Ask>> {
    if !setting_on(state, ALLOWED_KEY)? {
        return Ok(None);
    }
    let account = lock_storage_arc(state)?
        .accounts()
        .get(&AccountId::new(account_id))?;
    let Some(adapter) = state.registry.get(&account.harness) else {
        return Ok(None);
    };
    if let Some(spec) = adapter.limits_probe_spec(&account.state_dir) {
        return Ok(Some(Ask::Command {
            spec,
            adapter,
            state_dir: account.state_dir,
        }));
    }
    Ok(adapter
        .plan_usage_offered(&account.state_dir)
        .then(|| Ask::Service(adapter, account)))
}

/// How long whether a folder can be asked is kept before it is read again
/// (a binary looked up on the path, a sign-in file read): the cadence
/// runs every pass of the records, about a second.
const ASKABLE_KEPT_MS: i64 = 60_000;

/// 0.5.10: whether `account`'s tool can be asked here at all, as
/// [`spec_for`] would find, from the row already read (no storage), kept
/// for [`ASKABLE_KEPT_MS`].
fn askable(state: &Arc<AppState>, account: &juggler_core::model::Account) -> bool {
    static KEPT: OnceLock<Mutex<HashMap<String, (i64, bool)>>> = OnceLock::new();
    let now = juggler_core::model::Timestamp::now().millis();
    let id = account.id.as_str();
    let kept = KEPT.get_or_init(Mutex::default);
    if let Some((at, can)) = kept.lock().ok().and_then(|kept| kept.get(id).copied())
        && now - at < ASKABLE_KEPT_MS
    {
        return can;
    }
    let can = state.registry.get(&account.harness).is_some_and(|adapter| {
        adapter.limits_probe_spec(&account.state_dir).is_some()
            || adapter.plan_usage_offered(&account.state_dir)
    });
    if let Ok(mut kept) = kept.lock() {
        kept.insert(id.to_owned(), (now, can));
    }
    can
}

/// Asks once: the outcome ([`ProbeStatusInfo::last_outcome`]).
fn perform(state: &Arc<AppState>, ask: &Ask) -> &'static str {
    match ask {
        Ask::Command {
            spec,
            adapter,
            state_dir,
        } => {
            if super::probe_guard::stopped(state, &spec.program) {
                return "reached_model";
            }
            let before = adapter.limits_probe_reading_at(state_dir);
            let end = run(spec, TIMEOUT);
            if adapter.limits_probe_went_to_model(&end.stdout) {
                super::probe_guard::stop(state, &spec.program);
                return "reached_model";
            }
            let after = adapter.limits_probe_reading_at(state_dir);
            let signed_out = adapter.limits_probe_signed_out(&end.stderr);
            command_outcome(end.ended, before, after, signed_out)
        }
        Ask::Service(adapter, account)
            if must_wait(
                adapter.as_ref(),
                &account.state_dir,
                &crate::features::conversations::procs::table(),
                &crate::features::conversations::scan::open_files,
            ) =>
        {
            "folder_in_use"
        }
        Ask::Service(adapter, account) => match adapter.plan_usage(account) {
            Some(Ok(reading)) => keep(state, account.id.as_str(), &reading),
            // Why, in words, is the adapter's; only that it failed is kept.
            Some(Err(_)) => "failed",
            None => "not_started",
        },
    }
}

/// Whether asking `adapter`'s tool's own service for `folder`'s usage
/// waits (Codex: asking may renew its sign-in) because a process of that
/// tool holds `folder` open now ([`held_by_tool`]).
fn must_wait(
    adapter: &dyn juggler_adapter::HarnessAdapter,
    folder: &std::path::Path,
    table: &crate::features::conversations::procs::Table,
    open_files: &dyn Fn(u32) -> Option<Vec<std::path::PathBuf>>,
) -> bool {
    adapter.plan_usage_waits_for_free_folder() && held_by_tool(adapter, folder, table, open_files)
}

/// 0.5.9 (D-197): whether a process of `adapter`'s tool (a session of it,
/// or its session server) holds a file in `folder` open now, by the
/// process table (`table`) and each one's open files (`open_files`):
/// never a process's environment (D-37). When it can't be told for a
/// process, or the listing failed (this app isn't in it), it counts as
/// holding (never ask beside it).
fn held_by_tool(
    adapter: &dyn juggler_adapter::HarnessAdapter,
    folder: &std::path::Path,
    table: &crate::features::conversations::procs::Table,
    open_files: &dyn Fn(u32) -> Option<Vec<std::path::PathBuf>>,
) -> bool {
    if !crate::features::conversations::procs::sees(table, std::process::id()) {
        return true;
    }
    let folder = folder
        .canonicalize()
        .unwrap_or_else(|_| folder.to_path_buf());
    table
        .values()
        .filter(|process| {
            let exe = process.exe.as_deref();
            adapter.is_session_server(exe, &process.args)
                || adapter.session_process(exe, &process.args).is_some()
        })
        .any(|process| {
            open_files(process.pid)
                .is_none_or(|open| open.iter().any(|file| file.starts_with(&folder)))
        })
}

/// Keeps the windows a tool's service named as readings from it, and the
/// plan's name it printed on an account that names none yet (the user's
/// own word is never replaced).
fn keep(
    state: &Arc<AppState>,
    account_id: &str,
    reading: &juggler_adapter::plan_usage::PlanReading,
) -> &'static str {
    let rows: Vec<_> = reading
        .windows
        .iter()
        .map(|(kind, sample)| {
            (
                account_id.to_owned(),
                *kind,
                *sample,
                juggler_core::quota::UsageSource::LocalServer,
            )
        })
        .collect();
    let kept = lock_storage_arc(state).is_ok_and(|storage| {
        if let Some(plan) = &reading.plan
            && let Ok(mut account) = storage.accounts().get(&AccountId::new(account_id))
            && account.plan.is_none()
        {
            account.plan = Some(juggler_core::model::PlanTier::new(plan.clone()));
            let _ = storage.accounts().update(&account);
        }
        storage.usage().insert_sourced_samples(&rows).is_ok()
    });
    if kept { "refreshed" } else { "failed" }
}

/// D-181: how a run of the tool's usage command ended, from its exit
/// (`ended`, [`run`]'s), the reading time in its records before and after
/// it, and whether its error output said its sign-in has ended: a newer
/// reading is `refreshed` whatever else it printed (a warning that the
/// sign-in *will* end is no failure); otherwise an ended sign-in is
/// `signed_out`, a clean exit that left nothing new `no_change`, and any
/// other end as it ended.
#[must_use]
pub fn command_outcome(
    ended: &'static str,
    before: Option<i64>,
    after: Option<i64>,
    signed_out: bool,
) -> &'static str {
    if after.is_some_and(|after| before.is_none_or(|before| after > before)) {
        return "refreshed";
    }
    if signed_out {
        return "signed_out";
    }
    match ended {
        "ran" => "no_change",
        other => other,
    }
}

/// Where the account's probe stands (read-only).
///
/// # Errors
///
/// Storage failures; an unknown account.
pub fn status_impl(state: &Arc<AppState>, account_id: &str) -> AppResult<ProbeStatusInfo> {
    let offered = spec_for(state, account_id)?.is_some();
    let on = offered && setting_on(state, &account_key(account_id))?;
    let last = runs()
        .lock()
        .ok()
        .and_then(|runs| runs.get(account_id).copied());
    Ok(ProbeStatusInfo {
        offered,
        state: if on { "on" } else { "off" }.into(),
        last_run_ms: last.map(|(at, _)| at),
        last_outcome: last.map(|(_, outcome)| outcome.to_owned()),
    })
}

/// Turns it on (refused until it is ruled on), and asks once now.
///
/// # Errors
///
/// Refused when not offered; storage failures.
pub fn turn_on_impl(state: &Arc<AppState>, account_id: &str) -> AppResult<ProbeStatusInfo> {
    let Some(ask) = spec_for(state, account_id)? else {
        return Err(AppError::Refused(
            "asking the tool for its limits isn't available".into(),
        ));
    };
    lock_storage_arc(state)?
        .app_settings()
        .set(&account_key(account_id), "on")?;
    record(account_id, perform(state, &ask));
    status_impl(state, account_id)
}

/// Turns it off: nothing more runs for this profile.
///
/// # Errors
///
/// Storage failures.
pub fn turn_off_impl(state: &Arc<AppState>, account_id: &str) -> AppResult<ProbeStatusInfo> {
    lock_storage_arc(state)?
        .app_settings()
        .set(&account_key(account_id), "off")?;
    status_impl(state, account_id)
}

/// Asks now, when it is on for this profile.
///
/// # Errors
///
/// Refused when it isn't on; storage failures.
pub fn run_now_impl(state: &Arc<AppState>, account_id: &str) -> AppResult<ProbeStatusInfo> {
    let ask = spec_for(state, account_id)?;
    let Some(ask) = ask.filter(|_| setting_on(state, &account_key(account_id)).unwrap_or(false))
    else {
        return Err(AppError::Refused(
            "it isn't turned on for this profile".into(),
        ));
    };
    record(account_id, perform(state, &ask));
    status_impl(state, account_id)
}

/// How the last run for folder `account_id` ended, this run of AI Juggler.
#[must_use]
pub fn outcome_of(account_id: &str) -> Option<&'static str> {
    runs()
        .lock()
        .ok()?
        .get(account_id)
        .map(|(_, outcome)| *outcome)
}

fn record(account_id: &str, outcome: &'static str) {
    // Its answer is in the tool's own state file: read at the next pass,
    // so a "Measure its limits" click shows it where the button was.
    if outcome == "refreshed" {
        super::records::read_soon();
    }
    if let Ok(mut runs) = runs().lock() {
        let before = runs.insert(
            account_id.to_owned(),
            (juggler_core::model::Timestamp::now().millis(), outcome),
        );
        // D-181: one line when a profile's outcome changes (the first run
        // included), never one per run: a quiet probe is seen in the log.
        if before.is_none_or(|(_, was)| was != outcome) {
            super::probe_note::outcome_changed(account_id, outcome);
        }
    }
}

/// How one probe run ended ([`run`]): `ran` (it exited 0), `failed`,
/// `timed_out` (stopped) or `not_started`, the start of its error output
/// (at most [`STDERR_MAX`] bytes), read only to tell an ended sign-in
/// apart, and the start of its standard output (as much), read only for
/// the counters that say whether it reached the model. Neither is kept or
/// logged.
#[derive(Debug)]
pub struct RunEnd {
    /// How it ended.
    pub ended: &'static str,
    /// Its error output, cut at [`STDERR_MAX`].
    pub stderr: String,
    /// Its standard output, cut at [`STDERR_MAX`].
    pub stdout: String,
}

/// The most error output read from one run (Claude Code's warnings are a
/// line or two).
pub const STDERR_MAX: u64 = 8 * 1024;

/// Runs one probe and waits at most `timeout` ([`RunEnd`]). Its output is
/// read only to tell how it ended: never kept, never logged.
#[must_use]
pub fn run(spec: &juggler_adapter::LaunchSpec, timeout: Duration) -> RunEnd {
    run_reading(spec, timeout, |ended, stderr, stdout| RunEnd {
        ended,
        stderr,
        stdout,
    })
}

/// Reads the start of a pipe (at most [`STDERR_MAX`]) on its own thread,
/// the rest drained, so a chatty run never blocks on a full pipe.
fn read_start(
    pipe: Option<impl std::io::Read + Send + 'static>,
) -> std::sync::mpsc::Receiver<String> {
    let (sent, reader) = std::sync::mpsc::channel::<String>();
    if let Some(mut pipe) = pipe {
        std::thread::spawn(move || {
            use std::io::Read as _;
            let mut kept = Vec::new();
            let _ = (&mut pipe).take(STDERR_MAX).read_to_end(&mut kept);
            let _ = sent.send(String::from_utf8_lossy(&kept).into_owned());
            let _ = std::io::copy(&mut pipe, &mut std::io::sink());
        });
    }
    reader
}

fn run_reading(
    spec: &juggler_adapter::LaunchSpec,
    timeout: Duration,
    ended: impl Fn(&'static str, String, String) -> RunEnd,
) -> RunEnd {
    let not_started = || ended("not_started", String::new(), String::new());
    // The adapter names a folder of AI Juggler's own; it is made only now,
    // so a read of the probe's status leaves nothing behind.
    if std::fs::create_dir_all(&spec.cwd).is_err() {
        return not_started();
    }
    let mut command = std::process::Command::new(&spec.program);
    command
        .args(&spec.args)
        .current_dir(&spec.cwd)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    juggler_adapter::launch::apply_env(&mut command, &spec.env);
    let Ok(mut child) = command.spawn() else {
        return not_started();
    };
    // Their words are waited for a moment only: a process the run left
    // behind may hold a pipe open, and then the run ends without them (the
    // thread ends with that process).
    let errors = read_start(child.stderr.take());
    let output = read_start(child.stdout.take());
    let said = |reader: &std::sync::mpsc::Receiver<String>| {
        reader
            .recv_timeout(Duration::from_secs(2))
            .unwrap_or_default()
    };
    let started = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let how = if status.success() { "ran" } else { "failed" };
                return ended(how, said(&errors), said(&output));
            }
            Ok(None) if started.elapsed() < timeout => {
                // poll: Claude Code's /usage exiting (a child has no exit
                // event to wait on without a thread per run); bounded by
                // `timeout` (30 s), off the main thread, at most every 15 min.
                std::thread::sleep(Duration::from_millis(100));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return ended("timed_out", said(&errors), said(&output));
            }
        }
    }
}

/// A background run is under way (one at a time).
static RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// One folder as the cadence weighs it ([`due`]).
#[derive(Clone, Debug)]
pub struct Weighed {
    /// The folder (a core account row).
    pub id: String,
    /// Its Account (subscription), when known; else it stands alone.
    pub account: Option<String>,
    /// Asking is on for it.
    pub on: bool,
    /// 0.5.10: its tool can be asked here at all (a usage command, or a
    /// service it signed in to). One that can't (OpenCode and Z Code have
    /// neither; Muse or Kimi Code not signed in) is never due: it still
    /// counts toward its Account's freshness, and shows its reading's age
    /// with where its limits come from.
    pub askable: bool,
    /// When it was last asked here, epoch ms.
    pub asked_ms: Option<i64>,
    /// Its newest reading, epoch ms.
    pub newest_ms: Option<i64>,
}

impl Weighed {
    /// What it is read as: its Account, else the folder alone.
    #[must_use]
    pub fn key(&self) -> String {
        self.account.clone().unwrap_or_else(|| self.id.clone())
    }
}

/// Each Account's (or lone folder's) newest reading over `folders`: an
/// Account is as fresh as its freshest folder.
#[must_use]
pub fn freshest(folders: &[Weighed]) -> HashMap<String, Option<i64>> {
    let mut newest: HashMap<String, Option<i64>> = HashMap::new();
    for folder in folders {
        let slot = newest.entry(folder.key()).or_insert(None);
        *slot = (*slot).max(folder.newest_ms);
    }
    newest
}

/// 0.5.9 (usage freshness): the folder to ask now, if any. An Account is
/// as fresh as its freshest folder; one older than [`EVERY_MS`] (or never
/// read) is due, the stalest first, through a folder it is on for that
/// wasn't asked in that long. Used lately or not: no "in use" gate.
///
/// 0.5.10 (the maintainer's install: one probe line in a morning, every
/// Claude reading hours old and Codex's 17 days): a folder whose tool
/// can't be asked ([`Weighed::askable`]) is never due. Never read, it was
/// the stalest of all, so it was named every tick, asked nothing, and
/// kept every other Account (and the app-launch route) from its turn.
#[must_use]
pub fn due(folders: &[Weighed], now_ms: i64) -> Option<String> {
    let key = Weighed::key;
    let freshest = freshest(folders);
    let old = |at: Option<i64>| at.is_none_or(|at| now_ms.saturating_sub(at) >= EVERY_MS);
    folders
        .iter()
        .filter(|f| f.on && f.askable && old(f.asked_ms))
        .filter_map(|f| {
            let at = freshest.get(&key(f)).copied().flatten();
            old(at).then_some((at.unwrap_or(i64::MIN), f))
        })
        .min_by_key(|(at, _)| *at)
        .map(|(_, f)| f.id.clone())
}

/// The background ask (the usage pipeline's records cadence): the folder
/// [`due`] names, one run at a time, off the pipeline's thread.
pub(crate) fn tick(state: &Arc<AppState>, accounts: &[juggler_core::model::Account]) {
    let now_ms = juggler_core::model::Timestamp::now().millis();
    if !setting_on(state, ALLOWED_KEY).unwrap_or(false)
        || RUNNING.load(std::sync::atomic::Ordering::Acquire)
    {
        return;
    }
    let asked: HashMap<String, i64> = runs()
        .lock()
        .map(|runs| runs.iter().map(|(id, (at, _))| (id.clone(), *at)).collect())
        .unwrap_or_default();
    let Some(folders) = weigh(state, accounts, &asked, now_ms) else {
        return;
    };
    let Some(id) = due(&folders, now_ms) else {
        // 0.5.9 (D-197): no run due: the second route's turn.
        super::app_launch::tick(state, &folders, now_ms);
        return;
    };
    let Ok(Some(ask)) = spec_for(state, &id) else {
        // 0.5.10: never a dead end: a folder [`weigh`] read as askable that
        // has no ask now (its sign-in ended in between) waits out the
        // cadence like one asked, so the next tick names another.
        record(&id, "not_started");
        return;
    };
    RUNNING.store(true, std::sync::atomic::Ordering::Release);
    let state = Arc::clone(state);
    std::thread::spawn(move || {
        record(&id, perform(&state, &ask));
        RUNNING.store(false, std::sync::atomic::Ordering::Release);
    });
}

/// 0.5.9 (D-197): the most a Bot turn waits for stale readings to be
/// asked again (Bot speed: answers aim under 10 s).
pub const BEFORE_ANSWER: Duration = Duration::from_secs(6);

/// 0.5.9 (D-197): before every Bot turn (never by the question's words:
/// the north star has no keyword routing), each Account whose reading is
/// older than [`EVERY_MS`] is asked now, the stalest first, as the
/// background cadence would ask it ([`due`]: once per folder per
/// [`EVERY_MS`]), through a folder whose route has worked this run
/// ([`answerable`]): one never asked, or whose last run failed (its
/// sign-in ended, the folder held, the model reached), is the background
/// cadence's alone, so it never costs a question a wait. With nothing to
/// ask, the wait is none. It waits up to `budget`: a run still going then
/// finishes in the background, and the answer says how old its reading
/// is. How many asks ended in time.
pub fn refresh_before_answer(state: &Arc<AppState>, budget: Duration) -> usize {
    use std::sync::atomic::Ordering;
    let started = std::time::Instant::now();
    let left = || budget.saturating_sub(started.elapsed());
    let mut ended = 0;
    while !left().is_zero() && setting_on(state, ALLOWED_KEY).unwrap_or(false) {
        // A background run in flight: its folder is asked already.
        if RUNNING.load(Ordering::Acquire) {
            // poll: the background usage run ending (a flag, no event to
            // wait on); bounded by `budget` (BEFORE_ANSWER, 6 s), once per
            // Bot question, off the main thread.
            std::thread::sleep(Duration::from_millis(100));
            continue;
        }
        let now_ms = juggler_core::model::Timestamp::now().millis();
        let accounts = state
            .storage
            .lock()
            .ok()
            .and_then(|storage| storage.accounts().list().ok())
            .unwrap_or_default();
        let asked: HashMap<String, i64> = runs()
            .lock()
            .map(|runs| runs.iter().map(|(id, (at, _))| (id.clone(), *at)).collect())
            .unwrap_or_default();
        let outcomes: HashMap<String, &'static str> = runs()
            .lock()
            .map(|runs| {
                runs.iter()
                    .map(|(id, (_, out))| (id.clone(), *out))
                    .collect()
            })
            .unwrap_or_default();
        let Some(id) = weigh(state, &accounts, &asked, now_ms).and_then(|mut folders| {
            // Only a route that has worked is asked; the rest still count
            // toward their Account's freshness.
            for folder in &mut folders {
                folder.on &= answerable(outcomes.get(&folder.id).copied());
            }
            due(&folders, now_ms)
        }) else {
            break;
        };
        let Ok(Some(ask)) = spec_for(state, &id) else {
            break;
        };
        if RUNNING
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            continue;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let run_state = Arc::clone(state);
        std::thread::spawn(move || {
            let outcome = perform(&run_state, &ask);
            record(&id, outcome);
            RUNNING.store(false, Ordering::Release);
            let _ = tx.send(outcome);
        });
        match rx.recv_timeout(left()) {
            Ok("refreshed") => {
                ended += 1;
                // The answer is in the tool's own file: read at the next
                // pass (about a second); the turn's world is read after.
                std::thread::sleep(Duration::from_millis(1_200).min(left()));
            }
            Ok(_) => ended += 1,
            Err(_) => break,
        }
    }
    ended
}

/// 0.5.9 (D-197): whether a Bot question may wait on a folder whose last
/// run this start ended `outcome`: only a route that has worked
/// (`refreshed`, `no_change`).
#[must_use]
pub fn answerable(outcome: Option<&str>) -> bool {
    matches!(outcome, Some("refreshed" | "no_change"))
}

/// Each folder's Account, setting, last ask and newest reading.
fn weigh(
    state: &Arc<AppState>,
    accounts: &[juggler_core::model::Account],
    asked: &HashMap<String, i64>,
    now_ms: i64,
) -> Option<Vec<Weighed>> {
    let on: Vec<bool> = accounts
        .iter()
        .map(|account| setting_on(state, &account_key(account.id.as_str())).unwrap_or(false))
        .collect();
    let askable: Vec<bool> = accounts
        .iter()
        .map(|account| askable(state, account))
        .collect();
    let storage = state.storage.lock().ok()?;
    let subscriptions: HashMap<String, Option<String>> = storage
        .subscriptions()
        .folders()
        .ok()?
        .into_iter()
        .collect();
    let usage = storage.usage();
    Some(
        accounts
            .iter()
            .zip(on)
            .zip(askable)
            .map(|((account, on), askable)| {
                let id = account.id.as_str();
                let newest_ms = [
                    juggler_core::quota::WindowKind::FiveHour,
                    juggler_core::quota::WindowKind::Weekly { anchor_ms: None },
                ]
                .into_iter()
                // The newest only: the span from a minute ago keeps the
                // newest before it, so the whole history is never read.
                .filter_map(|kind| usage.samples_since(id, kind, now_ms - 60_000).ok())
                .flatten()
                .map(|sample| sample.ts)
                .max();
                Weighed {
                    id: id.to_owned(),
                    account: subscriptions.get(id).cloned().flatten(),
                    on,
                    askable,
                    asked_ms: asked.get(id).copied(),
                    newest_ms,
                }
            })
            .collect(),
    )
}

/// Where the account's "ask the tool" stands (read-only).
///
/// # Errors
///
/// As [`status_impl`].
#[tauri::command]
pub async fn quota_probe_status(
    state: tauri::State<'_, Arc<AppState>>,
    account_id: String,
) -> AppResult<ProbeStatusInfo> {
    crate::ipc::blocking(state.inner(), "read the limits probe", move |state| {
        status_impl(state, &account_id)
    })
    .await
}

/// Turns it on for a profile, and asks once.
///
/// # Errors
///
/// As [`turn_on_impl`].
#[tauri::command]
pub async fn quota_probe_turn_on(
    state: tauri::State<'_, Arc<AppState>>,
    account_id: String,
) -> AppResult<ProbeStatusInfo> {
    crate::ipc::blocking(state.inner(), "turn on the limits probe", move |state| {
        turn_on_impl(state, &account_id)
    })
    .await
}

/// Turns it off for a profile.
///
/// # Errors
///
/// As [`turn_off_impl`].
#[tauri::command]
pub async fn quota_probe_turn_off(
    state: tauri::State<'_, Arc<AppState>>,
    account_id: String,
) -> AppResult<ProbeStatusInfo> {
    crate::ipc::blocking(state.inner(), "turn off the limits probe", move |state| {
        turn_off_impl(state, &account_id)
    })
    .await
}

/// Asks now ("Measure now").
///
/// # Errors
///
/// As [`run_now_impl`].
#[tauri::command]
pub async fn quota_probe_run(
    state: tauri::State<'_, Arc<AppState>>,
    account_id: String,
) -> AppResult<ProbeStatusInfo> {
    crate::ipc::blocking(state.inner(), "ask the tool for its limits", move |state| {
        run_now_impl(state, &account_id)
    })
    .await
}

#[cfg(test)]
#[path = "probe_tests.rs"]
mod tests;
