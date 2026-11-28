//! AJ-E2329: a conversation's watches of its published Artifacts, which a
//! move to another account turns off.
//!
//! When Claude publishes an Artifact and watches it for comments, Claude
//! Code keeps that in the conversation's own history: a bookkeeping line
//! `{"type":"artifact-comment-monitor","v":1,"sessionId":<id>,"artifacts":
//! {<page>: {"state":"armed"|"stopped","writtenAtMs":…,"title":…}}}`,
//! written again whenever the set changes (read from histories on disk,
//! Claude Code 2.1.325 and 2.1.330, 2026-11-28; `known_formats.json`'s
//! `comment_watch_line`). On resume it reads the lines of its own id in
//! order, each newer line standing for every page watched now (a page
//! left out is no longer watched; a stopped one stays stopped), and starts
//! watching again every page still `armed`.
//!
//! A page belongs to the claude.ai account (and organization) that
//! published it. Moved to another account, the history still says
//! `armed`, the other account can't watch the page, and Claude Code says
//! so once per page on every resume ("Artifact comment monitor for … didn't
//! resume"; 17 at once on the maintainer's moved conversation, 2026-11-28).
//! So a move between two accounts adds one line of the same kind to each
//! moved history with pages still watched: the pages it stopped, as they
//! were, and none watched. Claude Code reads it as "nothing to restart".
//! The pages themselves, their comments and the source account's history
//! of them are never touched; publishing again from the other account
//! makes a page of its own there.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read as _;
use std::path::Path;

/// The line's `type`, quoted as it is in the history (found by bytes).
const NEEDLE: &[u8] = b"\"artifact-comment-monitor\"";
/// The line's `type`.
const KIND: &str = "artifact-comment-monitor";
/// The line's format the move knows.
const V: u64 = 1;
/// How many stopped pages the line keeps (Claude Code keeps 64).
const KEPT: usize = 64;
/// How much of a history is read at once.
const CHUNK: usize = 8 << 20;

/// What a history says of its conversation's watched pages.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Watches {
    /// The pages still watched, by their id.
    pub armed: Vec<String>,
    /// The line that turns them off (the stopped pages kept as they
    /// were), when any is watched and every line was of the known format.
    pub line: Option<String>,
    /// A line of this kind in a format the move doesn't know.
    pub unknown: bool,
}

/// Reads `history`'s watch lines for `conversation` (lines of another
/// conversation, which a fork carries over, are left out). A history
/// that can't be read has none.
pub(super) fn read(history: &Path, conversation: &str) -> Watches {
    let scan = scan(history, conversation, u64::MAX);
    let armed = armed(&scan.now);
    let stopping: BTreeSet<String> = armed.iter().cloned().collect();
    let line = (!armed.is_empty() && !scan.unknown)
        .then(|| line_without(conversation, &scan.now, &stopping));
    Watches {
        armed,
        line,
        unknown: scan.unknown,
    }
}

/// AJ-E2329 R9: what a history an older move took to another account
/// still watches of what it watched when it moved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Left {
    /// The pages watched when it moved (its first `at` bytes) and still
    /// watched now; a page first watched since is the new account's.
    pub stale: Vec<String>,
    /// The line that stops those (everything else as it is), when any.
    pub line: Option<String>,
    /// A line of this kind in a format the move doesn't know.
    pub unknown: bool,
}

/// AJ-E2329 R9: [`Left`] for `history` of `conversation`, `at` its bytes
/// when it moved. One pass; remembered while the file is the same (the
/// ownership check reads it each time Settings opens).
pub(super) fn left(history: &Path, conversation: &str, at: u64) -> Left {
    let stamp = std::fs::metadata(history)
        .ok()
        .map(|meta| (meta.len(), meta.modified().ok()));
    let key = (history.to_path_buf(), conversation.to_owned(), at, stamp);
    let memo = MEMO
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, found)) = memo.iter().find(|(k, _)| *k == key) {
        return found.clone();
    }
    drop(memo);
    let scan = scan(history, conversation, at);
    let then: BTreeSet<String> = armed(&scan.then).into_iter().collect();
    let stale: Vec<String> = armed(&scan.now)
        .into_iter()
        .filter(|page| then.contains(page))
        .collect();
    let stopping: BTreeSet<String> = stale.iter().cloned().collect();
    let found = Left {
        line: (!stale.is_empty() && !scan.unknown)
            .then(|| line_without(conversation, &scan.now, &stopping)),
        stale,
        unknown: scan.unknown,
    };
    let mut memo = MEMO
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if memo.len() >= MEMO_MAX {
        memo.clear();
    }
    memo.push((key, found.clone()));
    found
}

