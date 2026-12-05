//! AJ-E3705 Part C: a session's turns from an `OpenCode`-family store
//! (`OpenCode`'s `opencode.db` and `ZCode`'s fork of it, `db.sqlite`), read
//! only, for [`juggler_adapter::ToolTranscripts::stored_turns`].
//!
//! **The rows read.** A `message` row per message (`session_id`, `data`
//! with its `role`, `time {created, completed}`, its model), and a `part`
//! row per piece of it (`message_id`, `data` with its `type`): a `text`
//! part's `text` (left out when `synthetic` or `ignored`: the engine's own
//! notes), a `tool` part's `tool`, `state {status, input, metadata, time}`.
//! Read on a real `ZCode` store (engine 0.16.9, `docs/research/
//! tool-turn-history.md` § `ZCode`: key names and counts only) and in
//! `OpenCode`'s own message types (`packages/opencode/src/session/
//! message-v2.ts`, v1.x). A message the engine wrote for the model and not
//! the user (`ZCode`'s `semantics.uiVisibility = "hidden"`, a `synthetic`
//! message: reminders, background notices) is no request and ends no
//! turn; `ZCode`'s `timeline_event` (a model switch) is no answer.
//!
//! **What a call says.** A command (`command`), a file (`file_path`, or
//! `OpenCode`'s `filePath`), a folder, a search, a page; failed when its
//! state is `error`, `ZCode`'s `metadata.providerIsError` (a command's
//! non-zero exit) or `OpenCode`'s bash `metadata.exit` other than 0; the
//! lines an edit changed from `ZCode`'s `metadata.display {additions,
//! deletions}` or `OpenCode`'s `metadata.filediff {additions, deletions}`
//! (a write that doesn't say: files only). Only these fields are pulled
//! from a row (`json_extract`), never a file's text, and a tool's output
//! only for a command that may ship (AJ-E3706: `git … commit`, `gh pr
//! create`, `glab mr create`), its head only (`state.output`, 2 KB), for
//! the one parser (`common::shipped`).
//!
//! **`OpenCode` 2.x (AJ-E1620).** A 2.x store keeps a session's messages
//! in `session_message` (`type`, `seq`, `data`; `packages/core/src/
//! session/sql.ts` and `packages/schema/src/session-message.ts` at
//! f993a89d), its sessions in `session_v2`. A `user` row's words are its
//! `data.text`; an `assistant` row's `data.content` is its parts in order,
//! each tagged by `type`: `text`, `reasoning` (not read) and `tool` (`name`,
//! `state {status: streaming|running|completed|error, input, content,
//! error, metadata}`, `time {created, ran, completed}`), a call and its
//! result one item. Rows of the other kinds (`synthetic`, `system`,
//! `skill`, a user's own `shell`, `compaction`, `idle`, the switches) are
//! no request and no answer. A turn's key is its first row's `seq`. Failed
//! is a `state.status` of `error`, or a `metadata.exit` other than 0 where
//! a tool writes one; lines only where `metadata` says them (`filediff`);
//! a command's output is read for what it shipped from `state.content`'s
//! first text, its head only. A session the store keeps in
//! `session_message` is read there; one in `message` and `part` (a 1.x
//! store upgraded in place) as 1.x. An assistant row whose `content` isn't
//! a list, a part without its `type` or a user row without its words
//! refuses the read whole.
//!
//! **Safe beside the tool.** Every read goes through
//! `sqlite::open_tool_store` (read-only, the log joined while the tool
//! runs, `immutable` while it doesn't, a short busy wait), in one read
//! transaction of two queries, and a store not in this shape (no `message`
//! or `part` table, a message without its role) is refused whole.

use std::path::Path;

use juggler_adapter::excerpts::TaskTally;
use juggler_adapter::stored_turns::{
    STORED_INPUT_CHARS, STORED_MESSAGES_MAX, STORED_TEXT_CHARS, StoreStamp, StoredCall, StoredPart,
    StoredSpeaker, StoredTurn, StoredTurns, StoredWindow, store_parts,
};
use juggler_adapter::subagents::LinesChanged;
use rusqlite::{Connection, OptionalExtension};

