//! 0.5.5 J22's follow-up: **`status_read`**, the figures a count can't
//! say, by area (`crate::features::bot::status`): the usage estimate and
//! monthly caps, the Floor, what is left to clean up, what agents shipped,
//! alerts and notices, the notification centre, move backups. Code-written
//! lines, read-only: it starts, stops, cleans and changes nothing.

use serde::Deserialize;

use crate::features::ai::tools::{Cost, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, shape};
use crate::features::bot::status::AREAS;

/// `status_read`'s arguments.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusArgs {
    /// Which area.
    pub area: String,
}

/// `status_read`.
pub struct StatusRead;

const STATUS: ToolSpec = ToolSpec::read(
    "status_read",
    "Figures by area: cost and monthly caps, the Floor, cleanup, what agents shipped, alerts, notifications, move backups.",
    || {
        shape::object(
            "StatusRead",
            &[("area", "Which area.", shape::one_of("StatusArea", &AREAS))],
        )
    },
    Cost::Cheap,
    200,
);

impl TypedTool for StatusRead {
    type Args = StatusArgs;

    fn spec(&self) -> &ToolSpec {
        &STATUS
    }

    fn run(&self, args: StatusArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        super::area_read(
            &AREAS,
            &args.area,
            "one of the areas offered",
            "read_status",
            |area| cx.reads.status(area),
        )
    }
}
