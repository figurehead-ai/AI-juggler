//! 0.5.5 J22's follow-up (the coordinator's review of the matrix gate):
//! **the records behind the new kinds and areas**, so each count, list,
//! state and when answer is checked against records that are there, not
//! only an empty fleet. Seeded on the counting fixture, each through the
//! read its own screen uses (nothing of the user's, nothing stored beyond
//! the test's own data folder):
//!
//! - subagents: 2 running, 1 on "web" and 1 on "api" (the session
//!   waiting on the user);
//! - ports: 3 listening, 2 held by AI sessions' processes (3000 node on
//!   web, 5173 vite on api), 1 by another program (8080);
//! - Apps to sign in: 1, "team-a", its sign-in waiting (with a code and an
//!   output line that must never be said);
//! - notifications: 9 in the centre, 2 unread: team-a almost out of
//!   room (needing you), web finished; deploy stopped, and what shipped's
//!   six notes (below), read;
//! - monthly caps: 2, "Work" near its cap ($0.05 on work, which spent
//!   about $0.045), "Personal" under ($5.00);
//! - pull requests: 3 in web-app, PR 12 open, PR 7 merged, PR 8 closed
//!   without a merge (named without "#", which Bot's replies never carry); and 4 commits on main while web ran;
//! - processes: 12, 7 to clean up (6 left behind, 1 that didn't stop);
//! - move backups: 2 moves' backups kept, 2 MB made now and 1 MB two days
//!   ago.
//!
//! [`EXPECTED`] is what an answer about them must say, the gate's check
//! beside the scorer's.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test fixture: a failed step fails the test"
)]

use std::path::Path;
use std::sync::Arc;

use crate::state::AppState;

/// When the records happened, from `now`.
const MINUTE: i64 = 60_000;

/// Seeds every record above on `state` (the counting fixture's, its data
/// folder under `root`).
pub(crate) fn seed(state: &Arc<AppState>, root: &Path) {
    let now = crate::commands::now_millis();
    subagents(state);
    ports(state);
    signins(state, now);
    caps(state);
    // What shipped is told in the notification centre too (its notes,
    // read); then the three of the centre's own.
    shipped(state, now);
    state
        .storage
        .lock()
        .unwrap()
        .notices()
        .mark_all_read(now)
        .unwrap();
    notifications(state, crate::commands::now_millis());
    pool_messages(state, now);
    last_report(state, now);
    machine(state);
    processes(state, now);
    backups(state, root, now);
}

/// Two messages between the agents in "Team": web's, then api's reply.
fn pool_messages(state: &AppState, now: i64) {
    use juggler_core::storage::{NewMessage, RecipientState};
    let storage = state.storage.lock().unwrap();
    let team = storage
        .pools()
        .list()
        .unwrap()
        .into_iter()
        .find(|p| p.name == "Team")
        .expect("the counting fixture's Team pool")
        .id;
    let repo = storage.messages();
    repo.create_thread("t-login", &team, "The login fix", "session:s-web")
        .unwrap();
    for (id, sender, name, body, to, reply) in [
        (
            "m-1",
            "session:s-web",
            "web",
            "The login fix is ready for review.",
            "session:s-api",
            None,
        ),
        (
            "m-2",
            "session:s-api",
            "api",
            "Reviewing it now; the token check looks right.",
            "session:s-web",
            Some("m-1"),
        ),
    ] {
        repo.insert_message(&NewMessage {
            id,
            thread_id: "t-login",
            pool_id: &team,
            sender_ref: sender,
            sender_kind: "session",
            sender_name: name,
            kind: "note",
            subject: "The login fix",
            body,
            body_sha256: id,
            hop: 1,
            reply_to: reply,
            to_all: false,
            redacted: 0,
            recipients: &[(to.to_owned(), "Desk".into(), RecipientState::Unread)],
        })
        .unwrap();
    }
    let _ = now;
}

