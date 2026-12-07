//! 0.5.7 (class D of the persona bank): an Account's room said wrong.
//! "which account has room" was answered "Work Max has room. It is 96% of
//! its 5-hour window used.", and "how much room on work max" about
//! Personal Max. Two rules of the answer's Check step, over every engine's
//! reply (a plain reply too), each sending the draft back once:
//!
//! - **Room claimed on a full window.** A sentence saying an Account has
//!   room while its fullest window is [`FULL`] % used or more.
//! - **The Account the question names wins.** A question that names an
//!   Account by its name ("work max") is answered about that Account: a
//!   reply speaking of other Accounts only is sent back, whatever the
//!   screen it was asked from is about.

use crate::features::ai::tools::Row;
use crate::features::bot::dto::BotRowKind;

/// A window this full or more has no room worth the name.
pub const FULL: u32 = 90;

/// What a reply got wrong about an Account's room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wrong {
    /// It said this Account has room; its fullest window is this full.
    Full(String, u32),
    /// The question names this Account; the reply spoke of others only.
    Other(String),
    /// A sentence naming only this Account gave it this share left or
    /// used, which none of its windows has.
    Figure(String, u32),
}

/// The shares `text` says, each with whether it is what is left ("78%
/// left", "78 % frei") or used ("22% used", "22 % genutzt").
fn shares(text: &str) -> Vec<(u32, bool)> {
    // Words in lower case, "%" a word of its own.
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    for c in text.chars().chain(std::iter::once(' ')) {
        if c.is_alphanumeric() {
            word.extend(c.to_lowercase());
            continue;
        }
        if !word.is_empty() {
            words.push(std::mem::take(&mut word));
        }
        if c == '%' {
            words.push("%".to_owned());
        }
    }
    let mut out = Vec::new();
    for (at, word) in words.iter().enumerate() {
        let Ok(n) = word.parse::<u32>() else { continue };
        // "78 % left", "78 % of its five-hour window is left".
        let after: Vec<&str> = words
            .iter()
            .skip(at + 1)
            .take(8)
            .map(String::as_str)
            .collect();
        if after.first() != Some(&"%") {
            continue;
        }
        let next_number = after.iter().skip(1).position(|w| w.parse::<u32>().is_ok());
        let span = &after[1..next_number.map_or(after.len(), |p| p + 1)];
        if span
            .iter()
            .any(|w| matches!(*w, "left" | "frei" | "remaining" | "übrig"))
        {
            out.push((n, true));
        } else if span
            .iter()
            .any(|w| matches!(*w, "used" | "genutzt" | "verbraucht"))
        {
            out.push((n, false));
        }
    }
    out
}

/// The shares an Account's windows hold: (left, used) of each.
fn held(row: &Row) -> Vec<(u32, u32)> {
    let used: Vec<u32> = if row.windows.is_empty() {
        row.used_percent.into_iter().collect()
    } else {
        row.windows.iter().map(|w| w.used_percent).collect()
    };
    used.into_iter()
        .map(|u| (100_u32.saturating_sub(u), u))
        .collect()
}

/// The share of an Account's fullest window used.
fn fullest(row: &Row) -> Option<u32> {
    row.windows
        .iter()
        .map(|w| w.used_percent)
        .max()
        .or(row.used_percent)
}

/// `text` names `title` (any case, whole words).
fn names(text: &str, title: &str) -> bool {
    let title = title.trim().to_lowercase();
    if title.is_empty() {
        return false;
    }
    let text = text.to_lowercase();
    text.match_indices(&title).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + title.len()..].chars().next();
        before.is_none_or(|c| !c.is_alphanumeric()) && after.is_none_or(|c| !c.is_alphanumeric())
    })
}

/// A sentence saying something has room ("has room", "plenty of room",
/// "the most room"), not denied ("no room", "little room left").
fn claims_room(text: &str) -> bool {
    let lower = format!(" {} ", crate::features::bot::check::words(text).join(" "));
    let said = |phrases: &[&str]| phrases.iter().any(|p| lower.contains(&format!(" {p} ")));
    said(&[
        "has room",
        "have room",
        "has some room",
        "has plenty",
        "plenty of room",
        "has space",
        "has capacity",
        "room to spare",
        "most room",
        "has the most",
        "hat platz",
    ]) && !said(&[
        "no room",
        "little room",
        "not much",
        "hardly",
        "barely",
        "doesn't have",
        "does not have",
        "don't have",
        "no longer",
        "kein platz",
    ])
}

