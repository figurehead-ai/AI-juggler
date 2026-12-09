//! v3 (D-186, the coordinator's variant, after an architecture guardian):
//! the reasoning questions are answered by a separate small call before
//! the first draft, yes, no or unsure each and no prose, and code acts on
//! the answers. A "yes" on a stated record or a node of the user's work
//! pins its line on top with its words; a "no" leaves it out; a "yes" on
//! a live record's question reads it now, by code, so the draft sees the
//! read. The draft never sees a question: nothing to say back, no step
//! spent on one.

use crate::features::ai::engine::{Decoding, Request, ToolCallDraft};
use crate::features::ai::tools::shape;
use crate::features::ai::world::questions::{self, Asked, Vet};

use super::budget::RunKind;
use super::{Run, RunSink};

/// The vetting call's instructions: short, the answers only.
const INSTRUCTIONS: &str = "You check what AI Juggler found for a user's question, before the \
answer is written. Answer each check yes, no or unsure, in order: yes only when the found item \
plainly bears on the question, no when it plainly doesn't. Only the answers.";

/// The most output tokens: a short list of words.
const MAX_TOKENS: u32 = 40;

/// The most characters of the last exchange it reads (a follow-up's
/// "and the other one?" needs the one before).
const EARLIER_MAX: usize = 200;

/// A line's mark once a check said it bears on the question.
const PINNED: &str = " (checked: it bears on this question)";

/// The answer to one check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Said {
    Yes,
    No,
    Unsure,
}

/// The call that answers `asked` (each against its line in `lines`).
pub(super) fn request(
    question: &str,
    earlier: Option<&(String, String)>,
    lines: &[String],
    asked: &[Asked],
) -> Request {
    use std::fmt::Write as _;
    let mut prompt = String::new();
    if let Some((q, a)) = earlier {
        let _ = writeln!(
            prompt,
            "Before this, the user asked \u{201c}{}\u{201d} and was told \u{201c}{}\u{201d}.",
            cut(q),
            cut(a)
        );
    }
    let _ = writeln!(prompt, "The user's question: \u{201c}{question}\u{201d}");
    prompt.push_str("What AI Juggler found:\n");
    for (at, ask) in asked.iter().enumerate() {
        let line = lines.get(ask.line).map_or("", |l| bare(l));
        let _ = writeln!(prompt, "{}. {line}", at + 1);
    }
    prompt.push_str("Checks:\n");
    for (at, ask) in asked.iter().enumerate() {
        let _ = writeln!(prompt, "{}. {}", at + 1, questions::vet_question(ask));
    }
    let n = u32::try_from(asked.len()).unwrap_or(u32::MAX);
    Request {
        instructions: INSTRUCTIONS.to_owned(),
        prompt,
        shape: Some(shape::object(
            "checks",
            &[(
                "answers",
                "yes, no or unsure for each check, in order",
                shape::list(shape::one_of("answer", &["yes", "no", "unsure"]), n, n),
            )],
        )),
        max_tokens: MAX_TOKENS,
        decoding: Decoding::Tested,
        tools: None,
    }
}

/// The answers in `text` (the guided output), `n` of them, or none.
pub(super) fn answers(text: &str, n: usize) -> Option<Vec<Said>> {
    let value: serde_json::Value = serde_json::from_str(text.trim()).ok()?;
    let said: Vec<Said> = value
        .get("answers")?
        .as_array()?
        .iter()
        .map(|a| match a.as_str().map(str::trim) {
            Some("yes") => Said::Yes,
            Some("no") => Said::No,
            _ => Said::Unsure,
        })
        .collect();
    (said.len() == n).then_some(said)
}

/// What code does: the lines to pin (moved on top, marked), the lines to
/// leave out, and the live records to read now. The screen's line stays
/// whatever is said (it is the screen).
pub(super) fn acts(asked: &[Asked], said: &[Said], lines: &[String]) -> Acts {
    let mut acts = Acts::default();
    for (ask, said) in asked.iter().zip(said) {
        let screen = lines
            .get(ask.line)
            .is_some_and(|l| l.ends_with("(why: on your screen)"));
        match (ask.vet, said) {
            (Vet::Live, Said::Yes) => acts.read.push(ask.clone()),
            (Vet::Pin, Said::Yes) => acts.pin.push(ask.line),
            (Vet::Pin, Said::No) if !screen => acts.drop.push(ask.line),
            _ => {}
        }
    }
    acts.pin.retain(|l| !acts.drop.contains(l));
    acts
}

/// See [`acts`].
#[derive(Debug, Default, PartialEq)]
pub(super) struct Acts {
    pub pin: Vec<usize>,
    pub drop: Vec<usize>,
    pub read: Vec<Asked>,
}

/// `lines` after `acts`: the pinned on top (in their order), marked; the
/// dropped gone.
pub(super) fn applied(lines: Vec<String>, acts: &Acts) -> Vec<String> {
    let mut pinned = Vec::new();
    let mut rest = Vec::new();
    for (at, line) in lines.into_iter().enumerate() {
        if acts.drop.contains(&at) {
            continue;
        }
        if acts.pin.contains(&at) {
            pinned.push(format!("{line}{PINNED}"));
        } else {
            rest.push(line);
        }
    }
    pinned.extend(rest);
    pinned
}

