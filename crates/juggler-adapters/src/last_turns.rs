//! AJ-E2108, 0.3.5 (ADR-0024): a conversation read backward a page at a
//! time, for its page (D-37: read when the page shows, kept nowhere).
//!
//! [`scan_back`] finds the turns that end before an offset (the file's
//! end, or the first turn a page shows): it reads a window back from
//! there, from the first whole line, and feeds it forward through the
//! one turn builder ([`TurnLog`]), so turn boundaries and ids are the
//! ones the live feed has. The first turn of a window that doesn't start
//! at the file's start may have begun before it, so it is dropped when
//! later ones follow (never when it is the only one: a run of replies
//! longer than the window shows its end, 0.1.8). The window grows
//! ([`WINDOWS`]) until it holds the turns asked for; a stretch with no
//! turn at all (a long run of tool output, subagent lines or progress
//! records) is passed and the scan goes on before it, within
//! [`SCAN_BUDGET`] bytes a call. A window that lies inside one line (a
//! line longer than the window, such as a huge tool output) holds no line
//! start: the scan goes on from the window's own start, its bytes counted
//! against the budget, and an empty answer says it got there, so neither
//! this scan nor a page asking again reads the same window forever
//! (0.5.11: a 9.9 GB session's long line held reports' read for good).
//!
//! "Found nothing" is never "there is nothing": a scan that stops before
//! the file's start says where it stopped ([`TurnLog::earlier`]), and the
//! page reads on from there. Only a read that reaches the file's start
//! answers that there is nothing before.
//!
//! What this returns is raw text unless the log scrubs (the app's does,
//! D-14). A compressed file (a finished Codex rollout) has no end to seek
//! to and is not read.

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;

use crate::conversation_feed::TurnLog;
use crate::transcript::is_compressed;
use crate::transcript_tail::{LineHold, TranscriptTail, cut_lines, file_identity};

/// The windows tried in turn, back from where a page ends.
pub const WINDOWS: [u64; 4] = [256 * 1024, 1024 * 1024, 4 * 1024 * 1024, MAX_WINDOW];

/// The largest window.
pub const MAX_WINDOW: u64 = 16 * 1024 * 1024;

/// The most bytes one scan reads before it answers (with where it got
/// to, when it found nothing).
pub const SCAN_BUDGET: u64 = 48 * 1024 * 1024;

/// How much is read at a time.
const CHUNK: usize = 256 * 1024;

/// What a scan read.
#[derive(Debug)]
pub struct BackPage {
    /// Its turns, oldest first, settled (nothing in them is news), and
    /// where they start ([`TurnLog::earlier`]: `None` at the file's
    /// start).
    pub log: TurnLog,
    /// Where the whole lines it read end: a tail goes on from here.
    pub end: u64,
    /// The file it read ([`file_identity`]).
    pub file: u64,
    /// The file's length when read.
    pub len: u64,
    /// Bytes read.
    pub read: u64,
}

/// What a backward read of a transcript found.
#[allow(clippy::large_enum_variant)] // one per read, handed straight on
#[derive(Debug)]
pub enum Back {
    /// A page of turns (perhaps none, with where to read on).
    Page(BackPage),
    /// Stored compressed: not read.
    Compressed,
}

/// The last `want` turns before `before` (the file's end when `None`)
/// of the transcript at `path`, built by a fresh log like `template`.
///
/// # Errors
///
/// The file can't be opened or read.
pub fn scan_back(
    path: &Path,
    before: Option<u64>,
    want: usize,
    template: &TurnLog,
) -> std::io::Result<Back> {
    if is_compressed(path) {
        return Ok(Back::Compressed);
    }
    let mut file = std::fs::File::open(path)?;
    let metadata = file.metadata()?;
    let len = metadata.len();
    let want = want.max(1);
    let mut before = before.map_or(len, |before| before.min(len));
    let mut end_of_lines: Option<u64> = None;
    let mut read = 0;
    // Every byte looked at, a long line's passed bytes too: what the
    // budget counts.
    let mut scanned = 0;
    loop {
        let mut found = None;
        for size in WINDOWS {
            let start = before.saturating_sub(size);
            let from = line_start(&mut file, start, before)?;
            // No line starts in the window: it lies inside one line, and
            // the read got to the window's start.
            let begun = if from < before { from } else { start };
            let mut log = template.fresh();
            log.begin_at(begun);
            let end = feed_range(&mut file, from, before, &mut log)?;
            read += before - from;
            scanned += before - start;
            let enough = from == 0 || log.turns().len() > want || size >= MAX_WINDOW;
            found = Some((log, end, from, begun));
            if enough {
                break;
            }
        }
        let Some((mut log, end, from, begun)) = found else {
            break Err(std::io::Error::other("no window"));
        };
        // The tail goes on from the end of what the first window read.
        let end = *end_of_lines.get_or_insert(end);
        if from > 0 && log.turns().len() > 1 {
            log.drop_first();
        }
        log.keep_last(want);
        // A stretch with no turn: on before it, while the budget lasts.
        if log.turns().is_empty() && from > 0 && scanned < SCAN_BUDGET {
            before = begun;
            continue;
        }
        log.settle();
        break Ok(Back::Page(BackPage {
            log,
            end,
            file: file_identity(&metadata),
            len,
            read,
        }));
    }
}

