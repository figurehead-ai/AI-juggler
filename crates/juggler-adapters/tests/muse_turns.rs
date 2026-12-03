//! AJ-E1616: Muse Code's turns from its own session logs, read-only, as
//! the feed, the turn review and the summary read them. Two kinds of
//! fixture: Muse 1.4.25's own log of two echo turns (written by `muse
//! serve --provider echo` in a throwaway home, lines with its paths left
//! out: `muse_fixture/logs/`), and logs built in the same envelope with a
//! record of each kind read (`muse_fixture`); every value made up.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    clippy::disallowed_methods,
    reason = "test crates are pragmatic by policy (QUALITY.md §2); it writes Muse's index as Muse does"
)]

mod muse_fixture;

use std::path::{Path, PathBuf};
use std::time::Instant;

use juggler_adapter::Capabilities;
use juggler_adapter::prelude::*;
use juggler_adapter::stored_turns::{
    StoredCall, StoredPart, StoredSpeaker, StoredTurns, StoredWindow,
};
use juggler_adapter::subagents::LinesChanged;
use juggler_adapters::{MuseAdapter, muse_sessions, stored_turns};
use muse_fixture::*;
use serde_json::json;

const SID: &str = "01a2f000-0000-7000-8000-000000000001";
const T0: i64 = 1_796_000_000_000_000;

struct Lab {
    _dir: tempfile::TempDir,
    state: PathBuf,
    cwd: PathBuf,
}

fn lab() -> Lab {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("muse-lab");
    let cwd = dir.path().join("work");
    std::fs::create_dir_all(&cwd).unwrap();
    Lab {
        _dir: dir,
        state,
        cwd,
    }
}

impl Lab {
    fn session(&self, id: &str, lines: &[String]) -> PathBuf {
        write_log(&self.state, id, lines);
        add_session_at(&self.state, id, &self.cwd, "Cart total", T0, None);
        muse_sessions::session_ref(&index(&self.state), id)
    }
}

fn adapter() -> MuseAdapter {
    MuseAdapter::new()
}

fn read(reference: &Path) -> StoredTurns {
    let read = adapter()
        .stored_turns(reference, StoredWindow::Last)
        .expect("Muse's log reads");
    assert_eq!(
        stored_turns::read(reference, StoredWindow::Last).as_ref(),
        Some(&read),
        "the shared reader says the same"
    );
    read
}

fn words(part: &StoredPart) -> &str {
    match part {
        StoredPart::Words(text) => text,
        StoredPart::Call(_) | StoredPart::Limit(_) => panic!("words, not a call"),
    }
}

fn call(part: &StoredPart) -> &StoredCall {
    match part {
        StoredPart::Call(call) => call,
        StoredPart::Words(_) | StoredPart::Limit(_) => panic!("a call, not words"),
    }
}

/// A fix (an edit of 4 lines added and 1 removed, `cargo test`, a read,
/// the reply), a reminder Muse wrote for the model, then a question back.
fn work(id: &str) -> Vec<String> {
    let s = 1_000_000;
    vec![
        request(id, 1, T0, "Fix the cart total"),
        calls(
            id,
            2,
            T0 + s,
            &[
                (
                    "call_e1",
                    "edit_file",
                    json!({"path": "/w/src/cart.rs", "old_text": "a", "new_text": "b"}),
                ),
                ("call_b1", "bash", json!({"command": "cargo test"})),
                ("call_r1", "read_file", json!({"path": "/w/README.md"})),
            ],
        ),
        patch_ref(id, 3, T0 + 2 * s, "call_e1", 1, 4, 1),
        results(id, 4, T0 + 3 * s, &["call_e1", "call_b1", "call_r1"]),
        reply(id, 5, T0 + 4 * s, "Fixed the cart total. The tests pass."),
        terminal(id, 6, T0 + 5 * s),
        request_as(
            id,
            7,
            T0 + 6 * s,
            "system",
            "reminder",
            "a note for the model",
        ),
        request(id, 8, T0 + 1_800 * s, "Round the tax too"),
        reply(
            id,
            9,
            T0 + 1_810 * s,
            "Should tax round per line or on the total?",
        ),
        terminal(id, 10, T0 + 1_811 * s),
    ]
}

