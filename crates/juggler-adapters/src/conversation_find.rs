//! AJ-E3402: find in a conversation: the lines of a transcript whose
//! shown words hold a query, newest first, read back from an offset in
//! bounded windows (D-37: read when asked, kept nowhere).
//!
//! **What is matched is what the page shows** ("hits agree with the
//! words on screen"): each line is read by the feed's own line reader
//! (`conversation_lines`), with the feed's rules for what it leaves out
//! (a subagent's lines in a session's conversation, a tool's own `<tag>`
//! line), its cuts (a text's end, [`BLOCK_CHARS`]; a thought's,
//! [`THOUGHT_CHARS`]), its redaction (a [`Scrub`]: a key taken out isn't
//! found) and, for the agent's words, the page's markdown reading
//! ([`crate::conversation_shown`]). The words searched are a message's
//! text, its narration and thinking, and each tool call's line; what
//! only a step's Output or Diff holds isn't on screen and isn't searched.
//!
//! **Matching** is the page's: the case ignored (each character folded
//! on its own), runs of whitespace as one space, the query anywhere in a
//! piece of text (never across two). Each hit is a line, by the offset
//! the feed's turns are keyed by, with how many times the query is in it
//! and the words around the first.
//!
//! **Bounded and fast**: a window is searched for the query's longest
//! plain (ASCII) word with `memchr` first, and only lines holding it are
//! parsed; a call reads at most [`FindBudget::bytes`] and stops early,
//! with hits in hand, past [`FindBudget::time`]. Where it stopped is
//! where the next call goes on ([`FindPage::further`]).

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::conversation_feed::{BLOCK_CHARS, LINE_HOLD_MAX, Lines, Scrub, Speaker, THOUGHT_CHARS};
use crate::conversation_lines::{self, Part, Said};
use crate::conversation_shown::shown_text;
use crate::inline_data::{Held, InlineData};
use crate::transcript::{TranscriptFormat, is_compressed, line_format};

/// The longest query, in characters.
pub const QUERY_MAX: usize = 200;

/// The most bytes one call reads, unless asked for fewer.
pub const SCAN_BYTES: u64 = 64 * 1024 * 1024;

/// How much is searched at a time.
const WINDOW: u64 = 4 * 1024 * 1024;

/// The longest line looked for a start of (a longer one is passed over:
/// the feed passes over lines past [`LINE_HOLD_MAX`] without their inline
/// pictures, which such a line is far past).
const LINE_SCAN_MAX: u64 = 64 * 1024 * 1024;

/// Characters of a snippet before the match, and after its start.
const SNIPPET_BEFORE: usize = 48;
const SNIPPET_AFTER: usize = 112;

/// A query, folded as the words it is matched against are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Needle {
    folded: Vec<char>,
    /// Its longest plain word, lower-cased: a line without it can't match.
    probe: Option<Vec<u8>>,
}

impl Needle {
    /// `query` as a needle; `None` when it has no words or is longer
    /// than [`QUERY_MAX`].
    #[must_use]
    pub fn new(query: &str) -> Option<Self> {
        let folded = fold(query);
        if folded.is_empty() || folded.len() > QUERY_MAX {
            return None;
        }
        let probe = query
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|word| !word.is_empty())
            .max_by_key(|word| word.len())
            .map(|word| word.to_ascii_lowercase().into_bytes());
        // A probe only stands for the query when the whole of it is one
        // plain run inside the query's words (a word split by a non-ASCII
        // letter still holds the run, so it stays a sound filter).
        Some(Self { folded, probe })
    }

    /// How many times it is in `text` (folded first), and where the first
    /// one starts in the folded characters.
    #[must_use]
    pub fn count_in(&self, text: &[char]) -> (u32, Option<usize>) {
        let size = self.folded.len();
        if text.len() < size {
            return (0, None);
        }
        let mut count = 0u32;
        let mut first = None;
        let mut at = 0;
        while at + size <= text.len() {
            if text[at..at + size] == self.folded[..] {
                count += 1;
                first.get_or_insert(at);
                at += size;
            } else {
                at += 1;
            }
        }
        (count, first)
    }
}

/// `text` folded for matching: runs of whitespace as one space, the ends
/// trimmed, each character lower-cased on its own (one for one, so a
/// position in the folded words is one in the words shown).
#[must_use]
pub fn fold(text: &str) -> Vec<char> {
    let mut out = Vec::with_capacity(text.len());
    let mut space = false;
    for c in text.chars() {
        if c.is_whitespace() {
            space = !out.is_empty();
            continue;
        }
        if space {
            out.push(' ');
            space = false;
        }
        out.push(c.to_lowercase().next().unwrap_or(c));
    }
    out
}

