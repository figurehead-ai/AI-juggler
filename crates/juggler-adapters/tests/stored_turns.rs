//! AJ-E3705 Part C: a session's turns from a tool's store (`ZCode`'s
//! `cli/db/db.sqlite`, `OpenCode`'s 1.x `opencode.db`), read-only, as the
//! feed, the turn review and the summary read them. Fixture stores only,
//! built here in the shape each engine writes (`docs/research/
//! tool-turn-history.md`); every value is made up.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::disallowed_methods,
    clippy::needless_pass_by_value,
    reason = "a test writes its stores as the tools do; a failed step fails it"
)]

use std::path::{Path, PathBuf};
use std::time::Instant;

use juggler_adapter::ToolTranscripts;
use juggler_adapter::stored_turns::{
    StoredCall, StoredPart, StoredSpeaker, StoredTurns, StoredWindow,
};
use juggler_adapters::{OpenCodeAdapter, ZCodeAdapter, stored_turns};
use rusqlite::{Connection, params};

const TABLES: &str = "
    CREATE TABLE IF NOT EXISTS session (id TEXT PRIMARY KEY, directory TEXT, title TEXT,
        time_created INTEGER, time_updated INTEGER);
    CREATE TABLE IF NOT EXISTS message (id TEXT PRIMARY KEY, session_id TEXT NOT NULL,
        time_created INTEGER NOT NULL, time_updated INTEGER NOT NULL, data TEXT NOT NULL,
        sequence INTEGER);
    CREATE INDEX IF NOT EXISTS message_session_idx ON message(session_id, time_created, id);
    CREATE TABLE IF NOT EXISTS part (id TEXT PRIMARY KEY, message_id TEXT NOT NULL,
        session_id TEXT NOT NULL, time_created INTEGER NOT NULL, time_updated INTEGER NOT NULL,
        data TEXT NOT NULL, sequence INTEGER);
    CREATE INDEX IF NOT EXISTS part_message_idx ON part(message_id, id);";

fn store(path: &Path, wal: bool) -> Connection {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let conn = Connection::open(path).unwrap();
    if wal {
        conn.pragma_update(None, "journal_mode", "WAL").unwrap();
    }
    conn.execute_batch(TABLES).unwrap();
    conn
}

fn zcode_db(dir: &Path) -> PathBuf {
    dir.join(".zcode/cli/db/db.sqlite")
}

fn add(
    conn: &Connection,
    session: &str,
    id: &str,
    at: i64,
    data: &serde_json::Value,
    parts: &[serde_json::Value],
) {
    conn.execute(
        "INSERT INTO message (id, session_id, time_created, time_updated, data) VALUES (?1, ?2, ?3, ?3, ?4)",
        params![id, session, at, data.to_string()],
    )
    .unwrap();
    for (n, part) in parts.iter().enumerate() {
        conn.execute(
            "INSERT INTO part (id, message_id, session_id, time_created, time_updated, data)
             VALUES (?1, ?2, ?3, ?4, ?4, ?5)",
            params![format!("{id}_p{n}"), id, session, at, part.to_string()],
        )
        .unwrap();
    }
}

fn zuser(conn: &Connection, id: &str, at: i64, text: &str) {
    add(
        conn,
        "sess_1",
        id,
        at,
        &serde_json::json!({"role": "user", "time": {"created": at}, "agent": "zcode-agent",
            "semantics": {"kind": "user_prompt", "origin": "real_user", "uiVisibility": "visible"}}),
        &[serde_json::json!({"type": "text", "text": text})],
    );
}

/// A reminder the engine writes for the model mid-turn: no request.
fn zreminder(conn: &Connection, id: &str, at: i64) {
    add(
        conn,
        "sess_1",
        id,
        at,
        &serde_json::json!({"role": "user", "time": {"created": at}, "synthetic": true,
            "visibility": "model-only",
            "semantics": {"kind": "system_reminder", "uiVisibility": "hidden"}}),
        &[serde_json::json!({"type": "text", "text": "<reminder>", "synthetic": true})],
    );
}

fn zassistant(conn: &Connection, id: &str, at: i64, finish: &str, parts: &[serde_json::Value]) {
    add(
        conn,
        "sess_1",
        id,
        at,
        &serde_json::json!({"role": "assistant", "time": {"created": at, "completed": at + 500},
            "modelId": "glm-5.3", "providerId": "zai", "finish": finish,
            "semantics": {"kind": "assistant_response", "uiVisibility": "visible"}}),
        parts,
    );
}

