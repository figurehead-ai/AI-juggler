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
    /// 0.5.11: why its route can't serve (no window reported); `None`:
    /// it serves.
    pub unrouted: Option<crate::features::ai::run::AiFailure>,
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
    /// 0.5.11: the model it says answers (its adapter's key).
    model_id: &'static str,
    /// 0.5.10 (AJ-E3888): what the setup walk's guided step chooses
    /// (`agent::seeded::walk`); kept apart from the script, the calls and
    /// the requests, so a test's loop steps stay as written.
    pub walk: &'static str,
    /// The walk steps asked, in order.
    pub walks: RefCell<Vec<Request>>,
    /// 0.5.10 (run 11): the rule answers in step mode (the loop's steps,
    /// each request's own answer).
    rule_steps: bool,
    /// How long each generation says it took (the wall's tests: a slow
    /// engine's steps without waiting for them).
    pub step_ms: u64,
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
    /// The first request this fake got for `question`, asked from
    /// `screen` on `fx`'s fixture (the request-shape tests' one ask).
    pub fn first_request_on(
        &self,
        fx: &super::personas::Fixture,
        screen: &super::personas::bank::Screen,
        question: &str,
    ) -> Request {
        let input = super::dto::BotAskInput {
            here: Some(super::personas::here_of(fx, screen)),
            ..super::dto::BotAskInput::asking(question)
        };
        let _ = super::commands::bot_ask_with(&fx.state, &input, self).unwrap();
        self.requests.borrow()[0].clone()
    }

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
            unrouted: None,
            calls: Cell::new(0),
            requests: RefCell::new(Vec::new()),
            lanes: RefCell::new(Vec::new()),
            embedder: None,
            recognizer: None,
            engine: "apple_builtin".to_owned(),
            model_id: "apple-on-device",
            walk: "go_on",
            walks: RefCell::new(Vec::new()),
            rule_steps: false,
            step_ms: 5,
        }
    }

    /// The fake in step mode, each step answered by `rule` from its own
    /// request (a loop per project, each answered as its question asks).
    #[must_use]
    pub fn stepping(rule: Rule) -> Self {
        Self {
            rule_steps: true,
            ..Self::with(rule)
        }
    }

    /// The same fake saying model `id` answers (0.5.11: a model with no
    /// adapter, or another's).
    #[must_use]
    pub fn answering_as(self, id: &'static str) -> Self {
        Self {
            model_id: id,
            ..self
        }
    }

    /// The same fake with the setup walk's step choosing `way`.
    #[must_use]
    pub fn walking(self, way: &'static str) -> Self {
        Self { walk: way, ..self }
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

    /// A run that finds "api" in the records, then answers that api is
    /// working, citing `r1`.
    #[must_use]
    pub fn finds_api() -> Self {
        Self::steps(vec![
            ScriptStep::call(
                "records",
                serde_json::json!({"action": "find", "words": "api"}),
            ),
            ScriptStep::answer(&[("\u{201c}api\u{201d} is working.", &["r1"])], true),
        ])
    }

    /// The fake embedding each text by `embed`, counting each embedding
    /// into `embedded`.
    #[must_use]
    pub fn counting(
        embedded: &std::rc::Rc<Cell<usize>>,
        embed: fn(&str) -> crate::features::ai::engine::Embedding,
    ) -> Self {
        let embedded = std::rc::Rc::clone(embedded);
        Self::new().with_embedder(Box::new(move |text| {
            embedded.set(embedded.get() + 1);
            embed(text)
        }))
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

    /// The same fake with a route that can't serve, for `failure`: its
    /// status says why and gives no window.
    #[must_use]
    pub fn unrouted(self, failure: crate::features::ai::run::AiFailure) -> Self {
        Self {
            unrouted: Some(failure),
            ..self
        }
    }
}

impl Default for Fake {
    fn default() -> Self {
        Self::new()
    }
}

impl BotModel for Fake {
    fn status(&self) -> AiEngineStatusInfo {
        if let Some(failure) = self.unrouted {
            return AiEngineStatusInfo {
                state: AiEngineState::Failed,
                failure: Some(failure),
                ..AiEngineStatusInfo::default()
            };
        }
        AiEngineStatusInfo {
            state: AiEngineState::Running,
            model_id: Some(self.model_id.to_owned()),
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
        self.rule_steps || !self.script.is_empty()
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
        if request.shape.as_ref().and_then(|s| s["name"].as_str()) == Some("Walk") {
            self.walks.borrow_mut().push(request.clone());
            return Ok(Generated {
                draft: Draft {
                    text: serde_json::json!({ "way": self.walk }).to_string(),
                    finish: Finish::Stop,
                    usage: Usage::default(),
                    calls: Vec::new(),
                },
                model_name: "Apple's on-device model".to_owned(),
                version: Some("26.1".to_owned()),
                context_tokens: self.window,
                ms: 5,
            });
        }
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
            ms: self.step_ms,
        })
    }
}

/// Apple's embeddings (and, when it `recognizes`, its language
/// recognizer) through the built helper `AIJ_APPLE_AI_HELPER` names, as
/// Bot's turn asks them: the checks run by hand on a Mac with the helper.
pub struct AppleHelper {
    apple: crate::features::ai::engines::apple::Apple,
    /// The engine it says it runs on: each check's own name, so the
    /// vectors the fakes keep stay under theirs.
    engine: &'static str,
    recognizes: bool,
}

impl AppleHelper {
    /// The helper `AIJ_APPLE_AI_HELPER` names, probed.
    ///
    /// # Panics
    ///
    /// When `AIJ_APPLE_AI_HELPER` names none.
    #[must_use]
    #[allow(clippy::expect_used, reason = "a test: no helper fails the check")]
    pub fn probed(engine: &'static str, recognizes: bool) -> Self {
        use crate::features::ai::engine::AiEngine;
        let helper = std::env::var_os("AIJ_APPLE_AI_HELPER")
            .map(std::path::PathBuf::from)
            .expect("AIJ_APPLE_AI_HELPER names the built helper");
        let model = Self {
            apple: crate::features::ai::engines::apple::Apple::with_program(Some(helper)),
            engine,
            recognizes,
        };
        model.apple.probe();
        model
    }

    fn stop() -> Stop {
        Stop::at(std::time::Instant::now() + std::time::Duration::from_secs(5))
    }
}

impl BotModel for AppleHelper {
    fn status(&self) -> AiEngineStatusInfo {
        AiEngineStatusInfo {
            state: AiEngineState::Running,
            engine: Some(self.engine.to_owned()),
            ..AiEngineStatusInfo::default()
        }
    }

    fn generate(&self, _request: &Request, _stop: &Stop) -> Result<Generated, AiFailure> {
        Err(AiFailure::TimedOut)
    }

    fn embed(
        &self,
        texts: &[String],
        language: &str,
    ) -> Result<Vec<crate::features::ai::engine::Embedding>, String> {
        use crate::features::ai::engine::AiEngine;
        self.apple
            .embed(texts, language, &Self::stop())
            .map_err(|e| format!("{e:?}"))
    }

    fn languages(
        &self,
        texts: &[String],
    ) -> Result<Vec<crate::features::ai::engine::LanguageGuess>, String> {
        use crate::features::ai::engine::AiEngine;
        if !self.recognizes {
            return Err("this model has no language recognizer".to_owned());
        }
        self.apple
            .languages(texts, &Self::stop())
            .map_err(|e| format!("{e:?}"))
    }
}
