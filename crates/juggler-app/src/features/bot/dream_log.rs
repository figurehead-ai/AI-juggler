//! The memory screen's upkeep log (0.5.6; Bot memory v2 §9, 0.5.10): each
//! upkeep pass ("dreaming", [`crate::features::ai::world::maintain`]) with
//! when it ran and what it did, newest first, a page at a time.
//!
//! **What is stored, and what is shown from it:** each pass logs one
//! `memory.maintained` event: counts (events written and waiting, events
//! rolled up into their patterns, patterns shaped, reflections promoted,
//! contradicted or retired, tiers moved, put away, merged …) and, for the
//! consolidation, which memory moved how (`moved`, at most fifty, with
//! `moved_more`). Those are shown as the memories they are now, named as
//! the list names them. Bot's own reflections on that pass are the
//! `memory.reflected` event logged right after it (kept, dropped by the
//! check, failed). What a pass put away is linked to its items by their own
//! `archived_at`, which only the upkeep sets; one brought back since is no
//! longer among them.

use std::collections::HashMap;

use juggler_core::storage::Storage;
use juggler_core::storage::memory::screen::ItemRow;
use serde::Serialize;
use serde_json::Value;

use super::memory_screen::{self, BotMemoryItemInfo};
use crate::error::AppResult;
use crate::paging::{Page, PageRequest, SortKey};

/// Passes in a page unless asked.
pub const PAGE: usize = 20;
/// The put-away items listed per pass (the rest are counted).
pub const ITEMS_SHOWN: u32 = 5;
/// The moved memories listed per pass (the rest are counted).
pub const MOVED_SHOWN: usize = 5;

/// A memory a pass moved, as it is now.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotDreamMovedInfo {
    /// What happened to it: `rolled_up`, `promoted`, `contradicted`,
    /// `retired` (the UI's words say each).
    pub verb: String,
    /// The memory now (`None`: forgotten since).
    pub item: Option<BotMemoryItemInfo>,
}

/// One upkeep pass.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotDreamInfo {
    /// Its id (the log's sequence number).
    #[ts(type = "number")]
    pub id: i64,
    /// When it ended.
    #[ts(type = "number")]
    pub at_ms: i64,
    /// Events written from what happened.
    pub events: u32,
    /// Notices still waiting for their record.
    pub waiting: u32,
    /// Old events rolled up into their patterns.
    pub rolled_up: u32,
    /// Patterns whose usual day and time were worked out again.
    pub shaped: u32,
    /// Bot's reflections a later pattern agreed with (no longer on trial).
    pub confirmed: u32,
    /// Reflections a pattern now contradicts, put away.
    pub contradicted: u32,
    /// Reflections whose evidence is gone, retired.
    pub retired: u32,
    /// Bot's new reflections kept after the check.
    pub reflected: u32,
    /// New reflections the check dropped (a name or number not in what
    /// they cite).
    pub reflected_dropped: u32,
    /// Items moved up a tier.
    pub promoted: u32,
    /// Items stepped down (lower priority, or long-term to mid-term).
    pub decayed: u32,
    /// Items put away (kept, out of answers).
    pub archived: u32,
    /// Questions folded into their topic.
    pub folded: u32,
    /// Duplicates merged into one.
    pub merged: u32,
    /// Pairs marked as probably the same.
    pub proposed: u32,
    /// Weak links between unused items dropped.
    pub pruned: u32,
    /// It stopped early for a question (the next pass carries on).
    pub stopped: bool,
    /// The memories it moved, as they are now.
    pub moved: Vec<BotDreamMovedInfo>,
    /// More of those, not listed.
    pub moved_more: u32,
    /// What it put away or folded that is still away, newest first.
    pub put_away: Vec<BotMemoryItemInfo>,
    /// More of those, not listed.
    pub put_away_more: u32,
}

fn number_at(payload: &Value, pointer: &str) -> u32 {
    payload
        .pointer(pointer)
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0)
}

fn number(payload: &Value, name: &str) -> u32 {
    number_at(payload, &format!("/world/{name}"))
}

/// The (key, verb) pairs a pass logged as moved.
fn moved_of(payload: &Value) -> Vec<(String, String)> {
    payload
        .pointer("/world/moved")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|m| {
            Some((
                m.get("key")?.as_str()?.to_owned(),
                m.get("verb")?.as_str()?.to_owned(),
            ))
        })
        .collect()
}

