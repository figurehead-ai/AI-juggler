//! AJ-E805 R3 (0.5.4): whether a file or folder changed since it was last
//! read, from its size, time and identity alone, for the subagent readers
//! the rail's count refreshes every 2 s
//! (`juggler_adapter::subagents::SubagentReader::revision`): a record
//! that stands still is looked at with one `stat`, never read again.
//!
//! A time is trusted only once it is older than a coarse clock's tick
//! ([`RACY`]): on a file system that keeps whole seconds (HFS+) or two
//! (FAT), a change made within the same tick as the read leaves the same
//! time and size behind, so a stamp read that close to its time is looked
//! at again (read again) until it is old enough. A folder's time moves
//! when a file in it is added, removed or renamed, not when one is
//! written to.

use std::time::{Duration, SystemTime};

/// How old a time must be when read to be trusted.
pub const RACY: Duration = Duration::from_secs(2);

/// A file's or folder's size, time (ns since the epoch) and identity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stamp {
    len: u64,
    modified_ns: u128,
    identity: u64,
}

impl Stamp {
    /// What `metadata` says.
    #[must_use]
    pub fn of(metadata: &std::fs::Metadata) -> Self {
        Self {
            len: metadata.len(),
            modified_ns: metadata
                .modified()
                .ok()
                .and_then(|at| at.duration_since(SystemTime::UNIX_EPOCH).ok())
                .map_or(0, |at| at.as_nanos()),
            identity: crate::transcript_tail::file_identity(metadata),
        }
    }

    /// The stamp of `path` now; `None` when it can't be read.
    #[must_use]
    pub fn at(path: &std::path::Path) -> Option<Self> {
        std::fs::metadata(path)
            .ok()
            .map(|metadata| Self::of(&metadata))
    }

    /// Whether its time was at least [`RACY`] old at `now`.
    fn settled(&self, now: SystemTime) -> bool {
        SystemTime::UNIX_EPOCH
            .checked_add(Duration::from_nanos(
                u64::try_from(self.modified_ns).unwrap_or(u64::MAX),
            ))
            .and_then(|modified| now.duration_since(modified).ok())
            .is_some_and(|age| age >= RACY)
    }
}

/// The stamp a record had when it was last read.
#[derive(Clone, Copy, Debug, Default)]
pub struct Seen {
    last: Option<(Stamp, bool)>,
}

impl Seen {
    /// Whether the record whose stamp is now `now` is the one read last:
    /// the same stamp, and one old enough to trust when it was read.
    #[must_use]
    pub fn unchanged(&self, now: &Stamp) -> bool {
        matches!(self.last, Some((stamp, true)) if stamp == *now)
    }

    /// The record was read with the stamp `stamp` (taken before the read).
    pub fn read(&mut self, stamp: Stamp) {
        self.last = Some((stamp, stamp.settled(SystemTime::now())));
    }

    /// Forgets what was read: the next look reads it again.
    pub fn forget(&mut self) {
        self.last = None;
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        reason = "tests on their own temporary files: a failure ends the test"
    )]

    use super::*;

    fn backdate(path: &std::path::Path, secs: u64) {
        std::fs::File::open(path)
            .unwrap()
            .set_modified(SystemTime::now() - Duration::from_secs(secs))
            .unwrap();
    }

    #[test]
    fn a_settled_record_is_unchanged_until_its_size_time_or_identity_moves() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("record.json");
        std::fs::write(&file, "{}").unwrap();
        backdate(&file, 60);
        let mut seen = Seen::default();
        let stamp = Stamp::at(&file).unwrap();
        assert!(!seen.unchanged(&stamp), "never read: read it");
        seen.read(stamp);
        assert!(seen.unchanged(&Stamp::at(&file).unwrap()));
        std::fs::write(&file, "{\"a\":1}").unwrap();
        assert!(!seen.unchanged(&Stamp::at(&file).unwrap()), "written");
    }

    #[test]
    fn a_record_read_within_a_clock_tick_of_its_time_is_read_again() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("record.json");
        std::fs::write(&file, "{}").unwrap();
        let mut seen = Seen::default();
        let stamp = Stamp::at(&file).unwrap();
        seen.read(stamp);
        assert!(
            !seen.unchanged(&stamp),
            "a change within the same tick could leave this very stamp"
        );
        seen.forget();
        backdate(&file, 60);
        let stamp = Stamp::at(&file).unwrap();
        seen.read(stamp);
        assert!(seen.unchanged(&stamp));
    }

    #[test]
    fn a_folder_moves_when_a_file_is_added_not_when_one_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("subagents");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("agent-a.jsonl"), "{}\n").unwrap();
        backdate(&folder, 60);
        let mut seen = Seen::default();
        seen.read(Stamp::at(&folder).unwrap());
        use std::io::Write as _;
        std::fs::OpenOptions::new()
            .append(true)
            .open(folder.join("agent-a.jsonl"))
            .unwrap()
            .write_all(b"{}\n")
            .unwrap();
        assert!(seen.unchanged(&Stamp::at(&folder).unwrap()));
        std::fs::write(folder.join("agent-b.jsonl"), "{}\n").unwrap();
        assert!(!seen.unchanged(&Stamp::at(&folder).unwrap()));
    }
}
