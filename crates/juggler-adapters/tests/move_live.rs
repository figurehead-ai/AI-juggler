//! ADR-0031 (AJ-E212 R14), live: Move to account between the sanctioned
//! `aij-test` Claude app profile and a scratch profile made for the test,
//! through the real planner and the real engine. Opt-in (`--ignored`), run
//! by hand, one phase at a time, with both profiles quit by their pid for
//! `seed`, `move` and `undo` (the harness refuses while either runs):
//!
//! ```sh
//! AIJ_MOVE_PHASE=seed|plant|move|move052|moveback|link|after|undo|watches|stop|unstop \
//! AIJ_MOVE_FROM_HOST=… AIJ_MOVE_FROM_CODE=… \
//! AIJ_MOVE_TO_HOST=…   AIJ_MOVE_TO_CODE=… \
//! AIJ_MOVE_STATE=<a folder for the run's notes and moves> \
//! [AIJ_MOVE_TEMPLATE=<a lab history to fork, for seed>] [AIJ_MOVE_PID=<pid, for link>] \
//! cargo test -p juggler-adapters --test move_live -- --ignored --nocapture
//! ```
//!
//! Every path must be one of the two sanctioned profiles' folders. Nothing
//! sends a model prompt; `link` only opens the conversation by its id.
//! Start each profile through `scripts/qa/lab_env.sh` (never `open`), with
//! `--user-data-dir=…` last, and check every process of it (helpers too)
//! by its lab folder in its arguments (`ps -o args=`) or among its open
//! files (`lsof -p <pid> -Fn`, paths only); never its environment (D-37).
//!
//! AJ-E2329: `plant` (after `seed`) adds a comment-watch line to the
//! seeded parent's history with three lab pages watched (ids no account
//! has, so no account can restart them, as another account can't restart
//! the source's) and titles it "E2329 lab". Moved from a scratch account
//! folder named like the target's, the history arrives as it was (what
//! 0.5.2 did between two accounts: send a message there and the app says
//! once per page that it couldn't restart); from any other account the
//! move turns them off (no notice).
//!
//! AJ-E2329 R9/R10: `move052` moves as 0.5.0 to 0.5.2 did between two
//! accounts (the history carried as it was, no watch line added) and
//! commits it; `watches` runs the check over this run's committed moves
//! and keeps what it found; `stop` makes that finding's repair (the real
//! planner and engine, the profile quit first); `unstop` undoes it. R11:
//! `moveback` moves it from the target back to the source (with the
//! run's journal, so what AI Juggler stopped answers again there).
//!
//! D-128 (2026-11-18, the Claude app 5.x): the seeded side sessions carry
//! the app's own `spawnedFrom.taskId` (they nest by it) and the 5.x start
//! chain (`startChain`, its first record); the plan's shape check is
//! printed, and no version number gates it.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    clippy::print_stdout,
    reason = "a live harness run by hand: it prints what it checked"
)]

use std::path::{Path, PathBuf};

use juggler_adapter::moving::{InPlaceMove, MoveRequest, MoveSide, MoveStep, Moved, NotesChoice};
use juggler_adapters::claude_move::ClaudeMove;
use juggler_handover::moving::{Stopped, Transaction};

const SANCTIONED: [&str; 2] = ["/aij-test", "/aij-move-scratch"];

fn var(name: &str) -> PathBuf {
    PathBuf::from(std::env::var(name).unwrap_or_else(|_| panic!("set {name}")))
}

fn sanctioned(path: &Path) {
    let text = path.to_string_lossy();
    assert!(
        SANCTIONED.iter().any(|s| text.ends_with(s)),
        "the live move touches only the sanctioned test profiles, not {text}"
    );
}

/// Whether a Claude app process runs on `host` (its `--user-data-dir`).
fn running(host: &Path) -> bool {
    let out = std::process::Command::new("/bin/ps")
        .args(["-axo", "command"])
        .output()
        .unwrap();
    let needle = format!("--user-data-dir={}", host.display());
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .any(|line| line.contains("Claude.app/Contents/MacOS/Claude ") && line.ends_with(&needle))
}

