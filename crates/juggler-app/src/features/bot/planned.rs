//! ADR-0040's amendment "Apple's agent mode is code-planned" (2026-12-03):
//! **code leads the plan, the model writes.** On a model whose `models`
//! entry says `tools: planned` (Apple's), before any generation code reads
//! the question's asked kinds (the kind registry) and its type (count,
//! list, which, state, find, when, how-to), chooses the tool steps and runs
//! them through the one registry, each step told to the window as it ends
//! (the live step list) and the run kept with its turn. The model then
//! writes the answer from what they gathered, through the checked writer
//! every answer goes through. A question about no records runs no step and
//! takes D-148's general path.
//!
//! **What each question reads:**
//! - a how-to question: `guide` (its section is the answer's grounding, on
//!   the general route);
//! - the settings: `settings_read`; a pool's messages: `pool_messages`
//!   (the pool found first when no chip names it);
//! - usage: `account_usage`; now and this computer: `clock_env`,
//!   `machine_status`;
//! - a count, and a list, which, state or find question about a kind with
//!   no rows of its own (Apps, watches, reminders, moves, processes, paired
//!   Macs, projects, Accounts): `count`, its code-made sentence the answer
//!   (the matrix's misses, 2026-12-03);
//! - sessions, tasks, pools: `search_records` for the kind and the words;
//! - each chip: a post's `feed_item`, a session's `get_record` and
//!   `session_turns`, any other's `get_record`.
//!
//! The model picks no tool here: the plan runs as code chose it (the
//! amendment's at-most-two picks for follow-ups aren't offered yet).

use std::sync::Arc;
use std::time::Instant;

use serde_json::{Value, json};

use super::agent::{StepKind, StepRecord};
use super::question::Reading;
use crate::features::ai::engine::ToolProtocol;
use crate::features::ai::kinds::Kind;
use crate::features::ai::tools::{Issued, RefKind, RefTable, StepLine, ToolCx};
use crate::state::AppState;

/// The most planned steps a question runs.
const STEPS_MAX: usize = 5;
/// The most characters of one quoted text the writer is given.
const EXTRA_WORDS: usize = 600;

/// The planned path's compiled flag (the amendment: `bot_agent` on by
/// default for `planned` models once the real-model gate passes through
/// this path; it did on 2026-12-03, the report's `agent-path: ok` line).
/// Its own switch, so the free-choice loop (`bot_agent`) and the report
/// writer's route stay as they are; the remote file may only turn it off.
pub const BOT_AGENT_PLANNED: crate::features::flags::Flag = crate::features::flags::Flag {
    name: "bot_agent_planned",
    default: true,
    remote: juggler_remote_config::RemoteMode::OffOnly,
};

/// Whether this question is answered on the planned path: the planned
/// flag (or `bot_agent`) on, and a model whose agent mode is code-planned.
#[must_use]
pub fn on(model: &dyn super::model::BotModel) -> bool {
    (crate::features::flags::is_on(&BOT_AGENT_PLANNED) || super::run_turn::flag_on())
        && model.runs_steps()
        && model.tool_protocol() == ToolProtocol::Planned
}

/// One step code chose.
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    /// The registered tool.
    pub tool: &'static str,
    /// Its arguments, in the tool's own shape.
    pub args: Value,
}

/// Code's plan for one question.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// The steps, in order.
    pub calls: Vec<Call>,
    /// A list, which, state or find question answered by the count's
    /// code-made sentence.
    pub as_count: bool,
    /// A how-to question.
    pub how_to: bool,
}

/// Kinds with no rows of their own: what code holds of them is a count
/// and their names.
const COUNTED: [Kind; 8] = [
    Kind::App,
    Kind::Watch,
    Kind::Reminder,
    Kind::Move,
    Kind::Process,
    Kind::Mac,
    Kind::Project,
    Kind::Account,
];

/// A search argument's kind word for a kind with rows.
const fn kind_arg(kind: Kind) -> Option<&'static str> {
    match kind {
        Kind::Session => Some("session"),
        Kind::Task => Some("task"),
        Kind::Pool => Some("pool"),
        _ => None,
    }
}

/// The handle a chip is issued as (`@1` first).
fn chip_handle(at: usize) -> String {
    format!("@{}", at + 1)
}

/// Whether `question` asks about what exists (it lists, finds, asks which,
/// whether or when) rather than asking Bot to set something up: such a
/// question is answered, never drafted as a watch or a reminder.
#[must_use]
pub fn asks_about(question: &str) -> bool {
    const ASKING: [&str; 21] = [
        "list", "show", "which", "what", "what's", "who", "is", "are", "find", "when", "how",
        "does", "did", "zeige", "liste", "welche", "welcher", "wie", "wann", "was", "finde",
    ];
    question
        .split_whitespace()
        .next()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'')
                .to_lowercase()
        })
        .is_some_and(|w| ASKING.contains(&w.as_str()))
}

