//! ADR-0040 §3.4's remaining tools (step 12): `session_turns`, `world`
//! and `memory_recall` (Read), and the Draft tools `draft_watch`,
//! `draft_reminder` and `remember`, which only fill the existing confirm
//! cards (§3.3): nothing is written until the user's click runs the
//! existing command. A draft's words come from the user's own messages
//! and its record from an issued handle, never from what a tool returned.

use serde::Deserialize;

use super::{handle_shape, records_of_refs};
use crate::features::ai::tools::{
    ConfirmDraft, Cost, Quoted, RefKind, StepLine, ToolCx, ToolError, ToolOutput, ToolSpec,
    TypedTool, given, line_quote, shape, within,
};
use crate::features::bot::dto::BotRowKind;
use crate::features::bot::world::empty_row;

/// `session_turns`' arguments.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct TurnsArgs {
    /// A session's handle.
    #[serde(rename = "ref")]
    pub handle: String,
    /// How many of its last turns, 1 to 20.
    pub last: u32,
}

impl Default for TurnsArgs {
    fn default() -> Self {
        Self {
            handle: String::new(),
            last: 6,
        }
    }
}

/// The most characters of one turn's words a result keeps.
const TURN_WORDS: usize = 400;

/// `session_turns`: a session's last turns, as its page shows them.
pub struct SessionTurns;

const TURNS: ToolSpec = ToolSpec::read(
    "session_turns",
    "Read a session's last turns: what the user asked and what the agent did and said.",
    || {
        shape::object(
            "SessionTurns",
            &[
                ("ref", "The session's handle.", handle_shape()),
                (
                    "last",
                    "How many of its last turns, 1 to 20.",
                    shape::integer(1, 20),
                ),
            ],
        )
    },
    Cost::Heavy,
    900,
)
.on_device_only();

impl TypedTool for SessionTurns {
    type Args = TurnsArgs;

    fn spec(&self) -> &ToolSpec {
        &TURNS
    }

    fn validate(&self, args: &TurnsArgs) -> Result<(), ToolError> {
        within("last", args.last, 1, 20)
    }

    fn run(&self, args: TurnsArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        if !cx.on_device {
            return Err(ToolError::NotOffered);
        }
        let issued = cx.resolve(&args.handle)?.clone();
        if issued.kind != RefKind::Session {
            return Err(ToolError::BadArgs {
                field: "ref".to_owned(),
                why: "must be a session's handle",
            });
        }
        let world = cx.reads.world()?;
        let row = world
            .sessions
            .iter()
            .find(|r| r.id == issued.id)
            .cloned()
            .unwrap_or_else(|| {
                empty_row(BotRowKind::Session, issued.id.clone(), issued.name.clone())
            });
        let line = StepLine {
            key: "read_turns",
            args: vec![line_quote(&issued.name)],
        };
        let last = usize::try_from(args.last).unwrap_or(6);
        let Some(turns) = cx.reads.session_turns(&issued.id, last, cx.last_messages)? else {
            return Ok(ToolOutput {
                rows: vec![row],
                total: 1,
                facts: vec!["- This session's turns aren't on this computer.".to_owned()],
                line,
                ..ToolOutput::default()
            });
        };
        let mut removed = Vec::new();
        let mut quoted = Vec::new();
        let mut facts = vec![format!("- {} turns read", turns.len())];
        for turn in &turns {
            let calls = if turn.calls > 0 {
                format!(", {} tool calls", turn.calls)
            } else {
                String::new()
            };
            facts.push(format!("- a {} turn{calls}", turn.speaker));
            if !cx.last_messages {
                continue;
            }
            let mut text = turn.words.clone();
            if !turn.steps.is_empty() {
                text.push_str(" Steps: ");
                text.push_str(&turn.steps.join("; "));
            }
            let guarded =
                crate::features::bot::guard::guard(&crate::features::bot::clean::clean(&text));
            removed.extend(guarded.removed);
            if let Some(words) = given(&guarded.cleaned) {
                quoted.push(Quoted {
                    row: Some(0),
                    by: if turn.speaker == "user" {
                        "user"
                    } else {
                        "agent"
                    },
                    text: words.chars().take(TURN_WORDS).collect(),
                });
            }
        }
        Ok(ToolOutput {
            rows: vec![row],
            total: 1,
            untrusted: !quoted.is_empty(),
            quoted,
            facts,
            removed,
            line,
            ..ToolOutput::default()
        })
    }
}

