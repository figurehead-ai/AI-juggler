//! ADR-0040 §3 (AJ-E3836, D-162): Bot's typed tools. **One registry of
//! typed tools, read-only by default**: a tool is a [`TypedTool`] in the
//! module that owns its data, registered in one place
//! ([`registry::register_all`]); the agent loop sees only
//! [`AgentTool`]s, which validate their arguments before anything runs.
//!
//! | File | What it holds |
//! |---|---|
//! | `mod.rs` | the trait, the spec, the output and the errors, [`ToolCx`] |
//! | [`reads`] | [`reads::Reads`]: the read-only services a tool may call |
//! | [`refs`] | the run's ref table: the handles the app issued |
//! | [`registry`] | [`registry::ToolRegistry`] and [`registry::register_all`] |
//! | [`shape`] | the small-form schema builders for the tools' arguments |
//!
//! **Read-only three times over** (ADR-0034 §6.2): by type ([`ToolCx`]
//! holds [`reads::Reads`], which has no method that writes, sends,
//! switches, stops or approves, and no way to reach the app's state, the
//! command layer or the storage writer), by lint
//! (`scripts/bot_tools_lint.py`: these files import only an allowlist of
//! read paths), and by test (`every_agent_tool_leaves_the_database_byte_identical`).
//!
//! **The seam for 0.6's acts** (D-165): 0.6's action registry registers its
//! act tools here behind a new [`Access`]; 0.5.4 has `Read` and `Draft`
//! only, and no variant that writes exists.

pub mod reads;
pub mod refs;
pub mod registry;
pub mod shape;

use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::features::ai::engine::{Shape, Stop};
use crate::features::bot::dto::BotRowInfo;

pub use refs::{Handle, Issued, RefKind, RefTable};

/// A result row: Bot's record row (kind and id for its link, its name
/// after the guard, its state, AI Juggler's facts), which the answer's
/// check reads (ADR-0034 §6.2's `Row`).
pub type Row = BotRowInfo;

/// What a tool may do (ADR-0040 §3.1). There is no variant that writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Access {
    /// It reads.
    Read,
    /// It fills an existing confirm card; only the user's click writes
    /// (§3.3).
    Draft,
}

impl Access {
    /// Whether a tool of this access acts in the user's apps (runs,
    /// changes, stops something) on its own. None does in 0.5.6: Bot
    /// reads, and a draft only fills a card the user confirms. While no
    /// offered tool acts, "I can't run X" in an answer is a disclaimer
    /// the Check step leaves out; once one does (0.6), the same sentence
    /// may be true and goes back to the model instead. An access added
    /// later must say here whether it acts.
    #[must_use]
    pub const fn acts(self) -> bool {
        match self {
            Self::Read | Self::Draft => false,
        }
    }
}

/// What a call costs against the run's tool budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cost {
    /// One call.
    Cheap,
    /// Two calls (a window of history, a session's turns).
    Heavy,
}

impl Cost {
    /// What one call counts against the tool budget.
    #[must_use]
    pub const fn weight(self) -> u32 {
        match self {
            Self::Cheap => 1,
            Self::Heavy => 2,
        }
    }

    /// The default time a call may take (ADR-0034 §4.3).
    #[must_use]
    pub const fn timeout(self) -> Duration {
        match self {
            Self::Cheap => Duration::from_millis(200),
            Self::Heavy => Duration::from_secs(1),
        }
    }
}

/// Which engines a tool may be offered to (ADR-0040 §9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineReach {
    /// Every engine.
    Any,
    /// On-device engines only (Apple's model, the local helper): it
    /// carries words a non-local engine never sees.
    OnDeviceOnly,
}

/// A tool's declaration (ADR-0040 §3.1).
#[derive(Clone, Copy, Debug)]
pub struct ToolSpec {
    /// Snake case, unique in the registry.
    pub name: &'static str,
    /// One line for the model: when to use it.
    pub summary: &'static str,
    /// Its arguments' shape, in the helpers' small form.
    pub args: fn() -> Shape,
    /// What it may do.
    pub access: Access,
    /// What a call costs.
    pub cost: Cost,
    /// How long a call may take.
    pub timeout: Duration,
    /// Which engines it is offered to.
    pub engines: EngineReach,
    /// A typical result's size, in tokens, for offering under a small
    /// window.
    pub result_tokens: u32,
}

