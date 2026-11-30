//! A cache kept in memory only, as one of D-58's local caches: named in
//! Settings › Advanced › Local cache with its size, emptied by Clear cache
//! and by turning the cache off, trimmed whole when the budget asks. It
//! writes no file and survives no restart; its owner reads its source
//! again. The relation counts (AJ-E3102) and the feed's excerpts
//! (AJ-E3708) register through it.

use std::path::PathBuf;
use std::time::SystemTime;

use super::{About, Item, LocalCache};

/// What it holds now: its size and last use, `None` when empty.
pub type Held = Box<dyn Fn() -> Option<(u64, SystemTime)> + Send + Sync>;

/// Empties it; the bytes freed.
pub type Forget = Box<dyn Fn() -> u64 + Send + Sync>;

/// A cache in memory, described by `about`, measured by `held`, emptied
/// by `forget`.
pub struct InMemory {
    about: About,
    location: PathBuf,
    held: Held,
    forget: Forget,
}

impl InMemory {
    /// One under `location` (AI Juggler's data folder: where Settings
    /// says it is).
    #[must_use]
    pub fn new(about: About, location: PathBuf, held: Held, forget: Forget) -> Self {
        Self {
            about,
            location,
            held,
            forget,
        }
    }
}

impl LocalCache for InMemory {
    fn about(&self) -> &About {
        &self.about
    }

    fn location(&self) -> PathBuf {
        self.location.clone()
    }

    fn items(&self, _limit: usize) -> Vec<Item> {
        // One entry: what it keeps in memory.
        Item::whole(self.location.join(self.about.id), (self.held)())
    }

    fn remove(&self, _item: &Item) -> u64 {
        (self.forget)()
    }

    fn clear(&self) -> std::io::Result<()> {
        (self.forget)();
        Ok(())
    }
}