/// `world`'s and `memory_recall`'s arguments.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct QueryArgs {
    /// Words to look for (blank: what the record connects to).
    pub query: String,
    /// A record's handle (blank: none).
    pub about: String,
}

/// `world`: what the world model connects (ADR-0038).
pub struct WorldTool;

const WORLD: ToolSpec = ToolSpec::read(
    "world",
    "What the user's projects, apps, sessions and notes connect to, from AI Juggler's map of them.",
    || {
        shape::object(
            "World",
            &[
                ("query", "Words to look for, or blank.", shape::text()),
                ("about", "A record's handle, or blank.", handle_shape()),
            ],
        )
    },
    Cost::Cheap,
    300,
)
.on_device_only();

impl TypedTool for WorldTool {
    type Args = QueryArgs;

    fn spec(&self) -> &ToolSpec {
        &WORLD
    }

    fn run(&self, args: QueryArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        if !cx.on_device {
            return Err(ToolError::NotOffered);
        }
        let about = records_of_refs(cx, &args.about)?;
        let lines = cx.reads.world_model(&args.query, &about)?;
        let mut removed = Vec::new();
        let facts = lines
            .iter()
            .take(8)
            .map(|line| {
                let guarded = crate::features::bot::guard::guard_name(line);
                removed.extend(guarded.removed);
                format!("- {}", guarded.cleaned)
            })
            .collect();
        Ok(ToolOutput {
            rows: about,
            facts,
            removed,
            line: StepLine {
                key: "read_world",
                args: vec![line_quote(&args.query)],
            },
            ..ToolOutput::default()
        })
    }
}

/// `memory_recall`: what the user told Bot to remember.
pub struct MemoryRecall;

const RECALL: ToolSpec = ToolSpec::read(
    "memory_recall",
    "What the user told Bot to remember (their own words), by words or about a record.",
    || {
        shape::object(
            "MemoryRecall",
            &[
                (
                    "query",
                    "Words to look for, or blank for all.",
                    shape::text(),
                ),
                ("about", "A record's handle, or blank.", handle_shape()),
            ],
        )
    },
    Cost::Cheap,
    250,
);

impl TypedTool for MemoryRecall {
    type Args = QueryArgs;

    fn spec(&self) -> &ToolSpec {
        &RECALL
    }

    fn run(&self, args: QueryArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let about = given(&args.about)
            .map(|handle| cx.resolve(handle).map(|i| i.name.to_lowercase()))
            .transpose()?;
        let mut rows = cx.reads.memories(&args.query)?;
        if let Some(about) = about {
            rows.retain(|row| {
                row.about
                    .as_deref()
                    .is_some_and(|a| a.to_lowercase() == about)
                    || row.title.to_lowercase().contains(&about)
            });
        }
        rows.truncate(super::PAGE);
        Ok(ToolOutput {
            total: u32::try_from(rows.len()).unwrap_or(u32::MAX),
            rows,
            line: StepLine {
                key: "read_memory",
                args: vec![line_quote(&args.query)],
            },
            ..ToolOutput::default()
        })
    }
}

/// Whether `text` is a span of the user's own words in this topic
/// (ADR-0037 §9's rule): a draft's words never come from a tool result.
fn from_the_user(text: &str, cx: &ToolCx<'_>) -> bool {
    let wanted = text.trim().to_lowercase();
    !wanted.is_empty()
        && cx
            .user_words
            .iter()
            .any(|said| said.to_lowercase().contains(&wanted))
}

fn draft_out(card: ConfirmDraft, key: &'static str, name: &str) -> ToolOutput {
    ToolOutput {
        draft: Some(card),
        facts: vec![
            "- The card is shown to the user; nothing happens until they confirm it.".to_owned(),
        ],
        line: StepLine {
            key,
            args: vec![line_quote(name)],
        },
        ..ToolOutput::default()
    }
}

/// `draft_watch`'s arguments.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct WatchArgs {
    /// The session's handle.
    pub target: String,
    /// What to watch for, in the user's words.
    pub condition: String,
}

/// `draft_watch`: the Watches confirm card for an issued session.
pub struct DraftWatch;

