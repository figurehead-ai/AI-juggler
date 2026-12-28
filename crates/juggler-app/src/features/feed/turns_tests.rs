#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

//! AJ-E3705: another app's conversation in the feed is its turns, each a
//! post with what the turn was, read from its own transcript: a fixture
//! Claude app session (the Code tab's transcript in the profile's
//! `projects/`, the app's own record beside it naming it by
//! `cliSessionId`), the transcript indexed by the real adapter. A transcript gone falls back honestly; Last messages off
//! reads nothing; an adapter that doesn't declare the turn ends claims
//! none. Lab files only (a temporary folder), never a real profile.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value, json};

use crate::features::feed::dto::{FeedFiltersInfo, FeedItemInfo};
use crate::paging::{Page, PageRequest};
use crate::state::AppState;
use crate::test_support::append_lines as append;

pub(crate) const SESSION: &str = "0a1b2c3d-0000-4000-8000-0000000000e1";

pub(crate) struct Lab {
    pub(crate) _dir: tempfile::TempDir,
    pub(crate) state: Arc<AppState>,
    pub(crate) account: String,
    pub(crate) transcript: PathBuf,
    pub(crate) cwd: PathBuf,
}

pub(crate) fn line(kind: &str, at: &str, content: &Value, cwd: &Path) -> String {
    json!({
        "type": kind,
        "sessionId": SESSION,
        "cwd": cwd,
        "entrypoint": "claude-desktop",
        "timestamp": at,
        "message": {"role": kind, "content": content},
    })
    .to_string()
}

/// The Code tab's two turns: "Add mul" (an edit, `cargo test` passing,
/// the reply), then "Now add div" (an edit, a question back).
pub(crate) fn turns(cwd: &Path) -> Vec<String> {
    let file = cwd.join("src/calc.rs");
    vec![
        line(
            "user",
            "2026-11-26T10:00:00Z",
            &json!("Add a mul function to calc"),
            cwd,
        ),
        line(
            "assistant",
            "2026-11-26T10:00:05Z",
            &json!([
                {"type": "tool_use", "id": "e1", "name": "Edit", "input": {"file_path": file, "old_string": "fn add", "new_string": "fn mul\nfn add"}},
            ]),
            cwd,
        ),
        line(
            "user",
            "2026-11-26T10:00:06Z",
            &json!([{"type": "tool_result", "tool_use_id": "e1", "content": "ok"}]),
            cwd,
        ),
        line(
            "assistant",
            "2026-11-26T10:00:08Z",
            &json!([
                {"type": "tool_use", "id": "b1", "name": "Bash", "input": {"command": "cargo test"}},
            ]),
            cwd,
        ),
        line(
            "user",
            "2026-11-26T10:00:20Z",
            &json!([{"type": "tool_result", "tool_use_id": "b1", "content": "test result: ok. 4 passed", "is_error": false}]),
            cwd,
        ),
        line(
            "assistant",
            "2026-11-26T10:00:25Z",
            &json!([{"type": "text", "text": "Added mul to calc.rs. The 4 tests pass."}]),
            cwd,
        ),
        line("user", "2026-11-26T10:30:00Z", &json!("Now add div"), cwd),
        line(
            "assistant",
            "2026-11-26T10:30:04Z",
            &json!([
                {"type": "tool_use", "id": "e2", "name": "Edit", "input": {"file_path": file, "old_string": "fn mul", "new_string": "fn div\nfn mul"}},
            ]),
            cwd,
        ),
        line(
            "user",
            "2026-11-26T10:30:05Z",
            &json!([{"type": "tool_result", "tool_use_id": "e2", "content": "ok"}]),
            cwd,
        ),
        line(
            "assistant",
            "2026-11-26T10:30:09Z",
            &json!([{"type": "text", "text": "Added div. Should dividing by zero return an error or panic?"}]),
            cwd,
        ),
    ]
}

pub(crate) fn write_lines(path: &Path, lines: &[String]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, lines.join("\n") + "\n").unwrap();
}

/// A Claude Code setup brought in where it is, holding the Code tab's
/// transcript; the Claude app's own record beside it in a lab instance
/// folder (the app's link to the transcript: `cliSessionId`); indexed by
/// the real adapter.
pub(crate) fn lab(lines: impl FnOnce(&Path) -> Vec<String>) -> Lab {
    let (dir, root, cwd) = crate::test_support::lab_folder();
    let config = root.join("setup");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::write(config.join("settings.json"), "{}").unwrap();
    let transcript = config
        .join("projects")
        .join(cwd.to_string_lossy().replace(['/', '.'], "-"))
        .join(format!("{SESSION}.jsonl"));
    write_lines(&transcript, &lines(&cwd));
    let record = root.join("Library/Application Support/ClaudeProfiles/b-work/claude-code-sessions/acct/org/local_e1.json");
    std::fs::create_dir_all(record.parent().unwrap()).unwrap();
    std::fs::write(
        &record,
        json!({"sessionId": "local_e1", "cliSessionId": SESSION, "cwd": cwd, "title": "Calculator", "isArchived": false}).to_string(),
    )
    .unwrap();
    let state = crate::test_support::state_with(
        root.join("data"),
        vec![
            Arc::new(juggler_adapters::ClaudeCodeAdapter::with_bin("/bin/true")),
            Arc::new(juggler_adapters::FakeHarnessAdapter::new("/nowhere")),
        ],
    );
    let account = crate::test_support::claude_in_place(&state, &config, "Lab")
        .id
        .to_string();
    crate::features::conversations::refresh_impl(&state).unwrap();
    Lab {
        _dir: dir,
        state,
        account,
        transcript,
        cwd,
    }
}

