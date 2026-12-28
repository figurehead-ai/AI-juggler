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

/// 0.5.11 (the coordinator's ruling): the line when a draft still promised
/// a card that isn't there after its one send-back. Never an offer to
/// delete a record (the real runs' "deletes the sessions… including
/// backups").
#[must_use]
pub const fn unshown(lang: BotLang) -> &'static str {
    match lang {
        BotLang::En => {
            "I couldn't do that, so nothing was forgotten. Everything I keep is in What Bot remembers."
        }
        BotLang::De => {
            "Das konnte ich nicht tun, also wurde nichts vergessen. Alles, was ich mir merke, steht in What Bot remembers."
        }
    }
}

/// 0.5.11 (the coordinator's ruling after p6: the German card turn ended on
/// "Darauf konnte ich nicht antworten"): a turn that shows the forget card
/// never says it couldn't answer; its line is the card's own question.
#[must_use]
pub fn card_question(
    draft: Option<&crate::features::ai::tools::ConfirmDraft>,
    lang: BotLang,
) -> Option<&'static str> {
    let Some(crate::features::ai::tools::ConfirmDraft::ForgetAsk { keys, .. }) = draft else {
        return None;
    };
    Some(card_question_for(keys.len() > 1, lang))
}

/// 0.5.11 (the coordinator's ruling): the line when `forget` found nothing
/// and no card is up.
#[must_use]
pub const fn found_none(lang: BotLang) -> &'static str {
    match lang {
        BotLang::En => {
            "I didn't find that in what I keep. Everything I keep is in What Bot remembers."
        }
        BotLang::De => {
            "Das habe ich in dem, was ich mir merke, nicht gefunden. Alles, was ich mir merke, steht in What Bot remembers."
        }
    }
}

/// 0.5.11 (the coordinator's ruling): the sentence for the half the
/// one-card rule refused: a `remember` after the forget card, a `forget`
/// under another card, a `forget` finding a memory that isn't on the
/// forget card (`forget_other`).
#[must_use]
pub fn refused_half(tool: &str, lang: BotLang) -> Option<&'static str> {
    match (tool, lang) {
        ("remember", BotLang::En) => {
            Some("I haven't kept the other thing: tell me again after this.")
        }
        ("remember", BotLang::De) => {
            Some("Das andere habe ich mir nicht gemerkt: sag es mir danach noch einmal.")
        }
        ("forget", BotLang::En) => Some("I haven't forgotten anything: ask me again."),
        ("forget_other", BotLang::En) => {
            Some("The other one isn't on this card: ask me again after this.")
        }
        ("forget_other", BotLang::De) => {
            Some("Das andere ist nicht auf dieser Karte: frag mich danach noch einmal.")
        }
        ("forget", BotLang::De) => Some("Ich habe nichts vergessen: frag mich noch einmal."),
        _ => None,
    }
}

/// The forget card's own question, for one memory or several.
#[must_use]
pub const fn card_question_for(several: bool, lang: BotLang) -> &'static str {
    match (several, lang) {
        (false, BotLang::En) => "Forget this? Choose on the card.",
        (false, BotLang::De) => "Das vergessen? Wähle auf der Karte.",
        (true, BotLang::En) => "Which one should I forget? Pick it on the card.",
        (true, BotLang::De) => "Was soll ich vergessen? Wähle es auf der Karte.",
    }
}

/// The line when nothing passed and nothing was found: the card's own
/// question on a turn that shows the forget card, else [`unanswered`].
#[must_use]
pub fn unanswered_with(
    draft: Option<&crate::features::ai::tools::ConfirmDraft>,
    lang: BotLang,
) -> &'static str {
    card_question(draft, lang).unwrap_or(unanswered(lang))
}
