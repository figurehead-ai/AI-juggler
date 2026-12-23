//! The coordinator's usage claims (2026-12-23; the usage check's job kept
//! once its word match left the chat turn): an Account's state, as a
//! sentence says it, held to the Account's own record (its windows'
//! shares), never to `account_usage`'s wording. A reset said (its day,
//! clock or wait) is a figure: the tiers' figure tier holds it
//! (`judged::holds::wait_held`, the "tomorrow" frame).
//!
//! - **Out:** "“work” is out of usage" while no window it speaks of is used
//!   up. Out of the 5-hour window with the weekly one left is out, when no
//!   window is named or the 5-hour one is: the user can't work in it now.
//! - **Usage left:** "“work” has usage left" while a window it speaks of is
//!   used up.
//!
//! A sentence that names no Account, or several, or windows of both kinds,
//! is never refused here (its log says so): it can't be tied to one.
//! Each fault is false and the user would act on it, so it is a refusal
//! like the room checks', its note naming the sentence and the true value.

use crate::features::ai::tools::Row;
use crate::features::bot::dto::{BotLang, BotRowKind, BotWindow};

/// A sentence's claim about one Account that its record contradicts:
/// the Account's name and the true value, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contradicted {
    pub title: String,
    pub truth: String,
}

/// The first sentence of `sentences` whose claim about an Account's state
/// its record contradicts.
#[must_use]
pub fn against_record(
    sentences: &[&str],
    accounts: &[Row],
    now_ms: i64,
    lang: BotLang,
) -> Option<Contradicted> {
    let accounts: Vec<&Row> = accounts
        .iter()
        .filter(|r| r.kind == BotRowKind::Account && !r.name_hidden && !r.windows.is_empty())
        .collect();
    sentences
        .iter()
        .find_map(|text| one(text, &accounts, now_ms, lang))
}

/// `text` lowered as padded words, a hyphen a space ("five-hour").
fn padded(text: &str) -> String {
    format!(
        " {} ",
        crate::features::bot::check::words(&text.replace('-', " ")).join(" ")
    )
}

/// The clauses of `text` that state something now (the reviewer's code
/// review, point 2): split at ",", ";", ":" and dashes, a clause with a
/// condition or the future ("if", "will", "wenn", "wird") left out.
fn stated_now(text: &str) -> Vec<String> {
    const NOT_NOW: &[&str] = &[
        " if ",
        " when ",
        " once ",
        " unless ",
        " whether ",
        " will ",
        " would ",
        " could ",
        " might ",
        " wenn ",
        " falls ",
        " sobald ",
        " wird ",
        " würde ",
        " werden ",
    ];
    text.replace(['\'', '\u{2019}'], "'")
        .replace("'ll ", " will ")
        .split([',', ';', ':', '\u{2014}', '\u{2013}'])
        .map(padded)
        .filter(|c| !NOT_NOW.iter().any(|w| c.contains(w)))
        .collect()
}

fn one(text: &str, accounts: &[&Row], now_ms: i64, lang: BotLang) -> Option<Contradicted> {
    let lower = padded(text);
    let clauses = stated_now(text);
    let named: Vec<&&Row> = accounts.iter().filter(|r| names(text, &r.title)).collect();
    let [row] = named.as_slice() else {
        if named.len() > 1 && speaks_of_usage(&lower) {
            log_untied(text, "names several Accounts");
        }
        return None;
    };
    let windows: Vec<&BotWindow> = match window_named(&lower) {
        Named::Both => {
            log_untied(text, "names windows of both kinds");
            return None;
        }
        Named::One(kind) => row.windows.iter().filter(|w| w.window == kind).collect(),
        Named::None => row.windows.iter().collect(),
    };
    // Point 3: a window whose reset has passed is unknown now; a claim
    // about one is left alone.
    if windows
        .iter()
        .any(|w| w.resets_at_ms.is_some_and(|at| at <= now_ms))
    {
        if speaks_of_usage(&lower) {
            log_untied(text, "a window's reset has passed");
        }
        return None;
    }
    let limiting = windows.iter().max_by_key(|w| w.used_percent)?;
    let used_up = limiting.used_percent >= 100;
    let name = &row.title;
    if clauses.iter().any(|c| says_out(c)) && !used_up {
        let left = 100 - limiting.used_percent.min(100);
        return Some(Contradicted {
            title: name.clone(),
            truth: match lang {
                BotLang::En => format!(
                    "\u{201c}{name}\u{201d} has {left}% of its {} left, so it isn't out",
                    window_words(limiting.window, lang)
                ),
                BotLang::De => format!(
                    "\u{201e}{name}\u{201c} hat {left} % seines {}s frei, ist also nicht aufgebraucht",
                    window_words(limiting.window, lang)
                ),
            },
        });
    }
    if clauses.iter().any(|c| says_left(c)) && used_up {
        return Some(Contradicted {
            title: name.clone(),
            truth: match lang {
                BotLang::En => format!(
                    "\u{201c}{name}\u{201d} is at its limit: 0% of its {} is left",
                    window_words(limiting.window, lang)
                ),
                BotLang::De => format!(
                    "\u{201e}{name}\u{201c} ist am Limit: 0 % seines {}s sind frei",
                    window_words(limiting.window, lang)
                ),
            },
        });
    }
    None
}

