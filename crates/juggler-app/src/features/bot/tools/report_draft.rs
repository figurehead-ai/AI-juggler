//! ADR-0042 §6.2: **`draft_report_prefs`**, the Draft tool for how Bot
//! reports. It writes nothing: it returns the report-preferences card
//! (`ConfirmDraft::ReportPrefs`), and only the user's Save runs
//! `reports_prefs_save`. Code checks every field before the card is
//! shown (`reports::prefs::check`):
//!
//! - the slot is in the closed set;
//! - a subject is a handle issued in this run (a project, App, Account or
//!   pool), never a name the model wrote;
//! - a time or a number is one the user wrote in this topic (the hour as
//!   they said it, "9" or "17"), never the model's alone;
//! - a value is in its slot's range.
//!
//! A draft that fails any of these is refused, said to the model as such.

use serde::Deserialize;

use super::handle_shape;
use crate::features::ai::tools::{
    ConfirmDraft, RefKind, StepLine, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, given,
    shape,
};
use crate::features::reports::prefs::{EMPHASIS, ReportPrefChange, ReportSubject, SLOTS, check};

/// `draft_report_prefs`' arguments: one change.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ReportDraftArgs {
    /// One of the slots.
    pub slot: String,
    /// A project's, App's, Account's or pool's handle (blank: none).
    pub subject: String,
    /// The value, in the slot's form.
    pub value: String,
}

/// `draft_report_prefs`.
pub struct DraftReportPrefs;

const DRAFT_REPORT_PREFS: ToolSpec = ToolSpec::draft(
    "draft_report_prefs",
    "Offer the user a change to how Bot's reports work (they confirm it on a card).",
    || {
        shape::object(
            "DraftReportPrefs",
            &[
                (
                    "slot",
                    "What to change.",
                    shape::one_of("ReportSlot", &SLOTS),
                ),
                (
                    "subject",
                    "For scope_only or scope_skip: the project's, App's, Account's or pool's handle; else blank.",
                    handle_shape(),
                ),
                (
                    "value",
                    "length: short, normal or detailed; daily_cap: a number; emphasis: more or less, then one of needs, failures, finished, tests, changes, tasks, pools, usage; triggers: important, scheduled or progress; active_hours: 09:00-19:00; times: 09:00,17:00 (and weekdays); else blank.",
                    shape::text(),
                ),
            ],
        )
    },
);

