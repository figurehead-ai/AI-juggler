//! The counts an answer says ("You have 3 pools.") read off its words,
//! and what they say against the counts code made: the count of the kind
//! a failed draft counted ([`count_spoken`]). Split from
//! `answer.rs` (the size budget); keyed on the counts code made, never
//! the question's words.

use crate::features::ai::tools::Row;
use crate::features::bot::count;
use crate::features::bot::dto::BotRowKind;

/// The lead of a send-back's count to say, code's own words (the answer's
/// check holds them as given, P4).
pub(super) const SAY_AS_COUNTED: &str = "Say it as AI Juggler counted it: ";

/// A record kind's noun ("tasks", "session").
pub(super) fn kind_of_noun(word: &str) -> Option<BotRowKind> {
    let word = word.trim_end_matches(|c: char| !c.is_alphanumeric());
    Some(match word {
        "session" | "sessions" => BotRowKind::Session,
        "task" | "tasks" => BotRowKind::Task,
        "account" | "accounts" => BotRowKind::Account,
        "pool" | "pools" => BotRowKind::Pool,
        "app" | "apps" => BotRowKind::App,
        "project" | "projects" => BotRowKind::Project,
        _ => return None,
    })
}

/// 0.5.6 (the coordinator's checker bug): a number said of a record kind
/// ("2 blocked tasks", "You have 5 pools") against the rows shown of that
/// kind (those in a state the sentence names, when any): a mismatch is
/// sent back as a step. A list the result cut short isn't counted here.
/// The counts `text` says: each number and the kind of record it counts
/// ("2 accounts").
pub(super) fn counts_said(words: &[String]) -> Vec<(usize, BotRowKind)> {
    counted_nouns(words)
        .into_iter()
        .map(|(said, kind, _)| (said, kind))
        .collect()
}

/// [`counts_said`] with the noun said ("accounts").
pub(super) fn counted_nouns(words: &[String]) -> Vec<(usize, BotRowKind, String)> {
    counted_at(words)
        .into_iter()
        .map(|(_, said, kind, noun)| (said, kind, noun))
        .collect()
}

/// [`counted_nouns`] with where each count's number is in `words`.
fn counted_at(words: &[String]) -> Vec<(usize, usize, BotRowKind, String)> {
    words
        .iter()
        .enumerate()
        .filter_map(|(at, word)| {
            let said = word.parse::<usize>().ok()?;
            let (kind, noun) = words
                .iter()
                .skip(at + 1)
                .take(2)
                .find_map(|w| kind_of_noun(w).map(|k| (k, w.clone())))?;
            Some((at, said, kind, noun))
        })
        .collect()
}

/// Words a count's state may stand behind its noun after ("2 sessions
/// are waiting", "1 task that is blocked").
const STATE_GLUE: [&str; 9] = [
    "are",
    "is",
    "that",
    "which",
    "now",
    "currently",
    "still",
    "being",
    "right",
];

/// 0.5.10 (run 8, 202: "2 sessions waiting on you" passed as the totals
/// line's "sessions 2"): the states a count at `at` says of its noun: a
/// state word between the number and the noun ("2 blocked tasks"), or
/// right after the noun ("2 sessions waiting", "1 session is stuck").
/// None: a bare count.
fn states_of_count(words: &[String], at: usize) -> Vec<crate::features::bot::dto::BotState> {
    use crate::features::bot::check::state_word;
    let Some(noun_at) =
        (at + 1..words.len().min(at + 3)).find(|i| kind_of_noun(&words[*i]).is_some())
    else {
        return Vec::new();
    };
    let before = words[at + 1..noun_at].iter();
    let after = words
        .iter()
        .skip(noun_at + 1)
        .skip_while(|w| STATE_GLUE.contains(&w.as_str()))
        .take(1);
    before
        .chain(after)
        .filter_map(|w| state_word(w))
        .flatten()
        .copied()
        .collect()
}

/// The kinds `text` counts in a state ("2 sessions waiting on you").
pub(super) fn stated_kinds(text: &str) -> Vec<BotRowKind> {
    let words = crate::features::bot::check::words(&without_list_marks(text));
    counted_at(&words)
        .into_iter()
        .filter(|(at, ..)| !states_of_count(&words, *at).is_empty())
        .map(|(_, _, kind, _)| kind)
        .collect()
}

