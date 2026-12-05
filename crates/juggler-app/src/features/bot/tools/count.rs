//! 0.5.5 J16: `count`, a how-many over every record, counted by code
//! ([`crate::features::bot::count`]): the total, the first rows to cite
//! and the sentence code wrote. The answer's check accepts a number
//! only as this count holds it (`agent::answer`'s count route), never a
//! number the model added up.

use serde::Deserialize;

use crate::features::ai::tools::{
    Cost, StepLine, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, shape,
};
use crate::features::bot::count::{Ask, Count, Of, Said, count};
use crate::features::bot::question::When;

/// `count`'s arguments.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountArgs {
    /// What to count.
    pub of: Of,
    /// In what state (blank: any).
    #[serde(default)]
    pub state: Said,
}

/// `count`.
pub struct CountTool;

const OF_WORDS: [&str; 18] = [
    "accounts",
    "sessions",
    "tasks",
    "records",
    "apps",
    "projects",
    "pools",
    "watches",
    "reminders",
    "moves",
    "processes",
    "macs",
    "subagents",
    "ports",
    "signins",
    "notifications",
    "caps",
    "prs",
];

const STATE_WORDS: [&str; 11] = [
    "any",
    "open",
    "waiting_on_you",
    "asks_you",
    "working",
    "stuck",
    "blocked",
    "failed",
    "finished",
    "in_review",
    "idle",
];

const COUNT: ToolSpec = ToolSpec::read(
    "count",
    "How many there are of any kind AI Juggler holds, in all or in a state: counted over every record, with the sentence to say.",
    || {
        shape::object(
            "Count",
            &[
                (
                    "of",
                    "What to count (records: sessions and tasks).",
                    shape::one_of("Of", &OF_WORDS),
                ),
                (
                    "state",
                    "A state to count in, or any.",
                    shape::one_of("Said", &STATE_WORDS),
                ),
            ],
        )
    },
    Cost::Cheap,
    300,
);

/// The count for `args` over this run's records: the tool's result, and
/// what the answer's check reads back.
///
/// # Errors
///
/// The records (or the Apps) can't be read; a count the records can't
/// make (an Account's state, an App's).
pub fn verdict(args: &CountArgs, cx: &ToolCx<'_>) -> Result<Count, ToolError> {
    let mut world = (*cx.reads.world()?).clone();
    if args.of.kinds_read().is_none() && !matches!(args.of, Of::Projects | Of::Pools) {
        world.listed = Some(cx.reads.listed(args.of)?);
    }
    let ask = Ask {
        of: args.of,
        said: args.state,
        when: When::Any,
        subject: Vec::new(),
        lang: cx.lang,
    };
    count(&ask, &world, None).ok_or(ToolError::BadArgs {
        field: "state".to_owned(),
        why: "can't be counted for that kind",
    })
}

impl TypedTool for CountTool {
    type Args = CountArgs;

    fn spec(&self) -> &ToolSpec {
        &COUNT
    }

    fn run(&self, args: CountArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let counted = verdict(&args, cx)?;
        let more = usize::try_from(counted.total).unwrap_or(usize::MAX) > counted.rows.len();
        Ok(ToolOutput {
            total: counted.total,
            more,
            // The code-made sentence with the rows it names (row indexes
            // here; the loop says them as the rows' handles), as
            // `account_usage` gives its own.
            verdict: Some(serde_json::json!({
                "of": counted.ask.of.word(),
                "total": counted.total,
                "empty_project_pools": counted.unlisted,
                "sentences": [{
                    "text": counted.sentence,
                    "rows": counted.cites.iter().map(|n| n.saturating_sub(1)).collect::<Vec<u32>>(),
                }],
            })),
            rows: counted.rows,
            line: StepLine {
                key: "counted",
                args: vec![args.of.said()],
            },
            ..ToolOutput::default()
        })
    }
}

/// 0.5.5 J22 §2.2: the capability card, written by code at the run's
/// start and given with every step: each kind the registry holds with its
/// live count (sessions open, tasks blocked beside them), so "How many
/// pools are there?" is read off the card, never a tool the model must
/// find. Counts only, no names. A count that couldn't be read says so,
/// never 0. Each count is also returned, so an answer saying it is checked
/// against it as a `count` result is.
#[must_use]
pub fn card(
    reads: &dyn crate::features::ai::tools::reads::Reads,
    lang: crate::features::bot::dto::BotLang,
) -> (Vec<String>, Vec<Count>) {
    use crate::features::ai::kinds::KINDS;
    let world = reads.world().ok().map(|w| (*w).clone());
    let mut said: Vec<String> = Vec::new();
    let mut counts: Vec<Count> = Vec::new();
    let mut counted = |of: Of, state: Said, world: &crate::features::bot::world::World| {
        let ask = Ask {
            of,
            said: state,
            when: When::Any,
            subject: Vec::new(),
            lang,
        };
        let made = count(&ask, world, None);
        if let Some(c) = &made {
            counts.push(c.clone());
        }
        made.map(|c| c.total)
    };
    for spec in KINDS {
        let of = Of::of_kind(spec.kind);
        let Some(mut world) = world.clone() else {
            said.push(format!("{} couldn't read", spec.key));
            continue;
        };
        if of.kinds_read().is_none() && !matches!(of, Of::Projects | Of::Pools) {
            world.listed = reads.listed(of).ok();
        }
        let Some(total) = counted(of, Said::Any, &world) else {
            said.push(format!("{} couldn't read", spec.key));
            continue;
        };
        let beside = match of {
            Of::Sessions => counted(of, Said::Open, &world).map(|n| format!(" ({n} open)")),
            Of::Tasks => counted(of, Said::Blocked, &world).map(|n| format!(" ({n} blocked)")),
            // 0.5.6: the pools the screen lists apart from the empty ones
            // AI Juggler keeps per project.
            Of::Pools => {
                let empty = world.pools.iter().filter(|p| p.unlisted.is_some()).count();
                (empty > 0).then(|| {
                    format!(
                        " ({} on Pools, {empty} empty project pools)",
                        world.pools.len() - empty
                    )
                })
            }
            _ => None,
        };
        said.push(format!(
            "{} {total}{}",
            spec.key,
            beside.unwrap_or_default()
        ));
    }
    let lines = said.chunks(4).map(|chunk| chunk.join(" \u{b7} ")).collect();
    (lines, counts)
}

#[cfg(test)]
mod card_tests {
    /// J22's follow-up: with every kind the registry holds, at its widest
    /// (four-digit counts, both beside-counts), the card still fits the
    /// 200-token share the smaller context gives it.
    #[test]
    fn the_card_with_every_kind_fits_its_share() {
        use crate::features::ai::kinds::KINDS;
        let said: Vec<String> = KINDS
            .iter()
            .map(|spec| match spec.key {
                "sessions" => "sessions 9999 (9999 open)".to_owned(),
                "tasks" => "tasks 9999 (9999 blocked)".to_owned(),
                key => format!("{key} 9999"),
            })
            .collect();
        let lines: Vec<String> = said.chunks(4).map(|c| c.join(" \u{b7} ")).collect();
        let tokens = crate::features::ai::run::estimate(&lines.join("\n"));
        assert!(tokens <= 180, "the card takes {tokens} tokens");
    }
}