fn version() -> String {
    let plist = std::fs::read_to_string("/Applications/Claude.app/Contents/Info.plist").unwrap();
    let at = plist.find("<key>CFBundleShortVersionString</key>").unwrap();
    let rest = &plist[at..];
    let open = rest.find("<string>").unwrap() + 8;
    rest[open..open + rest[open..].find("</string>").unwrap()].to_owned()
}

/// A fresh id in a conversation id's shape.
fn new_id(seed: &str) -> String {
    let (hex, _) = juggler_adapter::handover::sha256_reader(
        format!("{seed}-{:?}", std::time::SystemTime::now()).as_bytes(),
        None,
    )
    .unwrap();
    format!(
        "{}-{}-4{}-a{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[13..16],
        &hex[17..20],
        &hex[20..32]
    )
}

struct Sides {
    request: MoveRequest,
    state: PathBuf,
}

fn sides() -> Sides {
    let [fh, fc, th, tc] = [
        "AIJ_MOVE_FROM_HOST",
        "AIJ_MOVE_FROM_CODE",
        "AIJ_MOVE_TO_HOST",
        "AIJ_MOVE_TO_CODE",
    ]
    .map(var);
    for path in [&fh, &fc, &th, &tc] {
        sanctioned(path);
    }
    let state = var("AIJ_MOVE_STATE");
    std::fs::create_dir_all(&state).unwrap();
    let conversation = std::fs::read_to_string(state.join("family.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|v| v["parent"].as_str().map(str::to_owned))
        .unwrap_or_default();
    let side = |host: PathBuf, code: PathBuf| MoveSide {
        tool_dir: code,
        host_dir: Some(host),
        version: Some(version()),
    };
    Sides {
        request: MoveRequest {
            conversation,
            source: side(fh, fc),
            target: side(th, tc),
            notes: NotesChoice::KeepTarget,
        },
        state,
    }
}

fn quit_first(s: &Sides) {
    for host in [&s.request.source.host_dir, &s.request.target.host_dir]
        .into_iter()
        .flatten()
    {
        assert!(!running(host), "quit {} by its pid first", host.display());
    }
}

/// The account folder the profile's app lists: the one its Claude Code
/// folder is signed in to (two ids read, nothing else), else its only one.
fn records_folder(host: &Path, code: &Path) -> PathBuf {
    let root = host.join("claude-code-sessions");
    if let Some(sign_in) =
        juggler_adapters::claude_limits::profile_limits(code).and_then(|l| l.sign_in)
    {
        return root.join(sign_in.account).join(sign_in.org);
    }
    let mut found = Vec::new();
    for account in std::fs::read_dir(&root).unwrap().flatten() {
        for org in std::fs::read_dir(account.path()).unwrap().flatten() {
            found.push(org.path());
        }
    }
    assert_eq!(found.len(), 1, "one account folder in {}", root.display());
    found.pop().unwrap()
}

/// Seeds a small family in the source: a parent, two children (one
/// archived), a grandchild, each a fork of a lab history, with a nested
/// agent and rewind for the parent.
fn seed(s: &Sides) {
    quit_first(s);
    let template = var("AIJ_MOVE_TEMPLATE");
    sanctioned(template.ancestors().nth(3).unwrap());
    let bytes = std::fs::read(&template).unwrap();
    let project = template.parent().unwrap();
    let cwd = juggler_adapter::handover::embedded_cwd(&bytes).unwrap();
    let folder = records_folder(
        s.request.source.host_dir.as_ref().unwrap(),
        &s.request.source.tool_dir,
    );
    let ids: Vec<String> = ["parent", "child-a", "child-b", "grandchild"]
        .iter()
        .map(|n| new_id(n))
        .collect();
    let titles = [
        "Move live: parent",
        "Move live: child A",
        "Move live: child B (archived)",
        "Move live: grandchild",
    ];
    let parents = [None, Some(0), Some(0), Some(1)];
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    for (n, id) in ids.iter().enumerate() {
        std::fs::write(
            project.join(format!("{id}.jsonl")),
            juggler_adapter::handover::fork_session_id(&bytes, id),
        )
        .unwrap();
        let mut record = serde_json::json!({
            "sessionId": format!("local_{id}"),
            "cliSessionId": id,
            "cwd": cwd,
            "originCwd": cwd,
            "title": titles[n],
            "model": "claude-sonnet-5-5",
            "permissionMode": "default",
            "isArchived": n == 2,
            "createdAt": now - 60_000 + n as i64,
            "lastActivityAt": now - 30_000 + n as i64,
            "lastFocusedAt": now - 30_000 + n as i64,
            "fromCliTranscript": true,
        });
        if let Some(p) = parents[n] {
            record["spawnedFrom"] = serde_json::json!({"sessionId": format!("local_{}", ids[p]), "sideSession": true, "name": titles[n], "taskId": format!("task_{n}")});
            if p == 0 {
                // 5.x: a side session started from the top one names it
                // as its chain's first record (seen on real 5.x records).
                record["startChain"] =
                    serde_json::json!({"depth": 1, "firstSessionId": format!("local_{}", ids[0])});
            }
        }
        std::fs::write(
            folder.join(format!("local_{id}.json")),
            serde_json::to_vec(&record).unwrap(),
        )
        .unwrap();
    }
    let parent = &ids[0];
    std::fs::create_dir_all(project.join(parent).join("subagents")).unwrap();
    std::fs::write(
        project.join(parent).join("subagents/agent-live.jsonl"),
        b"{\"type\":\"user\",\"isSidechain\":true}\n",
    )
    .unwrap();
    std::fs::write(
        project.join(parent).join("subagents/agent-live.meta.json"),
        b"{\"agentType\":\"general-purpose\"}",
    )
    .unwrap();
    let rewind = s.request.source.tool_dir.join("file-history").join(parent);
    std::fs::create_dir_all(&rewind).unwrap();
    std::fs::write(rewind.join("v1"), b"rewind point").unwrap();
    std::fs::write(
        s.state.join("family.json"),
        serde_json::to_vec_pretty(&serde_json::json!({"parent": parent, "ids": ids, "folder": folder, "project": project})).unwrap(),
    )
    .unwrap();
    println!("seeded {ids:?}");
}

/// AJ-E2329: three lab pages watched in the seeded parent's history.
fn plant(s: &Sides) {
    quit_first(s);
    let family: serde_json::Value =
        serde_json::from_slice(&std::fs::read(s.state.join("family.json")).unwrap()).unwrap();
    let parent = family["parent"].as_str().unwrap();
    let project = PathBuf::from(family["project"].as_str().unwrap());
    let folder = PathBuf::from(family["folder"].as_str().unwrap());
    let pages: serde_json::Map<String, serde_json::Value> = (1..=3)
        .map(|n| {
            (
                new_id(&format!("page-{n}")),
                serde_json::json!({"state": "armed", "writtenAtMs": 1_795_000_000_000_u64 + n, "title": format!("Lab page {n}")}),
            )
        })
        .collect();
    let line = serde_json::json!({"type": "artifact-comment-monitor", "v": 1, "sessionId": parent, "artifacts": pages});
    let history = project.join(format!("{parent}.jsonl"));
    let mut bytes = std::fs::read(&history).unwrap();
    bytes.extend_from_slice(line.to_string().as_bytes());
    bytes.push(b'\n');
    std::fs::write(&history, bytes).unwrap();
    let record = folder.join(format!("local_{parent}.json"));
    let mut value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&record).unwrap()).unwrap();
    value["title"] = serde_json::Value::String("E2329 lab".into());
    std::fs::write(&record, serde_json::to_vec(&value).unwrap()).unwrap();
    println!("planted 3 watched lab pages in {parent}");
}

