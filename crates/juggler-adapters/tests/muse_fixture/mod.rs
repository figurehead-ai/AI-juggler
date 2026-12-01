//! Muse Code as it leaves its files (AJ-E1608), for the adapter's tests
//! and the conformance kit: an account's session index, in the schema
//! Muse 1.4.13 wrote in a throwaway home (`sessions` as it created it), and
//! its config folder. Every value is made up.

#![allow(
    clippy::disallowed_methods,
    dead_code,
    reason = "the fixture writes an index as Muse does; each test uses part of it"
)]

use std::path::{Path, PathBuf};

/// Muse 1.4.13's own `sessions` table, as its index holds it.
const SESSIONS: &str = r#"CREATE TABLE sessions (  session_id          TEXT PRIMARY KEY,
  session_stream_id   TEXT NOT NULL,
  session_dir         TEXT NOT NULL,
  session_log_path    TEXT NOT NULL UNIQUE,
  layout              TEXT NOT NULL,
  workspace_root      TEXT,
  workspace_key       TEXT,
  provider_id         TEXT,
  model_id            TEXT,
  git_branch          TEXT,
  title               TEXT NOT NULL,
  effective_long_title TEXT,
  title_provenance TEXT CHECK(title_provenance IN ('generated','manual')),
  title_name_fingerprint TEXT,
  title_source_fingerprint TEXT,
  first_user_prompt   TEXT,
  search_text         TEXT NOT NULL,
  created_at_us       INTEGER,
  updated_at_us       INTEGER,
  prompt_count        INTEGER NOT NULL DEFAULT 0,
  status              TEXT NOT NULL,
  status_rank         INTEGER NOT NULL,
  source_fingerprint  TEXT,
  indexed_at_us       INTEGER NOT NULL,
  latest_segment_terminated INTEGER NOT NULL DEFAULT 0,
  session_name        TEXT,
  session_name_revision INTEGER CHECK(session_name_revision >= 0),
  session_name_description_dependency TEXT,
  logged_session_name TEXT,
  logged_session_name_revision INTEGER CHECK(logged_session_name_revision >= 0),
  -- 1 while the logged name is the old store name seeded at upgrade, until a derivation replaces it.
  logged_session_name_seeded INTEGER,
  msp_created_at_us   INTEGER,
  msp_updated_at_us   INTEGER,
  msp_last_activity_at_us INTEGER,
  msp_order_key_us    INTEGER,
  msp_turn_count      INTEGER,
  msp_fork_source_session_id TEXT,
  msp_fork_cut_cursor TEXT,
  msp_fork_cut_explicit INTEGER,
  msp_fork_command_id TEXT,
  msp_provider_id     TEXT,
  msp_model_id        TEXT,
  msp_title           TEXT,
  msp_first_user_prompt TEXT,
  msp_branch          TEXT,
  msp_source_fingerprint TEXT,
  msp_kind            TEXT,
  msp_parent_session_id TEXT,
  msp_created_by_client_name TEXT,
  msp_created_by_client_version TEXT,
  CHECK ((effective_long_title IS NULL) = (title_provenance IS NULL)),
  CHECK (effective_long_title IS NULL OR title_provenance='generated' OR title_name_fingerprint IS NOT NULL),
  CHECK ((session_name IS NULL) = (session_name_revision IS NULL)),
  CHECK ((logged_session_name IS NULL) = (logged_session_name_revision IS NULL)));"#;

/// The account's data folder (`<account>/.local/share/muse`), or the
/// user's own when `state_dir` is `~/.config/muse`.
pub fn data(state_dir: &Path) -> PathBuf {
    juggler_adapters::muse::data_of(state_dir)
}

/// The account's index.
pub fn index(state_dir: &Path) -> PathBuf {
    juggler_adapters::muse_sessions::index_of(&data(state_dir))
}

/// The index, made as Muse makes it (schema version `version`).
pub fn create_with(state_dir: &Path, version: &str) -> rusqlite::Connection {
    let path = index(state_dir);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.execute_batch("PRAGMA journal_mode = WAL;").unwrap();
    let sessions = SESSIONS.replacen(
        "CREATE TABLE sessions",
        "CREATE TABLE IF NOT EXISTS sessions",
        1,
    );
    conn.execute_batch(&format!(
        "CREATE TABLE IF NOT EXISTS schema_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL); {sessions}"
    ))
    .unwrap();
    conn.execute(
        "INSERT OR REPLACE INTO schema_meta VALUES ('schema_version', ?1)",
        [version],
    )
    .unwrap();
    conn
}

/// The index in the schema read (version 1).
pub fn create(state_dir: &Path) -> rusqlite::Connection {
    create_with(state_dir, "1")
}

/// Adds root session `id`, run in `cwd`, created now, as Muse lists it.
pub fn add_session(state_dir: &Path, id: &str, cwd: &Path, title: &str) {
    add_session_at(state_dir, id, cwd, title, now_us(), None);
}

