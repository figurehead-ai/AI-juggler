//! An agent that ended and works again. One that finished can be sent
//! another message: it goes on in its own transcript, under the same id,
//! and the transcript that started it says only its next end. So a line
//! in its own transcript written after its last end says it is at work
//! (until that next end is heard).
//!
//! It is looked at when the session's transcript grew (the message to it
//! is written there) and when the folder is listed: one `stat` for each
//! ended agent, and the end of its transcript only when that was written
//! to since it ended and since the last look. One still at work is looked
//! at when the folder is listed: when it last wrote is how the app tells
//! long work from one left on.

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;

/// Lines written this soon after an end belong to it (its last lines and
/// the word that it ended are written by different hands).
const SETTLING_MS: i64 = 5_000;

/// How much of a transcript's end is read for its last time: more only
/// while no dated line was found (a line can hold a whole file).
const TAIL_BYTES: [u64; 3] = [64 * 1024, 1024 * 1024, 8 * 1024 * 1024];

/// An agent's transcript as last looked at.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct LastSeen {
    len: u64,
    /// Its last line's time.
    pub(super) last_ms: Option<i64>,
}

impl LastSeen {
    /// Looks at the transcript `path` of an agent that ended at `ended_ms`
    /// (`None`: it hasn't): true when its last time moved.
    pub(super) fn look(&mut self, path: &Path, ended_ms: Option<i64>) -> bool {
        let Ok(metadata) = std::fs::metadata(path) else {
            return false;
        };
        let written = super::modified_ms(&metadata);
        if metadata.len() == self.len || ended_ms.is_some_and(|end| written <= end + SETTLING_MS) {
            return false;
        }
        self.len = metadata.len();
        let last_ms = last_timestamp(path, self.len);
        let moved = last_ms != self.last_ms;
        self.last_ms = last_ms;
        moved
    }

    /// When it was last seen at work, if that was after it ended.
    pub(super) fn since(self, ended_ms: i64) -> Option<i64> {
        self.last_ms.filter(|at| *at > ended_ms + SETTLING_MS)
    }
}

/// The last `"timestamp"` in a transcript of `len` bytes.
fn last_timestamp(path: &Path, len: u64) -> Option<i64> {
    let mut file = std::fs::File::open(path).ok()?;
    for most in TAIL_BYTES {
        let from = len.saturating_sub(most);
        file.seek(SeekFrom::Start(from)).ok()?;
        let mut bytes = Vec::new();
        (&file).take(most).read_to_end(&mut bytes).ok()?;
        let found = memchr::memmem::rfind_iter(&bytes, br#""timestamp":""#)
            .find_map(|at| super::own::timestamp_of(&bytes[at..]));
        if found.is_some() || from == 0 {
            return found;
        }
    }
    None
}