/// The numbers the user wrote in this topic.
fn said_numbers(cx: &ToolCx<'_>) -> Vec<u32> {
    cx.user_words
        .iter()
        .flat_map(|words| {
            words
                .split(|c: char| !c.is_ascii_digit())
                .filter(|n| !n.is_empty())
                .filter_map(|n| n.parse::<u32>().ok())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// An `HH:MM` whose hour the user wrote ("9" or "09" for 09:00; "5" or
/// "17" for 17:00).
fn said_time(text: &str, said: &[u32]) -> Result<String, ToolError> {
    let bad = || ToolError::Refused("a time must be HH:MM");
    let (h, m) = text.trim().split_once(':').ok_or_else(bad)?;
    let (h, m) = (
        h.parse::<u32>().map_err(|_| bad())?,
        m.parse::<u32>().map_err(|_| bad())?,
    );
    if h > 23 || m > 59 {
        return Err(bad());
    }
    let twelve = if h % 12 == 0 { 12 } else { h % 12 };
    if !(said.contains(&h) || said.contains(&twelve)) {
        return Err(ToolError::Refused("the time isn't one the user wrote"));
    }
    Ok(format!("{h:02}:{m:02}"))
}

/// A value the small schema form can't hold back (it has no unions):
/// refused with why, the model may correct it.
const fn bad(why: &'static str) -> ToolError {
    ToolError::Refused(why)
}

/// The change the arguments ask for, every field traced to the user's
/// words or an issued handle.
///
/// # Errors
///
/// A field that doesn't fit, or traces only to the model's words.
pub fn change_of(args: &ReportDraftArgs, cx: &ToolCx<'_>) -> Result<ReportPrefChange, ToolError> {
    let slot = SLOTS
        .iter()
        .find(|s| **s == args.slot.trim())
        .copied()
        .ok_or(ToolError::Refused("not a report setting"))?;
    let said = said_numbers(cx);
    let value = args.value.trim().to_lowercase();
    let mut subject = None;
    let value = match slot {
        "scope_only" | "scope_skip" => {
            let handle = given(&args.subject).ok_or(ToolError::Refused(
                "needs a project's, App's, Account's or pool's handle",
            ))?;
            let issued = cx.resolve(handle)?;
            let kind = match issued.kind {
                RefKind::Project => "project",
                RefKind::App => "app",
                RefKind::Account => "account",
                RefKind::Pool => "pool",
                _ => {
                    return Err(ToolError::Refused(
                        "must be a project, App, Account or pool",
                    ));
                }
            };
            subject = Some(ReportSubject {
                kind: kind.to_owned(),
                id: issued.id.clone(),
                name: issued.name.clone(),
            });
            serde_json::Value::Null
        }
        "length" => serde_json::Value::String(value),
        "daily_cap" => {
            let n: u32 = value.parse().map_err(|_| bad("a number"))?;
            if !said.contains(&n) {
                return Err(ToolError::Refused("the number isn't one the user wrote"));
            }
            serde_json::json!(n)
        }
        "emphasis" => {
            let (way, what) = value
                .split_once(' ')
                .ok_or_else(|| bad("more or less, then a subject"))?;
            let what = what.trim();
            if !EMPHASIS.contains(&what) || !matches!(way, "more" | "less") {
                return Err(bad("more or less, then one of the subjects"));
            }
            serde_json::json!({ way: [what] })
        }
        "triggers" => {
            if !matches!(value.as_str(), "important" | "scheduled" | "progress") {
                return Err(bad("important, scheduled or progress"));
            }
            serde_json::json!({
                "important": value == "important",
                "scheduled": value == "scheduled",
                "progress": value == "progress",
            })
        }
        "active_hours" => {
            let (from, until) = value.split_once('-').ok_or_else(|| bad("09:00-19:00"))?;
            serde_json::json!({ "from": said_time(from, &said)?, "until": said_time(until, &said)? })
        }
        _ => {
            let weekdays = value.contains("weekday");
            let at = value
                .replace("weekdays", "")
                .replace("weekday", "")
                .split(',')
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(|t| said_time(t, &said))
                .collect::<Result<Vec<_>, _>>()?;
            serde_json::json!({ "at": at, "days": if weekdays { "weekdays" } else { "daily" } })
        }
    };
    let change = ReportPrefChange {
        slot: slot.to_owned(),
        subject,
        value,
    };
    check(&change).map_err(|_| ToolError::Refused("out of the setting's range"))?;
    Ok(change)
}

impl TypedTool for DraftReportPrefs {
    type Args = ReportDraftArgs;

    fn spec(&self) -> &ToolSpec {
        &DRAFT_REPORT_PREFS
    }

    fn run(&self, args: ReportDraftArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let change = change_of(&args, cx)?;
        let label = check(&change)
            .map(|c| c.label.as_str().to_owned())
            .unwrap_or_default();
        Ok(ToolOutput {
            draft: Some(ConfirmDraft::ReportPrefs {
                changes: vec![change],
            }),
            facts: vec![format!(
                "- Here's the change, \u{201c}{label}\u{201d}, so you can check it. Nothing changes until you save it."
            )],
            line: StepLine {
                key: "drafted_report_prefs",
                args: vec![label],
            },
            ..ToolOutput::default()
        })
    }
}

#[cfg(test)]
#[path = "report_draft_tests.rs"]
mod tests;