/// Whether the counts line the step was given says `said` for `noun`'s
/// kind ("accounts 13"): a total counted by code, not the rows' count
/// (the real-install check: "You have 13 accounts." beside two cited
/// accounts that run low was refused, and nothing was shown).
pub(super) fn a_code_total(given: &str, noun: &str, said: usize) -> bool {
    let stem = noun
        .trim_end_matches(|c: char| !c.is_alphanumeric())
        .trim_end_matches('s');
    let key = format!("{stem}s {said}");
    given
        .split(['\n', '\u{b7}'])
        .any(|part| part.trim().starts_with(&key))
}

/// The counts line's part of `noun`'s kind in a state ("tasks 3 (2
/// blocked)", "sessions 2 (2 open)"): whether it says `said` of one of
/// `states` (its state no wider than they say), code's own count.
fn a_code_part(
    given: &str,
    noun: &str,
    said: usize,
    states: &[crate::features::bot::dto::BotState],
) -> bool {
    let stem = noun
        .trim_end_matches(|c: char| !c.is_alphanumeric())
        .trim_end_matches('s');
    let lead = format!("{stem}s ");
    given
        .split(['\n', '\u{b7}'])
        .filter_map(|part| part.trim().strip_prefix(&lead))
        .filter_map(|rest| rest.split_once('(').and_then(|(_, r)| r.split_once(')')))
        .flat_map(|(inside, _)| inside.split([',', ';']))
        .any(|pair| {
            let words = crate::features::bot::check::words(pair);
            words.first().and_then(|n| n.parse::<usize>().ok()) == Some(said)
                && words
                    .iter()
                    .skip(1)
                    .filter_map(|w| crate::features::bot::check::state_word(w))
                    .any(|claim| claim.iter().all(|s| states.contains(s)))
        })
}

/// 0.5.7 ship bar: whether `words` claim none of a record kind ("0
/// sessions", "no reminders", "zero tasks"): the number or "no" right
/// before the noun.
pub(super) fn claims_zero(words: &[String]) -> bool {
    words.windows(2).any(|pair| {
        let noun = pair[1].trim_end_matches(|c: char| !c.is_alphanumeric());
        matches!(pair[0].as_str(), "0" | "no" | "zero")
            && (kind_of_noun(noun).is_some()
                || matches!(
                    noun,
                    "reminder" | "reminders" | "watch" | "watches" | "records"
                ))
    })
}

/// 0.5.7: what a "none" claim in a reply may rest on this run.
#[derive(Clone, Copy, Debug, Default)]
pub struct Grounds {
    /// (must 24) a spend read ran (`spend`, or `records` reading spend): a
    /// reply saying nothing was spent rests on one.
    pub spend: bool,
    /// (ship bar, P20: "There are 0 sessions on birch this week." off a
    /// refused count) a read was refused and none came back empty, so a
    /// zero claimed rests on nothing read.
    pub zero_unread: bool,
    /// The kinds the capability card left unread (bits by their place in
    /// `KINDS`): a none of one is a false denial (the reviewer's third
    /// condition, 2026-12-23).
    pub unread_kinds: u32,
}

/// The bit of `kind` in [`Grounds::unread_kinds`].
#[must_use]
pub fn kind_bit(kind: crate::features::ai::kinds::Kind) -> u32 {
    crate::features::ai::kinds::KINDS
        .iter()
        .position(|s| s.kind == kind)
        .and_then(|at| u32::try_from(at).ok())
        .and_then(|at| 1_u32.checked_shl(at))
        .unwrap_or(0)
}

/// The kind `word` names: one of its words in the pack, or its English or
/// German noun ([`crate::features::ai::kinds::KindSpec`]).
fn kind_named(word: &str) -> Option<crate::features::ai::kinds::Kind> {
    crate::features::ai::kinds::of_word(word).or_else(|| {
        crate::features::ai::kinds::KINDS
            .iter()
            .find(|s| {
                [s.en.0, s.en.1, s.de.0, s.de.1]
                    .iter()
                    .any(|noun| noun.to_lowercase() == word)
            })
            .map(|s| s.kind)
    })
}

