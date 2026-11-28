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

/// What a history says of its conversation's watched pages (the tests'
/// view of [`state`] and [`line_of`]: every watched page stopped).
#[cfg(test)]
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

#[cfg(test)]
pub(super) fn read(history: &Path, conversation: &str) -> Watches {
    let (now, unknown) = state(history, conversation);
    let armed = armed(&now);
    let stopping: BTreeSet<String> = armed.iter().cloned().collect();
    let line = (!armed.is_empty() && !unknown)
        .then(|| line_of(conversation, &now, &stopping, &BTreeMap::new()));
    Watches {
        armed,
        line,
        unknown,
    }
}

/// The pages of one watch line, by their id.
pub(super) type Pages = BTreeMap<String, serde_json::Value>;

/// What [`each_line`] calls with each line: where it starts, its bytes,
/// its pages.
pub(super) type Visit<'a> = dyn FnMut(u64, &[u8], Option<Pages>) + 'a;

/// Calls `each` with every watch line of `conversation` in `history`, in
/// order (lines of another conversation, which a fork carries over, are
/// left out): the byte it starts at, its bytes (its line end included),
/// and its pages (`None`: a format the move doesn't know). One pass.
pub(super) fn each_line(history: &Path, conversation: &str, each: &mut Visit<'_>) {
    lines_with(history, NEEDLE, &mut |line, end| {
        let Ok(value) = serde_json::from_slice::<serde_json::Value>(line) else {
            return;
        };
        if value.get("type").and_then(serde_json::Value::as_str) != Some(KIND)
            || value.get("sessionId").and_then(serde_json::Value::as_str) != Some(conversation)
        {
            return;
        }
        let start = end - line.len() as u64 - 1;
        let mut bytes = line.to_vec();
        bytes.push(b'\n');
        let pages = value
            .get("artifacts")
            .and_then(serde_json::Value::as_object);
        match (value.get("v").and_then(serde_json::Value::as_u64), pages) {
            (Some(V), Some(pages)) => each(
                start,
                &bytes,
                Some(
                    pages
                        .iter()
                        .map(|(page, entry)| (page.clone(), entry.clone()))
                        .collect(),
                ),
            ),
            _ => each(start, &bytes, None),
        }
    });
}

/// The pages `history` watches now for `conversation`, merged as Claude
/// Code merges them, and whether a line was of a format the move doesn't
/// know.
pub(super) fn state(history: &Path, conversation: &str) -> (Pages, bool) {
    let (mut now, mut unknown) = (Pages::new(), false);
    each_line(history, conversation, &mut |_, _, pages| match pages {
        Some(newer) => now = merged(std::mem::take(&mut now), newer),
        None => unknown = true,
    });
    (now, unknown)
}

/// The pages `state` watches.
pub(super) fn armed(state: &Pages) -> Vec<String> {
    state
        .iter()
        .filter(|(_, entry)| state_of(entry) == Some("armed"))
        .map(|(page, _)| page.clone())
        .collect()
}

/// An entry's state, when it is one the line knows.
pub(super) fn state_of(entry: &serde_json::Value) -> Option<&str> {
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
pub(super) fn merged(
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

/// The line that leaves `conversation` watching what `state` watches but
/// `drop`, and also `add` (pages watched again, as they were): the rest
/// as it was (the watched first, then the stopped, newest first, as many
/// as Claude Code keeps).
pub(super) fn line_of(
    conversation: &str,
    state: &Pages,
    drop: &BTreeSet<String>,
    add: &Pages,
) -> String {
    let mut all: Pages = state
        .iter()
        .filter(|(page, entry)| !drop.contains(*page) && state_of(entry).is_some())
        .map(|(page, entry)| (page.clone(), entry.clone()))
        .collect();
    all.extend(
        add.iter()
            .map(|(page, entry)| (page.clone(), entry.clone())),
    );
    let mut kept: Vec<(&String, &serde_json::Value)> = all.iter().collect();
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

    #[test]
    fn a_history_that_cant_be_read_has_no_watches() {
        assert_eq!(
            read(Path::new("/nonexistent/s.jsonl"), "s"),
            Watches::default()
        );
    }
}
