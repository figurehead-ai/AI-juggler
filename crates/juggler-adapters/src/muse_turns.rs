//! AJ-E1616: Muse Code's turns from its own session logs, read only, for
//! the feed's posts, the turn review and the AI summary
//! ([`juggler_adapter::ToolTranscripts::stored_turns`]).
//!
//! **Where.** A session's link is `<data>/session-index.db#<id>`
//! ([`crate::muse_sessions::session_ref`]). The index row's
//! `session_log_path` names its log, `<data>/sessions/YYYY/MM/DD/<id>/
//! session.jsonl`; a path outside `<data>/sessions` is never opened. The
//! log is append-only, so a turn's key is the byte offset of its first
//! record, the same in every read.
//!
//! **The records read.** Every line is an envelope (`schema_version` 1,
//! `sequence`, `recorded_at` in epoch µs, `record_type`, `payload_type`,
//! `payload_schema_version`, `payload`, …), or a `retained_frame` (frame
//! schema 1) whose `children` carry envelopes as `record_json`. Read on
//! Muse Code 1.4.25's own log, written in a throwaway home by `muse serve
//! --provider echo` (`tests/muse_fixture/logs/`), and in the key names
//! and counts of `docs/research/tool-turn-history.md` § Muse Code:
//!
//! - a request: `runtime.user_intent.accepted` (payload 1), the user's
//!   when its `surface` is `main` and its `semantic_kind.kind` is `chat`,
//!   its words the text blocks of `model_messages[].content`;
//! - under `runtime.session` (payload 1), by `payload.event.kind`: a reply
//!   (`assistant_message_committed`, its `text`), calls
//!   (`assistant_tool_calls_committed`, `tool_calls[] {id, call_id, name,
//!   args}`), their results (`tool_result_batch_committed`, `results[]
//!   {tool_call_id}`, joined by id; a result's text is never read), an
//!   edit's lines (`tool_output_ref`, `output_ref.patch_summary {files,
//!   added, removed}`, joined to its call by id or by its patch file's
//!   name, `<call id>-tool_patch.json`) and the turn's end (`terminal`).
//!
//! A record of a kind read in another schema version, an envelope of
//! another schema, or a line that isn't JSON refuses the read whole;
//! records of the kinds not read pass whatever their version.
//!
//! **A command's exit.** Muse keeps it inside the result's free text, not
//! in a field (R2), and that text's shape isn't settled; so no Muse call
//! is called failed, and each finished one's outcome is unknown
//! ([`StoredCall::outcome_unknown`]): a test run reads as neither passed
//! nor failed.
//!
//! **Bounded and read-only.** The index through `open_tool_store`; the log
//! opened read-only and read from its end in [`CHUNK`]s, up to
//! [`STORED_MESSAGES_MAX`] requests, replies and call batches and
//! [`READ_BYTES_MAX`] bytes; a line still being written (no newline yet)
//! is left for the next read.

use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use juggler_adapter::stored_turns::{
    STORED_MESSAGES_MAX, STORED_TEXT_CHARS, StoreStamp, StoredCall, StoredPart, StoredSpeaker,
    StoredTurn, StoredTurns, StoredWindow, store_parts,
};
use juggler_adapter::subagents::LinesChanged;
use serde_json::Value;

use crate::common::store_turns::{end_of, input};
use crate::stored_turns::TurnStore;

/// The envelope schema read.
pub const ENVELOPE_SCHEMA: i64 = 1;

/// The payload schema of every record kind read.
pub const PAYLOAD_SCHEMA: i64 = 1;

/// The retained frame schema read.
pub const FRAME_SCHEMA: i64 = 1;

/// The most bytes one read takes from a log's end.
pub const READ_BYTES_MAX: u64 = 32 * 1024 * 1024;

/// How much of a log one step back reads.
pub const CHUNK: u64 = 1024 * 1024;

/// The session log's file name.
pub const LOG_FILE: &str = "session.jsonl";

