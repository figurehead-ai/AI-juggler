//! AJ-E1618: Grok Build's turns from its session updates, read only, for
//! the feed's posts, the turn review and the AI summary
//! ([`juggler_adapter::ToolTranscripts::stored_turns`]).
//!
//! **Where.** A session's record is its `summary.json`
//! (`<home>/sessions/<folder>/<id>/summary.json`,
//! [`crate::grok_sessions`]); its turns are in `updates.jsonl` beside it,
//! "the authoritative conversation log" (the vendor's installed guide,
//! `docs/user-guide/17-sessions.md`). The file is append-only, so a turn's
//! key is the byte offset of its first line, the same in every read.
//!
//! **The lines read**, from Grok Build's Apache-2.0 source
//! (xai-org/grok-build, `crates/codegen/xai-grok-shell/src/session/
//! storage/mod.rs`'s `SessionUpdateEnvelope`, `persistence.rs`,
//! `acp_conversion.rs`, `wire_tags.rs`; the tool outputs of
//! `xai-grok-tools/src/types/output.rs`) and the Agent Client Protocol's
//! tool calls (agentclientprotocol.com/protocol/tool-calls). Each line is
//! `{timestamp (seconds), method: "session/update" | "_x.ai/session/update",
//! params: {sessionId, update: {sessionUpdate, …}}}` (an older bare
//! `{sessionId, update}` read alike). No session was ever run on this Mac
//! with a real model, so the sign-in sitting (AJ-E1612) confirms them:
//!
//! - a request: `user_message_chunk`'s text (`content`), the typed words
//!   of an interjection (`_meta.displayText`); a host's turn mark
//!   (`_meta.hostTurn`) is no request;
//! - the agent's words: `agent_message_chunk`'s text (`agent_thought_chunk`
//!   isn't read);
//! - a call: `tool_call` (`toolCallId`, `title`, `kind`, `status`,
//!   `rawInput`, `content`, `locations`), and its `tool_call_update`s by
//!   `toolCallId` (the fields they carry replace the call's);
//! - the turn's end: `turn_completed` (`stop_reason`).
//!
//! Every other update passes; a line that isn't JSON, or one of the kinds
//! read without its fields, refuses the read whole. A rewind's turns stay
//! as they ran (the log keeps the branch it left).
//!
//! **What a call says.** Its few words from its `kind` and `rawInput`
//! (`execute` a command, `edit` a file, `read`, `search`, `fetch`).
//! Failed when its status is `failed`, or, for a shell command, when its
//! `rawOutput` (`{"type": "Bash", exit_code}`) gives an exit other than
//! 0; a command with no exit there is of unknown outcome. An edit changed
//! the files its `diff` contents name, files only (`oldText` and `newText`
//! are a snippet or the whole file, no line counts). A command's output
//! (its `content` text, the head only) goes to the one parser for what it
//! shipped.
//!
//! **Bounded and read-only.** The file opened read-only and read from its
//! end ([`crate::common::log_back`]), up to [`STORED_MESSAGES_MAX`]
//! requests, words and calls and [`READ_BYTES_MAX`] bytes.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use juggler_adapter::stored_turns::{
    STORED_MESSAGES_MAX, STORED_TEXT_CHARS, StoreStamp, StoredCall, StoredPart, StoredSpeaker,
    StoredTurn, StoredTurns, StoredWindow,
};
use serde_json::Value;

use crate::common::store_turns::{end_of, input};
use crate::stored_turns::TurnStore;

/// The most bytes one read takes from the file's end.
pub const READ_BYTES_MAX: u64 = 32 * 1024 * 1024;

/// The most characters of a command's output read for what it shipped.
const OUTPUT_HEAD: usize = 2_048;

/// The lines a window counts: requests, words and calls.
const COUNTED: &[&[u8]] = &[
    b"\"user_message_chunk\"",
    b"\"agent_message_chunk\"",
    b"\"tool_call\"",
];

/// Grok Build's session updates, as the shared reader reaches them.
#[derive(Debug)]
pub struct GrokUpdates;

/// The one instance the shared reader and the adapter answer with.
pub static TURNS: GrokUpdates = GrokUpdates;

impl GrokUpdates {
    /// The update file of the session whose record is `reference`
    /// (`<home>/sessions/<folder>/<id>/summary.json`); `None` for any
    /// other file, or when it isn't there.
    #[must_use]
    pub fn updates_of(&self, reference: &Path) -> Option<PathBuf> {
        let updates = crate::grok_sessions::updates_of(reference)?;
        let in_sessions = reference
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .and_then(Path::file_name)
            .is_some_and(|name| name == crate::grok_sessions::SESSIONS_DIR);
        (in_sessions && reference.is_file() && updates.is_file()).then_some(updates)
    }
}