fn ztool(
    tool: &str,
    input: serde_json::Value,
    metadata: serde_json::Value,
    status: &str,
    at: i64,
) -> serde_json::Value {
    serde_json::json!({"type": "tool", "tool": tool, "callID": "call_1",
        "state": {"status": status, "input": input, "metadata": metadata,
                  "output": "a long output that is never read", "time": {"start": at, "end": at + 5}}})
}

fn text(words: &str) -> serde_json::Value {
    serde_json::json!({"type": "text", "text": words})
}

/// A `ZCode` session of two turns: a fix with a failing command, two edits
/// (one with its line counts, one without) and a passing test run, then a
/// question answered.
fn zcode_session(dir: &Path) -> PathBuf {
    let db = zcode_db(dir);
    let conn = store(&db, true);
    zuser(&conn, "m1", 1_000, "Fix the cart total");
    zassistant(
        &conn,
        "m2",
        1_100,
        "tool-calls",
        &[
            serde_json::json!({"type": "step-start"}),
            serde_json::json!({"type": "reasoning", "text": "thinking"}),
            ztool(
                "Bash",
                serde_json::json!({"command": "cargo build", "description": "Build"}),
                serde_json::json!({"providerIsError": true}),
                "completed",
                1_150,
            ),
        ],
    );
    zreminder(&conn, "m3", 1_200);
    zassistant(
        &conn,
        "m4",
        1_300,
        "tool-calls",
        &[
            ztool(
                "Edit",
                serde_json::json!({"file_path": "/w/src/cart.rs", "old_string": "a", "new_string": "b"}),
                serde_json::json!({"display": {"additions": 4, "deletions": 1, "kind": "diff"}}),
                "completed",
                1_310,
            ),
            ztool(
                "Bash",
                serde_json::json!({"command": "cargo test"}),
                serde_json::json!({}),
                "completed",
                1_320,
            ),
        ],
    );
    zassistant(
        &conn,
        "m5",
        1_400,
        "stop",
        &[text("Fixed the cart total. The tests pass.")],
    );
    zuser(&conn, "m6", 10_000, "Also add a note");
    zassistant(
        &conn,
        "m7",
        10_100,
        "stop",
        &[
            ztool(
                "Write",
                serde_json::json!({"file_path": "/w/NOTES.md", "content": "x"}),
                serde_json::json!({}),
                "completed",
                10_110,
            ),
            text("Added the note. Should I push it?"),
        ],
    );
    // A model switch the app draws on its timeline: no answer.
    add(
        &conn,
        "sess_1",
        "m8",
        10_200,
        &serde_json::json!({"role": "assistant", "time": {"created": 10_200},
            "semantics": {"kind": "timeline_event"}}),
        &[serde_json::json!({"type": "timeline", "display": "Switched model"})],
    );
    db
}

fn words(read: &StoredTurns) -> Vec<(StoredSpeaker, String)> {
    read.turns
        .iter()
        .map(|turn| {
            let said = turn
                .parts
                .iter()
                .map(|part| match part {
                    StoredPart::Words(words) => words.clone(),
                    StoredPart::Call(call) => format!(
                        "[{}{}]",
                        call.line,
                        if call.failed { " failed" } else { "" }
                    ),
                    StoredPart::Limit(_) => "[limit]".to_owned(),
                })
                .collect::<Vec<_>>()
                .join(" ");
            (turn.speaker, said)
        })
        .collect()
}

