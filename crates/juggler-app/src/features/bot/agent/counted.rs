//! The counts an answer says ("You have 3 pools.") read off its words,
//! and what they say against the counts code made: a kind's total said
//! as if every record were listed ([`unlisted_said`]), and the count of
//! the kind a failed draft counted ([`count_spoken`]). Split from
//! `answer.rs` (the size budget); keyed on the counts code made, never
//! the question's words.

use crate::features::bot::count;
use crate::features::bot::dto::BotRowKind;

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
            Some((said, kind, noun))
        })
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
        if apart {
            return None;
        }
        let of = counts
            .iter()
            .find(|c| c.total == total && c.split.as_ref().is_some_and(|s| s.listed == listed));
        let noun = noun.trim_end_matches(|c: char| !c.is_alphanumeric());
        // Class C (devon: "There are 5 pools listed… the sixth is empty"
        // where 1 is the user's and 4 automatic): pools are said by who
        // made them, as code's count says it, not as listed or not.
        if let Some(count) = of.filter(|c| c.pools.is_some()) {
            return Some(format!(
                "Your answer said {total} {noun} without who made them. Say it as AI Juggler counted it: \u{201c}{}\u{201d}",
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
