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
    /// 0.5.7: the last time of day's check and what it found, so a slot
    /// that posts nothing isn't read as broken; none before the first.
    pub checked: Option<ReportsCheckInfo>,
}

/// The last time of day's check (its run on the one scheduler) and what
/// it found. Code states it; no model writes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ReportsCheckInfo {
    /// When it ran, epoch ms.
    #[ts(type = "number")]
    pub at_ms: i64,
    /// `nothing_new` (nothing to tell since the last report), `posted` (a
    /// report went out), `writing` (one is being written), `not_posted`
    /// (one was written and held back: `why`), `failed` (the check itself
    /// didn't finish: `why`).
    pub found: String,
    /// Why, in the user's words, for `not_posted` and `failed`.
    pub why: Option<String>,
    /// The last report posted before it, epoch ms (`nothing_new`'s "since
    /// the 11:30 report").
    #[ts(type = "number | null")]
    pub since_ms: Option<i64>,
}

/// Where the next report stands at `now_ms`.
#[must_use]
pub fn next(state: &AppState, now_ms: i64) -> ReportsNextInfo {
    let (on, slot, checked) = state.storage.lock().map_or((true, None, None), |storage| {
        (
            crate::features::digest::runtime::enabled(&storage),
            next_slot(&storage, now_ms),
            last_check(&storage, now_ms),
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
        checked,
    }
}

/// A report a check wrote starts this soon after the check ran.
const WROTE_WITHIN_MS: i64 = 60_000;

/// The last time of day's check (the newest run of the `bot_report`
/// rows) and what it found: the report it wrote, or nothing new, or that
/// it didn't finish.
fn last_check(storage: &juggler_core::storage::Storage, now_ms: i64) -> Option<ReportsCheckInfo> {
    let (at_ms, outcome) = storage
        .schedules()
        .of_handler(super::slots::OWNER, super::slots::HANDLER)
        .ok()?
        .into_iter()
        .filter_map(|row| Some((row.last_run_ms?, row.last_outcome.unwrap_or_default())))
        .max_by_key(|(at, _)| *at)?;
    let reports = storage.bot_reports();
    let shown = reports.page(None, now_ms, 8).unwrap_or_default();
    // 0.5.10 (the maintainer: "Checked at yesterday 6:00 PM: nothing new
    // since the yesterday 5:04 PM report" above a 7:00 AM report): a report
    // posted after the last time of day's check (one an event or the
    // user's return wrote) is the latest word; the line reads it, never
    // the older check.
    if let Some(newer) = shown
        .iter()
        .filter(|r| r.state == "posted")
        .filter_map(|r| r.posted_ms)
        .filter(|at| *at > at_ms + WROTE_WITHIN_MS)
        .max()
    {
        return Some(ReportsCheckInfo {
            at_ms: newer,
            found: "posted".to_owned(),
            why: None,
            since_ms: None,
        });
    }
    let since_ms = shown
        .iter()
        .filter(|r| r.state == "posted")
        .filter_map(|r| r.posted_ms)
        .filter(|at| *at < at_ms - WROTE_WITHIN_MS)
        .max();
    let found = |found: &str, why: Option<String>| ReportsCheckInfo {
        at_ms,
        found: found.to_owned(),
        why,
        since_ms,
    };
    if outcome != "ok" {
        let why = if outcome == "timeout" {
            "it took too long and was stopped"
        } else {
            "it stopped with an error"
        };
        return Some(found("failed", Some(why.to_owned())));
    }
    let wrote = |r: &&juggler_core::storage::memory::reports::ReportRow| {
        (at_ms - WROTE_WITHIN_MS..=at_ms + WROTE_WITHIN_MS).contains(&r.created_ms)
    };
    if reports
        .writing()
        .unwrap_or_default()
        .iter()
        .any(|r| wrote(&r))
    {
        return Some(found("writing", None));
    }
    Some(match shown.iter().find(wrote) {
        Some(r) if r.state == "posted" => found("posted", None),
        Some(r) => found(
            "not_posted",
            Some(crate::features::bot::about_reports::why_not(r.refusal.as_deref()).to_owned()),
        ),
        None => found("nothing_new", None),
    })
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
