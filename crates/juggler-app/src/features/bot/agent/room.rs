//! 0.5.7 (class D of the persona bank): an Account's room said wrong.
//! "which account has room" was answered "Work Max has room. It is 96% of
//! its 5-hour window used.", and "how much room on work max" about
//! Personal Max. Two rules of the answer's Check step, over every engine's
//! reply (a plain reply too), each sending the draft back once:
//!
//! - **Room claimed on a full window.** A sentence saying an Account has
//!   room while its fullest window is [`FULL`] % used or more.
//! - **Room credited where there is less.** A sentence crediting one
//!   Account with room or recommending it ("has the most room", "is your
//!   best bet", "you're fine on it", "use it instead"), the Account taken
//!   from its name, else the rows it cites, else the sentence before it
//!   ("This account has the most room."), is held to [`ranked`]: wrong
//!   when that Account is nearly out, or when the question names no
//!   Account and another has more room that the answer never credits.
//!   The credit is read by its sense (words crediting room or a choice,
//!   none saying scarcity, a wait or a negation), never by one phrase;
//!   [`claims_room`]'s phrases stay as a backstop. The word classes are
//!   this check's floor, not the model's judgement: once whole-prompt
//!   embeddings land in the context builder, a sentence's credit
//!   may be judged by its sense through that embedder, these word
//!   classes kept under it.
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
    /// It credited this Account with room; this other one has more and
    /// the answer never said so.
    NotMost(String, String),
    /// 0.5.10 (run 8, 195, 133 and 184: "The account “Work” is out of
    /// usage: 0% of its weekly window is left" of an Account with no
    /// reading): a share, or out of usage, said of this Account, which
    /// has no usage reading.
    NoReading(String),
    /// 0.5.10 (run 10, 2: "“work” – no usage reading" of the lower-case
    /// Account, which has one; its case twin “Work” has none): no reading
    /// said of this Account, which has one.
    HasReading(String),
}

/// One Account's room: its fullest window's share left, and when that
/// window resets.
#[derive(Clone, Copy, Debug)]
pub struct Room<'r> {
    /// The Account.
    pub row: &'r Row,
    /// The share of its fullest window left, percent.
    pub left: u32,
    /// When that window resets.
    pub resets_at_ms: Option<i64>,
}

/// Whether so little is left that the Account is nearly out.
#[must_use]
pub const fn nearly_out(left: u32) -> bool {
    left < 100 - FULL
}

/// The Accounts of `rows` with a usage reading, the most room first (by
/// the fullest window, as the check holds them): what the room line says
/// and what a credit of room is held to.
#[must_use]
pub fn ranked<'r>(rows: impl IntoIterator<Item = &'r Row>) -> Vec<Room<'r>> {
    let mut out: Vec<Room<'r>> = rows
        .into_iter()
        .filter(|r| r.kind == BotRowKind::Account && !r.gone && !r.name_hidden)
        .filter_map(|row| {
            let (used, resets_at_ms) = row
                .windows
                .iter()
                .max_by_key(|w| w.used_percent)
                .map(|w| (w.used_percent, w.resets_at_ms))
                .or_else(|| row.used_percent.map(|u| (u, row.resets_at_ms)))?;
            Some(Room {
                row,
                left: 100_u32.saturating_sub(used),
                resets_at_ms,
            })
        })
        .collect();
    out.sort_by(|a, b| {
        b.left
            .cmp(&a.left)
            .then_with(|| a.row.title.to_lowercase().cmp(&b.row.title.to_lowercase()))
    });
    out
}

/// Words crediting something with room or picking it: room itself, plenty
/// of it, the best or a fine choice, using or switching to it.
const CREDIT: &[&str] = &[
    "room",
    "space",
    "capacity",
    "headroom",
    "plenty",
    "lots",
    "most",
    "more",
    "best",
    "bet",
    "fine",
    "good",
    "ok",
    "okay",
    "available",
    "enough",
    "free",
    "recommend",
    "use",
    "switch",
    "pick",
    "choose",
    "try",
    "instead",
    "platz",
    "genug",
    "beste",
    "besten",
    "nimm",
    "wechsle",
];

