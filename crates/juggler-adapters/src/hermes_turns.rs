//! AJ-E1619: Hermes Agent's turns from its store, read only, for the
//! feed's posts, the turn review and the AI summary
//! ([`juggler_adapter::ToolTranscripts::stored_turns`]).
//!
//! **Where.** A session's link is `<HERMES_HOME>/state.db#<id>`
//! ([`crate::hermes_sessions::session_ref`]); a link is Hermes' only when
//! its store passes [`crate::hermes_sessions::format_check`].
//!
//! **The rows read**, from Hermes' MIT source at 422ad186
//! (`hermes_state_common.py`'s `SCHEMA_SQL`, schema 33;
//! `hermes_state_messages.py`'s `append_message`; the results of
//! `tools/terminal_tool_result.py`, `tools/file_tools.py`,
//! `tools/todo_tool.py`). Hermes isn't installed on this Mac, so the
//! sign-in sitting confirms them on a lab session (AJ-E1612, after the
//! install). A `messages` row per message, its key its `id` (it only
//! grows); only `active` rows (an archived, rewound or compacted one isn't
//! the conversation now), and never a compaction summary:
//!
//! - a request: a `user` row's `content` (text, or `"\0json:"` and a list
//!   of parts whose `text` parts are read);
//! - an answer: an `assistant` row's `content`, and its `tool_calls` (a
//!   JSON list, `[{id, function: {name, arguments}}]`);
//! - a result: a `tool` row, joined by `tool_call_id`, its `content` the
//!   tool's JSON: the terminal's `{output, exit_code, error}`, a patch's
//!   `{success, diff, files_modified, error}`, a write's `{files_modified,
//!   error}`.
//!
//! A row of another role (`system`, `session_meta`) passes; an answer whose
//! `tool_calls` isn't a list of calls with their ids and names, or a store
//! without these columns, refuses the read whole.
//!
//! **What a call says.** Failed when its result's `exit_code` isn't 0, its
//! `error` is set or its `success` is false; a command whose result gives
//! no exit is of unknown outcome. A patch changed its `files_modified`
//! with the lines its unified `diff` adds and removes; a write changed its
//! files, files only. A `todo_list` call that replaces the list (not a
//! `merge`) is its count. A command's output (its result's `output`, the
//! head only) goes to the one parser for what it shipped.
//!
//! **Bounded and read-only.** Through `common::sqlite::open_tool_store`,
//! one read transaction, the newest [`STORED_MESSAGES_MAX`] rows at most,
//! only the columns a turn needs (a result's whole text is parsed, never
//! kept: only its exit, error, files, diff counts and an output's head).

use std::collections::HashMap;
use std::path::Path;

use juggler_adapter::excerpts::TaskTally;
use juggler_adapter::stored_turns::{
    STORED_MESSAGES_MAX, STORED_TEXT_CHARS, StoreStamp, StoredCall, StoredPart, StoredSpeaker,
    StoredTurn, StoredTurns, StoredWindow, store_parts,
};
use juggler_adapter::subagents::LinesChanged;
use rusqlite::{Connection, OptionalExtension};
use serde_json::Value;

use crate::common::store_turns::{end_of, input};
use crate::stored_turns::TurnStore;

/// The `messages` columns read.
const COLUMNS: &[&str] = &[
    "id",
    "session_id",
    "role",
    "content",
    "tool_call_id",
    "tool_calls",
    "timestamp",
    "active",
    "_compressed_summary",
];

/// What starts a `content` Hermes stored as JSON (a list of parts).
const JSON_PREFIX: &str = "\u{0}json:";

/// The most characters of a command's output read for what it shipped.
const OUTPUT_HEAD: usize = 2_048;

/// Hermes' store, as the shared reader reaches it.
#[derive(Debug)]
pub struct HermesStore;

/// The one instance the shared reader and the adapter answer with.
pub static TURNS: HermesStore = HermesStore;

/// The rows a read may take: active, not a compaction summary.
const LIVE: &str = "session_id = ?1 AND active = 1 AND _compressed_summary = 0";

impl HermesStore {
    fn open(reference: &Path) -> Option<(Connection, String)> {
        let (store, id) = store_parts(reference, crate::hermes_sessions::STORE_FILE)?;
        let conn = crate::common::sqlite::open_tool_store(&store, "Hermes Agent").ok()?;
        crate::hermes_sessions::format_check(&conn).ok()?;
        let have: Vec<String> = conn
            .prepare("SELECT name FROM pragma_table_info('messages')")
            .ok()?
            .query_map([], |row| row.get(0))
            .ok()?
            .filter_map(Result::ok)
            .collect();
        COLUMNS
            .iter()
            .all(|column| have.iter().any(|name| name == column))
            .then_some((conn, id))
    }
}

