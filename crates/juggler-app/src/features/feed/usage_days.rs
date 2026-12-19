//! AJ-E3704 G6 (W10): yesterday's usage, and each earlier day's, as one
//! quiet item per local day that had usage: "Yesterday: 1.4M tokens
//! across 3 accounts and 18 sessions. web-app was the busiest."
//!
//! - **A read, not a job.** A day is summed from the usage store
//!   ([`juggler_core::storage::UsageHistoryRepo::day`]) only when a feed
//!   page reaches it; nothing runs on a timer.
//! - **Local days** through `jiff` (the system's zone): a DST day is 23
//!   or 25 hours, never a UTC day. Today isn't over, so it has no item.
//! - **Kept** in memory by `(the store, day, its folders)` once the day is settled
//!   (it ended more than `SETTLED_MS` ago), with the store's settled stamp
//!   and the day's own print: the stamp moves when an older message is
//!   written or its cost changes; then a day whose print (its calls and
//!   their tokens) is the same stays kept, and a day a late ingest reached
//!   is summed again, only that one. A day still settling is summed again
//!   on each page. The memory is one of D-58's local caches
//!   ("Usage by day"), emptied by Clear cache.
//! - **Bounded.** A page walks at most [`HORIZON_DAYS`] days back (the
//!   notices' horizon) and gives at most its limit of days with usage.
//!   It is read after the other journals and stops at the page's floor
//!   (0.5.7): a day older than the page's last item can't make the page,
//!   so it isn't summed (Dev: 30 days summed at each start held storage
//!   for 7.6 s).
//! - **Where.** The unfiltered feed and an Account's (its folders only);
//!   a chip, a project or a pool leaves it out, as the digests' source
//!   does.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

use jiff::tz::TimeZone;
use juggler_core::storage::feed::{FeedKey, rank as feed_rank};
use juggler_core::storage::{DayUsage, SETTLED_MS, Storage};

use super::dto::{
    FeedAuthorInfo, FeedFactsInfo, FeedItemInfo, FeedUsageDayInfo, FeedWindowPeakInfo,
};
use super::page::{Ask, FeedSource, Read};
use crate::error::AppResult;
use crate::features::cache::memory::InMemory;
use crate::features::cache::{About, LocalCache, Trim};
use crate::state::AppState;

/// The feed's kind for a day's usage.
pub const KIND: &str = "usage_day";

/// Its rank: after the digests (7).
pub const RANK: i64 = feed_rank::DIGESTS + 1;

/// The most days a page walks back.
pub const HORIZON_DAYS: usize = 30;

/// The cache's key (never shown).
const CACHE_ID: &str = "usage-days";

/// A kept day: the settled stamp it was last checked at, its print then
/// ([`juggler_core::storage::UsageHistoryRepo::day_print`]) and what it
/// summed.
type Kept = HashMap<(i64, i64, Option<Vec<String>>), Entry>;

/// Each store's kept days, by its token, with when it was last used
/// (0.5.7: one map for every store was cleared whole when full, so one
/// store's days could empty another's; a test's parallel neighbour did).
/// A store's size cap and its clear touch only its own days.
#[derive(Default)]
struct Stores {
    by_token: HashMap<i64, (u64, Kept)>,
    used: u64,
}

/// The most stores kept at once; the one used longest ago goes first (a
/// restored store starts afresh with a new token).
const STORES_KEPT: usize = 64;

impl Stores {
    /// `token`'s kept days, made if new; marks them used.
    fn of(&mut self, token: i64) -> &mut Kept {
        self.used += 1;
        if !self.by_token.contains_key(&token) && self.by_token.len() >= STORES_KEPT {
            let oldest = self
                .by_token
                .iter()
                .min_by_key(|(_, (used, _))| *used)
                .map(|(token, _)| *token);
            if let Some(oldest) = oldest {
                self.by_token.remove(&oldest);
            }
        }
        let used = self.used;
        let (at, kept) = self.by_token.entry(token).or_default();
        *at = used;
        kept
    }

    /// The days kept for `token`.
    fn len_of(&self, token: i64) -> usize {
        self.by_token.get(&token).map_or(0, |(_, kept)| kept.len())
    }
}

/// The token of `state`'s store (`None` once the state is gone or its
/// store can't say).
fn token_of(state: &std::sync::Weak<AppState>) -> Option<i64> {
    let state = state.upgrade()?;
    let storage = state.storage.lock().ok()?;
    storage
        .usage_history()
        .settled_stamp()
        .ok()
        .map(|(token, _)| token)
}

/// One kept day.
#[derive(Clone, Debug)]
struct Entry {
    stamp: (i64, i64),
    print: (i64, i64, i64),
    usage: Option<DayUsage>,
}

static KEPT: LazyLock<Mutex<Stores>> = LazyLock::new(|| Mutex::new(Stores::default()));