#[test]
fn a_zcode_sessions_turns_come_from_its_store_with_their_facts_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let db = zcode_session(dir.path());
    let before = std::fs::read(&db).unwrap();
    let reference = juggler_adapters::zcode_sessions::session_ref(&db, "sess_1");
    let adapter = ZCodeAdapter::new();
    let read = adapter
        .stored_turns(&reference, StoredWindow::Last)
        .unwrap();
    assert_eq!(
        words(&read),
        [
            (StoredSpeaker::You, "Fix the cart total".to_owned()),
            (
                StoredSpeaker::Assistant,
                "[ran \"cargo build\" failed] [Edit src/cart.rs] [ran \"cargo test\"] Fixed the cart total. The tests pass."
                    .to_owned()
            ),
            (StoredSpeaker::You, "Also add a note".to_owned()),
            (StoredSpeaker::Assistant, "[Write w/NOTES.md] Added the note. Should I push it?".to_owned()),
        ],
        "the reminder neither asks nor ends the turn; the timeline note is no answer"
    );
    let StoredPart::Call(edit) = &read.turns[1].parts[1] else {
        panic!()
    };
    assert_eq!(edit.changed, ["/w/src/cart.rs"]);
    assert_eq!(edit.lines.map(|l| (l.added, l.removed)), Some((4, 1)));
    assert_eq!(
        read.turns[1].at_ms,
        Some(1_900),
        "its last answer's completion"
    );
    assert_eq!(read.turns[1].model.as_deref(), Some("glm-5.3"));
    assert_eq!(read.earlier, None, "the whole session");
    // The path-level reader (what the feed's readers reach) says the same.
    assert_eq!(
        stored_turns::read(&reference, StoredWindow::Last),
        Some(read.clone())
    );
    // What the last turn changed: a write that doesn't say its lines.
    let last = stored_turns::changes(&reference, None).unwrap().unwrap();
    assert_eq!((last.files, last.lines), (1, None));
    let first = stored_turns::changes(&reference, Some(1_900))
        .unwrap()
        .unwrap();
    assert_eq!(first.names, ["src/cart.rs"]);
    assert_eq!(first.lines.map(|l| (l.added, l.removed)), Some((4, 1)));
    assert_eq!(std::fs::read(&db).unwrap(), before, "read-only");
    // Another tool's file and a transcript file are no store here.
    assert_eq!(
        stored_turns::read(Path::new("/w/a.jsonl"), StoredWindow::Last),
        None
    );
    assert_eq!(
        stored_turns::read(&dir.path().join("db.sqlite#sess_1"), StoredWindow::Last),
        None
    );
}

#[test]
fn a_grown_session_is_stamped_anew_and_read_from_its_newest_request() {
    let dir = tempfile::tempdir().unwrap();
    let db = zcode_session(dir.path());
    let reference = juggler_adapters::zcode_sessions::session_ref(&db, "sess_1");
    let adapter = ZCodeAdapter::new();
    let read = adapter
        .stored_turns(&reference, StoredWindow::Last)
        .unwrap();
    let stamp = adapter.stored_turns_stamp(&reference).unwrap();
    assert_eq!(stamp, read.stamp);
    assert_eq!(
        juggler_adapters::last_turns::stamp(&reference).unwrap(),
        stamp.text(),
        "a transcript's stamp reader stamps a store's link"
    );
    // The engine writes on while AI Juggler reads (its own connection,
    // WAL): the new turn is read, from the newest request on.
    let conn = Connection::open(&db).unwrap();
    zuser(&conn, "m9", 20_000, "Push it");
    zassistant(&conn, "m10", 20_100, "stop", &[text("Pushed.")]);
    let grown = adapter.stored_turns_stamp(&reference).unwrap();
    assert!(grown.messages > stamp.messages);
    let from = read.turns[2].key;
    let after = adapter
        .stored_turns(&reference, StoredWindow::From(from))
        .unwrap();
    assert_eq!(after.turns[0].key, from);
    assert_eq!(after.turns.len(), 4);
    assert_eq!(after.earlier, Some(from), "earlier turns are a page away");
    let before = adapter
        .stored_turns(&reference, StoredWindow::Before(from))
        .unwrap();
    assert_eq!(before.turns.len(), 2);
    assert_eq!(before.earlier, None);
}

#[test]
fn a_locked_store_is_read_safely_or_not_at_all() {
    let dir = tempfile::tempdir().unwrap();
    let db = zcode_session(dir.path());
    let reference = juggler_adapters::zcode_sessions::session_ref(&db, "sess_1");
    // WAL: a write the engine hasn't committed blocks nothing, and isn't
    // read.
    let writer = Connection::open(&db).unwrap();
    writer.execute_batch("BEGIN IMMEDIATE").unwrap();
    zuser(&writer, "m9", 3_000, "half written");
    let read = stored_turns::read(&reference, StoredWindow::Last).unwrap();
    assert_eq!(read.turns.len(), 4);
    writer.execute_batch("COMMIT").unwrap();
    assert_eq!(
        stored_turns::read(&reference, StoredWindow::Last)
            .unwrap()
            .turns
            .len(),
        5
    );
    // A store in the older journal mode, locked whole by its writer: the
    // read waits its moment and gives up, never blocking the tool further.
    let other = tempfile::tempdir().unwrap();
    let locked = zcode_db(other.path());
    {
        let conn = store(&locked, false);
        zuser(&conn, "m1", 1, "hello");
    }
    // Opened read-only with a log beside it, as while the engine runs.
    std::fs::write(PathBuf::from(format!("{}-wal", locked.display())), b"").unwrap();
    let holder = Connection::open(&locked).unwrap();
    holder.execute_batch("BEGIN EXCLUSIVE").unwrap();
    holder
        .execute("INSERT INTO session (id) VALUES ('x')", [])
        .unwrap();
    let started = Instant::now();
    let reference = juggler_adapters::zcode_sessions::session_ref(&locked, "sess_1");
    let _ = stored_turns::read(&reference, StoredWindow::Last);
    assert!(started.elapsed().as_secs() < 5, "bounded by the busy wait");
    holder.execute_batch("ROLLBACK").unwrap();
}