fn stamp_of(meta: &std::fs::Metadata) -> StoreStamp {
    StoreStamp {
        messages: meta.len(),
        changed_ms: meta
            .modified()
            .ok()
            .and_then(crate::common::file_time::epoch_ms)
            .unwrap_or_default(),
        parts: 0,
    }
}

impl TurnStore for GrokUpdates {
    fn owns(&self, reference: &Path) -> bool {
        self.updates_of(reference).is_some()
    }

    fn record_is_file(&self) -> bool {
        true
    }

    fn stamp(&self, reference: &Path) -> Option<StoreStamp> {
        std::fs::metadata(self.updates_of(reference)?)
            .ok()
            .map(|meta| stamp_of(&meta))
    }

    fn read(&self, reference: &Path, window: StoredWindow) -> Option<StoredTurns> {
        let updates = self.updates_of(reference)?;
        let mut file = std::fs::File::open(&updates).ok()?;
        let meta = file.metadata().ok()?;
        let len = meta.len();
        let (floor, to) = match window {
            StoredWindow::Last => (0, len),
            StoredWindow::Before(key) => (0, key.min(len)),
            StoredWindow::From(key) => (key.min(len), len),
        };
        let lines = crate::common::log_back::lines_back(
            &mut file,
            floor..to,
            STORED_MESSAGES_MAX,
            READ_BYTES_MAX,
            |line| crate::common::log_back::holds_any(line, COUNTED),
        )
        .ok()?;
        let earlier = lines.first().map(|(at, _)| *at).filter(|at| *at > 0);
        let mut facts = Vec::new();
        for (at, bytes) in &lines {
            let value: Value = serde_json::from_slice(bytes).ok()?;
            line(&value, *at, &mut facts)?;
        }
        Some(StoredTurns {
            stamp: stamp_of(&meta),
            turns: turns_of(facts),
            earlier,
        })
    }
}

/// One fact a line gives.
#[derive(Debug)]
enum Fact {
    /// The person's words (a chunk of a request).
    Request(String),
    /// The agent's words (a chunk).
    Words(String),
    /// A call, or what an update says of one: by its id, the fields it
    /// carries.
    Call(String, Value),
    /// The turn ended.
    End,
}

/// A fact, where its line starts and when it was written (epoch ms).
type Placed = (u64, Option<i64>, Fact);

/// A content block's text, when it is a text block.
fn text_of(block: &Value) -> Option<String> {
    (block.get("type").and_then(Value::as_str) == Some("text"))
        .then(|| block.get("text").and_then(Value::as_str).map(str::to_owned))
        .flatten()
}

/// Reads one line, adding its fact; `None` when it isn't in the shape
/// read (the whole read is refused).
fn line(value: &Value, at: u64, facts: &mut Vec<Placed>) -> Option<()> {
    let at_ms = value
        .get("timestamp")
        .and_then(Value::as_i64)
        .filter(|seconds| *seconds > 0)
        .map(|seconds| seconds.saturating_mul(1_000));
    let params = match value.get("method").and_then(Value::as_str) {
        Some("session/update" | "_x.ai/session/update") => value.get("params")?,
        None if value.get("update").is_some() => value,
        _ => return Some(()),
    };
    let update = params.get("update")?;
    let kind = update.get("sessionUpdate")?.as_str()?;
    let fact = match kind {
        "user_message_chunk" => {
            let meta = update.get("_meta");
            let flag = |key: &str| {
                meta.and_then(|meta| meta.get(key))
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
            };
            if flag("hostTurn") {
                return Some(());
            }
            let typed = flag("interjection")
                .then(|| meta?.get("displayText")?.as_str().map(str::to_owned))
                .flatten();
            let content = update.get("content")?;
            match typed.or_else(|| text_of(content)) {
                Some(words) => Fact::Request(words),
                None => return Some(()),
            }
        }
        "agent_message_chunk" => match text_of(update.get("content")?) {
            Some(words) => Fact::Words(words),
            None => return Some(()),
        },
        "tool_call" | "tool_call_update" => {
            let id = update.get("toolCallId")?.as_str()?.to_owned();
            Fact::Call(id, update.clone())
        }
        "turn_completed" => Fact::End,
        _ => return Some(()),
    };
    facts.push((at, at_ms, fact));
    Some(())
}

/// One call as its updates leave it: each field the last one gave.
#[derive(Debug, Default)]
struct Call {
    title: Option<String>,
    kind: Option<String>,
    status: Option<String>,
    raw_input: Option<Value>,
    raw_output: Option<Value>,
    content: Option<Vec<Value>>,
    locations: Option<Vec<Value>>,
    at_ms: Option<i64>,
}