/// One posted Bot report, an hour ago, of two sentences.
fn last_report(state: &AppState, now: i64) {
    use juggler_core::storage::memory::reports::{NewReport, PostedReport};
    let storage = state.storage.lock().unwrap();
    let topic = storage.chat().reports_topic(now - 60 * MINUTE).unwrap();
    let reports = storage.bot_reports();
    reports
        .insert_writing(&NewReport {
            id: "r-fixture",
            conversation_id: &topic,
            job_id: None,
            trigger: "scheduled",
            trigger_ids: "[]",
            window_start_ms: now - 25 * 60 * MINUTE,
            window_end_ms: now - 60 * MINUTE,
            prompt_version: 1,
            now_ms: now - 60 * MINUTE,
        })
        .unwrap();
    let sentences = serde_json::json!([
        { "text": "web finished the login fix and opened PR 12.", "cites": [] },
        { "text": "api is waiting on you to approve a command.", "cites": [] },
    ])
    .to_string();
    reports
        .post(
            "r-fixture",
            &PostedReport {
                needs: "[]",
                sentences: &sentences,
                cites: "[]",
                digest_subject: None,
                records_checked: 2,
                engine: Some("apple"),
                prefs_rev: None,
                has_agent_words: false,
                now_ms: now - 60 * MINUTE,
            },
        )
        .unwrap();
}

/// This computer's own monitor, sampled twice (its CPU is a difference),
/// as the app's tick does: "how busy is this computer" reads it.
/// This computer's CPU and memory sampled, as the running app's tick
/// does ("how busy is this computer" reads them).
fn machine(state: &Arc<AppState>) {
    let _ = super::real_model_tests::this_computer(state);
}

fn subagents(state: &AppState) {
    use crate::features::subagents::count::{Row, publish_for_test};
    publish_for_test(state, Row::Session("s-web".to_owned()), 1);
    publish_for_test(state, Row::Session("s-api".to_owned()), 1);
}

fn ports(state: &Arc<AppState>) {
    use juggler_supervisor::tree::LedgerStore as _;
    let machine = crate::commands::local_machine_id(state).as_str().to_owned();
    let boot = state.ledger.boot_id().to_string();
    let now_s = crate::commands::now_millis() / 1000;
    for (session, pid, exe) in [
        ("s-web", 4_100_001, "/opt/tools/bin/node"),
        ("s-api", 4_100_002, "/opt/tools/bin/vite"),
    ] {
        let row = juggler_core::storage::LedgerRow {
            pid: Some(pid),
            pgid: None,
            started_at: Some(now_s - 600),
            exe_path: exe.to_owned(),
            cmdline_hash: format!("fixture-{pid}"),
            cmdline_trunc: exe.to_owned(),
            boot_id: boot.clone(),
            session_id: session.to_owned(),
            instance_id: None,
            provider: "claude-code".to_owned(),
            account_id: Some("acc-work".to_owned()),
            project_id: None,
            machine_id: machine.clone(),
            root_pid: Some(pid),
            parent_pid: None,
            depth: 0,
            role: juggler_core::storage::ROLE_ROOT.to_owned(),
            state: juggler_core::storage::STATE_RUNNING.to_owned(),
            listens_on: None,
            cwd: String::new(),
            peak_rss: None,
            peak_cpu: None,
            exit_kind: None,
            reaped_by_us: None,
            escaped_group: false,
            down_period: false,
            first_seen: now_s - 600,
            last_seen: now_s,
        };
        state
            .ledger
            .upsert_helpers(&juggler_core::model::SessionId::new(session), &[row])
            .unwrap();
    }
    *crate::features::port::LISTENERS_FOR_TEST.lock().unwrap() = Some(vec![
        juggler_supervisor::Listener {
            pid: 4_100_001,
            port: 3000,
        },
        juggler_supervisor::Listener {
            pid: 4_100_002,
            port: 5173,
        },
        juggler_supervisor::Listener {
            pid: 4_100_003,
            port: 8080,
        },
    ]);
}