#[test]
fn a_record_in_another_shape_is_refused_whole() {
    let dir = tempfile::tempdir().unwrap();
    let db = zcode_session(dir.path());
    let reference = juggler_adapters::zcode_sessions::session_ref(&db, "sess_1");
    let conn = Connection::open(&db).unwrap();
    add(
        &conn,
        "sess_1",
        "m9",
        3_000,
        &serde_json::json!({"author": "user"}),
        &[],
    );
    assert_eq!(stored_turns::read(&reference, StoredWindow::Last), None);
    // A store without the turn tables in the shape known (a 2.x table
    // without its `type` and `seq`) reads none.
    let v2 = dir.path().join("v2/opencode.db");
    std::fs::create_dir_all(v2.parent().unwrap()).unwrap();
    Connection::open(&v2)
        .unwrap()
        .execute_batch("CREATE TABLE session_message (id TEXT, session_id TEXT, data TEXT);")
        .unwrap();
    let v2 = juggler_adapters::opencode_store::session_ref(&v2, "ses_1");
    assert_eq!(stored_turns::read(&v2, StoredWindow::Last), None);
}

#[test]
fn an_opencode_sessions_turns_come_from_its_1x_store() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("opencode/opencode.db");
    let conn = store(&db, true);
    let user = |id: &str, at: i64, words: &str| {
        add(
            &conn,
            "ses_1",
            id,
            at,
            &serde_json::json!({"role": "user", "time": {"created": at}, "agent": "build",
                "model": {"providerID": "anthropic", "modelID": "m"}}),
            &[
                serde_json::json!({"type": "text", "text": words}),
                serde_json::json!({"type": "text", "text": "<file>", "synthetic": true}),
            ],
        );
    };
    let tool = |tool: &str, input: serde_json::Value, metadata: serde_json::Value| {
        serde_json::json!({"type": "tool", "tool": tool, "callID": "c",
            "state": {"status": "completed", "input": input, "output": "never read",
                      "metadata": metadata, "title": "t", "time": {"start": 15, "end": 16}}})
    };
    user("msg_1", 10, "Rename the helper");
    add(
        &conn,
        "ses_1",
        "msg_2",
        20,
        &serde_json::json!({"role": "assistant", "time": {"created": 20, "completed": 90},
            "modelID": "claude-sonnet", "providerID": "anthropic", "finish": "stop"}),
        &[
            tool(
                "bash",
                serde_json::json!({"command": "npm test", "description": "Run tests"}),
                serde_json::json!({"exit": 1, "description": "Run tests"}),
            ),
            tool(
                "edit",
                serde_json::json!({"filePath": "/w/lib/util.ts", "oldString": "a", "newString": "b"}),
                serde_json::json!({"filediff": {"file": "/w/lib/util.ts", "additions": 3, "deletions": 3}}),
            ),
            tool(
                "bash",
                serde_json::json!({"command": "npm test"}),
                serde_json::json!({"exit": 0}),
            ),
            serde_json::json!({"type": "text", "text": "Renamed the helper; the tests pass."}),
        ],
    );
    drop(conn);
    let reference = juggler_adapters::opencode_store::session_ref(&db, "ses_1");
    let adapter = OpenCodeAdapter::new();
    let read = adapter
        .stored_turns(&reference, StoredWindow::Last)
        .unwrap();
    assert_eq!(
        words(&read),
        [
            (StoredSpeaker::You, "Rename the helper".to_owned()),
            (
                StoredSpeaker::Assistant,
                "[ran \"npm test\" failed] [Edit lib/util.ts] [ran \"npm test\"] Renamed the helper; the tests pass."
                    .to_owned()
            ),
        ]
    );
    let StoredPart::Call(edit) = &read.turns[1].parts[1] else {
        panic!()
    };
    assert_eq!(edit.tool, "edit", "the tool's own name stays");
    assert_eq!(edit.file_path.as_deref(), Some("/w/lib/util.ts"));
    let changes = stored_turns::changes(&reference, None).unwrap().unwrap();
    assert_eq!(changes.lines.map(|l| (l.added, l.removed)), Some((3, 3)));
    assert_eq!(
        stored_turns::read(&reference, StoredWindow::Last),
        Some(read)
    );
}

