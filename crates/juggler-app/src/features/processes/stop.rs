//! AJ-E2403 (D-41b): the stop of a leftover of a session in the user's own
//! Desktop or CLI app (one not in the spawn ledger).
//!
//! Such a process may be stopped only:
//! - by the user's click ([`execute`], `actor = user:observed`), or by Tier
//!   1 alone ([`execute_as`] with `auto:tier-1`, from
//!   [`crate::features::cleanup::observed`]): its Account opted in, its
//!   session closed between turns, past the grace, after the notice and its
//!   Undo window; never Tier 2;
//! - after the session's own process has ended (every sighting of it is
//!   gone, and the live view no longer lists the session);
//! - when the live process is the sighted one: same pid, start time,
//!   program and boot ([`check`]);
//! - never the app itself, a process inside an app's bundle, the session's
//!   own process, AI Juggler or its hooks and tools, or anything in the
//!   spawn ledger (that is the ledger's own stop);
//! - through the same identity check at the time of the stop, the same
//!   TERM → grace → KILL ladder (this process only) and the same audit,
//!   with its actor and the program's name in place of a command line.

use std::sync::Arc;

use juggler_core::storage::{CleanupAuditRecord, OUTCOME_PENDING, Sighting};

use crate::error::{AppError, AppResult};
use crate::features::kill::KILL_GRACE_SECS;
use crate::features::kill::audit::AuditWriter;
use crate::features::kill::dto::KillExecuteInfo;
use crate::features::kill::dto::KillMemberInfo;
use crate::features::kill::dto::KillMemberOutcome;
use crate::features::kill::dto::KillVerifyInfo;
use crate::state::AppState;

/// The audit's actor for this path.
pub const ACTOR_OBSERVED: &str = "user:observed";

/// Why a stop is refused, in words (the sheet shows the sentence and no
/// stop button).
pub mod refusal {
    /// No sighting of this process.
    pub const UNSEEN: &str =
        "AI Juggler never saw this process in a session, so it won't touch it.";
    /// The live process isn't the sighted one.
    pub const OTHER: &str =
        "This PID now belongs to a different program — AI Juggler will not touch it.";
    /// Its session still runs.
    pub const SESSION_RUNS: &str =
        "Its session is still running. Stop it from the app it runs in, or wait for it to end.";
    /// The session's own process.
    pub const SESSION_ITSELF: &str = "This is the session itself. Close it in the app it runs in.";
    /// An app's process.
    pub const APP: &str = "This is part of an app. Quit the app instead.";
    /// AI Juggler's own.
    pub const OWN: &str = "This is part of AI Juggler.";
    /// The ledger's (use its stop).
    pub const LEDGER: &str = "This one belongs to a session: stop it from that session's page.";
    /// A zombie.
    pub const ZOMBIE: &str =
        "It has already finished and waits for its parent; only the parent can clear it.";
    /// Gone.
    pub const GONE: &str = "It has already ended.";
    /// The process couldn't be read: whether it runs can't be told.
    pub const UNREAD: &str = "AI Juggler couldn't check this process just now, so it won't touch it. Try again in a moment.";
    /// 0.5.6 finding 6: another user's process (or one whose owner can't
    /// be told).
    pub const NOT_MINE: &str = "This process isn't yours, so AI Juggler won't touch it.";
    /// 0.5.6 finding 6: a program of macOS itself.
    pub const SYSTEM: &str = "This is part of the system, so AI Juggler won't stop it.";
    /// R11: a lab's AI Juggler, a process of the Mac it runs on.
    pub const OUTSIDE_LAB: &str =
        "This process isn't part of this lab, so this lab's AI Juggler won't touch it.";
}

/// What the live process is now, as the check needs it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Now {
    /// Its start time, epoch seconds.
    pub start_time: i64,
    /// Its executable path, when readable.
    pub exe: Option<String>,
    /// Its name.
    pub name: String,
    /// A zombie.
    pub zombie: bool,
}

