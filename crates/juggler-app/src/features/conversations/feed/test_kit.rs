//! The feed's tests' shared setup (D-94: one place, not copied per
//! module): a transcript of `lines` written and followed.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use super::dto::ConversationDeltaInfo;
use super::{DeltaSink, FeedKey, Feeds};

/// A page that hears every change and keeps it.
#[derive(Default)]
pub(crate) struct Quiet(pub(crate) Mutex<Vec<ConversationDeltaInfo>>);

impl DeltaSink for Quiet {
    fn send(&self, delta: ConversationDeltaInfo) -> bool {
        self.0.lock().unwrap().push(delta);
        true
    }
}

/// Account `account`'s conversation `conversation`, no sub-agent's.
pub(crate) fn feed_key(account: &str, conversation: &str) -> FeedKey {
    FeedKey {
        account: account.to_owned(),
        conversation: conversation.to_owned(),
        subagent: None,
    }
}

/// A feed's path resolver that finds every conversation at `path`.
pub(crate) fn same(path: &Path) -> impl Fn(&FeedKey, &Path) -> Option<PathBuf> + '_ {
    move |_, _| Some(path.to_path_buf())
}

/// A transcript followed by one page.
pub(crate) struct Followed {
    pub(crate) feeds: Feeds,
    pub(crate) path: PathBuf,
    pub(crate) subscription: u64,
    pub(crate) generation: u32,
    /// Where each line starts, and the file's end last.
    pub(crate) at: Vec<u64>,
}

/// `lines` written to `dir/s.jsonl` and followed as Account `acc`'s
/// conversation `c1`.
pub(crate) fn follow_lines(dir: &Path, lines: &[String]) -> Followed {
    let path = dir.join("s.jsonl");
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    let at = std::iter::once(0)
        .chain(lines.iter().scan(0u64, |end, line| {
            *end += line.len() as u64 + 1;
            Some(*end)
        }))
        .collect();
    let feeds = Feeds::default();
    let snapshot = feeds.follow(
        feed_key("acc", "c1"),
        &path,
        30,
        Arc::new(Quiet::default()),
        8,
        std::time::Instant::now(),
    );
    Followed {
        feeds,
        path,
        subscription: snapshot.subscription.unwrap(),
        generation: snapshot.generation,
        at,
    }
}