/// AJ-E1620: a 2.x `OpenCode` store (`session_v2`, `session_message`,
/// `packages/core/src/session/sql.ts` and `packages/schema/src/
/// session-message.ts` at f993a89d), no 1.x tables.
fn v2_store(path: &Path) -> Connection {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let conn = Connection::open(path).unwrap();
    conn.pragma_update(None, "journal_mode", "WAL").unwrap();
    conn.execute_batch(
        "CREATE TABLE session_v2 (id TEXT PRIMARY KEY, directory TEXT NOT NULL, title TEXT,
             time_created INTEGER NOT NULL, time_updated INTEGER NOT NULL);
         CREATE TABLE session_message (id TEXT PRIMARY KEY, session_id TEXT NOT NULL,
             type TEXT NOT NULL, seq INTEGER NOT NULL, time_created INTEGER NOT NULL,
             time_updated INTEGER NOT NULL, data TEXT NOT NULL);
         CREATE UNIQUE INDEX session_message_seq ON session_message(session_id, seq);
         INSERT INTO session_v2 VALUES ('ses_2', '/w', 'Cart', 10, 10);",
    )
    .unwrap();
    conn
}

/// A 2.x row: `type` and `id` in their columns, the rest in `data`.
fn v2_row(conn: &Connection, seq: i64, kind: &str, at: i64, data: &serde_json::Value) {
    conn.execute(
        "INSERT INTO session_message (id, session_id, type, seq, time_created, time_updated, data)
         VALUES (?1, 'ses_2', ?2, ?3, ?4, ?4, ?5)",
        params![format!("msg_{seq}"), kind, seq, at, data.to_string()],
    )
    .unwrap();
}

fn v2_tool(name: &str, state: serde_json::Value, at: i64) -> serde_json::Value {
    serde_json::json!({"type": "tool", "id": format!("call_{name}_{at}"), "name": name,
        "state": state, "time": {"created": at, "ran": at + 1, "completed": at + 5}})
}

fn v2_answer(conn: &Connection, seq: i64, at: i64, content: &[serde_json::Value]) {
    v2_row(
        conn,
        seq,
        "assistant",
        at,
        &serde_json::json!({"agent": "build", "model": {"id": "kimi-k3", "providerID": "opencode-go"},
            "content": content, "finish": "stop", "time": {"created": at, "completed": at + 50}}),
    );
}

/// Two turns: a fix (a failed build, an edit with its lines, a passing
/// test run, a task list, a commit, a write still streaming), then a push.
fn v2_session(db: &Path) -> Connection {
    let conn = v2_store(db);
    v2_row(
        &conn,
        0,
        "user",
        100,
        &serde_json::json!({"text": "Fix the cart total", "time": {"created": 100}}),
    );
    // The engine's own notes: no request, no answer.
    v2_row(
        &conn,
        1,
        "synthetic",
        110,
        &serde_json::json!({"text": "<reminder>", "time": {"created": 110}}),
    );
    v2_answer(
        &conn,
        2,
        200,
        &[
            serde_json::json!({"type": "reasoning", "text": "thinking"}),
            v2_tool(
                "bash",
                serde_json::json!({"status": "error", "input": {"command": "cargo build"},
                    "error": {"type": "ToolError", "message": "exit 101"}}),
                210,
            ),
            v2_tool(
                "edit",
                serde_json::json!({"status": "completed",
                    "input": {"filePath": "/w/src/cart.rs", "oldString": "a", "newString": "b"},
                    "content": [{"type": "text", "text": "never read"}],
                    "metadata": {"filediff": {"additions": 4, "deletions": 1}}}),
                220,
            ),
            v2_tool(
                "bash",
                serde_json::json!({"status": "completed", "input": {"command": "cargo test"},
                    "content": [{"type": "text", "text": "never read"}], "metadata": {"exit": 0}}),
                230,
            ),
            serde_json::json!({"type": "text", "text": "Fixed the cart total."}),
        ],
    );
    v2_answer(
        &conn,
        3,
        300,
        &[
            v2_tool(
                "todowrite",
                serde_json::json!({"status": "completed", "input": {"todos": [
                    {"content": "a", "status": "completed"}, {"content": "b", "status": "pending"}]},
                    "content": [{"type": "text", "text": "ok"}]}),
                310,
            ),
            v2_tool(
                "bash",
                serde_json::json!({"status": "completed",
                    "input": {"command": "git commit -m 'Fix the cart total'"},
                    "content": [{"type": "text", "text": "[main a1b2c3d] Fix the cart total\n 1 file changed\n"}],
                    "metadata": {"exit": 0}}),
                320,
            ),
            v2_tool(
                "write",
                serde_json::json!({"status": "streaming", "input": "{\"filePath\": \"/w/NO"}),
                330,
            ),
        ],
    );
    v2_row(
        &conn,
        4,
        "idle",
        400,
        &serde_json::json!({"outcome": "succeeded", "time": {"created": 400}}),
    );
    v2_row(
        &conn,
        5,
        "user",
        10_000,
        &serde_json::json!({"text": "Push it", "time": {"created": 10_000}}),
    );
    v2_row(
        &conn,
        6,
        "system",
        10_010,
        &serde_json::json!({"text": "update", "time": {"created": 10_010}}),
    );
    v2_answer(
        &conn,
        7,
        10_100,
        &[serde_json::json!({"type": "text", "text": "Pushed."})],
    );
    conn
}