/// Everything the check decides on (gathered fresh at click time).
#[derive(Clone, Debug, Default)]
#[allow(clippy::struct_excessive_bools)] // each a separate leg of the check
pub struct Facts {
    /// The process's sighting.
    pub sighting: Option<Sighting>,
    /// The process now (`None`: gone, or not read).
    pub now: Option<Now>,
    /// The read of the process failed: `now` says nothing.
    pub now_unread: bool,
    /// This boot.
    pub boot_id: String,
    /// Its session's own process(es) still run.
    pub session_alive: bool,
    /// The live view still lists its session.
    pub session_listed: bool,
    /// The pid has a spawn-ledger row on this Mac.
    pub in_ledger: bool,
    /// The pid is a host app's main process.
    pub is_app: bool,
    /// AI Juggler's own pid.
    pub own_pid: u32,
    /// R11: a lab's AI Juggler, and the process isn't the lab's.
    pub outside_lab: bool,
    /// 0.5.6 finding 6: a process outside every session (an outsized one,
    /// or a port holder picked up again): `Some` with what blocks its stop,
    /// if anything (`Some(None)`: nothing). Its "sighting" is the graph's
    /// own identity of it, so the same identity legs hold.
    pub outside: Option<Option<super::adopt::Blocked>>,
}

/// D-41b's identity and safety check, pure: `Ok` only when every leg
/// holds. The order is the law's: never AI Juggler, never the ledger's,
/// never the app, then the sighting (pid, start time, program, boot),
/// then the session's own process, then whether its session ended.
///
/// # Errors
///
/// The refusal in words.
pub fn check(pid: u32, facts: &Facts) -> Result<(), &'static str> {
    if pid <= 1 || pid == facts.own_pid {
        return Err(refusal::OWN);
    }
    if facts.outside_lab {
        return Err(refusal::OUTSIDE_LAB);
    }
    if facts.in_ledger {
        return Err(refusal::LEDGER);
    }
    if facts.is_app {
        return Err(refusal::APP);
    }
    if let Some(Some(blocked)) = facts.outside {
        return Err(blocked.refusal());
    }
    let Some(sighting) = facts.sighting.as_ref() else {
        return Err(refusal::UNSEEN);
    };
    let Some(now) = facts.now.as_ref() else {
        return Err(if facts.now_unread {
            refusal::UNREAD
        } else {
            refusal::GONE
        });
    };
    if sighting.boot_id != facts.boot_id || sighting.pid != pid {
        return Err(refusal::OTHER);
    }
    if now.start_time != sighting.start_time {
        return Err(refusal::OTHER);
    }
    let program = now
        .exe
        .as_deref()
        .map_or(now.name.as_str(), super::roles::program_name);
    if program != sighting.exe_name {
        return Err(refusal::OTHER);
    }
    if let Some(exe) = now.exe.as_deref()
        && crate::features::conversations::places::outer_bundle(std::path::Path::new(exe)).is_some()
    {
        return Err(refusal::APP);
    }
    if program == juggler_agentbridge::wire::PROGRAM {
        return Err(refusal::OWN);
    }
    if now.zombie {
        return Err(refusal::ZOMBIE);
    }
    if sighting.session_root {
        return Err(refusal::SESSION_ITSELF);
    }
    if facts.session_alive || facts.session_listed {
        return Err(refusal::SESSION_RUNS);
    }
    Ok(())
}

/// The process now, from one targeted read (no scan, no environment). The
/// read asks for AI Juggler's own process too, by the live look's rule
/// ([`crate::features::conversations::procs::sees`]): a read that doesn't
/// find it failed, so a process it lacks can't be called gone.
#[must_use]
pub fn read_now(pid: u32) -> Seen {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, UpdateKind};
    let me = std::process::id();
    let mut system = sysinfo::System::new();
    // Each pid once: sysinfo drops a process named twice in one read.
    let targets = [sysinfo::Pid::from_u32(pid), sysinfo::Pid::from_u32(me)];
    let targets = if pid == me {
        &targets[1..]
    } else {
        &targets[..]
    };
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(targets),
        true,
        ProcessRefreshKind::nothing()
            .without_tasks()
            .with_exe(UpdateKind::Always),
    );
    let mut read: std::collections::HashMap<u32, Now> = system
        .processes()
        .iter()
        .map(|(found, process)| {
            (
                found.as_u32(),
                Now {
                    start_time: i64::try_from(process.start_time()).unwrap_or_default(),
                    exe: process.exe().map(|exe| exe.to_string_lossy().into_owned()),
                    name: process.name().to_string_lossy().into_owned(),
                    zombie: process.status() == sysinfo::ProcessStatus::Zombie,
                },
            )
        })
        .collect();
    if !crate::features::conversations::procs::sees(&read, me) {
        return Seen::Unread;
    }
    read.remove(&pid).map_or(Seen::Gone, Seen::Running)
}

