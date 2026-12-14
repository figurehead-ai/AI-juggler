//! AJ-E2108: a session's last messages, for its page. Since 0.3.5 the
//! page follows the conversation (ADR-0024, `feed`); this one-shot read
//! stays one release for its command's callers, on the feed's reader.
//!
//! Read while the page shows, never before and never in the background:
//! the end of its transcript (the adapters' `last_turns`, a bounded
//! window from the end), up to [`TURNS`] turns with their tool calls in a
//! few words, with keys and tokens taken out by the same patterns a
//! context pack's redaction uses (D-14, `juggler_handover::redaction`).
//! A page that follows a working session asks again with the file's
//! stamp: an unchanged file answers `unchanged` from its metadata alone.
//! Kept nowhere: nothing here writes a file, a setting, a log line or the
//! search index; the text goes to the page and nowhere else. Off in
//! Settings, nothing is read at all.

use std::cell::Cell;
use std::path::Path;
use std::sync::Arc;

use juggler_adapters::conversation_feed::{Lines, TurnLog};
use juggler_adapters::last_turns::{Back, Follow, read_forward, scan_back, stamp};

use super::feed::dto::{TurnInfo, turn_info};
use crate::error::AppResult;
use crate::state::AppState;

/// The setting: `"0"` turns last messages off; anything else (unset
/// included) leaves them on.
pub const SETTING_KEY: &str = "show_last_messages";

/// The most turns one read returns, unless the page asks for fewer.
pub const TURNS: usize = 30;

/// The most turns a page may ask for at once.
pub const TURNS_MAX: usize = 60;

/// A session's last messages, or why there are none.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct LastMessagesInfo {
    /// `shown`; `unchanged` (the stamp the page has is current);
    /// `off` (the setting); `none` (no transcript on this Mac: a chat
    /// its app keeps on its servers); `compressed` (a finished rollout
    /// the tool stored compressed); `unreadable`.
    pub state: String,
    /// The turns, oldest first (empty unless `shown`).
    pub turns: Vec<TurnInfo>,
    /// How many keys or tokens were taken out.
    pub redacted: u32,
    /// Where these turns start in the transcript: pass it as `before`
    /// for earlier ones, or as `from` to follow along; `null` when they
    /// reach its start.
    #[ts(type = "number | null")]
    pub earlier: Option<u64>,
    /// The transcript's stamp when read: pass it as `known` to hear
    /// `unchanged` while it is.
    pub stamp: Option<String>,
}

impl LastMessagesInfo {
    pub(crate) fn without(state: &str) -> Self {
        Self {
            state: state.to_owned(),
            turns: Vec::new(),
            redacted: 0,
            earlier: None,
            stamp: None,
        }
    }
}

/// What the page asks for: the last turns (none set), the ones `before`
/// an offset, or everything `from` one; `known` is the stamp it shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ask {
    /// The stamp of the turns the page shows.
    pub known: Option<String>,
    /// Earlier turns: before this offset.
    pub before: Option<u64>,
    /// Follow along: everything from this offset.
    pub from: Option<u64>,
    /// How many turns (at most [`TURNS_MAX`]).
    pub max: Option<usize>,
}

/// Whether the user leaves last messages on (the default).
#[must_use]
pub fn enabled(state: &Arc<AppState>) -> bool {
    state
        .storage
        .lock()
        .ok()
        .and_then(|storage| storage.app_settings().get(SETTING_KEY).ok().flatten())
        .is_none_or(|raw| raw != "0")
}

/// Core: `account`'s conversation `id`'s last messages.
///
/// # Errors
///
/// None today; the result says what it couldn't read.
pub fn last_messages_impl(
    state: &Arc<AppState>,
    account_id: &str,
    conversation_id: &str,
    ask: &Ask,
) -> AppResult<LastMessagesInfo> {
    Ok(answer(
        enabled(state),
        || state.conversations.path_of(account_id, conversation_id),
        ask,
    ))
}