#[test]
fn an_opencode_sessions_turns_come_from_its_2x_store_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("opencode/opencode.db");
    drop(v2_session(&db));
    let before = std::fs::read(&db).unwrap();
    let reference = juggler_adapters::opencode_store::session_ref(&db, "ses_2");
    let adapter = OpenCodeAdapter::new();
    let read = adapter
        .stored_turns(&reference, StoredWindow::Last)
        .unwrap();
    assert_eq!(
        words(&read),
        [
            (StoredSpeaker::You, "Fix the cart total".to_owned()),
            (
                StoredSpeaker::Assistant,
                "[ran \"cargo build\" failed] [Edit src/cart.rs] [ran \"cargo test\"] Fixed the cart total. [updated the task list] [ran \"git commit -m 'Fix the cart total'\"] [Write a file]"
                    .to_owned()
            ),
            (StoredSpeaker::You, "Push it".to_owned()),
            (StoredSpeaker::Assistant, "Pushed.".to_owned()),
        ],
        "the engine's notes, the idle mark and reasoning are no turn's words"
    );
    let keys: Vec<u64> = read.turns.iter().map(|turn| turn.key).collect();
    assert_eq!(keys, [0, 2, 5, 7], "keyed by their first row's seq");
    let calls: Vec<&StoredCall> = read.turns[1]
        .parts
        .iter()
        .filter_map(|part| match part {
            StoredPart::Call(call) => Some(&**call),
            StoredPart::Words(_) | StoredPart::Limit(_) => None,
        })
        .collect();
    assert!(calls[0].failed && calls[0].done, "an error state");
    assert_eq!(calls[1].changed, ["/w/src/cart.rs"]);
    assert_eq!(calls[1].lines.map(|l| (l.added, l.removed)), Some((4, 1)));
    assert!(!calls[2].failed && calls[2].done && !calls[2].outcome_unknown);
    assert_eq!(calls[3].tasks.map(|t| (t.done, t.total)), Some((1, 2)));
    assert_eq!(calls[4].shipped.len(), 1, "the commit, by the one parser");
    assert!(!calls[5].done, "a call still streaming");
    assert_eq!(read.turns[1].model.as_deref(), Some("kimi-k3"));
    assert_eq!(
        read.turns[1].at_ms,
        Some(350),
        "its last answer's completion"
    );
    assert_eq!(read.earlier, None);
    let stamp = adapter.stored_turns_stamp(&reference).unwrap();
    assert_eq!(stamp, read.stamp);
    assert_eq!(
        stored_turns::read(&reference, StoredWindow::Last),
        Some(read.clone())
    );
    let last = stored_turns::changes(&reference, Some(400))
        .unwrap()
        .unwrap();
    assert_eq!(last.names, ["src/cart.rs"]);
    // From and before a turn's key, as a page asks.
    let from = adapter
        .stored_turns(&reference, StoredWindow::From(5))
        .unwrap();
    assert_eq!(from.turns.len(), 2);
    assert_eq!(from.earlier, Some(5));
    let earlier = adapter
        .stored_turns(&reference, StoredWindow::Before(5))
        .unwrap();
    assert_eq!(earlier.turns.len(), 2);
    assert_eq!(earlier.earlier, None);
    assert_eq!(std::fs::read(&db).unwrap(), before, "read-only");

    // The engine settles the streaming call in its row: the count is the
    // same, the stamp moves, and the call reads done.
    let conn = Connection::open(&db).unwrap();
    conn.execute(
        "UPDATE session_message SET time_updated = 20000,
             data = json_set(data, '$.content[2].state', json(?1)) WHERE seq = 3",
        [
            serde_json::json!({"status": "completed", "input": {"filePath": "/w/NOTES.md"},
            "content": [{"type": "text", "text": "ok"}]})
            .to_string(),
        ],
    )
    .unwrap();
    let moved = adapter.stored_turns_stamp(&reference).unwrap();
    assert_eq!(moved.messages, stamp.messages);
    assert_ne!(moved, stamp);
    let read = adapter
        .stored_turns(&reference, StoredWindow::Last)
        .unwrap();
    let StoredPart::Call(write) = read.turns[1].parts.last().unwrap() else {
        panic!()
    };
    assert!(write.done);
    assert_eq!(
        write.changed,
        ["/w/NOTES.md"],
        "a write that doesn't say its lines"
    );
    assert_eq!(write.lines, None);
}

