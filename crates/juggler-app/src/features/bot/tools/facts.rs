//! D-160's functions as tools (ADR-0040 §3.4, D-162): `clock_env`,
//! `machine_status` and `account_usage`. Code reads the facts; the
//! answer's check reads the same facts back ([`super::super::environment::check`],
//! [`super::super::usage::check`]), so a sentence stating a time, a memory
//! size or a usage figure is checked against what this run read.

use serde::Deserialize;

use super::handle_shape;
use crate::features::ai::tools::{
    Cost, RefKind, StepLine, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, given, shape,
};
use crate::features::bot::environment::Environment;
use crate::features::bot::question::Usage;
use crate::features::bot::usage::{Verdict, account_usage};

/// The facts of now and this computer for this run, as the checks read
/// them.
#[must_use]
pub fn environment(cx: &ToolCx<'_>) -> Environment {
    Environment {
        clock: cx.reads.clock(),
        machine: cx.reads.machine(),
    }
}

/// The facts' lines: `- ` lines, each one fact.
fn lines(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_owned)
        .collect()
}

/// `clock_env`: now, the zone, the region and this computer.
pub struct ClockEnvTool;

const CLOCK: ToolSpec = ToolSpec::read(
    "clock_env",
    "The date and time now, the time zone and region, and what this computer is.",
    || shape::none("ClockEnv"),
    Cost::Cheap,
    120,
);

/// A tool with no arguments.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoArgs {}

impl TypedTool for ClockEnvTool {
    type Args = NoArgs;

    fn spec(&self) -> &ToolSpec {
        &CLOCK
    }

    fn run(&self, _: NoArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        Ok(ToolOutput {
            facts: lines(&environment(cx).clock_lines(cx.lang)),
            line: StepLine {
                key: "read_clock",
                args: Vec::new(),
            },
            ..ToolOutput::default()
        })
    }
}

/// `machine_status`: how this computer is doing now.
pub struct MachineStatusTool;

const MACHINE: ToolSpec = ToolSpec::read(
    "machine_status",
    "This computer's memory in all, its memory now and pressure, CPU and disks.",
    || shape::none("MachineStatus"),
    Cost::Cheap,
    120,
);

impl TypedTool for MachineStatusTool {
    type Args = NoArgs;

    fn spec(&self) -> &ToolSpec {
        &MACHINE
    }

    fn run(&self, _: NoArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let env = environment(cx);
        let mut text = env.memory_line().unwrap_or_default();
        text.push_str(&env.machine_lines());
        Ok(ToolOutput {
            facts: lines(&text),
            line: StepLine {
                key: "read_machine",
                args: Vec::new(),
            },
            ..ToolOutput::default()
        })
    }
}

/// What `account_usage` is asked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ask {
    /// Which are out of usage.
    #[default]
    Out,
    /// Which are near a limit.
    Near,
    /// When their windows reset.
    Resets,
    /// When their five-hour windows reset.
    ResetsFiveHour,
    /// When their weekly windows reset.
    ResetsWeekly,
    /// Which has the most room.
    MostRoom,
    /// How much one (or each) has left.
    Left,
}

impl Ask {
    /// The usage reading it asks for.
    #[must_use]
    pub const fn usage(self) -> Usage {
        match self {
            Self::Out => Usage::Out,
            Self::Near => Usage::Near,
            Self::Resets => Usage::Resets(None),
            Self::ResetsFiveHour => Usage::Resets(Some("five_hour")),
            Self::ResetsWeekly => Usage::Resets(Some("weekly")),
            Self::MostRoom => Usage::MostRoom,
            Self::Left => Usage::Left,
        }
    }
}

/// `account_usage`'s arguments.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct UsageArgs {
    /// An Account's handle (blank: every Account).
    pub account: String,
    /// What to read.
    pub ask: Ask,
}

/// `account_usage`: code decides, the model says it (D-160).
pub struct AccountUsage;

const USAGE: ToolSpec = ToolSpec::read(
    "account_usage",
    "Which accounts are out of usage or near a limit, when their windows reset, or which has the most room.",
    || {
        shape::object(
            "AccountUsage",
            &[
                (
                    "account",
                    "An account's handle, or blank for every account.",
                    handle_shape(),
                ),
                (
                    "ask",
                    "What to read.",
                    shape::one_of(
                        "Ask",
                        &[
                            "out",
                            "near",
                            "resets",
                            "resets_five_hour",
                            "resets_weekly",
                            "most_room",
                        ],
                    ),
                ),
            ],
        )
    },
    Cost::Cheap,
    250,
);

/// The verdict for `args` over this run's records: the tool's result,
/// and what [`super::super::usage::check`] reads back at the answer.
///
/// # Errors
///
/// An unknown or non-Account handle; the records can't be read.
pub fn verdict(args: &UsageArgs, cx: &ToolCx<'_>) -> Result<Verdict, ToolError> {
    let world = cx.reads.world()?;
    let only = match given(&args.account) {
        Some(handle) => {
            let issued = cx.resolve(handle)?;
            if issued.kind != RefKind::Account {
                return Err(ToolError::BadArgs {
                    field: "account".to_owned(),
                    why: "must be an account's handle",
                });
            }
            Some(issued.id.clone())
        }
        None => None,
    };
    let accounts: Vec<_> = world
        .accounts
        .iter()
        .filter(|row| only.as_ref().is_none_or(|id| &row.id == id))
        .cloned()
        .collect();
    Ok(account_usage(
        args.ask.usage(),
        cx.lang,
        &accounts,
        &cx.reads.clock(),
    ))
}

impl TypedTool for AccountUsage {
    type Args = UsageArgs;

    fn spec(&self) -> &ToolSpec {
        &USAGE
    }

    fn run(&self, args: UsageArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let found = verdict(&args, cx)?;
        // The code-made sentences, each with the rows it rests on (row
        // indexes here; the loop says them as the rows' handles).
        let sentences: Vec<serde_json::Value> = found
            .sentences
            .iter()
            .map(|(text, cites)| {
                let rows: Vec<u32> = cites.iter().map(|n| n.saturating_sub(1)).collect();
                serde_json::json!({ "text": text, "rows": rows })
            })
            .collect();
        let total = u32::try_from(found.rows.len()).unwrap_or(u32::MAX);
        Ok(ToolOutput {
            rows: found.rows,
            total,
            verdict: Some(serde_json::json!({
                "ask": format!("{:?}", args.ask),
                "account": given(&args.account).is_some(),
                "sentences": sentences,
            })),
            line: StepLine {
                key: "read_usage",
                args: Vec::new(),
            },
            ..ToolOutput::default()
        })
    }
}