/// Words saying scarcity, a wait or a negation: a sentence with one
/// credits nothing ("no room", "nearly out", "use it again after 5").
const SCARCE: &[&str] = &[
    "no",
    "not",
    "never",
    "none",
    "little",
    "low",
    "out",
    "limit",
    "nearly",
    "almost",
    "near",
    "full",
    "barely",
    "hardly",
    "least",
    "only",
    "used",
    "again",
    "until",
    "after",
    "wait",
    "resets",
    "back",
    "don't",
    "doesn't",
    "isn't",
    "can't",
    "kein",
    "keinen",
    "nicht",
    "wenig",
    "knapp",
    "fast",
    "voll",
    "genutzt",
    "verbraucht",
    "wieder",
    "bis",
];

/// Whether `text` credits its subject with room or recommends it, read by
/// its sense: a crediting word and no word of scarcity, wait or negation.
fn credits(text: &str) -> bool {
    let words = crate::features::bot::check::words(text);
    words.iter().any(|w| CREDIT.contains(&w.as_str()))
        && !words.iter().any(|w| SCARCE.contains(&w.as_str()))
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
        } else if span.iter().any(|w| {
            // 0.5.10 (run 9, 157: "“Work” … is at 0% usage" of an Account
            // with no reading): a share of "usage" is one used.
            matches!(
                *w,
                "used" | "genutzt" | "verbraucht" | "usage" | "use" | "utilization" | "nutzung"
            )
        }) {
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
    names_exactly(&text.to_lowercase(), &title.to_lowercase())
}

/// `text` names `title` in its own case (whole words).
fn names_exactly(text: &str, title: &str) -> bool {
    let title = title.trim();
    !title.is_empty()
        && text.match_indices(title).any(|(at, _)| {
            let before = text[..at].chars().next_back();
            let after = text[at + title.len()..].chars().next();
            before.is_none_or(|c| !c.is_alphanumeric())
                && after.is_none_or(|c| !c.is_alphanumeric())
        })
}

/// 0.5.10: whether `text` says how much of an Account's usage is used or
/// left, or that it is out or near its limit (never denied: "has no
/// usage reading", "can't say whether it's out").
fn says_usage(text: &str) -> bool {
    let words = crate::features::bot::check::words(text);
    let denied = words.iter().any(|w| {
        matches!(
            w.as_str(),
            "no" | "not"
                | "never"
                | "can't"
                | "cannot"
                | "isn't"
                | "doesn't"
                | "unknown"
                | "kein"
                | "keine"
                | "nicht"
        )
    });
    let lower = format!(" {} ", words.join(" "));
    let out = [
        " out of usage ",
        " out of room ",
        " runs out ",
        " ran out ",
        " run out ",
        " at its limit ",
        " near its limit ",
        " hit its limit ",
        " reached its limit ",
        " nearly out ",
        " almost out ",
        " runs low ",
        " running low ",
    ]
    .iter()
    .any(|p| lower.contains(p));
    // Any share said of it is a figure of its usage (run 9, 157).
    !denied && (out || !shares(text).is_empty() || text.contains('%') || claims_room(text))
}

