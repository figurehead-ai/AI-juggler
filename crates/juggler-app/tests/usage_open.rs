//! Opening Usage (30 days) on a realistic, synthetic Mac: dozens of apps,
//! thousands of session files, a quarter of a million calls. The page's
//! reads (the dashboard, the runway's week, the cost cuts, the top
//! sessions) run as the screen runs them, at once; timed cold (the first
//! read after a start) and kept (every open after). No real data: the
//! transcripts are generated here, in a temporary folder.
//!
//! `usage_open_measure` (ignored, `--nocapture`) prints the timings at
//! full size; the others run at a small size in every test pass.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    clippy::print_stderr,
    reason = "a test and a measurement (it prints its timings): test crates are pragmatic by policy (QUALITY.md §2)"
)]

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use juggler_app::features::usage_history::dto::UsageQueryInput;
use juggler_app::features::usage_history::{self as history, cuts};
use juggler_app::paging::PageRequest;
use juggler_app::state::AppState;
use juggler_app::usage_pipeline;
use juggler_core::model::{Account, AccountId, HarnessId, Timestamp};

const DAY: i64 = 24 * 60 * 60 * 1000;
const HOUR: i64 = 60 * 60 * 1000;

fn tools() -> juggler_adapter::AdapterRegistry {
    let mut registry = juggler_adapter::AdapterRegistry::new();
    registry.register(Arc::new(juggler_adapters::ClaudeCodeAdapter::with_bin(
        "/bin/true",
    )));
    registry
}

fn open(data: &Path) -> Arc<AppState> {
    Arc::new(AppState::init_with_registry(data.to_path_buf(), tools()).unwrap())
}

/// The fixture's size.
#[derive(Clone, Copy)]
struct Size {
    apps: usize,
    sessions_per_app: usize,
    calls_per_session: usize,
}

const MODELS: [&str; 3] = ["claude-opus-4-6", "claude-sonnet-4-5", "claude-haiku-4-5"];

fn iso(ms: i64) -> String {
    jiff::Timestamp::from_millisecond(ms).unwrap().to_string()
}

/// `size.apps` Claude Code apps, each with its folder of session files
/// over the last 45 days, the calls spread through each session's day.
fn seed(state: &Arc<AppState>, root: &Path, size: Size, now: i64) {
    for app in 0..size.apps {
        let id = format!("app-{app:02}");
        let folder = root.join(&id);
        std::fs::create_dir_all(folder.join("projects")).unwrap();
        std::fs::write(
            folder.join(juggler_adapters::claude_code::MANAGED_MARKER),
            "",
        )
        .unwrap();
        for s in 0..size.sessions_per_app {
            let n = app * size.sessions_per_app + s;
            let project = folder
                .join("projects")
                .join(format!("-Users-dev-work-proj-{}", n % 23));
            std::fs::create_dir_all(&project).unwrap();
            let session = format!("{:08x}-0000-4000-8000-{:012x}", app, s);
            let start = now - ((n as i64 * 7_919_003) % (45 * DAY)) - 2 * HOUR;
            let mut lines = String::new();
            let _ = writeln!(
                lines,
                "{{\"type\":\"user\",\"uuid\":\"u-{n}\",\"sessionId\":\"{session}\",\"cwd\":\"/Users/dev/work/proj-{}\",\"timestamp\":\"{}\",\"message\":{{\"role\":\"user\",\"content\":\"Fix the build\"}}}}",
                n % 23,
                iso(start)
            );
            for call in 0..size.calls_per_session {
                let at = start + call as i64 * 37_000;
                let _ = writeln!(
                    lines,
                    "{{\"type\":\"assistant\",\"uuid\":\"a-{n}-{call}\",\"sessionId\":\"{session}\",\"timestamp\":\"{}\",\"message\":{{\"id\":\"msg-{n}-{call}\",\"role\":\"assistant\",\"model\":\"{}\",\"usage\":{{\"input_tokens\":{},\"output_tokens\":{},\"cache_read_input_tokens\":{},\"cache_creation_input_tokens\":{}}}}}}}",
                    iso(at),
                    MODELS[(n + call) % MODELS.len()],
                    100 + (n * 37 + call * 11) % 9_000,
                    20 + (n * 13 + call * 7) % 3_000,
                    10_000 + (n * 101 + call) % 50_000,
                    (n * 7 + call) % 2_000,
                );
            }
            std::fs::write(project.join(format!("{session}.jsonl")), lines).unwrap();
        }
        state
            .storage
            .lock()
            .unwrap()
            .accounts()
            .insert(&Account {
                id: AccountId::new(id.as_str()),
                harness: HarnessId::new("claude-code"),
                label: format!("App {app:02}"),
                plan: None,
                state_dir: folder,
                cleanup_opt_in: false,
                renewal_date: None,
                preview_opt_in: false,
                import_source_path: None,
                import_origin: None,
                imported_at: None,
                in_place: false,
            })
            .unwrap();
    }
}