/// Off: nothing is looked up or read. On: the transcript `find` names.
fn answer(
    on: bool,
    find: impl FnOnce() -> Option<std::path::PathBuf>,
    ask: &Ask,
) -> LastMessagesInfo {
    if !on {
        return LastMessagesInfo::without("off");
    }
    read(find().as_deref(), ask)
}

/// The last messages of the transcript at `path` (none: no transcript),
/// redacted.
#[must_use]
pub fn read(path: Option<&Path>, ask: &Ask) -> LastMessagesInfo {
    read_by(path, ask, Lines::Session)
}

/// AJ-E1520 (0.2): the same for a subagent's own transcript (its lines
/// are all the subagent's).
#[must_use]
pub fn read_subagent(path: Option<&Path>, ask: &Ask) -> LastMessagesInfo {
    read_by(path, ask, Lines::Subagent)
}

fn read_by(path: Option<&Path>, ask: &Ask, lines: Lines) -> LastMessagesInfo {
    read_page(path, ask, lines, false).0
}

thread_local! {
    /// Transcript bytes this thread's reads parsed, for the tests that
    /// hold a page to what was written since the last one (AJ-E805 R3).
    static PARSED: Cell<u64> = const { Cell::new(0) };
}

/// How many transcript bytes this thread's reads have parsed so far
/// (AJ-E805 R3: a page's turn reads are measured by it).
#[must_use]
pub fn parsed() -> u64 {
    PARSED.with(Cell::get)
}

fn parsed_more(bytes: u64) {
    PARSED.with(|parsed| parsed.replace(parsed.get().saturating_add(bytes)));
}

/// AJ-E805 R3: a read of a transcript's end that goes on as the file
/// grows ([`Follow`]): [`read_following`] starts one, [`read_on`] feeds it
/// what was appended since. In memory only, never written anywhere.
#[derive(Debug)]
pub struct Following {
    follow: Follow,
    generation: u32,
}

impl Following {
    /// Lets go of its turns that start before `offset` (kept elsewhere as
    /// what they were).
    pub fn keep_from(&mut self, offset: u64) {
        self.follow.keep_from(offset);
    }

    /// Where its reading of the file is.
    #[must_use]
    pub fn offset(&self) -> u64 {
        self.follow.offset()
    }
}

/// [`read`], and, for a transcript file whose end it read (not a store's
/// conversation, not an earlier page), the [`Following`] that goes on
/// from it.
#[must_use]
pub fn read_following(path: &Path, ask: &Ask) -> (LastMessagesInfo, Option<Following>) {
    read_page(Some(path), ask, Lines::Session, ask.before.is_none())
}

/// AJ-E805 R3: what `following` holds once fed what was appended to the
/// transcript at `path` since its last read: what [`read`] from its first
/// turn on (`Ask::from`) gives, parsing only the bytes appended. `None`
/// when the file isn't read on (written over, replaced, shorter, or grown
/// past a window at once): read it again with [`read_following`].
/// `Some(None)` when no line came whole since: its turns are as they were.
#[must_use]
pub fn read_on(path: &Path, following: &mut Following) -> Option<Option<LastMessagesInfo>> {
    let now = stamp(path).ok();
    let read = following.follow.grow(path).ok()??;
    parsed_more(read);
    if following.follow.log_mut().take_delta().is_empty() {
        return Some(None);
    }
    Some(Some(info_of(
        following.follow.log(),
        following.generation,
        true,
        now,
    )))
}

/// A log's turns as a read answers them.
fn info_of(log: &TurnLog, generation: u32, open: bool, stamp: Option<String>) -> LastMessagesInfo {
    let layout = log.layout();
    let turns = log.turns();
    let last = turns.len().saturating_sub(1);
    let open = open && log.last_open();
    let turns: Vec<TurnInfo> = turns
        .iter()
        .enumerate()
        .map(|(index, turn)| turn_info(turn, generation, open && index == last, layout))
        .collect();
    LastMessagesInfo {
        state: "shown".to_owned(),
        redacted: turns.iter().map(|turn| turn.redacted).sum(),
        turns,
        earlier: log.earlier(),
        stamp,
    }
}

