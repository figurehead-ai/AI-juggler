//! AJ-E1617: Kimi Code's turns from its event log, read only, for the
//! feed's posts, the turn review and the AI summary
//! ([`juggler_adapter::ToolTranscripts::stored_turns`]).
//!
//! **Where.** A session's record is its `state.json`
//! (`<home>/sessions/<key>/<id>/state.json`, [`super::read_conversation`]);
//! its turns are in its own agent's event log beside it,
//! `agents/main/wire.jsonl` (subagents write their own, not read here).
//! The log is append-only, so a turn's key is the byte offset of its
//! first record, the same in every read.
//!
//! **The records read**, from Kimi Code's MIT source at e2ad1dcf
//! (`packages/agent-core-v2/docs/wire-manifest.d.ts`, protocol 1.5;
//! `src/agent/contextMemory/loopEventFold.ts`, `src/human/llm/message.ts`,
//! `src/tool/toolInputDisplay.ts`); no session was ever run on this Mac,
//! so they are confirmed on a lab session at the sign-in sitting
//! (AJ-E1612):
//!
//! - the log's first line, `{"type":"metadata","protocol_version"}`: only
//!   [`super::wire::KNOWN_PROTOCOLS`] are read;
//! - a request: `turn.prompt` whose `origin` is `user` (a skill, a hook, a
//!   cron job's or a retry's prompt is no request of the person's), its
//!   words the `text` parts of `input`;
//! - under `context.append_loop_event`, by `event.type`: the agent's words
//!   (`content.part` with a `text` part; a `think` part isn't read), a
//!   call (`tool.call`: `toolCallId`, `name`, `args`, `display`), its
//!   result (`tool.result`, joined by `toolCallId`: `result.isError`,
//!   `result.output`'s head only for a command that may ship);
//! - the turn's end, `turn.ended`.
//!
//! Every other record type passes; a record of a kind read without its
//! fields, or a line that isn't JSON, refuses the read whole.
//!
//! **What a call says.** Its few words come from its `display` (`command`,
//! `file_io`, `diff`, `search`, `url_fetch`, `agent_call`, `todo_list`) or
//! its `args`. Failed only when its result says `isError`; a command that
//! didn't is of unknown outcome (its exit is inside its output's text, not
//! a field). An edit or a write changed its `path`, files only: the
//! display's `before` and `after` are no line counts.
//!
//! **Bounded and read-only.** The log opened read-only and read from its
//! end (`common::log_back`), up to
//! [`juggler_adapter::stored_turns::STORED_MESSAGES_MAX`] requests, words
//! and calls and 32 MB.

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use juggler_adapter::stored_turns::{
    StoreStamp, StoredCall, StoredTurn, StoredTurns, StoredWindow,
};
use serde_json::Value;

use crate::common::log_back::{self, Turns};
use crate::common::store_turns::input;
use crate::stored_turns::TurnStore;

/// The most bytes the log's first (version) line may take.
const META_MAX: u64 = 64 * 1024;

/// The lines a window counts: requests, words and calls.
const COUNTED: &[&[u8]] = &[b"\"turn.prompt\"", b"\"content.part\"", b"\"tool.call\""];

/// Kimi Code's event logs, as the shared reader reaches them.
#[derive(Debug)]
pub struct KimiLogs;

/// The one instance the shared reader and the adapter answer with.
pub static TURNS: KimiLogs = KimiLogs;

impl KimiLogs {
    /// The main agent's log of the session whose record is `reference`
    /// (`<home>/sessions/<key>/<id>/state.json`); `None` for any other
    /// file, or when the log isn't there.
    #[must_use]
    pub fn log_of(&self, reference: &Path) -> Option<PathBuf> {
        if reference.file_name()? != super::STATE_FILE {
            return None;
        }
        let dir = reference.parent()?;
        let in_sessions = dir
            .parent()
            .and_then(Path::parent)
            .and_then(Path::file_name)
            .is_some_and(|name| name == super::SESSIONS_DIR);
        let log = dir
            .join(super::wire::AGENTS_DIR)
            .join(super::wire::MAIN_AGENT)
            .join(super::wire::WIRE_FILE);
        (in_sessions && reference.is_file() && log.is_file()).then_some(log)
    }
}

