//! 0.5.10 (AJ-E3888, the coordinator's ruling: a walk of confirmed steps
//! never rests on the small model's luck). While the setup walk is under
//! way, what the user types is read for the walk by the model in one
//! small guided step before the loop: go on, stop for now, skip this step
//! or a step by its id, as an enum (`shape::one_of`), so even this
//! computer's model can't miss it. Code then takes the step the model
//! chose as `draft` (what: setup), the same call the model would make;
//! the loop words the card. No word of the user's is matched by code
//! (north star §4: model reasoning, no keyword routing).
//!
//! On run 4 Apple's model answered "not now" with the user's counts and
//! "and what about tasks?" with "You have 0 tasks.", with the walk's line
//! in front of it saying how to pause or show a step.

use crate::features::ai::engine::{Decoding, Request, ToolCallDraft};
use crate::features::ai::tools::shape;
use crate::features::bot::setup::{LINE_LEAD, TOPICS, Topic, topic};

use super::super::RunSink;
use super::super::budget::RunKind;

/// The most tokens the walk's step writes (one enum value).
const WALK_TOKENS: u32 = 24;

/// The way that keeps the walk where it is.
const ON: &str = "go_on";
/// The way that pauses it.
const LATER: &str = "stop_for_now";
/// The way that skips the step offered.
const SKIP: &str = "skip_this_step";

/// The step offered now, read from the walk's own line (code's words:
/// "next “Adding your apps” (id add, 2 of 8)").
fn offered(line: &str) -> Option<&'static Topic> {
    let id = line.split("(id ").nth(1)?.split([',', ')']).next()?;
    topic(id.trim())
}

/// The `draft` words for the way the model chose, if it moves the walk:
/// `later`, `skip <the offered step>`, or another step's id.
fn words_for(way: &str, now: Option<&Topic>) -> Option<String> {
    match way {
        LATER => Some("later".to_owned()),
        SKIP => now.map(|t| format!("skip {}", t.id)),
        id => topic(id)
            .filter(|t| now.is_none_or(|now| now.id != t.id))
            .map(|t| t.id.to_owned()),
    }
}

impl super::super::Run<'_, '_> {
    /// 0.5.10 (AJ-E3888, the coordinator's ruling: a walk of confirmed
    /// steps never rests on the small model's luck): the setup way in the
    /// user clicked is a step in the walk's fixed order, so code takes it
    /// as `draft` (what: setup) before the model's first step; the model
    /// words the card from its facts. Only the button sets it, never the
    /// user's words; what they type is still the model's to read.
    pub(crate) fn take_setup(&mut self, sink: &mut dyn RunSink) {
        let Some(act) = self.goal.place.setup.clone() else {
            return;
        };
        if self.cx.kind != RunKind::Turn || !matches!(act.as_str(), "start" | "resume" | "next") {
            return;
        }
        let call = ToolCallDraft {
            name: "draft".to_owned(),
            arguments: serde_json::json!({ "what": "setup", "words": act }),
        };
        self.tool(&call, sink);
    }

    /// The walk's step for a typed turn while the walk is under way (see
    /// the module): one guided generation, then the step it chose taken
    /// as `draft`. A clicked way in is taken already (`take_setup`).
    pub(crate) fn read_walk(&mut self, sink: &mut dyn RunSink) {
        if self.cx.kind != RunKind::Turn || self.goal.place.setup.is_some() || self.draft.is_some()
        {
            return;
        }
        let Some(line) = self
            .you
            .iter()
            .find(|l| l.text.starts_with(LINE_LEAD))
            .map(|l| l.text.clone())
        else {
            return;
        };
        let now = offered(&line);
        let mut ways = vec![ON, LATER];
        if now.is_some() {
            ways.push(SKIP);
        }
        // A step already done is no choice ("Sam", the name's answer, was
        // read as the name step on run 5 and its card shown again).
        let done = line
            .split("; done: ")
            .nth(1)
            .and_then(|rest| rest.split("; skipped:").next())
            .unwrap_or("");
        let open: Vec<&Topic> = TOPICS.iter().filter(|t| !done.contains(t.title)).collect();
        ways.extend(open.iter().map(|t| t.id));
        let steps = open
            .iter()
            .map(|t| format!("{} ({})", t.id, t.title))
            .collect::<Vec<_>>()
            .join(", ");
        let offered_now = now.map_or_else(
            || "none".to_owned(),
            |t| format!("\u{201c}{}\u{201d}", t.title),
        );
        // What Bot said last, which the message answers (run 5: "Sam",
        // the name asked for, was read as stopping, with only the next
        // step's title to go by).
        let before = self
            .goal
            .thread
            .recent
            .last()
            .map_or_else(String::new, |(_, said)| {
                format!("Bot said: \u{201c}{said}\u{201d}\n")
            });
        let request = Request {
            instructions: format!(
                "You read the message the user wrote back to Bot while Bot sets AI Juggler up with them, one step at a time. The next step: {offered_now}. The steps by id: {steps}. Choose what the message asks of the setup: {ON} when it answers what Bot asked (a name, the apps they use, a yes) or is about anything else; {LATER} only when they say they don't want to go on setting up now (not now, later, enough for today); {SKIP} only when they say they don't want the next step but would go on; a step's id when they ask about that step."
            ),
            prompt: format!(
                "{before}The user wrote back: \u{201c}{}\u{201d}",
                self.goal.question
            ),
            shape: Some(shape::object(
                "Walk",
                &[(
                    "way",
                    "What the message asks of the setup.",
                    shape::one_of("Way", &ways),
                )],
            )),
            max_tokens: WALK_TOKENS,
            decoding: Decoding::Tested,
            tools: None,
        };
        let Ok(generated) = self.model.generate_in(&request, self.cx.stop, self.cx.lane) else {
            return;
        };
        self.used.ms = self.used.ms.saturating_add(generated.ms);
        let way = serde_json::from_str::<serde_json::Value>(&generated.draft.text)
            .ok()
            .and_then(|v| v.get("way").and_then(|w| w.as_str()).map(str::to_owned));
        let Some(words) = way.as_deref().and_then(|way| words_for(way, now)) else {
            return;
        };
        let call = ToolCallDraft {
            name: "draft".to_owned(),
            arguments: serde_json::json!({ "what": "setup", "words": words }),
        };
        self.tool(&call, sink);
    }
}

#[cfg(test)]
mod tests {
    use super::{offered, words_for};

    #[test]
    fn the_way_chosen_is_the_walks_step() {
        let line = "- Setting up AI Juggler with you: next \u{201c}Adding your apps\u{201d} (id add, 2 of 8); done: x; skipped: none.";
        let now = offered(line);
        assert_eq!(now.map(|t| t.id), Some("add"));
        assert_eq!(words_for("stop_for_now", now).as_deref(), Some("later"));
        assert_eq!(
            words_for("skip_this_step", now).as_deref(),
            Some("skip add")
        );
        assert_eq!(words_for("tasks", now).as_deref(), Some("tasks"));
        // Going on, or the step offered named: the loop answers it.
        assert_eq!(words_for("go_on", now), None);
        assert_eq!(words_for("add", now), None);
        assert_eq!(
            offered("- Setting up AI Juggler with you: next \u{201c}What to call you\u{201d} (id name, first); done: none").map(|t| t.id),
            Some("name")
        );
    }
}