pub(crate) fn page(
    state: &Arc<AppState>,
    cursor: Option<String>,
    limit: u32,
) -> Page<FeedItemInfo> {
    let request = PageRequest {
        cursor,
        limit: Some(limit),
    };
    super::super::commands::feed_page_impl(state, &request, &FeedFiltersInfo::default()).unwrap()
}

pub(crate) fn mine(items: &[FeedItemInfo]) -> Vec<&FeedItemInfo> {
    items
        .iter()
        .filter(|item| item.target.conversation_id.as_deref() == Some(SESSION))
        .collect()
}

fn at(text: &str) -> i64 {
    juggler_core::time::timestamp_ms(text).unwrap()
}

#[test]
fn a_claude_app_conversation_is_its_turns_each_with_what_the_turn_was() {
    let lab = lab(turns);
    let feed = page(&lab.state, None, 30);
    let posts = mine(&feed.items);
    assert_eq!(posts.len(), 2, "one post per turn that ended: {posts:#?}");
    let (div, mul) = (posts[0], posts[1]);
    for post in [div, mul] {
        assert_eq!(post.kind, "finished", "a turn's end, as a session's");
        assert!(post.author.desktop, "the Claude app's");
        assert!(post.author.turn_ends, "its adapter declares them");
        assert_eq!(post.author.provider.as_deref(), Some("claude-code"));
        assert_eq!(
            post.coalesce.as_deref(),
            Some(format!("c:{}:{SESSION}", lab.account).as_str()),
            "one conversation, one card",
        );
    }
    assert_ne!(div.id, mul.id);
    assert_eq!(
        div.at_ms,
        at("2026-11-26T10:30:09Z"),
        "the transcript's own time"
    );
    assert_eq!(mul.at_ms, at("2026-11-26T10:00:25Z"));

    let turn = mul.facts.turn.as_ref().expect("the first turn's facts");
    assert_eq!(turn.request.as_deref(), Some("Add a mul function to calc"));
    assert!(
        turn.excerpt
            .as_deref()
            .is_some_and(|words| words.starts_with("Added mul")),
        "the reply's lead: {:?}",
        turn.excerpt
    );
    let tools: Vec<(&str, u32)> = turn
        .tools
        .iter()
        .map(|t| (t.tool.as_str(), t.calls))
        .collect();
    assert_eq!(tools.len(), 2, "{tools:?}");
    assert_eq!((turn.commands, turn.commands_failed), (1, 0));
    assert_eq!((turn.tests.as_deref(), turn.test_runs), (Some("passed"), 1));
    assert_eq!(turn.question, None);
    // Part B's facts: the reply's own first sentence, the tests' count in
    // its words, nothing undone or failed.
    assert_eq!(turn.said.as_deref(), Some("Added mul to calc.rs."));
    assert_eq!(turn.tests_count, Some(4));
    assert_eq!(
        (
            turn.not_done.as_deref(),
            turn.undone,
            turn.failed_command.as_deref()
        ),
        (None, false, None)
    );
    assert!(mul.author.app.is_some(), "the App its badge is keyed by");
    let changes = mul.facts.changes.as_ref().expect("its diff stat");
    assert_eq!(
        (changes.files, changes.added, changes.removed),
        (1, Some(1), Some(0))
    );

    let turn = div.facts.turn.as_ref().expect("the second turn's facts");
    assert_eq!(turn.request.as_deref(), Some("Now add div"));
    assert_eq!(
        turn.question.as_deref(),
        Some("Should dividing by zero return an error or panic?")
    );
    assert_eq!(turn.excerpt, turn.question, "a question leads");
    assert_eq!(turn.tests, None, "no test ran, none said");
    assert_ne!(
        div.facts.changes.as_ref().map(|c| c.turn.clone()),
        Some(changes.turn.clone()),
        "each its own turn's stat"
    );
}

#[test]
fn a_turn_still_at_work_is_not_told_and_one_that_grows_is_read_from_its_request_on() {
    let lab = lab(|cwd| {
        let mut lines = turns(cwd);
        // The second turn still at work: its edit, no answer yet.
        lines.truncate(8);
        lines
    });
    let posts: Vec<String> = mine(&page(&lab.state, None, 30).items)
        .iter()
        .map(|p| {
            p.facts
                .turn
                .as_ref()
                .and_then(|t| t.request.clone())
                .unwrap_or_default()
        })
        .collect();
    assert_eq!(
        posts,
        ["Add a mul function to calc"],
        "a turn ends on its words"
    );
    append(&lab.transcript, &turns(&lab.cwd)[8..]);
    crate::features::conversations::refresh_impl(&lab.state).unwrap();
    let feed = page(&lab.state, None, 30);
    let posts = mine(&feed.items);
    assert_eq!(posts.len(), 2, "{posts:#?}");
    assert_eq!(
        posts[0]
            .facts
            .turn
            .as_ref()
            .and_then(|t| t.request.as_deref()),
        Some("Now add div")
    );
    // The same as a whole read gives.
    let whole = super::whole(&lab.transcript).unwrap();
    let kept = super::kept(&lab.transcript).unwrap();
    assert_eq!(kept.as_slice(), whole.as_slice());
}

#[test]
fn every_turn_comes_once_however_the_feed_is_paged() {
    let lab = lab(turns);
    let mut seen = Vec::new();
    let mut cursor = None;
    for _ in 0..10 {
        let feed = page(&lab.state, cursor, 1);
        seen.extend(mine(&feed.items).iter().map(|p| p.id.clone()));
        cursor = feed.next_cursor;
        if cursor.is_none() {
            break;
        }
    }
    let whole: Vec<String> = mine(&page(&lab.state, None, 30).items)
        .iter()
        .map(|p| p.id.clone())
        .collect();
    assert_eq!(seen, whole, "a page at a time, nothing repeated or skipped");
}