/// The record kinds under `runtime.session` that are read.
const READ_EVENTS: &[&str] = &[
    "assistant_message_committed",
    "assistant_tool_calls_committed",
    "tool_result_batch_committed",
    "tool_output_ref",
    "terminal",
];

/// The lines a window counts toward [`STORED_MESSAGES_MAX`]: requests,
/// replies and call batches (a cheap look at the bytes; the line is
/// parsed after).
const COUNTED: &[&[u8]] = &[
    b"\"runtime.user_intent.accepted\"",
    b"\"assistant_message_committed\"",
    b"\"assistant_tool_calls_committed\"",
];

/// Muse Code's logs, as the shared reader reaches them.
#[derive(Debug)]
pub struct MuseLogs;

/// The one instance the shared reader and the adapter answer with.
pub static TURNS: MuseLogs = MuseLogs;

impl MuseLogs {
    /// The index and session a link names, when it is one of Muse's
    /// (`…/muse/session-index.db#<id>`).
    #[must_use]
    pub fn parts(&self, reference: &Path) -> Option<(PathBuf, String)> {
        let (index, id) = store_parts(reference, crate::muse_sessions::INDEX_FILE)?;
        let in_muse = index
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|name| name == "muse");
        (in_muse && index.file_name()? == crate::muse_sessions::INDEX_FILE).then_some((index, id))
    }

    /// The session's log, from its index row; `None` when the index can't
    /// be read in the format known, the session isn't listed, or its log
    /// isn't a `session.jsonl` file inside `<data>/sessions`.
    #[must_use]
    pub fn log_of(&self, reference: &Path) -> Option<PathBuf> {
        let (index, id) = self.parts(reference)?;
        let conn = crate::common::sqlite::open_tool_store(&index, "Muse Code").ok()?;
        crate::muse_sessions::format_check(&conn).ok()?;
        let path: String = conn
            .query_row(
                "SELECT session_log_path FROM sessions WHERE session_id = ?1",
                [&id],
                |row| row.get(0),
            )
            .ok()?;
        let sessions = index.parent()?.join("sessions").canonicalize().ok()?;
        let log = Path::new(&path).canonicalize().ok()?;
        (log.starts_with(&sessions)
            && log.file_name().is_some_and(|name| name == LOG_FILE)
            && log.is_file())
        .then_some(log)
    }
}

/// A log's stamp: its length standing for the message count (it only
/// grows), its last change.
fn stamp_of(meta: &std::fs::Metadata) -> StoreStamp {
    let changed_ms = meta
        .modified()
        .ok()
        .and_then(crate::common::file_time::epoch_ms)
        .unwrap_or_default();
    StoreStamp {
        messages: meta.len(),
        changed_ms,
        parts: 0,
    }
}

impl TurnStore for MuseLogs {
    fn owns(&self, reference: &Path) -> bool {
        self.parts(reference).is_some()
    }

    fn stamp(&self, reference: &Path) -> Option<StoreStamp> {
        let log = self.log_of(reference)?;
        std::fs::metadata(log).ok().map(|meta| stamp_of(&meta))
    }

    fn read(&self, reference: &Path, window: StoredWindow) -> Option<StoredTurns> {
        let log = self.log_of(reference)?;
        let mut file = std::fs::File::open(&log).ok()?;
        let meta = file.metadata().ok()?;
        let stamp = stamp_of(&meta);
        let len = meta.len();
        let (floor, to) = match window {
            StoredWindow::Last => (0, len),
            StoredWindow::Before(key) => (0, key.min(len)),
            StoredWindow::From(key) => (key.min(len), len),
        };
        let lines = lines_back(&mut file, floor, to).ok()?;
        let earlier = lines.first().map(|(at, _)| *at).filter(|at| *at > 0);
        let mut facts = Vec::new();
        for (at, bytes) in &lines {
            let value: Value = serde_json::from_slice(bytes).ok()?;
            record(&value, *at, &mut facts)?;
        }
        Some(StoredTurns {
            stamp,
            turns: turns_of(facts),
            earlier,
        })
    }
}

/// Whether a line counts toward a window's messages.
fn counted(line: &[u8]) -> bool {
    COUNTED
        .iter()
        .any(|needle| line.windows(needle.len()).any(|at| at == *needle))
}