thread_local! {
    /// Days this thread summed from the store (the tests hold a page to
    /// the days it had to read).
    static SUMMED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// How many days this thread summed from the store so far.
#[must_use]
pub fn summed() -> u64 {
    SUMMED.with(std::cell::Cell::get)
}

/// The days' usage, a page at a time.
pub struct UsageDays;

/// The source, for the feed's list.
pub const SOURCE: UsageDays = UsageDays;

/// One local day: its start and its end (the next day's start), epoch ms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Day {
    /// Local midnight.
    pub start_ms: i64,
    /// The next local midnight.
    pub end_ms: i64,
}

/// The local day holding `at_ms` in `zone`.
#[must_use]
pub fn day_of(at_ms: i64, zone: &TimeZone) -> Option<Day> {
    let zoned = jiff::Timestamp::from_millisecond(at_ms)
        .ok()?
        .to_zoned(zone.clone());
    let start = zoned.start_of_day().ok()?;
    let next = zoned.date().tomorrow().ok()?.to_zoned(zone.clone()).ok()?;
    Some(Day {
        start_ms: start.timestamp().as_millisecond(),
        end_ms: next.timestamp().as_millisecond(),
    })
}

/// A day's place in the feed: its last moment (so it sits under its own
/// day), the rank, the day's start as its row.
#[must_use]
pub const fn key_of(day: Day) -> FeedKey {
    FeedKey {
        at_ms: day.end_ms - 1,
        source: RANK,
        rowid: day.start_ms,
    }
}

/// The day's usage, kept once settled: the same stamp, kept as is; the
/// stamp moved (an older call written or changed somewhere), kept while
/// the day's own print is the same, summed again when it isn't.
fn usage(storage: &Storage, day: Day, folders: Option<&[String]>, now: i64) -> Option<DayUsage> {
    let settled = day.end_ms <= now - SETTLED_MS;
    let history = storage.usage_history();
    let stamp = history.settled_stamp().ok();
    // The store's token first: a restored store (or a test's) never
    // reads another's days.
    let key = (
        stamp.map_or(0, |(token, _)| token),
        day.start_ms,
        folders.map(<[String]>::to_vec),
    );
    let kept = KEPT
        .lock()
        .ok()
        .and_then(|mut stores| stores.of(key.0).get(&key).cloned());
    if settled
        && let (Some(stamp), Some(entry)) = (stamp, kept.as_ref())
        && entry.stamp == stamp
    {
        return entry.usage.clone();
    }
    let print = history.day_print(day.start_ms, day.end_ms, folders).ok();
    let still = settled
        && kept
            .as_ref()
            .is_some_and(|entry| Some(entry.print) == print);
    let usage = if still {
        kept.and_then(|entry| entry.usage)
    } else {
        SUMMED.with(|summed| summed.replace(summed.get() + 1));
        history
            .day(day.start_ms, day.end_ms, folders)
            .ok()
            .flatten()
    };
    if settled
        && let (Some(stamp), Some(print)) = (stamp, print)
        && let Ok(mut stores) = KEPT.lock()
    {
        let kept = stores.of(key.0);
        if kept.len() >= HORIZON_DAYS * 8 {
            kept.clear();
        }
        kept.insert(
            key,
            Entry {
                stamp,
                print,
                usage: usage.clone(),
            },
        );
    }
    usage
}

/// The item for `day`'s usage.
fn item_of(storage: &Storage, day: Day, usage: &DayUsage) -> FeedItemInfo {
    // New tokens, as Usage counts them (the 0.3.7 audit): input, cache
    // writes, output and reasoning; cache reads apart.
    let tokens = usage.tokens;
    let total = tokens
        .input
        .saturating_add(tokens.cache_write)
        .saturating_add(tokens.output)
        .saturating_add(tokens.reasoning);
    let top = usage.peak.as_ref().map(|peak| {
        let own = storage
            .accounts()
            .get(&juggler_core::model::AccountId::new(peak.folder.clone()))
            .map(|account| account.label)
            .unwrap_or_default();
        // Clamped to 0–100 first: the cast can't truncate.
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to 0–100 first"
        )]
        let used = peak.used_pct.clamp(0.0, 100.0).round() as u32;
        FeedWindowPeakInfo {
            account: own,
            folder: peak.folder.clone(),
            window: if peak.window == "weekly" {
                "weekly"
            } else {
                "5-hour"
            }
            .to_owned(),
            used,
        }
    });
    let key = key_of(day);
    // Calm (level 0): a day's sum is never news. By AI Juggler.
    let mut out = super::items::item(
        format!("u:{}", day.start_ms),
        key.at_ms,
        KIND,
        0,
        FeedAuthorInfo {
            kind: "juggler".to_owned(),
            ..FeedAuthorInfo::default()
        },
        String::new(),
    );
    out.facts = FeedFactsInfo {
        project: usage.busiest.clone(),
        usage_day: Some(FeedUsageDayInfo {
            day_ms: day.start_ms,
            tokens: i64::try_from(total).unwrap_or(i64::MAX),
            sessions: usage.sessions,
            accounts: usage.accounts,
            busiest: usage.busiest.clone(),
            top,
        }),
        ..FeedFactsInfo::default()
    };
    out
}