/// One tool's store of this family.
#[derive(Debug)]
pub(crate) struct Family {
    /// The tool's name, for errors.
    pub tool: &'static str,
    /// The store's file name.
    pub db_file: &'static str,
    /// The folders the store sits in, nearest last (`cli/db` for `ZCode`),
    /// so another tool's file of the same name is never read.
    pub db_folders: &'static [&'static str],
    /// The name the tool summary knows a call by (`bash` → `Bash`), or
    /// the tool's own when it is that already.
    pub canonical: fn(&str) -> &str,
    /// Its 2.x line's `session_message` is read too (`OpenCode`'s).
    pub v2: bool,
}

/// Which of a family's lines keeps a session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    /// `message` and `part` (1.x, `ZCode`'s fork).
    V1,
    /// `session_message` (`OpenCode` 2.x).
    V2,
}

impl Family {
    /// The store and session a link names, when it is one of this family's.
    pub(crate) fn parts(&self, reference: &Path) -> Option<(std::path::PathBuf, String)> {
        let (db, id) = store_parts(reference, self.db_file)?;
        let folders_match = self
            .db_folders
            .iter()
            .rev()
            .zip(db.parent()?.ancestors())
            .all(|(want, at)| at.file_name().is_some_and(|name| name == *want));
        (db.file_name()? == self.db_file && folders_match).then_some((db, id))
    }
}

fn open(family: &Family, db: &Path) -> Option<Connection> {
    let conn = super::sqlite::open_tool_store(db, family.tool).ok()?;
    let tables: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('message', 'part')",
            [],
            |row| row.get(0),
        )
        .ok()?;
    let v2 = family.v2 && crate::opencode_store::has_table(&conn, "session_message");
    (tables == 2 || v2).then_some(conn)
}

/// The line that keeps session `id`: 2.x when its family reads 2.x and
/// `session_message` holds its requests or answers, else 1.x when the
/// store has its tables; `None` when neither can.
fn line_of(family: &Family, conn: &Connection, id: &str) -> Option<Line> {
    if family.v2 && crate::opencode_store::has_table(conn, "session_message") {
        let held: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM session_message
                 WHERE session_id = ?1 AND type IN ('user', 'assistant'))",
                [id],
                |row| row.get(0),
            )
            .ok()?;
        if held {
            return Some(Line::V2);
        }
    }
    let v1 = crate::opencode_store::has_table(conn, "message")
        && crate::opencode_store::has_table(conn, "part");
    v1.then_some(Line::V1)
}

/// The stamp from three lookups the store's own indexes answer, no
/// message row read (on a real session of 9,450 messages: a few
/// milliseconds at most, where its messages' newest change took 70 ms).
/// The engine moves the session's `time_updated` with every message and
/// part it writes (on a real `ZCode` store, at or after every one's).
fn stamp_in(family: &Family, conn: &Connection, id: &str) -> Option<StoreStamp> {
    if line_of(family, conn, id)? == Line::V2 {
        return stamp_v2(conn, id);
    }
    // A 2.x `OpenCode` store keeps its sessions in `session_v2`: the
    // session's time is then the two counts' word alone.
    let sessions = if crate::opencode_store::has_table(conn, "session") {
        "(SELECT COALESCE(MAX(time_updated), 0) FROM session WHERE id = ?1)"
    } else {
        "0"
    };
    conn.query_row(
        // `sessions` is one of two literals above, never input.
        &format!(
            "SELECT (SELECT COUNT(*) FROM message WHERE session_id = ?1), {sessions},
                    (SELECT COALESCE(MAX(rowid), 0) FROM part WHERE session_id = ?1)"
        ),
        [id],
        stamp_row,
    )
    .ok()
}

/// AJ-E1620: a 2.x session's stamp: its rows' count, their newest change
/// (a call's state is written into its row, the count the same) and its
/// newest row's `seq`.
fn stamp_v2(conn: &Connection, id: &str) -> Option<StoreStamp> {
    conn.query_row(
        "SELECT COUNT(*), COALESCE(MAX(time_updated), 0), COALESCE(MAX(seq), 0)
         FROM session_message WHERE session_id = ?1",
        [id],
        stamp_row,
    )
    .ok()
}

/// A stamp's row: the message count, the newest change and the newest
/// part's (1.x) or row's (2.x) number.
fn stamp_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<StoreStamp> {
    Ok(StoreStamp {
        messages: u64::try_from(row.get::<_, i64>(0)?).unwrap_or_default(),
        changed_ms: row.get(1)?,
        parts: u64::try_from(row.get::<_, i64>(2)?).unwrap_or_default(),
    })
}

