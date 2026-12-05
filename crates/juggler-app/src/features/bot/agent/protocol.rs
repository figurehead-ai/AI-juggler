//! ADR-0040 §4: what a step offers and how its calls come back.
//!
//! **The JSON protocol as built.** The helpers' small schema form has no
//! union (no `anyOf`): one object can't hold "the arguments of whichever
//! tool `name` names". So a step's guided output is one object keyed by
//! the offered tools, each a list of zero or one call of that tool's
//! arguments: `{"search_records": [{…}], "clock_env": [], …, "answer": []}`.
//! It holds the same calls as `{"calls": [{"name", "arguments"}]}`, every
//! engine with guided output can be held to it (the Apple helper's
//! protocol 2 unchanged, the local helper's grammar), and a name outside
//! the offer can't be written. At most [`PARALLEL_CALLS`] calls are run;
//! `answer` must be the only call of its step.
//!
//! **Native** (Apple's `Tool`, a GGUF template's tools): the calls come
//! back in [`Draft::calls`]; [`parse`] reads either.

use serde_json::{Value, json};

use crate::features::ai::engine::{
    Draft, Finish, OfferedTool, ToolCallDraft, ToolOffer, ToolProtocol,
};
use crate::features::ai::tools::registry::ToolRegistry;
use crate::features::ai::tools::{EngineReach, RefKind, RefTable, ToolSpec, shape};

/// The most calls one step runs.
pub const PARALLEL_CALLS: usize = 3;

/// The control tools' names (§2.1).
pub const NOTE: &str = "note";
/// See [`NOTE`].
pub const DELEGATE: &str = "delegate";
/// See [`NOTE`].
pub const ANSWER: &str = "answer";
/// The Draft tool that offers a background job (§3.3).
pub const START_JOB: &str = "start_background_job";

/// The `answer` tool's arguments' shape.
#[must_use]
pub fn answer_shape() -> Value {
    shape::object(
        "Answer",
        &[
            (
                "sentences",
                "One to three short sentences, each with the handles of the records it rests on.",
                shape::list(
                    shape::object(
                        "Sentence",
                        &[
                            ("text", "The sentence, plain text.", shape::text()),
                            (
                                "refs",
                                "Handles it rests on (r1, @1); empty for none.",
                                shape::list(shape::text(), 0, 4),
                            ),
                        ],
                    ),
                    1,
                    3,
                ),
            ),
            (
                "about_their_work",
                "True when the answer is about the user's sessions, tasks, accounts or other work.",
                shape::yes_no(),
            ),
        ],
    )
}

fn note_shape() -> Value {
    shape::object(
        "Note",
        &[
            (
                "text",
                "What you learned or plan, at most 200 characters.",
                shape::text(),
            ),
            (
                "refs",
                "Handles it came from.",
                shape::list(shape::text(), 0, 5),
            ),
        ],
    )
}

fn delegate_shape() -> Value {
    shape::object(
        "Delegate",
        &[
            (
                "task",
                "The sub-agent's task, at most 300 characters.",
                shape::text(),
            ),
            (
                "refs",
                "Handles it needs, at most 5.",
                shape::list(shape::text(), 0, 5),
            ),
        ],
    )
}

fn start_job_shape() -> Value {
    shape::object(
        "StartBackgroundJob",
        &[("why", "Why it needs longer, in a few words.", shape::text())],
    )
}

/// One offered tool: name, line and shape.
#[derive(Clone, Debug, PartialEq)]
pub struct Offered {
    /// Its name.
    pub name: &'static str,
    /// Its line for the model.
    pub summary: &'static str,
    /// Its arguments' shape.
    pub args: Value,
}

fn of_spec(spec: &ToolSpec) -> Offered {
    Offered {
        name: spec.name,
        summary: spec.summary,
        args: (spec.args)(),
    }
}