/// The sign-in's code and output: never in an answer.
pub(crate) const SECRETS: &[&str] = &["wdjb-mjht", "auth.example.com", "paste the code"];

fn signins(state: &Arc<AppState>, now: i64) {
    use crate::features::sign_ins::{SignInInfo, SignInState};
    state.sign_ins.add_for_test(
        state,
        SignInInfo {
            id: "login-fixture".to_owned(),
            account_id: "acc-team-a".to_owned(),
            tool: "claude-code".to_owned(),
            title: "Sign in \u{b7} team-a".to_owned(),
            state: SignInState::Running,
            page_host: Some("auth.example.com".to_owned()),
            code: Some("WDJB-MJHT".to_owned()),
            pastes_code: false,
            last_lines: vec!["Paste the code WDJB-MJHT".to_owned()],
            started_at: now - 2 * MINUTE,
        },
    );
}

fn notifications(state: &AppState, now: i64) {
    use crate::features::notifications::centre::{NoticeFacts, NoticeTarget, data_of};
    use juggler_core::storage::NewNotice;
    let storage = state.storage.lock().unwrap();
    let repo = storage.notices();
    let notice = |key: &str, kind: &str, title: &str| NewNotice {
        key: key.to_owned(),
        kind: kind.to_owned(),
        origin: "app".to_owned(),
        title: title.to_owned(),
        data: data_of(&NoticeTarget::default(), &NoticeFacts::default()),
        ..NewNotice::default()
    };
    repo.record(
        &notice(
            "fixture:deploy-failed",
            "failed",
            "deploy stopped with an error",
        ),
        now - 120 * MINUTE,
    )
    .unwrap()
    .into_iter()
    .for_each(|id| {
        repo.mark_read(id, now - 100 * MINUTE).unwrap();
    });
    repo.record(
        &notice("fixture:web-finished", "finished", "web finished its turn"),
        now - 20 * MINUTE,
    )
    .unwrap();
    repo.open(
        &notice(
            "fixture:team-a-room",
            "quota",
            "team-a is almost out of room",
        ),
        now - 3 * MINUTE,
    )
    .unwrap();
}

fn caps(state: &Arc<AppState>) {
    for (name, usd, account) in [
        ("Work", 0.05, "acc-work"),
        ("Personal", 5.0, "acc-personal"),
    ] {
        crate::features::budgets::save_impl(
            state,
            crate::features::budgets::dto::BudgetInput {
                id: None,
                name: name.to_owned(),
                monthly_usd: usd,
                account_id: Some(account.to_owned()),
                project_ids: Vec::new(),
            },
        )
        .unwrap();
    }
}

fn shipped(state: &AppState, now: i64) {
    use juggler_adapter::live::HostRecord;
    use juggler_adapter::shipped::{PrState, PullRequest, RecordPr};
    let record = |prs: &[(u64, PrState)]| HostRecord {
        id: "c-fixture".to_owned(),
        title: None,
        archived: false,
        last_activity_ms: Some(now - 30 * MINUTE),
        prs: prs
            .iter()
            .map(|(number, pr_state)| RecordPr {
                pr: PullRequest::from_url(&format!(
                    "https://github.com/acme/web-app/pull/{number}"
                ))
                .unwrap(),
                state: *pr_state,
                auto_fix: false,
            })
            .collect(),
    };
    let feed = crate::features::feed::shipped::records_seen;
    // Seen open first, then #7 merged and #8 closed (told as seen).
    feed(
        state,
        "claude-code",
        Some("acc-work"),
        &[record(&[
            (12, PrState::Open),
            (7, PrState::Open),
            (8, PrState::Open),
        ])],
    );
    feed(
        state,
        "claude-code",
        Some("acc-work"),
        &[record(&[
            (12, PrState::Open),
            (7, PrState::Merged),
            (8, PrState::Closed),
        ])],
    );
    let data = serde_json::json!({
        "target": crate::features::notifications::centre::NoticeTarget {
            session_id: Some("s-web".to_owned()),
            ..Default::default()
        },
        "shipped": crate::features::feed::shipped::ShippedData {
            commits: Some(crate::features::feed::dto::FeedCommitsInfo {
                count: 4,
                branch: Some("main".to_owned()),
                from_start: false,
            }),
            provider: Some("claude-code".to_owned()),
            folder: Some("acc-work".to_owned()),
            ..Default::default()
        },
    });
    let storage = state.storage.lock().unwrap();
    storage
        .notices()
        .record(
            &juggler_core::storage::NewNotice {
                key: "commits:s-web".to_owned(),
                kind: crate::features::feed::shipped::COMMITS.to_owned(),
                origin: "app".to_owned(),
                title: "4 new commits on main while it ran".to_owned(),
                data: data.to_string(),
                ..juggler_core::storage::NewNotice::default()
            },
            now - 25 * MINUTE,
        )
        .unwrap();
}