/// The read a live record's "yes" makes: a session's or a task's own
/// record, an Account's room.
pub(super) fn read_of(ask: &Asked) -> Option<ToolCallDraft> {
    let (action, kind) = match ask.kind.as_str() {
        "session" => ("open", "sessions"),
        "task" => ("open", "tasks"),
        "account" => ("usage", "accounts"),
        _ => return None,
    };
    Some(ToolCallDraft {
        name: "records".to_owned(),
        arguments: serde_json::json!({
            "action": action,
            "kind": kind,
            "ref": ask.name,
        }),
    })
}

fn cut(text: &str) -> String {
    if text.chars().count() <= EARLIER_MAX {
        return text.to_owned();
    }
    let kept: String = text.chars().take(EARLIER_MAX).collect();
    format!("{kept}\u{2026}")
}

/// A smart context line without its why.
fn bare(line: &str) -> &str {
    line.rsplit_once(" (why: ").map_or(line, |(l, _)| l)
}

impl Run<'_, '_> {
    /// Takes the vetting lines out of the smart context (always: the
    /// draft never sees one), then, for a question, answers them in one
    /// short call and acts on the answers (see the module).
    pub(super) fn vet(&mut self, sink: &mut dyn RunSink) {
        let (asked, lines): (Vec<String>, Vec<String>) = std::mem::take(&mut self.world)
            .into_iter()
            .partition(|line| questions::is_vet_line(line));
        self.world = lines;
        let asked: Vec<Asked> = asked.iter().filter_map(|l| questions::vet_of(l)).collect();
        if asked.is_empty() || self.cx.kind == RunKind::Sub {
            return;
        }
        let request = request(
            &self.goal.question,
            self.goal.thread.recent.last(),
            &self.world,
            &asked,
        );
        let Ok(generated) = self.model.generate_in(&request, self.cx.stop, self.cx.lane) else {
            self.seeded_step(sink, "seeded_vetted", "", &[]);
            return;
        };
        self.used.ms = self.used.ms.saturating_add(generated.ms);
        let Some(said) = answers(&generated.draft.text, asked.len()) else {
            self.seeded_step(sink, "seeded_vetted", "", &[]);
            return;
        };
        let acts = acts(&asked, &said, &self.world);
        let why = format!(
            "{} kept on top, {} left out, {} read now",
            acts.pin.len(),
            acts.drop.len(),
            acts.read.len()
        );
        self.world = applied(std::mem::take(&mut self.world), &acts);
        self.seeded_step(sink, "seeded_vetted", &why, &[]);
        for ask in &acts.read {
            if let Some(call) = read_of(ask) {
                self.tool(&call, sink);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(line: usize, vet: Vet, kind: &str, name: &str) -> Asked {
        Asked {
            question: format!("Does \u{201c}{name}\u{201d} change your answer?"),
            line,
            vet,
            kind: kind.to_owned(),
            name: name.to_owned(),
        }
    }

    #[test]
    fn the_answers_are_read_in_order_or_not_at_all() {
        assert_eq!(
            answers(r#"{"answers":["yes","no"]}"#, 2),
            Some(vec![Said::Yes, Said::No])
        );
        assert_eq!(answers(r#"{"answers":["yes"]}"#, 2), None);
        assert_eq!(answers("yes, no", 2), None);
    }

    #[test]
    fn a_yes_pins_a_no_drops_and_a_live_yes_reads() {
        let lines = vec![
            "memory “the stripe one” (why: your own name for it)".to_owned(),
            "preference “short reports” (why: matches your words)".to_owned(),
            "session “agent11” (why: on your screen)".to_owned(),
        ];
        let asked = [
            ask(1, Vet::Pin, "preference", "short reports"),
            ask(0, Vet::Pin, "memory", "the stripe one"),
            ask(2, Vet::Live, "session", "agent11"),
        ];
        let acts = acts(&asked, &[Said::Yes, Said::No, Said::Yes], &lines);
        assert_eq!(acts.pin, vec![1]);
        assert_eq!(acts.drop, vec![0]);
        assert_eq!(acts.read.len(), 1);
        let out = applied(lines, &acts);
        assert_eq!(out.len(), 2);
        assert!(out[0].starts_with("preference") && out[0].ends_with(PINNED));
        assert!(out[1].starts_with("session"));
        let call = read_of(&acts.read[0]).expect("a session is read");
        assert_eq!(call.arguments["action"], "open");
        assert_eq!(call.arguments["ref"], "agent11");
    }

    #[test]
    fn the_screens_line_stays_whatever_is_said() {
        let lines = vec!["project “shop” (why: on your screen)".to_owned()];
        let acts = acts(&[ask(0, Vet::Pin, "project", "shop")], &[Said::No], &lines);
        assert!(acts.drop.is_empty());
    }

    #[test]
    fn the_call_carries_the_checks_never_the_draft() {
        let lines = vec!["account “Work Max” 4% left (why: named in your question)".to_owned()];
        let asked = [ask(0, Vet::Live, "account", "Work Max")];
        let request = request("how much room on work max", None, &lines, &asked);
        assert!(request.prompt.contains("1. account “Work Max” 4% left\n"));
        assert!(!request.prompt.contains("(why:"));
        assert!(request.prompt.contains("Checks:\n1. "));
        assert!(request.tools.is_none());
        assert!(request.max_tokens <= MAX_TOKENS);
    }
}