impl Family {
    /// What the session a link names is now; `None` when it isn't one of
    /// this family's, or the store can't be read.
    pub(crate) fn stamp(&self, reference: &Path) -> Option<StoreStamp> {
        let (db, id) = self.parts(reference)?;
        stamp_in(self, &open(self, &db)?, &id)
    }

    /// The session's turns that `window` names; `None` when the link isn't
    /// one of this family's, the store can't be read, or a row isn't in the
    /// shape read (refused whole).
    pub(crate) fn read(&self, reference: &Path, window: StoredWindow) -> Option<StoredTurns> {
        let (db, id) = self.parts(reference)?;
        let conn = open(self, &db)?;
        // One snapshot for the stamp and both queries: a write between them
        // can't pair a stamp with rows it doesn't describe.
        conn.execute_batch("BEGIN DEFERRED").ok()?;
        let read = read_in(self, &conn, &id, window);
        let _ = conn.execute_batch("COMMIT");
        read
    }
}

impl crate::stored_turns::TurnStore for Family {
    fn owns(&self, reference: &Path) -> bool {
        self.parts(reference).is_some()
    }
    fn read(&self, reference: &Path, window: StoredWindow) -> Option<StoredTurns> {
        Family::read(self, reference, window)
    }
    fn stamp(&self, reference: &Path) -> Option<StoreStamp> {
        Family::stamp(self, reference)
    }
}

/// One message's row, as read.
struct Message {
    rowid: i64,
    user: bool,
    at_ms: Option<i64>,
    model: Option<String>,
    /// Written for the model, not by the user or for them.
    hidden: bool,
    parts: Vec<StoredPart>,
    /// A request's words were found in it.
    words: bool,
}

/// The first message a read takes: its rowid, and whether earlier ones
/// are left.
fn window_start(
    conn: &Connection,
    id: &str,
    window: StoredWindow,
) -> rusqlite::Result<(i64, i64, bool)> {
    window_start_by(
        window,
        |before, offset| {
            conn.query_row(
                "SELECT rowid FROM message WHERE session_id = ?1 AND rowid < ?2
                 ORDER BY rowid DESC LIMIT 1 OFFSET ?3",
                rusqlite::params![id, before, offset],
                |row| row.get(0),
            )
            .optional()
        },
        |start| {
            conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM message WHERE session_id = ?1 AND rowid < ?2)",
                rusqlite::params![id, start],
                |row| row.get(0),
            )
        },
    )
}

/// Where a read of `window` starts and where it stops (before), over a
/// session's rows keyed by a number that grows: from its key, or the row
/// [`STORED_MESSAGES_MAX`] back from where it stops (`nth_back(before,
/// offset)`); `None` when fewer rows are there.
pub(crate) fn window_keys<E>(
    window: StoredWindow,
    nth_back: impl FnOnce(i64, i64) -> Result<Option<i64>, E>,
) -> Result<(Option<i64>, i64), E> {
    let max = i64::try_from(STORED_MESSAGES_MAX).unwrap_or(i64::MAX);
    let before = match window {
        StoredWindow::From(key) => {
            return Ok((Some(i64::try_from(key).unwrap_or(i64::MAX)), i64::MAX));
        }
        StoredWindow::Before(key) => i64::try_from(key).unwrap_or(i64::MAX),
        StoredWindow::Last => i64::MAX,
    };
    Ok((nth_back(before, max - 1)?, before))
}

/// [`window_keys`], and whether rows earlier than its start are left
/// (`earlier_than`); a window that holds every row starts at `i64::MIN`.
fn window_start_by(
    window: StoredWindow,
    nth_back: impl FnOnce(i64, i64) -> rusqlite::Result<Option<i64>>,
    earlier_than: impl FnOnce(i64) -> rusqlite::Result<bool>,
) -> rusqlite::Result<(i64, i64, bool)> {
    match window_keys(window, nth_back)? {
        (Some(start), before) => Ok((start, before, earlier_than(start)?)),
        (None, before) => Ok((i64::MIN, before, false)),
    }
}