fn moves_dir(s: &Sides) -> PathBuf {
    s.state.join("moves")
}

fn do_move(s: &Sides, as_052: bool) {
    quit_first(s);
    let mut plan = ClaudeMove.plan_with(&s.request, &journal(s)).unwrap();
    println!("carried {:?}, left {:?}", plan.carried, plan.left);
    if as_052 {
        plan.steps
            .retain(|step| !matches!(step, MoveStep::AppendLine { .. }));
        plan.left.clear();
    }
    println!(
        "plan: {} members, {} steps, notes {:?}, refusals {:?}, shape {:?}, app {}",
        plan.members.len(),
        plan.steps.len(),
        plan.notes,
        plan.refusals,
        plan.shape,
        version()
    );
    assert!(plan.can_move());
    let id = format!("live-{}", std::process::id());
    let mut txn = Transaction::begin(
        &moves_dir(s),
        &id,
        "claude-code",
        s.request.clone(),
        plan.clone(),
        None,
        0,
    )
    .unwrap();
    let stopped = Stopped::checked();
    txn.back_up(&stopped).unwrap();
    txn.apply(&stopped, 0).unwrap();
    let report = txn
        .verify_cold(ClaudeMove.verify(&s.request, &plan))
        .unwrap();
    println!(
        "cold checks: {} passed of {}",
        report.checks.iter().filter(|c| c.pass).count(),
        report.checks.len()
    );
    for failure in report.failures() {
        println!("FAILED: {failure}");
    }
    assert!(report.passed());
    if as_052 {
        let opened = txn
            .verify_opened(&|line| ClaudeMove.appended(line), Vec::new())
            .unwrap();
        assert!(opened.passed());
        println!(
            "committed as 0.5.2 would (no watch line), phase {:?}",
            txn.manifest.phase
        );
    }
    std::fs::write(s.state.join("last-move"), &id).unwrap();
    let mut made = std::fs::read_to_string(s.state.join("made")).unwrap_or_default();
    made.push_str(&format!("{id}\n"));
    std::fs::write(s.state.join("made"), made).unwrap();
    println!("move {id} applied and checked; start both profiles, then phase link and after");
}

