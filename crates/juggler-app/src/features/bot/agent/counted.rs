//! The counts an answer says ("You have 3 pools.") read off its words,
//! and what they say against the counts code made: a kind's total said
//! as if every record were listed ([`unlisted_said`]), and the count of
//! the kind a failed draft counted ([`count_spoken`]). Split from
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

/// A bare account total ("You have 4 accounts.", "There are 4 accounts in
/// total.") said with another number than the `held` accounts on record,
/// said with the record's: the number right before the noun, the noun
/// last or followed only by a total's words. "2 accounts run low" or
/// "4 Claude accounts" count a part, and stand.
pub(super) fn account_total_said(text: &str, held: usize) -> Option<String> {
    const TOTAL: [&str; 6] = ["", "in total", "total", "altogether", "in all", "set up"];
    let words: Vec<&str> = text.split_whitespace().collect();
    let at = words.iter().position(|w| {
        matches!(
            w.trim_end_matches(|c: char| !c.is_alphanumeric()),
            "account" | "accounts"
        )
    })?;
    let said: usize = words.get(at.checked_sub(1)?)?.parse().ok()?;
    let tail = words[at + 1..]
        .join(" ")
        .trim_end_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase();
    if said == held || !TOTAL.contains(&tail.as_str()) {
        return None;
    }
    let noun = if held == 1 { "account" } else { "accounts" };
    let end = words[at].trim_start_matches(|c: char| c.is_alphanumeric());
    let mut out: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    out[at - 1] = held.to_string();
    out[at] = format!("{noun}{end}");
    Some(out.join(" "))
}

/// 0.5.8 (the probe: "How many accounts are there?" listed each
/// account's room and ended "You have 4 accounts.", which the plain cut to
/// four sentences dropped): a reply's count of records is never what the
/// cut takes. When only sentences past `most` say one, the first of them
/// takes the last kept place.
pub(super) fn keep_a_total(split: &mut [String], most: usize) {
    let says_count =
        |text: &str| !counted_nouns(&crate::features::bot::check::words(text)).is_empty();
    if most == 0 || split.len() <= most || split[..most].iter().any(|t| says_count(t)) {
        return;
    }
    if let Some(at) = split[most..].iter().position(|t| says_count(t)) {
        split.swap(most - 1, most + at);
    }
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
}

/// 0.5.7 ship bar (priya 7: "You have 4 accounts." citing nothing, five on
/// record): each bare account total that cites no record says the
/// record's own count (`held`; none held: left alone).
///
/// 0.5.8 (the gate: an aside turn's "You have 8 accounts." became "You
/// have 1 account."): `held` is the count the step's card gave, none when
/// it gave none.
pub(super) fn with_account_totals(sentences: &mut [(String, Vec<String>)], held: Option<usize>) {
    let Some(held) = held.filter(|n| *n > 0) else {
        return;
    };
    for (text, cites) in sentences {
        if cites.is_empty()
            && let Some(fixed) = account_total_said(text, held)
        {
            *text = fixed;
        }
    }
}