/// What one targeted read of a process says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seen {
    /// It runs, as read now.
    Running(Now),
    /// The read worked and it wasn't there: it has ended.
    Gone,
    /// The read itself failed: whether it runs can't be told.
    Unread,
}

/// Gathers the facts for `pid` now: its sighting (memory, else the store),
/// the live process, its session's own processes, the ledger, the apps.
#[must_use]
pub fn facts_now(state: &Arc<AppState>, pid: u32, start: Option<i64>) -> Facts {
    facts_with(state, pid, start, &read_now)
}

/// [`facts_now`] with each process read by `read`.
pub(crate) fn facts_with(
    state: &Arc<AppState>,
    pid: u32,
    start: Option<i64>,
    read: &dyn Fn(u32) -> Seen,
) -> Facts {
    let boot_id = state.ledger.boot_id().to_owned();
    let mut sighting = start.and_then(|start| state.processes.sighting(pid, start));
    // 0.5.6 finding 6: a process outside every session, as the graph
    // lists it (never sighted in a session: its identity is the graph's).
    let outside = sighting
        .is_none()
        .then(|| start.and_then(|start| state.processes.outside(pid, start)))
        .flatten();
    let mut roots: Vec<Sighting> = Vec::new();
    if let Ok(storage) = state.storage.lock() {
        let repo = storage.sightings();
        if sighting.is_none() && outside.is_none() {
            sighting = match start {
                Some(start) => repo.get(pid, start, &boot_id).ok().flatten(),
                None => repo.latest_of(pid, &boot_id).ok().flatten(),
            };
        }
        if let Some(sighting) = sighting.as_ref() {
            roots = repo
                .session_roots(&sighting.session_id, &boot_id)
                .unwrap_or_default();
        }
    }
    // Not known is never "not running": a session process that couldn't
    // be read counts as running, so nothing of its session is stopped.
    let session_alive = roots.iter().any(|root| match read(root.pid) {
        Seen::Running(now) => now.start_time == root.start_time && !now.zombie,
        Seen::Unread => true,
        Seen::Gone => false,
    });
    let session_listed = sighting.as_ref().is_some_and(|sighting| {
        state
            .conversations
            .live_model()
            .entries
            .iter()
            .any(|entry| {
                entry.tool == sighting.tool
                    && entry.session_id == sighting.session_id
                    && !entry.places.is_empty()
            })
    });
    let (now, now_unread) = match read(pid) {
        Seen::Running(now) => (Some(now), false),
        Seen::Gone => (None, false),
        Seen::Unread => (None, true),
    };
    let outside_blocked = outside.as_ref().map(|outside| {
        let exe = now
            .as_ref()
            .map(|now| now.exe.clone().unwrap_or_else(|| now.name.clone()))
            .unwrap_or_default();
        super::adopt::blocked(
            pid,
            &exe,
            super::adopt::mine(pid),
            now.as_ref().is_some_and(|now| now.zombie),
            outside.their_session_runs,
            std::process::id(),
        )
    });
    if let Some(outside) = outside.as_ref() {
        sighting = Some(outside.identity(&boot_id));
    }
    let machine = crate::commands::local_machine_id(state);
    let in_ledger = state
        .ledger
        .live_rows(&machine)
        .unwrap_or_default()
        .iter()
        .any(|row| row.pid == Some(pid));
    let is_app = state
        .conversations
        .live_model()
        .entries
        .iter()
        .any(|entry| {
            entry
                .places
                .iter()
                .any(|place| place.host.as_ref().is_some_and(|host| host.pid == pid))
        });
    Facts {
        sighting,
        now,
        now_unread,
        boot_id,
        session_alive,
        session_listed,
        in_ledger,
        is_app,
        own_pid: std::process::id(),
        outside_lab: super::lab_scope::outside(pid),
        outside: outside_blocked,
    }
}