/// AJ-E2329 R9/R11: this run's committed moves and repairs, oldest
/// first, as the app reads its journal.
fn journal(s: &Sides) -> Vec<Moved> {
    let mut all: Vec<Transaction> = Transaction::all(&moves_dir(s))
        .into_iter()
        .filter(|t| t.manifest.phase == juggler_handover::moving::Phase::Committed)
        .collect();
    all.sort_by_key(|t| t.manifest.created_ms);
    let moved: Vec<Moved> = all
        .into_iter()
        .map(|t| Moved {
            at_move: t
                .manifest
                .entries
                .iter()
                .filter_map(|e| match &e.before {
                    juggler_handover::moving::state::State::File(f) => {
                        Some((e.path.clone(), f.size))
                    }
                    _ => None,
                })
                .collect(),
            request: t.manifest.request,
            plan: t.manifest.plan,
        })
        .collect();
    moved
}

/// AJ-E2329 R9: the check over this run's committed moves.
fn watches(s: &Sides) -> Vec<juggler_adapter::moving::LeftWatching> {
    let found = ClaudeMove.left_watching(&journal(s));
    for one in &found {
        println!(
            "found: {:?} watches {} {}(s) of the account it left, unknown {}",
            one.title, one.pages, one.called, one.unknown
        );
    }
    println!("{} finding(s)", found.len());
    std::fs::write(
        s.state.join("watches.json"),
        serde_json::to_vec_pretty(&found).unwrap(),
    )
    .unwrap();
    found
}

