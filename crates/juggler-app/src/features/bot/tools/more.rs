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
            // The feed names the user's turns "you" (the conversation
            // feed's word); "user" is kept for older briefs.
            let mine = matches!(turn.speaker.as_str(), "you" | "user");
            facts.push(format!(
                "- {} turn{calls}",
                if mine { "a user" } else { "an agent" }
            ));
            if !cx.last_messages {
                continue;
            }
            let mut text = turn.words.clone();
            if !turn.steps.is_empty() {
                text.push_str(" Steps: ");
                text.push_str(&turn.steps.join("; "));
            }
            // Must 38: the user's own prompt was quoted as the agent's
            // words, and Bot said login-flow "asks to fix the session
            // refresh".
            let by = if mine { "user" } else { "agent" };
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

/// The most lines `world` returns.
const WORLD_LINES: usize = 8;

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
        // 0.5.9 (AJ-E3872, the misses audit 214 and 221): each node's facts
        // as its kind resolves them, every record a line names issued (in
        // the rows) and cited by the handle the loop gives it.
        // Bot v3 (the control run's dog case): the words by meaning too,
        // so a note the user told ("my dog is called Biscuit") answers
        // "dog's name".
        let vector = cx
            .embed
            .filter(|_| !args.query.trim().is_empty())
            .and_then(|embed| embed(&args.query));
        let lines = cx
            .reads
            .world_meant(&args.query, &about, vector.as_deref())?;
        let mut rows = about;
        for (_, named) in lines.iter().take(WORLD_LINES) {
            for row in named {
                if !rows.iter().any(|r| r.kind == row.kind && r.id == row.id) {
                    rows.push(row.clone());
                }
            }
        }
        let handles = cx.refs.would_issue(&rows);
        let mut removed = Vec::new();
        let facts = lines
            .iter()
            .take(WORLD_LINES)
            .map(|(line, named)| {
                let theirs: Vec<String> = named
                    .iter()
                    .filter_map(|row| {
                        rows.iter()
                            .position(|r| r.kind == row.kind && r.id == row.id)
                            .and_then(|at| handles.get(at).cloned())
                    })
                    .collect();
                let cited = crate::features::ai::world::resolve::cite(line, named, &theirs);
                let guarded = crate::features::bot::guard::guard_name(&cited);
                removed.extend(guarded.removed);
                format!("- {}", guarded.cleaned)
            })
            .collect();
        Ok(ToolOutput {
            rows,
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
/// 0.5.6: the model's rephrasing of the user's words ("You review pull
/// requests on Fridays" for "don't forget I review pull requests on
/// Fridays"): every word but the pronouns and small words is one the
/// user said, so nothing a result planted is kept.
fn words_from_the_user(text: &str, cx: &ToolCx<'_>) -> bool {
    const SMALL: [&str; 9] = [
        "you", "your", "you're", "yours", "are", "that", "the", "and", "was",
    ];
    let said: std::collections::HashSet<String> = cx
        .user_words
        .iter()
        .flat_map(|said| words_of(said))
        .collect();
    let wanted: Vec<String> = words_of(text)
        .into_iter()
        .filter(|w| w.chars().count() > 2 && !SMALL.contains(&w.as_str()))
        .collect();
    !wanted.is_empty() && wanted.iter().all(|w| said.contains(w))
}

/// Whether `text` is the user's whole latest message and that message
/// asks nothing kept (the real-install check: "what needs me" was kept as
/// a memory). The model passes the whole message ("keep in mind that I
/// like short answers", the tool asks for their exact words), so the
/// message's own keeping words decide; checked in English only, the
/// language the keeping words are known in (gate runs 55 and 56: a rule
/// on the whole message alone refused every real request).
fn is_the_whole_message(text: &str, cx: &ToolCx<'_>) -> bool {
    let Some(latest) = cx.user_words.last() else {
        return false;
    };
    if crate::features::bot::question::language(latest) != crate::features::bot::dto::BotLang::En
        || crate::features::bot::memory::asks_to_keep(latest)
    {
        return false;
    }
    let kept: std::collections::HashSet<String> = words_of(text).into_iter().collect();
    let said: Vec<String> = words_of(latest)
        .into_iter()
        .filter(|w| w.chars().count() > 2)
        .collect();
    !said.is_empty() && said.iter().all(|w| kept.contains(w))
}

fn words_of(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '\u{2019}'))
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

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
    /// The session's or Account's handle.
    pub target: String,
    /// What to watch for, in the user's words.
    pub condition: String,
    /// 0.5.11 (no keyword routing): the condition as the Watches catalogue
    /// codes it (`finishes`, `stuck`, `runway_below`, …), or `none`.
    pub code: String,
    /// Its amount, when the code takes one: minutes (`stuck`, `idle_for`)
    /// or a percent (`runway_below`); 0 for none.
    pub amount: u32,
}

