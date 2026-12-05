//! 0.5.5 J26 (found while J24 was proved, read-only on the real setup): a
//! lab folder held limit hits whose transcript lines sat only in the
//! default folder, at the same instants, filed under the lab folder's own
//! Account, so its runway card could show another Account's hits.
//!
//! The cause, from the data: the conversation went from the default folder
//! to the lab folder with no move record any AI Juggler keeps, ran there,
//! and was moved back by a move the installed AI Juggler recorded in its
//! own folder (from before the shared move area), which this one didn't
//! read. Each folder it sat in read every line of it and filed every hit
//! in it under itself. Now a hit is filed once, under the folder whose
//! transcript wrote it, never under a copy's; a stay no record explains is
//! no one's; and the hits stored twice before are counted once at start.
//! Every test runs on a throwaway data folder.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    reason = "a test (QUALITY.md §2): its fixtures unwrap and panic on a broken setup"
)]
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use juggler_adapter::AdapterRegistry;
use juggler_adapter::moving::{MovePlan, MoveRequest, MoveSide, MoveStep, NotesChoice};
use juggler_adapters::{CLAUDE_CODE_ID, ClaudeCodeAdapter};
use juggler_app::features::quota::copied_hits::{self, Outcome};
use juggler_app::state::AppState;
use juggler_app::usage_pipeline;
use juggler_core::quota::UsageSource;
use juggler_handover::moving::{FORMAT, Manifest, Phase, VERSION};

const MIN: i64 = 60_000;
const HOUR: i64 = 60 * MIN;

fn now() -> i64 {
    juggler_core::model::Timestamp::now().millis()
}

/// RFC 3339 for `ms` (UTC), as a transcript line carries it.
fn iso(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(mo <= 2);
    format!(
        "{y:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}.{:03}Z",
        ms.rem_euclid(1000)
    )
}

/// The app on the data folder `data`, as it starts.
fn start(data: &Path) -> Arc<AppState> {
    let mut registry = AdapterRegistry::new();
    registry.register(Arc::new(
        ClaudeCodeAdapter::with_bin("/bin/true").with_overlays_root(data.join("overlays")),
    ));
    Arc::new(AppState::init_with_registry(data.to_path_buf(), registry).unwrap())
}

/// A Claude folder used where it is, signed in as `subject`.
fn folder(state: &Arc<AppState>, root: &Path, name: &str, subject: &str) -> (String, PathBuf) {
    let dir = root.join("ClaudeCodeProfiles").join(name);
    std::fs::create_dir_all(dir.join("projects/-w-p")).unwrap();
    std::fs::write(
        dir.join(".claude.json"),
        format!(
            r#"{{"oauthAccount":{{"accountUuid":"{subject}","organizationUuid":"org-{subject}"}}}}"#
        ),
    )
    .unwrap();
    let id = juggler_app::features::account::import::account_import_mode_impl(
        state,
        CLAUDE_CODE_ID,
        dir.to_str().unwrap(),
        name,
        juggler_app::features::account::import::ImportRequest {
            in_place: true,
            ..juggler_app::features::account::import::ImportRequest::default()
        },
    )
    .unwrap()
    .account
    .id
    .to_string();
    (id, dir)
}

/// A move's record, as the journal keeps it: conversation `s-1`'s history
/// renamed from `from`'s folder to `to`'s at `at_ms`, with the
/// conversation's previous move `previous`.
fn journal(
    state: &Arc<AppState>,
    id: &str,
    sides: [(&str, &Path); 2],
    at_ms: i64,
    previous: Option<&str>,
) {
    let side = |dir: &Path| MoveSide {
        tool_dir: dir.to_path_buf(),
        host_dir: None,
        version: None,
    };
    let manifest = Manifest {
        format: FORMAT.into(),
        version: VERSION,
        id: id.into(),
        tool: CLAUDE_CODE_ID.into(),
        created_ms: at_ms,
        request: MoveRequest {
            conversation: "s-1".into(),
            source: side(sides[0].1),
            target: side(sides[1].1),
            notes: NotesChoice::KeepTarget,
        },
        plan: MovePlan {
            conversation: "s-1".into(),
            resume: "s-1".into(),
            steps: vec![MoveStep::Rename {
                from: transcript(sides[0].1),
                to: transcript(sides[1].1),
                history: true,
            }],
            ..MovePlan::default()
        },
        phase: Phase::Committed,
        entries: Vec::new(),
        previous: previous.map(str::to_owned),
        problem: None,
        places: Vec::new(),
        accounts: vec![sides[0].0.to_owned(), sides[1].0.to_owned()],
        preserved: None,
    };
    let dir = state
        .data_dir
        .join(juggler_handover::moving::FOLDER)
        .join(id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("manifest.json"),
        serde_json::to_vec(&manifest).unwrap(),
    )
    .unwrap();
}