/// The verify sheet for another app's leftover: the check's verdict now,
/// and what the sheet shows (its program, what it holds). Zero signals.
#[must_use]
pub fn verify(state: &Arc<AppState>, pid: u32, start: Option<i64>) -> KillVerifyInfo {
    let facts = facts_now(state, pid, start);
    let verdict = check(pid, &facts);
    let sighting = facts.sighting.clone();
    let exe_path = facts
        .now
        .as_ref()
        .and_then(|now| now.exe.clone())
        .unwrap_or_default();
    let (cmdline, cwd) = juggler_supervisor::tree::live_details(pid).unwrap_or_default();
    let ports: Vec<u16> = crate::features::port::ports_held_by(pid)
        .unwrap_or_default()
        .split(',')
        .filter_map(|port| port.parse().ok())
        .collect();
    let role = super::roles::role_of(&exe_path, &cmdline, false);
    KillVerifyInfo {
        machine_id: crate::commands::local_machine_id(state).as_str().to_owned(),
        pid,
        session: sighting
            .as_ref()
            .map(|sighting| sighting.session_id.clone())
            .unwrap_or_default(),
        verified: verdict.is_ok(),
        refusal: verdict.err().map(str::to_owned),
        exe_path: exe_path.clone(),
        cmdline: cmdline.clone(),
        cwd,
        ports,
        pgid: None,
        escaped_group: false,
        members: vec![KillMemberInfo {
            pid,
            pgid: None,
            exe: super::roles::program_name(&exe_path).to_owned(),
            cmdline,
            role_guess: role.cleanup_word(),
            unsaved_state_warning: matches!(
                role,
                super::roles::Role::McpServer
                    | super::roles::Role::Shell
                    | super::roles::Role::Database
            )
            .then(|| format!("Includes a {} that may hold unsaved state.", role.words())),
            from_ledger: false,
        }],
        tree_pids: vec![pid],
        platform: if cfg!(windows) {
            "TerminateProcess only".to_owned()
        } else {
            "TERM → grace → KILL".to_owned()
        },
        grace_secs: crate::features::cleanup::sweep::setting_u64(
            state,
            "kill_grace_secs",
            KILL_GRACE_SECS,
        ),
        provider: sighting.map(|sighting| sighting.tool).unwrap_or_default(),
        account_id: None,
        project_id: None,
    }
}

/// The audit record for this path: the program's name and the keyed hash
/// stand in for the command line (D-41: the line is never stored).
fn record(
    state: &Arc<AppState>,
    actor: &str,
    sighting: &Sighting,
    ports: Option<&str>,
    outside: bool,
) -> CleanupAuditRecord {
    CleanupAuditRecord {
        id: 0,
        at_ms: crate::commands::now_millis(),
        actor: actor.to_owned(),
        pid: sighting.pid,
        pgid: None,
        exe_path: sighting.exe_name.clone(),
        cmdline_hash: sighting.cmd_hash.clone(),
        cmdline_trunc: sighting.exe_name.clone(),
        session_id: sighting.session_id.clone(),
        provider: sighting.tool.clone(),
        account_id: None,
        project_id: None,
        machine_id: crate::commands::local_machine_id(state).as_str().to_owned(),
        identity: if outside {
            format!(
                "outside a session: pid {} start {} program {} boot {} — matched; yours, not the system's or an app's",
                sighting.pid, sighting.start_time, sighting.exe_name, sighting.boot_id
            )
        } else {
            format!(
                "sighting: pid {} start {} program {} boot {} — matched; session ended",
                sighting.pid, sighting.start_time, sighting.exe_name, sighting.boot_id
            )
        },
        scope: "pid".to_owned(),
        outcome: OUTCOME_PENDING.to_owned(),
        ports_before: ports.map(str::to_owned),
        ports_after: None,
    }
}