/// A data folder and its app folders, read once (the usage reading and
/// the conversations index, as the app's first start reads them).
struct Fixture {
    _dir: tempfile::TempDir,
    data: PathBuf,
    apps: PathBuf,
    now: i64,
}

fn fixture(size: Size) -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("app-data");
    let now = Timestamp::now().millis();
    let state = open(&data);
    seed(&state, &dir.path().join("apps"), size, now);
    let started = Instant::now();
    // A file-scan tick: every transcript, read from its start.
    usage_pipeline::ingest_pass(&state, 4);
    juggler_app::features::conversations::refresh_impl(&state).unwrap();
    usage_pipeline::save_kept(&state);
    juggler_app::features::conversations::saved::save(&state);
    eprintln!(
        "[usage-open] fixture: {} apps, {} session files, {} calls, read in {:?}",
        size.apps,
        size.apps * size.sessions_per_app,
        size.apps * size.sessions_per_app * size.calls_per_session,
        started.elapsed()
    );
    drop(state);
    limit_readings(&data.join("juggler.sqlite"), size.apps, now);
    Fixture {
        apps: dir.path().join("apps"),
        _dir: dir,
        data,
        now,
    }
}

/// The limit readings a long-used Mac keeps: about 340,000 (each app's
/// 5-hour and weekly windows, read every few seconds for weeks), and 1,600
/// limit hits no move record ties to one app (D-171), as the store holds
/// them. Written raw: the fixture's size, in a second.
#[allow(clippy::disallowed_methods, reason = "a fixture written raw, at size")]
fn limit_readings(db: &Path, apps: usize, now: i64) {
    let conn = rusqlite::Connection::open(db).unwrap();
    conn.execute_batch(&format!(
        "BEGIN;
         WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 342155)
         INSERT INTO quota_samples (account, window, ts, used_pct, resets_at, confidence)
             SELECT printf('app-%02d', i % {apps}), CASE i % 2 WHEN 0 THEN 'five_hour' ELSE 'weekly' END,
                    {start} + i * 11000, 40.0, {start} + i * 11000 + 18000000, 'measured' FROM n;
         WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 1601)
         INSERT INTO quota_samples (account, window, ts, used_pct, resets_at, confidence, unlinked_at)
             SELECT printf('app-%02d', i % {apps}), CASE i % 2 WHEN 0 THEN 'five_hour' ELSE 'weekly' END,
                    {start} + i * 2000003 + 1, 100.0, {start} + i * 2000003 + 18000001, 'measured',
                    {start} + i * 2000003 + 1 FROM n;
         INSERT OR IGNORE INTO quota_sample_sources (account, window, ts, source)
             SELECT account, window, ts, CASE WHEN unlinked_at IS NULL THEN 'statusline' ELSE 'api_retry' END
             FROM quota_samples;
         COMMIT;",
        start = now - 45 * DAY,
    ))
    .unwrap();
}

/// A day's start in UTC (the screen cuts in the user's zone; the shape is
/// the same).
fn day_start(at: i64) -> i64 {
    at - at.rem_euclid(DAY)
}

