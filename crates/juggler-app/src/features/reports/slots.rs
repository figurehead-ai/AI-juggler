//! The report's times of day (ADR-0042 §2.4): one `Calendar` row a time,
//! by default 9:00 AM, 1:00 PM and 6:00 PM every day, outside quiet hours,
//! one run on launch for what was missed (`RunOnce`). Handler
//! `bot_report`, owned by the report module, made by the app and shown in
//! the Schedules list. A run offers the trigger state a scheduled report:
//! nothing new, or a report less than 45 minutes old, posts nothing.
//!
//! The rows are kept in step with the times wanted: made when the times
//! change (the report preferences, §6.1), left alone otherwise, so a row
//! the user removed isn't made again until the times change.

use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};

use crate::features::schedule::registry::{Outcome, Priority, Registry, RunCtx, ScheduleHandler};
use crate::features::schedule::store::{self, CreatedBy, NewSchedule};
use crate::features::schedule::trigger::{
    CalendarRule, ClockTime, MissedPolicy, Modifiers, Spec, Trigger, Window,
};
use crate::state::AppState;

/// The handler's id.
pub const HANDLER: &str = "bot_report";
/// Its owner.
pub const OWNER: &str = "reports";
/// The row's title.
pub const TITLE: &str = "Bot report";
/// The times the rows were last made for (`09:00,13:00,18:00`).
pub(crate) const MADE_KEY: &str = "reports.slots_made";
/// The default times of day (§2.1).
pub const DEFAULT_TIMES: [ClockTime; 3] = [
    ClockTime::new(9, 0),
    ClockTime::new(13, 0),
    ClockTime::new(18, 0),
];

/// A report time of day.
pub struct Slot;

impl ScheduleHandler for Slot {
    fn id(&self) -> &'static str {
        HANDLER
    }
    fn owner(&self) -> &'static str {
        OWNER
    }
    fn timeout(&self) -> Duration {
        Duration::from_mins(5)
    }
    fn priority(&self) -> Priority {
        Priority::App
    }
    fn validate(&self, payload: &Value) -> Result<(), &'static str> {
        let fits = payload.as_object().is_some_and(|map| {
            map.len() == 1 && map.get("trigger").and_then(Value::as_str) == Some("scheduled")
        });
        if fits { Ok(()) } else { Err("payload") }
    }
    fn run(&self, _payload: &Value, ctx: &RunCtx<'_>) -> Outcome {
        crate::features::digest::runtime::slot_at(ctx.state, ctx.now_ms);
        Outcome::Done
    }
}

/// The times the report preferences ask for (§6.1), else the defaults.
pub fn ensure_from_prefs(state: &Arc<AppState>, registry: &Registry) -> usize {
    let prefs = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| super::prefs::read(&storage).ok())
        .unwrap_or_default();
    if prefs.times.is_empty() {
        ensure(state, registry, &DEFAULT_TIMES, false)
    } else {
        ensure(state, registry, &prefs.times, prefs.weekdays)
    }
}

/// Registers the handler.
pub fn register(registry: &mut Registry) {
    let _ = registry.register(Arc::new(Slot));
}

/// One row for a time of day.
#[must_use]
pub fn wanted(at: ClockTime, weekdays: bool) -> NewSchedule {
    NewSchedule {
        owner: OWNER,
        handler: HANDLER,
        payload: json!({ "trigger": "scheduled" }),
        spec: Spec {
            trigger: Trigger::Calendar {
                rule: if weekdays {
                    CalendarRule::Weekdays { at }
                } else {
                    CalendarRule::Daily { at }
                },
            },
            modifiers: Modifiers {
                window: Some(Window::OutsideQuietHours),
                ..Modifiers::always()
            },
            missed: MissedPolicy::RunOnce,
        },
        user_visible: true,
        created_by: CreatedBy::App,
        title: TITLE.to_owned(),
    }
}

fn key_of(times: &[ClockTime]) -> String {
    times
        .iter()
        .map(|t| format!("{:02}:{:02}", t.hour, t.minute))
        .collect::<Vec<_>>()
        .join(",")
}

/// Keeps the rows in step with `times`: when they differ from the times
/// the rows were last made for, the app's rows end and one is made a
/// time. How many were made.
pub fn ensure(
    state: &Arc<AppState>,
    registry: &Registry,
    times: &[ClockTime],
    weekdays: bool,
) -> usize {
    let Ok(storage) = state.storage.lock() else {
        return 0;
    };
    let key = format!(
        "{}{}",
        key_of(times),
        if weekdays { ":weekdays" } else { "" }
    );
    let made = storage.app_settings().get(MADE_KEY).ok().flatten();
    if made.as_deref() == Some(key.as_str()) {
        return 0;
    }
    let now = crate::commands::now_millis();
    if let Ok(rows) = storage.schedules().of_handler(OWNER, HANDLER) {
        for row in rows
            .iter()
            .filter(|row| row.created_by == CreatedBy::App.code())
        {
            let _ = storage.schedules().remove(&row.id);
        }
    }
    let ctx = crate::features::schedule::service::context(&storage);
    let mut n = 0;
    for at in times {
        match store::create(&storage, registry, wanted(*at, weekdays), &ctx, now) {
            Ok(_) => n += 1,
            Err(error) => tracing::debug!(%error, "reports: a time of day wasn't kept"),
        }
    }
    let _ = storage.app_settings().set(MADE_KEY, &key);
    n
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::indexing_slicing, reason = "a test")]

    use super::*;

    fn registry() -> Registry {
        let mut registry = Registry::default();
        register(&mut registry);
        registry
    }

    /// §2.4: three times of day, each a visible "Bot report" row outside
    /// quiet hours, made once; new times replace them.
    #[test]
    fn the_report_times_are_visible_rows_made_once_and_replaced_when_they_change() {
        let dir = tempfile::tempdir().unwrap();
        let state = crate::test_support::seven_sessions(dir.path());
        let registry = registry();
        assert_eq!(ensure(&state, &registry, &DEFAULT_TIMES, false), 3);
        assert_eq!(ensure(&state, &registry, &DEFAULT_TIMES, false), 0, "kept");
        {
            let storage = state.storage.lock().unwrap();
            let rows = storage.schedules().of_handler(OWNER, HANDLER).unwrap();
            assert_eq!(rows.len(), 3);
            for row in &rows {
                assert!(row.user_visible);
                assert_eq!(row.title, TITLE);
                assert_eq!(row.created_by, "app");
                assert!(row.next_due_ms.is_some());
                assert!(
                    row.modifiers.contains("outside_quiet_hours"),
                    "{}",
                    row.modifiers
                );
            }
        }
        assert_eq!(
            ensure(
                &state,
                &registry,
                &[ClockTime::new(8, 0), ClockTime::new(17, 0)],
                true
            ),
            2
        );
        let storage = state.storage.lock().unwrap();
        assert_eq!(
            storage
                .schedules()
                .of_handler(OWNER, HANDLER)
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn the_handler_takes_only_its_own_payload() {
        assert!(Slot.validate(&json!({ "trigger": "scheduled" })).is_ok());
        assert!(Slot.validate(&json!({ "trigger": "important" })).is_err());
        assert!(Slot.validate(&json!({})).is_err());
    }
}
