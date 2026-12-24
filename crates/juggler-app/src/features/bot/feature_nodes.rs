//! 0.5.10 (AJ-E3872 req. 2): AI Juggler's own screens and settings as
//! feature nodes beside Bot's ([`super::features`]): the Floor, automatic
//! cleanup, alerts and the notification centre, backups, AI models and
//! notification settings.
//!
//! Each node stands on the answer-ready section that already named its
//! screen ([`super::ready`]), so the question is ranked against one
//! description per feature, by meaning and words like every section
//! (retrieval, never routing). Its facts are one small reader: what the
//! owning module's settings say now, then that screen's live figures
//! (`status_read`'s area, [`super::status::lines`]); the node adds where
//! it is changed. Everything here only reads.

use std::sync::Arc;

use super::features::{Feature, clock};
use crate::state::AppState;

/// The Floor: its settings, then what it shows now.
pub const FLOOR: Feature = Feature {
    section: super::ready::FLOOR,
    name: "The Floor",
    changed_in: "Settings \u{203a} The Floor",
    // docs/guide/the-floor.md, "Opening it".
    opened_by: Some(
        "the Floor button in the header, Window \u{203a} The Floor in the menu bar, the menu bar icon's menu, or \u{2318}\u{21e7}M (press it again to go back)",
    ),
    facts: floor_facts,
    acts: &[],
    holds: &[],
};

/// Automatic cleanup: each app's rules, then what is left behind.
pub const CLEANUP: Feature = Feature {
    section: super::ready::CLEANUP,
    name: "Automatic cleanup",
    changed_in: "on the Processes page, under Automatic cleanup, for each app",
    opened_by: None,
    facts: cleanup_facts,
    acts: &[],
    holds: &[],
};

/// Alerts and the notification centre.
pub const ALERTS: Feature = Feature {
    section: super::ready::NOTIFICATION_CENTRE,
    name: "Alerts and the notification centre",
    changed_in: "in the notification centre (the bell), where an item is snoozed or muted",
    opened_by: None,
    facts: alert_facts,
    acts: &[],
    holds: &[],
};

/// Backups: Cloud backup's schedule, then the backups kept from moves.
pub const BACKUPS: Feature = Feature {
    section: super::ready::BACKUPS,
    name: "Backups",
    changed_in: "Settings \u{203a} Advanced",
    opened_by: None,
    facts: backup_facts,
    acts: &[],
    holds: &[],
};

/// AI models: which model does which job.
pub const AI_MODELS: Feature = Feature {
    section: super::ready::AI_SETTINGS,
    name: "AI models",
    changed_in: "Settings \u{203a} AI \u{203a} Models",
    opened_by: None,
    facts: ai_model_facts,
    acts: &[],
    holds: &[],
};

/// Notification settings: quiet hours, the waits, what is told outside AI
/// Juggler.
pub const NOTIFICATION_SETTINGS: Feature = Feature {
    section: super::ready::NOTIFY_SETTINGS,
    name: "Notification settings",
    changed_in: "Settings \u{203a} Notifications",
    opened_by: None,
    facts: notification_setting_facts,
    acts: &[],
    holds: &[],
};

/// `lines` without their list marks, the empty ones left out.
fn bare(lines: Vec<String>) -> Vec<String> {
    lines
        .into_iter()
        .map(|l| l.trim().trim_start_matches("- ").trim().to_owned())
        .filter(|l| !l.is_empty())
        .collect()
}

fn on_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

/// The Floor's settings (`floor::store::Settings`), then what it shows.
fn floor_facts(state: &Arc<AppState>, now_ms: i64) -> Vec<String> {
    use crate::features::floor::store::{MotionChoice, Settings};
    use juggler_floor::driver::Motion;
    let settings = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| Settings::read(&storage).ok());
    let mut out = bare(super::status::lines(state, "floor", now_ms));
    if let Some(s) = settings {
        let motion = match s.motion {
            MotionChoice::System => "it follows the system's Reduce motion setting",
            MotionChoice::Fixed(Motion::Full) => "full",
            MotionChoice::Fixed(Motion::Calm) => "calm (slower, nobody walks about)",
            MotionChoice::Fixed(Motion::Off) => "off",
        };
        out.insert(
            1.min(out.len()),
            format!(
                "Open the Floor when AI Juggler starts: {}; keep it on top: {}; {} Apps a floor; motion: {motion}; unused Apps gather dust: {}",
                on_off(s.at_start),
                on_off(s.on_top),
                s.per_floor,
                on_off(s.decay)
            ),
        );
    }
    out
}