/// Adds session `id` created at `created_us`; `parent` makes it a
/// sub-agent's.
pub fn add_session_at(
    state_dir: &Path,
    id: &str,
    cwd: &Path,
    title: &str,
    created_us: i64,
    parent: Option<&str>,
) {
    let conn = create(state_dir);
    let log = log_path(state_dir, id);
    // AJ-E1616: a session has its log, one turn in it, as Muse writes one.
    if !log.exists() {
        write_log(state_dir, id, &one_turn(id, created_us));
    }
    conn.execute(
        "INSERT INTO sessions (session_id, session_stream_id, session_dir, session_log_path, layout,
             workspace_root, title, first_user_prompt, search_text, created_at_us, updated_at_us,
             prompt_count, status, status_rank, indexed_at_us, msp_kind, msp_parent_session_id)
         VALUES (?1, ?1, ?2, ?3, 'session_jsonl', ?4, ?5, ?5, ?5, ?6, ?6, 1, 'valid', 0, ?6, ?7, ?8)",
        rusqlite::params![
            id,
            log.parent().unwrap().to_string_lossy(),
            log.to_string_lossy(),
            cwd.to_string_lossy(),
            title,
            created_us,
            parent.map(|_| "subagent"),
            parent,
        ],
    )
    .unwrap();
}

/// Now, in epoch µs.
pub fn now_us() -> i64 {
    i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_micros(),
    )
    .unwrap()
}

/// Session `id`'s log (`<data>/sessions/YYYY/MM/DD/<id>/session.jsonl`).
pub fn log_path(state_dir: &Path, id: &str) -> PathBuf {
    data(state_dir).join(format!("sessions/2026/11/13/{id}/session.jsonl"))
}

/// Writes session `id`'s log: `lines`, each ended by a newline.
pub fn write_log(state_dir: &Path, id: &str, lines: &[String]) {
    let path = log_path(state_dir, id);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        &path,
        lines
            .iter()
            .map(|line| format!("{line}\n"))
            .collect::<String>(),
    )
    .unwrap();
}

/// Appends `lines` to session `id`'s log.
pub fn append_log(state_dir: &Path, id: &str, lines: &[String]) {
    use std::io::Write as _;
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(log_path(state_dir, id))
        .unwrap();
    for line in lines {
        writeln!(file, "{line}").unwrap();
    }
}

// AJ-E1616: Muse Code's log records, in the envelope Muse 1.4.25 wrote in
// a throwaway home (`logs/echo-two-turns-1.4.25.jsonl`, its own lines) and,
// for the calls, results and edits an echo turn makes none of, the key
// names of `docs/research/tool-turn-history.md` § Muse Code and the
// binary's own record types (`ToolCall`, `ToolResultBatchEntry`,
// `ToolOutputRef`, `ToolPatchSummary`). Every value is made up.

/// The run every fixture record is under.
pub const RUN: &str = "01a2f000-0000-7000-8000-0000000000r1";

/// One envelope.
pub fn envelope(
    session: &str,
    seq: u64,
    at_us: i64,
    payload_type: &str,
    version: i64,
    payload: serde_json::Value,
) -> String {
    serde_json::json!({
        "schema_version": 1,
        "id": format!("01a2f000-0000-7000-8000-{seq:012}"),
        "stream": {"kind": "session", "id": session},
        "sequence": seq,
        "recorded_at": at_us,
        "record_type": "event",
        "durability": "durable",
        "causation_id": null,
        "payload_type": payload_type,
        "payload_schema_version": version,
        "payload": payload,
    })
    .to_string()
}

/// A request on `surface` of kind `kind` (`main` and `chat`: the user's).
pub fn request_as(
    session: &str,
    seq: u64,
    at_us: i64,
    surface: &str,
    kind: &str,
    words: &str,
) -> String {
    envelope(
        session,
        seq,
        at_us,
        "runtime.user_intent.accepted",
        1,
        serde_json::json!({
            "intent_id": format!("01a2f000-0000-7000-8000-i{seq:011}"),
            "source_session_id": session,
            "surface": surface,
            "semantic_kind": {"kind": kind},
            "refill_blocks": [{"kind": "text", "text": words}],
            "model_messages": [{"content": [{"kind": "text", "text": words}]}],
            "bindings": [],
            "delivery_policy": "session_current",
            "wake_policy": "start_once",
        }),
    )
}

/// The user's request.
pub fn request(session: &str, seq: u64, at_us: i64, words: &str) -> String {
    request_as(session, seq, at_us, "main", "chat", words)
}

