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
//! the offer can't be written. At most [`PARALLEL_CALLS`] reads are run;
//! an `answer` beside them waits until they have run (`super::Run::calls`).
//!
//! **Native** (Apple's `Tool`, a GGUF template's tools): the calls come
//! back in [`Draft::calls`]; [`parse`] reads either.

use serde_json::{Value, json};

use crate::features::ai::engine::{
    Draft, Finish, OfferedTool, ToolCallDraft, ToolOffer, ToolProtocol,
};
use crate::features::ai::tools::registry::ToolRegistry;
use crate::features::ai::tools::{EngineReach, ToolSpec, shape};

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

/// The `answer` tool's arguments' shape; the acts its `did` list names
/// are the app's registry's ([`answer_shape_for`]).
#[must_use]
pub fn answer_shape() -> Value {
    answer_shape_for(&super::did::acts(
        &crate::features::ai::tools::registry::shared(),
    ))
}

/// [`answer_shape`], its `did` list naming `acts` (AJ-E3879: last, so the
/// model states what its sentences say it did, once they are written).
#[must_use]
pub fn answer_shape_for(acts: &[&str]) -> Value {
    let fields = [
        (
            "sentences",
            "The answer to what was asked in one short sentence, then at most three more short sentences, one fact each (never facts joined by \u{201c};\u{201d}), each with the handles of the records it rests on.",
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
                // 0.5.11 (the 0.5.70 gate's dropped facts, longrun 48: the
                // text promises four sentences and the list held three, so
                // a third fact was cut): as many as the text says.
                1,
                4,
            ),
        ),
        (
            "about_their_work",
            "True when the answer is about the user's sessions, tasks, accounts or other work.",
            shape::yes_no(),
        ),
        (
            "did",
            "What your answer says you did in this turn: each the tool that did it and the record it touched; one entry with act none when you only read and answered.",
            super::did::shape(acts),
        ),
    ];
    shape::object("Answer", &fields)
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
    /// `note` is offered: a background job's working notes, which its
    /// next slice resumes from (§6.3); a question's run has none.
    pub note: bool,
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

