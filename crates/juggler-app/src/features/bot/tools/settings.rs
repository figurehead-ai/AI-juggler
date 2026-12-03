//! 0.5.5 J22 (`docs/research/bot-capability-context.md` §4):
//! **`settings_read`**, Bot's read of the user's settings, from an
//! allowed list only (the maintainer, 2026-12-03): switches, hours and
//! levels, one code-written line each, never a path, a key, an Account's
//! sign-in or anything secret. Read-only: it changes nothing.

use serde::Deserialize;

use crate::features::ai::tools::{
    Cost, StepLine, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, shape,
};

/// The areas it reads.
pub const AREAS: [&str; 4] = ["all", "notifications", "privacy", "ai"];

/// `settings_read`'s arguments.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SettingsArgs {
    /// Which area.
    pub area: String,
}

impl Default for SettingsArgs {
    fn default() -> Self {
        Self {
            area: "all".to_owned(),
        }
    }
}

/// `settings_read`.
pub struct SettingsRead;

const SETTINGS: ToolSpec = ToolSpec::read(
    "settings_read",
    "The user's settings: notifications and quiet hours, privacy switches, which AI features are on.",
    || {
        shape::object(
            "SettingsRead",
            &[(
                "area",
                "Which settings.",
                shape::one_of("SettingsArea", &AREAS),
            )],
        )
    },
    Cost::Cheap,
    160,
);

impl TypedTool for SettingsRead {
    type Args = SettingsArgs;

    fn spec(&self) -> &ToolSpec {
        &SETTINGS
    }

    fn run(&self, args: SettingsArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let area = AREAS
            .iter()
            .find(|a| **a == args.area.trim())
            .copied()
            .ok_or(ToolError::BadArgs {
                field: "area".to_owned(),
                why: "all, notifications, privacy or ai",
            })?;
        let facts = cx.reads.settings(area)?;
        Ok(ToolOutput {
            total: u32::try_from(facts.len()).unwrap_or(0),
            facts,
            line: StepLine {
                key: "read_settings",
                args: vec![area.to_owned()],
            },
            ..ToolOutput::default()
        })
    }
}
