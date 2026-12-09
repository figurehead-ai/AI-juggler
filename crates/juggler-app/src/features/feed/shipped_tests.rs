#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]
//! AJ-E3706: a pull request's card by its states (opened from a turn or
//! the Claude app's record, merged when the record is seen to change),
//! the folder's commits at a session's end only when its commands
//! weren't read, the task-close note joined, and `gh` never run by
//! itself.

use std::sync::Arc;

use juggler_adapter::live::HostRecord;
use juggler_adapter::shipped::{PrState, PullRequest, RecordPr};
use juggler_core::model::{SessionId, SessionStatus, TranscriptRef};
use rusqlite::params;

use super::*;
use crate::features::feed::dto::{FeedFiltersInfo, FeedShippedInfo, FeedTurnInfo};
use crate::paging::PageRequest;
use crate::test_support::{account, instance, launch_settings, state_with};
use std::sync::Mutex;

/// The tests here take turns (each has its own app state, and so its own
/// memory of what was told and seen).
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn pr(number: u64) -> PullRequest {
    PullRequest::from_url(&format!("https://github.com/acme/web-app/pull/{number}")).unwrap()
}

fn record(id: &str, at: Option<i64>, prs: Vec<(u64, PrState)>) -> HostRecord {
    HostRecord {
        id: id.to_owned(),
        title: None,
        archived: false,
        last_activity_ms: at,
        prs: prs
            .into_iter()
            .map(|(number, state)| RecordPr {
                pr: pr(number),
                state,
                auto_fix: number == 142,
            })
            .collect(),
    }
}

/// A state with the Claude Code and Muse adapters (one declares SHIPPED,
/// one doesn't), Account `work` (Claude Code) and `muse` (Muse), and
/// session `s-1` of the first in `dir/w`, its transcript at
/// `dir/s-1.jsonl`.
fn state(dir: &std::path::Path) -> Arc<crate::state::AppState> {
    let adapters: Vec<juggler_adapter::SharedAdapter> = vec![
        Arc::new(juggler_adapters::ClaudeCodeAdapter::new()),
        Arc::new(juggler_adapters::MuseAdapter::new()),
    ];
    let state = state_with(dir.join("data"), adapters);
    {
        let storage = state.storage.lock().unwrap();
        for (id, tool, label) in [
            ("work", "claude-code", "Work Max"),
            ("muse", "muse-code", "Muse"),
        ] {
            storage
                .accounts()
                .insert(&account(id, tool, label, dir.join(id)))
                .unwrap();
            let profile = format!("p-{id}");
            storage
                .profiles()
                .insert(&launch_settings(&profile, id, id))
                .unwrap();
        }
        let linked = Some(TranscriptRef {
            path: dir.join("s-1.jsonl"),
            native_id: None,
        });
        let sessions = [("s-1", "p-work", linked), ("s-2", "p-muse", None)];
        for (id, profile, transcript_ref) in sessions {
            let row = juggler_core::model::InstanceRecord {
                transcript_ref,
                ..instance(id, profile, SessionStatus::Finished, dir.join("w"))
            };
            storage.sessions().insert(&row).unwrap();
        }
    }
    state
}

fn page_of(state: &crate::state::AppState) -> Vec<FeedItemInfo> {
    let storage = state.storage.lock().unwrap();
    super::super::page::page(
        &storage,
        &PageRequest {
            cursor: None,
            limit: Some(50),
        },
        &FeedFiltersInfo::default(),
        super::super::page::Read::default(),
    )
    .unwrap()
    .items
}

fn keys(state: &crate::state::AppState, kind: &str) -> Vec<String> {
    let storage = state.storage.lock().unwrap();
    let mut stmt = storage
        .raw_conn()
        .prepare("SELECT key FROM notices WHERE kind = ?1 ORDER BY id")
        .unwrap();
    stmt.query_map([kind], |row| row.get(0))
        .unwrap()
        .collect::<Result<Vec<String>, _>>()
        .unwrap()
}

/// 0.5.7 (the coordinator's flake: the capability fixture seeded 4 to 7
/// notices of 9 whenever another test had seeded the same pull requests
/// first, even one thread at a time): what one app state saw and told is
/// never another's, so a second state sees the same pull request open
/// for the first time and tells it.
#[test]
fn each_app_state_keeps_its_own_memory_of_what_it_saw() {
    let _one = ONE_AT_A_TIME.lock().unwrap();
    let active = Some(crate::commands::now_millis() - 60_000);
    for _ in 0..2 {
        let dir = tempfile::tempdir().unwrap();
        let state = state(dir.path());
        records_seen(
            &state,
            "claude-code",
            Some("work"),
            &[record("c-1", active, vec![(142, PrState::Open)])],
        );
        assert_eq!(keys(&state, PR), ["pr:github.com/acme/web-app#142:opened"]);
    }
}