/// 0.5.10 (run 10, 2): whether `text` says there is no usage reading
/// ("no usage reading", "has no reading", "without a reading", "isn't
/// read"): a negation within three words before "reading".
fn denies_reading(text: &str) -> bool {
    let words = crate::features::bot::check::words(text);
    words.iter().enumerate().any(|(at, w)| {
        matches!(w.as_str(), "reading" | "readings")
            && words[at.saturating_sub(3)..at].iter().any(|n| {
                matches!(
                    n.as_str(),
                    "no" | "not" | "without" | "isn't" | "hasn't" | "kein" | "keine"
                )
            })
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
        // D-184 (bank4, maya 14: "two accounts with room left: “Work Max”
        // (4% …) and “Personal Max” …").
        "with room",
        "room left",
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
#[cfg(test)]
#[must_use]
pub fn wrong(question: &str, sentences: &[&str], accounts: &[Row]) -> Option<Wrong> {
    let cited: Vec<(&str, Vec<String>)> = sentences.iter().map(|t| (*t, Vec::new())).collect();
    wrong_cited(question, &cited, accounts)
}

/// [`wrong`], each sentence with the ids of the rows it cites (a sentence
/// naming no Account is about the Accounts it cites).
#[must_use]
pub fn wrong_cited(
    question: &str,
    sentences: &[(&str, Vec<String>)],
    accounts: &[Row],
) -> Option<Wrong> {
    let accounts: Vec<&Row> = accounts
        .iter()
        .filter(|r| r.kind == BotRowKind::Account && !r.name_hidden)
        .collect();
    let texts: Vec<&str> = sentences.iter().map(|(t, _)| *t).collect();
    for text in &texts {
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
    if let Some(credit) = credited(question, sentences, &accounts) {
        return Some(credit);
    }
    for text in &texts {
        let mut named: Vec<&&Row> = accounts.iter().filter(|r| names(text, &r.title)).collect();
        // 0.5.10 (run 8: "Work" named both “Work” and “work”, and the
        // figure went unchecked): names that differ only in case are told
        // apart by the case said.
        if named.len() > 1 {
            let exact: Vec<&&Row> = named
                .iter()
                .copied()
                .filter(|r| names_exactly(text, &r.title))
                .collect();
            // 0.5.10 (run 11: "Your "Work" account (lower-case w) is out
            // of usage" of lower-case “work”, true): the case it says the
            // name is in tells them apart before the case it wrote.
            let lower = text.to_lowercase();
            let says_lower = ["lower-case", "lowercase", "lower case"]
                .iter()
                .any(|p| lower.contains(p));
            let says_capital = ["capital", "upper-case", "uppercase"]
                .iter()
                .any(|p| lower.contains(p));
            let by_case: Vec<&&Row> = named
                .iter()
                .copied()
                .filter(|r| {
                    let all_lower = r.title == r.title.to_lowercase();
                    (says_lower && all_lower) || (says_capital && !all_lower)
                })
                .collect();
            if says_lower != says_capital && by_case.len() == 1 {
                named = by_case;
            } else if exact.len() == 1 {
                named = exact;
            }
        }
        let [row] = named.as_slice() else { continue };
        let windows = held(row);
        if !windows.is_empty() && denies_reading(text) {
            return Some(Wrong::HasReading(row.title.clone()));
        }
        if windows.is_empty() {
            if says_usage(text) {
                return Some(Wrong::NoReading(row.title.clone()));
            }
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
    let all = texts.join(" ");
    let spoke_of: Vec<&&Row> = accounts.iter().filter(|r| names(&all, &r.title)).collect();
    let answered = spoke_of.iter().any(|r| asked.iter().any(|a| a.id == r.id));
    (!spoke_of.is_empty() && !answered).then(|| Wrong::Other(asked[0].title.clone()))
}

/// The credits of room in `sentences`, each held to the ranking: the
/// Account a sentence is about is the one it names, else the one it
/// cites, else the one the sentence before it was about.
fn credited(question: &str, sentences: &[(&str, Vec<String>)], accounts: &[&Row]) -> Option<Wrong> {
    let ranking = ranked(accounts.iter().copied());
    let top = ranking.first()?;
    let asked = accounts.iter().any(|r| names(question, &r.title));
    let credited: Vec<&Row> = crediting(sentences, accounts)
        .into_iter()
        .map(|(_, row)| row)
        .collect();
    for row in &credited {
        let Some(room) = ranking.iter().find(|r| r.row.id == row.id) else {
            continue;
        };
        if nearly_out(room.left) {
            return Some(Wrong::Full(row.title.clone(), 100 - room.left));
        }
    }
    let credits_top = credited.iter().any(|row| {
        ranking
            .iter()
            .any(|r| r.row.id == row.id && r.left >= top.left)
    });
    if asked || credits_top {
        return None;
    }
    credited
        .first()
        .map(|row| Wrong::NotMost(row.title.clone(), top.row.title.clone()))
}

/// Each sentence of `sentences` that credits an Account with room, by its
/// index, with that Account: the one it names, else the one it cites, else
/// the one the sentence before it was about.
fn crediting<'r>(sentences: &[(&str, Vec<String>)], accounts: &[&'r Row]) -> Vec<(usize, &'r Row)> {
    let mut subject: Option<&Row> = None;
    let mut out = Vec::new();
    for (at, (text, cites)) in sentences.iter().enumerate() {
        let named: Vec<&Row> = accounts
            .iter()
            .copied()
            .filter(|r| names(text, &r.title))
            .collect();
        let about: Vec<&Row> = if named.is_empty() {
            accounts
                .iter()
                .copied()
                .filter(|r| cites.contains(&r.id))
                .collect()
        } else {
            named.clone()
        };
        let this = match about.as_slice() {
            [one] => Some(*one),
            [] => subject,
            _ => None,
        };
        subject = this;
        // 0.5.7 (the control run, must 38: "Would you like me to proceed
        // with the account switch?" credited the App named the line
        // before, nearly out, and a right draft went back): a question
        // back credits nothing.
        let asks = text.trim_end().ends_with('?');
        if asks || !(claims_room(text) || credits(text)) {
            continue;
        }
        if let Some(row) = this {
            out.push((at, row));
        } else if claims_room(text) {
            // "Two accounts have room: “Work Max” … and “Personal Max” …":
            // each named one is credited.
            out.extend(named.into_iter().map(|row| (at, row)));
        }
    }
    out
}

/// D-184 (bank4, maya 33 and 14: a room answer crediting an Account at
/// 96 % went back, a step, or the follow-up's "two accounts with room
/// left: Work Max … and Personal Max …" stood): the sentences that credit
/// a nearly-out Account with room, by index, so code can leave them out.
#[must_use]
pub fn credits_full_at(sentences: &[(&str, Vec<String>)], accounts: &[Row]) -> Vec<usize> {
    let accounts: Vec<&Row> = accounts
        .iter()
        .filter(|r| r.kind == BotRowKind::Account && !r.name_hidden)
        .collect();
    let mut out: Vec<usize> = crediting(sentences, &accounts)
        .into_iter()
        .filter(|(_, row)| fullest(row).is_some_and(|u| u >= FULL))
        .map(|(at, _)| at)
        .collect();
    out.dedup();
    out
}

/// Whether a sentence of the draft, as written, credits something with
/// room (a lead like "I found the account with room:" is tidied away
/// later, its credit with it).
#[must_use]
pub fn credits_room(sentences: &[(&str, Vec<String>)]) -> bool {
    sentences
        .iter()
        .any(|(t, _)| !t.trim_end().ends_with('?') && (claims_room(t) || credits(t)))
}

/// The room line's sentence for row `at` of `verdict`, with the handle of
/// its Account (the run's ref table issued one when the line came in).
fn line_sentence(
    verdict: &crate::features::bot::usage::Verdict,
    at: usize,
    refs: &crate::features::ai::tools::refs::RefTable,
) -> Option<(String, Vec<String>)> {
    let n = u32::try_from(at + 1).ok()?;
    let (sentence, _) = verdict.sentences.iter().find(|(_, cites)| cites == &[n])?;
    let row = verdict.rows.get(at)?;
    let handle = refs.handle_of(crate::features::ai::tools::RefKind::Account, &row.id);
    Some((sentence.clone(), handle.into_iter().collect()))
}

/// D-184 (bank4, maya 33 and 14): a room answer that credited a
/// nearly-out Account, fixed in code instead of a send-back (a step):
/// those sentences left out, and the room line's sentence for the Account
/// with the most room added when the rest doesn't name it. `false` when
/// it can't (no room line this run, or nothing would be left), and the
/// send-back stands.
pub(super) fn refill(
    sentences: &mut Vec<(String, Vec<String>)>,
    full: &[usize],
    verdict: Option<&crate::features::bot::usage::Verdict>,
    refs: &crate::features::ai::tools::refs::RefTable,
) -> bool {
    let Some(verdict) = verdict else {
        return false;
    };
    let top = verdict.most_room().and_then(|at| {
        Some((
            verdict.rows.get(at)?.title.clone(),
            line_sentence(verdict, at, refs)?,
        ))
    });
    let kept: Vec<(String, Vec<String>)> = sentences
        .iter()
        .enumerate()
        .filter(|(at, _)| !full.contains(at))
        .map(|(_, s)| s.clone())
        .collect();
    let mut kept = kept;
    if let Some((title, line)) = top
        && !kept.iter().any(|(t, _)| names(t, &title))
    {
        kept.push(line);
    }
    if kept.is_empty() || kept.len() == sentences.len() && full.is_empty() {
        return false;
    }
    *sentences = kept;
    true
}

/// D-184 (bank4, maya 10 in both runs: "which account has room" said only
/// "“Personal Max” has 62% …" while the room line held three): a room
/// answer naming fewer Accounts than the room line holds gets the line's
/// sentences for the rest, in code. Only on a thread's first turn, when
/// the question names no Account and the draft credited room (`credited`;
/// "and the other one?" asks for one).
pub(super) fn completed(
    sentences: &mut Vec<(String, Vec<String>)>,
    question: &str,
    follow_up: bool,
    credited: bool,
    verdict: Option<&crate::features::bot::usage::Verdict>,
    refs: &crate::features::ai::tools::refs::RefTable,
) {
    let Some(verdict) = verdict else { return };
    if follow_up || !credited || verdict.rows.iter().any(|r| names(question, &r.title)) {
        return;
    }
    let all: String = sentences
        .iter()
        .map(|(t, _)| t.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let named = |title: &str| names(&all, title);
    if !verdict.rows.iter().any(|r| named(&r.title)) {
        return;
    }
    for (at, row) in verdict.rows.iter().enumerate() {
        if !named(&row.title)
            && let Some(line) = line_sentence(verdict, at, refs)
        {
            sentences.push(line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Wrong, ranked, wrong, wrong_cited};
    use crate::features::bot::world::tests_support::account;

    /// The coordinator's class D tests: "which account has room" with Work
    /// Max 96 % used and Personal 29 % gives Personal; room credited to
    /// Work Max in other words ("the most room" said of "this account",
    /// "plenty of space", "your best bet", "you're fine on") is caught by
    /// its sense, the Account taken from the sentence before or its cite.
    /// The control run, must 38, word for word: a question back after a
    /// line naming a nearly-out Account credits it nothing.
    #[test]
    fn a_question_back_credits_no_room() {
        let accounts = [account("Team A", 96), account("Team B", 40)];
        assert_eq!(
            wrong(
                "move login to team B",
                &[
                    "Account \u{201c}Team B\u{201d} (60% left of its weekly window, 40% used).",
                    "Session \u{201c}login-flow\u{201d} (waiting on you, in project \u{201c}api\u{201d}, app \u{201c}Team A\u{201d}).",
                    "Would you like me to proceed with the account switch, or explore another option?",
                ],
                &accounts
            ),
            None
        );
    }

    #[test]
    fn room_credited_where_there_is_less_is_caught_by_its_sense() {
        let accounts = [account("Work Max", 96), account("Personal Max", 29)];
        let ranking = ranked(accounts.iter());
        assert_eq!(ranking[0].row.title, "Personal Max");
        assert_eq!(ranking[0].left, 71);
        let q = "which account has room";
        assert_eq!(
            wrong(
                q,
                &["\u{201c}Personal Max\u{201d} has the most room, 71% left."],
                &accounts
            ),
            None
        );
        assert_eq!(wrong(q, &["Use Personal Max."], &accounts), None);
        let full = Some(Wrong::Full("Work Max".to_owned(), 96));
        // The real run, word for word: the claim in the sentence after.
        assert_eq!(
            wrong(
                q,
                &[
                    "The account \u{201c}Work Max\u{201d} has 4% left of its 5-hour window, with 96% used.",
                    "It resets at 8:33 AM today.",
                    "This account has the most room."
                ],
                &accounts
            ),
            full
        );
        for credit in [
            "Work Max has plenty of space.",
            "Work Max is your best bet.",
            "You're fine on Work Max.",
            "Go with Work Max instead.",
        ] {
            assert_eq!(wrong(q, &[credit], &accounts), full, "{credit}");
        }
        // Cited, not named.
        assert_eq!(
            wrong_cited(
                q,
                &[("That one has the most room.", vec!["Work Max".to_owned()])],
                &accounts
            ),
            full
        );
        // Scarcity, a wait or a negation credits nothing.
        for fine in [
            "Work Max is nearly out.",
            "Work Max is not your best bet.",
            "You can use Work Max again after 8:33 AM.",
            "Work Max has no room left.",
        ] {
            assert_eq!(wrong(q, &[fine], &accounts), None, "{fine}");
        }
        // Room credited to one while another has more, the question
        // naming none: sent back unless the most is credited too.
        let three = [
            account("Work Max", 96),
            account("Personal Max", 22),
            account("ChatGPT Plus", 10),
        ];
        assert_eq!(
            wrong(q, &["\u{201c}Personal Max\u{201d} has room."], &three),
            Some(Wrong::NotMost(
                "Personal Max".to_owned(),
                "ChatGPT Plus".to_owned()
            ))
        );
        assert_eq!(
            wrong(
                q,
                &[
                    "\u{201c}ChatGPT Plus\u{201d} has the most room, and \u{201c}Personal Max\u{201d} has room too."
                ],
                &three
            ),
            None
        );
        // Asked about one Account: only whether it is nearly out counts.
        assert_eq!(
            wrong(
                "how much room on personal max",
                &["Personal Max is fine for now."],
                &three
            ),
            None
        );
    }

    /// The room read ranks and labels (the coordinator's primary fix): the
    /// model reads which has the most room, and which is nearly out.
    #[test]
    fn the_room_line_says_the_ranking_in_words() {
        let accounts = [
            account("Work Max", 96),
            account("Personal Max", 22),
            account("ChatGPT Plus", 10),
        ];
        let rows: Vec<&crate::features::ai::tools::Row> = accounts.iter().collect();
        assert_eq!(
            super::super::prompt::room_line(&rows, 0, 0).unwrap(),
            "Room by Account, most first: most room \u{201c}ChatGPT Plus\u{201d}, 90% left; then \u{201c}Personal Max\u{201d}, 78% left; least \u{201c}Work Max\u{201d}, 4% left (nearly out)."
        );
        let out = [account("Work Max", 96), account("Personal Max", 95)];
        let rows: Vec<&crate::features::ai::tools::Row> = out.iter().collect();
        assert!(
            super::super::prompt::room_line(&rows, 0, 0)
                .unwrap()
                .starts_with("Room by Account: none has much room; the most is \u{201c}Personal Max\u{201d}, 5% left (nearly out)")
        );
        assert!(super::super::prompt::room_line(&rows[..1], 0, 0).is_none());
    }

    /// The coordinator's third test: asked about Work Max on Personal
    /// Max's page, an answer about Personal Max only is sent back.
    #[test]
    fn the_account_the_question_names_beats_the_screens() {
        let accounts = [account("Work Max", 96), account("Personal Max", 22)];
        assert_eq!(
            wrong(
                "how much room on work max",
                &["\u{201c}Personal Max\u{201d} has 78% left of its 5-hour window."],
                &accounts
            ),
            Some(Wrong::Other("Work Max".to_owned()))
        );
        assert_eq!(
            wrong(
                "how much room on work max",
                &["\u{201c}Work Max\u{201d} has 4% left of its 5-hour window."],
                &accounts
            ),
            None
        );
    }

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
            // ChatGPT Plus has more (90 % left).
            Some(Wrong::NotMost(
                "Personal Max".to_owned(),
                "ChatGPT Plus".to_owned()
            ))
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