impl ToolSpec {
    /// A Read tool offered to every engine, with its cost's timeout.
    #[must_use]
    pub const fn read(
        name: &'static str,
        summary: &'static str,
        args: fn() -> Shape,
        cost: Cost,
        result_tokens: u32,
    ) -> Self {
        Self {
            name,
            summary,
            args,
            access: Access::Read,
            cost,
            timeout: cost.timeout(),
            engines: EngineReach::Any,
            result_tokens,
        }
    }

    /// A Draft tool (§3.3): cheap, a short result.
    #[must_use]
    pub const fn draft(name: &'static str, summary: &'static str, args: fn() -> Shape) -> Self {
        Self {
            access: Access::Draft,
            ..Self::read(name, summary, args, Cost::Cheap, 60)
        }
    }

    /// The same tool, offered to on-device engines only (§9).
    #[must_use]
    pub const fn on_device_only(self) -> Self {
        Self {
            engines: EngineReach::OnDeviceOnly,
            ..self
        }
    }
}

/// Longer text a tool returns (a turn's words, a feed excerpt): cleaned,
/// through the guard, untrusted, framed as quoted data by the loop.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quoted {
    /// The row it belongs to (its index in [`ToolOutput::rows`]).
    pub row: Option<usize>,
    /// Who wrote it: `agent` or `user`.
    pub by: &'static str,
    /// The words, after the cleaner and the guard.
    pub text: String,
}

/// The step list's words for one call: a key into the window's words
/// module and its arguments, never model prose (ADR-0040 §10).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepLine {
    /// The words key (`searched`, `read_turns`, `read_post`, …).
    pub key: &'static str,
    /// Its arguments, in order: a quoted query (at most 80 characters),
    /// a kind, a record's name.
    pub args: Vec<String>,
}

/// A Draft tool's card (ADR-0040 §3.3): what the window shows as the
/// existing confirm card. Nothing is written until the user's click runs
/// the existing command.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "card")]
pub enum ConfirmDraft {
    /// The Watches confirm card, for an issued target.
    Watch {
        /// The target.
        target: Issued,
        /// The condition, from the App's catalogue.
        condition: String,
        /// 0.5.11 (no keyword routing): the condition the model chose as
        /// structured fields (a catalogue code and its amount), checked
        /// against the closed set and the target; none when it chose none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        chosen: Option<crate::features::watches::model::Condition>,
    },
    /// The reminder draft: the time read by code from the user's words.
    Reminder {
        /// The user's own words for when.
        when_words: String,
        /// What it is about, when a record.
        about: Option<Issued>,
        /// What to remind of, the user's words.
        what: Option<String>,
    },
    /// "Remember this?": a verbatim span of the user's messages.
    Remember {
        /// The words.
        text: String,
        /// What it is about.
        about: Option<Issued>,
        /// 0.5.9 (AJ-E3873): the name the user asks to be called, when
        /// `remember` was called with kind `name` (kept under its one key).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// 0.5.9: the language the user wants Bot's answers and reports
        /// in, a checked BCP-47 tag, when `remember` was called with
        /// `reply_language` (kept under its one key, `lang:user`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reply_language: Option<String>,
        /// 0.5.11 (no keyword routing): what the model said the memory is,
        /// `alias`, `focus` or `note` (with `about` an alias's or a focus's
        /// record); none: read from the words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        slot: Option<String>,
    },
    /// 0.5.6: forget a memory the user stated, by its key; applied when
    /// the turn is kept. 0.5.11: only for the user's yes to the card that
    /// asked ([`ConfirmDraft::ForgetAsk`]).
    Forget {
        /// The memory's key.
        key: String,
        /// Its words, said back.
        text: String,
    },
    /// 0.5.11 (the coordinator's ruling: nothing goes before the user's
    /// yes): the memories a forget might mean, best first, at most three,
    /// by key only (their words stay in the store); the card shows each
    /// in its own words with Forget and Keep it.
    ForgetAsk {
        /// The memories' keys.
        keys: Vec<String>,
        /// How many more matched than the card shows (they are in What
        /// Bot remembers).
        #[serde(default)]
        more: u32,
    },
    /// "Work on this in the background?": the goal is the user's
    /// question, never model text.
    BackgroundJob,
    /// ADR-0042 §6.2: report preferences, each change checked by code
    /// (`reports::prefs::check`); only the user's Save writes them.
    ReportPrefs {
        /// The changes, as Save sends them.
        changes: Vec<crate::features::reports::prefs::ReportPrefChange>,
    },
    /// AJ-E3871: a step of setting AI Juggler up with Bot, applied when
    /// the turn is kept (a topic's card, or a skip or pause the user
    /// asked for in this turn).
    Setup {
        /// What it asks for.
        act: crate::features::bot::setup::SetupAct,
    },
}