/// Conversation `s-1`'s transcript in folder `dir`.
fn transcript(dir: &Path) -> PathBuf {
    dir.join("projects/-w-p/s-1.jsonl")
}

/// A five-hour limit hit, as Claude Code writes it into the transcript.
fn hit(at_ms: i64, resets_ms: i64) -> String {
    format!(
        r#"{{"type":"assistant","sessionId":"s-1","timestamp":"{}","message":{{"content":[{{"type":"text","text":"PLANTED"}}]}},"error":"rate_limit","isApiErrorMessage":true,"quotaLimits":{{"status":"rejected","rateLimitType":"five_hour","resetsAt":{}}}}}"#,
        iso(at_ms),
        resets_ms / 1000
    ) + "\n"
}

fn append(path: &Path, line: &str) {
    let mut text = std::fs::read_to_string(path).unwrap_or_default();
    text.push_str(line);
    std::fs::write(path, text).unwrap();
}

/// The folder's five-hour window on its Account's card: its state and reset.
fn five_hour(state: &Arc<AppState>, id: &str) -> Option<(String, Option<i64>)> {
    juggler_app::features::subscriptions::list_impl(state).unwrap();
    let storage = state.storage.lock().unwrap();
    let account = storage
        .accounts()
        .get(&juggler_core::model::AccountId::new(id))
        .unwrap();
    juggler_app::features::quota::quota_display_inner(&storage, &account, now())
        .five_hour
        .map(|window| (window.state, window.resets_at_ms))
}

fn out_of_room(state: &Arc<AppState>, id: &str) -> bool {
    five_hour(state, id).is_some_and(|(state, _)| state == "exhausted")
}

/// The folders holding each hit in `file`, in its order.
fn holders(state: &Arc<AppState>, file: &Path) -> Vec<Vec<String>> {
    let storage = state.storage.lock().unwrap();
    juggler_adapters::claude_limits::limit_hits_in(file)
        .iter()
        .map(|(kind, hit)| storage.usage().limit_hit_holders(*kind, hit).unwrap())
        .collect()
}

/// A reset, whole seconds, `hours` from now (a hit's `resetsAt`).
fn reset_in(hours: i64) -> i64 {
    (now() + hours * HOUR) / 1000 * 1000
}