/// One line that holds the query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundLine {
    /// Where the line starts (the feed's turn holding it starts at or
    /// before it).
    pub offset: u64,
    /// How many times the query is in its shown words.
    pub count: u32,
    /// The words around the first, as shown.
    pub snippet: String,
}

/// What one call found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FindPage {
    /// The lines that hold it, newest first.
    pub lines: Vec<FoundLine>,
    /// Where to go on from (read before it) when it stopped before the
    /// file's start; `None` once the whole of it was read.
    pub further: Option<u64>,
    /// Bytes read.
    pub read: u64,
}

/// What a find in a transcript found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FindBack {
    /// A page of hits (perhaps none, with where to go on).
    Page(FindPage),
    /// Stored compressed: the feed doesn't read it, nor does a find.
    Compressed,
}

/// How much one call may do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FindBudget {
    /// The most bytes it reads.
    pub bytes: u64,
    /// The most lines it returns.
    pub lines: usize,
    /// Past this, it answers with the hits it has (when it has any).
    pub time: Duration,
}

impl Default for FindBudget {
    fn default() -> Self {
        Self {
            bytes: SCAN_BYTES,
            lines: 500,
            time: Duration::from_millis(250),
        }
    }
}

/// The words of one line that the page shows, as it shows them, and the
/// line's own id (a repeated line is shown once); `None` for a line the
/// page shows no words of.
pub(crate) fn shown_words(
    lines: Lines,
    bytes: &[u8],
    scrub: Option<&dyn Scrub>,
) -> Option<(Option<String>, Vec<String>)> {
    let mut held = Vec::new();
    if InlineData::default().pass(bytes, &mut held, LINE_HOLD_MAX) == Held::TooLong {
        return None;
    }
    let value: Value = serde_json::from_slice(&held).ok()?;
    let said = match line_format(&value) {
        TranscriptFormat::ClaudeCode => conversation_lines::claude(&value),
        TranscriptFormat::CodexRollout => conversation_lines::codex(&value, None),
    };
    let Said::Message(message) = said else {
        return None;
    };
    if message.sidechain && lines == Lines::Session {
        return None;
    }
    if message.speaker == Speaker::You && message.text().starts_with('<') {
        return None;
    }
    let agent = message.speaker == Speaker::Assistant;
    // (raw words, cut, drawn as markdown)
    let mut pieces: Vec<(String, usize, bool)> = Vec::new();
    for part in message.parts {
        match part {
            Part::Text(text) => pieces.push((text, BLOCK_CHARS, agent)),
            Part::Thought { text, narration } if !text.is_empty() => {
                if narration {
                    pieces.push((text, BLOCK_CHARS, true));
                } else {
                    pieces.push((text, THOUGHT_CHARS, false));
                }
            }
            Part::Call(call) => pieces.push((call.line, usize::MAX, false)),
            Part::Thought { .. } | Part::Image(_) => {}
        }
    }
    if pieces.is_empty() {
        return None;
    }
    // Cut as the feed cuts (a margin past the cut, then redacted, then
    // the cut itself), so a key at the edge is taken out alike.
    let mut words: Vec<String> = pieces
        .iter()
        .map(|(text, cut, _)| crate::conversation_feed::end_of(text, cut.saturating_add(1_024)))
        .collect();
    if let Some(scrub) = scrub {
        scrub.scrub(&mut words);
    }
    let shown = words
        .into_iter()
        .zip(&pieces)
        .map(|(text, (_, cut, markdown))| {
            let text = crate::conversation_feed::end_of(&text, *cut);
            if *markdown { shown_text(&text) } else { text }
        })
        .collect();
    Some((message.uuid, shown))
}

/// `bytes` (one line, starting at `offset`) as a hit, when its shown
/// words hold `needle`.
fn hit_of(
    offset: u64,
    bytes: &[u8],
    needle: &Needle,
    lines: Lines,
    scrub: Option<&dyn Scrub>,
) -> Option<(Option<String>, FoundLine)> {
    let (uuid, words) = shown_words(lines, bytes, scrub)?;
    let (count, snippet) = found_in(&words, needle)?;
    Some((
        uuid,
        FoundLine {
            offset,
            count,
            snippet,
        },
    ))
}