/// The queries Usage (30 days) sends on open: the dashboard's, the
/// runway's week, the cost cuts'.
fn page_queries(now: i64) -> (UsageQueryInput, UsageQueryInput, UsageQueryInput) {
    let hour = now - now.rem_euclid(HOUR);
    let start = day_start(now) - 29 * DAY;
    let mut edges: Vec<i64> = (0..30).map(|d| start + d * DAY).collect();
    edges.push(hour.max(edges[29] + 1) + 1);
    let dashboard = UsageQueryInput {
        edges_ms: edges.clone(),
        group_by: "profile".to_owned(),
        profile: None,
        profiles: None,
        project: None,
        top: Some(10),
    };
    let week_start = day_start(now) - 6 * DAY;
    let mut week: Vec<i64> = (0..28).map(|q| week_start + q * 6 * HOUR).collect();
    week.retain(|edge| *edge < now);
    week.push(now + 1);
    let runway = UsageQueryInput {
        edges_ms: week,
        group_by: "profile".to_owned(),
        profile: None,
        profiles: None,
        project: None,
        top: Some(0),
    };
    let cuts = UsageQueryInput {
        edges_ms: vec![edges[0], edges[edges.len() - 1]],
        group_by: "profile".to_owned(),
        profile: None,
        profiles: None,
        project: None,
        top: Some(0),
    };
    (dashboard, runway, cuts)
}

/// The page's reads, at once on four threads as the screen sends them;
/// the time until the dashboard's answer, and until the last.
fn open_page(state: &Arc<AppState>, now: i64) -> (Duration, Duration) {
    let (dashboard, runway, cut) = page_queries(now);
    let started = Instant::now();
    let threads = vec![
        {
            let (state, input) = (Arc::clone(state), dashboard.clone());
            std::thread::spawn(move || {
                history::summary_impl(&state, &input).unwrap();
                started.elapsed()
            })
        },
        {
            let (state, input) = (Arc::clone(state), runway);
            std::thread::spawn(move || {
                history::history_impl(&state, &input).unwrap();
                started.elapsed()
            })
        },
        {
            let (state, input) = (Arc::clone(state), cut);
            std::thread::spawn(move || {
                cuts::cuts_impl(&state, &input).unwrap();
                started.elapsed()
            })
        },
        {
            let (state, input) = (Arc::clone(state), dashboard);
            std::thread::spawn(move || {
                history::sessions_page_impl(
                    &state,
                    &input,
                    &PageRequest {
                        cursor: None,
                        limit: Some(20),
                    },
                )
                .unwrap();
                started.elapsed()
            })
        },
        {
            let state = Arc::clone(state);
            std::thread::spawn(move || {
                juggler_app::features::quota::unlinked::unlinked_page(
                    &state,
                    &PageRequest {
                        cursor: None,
                        limit: Some(20),
                    },
                )
                .unwrap();
                started.elapsed()
            })
        },
    ];
    let times: Vec<Duration> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    (times[0], times.into_iter().max().unwrap())
}

/// The kept figures for `input`, read while another thread holds the
/// storage lock for `hold` (a long hold elsewhere, as the stall was): the
/// time they took, and them.
fn kept_while_held(
    state: &Arc<AppState>,
    input: &UsageQueryInput,
    hold: Duration,
) -> (
    Duration,
    Option<juggler_app::features::usage_history::UsageHistoryInfo>,
) {
    let (held, release) = std::sync::mpsc::channel();
    let holder = {
        let state = Arc::clone(state);
        std::thread::spawn(move || {
            let _storage = state.storage.lock().unwrap();
            held.send(()).unwrap();
            std::thread::sleep(hold);
        })
    };
    release.recv().unwrap();
    let started = Instant::now();
    let kept = history::kept::last(state, input);
    let took = started.elapsed();
    holder.join().unwrap();
    (took, kept)
}