/// The turns from `from` (a turn's start) to the end of the transcript
/// at `path`, when that is at most [`MAX_WINDOW`] bytes; else its last
/// `want` turns (0.3.4's follow-along read, for the command kept one
/// release).
///
/// # Errors
///
/// The file can't be opened or read.
pub fn read_forward(
    path: &Path,
    from: u64,
    want: usize,
    template: &TurnLog,
) -> std::io::Result<Back> {
    if is_compressed(path) {
        return Ok(Back::Compressed);
    }
    let mut file = std::fs::File::open(path)?;
    let metadata = file.metadata()?;
    let len = metadata.len();
    if from > len || len - from > MAX_WINDOW {
        return scan_back(path, None, want, template);
    }
    let mut log = template.fresh();
    log.begin_at(from);
    let end = feed_range(&mut file, from, len, &mut log)?;
    log.settle();
    Ok(Back::Page(BackPage {
        log,
        end,
        file: file_identity(&metadata),
        len,
        read: len - from,
    }))
}

/// How many of a file's first bytes a [`Follow`] keeps to tell it was
/// written over.
const HEAD_BYTES: u64 = 4 * 1024;

/// How many bytes before where a [`Follow`] read to it keeps, alike.
const EDGE_BYTES: u64 = 256;

/// AJ-E805 R3 (idle CPU, 0.5.3): a read of a transcript that goes on as
/// the file grows. The log a page read ([`scan_back`], [`read_forward`])
/// is fed only the bytes appended since, as the conversation feed's tail
/// goes on from its scan, so a working session's open turn costs a page
/// what was written since the last one, not the whole turn again. A file
/// that is no longer the one read (another file at the path, a shorter
/// one, its first bytes or the bytes before where it was read to changed:
/// written over), or that grew past [`MAX_WINDOW`] at once, is not read
/// on: the caller reads it again from its end. Kept in memory only.
#[derive(Debug)]
pub struct Follow {
    tail: TranscriptTail<TurnLog>,
    /// The file's first bytes (at most [`HEAD_BYTES`]) when it was read.
    head: Vec<u8>,
    /// The bytes before where it was read to (at most [`EDGE_BYTES`]).
    edge: Vec<u8>,
}

impl Follow {
    /// Goes on from `page`, a read of the transcript at `path`.
    ///
    /// # Errors
    ///
    /// The file can't be read, or is no longer the one `page` read.
    pub fn after(path: &Path, page: BackPage) -> std::io::Result<Self> {
        let mut file = std::fs::File::open(path)?;
        let metadata = file.metadata()?;
        if file_identity(&metadata) != page.file || metadata.len() < page.end {
            return Err(std::io::Error::other("another file"));
        }
        let head = bytes_at(&mut file, 0, HEAD_BYTES.min(page.end))?;
        let edge = edge_of(&mut file, page.end)?;
        Ok(Self {
            tail: TranscriptTail::resume(page.log, page.end, Some(page.file)),
            head,
            edge,
        })
    }

    /// Feeds its log what was appended to `path` since; how many bytes it
    /// read (0: nothing new). `None` when the file is not read on (see
    /// [`Follow`]): read it again from its end.
    ///
    /// # Errors
    ///
    /// The file can't be read.
    pub fn grow(&mut self, path: &Path) -> std::io::Result<Option<u64>> {
        let mut file = std::fs::File::open(path)?;
        let metadata = file.metadata()?;
        let at = self.tail.offset();
        if self.tail.replaced_by(&metadata)
            || metadata.len() - at > MAX_WINDOW
            || bytes_at(&mut file, 0, self.head.len() as u64)? != self.head
            || edge_of(&mut file, at)? != self.edge
        {
            return Ok(None);
        }
        let Some(read) = self.tail.grow(path, MAX_WINDOW)? else {
            return Ok(None);
        };
        if read > 0 {
            self.edge = edge_of(&mut file, self.tail.offset())?;
        }
        Ok(Some(read))
    }

