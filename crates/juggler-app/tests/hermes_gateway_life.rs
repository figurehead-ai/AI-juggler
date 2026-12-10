//! AJ-E1607 R2 on real launches: a Hermes App's gateway, owned by AI
//! Juggler, lives as long as the App's sessions do. A stand-in `hermes`
//! (its chat waits; `gateway run` records itself in the home as Hermes
//! does and forks a worker; `gateway stop` ends the recorded one) runs
//! through the app's one spawn path and its lifecycle forwarder. Nothing
//! real is run.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    reason = "a test: a failed step fails the test"
)]
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use juggler_adapter::AdapterRegistry;
use juggler_adapters::{HERMES_ID, HermesAdapter};
use juggler_app::features::sessions::{hosts, lifecycle};
use juggler_app::state::AppState;

/// The stand-in: a chat that waits until it is ended; the gateway as
/// Hermes records it.
const STUB: &str = r#"#!/bin/sh
if [ "$1" = "--version" ]; then echo "Hermes Agent v0.22.3 (2026.9.24)"; exit 0; fi
home="${HERMES_HOME:-$HOME/.hermes}"
mkdir -p "$home"
case "$1 $2" in
  "gateway run")
    sh -c 'echo $$ > "$1/.worker.pid"; exec sleep 120' worker "$home" &
    w=$!
    trap 'kill $w 2>/dev/null; rm -f "$home/gateway.pid"; exit 0' TERM
    printf '{"pid": %s, "kind": "hermes-gateway", "argv": ["hermes", "gateway", "run"], "start_time": 1}' "$$" > "$home/gateway.pid"
    echo started >> "$home/.gateway-starts"
    wait
    exit 0 ;;
  "gateway stop")
    if [ -f "$home/gateway.pid" ]; then
      pid=$(sed 's/.*"pid": \([0-9]*\).*/\1/' "$home/gateway.pid")
      kill "$pid" 2>/dev/null; rm -f "$home/gateway.pid"
    fi
    exit 0 ;;
esac
exec sleep 120
"#;

struct Kit {
    _root: tempfile::TempDir,
    base: PathBuf,
    state: Arc<AppState>,
}

fn kit() -> Kit {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let base = root.path().canonicalize().unwrap();
    let home = base.join("home");
    let bin = home.join(".local/bin/hermes");
    std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
    std::fs::write(&bin, STUB).unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut registry = AdapterRegistry::new();
    registry.register(Arc::new(
        HermesAdapter::new()
            .with_home(&home)
            .with_system_policy(base.join("no-system-policy")),
    ));
    let state = Arc::new(AppState::init_with_registry(base.join("app-data"), registry).unwrap());
    Kit {
        _root: root,
        base,
        state,
    }
}

/// A Hermes App and its launch settings; its folder and the settings' id.
fn app(kit: &Kit, label: &str) -> (String, PathBuf, String) {
    let account =
        juggler_app::features::account::create_account(&kit.state, HERMES_ID, label, None).unwrap();
    let work = kit.base.join("work");
    std::fs::create_dir_all(&work).unwrap();
    let profile = juggler_app::features::profile::create_profile(
        &kit.state,
        &account.id,
        "Main",
        None,
        Some(work.to_string_lossy().into_owned()),
    )
    .unwrap();
    let dir = kit
        .state
        .accounts_dir()
        .join(HERMES_ID)
        .join(account.id.as_str());
    (account.id, dir, profile.id)
}

fn launch(kit: &Kit, profile: &str) -> (String, u32) {
    let launched =
        juggler_app::features::launch::launch_profile(&kit.state, profile, None).unwrap();
    (launched.session_id, launched.pid)
}

fn wait_for(what: &str, done: impl Fn() -> bool) {
    let until = Instant::now() + Duration::from_secs(20);
    while !done() {
        assert!(Instant::now() < until, "timed out: {what}");
        std::thread::sleep(Duration::from_millis(25));
    }
}

/// Kills `pid` as a crash does, then forwards events until `session`'s
/// exit has gone through the app's own lifecycle forwarder.
fn crash(kit: &Kit, session: &str, pid: u32) {
    std::process::Command::new("kill")
        .args(["-9", &pid.to_string()])
        .status()
        .unwrap();
    let until = Instant::now() + Duration::from_secs(20);
    loop {
        // CodeQL (cleartext logging): the message names no session id.
        assert!(Instant::now() < until, "the crashed session never exited");
        if let Some(event) = kit
            .state
            .supervisor
            .recv_timeout(Duration::from_millis(200))
        {
            let exited = matches!(&event, juggler_supervisor::LifecycleEvent::Exited { session: id, .. } if id.as_str() == session);
            lifecycle::forward(&kit.state, event);
            if exited {
                return;
            }
        }
    }
}

fn alive(pid: u32) -> bool {
    juggler_adapter::process::alive(pid)
}