/// The whole lines of `file` in `[floor, to)` (each with where it
/// starts), oldest first: read back from `to` until
/// [`STORED_MESSAGES_MAX`] counted lines, [`READ_BYTES_MAX`] bytes or
/// `floor`. A last line with no newline yet is left out.
fn lines_back(
    file: &mut std::fs::File,
    floor: u64,
    to: u64,
) -> std::io::Result<Vec<(u64, Vec<u8>)>> {
    let mut out: Vec<(u64, Vec<u8>)> = Vec::new();
    let mut tail: Vec<u8> = Vec::new();
    let mut pos = to;
    let mut first = true;
    let mut taken = 0usize;
    let mut read = 0u64;
    'back: while pos > floor && read < READ_BYTES_MAX {
        let start = pos.saturating_sub(CHUNK).max(floor);
        let mut data = vec![0u8; usize::try_from(pos - start).unwrap_or(0)];
        file.seek(SeekFrom::Start(start))?;
        file.read_exact(&mut data)?;
        read += pos - start;
        data.extend_from_slice(&tail);
        let mut end = if first {
            first = false;
            // A line still being written waits for the next read.
            data.iter()
                .rposition(|b| *b == b'\n')
                .map_or(0, |at| at + 1)
        } else {
            data.len()
        };
        loop {
            if end == 0 {
                tail.clear();
                break;
            }
            match data[..end - 1].iter().rposition(|b| *b == b'\n') {
                Some(at) => {
                    let line = &data[at + 1..end];
                    let line = line.strip_suffix(b"\n").unwrap_or(line);
                    if !line.is_empty() {
                        if counted(line) {
                            taken += 1;
                        }
                        out.push((start + at as u64 + 1, line.to_vec()));
                    }
                    end = at + 1;
                    if taken >= STORED_MESSAGES_MAX {
                        break 'back;
                    }
                }
                None if start == floor => {
                    let line = &data[..end];
                    let line = line.strip_suffix(b"\n").unwrap_or(line);
                    if !line.is_empty() {
                        out.push((start, line.to_vec()));
                    }
                    tail.clear();
                    break;
                }
                None => {
                    tail = data[..end].to_vec();
                    break;
                }
            }
        }
        pos = start;
    }
    out.reverse();
    Ok(out)
}

/// One fact a record gives.
#[derive(Debug)]
enum Fact {
    /// The user's request, its words.
    Request(String),
    /// The agent's words.
    Reply(String),
    /// Calls the agent made.
    Calls(Vec<Call>),
    /// The ids of calls whose results came.
    Results(Vec<String>),
    /// What an edit changed.
    Change(Change),
    /// The turn ended.
    End,
    /// A record read that tells the turns nothing (another surface's
    /// request, empty words, output kept aside).
    Nothing,
}

#[derive(Debug)]
struct Call {
    ids: Vec<String>,
    name: String,
    args: serde_json::Map<String, Value>,
}

#[derive(Debug)]
struct Change {
    /// The call's id, when the record names it.
    call: Option<String>,
    /// The patch file's call id (`<id>-tool_patch.json`).
    file_call: Option<String>,
    /// The files it names, when it names them.
    files: Vec<String>,
    added: u64,
    removed: u64,
}

/// A fact, where its record starts and when it was written (epoch ms).
type Placed = (u64, i64, Fact);