impl ConfirmDraft {
    /// 0.5.11: whether keeping the turn changes something, so an answer
    /// may say it was done. Every kind is named (no catch-all), so a new
    /// card can't be added without answering this.
    #[must_use]
    pub const fn changes_on_keep(&self) -> bool {
        match self {
            // Only asks: nothing goes before the user's yes.
            Self::ForgetAsk { .. } => false,
            // Applied when the turn is kept.
            Self::Remember { .. }
            | Self::Forget { .. }
            // Today's behaviour, kept in this change: these cards also
            // only ask (the user's click writes), so "I've set a
            // reminder" over one is the same false claim; that belongs to
            // the forms change ("a claimed reminder no tool made").
            | Self::Watch { .. }
            | Self::Reminder { .. }
            | Self::BackgroundJob
            | Self::ReportPrefs { .. }
            | Self::Setup { .. } => true,
        }
    }

    /// Whether keeping the turn changes a memory (a remember or a forget
    /// the user agreed to).
    #[must_use]
    pub const fn changes_memory(&self) -> bool {
        self.changes_on_keep() && matches!(self, Self::Remember { .. } | Self::Forget { .. })
    }
}

/// What one call returns (ADR-0040 §3.1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolOutput {
    /// The records, newest first, at most a page.
    pub rows: Vec<Row>,
    /// How many matched in all.
    pub total: u32,
    /// More matched than the rows hold.
    pub more: bool,
    /// Longer text, quoted data.
    pub quoted: Vec<Quoted>,
    /// A code-made verdict a check reads (`account_usage`'s sentences).
    pub verdict: Option<serde_json::Value>,
    /// Facts a check reads, as code wrote them (`clock_env`'s time,
    /// `machine_status`'s memory): `name: value` lines.
    pub facts: Vec<String>,
    /// The step list's words.
    pub line: StepLine,
    /// A Draft tool's card.
    pub draft: Option<ConfirmDraft>,
    /// It read agent-written text.
    pub untrusted: bool,
    /// What the guard removed from that text (the answer's echo check).
    pub removed: Vec<String>,
}

