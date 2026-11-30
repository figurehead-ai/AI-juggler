//! AJ-E1607 R2: each account's session host (Hermes Agent's gateway,
//! [`juggler_adapter::ToolLaunch::session_host`]): started before the first
//! session AI Juggler runs on the account, held by each of its sessions,
//! ended after the last.
//!
//! A host is a process of its own group, so a crash of AI Juggler would
//! leave it running. Each one started is recorded in AI Juggler's own
//! folder (`session-hosts.json`: its account, pid, start time and program
//! name, as the process table gives them) and the record is cleared when
//! it stops. At the next start, before any session, every recorded host is
//! ended, but only after the process table shows the same process (pid,
//! start time to the microsecond, program name; never its environment,
//! D-37). A pid reused by another process, or a host AI Juggler didn't
//! start, is never signalled. The process ledger (`process_ledger`) isn't
//! used: its rows are a session's tree, which its reconciler adopts,
//! offers in the Cleanup Centre and verifies by its own rules; a host
//! belongs to an account and outlives each session.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use juggler_adapter::HarnessAdapter;
use juggler_adapter::adapter::SessionHost;
use juggler_core::model::{Account, SessionId};

use crate::state::AppState;

/// The record's file in AI Juggler's own folder.
const RECORD: &str = "session-hosts.json";
/// How long an ended host's group may take to go before it is killed.
const GRACE: Duration = Duration::from_secs(3);

/// An account's session host and the sessions holding it.
struct Held {
    host: Box<dyn SessionHost>,
    sessions: BTreeSet<String>,
}

fn hosts() -> &'static Mutex<BTreeMap<String, Held>> {
    static HOSTS: OnceLock<Mutex<BTreeMap<String, Held>>> = OnceLock::new();
    HOSTS.get_or_init(Default::default)
}

/// One recorded host: whose it is, and the process as the table gave it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Recorded {
    /// The account (App folder) it serves.
    pub account: String,
    /// Its pid, its group's leader.
    pub pid: u32,
    /// Its start, epoch seconds.
    pub start_secs: u64,
    /// The microseconds within that second.
    pub start_micros: u64,
    /// Its program's name, as the kernel lists it.
    pub name: String,
}

fn record_path(state: &AppState) -> PathBuf {
    state.data_dir.join(RECORD)
}

