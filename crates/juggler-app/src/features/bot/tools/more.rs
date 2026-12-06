//! ADR-0040 §3.4's remaining tools (step 12): `session_turns`, `world`
//! and `memory_recall` (Read), and the Draft tools `draft_watch`,
//! `draft_reminder` and `remember`, which only fill the existing confirm
//! cards (§3.3): nothing is written until the user's click runs the
//! existing command. A draft's words come from the user's own messages
//! and its record from an issued handle, never from what a tool returned.

use serde::Deserialize;

use super::{handle_shape, records_of_refs};
use crate::features::ai::tools::{
    ConfirmDraft, Cost, RefKind, Row, StepLine, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool,
    given, line_quote, shape, within,
};
use crate::features::bot::dto::BotRowKind;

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
        let issued = super::on_device_ref(
            cx,
            &args.handle,
            RefKind::Session,
            ("ref", "must be a session's handle"),
        )?;
        let world = cx.reads.world()?;
        let row = super::row_now(&world.sessions, &issued, BotRowKind::Session);
        let line = StepLine {
            key: "read_turns",
            args: vec![line_quote(&issued.name)],
        };
        let last = usize::try_from(args.last).unwrap_or(6);
        let Some(turns) = cx.reads.session_turns(&issued.id, last, cx.last_messages)? else {
            return Ok(super::quoted_output(
                row,
                Vec::new(),
                vec!["- This session's turns aren't on this computer.".to_owned()],
                Vec::new(),
                line,
            ));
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
            let by = if turn.speaker == "user" {
                "user"
            } else {
                "agent"
            };
            quoted.extend(super::quote(&text, by, TURN_WORDS, &mut removed));
        }
        Ok(super::quoted_output(row, quoted, facts, removed, line))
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
        let found = rows.len();
        let rows = within_result(rows, RECALL.result_tokens);
        Ok(ToolOutput {
            total: u32::try_from(found).unwrap_or(u32::MAX),
            more: rows.len() < found,
            rows,
            line: StepLine {
                key: "read_memory",
                args: vec![line_quote(&args.query)],
            },
            ..ToolOutput::default()
        })
    }
}

/// The tokens a record's line takes beside its words (its handle, kind,
/// quotes and time: `r3: memory “…”, 2 days ago`).
const ROW_LINE_TOKENS: u32 = 14;

/// AJ-E3819 R4: the first rows (at most a page) whose lines fit `tokens`,
/// the tool's result size (ADR-0040 §3.4), and always the first: a
/// memory is at most 280 characters, so a page of long ones would be
/// about three times `memory_recall`'s 250.
pub(super) fn within_result(rows: Vec<Row>, tokens: u32) -> Vec<Row> {
    let mut used = 0u32;
    let mut kept = Vec::new();
    for row in rows.into_iter().take(super::PAGE) {
        let cost = crate::features::ai::run::estimate(&row.title) + ROW_LINE_TOKENS;
        if !kept.is_empty() && used + cost > tokens {
            break;
        }
        used += cost;
        kept.push(row);
    }
    kept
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
            "- Here it is, so you can check it. Nothing happens until you confirm it.".to_owned(),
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

/// `remember` (0.5.6, the coordinator's ruling): the user asked Bot to
/// keep something in mind ("remember …", "note that …", "don't forget
/// …"); kept through the memory write gate when the turn is kept, so the
/// answer says what was kept. Never a key or password (a masked span is
/// refused), never words the user didn't say.
pub struct Remember;

const REMEMBER: ToolSpec = ToolSpec::draft(
    "remember",
    "Keep something in mind because the user asked you to (remember, note, keep in mind, don't forget). Use their exact words; say in your answer what you kept.",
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

/// What the secret pass leaves in place of a key or password.
const MASKED: &str = "\u{2022}\u{2022}\u{2022}";

impl TypedTool for Remember {
    type Args = RememberArgs;

    fn spec(&self) -> &ToolSpec {
        &REMEMBER
    }

    fn run(&self, args: RememberArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        if args.text.contains(MASKED) {
            return Err(ToolError::Refused("a key or password is never kept"));
        }
        if !from_the_user(&args.text, cx) {
            return Err(ToolError::Refused("the words aren't the user's"));
        }
        let about = given(&args.about)
            .map(|h| cx.resolve(h).cloned())
            .transpose()?;
        let text: String = args.text.trim().chars().take(300).collect();
        Ok(kept_out(
            ConfirmDraft::Remember {
                text: text.clone(),
                about,
            },
            "remembered",
            format!(
                "- Kept in Bot's memory when this answer is shown: \u{201c}{text}\u{201d}. Say so in your answer."
            ),
            &text,
        ))
    }
}

/// `forget`'s arguments.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ForgetArgs {
    /// A memory row's handle (from `world`).
    #[serde(rename = "ref")]
    pub handle: String,
}

/// `forget` (0.5.6): the user asked Bot to forget something it was told;
/// the memory (found with `world` first) is forgotten, every version, when
/// the turn is kept, and the answer says which one.
pub struct Forget;

const FORGET: ToolSpec = ToolSpec::draft(
    "forget",
    "Forget a memory because the user asked you to. Find it with world first, then pass its handle; say in your answer what you forgot.",
    || {
        shape::object(
            "Forget",
            &[("ref", "The memory's handle, from world.", handle_shape())],
        )
    },
);

impl TypedTool for Forget {
    type Args = ForgetArgs;

    fn spec(&self) -> &ToolSpec {
        &FORGET
    }

    fn run(&self, args: ForgetArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let handle = args.handle.trim();
        let issued = cx.resolve(handle)?;
        let key = cx
            .refs
            .row(handle)
            .and_then(|row| row.memory_key.clone())
            .filter(|key| {
                issued.kind == crate::features::ai::tools::RefKind::Memory
                    && crate::features::bot::memory::forgettable(key)
            })
            .ok_or(ToolError::BadArgs {
                field: "ref".to_owned(),
                why: "isn't a memory the user gave",
            })?;
        let text = issued.name.clone();
        Ok(kept_out(
            ConfirmDraft::Forget {
                key,
                text: text.clone(),
            },
            "forgot",
            format!(
                "- Forgotten when this answer is shown: \u{201c}{text}\u{201d}. Say so in your answer."
            ),
            &text,
        ))
    }
}

fn kept_out(card: ConfirmDraft, key: &'static str, fact: String, name: &str) -> ToolOutput {
    ToolOutput {
        draft: Some(card),
        facts: vec![fact],
        line: StepLine {
            key,
            args: vec![line_quote(name)],
        },
        ..ToolOutput::default()
    }
}