/// Why a call gave nothing (ADR-0040 §3.5): said to the model as a short
/// structured error, counted against the error budget.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolError {
    /// No tool has that name.
    UnknownTool,
    /// The arguments don't fit: the field and why.
    BadArgs {
        /// The field (or `arguments`).
        field: String,
        /// Why, in a few words.
        why: &'static str,
    },
    /// A handle this run never issued.
    UnknownRef(String),
    /// 0.5.7: a name several records have, or near some: the records it
    /// may be ([`refs::CANDIDATES`] at most), for the model to pick by
    /// the handles the run then issues.
    Candidates {
        /// The name, as a handle is said back.
        said: String,
        /// The records it may be.
        of: Vec<Issued>,
    },
    /// The tool isn't offered in this step.
    NotOffered,
    /// It took longer than its timeout.
    TimedOut,
    /// Refused by a rule (a draft from agent text, two drafts in a run).
    Refused(&'static str),
    /// The read failed.
    Failed(&'static str),
}

impl ToolError {
    /// Its code, for the step row and the log.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::UnknownTool => "unknown_tool",
            Self::BadArgs { .. } => "bad_args",
            Self::UnknownRef(_) | Self::Candidates { .. } => "unknown_ref",
            Self::NotOffered => "not_offered",
            Self::TimedOut => "timed_out",
            Self::Refused(_) => "refused",
            Self::Failed(_) => "failed",
        }
    }

    /// What the model is told: short, structured, no record's words.
    #[must_use]
    pub fn told(&self) -> String {
        match self {
            Self::BadArgs { field, why } => format!("bad_args: `{field}` {why}"),
            // 0.5.7 (the bank: "The term 'macs' does not appear in any
            // existing record."): the words the model passed aren't said
            // back, nor is anything a reply could repeat as a fact; only
            // what to do next.
            Self::UnknownRef(_) => "unknown_ref: that argument isn't a handle given in this conversation or a record's exact name; use a handle a result gave or a record's exact name, or leave it blank".to_owned(),
            Self::Candidates { of, .. } => {
                let kinds: Vec<&str> = of.iter().map(|i| i.kind.word()).collect();
                format!(
                    "unknown_ref: pick one of {} records ({}) by its handle and call again",
                    of.len(),
                    kinds.join(", ")
                )
            }
            Self::Refused(why) | Self::Failed(why) => format!("{}: {why}", self.code()),
            _ => self.code().to_owned(),
        }
    }
}

/// A text's sentence embedding from the engine a run is on (`None` when
/// it gives none for that text).
pub type Embedder<'a> = &'a dyn Fn(&str) -> Option<Vec<f32>>;

/// What a call may reach (ADR-0040 §3.1): read-only services, the run's
/// ref table, the engine's reach, the Last messages setting, the stop and
/// the clock. Never the app's state, the command layer or the storage
/// writer.
pub struct ToolCx<'a> {
    /// The read-only services.
    pub reads: &'a dyn reads::Reads,
    /// The run's ref table.
    pub refs: &'a RefTable,
    /// The engine runs on this computer.
    pub on_device: bool,
    /// Last messages is on: agents' words may be read.
    pub last_messages: bool,
    /// The run's stop.
    pub stop: &'a Stop,
    /// Now, epoch ms (the records' clock).
    pub now_ms: i64,
    /// The question's language (code-made sentences follow it).
    pub lang: crate::features::bot::dto::BotLang,
    /// The user's own words in this topic, newest last (a Draft tool's
    /// text must come from them, ADR-0040 §3.3).
    pub user_words: &'a [String],
    /// 0.5.6: the model this run is on, as its engine names it (none in a
    /// test): `about_bot` says it ahead of the settings.
    pub model: Option<&'a str>,
    /// Bot v3 (the control run's dog case: "my dog is called Biscuit" was
    /// kept, and `world` asked for "dog's name" didn't find it): a text's
    /// sentence embedding from the engine this run is on, for a lookup by
    /// meaning; `None` without one (no embeddings, another language, a
    /// test), where the words look alone.
    pub embed: Option<Embedder<'a>>,
}

impl ToolCx<'_> {
    /// The record a handle names, or [`ToolError::UnknownRef`]. 0.5.7 ship
    /// bar (the final-tip bank: 144 of 381 turns had a read refused, the
    /// model having passed a record's name, "Work Max" or
    /// "birch-mobile-api", as its handle, and answers then said "0
    /// sessions" off the failed read): a name that is exactly one record's
    /// names that record.
    ///
    /// # Errors
    ///
    /// A handle this run never issued that names no record, or several.
    pub fn resolve(&self, handle: &str) -> Result<Issued, ToolError> {
        if let Some(issued) = self.refs.get(handle) {
            return Ok(issued.clone());
        }
        let unknown = || ToolError::UnknownRef(refs::shown_handle(handle));
        let Ok(world) = self.reads.world() else {
            return Err(unknown());
        };
        let aliases = self.reads.memories(refs::bare(handle)).unwrap_or_default();
        match refs::by_name(&world, &aliases, handle) {
            refs::ByName::One(issued) => Ok(issued),
            refs::ByName::Several(of) => Err(ToolError::Candidates {
                said: refs::shown_handle(handle),
                of,
            }),
            refs::ByName::Unknown => Err(unknown()),
        }
    }
}