fn int(value: &Value, key: &str) -> Option<i64> {
    value.get(key).and_then(Value::as_i64)
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// Reads one line's record (or a frame's), adding its facts; `None` when
/// it isn't in the shape read (the whole read is refused).
fn record(value: &Value, at: u64, facts: &mut Vec<Placed>) -> Option<()> {
    if value.get("retained_frame").is_some() {
        if int(value, "frame_schema_version")? != FRAME_SCHEMA {
            return None;
        }
        for child in value.get("children")?.as_array()? {
            let json = child.get("record_json")?.as_str()?;
            let inner: Value = serde_json::from_str(json).ok()?;
            record(&inner, at, facts)?;
        }
        return Some(());
    }
    if int(value, "schema_version")? != ENVELOPE_SCHEMA {
        return None;
    }
    let payload_type = value.get("payload_type")?.as_str()?;
    let version = int(value, "payload_schema_version")?;
    let at_ms = int(value, "recorded_at")? / 1_000;
    let payload = value.get("payload")?;
    let fact = match payload_type {
        "runtime.user_intent.accepted" => {
            if version != PAYLOAD_SCHEMA {
                return None;
            }
            request(payload)?
        }
        "runtime.session" => {
            let Some(event) = payload.get("event") else {
                return Some(());
            };
            let Some(kind) = event.get("kind").and_then(Value::as_str) else {
                return Some(());
            };
            if !READ_EVENTS.contains(&kind) {
                return Some(());
            }
            if version != PAYLOAD_SCHEMA {
                return None;
            }
            session_event(kind, event)?
        }
        _ => Fact::Nothing,
    };
    if !matches!(fact, Fact::Nothing) {
        facts.push((at, at_ms, fact));
    }
    Some(())
}

/// A request's fact: the user's words, or none for one that isn't the
/// user's (another surface or kind: a reminder, a sub-agent's input).
fn request(payload: &Value) -> Option<Fact> {
    let surface = payload.get("surface")?.as_str()?;
    let kind = payload.get("semantic_kind")?.get("kind")?.as_str()?;
    let messages = payload.get("model_messages")?.as_array()?;
    if surface != "main" || kind != "chat" {
        return Some(Fact::Nothing);
    }
    let words: Vec<&str> = messages
        .iter()
        .filter_map(|message| message.get("content").and_then(Value::as_array))
        .flatten()
        .filter(|block| block.get("kind").and_then(Value::as_str) == Some("text"))
        .filter_map(|block| block.get("text").and_then(Value::as_str))
        .map(str::trim)
        .filter(|words| !words.is_empty())
        .collect();
    Some(if words.is_empty() {
        Fact::Nothing
    } else {
        Fact::Request(words.join("\n\n"))
    })
}

fn session_event(kind: &str, event: &Value) -> Option<Fact> {
    Some(match kind {
        "assistant_message_committed" => {
            let words = event.get("text")?.as_str()?.trim();
            if words.is_empty() {
                Fact::Nothing
            } else {
                Fact::Reply(words.to_owned())
            }
        }
        "assistant_tool_calls_committed" => {
            let mut calls = Vec::new();
            for call in event.get("tool_calls")?.as_array()? {
                let ids: Vec<String> = ["id", "call_id"]
                    .iter()
                    .filter_map(|key| text(call, key))
                    .filter(|id| !id.is_empty())
                    .collect();
                if ids.is_empty() {
                    return None;
                }
                let args = match call.get("args") {
                    Some(Value::String(json)) => serde_json::from_str::<Value>(json)
                        .ok()
                        .and_then(|value| value.as_object().cloned())
                        .unwrap_or_default(),
                    Some(Value::Object(map)) => map.clone(),
                    _ => serde_json::Map::new(),
                };
                calls.push(Call {
                    ids,
                    name: call.get("name")?.as_str()?.to_owned(),
                    args,
                });
            }
            Fact::Calls(calls)
        }
        "tool_result_batch_committed" => {
            let mut ids = Vec::new();
            for result in event.get("results")?.as_array()? {
                ids.push(result.get("tool_call_id")?.as_str()?.to_owned());
            }
            Fact::Results(ids)
        }
        "tool_output_ref" => {
            let output = event.get("output_ref")?;
            let Some(summary) = output.get("patch_summary").filter(|s| !s.is_null()) else {
                // Output kept aside (a command's), no change.
                return Some(Fact::Nothing);
            };
            let count = |key: &str| summary.get(key).and_then(Value::as_u64).unwrap_or(0);
            let files = summary
                .get("files")
                .and_then(Value::as_array)
                .map(|files| {
                    files
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            let file_call = output
                .get("path")
                .and_then(Value::as_str)
                .and_then(|path| Path::new(path).file_name()?.to_str())
                .and_then(|name| name.strip_suffix("-tool_patch.json"))
                .map(str::to_owned);
            Fact::Change(Change {
                call: text(event, "tool_call_id").or_else(|| text(event, "call_id")),
                file_call,
                files,
                added: count("added"),
                removed: count("removed"),
            })
        }
        "terminal" => {
            event.get("terminal")?.as_str()?;
            Fact::End
        }
        _ => Fact::Nothing,
    })
}

/// The name the tool summary knows a Muse tool by (its own: `bash`,
/// `read_file`, `write_file`, `edit_file`, `search`, `web_fetch`,
/// `web_search`, `write_todos`, as 1.4.25's toolset lists them; `shell`
/// as Meta's SDK transcripts name it).
fn canonical(tool: &str) -> &str {
    match tool {
        "bash" | "shell" | "exec_command" => "Bash",
        "read_file" => "Read",
        "write_file" => "Write",
        "edit_file" => "Edit",
        "search" => "Grep",
        "web_fetch" => "WebFetch",
        "web_search" => "WebSearch",
        "write_todos" => "TodoWrite",
        other => other,
    }
}

/// A call's input as the summary reads it.
fn call_of(call: &Call, at_ms: i64) -> StoredCall {
    let canonical = canonical(&call.name);
    let string = |keys: &[&str]| {
        keys.iter()
            .find_map(|key| call.args.get(*key).and_then(Value::as_str))
            .map(str::to_owned)
    };
    let command = string(&["command", "cmd"]).or_else(|| {
        ["command", "cmd"].iter().find_map(|key| {
            call.args.get(*key).and_then(Value::as_array).map(|parts| {
                parts
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(" ")
            })
        })
    });
    let first_path = call
        .args
        .get("paths")
        .and_then(Value::as_array)
        .and_then(|paths| paths.first())
        .and_then(Value::as_str)
        .map(str::to_owned);
    let file = matches!(canonical, "Read" | "Write" | "Edit")
        .then(|| string(&["path", "file_path"]))
        .flatten();
    let fields = [
        ("command", input(command)),
        ("description", input(string(&["description"]))),
        ("file_path", input(file)),
        (
            "path",
            input(if canonical == "Grep" {
                first_path
            } else {
                None
            }),
        ),
        ("pattern", input(string(&["pattern"]))),
        ("query", input(string(&["query"]))),
        ("url", input(string(&["url"]))),
        ("input", input(string(&["patch", "input"]))),
    ];
    let json: serde_json::Map<String, Value> = fields
        .iter()
        .filter_map(|(key, value)| Some(((*key).to_owned(), Value::from(value.clone()?))))
        .collect();
    let json = Value::Object(json);
    let [command, description, file_path, path, pattern, query, _, _] =
        fields.map(|(_, value)| value);
    StoredCall {
        tool: call.name.clone(),
        line: crate::tool_summary::summarize(canonical, &json),
        description,
        command,
        file_path,
        path,
        pattern,
        query,
        subagent_type: None,
        at_ms: Some(at_ms),
        done: false,
        failed: false,
        outcome_unknown: false,
        changed: Vec::new(),
        lines: None,
        tasks: None,
        // AJ-E3706: a command's output is kept aside, not read.
        shipped: Vec::new(),
    }
}

/// Facts to turns: a request is a turn of yours; everything the agent
/// did after it, up to the next, one turn of its.
fn turns_of(facts: Vec<Placed>) -> Vec<StoredTurn> {
    let mut turns: Vec<StoredTurn> = Vec::new();
    // A call's ids → its turn and part.
    let mut calls: HashMap<String, (usize, usize)> = HashMap::new();
    for (at, at_ms, fact) in facts {
        if let Fact::Request(words) = fact {
            turns.push(StoredTurn {
                key: at,
                speaker: StoredSpeaker::You,
                at_ms: Some(at_ms),
                model: None,
                parts: vec![StoredPart::Words(end_of(&words, STORED_TEXT_CHARS))],
            });
            continue;
        }
        let call_at = |calls: &HashMap<String, (usize, usize)>, id: &str| calls.get(id).copied();
        match fact {
            Fact::Results(ids) => {
                for id in ids {
                    if let Some((turn, part)) = call_at(&calls, &id)
                        && let Some(StoredPart::Call(call)) = turns[turn].parts.get_mut(part)
                    {
                        call.done = true;
                        call.outcome_unknown = true;
                    }
                }
                touch(&mut turns, at_ms);
                continue;
            }
            Fact::Change(change) => {
                let found = change
                    .call
                    .as_deref()
                    .and_then(|id| call_at(&calls, id))
                    .or_else(|| {
                        change
                            .file_call
                            .as_deref()
                            .and_then(|id| call_at(&calls, id))
                    });
                if let Some((turn, part)) = found
                    && let Some(StoredPart::Call(call)) = turns[turn].parts.get_mut(part)
                {
                    apply(call, &change);
                }
                continue;
            }
            Fact::End => {
                touch(&mut turns, at_ms);
                continue;
            }
            _ => {}
        }
        if turns
            .last()
            .is_none_or(|turn| turn.speaker != StoredSpeaker::Assistant)
        {
            turns.push(StoredTurn {
                key: at,
                speaker: StoredSpeaker::Assistant,
                at_ms: Some(at_ms),
                model: None,
                parts: Vec::new(),
            });
        }
        let index = turns.len() - 1;
        let turn = &mut turns[index];
        turn.at_ms = Some(at_ms);
        match fact {
            Fact::Reply(words) => turn
                .parts
                .push(StoredPart::Words(end_of(&words, STORED_TEXT_CHARS))),
            Fact::Calls(made) => {
                for call in made {
                    for id in &call.ids {
                        calls.insert(id.clone(), (index, turn.parts.len()));
                    }
                    turn.parts
                        .push(StoredPart::Call(Box::new(call_of(&call, at_ms))));
                }
            }
            _ => {}
        }
    }
    turns
}

/// The agent's turn under way ends no earlier than `at_ms`.
fn touch(turns: &mut [StoredTurn], at_ms: i64) {
    if let Some(turn) = turns
        .last_mut()
        .filter(|turn| turn.speaker == StoredSpeaker::Assistant)
    {
        turn.at_ms = Some(turn.at_ms.map_or(at_ms, |was| was.max(at_ms)));
    }
}

/// An edit's change on its call: the files Muse names, else the call's
/// own (its path, a patch's files), and the lines.
fn apply(call: &mut StoredCall, change: &Change) {
    let changed: Vec<String> = if change.files.is_empty() {
        call.file_path.iter().cloned().collect()
    } else {
        change.files.clone()
    };
    if changed.is_empty() {
        return;
    }
    call.changed = changed;
    call.lines = Some(LinesChanged {
        added: change.added,
        removed: change.removed,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_is_muses_only_by_its_index_in_a_muse_folder() {
        let owns = |text: &str| TURNS.owns(Path::new(text));
        assert!(owns("/h/.local/share/muse/session-index.db#01a2"));
        assert!(!owns("/h/.local/share/other/session-index.db#01a2"));
        assert!(!owns("/h/.local/share/muse/db.sqlite#01a2"));
        assert!(!owns("/h/.local/share/muse/session-index.db#"));
    }

    #[test]
    fn lines_are_read_back_whole_and_a_line_being_written_waits() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("log.jsonl");
        std::fs::write(&path, b"{\"a\":1}\n{\"b\":2}\n{\"c\":").unwrap();
        let mut file = std::fs::File::open(&path).unwrap();
        let lines = lines_back(&mut file, 0, 21).unwrap();
        assert_eq!(
            lines,
            vec![(0, b"{\"a\":1}".to_vec()), (8, b"{\"b\":2}".to_vec())]
        );
        assert_eq!(lines_back(&mut file, 8, 21).unwrap().len(), 1, "from a key");
        assert_eq!(
            lines_back(&mut file, 0, 8).unwrap().len(),
            1,
            "before a key"
        );
    }
}