/// The read `ask` names of `path`, and, when `follow`, the
/// [`Following`] that goes on from it.
fn read_page(
    path: Option<&Path>,
    ask: &Ask,
    lines: Lines,
    follow: bool,
) -> (LastMessagesInfo, Option<Following>) {
    let Some(path) = path else {
        return (LastMessagesInfo::without("none"), None);
    };
    if juggler_adapters::stored_turns::is_store(path) {
        return (read_stored(path, ask, lines), None);
    }
    let now = stamp(path).ok();
    // The page shows the end already and the file hasn't changed: no read.
    if ask.before.is_none() && now.is_some() && ask.known == now {
        let info = LastMessagesInfo {
            stamp: now,
            ..LastMessagesInfo::without("unchanged")
        };
        return (info, None);
    }
    let max = ask.max.unwrap_or(TURNS).clamp(1, TURNS_MAX);
    // The feed's own reader and redaction (ADR-0024).
    let template = super::feed::template(lines);
    let read = match (ask.before, ask.from) {
        (Some(before), _) => scan_back(path, Some(before), max, &template),
        (None, Some(from)) => read_forward(path, from, max, &template),
        (None, None) => scan_back(path, None, max, &template),
    };
    match read {
        Ok(Back::Page(page)) => {
            parsed_more(page.read);
            let generation = super::feed::generation_of(path, page.file, 0);
            let info = info_of(&page.log, generation, ask.before.is_none(), now);
            let following = follow
                .then(|| Follow::after(path, page).ok())
                .flatten()
                .map(|follow| Following { follow, generation });
            (info, following)
        }
        Ok(Back::Compressed) => (LastMessagesInfo::without("compressed"), None),
        Err(_) => (LastMessagesInfo::without("unreadable"), None),
    }
}

/// AJ-E3705 Part C: the same of a conversation a tool keeps in a store
/// (its link, `<store>#<id>`): its adapter's turns, through the feed's
/// bounds and redaction, keyed by their rows (the offsets a page passes
/// back), stamped by the session's rows.
fn read_stored(path: &Path, ask: &Ask, lines: Lines) -> LastMessagesInfo {
    use juggler_adapter::stored_turns::StoredWindow;
    let now = stamp(path).ok();
    if ask.before.is_none() && now.is_some() && ask.known == now {
        return LastMessagesInfo {
            stamp: now,
            ..LastMessagesInfo::without("unchanged")
        };
    }
    let max = ask.max.unwrap_or(TURNS).clamp(1, TURNS_MAX);
    let window = match (ask.before, ask.from) {
        (Some(before), _) => StoredWindow::Before(before),
        (None, Some(from)) => StoredWindow::From(from),
        (None, None) => StoredWindow::Last,
    };
    // The feed's own store reader (AJ-E1620): following along, the turns
    // from where it asked, the rest the next read's.
    let Some(page) = super::feed::stored_page(path, window, max, lines) else {
        return LastMessagesInfo::without("unreadable");
    };
    let (turns, earlier) = (page.turns, page.earlier);
    let generation = super::feed::generation_of(path, 0, 0);
    let last = turns.len().saturating_sub(1);
    let open = ask.before.is_none();
    let turns: Vec<TurnInfo> = turns
        .iter()
        .enumerate()
        .map(|(index, turn)| {
            turn_info(
                turn,
                generation,
                open && index == last,
                juggler_adapters::conversation_feed::Layout::Stretches,
            )
        })
        .collect();
    LastMessagesInfo {
        state: "shown".to_owned(),
        redacted: turns.iter().map(|turn| turn.redacted).sum(),
        turns,
        earlier,
        stamp: now,
    }
}

/// A transcript's last `max` turns as its page shows them (the same
/// redaction), for a read that uses them now and keeps them nowhere;
/// `None` when they can't be shown.
#[must_use]
pub fn shown_turns(path: &Path, max: usize) -> Option<Vec<TurnInfo>> {
    let page = read(
        Some(path),
        &Ask {
            max: Some(max),
            ..Ask::default()
        },
    );
    // D-196: Bot's progress-note turns are left out of every read that
    // uses them (Bot's quotes, its turn tool): never fed back in.
    (page.state == "shown").then(|| crate::features::reports::note_turns::without_notes(page.turns))
}