impl TurnStore for KimiLogs {
    fn owns(&self, reference: &Path) -> bool {
        self.log_of(reference).is_some()
    }

    fn record_is_file(&self) -> bool {
        true
    }

    fn stamp(&self, reference: &Path) -> Option<StoreStamp> {
        log_back::stamp(&self.log_of(reference)?)
    }

    fn read(&self, reference: &Path, window: StoredWindow) -> Option<StoredTurns> {
        let log = self.log_of(reference)?;
        let mut facts = Vec::new();
        let (stamp, earlier) =
            log_back::read_log(&log, window, COUNTED, version_end, |value, at| {
                record(value, at, &mut facts)
            })?;
        Some(StoredTurns {
            stamp,
            turns: turns_of(facts),
            earlier,
        })
    }
}

/// Where the log's records start, after its version line; `None` when it
/// doesn't open with a version read here.
fn version_end(file: &std::fs::File) -> Option<u64> {
    let mut line = Vec::new();
    let mut reader = BufReader::new(std::io::Read::take(file, META_MAX));
    reader.read_until(b'\n', &mut line).ok()?;
    if line.last() != Some(&b'\n') {
        return None;
    }
    let value: Value = serde_json::from_slice(&line).ok()?;
    let version = value.get("protocol_version").and_then(Value::as_str);
    (value.get("type").and_then(Value::as_str) == Some("metadata")
        && version.is_some_and(|version| super::wire::KNOWN_PROTOCOLS.contains(&version)))
    .then_some(line.len() as u64)
}

/// One fact a record gives.
#[derive(Debug)]
enum Fact {
    /// The person's request, its words.
    Request(String),
    /// The agent's words (one step's part).
    Words(String),
    /// A call the agent made.
    Call(Call),
    /// A call's result.
    Result(Outcome),
    /// The turn ended; 0.5.5 J18: at its plan's limit, when the record
    /// says so (`turn.ended` failed with the quota error).
    End(Option<juggler_adapter::live::LimitHit>),
    /// A record read that tells the turns nothing (thinking, a step's
    /// mark).
    Nothing,
}

#[derive(Debug)]
struct Call {
    id: String,
    name: String,
    args: serde_json::Map<String, Value>,
    display: Option<Value>,
}

#[derive(Debug)]
struct Outcome {
    id: String,
    failed: bool,
    /// The head of its output, for a command that may ship.
    head: Option<String>,
}

/// A fact, where its record starts and when it was written (epoch ms).
type Placed = (u64, Option<i64>, Fact);