#[test]
fn a_transcript_gone_falls_back_to_saying_only_when_it_was_active() {
    let lab = lab(turns);
    std::fs::remove_file(&lab.transcript).unwrap();
    let feed = page(&lab.state, None, 30);
    let posts = mine(&feed.items);
    assert_eq!(posts.len(), 1, "{posts:#?}");
    assert_eq!(posts[0].kind, "worked");
    assert_eq!(
        posts[0].at_ms,
        at("2026-11-26T10:30:09Z"),
        "its last activity"
    );
    assert_eq!(posts[0].facts.turn, None);
    assert_eq!(posts[0].facts.changes, None);
    assert_eq!(
        posts[0].facts.duration_ms,
        Some(at("2026-11-26T10:30:09Z") - at("2026-11-26T10:00:00Z")),
        "how long it was busy, from the index's first and last times"
    );
}

#[test]
fn with_last_messages_off_no_transcript_is_read_for_its_words() {
    let _alone = super::FORGETTING
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let lab = lab(turns);
    // Read once while on: kept; turning it off forgets what was kept.
    assert_eq!(mine(&page(&lab.state, None, 30).items).len(), 2);
    lab.state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set(
            crate::features::conversations::last_messages::SETTING_KEY,
            "0",
        )
        .unwrap();
    let feed = page(&lab.state, None, 30);
    let posts = mine(&feed.items);
    assert_eq!(posts.len(), 1, "{posts:#?}");
    assert_eq!(posts[0].kind, "worked", "the fallback: no turn is read");
    assert_eq!(posts[0].facts.turn, None, "no request, words or calls");
    assert!(super::kept(&lab.transcript).is_none(), "nothing kept");
}

#[test]
fn an_adapter_that_does_not_declare_desktop_turn_ends_claims_none() {
    let lab = lab(turns);
    // The test stand-in reads its tool's work, but declares no desktop
    // app's turn ends: a conversation its desktop app started is told
    // only as active.
    lab.state
        .conversations
        .put_for_test(crate::features::conversations::Conversation {
            summary: juggler_adapter::conversation::ConversationSummary {
                id: "fake-desktop".into(),
                title: Some("Stand-in".into()),
                started_ms: Some(at("2026-11-26T11:00:00Z")),
                last_ms: Some(at("2026-11-26T11:05:00Z")),
                started_in: Some("stand-in-app".into()),
                ..Default::default()
            },
            account_id: lab.account.clone(),
            tool: juggler_adapters::FAKE_HARNESS_ID.into(),
            path: lab.transcript.clone(),
            folder: Some(lab.cwd.clone()),
        });
    let feed = page(&lab.state, None, 30);
    let post = feed
        .items
        .iter()
        .find(|item| item.target.conversation_id.as_deref() == Some("fake-desktop"))
        .expect("listed");
    assert_eq!(post.kind, "worked");
    assert!(!post.author.turn_ends, "no claim");
    assert_eq!(post.facts.turn, None);
}

/// AJ-E3705's speed budget, measured: a transcript of `megabytes` of
/// earlier turns (each a request, a tool call and its 8 KB output, a
/// reply), written a turn at a time, before the fixture's two. Returns
/// the first read's, the kept read's and a grown file's read's times, and
/// the file's size.
fn measure(
    megabytes: u64,
) -> (
    std::time::Duration,
    std::time::Duration,
    std::time::Duration,
    u64,
) {
    use std::io::Write as _;
    let dir = tempfile::tempdir().unwrap();
    let cwd = dir.path().join("Dev/shop");
    let path = dir.path().join(format!("{SESSION}.jsonl"));
    let filler = "x".repeat(8 * 1024);
    {
        let mut file = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
        let mut n = 0_u64;
        let mut written = 0_u64;
        while written < megabytes * 1024 * 1024 {
            let stamp = format!("2026-11-25T{:02}:{:02}:00Z", (n / 60) % 24, n % 60);
            for one in [
                line("user", &stamp, &json!(format!("Earlier ask {n}")), &cwd),
                line(
                    "assistant",
                    &stamp,
                    &json!([{"type": "tool_use", "id": format!("r{n}"), "name": "Read", "input": {"file_path": "/w/x"}}]),
                    &cwd,
                ),
                line(
                    "user",
                    &stamp,
                    &json!([{"type": "tool_result", "tool_use_id": format!("r{n}"), "content": filler}]),
                    &cwd,
                ),
                line(
                    "assistant",
                    &stamp,
                    &json!([{"type": "text", "text": format!("Read it, {n}.")}]),
                    &cwd,
                ),
            ] {
                written += one.len() as u64 + 1;
                writeln!(file, "{one}").unwrap();
            }
            n += 1;
        }
        for one in turns(&cwd) {
            writeln!(file, "{one}").unwrap();
        }
    }
    let size = std::fs::metadata(&path).unwrap().len();
    let budget = super::Budget::of(std::time::Duration::from_secs(60));
    let first = std::time::Instant::now();
    let ends = super::ends_of(&path, &budget).unwrap();
    let first = first.elapsed();
    assert_eq!(ends.len(), super::ENDS_MAX, "the newest turns only");
    let again = std::time::Instant::now();
    super::ends_of(&path, &budget).unwrap();
    let again = again.elapsed();
    append(&path, &turns(&cwd)[..6]);
    let grown = std::time::Instant::now();
    let after = super::ends_of(&path, &budget).unwrap();
    let grown = grown.elapsed();
    assert_eq!(
        after.last().unwrap().facts.request.as_deref(),
        Some("Add a mul function to calc")
    );
    (first, again, grown, size)
}

