//! 0.5.9 (D-197, usage freshness): a Grok Build account's plan usage from
//! Grok's own `grok usage --json` (its documented subcommand: "Omit
//! [the session id] for your plan's usage limit"), run on the account's
//! home (`GROK_HOME`). NOT LIVE-VERIFIED: no Grok sign-in is in the lab
//! inventory, and the JSON's shape isn't documented. What is read is the
//! one usage field the binary names (`creditUsagePercent`), kept as an
//! Estimated weekly reading; anything else is "not read", never a number.
//!
//! The plan's usage comes from Grok's background service. It is asked only
//! while that service already runs for the home (its `leader.sock`), so a
//! run never starts one that would outlive it.

use std::path::Path;
use std::time::{Duration, Instant};

use juggler_adapter::plan_usage::PlanReading;
use juggler_core::model::Confidence;
use juggler_core::quota::{QuotaSample, WindowKind};
use serde_json::Value;

/// How long one ask may take.
const DEADLINE: Duration = Duration::from_secs(20);
/// The most of its output read.
const MAX_OUTPUT: u64 = 64 * 1024;
/// Grok's background service's socket in its home.
const LEADER_SOCKET: &str = "leader.sock";

/// Whether Grok's background service runs for `home` now: its socket is
/// there and is the user's own (never a link).
#[must_use]
pub fn service_running(home: &Path) -> bool {
    juggler_platform::user::current().is_ok_and(|me| {
        juggler_platform::local_ipc::endpoint_is_ours(&home.join(LEADER_SOCKET), me)
    })
}

/// The plan's usage in `grok usage --json`'s output, read at `now_ms`:
/// `creditUsagePercent` (0–100), found at the top or one level in, as an
/// Estimated weekly reading (Grok's limit is weekly: "You hit your weekly
/// limit").
///
/// # Errors
///
/// No such field: the shape isn't one AI Juggler reads yet.
pub fn reading_of(document: &Value, now_ms: i64) -> Result<PlanReading, String> {
    let percent = |value: &Value| {
        value
            .get("creditUsagePercent")
            .and_then(Value::as_f64)
            .filter(|used| used.is_finite() && *used >= 0.0)
    };
    let used = percent(document)
        .or_else(|| document.as_object()?.values().find_map(percent))
        .ok_or_else(|| "Grok's usage isn't in a shape AI Juggler reads yet".to_owned())?;
    Ok(PlanReading {
        windows: vec![(
            WindowKind::Weekly { anchor_ms: None },
            QuotaSample {
                ts: now_ms,
                used_pct: used.clamp(0.0, 100.0),
                resets_at: None,
                confidence: Confidence::Estimated,
                held_until: None,
            },
        )],
        ..PlanReading::default()
    })
}

/// Asks Grok at `bin` for the plan usage of the account in `home`.
///
/// # Errors
///
/// Its background service isn't running for the home; it couldn't run,
/// failed, ran too long, or printed something not read here.
pub fn usage(bin: &Path, home: &Path) -> Result<PlanReading, String> {
    if !service_running(home) {
        return Err(
            "Grok's background service isn't running for this account, so its usage is read once it is"
                .into(),
        );
    }
    let mut command = juggler_adapter::process::helper(bin);
    command
        .args(["usage", "--json"])
        .env(crate::grok_build::ENV_HOME, home)
        .current_dir(home);
    let out =
        crate::common::child::output_within(&mut command, Instant::now() + DEADLINE, MAX_OUTPUT)
            .map_err(|_| "`grok usage` couldn't be started".to_owned())?;
    match out.status {
        Some(status) if status.success() => {}
        Some(_) => return Err("`grok usage` has no plan usage for this account".into()),
        None => return Err("`grok usage` didn't answer in time".into()),
    }
    let document: Value = serde_json::from_str(out.stdout.trim())
        .map_err(|_| "`grok usage --json` printed something AI Juggler doesn't read".to_owned())?;
    reading_of(&document, juggler_core::model::Timestamp::now().millis())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_one_named_field_is_read_as_an_estimate_and_nothing_else_is() {
        let top = reading_of(&json!({ "creditUsagePercent": 37.5 }), 9).unwrap();
        let (kind, sample) = &top.windows[0];
        assert_eq!(*kind, WindowKind::Weekly { anchor_ms: None });
        assert!((sample.used_pct - 37.5).abs() < f64::EPSILON);
        assert_eq!(sample.confidence, Confidence::Estimated);
        assert_eq!(sample.ts, 9);
        let nested = reading_of(&json!({ "billing": { "creditUsagePercent": 3 } }), 1).unwrap();
        assert!((nested.windows[0].1.used_pct - 3.0).abs() < f64::EPSILON);
        for unread in [
            json!({}),
            json!({ "usedPercent": 40 }),
            json!({ "creditUsagePercent": "40" }),
        ] {
            assert!(reading_of(&unread, 1).is_err(), "{unread}");
        }
    }

    #[test]
    fn no_background_service_no_run() {
        let home = tempfile::tempdir().unwrap();
        assert!(!service_running(home.path()));
        let said = usage(Path::new("/nonexistent/grok"), home.path()).unwrap_err();
        assert!(said.contains("background service"), "{said}");
    }
}
