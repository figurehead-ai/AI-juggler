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
use crate::features::bot::memory::Slot;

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

/// 0.5.11 (no keyword routing): whether `text` is a question: it ends in
/// "?", or it is the user's latest message whole and that ends in "?" (a
/// question repeated without its mark: "what needs me", the real-install
/// check). Its shape only, in any language; never its words.
fn is_a_question(text: &str, cx: &ToolCx<'_>) -> bool {
    let plain = |t: &str| words_of(t).join(" ");
    text.trim_end().ends_with('?')
        || cx.user_words.last().is_some_and(|latest| {
            latest.trim_end().ends_with('?')
                && !plain(text).is_empty()
                && plain(text) == plain(latest)
        })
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

/// What an act tool's act is said with, per language code, beside its
/// definition (bot-v3 §3.6): a first-person sentence saying it done
/// ("I've set a watch") while the tool didn't run is a false claim the
/// user would act on, and a will-do of it ("I'll remember") a note.
#[derive(Clone, Copy, Debug)]
pub struct ActWords {
    /// The tool's name.
    pub tool: &'static str,
    /// Its act said done.
    pub done: &'static [(&'static str, &'static [&'static str])],
    /// Its act said to come.
    pub will: &'static [(&'static str, &'static [&'static str])],
    /// A given line can hold the state it leaves (a kept memory is in
    /// `<user>`); a forgotten one, a watch or a reminder is held by none.
    pub held_by_record: bool,
}

impl ActWords {
    /// Its done words in `lang`, then English.
    #[must_use]
    pub fn done_in(&self, lang: &str) -> Vec<&'static str> {
        Self::words_in(self.done, lang)
    }

    /// Its will words in `lang`, then English.
    #[must_use]
    pub fn will_in(&self, lang: &str) -> Vec<&'static str> {
        Self::words_in(self.will, lang)
    }

    fn words_in(
        list: &'static [(&'static str, &'static [&'static str])],
        lang: &str,
    ) -> Vec<&'static str> {
        let mut out: Vec<&'static str> = Vec::new();
        for want in if lang == "en" {
            vec!["en"]
        } else {
            vec![lang, "en"]
        } {
            for (code, words) in list {
                if *code == want {
                    out.extend(words.iter().copied());
                }
            }
        }
        out
    }
}

/// Every act tool's words.
pub const ACTS: [&ActWords; 4] = [&REMEMBER_ACT, &FORGET_ACT, &WATCH_ACT, &REMINDER_ACT];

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

/// `draft_watch`'s act, said.
pub const WATCH_ACT: ActWords = ActWords {
    tool: WATCH.name,
    done: &[
        ("en", &["created a watch", "set a watch", "set up a watch"]),
        ("de", &["beobachtung erstellt"]),
    ],
    will: &[(
        "en",
        &["create a watch", "set a watch", "set up a watch", "watch"],
    )],
    held_by_record: false,
};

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

/// `draft_reminder`'s act, said.
pub const REMINDER_ACT: ActWords = ActWords {
    tool: REMINDER.name,
    done: &[
        (
            "en",
            &["created a reminder", "set a reminder", "set up a reminder"],
        ),
        ("de", &["erinnerung erstellt"]),
    ],
    will: &[(
        "en",
        &[
            "create a reminder",
            "set a reminder",
            "set up a reminder",
            "remind you",
        ],
    )],
    held_by_record: false,
};

/// `remember`'s act, said.
pub const REMEMBER_ACT: ActWords = ActWords {
    tool: REMEMBER.name,
    done: &[
        ("en", &["kept", "noted", "remembered", "saved", "stored"]),
        ("de", &["gemerkt", "notiert", "gespeichert", "behalten"]),
    ],
    will: &[
        ("en", &["remember", "keep", "note"]),
        ("de", &["merken", "behalten"]),
    ],
    held_by_record: true,
};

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

/// `remember`'s kinds: none, the user's name, and each kind of memory
/// ([`Slot`]).
const REMEMBER_KINDS: [&str; 5] = [
    NOTHING[0],
    "name",
    Slot::Alias.word(),
    Slot::Focus.word(),
    Slot::Note.word(),
];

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
                    shape::one_of("Kind", &REMEMBER_KINDS),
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

