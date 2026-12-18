//! Bot v3 §3.6 (principle 1: the model writes every answer): **the one
//! last resort.** When no draft of a question passes the checks, Bot shows
//! the records it found as linked rows under one neutral lead line, in the
//! turn's language. With no record found, Bot shows the model's own last
//! draft if it passes the hard checks, else one short, honest line that it
//! couldn't answer, with a suggestion to ask again. That line is an error
//! state, never an answer: it states no fact, count or name.
//!
//! Code never writes a sentence about the records, never makes a second,
//! blind call, and never picks a fixed reply by the question's words.

use crate::features::bot::dto::BotLang;

/// The neutral line over the records found.
#[must_use]
pub const fn lead(lang: BotLang) -> &'static str {
    match lang {
        BotLang::En => "Here's what I found:",
        BotLang::De => "Das habe ich gefunden:",
    }
}

/// The line when nothing passed and nothing was found.
#[must_use]
pub const fn unanswered(lang: BotLang) -> &'static str {
    match lang {
        BotLang::En => "I couldn't answer that, so please try asking it another way.",
        BotLang::De => "Darauf konnte ich nicht antworten, bitte frag es noch einmal anders.",
    }
}