/// The fixture the row asks for: one transcript line seen in two folders
/// (a moved conversation's copy, no record of how it got there) is filed
/// once, under the folder whose transcript wrote it; the other Account's
/// card never shows it, and its own hits there are its own.
#[test]
fn a_line_seen_in_two_folders_is_filed_once_under_its_writer() {
    let dir = tempfile::tempdir().unwrap();
    let state = start(&dir.path().join("app-data"));
    let (main, main_dir) = folder(&state, dir.path(), "main", "acct-main");
    let (lab, lab_dir) = folder(&state, dir.path(), "lab", "acct-lab");
    let main_reset = reset_in(2);
    std::fs::write(transcript(&main_dir), hit(now() - 30 * MIN, main_reset)).unwrap();
    usage_pipeline::ingest_pass(&state, 1);
    assert_eq!(holders(&state, &transcript(&main_dir)), [[main.as_str()]]);

    // A copy of the conversation in the lab folder (made outside AI
    // Juggler): read there, its line is a copy.
    std::fs::copy(transcript(&main_dir), transcript(&lab_dir)).unwrap();
    usage_pipeline::ingest_pass(&state, 2);
    assert_eq!(
        holders(&state, &transcript(&lab_dir)),
        [[main.as_str()]],
        "filed once, under its writer"
    );
    assert!(!out_of_room(&state, &lab), "the lab card never shows it");
    assert_eq!(
        five_hour(&state, &main),
        Some(("exhausted".to_owned(), Some(main_reset)))
    );

    // The lab Account's own hit in its copy is its own.
    let lab_reset = reset_in(3);
    append(&transcript(&lab_dir), &hit(now() - 5 * MIN, lab_reset));
    usage_pipeline::ingest_pass(&state, 3);
    assert_eq!(
        five_hour(&state, &lab),
        Some(("exhausted".to_owned(), Some(lab_reset)))
    );
    assert_eq!(
        holders(&state, &transcript(&lab_dir)),
        [[main.as_str()], [lab.as_str()]]
    );
    assert_eq!(
        five_hour(&state, &main).map(|(_, reset)| reset),
        Some(Some(main_reset)),
        "and never main's"
    );
}

/// Two copies read for the first time in one pass (AI Juggler started
/// after the copy): the one made first is the original, whose hit it is.
#[test]
fn two_copies_read_first_together_go_to_the_one_made_first() {
    let dir = tempfile::tempdir().unwrap();
    let state = start(&dir.path().join("app-data"));
    let (main, main_dir) = folder(&state, dir.path(), "main", "acct-main");
    let (lab, lab_dir) = folder(&state, dir.path(), "lab", "acct-lab");
    let line = hit(now() - 30 * MIN, reset_in(2));
    std::fs::write(transcript(&main_dir), &line).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(20));
    // Written afresh (a resume's copy): made later. (A clone of the file
    // keeps its birth time: the two then tie, and the hit is no one's.)
    std::fs::write(transcript(&lab_dir), &line).unwrap();
    usage_pipeline::ingest_pass(&state, 1);
    assert_eq!(holders(&state, &transcript(&lab_dir)), [[main.as_str()]]);
    assert!(out_of_room(&state, &main));
    assert!(!out_of_room(&state, &lab));
}

/// Two copies of one birth time (a clone keeps it), read first together:
/// no one can say which is the original, so the hit is no one's.
#[test]
fn two_clones_read_first_together_are_no_ones() {
    let dir = tempfile::tempdir().unwrap();
    let state = start(&dir.path().join("app-data"));
    let (main, main_dir) = folder(&state, dir.path(), "main", "acct-main");
    let (lab, lab_dir) = folder(&state, dir.path(), "lab", "acct-lab");
    std::fs::write(transcript(&main_dir), hit(now() - 30 * MIN, reset_in(2))).unwrap();
    std::fs::copy(transcript(&main_dir), transcript(&lab_dir)).unwrap();
    let born = |path: &Path| std::fs::metadata(path).unwrap().created().unwrap();
    if born(&transcript(&main_dir)) != born(&transcript(&lab_dir)) {
        // Not a clone on this file system: the rule above covers it.
        return;
    }
    usage_pipeline::ingest_pass(&state, 1);
    assert_eq!(
        holders(&state, &transcript(&lab_dir)),
        [Vec::<String>::new()]
    );
    assert!(!out_of_room(&state, &main) && !out_of_room(&state, &lab));
}