/// Each app's automatic cleanup rules (`cleanup_settings`), then what is
/// left behind and waiting.
fn cleanup_facts(state: &Arc<AppState>, _now_ms: i64) -> Vec<String> {
    let rules: Vec<String> = crate::features::account::every_account(state)
        .iter()
        .filter_map(|app| {
            let s = state.cleanup_settings.get(app.id.as_str()).ok()?;
            let on: Vec<&str> = [
                (s.tier1_opt_in, "Tidy left-behind dev servers"),
                (s.tier2_opt_in, "Tidy after a session crashes"),
            ]
            .iter()
            .filter(|(on, _)| *on)
            .map(|(_, name)| *name)
            .collect();
            (!on.is_empty()).then(|| format!("\u{201c}{}\u{201d}: {}", app.label, on.join(" and ")))
        })
        .collect();
    // Bot v3 (principle 2): each app's rules a fact of its own, never
    // "; "-joined.
    let mut out = if rules.is_empty() {
        vec!["No app has an automatic cleanup rule on (each is off until you turn it on), so nothing is stopped by itself".to_owned()]
    } else {
        rules
            .iter()
            .map(|rule| format!("Automatic cleanup rule on for {rule}"))
            .collect()
    };
    out.extend(bare(super::status::lines(state, "cleanup", 0)));
    out
}

/// The notification centre and the alerts now.
fn alert_facts(state: &Arc<AppState>, now_ms: i64) -> Vec<String> {
    let mut out = bare(super::status::lines(state, "notification_centre", now_ms));
    out.extend(bare(super::status::lines(state, "alerts", now_ms)));
    out.dedup();
    out
}

/// Cloud backup's settings (`cloud_backup`), then the move backups.
fn backup_facts(state: &Arc<AppState>, now_ms: i64) -> Vec<String> {
    let (on, schedule, last) = crate::cloud_backup::settings_now(state);
    let mut out = vec![
        "A backup to a file is made with Back up now, whenever you choose; Restore from a backup checks the file and changes nothing until you confirm".to_owned(),
    ];
    if on {
        let every = match schedule.as_str() {
            "off" => "no schedule (only when you choose Back up now)",
            "daily" => "daily",
            _ => "weekly",
        };
        out.push(format!("Cloud backup is on, its schedule: {every}"));
        out.push(match last {
            Some(last) if last.ok => format!(
                "The last Cloud backup was stored {}",
                super::environment::time_words(last.at_ms, now_ms)
            ),
            Some(last) => format!(
                "The last Cloud backup didn't finish ({})",
                super::environment::time_words(last.at_ms, now_ms)
            ),
            None => "No Cloud backup has run yet".to_owned(),
        });
    } else {
        out.push("Cloud backup is not on: it needs the optional Figurehead account and a plan that includes it".to_owned());
    }
    out.extend(bare(super::status::lines(state, "backups", now_ms)));
    out
}

/// Which model does which job (Settings › AI › Models).
fn ai_model_facts(state: &Arc<AppState>, _now_ms: i64) -> Vec<String> {
    bare(super::tools::app_reads::allowed_settings(state, "ai"))
}