fn stamp_in(conn: &Connection, id: &str) -> Option<StoreStamp> {
    conn.query_row(
        &format!(
            "SELECT COUNT(*), COALESCE(MAX(timestamp), 0), COALESCE(MAX(id), 0)
             FROM messages WHERE {LIVE}"
        ),
        [id],
        |row| {
            Ok(StoreStamp {
                messages: u64::try_from(row.get::<_, i64>(0)?).unwrap_or_default(),
                changed_ms: ms(row.get(1)?),
                parts: u64::try_from(row.get::<_, i64>(2)?).unwrap_or_default(),
            })
        },
    )
    .ok()
}

/// Seconds (Hermes' REAL epoch) as epoch milliseconds.
#[allow(
    clippy::cast_possible_truncation,
    reason = "an epoch in ms fits an i64 for any date Hermes writes"
)]
fn ms(seconds: f64) -> i64 {
    (seconds * 1_000.0).round() as i64
}

impl TurnStore for HermesStore {
    fn owns(&self, reference: &Path) -> bool {
        store_parts(reference, crate::hermes_sessions::STORE_FILE).is_some()
            && Self::open(reference).is_some()
    }

    fn stamp(&self, reference: &Path) -> Option<StoreStamp> {
        let (conn, id) = Self::open(reference)?;
        stamp_in(&conn, &id)
    }

    fn read(&self, reference: &Path, window: StoredWindow) -> Option<StoredTurns> {
        let (conn, id) = Self::open(reference)?;
        conn.execute_batch("BEGIN DEFERRED").ok()?;
        let read = read_in(&conn, &id, window);
        let _ = conn.execute_batch("COMMIT");
        read
    }
}

/// One row, as read.
struct Row {
    id: i64,
    role: String,
    content: Option<String>,
    tool_call_id: Option<String>,
    tool_calls: Option<String>,
    at_ms: i64,
}

fn read_in(conn: &Connection, id: &str, window: StoredWindow) -> Option<StoredTurns> {
    let stamp = stamp_in(conn, id)?;
    let max = i64::try_from(STORED_MESSAGES_MAX).unwrap_or(i64::MAX);
    let earlier_than = |row: i64| -> Option<bool> {
        conn.query_row(
            &format!("SELECT EXISTS(SELECT 1 FROM messages WHERE {LIVE} AND id < ?2)"),
            rusqlite::params![id, row],
            |r| r.get(0),
        )
        .ok()
    };
    let (start, before) = match window {
        StoredWindow::From(key) => (i64::try_from(key).unwrap_or(i64::MAX), i64::MAX),
        StoredWindow::Last | StoredWindow::Before(_) => {
            let before = match window {
                StoredWindow::Before(key) => i64::try_from(key).unwrap_or(i64::MAX),
                _ => i64::MAX,
            };
            let start: Option<i64> = conn
                .query_row(
                    &format!(
                        "SELECT id FROM messages WHERE {LIVE} AND id < ?2
                         ORDER BY id DESC LIMIT 1 OFFSET ?3"
                    ),
                    rusqlite::params![id, before, max - 1],
                    |row| row.get(0),
                )
                .optional()
                .ok()?;
            (start.unwrap_or(i64::MIN), before)
        }
    };
    let mut stmt = conn
        .prepare(&format!(
            "SELECT id, role, content, tool_call_id, tool_calls, timestamp
             FROM messages WHERE {LIVE} AND id >= ?2 AND id < ?3 ORDER BY id"
        ))
        .ok()?;
    let mut rows: Vec<Row> = stmt
        .query_map(rusqlite::params![id, start, before], |row| {
            Ok(Row {
                id: row.get(0)?,
                role: row.get(1)?,
                content: row.get(2)?,
                tool_call_id: row.get(3)?,
                tool_calls: row.get(4)?,
                at_ms: ms(row.get(5)?),
            })
        })
        .ok()?
        .collect::<Result<_, _>>()
        .ok()?;
    let over = rows.len().saturating_sub(STORED_MESSAGES_MAX);
    rows.drain(..over);
    let first = rows.first().map(|row| row.id);
    let earlier = match first {
        Some(first) if earlier_than(first)? => u64::try_from(first).ok(),
        _ => None,
    };
    Some(StoredTurns {
        stamp,
        turns: turns_of(&rows)?,
        earlier,
    })
}