/// The case the real setup showed: the conversation came to the default
/// folder by a recorded move, went to the lab folder with no record (a
/// by-hand rename), ran there and hit the lab Account's limit, and came
/// back by a recorded move whose record names the first as the previous
/// one. Each hit stays its writer's, through the move back too.
#[test]
fn a_conversation_moved_away_with_no_record_and_back_keeps_each_hit_its_writers() {
    let dir = tempfile::tempdir().unwrap();
    let state = start(&dir.path().join("app-data"));
    let (main, main_dir) = folder(&state, dir.path(), "main", "acct-main");
    let (lab, lab_dir) = folder(&state, dir.path(), "lab", "acct-lab");
    let (side, side_dir) = folder(&state, dir.path(), "side", "acct-side");
    // Moved side → main (recorded); main hits its limit.
    journal(
        &state,
        "m-0",
        [(&side, &side_dir), (&main, &main_dir)],
        now() - 50 * MIN,
        None,
    );
    let main_reset = reset_in(2);
    std::fs::write(transcript(&main_dir), hit(now() - 40 * MIN, main_reset)).unwrap();
    usage_pipeline::ingest_pass(&state, 1);
    assert!(out_of_room(&state, &main));

    // To the lab folder, by hand: no record. Read there, the line is a copy.
    std::fs::rename(transcript(&main_dir), transcript(&lab_dir)).unwrap();
    usage_pipeline::ingest_pass(&state, 2);
    assert!(!out_of_room(&state, &lab), "main's hit is never the lab's");
    // The lab Account runs it and hits its own limit.
    let lab_reset = reset_in(3);
    append(&transcript(&lab_dir), &hit(now() - 20 * MIN, lab_reset));
    usage_pipeline::ingest_pass(&state, 3);
    assert_eq!(
        five_hour(&state, &lab),
        Some(("exhausted".to_owned(), Some(lab_reset)))
    );

    // Back to main, recorded; the record's previous move is m-0.
    journal(
        &state,
        "m-1",
        [(&lab, &lab_dir), (&main, &main_dir)],
        now() - 10 * MIN,
        Some("m-0"),
    );
    std::fs::rename(transcript(&lab_dir), transcript(&main_dir)).unwrap();
    usage_pipeline::ingest_pass(&state, 4);
    assert_eq!(
        holders(&state, &transcript(&main_dir)),
        [[main.as_str()], [lab.as_str()]],
        "each once, its writer's"
    );
    assert_eq!(
        five_hour(&state, &main).map(|(_, reset)| reset),
        Some(Some(main_reset)),
        "main's card: its own hit only"
    );
    assert_eq!(
        five_hour(&state, &lab).map(|(_, reset)| reset),
        Some(Some(lab_reset)),
        "the lab's card: its own only"
    );
    assert!(!out_of_room(&state, &side));
}

/// As the pass stored them before: every hit in `file` on `folder`.
fn stored_where_read(state: &Arc<AppState>, folder: &str, file: &Path) {
    let hits: Vec<_> = juggler_adapters::claude_limits::limit_hits_in(file)
        .into_iter()
        .map(|(kind, hit)| (folder.to_owned(), kind, hit, UsageSource::ApiRetry))
        .collect();
    let storage = state.storage.lock().unwrap();
    storage.usage().insert_sourced_samples(&hits).unwrap();
}

/// Every row of the quota readings, whole: folder, window, instant, value,
/// reset, run end and whether it is linked to no Account (the canary:
/// D-171 never deletes, only marks).
type Row = (String, String, i64, f64, Option<i64>, Option<i64>, bool);

fn rows(state: &Arc<AppState>) -> Vec<Row> {
    let storage = state.storage.lock().unwrap();
    let mut stmt = storage
        .raw_conn()
        .prepare(
            "SELECT account, window, ts, used_pct, resets_at, last_seen, unlinked_at IS NOT NULL
             FROM quota_samples ORDER BY 1, 2, 3",
        )
        .unwrap();
    stmt.query_map([], |row| {
        Ok((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
            row.get(5)?,
            row.get(6)?,
        ))
    })
    .unwrap()
    .map(Result::unwrap)
    .collect()
}

/// The limit hits linked to no Account, as History and Usage list them.
fn unlinked(state: &Arc<AppState>) -> Vec<i64> {
    let page = juggler_app::paging::PageRequest::first(50);
    juggler_app::features::quota::unlinked::unlinked_page(state, &page)
        .unwrap()
        .items
        .iter()
        .map(|hit| hit.at_ms)
        .collect()
}