/// D-184 (bank4, devon 8 in both runs: the send-back quoted the whole
/// pools count, and the redraft "6 pools in total … You made 1 … 4
/// project pools" dropped the empty one, its "1" passing for both 1s): an
/// answer saying a pools total by who made them that never names an empty
/// pool Pools doesn't list gets code's own sentence for it.
pub(super) fn with_hidden_pools(
    sentences: &mut Vec<(String, Vec<String>)>,
    counts: &[count::Count],
) {
    let all: String = sentences
        .iter()
        .map(|(t, _)| t.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let said = counted_nouns(&crate::features::bot::check::words(&all));
    for count in counts {
        let Some(split) = count.pools.as_ref() else {
            continue;
        };
        let Some(first) = split.hidden.first() else {
            continue;
        };
        let total = usize::try_from(count.total).ok();
        let says_total = said
            .iter()
            .any(|(n, kind, _)| *kind == BotRowKind::Pool && Some(*n) == total);
        let lower = all.to_lowercase();
        if !says_total
            || split.hidden.iter().any(|name| all.contains(name.as_str()))
            || lower.contains("empty")
        {
            continue;
        }
        if let Some(line) = super::given::sentences(&count.sentence)
            .into_iter()
            .find(|line| line.contains(first.as_str()))
        {
            let cites = sentences.last().map(|(_, c)| c.clone()).unwrap_or_default();
            sentences.push((line, cites));
        }
    }
}

/// The whole counts of `kind` this run made that have a listed/hidden
/// split: `(total, listed)`.
pub(super) fn split_counts(
    counts: &[count::Count],
    kind: BotRowKind,
) -> impl Iterator<Item = (u32, u32)> + '_ {
    use crate::features::bot::count::Of;
    counts.iter().filter_map(move |c| {
        let of = match kind {
            BotRowKind::Pool => Of::Pools,
            BotRowKind::Session => Of::Sessions,
            BotRowKind::Task => Of::Tasks,
            _ => return None,
        };
        (c.ask.of == of).then_some(())?;
        Some((
            c.total,
            c.split
                .as_ref()
                .map(|s| s.listed)
                .filter(|l| *l < c.total)?,
        ))
    })
}