const WATCH: ToolSpec = ToolSpec::draft(
    "draft_watch",
    "Offer the user a watch on a session (they confirm it); the condition in their own words.",
    || {
        shape::object(
            "DraftWatch",
            &[
                ("target", "The session's handle.", handle_shape()),
                (
                    "condition",
                    "What to watch for, in the user's words.",
                    shape::text(),
                ),
            ],
        )
    },
);

impl TypedTool for DraftWatch {
    type Args = WatchArgs;

    fn spec(&self) -> &ToolSpec {
        &WATCH
    }

    fn run(&self, args: WatchArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let target = cx.resolve(&args.target)?.clone();
        if target.kind != RefKind::Session {
            return Err(ToolError::BadArgs {
                field: "target".to_owned(),
                why: "must be a session's handle",
            });
        }
        if !from_the_user(&args.condition, cx) {
            return Err(ToolError::Refused("the condition isn't the user's words"));
        }
        let name = target.name.clone();
        Ok(draft_out(
            ConfirmDraft::Watch {
                target,
                condition: args.condition.trim().to_owned(),
            },
            "drafted_watch",
            &name,
        ))
    }
}

/// `draft_reminder`'s arguments.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ReminderArgs {
    /// When, in the user's own words ("in an hour").
    pub when_words: String,
    /// A record's handle (blank: none).
    pub about: String,
    /// What to remind of, in the user's words (blank: none).
    pub what: String,
}

/// `draft_reminder`: the reminder draft; the time is read by code from
/// the user's words when the card opens, never from the model's.
pub struct DraftReminder;

const REMINDER: ToolSpec = ToolSpec::draft(
    "draft_reminder",
    "Offer the user a reminder (they confirm it); when and what in their own words.",
    || {
        shape::object(
            "DraftReminder",
            &[
                (
                    "when_words",
                    "When, in the user's own words.",
                    shape::text(),
                ),
                ("about", "A record's handle, or blank.", handle_shape()),
                (
                    "what",
                    "What to remind of, in the user's words, or blank.",
                    shape::text(),
                ),
            ],
        )
    },
);

impl TypedTool for DraftReminder {
    type Args = ReminderArgs;

    fn spec(&self) -> &ToolSpec {
        &REMINDER
    }

    fn run(&self, args: ReminderArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        if !from_the_user(&args.when_words, cx) {
            return Err(ToolError::Refused("the time isn't the user's words"));
        }
        let what = given(&args.what).map(str::to_owned);
        if what.as_deref().is_some_and(|w| !from_the_user(w, cx)) {
            return Err(ToolError::Refused(
                "what to remind of isn't the user's words",
            ));
        }
        let about = given(&args.about)
            .map(|h| cx.resolve(h).cloned())
            .transpose()?;
        let name = about.as_ref().map_or_else(String::new, |a| a.name.clone());
        Ok(draft_out(
            ConfirmDraft::Reminder {
                when_words: args.when_words.trim().to_owned(),
                about,
                what,
            },
            "drafted_reminder",
            &name,
        ))
    }
}

/// `remember`'s arguments.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RememberArgs {
    /// The words, a span of the user's messages.
    pub text: String,
    /// A record's handle (blank: none).
    pub about: String,
}

/// `remember`: "Remember this?"; the write gate runs on the user's yes.
pub struct Remember;

const REMEMBER: ToolSpec = ToolSpec::draft(
    "remember",
    "Offer to remember something the user said (they confirm it); their words exactly.",
    || {
        shape::object(
            "Remember",
            &[
                (
                    "text",
                    "The user's words, exactly as they said them.",
                    shape::text(),
                ),
                ("about", "A record's handle, or blank.", handle_shape()),
            ],
        )
    },
);

impl TypedTool for Remember {
    type Args = RememberArgs;

    fn spec(&self) -> &ToolSpec {
        &REMEMBER
    }

    fn run(&self, args: RememberArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        if !from_the_user(&args.text, cx) {
            return Err(ToolError::Refused("the words aren't the user's"));
        }
        let about = given(&args.about)
            .map(|h| cx.resolve(h).cloned())
            .transpose()?;
        let text: String = args.text.trim().chars().take(300).collect();
        Ok(draft_out(
            ConfirmDraft::Remember {
                text: text.clone(),
                about,
            },
            "drafted_memory",
            &text,
        ))
    }
}