/// The user's stop of a leftover (their click): [`execute_as`] with
/// `actor = user:observed`.
///
/// # Errors
///
/// [`AppError::AuditUnavailable`] when the intent can't be written (no
/// audit, no stop).
pub fn execute(
    state: &Arc<AppState>,
    audit: &dyn AuditWriter,
    pid: u32,
    start: Option<i64>,
    cancel_flag: &Arc<std::sync::atomic::AtomicBool>,
) -> AppResult<KillExecuteInfo> {
    execute_as(state, audit, ACTOR_OBSERVED, pid, start, cancel_flag)
}

/// The stop of a leftover by `actor` (the user's click, or Tier 1): the
/// full identity check again NOW (pid, start time, program, boot; never an
/// app, a bundle's process, AI Juggler or its hooks: a reused pid gets zero
/// signals), the audit intent before any signal, then TERM → grace → KILL
/// for this process only.
///
/// # Errors
///
/// [`AppError::AuditUnavailable`] when the intent can't be written (no
/// audit, no stop).
pub fn execute_as(
    state: &Arc<AppState>,
    audit: &dyn AuditWriter,
    actor: &str,
    pid: u32,
    start: Option<i64>,
    cancel_flag: &Arc<std::sync::atomic::AtomicBool>,
) -> AppResult<KillExecuteInfo> {
    let facts = facts_now(state, pid, start);
    if let Err(copy) = check(pid, &facts) {
        return Ok(crate::features::kill::refused_kill(pid, copy));
    }
    let Some(sighting) = facts.sighting.clone() else {
        return Ok(crate::features::kill::refused_kill(pid, refusal::UNSEEN));
    };
    let ports_before = crate::features::port::ports_held_by(pid);
    let intent = audit
        .intent(&record(
            state,
            actor,
            &sighting,
            ports_before.as_deref(),
            facts.outside.is_some(),
        ))
        .map_err(|_| AppError::AuditUnavailable)?;
    let cancel = Arc::clone(cancel_flag);
    // The last check, a moment before the first signal.
    // A read that failed sends nothing and is never told as "gone".
    let expected = sighting.start_time;
    let unread = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let members = {
        let unread = Arc::clone(&unread);
        move || match read_now(pid) {
            Seen::Running(now) if now.start_time == expected && !now.zombie => vec![pid],
            Seen::Running(_) | Seen::Gone => Vec::new(),
            Seen::Unread => {
                unread.store(true, std::sync::atomic::Ordering::Relaxed);
                Vec::new()
            }
        }
    };
    let outcome = juggler_supervisor::terminate_group(
        std::time::Duration::from_secs(crate::features::cleanup::sweep::setting_u64(
            state,
            "kill_grace_secs",
            KILL_GRACE_SECS,
        )),
        members,
        move || cancel.load(std::sync::atomic::Ordering::Relaxed),
    );
    let (still_holding, reoffer_pid) = crate::features::kill::still_holding_report(
        ports_before.as_deref(),
        pid,
        outcome.cancelled,
    );
    let unread = unread.load(std::sync::atomic::Ordering::Relaxed);
    let none_word = if unread {
        juggler_supervisor::tree::ProcessOutcome::CouldNotSignal.as_str()
    } else {
        "already gone"
    };
    if !outcome.cancelled {
        let words = if outcome.members.is_empty() {
            format!("pid {pid}: {none_word}")
        } else {
            outcome
                .members
                .iter()
                .map(|(pid, outcome)| format!("pid {pid}: {}", outcome.as_str()))
                .collect::<Vec<_>>()
                .join("; ")
        };
        let after = still_holding
            .iter()
            .map(|held| held.port.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let _ = audit.complete(
            intent,
            &words,
            (!after.is_empty()).then_some(after.as_str()),
        );
    }
    let members: Vec<KillMemberOutcome> = if outcome.members.is_empty() {
        vec![KillMemberOutcome {
            pid,
            outcome: none_word.into(),
        }]
    } else {
        outcome
            .members
            .iter()
            .map(|(pid, outcome)| KillMemberOutcome {
                pid: *pid,
                outcome: outcome.as_str().to_owned(),
            })
            .collect()
    };
    Ok(KillExecuteInfo {
        refusal: None,
        all_succeeded: if outcome.members.is_empty() {
            !unread
        } else {
            outcome.all_succeeded()
        },
        members,
        cancelled: outcome.cancelled,
        still_holding,
        reoffer_pid,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sighting(root: bool) -> Sighting {
        Sighting {
            pid: 4242,
            start_time: 1_000,
            boot_id: "boot-1".into(),
            exe_name: "node".into(),
            cmd_hash: "h".into(),
            tool: "tool-a".into(),
            session_id: "conv-1".into(),
            app: Some("An app".into()),
            session_root: root,
            parent_pid: Some(1),
            first_seen: 0,
            last_seen: 0,
        }
    }

    fn facts() -> Facts {
        Facts {
            sighting: Some(sighting(false)),
            now: Some(Now {
                start_time: 1_000,
                exe: Some("/usr/local/bin/node".into()),
                name: "node".into(),
                zombie: false,
            }),
            boot_id: "boot-1".into(),
            own_pid: 99,
            ..Facts::default()
        }
    }

    #[test]
    fn a_verified_leftover_of_an_ended_session_may_be_stopped() {
        assert_eq!(check(4242, &facts()), Ok(()));
    }

    /// Processes lab 2026-10-26, bug 3: Homebrew's python runs from a
    /// `Python.app` inside its framework. That is a command-line program,
    /// not an app the user quits, so its leftover may be stopped.
    #[test]
    fn a_framework_bundled_interpreter_is_no_app() {
        let mut case = facts();
        case.sighting.as_mut().unwrap().exe_name = "Python".into();
        case.now.as_mut().unwrap().exe = Some(
            "/opt/homebrew/Cellar/python@3.14/3.14.0/Frameworks/Python.framework/Versions/3.14/Resources/Python.app/Contents/MacOS/Python".into(),
        );
        case.now.as_mut().unwrap().name = "Python".into();
        assert_eq!(check(4242, &case), Ok(()));
    }

    /// Every leg of the identity check fails closed.
    #[test]
    fn the_identity_check_fails_closed_on_every_leg() {
        type Case = (&'static str, Box<dyn Fn(&mut Facts)>, &'static str);
        let cases: Vec<Case> = vec![
            (
                "start time",
                Box::new(|f| f.now.as_mut().unwrap().start_time = 1_001),
                refusal::OTHER,
            ),
            (
                "program",
                Box::new(|f| f.now.as_mut().unwrap().exe = Some("/bin/zsh".into())),
                refusal::OTHER,
            ),
            (
                "boot",
                Box::new(|f| f.boot_id = "boot-2".into()),
                refusal::OTHER,
            ),
            ("gone", Box::new(|f| f.now = None), refusal::GONE),
            ("unseen", Box::new(|f| f.sighting = None), refusal::UNSEEN),
            (
                "zombie",
                Box::new(|f| f.now.as_mut().unwrap().zombie = true),
                refusal::ZOMBIE,
            ),
            (
                "session runs",
                Box::new(|f| f.session_alive = true),
                refusal::SESSION_RUNS,
            ),
            (
                "session listed",
                Box::new(|f| f.session_listed = true),
                refusal::SESSION_RUNS,
            ),
            (
                "session itself",
                Box::new(|f| f.sighting = Some(sighting(true))),
                refusal::SESSION_ITSELF,
            ),
            ("ledger", Box::new(|f| f.in_ledger = true), refusal::LEDGER),
            ("app", Box::new(|f| f.is_app = true), refusal::APP),
            (
                // AJ-E2403 R2: AI Juggler's own hook, sighted as it ran.
                "AI Juggler's hook",
                Box::new(|f| {
                    f.now.as_mut().unwrap().exe = Some("/usr/local/bin/juggler-agent".into());
                    f.sighting.as_mut().unwrap().exe_name = "juggler-agent".into();
                }),
                refusal::OWN,
            ),
            (
                "inside an app",
                Box::new(|f| {
                    f.now.as_mut().unwrap().exe =
                        Some("/Applications/An.app/Contents/Helpers/node".into());
                }),
                refusal::APP,
            ),
        ];
        for (leg, change, expected) in cases {
            let mut case = facts();
            change(&mut case);
            assert_eq!(check(4242, &case), Err(expected), "leg: {leg}");
        }
        assert_eq!(check(99, &facts()), Err(refusal::OWN), "AI Juggler itself");
        assert_eq!(check(1, &facts()), Err(refusal::OWN), "launchd");
    }

    /// Pids far above any real one: nothing runs there.
    const ROOT: u32 = 4_100_001;
    const LEFT: u32 = 4_100_002;

    /// An app state whose store holds a closed session's own process
    /// ([`ROOT`], started at 900) and a process it left ([`LEFT`], a
    /// `node` started at 1,000), sighted in this boot.
    fn sighted() -> (tempfile::TempDir, Arc<AppState>) {
        let dir = tempfile::tempdir().unwrap();
        let state = Arc::new(AppState::init(dir.path().join("data")).unwrap());
        let boot_id = state.ledger.boot_id().to_owned();
        let mut root = sighting(true);
        root.pid = ROOT;
        root.start_time = 900;
        root.exe_name = "claude".into();
        let mut left = sighting(false);
        left.pid = LEFT;
        left.parent_pid = Some(ROOT);
        for one in [&mut root, &mut left] {
            one.boot_id.clone_from(&boot_id);
        }
        state
            .storage
            .lock()
            .unwrap()
            .sightings()
            .record(&[root, left])
            .unwrap();
        (dir, state)
    }

    fn running(start_time: i64, exe: &str) -> Seen {
        Seen::Running(Now {
            start_time,
            exe: Some(exe.into()),
            name: exe.rsplit('/').next().unwrap_or(exe).into(),
            zombie: false,
        })
    }

    /// The left process runs as sighted; its session's own process is
    /// read as `root`.
    fn verdict(state: &Arc<AppState>, root: Seen, left: Seen) -> Result<(), &'static str> {
        let read = move |pid: u32| match pid {
            ROOT => root.clone(),
            LEFT => left.clone(),
            _ => Seen::Gone,
        };
        check(LEFT, &facts_with(state, LEFT, Some(1_000), &read))
    }

    /// A session's own process that couldn't be read is taken as still
    /// running, so no stop goes ahead: Tier 1's (`cleanup::observed`) and
    /// the user's click ([`execute`], and its verify sheet) both decide by
    /// this check.
    #[test]
    fn an_unreadable_session_process_counts_as_running_and_refuses_the_stop() {
        let (_dir, state) = sighted();
        assert_eq!(
            verdict(&state, Seen::Unread, running(1_000, "/usr/local/bin/node")),
            Err(refusal::SESSION_RUNS)
        );
    }

    /// A session's own process that the read found gone still lets the
    /// stop go ahead.
    #[test]
    fn a_session_process_really_gone_still_allows_the_stop() {
        let (_dir, state) = sighted();
        assert_eq!(
            verdict(&state, Seen::Gone, running(1_000, "/usr/local/bin/node")),
            Ok(())
        );
        assert_eq!(
            verdict(
                &state,
                running(901, "/usr/local/bin/claude"),
                running(1_000, "/usr/local/bin/node")
            ),
            Ok(()),
            "its pid reused by another process: it has ended"
        );
    }

    /// A process that couldn't be read is never stopped and never said
    /// to have ended.
    #[test]
    fn an_unreadable_process_is_refused_and_never_called_ended() {
        let (_dir, state) = sighted();
        let verdict = verdict(&state, Seen::Gone, Seen::Unread);
        assert!(verdict.is_err(), "no stop without a read");
        assert_ne!(verdict, Err(refusal::GONE), "it may still run");
    }

    /// AI Juggler's own process, the one its read always asks for beside
    /// the target, reads as running when it is the target too.
    #[test]
    fn this_apps_own_process_reads_as_running() {
        assert!(
            matches!(read_now(std::process::id()), Seen::Running(now) if now.start_time > 0),
            "this test's own process runs, its start time read"
        );
    }
}