fn pid_in(path: &Path) -> u32 {
    std::fs::read_to_string(path)
        .unwrap()
        .trim()
        .parse()
        .unwrap()
}

/// The worker's pid once its file is written. The fake creates the file
/// and then writes it, so under load a read can find it empty (0.5.8's
/// preflight): an empty file is "not yet", never a pid.
fn pid_if_written(path: &Path) -> Option<u32> {
    std::fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn starts(dir: &Path) -> usize {
    std::fs::read_to_string(dir.join(".gateway-starts"))
        .map(|text| text.lines().count())
        .unwrap_or(0)
}

#[test]
fn one_gateway_serves_an_apps_sessions_and_ends_after_the_last_even_a_crash() {
    let kit = kit();
    let (account, dir, profile) = app(&kit, "Nous");

    // Two sessions on one App: the gateway starts once, before the first.
    let (first, first_pid) = launch(&kit, &profile);
    wait_for("the gateway recorded", || {
        juggler_adapters::hermes_gateway::running(&dir).is_some()
    });
    let gateway = juggler_adapters::hermes_gateway::running(&dir).unwrap();
    let (second, second_pid) = launch(&kit, &profile);
    assert_eq!(hosts::holders(&account), Some(2));
    assert_eq!(starts(&dir), 1, "started once for both");
    assert_eq!(
        juggler_adapters::hermes_gateway::running(&dir),
        Some(gateway)
    );
    wait_for("its worker", || {
        pid_if_written(&dir.join(".worker.pid")).is_some()
    });
    let worker = pid_in(&dir.join(".worker.pid"));

    // The first ends (a crash): the gateway serves the second still.
    crash(&kit, &first, first_pid);
    assert_eq!(hosts::holders(&account), Some(1));
    assert!(alive(gateway) && alive(worker));

    // The last ends (a crash too): the gateway ends with everything it
    // forked; nothing is left behind.
    crash(&kit, &second, second_pid);
    assert_eq!(hosts::holders(&account), None);
    wait_for("the gateway and its worker gone", || {
        !alive(gateway) && !alive(worker)
    });
}

#[test]
fn a_gateway_ai_juggler_did_not_start_is_used_and_never_stopped() {
    let kit = kit();
    let (account, dir, profile) = app(&kit, "Nous");
    // One already serves the App's home (the user started it, or Hermes'
    // own client did).
    let mut theirs = std::process::Command::new(kit.base.join("home/.local/bin/hermes"))
        .args(["gateway", "run"])
        .env("HERMES_HOME", &dir)
        .spawn()
        .unwrap();
    wait_for("their gateway recorded", || {
        juggler_adapters::hermes_gateway::running(&dir) == Some(theirs.id())
    });
    let (session, pid) = launch(&kit, &profile);
    assert_eq!(hosts::holders(&account), None, "not AI Juggler's to hold");
    crash(&kit, &session, pid);
    assert!(alive(theirs.id()), "never stopped from here");
    assert_eq!(
        juggler_adapters::hermes_gateway::running(&dir),
        Some(theirs.id())
    );
    // Cleaned up by the test that started it.
    std::process::Command::new("kill")
        .arg(theirs.id().to_string())
        .status()
        .unwrap();
    theirs.wait().unwrap();
    wait_for("its worker gone", || {
        let file = dir.join(".worker.pid");
        !file.is_file() || pid_if_written(&file).is_some_and(|pid| !alive(pid))
    });
}

#[test]
fn a_gateway_that_crashed_is_started_again_for_the_next_session() {
    let kit = kit();
    let (account, dir, profile) = app(&kit, "Nous");
    let (first, first_pid) = launch(&kit, &profile);
    wait_for("the gateway recorded", || {
        juggler_adapters::hermes_gateway::running(&dir).is_some()
    });
    let gateway = juggler_adapters::hermes_gateway::running(&dir).unwrap();
    wait_for("its worker", || {
        pid_if_written(&dir.join(".worker.pid")).is_some()
    });
    let worker = pid_in(&dir.join(".worker.pid"));
    std::fs::remove_file(dir.join(".worker.pid")).unwrap();
    // The gateway crashes mid-session (its worker left running).
    std::process::Command::new("kill")
        .args(["-9", &gateway.to_string()])
        .status()
        .unwrap();
    // (Still AI Juggler's child until it is reaped, so it reads alive.)
    let (second, second_pid) = launch(&kit, &profile);
    wait_for("the crashed gateway reaped", || !alive(gateway));
    // The crashed one is reaped with what it forked: no orphan.
    wait_for("the crashed gateway's worker gone", || !alive(worker));
    wait_for("a new gateway recorded", || {
        juggler_adapters::hermes_gateway::running(&dir).is_some_and(|pid| pid != gateway)
    });
    assert_eq!(starts(&dir), 2);
    assert_eq!(
        hosts::holders(&account),
        Some(2),
        "both sessions hold the new one"
    );
    let again = juggler_adapters::hermes_gateway::running(&dir).unwrap();
    crash(&kit, &first, first_pid);
    crash(&kit, &second, second_pid);
    wait_for("the new gateway gone", || !alive(again));
}

/// The process table's row for `pid`, unless it is gone or a zombie.
fn running(pid: u32) -> bool {
    juggler_proc_list::list()
        .unwrap()
        .iter()
        .any(|row| row.pid == pid && !row.zombie)
}

/// A crash of AI Juggler leaves its gateway running; the next start
/// ends it, and its worker, before any session; the record is cleared.
#[test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the process table (juggler_proc_list) is read on macOS only until its Linux seam (D-52): a host is recorded and checked from it"
)]
fn a_gateway_left_by_a_crash_is_ended_at_the_next_start() {
    let kit = kit();
    let (account, dir, profile) = app(&kit, "Nous");
    let (session, pid) = launch(&kit, &profile);
    wait_for("the gateway recorded", || {
        juggler_adapters::hermes_gateway::running(&dir).is_some()
    });
    let gateway = juggler_adapters::hermes_gateway::running(&dir).unwrap();
    wait_for("its worker", || {
        pid_if_written(&dir.join(".worker.pid")).is_some()
    });
    let worker = pid_in(&dir.join(".worker.pid"));
    let record = hosts::recorded(&kit.state.data_dir);
    assert_eq!(record.len(), 1);
    assert_eq!(
        (record[0].account.as_str(), record[0].pid),
        (account.as_str(), gateway)
    );

    // The crash: nothing is let go of or stopped; the session ends too.
    hosts::forget_as_a_crash_does(&account);
    std::process::Command::new("kill")
        .args(["-9", &pid.to_string()])
        .status()
        .unwrap();
    let _ = session;
    assert!(running(gateway) && running(worker), "left running");

    // The next start: a fresh app on the same folder.
    let next = Arc::new(
        AppState::init_with_registry(kit.base.join("app-data"), {
            let mut registry = AdapterRegistry::new();
            registry.register(Arc::new(
                HermesAdapter::new()
                    .with_home(kit.base.join("home"))
                    .with_system_policy(kit.base.join("no-system-policy")),
            ));
            registry
        })
        .unwrap(),
    );
    // What `crash::restore_at_start` runs first, before any session.
    assert_eq!(hosts::reap_left(&next), vec![gateway]);
    wait_for("the gateway and its worker ended", || {
        !running(gateway) && !running(worker)
    });
    assert!(hosts::recorded(&next.data_dir).is_empty());
}