#[test]
fn muses_own_log_of_two_echo_turns_is_two_requests_and_two_replies() {
    let lab = lab();
    let own = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/muse_fixture/logs/echo-two-turns-1.4.25.jsonl"),
    )
    .unwrap();
    let lines: Vec<String> = own.lines().map(str::to_owned).collect();
    let reference = lab.session(SID, &lines);
    let read = read(&reference);
    let said: Vec<(StoredSpeaker, &str)> = read
        .turns
        .iter()
        .map(|turn| (turn.speaker, words(&turn.parts[0])))
        .collect();
    assert_eq!(
        said,
        [
            (StoredSpeaker::You, "hello from the lab"),
            (StoredSpeaker::Assistant, "echo: hello from the lab"),
            (StoredSpeaker::You, "second request"),
            (StoredSpeaker::Assistant, "echo: second request"),
        ]
    );
    // Each turn keyed where its first record starts in the log.
    for turn in &read.turns {
        let at = usize::try_from(turn.key).unwrap();
        assert!(at == 0 || own.as_bytes()[at - 1] == b'\n');
    }
    assert!(read.turns.windows(2).all(|w| w[0].key < w[1].key));
    // The answer's turn ends at its `terminal` (recorded_at, µs → ms).
    assert_eq!(read.turns[1].at_ms, Some(1_796_014_429_076));
    assert_eq!(read.earlier, None);
}

#[test]
fn each_record_kind_becomes_the_turns_words_calls_and_changes() {
    let lab = lab();
    let reference = lab.session(SID, &work(SID));
    let read = read(&reference);
    assert_eq!(read.turns.len(), 4, "the reminder is no request: {read:#?}");
    let fix = &read.turns[1];
    assert_eq!(words(&read.turns[0].parts[0]), "Fix the cart total");
    assert_eq!(fix.speaker, StoredSpeaker::Assistant);
    assert_eq!(fix.at_ms, Some(T0 / 1_000 + 5_000), "its terminal");
    let edit = call(&fix.parts[0]);
    assert_eq!(edit.tool, "edit_file");
    assert_eq!(edit.line, "Edit src/cart.rs");
    assert_eq!(edit.file_path.as_deref(), Some("/w/src/cart.rs"));
    assert_eq!(edit.changed, ["/w/src/cart.rs"]);
    assert_eq!(
        edit.lines,
        Some(LinesChanged {
            added: 4,
            removed: 1
        })
    );
    let bash = call(&fix.parts[1]);
    assert_eq!(bash.tool, "bash");
    assert_eq!(bash.command.as_deref(), Some("cargo test"));
    assert_eq!(bash.line, "ran \"cargo test\"");
    assert!(bash.done, "its result came");
    assert!(
        !bash.failed && bash.outcome_unknown,
        "R2: the exit isn't read, so neither failed nor passed"
    );
    assert!(bash.changed.is_empty());
    let look = call(&fix.parts[2]);
    assert_eq!(look.line, "Read w/README.md", "its last two path parts");
    assert!(look.changed.is_empty(), "a read changes nothing");
    assert_eq!(
        words(&fix.parts[3]),
        "Fixed the cart total. The tests pass."
    );
    assert_eq!(
        words(&read.turns[3].parts[0]),
        "Should tax round per line or on the total?"
    );
    // The diff stat of the first turn, by the record's path.
    let changes =
        juggler_adapters::turn_changes::turn_changes(&reference, Some(T0 / 1_000 + 5_000))
            .unwrap()
            .expect("the fix changed a file");
    assert_eq!(changes.names, ["src/cart.rs"]);
    assert_eq!(
        changes.lines,
        Some(LinesChanged {
            added: 4,
            removed: 1
        })
    );
}

#[test]
fn a_call_without_its_result_yet_is_at_work_and_no_change_is_claimed_without_a_patch() {
    let lab = lab();
    let id = SID;
    let reference = lab.session(
        id,
        &[
            request(id, 1, T0, "Write the notes"),
            calls(
                id,
                2,
                T0 + 1_000_000,
                &[
                    (
                        "call_w1",
                        "write_file",
                        json!({"path": "/w/NOTES.md", "content": "x"}),
                    ),
                    ("call_b2", "bash", json!({"command": "pnpm test"})),
                ],
            ),
            results(id, 3, T0 + 2_000_000, &["call_w1"]),
        ],
    );
    let read = read(&reference);
    let write = call(&read.turns[1].parts[0]);
    assert!(write.done && write.changed.is_empty() && write.lines.is_none());
    let running = call(&read.turns[1].parts[1]);
    assert!(!running.done && !running.outcome_unknown);
}

