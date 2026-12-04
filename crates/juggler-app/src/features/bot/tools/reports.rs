//! ADR-0042 §4.2: the report writer's two new Read tools.
//!
//! - `window_facts` (Heavy): the records that changed in a window, as
//!   rows with handles, needs first, grouped by project (an App or Account
//!   where no project applies), optionally one group only. Every report
//!   run's first step is seeded with the same facts by code.
//! - `report_prefs` (Cheap): the report preferences the user stated and
//!   the ones Bot noticed, labelled apart, as plain facts lines.

use serde::Deserialize;

use super::{PAGE, Since, since_shape};
use crate::features::ai::tools::{
    Cost, StepLine, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, shape,
};
use crate::features::bot::dto::BotRowInfo;

/// `window_facts`' arguments.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct WindowArgs {
    /// The window (`any` reads today).
    pub window: Since,
    /// One project's id (blank: every group).
    pub group: String,
}

/// `window_facts`.
pub struct WindowFacts;

const WINDOW_FACTS: ToolSpec = ToolSpec::read(
    "window_facts",
    "What changed in a report's window: the sessions and tasks that moved, needs first, by project.",
    || {
        shape::object(
            "WindowFacts",
            &[
                ("window", "The time window.", since_shape()),
                (
                    "group",
                    "A project's id, or blank for every project.",
                    shape::text(),
                ),
            ],
        )
    },
    Cost::Heavy,
    600,
);

/// Where a row belongs: its project, else its App.
fn group_of(row: &BotRowInfo) -> String {
    row.project_id
        .clone()
        .or_else(|| row.app_id.clone())
        .unwrap_or_else(|| "other".to_owned())
}

impl TypedTool for WindowFacts {
    type Args = WindowArgs;

    fn spec(&self) -> &ToolSpec {
        &WINDOW_FACTS
    }

    fn run(&self, args: WindowArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let world = cx.reads.world()?;
        let window = match args.window {
            Since::Any => Since::Today,
            other => other,
        };
        let (since_ms, until_ms) = window
            .bounds(cx.now_ms, world.offset_hours)
            .unwrap_or((cx.now_ms, cx.now_ms));
        let group = args.group.trim();
        let mut rows: Vec<BotRowInfo> = world
            .sessions
            .iter()
            .chain(world.tasks.iter())
            .filter(|row| row.at_ms.is_some_and(|at| at >= since_ms && at <= until_ms))
            .filter(|row| group.is_empty() || group_of(row) == group)
            .cloned()
            .collect();
        // Needs first, then by group, newest first within it.
        rows.sort_by(|a, b| {
            b.need
                .is_some()
                .cmp(&a.need.is_some())
                .then_with(|| group_of(a).cmp(&group_of(b)))
                .then_with(|| b.at_ms.cmp(&a.at_ms))
        });
        let total = u32::try_from(rows.len()).unwrap_or(u32::MAX);
        let mut facts: Vec<String> = Vec::new();
        let mut groups: Vec<(String, u32)> = Vec::new();
        for row in &rows {
            let key = group_of(row);
            match groups.iter_mut().find(|(g, _)| *g == key) {
                Some((_, n)) => *n += 1,
                None => groups.push((key, 1)),
            }
        }
        if !groups.is_empty() {
            facts.push(format!(
                "- Changed in the window by group: {}",
                groups
                    .iter()
                    .map(|(g, n)| format!("{g} {n}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        rows.truncate(PAGE);
        Ok(ToolOutput {
            more: total > u32::try_from(rows.len()).unwrap_or(0),
            rows,
            total,
            facts,
            line: StepLine {
                key: "read_window",
                args: vec![window.word().to_owned()],
            },
            ..ToolOutput::default()
        })
    }
}

/// `report_prefs`' arguments: none.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoArgs {}

/// `report_prefs`.
pub struct ReportPrefsTool;

const REPORT_PREFS: ToolSpec = ToolSpec::read(
    "report_prefs",
    "How the user wants Bot's reports (what they said, what Bot noticed from what they do), and what the last report said.",
    || shape::object("ReportPrefs", &[]),
    Cost::Cheap,
    160,
);

impl TypedTool for ReportPrefsTool {
    type Args = NoArgs;

    fn spec(&self) -> &ToolSpec {
        &REPORT_PREFS
    }

    fn run(&self, _args: NoArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let (stated, noticed) = cx.reads.report_prefs()?;
        let mut facts: Vec<String> = stated
            .iter()
            .map(|line| format!("- Said: {line}"))
            .collect();
        // §7.5: only an on-device engine reads what Bot noticed.
        if cx.on_device {
            facts.extend(
                noticed
                    .iter()
                    .map(|line| format!("- Noticed, not said: {line}")),
            );
        }
        if facts.is_empty() {
            facts.push("- No report preferences: the defaults apply.".to_owned());
        }
        // The last report, only when the question asks what it said (a
        // preference given isn't answered with a report: J22's second read).
        let asks_last = cx.user_words.last().is_some_and(|q| {
            let q = q.to_lowercase();
            [
                "last report",
                "latest report",
                "newest report",
                "report say",
                "letzte bericht",
                "letzten bericht",
            ]
            .iter()
            .any(|w| q.contains(w))
        });
        match cx.reads.last_report()?.filter(|_| asks_last) {
            Some((at, sentences)) if !sentences.is_empty() => {
                facts.push(format!("- The last report, posted {at}, said:"));
                facts.extend(sentences.iter().map(|s| format!("  \u{201c}{s}\u{201d}")));
            }
            Some((at, _)) => facts.push(format!("- The last report, posted {at}, said nothing.")),
            None if asks_last => facts.push("- No report has been posted yet.".to_owned()),
            None => {}
        }
        Ok(ToolOutput {
            total: u32::try_from(stated.len() + noticed.len()).unwrap_or(u32::MAX),
            facts,
            line: StepLine {
                key: "read_report_prefs",
                args: Vec::new(),
            },
            ..ToolOutput::default()
        })
    }
}