fn measure(size: Size) {
    let fixture = fixture(size);
    // A start, then Usage opened: the first read after a start.
    let state = open(&fixture.data);
    let (first, first_all) = open_page(&state, fixture.now);
    // Opened again (a minute later: the screen's own memory is stale).
    let mut again = Vec::new();
    for _ in 0..3 {
        again.push(open_page(&state, fixture.now));
    }
    // Each read alone, in turn.
    let (dashboard, runway, cut) = page_queries(fixture.now);
    for _ in 0..2 {
        let t = Instant::now();
        juggler_app::features::conversations::commands::list_impl(&state).unwrap();
        let list = t.elapsed();
        let t = Instant::now();
        history::history_impl(&state, &dashboard).unwrap();
        let d = t.elapsed();
        let t = Instant::now();
        history::history_impl(&state, &runway).unwrap();
        let r = t.elapsed();
        let t = Instant::now();
        cuts::cuts_impl(&state, &cut).unwrap();
        let c = t.elapsed();
        let t = Instant::now();
        juggler_app::features::quota::unlinked::unlinked_page(
            &state,
            &PageRequest {
                cursor: None,
                limit: Some(20),
            },
        )
        .unwrap();
        let u = t.elapsed();
        eprintln!(
            "[usage-open] alone: conversations list {list:?}, dashboard {d:?}, runway {r:?}, cuts {c:?}, limits not linked {u:?}"
        );
    }
    drop(state);
    // Another start: the kept figures first (with the storage lock held
    // elsewhere for 2 s), then the page's reads.
    let state = open(&fixture.data);
    let (kept_took, kept) = kept_while_held(&state, &dashboard, Duration::from_secs(2));
    assert!(kept.is_some(), "kept from the run before");
    let (restart, restart_all) = open_page(&state, fixture.now);
    eprintln!(
        "[usage-open] first read after a start: dashboard {first:?}, all cards {first_all:?}"
    );
    eprintln!("[usage-open] opened again (same run): {again:?}");
    eprintln!(
        "[usage-open] after another start: kept figures shown in {kept_took:?} (storage held elsewhere), fresh dashboard {restart:?}, all cards {restart_all:?}"
    );
}

#[test]
#[ignore = "a measurement: builds 4,000 session files"]
fn usage_open_measure() {
    let _alone = alone();
    measure(Size {
        apps: 40,
        sessions_per_app: 100,
        calls_per_session: 60,
    });
}

/// The tests here count parses process-wide: one at a time.
fn alone() -> std::sync::MutexGuard<'static, ()> {
    static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    ALONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

const SMALL: Size = Size {
    apps: 12,
    sessions_per_app: 25,
    calls_per_session: 12,
};