#[test]
fn a_big_history_is_read_from_its_end_kept_and_read_again_only_where_it_grew() {
    let (first, again, grown, size) = measure(48);
    eprintln!(
        "AJ-E3705 speed, {} MB: first {first:?}, kept {again:?}, grown {grown:?}",
        size / (1024 * 1024)
    );
    // Generous for a debug build on a shared Mac; the release numbers
    // are in the evidence.
    assert!(first < std::time::Duration::from_secs(2), "{first:?}");
    assert!(again < std::time::Duration::from_millis(20), "{again:?}");
    assert!(grown < std::time::Duration::from_secs(1), "{grown:?}");
}

/// The evidence's run: a 1 GB history (`cargo test --release -- --ignored`).
#[test]
#[ignore = "writes a 1 GB fixture: run by hand for the evidence"]
fn a_one_gigabyte_history_measured() {
    let (first, again, grown, size) = measure(1024);
    eprintln!(
        "AJ-E3705 speed, {} MB: first {first:?}, kept {again:?}, grown {grown:?}",
        size / (1024 * 1024)
    );
}

/// An AI Juggler session's turn post gets the same facts from its linked
/// transcript (the CLI path through the same reading), its turn by the
/// post's time; a tool whose turn ends aren't seen gets none.
#[test]
fn a_sessions_turn_post_gets_the_same_facts_from_its_transcript() {
    use juggler_core::model::{SessionStatus, TranscriptRef};
    let lab = lab(turns);
    {
        let storage = lab.state.storage.lock().unwrap();
        storage
            .raw_conn()
            .execute_batch(
                "INSERT INTO accounts (id, provider_id, label, state_dir, created_at) VALUES ('acc-s', 'fake', 'Lab', '/x', 0);
                 INSERT INTO launch_recipes (id, account_id, settings_json, created_at) VALUES ('prof-s', 'acc-s', '{}', 0);",
            )
            .unwrap();
        let mut record =
            crate::test_support::instance("s1", "prof-s", SessionStatus::Finished, lab.cwd.clone());
        record.transcript_ref = Some(TranscriptRef {
            path: lab.transcript.clone(),
            native_id: None,
        });
        storage.sessions().insert(&record).unwrap();
    }
    let post = |provider: &str, at_ms: i64| FeedItemInfo {
        id: "n:1".to_owned(),
        at_ms,
        kind: "finished".to_owned(),
        category: "finished".to_owned(),
        level: 1,
        mine: false,
        coalesce: Some("s:s1".to_owned()),
        rollup: None,
        rollup_window_ms: 0,
        scope: None,
        author: crate::features::feed::dto::FeedAuthorInfo {
            kind: "app".to_owned(),
            provider: Some(provider.to_owned()),
            ..Default::default()
        },
        subject: "calc".to_owned(),
        facts: crate::features::feed::dto::FeedFactsInfo::default(),
        target: crate::features::notifications::centre::NoticeTarget {
            session_id: Some("s1".to_owned()),
            ..Default::default()
        },
        digest: None,
        report: None,
    };
    // The first turn's end, told live a moment after its last line.
    let mut items = vec![
        post(
            juggler_adapters::FAKE_HARNESS_ID,
            at("2026-11-26T10:00:26Z"),
        ),
        post("grok-build", at("2026-11-26T10:00:26Z")),
    ];
    super::mark(&lab.state, &mut items);
    super::attach(&lab.state, &mut items, &super::Budget::page());
    assert!(items[0].author.turn_ends);
    let turn = items[0].facts.turn.as_ref().expect("its turn's facts");
    assert_eq!(turn.request.as_deref(), Some("Add a mul function to calc"));
    assert_eq!(turn.tests.as_deref(), Some("passed"));
    assert!(!items[1].author.turn_ends, "no adapter declares it");
    assert_eq!(items[1].facts.turn, None);
}

/// Part B's facts of a turn that broke: its last command failed, and its
/// own words say what isn't done (its first sentence counts).
#[test]
fn a_turn_that_broke_says_its_failed_command_and_what_isnt_done() {
    let dir = tempfile::tempdir().unwrap();
    let cwd = dir.path().join("Dev/shop");
    let path = dir.path().join(format!("{SESSION}.jsonl"));
    write_lines(
        &path,
        &[
            line(
                "user",
                "2026-11-26T11:00:00Z",
                &json!("Run the database migration"),
                &cwd,
            ),
            line(
                "assistant",
                "2026-11-26T11:00:03Z",
                &json!([
                    {"type": "tool_use", "id": "m1", "name": "Bash", "input": {"command": "npm run migrate"}},
                ]),
                &cwd,
            ),
            line(
                "user",
                "2026-11-26T11:00:09Z",
                &json!([{"type": "tool_result", "tool_use_id": "m1", "content": "relation \"orders\" already exists", "is_error": true}]),
                &cwd,
            ),
            line(
                "assistant",
                "2026-11-26T11:00:12Z",
                &json!([{"type": "text", "text": "I couldn't run the migration: the orders table already exists. Should I drop it first?"}]),
                &cwd,
            ),
        ],
    );
    let ends = super::whole(&path).unwrap();
    let turn = &ends.last().unwrap().facts;
    assert_eq!(turn.failed_command.as_deref(), Some("npm run migrate"));
    assert_eq!(
        turn.not_done.as_deref(),
        Some("I couldn't run the migration: the orders table already exists.")
    );
    assert_eq!(turn.question.as_deref(), Some("Should I drop it first?"));
    assert_eq!(turn.commands_failed, 1);
}

