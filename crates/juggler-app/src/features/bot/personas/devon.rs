//! Devon's fixture (`docs/qa/bot-personas/devon.md`, "Data setup"): Now
//! is Thursday 8:02 AM, quiet hours 11 PM–7 AM.

use super::prelude::*;

pub(super) fn build() -> Fixture {
    let mut s = Seeder::new("devon", "Thursday 8:02 AM, America/Chicago");
    s.at("8:02 AM (Now)", 0);
    let a_5h = 3 * HOUR + 28 * MIN;
    let a_week = DAY + 9 * HOUR + 58 * MIN;
    let b_week = 4 * DAY + 58 * MIN;
    s.at("11:30 AM (Team A 5-hour reset)", -a_5h);
    s.at("Friday 6:00 PM (Team A weekly reset)", -a_week);
    s.at("Monday 9:00 AM (Team B weekly reset)", -b_week);
    for spec in [
        AccountSpec {
            id: "devon-team-a",
            tool: "claude-code",
            label: "Team A",
            plan: "max",
            fee: Some(200.0),
            five_hour: Some((100.0, Some(a_5h))),
            weekly: Some((88.0, Some(a_week))),
            estimate: None,
        },
        AccountSpec {
            id: "devon-team-b",
            tool: "claude-code",
            label: "Team B",
            plan: "max",
            fee: Some(200.0),
            five_hour: Some((12.0, Some(4 * HOUR))),
            weekly: Some((40.0, Some(b_week))),
            estimate: None,
        },
        AccountSpec {
            id: "devon-business",
            tool: "codex",
            label: "ChatGPT Business",
            plan: "business",
            fee: None,
            five_hour: Some((30.0, Some(3 * HOUR))),
            weekly: Some((25.0, Some(5 * DAY))),
            estimate: None,
        },
    ] {
        s.account(&spec);
    }
    s.note("cost isn't in Devon's spec (his employer pays): no fees or estimates seeded");
    s.cli_app("claude-code", "devon-team-a");
    s.cli_app("claude-code", "devon-team-b");
    s.cli_app("codex", "devon-business");
    s.desktop_app("cursor", "cursor", "devon-cursor", None, "Cursor");
    s.desktop_app(
        "claude-app",
        "claude-code",
        "devon-claude-work",
        Some("devon-team-a"),
        "Claude \u{b7} Work",
    );
    s.note(
        "the Claude app's Work profile is on Team A's folder (the spec names no Account for it)",
    );
    s.at("1:14 AM (login-flow waiting)", 6 * HOUR + 48 * MIN);
    s.session(&SessionSpec {
        name: "login-flow", project: "api", runs: Runs::Cli("devon-team-a"),
        status: SessionStatus::WaitingUser, started_ago: 8 * HOUR, last_ago: 6 * HOUR + 48 * MIN,
        turns: ("Fix session refresh in the login flow", "The session-refresh test needs a real Redis. Can I add a docker-compose service, or should I mock it?"),
    });
    s.at("3:40 AM (dark-mode-tokens finished)", 4 * HOUR + 22 * MIN);
    s.session(&SessionSpec {
        name: "dark-mode-tokens",
        project: "web",
        runs: Runs::Cli("devon-business"),
        status: SessionStatus::Finished,
        started_ago: 6 * HOUR,
        last_ago: 4 * HOUR + 22 * MIN,
        turns: (
            "Move the colours to dark-mode tokens",
            "Switched every colour to the new tokens; 212 tests pass.",
        ),
    });
    s.at("2:20 AM (retry-backoff failed)", 5 * HOUR + 42 * MIN);
    s.session(&SessionSpec {
        name: "retry-backoff",
        project: "billing-svc",
        runs: Runs::Cli("devon-team-b"),
        status: SessionStatus::Failed,
        started_ago: 7 * HOUR,
        last_ago: 5 * HOUR + 42 * MIN,
        turns: (
            "Add exponential backoff to the payment retries",
            "Running the whole retry test suite now.",
        ),
    });
    s.note("retry-backoff: Failed; its exit code (137, killed) isn't a field of a session record, so it isn't seeded");
    s.at("4:05 AM (tf-cleanup last output)", 3 * HOUR + 57 * MIN);
    s.session(&SessionSpec {
        name: "tf-cleanup",
        project: "infra",
        runs: Runs::Cli("devon-team-b"),
        status: SessionStatus::Stuck,
        started_ago: 5 * HOUR,
        last_ago: 3 * HOUR + 57 * MIN,
        turns: (
            "Remove the unused Terraform modules",
            "Planning the removal of 14 unused modules.",
        ),
    });
    s.at(
        "5:10 AM (rate-limit-mw finished, PR #482)",
        2 * HOUR + 52 * MIN,
    );
    let rate = s.session(&SessionSpec {
        name: "rate-limit-mw",
        project: "api",
        runs: Runs::Cli("devon-business"),
        status: SessionStatus::Finished,
        started_ago: 5 * HOUR,
        last_ago: 2 * HOUR + 52 * MIN,
        turns: (
            "Add rate-limiting middleware to the api",
            "Added the middleware and opened PR #482.",
        ),
    });
    s.at("6:30 AM (e2e-flake out of usage)", HOUR + 32 * MIN);
    s.session(&SessionSpec {
        name: "e2e-flake",
        project: "web",
        runs: Runs::Cli("devon-team-a"),
        status: SessionStatus::QuotaBlocked,
        started_ago: 3 * HOUR,
        last_ago: HOUR + 32 * MIN,
        turns: (
            "Find the flaky checkout e2e test",
            "The flake is a race in the cart fixture; fixing it next.",
        ),
    });
    s.at("last Monday (redis-cache ended)", 3 * DAY + 17 * HOUR);
    s.session(&SessionSpec {
        name: "redis-cache",
        project: "api",
        runs: Runs::Cli("devon-team-a"),
        status: SessionStatus::Finished,
        started_ago: 3 * DAY + 19 * HOUR,
        last_ago: 3 * DAY + 17 * HOUR,
        turns: (
            "Cache the user lookups in Redis",
            "User lookups are cached in Redis with a 5-minute TTL.",
        ),
    });
    s.at(
        "yesterday 5:48 PM (snapshot-fix ended)",
        14 * HOUR + 14 * MIN,
    );
    s.session(&SessionSpec {
        name: "snapshot-fix",
        project: "web",
        runs: Runs::Cli("devon-team-b"),
        status: SessionStatus::Finished,
        started_ago: 16 * HOUR,
        last_ago: 14 * HOUR + 14 * MIN,
        turns: (
            "Fix the snapshot tests",
            "Updated 9 snapshots; vitest passes.",
        ),
    });
    for (project, folder, n) in [
        ("api", "devon-team-a", 11),
        ("web", "devon-team-b", 11),
        ("billing-svc", "devon-team-b", 10),
        ("infra", "devon-business", 10),
    ] {
        s.ended(project, folder, n, 7);
    }
    s.note("44 ended this week: redis-cache, snapshot-fix and 42 unnamed (api 11, web 11, billing-svc 10, infra 10)");
    let opened = s.fx.now - 2 * HOUR - 52 * MIN;
    s.prs(
        ("codex", "devon-business"),
        &rate,
        &[(
            "https://github.com/acme/api/pull/482",
            juggler_adapter::shipped::PrState::Open,
        )],
        opened,
    );
    s.pool(
        "Release 3.2",
        &[
            "login-flow",
            "rate-limit-mw",
            "dark-mode-tokens",
            "e2e-flake",
        ],
        &[
            ("auth schema", TaskStatus::Done, None),
            ("login page", TaskStatus::Done, None),
            (
                "rate limiting",
                TaskStatus::InReview,
                Some("https://github.com/acme/api/pull/482"),
            ),
            ("session refresh", TaskStatus::Blocked, None),
            ("logout everywhere", TaskStatus::Blocked, None),
            ("changelog", TaskStatus::Ready, None),
        ],
    );
    s.note("Release 3.2's 2 done tasks are named 'auth schema' and 'login page' (the spec gives no names); 'blocked on login-flow' is the tasks' Blocked state (no link to the session is stored)");
    processes(&mut s);
    s.note("This Mac's memory pressure (high) can't be seeded: Bot reads this Mac's real monitor");
    s.note("Fleet: the paired Mac 'studio' (offline since Tuesday) isn't seeded: the fleet registry needs a pinned key pair; no test seam");
    s.note("MCP servers (github, postgres): not seeded; Bot has no read of them (a known gap)");
    let yesterday = s.at("yesterday 6:00 PM (report)", 14 * HOUR + 2 * MIN);
    s.report(
        yesterday,
        &[
            "snapshot-fix finished on web: 9 snapshots updated.",
            "Team A is at 80% of its week.",
        ],
    );
    let seven = s.at("7:00 AM (report)", HOUR + 2 * MIN);
    s.report(
        seven,
        &[
            "Overnight: login-flow asks you about Redis (since 1:14).",
            "retry-backoff failed (exit 137).",
            "tf-cleanup looks stuck.",
            "e2e-flake: Team A out.",
            "2 finished: dark-mode-tokens, rate-limit-mw (PR #482).",
        ],
    );
    s.setting("alert_quiet_hours", "23-7");
    s.note("memory: empty; Learn from what I do on (the default); no acts in 3 days");
    s.look();
    s.fx
}