fn read_in(
    family: &Family,
    conn: &Connection,
    id: &str,
    window: StoredWindow,
) -> Option<StoredTurns> {
    let line = line_of(family, conn, id)?;
    let stamp = stamp_in(family, conn, id)?;
    let (start, before, earlier) = match line {
        Line::V1 => window_start(conn, id, window).ok()?,
        Line::V2 => window_start_v2(conn, id, window).ok()?,
    };
    let mut messages = match line {
        Line::V1 => messages(conn, id, start, before)?,
        Line::V2 => messages_v2(conn, id, start, before)?,
    };
    let over = messages.len().saturating_sub(STORED_MESSAGES_MAX);
    // A conversation that grew a great deal: its newest, and earlier ones
    // a page away.
    messages.drain(..over);
    let first = messages.first().map(|m| m.rowid);
    let sql = match line {
        Line::V1 => PARTS_V1,
        Line::V2 => PARTS_V2,
    };
    parts(family, conn, sql, id, start, before, &mut messages)?;
    Some(StoredTurns {
        stamp,
        turns: turns_of(messages),
        earlier: (earlier || over > 0)
            .then(|| first.and_then(|f| u64::try_from(f).ok()))
            .flatten(),
    })
}

fn messages(conn: &Connection, id: &str, start: i64, before: i64) -> Option<Vec<Message>> {
    let mut stmt = conn
        .prepare(
            "SELECT rowid, time_created,
                    json_extract(data, '$.role'),
                    json_extract(data, '$.time.completed'),
                    COALESCE(json_extract(data, '$.modelID'), json_extract(data, '$.modelId')),
                    COALESCE(json_extract(data, '$.synthetic'), 0),
                    json_extract(data, '$.semantics.uiVisibility'),
                    json_extract(data, '$.semantics.kind')
             FROM message
             WHERE session_id = ?1 AND rowid >= ?2 AND rowid < ?3
             ORDER BY rowid",
        )
        .ok()?;
    let rows = stmt
        .query_map(rusqlite::params![id, start, before], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<i64>>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, Option<String>>(7)?,
            ))
        })
        .ok()?;
    let mut out = Vec::new();
    for row in rows {
        let (rowid, created, role, completed, model, synthetic, visibility, kind) = row.ok()?;
        let user = match role.as_deref() {
            Some("user") => true,
            Some("assistant") => false,
            // Another speaker (the engine's own): no turn of the chat.
            Some(_) => continue,
            // A message without its role: not the shape read.
            None => return None,
        };
        let hidden = synthetic != 0
            || visibility.as_deref() == Some("hidden")
            || kind
                .as_deref()
                .is_some_and(|kind| kind == "timeline_event" || (user && kind != "user_prompt"));
        out.push(Message {
            rowid,
            user,
            at_ms: Some(completed.unwrap_or(created)),
            model: (!user).then_some(model).flatten(),
            hidden,
            parts: Vec::new(),
            words: false,
        });
    }
    Some(out)
}

/// AJ-E1620: the first 2.x row a read takes (its `seq`), as
/// [`window_start`] for 1.x: only requests and answers count.
fn window_start_v2(
    conn: &Connection,
    id: &str,
    window: StoredWindow,
) -> rusqlite::Result<(i64, i64, bool)> {
    window_start_by(
        window,
        |before, offset| {
            conn.query_row(
                "SELECT seq FROM session_message
                 WHERE session_id = ?1 AND type IN ('user', 'assistant') AND seq < ?2
                 ORDER BY seq DESC LIMIT 1 OFFSET ?3",
                rusqlite::params![id, before, offset],
                |row| row.get(0),
            )
            .optional()
        },
        |seq| {
            conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM session_message
                 WHERE session_id = ?1 AND type IN ('user', 'assistant') AND seq < ?2)",
                rusqlite::params![id, seq],
                |row| row.get(0),
            )
        },
    )
}