/// How many times `words` hold `needle`, and the words around the first
/// match; `None` when they don't.
fn found_in(words: &[String], needle: &Needle) -> Option<(u32, String)> {
    let mut count = 0u32;
    let mut snippet = None;
    for text in words {
        let folded = fold(text);
        let (found, first) = needle.count_in(&folded);
        count += found;
        if snippet.is_none()
            && let Some(at) = first
        {
            snippet = Some(snippet_of(&folded, text, at, needle.folded.len()));
        }
    }
    (count > 0).then(|| (count, snippet.unwrap_or_default()))
}

/// The words around the match at `at` (in `folded`, `size` long), with
/// their case as shown.
fn snippet_of(folded: &[char], text: &str, at: usize, size: usize) -> String {
    // The folded words are `text`'s, whitespace runs made one space and
    // each character folded one for one: rebuild the shown characters on
    // the same positions.
    let mut shown: Vec<char> = Vec::with_capacity(folded.len());
    let mut space = false;
    for c in text.chars() {
        if c.is_whitespace() {
            space = !shown.is_empty();
            continue;
        }
        if space {
            shown.push(' ');
            space = false;
        }
        shown.push(c);
    }
    let from = at.saturating_sub(SNIPPET_BEFORE);
    let to = (at + size.max(SNIPPET_AFTER)).min(shown.len());
    let mut out: String = shown[from..to].iter().collect();
    if from > 0 {
        out.insert(0, '\u{2026}');
    }
    if to < shown.len() {
        out.push('\u{2026}');
    }
    out
}

/// The lines before `before` (the file's end when `None`) of the
/// transcript at `path` whose shown words hold `needle`, newest first,
/// within `budget`.
///
/// # Errors
///
/// The file can't be opened or read.
pub fn find_back(
    path: &Path,
    before: Option<u64>,
    needle: &Needle,
    lines: Lines,
    scrub: Option<&dyn Scrub>,
    budget: FindBudget,
) -> std::io::Result<FindBack> {
    if is_compressed(path) {
        return Ok(FindBack::Compressed);
    }
    let started = Instant::now();
    let mut file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    let mut end = before.map_or(len, |before| before.min(len));
    let mut page = FindPage::default();
    // Repeated lines (one id) are shown once, where first written.
    let mut by_id: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    while end > 0 {
        let over_time = started.elapsed() >= budget.time && !page.lines.is_empty();
        if page.read >= budget.bytes || over_time {
            page.further = Some(end);
            break;
        }
        let Some((from, buf)) = window_before(&mut file, end)? else {
            // One line longer than any window: passed over, as the feed
            // passes it over.
            end = end.saturating_sub(LINE_SCAN_MAX);
            page.read += LINE_SCAN_MAX;
            continue;
        };
        page.read += end - from;
        let mut found = search_window(&buf, from, end == len, needle, lines, scrub);
        found.reverse();
        let mut stop = None;
        for (uuid, line) in found {
            if let Some(uuid) = uuid {
                if let Some(&at) = by_id.get(&uuid) {
                    // The same line written again before: the feed shows
                    // the first one.
                    page.lines[at].offset = line.offset;
                    continue;
                }
                by_id.insert(uuid, page.lines.len());
            }
            if page.lines.len() >= budget.lines {
                stop = Some(page.lines.last().map_or(end, |last| last.offset));
                break;
            }
            page.lines.push(line);
        }
        if stop.is_some() {
            page.further = stop;
            break;
        }
        end = from;
    }
    page.lines
        .sort_by_key(|line| std::cmp::Reverse(line.offset));
    Ok(FindBack::Page(page))
}

/// The whole lines just before `end` (a line's start, or the file's
/// end): where they start and their bytes; `None` when no line starts
/// within [`LINE_SCAN_MAX`] before it. A newline that is the window's
/// last byte starts no line before `end`: a window whose only newline it
/// is lies inside one line, and grows (0.5.11: taken as a start, it gave
/// an empty window at `end` itself, and the find read it forever).
fn window_before(file: &mut std::fs::File, end: u64) -> std::io::Result<Option<(u64, Vec<u8>)>> {
    let mut size = WINDOW;
    loop {
        let start = end.saturating_sub(size);
        let buf = read_range(file, start, end)?;
        if start == 0 {
            return Ok(Some((0, buf)));
        }
        if let Some(newline) = memchr::memchr(b'\n', &buf[..buf.len().saturating_sub(1)]) {
            let from = start + newline as u64 + 1;
            return Ok(Some((from, buf[newline + 1..].to_vec())));
        }
        if size >= LINE_SCAN_MAX {
            return Ok(None);
        }
        size *= 4;
    }
}