    /// What it has read.
    #[must_use]
    pub fn log(&self) -> &TurnLog {
        self.tail.log()
    }

    /// What it has read, to take its changes.
    pub fn log_mut(&mut self) -> &mut TurnLog {
        self.tail.log_mut()
    }

    /// Where its reading of the file is.
    #[must_use]
    pub fn offset(&self) -> u64 {
        self.tail.offset()
    }

    /// Lets go of its turns that start before `offset` (what is kept of
    /// them elsewhere stands for them), and of what changed.
    pub fn keep_from(&mut self, offset: u64) {
        let log = self.tail.log_mut();
        while log.turns().front().is_some_and(|turn| turn.offset < offset) {
            log.drop_first();
        }
        log.settle();
    }
}

/// At most `count` bytes of `file` from `at` (fewer at its end).
fn bytes_at(file: &mut std::fs::File, at: u64, count: u64) -> std::io::Result<Vec<u8>> {
    file.seek(SeekFrom::Start(at))?;
    let mut bytes = Vec::with_capacity(usize::try_from(count).unwrap_or(0));
    (&*file).take(count).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// The bytes of `file` before `at` (at most [`EDGE_BYTES`]).
fn edge_of(file: &mut std::fs::File, at: u64) -> std::io::Result<Vec<u8>> {
    let from = at.saturating_sub(EDGE_BYTES);
    bytes_at(file, from, at - from)
}

/// Where the first whole line at or after `start` begins (`before` when
/// none does before it).
fn line_start(file: &mut std::fs::File, start: u64, before: u64) -> std::io::Result<u64> {
    if start == 0 {
        return Ok(0);
    }
    // The byte before `start` says whether a line begins at it.
    file.seek(SeekFrom::Start(start - 1))?;
    let mut buffer = vec![0u8; CHUNK];
    let mut at = start - 1;
    while at < before {
        let want = usize::try_from((before - at).min(CHUNK as u64)).unwrap_or(CHUNK);
        let got = file.read(&mut buffer[..want])?;
        if got == 0 {
            break;
        }
        if let Some(newline) = buffer[..got].iter().position(|b| *b == b'\n') {
            return Ok((at + newline as u64 + 1).min(before));
        }
        at += got as u64;
    }
    Ok(before)
}

/// Feeds `log` the whole lines in `[from, to)`; where they end.
fn feed_range(
    file: &mut std::fs::File,
    from: u64,
    to: u64,
    log: &mut TurnLog,
) -> std::io::Result<u64> {
    file.seek(SeekFrom::Start(from))?;
    let mut reader = (&*file).take(to.saturating_sub(from));
    let mut buffer = vec![0u8; CHUNK];
    let mut hold = LineHold::default();
    let mut at = from;
    loop {
        let got = reader.read(&mut buffer)?;
        if got == 0 {
            break;
        }
        cut_lines(&mut hold, log, &buffer[..got], at);
        at += got as u64;
    }
    Ok(hold.start(at).unwrap_or(at))
}

/// The file's length and change time, in one string: equal stamps, an
/// unchanged file.
///
/// # Errors
///
/// The file's metadata can't be read.
pub fn stamp(path: &Path) -> std::io::Result<String> {
    // AJ-E1617: a session's record whose turns a log beside it holds is
    // stamped by that log, not by the record.
    if path.is_file() && crate::stored_turns::is_store(path) {
        return crate::stored_turns::stamp(path)
            .map(|stamp| stamp.text())
            .ok_or_else(|| std::io::Error::other("its log can't be read"));
    }
    let meta = match std::fs::metadata(path) {
        Ok(meta) => meta,
        // AJ-E3705 Part C: a link into a store whose turns are read is
        // stamped by its session's rows, its message count for the length.
        Err(error) => {
            return crate::stored_turns::stamp(path)
                .map(|stamp| stamp.text())
                .ok_or(error);
        }
    };
    let changed = meta
        .modified()
        .ok()
        .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |at| at.as_nanos());
    Ok(format!("{}:{changed}", meta.len()))
}

#[cfg(test)]
#[path = "last_turns_tests.rs"]
pub(crate) mod tests;