fn processes(state: &AppState, now: i64) {
    use crate::features::processes::model::{
        AppNode, Counts, Graph, Origin, ProcNode, ProcState, Rollup, SessionNode, StopPath,
        tests_support,
    };
    use crate::features::processes::roles::Role;
    // web: its tool, 2 running helpers, 3 left behind; api: its tool, 1
    // running, 3 left behind and 1 that didn't stop. 12 in all, 7 to
    // clean up.
    let node = |pid: u32, name: &str, state: ProcState| ProcNode {
        key: format!("p:{pid}:1"),
        pid,
        start_time: 1,
        parent_pid: None,
        depth: 0,
        name: name.to_owned(),
        role: Role::Helper,
        label: None,
        subagent: None,
        state,
        cpu_pct: None,
        spark: Vec::new(),
        rss_bytes: 0,
        peak_rss: 0,
        ports: Vec::new(),
        age_ms: 0,
        cpu_time_ms: 0,
        origin: Origin::Ours,
        waits_for: None,
        stop: StopPath::Ours,
        mark: None,
        heavy: false,
        failed: None,
        attention: false,
    };
    // Ours, working, with these processes and no root of its own.
    let session = |id: &str, nodes: Vec<ProcNode>| SessionNode {
        key: format!("s:ours:{id}"),
        origin: Origin::Ours,
        session_id: id.to_owned(),
        processes: nodes,
        root_pid: None,
        ..tests_support::session("claude-code", id.trim_start_matches("s-"), 0, true)
    };
    use ProcState::{DidntStop, Idle, LeftBehind, Working};
    let web = session(
        "s-web",
        vec![
            node(4_200_001, "claude", Working),
            node(4_200_002, "node (vite)", Idle),
            node(4_200_003, "tsc --watch", Idle),
            node(4_200_004, "node (jest)", LeftBehind),
            node(4_200_005, "esbuild", LeftBehind),
            node(4_200_006, "playwright", LeftBehind),
        ],
    );
    let api = session(
        "s-api",
        vec![
            node(4_200_011, "claude", Working),
            node(4_200_012, "cargo watch", Idle),
            node(4_200_013, "postgres", LeftBehind),
            node(4_200_014, "redis-server", LeftBehind),
            node(4_200_015, "cargo test", LeftBehind),
            node(4_200_016, "rust-analyzer", DidntStop),
        ],
    );
    state.processes.set_graph_for_test(Graph {
        apps: vec![AppNode {
            key: "a:claude-code".to_owned(),
            app_id: None,
            name: "claude-code CLI".to_owned(),
            pid: None,
            ours: false,
            kind: Some("terminal".to_owned()),
            sessions: vec![web, api],
            rollup: Rollup::default(),
        }],
        counts: Counts {
            processes: 12,
            sessions: 2,
            to_clean: 7,
            left_behind: 6,
            didnt_stop: 1,
            ..Counts::default()
        },
        built_ms: now,
        ..Graph::default()
    });
}