fn read_range(file: &mut std::fs::File, from: u64, to: u64) -> std::io::Result<Vec<u8>> {
    file.seek(SeekFrom::Start(from))?;
    let mut buf = Vec::with_capacity(usize::try_from(to - from).unwrap_or(0));
    (&*file).take(to - from).read_to_end(&mut buf)?;
    Ok(buf)
}

/// The hits among the whole lines of `buf` (starting at `from`), oldest
/// first. At the file's end (`at_end`) a last line with no newline is
/// still being written and is left out, as the feed leaves it.
fn search_window(
    buf: &[u8],
    from: u64,
    at_end: bool,
    needle: &Needle,
    lines: Lines,
    scrub: Option<&dyn Scrub>,
) -> Vec<(Option<String>, FoundLine)> {
    let whole = if at_end {
        buf.iter().rposition(|b| *b == b'\n').map_or(0, |at| at + 1)
    } else {
        buf.len()
    };
    let buf = &buf[..whole];
    // The lines holding the probe (all of them when the query has no
    // plain word): line starts, in order.
    let mut starts: Vec<usize> = Vec::new();
    if let Some(probe) = &needle.probe {
        let lower = buf.to_ascii_lowercase();
        let finder = memchr::memmem::Finder::new(probe);
        // `pos` is always a line's start: each line is looked into
        // once, from its start to its first match, then left.
        let mut pos = 0;
        while pos < lower.len()
            && let Some(found) = finder.find(&lower[pos..])
        {
            let at = pos + found;
            starts.push(memchr::memrchr(b'\n', &lower[pos..at]).map_or(pos, |nl| pos + nl + 1));
            pos = memchr::memchr(b'\n', &lower[at..]).map_or(lower.len(), |nl| at + nl + 1);
        }
    } else {
        starts.push(0);
        starts.extend(memchr::memchr_iter(b'\n', buf).map(|nl| nl + 1));
    }
    let mut out = Vec::new();
    for start in starts {
        if start >= buf.len() {
            continue;
        }
        let stop = memchr::memchr(b'\n', &buf[start..]).map_or(buf.len(), |nl| start + nl);
        let line = &buf[start..stop];
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        if let Some(hit) = hit_of(from + start as u64, line, needle, lines, scrub) {
            out.push(hit);
        }
    }
    out
}

/// The line at `offset` of the transcript at `path` as a hit, when its
/// shown words hold `needle` (an index's candidate, checked against
/// what the page shows).
///
/// # Errors
///
/// The file can't be opened or read.
pub fn find_line(
    path: &Path,
    offset: u64,
    needle: &Needle,
    lines: Lines,
    scrub: Option<&dyn Scrub>,
) -> std::io::Result<Option<FoundLine>> {
    if is_compressed(path) {
        return Ok(None);
    }
    let mut file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    if offset >= len {
        return Ok(None);
    }
    let mut buf = Vec::new();
    let mut at = offset;
    let cap = offset.saturating_add(LINE_SCAN_MAX).min(len);
    while at < cap {
        let chunk = read_range(&mut file, at, (at + WINDOW).min(cap))?;
        let newline = memchr::memchr(b'\n', &chunk);
        buf.extend_from_slice(&chunk[..newline.unwrap_or(chunk.len())]);
        if newline.is_some() {
            return Ok(hit_of(offset, &buf, needle, lines, scrub).map(|(_, hit)| hit));
        }
        at += chunk.len() as u64;
    }
    // No newline: still being written, or longer than looked at.
    Ok(None)
}

/// AJ-E1620: `needle` in turns a store gave (they have no lines): each
/// turn whose shown words hold it (its words, the agent's as the page
/// reads markdown, and each call's line), newest first, by the turn's own
/// key, its count and the words around its first.
#[must_use]
pub fn find_in_turns(
    turns: &[crate::conversation_feed::FeedTurn],
    needle: &Needle,
) -> Vec<FoundLine> {
    use crate::conversation_feed::{Block, Speaker};
    turns
        .iter()
        .rev()
        .filter_map(|turn| {
            let agent = turn.speaker == Speaker::Assistant;
            let mut words: Vec<String> = Vec::new();
            for block in &turn.blocks {
                match block {
                    Block::Text(text) | Block::Narration(text) => {
                        let text = text.text();
                        words.push(if agent { shown_text(&text) } else { text });
                    }
                    Block::Steps(run) => {
                        words.extend(run.steps.iter().map(|step| step.line.clone()));
                    }
                    Block::Image(_) => {}
                }
            }
            let (count, snippet) = found_in(&words, needle)?;
            Some(FoundLine {
                offset: turn.offset,
                count,
                snippet,
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "conversation_find_tests.rs"]
mod tests;
