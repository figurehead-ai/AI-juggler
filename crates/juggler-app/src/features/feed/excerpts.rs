//! AJ-E3708 (D-120 option A): each feed item's excerpt, the agent's own
//! words for what it did or asks, from the sources its adapter declares
//! (`juggler_adapter::excerpts`), at no model cost and fully local.
//!
//! - **The turn-end hook.** In a session AI Juggler started with its
//!   state reports, the tool's own `Stop` hook hands over the agent's
//!   closing words; the report program sends them only when the app asks
//!   (Last messages on), and they are [`heard`] here, keyed by the
//!   transcript the session's own record links (never a path a report
//!   names), with when they came. A turn's facts then quote the hook's
//!   words in place of the transcript's ([`hook_words`]): the documented
//!   route first, the transcript (which the tool calls internal) the
//!   fallback, so a transcript whose shape moved still has its excerpt.
//! - **The tool's own history.** Every other turn's words, read with the
//!   turn from its transcript, rollout or store (`feed::turns`).
//! - **The cache** (D-58). What the feed keeps of each conversation's
//!   turns, the excerpt among each turn's facts, keyed by the
//!   conversation and the turn (`feed::turns`' kept reads), and the words
//!   heard, is one registered local cache ([`local_cache`]): named in
//!   Settings › Advanced › Local cache, emptied by Clear cache and by
//!   turning the cache off, and by turning Last messages off. In memory
//!   only: nothing is written to disk, and a restart reads the
//!   transcripts again.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, Weak};

use juggler_adapters::turn_changes::SLACK_MS;

use crate::features::cache::{About, Item, LocalCache, Trim};
use crate::state::AppState;

/// The cache's key.
pub const ID: &str = "feed-excerpts";

/// The most conversations whose heard words are kept.
const HEARD_MAX: usize = 256;

/// The most turns' words kept per conversation (its newest).
const PER_CONVERSATION: usize = 4;

/// How long after its turn's last answer the hook's words may come and
/// still be that turn's (the hook runs as the turn ends; a slow machine
/// or a long stop hook of the user's own may hold it).
pub const HEARD_AFTER_MS: i64 = 10 * 60 * 1000;

/// One turn's closing words, as the hook gave them.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Heard {
    at_ms: i64,
    words: String,
}

static HEARD: LazyLock<Mutex<HashMap<PathBuf, VecDeque<Heard>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Keeps `words`, the agent's closing words the turn-end hook of the
/// session whose transcript is `transcript` gave at `at_ms`; what was
/// kept of that transcript is read again, so its turn quotes them.
pub fn heard(transcript: &Path, words: &str, at_ms: i64) {
    let words = words.trim();
    if words.is_empty() {
        return;
    }
    // Kept by the file's real path: a reader may name it through a link
    // (`/var` for `/private/var`), and finds it by either.
    let key = transcript
        .canonicalize()
        .unwrap_or_else(|_| transcript.to_path_buf());
    if let Ok(mut heard) = HEARD.lock() {
        if heard.len() >= HEARD_MAX && !heard.contains_key(&key) {
            heard.clear();
        }
        let kept = heard.entry(key).or_default();
        kept.push_back(Heard {
            at_ms,
            words: words.to_owned(),
        });
        while kept.len() > PER_CONVERSATION {
            kept.pop_front();
        }
    }
    super::turns::reread(transcript);
}

/// The hook's words for the turn of the transcript at `transcript` whose
/// last answer was written at `at_ms`, when they came for it: at or after
/// that time (less the clock's slack) and before `next_ms`, the next
/// turn's (none for the newest), within [`HEARD_AFTER_MS`].
#[must_use]
pub fn hook_words(transcript: &Path, at_ms: i64, next_ms: Option<i64>) -> Option<String> {
    let heard = HEARD.lock().ok()?;
    if heard.is_empty() {
        return None;
    }
    let kept = heard.get(transcript).or_else(|| {
        let real = transcript.canonicalize().ok()?;
        heard.get(&real)
    })?;
    kept.iter()
        .find(|said| {
            said.at_ms >= at_ms - SLACK_MS
                && said.at_ms <= at_ms + HEARD_AFTER_MS
                && next_ms.is_none_or(|next| said.at_ms < next - SLACK_MS)
        })
        .map(|said| said.words.clone())
}

/// Forgets every heard word (Last messages off, Clear cache).
pub fn forget_heard() {
    if let Ok(mut heard) = HEARD.lock() {
        heard.clear();
    }
}

/// The bytes of words the cache holds: the heard words and the kept
/// turns' facts' words.
fn held() -> usize {
    HEARD.lock().map_or(0, |heard| {
        heard
            .values()
            .flatten()
            .map(|said| said.words.len())
            .sum::<usize>()
    }) + super::turns::kept_bytes()
}

/// Forgets everything the cache keeps.
pub fn forget() {
    forget_heard();
    super::turns::forget();
}

/// The cache to register.
#[must_use]
pub fn local_cache(state: &Arc<AppState>) -> Arc<dyn LocalCache> {
    Arc::new(ExcerptCache {
        state: Arc::downgrade(state),
        location: state.data_dir.clone(),
        about: About {
            id: ID,
            name: "Feed excerpts",
            speeds_up: "Home's feed quotes what each agent said at the end of its turn at once, without reading its conversation again.",
            slower: "Each conversation's last turns are read again from the tool's own files as Home's feed shows them.",
            trim: Trim::Partly,
            own_switch: None,
            max_entries: None,
            shaped_by: &[],
        },
    })
}

struct ExcerptCache {
    state: Weak<AppState>,
    location: PathBuf,
    about: About,
}

impl LocalCache for ExcerptCache {
    fn about(&self) -> &About {
        &self.about
    }

    fn location(&self) -> PathBuf {
        self.location.clone()
    }

    fn items(&self, _limit: usize) -> Vec<Item> {
        // One entry, in memory: the bytes of words it holds.
        let held = held();
        let kept = self.state.upgrade().filter(|_| held > 0).map(|_| {
            (
                u64::try_from(held).unwrap_or(u64::MAX),
                std::time::SystemTime::now(),
            )
        });
        Item::whole(self.location.join(ID), kept)
    }

    fn remove(&self, _item: &Item) -> u64 {
        let held = held();
        forget();
        u64::try_from(held).unwrap_or(u64::MAX)
    }

    fn clear(&self) -> std::io::Result<()> {
        forget();
        Ok(())
    }
}

#[cfg(test)]
#[path = "excerpts_tests.rs"]
mod tests;
