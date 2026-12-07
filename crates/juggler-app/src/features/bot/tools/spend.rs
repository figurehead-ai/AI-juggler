//! 0.5.7 (class E of the persona bank: "how much have I spent this
//! month?", "what did that cost?", "last month's per-client numbers"
//! were all refused): **`spend`**, what the user pays for their plans and
//! what their usage is worth at the providers' list prices, by Account,
//! project and period ([`crate::features::bot::cost`]). Code-written
//! lines, read-only. `records` reaches it as its `spend` action.

use serde::Deserialize;

use crate::features::ai::tools::reads::{SpendAsk, SpendPeriod};
use crate::features::ai::tools::{
    Cost, RefKind, StepLine, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, given, shape,
};

/// `spend`'s arguments.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SpendArgs {
    /// An Account's or a project's handle, or blank for every Account.
    #[serde(rename = "ref")]
    pub handle: String,
    /// One of [`SpendPeriod::NAMES`] exactly; blank: this month.
    pub period: String,
    /// `accounts` or `projects`: what to say it by.
    pub by: String,
}

/// `spend`.
pub struct SpendRead;

const SPEND: ToolSpec = ToolSpec::read(
    "spend",
    "What the user pays for their plans and what their usage is worth at list prices, by account, project and period.",
    || {
        shape::object(
            "Spend",
            &[
                (
                    "ref",
                    "An account's or a project's handle, or blank for all.",
                    shape::text(),
                ),
                (
                    "period",
                    "The period.",
                    shape::one_of("SpendPeriod", &SpendPeriod::NAMES),
                ),
                (
                    "by",
                    "accounts or projects.",
                    shape::one_of("SpendBy", &["accounts", "projects"]),
                ),
            ],
        )
    },
    Cost::Cheap,
    260,
);

impl TypedTool for SpendRead {
    type Args = SpendArgs;

    fn spec(&self) -> &ToolSpec {
        &SPEND
    }

    fn run(&self, args: SpendArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        // The schema's closed list, read exactly; blank is this month,
        // anything else an error the model can retry (never a guess).
        let period = match args.period.trim() {
            "" => SpendPeriod::ThisMonth,
            name => SpendPeriod::named(name).ok_or(ToolError::BadArgs {
                field: "period".to_owned(),
                why: "must be today, yesterday, this_week, this_month, last_month or all",
            })?,
        };
        let mut ask = SpendAsk {
            period,
            by_project: args.by.trim() == "projects",
            ..SpendAsk::default()
        };
        // A handle no result gave is set aside (every Account is read),
        // rather than a step lost.
        if let Some(issued) = given(&args.handle).and_then(|h| cx.resolve(h).ok()) {
            match issued.kind {
                RefKind::Account => ask.account = Some(issued.id.clone()),
                RefKind::Project => ask.project = Some(issued.id.clone()),
                _ => {}
            }
        }
        let facts = cx.reads.spend(&ask)?;
        Ok(ToolOutput {
            total: u32::try_from(facts.len()).unwrap_or(u32::MAX),
            facts,
            line: StepLine {
                key: "read_spend",
                args: vec![args.period.trim().to_owned()],
            },
            ..ToolOutput::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{SPEND, SpendRead};
    use crate::features::ai::tools::reads::SpendPeriod;
    use crate::features::ai::tools::{AgentTool, RefTable, ToolError};
    use crate::features::bot::tools::tests::{Fixture, cx, stop};

    /// The coordinator's ruling: the period is a closed list in the
    /// schema the model picks from, never words the code matches.
    #[test]
    fn the_schema_offers_the_periods_as_a_closed_list() {
        let shape = (SPEND.args)();
        let period = shape["properties"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|p| p["name"] == "period")
            .map(|p| p["schema"].clone())
            .unwrap_or_default();
        assert_eq!(period["type"], "enum", "{shape:#}");
        let values: Vec<&str> = period["values"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_str)
            .collect();
        assert_eq!(values, SpendPeriod::NAMES);
    }

    /// A period off the list is an error the model can retry, never a
    /// silent "this month", even words holding a period's name.
    #[test]
    fn a_period_off_the_list_is_an_error() {
        let fixture = Fixture::new();
        let (refs, stop) = (RefTable::default(), stop());
        let cx = cx(&fixture, &refs, &stop, true);
        for wrong in [
            "overall",
            "this month",
            "every week",
            "weekly limit",
            "small",
        ] {
            let got = SpendRead.call(&serde_json::json!({ "period": wrong }), &cx);
            assert!(
                matches!(&got, Err(ToolError::BadArgs { field, .. }) if field == "period"),
                "{wrong}: {got:?}"
            );
        }
        for right in SpendPeriod::NAMES {
            assert!(
                SpendRead
                    .call(&serde_json::json!({ "period": right }), &cx)
                    .is_ok(),
                "{right}"
            );
        }
    }
}