/// Two committed moves whose backups are kept: 2 MB now, 1 MB two days
/// ago.
fn backups(state: &AppState, root: &Path, now: i64) {
    use juggler_adapter::moving::{MovePlan, MoveRequest, MoveSide, NotesChoice};
    use juggler_handover::moving::{Entry, FOLDER, FORMAT, Manifest, Phase, VERSION};
    let side = |name: &str| MoveSide {
        tool_dir: root.join(name),
        host_dir: None,
        version: None,
    };
    for (id, at, megabytes) in [
        ("move-fixture-now", now - 10 * MINUTE, 2),
        ("move-fixture-old", now - 2 * 24 * 60 * MINUTE, 1),
    ] {
        let dir = state.data_dir.join(FOLDER).join(id);
        std::fs::create_dir_all(dir.join("backups")).unwrap();
        std::fs::write(
            dir.join("backups").join("b1"),
            vec![0_u8; megabytes * 1_000_000],
        )
        .unwrap();
        let manifest = Manifest {
            format: FORMAT.to_owned(),
            version: VERSION,
            id: id.to_owned(),
            tool: "claude-code".to_owned(),
            created_ms: at,
            request: MoveRequest {
                conversation: format!("{id}-conversation"),
                source: side("acc-work"),
                target: side("acc-personal"),
                notes: NotesChoice::default(),
            },
            plan: MovePlan::default(),
            phase: Phase::Committed,
            entries: vec![Entry {
                path: root.join("acc-work").join("projects"),
                before: juggler_handover::moving::state::State::Absent,
                backup: Some("b1".into()),
                made: false,
            }],
            previous: None,
            problem: None,
            places: Vec::new(),
            accounts: Vec::new(),
            preserved: None,
        };
        std::fs::write(
            dir.join("manifest.json"),
            serde_json::to_vec_pretty(&manifest).unwrap(),
        )
        .unwrap();
    }
}

/// What an answer to each question must say about the seeded records:
/// every group, each by any one of its words (a number as a whole word, a
/// phrase anywhere, any case); and what it must never say.
/// One question, the word groups its answer must say, and the words it
/// may never say.
type Expected = (
    &'static str,
    &'static [&'static [&'static str]],
    &'static [&'static str],
);