impl Call {
    fn merge(&mut self, update: &Value) {
        let text = |key: &str| update.get(key).and_then(Value::as_str).map(str::to_owned);
        if let Some(title) = text("title") {
            self.title = Some(title);
        }
        if let Some(kind) = text("kind") {
            self.kind = Some(kind);
        }
        if let Some(status) = text("status") {
            self.status = Some(status);
        }
        if let Some(raw) = update.get("rawInput").filter(|raw| !raw.is_null()) {
            self.raw_input = Some(raw.clone());
        }
        if let Some(raw) = update.get("rawOutput").filter(|raw| !raw.is_null()) {
            // Only its type and exit: a command's output bytes aren't kept.
            let keep: serde_json::Map<String, Value> = ["type", "exit_code"]
                .iter()
                .filter_map(|key| Some(((*key).to_owned(), raw.get(*key)?.clone())))
                .collect();
            self.raw_output = Some(Value::Object(keep));
        }
        if let Some(content) = update.get("content").and_then(Value::as_array) {
            self.content = Some(content.clone());
        }
        if let Some(locations) = update.get("locations").and_then(Value::as_array) {
            self.locations = Some(locations.clone());
        }
    }

    fn input(&self, keys: &[&str]) -> Option<String> {
        let raw = self.raw_input.as_ref()?;
        keys.iter()
            .find_map(|key| raw.get(*key).and_then(Value::as_str))
            .map(str::to_owned)
    }

    /// The files its `diff` contents name.
    fn diff_paths(&self) -> Vec<String> {
        self.content
            .iter()
            .flatten()
            .filter(|item| item.get("type").and_then(Value::as_str) == Some("diff"))
            .filter_map(|item| item.get("path").and_then(Value::as_str).map(str::to_owned))
            .collect()
    }

    /// The head of its text contents (a command's output).
    fn output_head(&self) -> String {
        let text: String = self
            .content
            .iter()
            .flatten()
            .filter(|item| item.get("type").and_then(Value::as_str) == Some("content"))
            .filter_map(|item| item.get("content").and_then(text_of))
            .collect::<Vec<_>>()
            .join("\n");
        text.chars().take(OUTPUT_HEAD).collect()
    }

    /// The exit its shell output gives (`rawOutput`, `{"type": "Bash",
    /// "exit_code"}`).
    fn exit(&self) -> Option<i64> {
        let raw = self.raw_output.as_ref()?;
        (raw.get("type").and_then(Value::as_str) == Some("Bash"))
            .then(|| raw.get("exit_code").and_then(Value::as_i64))
            .flatten()
    }

    fn stored(&self) -> StoredCall {
        let first_location = self
            .locations
            .iter()
            .flatten()
            .find_map(|location| location.get("path").and_then(Value::as_str))
            .map(str::to_owned);
        let diff = self.diff_paths();
        let file = self
            .input(&["file_path", "path", "target_file", "filePath"])
            .or_else(|| diff.first().cloned())
            .or(first_location);
        let kind = self.kind.as_deref().unwrap_or("other");
        let mut json = serde_json::Map::new();
        let mut put = |key: &str, value: Option<String>| {
            if let Some(value) = input(value) {
                json.insert(key.to_owned(), Value::from(value));
            }
        };
        let canonical = match kind {
            "execute" => {
                put("command", self.input(&["command", "cmd"]));
                put("description", self.input(&["description"]));
                "Bash"
            }
            "edit" => {
                put("file_path", file.clone());
                "Edit"
            }
            "read" => {
                put("file_path", file.clone());
                "Read"
            }
            "search" => {
                put("pattern", self.input(&["pattern", "query", "regex"]));
                put("path", self.input(&["path", "directory"]));
                "Grep"
            }
            "fetch" => {
                put("url", self.input(&["url"]));
                "WebFetch"
            }
            _ => "",
        };
        let tool = self.title.clone().unwrap_or_else(|| kind.to_owned());
        let line = if canonical.is_empty() {
            tool.clone()
        } else {
            crate::tool_summary::summarize(canonical, &Value::Object(json.clone()))
        };
        let get = |key: &str| json.get(key).and_then(Value::as_str).map(str::to_owned);
        let status = self.status.as_deref();
        let done = matches!(status, Some("completed" | "failed"));
        let exit = self.exit();
        let failed = status == Some("failed") || (done && exit.is_some_and(|code| code != 0));
        let command = get("command");
        let mut call = StoredCall {
            tool,
            line,
            description: get("description"),
            command: command.clone(),
            file_path: get("file_path"),
            path: get("path"),
            pattern: get("pattern"),
            query: None,
            subagent_type: None,
            at_ms: self.at_ms,
            done,
            failed,
            outcome_unknown: done && !failed && command.is_some() && exit.is_none(),
            ..StoredCall::default()
        };
        if done && !failed {
            call.changed = if diff.is_empty() && canonical == "Edit" {
                file.into_iter().collect()
            } else {
                diff
            };
            if let Some(command) = &command {
                call.shipped = crate::common::shipped::parse(command, exit, &self.output_head());
            }
        }
        call
    }
}