/// What the run holds, for the offer (§4.3).
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts of one step's offer, each read by one rule of §4.3"
)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Holds {
    /// The engine's window, in tokens.
    pub window: u32,
    /// The engine runs on this computer.
    pub on_device: bool,
    /// `delegate` may be offered (steps left, the kind allows it).
    pub delegate: bool,
    /// `start_background_job` may be offered (a foreground run's forced
    /// last step on long work).
    pub start_job: bool,
    /// Only `answer` (and the background-job offer) is offered: the
    /// forced last step.
    pub answer_only: bool,
    /// Draft tools may be offered (never to a sub-agent, §5).
    pub drafts: bool,
    /// 0.5.5 J22 §3.3: the specialist tools the asked kinds route in
    /// (the kind registry's `routes`), in the order the question named
    /// them.
    pub routes: [Option<&'static str>; 3],
}

/// J22 §3.3: the reads every step offers.
pub const CORE: [&str; 3] = ["search_records", "count", "get_record"];

/// The routed tools a question's own words ask for, offered ahead of
/// the ones its chips bring in.
pub const ASKED_FIRST: [&str; 3] = ["pool_messages", "settings_read", "draft_report_prefs"];

/// J22 §3.3: the most tools routed in besides [`CORE`].
pub const ROUTED_MAX: usize = 2;

/// The tools a step offers (J22 §3.3, replacing ADR-0040 §4.3's "every
/// tool from 8,192"): [`CORE`] and at most [`ROUTED_MAX`] routed by code,
/// on every window; never an on-device-only tool to an engine off this
/// computer, never a tool taken out (`out`).
#[must_use]
pub fn offer(
    registry: &ToolRegistry,
    refs: &RefTable,
    holds: Holds,
    out: &[String],
) -> Vec<Offered> {
    let mut offered = Vec::new();
    if !holds.answer_only {
        let has = |kind: RefKind| {
            refs.chips().iter().any(|c| c.kind == kind)
                || refs.rows().any(|r| RefKind::of_row(r.kind) == kind)
        };
        // 0.5.5 J22 §3.3: at most six tools a step on every window: the
        // core reads, at most two routed by code (the refs held first,
        // then the asked kinds' own tools), and `answer`.
        let mut routed: Vec<&str> = Vec::new();
        // What the question's own words ask for comes first: a pool's
        // messages, the settings, a report setting to draft.
        routed.extend(
            holds
                .routes
                .iter()
                .flatten()
                .copied()
                .filter(|name| ASKED_FIRST.contains(name)),
        );
        if has(RefKind::FeedItem) {
            routed.extend(["feed_item", "history"]);
        }
        if has(RefKind::Session) {
            routed.push("session_turns");
        }
        if has(RefKind::Pool) || has(RefKind::Task) {
            routed.extend(["pools", "tasks"]);
        }
        routed.extend(holds.routes.iter().flatten().copied());
        let usable = |name: &str| {
            registry.get(name).is_some_and(|tool| {
                let spec = tool.spec();
                !(out.iter().any(|o| o == spec.name)
                    || (spec.engines == EngineReach::OnDeviceOnly && !holds.on_device)
                    || (spec.access == crate::features::ai::tools::Access::Draft && !holds.drafts))
            })
        };
        let mut chosen: Vec<&str> = Vec::new();
        for name in routed {
            if chosen.len() < ROUTED_MAX && usable(name) && !chosen.contains(&name) {
                chosen.push(name);
            }
        }
        for spec in registry.specs() {
            // A Draft tool only when routed in (ADR-0042 §6.2: a question
            // about how Bot reports), never all of them on every step.
            let wanted = CORE.contains(&spec.name) || chosen.contains(&spec.name);
            if wanted && usable(spec.name) {
                offered.push(of_spec(spec));
            }
        }
        offered.push(Offered {
            name: NOTE,
            summary: "Keep what you learned or your plan for the next steps (working notes, never shown as fact).",
            args: note_shape(),
        });
        if holds.delegate {
            offered.push(Offered {
                name: DELEGATE,
                summary: "Ask a sub-agent to read and answer one sub-question in its own context (one per session when many).",
                args: delegate_shape(),
            });
        }
    }
    if holds.start_job {
        offered.push(Offered {
            name: START_JOB,
            summary: "Offer to keep working on this in the background when it needs longer than this answer allows.",
            args: start_job_shape(),
        });
    }
    offered.push(Offered {
        name: ANSWER,
        summary: "Give the final answer, citing the handles of the records each sentence rests on.",
        args: answer_shape(),
    });
    offered
}

/// The offer as the engine seam carries it.
#[must_use]
pub fn tool_offer(offered: &[Offered], protocol: ToolProtocol) -> ToolOffer {
    ToolOffer {
        tools: offered
            .iter()
            .map(|o| OfferedTool {
                name: o.name.to_owned(),
                summary: o.summary.to_owned(),
                args: o.args.clone(),
            })
            .collect(),
        protocol,
    }
}

/// The JSON protocol's guided output shape for `offered`.
#[must_use]
pub fn step_shape(offered: &[Offered]) -> Value {
    let properties: Vec<(&str, &str, Value)> = offered
        .iter()
        .map(|o| (o.name, o.summary, shape::list(o.args.clone(), 0, 1)))
        .collect();
    shape::object("Step", &properties)
}

/// The tools section's lines: one per tool, name, line and arguments.
#[must_use]
pub fn tool_lines(offered: &[Offered]) -> Vec<String> {
    offered
        .iter()
        .map(|o| {
            let args = shape::property_names(&o.args);
            if args.is_empty() {
                format!("- {}: {}", o.name, o.summary)
            } else {
                format!("- {}({}): {}", o.name, args.join(", "), o.summary)
            }
        })
        .collect()
}

/// Why a step's output gave no calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Malformed {
    /// Not the step's shape.
    Shape,
    /// No call at all.
    Empty,
    /// `answer` beside other calls.
    AnswerNotAlone,
}

