//! A test model for D-149's jobs: answers in order (the last repeated),
//! keeps every request; `FAIL` answers with a timed-out engine.
//!
//! ADR-0040 §11's step mode: [`ScriptStep`]s answer an agent's steps in
//! order: the JSON protocol's calls, native calls, malformed output, an
//! unknown tool, bad arguments, a repeat or an answer, or a failure.

use std::cell::RefCell;

use super::engine::{Draft, Finish, Request, Stop, ToolCallDraft, Usage};
use super::run::{AiFailure, JobModel};

/// One scripted step (ADR-0040 §11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptStep {
    /// Guided output text: the JSON protocol's calls, or anything
    /// malformed.
    Text(String),
    /// Native tool calls, ending the step at them ([`Finish::Calls`]).
    Native(Vec<ToolCallDraft>),
    /// The engine fails.
    Fail(AiFailure),
    /// Text the model's token limit stopped partway ([`Finish::Length`]).
    Cut(String),
}

impl ScriptStep {
    /// The JSON protocol's step: `{"calls": [{"name", "arguments"}]}`.
    #[must_use]
    pub fn calls(calls: &[(&str, serde_json::Value)]) -> Self {
        let calls: Vec<serde_json::Value> = calls
            .iter()
            .map(|(name, arguments)| serde_json::json!({ "name": name, "arguments": arguments }))
            .collect();
        Self::Text(serde_json::json!({ "calls": calls }).to_string())
    }

    /// One call, JSON protocol.
    #[must_use]
    pub fn call(name: &str, arguments: serde_json::Value) -> Self {
        Self::calls(&[(name, arguments)])
    }

    /// The `answer` control call: each sentence with the refs it cites.
    #[must_use]
    pub fn answer(sentences: &[(&str, &[&str])], about_their_work: bool) -> Self {
        let sentences: Vec<serde_json::Value> = sentences
            .iter()
            .map(|(text, refs)| serde_json::json!({ "text": text, "refs": refs }))
            .collect();
        Self::call(
            "answer",
            serde_json::json!({ "sentences": sentences, "about_their_work": about_their_work }),
        )
    }

    /// What an engine gives for this step.
    ///
    /// # Errors
    ///
    /// [`ScriptStep::Fail`]'s failure.
    pub fn draft(&self) -> Result<Draft, AiFailure> {
        match self {
            Self::Text(text) => Ok(Draft {
                text: text.clone(),
                finish: Finish::Stop,
                usage: Usage::default(),
                calls: Vec::new(),
            }),
            Self::Native(calls) => Ok(Draft {
                text: String::new(),
                finish: Finish::Calls,
                usage: Usage::default(),
                calls: calls.clone(),
            }),
            Self::Fail(failure) => Err(*failure),
            Self::Cut(text) => Ok(Draft {
                text: text.clone(),
                finish: Finish::Length,
                usage: Usage::default(),
                calls: Vec::new(),
            }),
        }
    }
}

/// See the module.
pub struct Scripted {
    steps: Vec<ScriptStep>,
    /// Every request, in order.
    pub seen: RefCell<Vec<Request>>,
}

impl Scripted {
    /// A model answering `answers`.
    #[must_use]
    pub fn new(answers: &[&'static str]) -> Self {
        Self::steps(
            answers
                .iter()
                .map(|text| {
                    if *text == "FAIL" {
                        ScriptStep::Fail(AiFailure::TimedOut)
                    } else {
                        ScriptStep::Text((*text).to_owned())
                    }
                })
                .collect(),
        )
    }

    /// A model answering `steps` in order, the last repeated.
    #[must_use]
    pub fn steps(steps: Vec<ScriptStep>) -> Self {
        Self {
            steps,
            seen: RefCell::new(Vec::new()),
        }
    }

    /// The calls made.
    #[must_use]
    pub fn calls(&self) -> usize {
        self.seen.borrow().len()
    }
}

impl JobModel for Scripted {
    fn generate(&self, request: &Request, _stop: &Stop) -> Result<Draft, AiFailure> {
        let n = self.seen.borrow().len();
        self.seen.borrow_mut().push(request.clone());
        self.steps
            .get(n.min(self.steps.len().saturating_sub(1)))
            .map_or(Err(AiFailure::TimedOut), ScriptStep::draft)
    }
}