/// Whether `text` says there is none of a kind in `unread` (bits as
/// [`Grounds::unread_kinds`]). The kind is read from the pack's own names
/// for it ([`kind_named`]); the none from the grammar of `lang`, and only
/// when it belongs to that kind's noun (the reviewer, 2026-12-23): in its
/// clause (no clause mark, conjunction or clause end between them) with
/// no other kind's noun between: a zero form before it (`zero_of`: "no
/// PRs", "keine Erinnerungen"), "any" after a negation (`any_of`: "You
/// don't have any PRs"), or a none after it (`none_after`: "PRs: none").
/// A clause that is nothing but a kind's noun (one describing word at
/// most) takes the none of the list it ends ("no watches, reminders or
/// PRs"). A clause saying the reading itself hasn't happened
/// ([`unread_said`]) is never a denial.
#[must_use]
pub fn denies_unread(text: &str, unread: u32, lang: crate::features::bot::dto::BotLang) -> bool {
    if unread == 0 {
        return false;
    }
    let g = super::judged::grammar::of(lang);
    let unread_noun = |w: &str| kind_named(w).is_some_and(|k| kind_bit(k) & unread != 0);
    // A list's label ("PRs: none"): the noun ends the part before a colon,
    // a none starts the part after it.
    for (label, rest) in text.split(':').zip(text.split(':').skip(1)) {
        let label = crate::features::bot::check::words(label);
        let rest = crate::features::bot::check::words(rest);
        let label = crate::features::ai::kinds::joined(&label);
        if label.last().is_some_and(|w| unread_noun(w))
            && rest
                .first()
                .is_some_and(|w| g.none_after.contains(&w.as_str()))
        {
            return true;
        }
    }
    // Whether the list running into the next clause says none of its kinds.
    let mut listed_none = false;
    for clause in clauses(text, g) {
        // Nothing but a kind's noun: the list's none is its own.
        if let Some(noun) = bare_kind(&clause, g) {
            if listed_none && unread_noun(noun) {
                return true;
            }
            continue;
        }
        listed_none = false;
        for (at, w) in clause.iter().enumerate() {
            if kind_named(w).is_none() {
                continue;
            }
            let none = none_of(&clause, at, g);
            if none && unread_noun(w) && !unread_said(&clause, at, g) {
                return true;
            }
            listed_none = none && at + 1 == clause.len();
        }
    }
    false
}

/// Whether the none of `clause`'s kind noun at `at` is said: a zero form
/// before it, "any" after a negation, or a none after it, with no other
/// kind's noun between.
fn none_of(clause: &[String], at: usize, g: &super::judged::grammar::Grammar) -> bool {
    let negated = |upto: usize| clause[..upto].iter().any(|w| negation(w, g));
    let before = (at.saturating_sub(3)..at)
        .rev()
        .take_while(|&k| kind_named(&clause[k]).is_none())
        .any(|k| {
            let b = clause[k].as_str();
            g.zero_of.contains(&b) || (g.any_of.contains(&b) && negated(k))
        });
    let after = clause[at + 1..clause.len().min(at + 4)]
        .iter()
        .take_while(|a| kind_named(a).is_none())
        .any(|a| g.none_after.contains(&a.as_str()));
    before || after
}

/// A negation of the grammar's.
fn negation(word: &str, g: &super::judged::grammar::Grammar) -> bool {
    g.negation.contains(&word) || word.ends_with("n't")
}

/// The kind noun a clause is nothing but ("PRs", "open PRs"): one
/// describing word at most before it, never a number or a quantity or
/// pointing word ("3 PRs", "some PRs", "your PRs": a count of the kind,
/// not the list's none).
fn bare_kind<'c>(clause: &'c [String], g: &super::judged::grammar::Grammar) -> Option<&'c str> {
    let (noun, before) = clause.split_last()?;
    kind_named(noun)?;
    let describing = |w: &String| {
        kind_named(w).is_none()
            && !g.zero_of.contains(&w.as_str())
            && !negation(w, g)
            && !w.chars().any(|c| c.is_ascii_digit())
            && !g.numbers.iter().any(|(n, _)| *n == w)
            && !g.quantity.contains(&w.as_str())
    };
    (before.is_empty() || (before.len() == 1 && before.iter().all(describing)))
        .then_some(noun.as_str())
}

/// Whether `clause` says the reading of its kind at `at` hasn't happened
/// (the reviewer, 2026-12-23): a verb of the grammar's `not_read` ("read",
/// "check", "load", "gelesen") that is the thing negated (a negation
/// before it: "haven't read", "not read yet", "noch keine … gelesen"),
/// never one after the noun behind "to" or "zu" ("no PRs to check": the
/// none is the kind's).
fn unread_said(clause: &[String], at: usize, g: &super::judged::grammar::Grammar) -> bool {
    use super::judged::text::stem;
    let is_not_read = |w: &str| {
        g.not_read
            .iter()
            .any(|r| *r == w || stem(r, g) == stem(w, g))
    };
    clause.iter().enumerate().any(|(j, w)| {
        is_not_read(w)
            && clause[..j]
                .iter()
                .any(|n| negation(n, g) || g.zero_of.contains(&n.as_str()))
            && !(j > at && g.to.contains(&clause[j - 1].as_str()))
    })
}