/// What [`left`] read, by file (its path, conversation, bytes at the move,
/// and size and time of last write).
type MemoKey = (
    std::path::PathBuf,
    String,
    u64,
    Option<(u64, Option<std::time::SystemTime>)>,
);
static MEMO: std::sync::Mutex<Vec<(MemoKey, Left)>> = std::sync::Mutex::new(Vec::new());
/// How many histories [`left`] remembers.
const MEMO_MAX: usize = 256;

/// The watched pages, merged as Claude Code merges them: after the
/// history's first `at` bytes, and after all of it.
#[derive(Default)]
struct Scan {
    then: BTreeMap<String, serde_json::Value>,
    now: BTreeMap<String, serde_json::Value>,
    unknown: bool,
}

fn scan(history: &Path, conversation: &str, at: u64) -> Scan {
    let mut out = Scan::default();
    lines_with(history, NEEDLE, &mut |line, end| {
        let Ok(value) = serde_json::from_slice::<serde_json::Value>(line) else {
            return;
        };
        if value.get("type").and_then(serde_json::Value::as_str) != Some(KIND)
            || value.get("sessionId").and_then(serde_json::Value::as_str) != Some(conversation)
        {
            return;
        }
        let pages = value
            .get("artifacts")
            .and_then(serde_json::Value::as_object);
        match (value.get("v").and_then(serde_json::Value::as_u64), pages) {
            (Some(V), Some(pages)) => {
                let newer: BTreeMap<String, serde_json::Value> = pages
                    .iter()
                    .map(|(page, entry)| (page.clone(), entry.clone()))
                    .collect();
                out.now = merged(std::mem::take(&mut out.now), newer);
                if end <= at {
                    out.then = out.now.clone();
                }
            }
            _ => out.unknown = true,
        }
    });
    out
}

/// The pages `state` watches.
fn armed(state: &BTreeMap<String, serde_json::Value>) -> Vec<String> {
    state
        .iter()
        .filter(|(_, entry)| state_of(entry) == Some("armed"))
        .map(|(page, _)| page.clone())
        .collect()
}

/// An entry's state, when it is one the line knows.
fn state_of(entry: &serde_json::Value) -> Option<&str> {
    let state = entry.get("state")?.as_str()?;
    let written = entry.get("writtenAtMs")?.as_f64()?;
    (written.is_finite() && matches!(state, "armed" | "stopped")).then_some(state)
}

/// When an entry was written (`missing`: one without a time).
fn written(entry: &serde_json::Value, missing: f64) -> f64 {
    entry
        .get("writtenAtMs")
        .and_then(serde_json::Value::as_f64)
        .filter(|ms| ms.is_finite())
        .unwrap_or(missing)
}

/// The watched pages after `newer`, as Claude Code reads them: the newer
/// line's pages, and an older stopped page it left out (or that stopped
/// after the newer line watched it again); an older watched page the
/// newer line left out is no longer watched.
fn merged(
    older: BTreeMap<String, serde_json::Value>,
    mut newer: BTreeMap<String, serde_json::Value>,
) -> BTreeMap<String, serde_json::Value> {
    for (page, old) in older {
        if state_of(&old) != Some("stopped") {
            continue;
        }
        let stopped_at = written(&old, f64::INFINITY);
        let replace = match newer.get(&page) {
            Some(now) => match state_of(now) {
                Some("stopped") => stopped_at > written(now, f64::INFINITY),
                Some(_) => stopped_at >= written(now, f64::NEG_INFINITY),
                None => true,
            },
            None => true,
        };
        if replace {
            newer.insert(page, old);
        }
    }
    newer
}

/// The line that leaves `conversation` watching everything in `state`
/// but `drop`: the rest as it was (the watched first, then the stopped,
/// newest first, as many as Claude Code keeps).
fn line_without(
    conversation: &str,
    state: &BTreeMap<String, serde_json::Value>,
    drop: &BTreeSet<String>,
) -> String {
    let mut kept: Vec<(&String, &serde_json::Value)> = state
        .iter()
        .filter(|(page, entry)| !drop.contains(*page) && state_of(entry).is_some())
        .collect();
    kept.sort_by(|a, b| {
        let stopped = |entry: &serde_json::Value| state_of(entry) == Some("stopped");
        stopped(a.1).cmp(&stopped(b.1)).then(
            written(b.1, 0.0)
                .partial_cmp(&written(a.1, 0.0))
                .unwrap_or(std::cmp::Ordering::Equal),
        )
    });
    let pages: serde_json::Map<String, serde_json::Value> = kept
        .into_iter()
        .take(KEPT)
        .map(|(page, entry)| (page.clone(), entry.clone()))
        .collect();
    serde_json::json!({
        "type": KIND,
        "v": V,
        "sessionId": conversation,
        "artifacts": pages,
    })
    .to_string()
}