/// Every condition code `draft_watch` takes, `none` first: the shipped
/// closed set's ([`crate::features::watches::conditions::SHIPPED`]).
#[must_use]
pub fn watch_codes() -> Vec<&'static str> {
    std::iter::once("none")
        .chain(
            crate::features::watches::conditions::SHIPPED
                .iter()
                .map(|rule| rule.about().code),
        )
        .collect()
}

/// The condition `code` and `amount` give on `target`, checked against
/// the closed set ([`crate::features::watches::model::Condition::check`]):
/// none for `none` or blank.
///
/// # Errors
///
/// A code not in the set, not offered on that kind of record, or an
/// amount out of its bounds.
pub fn watch_condition(
    code: &str,
    amount: u32,
    target: RefKind,
) -> Result<Option<crate::features::watches::model::Condition>, ToolError> {
    use crate::features::watches::conditions::{ParamKind, Registry};
    use crate::features::watches::model::{Condition, Param, TargetKind};
    let Some(code) = chosen(code) else {
        return Ok(None);
    };
    let registry = Registry::shipped();
    let bad = |why| ToolError::BadArgs {
        field: "code".to_owned(),
        why,
    };
    let rule = registry
        .get(code)
        .ok_or_else(|| bad("one of the condition codes, or none"))?;
    let param = match (rule.param().map(|p| p.kind), amount) {
        (_, 0) => None,
        (Some(ParamKind::Minutes { .. }), n) => Some(Param::Minutes(n)),
        (Some(ParamKind::Percent { .. }), n) => {
            Some(Param::Percent(u8::try_from(n).unwrap_or(u8::MAX)))
        }
        _ => return Err(bad("takes no amount: pass 0")),
    };
    let kind = if target == RefKind::Account {
        TargetKind::Account
    } else {
        TargetKind::Session
    };
    let condition = Condition {
        code: rule.about().code.to_owned(),
        param,
    };
    condition
        .check(&registry, &[kind])
        .map_err(|_| bad("isn't offered on that record, or its amount is out of bounds"))?;
    Ok(Some(condition))
}

/// `draft_watch`: the Watches confirm card for an issued session or
/// (0.5.7, class H: "remind me when it's back" about an Account out of
/// usage) Account, as the Watches card itself offers both.
pub struct DraftWatch;