fn log_untied(text: &str, why: &str) {
    crate::features::bot::debug_log::note(
        "usage_said_untied",
        || serde_json::json!({ "sentence": text, "why": why }),
    );
}

/// `text` names `title` (any case, whole words).
fn names(text: &str, title: &str) -> bool {
    let (text, title) = (text.to_lowercase(), title.trim().to_lowercase());
    !title.is_empty()
        && text.match_indices(&title).any(|(at, _)| {
            let before = text[..at].chars().next_back();
            let after = text[at + title.len()..].chars().next();
            before.is_none_or(|c| !c.is_alphanumeric())
                && after.is_none_or(|c| !c.is_alphanumeric())
        })
}

/// The one window kind `text` names (`five_hour`, `weekly`), if it names
/// exactly one.
#[must_use]
pub fn window_of(text: &str) -> Option<&'static str> {
    let lower = format!(
        " {} ",
        crate::features::bot::check::words(&text.replace('-', " ")).join(" ")
    );
    match window_named(&lower) {
        Named::One(kind) => Some(kind),
        Named::None | Named::Both => None,
    }
}

enum Named {
    None,
    One(&'static str),
    Both,
}

/// The window kind a sentence (lowered, padded words) names, if any.
fn window_named(lower: &str) -> Named {
    let five = [" 5 hour ", " five hour ", " 5 stunden ", " fünf stunden "]
        .iter()
        .any(|p| lower.contains(p));
    let weekly = [
        " weekly ",
        " week ",
        " wochenfenster ",
        " woche ",
        " wöchentlich ",
    ]
    .iter()
    .any(|p| lower.contains(p));
    match (five, weekly) {
        (true, true) => Named::Both,
        (true, false) => Named::One("five_hour"),
        (false, true) => Named::One("weekly"),
        (false, false) => Named::None,
    }
}

fn negated(lower: &str) -> bool {
    [
        " not ",
        " isn't ",
        " no longer ",
        " never ",
        " nicht ",
        " kein ",
        " keine ",
    ]
    .iter()
    .any(|p| lower.contains(p))
}

fn speaks_of_usage(lower: &str) -> bool {
    says_out(lower) || says_left(lower)
}

/// A state now: "is out of usage", "is at its limit", "is used up"
/// (never "almost out", "not out", nor the past: "ran out", "hit its
/// limit", the reviewer's point 1).
fn says_out(lower: &str) -> bool {
    let near = [
        " almost ",
        " nearly ",
        " near ",
        " close to ",
        " fast ",
        " knapp ",
    ]
    .iter()
    .any(|p| lower.contains(p));
    !near
        && !negated(lower)
        && [
            " is out ",
            " are out ",
            " is at its limit ",
            " is used up ",
            " ist aufgebraucht ",
            " sind aufgebraucht ",
            " ist am limit ",
        ]
        .iter()
        .any(|p| lower.contains(p))
}

/// "has usage left", "still has room" (never "no usage left").
fn says_left(lower: &str) -> bool {
    !negated(lower)
        && ![" no usage ", " no room ", " nothing left "]
            .iter()
            .any(|p| lower.contains(p))
        && [
            " usage left ",
            " has usage ",
            " still has room ",
            " has some left ",
            " can still use ",
            " can still be used ",
            " noch frei ",
            " hat noch platz ",
            " hat noch nutzung ",
            " hat noch kontingent ",
        ]
        .iter()
        .any(|p| lower.contains(p))
}

const fn window_words(window: &str, lang: BotLang) -> &'static str {
    match (window.as_bytes(), lang) {
        (b"weekly", BotLang::En) => "weekly window",
        (_, BotLang::En) => "five-hour window",
        (b"weekly", BotLang::De) => "Wochenfenster",
        (_, BotLang::De) => "Fünf-Stunden-Fenster",
    }
}
