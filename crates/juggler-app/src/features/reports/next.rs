//! D-175: when Bot's next report comes, and what it waits for, so Home's
//! Bot reports says it instead of "No report yet" with no why (the
//! maintainer saw that for a day). Read from the report's trigger state
//! (ADR-0042 §2), the user's switch, the battery, the user's presence at
//! the Mac and the report's times of day (the `bot_report` rows on the one
//! scheduler). Nothing here makes a report due or starts an engine.

use std::sync::Arc;

use serde::Serialize;

use crate::error::AppResult;
use crate::state::AppState;

/// Where Bot's next report stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ReportsNextInfo {
    /// `on` (one is written when due), `off` (the user turned reports
    /// off), `battery` (the battery is low: they wait), `away` (the user
    /// is away from the Mac: one covers it on return), `quiet` (quiet
    /// hours: they wait for their end).
    pub state: String,
    /// When the next report comes, epoch ms (`waits` says on what).
    #[ts(type = "number | null")]
    pub next_ms: Option<i64>,
    /// `due` (it comes at `next_ms`), `slot` (at the next time of day,
    /// covering what changed), `change` (at the next time of day, once
    /// something changes), `event` (no time of day is set: when something
    /// breaks or a lot gets done).
    pub waits: String,
    /// Sessions changed since the last report.
    pub changed: u32,
}

/// Where the next report stands at `now_ms`.
#[must_use]
pub fn next(state: &AppState, now_ms: i64) -> ReportsNextInfo {
    let (on, slot) = state.storage.lock().map_or((true, None), |storage| {
        (
            crate::features::digest::runtime::enabled(&storage),
            next_slot(&storage, now_ms),
        )
    });
    let changed = u32::try_from(state.digests.changed()).unwrap_or(u32::MAX);
    let clock = crate::features::digest::clock::Clock::now(state, now_ms);
    let (state_word, next_ms, waits) = if !on {
        ("off", None, "event")
    } else if crate::features::digest::runtime::battery_critical(state) {
        ("battery", None, "event")
    } else if state.notifier.away(now_ms) {
        ("away", None, "event")
    } else if let Some(until) = clock.quiet_until {
        (
            "quiet",
            Some(until),
            if changed > 0 { "slot" } else { "change" },
        )
    } else if let Some(at) = state.digests.due_at() {
        ("on", Some(at), "due")
    } else {
        let waits = match (slot, changed) {
            (None, _) => "event",
            (Some(_), 0) => "change",
            (Some(_), _) => "slot",
        };
        ("on", slot, waits)
    };
    ReportsNextInfo {
        state: state_word.to_owned(),
        next_ms,
        waits: waits.to_owned(),
        changed,
    }
}

/// The soonest report time of day after `now_ms` (its live `bot_report`
/// rows); none when every one is paused or removed.
fn next_slot(storage: &juggler_core::storage::Storage, now_ms: i64) -> Option<i64> {
    storage
        .schedules()
        .of_handler(super::slots::OWNER, super::slots::HANDLER)
        .ok()?
        .into_iter()
        .filter(|row| !row.paused && row.ended_ms.is_none())
        .filter_map(|row| row.next_due_ms)
        .filter(|at| *at >= now_ms)
        .min()
}

/// When Bot's next report comes (Home's Bot reports, D-175).
///
/// # Errors
///
/// None today (a lock that can't be taken reads as reports on).
#[tauri::command]
pub async fn reports_next(state: tauri::State<'_, Arc<AppState>>) -> AppResult<ReportsNextInfo> {
    crate::ipc::blocking(state.inner(), "report", move |state| {
        Ok(next(state, crate::commands::now_millis()))
    })
    .await
}

#[cfg(test)]
#[path = "next_tests.rs"]
mod tests;