/// AJ-E1620: a 2.x session's requests and answers from `start` to before
/// `before`, each keyed by its `seq`; `None` when one isn't in the shape
/// read (a request without its words, an answer whose parts aren't a
/// list).
fn messages_v2(conn: &Connection, id: &str, start: i64, before: i64) -> Option<Vec<Message>> {
    let mut stmt = conn
        .prepare(
            "SELECT seq, type, time_created,
                    json_extract(data, '$.text'),
                    json_extract(data, '$.time.completed'),
                    json_extract(data, '$.model.id'),
                    json_type(data, '$.content')
             FROM session_message
             WHERE session_id = ?1 AND type IN ('user', 'assistant')
               AND seq >= ?2 AND seq < ?3
             ORDER BY seq",
        )
        .ok()?;
    let mut rows = stmt.query(rusqlite::params![id, start, before]).ok()?;
    let mut out = Vec::new();
    while let Some(row) = rows.next().ok()? {
        let seq: i64 = row.get(0).ok()?;
        let user = row.get::<_, String>(1).ok()? == "user";
        let created: i64 = row.get(2).ok()?;
        let completed = row.get::<_, Option<i64>>(4).ok().flatten();
        let mut message = Message {
            rowid: seq,
            user,
            at_ms: Some(completed.unwrap_or(created)),
            model: None,
            hidden: false,
            parts: Vec::new(),
            words: false,
        };
        if user {
            let words: String = row.get::<_, Option<String>>(3).ok()??;
            let words = words.trim();
            if !words.is_empty() {
                message.words = true;
                message
                    .parts
                    .push(StoredPart::Words(end_of(words, STORED_TEXT_CHARS)));
            }
        } else {
            if row.get::<_, Option<String>>(6).ok()?.as_deref() != Some("array") {
                return None;
            }
            message.model = row.get::<_, Option<String>>(5).ok().flatten();
        }
        out.push(message);
    }
    Some(out)
}

/// The end of `text`, at most `max` characters.
pub(crate) fn end_of(text: &str, max: usize) -> String {
    let count = text.chars().count();
    if count <= max {
        return text.to_owned();
    }
    format!("…{}", text.chars().skip(count - max).collect::<String>())
}

/// A string input, trimmed and cut, when it says something.
pub(crate) fn input(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
        .map(|text| text.chars().take(STORED_INPUT_CHARS).collect())
}

/// A call's input as the tool summary reads it: the fields that hold a
/// value.
pub(crate) fn input_json(fields: &[(&str, Option<String>)]) -> serde_json::Value {
    serde_json::Value::Object(
        fields
            .iter()
            .filter_map(|(key, value)| {
                Some(((*key).to_owned(), serde_json::Value::from(value.clone()?)))
            })
            .collect(),
    )
}

/// A call's arguments: an object, or JSON text that holds one; none
/// otherwise.
pub(crate) fn args_of(
    args: Option<&serde_json::Value>,
) -> serde_json::Map<String, serde_json::Value> {
    match args {
        Some(serde_json::Value::Object(map)) => map.clone(),
        Some(serde_json::Value::String(json)) => serde_json::from_str::<serde_json::Value>(json)
            .ok()
            .and_then(|value| value.as_object().cloned())
            .unwrap_or_default(),
        _ => serde_json::Map::new(),
    }
}

/// The words of a list of content parts: its `text` parts' `text`, joined
/// by `between`.
pub(crate) fn text_parts(parts: &[serde_json::Value], between: &str) -> String {
    parts
        .iter()
        .filter(|part| part.get("type").and_then(serde_json::Value::as_str) == Some("text"))
        .filter_map(|part| part.get("text").and_then(serde_json::Value::as_str))
        .collect::<Vec<_>>()
        .join(between)
}