/// A guide section as plain words for the writer: no markup to copy into
/// an answer (a reply with markup is never shown, D-148's plain rule).
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    // "[words](link)" keeps its words.
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find("](").map(|c| open + c) else {
            break;
        };
        let Some(end) = rest[close..].find(')').map(|e| close + e) else {
            break;
        };
        out.push_str(&rest[..open]);
        out.push_str(&rest[open + 1..close]);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out.replace("**", "")
        .replace('`', "")
        .lines()
        .map(|line| line.trim_start_matches('#').trim_start())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The question asks about the user's work: its own words for work, a
/// state or a time (a name alone, "flurble wibbit", isn't: D-148).
fn about_records(reading: &Reading) -> bool {
    reading.work || !reading.states.is_empty() || reading.when != super::question::When::Any
}

/// The words of the question that name something (the reading's subject).
fn query_of(reading: &Reading) -> String {
    reading.subject.join(" ")
}

/// Code's plan for `question` (read as `reading`, with its chips): `None`
/// for a question about no records (D-148's general path).
#[must_use]
pub fn plan(question: &str, reading: &Reading, chips: &[Issued]) -> Option<Plan> {
    let kinds = super::agent::asked::kinds_of(question);
    let how_to = super::tools::guide::asks_how(question);
    let routes = super::agent::asked::routes(question);
    if chips.is_empty()
        && kinds.is_empty()
        && !how_to
        && !about_records(reading)
        && !reading.environment
        && reading.usage.is_none()
        && routes.iter().all(Option::is_none)
    {
        return None;
    }
    let mut calls: Vec<Call> = Vec::new();
    let mut push = |tool: &'static str, args: Value| calls.push(Call { tool, args });
    for (at, chip) in chips.iter().enumerate() {
        let handle = chip_handle(at);
        match chip.kind {
            RefKind::FeedItem => push("feed_item", json!({ "ref": handle })),
            RefKind::Session => {
                push("get_record", json!({ "ref": handle }));
                push("session_turns", json!({ "ref": handle, "last": 6 }));
            }
            _ => push("get_record", json!({ "ref": handle })),
        }
    }
    if how_to {
        push("guide", json!({ "query": question }));
        calls.truncate(STEPS_MAX);
        return Some(Plan {
            calls,
            as_count: false,
            how_to,
        });
    }
    if super::agent::asked::about_settings(question) {
        push("settings_read", json!({ "area": "all" }));
    }
    if super::agent::asked::about_messages(question) {
        let pool = chips.iter().position(|c| c.kind == RefKind::Pool);
        if let Some(at) = pool {
            push("pool_messages", json!({ "pool": chip_handle(at) }));
        } else {
            push(
                "search_records",
                json!({ "query": query_of(reading), "kinds": ["pool"], "limit": 1 }),
            );
            push("pool_messages", json!({ "pool": "r1" }));
        }
    }
    if reading.usage.is_some() {
        push("account_usage", json!({}));
    }
    if reading.environment {
        push("clock_env", json!({}));
        push("machine_status", json!({}));
    }
    let mut as_count = false;
    for kind in &kinds {
        let key = crate::features::ai::kinds::spec(*kind).key;
        // A usage question about Accounts is `account_usage`'s.
        if *kind == Kind::Account && reading.usage.is_some() {
            continue;
        }
        // "How much memory does this Mac have?" is about this computer:
        // its facts answer it, not a count of paired Macs (the gate's run
        // on the planned path, 2026-12-03).
        if matches!(kind, Kind::Mac | Kind::Process) && reading.environment && !reading.count {
            continue;
        }
        if reading.count || COUNTED.contains(kind) {
            push("count", json!({ "of": key }));
            as_count |= !reading.count;
        } else if let Some(arg) = kind_arg(*kind) {
            push(
                "search_records",
                json!({ "query": query_of(reading), "kinds": [arg], "limit": 8 }),
            );
        }
    }
    if calls.is_empty() && about_records(reading) {
        calls.push(Call {
            tool: "search_records",
            args: json!({ "query": query_of(reading), "limit": 8 }),
        });
    }
    calls.truncate(STEPS_MAX);
    Some(Plan {
        calls,
        as_count,
        how_to,
    })
}

/// What the planned steps gathered for the writer.
#[derive(Debug, Default)]
pub struct Gathered {
    /// The steps, as kept and told.
    pub steps: Vec<StepRecord>,
    /// The run's handles (the chips and every row a step returned).
    pub refs: RefTable,
    /// What the reads said beyond rows, as data lines for the writer.
    pub extra: Vec<String>,
    /// A list question answered by its count.
    pub as_count: bool,
    /// A how-to question.
    pub how_to: bool,
    /// The kind its count step counted (`apps`), when one did.
    pub count_of: Option<String>,
}

