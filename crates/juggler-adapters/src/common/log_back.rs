//! A session log read back from a point, whole lines only: the turn
//! readers of the tools that keep one append-only log per session (Muse
//! Code's `session.jsonl`, Kimi Code's `wire.jsonl`, Grok Build's
//! `updates.jsonl`) read a window of it from its end, bounded by how many
//! lines that count they take and by bytes.

use std::io::{Read, Seek, SeekFrom};
use std::ops::Range;

/// How much of a log one step back reads.
pub(crate) const CHUNK: u64 = 1024 * 1024;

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