/// 1.x: each part of a session's messages from `start` to before
/// `before`, in order, only the fields a turn needs.
const PARTS_V1: &str = "SELECT m.rowid,
                    json_extract(p.data, '$.type'),
                    json_extract(p.data, '$.text'),
                    COALESCE(json_extract(p.data, '$.synthetic'), 0)
                        OR COALESCE(json_extract(p.data, '$.ignored'), 0),
                    json_extract(p.data, '$.tool'),
                    json_extract(p.data, '$.state.status'),
                    json_extract(p.data, '$.state.input.command'),
                    json_extract(p.data, '$.state.input.description'),
                    COALESCE(json_extract(p.data, '$.state.input.file_path'),
                             json_extract(p.data, '$.state.input.filePath')),
                    json_extract(p.data, '$.state.input.path'),
                    json_extract(p.data, '$.state.input.pattern'),
                    json_extract(p.data, '$.state.input.query'),
                    json_extract(p.data, '$.state.input.url'),
                    json_extract(p.data, '$.state.input.subagent_type'),
                    COALESCE(json_extract(p.data, '$.state.metadata.providerIsError'), 0),
                    json_extract(p.data, '$.state.metadata.exit'),
                    COALESCE(json_extract(p.data, '$.state.metadata.display.additions'),
                             json_extract(p.data, '$.state.metadata.filediff.additions')),
                    COALESCE(json_extract(p.data, '$.state.metadata.display.deletions'),
                             json_extract(p.data, '$.state.metadata.filediff.deletions')),
                    json_extract(p.data, '$.state.time.start'),
                    (SELECT COUNT(*) FROM json_each(p.data, '$.state.input.todos')
                      WHERE COALESCE(json_extract(value, '$.status'), '') != 'cancelled'),
                    (SELECT COUNT(*) FROM json_each(p.data, '$.state.input.todos')
                      WHERE json_extract(value, '$.status') = 'completed'),
                    CASE WHEN json_extract(p.data, '$.state.input.command') LIKE '%commit%'
                           OR json_extract(p.data, '$.state.input.command') LIKE '%create%'
                         THEN substr(json_extract(p.data, '$.state.output'), 1, 2048) END
             FROM part p JOIN message m ON m.id = p.message_id
             WHERE m.session_id = ?1 AND m.rowid >= ?2 AND m.rowid < ?3
             ORDER BY m.rowid, p.rowid";

/// AJ-E1620: 2.x: each item of the answers' `content`, in the same
/// columns as [`PARTS_V1`] (an item's `name` for the tool, its call's
/// output read only for a command that may ship).
const PARTS_V2: &str = "SELECT m.seq,
                    json_extract(c.value, '$.type'),
                    json_extract(c.value, '$.text'),
                    0,
                    json_extract(c.value, '$.name'),
                    json_extract(c.value, '$.state.status'),
                    json_extract(c.value, '$.state.input.command'),
                    json_extract(c.value, '$.state.input.description'),
                    COALESCE(json_extract(c.value, '$.state.input.file_path'),
                             json_extract(c.value, '$.state.input.filePath')),
                    json_extract(c.value, '$.state.input.path'),
                    json_extract(c.value, '$.state.input.pattern'),
                    json_extract(c.value, '$.state.input.query'),
                    json_extract(c.value, '$.state.input.url'),
                    json_extract(c.value, '$.state.input.subagent_type'),
                    0,
                    json_extract(c.value, '$.state.metadata.exit'),
                    json_extract(c.value, '$.state.metadata.filediff.additions'),
                    json_extract(c.value, '$.state.metadata.filediff.deletions'),
                    json_extract(c.value, '$.time.created'),
                    (SELECT COUNT(*) FROM json_each(c.value, '$.state.input.todos')
                      WHERE COALESCE(json_extract(value, '$.status'), '') != 'cancelled'),
                    (SELECT COUNT(*) FROM json_each(c.value, '$.state.input.todos')
                      WHERE json_extract(value, '$.status') = 'completed'),
                    CASE WHEN json_extract(c.value, '$.state.input.command') LIKE '%commit%'
                           OR json_extract(c.value, '$.state.input.command') LIKE '%create%'
                         THEN substr(json_extract(c.value, '$.state.content[0].text'), 1, 2048) END
             FROM session_message m, json_each(m.data, '$.content') c
             WHERE m.session_id = ?1 AND m.type = 'assistant' AND m.seq >= ?2 AND m.seq < ?3
             ORDER BY m.seq, c.key";