/// Calls `each` with every whole line of `path` that holds `needle` and
/// the file's byte just after it (its line end included), reading the
/// file once, a chunk at a time (a history can be a gigabyte; only the
/// lines that match are parsed).
fn lines_with(path: &Path, needle: &[u8], each: &mut dyn FnMut(&[u8], u64)) {
    let Ok(mut file) = std::fs::File::open(path) else {
        return;
    };
    let finder = memchr::memmem::Finder::new(needle);
    let mut buffer: Vec<u8> = Vec::with_capacity(CHUNK);
    let mut chunk = vec![0_u8; CHUNK];
    let mut base = 0_u64;
    loop {
        let read = match file.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(read) => read,
        };
        // Only whole lines are searched, each once: what is carried over
        // is the start of a line not yet ended.
        let carried = buffer.len();
        buffer.extend_from_slice(&chunk[..read]);
        let Some(last_end) = memchr::memrchr(b'\n', &buffer[carried..]).map(|n| carried + n) else {
            continue;
        };
        let mut at = 0;
        while let Some(hit) = finder.find(&buffer[at..=last_end]) {
            let hit = at + hit;
            let start = memchr::memrchr(b'\n', &buffer[..hit]).map_or(0, |n| n + 1);
            let end = hit + memchr::memchr(b'\n', &buffer[hit..]).unwrap_or(0);
            each(&buffer[start..end], base + end as u64 + 1);
            at = end + 1;
            if at > last_end {
                break;
            }
        }
        buffer.drain(..=last_end);
        base += last_end as u64 + 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(session: &str, pages: &serde_json::Value) -> String {
        serde_json::json!({"type": KIND, "v": 1, "sessionId": session, "artifacts": pages})
            .to_string()
    }

    fn history(lines: &[String]) -> (tempfile::TempDir, std::path::PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("s.jsonl");
        let mut text = String::from("{\"type\":\"user\",\"sessionId\":\"s\"}\n");
        for line in lines {
            text.push_str(line);
            text.push('\n');
        }
        std::fs::write(&path, text).unwrap();
        (tmp, path)
    }

    fn armed(ms: u64) -> serde_json::Value {
        serde_json::json!({"state": "armed", "writtenAtMs": ms, "title": "A page"})
    }

    fn stopped(ms: u64) -> serde_json::Value {
        serde_json::json!({"state": "stopped", "writtenAtMs": ms, "title": "Old page"})
    }

    /// The maintainer's case in small: every line names the same watched
    /// pages; the line that turns them off names none.
    #[test]
    fn watched_pages_are_found_and_turned_off_by_one_line() {
        let pages = serde_json::json!({"p1": armed(1), "p2": armed(2)});
        let (_tmp, path) = history(&[line("s", &pages), line("s", &pages)]);
        let found = read(&path, "s");
        assert_eq!(found.armed, ["p1", "p2"]);
        assert!(!found.unknown);
        let cleared: serde_json::Value = serde_json::from_str(&found.line.unwrap()).unwrap();
        assert_eq!(
            cleared,
            serde_json::json!({"type": KIND, "v": 1, "sessionId": "s", "artifacts": {}})
        );
    }

    /// A newer line stands for every page watched now: one it leaves out
    /// is no longer watched; a stopped one stays (and stays in the line).
    #[test]
    fn a_newer_line_drops_a_page_and_a_stopped_one_stays() {
        let (_tmp, path) = history(&[
            line("s", &serde_json::json!({"p1": armed(1), "p2": armed(2)})),
            line("s", &serde_json::json!({"p2": armed(3), "p3": stopped(4)})),
            line("s", &serde_json::json!({"p2": armed(5)})),
        ]);
        let found = read(&path, "s");
        assert_eq!(found.armed, ["p2"]);
        let cleared: serde_json::Value = serde_json::from_str(&found.line.unwrap()).unwrap();
        assert_eq!(cleared["artifacts"], serde_json::json!({"p3": stopped(4)}));
    }

    /// A page stopped after a newer line watched it again stays stopped.
    #[test]
    fn a_later_stop_wins_over_an_earlier_watch() {
        let (_tmp, path) = history(&[
            line("s", &serde_json::json!({"p1": stopped(9)})),
            line("s", &serde_json::json!({"p1": armed(5)})),
        ]);
        let found = read(&path, "s");
        assert!(found.armed.is_empty());
        assert_eq!(found.line, None, "nothing watched: no line");
    }

    /// Lines of another conversation (a fork carries its parent's) and
    /// other kinds of line are left out.
    #[test]
    fn another_conversations_lines_are_left_out() {
        let (_tmp, path) = history(&[
            line("parent", &serde_json::json!({"p1": armed(1)})),
            "{\"type\":\"user\",\"message\":\"artifact-comment-monitor\"}".to_owned(),
        ]);
        assert_eq!(read(&path, "s"), Watches::default());
    }

    /// A line of a format the move doesn't know: nothing is added (the
    /// plan says so in words instead).
    #[test]
    fn an_unknown_format_adds_no_line() {
        let (_tmp, path) = history(&[
            line("s", &serde_json::json!({"p1": armed(1)})),
            serde_json::json!({"type": KIND, "v": 2, "sessionId": "s", "pages": []}).to_string(),
        ]);
        let found = read(&path, "s");
        assert!(found.unknown);
        assert_eq!(found.armed, ["p1"]);
        assert_eq!(found.line, None);
    }

    /// Lines split across reads, a long line before them and a last line
    /// cut short are all read as whole lines (the cut one isn't).
    #[test]
    fn lines_split_across_reads_are_found_once() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("s.jsonl");
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"{\"type\":\"user\",\"pad\":\"");
        bytes.extend(std::iter::repeat_n(b'x', CHUNK - 10));
        bytes.extend_from_slice(b"\"}\n");
        bytes.extend_from_slice(line("s", &serde_json::json!({"p1": armed(1)})).as_bytes());
        bytes.push(b'\n');
        bytes.extend(std::iter::repeat_n(b'y', CHUNK / 2));
        bytes.push(b'\n');
        bytes.extend_from_slice(line("s", &serde_json::json!({"p2": armed(2)})).as_bytes());
        bytes.push(b'\n');
        bytes.extend_from_slice(
            b"{\"type\":\"artifact-comment-monitor\",\"v\":1,\"sessionId\":\"s\",\"artif",
        );
        std::fs::write(&path, bytes).unwrap();
        let mut seen = 0;
        lines_with(&path, NEEDLE, &mut |_, _| seen += 1);
        assert_eq!(seen, 2);
        assert_eq!(read(&path, "s").armed, ["p2"]);
    }

    /// AJ-E2329 R9: what it watched when it moved and still watches is
    /// stopped; a page first watched since (the new account's) and a
    /// stopped one stay as they are.
    #[test]
    fn only_what_it_watched_when_it_moved_is_stopped() {
        let before = [
            line(
                "s",
                &serde_json::json!({"p1": armed(1), "p2": armed(2), "p3": stopped(3)}),
            ),
            line("parent", &serde_json::json!({"p9": armed(9)})),
        ];
        let (_tmp, path) = history(&before);
        let at = std::fs::metadata(&path).unwrap().len();
        let mut bytes = std::fs::read(&path).unwrap();
        bytes.extend_from_slice(
            line("s", &serde_json::json!({"p1": armed(1), "p2": armed(2), "p3": stopped(3), "p4": armed(4)})).as_bytes(),
        );
        bytes.push(b'\n');
        std::fs::write(&path, &bytes).unwrap();
        let found = left(&path, "s", at);
        assert_eq!(found.stale, ["p1", "p2"]);
        let line: serde_json::Value = serde_json::from_str(found.line.as_deref().unwrap()).unwrap();
        assert_eq!(
            line["artifacts"],
            serde_json::json!({"p3": stopped(3), "p4": armed(4)})
        );
        // Written after it: nothing left (the memo sees the new size).
        bytes.extend_from_slice(found.line.unwrap().as_bytes());
        bytes.push(b'\n');
        std::fs::write(&path, &bytes).unwrap();
        assert_eq!(left(&path, "s", at).stale, Vec::<String>::new());
    }

    /// AJ-E2329 R9: a history the move already turned off (0.5.3) has
    /// nothing left.
    #[test]
    fn a_history_already_turned_off_has_nothing_left() {
        let (_tmp, path) = history(&[line("s", &serde_json::json!({"p1": armed(1)}))]);
        let at = std::fs::metadata(&path).unwrap().len();
        let line = read(&path, "s").line.unwrap();
        let mut bytes = std::fs::read(&path).unwrap();
        bytes.extend_from_slice(line.as_bytes());
        bytes.push(b'\n');
        std::fs::write(&path, bytes).unwrap();
        assert_eq!(left(&path, "s", at), Left::default());
    }

    #[test]
    fn a_history_that_cant_be_read_has_no_watches() {
        assert_eq!(
            read(Path::new("/nonexistent/s.jsonl"), "s"),
            Watches::default()
        );
    }
}