/// The SU1 lab's check by hand (`docs/qa/scenarios/SU1-…`): a copy of a
/// lab's Dev data folder (`AIJ_LAB_DATA`, never a real one), its Claude
/// app sessions seeded by `scripts/qa/lab_turns.py seed-app`, read by the
/// real index and feed: every conversation a turn post with its facts.
#[test]
#[ignore = "reads a lab's data folder copy: run by hand (AIJ_LAB_DATA)"]
fn the_su1_labs_sessions_are_turn_posts() {
    let data = PathBuf::from(std::env::var("AIJ_LAB_DATA").expect("AIJ_LAB_DATA"));
    assert!(
        data.to_string_lossy().contains("aij-lab"),
        "a lab's copy only"
    );
    let state = crate::test_support::state_with(
        data,
        vec![Arc::new(juggler_adapters::ClaudeCodeAdapter::with_bin(
            "/bin/true",
        ))],
    );
    crate::features::conversations::refresh_impl(&state).unwrap();
    let feed = page(&state, None, 30);
    for item in &feed.items {
        let turn = item.facts.turn.as_ref();
        eprintln!(
            "{} · {} · {} · said={:?} tests={:?} files={:?}",
            item.kind,
            item.subject,
            item.author.folder_label.as_deref().unwrap_or("-"),
            turn.and_then(|t| t.said.as_deref()),
            turn.and_then(|t| t.tests.as_deref()),
            item.facts.changes.as_ref().map(|c| c.files)
        );
    }
    let turns = feed
        .items
        .iter()
        .filter(|item| item.facts.turn.is_some())
        .count();
    assert!(turns >= 8, "{turns} turn posts");
    assert!(feed.items.iter().all(|item| item.kind != "worked"));
}

/// AJ-E805 R3 (idle CPU, 0.5.3): while its session works, a transcript
/// whose newest turn is the open one read isn't read again at each page
/// (it grows with every step: read from the turn's request on, it cost
/// the feed 200 to 650 ms a page); once the session stops, it is.
#[test]
fn a_working_sessions_open_turn_isnt_read_again_at_each_page() {
    let Written {
        _dir,
        cwd,
        path,
        budget,
        ..
    } = written(turns, 8);
    let first = super::ends_while(&path, &budget, true).unwrap();
    assert!(first.last().unwrap().last, "its newest turn is open");
    append(&path, &turns(&cwd)[8..]);
    // At work: what was read stands, nothing is read.
    let again = super::ends_while(&path, &budget, true).unwrap();
    assert!(Arc::ptr_eq(&first, &again));
    // Stopped: read, and the turn that came is there.
    let after = super::ends_while(&path, &budget, false).unwrap();
    assert!(!Arc::ptr_eq(&first, &after));
    assert_eq!(
        after.last().unwrap().facts.request.as_deref(),
        Some("Now add div")
    );
    assert_eq!(after.as_slice(), super::whole(&path).unwrap().as_slice());
}

/// A working session's transcript, a step at a time: `turns` turns, each
/// a request, a thought and a command (its result, failed every third),
/// an edit and its result, a reply (a question every fourth), and a tool's
/// own line now and then (it ends the turn before it).
fn work(cwd: &Path, turns: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let file = cwd.join("src/calc.rs");
    for n in 0..turns {
        let at = |second: usize| format!("2026-11-26T11:{:02}:{:02}Z", n % 60, second);
        lines.push(line(
            "user",
            &at(0),
            &json!(format!("Step {n}: add op{n}")),
            cwd,
        ));
        lines.push(line(
            "assistant",
            &at(2),
            &json!([
                {"type": "thinking", "thinking": format!("op{n} goes after the others")},
                {"type": "tool_use", "id": format!("b{n}"), "name": "Bash", "input": {"command": format!("cargo test op{n}")}},
            ]),
            cwd,
        ));
        lines.push(line(
            "user",
            &at(4),
            &json!([{"type": "tool_result", "tool_use_id": format!("b{n}"), "content": "x".repeat(2_000), "is_error": n % 3 == 0}]),
            cwd,
        ));
        lines.push(line(
            "assistant",
            &at(6),
            &json!([
                {"type": "tool_use", "id": format!("e{n}"), "name": "Edit", "input": {"file_path": file, "old_string": "fn add", "new_string": format!("fn op{n}\nfn add")}},
            ]),
            cwd,
        ));
        lines.push(line(
            "user",
            &at(8),
            &json!([{"type": "tool_result", "tool_use_id": format!("e{n}"), "content": "ok"}]),
            cwd,
        ));
        let reply = if n % 4 == 3 {
            format!("Added op{n}. Should it round?")
        } else {
            format!("Added op{n}; the tests pass.")
        };
        lines.push(line(
            "assistant",
            &at(10),
            &json!([{"type": "text", "text": reply}]),
            cwd,
        ));
        if n % 5 == 4 {
            lines.push(line(
                "user",
                &at(12),
                &json!("<command-name>/clear</command-name>"),
                cwd,
            ));
        }
    }
    lines
}

/// A transcript in a temporary folder (`t.jsonl`), for a project `calc`
/// beside it, with a minute's reading budget.
struct Written {
    _dir: tempfile::TempDir,
    cwd: PathBuf,
    path: PathBuf,
    /// Every line `lines` gave, the written ones first.
    lines: Vec<String>,
    budget: super::Budget,
}

