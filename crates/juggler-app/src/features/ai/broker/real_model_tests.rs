//! AJ-E3835 R7 (ADR-0041 §11): the broker on the real Apple model, with
//! Bot, the feed and the digest firing together. Run by hand (or by
//! `scripts/qa/ai_broker_real.sh`) on the reference Mac with Apple
//! Intelligence on, after `scripts/build_apple_ai_helper.sh`:
//!
//! ```text
//! AIJ_APPLE_AI_HELPER=<built helper> cargo test --offline -p juggler-app --lib \
//!   -- --ignored --nocapture --exact \
//!   features::ai::broker::real_model_tests::questions_stay_quick_while_the_feed_and_the_digest_run
//! ```
//!
//! A temporary data folder and made-up turns only; nothing of the user's
//! is read. The broker's own log (`broker.ran`, `broker.left`) carries
//! the waits; the report is one JSON line (`BROKER-REPORT …`) the script
//! keeps. **Pass:** a lane-1 question's wait while the feed and the digest
//! are busy is at most 3 s at p95; no lane 3 or 4 request asked past
//! `BG_OUTPUT_MAX` (none refused); one start of the model.
//!
//! The feed's burst asks as the app's posts do (ADR-0041 §6, amended):
//! all 50 turn ends at once, each waiting [`LINES_WAIT`] through
//! [`Kept::get_or_write`]; a line written after its wait lands later.
//! The report says how many were shown inside the wait, how many landed
//! after it and when, and how long lane 4 ran.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::too_many_lines,
    reason = "a test: a failed step fails the test; percentiles over a few hundred numbers; one run's script read top to bottom"
)]

use std::sync::{Arc, LazyLock, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use juggler_core::storage::memory::Stream;

use super::{BG_OUTPUT_MAX, Lane};
use crate::features::ai::{
    dto::AiJob,
    engine::Stop,
    engines::{Registry, apple::Apple, local::Local},
    kept::{Got, Kept, NoAnswer},
    run::LiveJob,
    service::Service,
};
use crate::features::feed::line::{self, Options, TurnView};
use crate::features::feed::summary::LINE_DEADLINE;
use crate::features::review::commands::LINES_WAIT;

/// The burst's lines, kept as the feed keeps them (by turn).
static LINES: LazyLock<Kept<usize, Option<String>>> = LazyLock::new(|| Kept::new(128));

/// How one turn's line came out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shown {
    /// Shown inside the post's wait, after this long.
    InWait(u64),
    /// Landed after the wait, this long after the ask.
    Late(u64),
    /// Every draft refused (the agent's words stay).
    Refused,
    /// No answer (a failure or the deadline).
    Failed,
}
use crate::state::AppState;

/// The lane-1 wait the gate passes at, p95 (the coordinating session's
/// target, 2026-11-30).
const P95_BAR_MS: u64 = 3_000;

/// Turn ends in the feed's burst.
const TURNS: usize = 50;

/// Bot's questions, asked one after another while the burst runs.
const QUESTIONS: [&str; 10] = [
    "what is 3+5",
    "which model are you",
    "what are my sessions",
    "what needs me",
    "what time is it",
    "what is 12 times 4",
    "how much memory does this computer have",
    "what needs me",
    "what is 3+5",
    "which model are you",
];

/// Made-up turns: what the user asked and what the agent said.
const ASKS: [(&str, &str); 5] = [
    (
        "Make the export stream rows instead of building one list",
        "Switched the export to stream rows instead of building one big list. The integration suite is still unrun.",
    ),
    (
        "Fix the flaky login test",
        "The login test waited on a fixed timer; it now waits for the page's ready signal. All 42 tests pass.",
    ),
    (
        "Add a dark theme toggle to settings",
        "Added a theme switch to Settings that remembers the choice. I did not touch the old colour names.",
    ),
    (
        "Why is the build slow?",
        "Most of the time goes to linking the debug binary. Splitting the test target would cut it; should I do that?",
    ),
    (
        "Rename the helper module",
        "Renamed the helper module and updated its four imports. Nothing else changed.",
    ),
];

