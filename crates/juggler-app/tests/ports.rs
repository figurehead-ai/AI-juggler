//! AJ-E505 evidence: the port occupancy map against REAL listeners
//! (netstat2, no shell-outs). The fixture: a vite-like helper
//! (`python3 -m http.server :5173`) inside a supervised Instance —
//! root exits → within grace+2 ticks the inventory reads `Managed
//! orphan … holds :5173` with full attribution; an UNSUPERVISED
//! `python3 -m http.server :8000` reads `Not managed` with ZERO kill
//! affordances. API JSON dumps are the evidence (run with
//! `--nocapture`).
#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a test's helpers print what they measured"
)]
// Test crates are pragmatic by policy (QUALITY.md §2).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use juggler_adapter::LaunchSpec;
use juggler_app::commands;
use juggler_app::state::AppState;
use juggler_core::model::SessionId;
use juggler_supervisor::tree::{LedgerStore as _, SpawnContext};

// The shared reaper and bounded server (nothing else from the kit).
#[allow(dead_code)]
#[path = "../../juggler-supervisor/tests/fixtures/mod.rs"]
mod fixtures;

fn ctx(state: &Arc<AppState>) -> SpawnContext {
    SpawnContext {
        provider: "claude-code".into(),
        account_id: Some("acc-e505".into()),
        project_id: Some("proj-e505".into()),
        // The REAL local machine id — the inventory queries
        // `candidates(local_machine_id)`; a mismatched id owns nothing.
        machine: commands::local_machine_id(state),
        role: "root",
    }
}