/// A [`Written`] holding the first `first` of the lines `lines` gives for
/// its project.
fn written(lines: impl FnOnce(&Path) -> Vec<String>, first: usize) -> Written {
    let dir = tempfile::tempdir().unwrap();
    let cwd = dir.path().join("calc");
    let path = dir.path().join("t.jsonl");
    let lines = lines(&cwd);
    std::fs::write(&path, lines[..first].join("\n") + "\n").unwrap();
    Written {
        _dir: dir,
        cwd,
        path,
        lines,
        budget: super::Budget::of(std::time::Duration::from_secs(60)),
    }
}

fn append_bytes(path: &Path, bytes: &[u8]) {
    use std::io::Write as _;
    std::fs::OpenOptions::new()
        .append(true)
        .open(path)
        .unwrap()
        .write_all(bytes)
        .unwrap();
}

/// AJ-E805 R3: a transcript that grows a step at a time (some lines in two
/// writes, the page reading between them) is read on, never again from its
/// newest request: each read parses only the bytes appended since, and its
/// turn ends equal a whole read's at every step.
#[test]
fn a_growing_transcript_read_on_parses_only_what_was_appended_and_equals_a_whole_read() {
    let _counted = super::FORGETTING
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let Written {
        _dir,
        path,
        lines,
        budget,
        ..
    } = written(|cwd| work(cwd, 14), 2);
    let first = super::ends_of(&path, &budget).unwrap();
    assert_eq!(first.as_slice(), super::whole(&path).unwrap().as_slice());
    let mut steps = 0;
    for (n, one) in lines[2..].iter().enumerate() {
        let one = format!("{one}\n");
        let pieces: Vec<&[u8]> = if n % 3 == 1 {
            let (a, b) = one.as_bytes().split_at(one.len() / 2);
            vec![a, b]
        } else {
            vec![one.as_bytes()]
        };
        for piece in pieces {
            append_bytes(&path, piece);
            let before = crate::features::conversations::last_messages::parsed();
            let ends = super::ends_of(&path, &budget).unwrap();
            let parsed = crate::features::conversations::last_messages::parsed() - before;
            assert_eq!(
                parsed,
                piece.len() as u64,
                "step {n}: only the appended bytes"
            );
            assert_eq!(
                ends.as_slice(),
                super::whole(&path).unwrap().as_slice(),
                "step {n}: as a whole read"
            );
            steps += 1;
        }
    }
    assert!(steps > 90, "{steps}");
    let ends = super::ends_of(&path, &budget).unwrap();
    assert_eq!(ends.len(), 14, "every turn told");
    assert_eq!(
        ends.last().unwrap().facts.request.as_deref(),
        Some("Step 13: add op13")
    );
    // Unchanged: nothing parsed.
    let before = crate::features::conversations::last_messages::parsed();
    super::ends_of(&path, &budget).unwrap();
    assert_eq!(
        crate::features::conversations::last_messages::parsed(),
        before
    );
}

/// AJ-E805 R3: a transcript written over (its first bytes changed, longer
/// than it was), replaced by another file or cut shorter is read again
/// from its end, never read on from where the last read stopped.
#[test]
fn a_transcript_written_over_replaced_or_shorter_is_read_again_whole() {
    let _counted = super::FORGETTING
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let Written {
        _dir: dir,
        cwd,
        path,
        lines,
        budget,
    } = written(|cwd| work(cwd, 6), 20);
    super::ends_of(&path, &budget).unwrap();
    let len = std::fs::metadata(&path).unwrap().len();
    // Written over in place, longer: the other turns from the start.
    {
        use std::io::{Seek as _, Write as _};
        let mut file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
        let other = work(&cwd.join("other"), 6);
        let text = other.join("\n") + "\n";
        assert!(text.len() as u64 > len);
        file.seek(std::io::SeekFrom::Start(0)).unwrap();
        file.write_all(text.as_bytes()).unwrap();
    }
    let before = crate::features::conversations::last_messages::parsed();
    let ends = super::ends_of(&path, &budget).unwrap();
    assert!(
        crate::features::conversations::last_messages::parsed() - before
            >= std::fs::metadata(&path).unwrap().len(),
        "read again whole"
    );
    assert_eq!(ends.as_slice(), super::whole(&path).unwrap().as_slice());
    // Replaced by another file, longer.
    let next = dir.path().join("next.jsonl");
    std::fs::write(&next, work(&cwd, 7).join("\n") + "\n").unwrap();
    std::fs::rename(&next, &path).unwrap();
    let ends = super::ends_of(&path, &budget).unwrap();
    assert_eq!(ends.as_slice(), super::whole(&path).unwrap().as_slice());
    assert_eq!(ends.len(), 7);
    // Cut shorter.
    std::fs::write(&path, lines[..8].join("\n") + "\n").unwrap();
    let ends = super::ends_of(&path, &budget).unwrap();
    assert_eq!(ends.as_slice(), super::whole(&path).unwrap().as_slice());
    // The first turn, and the second's request and first call.
    assert_eq!(ends.len(), 2);
}

/// AJ-E805 R3, the page's own count: after its first page, pages over a
/// transcript that only grows parse only the bytes appended, a page over
/// an unchanged one parses nothing, and no finished turn's diff stat is
/// read again (only a turn newly told is).
#[test]
fn pages_over_append_only_growth_parse_only_what_was_appended() {
    let _counted = super::FORGETTING
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    use crate::features::conversations::last_messages::parsed;
    use crate::features::feed::changes::reads;
    let lab = lab(|cwd| work(cwd, 3));
    let rest = work(&lab.cwd, 6);
    let told = |feed: &Page<FeedItemInfo>| mine(&feed.items).len();
    assert_eq!(told(&page(&lab.state, None, 30)), 3);
    // Unchanged: nothing read.
    let (bytes, stats) = (parsed(), reads());
    assert_eq!(told(&page(&lab.state, None, 30)), 3);
    assert_eq!((parsed() - bytes, reads() - stats), (0, 0));
    let mut posts = 3;
    for (n, one) in rest[work(&lab.cwd, 3).len()..].iter().enumerate() {
        let one = format!("{one}\n");
        append_bytes(&lab.transcript, one.as_bytes());
        let (bytes, stats) = (parsed(), reads());
        let feed = page(&lab.state, None, 30);
        let now = told(&feed);
        assert_eq!(
            parsed() - bytes,
            one.len() as u64,
            "line {n}: the page parsed only what was appended"
        );
        assert_eq!(
            reads() - stats,
            (now - posts) as u64,
            "line {n}: only a newly told turn's diff stat is read"
        );
        posts = now;
    }
    assert_eq!(posts, 6);
}