/// After a start, Usage's figures are the kept ones, at once, even while
/// another read holds the storage lock; they are exactly what the fresh
/// read says, and the fresh read after them says the same.
#[test]
fn usage_opens_on_its_kept_figures_at_once() {
    let _alone = alone();
    let fixture = fixture(SMALL);
    let (dashboard, runway, _) = page_queries(fixture.now);
    let state = open(&fixture.data);
    assert!(
        history::kept::last(&state, &dashboard).is_none(),
        "nothing kept before the first read"
    );
    let fresh = history::summary_impl(&state, &dashboard).unwrap();
    let week = history::summary_impl(&state, &runway).unwrap();
    assert!(fresh.totals.messages > 0 && week.totals.messages > 0);
    drop(state);

    // A start: shown from what was kept, with the storage lock held.
    let state = open(&fixture.data);
    let (took, kept) = kept_while_held(&state, &dashboard, Duration::from_millis(1_500));
    let kept = kept.expect("kept across the start");
    assert!(
        took < Duration::from_millis(250),
        "kept figures took {took:?}"
    );
    assert_eq!(kept.totals.tokens, fresh.totals.tokens, "tokens exactly");
    assert_eq!(kept.totals.messages, fresh.totals.messages);
    assert_eq!(kept.totals.sessions, fresh.totals.sessions);
    assert_eq!(kept.edges_ms, fresh.edges_ms);
    assert_eq!(
        kept.series.iter().map(|s| s.io.clone()).collect::<Vec<_>>(),
        fresh
            .series
            .iter()
            .map(|s| s.io.clone())
            .collect::<Vec<_>>()
    );
    let cents = |usd: Option<f64>| usd.map(|usd| (usd * 100.0).round());
    assert_eq!(cents(kept.totals.usd), cents(fresh.totals.usd));
    assert_eq!(kept.read_ms, fresh.read_ms, "says when it was read");
    // The week is its own question.
    let kept_week = history::kept::last(&state, &runway).unwrap();
    assert_eq!(kept_week.totals.tokens, week.totals.tokens);

    // An hour later the same question (its edges moved) still finds them.
    let mut later = dashboard.clone();
    later.edges_ms = later.edges_ms.iter().map(|edge| edge + HOUR).collect();
    assert!(history::kept::last(&state, &later).is_some());
    // Another scope doesn't.
    let mut one = dashboard.clone();
    one.profile = Some("app-03".into());
    assert!(history::kept::last(&state, &one).is_none());

    // The fresh read: the same figures (nothing changed), kept anew.
    let again = history::summary_impl(&state, &dashboard).unwrap();
    assert_eq!(again.totals.tokens, fresh.totals.tokens);
    assert_eq!(again.totals.messages, fresh.totals.messages);
    assert_eq!(cents(again.totals.usd), cents(fresh.totals.usd));
    assert!(history::kept::last(&state, &dashboard).unwrap().read_ms >= fresh.read_ms);

    // The cache off: nothing kept is shown.
    state.cache.set_on(false).unwrap();
    assert!(history::kept::last(&state, &dashboard).is_none());
}

/// A start reads only what changed: the usage reading and the
/// conversations index parse no unchanged file, and one changed file once.
#[test]
fn a_pass_over_unchanged_files_parses_none() {
    let _alone = alone();
    let fixture = fixture(SMALL);
    let state = open(&fixture.data);
    let (parsed, read) = (
        usage_pipeline::files_parsed(),
        juggler_app::features::conversations::files_read(),
    );
    usage_pipeline::ingest_pass(&state, 4);
    juggler_app::features::conversations::refresh_impl(&state).unwrap();
    assert_eq!(
        usage_pipeline::files_parsed() - parsed,
        0,
        "usage: none parsed"
    );
    assert_eq!(
        juggler_app::features::conversations::files_read() - read,
        0,
        "conversations: none read"
    );
    // The page's reads parse nothing either.
    let (dashboard, _, _) = page_queries(fixture.now);
    history::summary_impl(&state, &dashboard).unwrap();
    assert_eq!(usage_pipeline::files_parsed() - parsed, 0);
    assert_eq!(juggler_app::features::conversations::files_read() - read, 0);

    // One session goes on: that file only, once.
    let file = std::fs::read_dir(
        std::fs::read_dir(fixture.apps.join("app-00").join("projects"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path(),
    )
    .unwrap()
    .next()
    .unwrap()
    .unwrap()
    .path();
    let session = file.file_stem().unwrap().to_string_lossy().to_string();
    let line = format!(
        "{{\"type\":\"assistant\",\"uuid\":\"a-more\",\"sessionId\":\"{session}\",\"timestamp\":\"{}\",\"message\":{{\"id\":\"msg-more\",\"role\":\"assistant\",\"model\":\"claude-opus-4-6\",\"usage\":{{\"input_tokens\":5,\"output_tokens\":1}}}}}}\n",
        iso(fixture.now)
    );
    std::fs::OpenOptions::new()
        .append(true)
        .open(&file)
        .unwrap()
        .write_all(line.as_bytes())
        .unwrap();
    usage_pipeline::ingest_pass(&state, 8);
    juggler_app::features::conversations::refresh_impl(&state).unwrap();
    assert_eq!(usage_pipeline::files_parsed() - parsed, 1, "usage: the one");
    assert_eq!(
        juggler_app::features::conversations::files_read() - read,
        1,
        "conversations: the one"
    );
}