/// Rows as the list shows them, the names and links read in one go.
fn listed(storage: &Storage, rows: &[ItemRow], now_ms: i64) -> HashMap<String, BotMemoryItemInfo> {
    let (names, links) = memory_screen::names_for(storage, rows);
    rows.iter()
        .filter_map(|row| memory_screen::row_of(storage, &names, &links, row, now_ms))
        .map(|item| (item.key.clone(), item))
        .collect()
}

/// One page of passes, newest first; only those that changed something
/// when `changes`.
///
/// # Errors
///
/// A cursor this app didn't make; storage failures.
pub fn page(
    storage: &Storage,
    changes: bool,
    request: &PageRequest,
    now_ms: i64,
) -> AppResult<Page<BotDreamInfo>> {
    let (before, limit) = request.before_seq(PAGE)?;
    let screen = storage.memory_screen();
    let error = crate::features::ai::memory::memory_error;
    let passes = screen
        .passes(before, changes, u32::try_from(limit).unwrap_or(u32::MAX))
        .map_err(error)?;
    let next_cursor = (passes.len() == limit)
        .then(|| passes.last())
        .flatten()
        .map(|p| SortKey::new(vec![p.seq], p.seq.to_string()).cursor());
    let total = screen.pass_count(changes).map_err(error)?;
    let world = storage.world().installed();
    let listing = screen.listed(memory_screen::listing());
    let mut items = Vec::with_capacity(passes.len());
    for pass in passes {
        let p = &pass.payload;
        let away = number(p, "archived") + number(p, "folded");
        let (rows, n) = if away > 0 && world {
            listing
                .put_away(pass.after_ms, pass.at_ms, ITEMS_SHOWN)
                .map_err(error)?
        } else {
            (Vec::new(), 0)
        };
        let shown = u64::try_from(rows.len()).unwrap_or(0);
        let named = listed(storage, &rows, now_ms);
        let put_away = rows
            .iter()
            .filter_map(|r| named.get(&r.key).cloned())
            .collect();
        let pairs = moved_of(p);
        let (moved, moved_more) = if world && !pairs.is_empty() {
            let shown_pairs: Vec<&(String, String)> = pairs.iter().take(MOVED_SHOWN).collect();
            let keys: Vec<&str> = shown_pairs.iter().map(|(k, _)| k.as_str()).collect();
            let mut rows = Vec::new();
            for key in keys {
                if let Some(row) = listing.item(key).map_err(error)? {
                    rows.push(row);
                }
            }
            let named = listed(storage, &rows, now_ms);
            let moved = shown_pairs
                .into_iter()
                .map(|(key, verb)| BotDreamMovedInfo {
                    verb: verb.clone(),
                    item: named.get(key).cloned(),
                })
                .collect();
            let more = pairs.len().saturating_sub(MOVED_SHOWN)
                + usize::try_from(number(p, "moved_more")).unwrap_or(0);
            (moved, u32::try_from(more).unwrap_or(u32::MAX))
        } else {
            (Vec::new(), number(p, "moved_more"))
        };
        let reflected = pass.reflected.as_ref();
        let kept = reflected
            .and_then(|r| r.get("kept"))
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        items.push(BotDreamInfo {
            id: pass.seq,
            at_ms: pass.at_ms,
            events: number(p, "events"),
            waiting: number(p, "waiting"),
            rolled_up: number(p, "rolled_up"),
            shaped: number(p, "shaped"),
            confirmed: number_at(p, "/world/reflections/promoted"),
            contradicted: number_at(p, "/world/reflections/contradicted"),
            retired: number_at(p, "/world/reflections/retired"),
            reflected: u32::try_from(kept).unwrap_or(u32::MAX),
            reflected_dropped: reflected.map_or(0, |r| number_at(r, "/dropped")),
            promoted: number(p, "promoted"),
            decayed: number(p, "decayed"),
            archived: number(p, "archived"),
            folded: number(p, "folded"),
            merged: number(p, "merged"),
            proposed: number(p, "proposed"),
            pruned: number(p, "pruned"),
            stopped: p
                .pointer("/world/stopped")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            moved,
            moved_more,
            put_away_more: u32::try_from(n.saturating_sub(shown)).unwrap_or(u32::MAX),
            put_away,
        });
    }
    Ok(Page {
        items,
        next_cursor,
        total: Some(total),
    })
}
