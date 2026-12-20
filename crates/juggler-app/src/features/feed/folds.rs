//! AJ-E3715 (found on the 0.5.9 NA1 lab): a day's repeats of one notice
//! are one item on the server. After a day on the lab, Home's All lens
//! filled its first page with about ten "Over now: your Mac is under
//! memory pressure" notices, and the night's Bot reports were all on page
//! two. 0.5.9 folded them in the window, but only what was loaded: the
//! folded notices still took page one's places.
//!
//! - **What folds.** A notice whose rollup is a day's (`items.rs`: an
//!   App started again by keep alive, a This Mac alert over), below level
//!   3: each local day's notices of one rollup key are one item, the
//!   newest, with how many it stands for and the first one's time
//!   (`facts.times`, `facts.first_ms`). Nothing broken folds, and a Bot
//!   report is never a notice. Its key is part of the item's `coalesce`,
//!   so the window shows one card for it however its pages were read.
//! - **Days, not a sliding window.** A fold is a local day (the day
//!   separators' day), so whether a notice is in a fold never depends on
//!   where a page starts or on what came after it.
//! - **The cursor stays exact.** A read takes the newest notice id of the
//!   walk's first page (`as_of`, carried in the cursor). A fold counts no
//!   notice written after it, and a page leaves out a fold whose newest
//!   notice sat above its start (a page before told it), so no notice is
//!   told twice or skipped, whether a fold straddles a page or a new
//!   notice joins one a page already read (it shows when the top is read
//!   again).

use std::collections::HashSet;

use jiff::tz::TimeZone;
use juggler_core::storage::Storage;
use juggler_core::storage::feed::{FeedKey, FeedNotice, FeedScope};

use super::dto::FeedItemInfo;
use super::items::{self, DAY_MS};
use super::usage_days::day_of;
use crate::error::AppResult;

/// The day `item` folds into, when it folds: its fold's key (its rollup
/// key and its local day) and the day's bounds.
#[must_use]
pub fn fold_of(item: &FeedItemInfo, zone: &TimeZone) -> Option<(String, (i64, i64))> {
    let key = item
        .rollup
        .as_deref()
        .filter(|_| item.rollup_window_ms == DAY_MS && item.level < 3)?;
    let day = day_of(item.at_ms, zone)?;
    Some((
        format!("fold:{key}@{}", day.start_ms),
        (day.start_ms, day.end_ms),
    ))
}

/// One read's folding: the folds it has told or left out so far.
pub struct Folding<'a> {
    storage: &'a Storage,
    scope: &'a FeedScope,
    before: Option<FeedKey>,
    as_of: i64,
    zone: TimeZone,
    decided: HashSet<String>,
}

impl<'a> Folding<'a> {
    /// A read starting after `before`, for a walk whose first page saw
    /// notices up to `as_of`, in the system's zone.
    #[must_use]
    pub fn new(
        storage: &'a Storage,
        scope: &'a FeedScope,
        before: Option<FeedKey>,
        as_of: i64,
    ) -> Self {
        // The one zone read (ADR-0039 §10, D-151; 0.5.11: a test's pin).
        Self::in_zone(
            storage,
            scope,
            before,
            as_of,
            crate::features::schedule::zone::local(),
        )
    }

    /// [`Self::new`] in `zone` (a test's).
    #[must_use]
    pub fn in_zone(
        storage: &'a Storage,
        scope: &'a FeedScope,
        before: Option<FeedKey>,
        as_of: i64,
        zone: TimeZone,
    ) -> Self {
        Self {
            storage,
            scope,
            before,
            as_of,
            zone,
            decided: HashSet::new(),
        }
    }

    /// `row` as this read tells it (rows come newest first): its item as
    /// is when it doesn't fold; the day's fold, at this its newest notice,
    /// with the day's count and first time; none for an older notice of a
    /// fold, a fold a page before told, or a notice written after the
    /// walk began.
    ///
    /// # Errors
    ///
    /// The typed storage error.
    pub fn tell(&mut self, row: &FeedNotice) -> AppResult<Option<FeedItemInfo>> {
        let Some(mut item) = items::of_notice(row) else {
            return Ok(None);
        };
        let Some((fold, day)) = fold_of(&item, &self.zone) else {
            return Ok(Some(item));
        };
        if row.notice.id > self.as_of || !self.decided.insert(fold.clone()) {
            return Ok(None);
        }
        let run: Vec<(FeedKey, i64)> = self
            .storage
            .feed()
            .notice_run(self.scope, &row.notice.kind, day, self.as_of)?
            .iter()
            .filter_map(|one| {
                let other = items::of_notice(one)?;
                (other.rollup == item.rollup).then_some((one.key, other.at_ms))
            })
            .collect();
        let newest = run.first().map_or(row.key, |(key, _)| *key);
        if self.before.is_some_and(|start| newest >= start) {
            return Ok(None);
        }
        item.coalesce = Some(fold);
        item.rollup = None;
        item.rollup_window_ms = 0;
        item.facts.times = Some(u32::try_from(run.len().max(1)).unwrap_or(u32::MAX));
        item.facts.first_ms = Some(run.last().map_or(item.at_ms, |(_, at)| *at));
        Ok(Some(item))
    }
}
