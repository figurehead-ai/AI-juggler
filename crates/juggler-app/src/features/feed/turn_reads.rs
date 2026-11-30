//! AJ-E805 R3 (idle CPU, 0.5.3): a finished turn read from its session's
//! transcript once, for every ask that names it (the feed post's summary,
//! its review, the same post drawn again).
//!
//! Every `feed_line` and `review_turn` ask read its turn from the
//! transcript (and its changes, twice over) before it looked at what it
//! had kept, and the feed's posts asked again each time they were drawn:
//! with ten sessions at work, the command reads rose to 5 to 12 % of a core
//! (`docs/qa/evidence/AJ-E805/idle-0.5.3.md`).
//!
//! A finished turn (one its end time names) is in the part of a transcript
//! already written: Claude Code's and Codex's transcripts grow by lines
//! appended, so while the file is the same one (its device and inode) and
//! no shorter, what was read for that turn still stands. A file written
//! again (another inode, or shorter) is read again; so is an ask with no
//! end (the last turn, which moves while the session works).

use std::collections::HashMap;
use std::hash::Hash;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The most turns kept by each reader.
pub const KEPT: usize = 256;

/// The file a turn was read from, as it was then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    dev: u64,
    ino: u64,
    len: u64,
}

impl Seen {
    /// The file at `path` now, `None` when it can't be read.
    #[must_use]
    pub fn of(path: &Path) -> Option<Self> {
        let meta = std::fs::metadata(path).ok()?;
        // The platform seam's identity (a system that can't tell yet reads
        // as one file, and the length still guards it).
        let (dev, ino) =
            juggler_platform::transfer::file_id(path).map_or((0, 0), |id| (id.device, id.inode));
        Some(Self {
            dev,
            ino,
            len: meta.len(),
        })
    }

    /// Whether `now` is this file grown by lines appended (the same file,
    /// no shorter).
    #[must_use]
    pub fn still(&self, now: &Self) -> bool {
        self.dev == now.dev && self.ino == now.ino && now.len >= self.len
    }
}

/// What names a turn in its file: when it ended and how (a review's or a
/// summary's ask).
pub type TurnEnd = (Option<i64>, Option<String>);

/// Turns read by their end ([`TurnEnd`]).
pub type ByEnd<V> = TurnReads<TurnEnd, V>;

/// One kept read: the file as it was, the value, when last used.
type Entry<V> = (Seen, V, u64);

/// Turns read, by `K` (what names the turn in its file), each with the
/// file as it was read.
pub struct TurnReads<K, V> {
    kept: Mutex<HashMap<(PathBuf, K), Entry<V>>>,
    used: std::sync::atomic::AtomicU64,
    reads: std::sync::atomic::AtomicU64,
}

impl<K, V> Default for TurnReads<K, V> {
    fn default() -> Self {
        Self {
            kept: Mutex::new(HashMap::new()),
            used: std::sync::atomic::AtomicU64::new(0),
            reads: std::sync::atomic::AtomicU64::new(0),
        }
    }
}

impl<K: Eq + Hash + Clone, V: Clone> TurnReads<K, V> {
    /// The turn `key` names in `path`: what was read for it while the file
    /// only grew since, else `read()` now (kept when `keep` says so; a
    /// turn with no end is never kept, `finished` false).
    pub fn get(
        &self,
        path: &Path,
        key: &K,
        finished: bool,
        read: impl FnOnce() -> V,
        keep: impl FnOnce(&V) -> bool,
    ) -> V {
        use std::sync::atomic::Ordering;
        let now = Seen::of(path);
        let at = (path.to_path_buf(), key.clone());
        if finished
            && let Some(now) = now
            && let Ok(mut kept) = self.kept.lock()
            && let Some((seen, value, used)) = kept.get_mut(&at)
            && seen.still(&now)
        {
            *used = self.used.fetch_add(1, Ordering::Relaxed);
            return value.clone();
        }
        self.reads.fetch_add(1, Ordering::Relaxed);
        let value = read();
        if finished
            && let Some(now) = now
            && keep(&value)
            && let Ok(mut kept) = self.kept.lock()
        {
            let used = self.used.fetch_add(1, Ordering::Relaxed);
            kept.insert(at, (now, value.clone(), used));
            if kept.len() > KEPT
                && let Some(oldest) = kept
                    .iter()
                    .min_by_key(|(_, (_, _, used))| *used)
                    .map(|(at, _)| at.clone())
            {
                kept.remove(&oldest);
            }
        }
        value
    }

    /// How many times a transcript was read (the tests' and the probe's
    /// count).
    #[must_use]
    pub fn reads(&self) -> u64 {
        self.reads.load(std::sync::atomic::Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]
    use super::*;
    use std::io::Write as _;

    #[test]
    fn a_finished_turn_is_read_once_while_its_file_only_grows() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.jsonl");
        std::fs::write(&path, "one\n").unwrap();
        let reads: TurnReads<i64, usize> = TurnReads::default();
        let read = || std::fs::read_to_string(&path).unwrap().len();
        // Twenty asks for one finished turn: one read.
        for _ in 0..20 {
            assert_eq!(reads.get(&path, &1, true, read, |_| true), 4);
        }
        assert_eq!(reads.reads(), 1);
        // Lines appended (the session works on): still that one read.
        std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap()
            .write_all(b"two\n")
            .unwrap();
        assert_eq!(reads.get(&path, &1, true, read, |_| true), 4);
        assert_eq!(reads.reads(), 1);
        // Another turn is its own read; a turn with no end is read each time.
        assert_eq!(reads.get(&path, &2, true, read, |_| true), 8);
        reads.get(&path, &0, false, read, |_| true);
        reads.get(&path, &0, false, read, |_| true);
        assert_eq!(reads.reads(), 4);
        // Written again shorter: read again.
        std::fs::write(&path, "x\n").unwrap();
        assert_eq!(reads.get(&path, &1, true, read, |_| true), 2);
        assert_eq!(reads.reads(), 5);
    }

    #[test]
    fn an_answer_turned_down_is_read_again_and_the_oldest_goes_first() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.jsonl");
        std::fs::write(&path, "one\n").unwrap();
        let reads: TurnReads<usize, usize> = TurnReads::default();
        reads.get(&path, &0, true, || 0, |_| false);
        reads.get(&path, &0, true, || 0, |_| false);
        assert_eq!(reads.reads(), 2);
        for n in 1..=KEPT + 1 {
            reads.get(&path, &n, true, || n, |_| true);
        }
        // The first kept went for the newest.
        reads.get(&path, &1, true, || 1, |_| true);
        assert_eq!(reads.reads(), 2 + KEPT as u64 + 2);
    }
}