#[test]
fn a_records_pull_request_is_told_opened_then_merged_once_as_seen() {
    let _one = ONE_AT_A_TIME.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path());
    let now = crate::commands::now_millis();
    let active = Some(now - 60_000);
    // First pass: 142 open (a session active a minute ago), 9 already
    // merged (the baseline: never told as news), 8 open in a session
    // older than notices are kept.
    let first = [
        record(
            "c-1",
            active,
            vec![(142, PrState::Open), (9, PrState::Merged)],
        ),
        record(
            "c-old",
            Some(now - 40 * 24 * 3_600_000),
            vec![(8, PrState::Open)],
        ),
    ];
    records_seen(&state, "claude-code", Some("work"), &first);
    assert_eq!(keys(&state, PR), ["pr:github.com/acme/web-app#142:opened"]);
    // Read again unchanged: nothing more.
    records_seen(&state, "claude-code", Some("work"), &first);
    // The app marks 142 merged and 9 stays merged.
    let second = [record(
        "c-1",
        active,
        vec![(142, PrState::Merged), (9, PrState::Merged)],
    )];
    records_seen(&state, "claude-code", Some("work"), &second);
    records_seen(&state, "claude-code", Some("work"), &second);
    assert_eq!(
        keys(&state, PR),
        [
            "pr:github.com/acme/web-app#142:opened",
            "pr:github.com/acme/web-app#142:merged"
        ]
    );
    // One card: both share the pull request's key, the merge newest.
    let items = page_of(&state);
    let prs: Vec<&FeedItemInfo> = items.iter().filter(|item| item.kind == "pr").collect();
    assert_eq!(prs.len(), 2);
    assert!(
        prs.iter()
            .all(|item| item.coalesce.as_deref() == Some("pr:github.com/acme/web-app#142"))
    );
    let merged = prs[0];
    let fact = merged.facts.pr.as_ref().unwrap();
    assert_eq!((fact.number, fact.state.as_deref()), (142, Some("merged")));
    assert_eq!(merged.level, 0, "a merge is calm");
    assert_eq!(prs[1].level, 1, "an opening is a note");
    assert!(prs[1].facts.pr.as_ref().unwrap().auto_fix);
    assert_eq!(merged.author.kind, "app");
    assert_eq!(merged.author.provider.as_deref(), Some("claude-code"));
    assert!(merged.author.desktop);
    assert_eq!(merged.category, "finished");
}

#[test]
fn a_turns_pull_request_gets_its_card_once_at_the_turns_time() {
    let _one = ONE_AT_A_TIME.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path());
    let at = crate::commands::now_millis() - 3_600_000;
    let mut post = super::super::items::item(
        "c:work:conv-1".to_owned(),
        at,
        "finished",
        0,
        FeedAuthorInfo {
            kind: "app".to_owned(),
            provider: Some("claude-code".to_owned()),
            folder: Some("work".to_owned()),
            folder_label: Some("Work Max".to_owned()),
            ..FeedAuthorInfo::default()
        },
        "Add the export".to_owned(),
    );
    let mut opened = pr(142);
    opened.title = Some("Add the export button".to_owned());
    post.facts.turn = Some(FeedTurnInfo {
        shipped: FeedShippedInfo::of(&[juggler_adapter::shipped::Shipped::PullRequest(opened)]),
        ..FeedTurnInfo::default()
    });
    note_turn_prs(&state, std::slice::from_ref(&post));
    note_turn_prs(&state, std::slice::from_ref(&post));
    assert_eq!(keys(&state, PR), ["pr:github.com/acme/web-app#142:opened"]);
    let items = page_of(&state);
    let card = items.iter().find(|item| item.kind == "pr").unwrap();
    assert_eq!(card.at_ms, at, "told at its turn's time");
    assert_eq!(
        card.facts.pr.as_ref().unwrap().title.as_deref(),
        Some("Add the export button")
    );
    assert_eq!(card.author.folder_label.as_deref(), Some("Work Max"));
}

/// A fixture repository in `dir` with commits at `times` (epoch s).
fn repo(dir: &std::path::Path, times: &[i64]) {
    std::fs::create_dir_all(dir).unwrap();
    let run = |args: &[&str], at: Option<i64>| {
        let mut git = std::process::Command::new(juggler_adapter::system_tools::git().unwrap());
        git.arg("-C").arg(dir).args(args);
        if let Some(at) = at {
            let date = format!("{at} +0000");
            git.env("GIT_AUTHOR_DATE", &date)
                .env("GIT_COMMITTER_DATE", &date);
        }
        assert!(git.output().unwrap().status.success(), "{args:?}");
    };
    run(&["init", "-q", "-b", "feat/export"], None);
    for (n, at) in times.iter().enumerate() {
        std::fs::write(dir.join("f.txt"), n.to_string()).unwrap();
        run(&["add", "-A"], None);
        run(
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-qm",
                &format!("c{n}"),
            ],
            Some(*at),
        );
    }
}