/// A run's event under `runtime.session` (schema `version`).
pub fn run_event_v(
    session: &str,
    seq: u64,
    at_us: i64,
    version: i64,
    event: serde_json::Value,
) -> String {
    envelope(
        session,
        seq,
        at_us,
        "runtime.session",
        version,
        serde_json::json!({
            "kind": "run",
            "run_id": RUN,
            "event": event,
            "source_run_record_id": format!("01a2f000-0000-7000-8000-s{seq:011}"),
            "source_run_record_sequence": seq,
        }),
    )
}

/// A run's event, schema 1.
pub fn run_event(session: &str, seq: u64, at_us: i64, event: serde_json::Value) -> String {
    run_event_v(session, seq, at_us, 1, event)
}

/// A task's event (a tool's), schema 1.
pub fn task_event(session: &str, seq: u64, at_us: i64, event: serde_json::Value) -> String {
    envelope(
        session,
        seq,
        at_us,
        "runtime.session",
        1,
        serde_json::json!({
            "kind": "task",
            "run_id": RUN,
            "task_id": format!("01a2f000-0000-7000-8000-t{seq:011}"),
            "event": event,
        }),
    )
}

/// The agent's words.
pub fn reply(session: &str, seq: u64, at_us: i64, words: &str) -> String {
    run_event(
        session,
        seq,
        at_us,
        serde_json::json!({"kind": "assistant_message_committed",
            "message_id": format!("m{seq}"), "response_id": format!("r{seq}"), "text": words}),
    )
}

/// Calls `(id, tool, args)`, their args as Muse keeps them (a JSON text).
pub fn calls(
    session: &str,
    seq: u64,
    at_us: i64,
    made: &[(&str, &str, serde_json::Value)],
) -> String {
    let tool_calls: Vec<serde_json::Value> = made
        .iter()
        .map(|(id, name, args)| {
            serde_json::json!({"id": id, "call_id": id, "name": name, "args": args.to_string()})
        })
        .collect();
    run_event(
        session,
        seq,
        at_us,
        serde_json::json!({"kind": "assistant_tool_calls_committed", "tool_calls": tool_calls,
            "tool_presentations": []}),
    )
}

/// The results of calls `ids` (their text made up and never read).
pub fn results(session: &str, seq: u64, at_us: i64, ids: &[&str]) -> String {
    let results: Vec<serde_json::Value> = ids
        .iter()
        .enumerate()
        .map(|(n, id)| {
            serde_json::json!({"tool_call_id": id, "tool_call_index": n,
            "text": "{\"made_up\": \"never read\"}"})
        })
        .collect();
    run_event(
        session,
        seq,
        at_us,
        serde_json::json!({"kind": "tool_result_batch_committed",
            "batch_id": format!("b{seq}"), "results": results, "last_primary": null}),
    )
}

/// Call `id`'s patch kept beside the log, with its summary.
pub fn patch_ref(
    session: &str,
    seq: u64,
    at_us: i64,
    id: &str,
    files: u64,
    added: u64,
    removed: u64,
) -> String {
    task_event(
        session,
        seq,
        at_us,
        serde_json::json!({"kind": "tool_output_ref", "availability": "available",
            "output_ref": {"id": format!("o{seq}"), "kind": "tool_patch", "uri": null,
                "media_type": "application/json", "byte_len": 412, "digest": "sha256:00",
                "path": format!("/made/up/{id}-tool_patch.json"),
                "patch_summary": {"files": files, "added": added, "removed": removed}}}),
    )
}

/// The turn's end.
pub fn terminal(session: &str, seq: u64, at_us: i64) -> String {
    run_event(
        session,
        seq,
        at_us,
        serde_json::json!({"kind": "terminal", "terminal": "completed", "reason": null,
            "turn_duration_ms": 1800, "time_to_first_token_ms": 70, "eot_gate_ms": 60}),
    )
}

/// A one-turn log: a request answered in words.
pub fn one_turn(session: &str, at_us: i64) -> Vec<String> {
    vec![
        request(session, 1, at_us, "Say hello"),
        reply(session, 2, at_us + 1_000_000, "Hello."),
        terminal(session, 3, at_us + 1_100_000),
    ]
}

/// A config folder's settings and skill, as Muse keeps them.
pub fn settings(config: &Path) {
    std::fs::create_dir_all(config.join("skills/release")).unwrap();
    std::fs::write(config.join("skills/release/SKILL.md"), "# Release\n").unwrap();
    std::fs::write(
        config.join("settings.json"),
        r#"{"schema_version": 1, "mcp_servers": {"files": {"transport": "stdio", "command": "npx", "args": ["files-mcp"]}}}"#,
    )
    .unwrap();
}

/// A sign-in record holding `canary` (Muse's own is a pointer to its
/// Keychain item; this one is made up).
pub fn sign_in(config: &Path, canary: &str) {
    std::fs::create_dir_all(config).unwrap();
    std::fs::write(
        config.join("auth.json"),
        format!(r#"{{"backend":"keychain","note":"{canary}"}}"#),
    )
    .unwrap();
}
