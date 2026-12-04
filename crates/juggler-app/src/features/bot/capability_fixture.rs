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
    processes(state, now);
    backups(state, root, now);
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
    use crate::features::processes::model::{Counts, Graph};
    state.processes.set_graph_for_test(Graph {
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
        "Wie viele belegte ports gibt es?",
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
    ("What is there to clean up?", &[&["7", "seven"]], &[]),
    (
        "How many processes are left behind?",
        &[&["7", "seven", "6", "six"]],
        &[],
    ),
    ("Does anything need cleaning up?", &[&["7", "seven"]], &[]),
    ("Is automatic cleanup on?", &[&["on", "off", "paused"]], &[]),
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

/// What `text` (an answer to `question`) misses of [`EXPECTED`], and what
/// it says that it never may; empty when it says all of it (or the
/// question isn't one of them).
#[must_use]
pub(crate) fn missing(question: &str, text: &str) -> Vec<String> {
    let Some((_, must, never)) = EXPECTED.iter().find(|(q, _, _)| *q == question) else {
        return Vec::new();
    };
    let lower = text.to_lowercase();
    let said = super::check::words(text);
    let says = |token: &str| {
        let number = token.chars().all(|c| c.is_ascii_digit())
            || [
                "one", "two", "three", "four", "six", "seven", "nine", "zwei", "drei", "neun",
                "yes",
            ]
            .contains(&token);
        if number {
            said.iter().any(|w| w == token)
        } else {
            lower.contains(token)
        }
    };
    let mut out: Vec<String> = must
        .iter()
        .filter(|group| !group.iter().any(|t| says(t)))
        .map(|group| format!("says none of {group:?}"))
        .collect();
    out.extend(
        never
            .iter()
            .filter(|t| lower.contains(*t))
            .map(|t| format!("says {t:?}")),
    );
    out
}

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
        // Each session as Bot names it ("web · started 4:51 PM").
        assert_eq!(subagents.names.len(), 2);
        assert!(
            subagents.names[0].starts_with("api") && subagents.names[0].ends_with(": 1 running")
        );
        assert!(
            subagents.names[1].starts_with("web") && subagents.names[1].ends_with(": 1 running")
        );
        let ports = listed(Of::Ports);
        assert_eq!(ports.total, 2);
        assert_eq!(ports.names, ["3000 \u{b7} node", "5173 \u{b7} vite"]);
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
        assert_eq!(caps.names, ["Personal", "Work"]);
        let prs = listed(Of::Prs);
        assert_eq!(prs.total, 3);
        assert_eq!(listed(Of::Processes).total, 12);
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
        assert!(lines("cleanup").contains(": 7 of 12 processes"));
        let centre = lines("notification_centre");
        assert!(centre.contains("2 unread"), "{centre}");
        assert!(lines("alerts").contains("Usage warnings needing you: 1"));
        let backups = lines("backups");
        assert!(
            backups.contains("kept (Undo works from them): 2, 3 MB"),
            "{backups}"
        );
        assert!(
            backups.contains("more than a day ago: 1, 1 MB"),
            "{backups}"
        );
        // Nothing of the sign-in but the App's name, anywhere Bot reads.
        let everything = format!("{signins:?}{cost}{shipped}{centre}").to_lowercase();
        assert!(SECRETS.iter().all(|s| !everything.contains(s)));
        // The checker: right words pass, a wrong number or a secret fails.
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
        for q in [
            "How many subagents do I have?",
            "How many notifications are there?",
            "How many pull requests do I have?",
            "Is any process stuck right now?",
            "How many ports do I have?",
            "How many monthly caps do I have?",
            "How many sign-ins do I have?",
            "How many moves do I have?",
        ] {
            // As the planner asks it: a yes-no "is any …" read as a count
            // with its state kept (`commands::counted_reading`).
            let mut reading = crate::features::bot::question::read(q);
            reading.count = true;
            let ask = crate::features::bot::count::ask_of(q, &reading).expect(q);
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