/// AJ-E805 R3: the page ranks its candidates a few chunks at a time (never
/// every conversation copied and sorted): over many conversations, paged
/// one and three at a time, every post comes once, newest first, as one
/// page of them all gives.
#[test]
fn many_conversations_paged_a_few_at_a_time_come_once_each_in_order() {
    let lab = lab(turns);
    let folder = lab.transcript.parent().unwrap().to_path_buf();
    for n in 0..23 {
        let id = format!("0a1b2c3d-0000-4000-8000-{n:012}");
        let at = |minute: usize, second: usize| {
            format!(
                "2026-11-2{}T{:02}:{minute:02}:{second:02}Z",
                1 + n % 5,
                8 + n % 7
            )
        };
        let one = |kind: &str, when: String, content: Value| {
            json!({"type": kind, "sessionId": id, "cwd": lab.cwd, "timestamp": when, "message": {"role": kind, "content": content}}).to_string()
        };
        write_lines(
            &folder.join(format!("{id}.jsonl")),
            &[
                one("user", at(n, 0), json!(format!("Ask {n}"))),
                one(
                    "assistant",
                    at(n, 5),
                    json!([{"type": "text", "text": format!("Done {n}.")}]),
                ),
                one("user", at(n, 30), json!(format!("Again {n}"))),
                one(
                    "assistant",
                    at(n, 40),
                    json!([{"type": "text", "text": format!("Again done {n}.")}]),
                ),
            ],
        );
    }
    crate::features::conversations::refresh_impl(&lab.state).unwrap();
    let all = page(&lab.state, None, 200);
    assert!(all.next_cursor.is_none());
    assert!(all.items.len() >= 40, "{}", all.items.len());
    let whole: Vec<(i64, String)> = all.items.iter().map(|p| (p.at_ms, p.id.clone())).collect();
    let mut sorted = whole.clone();
    sorted.sort_by_key(|p| std::cmp::Reverse(p.0));
    assert_eq!(
        whole.iter().map(|p| p.0).collect::<Vec<_>>(),
        sorted.iter().map(|p| p.0).collect::<Vec<_>>(),
        "newest first"
    );
    for limit in [1, 3] {
        let mut seen = Vec::new();
        let mut cursor = None;
        for _ in 0..200 {
            let feed = page(&lab.state, cursor, limit);
            seen.extend(feed.items.iter().map(|p| (p.at_ms, p.id.clone())));
            cursor = feed.next_cursor;
            if cursor.is_none() {
                break;
            }
        }
        assert_eq!(
            seen, whole,
            "{limit} at a time: nothing repeated or skipped"
        );
    }
}

/// One `replica_write --work` turn's lines (AJ-E805 R3a's stand-in, sizes
/// as it writes them): a data-flow record, an attachment (20 KB every
/// fifth), the thinking and a reply every third, a command and its result,
/// the request's blob and record.
fn work_turn(cwd: &Path, turn: u64, at: &str) -> Vec<String> {
    let fill = |n: usize| "replica placeholder text ".repeat(n / 25 + 1)[..n].to_owned();
    let base = |kind: &str, part: &str| {
        json!({"parentUuid": null, "isSidechain": false, "userType": "external", "cwd": cwd,
            "sessionId": SESSION, "version": "2.1.330", "uuid": format!("{SESSION}-{turn}-{part}"),
            "timestamp": at, "type": kind, "entrypoint": "cli"})
    };
    let assistant = |content: Value| {
        json!({"id": format!("msg_{turn}"), "type": "message", "role": "assistant",
            "model": "claude-opus-4-6", "content": [content], "stop_reason": "tool_use"})
    };
    let mut out = vec![
        json!({"type": "data-flow-records", "sessionId": SESSION, "v": 1, "records": [{"kind": "tool", "at": at, "note": fill(60)}]}),
    ];
    let mut line = base("attachment", "attachment");
    line["attachment"] =
        json!({"type": "environment", "content": fill(if turn % 5 == 4 { 20_000 } else { 300 })});
    out.push(line);
    if turn.is_multiple_of(3) {
        let mut line = base("assistant", "thinking");
        line["message"] =
            assistant(json!({"type": "thinking", "thinking": fill(2_200), "signature": fill(200)}));
        out.push(line);
        let mut line = base("assistant", "text");
        line["message"] = assistant(json!({"type": "text", "text": fill(1_200)}));
        out.push(line);
    }
    let tool = format!("toolu_{turn}");
    let mut line = base("assistant", "tool");
    line["message"] = assistant(
        json!({"type": "tool_use", "id": tool, "name": "Bash", "input": {"command": "python3 -m unittest", "description": fill(1_800)}}),
    );
    out.push(line);
    let mut line = base("user", "result");
    line["message"] = json!({"role": "user", "content": [{"type": "tool_result", "tool_use_id": tool, "content": fill(5_000)}]});
    line["toolUseResult"] = json!({"stdout": fill(4_500), "stderr": "", "interrupted": false});
    out.push(line);
    out.push(json!({"type": "api-request", "sessionId": SESSION, "id": format!("req_{turn}"), "timestamp": at, "tail": fill(1_200)}));
    out.into_iter().map(|line| line.to_string()).collect()
}