/// A typed tool (ADR-0040 §3.1): its arguments are a Rust type with
/// `#[serde(deny_unknown_fields)]`, validated before [`TypedTool::run`].
pub trait TypedTool: Send + Sync + 'static {
    /// Its arguments.
    type Args: DeserializeOwned;

    /// Its declaration.
    fn spec(&self) -> &ToolSpec;

    /// Checks ranges the type can't hold (`limit ≤ 8`).
    ///
    /// # Errors
    ///
    /// [`ToolError::BadArgs`].
    fn validate(&self, args: &Self::Args) -> Result<(), ToolError> {
        let _ = args;
        Ok(())
    }

    /// One call.
    ///
    /// # Errors
    ///
    /// The [`ToolError`], said to the model.
    fn run(&self, args: Self::Args, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError>;
}

/// A tool as the loop sees it: untyped arguments in, validated by the
/// blanket implementation over every [`TypedTool`].
pub trait AgentTool: Send + Sync {
    /// Its declaration.
    fn spec(&self) -> &ToolSpec;

    /// One call with the model's arguments.
    ///
    /// # Errors
    ///
    /// Bad arguments, an unknown ref, or the tool's own error.
    fn call(&self, args: &serde_json::Value, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError>;
}

impl<T: TypedTool> AgentTool for T {
    fn spec(&self) -> &ToolSpec {
        TypedTool::spec(self)
    }

    fn call(&self, args: &serde_json::Value, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        // A tool with no arguments accepts `null` as `{}`.
        let args = if args.is_null() {
            serde_json::Value::Object(serde_json::Map::new())
        } else {
            args.clone()
        };
        let typed: T::Args = serde_json::from_value(args).map_err(|e| bad_args(&e))?;
        self.validate(&typed)?;
        if cx.stop.stopped() {
            return Err(ToolError::Refused("stopped"));
        }
        self.run(typed, cx)
    }
}

/// serde's error as [`ToolError::BadArgs`]: the field it names, if any.
#[must_use]
pub fn bad_args(error: &serde_json::Error) -> ToolError {
    let text = error.to_string();
    let field = text
        .split('`')
        .nth(1)
        .filter(|f| f.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or("arguments")
        .to_owned();
    let why = if text.starts_with("unknown field") {
        "is not an argument of this tool"
    } else if text.starts_with("missing field") {
        "is required"
    } else {
        "has the wrong type"
    };
    ToolError::BadArgs { field, why }
}

/// `value`'s range check: `field` must be within `min..=max`.
///
/// # Errors
///
/// [`ToolError::BadArgs`] naming the field.
pub fn within(field: &str, value: u32, min: u32, max: u32) -> Result<(), ToolError> {
    if (min..=max).contains(&value) {
        Ok(())
    } else {
        Err(ToolError::BadArgs {
            field: field.to_owned(),
            why: if value < min {
                "is too small"
            } else {
                "is too large"
            },
        })
    }
}

/// An optional text argument: blank is none (the small form has no
/// optional fields, so the model writes `""` for none).
#[must_use]
pub fn given(text: &str) -> Option<&str> {
    let text = text.trim();
    (!text.is_empty()).then_some(text)
}

/// A query for the step list: at most 80 characters, cleaned.
#[must_use]
pub fn line_quote(text: &str) -> String {
    let cleaned = crate::features::bot::clean::clean(text);
    let mut out: String = cleaned.chars().take(80).collect();
    if cleaned.chars().count() > 80 {
        out.push('\u{2026}');
    }
    out
}

#[cfg(test)]
mod tests;