/// Facts to turns: a request is a turn of yours (its chunks one request);
/// everything the agent did after it, up to the next, one turn of its.
fn turns_of(facts: Vec<Placed>) -> Vec<StoredTurn> {
    let mut turns: Vec<StoredTurn> = Vec::new();
    // Each call by its id, and its turn and part.
    let mut calls: HashMap<String, (usize, usize, Call)> = HashMap::new();
    for (at, at_ms, fact) in facts {
        match fact {
            Fact::Request(words) => {
                match turns.last_mut() {
                    Some(turn) if turn.speaker == StoredSpeaker::You => {
                        if let Some(StoredPart::Words(was)) = turn.parts.last_mut() {
                            *was = end_of(&format!("{was}{words}"), STORED_TEXT_CHARS);
                        }
                        turn.at_ms = at_ms.or(turn.at_ms);
                    }
                    _ => turns.push(StoredTurn {
                        key: at,
                        speaker: StoredSpeaker::You,
                        at_ms,
                        model: None,
                        parts: vec![StoredPart::Words(end_of(&words, STORED_TEXT_CHARS))],
                    }),
                }
                continue;
            }
            Fact::End => {
                touch(&mut turns, at_ms);
                continue;
            }
            Fact::Call(id, update) if calls.contains_key(&id) => {
                if let Some((turn, part, call)) = calls.get_mut(&id) {
                    call.merge(&update);
                    if let Some(StoredPart::Call(stored)) = turns[*turn].parts.get_mut(*part) {
                        **stored = call.stored();
                    }
                }
                touch(&mut turns, at_ms);
                continue;
            }
            Fact::Words(_) | Fact::Call(..) => {}
        }
        if turns
            .last()
            .is_none_or(|turn| turn.speaker != StoredSpeaker::Assistant)
        {
            turns.push(StoredTurn {
                key: at,
                speaker: StoredSpeaker::Assistant,
                at_ms,
                model: None,
                parts: Vec::new(),
            });
        }
        let index = turns.len() - 1;
        let turn = &mut turns[index];
        if at_ms.is_some() {
            turn.at_ms = at_ms;
        }
        match fact {
            Fact::Words(words) => match turn.parts.last_mut() {
                Some(StoredPart::Words(was)) => {
                    *was = end_of(&format!("{was}{words}"), STORED_TEXT_CHARS);
                }
                _ => turn
                    .parts
                    .push(StoredPart::Words(end_of(&words, STORED_TEXT_CHARS))),
            },
            Fact::Call(id, update) => {
                let mut call = Call {
                    at_ms,
                    ..Call::default()
                };
                call.merge(&update);
                turn.parts.push(StoredPart::Call(Box::new(call.stored())));
                calls.insert(id, (index, turn.parts.len() - 1, call));
            }
            _ => {}
        }
    }
    for turn in &mut turns {
        for part in &mut turn.parts {
            if let StoredPart::Words(words) = part {
                *words = words.trim().to_owned();
            }
        }
        turn.parts
            .retain(|part| !matches!(part, StoredPart::Words(words) if words.is_empty()));
    }
    turns.retain(|turn| turn.speaker == StoredSpeaker::Assistant || !turn.parts.is_empty());
    turns
}

/// The agent's turn under way ends no earlier than `at_ms`.
fn touch(turns: &mut [StoredTurn], at_ms: Option<i64>) {
    let Some(at_ms) = at_ms else {
        return;
    };
    if let Some(turn) = turns
        .last_mut()
        .filter(|turn| turn.speaker == StoredSpeaker::Assistant)
    {
        turn.at_ms = Some(turn.at_ms.map_or(at_ms, |was| was.max(at_ms)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_is_groks_only_by_its_place_and_its_updates() {
        let dir = tempfile::tempdir().unwrap();
        let session = dir.path().join("sessions/%2Fw/s1");
        std::fs::create_dir_all(&session).unwrap();
        std::fs::write(session.join("summary.json"), "{}").unwrap();
        assert!(!TURNS.owns(&session.join("summary.json")), "no updates yet");
        std::fs::write(session.join("updates.jsonl"), "").unwrap();
        assert!(TURNS.owns(&session.join("summary.json")));
        assert!(!TURNS.owns(&session.join("updates.jsonl")));
    }
}
