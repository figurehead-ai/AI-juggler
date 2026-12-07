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
}

/// The most told memories a memory read returns as rows.
const TOLD_ROWS: usize = 5;

const ABOUT: ToolSpec = ToolSpec::read(
    "about_bot",
    "About you, Bot: memory, reports (when, how built, last and next), privacy (what you read, keep, send) or your model.",
    || {
        shape::object(
            "AboutBot",
            &[(
                "topic",
                "memory, reports, privacy, model, or all.",
                shape::one_of("Topic", &TOPICS),
            )],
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
