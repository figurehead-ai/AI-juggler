//! AJ-E3402: find in a followed conversation (⌘F on its page).
//!
//! The words are found where the page's turns come from: the read a
//! follow was given (`subscription`, `generation`), so a hit's offset
//! names a line of the same file the page's turns are keyed by, and the
//! page pages back to it with `conversations_earlier`. What is matched is
//! what the page shows, redacted as it is (D-14):
//! [`juggler_adapters::conversation_find`].
//!
//! - **Newest first, bounded**: each call reads back at most
//!   [`SCAN_BYTES`] from where the last one stopped, and answers early
//!   (past a quarter of a second) with the hits it has; the page asks
//!   again from `further` until the start.
//! - **The outside-conversation index, when the user turned it on**
//!   (AJ-E1538, Settings › Privacy): past the newest [`SCAN_BYTES`] of a
//!   conversation no AI Juggler session owns, the index names the lines
//!   holding every word, and each is checked against what the page shows
//!   (a hit is never a line the page doesn't show the words of). The
//!   index holds words, not a step's command line, and matches words by
//!   their start, so a find there finds a little less than a read.
//! - **Kept nowhere** (D-37): nothing is written; the words are read
//!   when asked and sent to the page only.

use std::sync::Arc;
use std::time::Duration;

use juggler_adapters::conversation_feed::Lines;
use juggler_adapters::conversation_find::{
    FindBack, FindBudget, FoundLine, Needle, SCAN_BYTES, find_back, find_line,
};

use super::{Feeds, Redactor};
use crate::features::conversations::last_messages;
use crate::state::AppState;

/// The most lines one answer carries.
pub const HITS_MAX: usize = 500;

/// How long one call reads before it answers with the hits it has.
const ANSWER_SOON: Duration = Duration::from_millis(250);

/// How far back from a transcript's end the index takes over (when on):
/// the newest part is always read, so what a find finds there is exactly
/// what the page shows.
#[cfg(not(test))]
const INDEX_PAST: u64 = SCAN_BYTES;
#[cfg(test)]
const INDEX_PAST: u64 = 1024;

/// One line holding the words.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FindHitInfo {
    /// Where the line starts: the turn holding it starts at or before.
    #[ts(type = "number")]
    pub offset: u64,
    /// How many times the words are in what the page shows of it.
    pub count: u32,
    /// The words around the first, as shown.
    pub snippet: String,
}

/// What one find found.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FindPageInfo {
    /// `shown`; `gone` (the follow ended or the file was read again:
    /// find again); `off` (Last messages off); `compressed`;
    /// `unreadable`.
    pub state: String,
    /// The read it searched (the page's turns' generation).
    pub generation: u32,
    /// The lines, newest first.
    pub hits: Vec<FindHitInfo>,
    /// Where to go on from (find again before it); `null` once the whole
    /// conversation was searched.
    #[ts(type = "number | null")]
    pub further: Option<u64>,
    /// Bytes of the transcript this call read (the page says how far
    /// back it has looked).
    #[ts(type = "number")]
    pub read: u64,
    /// The outside-conversation index named these lines.
    pub from_index: bool,
}

impl FindPageInfo {
    fn without(state: &str, generation: u32) -> Self {
        Self {
            state: state.to_owned(),
            generation,
            hits: Vec::new(),
            further: None,
            read: 0,
            from_index: false,
        }
    }
}

fn hit_info(hit: FoundLine) -> FindHitInfo {
    FindHitInfo {
        offset: hit.offset,
        count: hit.count,
        snippet: hit.snippet,
    }
}

/// Core of `conversations_find`: `query` in the conversation the read
/// `subscription` was given (`generation`), before `before` (its end when
/// `None`).
#[must_use]
pub fn find_impl(
    state: &Arc<AppState>,
    feeds: &Feeds,
    subscription: u64,
    generation: u32,
    query: &str,
    before: Option<u64>,
) -> FindPageInfo {
    if !last_messages::enabled(state) {
        return FindPageInfo::without("off", generation);
    }
    let Some((key, path)) = feeds.read_of(subscription, generation) else {
        return FindPageInfo::without("gone", generation);
    };
    let Some(needle) = Needle::new(query) else {
        return FindPageInfo::without("shown", generation);
    };
    let lines = key.lines();
    if let Some(before) = before
        && lines == Lines::Session
        && let Some(page) = from_index(state, &key, &path, &needle, query, before)
    {
        return FindPageInfo { generation, ..page };
    }
    let budget = FindBudget {
        bytes: SCAN_BYTES,
        lines: HITS_MAX,
        time: ANSWER_SOON,
    };
    match find_back(&path, before, &needle, lines, Some(&Redactor), budget) {
        Ok(FindBack::Page(page)) => FindPageInfo {
            state: "shown".to_owned(),
            generation,
            hits: page.lines.into_iter().map(hit_info).collect(),
            further: page.further,
            read: page.read,
            from_index: false,
        },
        Ok(FindBack::Compressed) => FindPageInfo::without("compressed", generation),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            FindPageInfo::without("gone", generation)
        }
        Err(_) => FindPageInfo::without("unreadable", generation),
    }
}

/// Past the newest [`INDEX_PAST`] bytes of an outside conversation the index
/// holds up to `before`: its candidates, each checked against what the
/// page shows. `None` to read the file instead.
fn from_index(
    state: &Arc<AppState>,
    key: &super::FeedKey,
    path: &std::path::Path,
    needle: &Needle,
    query: &str,
    before: u64,
) -> Option<FindPageInfo> {
    let len = std::fs::metadata(path).ok()?.len();
    if len.saturating_sub(before) < INDEX_PAST {
        return None;
    }
    let candidates = crate::features::outside_search::candidates_before(
        state,
        &key.account,
        &key.conversation,
        path,
        query,
        before,
        HITS_MAX,
    )
    .ok()??;
    let full = candidates.len() >= HITS_MAX;
    let further = if full {
        candidates.last().copied()
    } else {
        None
    };
    let hits = candidates
        .into_iter()
        .filter_map(|offset| {
            find_line(path, offset, needle, Lines::Session, Some(&Redactor))
                .ok()
                .flatten()
        })
        .map(hit_info)
        .collect();
    Some(FindPageInfo {
        state: "shown".to_owned(),
        generation: 0,
        hits,
        further,
        read: 0,
        from_index: true,
    })
}

#[cfg(test)]
#[path = "find_tests.rs"]
mod tests;
