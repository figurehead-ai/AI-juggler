//! The world model's reasoning questions (ADR-0038 §2, D-186): how they
//! reach the model (a mode, [`SHIPPED`] in a build), their lines, and,
//! for the vetted mode, each with the item it is about and what a "yes"
//! does. Pure: text in, text out; Bot's loop reads these, and
//! [`super::assemble`] builds them.

/// How the reasoning questions reach the model (v2, D-186). A build
/// ships [`SHIPPED`]; the persona bank's ablation sets the others in a
/// test build. It never touches the reasoning loop: off sends no
/// questions, passive lists them, answered also asks the model's yes or no
/// to each in its answer, before its sentences, and vetted (v3) answers
/// them in a separate small call before the draft, code acting on the
/// answers (`bot::agent::vet`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Questions {
    /// No questions sent.
    Off,
    /// Listed beside the context, never answered.
    Passive,
    /// Listed and numbered; an engine on this computer answers each.
    Answered,
    /// v3: an engine on this computer answers each in a call of its own
    /// before the draft; the draft never sees one (others: passive).
    Vetted,
}

/// The mode a build ships for an engine on this computer: off. D-186's
/// ablation on Apple's model, the must set, each pair in one load
/// window: off 17 PASS, 11 D (p50 9.0 s); passive 11, 25 (9.6 s);
/// answered 9, 31 (10.1 s); then vetted 14, 18 (8.0 s) against off 18,
/// 18 (8.9 s). Listed or answered questions were said back or pulled
/// in what didn't bear on the question; vetted ties on D and is faster,
/// and goes on in 0.5.8 (one live read narrowed an answer about all
/// Accounts to one).
pub const SHIPPED: Questions = Questions::Off;

#[cfg(test)]
std::thread_local! {
    /// A test's mode, on its own thread (tests own their state): none
    /// set, [`SHIPPED`].
    static QUESTIONS_MODE: std::cell::Cell<Option<Questions>> = const { std::cell::Cell::new(None) };
}

/// The questions' mode (see [`Questions`]).
#[must_use]
pub fn questions_mode() -> Questions {
    #[cfg(test)]
    {
        QUESTIONS_MODE.with(std::cell::Cell::get).unwrap_or(SHIPPED)
    }
    #[cfg(not(test))]
    {
        SHIPPED
    }
}

/// The persona bank's ablation, or a test: sets the questions' mode on
/// this thread (test builds).
#[cfg(test)]
pub fn set_questions_mode(mode: Questions) {
    QUESTIONS_MODE.with(|m| m.set(Some(mode)));
}

/// The lead of a question the model answers ([`Questions::Answered`]).
const ANSWERED_LEAD: &str = ", answer it in checks, never say it: ";

/// The smart context's line for question `at` (from 0): numbered for the
/// answer's `checks` when `answered`, else a check never said.
#[must_use]
pub fn question_line(at: usize, question: &str, answered: bool) -> String {
    if answered {
        format!("Check {}{ANSWERED_LEAD}{question}", at + 1)
    } else {
        format!("Check for yourself, never say it: {question}")
    }
}

/// The questions a smart context sent (`world`'s lines), as asked: a
/// reply that says one back is the pipeline's talk.
#[must_use]
pub fn asked_questions(world: &[String]) -> Vec<String> {
    world
        .iter()
        .filter(|line| line.starts_with("Check "))
        .filter_map(|line| line.split_once("never say it: ").map(|(_, q)| q.to_owned()))
        .collect()
}

/// Whether a smart context line is a question the model answers.
#[must_use]
pub fn is_answered_question(line: &str) -> bool {
    line.starts_with("Check ") && line.contains(ANSWERED_LEAD)
}

/// v3 (D-186): what code does with a vetted question's "yes".
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Vet {
    /// Pins the item on top (a "no" leaves it out).
    Pin,
    /// Reads the live record now.
    Live,
}

/// The kinds whose question reads the record live (v3).
pub(super) const LIVE: &[&str] = &["session", "task", "account"];

/// One reasoning question asked, with the item it is about.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Asked {
    /// The kind's question for the node, as listed.
    pub question: String,
    /// Its item's place in the world section's lines
    /// ([`super::assemble::WorldContext::lines`]).
    pub line: usize,
    /// What a "yes" does (v3).
    pub vet: Vet,
    /// The node's kind.
    pub kind: String,
    /// The node's name.
    pub name: String,
}

/// v3: the separate call's check for `ask`: a live record's asks whether
/// its state now is needed (a "yes" reads it), the rest the kind's own.
#[must_use]
pub fn vet_question(ask: &Asked) -> String {
    match (ask.vet, ask.kind.as_str()) {
        (Vet::Live, "account") => format!(
            "Is how much room \u{201c}{}\u{201d} has right now needed for the answer?",
            ask.name
        ),
        (Vet::Live, _) => format!(
            "Is what \u{201c}{}\u{201d} is doing right now needed for the answer?",
            ask.name
        ),
        (Vet::Pin, _) => ask.question.clone(),
    }
}

/// The lead of a smart context line carrying a v3 question to the loop,
/// which takes it out before any prompt.
const VET_LEAD: &str = "\u{1}vet ";

/// v3: `ask` as a smart context line for the loop.
#[must_use]
pub fn vet_line(ask: &Asked) -> String {
    format!(
        "{VET_LEAD}{}",
        serde_json::to_string(ask).unwrap_or_default()
    )
}

/// Whether a smart context line carries a v3 question.
#[must_use]
pub fn is_vet_line(line: &str) -> bool {
    line.starts_with(VET_LEAD)
}

/// The question a v3 line carries.
#[must_use]
pub fn vet_of(line: &str) -> Option<Asked> {
    serde_json::from_str(line.strip_prefix(VET_LEAD)?).ok()
}