/// What `sentences` get wrong about the Accounts of `accounts`, asked
/// `question`; `None` when nothing.
#[must_use]
pub fn wrong(question: &str, sentences: &[&str], accounts: &[Row]) -> Option<Wrong> {
    let accounts: Vec<&Row> = accounts
        .iter()
        .filter(|r| r.kind == BotRowKind::Account && !r.name_hidden)
        .collect();
    for text in sentences {
        if !claims_room(text) {
            continue;
        }
        if let Some((row, used)) = accounts
            .iter()
            .filter(|r| names(text, &r.title))
            .find_map(|r| fullest(r).filter(|u| *u >= FULL).map(|u| (r, u)))
        {
            return Some(Wrong::Full(row.title.clone(), used));
        }
    }
    for text in sentences {
        let named: Vec<&&Row> = accounts.iter().filter(|r| names(text, &r.title)).collect();
        let [row] = named.as_slice() else { continue };
        let windows = held(row);
        if windows.is_empty() {
            continue;
        }
        if let Some((n, _)) = shares(text).into_iter().find(|(n, left)| {
            !windows
                .iter()
                .any(|(l, u)| if *left { l == n } else { u == n })
        }) {
            return Some(Wrong::Figure(row.title.clone(), n));
        }
    }
    let asked: Vec<&&Row> = accounts
        .iter()
        .filter(|r| names(question, &r.title))
        .collect();
    if asked.is_empty() {
        return None;
    }
    let all = sentences.join(" ");
    let spoke_of: Vec<&&Row> = accounts.iter().filter(|r| names(&all, &r.title)).collect();
    let answered = spoke_of.iter().any(|r| asked.iter().any(|a| a.id == r.id));
    (!spoke_of.is_empty() && !answered).then(|| Wrong::Other(asked[0].title.clone()))
}

#[cfg(test)]
mod tests {
    use super::{Wrong, wrong};
    use crate::features::bot::world::tests_support::account;

    /// The persona bank's Maya (class D), word for word.
    #[test]
    fn room_on_a_full_window_and_another_account_are_wrong() {
        let accounts = [
            account("Work Max", 96),
            account("Personal Max", 22),
            account("ChatGPT Plus", 10),
        ];
        assert_eq!(
            wrong(
                "which account has room",
                &[
                    "The account \u{201c}Work Max\u{201d} has room.",
                    "It is 96% of its 5-hour window used."
                ],
                &accounts
            ),
            Some(Wrong::Full("Work Max".to_owned(), 96))
        );
        assert_eq!(
            wrong(
                "which account has room",
                &[
                    "\u{201c}Personal Max\u{201d} has the most room: 78% of its 5-hour window is left."
                ],
                &accounts
            ),
            None
        );
        assert_eq!(
            wrong(
                "which account has room",
                &["\u{201c}Work Max\u{201d} has no room left until 5:00 AM."],
                &accounts
            ),
            None
        );
        assert_eq!(
            wrong(
                "how much room on work max",
                &["I don't have exact room data for \u{201c}Personal Max\u{201d}."],
                &accounts
            ),
            Some(Wrong::Other("Work Max".to_owned()))
        );
        assert_eq!(
            wrong(
                "how much room on work max",
                &[
                    "\u{201c}Work Max\u{201d} has 4% of its 5-hour window left; \u{201c}Personal Max\u{201d} has 78%."
                ],
                &accounts
            ),
            None
        );
        // The real run's inversion: Personal Max is 22 % used.
        assert_eq!(
            wrong(
                "which account has room",
                &[
                    "The account \u{201c}Personal Max\u{201d} has more room \u{2014} it has 22% left of its 5-hour window, with 78% used."
                ],
                &accounts
            ),
            Some(Wrong::Figure("Personal Max".to_owned(), 22))
        );
        assert_eq!(
            wrong(
                "which account has room",
                &["\u{201c}Personal Max\u{201d} has 78% of its 5-hour window left, 22% used."],
                &accounts
            ),
            None
        );
        // Named by no Account's whole name: nothing to hold it to.
        assert_eq!(
            wrong(
                "how much room on max",
                &["Personal Max is 22% used."],
                &accounts
            ),
            None
        );
    }
}
