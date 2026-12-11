//! What a project folder holds (its icon, its repository), read once and
//! remembered for five minutes per folder; a folder the system guards
//! (Documents, another disk) is read only once its entry is primed, and
//! nothing is remembered while it waits, so the value shows as soon as
//! it is (PAT-OSP-3, the 0.5.8 RC).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How long a folder's read is remembered.
const KEEP: Duration = Duration::from_secs(300);

/// One read per folder, remembered for [`KEEP`].
pub(crate) struct FolderCache<V>(Mutex<Option<HashMap<PathBuf, (V, Instant)>>>);

impl<V: Clone + Default> FolderCache<V> {
    /// An empty cache (a `static`'s).
    pub(crate) const fn new() -> Self {
        Self(Mutex::new(None))
    }

    /// `read(root)`, or what it gave within [`KEEP`]; the default (nothing
    /// read) while `root` waits for its entry.
    pub(crate) fn read(&self, root: &Path, read: impl FnOnce(&Path) -> V) -> V {
        if !crate::os_prompts::may_read(root) {
            return V::default();
        }
        if let Ok(map) = self.0.lock()
            && let Some((value, at)) = map.as_ref().and_then(|map| map.get(root))
            && at.elapsed() < KEEP
        {
            return value.clone();
        }
        let value = read(root);
        if let Ok(mut map) = self.0.lock() {
            map.get_or_insert_with(HashMap::new)
                .insert(root.to_path_buf(), (value.clone(), Instant::now()));
        }
        value
    }
}
