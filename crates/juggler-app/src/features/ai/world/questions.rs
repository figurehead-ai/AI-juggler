//! The world model's reasoning questions (north star §1 step 6, ADR-0038
//! §2; Bot memory v2 §13.6): each kind's questions, from the registry
//! ([`super::pack::NodeKind::questions`]), go with the smart context to
//! **every** engine, Apple's on-device model included, as part of what it
//! reasons over. Pure: text in, text out; [`super::assemble`] picks them,
//! Bot's `smart_context` read lists them.
//!
//! One path, no modes (0.5.10, AJ-E3886): D-186's switch shipped "off" on
//! this computer and listed elsewhere, and its answered and vetted modes
//! never ran in a build. The questions are listed on every engine, and
//! the answer is checked like any other claim (its names and numbers
//! against what Bot read; a question said back is the pipeline's talk,
//! [`asked_questions`]). Code never acts on an answer to one: matching
//! chooses what the model sees, never what it answers.

/// Whether the questions go with the context: always, in a build (a
/// test of the ablation may leave them out, [`super::ablation`]).
#[must_use]
pub fn attached() -> bool {
    super::ablation::on(super::ablation::Piece::Questions)
}

/// The lead of a question's line.
pub const LEAD: &str = "Check for yourself, never say it: ";

/// The smart context's line for `question`: a check the model makes for
/// itself and never says.
#[must_use]
pub fn question_line(question: &str) -> String {
    format!("{LEAD}{question}")
}

/// The questions a smart context sent (`world`'s lines), as asked: a
/// reply that says one back is the pipeline's talk.
#[must_use]
pub fn asked_questions(world: &[String]) -> Vec<String> {
    world
        .iter()
        .filter_map(|line| line.strip_prefix(LEAD).map(str::to_owned))
        .collect()
}