/// No card, of any Account, shows an hours-window reading of these.
fn on_no_card(state: &Arc<AppState>, ids: &[&String]) {
    for id in ids {
        assert!(
            !out_of_room(state, id),
            "an Account's card shows out of room"
        );
        assert_eq!(
            five_hour(state, id).and_then(|(_, reset)| reset),
            None,
            "an Account's card reads none of them"
        );
    }
}

/// D-171, at start, once: hits two folders hold that no move record
/// attributes (a stay with no record, a copy made outside AI Juggler) are
/// kept once, linked to no Account: on no card, listed under "Not linked
/// to an account", nothing deleted. Running it again changes nothing.
#[test]
fn hits_stored_twice_with_no_record_are_kept_once_linked_to_no_account() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("app-data");
    let state = start(&data);
    let (main, main_dir) = folder(&state, dir.path(), "main", "acct-main");
    let (lab, lab_dir) = folder(&state, dir.path(), "lab", "acct-lab");
    let (side, side_dir) = folder(&state, dir.path(), "side", "acct-side");
    // s-1: side → main (m-0), main → lab with no record, lab → main
    // (m-1, previous m-0). Its hits: main's (between m-0 and m-1, so no
    // record says whose) and lab's (the same).
    journal(
        &state,
        "m-0",
        [(&side, &side_dir), (&main, &main_dir)],
        now() - 50 * MIN,
        None,
    );
    journal(
        &state,
        "m-1",
        [(&lab, &lab_dir), (&main, &main_dir)],
        now() - 10 * MIN,
        Some("m-0"),
    );
    let (first, second) = (now() - 40 * MIN, now() - 20 * MIN);
    std::fs::write(
        transcript(&main_dir),
        hit(first, reset_in(2)) + &hit(second, reset_in(3)),
    )
    .unwrap();
    // A copy made outside AI Juggler, in both folders: no record at all.
    let copy = main_dir.join("projects/-w-p/s-9.jsonl");
    let copied = now() - 35 * MIN;
    std::fs::write(&copy, hit(copied, reset_in(4))).unwrap();
    // As before the fix: each folder it sat in filed every hit.
    for (id, _) in [(&main, &main_dir), (&lab, &lab_dir)] {
        stored_where_read(&state, id, &transcript(&main_dir));
        stored_where_read(&state, id, &copy);
    }
    assert!(out_of_room(&state, &lab), "the lab card showed main's hits");
    let before = rows(&state);
    // A fresh setup's first start ran the pass on nothing; as an upgrade's.
    state
        .storage
        .lock()
        .unwrap()
        .raw_conn()
        .execute(
            "DELETE FROM app_settings WHERE key = ?1",
            [copied_hits::RECORD_KEY],
        )
        .unwrap();
    drop(state);

    let state = start(&data);
    assert_eq!(
        holders(&state, &transcript(&main_dir)),
        [Vec::<String>::new(), Vec::new()],
        "linked to no folder's Account"
    );
    assert_eq!(holders(&state, &copy), [Vec::<String>::new()]);
    on_no_card(&state, &[&main, &lab, &side]);
    assert_eq!(
        unlinked(&state),
        [second, copied, first],
        "each once, newest first"
    );
    // The canary: every row and every byte of each hit still there, only
    // marked.
    let after = rows(&state);
    assert_eq!(after.len(), before.len(), "nothing deleted");
    let unmarked = |rows: &[Row]| -> Vec<Row> {
        rows.iter()
            .map(|row| {
                (
                    row.0.clone(),
                    row.1.clone(),
                    row.2,
                    row.3,
                    row.4,
                    row.5,
                    false,
                )
            })
            .collect()
    };
    assert_eq!(unmarked(&after), unmarked(&before), "each hit whole");
    assert_eq!(after.iter().filter(|row| row.6).count(), 6);
    let kept = state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .get(copied_hits::RECORD_KEY)
        .unwrap()
        .unwrap();
    assert_eq!(
        serde_json::from_str::<Outcome>(&kept).unwrap(),
        Outcome {
            held_twice: 3,
            kept_once: 0,
            unattributed: 3,
            rows_unlinked: 6,
        }
    );
    // Again, by hand and at the next start: nothing changes.
    {
        let storage = state.storage.lock().unwrap();
        assert_eq!(
            copied_hits::count_once(&storage, &state.data_dir, &state.registry).unwrap(),
            Outcome::default()
        );
    }
    drop(state);
    let state = start(&data);
    assert_eq!(rows(&state), after);
    // Read again (the next pass, every transcript): still no one's.
    usage_pipeline::ingest_pass(&state, 1);
    on_no_card(&state, &[&main, &lab, &side]);
    assert_eq!(unlinked(&state), [second, copied, first]);
}

