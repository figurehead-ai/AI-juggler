//! 0.5.5 J22 (`docs/research/bot-capability-context.md` §2.2, §3.2,
//! §3.3): what a run reads from the question by code before any step:
//! the kinds it asks about (the one kind registry), the goal's "Asked
//! about:" line, the specialist tools it routes in, and the capability
//! card's section.

use crate::features::ai::context::Piece;
use crate::features::ai::kinds::{self, Kind};

/// The kinds `question` asks about.
#[must_use]
pub fn kinds_of(question: &str) -> Vec<Kind> {
    kinds::asked(&crate::features::bot::check::words(question))
}

/// The goal's "Asked about: pools." line (none when the question names
/// no kind).
#[must_use]
pub fn line(question: &str) -> Option<String> {
    let asked = kinds_of(question);
    (!asked.is_empty()).then(|| {
        let keys: Vec<&str> = asked.iter().map(|k| kinds::spec(*k).key).collect();
        format!("Asked about: {}.", keys.join(", "))
    })
}

/// The specialist tools `question` routes in, at most three, in order: the
/// guide for a how-to question, the usage reading for a usage question,
/// this computer's facts for a question about now or this computer, then
/// its asked kinds' own (the registry's `routes`).
#[must_use]
pub fn routes(question: &str) -> [Option<&'static str>; 3] {
    let reading = crate::features::bot::question::read(question);
    let mut routes: Vec<&'static str> = Vec::new();
    if crate::features::bot::tools::guide::asks_how(question) {
        routes.push("guide");
    }
    if reading.usage.is_some() {
        routes.push("account_usage");
    }
    if reading.environment {
        routes.extend(["machine_status", "clock_env"]);
    }
    // ADR-0042 §6.2: a question about Bot's reports may change how they
    // work (drafted for the user's Save) or ask how they work now.
    if about_reports(question) {
        routes.extend(["draft_report_prefs", "report_prefs"]);
    }
    // 0.5.5 J22: a question about messages in a pool reads them.
    if about_messages(question) {
        routes.push("pool_messages");
    }
    // 0.5.5 J22: a question about the user's settings reads the allowed list,
    // as does one about which model does which AI job (its `ai` area).
    if about_settings(question) || about_models(question) {
        routes.push("settings_read");
    }
    // J22's follow-up: the figures a count can't say, by area.
    if crate::features::bot::status::area_of(question).is_some() {
        routes.push("status_read");
    }
    for kind in kinds_of(question) {
        routes.extend(kinds::spec(kind).routes.iter().copied());
    }
    let mut out = [None; 3];
    let mut at = 0;
    for route in routes {
        if at < out.len() && !out.contains(&Some(route)) {
            out[at] = Some(route);
            at += 1;
        }
    }
    out
}

/// Whether `question` is about Bot's reports ("only web-app in my
/// reports", "keine Berichte vor 9").
#[must_use]
pub fn about_reports(question: &str) -> bool {
    crate::features::bot::check::words(question)
        .iter()
        .any(|w| {
            matches!(
                w.as_str(),
                "report" | "reports" | "bericht" | "berichte" | "berichten"
            )
        })
}

/// Whether `question` is about the messages between a pool's members.
#[must_use]
pub fn about_messages(question: &str) -> bool {
    crate::features::bot::check::words(question)
        .iter()
        .any(|w| {
            matches!(
                w.as_str(),
                "message" | "messages" | "nachricht" | "nachrichten"
            )
        })
}

/// Whether `question` is about the user's settings ("are my quiet hours
/// on", "is Last messages on", "welche Einstellungen").
#[must_use]
pub fn about_settings(question: &str) -> bool {
    let words = crate::features::bot::check::words(question);
    let has = |w: &str| words.iter().any(|x| x == w);
    has("setting")
        || has("settings")
        || has("einstellung")
        || has("einstellungen")
        || (has("quiet") && has("hours"))
        || (has("last") && has("messages"))
        // J22's follow-up: "how many notifications" counts them; only
        // whether they're on is a setting.
        || ((has("notifications") || has("notification"))
            && ["on", "off", "turned", "enabled", "disabled", "sound", "sounds", "banners"]
                .iter()
                .any(|w| has(w)))
}

/// J22's follow-up: whether `question` asks which model does which AI job
/// ("which model writes my summaries?", "is Bot's AI on?"), the settings'
/// `ai` area; "which model are you" is D-148's own answer.
#[must_use]
pub fn about_models(question: &str) -> bool {
    let reading = crate::features::bot::question::read(question);
    if reading.which_model {
        return false;
    }
    let words = crate::features::bot::check::words(question);
    // A session's model is its own row's ("which model does api use").
    if !crate::features::ai::kinds::asked(&words).is_empty() {
        return false;
    }
    let has = |w: &str| words.iter().any(|x| x == w);
    has("model")
        || has("models")
        || has("modell")
        || has("modelle")
        // "Is Bot's AI on?"; never "how much have I spent on AI" (J22's
        // second read: a cost question got the AI jobs).
        || (has("ai")
            && (has("job")
                || has("jobs")
                || has("features")
                || (has("on")
                    && words
                        .first()
                        .is_some_and(|w| matches!(w.as_str(), "is" | "are" | "ist" | "sind")))))
}

/// The capability card's section of a step.
#[must_use]
pub fn card_piece(card: &[String]) -> Piece {
    Piece {
        section: "card",
        heading: Some(
            "What AI Juggler holds now (counted by code; say these numbers as they are):"
                .to_owned(),
        ),
        items: card.to_vec(),
        ..Piece::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// §3.2, §3.3: a pools question names its kind and routes `pools`; a
    /// how-to question routes the guide first; a usage question its
    /// reading.
    #[test]
    fn the_question_s_kinds_and_routes_are_read_by_code() {
        assert_eq!(
            line("How many pools are there?").as_deref(),
            Some("Asked about: pools.")
        );
        assert_eq!(line("what is 3+5"), None);
        assert_eq!(routes("How many pools are there?")[0], Some("pools"));
        assert_eq!(
            routes("How do I create a pool?")[..2],
            [Some("guide"), Some("pools")]
        );
        assert_eq!(
            routes("which accounts are out of usage")[0],
            Some("account_usage")
        );
    }
}