/// A `content`'s words: its text, or the `text` parts of the list Hermes
/// stored as JSON.
fn words_of(content: Option<&str>) -> String {
    let Some(content) = content else {
        return String::new();
    };
    match content.strip_prefix(JSON_PREFIX) {
        Some(json) => serde_json::from_str::<Value>(json)
            .ok()
            .and_then(|value| match value {
                Value::String(text) => Some(text),
                Value::Array(parts) => Some(
                    parts
                        .iter()
                        .filter(|part| part.get("type").and_then(Value::as_str) == Some("text"))
                        .filter_map(|part| part.get("text").and_then(Value::as_str))
                        .collect::<Vec<_>>()
                        .join("\n\n"),
                ),
                _ => None,
            })
            .unwrap_or_default(),
        None => content.to_owned(),
    }
    .trim()
    .to_owned()
}

/// A call's name and arguments; `None` when it isn't in the shape read.
fn call_parts(call: &Value) -> Option<(String, String, serde_json::Map<String, Value>)> {
    let id = call.get("id")?.as_str()?.to_owned();
    let function = call.get("function")?;
    let name = function.get("name")?.as_str()?.to_owned();
    let args = match function.get("arguments") {
        Some(Value::String(json)) => serde_json::from_str::<Value>(json)
            .ok()
            .and_then(|value| value.as_object().cloned())
            .unwrap_or_default(),
        Some(Value::Object(map)) => map.clone(),
        _ => serde_json::Map::new(),
    };
    Some((id, name, args))
}

/// The name the tool summary knows a Hermes tool by.
fn canonical(tool: &str) -> &str {
    match tool {
        "terminal" => "Bash",
        "read_file" => "Read",
        "write_file" => "Write",
        "patch" => "Edit",
        "search_files" => "Grep",
        "web_search" => "WebSearch",
        "web_extract" => "WebFetch",
        "todo_list" | "todo" => "TodoWrite",
        "delegate_task" => "Task",
        other => other,
    }
}

/// A `todo_list` call's count: only one that replaces the list.
pub(crate) fn todo_tally(tool: &str, args: &Value) -> Option<TaskTally> {
    let replaces = !args.get("merge").and_then(Value::as_bool).unwrap_or(false);
    (matches!(tool, "todo_list" | "todo") && replaces)
        .then(|| crate::task_lists::tally("TodoWrite", args))
        .flatten()
}

fn call_of(name: &str, args: &serde_json::Map<String, Value>, at_ms: i64) -> StoredCall {
    let canonical = canonical(name);
    let get = |keys: &[&str]| {
        input(
            keys.iter()
                .find_map(|key| args.get(*key).and_then(Value::as_str))
                .map(str::to_owned),
        )
    };
    let file = matches!(canonical, "Read" | "Write" | "Edit")
        .then(|| get(&["path", "file_path"]))
        .flatten();
    let fields = [
        ("command", get(&["command"])),
        ("description", get(&["description"])),
        ("file_path", file),
        (
            "path",
            if canonical == "Grep" {
                get(&["path"])
            } else {
                None
            },
        ),
        (
            "pattern",
            get(&["pattern", "query"]).filter(|_| canonical == "Grep"),
        ),
        (
            "query",
            get(&["query"]).filter(|_| canonical == "WebSearch"),
        ),
        ("url", get(&["url"])),
    ];
    let json: serde_json::Map<String, Value> = fields
        .iter()
        .filter_map(|(key, value)| Some(((*key).to_owned(), Value::from(value.clone()?))))
        .collect();
    let line = crate::tool_summary::summarize(canonical, &Value::Object(json));
    let [command, description, file_path, path, pattern, query, _] = fields.map(|(_, value)| value);
    StoredCall {
        tool: name.to_owned(),
        line,
        description,
        command,
        file_path,
        path,
        pattern,
        query,
        subagent_type: None,
        at_ms: Some(at_ms),
        tasks: todo_tally(name, &Value::Object(args.clone())),
        ..StoredCall::default()
    }
}

/// The lines a unified diff adds and removes.
fn diff_lines(diff: &str) -> LinesChanged {
    let mut lines = LinesChanged::default();
    for line in diff.lines() {
        if line.starts_with("+++") || line.starts_with("---") {
            continue;
        }
        if line.starts_with('+') {
            lines.added += 1;
        } else if line.starts_with('-') {
            lines.removed += 1;
        }
    }
    lines
}