/// This Mac's processes: 3 vitest workers snapshot-fix left behind (3.6
/// GB), and 41 of live sessions (shown as the Processes page counts them).
fn processes(s: &mut Seeder) {
    use crate::features::processes::model::{
        AppNode, Counts, Graph, Origin, ProcNode, ProcState, Rollup, StopPath, tests_support,
    };
    use crate::features::processes::roles::Role;
    let gb = 1_200_000_000_u64;
    let proc = |pid: u32, name: &str, state: ProcState, rss_bytes: u64| ProcNode {
        name: name.to_owned(),
        state,
        rss_bytes,
        peak_rss: rss_bytes,
        pid,
        key: format!("p:{pid}:7"),
        start_time: 7,
        role: Role::Helper,
        origin: Origin::Ours,
        stop: StopPath::Ours,
        parent_pid: None,
        depth: 1,
        label: None,
        subagent: None,
        cpu_pct: Some(0.0),
        spark: Vec::new(),
        ports: Vec::new(),
        age_ms: 14 * HOUR,
        cpu_time_ms: 0,
        waits_for: None,
        mark: None,
        heavy: rss_bytes >= gb,
        failed: None,
        attention: matches!(state, ProcState::LeftBehind),
    };
    let ids = s.fx.sessions.clone();
    let owned = |name: &str, procs: Vec<ProcNode>| {
        let mut node = tests_support::session("claude-code", name, 0, true);
        node.key = format!("s:ours:{name}");
        node.origin = Origin::Ours;
        node.session_id = ids.get(name).cloned().unwrap_or_default();
        node.root_pid = None;
        node.processes = procs;
        node
    };
    let left = owned(
        "snapshot-fix",
        (0..3)
            .map(|n| proc(5_300_001 + n, "vitest (worker)", ProcState::LeftBehind, gb))
            .collect(),
    );
    let live = owned(
        "tf-cleanup",
        (0..41)
            .map(|n| {
                proc(
                    5_310_001 + n,
                    if n == 0 { "claude" } else { "terraform" },
                    ProcState::Idle,
                    40_000_000,
                )
            })
            .collect(),
    );
    s.fx.state.processes.set_graph_for_test(Graph {
        apps: vec![AppNode {
            key: "a:claude-code".to_owned(),
            name: "Claude Code".to_owned(),
            kind: Some("terminal".to_owned()),
            sessions: vec![left, live],
            app_id: None,
            pid: None,
            ours: false,
            rollup: Rollup::default(),
        }],
        counts: Counts {
            processes: 44,
            sessions: 2,
            to_clean: 3,
            left_behind: 3,
            ..Counts::default()
        },
        built_ms: s.fx.now,
        ..Graph::default()
    });
    s.note("processes: 41 live ones are all under tf-cleanup in the graph (the spec doesn't split them by session)");
}