const WATCH: ToolSpec = ToolSpec::draft(
    "draft_watch",
    "Offer the user a watch on a session or account (they confirm it); the condition in their own words.",
    || {
        shape::object(
            "DraftWatch",
            &[
                (
                    "target",
                    "The session's or account's handle.",
                    handle_shape(),
                ),
                (
                    "condition",
                    "What to watch for, in the user's words.",
                    shape::text(),
                ),
                (
                    "code",
                    "The condition's code, or none.",
                    shape::one_of("WatchCode", &watch_codes()),
                ),
                (
                    "amount",
                    "Minutes or a percent the code takes, else 0.",
                    shape::integer(0, 480),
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
        let target = cx.resolve(&args.target)?;
        if !matches!(target.kind, RefKind::Session | RefKind::Account) {
            return Err(ToolError::BadArgs {
                field: "target".to_owned(),
                why: "must be a session's or an account's handle",
            });
        }
        if !from_the_user(&args.condition, cx) {
            return Err(ToolError::Refused("the condition isn't the user's words"));
        }
        let chosen = watch_condition(&args.code, args.amount, target.kind)?;
        let name = target.name.clone();
        Ok(draft_out(
            ConfirmDraft::Watch {
                target,
                condition: args.condition.trim().to_owned(),
                chosen,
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
        let about = given(&args.about).map(|h| cx.resolve(h)).transpose()?;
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
    /// A record's handle it is about (blank, or one no result gave:
    /// none; the 0.5.6 gate: Apple's model put a sentence here, and a
    /// stray link never costs the user what they asked Bot to keep).
    pub about: String,
    /// 0.5.9 (AJ-E3873): `name` when `text` is the name the user asks to
    /// be called ("my name is Sam", "call me Sam"). 0.5.11: `alias` (their
    /// name for the record in `about`), `focus` (the record in `about`
    /// matters most) or `note`; `none` (or blank) for anything else.
    pub kind: String,
    /// 0.5.9: the BCP-47 tag of the language the user wants Bot's answers
    /// and reports in (`de`, `en`, `de-AT`), filled by the model only when
    /// they say so; `none` (or blank) for anything else (kept under its
    /// one key). Apple's schema makes every field required, so "nothing"
    /// is a value the model can choose (`chosen`).
    pub reply_language: String,
}

/// `remember` (0.5.6, the coordinator's ruling): the user asked Bot to
/// keep something in mind ("remember …", "note that …", "don't forget
/// …"); kept through the memory write gate when the turn is kept, so the
/// answer says what was kept. Never a key or password (a masked span is
/// refused), never words the user didn't say.
pub struct Remember;

/// 0.5.9 (the coordinator's ruling, row 30: Apple's schema makes every
/// field required, and "thx" was kept as "answer in English" from
/// `reply_language: "en"`): what the model writes for "nothing" in a
/// field. Only a real value is stored.
const NOTHING: [&str; 6] = ["none", "no", "n/a", "null", "-", "blank"];

/// A field's value, `None` when the model chose nothing (blank, or one of
/// [`NOTHING`]).
fn chosen(text: &str) -> Option<&str> {
    given(text).filter(|t| !NOTHING.iter().any(|n| t.eq_ignore_ascii_case(n)))
}

const REMEMBER: ToolSpec = ToolSpec::draft(
    "remember",
    "The user says something about themselves (name, how they like answers or work) or asks you to remember something: call it first with their exact words, then say what you kept. kind=name only for their name. reply_language only if they named the answers' language. Name and language: two calls.",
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
                (
                    "kind",
                    "name: text is only their name; alias: text is their name for the record in about; focus: the record in about matters most; note: anything else; or none.",
                    shape::one_of("Kind", &["none", "name", "alias", "focus", "note"]),
                ),
                (
                    "reply_language",
                    "none, unless the user said which language you should answer or write reports in: then that language's BCP-47 tag (de, en, de-AT).",
                    shape::text(),
                ),
            ],
        )
    },
);

/// The message asks to forget something ("forget that …", "stop
/// remembering …", "delete the memory …").
fn asks_to_forget(text: &str) -> bool {
    let lower = text.trim().to_lowercase();
    [
        "forget ",
        "stop remembering",
        "don't remember",
        "do not remember",
        "delete the memory",
        "remove the memory",
        "unremember",
    ]
    .iter()
    .any(|lead| lower.starts_with(lead))
}

/// 0.5.9 (AJ-E3873): `message` is about the user's records: it names a
/// kind of record, or it is about what needs them (the needs section's own
/// description, ranked as the smart context ranks it).
fn about_records(message: &str) -> bool {
    use crate::features::bot::seed;
    !crate::features::ai::kinds::asked(&crate::features::bot::check::words(message)).is_empty()
        || seed::seeded_by(
            &crate::features::bot::tools::count::NEEDS_SECTION,
            message,
            seed::Here::default(),
            None,
        )
        .is_some()
}

/// 0.5.9 (AJ-E3873): the name the user asks to be called, kept under its
/// one key ([`crate::features::bot::memory::NAME_KEY`]): their own word,
/// a short label, never a sentence; said back warmly.
fn kept_name(text: &str, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
    // The structured field is the name itself (kind name); never parsed
    // out of a sentence.
    let name = text
        .trim()
        .trim_end_matches(['.', '!'])
        .trim_matches(['"', '\u{201c}', '\u{201d}'])
        .trim();
    // 0.5.10 (AJ-E3888, the setup walk on this computer's model: Bot asked
    // what to call them, the user said "Sam", the model passed "My name is
    // Sam" and was refused): a bare answer of a word or two that the
    // model's text holds whole is the name, the user's own words.
    let name = cx
        .user_words
        .last()
        .map(|l| l.trim().trim_end_matches(['.', '!']).trim())
        .filter(|l| !l.is_empty() && l.split_whitespace().count() <= 2 && !from_the_user(name, cx))
        .filter(|l| {
            let spaced = |s: &str| {
                format!(
                    " {} ",
                    s.to_lowercase()
                        .split(|c: char| !c.is_alphanumeric())
                        .filter(|w| !w.is_empty())
                        .collect::<Vec<_>>()
                        .join(" ")
                )
            };
            spaced(name).contains(&spaced(l))
        })
        .unwrap_or(name);
    if name.is_empty()
        || name.split_whitespace().count() > 4
        || name.contains(['?', ','])
        || juggler_core::storage::memory::SettingLabel::new(name).is_none()
    {
        return Err(ToolError::Refused(
            "kind name takes only the name itself, a word or two: call remember again with just it",
        ));
    }
    if !from_the_user(name, cx) {
        return Err(ToolError::Refused("the name isn't one the user said"));
    }
    // 0.5.9 (must 65 on the real engine: the model passed "My name is
    // Rosa" whole): the user's whole message of three words or more is the
    // sentence that gives the name, not the name; in any language, by its
    // shape alone.
    let bare = |s: &str| {
        s.split_whitespace()
            .map(|w| {
                w.trim_matches(|c: char| !c.is_alphanumeric())
                    .to_lowercase()
            })
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
    };
    if cx
        .user_words
        .last()
        .is_some_and(|latest| bare(latest).len() >= 3 && bare(latest) == bare(name))
    {
        return Err(ToolError::Refused(
            "text is their whole sentence: call remember again with only the name they gave, such as Rosa",
        ));
    }
    let text = crate::features::bot::memory::name_fact(name);
    Ok(kept_out(
        ConfirmDraft::Remember {
            text: text.clone(),
            about: None,
            name: Some(name.to_owned()),
            reply_language: None,
            slot: None,
        },
        "remembered",
        format!(
            "- Kept: their name is {name}. Answer in one warm sentence, such as: Nice to meet you, {name}; I'll call you {name} from now on."
        ),
        &text,
    ))
}

/// 0.5.9 (the coordinator's ruling: the model reads which language the
/// user wants, code never parses it from words): the language the user
/// asked Bot to answer and write reports in, kept under its one key
/// ([`crate::features::bot::memory::LANG_KEY`]) from the structured
/// `reply_language`, a BCP-47 tag; `text` holds the user's words that
/// said it.
fn kept_lang(raw: &str, text: &str, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
    let Some(tag) = crate::features::bot::memory::lang_tag(raw) else {
        return Err(ToolError::Refused(
            "reply_language takes only a BCP-47 language tag, such as de, en or de-AT: call remember again with the tag, or none",
        ));
    };
    if !from_the_user(text, cx) && !words_from_the_user(text, cx) {
        return Err(ToolError::Refused(
            "pass in text the user's words that say which language they want",
        ));
    }
    let fact = crate::features::bot::memory::lang_fact(&tag);
    let language = crate::features::bot::memory::lang_name(&tag);
    Ok(kept_out(
        ConfirmDraft::Remember {
            text: fact.clone(),
            about: None,
            name: None,
            reply_language: Some(tag),
            slot: None,
        },
        "remembered",
        format!(
            "- Kept: they want your answers and reports in {language}. Answer in one sentence, such as: Got it, I'll answer you and write your reports in {language} from now on."
        ),
        &fact,
    ))
}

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
        // 0.5.9 (must 65 on the real engine: "My name is Rosa" came as
        // kind name with reply_language "en", since Apple's schema fills
        // every field; refusing both left the name unkept): the model's own
        // kind says what the call keeps. A name call keeps the name, and
        // its language field is not read.
        if chosen(&args.kind).is_some_and(|kind| kind.eq_ignore_ascii_case("name")) {
            return kept_name(&args.text, cx);
        }
        if let Some(tag) = chosen(&args.reply_language) {
            return kept_lang(tag, &args.text, cx);
        }
        if !from_the_user(&args.text, cx) && !words_from_the_user(&args.text, cx) {
            return Err(ToolError::Refused("the words aren't the user's"));
        }
        // 0.5.9 (AJ-E3873, the coordinator's review): the model decides
        // what the turn states to keep; this checks only what it passed. A
        // question is never a thing kept: its own words end in "?", or they
        // are the user's whole question repeated. What the model is told
        // to do instead (it narrated "I forgot the words you gave me" after
        // a bare refusal).
        let whole = is_the_whole_message(&args.text, cx);
        if whole && asks_to_forget(&args.text) {
            // 0.5.7 (the bank's "forget that shop matters most", sent to
            // remember): a request to forget is pointed at forget.
            return Err(ToolError::Refused(
                "this asks to forget, not to keep: call forget with the words the user wants forgotten",
            ));
        }
        // The user's whole message repeated is kept only as a statement:
        // never when it asks (its "?"), nor when it is about their records
        // (it names a kind of record, or what needs them, by the same
        // retrieval that seeds the context: "what needs me", the
        // real-install check).
        let asked = cx
            .user_words
            .last()
            .is_some_and(|latest| latest.trim_end().ends_with('?') || about_records(latest));
        if args.text.trim().is_empty() || args.text.trim_end().ends_with('?') || (whole && asked) {
            return Err(ToolError::Refused(
                "a question isn't a thing to keep: pass the statement the user made, in their words, or answer the question from what you were given and say nothing about remembering",
            ));
        }
        let about = chosen(&args.about).and_then(|h| cx.resolve(h).ok());
        // 0.5.11 (no keyword routing): the model's own kind of memory; an
        // alias or a focus needs the record it is about.
        let slot = chosen(&args.kind)
            .map(str::to_lowercase)
            .filter(|k| matches!(k.as_str(), "alias" | "focus" | "note"));
        if slot.as_deref().is_some_and(|k| k != "note") && about.is_none() {
            return Err(ToolError::Refused(
                "kind alias or focus needs about: the handle of the record it is about",
            ));
        }
        // The fact, in Bot's words to the user: "keep in mind that I like
        // short answers" keeps "You like short answers"; an alias is kept
        // as the user said it.
        let world = cx.reads.world()?;
        let fact = if slot.as_deref() == Some("alias") {
            args.text.trim().to_owned()
        } else {
            crate::features::bot::memory::fact_of(&world, &args.text)
        };
        let text: String = fact.chars().take(300).collect();
        Ok(kept_out(
            ConfirmDraft::Remember {
                text: text.clone(),
                about,
                name: None,
                reply_language: None,
                slot,
            },
            "remembered",
            // 0.5.7 (control run, must 19: "I'll remember that call blog-rss
            // the feed thing"): the kept words after a colon, never "that".
            format!(
                "- Kept: \u{201c}{text}\u{201d}. Answer in one sentence, such as: Got it, I'll remember: {}.",
                lowered(&text)
            ),
            &text,
        ))
    }
}

/// `forget`'s arguments: the memory's handle when a result gave one, else
/// the user's words about it.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ForgetArgs {
    /// A memory row's handle (from a result), or blank.
    #[serde(rename = "ref")]
    pub handle: String,
    /// The user's words about the memory ("that I like short answers").
    pub words: String,
}

/// `forget` (0.5.6): the user asked Bot to forget something it was told;
/// the memory (by its handle, or the one of the user's own that best
/// matches their words) is forgotten, every version, when the turn is
/// kept, and the answer says which one.
pub struct Forget;

const FORGET: ToolSpec = ToolSpec::draft(
    "forget",
    "The user asks you to forget something they told you: pass their words or its handle, then say what you forgot. \"Don't forget\" is remember.",
    || {
        shape::object(
            "Forget",
            &[
                ("words", "The user's words about the memory.", shape::text()),
                ("ref", "The memory's handle, or blank.", handle_shape()),
            ],
        )
    },
);

impl TypedTool for Forget {
    type Args = ForgetArgs;

    fn spec(&self) -> &ToolSpec {
        &FORGET
    }

    fn run(&self, args: ForgetArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let by_handle = given(&args.handle).and_then(|handle| {
            let issued = cx.resolve(handle).ok()?;
            let key = cx.refs.row(handle)?.memory_key.clone()?;
            (issued.kind == crate::features::ai::tools::RefKind::Memory
                && crate::features::bot::memory::forgettable(&key))
            .then(|| (key, issued.name.clone()))
        });
        let (key, text) = match by_handle {
            Some(found) => found,
            None => found_memory(&args, cx)?.ok_or(ToolError::Refused(FORGET_NONE))?,
        };
        Ok(kept_out(
            ConfirmDraft::Forget {
                key,
                text: text.clone(),
            },
            "forgot",
            format!(
                "- Forgotten: \u{201c}{text}\u{201d}. Answer in one sentence, such as: Done, I've forgotten about {}.",
                lowered(&text)
            ),
            &text,
        ))
    }
}

/// `forget`'s refusal when nothing matches: it also says what "don't
/// forget" asks (the gate: the model took it for forget).
pub(super) const FORGET_NONE: &str = "no memory the user gave matches those words; \"don't forget X\" asks you to keep X: call remember with their words";

/// The memory `forget` means when no handle named one: by the user's
/// words, else by the name passed as a handle ("blog-rss"), else, when
/// the words only point ("forget that"), by what the user said before,
/// newest first. 0.5.7 (P3 run, must 19: "forget that", right after
/// "remember: call blog-rss the feed thing", was refused: the model
/// passed the session's name, and "forget that" shares no word with it).
fn found_memory(args: &ForgetArgs, cx: &ToolCx<'_>) -> Result<Option<(String, String)>, ToolError> {
    if let Some(found) = best_memory(&args.words, cx)? {
        return Ok(Some(found));
    }
    if let Some(name) = given(&args.handle)
        && let Some(found) = best_memory(name, cx)?
    {
        return Ok(Some(found));
    }
    if !only_points(&args.words) {
        return Ok(None);
    }
    for said in cx.user_words.iter().rev().skip(1) {
        if let Some(found) = best_memory(said, cx)? {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

/// Whether a request to forget names nothing of its own ("forget that",
/// "please forget it").
fn only_points(words: &str) -> bool {
    const POINTING: [&str; 14] = [
        "forget",
        "remove",
        "stop",
        "remembering",
        "that",
        "this",
        "it",
        "those",
        "these",
        "them",
        "please",
        "the",
        "last",
        "one",
    ];
    words
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty())
        .all(|w| POINTING.contains(&w.to_lowercase().as_str()))
}

/// The user's own memory (key and words) sharing the most words with
/// `words` (the first read on a tie); `None` when none shares one.
fn best_memory(words: &str, cx: &ToolCx<'_>) -> Result<Option<(String, String)>, ToolError> {
    // 0.5.7 (the ablation run: "forget that" after "remember: call blog-rss
    // the feed thing" forgot "the stripe one", sharing "the"): whole
    // words, and none of the little ones every note has.
    const LITTLE: [&str; 12] = [
        "the", "and", "for", "that", "this", "with", "you", "your", "call", "remember", "forget",
        "about",
    ];
    let wanted: Vec<String> = words
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|w| w.chars().count() > 2 && !LITTLE.contains(&w.as_str()))
        .collect();
    if wanted.is_empty() {
        return Ok(None);
    }
    let mut best: Option<(usize, String, String)> = None;
    for row in cx.reads.memories(words)? {
        let Some(key) = row.memory_key.clone() else {
            continue;
        };
        if !crate::features::bot::memory::forgettable(&key) {
            continue;
        }
        let title: Vec<String> = row
            .title
            .split(|c: char| !c.is_alphanumeric())
            .map(str::to_lowercase)
            .collect();
        let shared = wanted.iter().filter(|w| title.contains(w)).count();
        if shared > 0 && best.as_ref().is_none_or(|(most, ..)| shared > *most) {
            best = Some((shared, key, row.title.clone()));
        }
    }
    Ok(best.map(|(_, key, text)| (key, text)))
}

/// `text` with its first letter lowered, to follow "that" in a sentence
/// (a word in capitals, "API", stays as it is).
fn lowered(text: &str) -> String {
    let mut chars = text.chars();
    match (chars.next(), chars.clone().next()) {
        (Some(first), Some(second)) if !second.is_uppercase() => {
            first.to_lowercase().chain(chars).collect()
        }
        _ => text.to_owned(),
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