/// `remember`'s refusal of kind name for words about a record: kind name
/// is the user's own name; their name for a record is kind alias (0.5.11).
pub(super) const NAME_OF_A_RECORD: &str = "kind name is only the user's own name; their name for the record in about is kind alias: call remember again with kind alias, about its handle and text their words";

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
            // 0.5.11 (the gate, must 18 and 19 on Apple's model: "remember:
            // call blog-rss the feed thing" came as kind name, about
            // blog-rss, was told only that a name is a word or two, and
            // nothing was kept): a name refused while `about` names a
            // record is said to be that record's alias.
            return kept_name(&args.text, cx).map_err(|refused| {
                if chosen(&args.about).is_some_and(|h| cx.resolve(h).is_ok()) {
                    ToolError::Refused(NAME_OF_A_RECORD)
                } else {
                    refused
                }
            });
        }
        if let Some(tag) = chosen(&args.reply_language) {
            return kept_lang(tag, &args.text, cx);
        }
        if !from_the_user(&args.text, cx) && !words_from_the_user(&args.text, cx) {
            return Err(ToolError::Refused("the words aren't the user's"));
        }
        // 0.5.9 (AJ-E3873, the coordinator's review): the model decides
        // what the turn states to keep; this checks only what it passed. A
        // question is never a thing kept (its shape: [`is_a_question`]).
        // What the model is told to do instead (it narrated "I forgot the
        // words you gave me" after a bare refusal). 0.5.11 (no keyword
        // routing): no word decides it: forget, a kind of record and the
        // keeping words veto nothing; the model chose `remember`.
        if args.text.trim().is_empty() || is_a_question(&args.text, cx) {
            return Err(ToolError::Refused(
                "a question isn't a thing to keep: pass the statement the user made, in their words, or answer the question from what you were given and say nothing about remembering",
            ));
        }
        let about = chosen(&args.about).and_then(|h| cx.resolve(h).ok());
        // 0.5.11 (no keyword routing): the model's own kind of memory; an
        // alias or a focus needs the record it is about.
        let slot = chosen(&args.kind).and_then(Slot::of);
        if slot.is_some_and(Slot::needs_about) && about.is_none() {
            return Err(ToolError::Refused(
                "kind alias or focus needs about: the handle of the record it is about",
            ));
        }
        // The fact, in Bot's words to the user: "keep in mind that I like
        // short answers" keeps "You like short answers"; an alias is kept
        // as the user said it.
        let fact = if slot == Some(Slot::Alias) {
            args.text.trim().to_owned()
        } else {
            crate::features::bot::memory::fact_of(&args.text)
        };
        let text: String = fact.chars().take(300).collect();
        Ok(kept_out(
            ConfirmDraft::Remember {
                text: text.clone(),
                about,
                name: None,
                reply_language: None,
                slot: slot.map(|slot| slot.word().to_owned()),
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

/// `forget`'s act, said.
pub const FORGET_ACT: ActWords = ActWords {
    tool: FORGET.name,
    done: &[
        (
            "en",
            &["forgot", "forgotten", "removed", "deleted", "dropped"],
        ),
        ("de", &["vergessen", "gelöscht", "entfernt"]),
    ],
    will: &[
        ("en", &["forget", "remove", "delete"]),
        // 0.5.11: and the imperatives a reply to the card says ("vergiss es").
        (
            "de",
            &["vergessen", "löschen", "vergiss", "lösche", "lösch"],
        ),
    ],
    held_by_record: false,
};

/// `forget` (0.5.6): the user asked Bot to forget something it was told.
/// 0.5.11 (the coordinator's ruling: the released code deleted the best
/// one-word match unasked): nothing goes before the user's yes. A new ask
/// gives a card with the memory in its own words (by its handle, else the
/// user's own memories sharing the most words with theirs, at most three,
/// best first); the user's yes, on the card or in their next message
/// (the model calls `forget` again and their own words agree), forgets
/// it, every version, when that turn is kept.
pub struct Forget;

pub(crate) const FORGET: ToolSpec = ToolSpec::draft(
    "forget",
    "The user asks you to forget something they told you: pass their words or its handle. The app then shows them a card to confirm. \"Don't forget\" is remember.",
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
        let open = cx.reads.asked_forget();
        if open.is_empty() {
            return new_ask(&args, cx);
        }
        answered(&args, &open, cx)
    }
}

/// A new ask: the card with the memories the user's words or handle mean.
fn new_ask(args: &ForgetArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
    let found = match by_handle(args, cx) {
        Some(memory) => Found {
            choices: vec![memory],
            more: 0,
        },
        None => found_memories(args, cx)?,
    };
    if found.choices.is_empty() {
        return Err(none_found(cx));
    }
    Ok(asked(&found, None))
}

const ASKED_FORGET: &str = "asked_forget";
const KEPT_MEMORY: &str = "kept_memory";
const OTHER_ASK: &str = "forget_other_ask";

/// The memories a forget might mean (key and words, best first) and how
/// many more matched than the card shows.
struct Found {
    choices: Vec<(String, String)>,
    more: usize,
}

/// The memory a handle names, when it is one of the user's own.
fn by_handle(args: &ForgetArgs, cx: &ToolCx<'_>) -> Option<(String, String)> {
    let handle = given(&args.handle)?;
    let issued = cx.resolve(handle).ok()?;
    let key = cx.refs.row(handle)?.memory_key.clone()?;
    (issued.kind == crate::features::ai::tools::RefKind::Memory
        && crate::features::bot::memory::forgettable(&key))
    .then(|| (key, issued.name.clone()))
}

/// The card that asks: each memory said back in its own words, how many
/// more there are and where. `again`: why it asks again, in the answer's
/// words. 0.5.11 (the real model's three runs): no "nothing is forgotten
/// until…" (the model said it as "I cannot forget …"), and no "say yes"
/// (a typed yes gets no call on the real model yet): the card is the way.
fn asked(found: &Found, again: Option<&str>) -> ToolOutput {
    let said: Vec<String> = found
        .choices
        .iter()
        .map(|(_, text)| format!("\u{201c}{text}\u{201d}"))
        .collect();
    let first = said.first().cloned().unwrap_or_default();
    let more = match found.more {
        0 => String::new(),
        n => format!(" ({n} more like it are in What Bot remembers)"),
    };
    let fact = match (said.len(), again) {
        (_, Some(why)) => format!(
            "- Asked again on the card: {}{more}. Answer in one sentence: {why}",
            said.join(", ")
        ),
        (1, None) => format!(
            "- Asked on a card: forget {first}?{more} Answer in one sentence, such as: Forget {first}? Choose on the card."
        ),
        _ => format!(
            "- Asked on a card which to forget: {}{more}. Answer in one sentence, such as: Which one should I forget? Pick it on the card.",
            said.join(", ")
        ),
    };
    ToolOutput {
        draft: Some(ConfirmDraft::ForgetAsk {
            keys: found.choices.iter().map(|(key, _)| key.clone()).collect(),
            more: u32::try_from(found.more).unwrap_or(u32::MAX),
        }),
        facts: vec![fact],
        line: StepLine {
            key: ASKED_FORGET,
            args: found
                .choices
                .iter()
                .map(|(_, text)| line_quote(text))
                .collect(),
        },
        ..ToolOutput::default()
    }
}

/// How many more matched than a forget card shows.
#[must_use]
pub fn forget_more(out: &ToolOutput) -> u32 {
    match &out.draft {
        Some(ConfirmDraft::ForgetAsk { more, .. }) => *more,
        _ => 0,
    }
}

/// The user's message asks something else: nothing forgotten, the card
/// stays open (0.5.11: carried to this turn), and the model answers that.
fn asked_else() -> ToolOutput {
    ToolOutput {
        facts: vec![
            "- Nothing was forgotten: the user's message asks something else, not about the forget card, which stays open. Answer what they asked.".to_owned(),
        ],
        line: StepLine {
            key: OTHER_ASK,
            args: Vec::new(),
        },
        ..ToolOutput::default()
    }
}

/// The user's no to the card: nothing forgotten.
fn kept_back() -> ToolOutput {
    ToolOutput {
        facts: vec![
            "- Nothing was forgotten: the user said to keep it. Answer in one short sentence that it stays.".to_owned(),
        ],
        line: StepLine {
            key: KEPT_MEMORY,
            args: Vec::new(),
        },
        ..ToolOutput::default()
    }
}

/// The user's reply to the card the last answer showed (`open`, its
/// keys). The model called `forget`; the user's own last message decides
/// ([`super::forget_reply`]): a yes forgets the one shown; with several,
/// only their own words pick, one clearly ahead. A no keeps it; forget's
/// verb with words of their own is a new ask; a question or words of
/// their own get their answer; anything else shows the card again.
fn answered(args: &ForgetArgs, open: &[String], cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
    use super::forget_reply::Reply;
    let mut shown = Vec::new();
    for key in open {
        if let Some(text) = cx.reads.memory_text(key)? {
            shown.push((key.clone(), text));
        }
    }
    if shown.is_empty() {
        return Err(none_found(cx));
    }
    let words = card_words(&shown);
    let act = act_words();
    let reply = cx.user_words.last().map_or("", String::as_str);
    let found = |choices: Vec<(String, String)>| Found { choices, more: 0 };
    // 0.5.11 (the coordinator's ruling on the card carried over): after
    // something else was asked, a bare yes may answer Bot's last words, so
    // it shows the card again; the act or the memory's words still decide.
    let bare = !cx.reads.forget_card_fresh() && !super::forget_reply::backed(reply, &words, &act);
    let pick = match super::forget_reply::read(reply, &words, &act) {
        Reply::Declines => return Ok(kept_back()),
        Reply::Asks => return new_ask(args, cx),
        Reply::Elsewhere => return Ok(asked_else()),
        Reply::Agrees if bare => None,
        Reply::Agrees if shown.len() == 1 => shown.first().cloned(),
        Reply::Picks(at) => shown.get(at).cloned(),
        Reply::All => {
            return Ok(asked(
                &found(shown),
                Some("Pick each one on the card: one answer forgets one memory."),
            ));
        }
        Reply::Agrees => {
            return Ok(asked(
                &found(shown),
                Some("Which one should I forget? Pick it on the card."),
            ));
        }
        Reply::Again => None,
    };
    let Some((key, text)) = pick else {
        return Ok(asked(&found(shown), None));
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

/// Each memory's own words and its kind's labels, as the reply reader
/// reads a card.
fn card_words(shown: &[(String, String)]) -> Vec<Vec<String>> {
    shown
        .iter()
        .map(|(key, text)| {
            let mut words = super::forget_reply::words(text);
            words.extend(crate::features::bot::memory::labels_of(key).map(str::to_owned));
            words
        })
        .collect()
}

/// Forget's own verbs, every language.
fn act_words() -> Vec<&'static str> {
    FORGET_ACT
        .will
        .iter()
        .flat_map(|(_, verbs)| verbs.iter().copied())
        .collect()
}

/// 0.5.11: whether the user's `reply` reads as an answer to the open
/// forget card (`shown`: its keys and words): a yes, a no, a pick, or
/// nothing that decides; not a question or words of their own. A card
/// carried past a reply about it still takes a bare yes next.
#[must_use]
pub fn about_card(reply: &str, shown: &[(String, String)]) -> bool {
    !matches!(
        super::forget_reply::read(reply, &card_words(shown), &act_words()),
        super::forget_reply::Reply::Elsewhere | super::forget_reply::Reply::Asks
    )
}

/// 0.5.11: whether `question` answers the open forget card asking for
/// `keys` ([`about_card`], with each memory's words read by key).
#[must_use]
pub fn about_asked(
    reads: &dyn crate::features::ai::tools::reads::Reads,
    question: &str,
    keys: &[String],
) -> bool {
    let shown: Vec<(String, String)> = keys
        .iter()
        .filter_map(|key| Some((key.clone(), reads.memory_text(key).ok().flatten()?)))
        .collect();
    about_card(question, &shown)
}

/// The step-line keys of forget's outcomes that close its card: forgotten
/// and kept (a new ask shows a card of its own).
pub const CLOSES_CARD: [(&str, &str); 2] = [("forgot", "forgotten"), (KEPT_MEMORY, "kept")];

/// `forget`'s refusal when nothing matches: Bot didn't find one (never
/// that nothing like it is kept: "what I like to be called" shares no
/// word with "Your name is …"), where everything is, by the screen's own
/// name, and what "don't forget" asks (the gate: the model took it for
/// forget).
/// 0.5.11 (the coordinator's reading: "don't forget X" asks to keep X):
/// `forget` found nothing, and the user's own message asks not to forget
/// ([`crate::features::bot::search::asks_not_to_forget`]): keep it. The
/// loop ends on its found-nothing line only for [`FORGET_NONE`], so this
/// turn goes on to the model's `remember`.
pub(crate) const FORGET_KEEP: &str = "the user asked you not to forget this, so it is something to keep, not to forget: call remember with their words";

/// The refusal when `forget` found nothing: [`FORGET_KEEP`] when the
/// user's own message asks not to forget, else [`FORGET_NONE`].
fn none_found(cx: &ToolCx<'_>) -> ToolError {
    let keep = cx
        .user_words
        .last()
        .is_some_and(|m| crate::features::bot::search::asks_not_to_forget(m));
    ToolError::Refused(if keep { FORGET_KEEP } else { FORGET_NONE })
}

pub(crate) const FORGET_NONE: &str = "no memory the user gave was found for those words: say you didn't find one, and that everything you keep is in What Bot remembers; \"don't forget X\" asks you to keep X: call remember with their words";

/// The memory `forget` means when no handle named one: by the user's
/// words, else by their own last message, else by the name passed as a
/// handle when they said it ("blog-rss"), else, when
/// the words only point ("forget that"), by what the user said before,
/// newest first. 0.5.7 (P3 run, must 19: "forget that", right after
/// "remember: call blog-rss the feed thing", was refused: the model
/// passed the session's name, and "forget that" shares no word with it).
fn found_memories(args: &ForgetArgs, cx: &ToolCx<'_>) -> Result<Found, ToolError> {
    // 0.5.11 (the coordinator, after p9: "forget what I just told you"
    // came with five memories' own words as `words`, and the card showed
    // memories the user never named): the words pick a memory only when
    // the user's own message holds them, as a handle's name does (with no
    // message known, a call without a conversation, the words stand).
    // Words that only point ("what I just told you") pick nothing here:
    // what they point at is what was said before, below.
    let mine = cx
        .user_words
        .last()
        .map(std::slice::from_ref)
        .unwrap_or_default();
    let theirs =
        if (mine.is_empty() || said_by_user(&args.words, mine)) && !only_points(&args.words) {
            args.words.as_str()
        } else {
            ""
        };
    let found = best_memories(theirs, cx)?;
    if !found.choices.is_empty() {
        return Ok(found);
    }
    // 0.5.11 (the coordinator, after the real runs: "forget what I like to
    // be called" came with words that matched nothing and the made-up
    // handle "Work", and the card showed the two work notes): the user's
    // own last message, read the same way (the model may have shortened or
    // translated it); then the handle's name only when the user said its
    // words in this conversation ("blog-rss", a message earlier).
    if let Some(last) = cx.user_words.last().filter(|m| !only_points(m)) {
        let found = best_memories(last, cx)?;
        if !found.choices.is_empty() {
            return Ok(found);
        }
    }
    // 0.5.11 (the coordinator, after the final p9k runs: the model's ref
    // "Rosa", said earlier in the conversation, won over the api note the
    // user had just told Bot): when the user's own message only points
    // ("forget that", "forget what I just told you"), what they said
    // before comes first, newest first, and a handle's name only after.
    let points = cx.user_words.last().is_some_and(|m| only_points(m));
    if points {
        if let Some(found) = said_before(cx)? {
            return Ok(found);
        }
    }
    if let Some(name) = given(&args.handle).filter(|name| said_by_user(name, cx.user_words)) {
        let found = best_memories(name, cx)?;
        if !found.choices.is_empty() {
            return Ok(found);
        }
    }
    // Only the model's words point (the message didn't): what they said
    // before.
    if only_points(&args.words) && !points {
        if let Some(found) = said_before(cx)? {
            return Ok(found);
        }
    }
    Ok(found)
}

/// The memories the user's messages before the last one find, the newest
/// message first ("forget that" after "call me Rosa" finds the name; after
/// a note, then "thanks", the note).
fn said_before(cx: &ToolCx<'_>) -> Result<Option<Found>, ToolError> {
    for said in cx.user_words.iter().rev().skip(1) {
        let found = best_memories(said, cx)?;
        if !found.choices.is_empty() {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

/// Whether every word of `name` is in one thing the user said in this
/// conversation (a name the model made up is not: p7's "Work").
fn said_by_user(name: &str, said: &[String]) -> bool {
    let wanted = super::forget_reply::words(name);
    !wanted.is_empty()
        && said.iter().any(|s| {
            let theirs = super::forget_reply::words(s);
            wanted.iter().all(|w| theirs.contains(w))
        })
}

/// Whether a request to forget names nothing of its own ("forget that",
/// "please forget it", "forget what I just told you"): every word is in
/// the grammar's [`points_back`](crate::features::bot::agent::judged::grammar::Grammar::points_back)
/// class, either language's.
fn only_points(words: &str) -> bool {
    use crate::features::bot::agent::judged::grammar;
    let grammars = [&grammar::EN, &grammar::DE];
    let words: Vec<String> = words
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    // "forget me" points at nothing: a word that stands for the thing.
    let at = words
        .iter()
        .any(|w| grammars.iter().any(|g| g.points_at.contains(&w.as_str())));
    (words.is_empty() || at) && words.iter().all(|w| pointing(w, &grammars))
}

/// Whether `word` (lower case) is one of the grammars' pointing words.
fn pointing(
    word: &str,
    grammars: &[&crate::features::bot::agent::judged::grammar::Grammar],
) -> bool {
    grammars.iter().any(|g| g.points_back.contains(&word))
}

/// The most memories a forget card offers.
const FORGET_CHOICES: usize = 3;

/// The user's own memories (key and words) sharing words with `words`,
/// the most shared first (the first read on a tie), at most
/// [`FORGET_CHOICES`], and how many more matched; none when none shares
/// one. The count only orders the card: the user picks, so no threshold
/// decides.
fn best_memories(words: &str, cx: &ToolCx<'_>) -> Result<Found, ToolError> {
    // The search's own rows, then the newest of each kind (a kind's label
    // finds it, "meinen Namen", though its words don't hold it).
    let mut mine: Vec<(String, i64, String)> = Vec::new();
    for row in cx
        .reads
        .memories(words)?
        .into_iter()
        .chain(cx.reads.memories("")?)
    {
        if let Some(key) = row.memory_key.clone()
            && crate::features::bot::memory::forgettable(&key)
            && !mine.iter().any(|(k, _, _)| *k == key)
        {
            mine.push((key, row.at_ms.unwrap_or_default(), row.title));
        }
    }
    // 0.5.11 (the coordinator, on p9k: every memory reads "just now"):
    // between memories sharing as many words, the newest first by its
    // exact time, never by its kind's order.
    mine.sort_by_key(|(_, at, _)| std::cmp::Reverse(*at));
    let mine: Vec<(String, String)> = mine.into_iter().map(|(k, _, t)| (k, t)).collect();
    let mut choices = ranked(words, &mine);
    let more = choices.len().saturating_sub(FORGET_CHOICES);
    choices.truncate(FORGET_CHOICES);
    Ok(Found { choices, more })
}

/// `memories` sharing whole words with `words` (none of the little ones
/// every note has), the most shared first, ties in their order. A
/// memory's words include its kind's labels (the kind table's own data).
fn ranked(words: &str, memories: &[(String, String)]) -> Vec<(String, String)> {
    // 0.5.7 (the ablation run: "forget that" after "remember: call blog-rss
    // the feed thing" forgot "the stripe one", sharing "the"): whole
    // words, and none of the little ones every note has.
    const LITTLE: [&str; 12] = [
        "the", "and", "for", "that", "this", "with", "you", "your", "call", "remember", "forget",
        "about",
    ];
    let wanted: Vec<String> = super::forget_reply::words(words)
        .into_iter()
        .filter(|w| w.chars().count() > 2 && !LITTLE.contains(&w.as_str()))
        // 0.5.11: nor the words that only point ("what you said about the
        // api" is about the api).
        .filter(|w| {
            use crate::features::bot::agent::judged::grammar;
            !pointing(w, &[&grammar::EN, &grammar::DE])
        })
        .collect();
    let mut scored: Vec<(usize, &(String, String))> = memories
        .iter()
        .map(|memory| {
            let mut title = super::forget_reply::words(&memory.1);
            title.extend(crate::features::bot::memory::labels_of(&memory.0).map(str::to_owned));
            (wanted.iter().filter(|w| title.contains(w)).count(), memory)
        })
        .filter(|(shared, _)| *shared > 0)
        .collect();
    scored.sort_by_key(|(shared, _)| std::cmp::Reverse(*shared));
    scored
        .into_iter()
        .map(|(_, memory)| memory.clone())
        .collect()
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