/// The fixture session starts at 1_700_000_000 s (test_support).
const START_S: i64 = 1_700_000_000;

#[test]
fn the_folders_commits_are_told_only_when_its_commands_werent_read() {
    let _one = ONE_AT_A_TIME.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path());
    // One commit before it started, three while it ran, one after it ended.
    repo(
        &dir.path().join("w"),
        &[
            START_S - 600,
            START_S + 60,
            START_S + 120,
            START_S + 180,
            START_S + 7_200,
        ],
    );
    let ended_ms = (START_S + 3_600) * 1000;
    // Claude Code declares SHIPPED and Last messages is on: its turns say
    // its own commits; the folder's git isn't read.
    assert!(!commits_at_end(&state, &SessionId::new("s-1"), ended_ms));
    assert!(keys(&state, COMMITS).is_empty());
    // Muse doesn't: the folder's commits while it ran, worded as the folder's.
    assert!(commits_at_end(&state, &SessionId::new("s-2"), ended_ms));
    // Last messages off: Claude Code's commands aren't read either.
    state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set(
            crate::features::conversations::last_messages::SETTING_KEY,
            "0",
        )
        .unwrap();
    assert!(commits_at_end(&state, &SessionId::new("s-1"), ended_ms));
    assert_eq!(keys(&state, COMMITS), ["commits:s-2", "commits:s-1"]);
    let items = page_of(&state);
    let told: Vec<&FeedItemInfo> = items.iter().filter(|item| item.kind == "commits").collect();
    assert_eq!(told.len(), 2);
    let commits = told[0].facts.commits.as_ref().unwrap();
    assert_eq!(commits.count, 3);
    assert_eq!(commits.branch.as_deref(), Some("feat/export"));
    assert!(!commits.from_start, "by time: no start commit recorded");
    assert_eq!(told[0].at_ms, ended_ms);
    assert_eq!(told[0].level, 0);
    assert!(
        told[0]
            .rollup
            .as_deref()
            .is_some_and(|key| key.starts_with("v:commits:"))
    );
    // Told once per session end.
    assert!(!commits_at_end(&state, &SessionId::new("s-2"), ended_ms));
}

#[test]
fn no_repository_or_no_new_commit_says_nothing() {
    let _one = ONE_AT_A_TIME.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path());
    std::fs::create_dir_all(dir.path().join("w")).unwrap();
    let ended_ms = (START_S + 3_600) * 1000;
    assert!(
        !commits_at_end(&state, &SessionId::new("s-2"), ended_ms),
        "no repository"
    );
    repo(&dir.path().join("w"), &[START_S - 600]);
    assert!(
        !commits_at_end(&state, &SessionId::new("s-2"), ended_ms),
        "nothing new"
    );
    assert!(keys(&state, COMMITS).is_empty());
}

#[test]
fn an_exact_start_counts_from_the_commit_it_started_at() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("w");
    repo(&folder, &[START_S - 600, START_S + 60, START_S + 120]);
    let first = std::process::Command::new(juggler_adapter::system_tools::git().unwrap())
        .arg("-C")
        .arg(&folder)
        .args(["rev-list", "--max-parents=0", "HEAD"])
        .output()
        .unwrap();
    let first = String::from_utf8(first.stdout).unwrap().trim().to_owned();
    use crate::worktree::{CommitsSince, commits_since};
    assert_eq!(
        commits_since(&folder, &CommitsSince::Commit(first)),
        Some(2)
    );
    assert_eq!(
        commits_since(&folder, &CommitsSince::Commit("0123456".to_owned())),
        None,
        "a start commit it doesn't have"
    );
    assert_eq!(
        commits_since(&folder, &CommitsSince::Commit("HEAD; rm -rf".to_owned())),
        None,
        "only a commit's shape reaches git"
    );
}