/// A recorded pid that is now another process (another start time) is
/// never signalled; the record is cleared.
#[test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the process table (juggler_proc_list) is read on macOS only until its Linux seam (D-52): a host is recorded and checked from it"
)]
fn a_recorded_pid_now_another_process_is_never_signalled() {
    let kit = kit();
    let mut other = std::process::Command::new("sleep")
        .arg("60")
        .spawn()
        .unwrap();
    let row = juggler_proc_list::list()
        .unwrap()
        .into_iter()
        .find(|row| row.pid == other.id())
        .unwrap();
    let stale = vec![hosts::Recorded {
        account: "gone".into(),
        pid: other.id(),
        start_secs: row.start_secs.saturating_sub(100),
        start_micros: row.start_micros,
        name: row.name.clone(),
    }];
    std::fs::write(
        kit.state.data_dir.join("session-hosts.json"),
        serde_json::to_vec(&stale).unwrap(),
    )
    .unwrap();
    assert!(hosts::reap_left(&kit.state).is_empty());
    assert!(running(other.id()), "never signalled");
    assert!(hosts::recorded(&kit.state.data_dir).is_empty());
    other.kill().unwrap();
    other.wait().unwrap();
}

/// A gateway the user started is in no record, so a start never ends it.
#[test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the process table (juggler_proc_list) is read on macOS only until its Linux seam (D-52): a host is recorded and checked from it"
)]
fn a_gateway_the_user_started_is_untouched_at_a_start() {
    let kit = kit();
    let (_, dir, _) = app(&kit, "Nous");
    let mut theirs = std::process::Command::new(kit.base.join("home/.local/bin/hermes"))
        .args(["gateway", "run"])
        .env("HERMES_HOME", &dir)
        .spawn()
        .unwrap();
    wait_for("their gateway recorded", || {
        juggler_adapters::hermes_gateway::running(&dir) == Some(theirs.id())
    });
    assert!(hosts::reap_left(&kit.state).is_empty());
    assert!(running(theirs.id()), "untouched");
    std::process::Command::new("kill")
        .arg(theirs.id().to_string())
        .status()
        .unwrap();
    theirs.wait().unwrap();
    wait_for("its worker gone", || {
        let file = dir.join(".worker.pid");
        !file.is_file() || pid_if_written(&file).is_some_and(|pid| !alive(pid))
    });
}
