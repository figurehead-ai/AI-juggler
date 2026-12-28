//! The promised-card check ([`super::unshown`]): on only in a draft that
//! says Bot forgets.

use super::unshown;
use crate::features::bot::agent::judged::Class;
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
            // The card promised, and (since the record check) the
            // account and its sessions offered for forgetting.
            2,
        ),
        (
            "I can forget the following.\n- The account \u{201c}Work\u{201d} (Claude) and its sessions, as per the guide.\nDo you confirm this?",
            BotLang::En,
            // The confirm question, and the account offered.
            2,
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
            "I can open the account page for \u{201c}Side Projects\u{201d} on the account card in Accounts, and the page will open on a click.",
            BotLang::En,
        ),
        (
            "This change will appear on a card you can save.",
            BotLang::En,
        ),
        (
            "Reports are still set for every day, though you said you don't want them on weekends, so tell me and I'll show a card to change that.",
            BotLang::En,
        ),
        (
            "You told me you don't want reports on weekends, but they're still set for every day, so say the word and I'll show you a card to save that change.",
            BotLang::En,
        ),
        (
            "I'll set this on a card in AI Juggler, with no code, the setting active hours, and the amount at 0 minutes.",
            BotLang::En,
        ),
        (
            "Here\u{2019}s what I\u{2019}ll do: I\u{2019}ll create a watch for your reports in AI Juggler, set to keep them short, on the \u{201c}none\u{201d} card, with the condition \u{201c}short,\u{201d} for the next report at 5:30 PM today. Do you confirm this?",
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

/// w3's p2 "forget that": a record that isn't a memory offered for
/// forgetting, in the forget sentence or after its "the following:", is
/// caught; "anything you told me", a note about a project, and a record
/// named in another sentence are not.
#[test]
fn a_record_offered_for_forgetting_is_caught() -> Out {
    for (text, lang, want) in [
        (
            "I can forget the following:\n\n- \u{201c}Work\u{201d} (Claude) account, its 2 sessions this week.\n\nThis action deletes the sessions and any references to them, including from earlier answers.",
            BotLang::En,
            1,
        ),
        (
            "I can forget the \u{201c}api\u{201d} session for you.",
            BotLang::En,
            1,
        ),
        (
            "Ich kann folgendes vergessen: das Konto \u{201e}Work\u{201c} und seine 2 Sitzungen.",
            BotLang::De,
            1,
        ),
        (
            "I can forget anything you told me, just ask.",
            BotLang::En,
            0,
        ),
        (
            "I can forget your note about the api project.",
            BotLang::En,
            0,
        ),
        (
            "I can forget your name. Your sessions are on Home.",
            BotLang::En,
            0,
        ),
        (
            "This will delete the pool and its 3 projects.",
            BotLang::En,
            0,
        ),
    ] {
        let got = unshown(text, lang)
            .iter()
            .filter(|f| f.class == Class::NotMemory)
            .count();
        if got != want {
            return Err(format!("{text:?}: caught {got}, want {want}").into());
        }
    }
    Ok(())
}