/// The `text` parts of a list of content parts, joined.
fn texts(parts: &Value) -> Option<String> {
    let parts = parts.as_array()?;
    Some(
        parts
            .iter()
            .filter(|part| part.get("type").and_then(Value::as_str) == Some("text"))
            .filter_map(|part| part.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join(""),
    )
}

/// The person's: a prompt's origin, on the wire a word (`user`), or the
/// object the agent keeps in memory (`{kind: "user"}`).
fn from_person(origin: &Value) -> Option<bool> {
    let kind = match origin {
        Value::String(kind) => kind.as_str(),
        Value::Object(map) => map.get("kind")?.as_str()?,
        _ => return None,
    };
    Some(kind == "user")
}

/// Reads one line's record, adding its fact; `None` when it isn't in the
/// shape read (the whole read is refused).
fn record(value: &Value, at: u64, facts: &mut Vec<Placed>) -> Option<()> {
    let kind = value.get("type")?.as_str()?;
    let at_ms = value.get("time").and_then(Value::as_i64);
    let fact = match kind {
        "turn.prompt" => {
            if !from_person(value.get("origin")?)? {
                return Some(());
            }
            let words = texts(value.get("input")?)?;
            let words = words.trim();
            if words.is_empty() {
                return Some(());
            }
            Fact::Request(words.to_owned())
        }
        "turn.ended" => {
            let reason = value.get("reason")?.as_str()?;
            Fact::End(
                (reason == "failed")
                    .then(|| crate::kimi_limits::hit_of(value))
                    .flatten()
                    .map(|window| juggler_adapter::live::LimitHit {
                        at_ms: at_ms.unwrap_or_default(),
                        resets_at_ms: None,
                        window,
                    }),
            )
        }
        "context.append_loop_event" => match loop_event(value.get("event")?)? {
            Fact::Nothing => return Some(()),
            fact => fact,
        },
        _ => return Some(()),
    };
    facts.push((at, at_ms, fact));
    Some(())
}

/// A loop event's fact; `None` when it isn't in the shape read.
fn loop_event(event: &Value) -> Option<Fact> {
    let text = |key: &str| event.get(key).and_then(Value::as_str).map(str::to_owned);
    Some(match event.get("type")?.as_str()? {
        "content.part" => {
            let part = event.get("part")?;
            match part.get("type")?.as_str()? {
                "text" => Fact::Words(part.get("text")?.as_str()?.to_owned()),
                _ => Fact::Nothing,
            }
        }
        "tool.call" => {
            let args = match event.get("args") {
                Some(Value::Object(map)) => map.clone(),
                Some(Value::String(json)) => serde_json::from_str::<Value>(json)
                    .ok()
                    .and_then(|value| value.as_object().cloned())
                    .unwrap_or_default(),
                _ => serde_json::Map::new(),
            };
            Fact::Call(Call {
                id: text("toolCallId")?,
                name: text("name")?,
                args,
                display: event.get("display").filter(|d| d.is_object()).cloned(),
            })
        }
        "tool.result" => {
            let result = event.get("result")?;
            let output = result.get("output")?;
            let head = match output {
                Value::String(text) => Some(text.clone()),
                parts => texts(parts),
            }
            .map(|text| text.chars().take(2_048).collect());
            Fact::Result(Outcome {
                id: text("toolCallId")?,
                failed: result
                    .get("isError")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                head,
            })
        }
        _ => Fact::Nothing,
    })
}

/// The name the tool summary knows a call by, from its display's kind
/// (Kimi Code's own tool names aren't read for it), and the input it
/// summarizes.
fn shape_of(call: &Call) -> (&'static str, serde_json::Map<String, Value>) {
    let display = call.display.as_ref();
    let field = |key: &str| {
        display
            .and_then(|d| d.get(key))
            .or_else(|| call.args.get(key))
            .and_then(Value::as_str)
            .map(|text| Value::from(text.to_owned()))
    };
    let mut json = serde_json::Map::new();
    let mut put = |key: &str, value: Option<Value>| {
        if let Some(value) = value {
            json.insert(key.to_owned(), value);
        }
    };
    let kind = display.and_then(|d| d.get("kind")).and_then(Value::as_str);
    let canonical = match kind {
        Some("command") => {
            put("command", field("command"));
            put("description", field("description"));
            "Bash"
        }
        Some("file_io") => {
            let operation = display
                .and_then(|d| d.get("operation"))
                .and_then(Value::as_str);
            match operation {
                Some("read") => {
                    put("file_path", field("path"));
                    "Read"
                }
                Some("write") => {
                    put("file_path", field("path"));
                    "Write"
                }
                Some("edit") => {
                    put("file_path", field("path"));
                    "Edit"
                }
                Some("glob") => {
                    put("pattern", field("detail").or_else(|| field("path")));
                    "Glob"
                }
                Some("grep") => {
                    put("pattern", field("detail"));
                    put("path", field("path"));
                    "Grep"
                }
                _ => "",
            }
        }
        Some("diff") => {
            put("file_path", field("path"));
            "Edit"
        }
        Some("search") => {
            put("query", field("query"));
            "WebSearch"
        }
        Some("url_fetch") => {
            put("url", field("url"));
            "WebFetch"
        }
        Some("agent_call") => {
            put("description", field("agent_name"));
            "Task"
        }
        Some("todo_list") => "TodoWrite",
        _ => "",
    };
    if canonical.is_empty() {
        for key in ["command", "description", "path", "pattern", "query", "url"] {
            put(key, field(key));
        }
    }
    (canonical, json)
}

/// A call as stored, and whether it edits or writes a file (what it
/// changed once its result says it worked).
fn call_of(call: &Call, at_ms: Option<i64>) -> (StoredCall, bool) {
    let (canonical, json) = shape_of(call);
    let edits = matches!(canonical, "Edit" | "Write");
    let tool = if canonical.is_empty() {
        call.name.as_str()
    } else {
        canonical
    };
    let get = |key: &str| input(json.get(key).and_then(Value::as_str).map(str::to_owned));
    let line = crate::tool_summary::summarize(tool, &Value::Object(json.clone()));
    let stored = StoredCall {
        tool: call.name.clone(),
        line,
        description: get("description"),
        command: get("command"),
        file_path: get("file_path"),
        path: get("path"),
        pattern: get("pattern"),
        query: get("query"),
        subagent_type: None,
        at_ms,
        ..StoredCall::default()
    };
    (stored, edits)
}

/// Facts to turns ([`Turns`]): a step's text parts one block of words,
/// each call settled by its result.
fn turns_of(facts: Vec<Placed>) -> Vec<StoredTurn> {
    let mut turns = Turns::default();
    // A call's id → where it is, and whether it edits.
    let mut calls: HashMap<String, ((usize, usize), bool)> = HashMap::new();
    for (at, at_ms, fact) in facts {
        match fact {
            Fact::Request(words) => turns.request(at, at_ms, &words, false),
            Fact::Words(words) => turns.words(at, at_ms, &words),
            Fact::Call(call) => {
                let (stored, edits) = call_of(&call, at_ms);
                calls.insert(call.id.clone(), (turns.call(at, at_ms, stored), edits));
            }
            Fact::Result(outcome) => {
                if let Some((place, edits)) = calls.get(&outcome.id).copied()
                    && let Some(call) = turns.call_at(place)
                {
                    settle(call, &outcome, edits);
                }
                turns.touch(at_ms);
            }
            Fact::End(hit) => {
                turns.touch(at_ms);
                if let Some(hit) = hit {
                    turns.limit(at, at_ms, hit);
                }
            }
            Fact::Nothing => {}
        }
    }
    turns.finish()
}

/// A call's result on it: failed only when the result says so; a
/// command's outcome otherwise unknown (its exit is in its output's text);
/// what an edit or a write changed; what a command shipped.
fn settle(call: &mut StoredCall, outcome: &Outcome, edits: bool) {
    call.done = true;
    call.failed = outcome.failed;
    let command = call.command.clone();
    if !outcome.failed {
        call.outcome_unknown = command.is_some();
        if edits && let Some(path) = &call.file_path {
            call.changed = vec![path.clone()];
            call.lines = None;
        }
        if let (Some(command), Some(head)) = (command, &outcome.head) {
            call.shipped = crate::common::shipped::parse(&command, None, head);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_is_kimis_only_by_its_place_and_its_log() {
        let dir = tempfile::tempdir().unwrap();
        let session = dir.path().join("sessions/key/s1");
        std::fs::create_dir_all(session.join("agents/main")).unwrap();
        std::fs::write(session.join("state.json"), "{}").unwrap();
        assert!(!TURNS.owns(&session.join("state.json")), "no log yet");
        std::fs::write(session.join("agents/main/wire.jsonl"), "").unwrap();
        assert!(TURNS.owns(&session.join("state.json")));
        assert!(!TURNS.owns(&session.join("agents/main/wire.jsonl")));
        let elsewhere = dir.path().join("other/key/s1");
        std::fs::create_dir_all(elsewhere.join("agents/main")).unwrap();
        std::fs::write(elsewhere.join("state.json"), "{}").unwrap();
        std::fs::write(elsewhere.join("agents/main/wire.jsonl"), "").unwrap();
        assert!(
            !TURNS.owns(&elsewhere.join("state.json")),
            "not in sessions/"
        );
    }
}