/// `text`'s clauses, each its words (kinds' word pairs joined): split at
/// every clause mark and at the grammar's conjunctions and clause ends.
fn clauses(text: &str, g: &super::judged::grammar::Grammar) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    for part in text.split([
        ',', ';', ':', '.', '!', '?', '(', ')', '\u{2014}', '\u{2013}',
    ]) {
        let words = crate::features::ai::kinds::joined(&crate::features::bot::check::words(part));
        let mut clause: Vec<String> = Vec::new();
        for w in words {
            if g.conj.contains(&w.as_str()) || g.clause_end.contains(&w.as_str()) {
                out.push(std::mem::take(&mut clause));
            } else {
                clause.push(w);
            }
        }
        out.push(clause);
    }
    out.retain(|c| !c.is_empty());
    out
}

/// Whether a draft claims a none it doesn't rest on (0.5.7, fact checks,
/// so on every path, the forced last step's too):
/// - (must 24: "You haven't spent any money this month" after a usage
///   read; the final-tip bank's forced step kept "You haven't spent
///   anything this month" while this was a tone check) nothing spent,
///   with no spend read this run;
/// - (ship bar, P20) "0 sessions" or "no reminders" after a refused read,
///   with no read that came back empty.
pub(super) fn none_unread(
    sentences: &[(String, Vec<String>)],
    cx: &super::answer::CheckCx<'_>,
) -> bool {
    (!cx.grounds.spend && sentences.iter().any(|(t, _)| cx.sense.spent_none(t)))
        || (cx.grounds.zero_unread
            && sentences
                .iter()
                .any(|(t, _)| claims_zero(&crate::features::bot::check::words(t))))
        || sentences
            .iter()
            .any(|(t, _)| denies_unread(t, cx.grounds.unread_kinds, cx.lang))
}

/// Class C (sam, on Bot: "You have 3 pools." sent back, and the run
/// ended on "I couldn't find anything on that."): the count code made of
/// the kind a draft counted ("3 pools"), whose own sentence a failed run
/// shows rather than nothing. Keyed on the draft's own count, never the
/// question's words.
#[must_use]
pub fn count_spoken<'c>(text: &str, counts: &'c [count::Count]) -> Option<&'c count::Count> {
    use crate::features::bot::count::Of;
    let words = crate::features::bot::check::words(text);
    counted_nouns(&words).into_iter().find_map(|(_, kind, _)| {
        let of = match kind {
            // Kinds without states only: "3 sessions failed" is no
            // count of every session.
            BotRowKind::Pool => Of::Pools,
            BotRowKind::Account => Of::Accounts,
            BotRowKind::Project => Of::Projects,
            BotRowKind::App => Of::Apps,
            _ => return None,
        };
        counts
            .iter()
            .find(|c| c.ask.of == of && c.scope.is_none() && !c.sentence.is_empty())
    })
}

/// `text` without its numbered list's marks ("1. Account …"): a mark is
/// never a count (the control run, must 39: "1. Account “Alder · Claude”
/// 2. Account …" was held as "1 account" against two, and went back).
pub(super) fn without_list_marks(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.char_indices().peekable();
    let mut after_break = true;
    while let Some((at, c)) = chars.next() {
        if after_break && c.is_ascii_digit() {
            let digits: String = text[at..]
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            let rest = &text[at + digits.len()..];
            if digits.len() <= 2
                && rest.starts_with(". ")
                && rest[2..]
                    .chars()
                    .next()
                    .is_some_and(|n| n.is_uppercase() || n == '\u{201c}')
            {
                for _ in 1..digits.len() + 2 {
                    chars.next();
                }
                after_break = true;
                continue;
            }
        }
        out.push(c);
        after_break = matches!(c, '\n' | ':') || (c == ' ' && out.trim_end().ends_with(['.', ':']));
    }
    out
}

/// 0.5.10 (run 8, 202: "2 sessions waiting on you" over "Every one of
/// your sessions (read by code, complete: 2): “api · …” [r1], asks you,
/// “web · …” [r6], working", the reply citing none of them): the rows of
/// `kind` a complete listing in `given` names by handle, when it names
/// every one; none otherwise.
pub(super) fn listed_rows(
    given: &str,
    refs: &crate::features::ai::tools::RefTable,
    kind: BotRowKind,
) -> Vec<Row> {
    for line in given.lines() {
        let Some((_, rest)) = line.split_once("Every one of your ") else {
            continue;
        };
        let noun = rest.split_whitespace().next().unwrap_or("").to_lowercase();
        if kind_of_noun(&noun) != Some(kind) {
            continue;
        }
        let Some(total) = rest
            .split_once("complete: ")
            .and_then(|(_, n)| n.split(|c: char| !c.is_ascii_digit()).next())
            .and_then(|n| n.parse::<usize>().ok())
        else {
            continue;
        };
        let rows: Vec<Row> = rest
            .split('[')
            .skip(1)
            .filter_map(|part| part.split_once(']').map(|(handle, _)| handle))
            .filter_map(|handle| refs.row(handle).cloned())
            .filter(|row| row.kind == kind)
            .collect();
        if rows.len() == total {
            return rows;
        }
    }
    Vec::new()
}

