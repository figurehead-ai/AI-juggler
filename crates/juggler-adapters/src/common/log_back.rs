//! A session log read back from a point, whole lines only, and what the
//! turn readers of the tools that keep one append-only log per session
//! (Muse Code's `session.jsonl`, Kimi Code's `wire.jsonl`, Grok Build's
//! `updates.jsonl`) share: the log's stamp, a window of its records read
//! from its end (bounded by how many lines that count they take and by
//! bytes), and the turns built from what those records say ([`Turns`]).

use std::io::{Read, Seek, SeekFrom};
use std::ops::Range;
use std::path::{Path, PathBuf};

use juggler_adapter::stored_turns::{
    STORED_MESSAGES_MAX, STORED_TEXT_CHARS, StoreStamp, StoredCall, StoredPart, StoredSpeaker,
    StoredTurn, StoredTurns, StoredWindow,
};
use serde_json::Value;

use crate::common::store_turns::end_of;

/// How much of a log one step back reads.
pub(crate) const CHUNK: u64 = 1024 * 1024;

/// The most bytes one read takes from a log's end.
pub const READ_BYTES_MAX: u64 = 32 * 1024 * 1024;

/// A log's stamp: its length standing for the message count (it only
/// grows), its last change.
pub(crate) fn stamp(log: &Path) -> Option<StoreStamp> {
    std::fs::metadata(log).ok().map(|meta| stamp_of(&meta))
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

/// The records `window` names of the log at `log`, each given to `each`
/// with where it starts, oldest first: from `body` (where its records
/// start, after any version line; `None` refuses the log) up to
/// [`STORED_MESSAGES_MAX`] lines holding one of `counted` and
/// [`READ_BYTES_MAX`] bytes, read back from the end. Its stamp when read
/// and where the records start when earlier ones are left; `None` when it
/// can't be read, a line isn't JSON or `each` refuses a record.
fn read_log(
    log: &Path,
    window: StoredWindow,
    counted: &[&[u8]],
    body: impl FnOnce(&std::fs::File) -> Option<u64>,
    mut each: impl FnMut(&Value, u64) -> Option<()>,
) -> Option<(StoreStamp, Option<u64>)> {
    let mut file = std::fs::File::open(log).ok()?;
    let meta = file.metadata().ok()?;
    let body = body(&file)?;
    let len = meta.len();
    let (floor, to) = match window {
        StoredWindow::Last => (body, len),
        StoredWindow::Before(key) => (body, key.min(len)),
        StoredWindow::From(key) => (key.clamp(body, len), len),
    };
    let lines = lines_back(
        &mut file,
        floor..to,
        STORED_MESSAGES_MAX,
        READ_BYTES_MAX,
        |line| holds_any(line, counted),
    )
    .ok()?;
    let earlier = lines.first().map(|(at, _)| *at).filter(|at| *at > body);
    for (at, bytes) in &lines {
        let value: Value = serde_json::from_slice(bytes).ok()?;
        each(&value, *at)?;
    }
    Some((stamp_of(&meta), earlier))
}

/// A store whose sessions each keep a record file with their log beside
/// it (Kimi Code's `state.json` and `wire.jsonl`, Grok Build's
/// `summary.json` and `updates.jsonl`): its links are those records, a
/// session's stamp its log's, and its turns read from the log.
pub(crate) trait RecordLog: Sync {
    /// The log of the session whose record is `reference`; `None` for any
    /// other file, or when the log isn't there.
    fn log_of(&self, reference: &Path) -> Option<PathBuf>;
    /// The turns `window` names of the session's log at `log`.
    fn turns_in(&self, log: &Path, window: StoredWindow) -> Option<StoredTurns>;
}

impl<T: RecordLog> crate::stored_turns::TurnStore for T {
    fn owns(&self, reference: &Path) -> bool {
        self.log_of(reference).is_some()
    }

    fn record_is_file(&self) -> bool {
        true
    }

    fn stamp(&self, reference: &Path) -> Option<StoreStamp> {
        stamp(&self.log_of(reference)?)
    }

    fn read(&self, reference: &Path, window: StoredWindow) -> Option<StoredTurns> {
        self.turns_in(&self.log_of(reference)?, window)
    }
}

/// The turns `window` names of the log at `log`, read as [`read_log`]
/// reads it: each record gives its facts to `record`, and `turns_of`
/// builds the turns from them all, oldest first.
pub(crate) fn read_turns<F>(
    log: &Path,
    window: StoredWindow,
    counted: &[&[u8]],
    body: impl FnOnce(&std::fs::File) -> Option<u64>,
    mut record: impl FnMut(&Value, u64, &mut Vec<F>) -> Option<()>,
    turns_of: impl FnOnce(Vec<F>) -> Vec<StoredTurn>,
) -> Option<StoredTurns> {
    let mut facts = Vec::new();
    let (stamp, earlier) = read_log(log, window, counted, body, |value, at| {
        record(value, at, &mut facts)
    })?;
    Some(StoredTurns {
        stamp,
        turns: turns_of(facts),
        earlier,
    })
}

/// The agent's turn under way ends no earlier than `at_ms`.
pub(crate) fn touch(turns: &mut [StoredTurn], at_ms: i64) {
    if let Some(turn) = turns
        .last_mut()
        .filter(|turn| turn.speaker == StoredSpeaker::Assistant)
    {
        turn.at_ms = Some(turn.at_ms.map_or(at_ms, |was| was.max(at_ms)));
    }
}

/// Turns built from a log's facts in order: a request is a turn of the
/// person's; what the agent said and did after it, up to the next, one
/// turn of its; text that comes in chunks joined.
#[derive(Debug, Default)]
pub(crate) struct Turns {
    turns: Vec<StoredTurn>,
}

impl Turns {
    /// A chunk of the person's request starting at `key`: a new turn, or,
    /// when `joins` and the last turn is the person's, more of it.
    pub(crate) fn request(&mut self, key: u64, at_ms: Option<i64>, words: &str, joins: bool) {
        if joins
            && let Some(turn) = self
                .turns
                .last_mut()
                .filter(|turn| turn.speaker == StoredSpeaker::You)
        {
            append(turn, words);
            turn.at_ms = at_ms.or(turn.at_ms);
            return;
        }
        self.turns.push(StoredTurn {
            key,
            speaker: StoredSpeaker::You,
            at_ms,
            model: None,
            parts: vec![StoredPart::Words(end_of(words, STORED_TEXT_CHARS))],
        });
    }

    /// The agent's turn under way (a new one at `key` after the person's),
    /// its time moved to `at_ms`.
    fn agent(&mut self, key: u64, at_ms: Option<i64>) -> &mut StoredTurn {
        if self
            .turns
            .last()
            .is_none_or(|turn| turn.speaker != StoredSpeaker::Assistant)
        {
            self.turns.push(StoredTurn {
                key,
                speaker: StoredSpeaker::Assistant,
                at_ms,
                model: None,
                parts: Vec::new(),
            });
        }
        let index = self.turns.len() - 1;
        let turn = &mut self.turns[index];
        if at_ms.is_some() {
            turn.at_ms = at_ms;
        }
        turn
    }

    /// A chunk of the agent's words.
    pub(crate) fn words(&mut self, key: u64, at_ms: Option<i64>, words: &str) {
        append(self.agent(key, at_ms), words);
    }

    /// A call the agent made; where it is, to settle it by.
    pub(crate) fn call(
        &mut self,
        key: u64,
        at_ms: Option<i64>,
        call: StoredCall,
    ) -> (usize, usize) {
        let turn = self.agent(key, at_ms);
        turn.parts.push(StoredPart::Call(Box::new(call)));
        let part = turn.parts.len() - 1;
        (self.turns.len() - 1, part)
    }

    /// The call at `at`.
    pub(crate) fn call_at(&mut self, (turn, part): (usize, usize)) -> Option<&mut StoredCall> {
        match self.turns.get_mut(turn)?.parts.get_mut(part)? {
            StoredPart::Call(call) => Some(call),
            StoredPart::Words(_) | StoredPart::Limit(_) => None,
        }
    }

    /// 0.5.5 J18: the tool stopped the agent's turn at a limit (a new
    /// agent turn after the person's request).
    pub(crate) fn limit(
        &mut self,
        key: u64,
        at_ms: Option<i64>,
        hit: juggler_adapter::live::LimitHit,
    ) {
        self.agent(key, at_ms).parts.push(StoredPart::Limit(hit));
    }

    /// The agent's turn under way ends no earlier than `at_ms`.
    pub(crate) fn touch(&mut self, at_ms: Option<i64>) {
        if let Some(at_ms) = at_ms {
            touch(&mut self.turns, at_ms);
        }
    }

    /// The turns, their words trimmed and empty ones left out.
    pub(crate) fn finish(mut self) -> Vec<StoredTurn> {
        for turn in &mut self.turns {
            for part in &mut turn.parts {
                if let StoredPart::Words(words) = part {
                    *words = words.trim().to_owned();
                }
            }
            turn.parts
                .retain(|part| !matches!(part, StoredPart::Words(words) if words.is_empty()));
        }
        self.turns
            .retain(|turn| turn.speaker == StoredSpeaker::Assistant || !turn.parts.is_empty());
        self.turns
    }
}

/// `words` after a turn's last words, or as its next part.
fn append(turn: &mut StoredTurn, words: &str) {
    match turn.parts.last_mut() {
        Some(StoredPart::Words(was)) => *was = end_of(&format!("{was}{words}"), STORED_TEXT_CHARS),
        _ => turn
            .parts
            .push(StoredPart::Words(end_of(words, STORED_TEXT_CHARS))),
    }
}

/// The whole lines of `file` in `range` (each with where it starts),
/// oldest first: read back from its end until `max_counted` lines that
/// `counted` takes, `max_bytes` bytes or its start. A last line with no
/// newline yet (still being written) is left for the next read.
pub(crate) fn lines_back(
    file: &mut std::fs::File,
    range: Range<u64>,
    max_counted: usize,
    max_bytes: u64,
    counted: impl Fn(&[u8]) -> bool,
) -> std::io::Result<Vec<(u64, Vec<u8>)>> {
    let floor = range.start;
    let mut out: Vec<(u64, Vec<u8>)> = Vec::new();
    let mut tail: Vec<u8> = Vec::new();
    let mut pos = range.end;
    let mut first = true;
    let mut taken = 0usize;
    let mut read = 0u64;
    'back: while pos > floor && read < max_bytes {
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
                    if taken >= max_counted {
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

/// Whether `line` holds any of `needles` (a cheap look at the bytes; the
/// line is parsed after).
pub(crate) fn holds_any(line: &[u8], needles: &[&[u8]]) -> bool {
    needles
        .iter()
        .any(|needle| line.windows(needle.len()).any(|at| at == *needle))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_read_back_whole_and_a_line_being_written_waits() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("log.jsonl");
        std::fs::write(&path, b"{\"a\":1}\n{\"b\":2}\n{\"c\":").unwrap();
        let mut file = std::fs::File::open(&path).unwrap();
        let all = |_: &[u8]| true;
        let lines = lines_back(&mut file, 0..21, 600, u64::MAX, all).unwrap();
        assert_eq!(
            lines,
            vec![(0, b"{\"a\":1}".to_vec()), (8, b"{\"b\":2}".to_vec())]
        );
        let from = lines_back(&mut file, 8..21, 600, u64::MAX, all).unwrap();
        assert_eq!(from.len(), 1, "from a key");
        let before = lines_back(&mut file, 0..8, 600, u64::MAX, all).unwrap();
        assert_eq!(before.len(), 1, "before a key");
        let newest = lines_back(&mut file, 0..21, 1, u64::MAX, all).unwrap();
        assert_eq!(
            newest,
            vec![(8, b"{\"b\":2}".to_vec())],
            "the newest counted"
        );
    }
}