/// A turn's words: its text blocks, joined.
#[must_use]
pub fn words_of(turn: &TurnInfo) -> String {
    turn.blocks
        .iter()
        .filter(|b| b.kind == "text")
        .map(|b| b.text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turn(kind: &str, text: &str) -> String {
        serde_json::json!({
            "type": kind,
            "message": {"role": kind, "content": [{"type": "text", "text": text}]},
        })
        .to_string()
    }

    fn command(line: &str) -> String {
        serde_json::json!({
            "type": "assistant",
            "message": {"role": "assistant", "content": [{"type": "tool_use", "id": "t", "name": "Bash", "input": {"command": line}}]},
        })
        .to_string()
    }

    fn transcript(lines: &[String]) -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.jsonl");
        std::fs::write(&path, lines.join("\n") + "\n").unwrap();
        (dir, path)
    }

    fn all_text(info: &LastMessagesInfo) -> String {
        info.turns
            .iter()
            .flat_map(|t| t.blocks.iter())
            .flat_map(|b| std::iter::once(b.text.clone()).chain(b.steps.iter().cloned()))
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn an_api_key_in_a_turn_shows_redacted() {
        let (_dir, path) = transcript(&[
            turn(
                "user",
                "Use the key sk-ant-api03-abcdefghijklmnop to call it",
            ),
            turn(
                "assistant",
                "Set OPENAI_API_KEY=sk-proj-1234567890abcdef and Authorization: Bearer eyJhbGciOiJIUzI1NiJ9.payload",
            ),
            command(
                "curl -H 'Authorization: Bearer eyJzZWNyZXQiOiJ2YWx1ZSJ9.sig' https://example.test",
            ),
        ]);
        let info = read(Some(&path), &Ask::default());
        assert_eq!(info.state, "shown");
        let all = all_text(&info);
        for secret in [
            "abcdefghijklmnop",
            "1234567890abcdef",
            "eyJhbGciOiJIUzI1NiJ9",
            "eyJzZWNyZXQiOiJ2YWx1ZSJ9",
        ] {
            // The message never prints the value (CodeQL: a secret in a log).
            assert!(
                !all.contains(secret),
                "a test secret leaked into the shown text"
            );
        }
        assert!(all.contains("•••"), "{all}");
        assert!(info.redacted >= 4, "{info:?}");
        assert_eq!(info.turns[0].speaker, "you");
        assert_eq!(info.turns[1].speaker, "assistant");
        assert_eq!(info.turns[1].blocks[1].kind, "steps");
    }

    #[test]
    fn a_private_key_block_is_taken_out_whole() {
        let (_dir, path) = transcript(&[turn(
            "user",
            "here:\n-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXk\n-----END OPENSSH PRIVATE KEY-----\nthanks",
        )]);
        let text = &read(Some(&path), &Ask::default()).turns[0].blocks[0].text;
        assert!(
            !text.contains("b3BlbnNzaC1rZXk"),
            "the key block leaked into the shown text"
        );
        assert!(
            text.starts_with("here:") && text.ends_with("thanks"),
            "the words around the key block were lost"
        );
    }

    #[test]
    fn up_to_thirty_turns_and_a_cursor_for_earlier_ones() {
        let lines: Vec<String> = (0..40)
            .flat_map(|n| {
                [
                    turn("user", &format!("ask {n}")),
                    turn("assistant", &format!("answer {n}")),
                ]
            })
            .collect();
        let (_dir, path) = transcript(&lines);
        let info = read(Some(&path), &Ask::default());
        assert_eq!(info.turns.len(), TURNS);
        assert_eq!(info.turns.last().unwrap().blocks[0].text, "answer 39");
        // The whole file fit the first window: the cursor is where the
        // shown turns start, and earlier ones come from before it.
        let cursor = info.earlier.expect("more before");
        let before = read(
            Some(&path),
            &Ask {
                before: Some(cursor),
                ..Ask::default()
            },
        );
        assert_eq!(before.turns.len(), TURNS);
        assert_eq!(before.turns.last().unwrap().blocks[0].text, "answer 24");
        assert_eq!(before.turns[0].blocks[0].text, "ask 10");
        let first = read(
            Some(&path),
            &Ask {
                before: before.earlier,
                ..Ask::default()
            },
        );
        assert_eq!(first.turns.len(), 80 - 2 * TURNS);
        assert_eq!(first.turns[0].blocks[0].text, "ask 0");
        assert_eq!(first.earlier, None, "it reaches the start");
        // Asking for more than the most is held to it.
        let many = read(
            Some(&path),
            &Ask {
                max: Some(1_000),
                ..Ask::default()
            },
        );
        assert_eq!(many.turns.len(), TURNS_MAX);
    }

    #[test]
    fn an_unchanged_transcript_answers_unchanged_without_reading_turns() {
        let (_dir, path) = transcript(&[turn("user", "hello"), turn("assistant", "hi")]);
        let first = read(Some(&path), &Ask::default());
        let known = first.stamp.clone();
        assert!(known.is_some());
        let again = read(
            Some(&path),
            &Ask {
                known: known.clone(),
                ..Ask::default()
            },
        );
        assert_eq!(again.state, "unchanged");
        assert!(again.turns.is_empty());
        assert_eq!(again.stamp, known);
        // Once it grows, the read is a real one again.
        let mut more = std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap();
        std::io::Write::write_all(&mut more, format!("{}\n", turn("user", "more")).as_bytes())
            .unwrap();
        let grown = read(
            Some(&path),
            &Ask {
                known,
                from: first.earlier.or(Some(0)),
                ..Ask::default()
            },
        );
        assert_eq!(grown.state, "shown");
        assert_eq!(grown.turns.len(), 3);
    }

    #[test]
    fn no_transcript_or_a_compressed_one_says_so_and_reads_nothing() {
        assert_eq!(read(None, &Ask::default()).state, "none");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("rollout.jsonl.zst");
        std::fs::write(&path, b"x").unwrap();
        assert_eq!(read(Some(&path), &Ask::default()).state, "compressed");
        assert_eq!(
            read(Some(&dir.path().join("gone.jsonl")), &Ask::default()).state,
            "unreadable"
        );
    }

    #[test]
    fn off_in_settings_no_transcript_is_looked_up_or_read() {
        let (_dir, path) = transcript(&[turn("user", "hello")]);
        let mut looked = false;
        let info = answer(
            false,
            || {
                looked = true;
                Some(path.clone())
            },
            &Ask::default(),
        );
        assert_eq!(info.state, "off");
        assert!(info.turns.is_empty());
        assert!(!looked, "off reads nothing");
        assert_eq!(
            answer(true, || Some(path.clone()), &Ask::default()).state,
            "shown"
        );
    }

    #[test]
    fn nothing_is_kept_written_or_logged() {
        // The page's text lives in this read's answer and the followed
        // feeds' memory only (0.3.5, ADR-0024): these modules write no
        // file or setting, log nothing and feed no index.
        for source in [
            include_str!("last_messages.rs"),
            include_str!("feed/mod.rs"),
            include_str!("feed/watch.rs"),
            include_str!("feed/dto.rs"),
            include_str!("../../../../juggler-adapters/src/conversation_feed.rs"),
            include_str!("../../../../juggler-adapters/src/conversation_lines.rs"),
            include_str!("../../../../juggler-adapters/src/last_turns.rs"),
        ] {
            let code = source.split("#[cfg(test)]").next().unwrap();
            for word in [
                "fs::write",
                "File::create",
                "OpenOptions",
                ".set(",
                "tracing::",
                "log::",
                "println!",
                "eprintln!",
                "transcript_index",
                "outside_search",
            ] {
                assert!(
                    !code.contains(word),
                    "last messages must keep nothing: {word}"
                );
            }
        }
        // Reading leaves the folder as it was.
        let (dir, path) = transcript(&[turn("user", "hello")]);
        let before = std::fs::read_dir(dir.path()).unwrap().count();
        let _ = read(Some(&path), &Ask::default());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), before);
    }
}