#[test]
fn another_shape_is_refused_whole_and_records_not_read_pass() {
    let lab = lab();
    let id = SID;
    let mut lines = work(id);
    // A record of a kind not read, in another schema: passes.
    lines.insert(
        2,
        run_event_v(
            id,
            50,
            T0,
            2,
            json!({"kind": "model_request_configured", "toolset": {}}),
        ),
    );
    let reference = lab.session(id, &lines);
    assert_eq!(read(&reference).turns.len(), 4);
    // A reply in another schema: the whole read refused.
    let mut v2 = lines.clone();
    v2.push(run_event_v(
        id,
        51,
        T0,
        2,
        json!({"kind": "assistant_message_committed", "text": "x"}),
    ));
    write_log(&lab.state, id, &v2);
    assert_eq!(adapter().stored_turns(&reference, StoredWindow::Last), None);
    // An envelope of another schema: refused.
    let mut envelope = lines.clone();
    envelope.push(lines[0].replacen("\"schema_version\":1", "\"schema_version\":2", 1));
    write_log(&lab.state, id, &envelope);
    assert_eq!(adapter().stored_turns(&reference, StoredWindow::Last), None);
    // A line that isn't JSON: refused.
    let mut broken = lines.clone();
    broken.push("{not json".into());
    write_log(&lab.state, id, &broken);
    assert_eq!(adapter().stored_turns(&reference, StoredWindow::Last), None);
    // A line still being written (no newline yet) waits.
    write_log(&lab.state, id, &lines);
    let path = log_path(&lab.state, id);
    let mut bytes = std::fs::read(&path).unwrap();
    bytes.extend_from_slice(b"{\"schema_version\":1,\"payl");
    std::fs::write(&path, bytes).unwrap();
    assert_eq!(read(&reference).turns.len(), 4);
}

#[test]
fn a_log_outside_muses_sessions_folder_is_never_opened() {
    let lab = lab();
    let reference = lab.session(SID, &work(SID));
    let elsewhere = lab.cwd.join("session.jsonl");
    std::fs::copy(log_path(&lab.state, SID), &elsewhere).unwrap();
    let conn = rusqlite::Connection::open(index(&lab.state)).unwrap();
    conn.execute(
        "UPDATE sessions SET session_log_path = ?1 WHERE session_id = ?2",
        rusqlite::params![elsewhere.to_string_lossy(), SID],
    )
    .unwrap();
    drop(conn);
    assert_eq!(adapter().stored_turns(&reference, StoredWindow::Last), None);
    assert_eq!(adapter().stored_turns_stamp(&reference), None);
}

#[test]
fn a_read_is_stamped_and_a_grown_log_is_read_from_its_newest_request() {
    let lab = lab();
    let id = SID;
    let first = work(id);
    let reference = lab.session(id, &first[..6]);
    let before = read(&reference);
    assert_eq!(adapter().stored_turns_stamp(&reference), Some(before.stamp));
    append_log(&lab.state, id, &first[6..]);
    let after = read(&reference);
    assert!(after.stamp.messages > before.stamp.messages, "the log grew");
    let key = after.turns[2].key;
    let from = adapter()
        .stored_turns(&reference, StoredWindow::From(key))
        .unwrap();
    assert_eq!(
        from.turns,
        after.turns[2..],
        "the same turns, the same keys"
    );
    assert_eq!(from.earlier, Some(key));
    let earlier = adapter()
        .stored_turns(&reference, StoredWindow::Before(key))
        .unwrap();
    assert_eq!(earlier.turns, after.turns[..2]);
}

#[test]
fn a_long_log_is_read_from_its_end_within_the_budget() {
    let lab = lab();
    let id = SID;
    let mut lines = Vec::new();
    let mut seq = 0;
    for turn in 0..2_000_i64 {
        let at = T0 + turn * 60_000_000;
        let call_id = format!("call_{turn}");
        let mut next = || {
            seq += 1;
            seq
        };
        lines.push(request(id, next(), at, "Run the checks"));
        lines.push(calls(
            id,
            next(),
            at + 1_000_000,
            &[(&call_id, "bash", json!({"command": "cargo test -p cart"}))],
        ));
        lines.push(results(id, next(), at + 2_000_000, &[&call_id]));
        lines.push(reply(id, next(), at + 3_000_000, "The checks pass."));
        lines.push(terminal(id, next(), at + 3_100_000));
    }
    let reference = lab.session(id, &lines);
    let start = Instant::now();
    let read = adapter()
        .stored_turns(&reference, StoredWindow::Last)
        .unwrap();
    let took = start.elapsed();
    let stamp_start = Instant::now();
    adapter().stored_turns_stamp(&reference).unwrap();
    let stamp_took = stamp_start.elapsed();
    eprintln!(
        "AJ-E1616 R6: {} lines ({} bytes), newest {} turns read in {took:?}, stamp {stamp_took:?}",
        lines.len(),
        std::fs::metadata(log_path(&lab.state, id)).unwrap().len(),
        read.turns.len()
    );
    // 600 counted records: 200 requests, calls and replies each.
    assert!(read.earlier.is_some());
    assert!(
        read.turns.len() >= 398 && read.turns.len() <= 402,
        "{}",
        read.turns.len()
    );
    assert!(took.as_millis() < 250, "a page within 250 ms: {took:?}");
}

#[test]
fn the_adapter_declares_the_turns_it_reads() {
    let caps = adapter().capabilities();
    assert!(caps.contains(Capabilities::STORED_TURNS));
    let observes =
        juggler_adapter::ToolObserves::backed_by(caps, &[juggler_adapter::ToolKind::Cli]);
    assert!(observes.cli.contains(juggler_adapter::Observes::TURN_ENDS));
}