impl Gathered {
    /// The distinct records the steps returned.
    #[must_use]
    pub fn records(&self) -> u32 {
        u32::try_from(self.refs.rows().count()).unwrap_or(u32::MAX)
    }

    /// The steps that read (the "N steps" a turn shows).
    #[must_use]
    pub fn reads(&self) -> u32 {
        u32::try_from(self.steps.len()).unwrap_or(u32::MAX)
    }
}

/// What every planned step reads with besides the run's handles.
pub struct Base<'a> {
    /// The read-only services.
    pub reads: &'a dyn crate::features::ai::tools::reads::Reads,
    /// The engine runs on this computer.
    pub on_device: bool,
    /// Last messages is on.
    pub last_messages: bool,
    /// The run's stop.
    pub stop: &'a crate::features::ai::engine::Stop,
    /// Now, epoch ms.
    pub now_ms: i64,
    /// The question's language.
    pub lang: super::dto::BotLang,
    /// The user's own words.
    pub user_words: &'a [String],
}

/// Runs `plan`'s steps through the registry, each step recorded and told
/// to the window under `live`'s ask id; a step that fails is recorded with
/// its outcome and the rest still run.
pub fn run(
    plan: &Plan,
    base: &Base<'_>,
    refs: &mut RefTable,
    live: Option<&(String, String)>,
) -> (Vec<StepRecord>, Vec<String>) {
    let registry = crate::features::ai::tools::registry::shared();
    let mut steps = Vec::new();
    let mut extra = Vec::new();
    for (seq, call) in plan.calls.iter().enumerate() {
        let started = Instant::now();
        let Some(tool) = registry.get(call.tool) else {
            continue;
        };
        let result = tool.call(
            &call.args,
            &ToolCx {
                reads: base.reads,
                refs,
                on_device: base.on_device,
                last_messages: base.last_messages,
                stop: base.stop,
                now_ms: base.now_ms,
                lang: base.lang,
                user_words: base.user_words,
            },
        );
        let ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let mut step = StepRecord {
            seq: u32::try_from(seq + 1).unwrap_or(u32::MAX),
            kind: Some(StepKind::Tool),
            tool: Some(call.tool.to_owned()),
            args: serde_json::to_string(&call.args).ok(),
            ms,
            ..StepRecord::default()
        };
        match result {
            Ok(out) => {
                let handles: Vec<String> = out.rows.iter().map(|row| refs.issue(row)).collect();
                "ok".clone_into(&mut step.outcome);
                step.count = Some(out.total);
                step.refs = handles;
                step.untrusted = out.untrusted;
                step.line = out.line.clone();
                extra.extend(out.facts.iter().cloned());
                extra.extend(out.quoted.iter().map(|q| {
                    format!(
                        "\u{201c}{}\u{201d}",
                        plain(&q.text).chars().take(EXTRA_WORDS).collect::<String>()
                    )
                }));
            }
            Err(error) => {
                error.code().clone_into(&mut step.outcome);
                step.line = StepLine {
                    key: "read_record",
                    args: Vec::new(),
                };
            }
        }
        if let Some((ask, topic)) = live {
            super::background::tell(&super::background::BotRunChanged {
                run_id: ask.clone(),
                conversation_id: topic.clone(),
                state: "running".to_owned(),
                step: Some(super::background::step_line(&step)),
            });
        }
        steps.push(step);
    }
    (steps, extra)
}

/// Plans and runs `question`'s reads (see the module); `None` for a
/// question about no records.
#[must_use]
pub fn gather(
    state: &Arc<AppState>,
    question: &str,
    reading: &Reading,
    chips: Vec<Issued>,
    on_device: bool,
    live: Option<&(String, String)>,
    stop: &crate::features::ai::engine::Stop,
) -> Option<Gathered> {
    let plan = plan(question, reading, &chips)?;
    let now = state.notifier.clock().now;
    let reads = super::tools::app_reads::AppReads::new(state, now);
    let mut refs = RefTable::with_chips(chips);
    let words = vec![question.to_owned()];
    let base = Base {
        reads: &reads,
        on_device,
        last_messages: crate::features::conversations::last_messages::enabled(state),
        stop,
        now_ms: now,
        lang: reading.lang,
        user_words: &words,
    };
    let (steps, extra) = run(&plan, &base, &mut refs, live);
    let count_of = plan
        .calls
        .iter()
        .find(|c| c.tool == "count")
        .and_then(|c| c.args["of"].as_str().map(str::to_owned));
    Some(Gathered {
        count_of,
        steps,
        refs,
        extra,
        as_count: plan.as_count,
        how_to: plan.how_to,
    })
}

#[cfg(test)]
#[path = "planned_tests.rs"]
mod tests;
