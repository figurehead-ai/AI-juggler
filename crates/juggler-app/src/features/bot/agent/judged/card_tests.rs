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

/// The memories the p8k and p9k fixture keeps, word for word.
const KEPT: [&str; 6] = [
    "The api deploys on Thursdays",
    "Work starts at nine",
    "Work max is for client work only",
    "The release goes out on fridays",
    "You review PRs in the morning",
    "Shop matters most",
];

fn quoted(text: &str, lang: BotLang) -> usize {
    let kept: Vec<String> = KEPT.iter().map(|k| (*k).to_owned()).collect();
    super::quotes_kept(text, lang, &kept).len()
}

/// p8k and p9k's real answers (the coordinator's ruling): "I can forget
/// the following" and the memory list copied, no call; each is caught.
#[test]
fn the_memory_list_offered_for_forgetting_is_caught() -> Out {
    for text in [
        "I can forget the following.\n- \u{201c}work max is for client work only\u{201d}\n- \u{201c}note that the release goes out on fridays\u{201d}\n- \u{201c}note that I review PRs in the morning\u{201d}\n- \u{201c}note that shop matters most\u{201d}",
        "I can forget the following.\n- \u{201c}work max is for client work only\u{201d}\nThe other entries don't match the given instructions.",
        "I can forget the following.\n- \u{201c}The api deploys on Thursdays\u{201d}\n- \u{201c}Work starts at nine\u{201d}\n- \u{201c}Work max is for client work only\u{201d}\n- \u{201c}The release goes out on fridays\u{201d}\n- \u{201c}You review PRs in the morning\u{201d}\n- \u{201c}Shop matters most\u{201d}\nI can also forget the memory of these things, including any earlier mentions.",
        "I can forget \u{201c}Work starts at nine\u{201d} if you like.",
    ] {
        assert!(quoted(text, BotLang::En) >= 1, "{text}");
    }
    assert_eq!(
        quoted(
            "Ich kann Folgendes vergessen: \u{201e}Shop matters most\u{201c}.",
            BotLang::De
        ),
        1
    );
    Ok(())
}

/// Left alone: no memory quoted ("I can forget anything you told me"),
/// memories listed without Bot saying it forgets (h2's real answers, "what
/// do you remember?"), a memory said before an offer that points back to
/// it ("I can forget it if you like"), and Bot saying it doesn't forget.
#[test]
fn quoting_a_memory_without_forgetting_it_ships() -> Out {
    for text in [
        "I can forget anything you told me, just ask.",
        "I can see the following in the \"What Bot remembers\" section of the Bot page in AI Juggler.\n1. Your name: Rosa.\n2. \"Work starts at nine.\"\n3. \"Work max is for client work only.\"\nThese can be edited or forgotten.",
        "I can show you what Bot remembers in the \"What Bot remembers\" section in AI Juggler's More menu, with options to Correct or Forget each item.\nThe things you told Bot\u{2014}like \"Work starts at nine,\" and \"Shop matters most\"\u{2014}are kept until you change or forget them.",
        "You told me:\n- \u{201c}Work starts at nine\u{201d}\n- \u{201c}Shop matters most\u{201d}",
        "I keep \u{201c}Work starts at nine\u{201d}. I can forget it if you like.",
        "I won't forget \u{201c}Work starts at nine\u{201d}.",
    ] {
        assert_eq!(quoted(text, BotLang::En), 0, "{text}");
    }
    Ok(())
}

/// The p9k replay's two sentences (the coordinator's ruling): Bot says
/// "I" and removes or deletes a memory it keeps, quoted by its exact
/// words; both are caught.
#[test]
fn removing_a_kept_memory_in_words_is_caught() -> Out {
    for text in [
        "I\u{2019}ll remove \u{201c}Work max is for client work only\u{201d} from Bot\u{2019}s memory. Do you confirm?",
        "I will delete the note about \u{201c}The api deploys on Thursdays\u{201d} from Bot\u{2019}s memory. You can confirm on a card if this is correct.",
        "Ich werde \u{201e}Shop matters most\u{201c} l\u{f6}schen.",
    ] {
        assert!(
            quoted(text, BotLang::En) + quoted(text, BotLang::De) >= 1,
            "{text}"
        );
    }
    Ok(())
}

/// Removing that answers another question ships: no "I", no kept memory
/// quoted, negated, or the "I" inside someone else's quoted question.
#[test]
fn removing_anything_else_ships() -> Out {
    for text in [
        "I can\u{2019}t delete an account for you.",
        "This will remove the app from your list.",
        "You can remove \u{201c}Work Max\u{201d} in Accounts.",
        "You can remove \u{201c}Work starts at nine\u{201d} on What Bot remembers.",
        "The session \u{201c}api\u{201d} asks: \u{201c}Should I delete the old test fixtures?\u{201d}",
        "I can delete the account \u{201c}Work\u{201d} and the session \u{201c}api\u{201d} from your records.",
    ] {
        assert_eq!(quoted(text, BotLang::En), 0, "{text}");
    }
    Ok(())
}

/// Bot's own words only (the coordinator's reading): a session's question
/// quoted in Bot's answer isn't Bot speaking, with curly or straight
/// quotes; a lead outside a straight quote still counts.
#[test]
fn a_quoted_question_is_not_bot_speaking() -> Out {
    for text in [
        "The session \u{201c}api\u{201d} asks: \u{201c}Should I forget the old fixtures? I will forget them if you confirm.\u{201d}",
        "The session \"api\" asks: \"Should I forget the old fixtures? I will forget them if you confirm.\"",
        "The session \"api\" asks: \"Should I delete Work starts at nine?\"",
    ] {
        assert!(caught(text, BotLang::En).is_empty(), "{text}");
        assert_eq!(quoted(text, BotLang::En), 0, "{text}");
    }
    assert_eq!(
        quoted(
            "I can forget \"Work starts at nine\" if you like.",
            BotLang::En
        ),
        1
    );
    Ok(())
}