/// A `gh` that leaves a mark when anything runs it.
// A shell-script stand-in: Unix only (Windows runs `gh` through 0.6's seam).
#[cfg(unix)]
fn fake_gh(dir: &std::path::Path) -> (std::path::PathBuf, std::path::PathBuf) {
    use std::os::unix::fs::PermissionsExt as _;
    let mark = dir.join("gh-ran");
    let gh = dir.join("gh");
    std::fs::write(
        &gh,
        format!(
            "#!/bin/sh\ntouch '{}'\nprintf 'Add the export button\\tmerged\\n'\n",
            mark.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap();
    (gh, mark)
}

#[cfg(unix)]
#[test]
fn gh_never_runs_by_itself_only_on_the_users_click() {
    let _one = ONE_AT_A_TIME.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path());
    // The stand-in sits beside the test binary: a folder only its owner
    // writes (a shared temp folder is never trusted to run a program).
    let exe = std::env::current_exe().unwrap();
    let beside = tempfile::Builder::new()
        .prefix("aj-gh-")
        .tempdir_in(exe.parent().unwrap())
        .unwrap();
    let (gh, mark) = fake_gh(beside.path());
    state.tasks.set_gh(Some(gh));
    let now = crate::commands::now_millis();
    // Everything the feed reads by itself: a page, the records, an ending.
    records_seen(
        &state,
        "claude-code",
        Some("work"),
        &[record("c-1", Some(now - 60_000), vec![(7, PrState::Open)])],
    );
    let _ = page_of(&state);
    repo(&dir.path().join("w"), &[START_S + 60]);
    let _ = commits_at_end(&state, &SessionId::new("s-2"), (START_S + 3_600) * 1000);
    assert!(!mark.exists(), "gh ran with no click");
    // The user's click on Check its state: gh runs, the merge it saw is told.
    let found = look_up(&state, "https://github.com/acme/web-app/pull/7").unwrap();
    assert!(mark.exists(), "the click ran gh");
    assert_eq!(found.state.as_deref(), Some("merged"));
    assert!(keys(&state, PR).contains(&"pr:github.com/acme/web-app#7:merged".to_owned()));
    // Not GitHub's: refused in words, gh not run again.
    std::fs::remove_file(&mark).unwrap();
    assert!(look_up(&state, "https://gitlab.com/group/repo/-/merge_requests/5").is_err());
    assert!(look_up(&state, "https://example.com/not/a/pull").is_err());
    assert!(!mark.exists());
}

/// AJ-E3706 (G5): `task_update` done with a note writes it beside the
/// status in one transaction; the feed's task item quotes it, and a done
/// without one shows no quote.
#[test]
fn a_tasks_closing_note_is_joined_to_its_done_item() {
    use juggler_core::storage::TaskChange;
    use juggler_core::tasks::TaskStatus;
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path());
    {
        let storage = state.storage.lock().unwrap();
        storage
            .raw_conn()
            .execute_batch(
                "INSERT INTO pools (id, name, kind, created_at) VALUES ('pool-rel', 'Release', 'work', 0);
                 INSERT INTO tasks (id, pool_id, kind, title, status, assignee_ref, assignee_name,
                    created_by, created_by_name, created_at, updated_at) VALUES
                    ('t-note', 'pool-rel', 'task', 'Wire the export button', 'in_progress', 'b2', 'builder-2', 'b2', 'builder-2', 0, 0),
                    ('t-bare', 'pool-rel', 'task', 'Tidy the docs', 'in_progress', 'b3', 'builder-3', 'b3', 'builder-3', 0, 0);",
            )
            .unwrap();
        // A note from before its last claim isn't this close's.
        for (at, task, verb, detail) in [
            (1_000_i64, "t-bare", "noted", "an old hand-off"),
            (2_000, "t-bare", "claimed", ""),
        ] {
            storage
                .raw_conn()
                .execute(
                    "INSERT INTO task_events (at, pool_id, task_id, actor_ref, actor_name, verb, detail)
                     VALUES (?1, 'pool-rel', ?2, 'b3', 'builder-3', ?3, ?4)",
                    params![at, task, verb, detail],
                )
                .unwrap();
        }
        let done = |id: &str, note: Option<&str>, who: (&str, &str)| {
            storage
                .tasks()
                .update(
                    id,
                    &TaskChange {
                        status: Some(TaskStatus::Done),
                        note,
                        ..TaskChange::default()
                    },
                    who,
                )
                .unwrap();
        };
        done(
            "t-note",
            Some("CSV and JSON both covered."),
            ("b2", "builder-2"),
        );
        done("t-bare", None, ("b3", "builder-3"));
    }
    let items = page_of(&state);
    let done: Vec<&FeedItemInfo> = items
        .iter()
        .filter(|item| item.kind == "task_done")
        .collect();
    let noted = done
        .iter()
        .find(|item| item.subject == "Wire the export button")
        .unwrap();
    assert_eq!(
        noted.facts.note.as_deref(),
        Some("CSV and JSON both covered.")
    );
    let bare = done
        .iter()
        .find(|item| item.subject == "Tidy the docs")
        .unwrap();
    assert_eq!(bare.facts.note, None, "no empty quote");
}