/// The notification settings, and the kinds told outside AI Juggler.
fn notification_setting_facts(state: &Arc<AppState>, _now_ms: i64) -> Vec<String> {
    let mut out = bare(super::tools::app_reads::allowed_settings(
        state,
        "notifications",
    ));
    // Quiet hours by the clock the reports and watches say them in.
    if let Ok(n) = crate::settings_policy::notification_prefs_get_impl(state)
        && n.quiet_start != n.quiet_end
        && let Some(line) = out.iter_mut().find(|l| l.starts_with("Quiet hours"))
    {
        *line = format!(
            "Quiet hours run from {} to {}, and in them nothing interrupts the user and no Bot report is written",
            clock(u8::try_from(n.quiet_start).unwrap_or(0), 0),
            clock(u8::try_from(n.quiet_end).unwrap_or(0), 0)
        );
    }
    let Ok(storage) = state.storage.lock() else {
        return out;
    };
    let kinds = crate::features::notifications::prefs::read(&storage);
    drop(storage);
    let named = [
        (kinds.waiting, "a session waits for your reply"),
        (kinds.stuck, "a session looks stuck"),
        (kinds.limit, "a session hits its usage limit"),
        (kinds.finished, "a session finishes"),
        (kinds.crash, "a session crashes or fails"),
        (kinds.left_behind, "a session leaves something running"),
        (kinds.quota, "an account is almost out of room"),
        (kinds.reset, "an account has room again"),
        (kinds.this_mac, "this computer gets tight"),
        (kinds.watch, "watches you set"),
        (kinds.digest, "the agent digest"),
    ];
    let said = |on: bool| -> String {
        let kinds_said: Vec<&str> = named
            .iter()
            .filter(|(is, _)| *is == on)
            .map(|(_, n)| *n)
            .collect();
        if kinds_said.is_empty() {
            "none".to_owned()
        } else {
            kinds_said.join(", ")
        }
    };
    out.push(format!(
        "Told outside AI Juggler (Tell me outside AI Juggler), on: {}; off: {}",
        said(true),
        said(false)
    ));
    out
}

#[cfg(test)]
mod tests {
    /// Each node says its settings as they are now, with where they are
    /// changed right after the first fact, on a fresh install.
    #[test]
    fn each_node_says_its_settings_and_where_they_change() {
        let (_dir, state) = crate::features::bot::tests::state();
        let now = state.notifier.clock().now;
        let said = |key: &str| super::super::features::facts(&state, key, now).join("\n");
        let floor = said(super::FLOOR.section.key);
        assert!(
            floor.contains("Open the Floor when AI Juggler starts: off")
                && floor.contains("10 Apps a floor")
                && floor.contains("Settings \u{203a} The Floor"),
            "{floor}"
        );
        // Case 152: how it opens comes first, before where it is changed.
        assert!(
            floor.starts_with("The Floor is opened with the Floor button in the header")
                && floor.contains("\u{2318}\u{21e7}M"),
            "{floor}"
        );
        let cleanup = said(super::CLEANUP.section.key);
        assert!(
            cleanup.contains("No app has an automatic cleanup rule on")
                && cleanup.contains("Left behind: 0 processes")
                && cleanup.contains("Processes page"),
            "{cleanup}"
        );
        let alerts = said(super::ALERTS.section.key);
        assert!(
            alerts.contains("Needing you now: 0") && alerts.contains("snoozed or muted"),
            "{alerts}"
        );
        let backups = said(super::BACKUPS.section.key);
        assert!(
            backups.contains("Back up now")
                && backups.contains("Cloud backup is not on")
                && backups.contains("Move backups kept"),
            "{backups}"
        );
        let models = said(super::AI_MODELS.section.key);
        assert!(
            models.contains("Bot's answers")
                && models.contains("Settings \u{203a} AI \u{203a} Models"),
            "{models}"
        );
        let notify = said(super::NOTIFICATION_SETTINGS.section.key);
        assert!(
            notify.contains("Told outside AI Juggler")
                && notify.contains("on: watches you set")
                && notify.contains("Usage warnings at"),
            "{notify}"
        );
        for feature in &super::super::features::FEATURES {
            let facts = super::super::features::facts(&state, feature.section.key, now);
            assert!(!facts.is_empty(), "{} said nothing", feature.name);
            for line in &facts {
                assert!(
                    !line.to_lowercase().contains("error"),
                    "{}: {line}",
                    feature.name
                );
            }
        }
    }
}