#[test]
fn a_2x_row_in_another_shape_is_refused_whole() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("opencode/opencode.db");
    let reference = juggler_adapters::opencode_store::session_ref(&db, "ses_2");
    // An answer whose parts aren't a list.
    let conn = v2_session(&db);
    v2_row(
        &conn,
        8,
        "assistant",
        700,
        &serde_json::json!({"content": "Pushed.", "time": {"created": 700}}),
    );
    assert_eq!(stored_turns::read(&reference, StoredWindow::Last), None);
    conn.execute("DELETE FROM session_message WHERE seq = 8", [])
        .unwrap();
    assert!(stored_turns::read(&reference, StoredWindow::Last).is_some());
    // A part without its type.
    v2_answer(&conn, 8, 700, &[serde_json::json!({"text": "Pushed."})]);
    assert_eq!(stored_turns::read(&reference, StoredWindow::Last), None);
    conn.execute("DELETE FROM session_message WHERE seq = 8", [])
        .unwrap();
    // A request without its words.
    v2_row(
        &conn,
        8,
        "user",
        700,
        &serde_json::json!({"time": {"created": 700}}),
    );
    assert_eq!(stored_turns::read(&reference, StoredWindow::Last), None);
    // ZCode's fork has no 2.x line: a `session_message` table there is
    // never read.
    let zdb = zcode_db(dir.path());
    drop(v2_store(&zdb));
    let zref = juggler_adapters::zcode_sessions::session_ref(&zdb, "ses_2");
    assert_eq!(stored_turns::read(&zref, StoredWindow::Last), None);
}

/// R6's budget for a store: the newest 600 messages of a long session,
/// not the whole of it, in well under the page's 250 ms.
#[test]
fn a_long_session_is_read_from_its_end_within_the_budget() {
    let dir = tempfile::tempdir().unwrap();
    let db = zcode_db(dir.path());
    let conn = store(&db, true);
    conn.execute_batch("BEGIN").unwrap();
    for n in 0..2_500_i64 {
        let at = n * 10;
        if n % 5 == 0 {
            zuser(&conn, &format!("u{n}"), at, &format!("ask {n}"));
        } else {
            zassistant(
                &conn,
                &format!("a{n}"),
                at,
                "tool-calls",
                &[
                    ztool(
                        "Bash",
                        serde_json::json!({"command": "ls"}),
                        serde_json::json!({}),
                        "completed",
                        at,
                    ),
                    text(&"word ".repeat(200)),
                ],
            );
        }
    }
    conn.execute_batch("COMMIT").unwrap();
    drop(conn);
    let reference = juggler_adapters::zcode_sessions::session_ref(&db, "sess_1");
    let started = Instant::now();
    let read = stored_turns::read(&reference, StoredWindow::Last).unwrap();
    let took = started.elapsed();
    let stamp_started = Instant::now();
    let _ = stored_turns::stamp(&reference).unwrap();
    let stamp_took = stamp_started.elapsed();
    println!(
        "stored read: {took:?} for {} turns; stamp: {stamp_took:?}",
        read.turns.len()
    );
    assert!(read.earlier.is_some());
    assert_eq!(read.turns.len(), 240, "600 messages, every fifth a request");
    assert!(took.as_millis() < 250, "{took:?}");
}