/// The stem of a state's word as an answer says it ("block" in "blocked",
/// "ask" in "asking").
pub(super) const fn state_key(state: crate::features::bot::dto::BotState) -> &'static str {
    use crate::features::bot::dto::BotState;
    match state {
        BotState::AsksYou => "ask",
        BotState::Stuck => "stuck",
        BotState::Limit => "limit",
        BotState::Failed => "fail",
        BotState::Blocked => "block",
        BotState::InReview => "review",
        BotState::Working => "working",
        BotState::Idle => "idle",
        BotState::Parked => "park",
        BotState::Background => "background",
        BotState::Finished => "finish",
        BotState::Ended => "ended",
        BotState::Done => "done",
        BotState::Ready => "ready",
        BotState::Todo => "todo",
        BotState::Cancelled => "cancel",
    }
}

/// `text` says a count of a kind of record ("You have 13 sessions.").
pub(super) fn states_a_count(text: &str) -> bool {
    !counted_nouns(&crate::features::bot::check::words(&without_list_marks(
        text,
    )))
    .is_empty()
}

#[cfg(test)]
pub(super) fn miscounted(text: &str, rows: &[Row]) -> bool {
    miscounted_in(text, rows, "", &[])
}

/// [`miscounted`], a code total in `given` aside, and a part of a pools
/// count by who made them ("1 made by you, 4 project pools").
pub(super) fn miscounted_in(
    text: &str,
    rows: &[Row],
    given: &str,
    counts: &[count::Count],
) -> bool {
    let words = crate::features::bot::check::words(&without_list_marks(text));
    for (at, said, kind, noun) in counted_at(&words) {
        // A code total excuses a bare count only: a count of those in a
        // state is held to the rows in that state (run 8, 202).
        let claimed = states_of_count(&words, at);
        if (claimed.is_empty() && a_code_total(given, &noun, said))
            || (!claimed.is_empty() && a_code_part(given, &noun, said, &claimed))
            || (kind == BotRowKind::Pool
                && counts
                    .iter()
                    .filter_map(|c| c.pools.as_ref())
                    .any(|split| split.sizes().contains(&u32::try_from(said).unwrap_or(0))))
        {
            continue;
        }
        let of_kind: Vec<&Row> = rows.iter().filter(|r| r.kind == kind).collect();
        if of_kind.is_empty() || of_kind.len() >= super::answer::LISTED_MAX {
            continue;
        }
        let stated = of_kind
            .iter()
            .filter(|r| {
                r.state.is_some_and(|s| {
                    if claimed.is_empty() {
                        words.iter().any(|w| w.starts_with(state_key(s)))
                    } else {
                        claimed.contains(&s)
                    }
                })
            })
            .count();
        let held = if stated == 0 { of_kind.len() } else { stated };
        if said != held {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::{claims_zero, counted_nouns};

    /// 0.5.8 (the coordinator: read-back corrected "4" in an answer to
    /// 3+5 into an account count): only a number said of a kind is a
    /// count; a bare arithmetic result never is, so nothing corrects or
    /// replaces it with a record count.
    #[test]
    fn a_bare_arithmetic_result_is_never_a_count() {
        let words = |t: &str| crate::features::bot::check::words(t);
        for general in ["8.", "3 + 5 = 8.", "3+5 equals 8.", "It's 8.", "Acht."] {
            assert!(counted_nouns(&words(general)).is_empty(), "{general}");
        }
        assert_eq!(counted_nouns(&words("You have 4 accounts.")).len(), 1);
    }

    /// A none of a record kind is read; other "no" is not.
    #[test]
    fn a_zero_of_a_kind_is_read() {
        let said = |t: &str| claims_zero(&crate::features::bot::check::words(t));
        assert!(said("There are 0 sessions on birch this week."));
        assert!(said("There are no reminders set."));
        assert!(!said("Work Max has no room left."));
        assert!(!said("You have 3 sessions."));
    }
}