impl Malformed {
    /// Its code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Shape => "malformed",
            Self::Empty => "no_call",
            Self::AnswerNotAlone => "answer_not_alone",
        }
    }
}

/// A native step that ended in plain words instead of a call (Apple's
/// framework lets the model reply; guided output never writes anything
/// but JSON): read as `answer` with those words and no record, so the
/// general route's checks decide whether it is shown (§2.6).
fn replied(draft: &Draft, offered: &[Offered]) -> Result<Vec<ToolCallDraft>, Malformed> {
    let text = draft.text.trim();
    if text.is_empty() || draft.finish != Finish::Stop || !offered.iter().any(|o| o.name == ANSWER)
    {
        return Err(Malformed::Shape);
    }
    Ok(vec![ToolCallDraft {
        name: ANSWER.to_owned(),
        arguments: json!({
            "sentences": [{ "text": text, "refs": [] }],
            "about_their_work": false,
        }),
    }])
}

/// A step's calls: native ones from [`Draft::calls`], else the JSON
/// protocol's object; at most [`PARALLEL_CALLS`] (the rest dropped, in
/// the offer's order).
///
/// # Errors
///
/// [`Malformed`]: the model's output gave no call to run.
pub fn parse(draft: &Draft, offered: &[Offered]) -> Result<Vec<ToolCallDraft>, Malformed> {
    let mut calls = if draft.calls.is_empty() {
        let Ok(value) = serde_json::from_str::<Value>(draft.text.trim()) else {
            return replied(draft, offered);
        };
        // A bare list of `{name, arguments}` reads as `{"calls": [...]}`.
        let value = match value {
            Value::Array(items) => json!({ "calls": items }),
            other => other,
        };
        let object = value.as_object().ok_or(Malformed::Shape)?;
        let mut calls = Vec::new();
        // In the offer's order, so a model's key order can't reorder.
        for o in offered {
            match object.get(o.name) {
                Some(Value::Array(items)) => {
                    calls.extend(items.iter().take(1).map(|arguments| ToolCallDraft {
                        name: o.name.to_owned(),
                        arguments: arguments.clone(),
                    }));
                }
                // 2026-12-03, the gate's loop run: Apple's model wrote
                // `{"answer": {…}}`, one call as an object rather than a
                // list of one; it reads as that one call (its arguments
                // are still checked against the tool's shape).
                Some(Value::Object(arguments)) => calls.push(ToolCallDraft {
                    name: o.name.to_owned(),
                    arguments: Value::Object(arguments.clone()),
                }),
                Some(Value::Null) | None => {}
                Some(_) => return Err(Malformed::Shape),
            }
        }
        // A `{"calls": [...]}` object (the ADR's first form) reads too.
        if calls.is_empty()
            && let Some(Value::Array(items)) = object.get("calls")
        {
            for item in items {
                let name = item["name"].as_str().ok_or(Malformed::Shape)?;
                calls.push(ToolCallDraft {
                    name: name.to_owned(),
                    arguments: item.get("arguments").cloned().unwrap_or(json!({})),
                });
            }
        }
        calls
    } else {
        draft.calls.clone()
    };
    if calls.is_empty() {
        return Err(Malformed::Empty);
    }
    if calls.len() > 1 && calls.iter().any(|c| c.name == ANSWER) {
        return Err(Malformed::AnswerNotAlone);
    }
    calls.truncate(PARALLEL_CALLS);
    Ok(calls)
}

#[cfg(test)]
mod parse_tests {
    use super::*;
    use crate::features::ai::engine::{Draft, Finish};

    fn draft(text: &str) -> Draft {
        Draft {
            text: text.to_owned(),
            finish: Finish::Stop,
            usage: crate::features::ai::engine::Usage::default(),
            calls: Vec::new(),
        }
    }

    fn offered() -> Vec<Offered> {
        ["count", ANSWER]
            .into_iter()
            .map(|name| Offered {
                name,
                summary: "",
                args: json!({}),
            })
            .collect()
    }

    /// The gate's loop run (2026-12-03): Apple's model wrote one call as an
    /// object (`{"answer": {…}}`) and a step as a bare list of calls; both
    /// read as the calls they are, and a value that is neither is still
    /// malformed.
    #[test]
    fn one_call_as_an_object_and_a_bare_list_read_as_calls() {
        let one = parse(
            &draft(r#"{"answer": {"sentences": [], "about_their_work": false}}"#),
            &offered(),
        )
        .unwrap();
        assert_eq!(one[0].name, ANSWER);
        let list = parse(
            &draft(r#"[{"name": "count", "arguments": {"of": "pools"}}]"#),
            &offered(),
        )
        .unwrap();
        assert_eq!(list[0].name, "count");
        assert_eq!(list[0].arguments["of"], "pools");
        assert_eq!(
            parse(&draft(r#"{"count": 3}"#), &offered()).unwrap_err(),
            Malformed::Shape
        );
    }
}
