//! 0.5.6 `about_bot` (`docs/design/bot-north-star.md` §3, the maintainer's
//! findings: "What's in your memory?", "how are reports built and when"):
//! what Bot itself is, read from the app, never from the model's guess.
//! Code writes every line from the store and the settings Bot runs on:
//!
//! - `memory`: the tiers (this conversation, what the user said, what Bot
//!   noticed, the world model), their counts and the newest stated items;
//! - `reports`: the times of day, the triggers, quiet hours, the user's
//!   report preferences and how a report is built;
//! - `model`: the engine each Bot job runs on now.
//!
//! What Bot noticed is quoted only to an on-device engine (§7.5, as
//! `report_prefs` does). The lines are read by the app's `Reads`
//! ([`crate::features::bot::about`]); this tool holds no state.

use serde::Deserialize;

use crate::features::ai::tools::{
    Cost, StepLine, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, shape,
};

/// What `about_bot` may be asked about.
pub const TOPICS: [&str; 5] = ["memory", "reports", "privacy", "model", "all"];

/// `about_bot`'s arguments.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AboutArgs {
    /// One of [`TOPICS`].
    pub topic: String,
    /// 0.5.11 (no keyword routing): a clock time the user asks about
    /// ("why did I get a report at 7:40"), read against the reports'
    /// schedule and the reports written; blank for none.
    #[serde(default)]
    pub at: String,
}

/// The most told memories a memory read returns as rows.
const TOLD_ROWS: usize = 5;

const ABOUT: ToolSpec = ToolSpec::read(
    "about_bot",
    "About you, Bot: memory, reports (when, how built, last, next), privacy or your model.",
    || {
        shape::object(
            "AboutBot",
            &[
                (
                    "topic",
                    "memory, reports, privacy, model, or all.",
                    shape::one_of("Topic", &TOPICS),
                ),
                (
                    "at",
                    "A report time asked about (7:40 PM), else blank.",
                    shape::text(),
                ),
            ],
        )
    },
    Cost::Cheap,
    360,
);

/// `about_bot`.
pub struct AboutBot;

impl TypedTool for AboutBot {
    type Args = AboutArgs;

    fn spec(&self) -> &ToolSpec {
        &ABOUT
    }

    fn run(&self, args: AboutArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        if !TOPICS.contains(&args.topic.as_str()) {
            return Err(ToolError::BadArgs {
                field: "topic".to_owned(),
                why: "memory, reports, privacy, model or all",
            });
        }
        let mut facts = Vec::new();
        // The model this answer runs on, ahead of what the settings say.
        if let Some(model) = cx
            .model
            .filter(|_| matches!(args.topic.as_str(), "model" | "privacy" | "all"))
        {
            facts.push(format!(
                "- This answer runs on: {model}{}.",
                if cx.on_device {
                    ", on this computer"
                } else {
                    ""
                }
            ));
        }
        // 0.5.11: a time asked about, read against the schedule as fields.
        if matches!(args.topic.as_str(), "reports" | "all") {
            facts.extend(report_at(&args.at, cx.reads.report_schedule().as_ref()));
        }
        // The reports' model said once: not again when it is this answer's.
        let same = cx
            .model
            .map(|model| format!("- I write my reports on {model}."));
        facts.extend(
            cx.reads
                .about_bot(&args.topic, cx.on_device)?
                .into_iter()
                .filter(|line| Some(line) != same.as_ref()),
        );
        // 0.5.7: what the user told Bot, as rows the answer links (the
        // newest first): the memory's own words, never a summary of them.
        let mut rows = if matches!(args.topic.as_str(), "memory" | "all") {
            cx.reads.memories("").unwrap_or_default()
        } else {
            Vec::new()
        };
        rows.sort_by_key(|row| std::cmp::Reverse(row.at_ms));
        rows.truncate(TOLD_ROWS);
        Ok(ToolOutput {
            total: u32::try_from(facts.len() + rows.len()).unwrap_or(u32::MAX),
            facts,
            rows,
            line: StepLine {
                key: "read_about_bot",
                args: vec![args.topic.clone()],
            },
            ..ToolOutput::default()
        })
    }
}

/// 0.5.11 (no keyword routing: the reports topic once wrote "7:40 isn't
/// one of the set report times …" into the context when the question
/// held a time): the time `at` names against `schedule`, as data lines:
/// whether it is a set time, the set times and days, and the report
/// written then, if any, else the latest ones. Nothing when `at` names no
/// time.
#[must_use]
pub fn report_at(
    at: &str,
    schedule: Option<&crate::features::ai::tools::reads::ReportSchedule>,
) -> Vec<String> {
    use crate::features::bot::features::clock;
    let Some(asked) = crate::features::bot::agent::own_schedule::said_times(at)
        .into_iter()
        .next()
    else {
        return Vec::new();
    };
    let (h, m) = asked.time;
    let said = if asked.meridiem {
        clock(h, m)
    } else {
        format!("{h}:{m:02}")
    };
    let mut facts = vec![format!("asked time: {said}")];
    let Some(schedule) = schedule else {
        facts.push("set report times: none (reports off, or no time set)".to_owned());
        return facts;
    };
    let yes_no = |b: bool| if b { "yes" } else { "no" };
    let times: Vec<String> = schedule.times.iter().map(|(h, m)| clock(*h, *m)).collect();
    facts.push(format!(
        "a set report time: {}",
        yes_no(schedule.times.iter().any(|t| asked.is(*t)))
    ));
    facts.push(format!("set report times: {}", times.join(", ")));
    facts.push(format!(
        "report days: {}",
        if schedule.every_day {
            "every day"
        } else {
            "weekdays"
        }
    ));
    let went = |r: &crate::features::ai::tools::reads::WrittenReport| {
        format!(
            "{} {}",
            clock(r.at.0, r.at.1),
            if r.went_out { "went out" } else { "held back" }
        )
    };
    let then: Vec<String> = schedule
        .written
        .iter()
        .filter(|r| asked.is(r.at))
        .map(went)
        .collect();
    if then.is_empty() {
        facts.push(format!("report written at {said}: none"));
        let latest: Vec<String> = schedule.written.iter().take(3).map(went).collect();
        if !latest.is_empty() {
            facts.push(format!("latest reports: {}", latest.join(", ")));
        }
    } else {
        facts.push(format!("report written at {said}: {}", then.join(", ")));
    }
    facts
}