fn sh_spec(script: &str, cwd: &Path) -> LaunchSpec {
    // The test's own PATH and HOME, as a real launch inherits them (0.5.10:
    // CI's macOS runner never saw the helper's python listen).
    let env = ["PATH", "HOME"]
        .into_iter()
        .filter_map(|key| {
            std::env::var(key)
                .ok()
                .map(|value| (key.to_string(), value))
        })
        .collect();
    LaunchSpec {
        program: "/bin/sh".into(),
        args: vec!["-c".into(), script.into()],
        env,
        cwd: cwd.to_path_buf(),
        needs_pty: false,
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}

/// Drives the app-state collector ticks (the AJ-E504 cadence) until
/// `done`, printing tick timings for the budget evidence.
fn tick_until<F: FnMut() -> bool>(state: &Arc<AppState>, deadline_ms: u64, mut done: F) -> bool {
    let deadline = Instant::now() + Duration::from_millis(deadline_ms);
    while Instant::now() < deadline {
        let started = Instant::now();
        if let Ok(mut collector) = state.resources.lock() {
            collector.tick(&state.supervisor, now_ms());
        }
        let tick_ms = started.elapsed().as_millis();
        if tick_ms > 30 {
            println!("[tick] slow: {tick_ms}ms (probe budget ≤30ms p95)");
        }
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    false
}

#[test]
fn port_inventory_classifies_orphan_and_unmanaged_listeners() {
    let dir = tempfile::tempdir().unwrap();
    let state = Arc::new(
        AppState::init_with_registry(
            dir.path().join("app-data"),
            juggler_adapter::AdapterRegistry::new(),
        )
        .unwrap(),
    );
    // Test-only grace tune (the default stays 30 s — never lowered).
    state.supervisor.set_orphan_grace("claude-code", 3);

    // Two ports nothing else holds (fixed ones collided with a developer's
    // own `vite` on 5173): the helper's and the stranger's.
    // Both held until both numbers are read (released one at a time, the
    // OS could hand out the same one twice), then let go just before the
    // listeners that take them start.
    let held = (free_port(), free_port());
    let port = |listener: &std::net::TcpListener| listener.local_addr().unwrap().port();
    let (helper_port, stranger_port) = (port(&held.0), port(&held.1));
    assert_ne!(helper_port, stranger_port);
    drop(held);
    // Everything this test starts dies with it, a failed assertion's
    // unwind included (the helper outlives its root by design).
    let mut reaper = fixtures::Reaper::default();
    // The vite-like helper holds its port inside a supervised Instance.
    let session = SessionId::new("sess-e505");
    let spawned = state
        .supervisor
        .spawn(
            &session,
            &sh_spec(
                // The helper's errors and exit go to a file, for a
                // failure to name (0.5.10: CI's macOS runner never saw
                // it listen).
                &format!(
                    "echo started >>helper.log; {} 2>>helper.log & wait $!; echo \"exit $?\" >>helper.log; wait",
                    fixtures::http_server(helper_port)
                ),
                dir.path(),
            ),
            &ctx(&state),
        )
        .unwrap();
    // The root leads its own group; the helper stays in it.
    reaper.group(spawned.pid);

    // The UNSUPERVISED stranger holds its port (the user's own process).
    let mut stranger = std::process::Command::new("/bin/sh")
        .args([
            "-c",
            &format!("exec {}", fixtures::http_server(stranger_port)),
        ])
        .current_dir(dir.path())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    reaper.pid(stranger.id());

    // (a) While the Instance lives: helper row carries listens_on=5173
    // (the tick join) and the inventory classifies BOTH rows.
    let joined = tick_until(&state, 20_000, || {
        if let Ok(rows) = state.ledger.session_rows(&session) {
            rows.iter().any(|row| {
                row.listens_on
                    .as_deref()
                    .is_some_and(|ports| ports.split(',').any(|p| p == helper_port.to_string()))
            })
        } else {
            false
        }
    });
    // 0.5.10 (CI's macOS runner: the probe saw nothing on the helper's
    // port, twice): what the system says of the port, so a failure tells
    // a helper that never listened from a probe that can't see it.
    let system = || {
        let lsof = std::process::Command::new("/usr/sbin/lsof")
            .args(["-nP", &format!("-iTCP:{helper_port}"), "-sTCP:LISTEN"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_else(|e| format!("lsof: {e}"));
        let connects = std::net::TcpStream::connect(("127.0.0.1", helper_port)).is_ok();
        let log = std::fs::read_to_string(dir.path().join("helper.log"))
            .unwrap_or_else(|e| format!("unread: {e}"));
        let stranger_connects = std::net::TcpStream::connect(("127.0.0.1", stranger_port)).is_ok();
        // Every process of the root's group and the stranger, with its
        // state and age, and where a python in the group is stuck: tells
        // a helper that never started from one stopped or blocked.
        let ps = std::process::Command::new("/bin/ps")
            .args(["-A", "-o", "pid=,ppid=,pgid=,stat=,etime=,command="])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default();
        let ours: Vec<&str> = ps
            .lines()
            .filter(|line| {
                let cols: Vec<&str> = line.split_whitespace().collect();
                cols.get(2) == Some(&spawned.pid.to_string().as_str())
                    || cols.first() == Some(&stranger.id().to_string().as_str())
            })
            .collect();
        let stacks: Vec<String> = ours
            .iter()
            .filter(|line| {
                line.split_whitespace()
                    .nth(5)
                    .is_some_and(|program| program.to_ascii_lowercase().contains("python"))
            })
            .filter_map(|line| line.split_whitespace().next())
            .map(|pid| {
                std::process::Command::new("/usr/bin/sample")
                    .args([pid, "1"])
                    .output()
                    .map(|o| {
                        let text = String::from_utf8_lossy(&o.stdout).into_owned();
                        let graph = text.split("Call graph:").nth(1).unwrap_or(&text);
                        graph.lines().take(40).collect::<Vec<_>>().join("\n")
                    })
                    .unwrap_or_else(|e| format!("sample: {e}"))
            })
            .collect();
        format!(
            "lsof: {lsof:?}; connects: {connects}; the helper's log: {log:?}; \
             the stranger connects: {stranger_connects}; processes: {ours:#?}; stacks: {stacks:#?}"
        )
    };
    assert!(
        joined,
        "the tick join never stored the helper's listens_on (port {helper_port}); {}; the probe now: {:?}",
        system(),
        {
            use juggler_supervisor::PortProbe as _;
            juggler_supervisor::NetstatProbe.listeners().map(|all| {
                all.into_iter()
                    .filter(|l| l.port == helper_port)
                    .collect::<Vec<_>>()
            })
        }
    );

    let live = every_port(&state);
    println!("[live] {}", serde_json::to_string_pretty(&live).unwrap());
    assert!(live.note.is_none(), "the real probe works on this platform");
    let row_5173 = live
        .rows
        .items
        .iter()
        .find(|r| r.port == helper_port)
        .unwrap();
    assert_eq!(row_5173.class, "managed-running");
    assert_eq!(row_5173.provider.as_deref(), Some("claude-code"));
    assert_eq!(row_5173.account.as_deref(), Some("acc-e505"));
    assert_eq!(row_5173.project.as_deref(), Some("proj-e505"));
    assert!(row_5173.killable);
    let row_8000 = live
        .rows
        .items
        .iter()
        .find(|r| r.port == stranger_port)
        .unwrap();
    assert_eq!(row_8000.class, "not-managed");
    assert!(
        !row_8000.killable,
        "unmanaged rows NEVER carry kill affordances"
    );
    assert!(
        row_8000.session.is_none(),
        "no attribution is claimed for strangers"
    );

    // (b) Root exits WITHOUT the supervisor's ladder — since AJ-E507
    // `stop()` TERMs the whole process group (the :5173 helper
    // included), the orphan scenario needs the root to die another
    // way: an external SIGKILL to the root pid only (the crash
    // shape). The helper survives it.
    let _ = std::process::Command::new("kill")
        .arg("-9")
        .arg(spawned.pid.to_string())
        .status();
    let orphaned = tick_until(&state, 20_000, || {
        if let Ok(rows) = state.ledger.session_rows(&session) {
            rows.iter()
                .any(|row| row.state == juggler_core::storage::STATE_ORPHANED)
        } else {
            false
        }
    });
    assert!(orphaned, "the helper never surfaced as orphaned");

    let inventory = every_port(&state);
    println!(
        "[orphan] {}",
        serde_json::to_string_pretty(&inventory).unwrap()
    );
    let row_5173 = inventory
        .rows
        .items
        .iter()
        .find(|r| r.port == helper_port)
        .unwrap();
    assert_eq!(row_5173.class, "managed-orphan");
    assert_eq!(row_5173.provider.as_deref(), Some("claude-code"));
    assert_eq!(row_5173.project.as_deref(), Some("proj-e505"));
    assert!(
        row_5173.listener_age_ms.is_some(),
        "kernel-based listener age"
    );
    let row_8000 = inventory
        .rows
        .items
        .iter()
        .find(|r| r.port == stranger_port)
        .unwrap();
    assert_eq!(
        row_8000.class, "not-managed",
        "the stranger stays display-only"
    );

    // (c) The pre-launch warning fires with the copy-exact message
    // (the learned expected port of THIS project, held by its orphan).
    let warning =
        juggler_app::features::port::launch_port_warning_inner(&state, Some("proj-e505".into()));
    let warning = warning.expect("the orphan-held learned port must warn");
    assert_eq!(warning.port, helper_port);
    assert_eq!(warning.pid, row_5173.pid);
    assert!(
        warning.message.starts_with(&format!(
            ":{helper_port} is already held by a process left running from "
        )) && warning.message.ends_with(")."),
        "copy-exact warning, got: {}",
        warning.message
    );
    println!(
        "[warning] {}",
        serde_json::to_string_pretty(&warning).unwrap()
    );
    // A DIFFERENT project has no learned ports → no warning, no block.
    assert!(
        juggler_app::features::port::launch_port_warning_inner(&state, Some("proj-other".into()))
            .is_none()
    );

    // Cleanup: the reaper kills both; the stranger, our child, is waited.
    drop(reaper);
    let _ = stranger.wait();
}

/// A port no process holds (the OS picks it), held by the returned
/// listener until it is dropped.
fn free_port() -> std::net::TcpListener {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap()
}

/// J20 (W16): the whole inventory, every page read in turn.
fn every_port(
    state: &std::sync::Arc<juggler_app::state::AppState>,
) -> juggler_app::features::port::dto::PortInventoryInfo {
    use juggler_app::paging::PageRequest;
    let mut first =
        juggler_app::features::port::port_inventory_inner(state, &PageRequest::first(200)).unwrap();
    while let Some(after) = first.rows.next_cursor.take() {
        let next = juggler_app::features::port::port_inventory_inner(
            state,
            &PageRequest::after(&after, 200),
        )
        .unwrap();
        first.rows.items.extend(next.rows.items);
        first.rows.next_cursor = next.rows.next_cursor;
    }
    first
}