/// The tools a step offers (0.5.6, `docs/design/bot-north-star.md` §4,
/// replacing J22 §3.3's routing): the one fixed set
/// ([`crate::features::bot::tools::fixed::FIXED`]) on every step,
/// whatever the question says; never an on-device-only tool to an engine
/// off this computer, never a Draft tool where drafts can't be offered,
/// never a tool taken out (`out`). `answer` closes the offer; a native
/// engine is never shown it (a plain reply is its answer, [`shown`]).
#[must_use]
pub fn offer(registry: &ToolRegistry, holds: Holds, out: &[String]) -> Vec<Offered> {
    let mut offered = Vec::new();
    if !holds.answer_only {
        for name in crate::features::bot::tools::fixed::FIXED {
            let Some(tool) = registry.get(name) else {
                continue;
            };
            let spec = tool.spec();
            let usable = !(out.iter().any(|o| o == spec.name)
                || (spec.engines == EngineReach::OnDeviceOnly && !holds.on_device)
                || (spec.access == crate::features::ai::tools::Access::Draft && !holds.drafts));
            if usable {
                offered.push(of_spec(spec));
            }
        }
        if holds.note {
            offered.push(Offered {
                name: NOTE,
                summary: "Keep what you learned or your plan for the next steps (working notes, never shown as fact).",
                args: note_shape(),
            });
        }
        if holds.delegate {
            offered.push(Offered {
                name: DELEGATE,
                summary: "Ask a sub-agent to answer one part of a question with several parts, or long background work, in its own context. Never to read a record already in your context.",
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
        summary: "The final answer, each sentence citing its records' handles.",
        args: answer_shape_for(&super::did::acts(registry)),
    });
    offered
}

/// The offer as the engine seam carries it.
#[must_use]
pub fn tool_offer(offered: &[Offered], protocol: ToolProtocol) -> ToolOffer {
    ToolOffer {
        tools: shown(offered, protocol)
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

/// The offered tools a model is shown: under the native protocol every
/// one but `answer` (0.5.6: a plain reply is the answer, so the model never
/// retypes records into an answer's shape; the 12-03 amendment's cause).
pub fn shown(offered: &[Offered], protocol: ToolProtocol) -> impl Iterator<Item = &Offered> {
    offered
        .iter()
        .filter(move |o| !(protocol == ToolProtocol::Native && o.name == ANSWER))
}

/// The tools section's lines: one per tool, name, line and arguments.
#[must_use]
pub fn tool_lines(offered: &[Offered], protocol: ToolProtocol) -> Vec<String> {
    shown(offered, protocol)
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
}

impl Malformed {
    /// Its code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Shape => "malformed",
            Self::Empty => "no_call",
        }
    }
}

/// A native step that ended in plain words instead of a call (Apple's
/// framework lets the model reply; guided output never writes anything
/// but JSON): read as `answer` with those words, marked `plain` (0.5.6:
/// the reply is the native answer; it is held to the step's context and
/// its records are cited by code, `super::given`).
fn replied(draft: &Draft, offered: &[Offered]) -> Result<Vec<ToolCallDraft>, Malformed> {
    let text = draft.text.trim();
    // 0.5.11 (#312): a reply the model's token limit stopped partway is
    // still its reply, marked `cut`: the loop sends it back once as too
    // long (`ending.rs`); code never trims or finishes it.
    let cut = draft.finish == Finish::Length;
    if text.is_empty()
        || !(draft.finish == Finish::Stop || cut)
        || !offered.iter().any(|o| o.name == ANSWER)
    {
        return Err(Malformed::Shape);
    }
    Ok(vec![ToolCallDraft {
        name: ANSWER.to_owned(),
        arguments: json!({
            "sentences": [{ "text": text, "refs": [] }],
            "about_their_work": false,
            "plain": true,
            "cut": cut,
        }),
    }])
}

/// 0.5.6 (the gate's runs 7 to 10): under the native protocol `answer` is
/// never shown, so an answer object a model writes as text is its reply
/// retyped: its words are read as a plain reply (cites by code,
/// [`super::given`]), the small model's own handles set aside.
#[must_use]
pub fn as_reply(calls: Vec<ToolCallDraft>) -> Vec<ToolCallDraft> {
    calls
        .into_iter()
        .map(|call| {
            if call.name != ANSWER || call.arguments["plain"].as_bool() == Some(true) {
                return call;
            }
            let said: Vec<String> = call.arguments["sentences"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|s| s["text"].as_str())
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(|t| {
                    // A quote that ends the sentence ends it ("…production?'").
                    let closed = t.trim_end_matches(['\'', '"', '\u{201d}', '\u{2019}', ')']);
                    if closed.ends_with(['.', '!', '?']) {
                        t.to_owned()
                    } else {
                        // The control run, must 6: "… went out;" ends
                        // as a sentence does, never ";.".
                        format!("{}.", t.trim_end_matches([';', ',']).trim_end())
                    }
                })
                .collect();
            if said.is_empty() {
                return call;
            }
            ToolCallDraft {
                name: ANSWER.to_owned(),
                arguments: json!({
                    "sentences": [{ "text": said.join(" "), "refs": [] }],
                    "about_their_work": false,
                    "plain": true,
                }),
            }
        })
        .collect()
}

/// A step's calls: native ones from [`Draft::calls`], else the JSON
/// protocol's object; at most [`PARALLEL_CALLS`] (the rest dropped, in
/// the offer's order).
///
/// # Errors
///
/// [`Malformed`]: the model's output gave no call to run.
pub fn parse(draft: &Draft, offered: &[Offered]) -> Result<Vec<ToolCallDraft>, Malformed> {
    parse_ranked(draft, offered, &[])
}

/// [`parse`], the calls on a record in `first` (what needs the user, in
/// the order its line says them) kept ahead of the rest before the cut.
/// The final bank (must 9, 15, 44: six reads asked, the first three run):
/// login-flow, the needs line's first item, was the read dropped.
///
/// # Errors
///
/// As [`parse`].
pub fn parse_ranked(
    draft: &Draft,
    offered: &[Offered],
    first: &[String],
) -> Result<Vec<ToolCallDraft>, Malformed> {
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
    // 0.5.7: `answer` beside reads is no malformed step (a guided object
    // has every tool's key, and Apple's model filled `answer` with a read
    // three times on the Nightly, each step lost: 26 s). The answer is
    // kept last, past the cut, for the loop to weigh against the reads.
    let answer = calls
        .iter()
        .position(|c| c.name == ANSWER)
        .map(|at| calls.remove(at));
    calls.sort_by_key(|call| {
        call.arguments["ref"]
            .as_str()
            .and_then(|handle| first.iter().position(|f| f == handle.trim()))
            .unwrap_or(usize::MAX)
    });
    calls.truncate(PARALLEL_CALLS);
    calls.extend(answer);
    Ok(calls)
}

/// [`parse_ranked`], ahead the reads on what the `prompt`'s needs line
/// names.
///
/// # Errors
///
/// As [`parse`].
pub fn parse_for(
    draft: &Draft,
    offered: &[Offered],
    prompt: &str,
) -> Result<Vec<ToolCallDraft>, Malformed> {
    parse_ranked(draft, offered, &needs_handles(prompt))
}

/// The handles the needs line gives, in its order ("The session
/// “login-flow” \[r4\] asks … The session “e2e-flake” \[r1\] …" → r4,
/// r1).
#[must_use]
pub fn needs_handles(prompt: &str) -> Vec<String> {
    let Some(line) = prompt
        .lines()
        .find(|l| l.contains("What needs you now (read by code"))
    else {
        return Vec::new();
    };
    line.split('[')
        .skip(1)
        .filter_map(|part| part.split_once(']').map(|(h, _)| h))
        .filter(|h| {
            h.len() >= 2 && h.starts_with('r') && h[1..].chars().all(|c| c.is_ascii_digit())
        })
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod parse_tests {
    #[test]
    fn needs_reads_are_kept_first_within_the_cut() {
        let prompt = "- What needs you now (read by code, complete): The session \u{201c}login-flow\u{201d} [r4] asks: \u{201c}Redis?\u{201d} The session \u{201c}e2e-flake\u{201d} [r1] is out of usage. (why: the question says \u{201c}happened\u{201d})";
        let first = needs_handles(prompt);
        assert_eq!(first, ["r4", "r1"]);
        let calls: Vec<serde_json::Value> = ["r1", "r2", "r3", "r4"]
            .iter()
            .map(|h| json!({"name": "records", "arguments": {"action": "open", "kind": "sessions", "ref": h}}))
            .collect();
        let draft = draft(&serde_json::to_string(&calls).unwrap());
        let offered = [Offered {
            name: "records",
            summary: "",
            args: json!({}),
        }];
        let kept: Vec<String> = parse_ranked(&draft, &offered, &first)
            .unwrap()
            .iter()
            .map(|c| c.arguments["ref"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(kept, ["r4", "r1", "r2"]);
    }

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

    /// 0.5.11 (#312): a reply the token limit stopped partway is still
    /// the model's reply, marked cut for the loop; any other unfinished
    /// text stays malformed.
    #[test]
    fn a_reply_stopped_at_the_limit_is_a_cut_reply() {
        let mut cut = draft("The task changelog became ready. The session \u{201c}");
        cut.finish = Finish::Length;
        let calls = parse_for(&cut, &offered(), "").unwrap();
        assert_eq!(calls[0].name, ANSWER);
        assert_eq!(calls[0].arguments["cut"], json!(true));
        assert_eq!(calls[0].arguments["plain"], json!(true));
        let whole = parse_for(&draft("All quiet."), &offered(), "").unwrap();
        assert_eq!(whole[0].arguments["cut"], json!(false));
        let mut other = draft("maybe whole");
        other.finish = Finish::Calls;
        assert!(parse_for(&other, &offered(), "").is_err());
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

    /// 0.5.6 (run 21): a native answer becomes plain words, each sentence
    /// ended once: a quote that ends one gets no extra period.
    #[test]
    fn a_native_answer_reads_as_plain_words_ended_once() {
        let calls = as_reply(vec![ToolCallDraft {
            name: ANSWER.to_owned(),
            arguments: json!({"sentences": [
                {"text": "The api session asks: 'Should I run it on staging?'", "refs": ["@1"]},
                {"text": "2 tasks are blocked", "refs": []},
            ]}),
        }]);
        assert_eq!(
            calls[0].arguments["sentences"][0]["text"],
            "The api session asks: 'Should I run it on staging?' 2 tasks are blocked."
        );
        assert_eq!(calls[0].arguments["plain"], true);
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