fn state_with_bot_on(dir: &std::path::Path) -> Arc<AppState> {
    let state = crate::test_support::bare_state(dir.join("data"));
    let bot = crate::features::ai::jobs::beta_key(crate::features::ai::models::Job::Bot);
    let storage = state.storage.lock().unwrap();
    storage.app_settings().set(&bot, "1").unwrap();
    drop(storage);
    state
}

fn view(n: usize) -> TurnView {
    let (ask, said) = ASKS[n % ASKS.len()];
    TurnView {
        request: format!("{ask} (turn {n})"),
        messages: vec![said.to_owned()],
        ..TurnView::default()
    }
}

fn percentile(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let rank = ((p / 100.0) * (sorted.len() as f64)).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

/// Every `broker.ran` and `broker.left` row: (verb, job, lane, waited, ran,
/// outcome or why).
fn broker_rows(state: &AppState) -> Vec<(String, String, u64, u64, u64, String)> {
    let storage = state.storage.lock().unwrap();
    storage
        .ai_log()
        .read(Some(Stream::Broker), 0, 100_000)
        .unwrap()
        .into_iter()
        .map(|event| {
            let p = &event.payload;
            (
                event.verb.clone(),
                p["job"].as_str().unwrap_or_default().to_owned(),
                p["lane"].as_u64().unwrap_or_default(),
                p["waited_ms"].as_u64().unwrap_or_default(),
                p["ran_ms"].as_u64().unwrap_or_default(),
                p["outcome"]
                    .as_str()
                    .or_else(|| p["why"].as_str())
                    .unwrap_or_default()
                    .to_owned(),
            )
        })
        .collect()
}

fn starts(state: &AppState) -> usize {
    let storage = state.storage.lock().unwrap();
    storage
        .ai_log()
        .read(Some(Stream::Chat), 0, 100_000)
        .unwrap()
        .iter()
        .filter(|event| event.verb == "engine_started")
        .count()
}

/// This process's and the helper's CPU, percent, as `ps` reads them.
fn cpu_of(pids: &[u32]) -> Vec<(u32, f64)> {
    pids.iter()
        .filter_map(|pid| {
            let out = std::process::Command::new("/bin/ps")
                .args(["-o", "%cpu=", "-p", &pid.to_string()])
                .output()
                .ok()?;
            let text = String::from_utf8_lossy(&out.stdout);
            text.trim().parse::<f64>().ok().map(|cpu| (*pid, cpu))
        })
        .collect()
}

#[test]
#[ignore = "needs the built helper and Apple Intelligence on; scripts/qa/ai_broker_real.sh runs it"]
fn questions_stay_quick_while_the_feed_and_the_digest_run() {
    let helper = std::env::var_os("AIJ_APPLE_AI_HELPER")
        .map(std::path::PathBuf::from)
        .expect("AIJ_APPLE_AI_HELPER names the built helper");
    let dir = tempfile::tempdir().unwrap();
    let state = state_with_bot_on(dir.path());
    let service = Arc::new(Service::new(Registry::with(
        Apple::with_program(Some(helper)),
        Local::default(),
    )));
    service.ensure_probed(&state.data_dir);
    let began = Instant::now();

    // The feed's burst: 50 turn ends at once, each post asking as the app
    // does: it waits LINES_WAIT, and a line written after that lands by
    // its event (here, a channel).
    let (told, heard) = mpsc::channel::<(usize, Shown)>();
    let feed: Vec<_> = (0..TURNS)
        .map(|n| {
            let (service, state, told) = (Arc::clone(&service), Arc::clone(&state), told.clone());
            thread::spawn(move || {
                let asked = Instant::now();
                let late = told.clone();
                let got = LINES.get_or_write(
                    n,
                    LINES_WAIT,
                    "feed-line",
                    move || {
                        let live = LiveJob {
                            service: &service,
                            state: &state,
                            job: AiJob::Feed,
                        };
                        let stop = Stop::at(Instant::now() + LINE_DEADLINE);
                        let (shown, attempts) = line::line(&live, &view(n), Options::APPLE, &stop);
                        let refused = attempts.len() > line::RETRIES as usize
                            && attempts.iter().all(|a| a.refused.is_some());
                        match shown {
                            Some(line) => Ok(Some(line)),
                            None if refused => Ok(None),
                            None => Err(NoAnswer),
                        }
                    },
                    move |out| {
                        let ms = asked.elapsed().as_millis() as u64;
                        let shown = match out {
                            Ok(Some(_)) => Shown::Late(ms),
                            Ok(None) => Shown::Refused,
                            Err(NoAnswer) => Shown::Failed,
                        };
                        let _ = late.send((n, shown));
                    },
                );
                let ms = asked.elapsed().as_millis() as u64;
                match got {
                    Got::Kept(Some(_)) => {
                        let _ = told.send((n, Shown::InWait(ms)));
                    }
                    Got::Kept(None) => {
                        let _ = told.send((n, Shown::Refused));
                    }
                    Got::Failed => {
                        let _ = told.send((n, Shown::Failed));
                    }
                    Got::Later => {}
                }
            })
        })
        .collect();
    drop(told);
    // The digest: one pick per agent's turn, as the digest's map step asked
    // (retired by ADR-0042; the broker's load stays measured with it).
    let digest = {
        let (service, state) = (Arc::clone(&service), Arc::clone(&state));
        thread::spawn(move || {
            let mut picked = 0;
            for n in 0..12 {
                let live = LiveJob {
                    service: &service,
                    state: &state,
                    job: AiJob::Digest,
                };
                let (_, said) = ASKS[n % ASKS.len()];
                let turn = crate::features::feed::pick::Turn {
                    words: said,
                    german: false,
                    tests: crate::features::digest::rollup::Tests::NotRun,
                    failed: false,
                };
                let stop = Stop::at(Instant::now() + Duration::from_secs(600));
                if crate::features::feed::pick::line(&live, &turn, &stop).is_some() {
                    picked += 1;
                }
            }
            picked
        })
    };
    // Bot's questions, one after another, a couple of seconds apart,
    // while the feed and the digest are busy.
    thread::sleep(Duration::from_secs(3));
    let mut outcomes = Vec::new();
    for question in QUESTIONS {
        let checked =
            crate::features::bot::model::ask_for_check(&state, &service, question).unwrap();
        outcomes.push(checked.outcome);
        thread::sleep(Duration::from_secs(2));
    }
    let questions_done = began.elapsed();
    for ask in feed {
        ask.join().unwrap();
    }
    let mut lines: Vec<(usize, Shown)> = Vec::new();
    while lines.len() < TURNS {
        let Ok(one) = heard.recv_timeout(LINE_DEADLINE + Duration::from_secs(60)) else {
            break;
        };
        lines.push(one);
    }
    let feed_done = began.elapsed();
    let picked = digest.join().unwrap();
    let burst_done = began.elapsed();
    let in_wait: Vec<u64> = lines
        .iter()
        .filter_map(|(_, s)| match s {
            Shown::InWait(ms) => Some(*ms),
            _ => None,
        })
        .collect();
    let mut late: Vec<u64> = lines
        .iter()
        .filter_map(|(_, s)| match s {
            Shown::Late(ms) => Some(*ms),
            _ => None,
        })
        .collect();
    late.sort_unstable();
    let mut shown_at: Vec<u64> = in_wait.iter().chain(&late).copied().collect();
    shown_at.sort_unstable();
    let shown = shown_at.len();

    // Two minutes after the burst: the helper let go (its 60 s idle) and
    // this process quiet.
    let helper_pid = service.engines().apple().helper_pid();
    thread::sleep(Duration::from_secs(120));
    let helper_after = service.engines().apple().helper_pid();
    let cpu_after = cpu_of(&[std::process::id()]);

    let rows = broker_rows(&state);
    let mut report = serde_json::Map::new();
    let mut lane_one_waits = Vec::new();
    for lane in Lane::ALL {
        let n = u64::from(lane.number());
        let mut waits: Vec<u64> = rows
            .iter()
            .filter(|r| r.0 == "broker.ran" && r.2 == n)
            .map(|r| r.3)
            .collect();
        waits.sort_unstable();
        let ran: Vec<u64> = rows
            .iter()
            .filter(|r| r.0 == "broker.ran" && r.2 == n)
            .map(|r| r.4)
            .collect();
        let left = rows
            .iter()
            .filter(|r| r.0 == "broker.left" && r.2 == n)
            .count();
        let failed = rows
            .iter()
            .filter(|r| r.0 == "broker.ran" && r.2 == n && r.5 != "ok" && r.5 != "started")
            .count();
        if lane == Lane::Interactive {
            lane_one_waits.clone_from(&waits);
        }
        report.insert(
            format!("lane{n}"),
            serde_json::json!({
                "generations": waits.len(),
                "wait_p50_ms": percentile(&waits, 50.0),
                "wait_p95_ms": percentile(&waits, 95.0),
                "wait_max_ms": waits.last().copied().unwrap_or(0),
                "ran_max_ms": ran.iter().max().copied().unwrap_or(0),
                "ran_total_ms": ran.iter().sum::<u64>(),
                "left": left,
                "failed": failed,
            }),
        );
    }
    let p95 = percentile(&lane_one_waits, 95.0);
    let start_count = starts(&state);
    report.insert("starts".into(), serde_json::json!(start_count));
    report.insert("feed_lines_asked".into(), serde_json::json!(TURNS));
    report.insert("feed_lines_shown".into(), serde_json::json!(shown));
    report.insert(
        "feed_lines_in_wait".into(),
        serde_json::json!(in_wait.len()),
    );
    report.insert("feed_lines_late".into(), serde_json::json!(late.len()));
    report.insert(
        "feed_lines_refused".into(),
        serde_json::json!(lines.iter().filter(|l| l.1 == Shown::Refused).count()),
    );
    report.insert(
        "feed_lines_failed".into(),
        serde_json::json!(
            lines.iter().filter(|l| l.1 == Shown::Failed).count() + (TURNS - lines.len())
        ),
    );
    report.insert(
        "feed_line_shown_after_ms".into(),
        serde_json::json!({
            "p50": percentile(&shown_at, 50.0),
            "p95": percentile(&shown_at, 95.0),
            "max": shown_at.last().copied().unwrap_or(0),
        }),
    );
    report.insert("feed_s".into(), serde_json::json!(feed_done.as_secs()));
    report.insert("digest_picks".into(), serde_json::json!(picked));
    report.insert("bot_outcomes".into(), serde_json::json!(outcomes));
    report.insert(
        "questions_s".into(),
        serde_json::json!(questions_done.as_secs()),
    );
    report.insert("burst_s".into(), serde_json::json!(burst_done.as_secs()));
    report.insert("bg_output_max".into(), serde_json::json!(BG_OUTPUT_MAX));
    report.insert(
        "helper_running_after_burst".into(),
        serde_json::json!(helper_pid.is_some()),
    );
    report.insert(
        "helper_running_2min_after".into(),
        serde_json::json!(helper_after.is_some()),
    );
    report.insert(
        "cpu_2min_after".into(),
        serde_json::json!(cpu_after.iter().map(|(_, c)| *c).collect::<Vec<_>>()),
    );
    println!("BROKER-REPORT {}", serde_json::Value::Object(report));

    // A question was really asked through the broker, each at lane 1 first.
    assert!(
        lane_one_waits.len() >= QUESTIONS.len(),
        "{lane_one_waits:?}"
    );
    // Background really ran alongside.
    assert!(rows.iter().any(|r| r.0 == "broker.ran" && r.2 == 4));
    assert!(
        p95 <= P95_BAR_MS,
        "lane-1 wait p95 {p95} ms over {P95_BAR_MS} ms: {lane_one_waits:?}"
    );
    // One start of the model (the burst kept it warm throughout).
    assert_eq!(start_count, 1, "one start");
    // ADR-0041 §6, amended: no line lost to its wait: every turn came out
    // shown or refused, none failed or left.
    let failed = lines.iter().filter(|l| l.1 == Shown::Failed).count() + (TURNS - lines.len());
    assert_eq!(failed, 0, "feed lines lost: {lines:?}");
    assert!(
        helper_after.is_none(),
        "the helper let go after its idle time"
    );
    service.release();
}