/// D-171: a hit two folders hold whose move record says where it was spent
/// stays there only; the other row is linked to no Account, never deleted,
/// and never listed as not linked (its Account is known).
#[test]
fn a_hit_stored_twice_stays_where_its_move_record_says() {
    let dir = tempfile::tempdir().unwrap();
    let state = start(&dir.path().join("app-data"));
    let (main, main_dir) = folder(&state, dir.path(), "main", "acct-main");
    let (lab, lab_dir) = folder(&state, dir.path(), "lab", "acct-lab");
    // Moved lab → main (recorded, the first move): the lab's hit before it.
    journal(
        &state,
        "m-1",
        [(&lab, &lab_dir), (&main, &main_dir)],
        now() - 10 * MIN,
        None,
    );
    let lab_reset = reset_in(3);
    std::fs::write(transcript(&main_dir), hit(now() - 20 * MIN, lab_reset)).unwrap();
    stored_where_read(&state, &main, &transcript(&main_dir));
    stored_where_read(&state, &lab, &transcript(&main_dir));
    let before = rows(&state).len();
    let storage = state.storage.lock().unwrap();
    assert_eq!(
        copied_hits::count_once(&storage, &state.data_dir, &state.registry).unwrap(),
        Outcome {
            held_twice: 1,
            kept_once: 1,
            unattributed: 0,
            rows_unlinked: 1,
        }
    );
    drop(storage);
    assert_eq!(rows(&state).len(), before, "nothing deleted");
    assert_eq!(holders(&state, &transcript(&main_dir)), [[lab.as_str()]]);
    assert!(!out_of_room(&state, &main));
    assert_eq!(
        five_hour(&state, &lab),
        Some(("exhausted".to_owned(), Some(lab_reset)))
    );
    assert!(unlinked(&state).is_empty(), "its Account is known");
}

/// D-171: a hit linked to no Account is linked again when a move record
/// later says whose it was (here the record arrives after the repair: an
/// installed AI Juggler's journal read for the first time).
#[test]
fn a_hit_linked_to_no_account_is_linked_again_by_a_later_move_record() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("app-data");
    let state = start(&data);
    let (main, main_dir) = folder(&state, dir.path(), "main", "acct-main");
    let (lab, lab_dir) = folder(&state, dir.path(), "lab", "acct-lab");
    let lab_reset = reset_in(3);
    let at = now() - 20 * MIN;
    std::fs::write(transcript(&main_dir), hit(at, lab_reset)).unwrap();
    stored_where_read(&state, &main, &transcript(&main_dir));
    stored_where_read(&state, &lab, &transcript(&main_dir));
    {
        let storage = state.storage.lock().unwrap();
        let outcome = copied_hits::count_once(&storage, &state.data_dir, &state.registry);
        assert_eq!(outcome.unwrap().unattributed, 1);
    }
    assert_eq!(unlinked(&state), [at]);
    on_no_card(&state, &[&main, &lab]);

    // The record of the move lab → main, after the hit.
    journal(
        &state,
        "m-1",
        [(&lab, &lab_dir), (&main, &main_dir)],
        now() - 10 * MIN,
        None,
    );
    usage_pipeline::ingest_pass(&state, 1);
    assert_eq!(holders(&state, &transcript(&main_dir)), [[lab.as_str()]]);
    assert_eq!(
        five_hour(&state, &lab),
        Some(("exhausted".to_owned(), Some(lab_reset))),
        "the lab's again"
    );
    assert!(!out_of_room(&state, &main));
    assert!(unlinked(&state).is_empty(), "linked: listed no more");
}