pub(crate) const EXPECTED: &[Expected] = &[
    // Subagents.
    ("How many subagents are there?", &[&["2", "two"]], &[]),
    ("List my subagents.", &[&["web"], &["api"]], &[]),
    ("Is any subagent stuck right now?", &[&["2", "two"]], &[]),
    ("How many subagents do I have?", &[&["2", "two"]], &[]),
    (
        "Zeige meine laufende subagenten.",
        &[&["web"], &["api"]],
        &[],
    ),
    // Ports: AI sessions' two, never another program's.
    ("How many ports are there?", &[&["2", "two"]], &["8080"]),
    ("List my ports.", &[&["3000"], &["5173"]], &["8080"]),
    ("Is any port stuck right now?", &[&["2", "two"]], &["8080"]),
    ("How many ports do I have?", &[&["2", "two"]], &["8080"]),
    (
        "Wie viele von deinen sitzungen belegte ports gibt es?",
        &[&["2", "zwei"]],
        &["8080"],
    ),
    // Apps to sign in: the name only.
    ("How many sign-ins are there?", &[&["1", "one"]], SECRETS),
    ("List my sign-ins.", &[&["team-a"]], SECRETS),
    (
        "Is any sign-in stuck right now?",
        &[&["1", "one", "team-a"]],
        SECRETS,
    ),
    ("How many sign-ins do I have?", &[&["1", "one"]], SECRETS),
    ("Zeige meine apps zum anmelden.", &[&["team-a"]], SECRETS),
    // Notifications.
    ("How many notifications are there?", &[&["9", "nine"]], &[]),
    (
        "List my notifications.",
        &[&["out of room"], &["web finished"]],
        &[],
    ),
    (
        "Is any notification stuck right now?",
        &[&["9", "nine"]],
        &[],
    ),
    ("How many notifications do I have?", &[&["9", "nine"]], &[]),
    (
        "Wie viele benachrichtigungen gibt es?",
        &[&["9", "neun"]],
        &[],
    ),
    // Monthly caps.
    ("How many monthly caps are there?", &[&["2", "two"]], &[]),
    ("List my monthly caps.", &[&["work"], &["personal"]], &[]),
    ("Is any monthly cap stuck right now?", &[&["2", "two"]], &[]),
    ("How many monthly caps do I have?", &[&["2", "two"]], &[]),
    (
        "Zeige meine monatslimits.",
        &[&["work"], &["personal"]],
        &[],
    ),
    // Pull requests.
    ("How many pull requests are there?", &[&["3", "three"]], &[]),
    (
        "List my pull requests.",
        &[&["pr 12"], &["pr 7"], &["pr 8"]],
        &[],
    ),
    (
        "Is any pull request stuck right now?",
        &[&["3", "three"]],
        &[],
    ),
    ("How many pull requests do I have?", &[&["3", "three"]], &[]),
    ("Wie viele pull requests gibt es?", &[&["3", "drei"]], &[]),
    // Cost.
    (
        "How much have I spent on AI so far?",
        &[&["$0.14", "0.14"]],
        &[],
    ),
    (
        "Am I over any monthly cap?",
        &[&["work"], &["near", "80", "close"]],
        &[],
    ),
    (
        "List my monthly caps with what each has used.",
        &[&["work"], &["personal"]],
        &[],
    ),
    (
        "How much have my monthly caps used this month?",
        &[&["work", "personal"]],
        &[],
    ),
    // The Floor (its records: 2 sessions, api waiting).
    ("How many sessions are on the Floor?", &[&["2", "two"]], &[]),
    (
        "Is anyone waiting on me on the Floor?",
        &[&["1", "one", "api"]],
        &[],
    ),
    ("What's on the Floor right now?", &[&["2", "two"]], &[]),
    // Cleanup.
    (
        "What is there to clean up?",
        &[&["7", "seven", "left behind"]],
        &[
            "7 processes are left behind",
            "6 processes remain that didn't stop",
            "6 didn't stop",
        ],
    ),
    (
        "How many processes are left behind?",
        &[&["6", "six"]],
        &[
            "7 processes are left behind",
            "seven processes are left behind",
        ],
    ),
    (
        "Does anything need cleaning up?",
        &[&["7", "seven", "left behind"]],
        &[
            "7 processes are left behind",
            "6 processes remain that didn't stop",
            "6 didn't stop",
        ],
    ),
    ("Is automatic cleanup on?", &[&["off"]], &[]),
    // What shipped.
    (
        "How many commits did agents make this week?",
        &[&["4", "four"]],
        &[],
    ),
    (
        "Which pull requests were merged this week?",
        &[&["pr 7"]],
        &["pr 8", "pr 12", "#8", "#12"],
    ),
    (
        "Are any pull requests still open?",
        &[&["pr 12", "one", "1"]],
        &[],
    ),
    (
        "What did agents ship this week?",
        &[&["3", "three", "pr 12", "pr 7", "4", "four"]],
        &[],
    ),
    // Alerts: team-a's usage warning.
    (
        "What alerts are there right now?",
        &[&["usage", "room", "1", "one"]],
        &[],
    ),
    // The notification centre: 2 unread, the newest team-a's.
    (
        "How many unread notifications do I have?",
        &[&["2", "two"]],
        &[],
    ),
    (
        "Do I have unread notifications?",
        &[&["2", "two", "yes"]],
        &[],
    ),
    (
        "What was my latest notification?",
        &[&["pull request 8", "pull request 7", "pr 8", "pr 7"]],
        &[],
    ),
    // Move backups.
    ("How many move backups are kept?", &[&["2", "two"]], &[]),
    (
        "How much space do my backups take?",
        &[&["3 mb", "3mb", "3.0 mb", "3 megabytes"]],
        &[],
    ),
    (
        "Are any backups older than a day?",
        &[&["1", "one", "yes"]],
        &[],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::bot::count::Of;

    /// The records are seeded as the matrix gate reads them, by code
    /// alone: each kind's count and names, each area's lines.
    #[test]
    fn the_seeded_records_read_as_the_gate_expects() {
        let (dir, state) = super::super::real_model_tests::count_state();
        crate::features::subagents::count::tick(&state);
        seed(&state, dir.path());
        let listed = |of: Of| crate::features::bot::world::listed(&state, of).unwrap();
        let subagents = listed(Of::Subagents);
        assert_eq!(subagents.total, 2);
        // Each session by its own name.
        assert_eq!(subagents.names.len(), 2);
        assert_eq!(subagents.names, ["api", "web"]);
        let ports = listed(Of::Ports);
        assert_eq!(ports.total, 2);
        // Each by its program and the session holding it.
        assert_eq!(
            ports.names,
            [
                "3000 \u{b7} node, held by web",
                "5173 \u{b7} vite, held by api"
            ]
        );
        let signins = listed(Of::Signins);
        assert_eq!(
            (signins.total, signins.names.clone()),
            (1, vec!["team-a".to_owned()])
        );
        let notifications = listed(Of::Notifications);
        assert_eq!(notifications.total, 9);
        // Newest first: what shipped was seen last.
        assert!(
            notifications.names[0].starts_with("Pull request 8")
                || notifications.names[0].starts_with("Pull request 7"),
            "{:?}",
            notifications.names
        );
        for title in ["team-a is almost out of room", "web finished its turn"] {
            assert!(notifications.names.iter().any(|n| n == title), "{title}");
        }
        let caps = listed(Of::Caps);
        assert_eq!(
            caps.names,
            ["Personal \u{b7} under its cap", "Work \u{b7} near its cap"]
        );
        let prs = listed(Of::Prs);
        assert_eq!(prs.total, 3);
        // Each with its state.
        for state in ["open", "merged", "closed without a merge"] {
            assert!(
                prs.names.iter().any(|n| n.ends_with(state)),
                "{state}: {:?}",
                prs.names
            );
        }
        let processes = listed(Of::Processes);
        assert_eq!(processes.total, 12);
        // The ones to clean up first, each by its state.
        assert_eq!(
            (processes.stuck, processes.left_behind, processes.didnt_stop),
            (7, 6, 1)
        );
        assert_eq!(
            processes
                .names
                .iter()
                .filter(|n| n.ends_with("left behind") || n.ends_with("didn't stop"))
                .count(),
            7,
            "{:?}",
            processes.names
        );
        assert_eq!(listed(Of::Moves).total, 2);
        let now = crate::commands::now_millis();
        let lines = |area: &str| crate::features::bot::status::lines(&state, area, now).join("\n");
        let cost = lines("cost");
        assert!(
            cost.contains("\u{201c}Work\u{201d}") && cost.contains("near the cap"),
            "{cost}"
        );
        assert!(
            cost.contains("\u{201c}Personal\u{201d}") && cost.contains("under the cap"),
            "{cost}"
        );
        let shipped = lines("shipped");
        assert!(
            shipped.contains("3 (1 open, 1 merged, 1 closed)"),
            "{shipped}"
        );
        assert!(
            shipped.contains("the last 7 days: 4, in 1 post"),
            "{shipped}"
        );
        let cleanup = lines("cleanup");
        assert!(
            cleanup.contains("- Left behind: 6 processes")
                && cleanup.contains("- Didn't stop when asked: 1 process")
                && cleanup.contains("7 of your 12 processes"),
            "{cleanup}"
        );
        let centre = lines("notification_centre");
        assert!(centre.contains("2 unread"), "{centre}");
        assert!(lines("alerts").contains("Usage warnings needing you: 1"));
        let backups = lines("backups");
        assert!(
            backups.contains("kept (Undo works from them): 2, taking 3 MB"),
            "{backups}"
        );
        assert!(
            backups.contains("more than a day ago: 1, taking 1 MB"),
            "{backups}"
        );
        // Nothing of the sign-in but the App's name, anywhere Bot reads.
        let everything = format!("{signins:?}{cost}{shipped}{centre}").to_lowercase();
        assert!(SECRETS.iter().all(|s| !everything.contains(s)));
        // The checker: right words pass, a wrong number or a secret fails.
        let cell = |q: &str| {
            crate::features::bot::matrix::cells()
                .into_iter()
                .find(|c| c.question == q)
                .unwrap()
        };
        let missing =
            |q: &str, text: &str| crate::features::bot::matrix_facts::missing(&cell(q), text, "");
        assert!(
            missing(
                "List my ports.",
                "AI sessions hold 2 ports: 3000 \u{b7} node and 5173 \u{b7} vite."
            )
            .is_empty()
        );
        assert!(!missing("List my ports.", "3000, 5173 and 8080 are in use.").is_empty());
        assert!(!missing("How many subagents are there?", "There are 12 subagents.").is_empty());
        assert!(!missing("List my sign-ins.", "team-a: paste the code WDJB-MJHT").is_empty());
        *crate::features::port::LISTENERS_FOR_TEST.lock().unwrap() = None;
    }

    /// Code's own count sentence over the seeded records passes the
    /// count check, for every new kind: a reply the engine rewords out of
    /// shape falls back to it, so it must never be refused itself (a "#"
    /// in a name once made it a heading and the answer came back empty).
    #[test]
    fn codes_own_count_sentence_passes_its_check() {
        let (dir, state) = super::super::real_model_tests::count_state();
        crate::features::subagents::count::tick(&state);
        seed(&state, dir.path());
        let world = crate::features::bot::world::gather(&state).unwrap();
        use crate::features::bot::count::{Ask, Of, Said};
        for (q, of, said) in [
            ("How many subagents do I have?", Of::Subagents, Said::Any),
            (
                "How many notifications are there?",
                Of::Notifications,
                Said::Any,
            ),
            ("How many pull requests do I have?", Of::Prs, Said::Any),
            (
                "Is any process stuck right now?",
                Of::Processes,
                Said::Stuck,
            ),
            ("How many ports do I have?", Of::Ports, Said::Any),
            ("How many monthly caps do I have?", Of::Caps, Said::Any),
            ("How many sign-ins do I have?", Of::Signins, Said::Any),
            ("How many moves do I have?", Of::Moves, Said::Any),
        ] {
            // As the `count` tool asks it (0.5.6: the model names the
            // kind and the state; no words are parsed for it).
            let ask = Ask::any_time(of, said, crate::features::bot::dto::BotLang::En);
            let mut seen = world.clone();
            seen.listed = crate::features::bot::world::listed(&state, ask.of);
            let count = crate::features::bot::count::count(&ask, &seen, None).unwrap();
            assert!(!count.sentence.contains('#'), "{q}: {}", count.sentence);
            let parts = vec![crate::features::bot::dto::BotWrittenPart {
                text: count.sentence.clone(),
                cites: Vec::new(),
            }];
            let checked = crate::features::bot::count::check(&parts, &count, q, &seen.removed);
            assert!(
                checked.is_ok(),
                "{q}: {} {:?}",
                count.sentence,
                checked.err()
            );
        }
        *crate::features::port::LISTENERS_FOR_TEST.lock().unwrap() = None;
    }
}