/// AJ-E3708: a todo call's `todos` list in a store is read with the turn,
/// as its count (cancelled items off the list); every other call carries
/// none, and the read changes no byte.
#[test]
fn a_stored_todo_list_is_read_as_its_count() {
    let dir = tempfile::tempdir().unwrap();
    let db = zcode_db(dir.path());
    let conn = store(&db, true);
    zuser(&conn, "m1", 1_000, "Add the export");
    zassistant(
        &conn,
        "m2",
        1_200,
        "stop",
        &[
            ztool(
                "TodoWrite",
                serde_json::json!({"todos": [
                    {"content": "write it", "status": "completed"},
                    {"content": "test it", "status": "in_progress"},
                    {"content": "drop it", "status": "cancelled"},
                    {"content": "doc it", "status": "pending"},
                ]}),
                serde_json::json!({}),
                "completed",
                1_100,
            ),
            ztool(
                "Bash",
                serde_json::json!({"command": "make"}),
                serde_json::json!({"exit": 0}),
                "completed",
                1_150,
            ),
            text("Started the export."),
        ],
    );
    drop(conn);
    let before = std::fs::read(&db).unwrap();
    let reference = juggler_adapters::zcode_sessions::session_ref(&db, "sess_1");
    let read = ZCodeAdapter::new()
        .stored_turns(&reference, StoredWindow::Last)
        .unwrap();
    let tasks: Vec<_> = read.turns[1]
        .parts
        .iter()
        .filter_map(|part| match part {
            StoredPart::Call(call) => Some((call.tool.clone(), call.tasks)),
            StoredPart::Words(_) | StoredPart::Limit(_) => None,
        })
        .collect();
    assert_eq!(
        tasks,
        [
            (
                "TodoWrite".to_owned(),
                Some(juggler_adapter::excerpts::TaskTally { done: 1, total: 3 })
            ),
            ("Bash".to_owned(), None),
        ]
    );
    assert_eq!(std::fs::read(&db).unwrap(), before, "read-only");
}

/// AJ-E3706: what a stored command shipped, from the head of its output,
/// read only for a command that may ship; a failed one ships nothing.
#[test]
fn a_stored_commands_commit_and_pull_request_are_read_from_its_output() {
    use juggler_adapter::shipped::Shipped;
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("opencode/opencode.db");
    let conn = store(&db, true);
    add(
        &conn,
        "ses_1",
        "msg_1",
        10,
        &serde_json::json!({"role": "user", "time": {"created": 10}, "agent": "build"}),
        &[serde_json::json!({"type": "text", "text": "Ship it"})],
    );
    let bash = |command: &str, output: &str, exit: i64| {
        serde_json::json!({"type": "tool", "tool": "bash", "callID": "c",
            "state": {"status": "completed", "input": {"command": command}, "output": output,
                      "metadata": {"exit": exit}, "title": "t", "time": {"start": 15, "end": 16}}})
    };
    add(
        &conn,
        "ses_1",
        "msg_2",
        20,
        &serde_json::json!({"role": "assistant", "time": {"created": 20, "completed": 90},
            "modelID": "m", "providerID": "p", "finish": "stop"}),
        &[
            bash(
                "git commit -m 'Fix the login race'",
                "[feat/export a1b2c3d] Fix the login race\n 1 file changed\n",
                0,
            ),
            bash("git commit -m again", "[feat/export b2c3d4e] again\n", 1),
            bash(
                "gh pr create --title Export --fill",
                "https://github.com/acme/web-app/pull/142\n",
                0,
            ),
            bash(
                "echo '[main 1234567] not a commit'",
                "[main 1234567] not a commit\n",
                0,
            ),
            serde_json::json!({"type": "text", "text": "Opened the pull request."}),
        ],
    );
    drop(conn);
    let reference = juggler_adapters::opencode_store::session_ref(&db, "ses_1");
    let read = OpenCodeAdapter::new()
        .stored_turns(&reference, StoredWindow::Last)
        .unwrap();
    let shipped: Vec<Shipped> = read.turns[1]
        .parts
        .iter()
        .filter_map(|part| match part {
            StoredPart::Call(call) => Some(call.shipped.clone()),
            StoredPart::Words(_) | StoredPart::Limit(_) => None,
        })
        .flatten()
        .collect();
    assert_eq!(shipped.len(), 2, "{shipped:?}");
    assert!(matches!(&shipped[0], Shipped::Commit(c) if c.sha == "a1b2c3d"));
    assert!(
        matches!(&shipped[1], Shipped::PullRequest(pr) if pr.number == 142 && pr.title.as_deref() == Some("Export"))
    );
}
