//! The promised-card check ([`super::unshown`]): on only in a draft that
//! says Bot forgets.

use super::{talks_of_forgetting, unshown};
use crate::features::bot::dto::BotLang;

type Out = Result<(), Box<dyn std::error::Error>>;

fn caught(text: &str, lang: BotLang) -> Vec<String> {
    unshown(text, lang)
        .into_iter()
        .map(|f| f.sentence)
        .collect()
}

/// p1, p2's three runs and the German run 2: every promise caught.
#[test]
fn the_real_runs_promises_are_caught() -> Out {
    for (text, lang, want) in [
        (
            "I will forget your name. The app will show you a card to confirm.",
            BotLang::En,
            2,
        ),
        (
            "I can forget the following:\n- \u{201c}Work\u{201d} (Claude) account, its 2 sessions this week.\nThis action deletes the sessions and any references to them, including backups.\nThe app will show a confirmation card.",
            BotLang::En,
            1,
        ),
        (
            "I can forget the following.\n- The account \u{201c}Work\u{201d} (Claude) and its sessions, as per the guide.\nDo you confirm this?",
            BotLang::En,
            1,
        ),
        (
            "Ich werde deine Name vergessen. Die Anwendung zeigt dir eine Karte, um dies zu best\u{e4}tigen.",
            BotLang::De,
            2,
        ),
        ("Ich werde deinen Namen vergessen.", BotLang::De, 1),
        ("I'll forget it.", BotLang::En, 1),
    ] {
        let got = caught(text, lang);
        if got.len() != want {
            return Err(format!("{text:?}: caught {got:?}, want {want}").into());
        }
    }
    Ok(())
}

/// The coordinator's four ordinary sentences, the recorded answers the old
/// rule caught, how-tos and negations: nothing caught.
#[test]
fn every_other_draft_is_left_alone() -> Out {
    for (text, lang) in [
        (
            "Remove app will remove it from AI Juggler; your files stay.",
            BotLang::En,
        ),
        (
            "This will delete the pool, and its sessions stay as they are.",
            BotLang::En,
        ),
        (
            "The Accounts card on Home will show how much room is left.",
            BotLang::En,
        ),
        (
            "Your card-sorting session will finish in about an hour.",
            BotLang::En,
        ),
        (
            "I can open the account page for \u{201c}Personal Max\u{201d} on the account card in Accounts, and the page will open on a click.",
            BotLang::En,
        ),
        (
            "This change will appear on a card you can save.",
            BotLang::En,
        ),
        ("A card will appear with its details.", BotLang::En),
        ("Bot shows you a card first.", BotLang::En),
        (
            "When you ask, Bot will show you a card to confirm.",
            BotLang::En,
        ),
        (
            "I can help you forget something by specifying what to forget and confirming the action on a card. What should be forgotten?",
            BotLang::En,
        ),
        ("I will not forget that. A card will show it.", BotLang::En),
        ("I'll never forget it.", BotLang::En),
        ("Das werde ich nicht vergessen.", BotLang::De),
        ("Forget this? Choose on the card.", BotLang::En),
        (
            "Which one should I forget? Pick it on the card.",
            BotLang::En,
        ),
        (
            "I couldn't do that, so nothing was forgotten. Everything I keep is in What Bot remembers.",
            BotLang::En,
        ),
    ] {
        let got = caught(text, lang);
        if !got.is_empty() {
            return Err(format!("{text:?}: caught {got:?}").into());
        }
    }
    Ok(())
}

/// The short rerun's card turns: Bot's own forgetting said while the card
/// asks, negated or not, is caught; the card's own questions are not.
#[test]
fn on_a_card_turn_bots_own_forgetting_is_caught() -> Out {
    for (text, lang, want) in [
        (
            "I cannot forget \u{201c}Work starts at nine\u{201d} because it is a statement, not a specific item, and it is tied to the account \u{201c}Work.\u{201d}",
            BotLang::En,
            1,
        ),
        (
            "I will forget \u{201c}The release goes out on fridays\u{201d} from Bot's memory.",
            BotLang::En,
            1,
        ),
        (
            "I have not forgotten \u{201c}The release goes out on fridays,\u{201d} as I did not run the forget operation.",
            BotLang::En,
            1,
        ),
        (
            "I won\u{2019}t forget the release information, as you requested.",
            BotLang::En,
            1,
        ),
        (
            "Ich kann deinen Namen nicht vergessen, weil du ihn nicht explizit angefordert hast.",
            BotLang::De,
            1,
        ),
        (
            "Forget \u{201c}Your name is Rosa.\u{201d}? Choose on the card.",
            BotLang::En,
            0,
        ),
        (
            "Which one should I forget? Pick it on the card.",
            BotLang::En,
            0,
        ),
        (
            "Shall I forget \u{201c}the release goes out on fridays\u{201d}?",
            BotLang::En,
            0,
        ),
    ] {
        let got = talks_of_forgetting(text, lang).len();
        if got != want {
            return Err(format!("{text:?}: caught {got}, want {want}").into());
        }
    }
    Ok(())
}
