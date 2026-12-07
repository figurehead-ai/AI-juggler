//! A fake Bot model for the tests (AJ-E3825): it counts every
//! generation, so a reply made without one is caught, and answers by a
//! rule the test gives (a report's text), or by default as the loop's
//! `answer` saying "8.".
//!
//! ADR-0040 §11's step mode ([`Fake::steps`]): the agent loop's steps
//! answered in order from a script of [`ScriptStep`]s, the last repeated.

use std::cell::{Cell, RefCell};

use crate::features::ai::engine::{Draft, Finish, Request, Stop, Usage};
use crate::features::ai::run::{AiEngineState, AiEngineStatusInfo, AiFailure, Generated};
pub use crate::features::ai::scripted::ScriptStep;

use super::model::BotModel;

/// What the fake writes for a request.
pub type Rule = Box<dyn Fn(&Request) -> Result<String, AiFailure>>;

/// The fake.
pub struct Fake {
    rule: Rule,
    /// The step mode's script (empty: the rule answers).
    script: Vec<ScriptStep>,
    /// The window it reports, in tokens.
    pub window: u32,
    /// Generations asked for.
    pub calls: Cell<u32>,
    /// The requests, in order.
    pub requests: RefCell<Vec<Request>>,
    /// The lane each agent step asked for, in order (`None`: the
    /// question's own rule).
    pub lanes: RefCell<Vec<Option<crate::features::ai::broker::Lane>>>,
    /// 0.5.7: a fake embedder (none: no embeddings, the words rank
    /// alone).
    pub embedder: Option<Embedder>,
    /// 0.5.7: a fake language recognizer (none: the words read the
    /// language).
    pub recognizer: Option<Recognizer>,
    /// The engine it says it runs on.
    engine: String,
}

/// A fake embedder: a text's embedding.
pub type Embedder = Box<dyn Fn(&str) -> crate::features::ai::engine::Embedding>;

/// A fake language recognizer: a text's guess.
pub type Recognizer = Box<dyn Fn(&str) -> crate::features::ai::engine::LanguageGuess>;

/// The default rule: the loop's `answer` saying "8." and citing nothing.
pub fn default_rule(_request: &Request) -> Result<String, AiFailure> {
    ScriptStep::answer(&[("8.", &[])], false)
        .draft()
        .map(|draft| draft.text)
}

impl Fake {
    /// The fake in step mode, every step the default rule's answer.
    #[must_use]
    pub fn new() -> Self {
        Self::steps(vec![ScriptStep::answer(&[("8.", &[])], false)])
    }

    /// The fake with `rule`.
    #[must_use]
    pub fn with(rule: Rule) -> Self {
        Self {
            rule,
            script: Vec::new(),
            window: 4096,
            calls: Cell::new(0),
            requests: RefCell::new(Vec::new()),
            lanes: RefCell::new(Vec::new()),
            embedder: None,
            recognizer: None,
            engine: "apple_builtin".to_owned(),
        }
    }

    /// The fake in step mode: each generation answers the next of
    /// `script` (the last repeated).
    #[must_use]
    pub fn steps(script: Vec<ScriptStep>) -> Self {
        Self {
            script,
            ..Self::with(Box::new(default_rule))
        }
    }

    /// The same fake with an embedder: its engine is named apart from
    /// every other fake's, so the descriptions' vectors each keeps
    /// ([`super::meaning`]) are its own.
    #[must_use]
    pub fn with_embedder(self, embedder: Embedder) -> Self {
        static EMBEDDERS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
        let n = EMBEDDERS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Self {
            embedder: Some(embedder),
            engine: format!("apple_builtin (fake embedder {n})"),
            ..self
        }
    }

    /// The same fake with a language recognizer.
    #[must_use]
    pub fn with_recognizer(self, recognizer: Recognizer) -> Self {
        Self {
            recognizer: Some(recognizer),
            ..self
        }
    }

    /// The same fake reporting a `window`-token context.
    #[must_use]
    pub fn with_window(self, window: u32) -> Self {
        Self { window, ..self }
    }
}

impl Default for Fake {
    fn default() -> Self {
        Self::new()
    }
}

impl BotModel for Fake {
    fn status(&self) -> AiEngineStatusInfo {
        AiEngineStatusInfo {
            state: AiEngineState::Running,
            model_id: Some("apple-on-device".to_owned()),
            model_name: Some("Apple's on-device model".to_owned()),
            short_name: Some("Apple on-device".to_owned()),
            engine: Some(self.engine.clone()),
            version: Some("26.1".to_owned()),
            context_tokens: Some(self.window),
            ..AiEngineStatusInfo::default()
        }
    }

    /// In step mode only: the rule answers as an engine without guided
    /// steps does (the single-shot path, ADR-0040 §8).
    fn runs_steps(&self) -> bool {
        !self.script.is_empty()
    }

    fn tool_protocol(&self) -> crate::features::ai::engine::ToolProtocol {
        crate::features::ai::engine::ToolProtocol::Json
    }

    fn embed(
        &self,
        texts: &[String],
        _language: &str,
    ) -> Result<Vec<crate::features::ai::engine::Embedding>, String> {
        let embedder = self.embedder.as_ref().ok_or("no embeddings")?;
        Ok(texts.iter().map(|t| embedder(t)).collect())
    }

    fn languages(
        &self,
        texts: &[String],
    ) -> Result<Vec<crate::features::ai::engine::LanguageGuess>, String> {
        let recognizer = self.recognizer.as_ref().ok_or("no recognizer")?;
        Ok(texts.iter().map(|t| recognizer(t)).collect())
    }

    fn generate_in(
        &self,
        request: &Request,
        stop: &Stop,
        lane: Option<crate::features::ai::broker::Lane>,
    ) -> Result<Generated, AiFailure> {
        self.lanes.borrow_mut().push(lane);
        self.generate(request, stop)
    }

    fn generate(&self, request: &Request, _stop: &Stop) -> Result<Generated, AiFailure> {
        let n = self.calls.get();
        self.calls.set(n + 1);
        self.requests.borrow_mut().push(request.clone());
        let draft = if self.script.is_empty() {
            Draft {
                text: (self.rule)(request)?,
                finish: Finish::Stop,
                usage: Usage::default(),
                calls: Vec::new(),
            }
        } else {
            let at = usize::try_from(n).unwrap_or(usize::MAX);
            self.script
                .get(at.min(self.script.len().saturating_sub(1)))
                .map_or(Err(AiFailure::TimedOut), ScriptStep::draft)?
        };
        Ok(Generated {
            draft: Draft {
                usage: Usage {
                    input: Some(300),
                    output: None,
                },
                ..draft
            },
            model_name: "Apple's on-device model".to_owned(),
            version: Some("26.1".to_owned()),
            context_tokens: self.window,
            ms: 5,
        })
    }
}