/// AJ-E805 R3, measured by hand: a stand-in's transcript (one request, its
/// turn open and growing as `--work` writes it) at 1 to 8 MB, and what a
/// page spends on it after one more step: its turn ends read on, and the
/// diff stat its `worked` post asks for (`cargo test -- --ignored`).
#[test]
#[ignore = "a measurement: run by hand for the evidence"]
fn a_stand_ins_open_turn_measured() {
    let dir = tempfile::tempdir().unwrap();
    let cwd = dir.path().join("calc");
    let path = dir.path().join("t.jsonl");
    std::fs::write(
        &path,
        line(
            "user",
            "2026-11-26T10:00:00Z",
            &json!("Write the to-do app"),
            &cwd,
        ) + "\n",
    )
    .unwrap();
    let budget = super::Budget::of(std::time::Duration::from_secs(60));
    let mut turn = 0;
    for target in [1_u64, 2, 4, 6, 8] {
        while std::fs::metadata(&path).unwrap().len() < target * 1024 * 1024 {
            append(&path, &work_turn(&cwd, turn, "2026-11-26T10:00:05Z"));
            turn += 1;
        }
        super::ends_of(&path, &budget).unwrap();
        append(&path, &work_turn(&cwd, turn, "2026-11-26T10:00:05Z"));
        turn += 1;
        let started = std::time::Instant::now();
        super::ends_of(&path, &budget).unwrap();
        let ends = started.elapsed();
        let started = std::time::Instant::now();
        let _ =
            juggler_adapters::turn_changes::turn_changes(&path, Some(at("2026-11-26T10:00:06Z")));
        let changes = started.elapsed();
        let ask = crate::features::conversations::last_messages::Ask {
            from: Some(0),
            max: Some(60),
            ..Default::default()
        };
        let page = crate::features::conversations::last_messages::read(Some(&path), &ask);
        let started = std::time::Instant::now();
        let again = crate::features::conversations::last_messages::read(Some(&path), &ask);
        let read = started.elapsed();
        let turns = crate::features::review::turn::shown(&again).unwrap();
        let started = std::time::Instant::now();
        let told = super::ends_from(&path, turns);
        let facts = started.elapsed();
        let started = std::time::Instant::now();
        let bare = crate::features::review::turn::ends_in(turns);
        let bounds = started.elapsed();
        assert_eq!(told.len(), bare.len());
        drop(page);
        eprintln!(
            "AJ-E805 open turn {target} MB ({turn} steps): ends read on {ends:?}, diff stat {changes:?}; whole read with turn infos {read:?}, facts {facts:?}, bounds {bounds:?}"
        );
    }
}

/// AJ-E805 R3: a turn at work (the transcript's last, ending on its calls)
/// isn't read for what it was at each page (16 to 50 ms a working
/// session, growing with the turn); a post that asks for it gets the same
/// facts a whole reading gives, and they're kept.
#[test]
fn a_turn_at_work_is_read_for_its_facts_only_when_a_post_asks() {
    let Written {
        _dir, path, budget, ..
    } = written(turns, 8);
    let ends = super::ends_of(&path, &budget).unwrap();
    let open = ends.last().unwrap();
    assert!(open.last && !open.on_words && open.pending);
    assert_eq!(
        open.facts,
        crate::features::feed::dto::FeedTurnInfo::default()
    );
    assert!(!ends[0].pending, "a turn that ended is read");
    let facts = super::facts_at(&path, open).unwrap();
    assert_eq!(facts.request.as_deref(), Some("Now add div"));
    assert_eq!(
        facts.tools.first().map(|tool| tool.tool.as_str()),
        Some("Edit")
    );
    let kept = super::kept(&path).unwrap();
    assert!(!kept.last().unwrap().pending, "kept once read");
    assert_eq!(kept.last().unwrap().facts, facts);
}

/// 0.5.11 (the installed app's reports stuck for days on one session): a
/// transcript ending on one line longer than the largest read window (a
/// huge tool output). The turn ends are read from before it and the read
/// ends; before, the scan read the same 16 MB window forever.
#[test]
fn a_transcript_ending_on_a_line_past_the_largest_window_still_gives_its_turn_ends() {
    let Written { _dir, path, .. } = written(turns, 8);
    let expected = super::whole(&path).unwrap();
    let head = r#"{"type":"progress","data":{"text":""#;
    let tail = "\"}}\n";
    let mut line = String::with_capacity(17 * 1024 * 1024 + 64);
    line.push_str(head);
    line.push_str(&"p".repeat(17 * 1024 * 1024));
    line.push_str(tail);
    append_bytes(&path, line.as_bytes());
    let (tx, rx) = std::sync::mpsc::channel();
    let at = path.clone();
    std::thread::spawn(move || {
        let budget = super::Budget::of(std::time::Duration::from_secs(60));
        let _ = tx.send(super::ends_while(&at, &budget, false));
    });
    let ends = rx
        .recv_timeout(std::time::Duration::from_secs(60))
        .expect("the read ends")
        .expect("turn ends");
    assert_eq!(
        ends.iter()
            .map(|end| &end.facts.request)
            .collect::<Vec<_>>(),
        expected
            .iter()
            .map(|end| &end.facts.request)
            .collect::<Vec<_>>()
    );
    assert!(!ends.is_empty());
}