/// AJ-E2329 R10: the first finding's repair, by the real planner and engine.
fn stop(s: &Sides) {
    quit_first(s);
    let found: Vec<juggler_adapter::moving::LeftWatching> =
        serde_json::from_slice(&std::fs::read(s.state.join("watches.json")).unwrap()).unwrap();
    let plan = ClaudeMove.stop_watching(&found[0]);
    println!(
        "plan: {} steps, left {:?}, refusals {:?}",
        plan.steps.len(),
        plan.left,
        plan.refusals
    );
    assert!(plan.can_move());
    let id = format!("stop-{}", std::process::id());
    let side = s.request.target.clone();
    let request = MoveRequest {
        conversation: found[0].conversation.clone(),
        source: side.clone(),
        target: side,
        notes: NotesChoice::KeepTarget,
    };
    let mut txn =
        Transaction::begin(&moves_dir(s), &id, "claude-code", request, plan, None, 0).unwrap();
    let stopped = Stopped::checked();
    txn.back_up(&stopped).unwrap();
    txn.apply(&stopped, 0).unwrap();
    let cold = txn.verify_cold(Vec::new()).unwrap();
    assert!(cold.passed(), "{:?}", cold.failures());
    let opened = txn
        .verify_opened(
            &|_| juggler_adapter::moving::Appended::Bookkeeping,
            Vec::new(),
        )
        .unwrap();
    assert!(opened.passed(), "{:?}", opened.failures());
    std::fs::write(s.state.join("last-stop"), &id).unwrap();
    println!("repair {id}: {} checks passed", cold.checks.len());
    let left = watches(s);
    assert!(left.iter().all(|f| f.key != found[0].key), "nothing left");
}

fn unstop(s: &Sides) {
    quit_first(s);
    let id = std::fs::read_to_string(s.state.join("last-stop")).unwrap();
    let mut txn = Transaction::open(&moves_dir(s).join(id.trim())).unwrap();
    txn.undo(&Stopped::checked(), 1).unwrap();
    println!("repair undone");
}

fn link(s: &Sides) {
    let pid: u32 = std::env::var("AIJ_MOVE_PID").unwrap().parse().unwrap();
    let url = ClaudeMove.resume_link(&s.request.conversation).unwrap();
    // The exact process, by a GURL event (the app's own link handling).
    juggler_platform::apps::send_link(pid, &url).unwrap();
    println!("sent {url} to pid {pid}");
}

fn after(s: &Sides) {
    let id = std::fs::read_to_string(s.state.join("last-move")).unwrap();
    let mut txn = Transaction::open(&moves_dir(s).join(id.trim())).unwrap();
    let plan = txn.manifest.plan.clone();
    // The move's own sides (a `moveback` runs the other way).
    let request = txn.manifest.request.clone();
    let report = txn
        .verify_opened(
            &|line| ClaudeMove.appended(line),
            ClaudeMove.verify(&request, &plan),
        )
        .unwrap();
    println!(
        "after checks: {} passed of {}; added lines: {:?}; phase {:?}",
        report.checks.iter().filter(|c| c.pass).count(),
        report.checks.len(),
        report.added,
        txn.manifest.phase
    );
    for failure in report.failures() {
        println!("FAILED: {failure}");
    }
    assert!(report.passed());
    assert_eq!(report.added.turns, 0, "no turn written by the move");
}

/// Undoes every move this run made, newest first.
fn undo(s: &Sides) {
    quit_first(s);
    let made = std::fs::read_to_string(s.state.join("made")).unwrap();
    for id in made.lines().rev() {
        let mut txn = Transaction::open(&moves_dir(s).join(id.trim())).unwrap();
        if txn.manifest.phase == juggler_handover::moving::Phase::Undone {
            continue;
        }
        let kept = txn.undo(&Stopped::checked(), 1).unwrap();
        println!("{id} undone; kept aside in {}", kept.display());
    }
}

#[test]
#[ignore = "live: aij-test and a scratch profile, run by hand"]
fn move_live() {
    let s = sides();
    match std::env::var("AIJ_MOVE_PHASE").unwrap().as_str() {
        "seed" => seed(&s),
        "plant" => plant(&s),
        "move" => do_move(&s, false),
        "move052" => do_move(&s, true),
        // AJ-E2329 R11: the way back, the target to the source.
        "moveback" => {
            let mut back = Sides {
                request: s.request.clone(),
                state: s.state.clone(),
            };
            std::mem::swap(&mut back.request.source, &mut back.request.target);
            do_move(&back, false);
        }
        "watches" => {
            watches(&s);
        }
        "stop" => stop(&s),
        "unstop" => unstop(&s),
        "link" => link(&s),
        "after" => after(&s),
        "undo" => undo(&s),
        other => panic!("unknown phase {other}"),
    }
}