/// 0.5.6 (north star §6; the maintainer's own complaint, word for word:
/// "You have 82 pools." while Pools lists none): a kind's total said as
/// a bare count, when its screen lists fewer, and the answer doesn't
/// also say how many it lists. Keyed on the counts code made, never the
/// question's words. The send-back: how many are listed, how many not,
/// and why, from the records' own words.
#[must_use]
pub fn unlisted_said(text: &str, counts: &[count::Count]) -> Option<String> {
    let words = crate::features::bot::check::words(text);
    let said = counted_nouns(&words);
    said.iter().find_map(|(n, kind, noun)| {
        let (total, listed) =
            split_counts(counts, *kind).find(|(total, _)| usize::try_from(*total).ok() == Some(*n))?;
        // Said apart: the listed part and the rest each said, as a digit
        // or a word, of whatever noun ("You have 3 pools. Two are on
        // Pools, and one is an empty project pool."; class C: that was
        // sent back for its "Two are", and the run ended on a fragment).
        let numbers: Vec<u64> = words
            .iter()
            .filter_map(|w| {
                w.parse::<u64>()
                    .ok()
                    .or_else(|| crate::features::bot::check::number_word(w))
            })
            .collect();
        let apart = listed > 0
            && numbers.contains(&u64::from(listed))
            && numbers.contains(&u64::from(total - listed));
        let of = counts
            .iter()
            .find(|c| c.total == total && c.split.as_ref().is_some_and(|s| s.listed == listed));
        // 0.5.7 ship bar (must 4 on Home, 3 of 3 runs over 10 s: "You have
        // 6 pools: 1 made by you, 4 project pools made automatically, and 1
        // empty one not on Pools." sent back): pools said by who made them,
        // every part's size said, are said apart.
        // A split all in one part says nothing by the total alone.
        let by_maker = of.and_then(|c| c.pools.as_ref()).is_some_and(|split| {
            let parts: Vec<u32> = split.sizes().into_iter().filter(|n| *n > 0).collect();
            parts.len() > 1 && parts.iter().all(|n| numbers.contains(&u64::from(*n)))
        });
        if apart || by_maker {
            return None;
        }
        let noun = noun.trim_end_matches(|c: char| !c.is_alphanumeric());
        // Class C (devon: "There are 5 pools listed… the sixth is empty"
        // where 1 is the user's and 4 automatic): pools are said by who
        // made them, as code's count says it, not as listed or not.
        if let Some(count) = of.filter(|c| c.pools.is_some()) {
            return Some(format!(
                "Your answer said {total} {noun} without who made them. {SAY_AS_COUNTED}\u{201c}{}\u{201d}",
                count.sentence
            ));
        }
        let why = of
            .and_then(|c| c.split.as_ref().map(|s| s.why.clone()))
            .unwrap_or_default();
        Some(format!(
            "Your answer said {total} {noun} as if all were listed. Its screen lists {listed} of them; the other {} aren't listed ({why}). Say both: how many are listed, and the {} that aren't and why.",
            total - listed,
            total - listed
        ))
    })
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

/// The two narrow normalisers (the coordinator's ruling: never touching
/// other wording). The user's records are theirs: a small model's "I have
/// 5 pools" is said "You have 5 pools" (only "I have" and a number of a
/// record kind). A reply opening "I know it's …" or "I know the time is
/// …" drops "I know".
pub(super) fn yours(text: String) -> String {
    if let Some(rest) = text.strip_prefix("I have ") {
        let mut words = rest.split_whitespace();
        let counted = words.next().is_some_and(|n| n.parse::<u32>().is_ok());
        let kind = words
            .take(2)
            .any(|w| kind_of_noun(&w.to_lowercase()).is_some());
        // 0.5.10 (run 12): the model voiced the user's card in the first
        // person ("I have … 5 pools (2 made by me: …)"); said as the
        // user's, its "made by me" is theirs too.
        if counted && kind {
            return format!("You have {rest}")
                .replace(" made by me", " made by you")
                .replace(" created by me", " created by you");
        }
    }
    for opener in ["I know it's ", "I know it is ", "I know the time is "] {
        if let Some(rest) = text.strip_prefix(opener) {
            let said = opener.strip_prefix("I know ").unwrap_or(opener);
            let mut said = said.to_owned();
            if let Some(first) = said.get(..1) {
                said.replace_range(..1, &first.to_uppercase());
            }
            return format!("{said}{rest}");
        }
    }
    text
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

/// [`miscounted`], a code total in `given` aside, and a kind's listed or
/// hidden part a count gave ("4 on Pools, 1 empty project pool").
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
            || split_counts(counts, kind).any(|(total, listed)| {
                said == usize::try_from(listed).unwrap_or(usize::MAX)
                    || said == usize::try_from(total - listed).unwrap_or(usize::MAX)
            })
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
    use super::{account_total_said, claims_zero, counted_nouns};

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

    /// 0.5.7 ship bar (priya 7): a bare account total says the record's
    /// count; a part counted, a list after it, or the right number stand.
    #[test]
    fn a_count_past_the_cut_takes_the_last_place() {
        let mut split: Vec<String> = [
            "\u{201c}personal\u{201d} has the most room.",
            "\u{201c}team-a\u{201d} is near its limit.",
            "\u{201c}work\u{201d} is out of usage.",
            "\u{201c}Work\u{201d} has no usage reading.",
            "You have 4 accounts.",
        ]
        .map(str::to_owned)
        .to_vec();
        super::keep_a_total(&mut split, 4);
        split.truncate(4);
        assert_eq!(split[3], "You have 4 accounts.");
        // A count already kept: nothing moves.
        let mut kept: Vec<String> = [
            "You have 2 sessions.",
            "a.",
            "b.",
            "c.",
            "You have 4 accounts.",
        ]
        .map(str::to_owned)
        .to_vec();
        super::keep_a_total(&mut kept, 4);
        assert_eq!(kept[3], "c.");
    }

    #[test]
    fn a_bare_account_total_says_the_record_s_count() {
        assert_eq!(
            account_total_said("You have 4 accounts.", 5).as_deref(),
            Some("You have 5 accounts.")
        );
        assert_eq!(
            account_total_said("There are 2 accounts in total.", 1).as_deref(),
            Some("There are 1 account in total.")
        );
        assert_eq!(account_total_said("You have 5 accounts.", 5), None);
        assert_eq!(account_total_said("2 accounts run low.", 5), None);
        assert_eq!(account_total_said("You have 4 Claude accounts.", 5), None);
        assert_eq!(
            account_total_said("You have 4 accounts: work, home, lab and spare.", 5),
            None
        );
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