#[allow(clippy::too_many_lines, reason = "one query's columns, read in order")]
fn parts(
    family: &Family,
    conn: &Connection,
    sql: &str,
    id: &str,
    start: i64,
    before: i64,
    messages: &mut [Message],
) -> Option<()> {
    let mut stmt = conn.prepare(sql).ok()?;
    let mut rows = stmt.query(rusqlite::params![id, start, before]).ok()?;
    let mut at = 0;
    while let Some(row) = rows.next().ok()? {
        let rowid: i64 = row.get(0).ok()?;
        while messages.get(at).is_some_and(|m| m.rowid < rowid) {
            at += 1;
        }
        let Some(message) = messages.get_mut(at).filter(|m| m.rowid == rowid) else {
            // A part of a message left out (another speaker, the window).
            continue;
        };
        let get = |n: usize| row.get::<_, Option<String>>(n).ok().flatten();
        let Some(kind) = get(1) else {
            // A part without its type: not the shape read.
            return None;
        };
        match kind.as_str() {
            "text" => {
                let synthetic = row.get::<_, Option<i64>>(3).ok().flatten().unwrap_or(0) != 0;
                let text = get(2)?;
                if synthetic || text.trim().is_empty() {
                    continue;
                }
                message.words = true;
                message
                    .parts
                    .push(StoredPart::Words(end_of(text.trim(), STORED_TEXT_CHARS)));
            }
            "tool" if !message.user => {
                let tool = get(4)?;
                let status = get(5);
                let int = |n: usize| row.get::<_, Option<i64>>(n).ok().flatten();
                let exit = int(15);
                let failed = status.as_deref() == Some("error")
                    || int(14).unwrap_or(0) != 0
                    || exit.is_some_and(|code| code != 0);
                let canonical = (family.canonical)(&tool);
                let fields = [
                    ("command", input(get(6))),
                    ("description", input(get(7))),
                    ("file_path", input(get(8))),
                    ("path", input(get(9))),
                    ("pattern", input(get(10))),
                    ("query", input(get(11))),
                    ("url", input(get(12))),
                    ("subagent_type", input(get(13))),
                ];
                let json = input_json(&fields);
                let changed = if failed {
                    Vec::new()
                } else {
                    let files = crate::tool_summary::edited_files(canonical, &json);
                    if files.is_empty() {
                        Vec::new()
                    } else {
                        fields[2].1.iter().cloned().collect()
                    }
                };
                let lines = match (int(16), int(17)) {
                    (Some(added), Some(removed)) if !changed.is_empty() => Some(LinesChanged {
                        added: u64::try_from(added).unwrap_or_default(),
                        removed: u64::try_from(removed).unwrap_or_default(),
                    }),
                    _ => None,
                };
                // AJ-E3706: what a command shipped, from its output's head.
                let shipped = match (fields[0].1.as_deref(), get(21)) {
                    (Some(command), Some(output)) => crate::common::shipped::parse(
                        command,
                        if failed { Some(1) } else { exit },
                        &output,
                    ),
                    _ => Vec::new(),
                };
                let [
                    command,
                    description,
                    file_path,
                    path,
                    pattern,
                    query,
                    _,
                    subagent_type,
                ] = fields.map(|(_, value)| value);
                message.parts.push(StoredPart::Call(Box::new(StoredCall {
                    line: crate::tool_summary::summarize(canonical, &json),
                    tool,
                    description,
                    command,
                    file_path,
                    path,
                    pattern,
                    query,
                    subagent_type,
                    at_ms: int(18),
                    done: matches!(status.as_deref(), Some("completed" | "error")),
                    failed,
                    outcome_unknown: false,
                    changed,
                    lines,
                    // AJ-E3708: a `todos` list it wrote (`TodoWrite`,
                    // `todowrite`), as a count.
                    tasks: match (int(19), int(20)) {
                        (Some(total), Some(done)) if total > 0 => Some(TaskTally {
                            done: u32::try_from(done).unwrap_or(0),
                            total: u32::try_from(total).unwrap_or(0),
                        }),
                        _ => None,
                    },
                    shipped,
                })));
            }
            // Reasoning, step marks, files, compaction notes: not a turn's
            // words or work.
            _ => {}
        }
    }
    Some(())
}

/// Messages to turns: one speaker's messages in a row are one turn; a
/// message for the model only is passed (it ends no turn); a user's
/// message is a request only with words of theirs.
fn turns_of(messages: Vec<Message>) -> Vec<StoredTurn> {
    let mut turns: Vec<StoredTurn> = Vec::new();
    for message in messages {
        if message.hidden || (message.user && !message.words) {
            continue;
        }
        let speaker = if message.user {
            StoredSpeaker::You
        } else {
            StoredSpeaker::Assistant
        };
        match turns.last_mut() {
            Some(turn) if turn.speaker == speaker => {
                turn.parts.extend(message.parts);
                turn.at_ms = message.at_ms.or(turn.at_ms);
                if message.model.is_some() {
                    turn.model = message.model;
                }
            }
            _ => turns.push(StoredTurn {
                key: u64::try_from(message.rowid).unwrap_or_default(),
                speaker,
                at_ms: message.at_ms,
                model: message.model,
                parts: message.parts,
            }),
        }
    }
    turns
}
