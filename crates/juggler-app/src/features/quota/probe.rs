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
//! - While on, it runs at most every [`EVERY_MS`] per profile, only while
//!   the profile is in use (usage in the last hour) and its newest reading
//!   is older than that; or once when asked ("Measure now").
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
/// "In use": usage seen this recently.
const IN_USE_MS: i64 = 60 * 60_000;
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
    /// sign-in here has ended), `failed`, `timed_out`, `not_started`.
    pub last_outcome: Option<String>,
}

fn runs() -> &'static Mutex<HashMap<String, (i64, &'static str)>> {
    static RUNS: OnceLock<Mutex<HashMap<String, (i64, &'static str)>>> = OnceLock::new();
    RUNS.get_or_init(|| Mutex::new(HashMap::new()))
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

/// Asks once: the outcome ([`ProbeStatusInfo::last_outcome`]).
fn perform(state: &Arc<AppState>, ask: &Ask) -> &'static str {
    match ask {
        Ask::Command {
            spec,
            adapter,
            state_dir,
        } => {
            let before = adapter.limits_probe_reading_at(state_dir);
            let end = run(spec, TIMEOUT);
            let after = adapter.limits_probe_reading_at(state_dir);
            let signed_out = adapter.limits_probe_signed_out(&end.stderr);
            command_outcome(end.ended, before, after, signed_out)
        }
        Ask::Service(adapter, account) => match adapter.plan_usage(account) {
            Some(Ok(reading)) => keep(state, account.id.as_str(), &reading),
            // Why, in words, is the adapter's; only that it failed is kept.
            Some(Err(_)) => "failed",
            None => "not_started",
        },
    }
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
/// `timed_out` (stopped) or `not_started`, and the start of its error
/// output (at most [`STDERR_MAX`] bytes), read only to tell an ended
/// sign-in apart and never kept or logged.
#[derive(Debug)]
pub struct RunEnd {
    /// How it ended.
    pub ended: &'static str,
    /// Its error output, cut at [`STDERR_MAX`].
    pub stderr: String,
}

/// The most error output read from one run (Claude Code's warnings are a
/// line or two).
pub const STDERR_MAX: u64 = 8 * 1024;

/// Runs one probe and waits at most `timeout` ([`RunEnd`]). Its standard
/// output goes nowhere; its error output is read only to tell how it
/// ended: never kept, never logged.
#[must_use]
pub fn run(spec: &juggler_adapter::LaunchSpec, timeout: Duration) -> RunEnd {
    let ended = |ended: &'static str, stderr: String| RunEnd { ended, stderr };
    // The adapter names a folder of AI Juggler's own; it is made only now,
    // so a read of the probe's status leaves nothing behind.
    if std::fs::create_dir_all(&spec.cwd).is_err() {
        return ended("not_started", String::new());
    }
    let mut command = std::process::Command::new(&spec.program);
    command
        .args(&spec.args)
        .current_dir(&spec.cwd)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped());
    juggler_adapter::launch::apply_env(&mut command, &spec.env);
    let Ok(mut child) = command.spawn() else {
        return ended("not_started", String::new());
    };
    // Read on its own thread, the rest drained, so a chatty run never
    // blocks on a full pipe. Its words are waited for a moment only: a
    // process the run left behind may hold the pipe open, and then the
    // run ends without them (the thread ends with that process).
    let (sent, reader) = std::sync::mpsc::channel::<String>();
    if let Some(mut pipe) = child.stderr.take() {
        std::thread::spawn(move || {
            use std::io::Read as _;
            let mut kept = Vec::new();
            let _ = (&mut pipe).take(STDERR_MAX).read_to_end(&mut kept);
            let _ = sent.send(String::from_utf8_lossy(&kept).into_owned());
            let _ = std::io::copy(&mut pipe, &mut std::io::sink());
        });
    }
    let said = |reader: std::sync::mpsc::Receiver<String>| {
        reader
            .recv_timeout(Duration::from_secs(2))
            .unwrap_or_default()
    };
    let started = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let how = if status.success() { "ran" } else { "failed" };
                return ended(how, said(reader));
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
                return ended("timed_out", said(reader));
            }
        }
    }
}

/// A background run is under way (one at a time).
static RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The background ask (the usage pipeline's records cadence): for each
/// profile it is on for, in use, whose newest reading is older than
/// [`EVERY_MS`] and that wasn't asked in that long. One run at a time, off
/// the pipeline's thread.
pub(crate) fn tick(state: &Arc<AppState>, accounts: &[juggler_core::model::Account]) {
    let now_ms = juggler_core::model::Timestamp::now().millis();
    if !setting_on(state, ALLOWED_KEY).unwrap_or(false)
        || RUNNING.load(std::sync::atomic::Ordering::Acquire)
    {
        return;
    }
    let due = accounts.iter().find_map(|account| {
        let id = account.id.as_str();
        if !setting_on(state, &account_key(id)).unwrap_or(false) {
            return None;
        }
        let asked = runs().lock().ok()?.get(id).map(|(at, _)| *at);
        if asked.is_some_and(|at| now_ms.saturating_sub(at) < EVERY_MS) {
            return None;
        }
        let storage = state.storage.lock().ok()?;
        let usage = storage.usage();
        let in_use = !usage
            .events_for_account(id, now_ms - IN_USE_MS)
            .ok()?
            .is_empty();
        let newest = [
            juggler_core::quota::WindowKind::FiveHour,
            juggler_core::quota::WindowKind::Weekly { anchor_ms: None },
        ]
        .into_iter()
        // The newest only: the span from a minute ago keeps the newest
        // before it, so the whole history is never read for one time.
        .filter_map(|kind| usage.samples_since(id, kind, now_ms - 60_000).ok())
        .flatten()
        .map(|sample| sample.ts)
        .max();
        let old = newest.is_none_or(|ts| now_ms.saturating_sub(ts) >= EVERY_MS);
        drop(storage);
        (in_use && old).then(|| id.to_owned())
    });
    let Some(id) = due else {
        return;
    };
    let Ok(Some(ask)) = spec_for(state, &id) else {
        return;
    };
    RUNNING.store(true, std::sync::atomic::Ordering::Release);
    let state = Arc::clone(state);
    std::thread::spawn(move || {
        record(&id, perform(&state, &ask));
        RUNNING.store(false, std::sync::atomic::Ordering::Release);
    });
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