impl UsageDays {
    /// [`FeedSource::read`] at `now` in `zone` (a test's clock and zone).
    ///
    /// # Errors
    ///
    /// None today: a day the store can't sum gives no item.
    pub fn read_at(
        storage: &Storage,
        before: Option<FeedKey>,
        floor: Option<FeedKey>,
        ask: &Ask,
        limit: usize,
        now: i64,
        zone: &TimeZone,
    ) -> AppResult<Read> {
        let scoped = ask.scope.project.is_some() || ask.scope.pool.is_some();
        if scoped || ask.category.is_some() || ask.state.is_some() || limit == 0 {
            return Ok(Read::default());
        }
        let folders = ask.scope.folders.as_deref();
        // Today isn't over: the walk starts at yesterday.
        let Some(today) = day_of(now, zone) else {
            return Ok(Read::default());
        };
        let mut items = Vec::new();
        let mut at = today.start_ms - 1;
        let mut cut = false;
        for _ in 0..HORIZON_DAYS {
            let Some(day) = day_of(at, zone) else { break };
            at = day.start_ms - 1;
            let key = key_of(day);
            if before.is_some_and(|before| key >= before) {
                continue;
            }
            // Below the page's floor: this day and every older one can't
            // make the page; the cursor comes back for them.
            if floor.is_some_and(|floor| key < floor) {
                cut = true;
                break;
            }
            if let Some(usage) = usage(storage, day, folders, now) {
                items.push((key, item_of(storage, day, &usage)));
                if items.len() >= limit {
                    break;
                }
            }
        }
        Ok(Read {
            full: items.len() >= limit || cut,
            items,
        })
    }
}

impl FeedSource for UsageDays {
    fn read(
        &self,
        storage: &Storage,
        before: Option<FeedKey>,
        ask: &Ask,
        limit: usize,
    ) -> AppResult<Read> {
        self.read_above(storage, before, None, ask, limit)
    }

    fn last(&self) -> bool {
        true
    }

    fn read_above(
        &self,
        storage: &Storage,
        before: Option<FeedKey>,
        floor: Option<FeedKey>,
        ask: &Ask,
        limit: usize,
    ) -> AppResult<Read> {
        Self::read_at(
            storage,
            before,
            floor,
            ask,
            limit,
            crate::commands::now_millis(),
            // The one zone read (ADR-0039 §10, D-151; 0.5.11: a test's pin).
            &crate::features::schedule::zone::local(),
        )
    }
}

/// Names each day's fullest window by its Account (D-62), with no storage
/// lock held; a folder on no Account keeps its own name.
pub fn name_accounts(state: &Arc<AppState>, items: &mut [FeedItemInfo]) {
    let wanted = items.iter().any(|item| {
        item.facts
            .usage_day
            .as_ref()
            .is_some_and(|day| day.top.is_some())
    });
    if !wanted {
        return;
    }
    let accounts = crate::features::subscriptions::folder_accounts(state);
    for top in items
        .iter_mut()
        .filter_map(|item| item.facts.usage_day.as_mut())
        .filter_map(|day| day.top.as_mut())
    {
        top.account =
            crate::features::subscriptions::folder_name(&accounts, &top.folder, &top.account);
    }
}

/// The kept days, as one of D-58's caches (in memory only).
#[must_use]
pub fn local_cache(state: &Arc<AppState>) -> Arc<dyn LocalCache> {
    // Weak: the cache lives in the state's own registry. Its size and its
    // clear are this state's store's days only.
    let sized = Arc::downgrade(state);
    let cleared = Arc::downgrade(state);
    Arc::new(InMemory::new(
        About {
            id: CACHE_ID,
            name: "Usage by day",
            speeds_up: "The feed's line for each day's usage shows at once.",
            slower: "Each day's usage is summed again from AI Juggler's records when the feed reaches it.",
            trim: Trim::Partly,
            own_switch: None,
            max_entries: None,
            shaped_by: &[],
        },
        state.data_dir.clone(),
        Box::new(move || {
            let token = token_of(&sized)?;
            let kept = KEPT.lock().ok()?.len_of(token);
            if kept == 0 {
                return None;
            }
            // About a hundred bytes a day.
            let bytes = u64::try_from(kept).unwrap_or(u64::MAX).saturating_mul(128);
            Some((bytes, std::time::SystemTime::now()))
        }),
        Box::new(move || {
            let Some(token) = token_of(&cleared) else {
                return 0;
            };
            KEPT.lock().map_or(0, |mut stores| {
                let bytes = u64::try_from(stores.len_of(token))
                    .unwrap_or(u64::MAX)
                    .saturating_mul(128);
                stores.by_token.remove(&token);
                bytes
            })
        }),
    ))
}

#[cfg(test)]
#[path = "usage_days_tests.rs"]
mod tests;
