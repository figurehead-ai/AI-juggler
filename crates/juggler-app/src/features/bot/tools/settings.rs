//! 0.5.5 J22 (`docs/research/bot-capability-context.md` §4):
//! **`settings_read`**, Bot's read of the user's settings, from an
//! allowed list only (the maintainer, 2026-12-03): switches, hours and
//! levels, one code-written line each, never a path, a key, an Account's
//! sign-in or anything secret. Read-only: it changes nothing.

use serde::Deserialize;

use crate::features::ai::tools::{Cost, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, shape};
use crate::features::bot::dto::BotLang;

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
        super::area_read(
            &AREAS,
            &args.area,
            "all, notifications, privacy or ai",
            "read_settings",
            |area| {
                let lines = cx.reads.settings(area)?;
                Ok(match cx.lang {
                    BotLang::En => lines,
                    BotLang::De => lines.iter().map(|line| in_german(line)).collect(),
                })
            },
        )
    }
}

/// J22's second read: a German question's settings, read in German.
/// Apple's model, given the English lines, answered "Welche Einstellungen
/// habe ich?" in English twice, or in German that said "Uhren" for
/// Watches and "eine Sitzung wartet nach 5 Minuten". Code says each
/// line's label and value in German; the names Settings shows
/// (Last messages, the AI jobs) stay as the app has them, in quotes.
fn in_german(line: &str) -> String {
    let Some((label, value)) = line.strip_prefix("- ").and_then(|l| l.split_once(": ")) else {
        return match line {
            "- The AI jobs, as Settings \u{203a} AI \u{203a} Models has them:" => {
                "- Die KI-Aufgaben, wie Settings \u{203a} AI \u{203a} Models sie zeigt:".to_owned()
            }
            other => other.to_owned(),
        };
    };
    let label = match label {
        "Quiet hours" => "Ruhezeiten".to_owned(),
        "A session waiting on you is notified after" => {
            "Eine Sitzung, die auf dich wartet, wird gemeldet nach".to_owned()
        }
        "Usage warnings at" => "Nutzungswarnungen bei".to_owned(),
        "Last messages (agents' words in the feed and Bot)" => {
            "\u{201e}Last messages\u{201c} (die Worte der Agenten im Feed und in Bot)".to_owned()
        }
        other => format!("\u{201e}{other}\u{201c}"),
    };
    format!("- {label}: {}", value_in_german(value))
}

/// A settings value in German: on/off, hours on the 24-hour clock,
/// minutes and percentages.
fn value_in_german(value: &str) -> String {
    let (state, model) = value
        .split_once(", on ")
        .map_or((value, None), |(state, model)| (state, Some(model)));
    let state = match state {
        "on" => "an".to_owned(),
        "off" => "aus".to_owned(),
        "none" => "keine".to_owned(),
        "no AI set up" => "keine KI eingerichtet".to_owned(),
        other => {
            if let Some((from, to)) = other.split_once(" to ") {
                format!("{} bis {} Uhr", clock(from), clock(to))
            } else {
                other
                    .replace(" min", " Minuten")
                    .replace("% and ", " % und ")
                    .replace("% of a window", " % eines Fensters")
            }
        }
    };
    match model {
        Some(model) => format!("{state}, mit {model}"),
        None => state,
    }
}

/// "10 PM" → "22", "7 AM" → "7", "12 AM" → "0".
fn clock(at: &str) -> String {
    let (hour, half) = at.split_once(' ').unwrap_or((at, ""));
    let Ok(hour) = hour.parse::<u32>() else {
        return at.to_owned();
    };
    match (half, hour) {
        ("AM", 12) => "0".to_owned(),
        ("PM", 1..=11) => (hour + 12).to_string(),
        _ => hour.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::in_german;

    #[test]
    fn a_german_question_reads_its_settings_in_german() {
        let said: Vec<String> = [
            "- Quiet hours: 10 PM to 7 AM",
            "- Quiet hours: none",
            "- A session waiting on you is notified after: 5 min",
            "- Usage warnings at: 80% and 95% of a window",
            "- Last messages (agents' words in the feed and Bot): on",
            "- Learn from what I do: off",
            "- The AI jobs, as Settings \u{203a} AI \u{203a} Models has them:",
            "- Feed summaries: on, on Apple's on-device model",
            "- Watches: no AI set up",
        ]
        .iter()
        .map(|line| in_german(line))
        .collect();
        assert_eq!(
            said,
            [
                "- Ruhezeiten: 22 bis 7 Uhr",
                "- Ruhezeiten: keine",
                "- Eine Sitzung, die auf dich wartet, wird gemeldet nach: 5 Minuten",
                "- Nutzungswarnungen bei: 80 % und 95 % eines Fensters",
                "- \u{201e}Last messages\u{201c} (die Worte der Agenten im Feed und in Bot): an",
                "- \u{201e}Learn from what I do\u{201c}: aus",
                "- Die KI-Aufgaben, wie Settings \u{203a} AI \u{203a} Models sie zeigt:",
                "- \u{201e}Feed summaries\u{201c}: an, mit Apple's on-device model",
                "- \u{201e}Watches\u{201c}: keine KI eingerichtet",
            ]
        );
    }
}