/// A result on its call (see the module docs).
fn settle(call: &mut StoredCall, content: Option<&str>) {
    call.done = true;
    let result: Option<Value> = content.and_then(|text| serde_json::from_str(text).ok());
    let field = |key: &str| result.as_ref().and_then(|value| value.get(key));
    let exit = field("exit_code").and_then(Value::as_i64);
    let error = field("error").is_some_and(|error| !error.is_null());
    let unsuccessful = field("success").and_then(Value::as_bool) == Some(false);
    call.failed = exit.is_some_and(|code| code != 0) || error || unsuccessful;
    if call.failed {
        return;
    }
    call.outcome_unknown = call.command.is_some() && exit.is_none();
    let files: Vec<String> = field("files_modified")
        .and_then(Value::as_array)
        .map(|files| {
            files
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    if !files.is_empty() {
        call.lines = field("diff")
            .and_then(Value::as_str)
            .filter(|_| files.len() == 1)
            .map(diff_lines);
        call.changed = files;
    }
    if let (Some(command), Some(output)) = (&call.command, field("output").and_then(Value::as_str))
    {
        let head: String = output.chars().take(OUTPUT_HEAD).collect();
        call.shipped = crate::common::shipped::parse(command, exit, &head);
    }
}

/// Rows to turns: a request is a turn of yours; the answers and results
/// after it, up to the next, one turn of the agent's. `None` when an
/// answer's calls aren't in the shape read.
fn turns_of(rows: &[Row]) -> Option<Vec<StoredTurn>> {
    let mut turns: Vec<StoredTurn> = Vec::new();
    let mut calls: HashMap<String, (usize, usize)> = HashMap::new();
    for row in rows {
        let key = u64::try_from(row.id).unwrap_or_default();
        match row.role.as_str() {
            "user" => {
                let words = words_of(row.content.as_deref());
                if !words.is_empty() {
                    turns.push(StoredTurn {
                        key,
                        speaker: StoredSpeaker::You,
                        at_ms: Some(row.at_ms),
                        model: None,
                        parts: vec![StoredPart::Words(end_of(&words, STORED_TEXT_CHARS))],
                    });
                }
            }
            "assistant" => {
                let made: Vec<Value> = match row.tool_calls.as_deref() {
                    None => Vec::new(),
                    Some(json) => match serde_json::from_str::<Value>(json).ok()? {
                        Value::Array(calls) => calls,
                        Value::Null => Vec::new(),
                        _ => return None,
                    },
                };
                if turns
                    .last()
                    .is_none_or(|turn| turn.speaker != StoredSpeaker::Assistant)
                {
                    turns.push(StoredTurn {
                        key,
                        speaker: StoredSpeaker::Assistant,
                        at_ms: Some(row.at_ms),
                        model: None,
                        parts: Vec::new(),
                    });
                }
                let index = turns.len() - 1;
                let turn = &mut turns[index];
                turn.at_ms = Some(row.at_ms);
                let words = words_of(row.content.as_deref());
                if !words.is_empty() {
                    turn.parts
                        .push(StoredPart::Words(end_of(&words, STORED_TEXT_CHARS)));
                }
                for call in &made {
                    let (id, name, args) = call_parts(call)?;
                    calls.insert(id, (index, turn.parts.len()));
                    turn.parts
                        .push(StoredPart::Call(Box::new(call_of(&name, &args, row.at_ms))));
                }
            }
            "tool" => {
                if let Some((turn, part)) = row
                    .tool_call_id
                    .as_deref()
                    .and_then(|id| calls.get(id).copied())
                {
                    if let Some(StoredPart::Call(call)) = turns[turn].parts.get_mut(part) {
                        settle(call, row.content.as_deref());
                    }
                    if let Some(last) = turns
                        .last_mut()
                        .filter(|last| last.speaker == StoredSpeaker::Assistant)
                    {
                        last.at_ms = Some(last.at_ms.map_or(row.at_ms, |was| was.max(row.at_ms)));
                    }
                }
            }
            // The engine's own rows (`system`, `session_meta`).
            _ => {}
        }
    }
    Some(turns)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_json_content_reads_its_text_parts_and_a_diff_its_lines() {
        assert_eq!(words_of(Some("  hi ")), "hi");
        let json = format!(
            "{JSON_PREFIX}{}",
            serde_json::json!([{"type": "text", "text": "look"}, {"type": "image_url"}])
        );
        assert_eq!(words_of(Some(&json)), "look");
        let lines = diff_lines("--- a/x\n+++ b/x\n@@ -1 +1,2 @@\n-a\n+b\n+c\n");
        assert_eq!((lines.added, lines.removed), (2, 1));
        assert!(!TURNS.owns(Path::new("/h/.hermes/state.db#s1")), "no store");
        assert!(!TURNS.owns(Path::new("/h/.hermes/other.db#s1")));
    }
}
