//! 0.5.9 (D-197, usage freshness): an account's plan usage from Codex's own
//! app-server, asked the way Codex itself asks: `initialize` (the home it
//! answers for checked to be the account's), `account/rateLimits/read`,
//! then the server is stopped. It is Codex's own call to its service with
//! its own sign-in: no model turn, no thread, nothing of the sign-in read
//! here. Only the windows it names are kept, never the answer.
//!
//! Codex renews an old sign-in itself when asked; a renewal at the same
//! moment as another Codex on the same home could reuse a single-use
//! renewal token, so the app never asks while a Codex process holds the
//! home ([`juggler_adapter::ToolQuota::plan_usage_waits_for_free_folder`]).

use std::path::Path;

use juggler_adapter::plan_usage::PlanReading;
use juggler_core::model::Confidence;
use juggler_core::quota::{QuotaSample, WindowKind};
use serde_json::Value;

/// The windows (and the plan's name) in an `account/rateLimits/read`
/// answer, read at `now_ms`. Only the 5-hour and the weekly window are
/// kept; a window without its use is left out, never read as 0%.
#[must_use]
pub fn reading_of(answer: &Value, now_ms: i64) -> PlanReading {
    let snapshot = answer.get("rateLimits").unwrap_or(&Value::Null);
    let limits = crate::codex_appserver::codec::limits_of(snapshot);
    let windows = limits
        .windows
        .iter()
        .filter_map(|window| {
            let kind = match window.window_mins? {
                300 => WindowKind::FiveHour,
                10_080 => WindowKind::Weekly { anchor_ms: None },
                _ => return None,
            };
            Some((
                kind,
                QuotaSample {
                    ts: now_ms,
                    used_pct: window.used_pct,
                    resets_at: window.resets_at_ms,
                    confidence: Confidence::Measured,
                    held_until: None,
                },
            ))
        })
        .collect();
    PlanReading {
        windows,
        plan: limits.plan,
        ..PlanReading::default()
    }
}

/// Asks Codex at `bin` for the usage of the account in `home`.
///
/// # Errors
///
/// Codex couldn't be asked or didn't answer, in plain words (never a
/// secret); an answer that names no window.
pub fn usage(bin: &Path, home: &Path) -> Result<PlanReading, String> {
    let mut server = crate::codex_goals::Server::start(bin, home).map_err(|e| e.to_string())?;
    let answer = server
        .call("account/rateLimits/read", &Value::Null)
        .map_err(|e| e.to_string())?;
    drop(server);
    let reading = reading_of(&answer, juggler_core::model::Timestamp::now().millis());
    if reading.windows.is_empty() {
        return Err("Codex answered without usage windows for this account".to_owned());
    }
    Ok(reading)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shape Codex's app-server answers with (its `RateLimitSnapshot`):
    /// the 5-hour and weekly windows, reset times in epoch seconds.
    #[test]
    fn the_windows_codex_names_are_read_as_measured() {
        let answer = serde_json::json!({ "rateLimits": {
            "primary": { "usedPercent": 41.0, "windowDurationMins": 300, "resetsAt": 1_800_000_000 },
            "secondary": { "usedPercent": 12.5, "windowDurationMins": 10080, "resetsAt": 1_800_400_000 },
            "planType": "plus"
        }});
        let reading = reading_of(&answer, 7);
        assert_eq!(reading.plan.as_deref(), Some("plus"));
        assert_eq!(reading.windows.len(), 2);
        let (kind, sample) = &reading.windows[0];
        assert_eq!(*kind, WindowKind::FiveHour);
        assert!((sample.used_pct - 41.0).abs() < f64::EPSILON);
        assert_eq!(sample.resets_at, Some(1_800_000_000_000));
        assert_eq!(sample.ts, 7);
        assert_eq!(sample.confidence, Confidence::Measured);
        assert_eq!(reading.windows[1].0, WindowKind::Weekly { anchor_ms: None });
    }

    /// A spend-cap account's windows are null; an odd length isn't one of
    /// the two kept; neither is read as 0%.
    #[test]
    fn null_or_odd_windows_are_left_out() {
        let answer = serde_json::json!({ "rateLimits": {
            "primary": null,
            "secondary": { "usedPercent": 3.0, "windowDurationMins": 60 }
        }});
        assert!(reading_of(&answer, 1).windows.is_empty());
        assert!(reading_of(&serde_json::json!({}), 1).windows.is_empty());
    }
}
