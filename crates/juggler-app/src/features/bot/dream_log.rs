//! The memory screen's upkeep log (0.5.6): each upkeep pass ("dreaming",
//! [`crate::features::ai::world::maintain`]) with when it ran and what it
//! did, newest first, a page at a time.
//!
//! **What is stored, and what is shown from it:** each pass logs one
//! `memory.maintained` event, counts only (promoted, stepped down, put
//! away, folded, merged, linked as the same, weak links dropped). Which
//! items a pass promoted, stepped down or merged isn't recorded, so those
//! are numbers only. What a pass put away (or folded into its topic) is
//! linked to its items by their own `archived_at`, which only the upkeep
//! sets: an item put away after the pass before and up to this one was put
//! away by this one. One brought back since (Bot used it again) is no
//! longer among them, and the screen says so.

use juggler_core::storage::Storage;
use serde::Serialize;

use super::memory_screen::{BotMemoryItemInfo, item_of};
use crate::error::AppResult;
use crate::paging::{Page, PageRequest, SortKey};

/// Passes in a page unless asked.
pub const PAGE: usize = 20;
/// The put-away items listed per pass (the rest are counted).
pub const ITEMS_SHOWN: u32 = 5;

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
    /// What it put away or folded that is still away, newest first.
    pub put_away: Vec<BotMemoryItemInfo>,
    /// More of those, not listed.
    pub put_away_more: u32,
}

fn number(payload: &serde_json::Value, name: &str) -> u32 {
    payload
        .pointer(&format!("/world/{name}"))
        .and_then(serde_json::Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0)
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
    let mut items = Vec::with_capacity(passes.len());
    for pass in passes {
        let p = &pass.payload;
        let away = number(p, "archived") + number(p, "folded");
        let (rows, n) = if away > 0 && world {
            screen
                .put_away(pass.after_ms, pass.at_ms, ITEMS_SHOWN)
                .map_err(error)?
        } else {
            (Vec::new(), 0)
        };
        let shown = u64::try_from(rows.len()).unwrap_or(0);
        let put_away: Vec<BotMemoryItemInfo> = rows
            .iter()
            .filter_map(|row| item_of(storage, row))
            .collect();
        items.push(BotDreamInfo {
            id: pass.seq,
            at_ms: pass.at_ms,
            promoted: number(p, "promoted"),
            decayed: number(p, "decayed"),
            archived: number(p, "archived"),
            folded: number(p, "folded"),
            merged: number(p, "merged"),
            proposed: number(p, "proposed"),
            pruned: number(p, "pruned"),
            stopped: p
                .pointer("/world/stopped")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false),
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