/// The recorded hosts (none when the file is missing or unreadable).
#[must_use]
pub fn recorded(data_dir: &Path) -> Vec<Recorded> {
    std::fs::read(data_dir.join(RECORD))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn write_record(state: &AppState, rows: &[Recorded]) {
    let path = record_path(state);
    if rows.is_empty() {
        let _ = std::fs::remove_file(&path);
        return;
    }
    let Ok(text) = serde_json::to_vec_pretty(rows) else {
        return;
    };
    let staged = path.with_extension("json.tmp");
    if std::fs::write(&staged, text).is_ok() {
        let _ = std::fs::rename(&staged, &path);
    }
}

/// `pid` as the process table lists it now (a zombie isn't running).
fn listed(pid: u32) -> Option<juggler_proc_list::Listed> {
    juggler_proc_list::list()?
        .into_iter()
        .find(|row| row.pid == pid && !row.zombie)
}

fn note(state: &AppState, account: &str, pid: u32) {
    let Some(row) = listed(pid) else {
        return;
    };
    let mut rows = recorded(&state.data_dir);
    rows.retain(|old| old.account != account);
    rows.push(Recorded {
        account: account.to_owned(),
        pid,
        start_secs: row.start_secs,
        start_micros: row.start_micros,
        name: row.name,
    });
    write_record(state, &rows);
}

fn forget(state: &AppState, account: &str) {
    let mut rows = recorded(&state.data_dir);
    let before = rows.len();
    rows.retain(|old| old.account != account);
    if rows.len() != before {
        write_record(state, &rows);
    }
}

/// Session `id` holds `account`'s session host, started now if none runs:
/// once for all its sessions; one that ended (crashed) is reaped with its
/// group and started again. A tool with none, or a host that can't start,
/// leaves the session as it was (its own client starts the tool's own).
pub(crate) fn hold(
    state: &Arc<AppState>,
    adapter: &dyn HarnessAdapter,
    account: &Account,
    id: &SessionId,
) {
    let Ok(mut hosts) = hosts().lock() else {
        return;
    };
    let key = account.id.as_str().to_owned();
    let mut sessions = BTreeSet::new();
    if let Some(mut held) = hosts.remove(&key) {
        if held.host.running() {
            held.sessions.insert(id.as_str().to_owned());
            hosts.insert(key, held);
            return;
        }
        sessions = held.sessions;
        held.host.stop();
        forget(state, &key);
    }
    match adapter.session_host(account) {
        Ok(Some(host)) => {
            note(state, &key, host.pid());
            sessions.insert(id.as_str().to_owned());
            hosts.insert(key, Held { host, sessions });
        }
        Ok(None) => {}
        Err(error) => tracing::info!(
            target: "aij::flow",
            flow = "launch",
            step = "session-host",
            tool = account.harness.as_str(),
            said = %error,
        ),
    }
}

/// Session `id` no longer holds its account's session host (it ended, or
/// never started); the host ends with the last, and leaves the record.
pub(crate) fn release(state: &AppState, id: &SessionId) {
    let Ok(mut hosts) = hosts().lock() else {
        return;
    };
    let Some(key) = hosts
        .iter_mut()
        .find_map(|(key, held)| held.sessions.remove(id.as_str()).then(|| key.clone()))
    else {
        return;
    };
    if hosts.get(&key).is_some_and(|held| held.sessions.is_empty())
        && let Some(held) = hosts.remove(&key)
    {
        held.host.stop();
        forget(state, &key);
    }
}

/// An ended session lets go of its account's session host (Hermes'
/// gateway), which ends with the last; a crash included.
pub(crate) fn release_at_exit(state: &AppState, event: &juggler_supervisor::LifecycleEvent) {
    if let juggler_supervisor::LifecycleEvent::Exited { session, .. } = event {
        release(state, session);
    }
}

/// At a start, before any session: each host a crash of AI Juggler left
/// (in the record, held by no session of this run) is ended with its
/// group, once the process table shows the very process recorded (pid,
/// start time, program name); anything else is left alone. The record is
/// cleared either way. Returns the pids ended.
pub fn reap_left(state: &AppState) -> Vec<u32> {
    let held: BTreeSet<String> = hosts()
        .lock()
        .map(|hosts| hosts.keys().cloned().collect())
        .unwrap_or_default();
    let (mine, left): (Vec<_>, Vec<_>) = recorded(&state.data_dir)
        .into_iter()
        .partition(|row| held.contains(&row.account));
    let mut ended = Vec::new();
    for row in left {
        let same = listed(row.pid).is_some_and(|now| {
            now.start_secs == row.start_secs
                && now.start_micros == row.start_micros
                && now.name == row.name
        });
        if !same {
            continue;
        }
        if juggler_adapter::process::end_group(row.pid, false).is_ok() {
            let until = Instant::now() + GRACE;
            // poll: the group ending after SIGTERM, bounded by the grace,
            // once per host a crash left.
            while listed(row.pid).is_some() && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(50));
            }
            let _ = juggler_adapter::process::end_group(row.pid, true);
            ended.push(row.pid);
        }
    }
    write_record(state, &mine);
    ended
}

/// How many sessions hold `account`'s session host, `None` when none runs
/// (for tests and diagnostics).
#[must_use]
pub fn holders(account: &str) -> Option<usize> {
    hosts()
        .lock()
        .ok()
        .and_then(|hosts| hosts.get(account).map(|held| held.sessions.len()))
}

/// A crash, for tests: `account`'s host is let go of without being ended
/// (no drop, no stop, the record kept), as when AI Juggler's process dies.
#[doc(hidden)]
pub fn forget_as_a_crash_does(account: &str) {
    if let Ok(mut hosts) = hosts().lock()
        && let Some(held) = hosts.remove(account)
    {
        std::mem::forget(held.host);
    }
}
