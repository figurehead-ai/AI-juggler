//! 0.5.10 (the real-model run, "Is anyone waiting on me on the Floor?"):
//! an answer never says the same thing twice. The model copied the
//! Floor's fact line into a sentence that already said it ("I see the
//! Floor window hasn't been opened since AI Juggler started, and …; The
//! Floor window hasn't been opened since AI Juggler started; what it
//! would show: …"), and code's own lines are added after the draft. So
//! once every line is in, a clause whose words an earlier clause already
//! holds, numbers included, is left out. By words, never by a language's
//! word lists: it holds in any language.

use std::collections::BTreeSet;

/// The fewest words a clause has before it can be a repeat ("2 pools"
/// said twice in different places is a count, not a repeat).
const WORDS_MIN: usize = 4;

/// Of a clause's words, the share an earlier clause must hold: nine in
/// ten.
const HELD_TENTHS: usize = 9;

/// `sentences` with each clause an earlier one already said left out; a
/// sentence left with nothing is dropped, its cites kept on the sentence
/// before it.
pub(crate) fn without_repeats(sentences: &mut Vec<(String, Vec<String>)>) {
    let mut said: Vec<BTreeSet<String>> = Vec::new();
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for (text, cites) in sentences.drain(..) {
        let mut kept = String::new();
        for clause in clauses(&text) {
            let words = words_of(clause);
            if repeats(&words, &said) {
                continue;
            }
            kept.push_str(clause);
            said.push(words);
        }
        let kept = ended(kept.trim(), &text);
        if kept.is_empty() {
            if let Some((_, before)) = out.last_mut() {
                for cite in cites {
                    if !before.contains(&cite) {
                        before.push(cite);
                    }
                }
            }
            continue;
        }
        out.push((kept, cites));
    }
    *sentences = out;
}

/// Every clause of `text` is one `earlier` already said (a report's line
/// the loop already told, in any language).
pub(crate) fn all_said(text: &str, earlier: &[&str]) -> bool {
    let said: Vec<BTreeSet<String>> = earlier
        .iter()
        .flat_map(|e| clauses(e))
        .map(words_of)
        .collect();
    let mine: Vec<BTreeSet<String>> = clauses(text).into_iter().map(words_of).collect();
    !mine.is_empty() && mine.iter().all(|w| repeats(w, &said))
}

/// `text` cut after each `;` and each sentence end, every piece keeping
/// its mark and the space after it.
fn clauses(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let ends = c == ';'
            || (matches!(c, '.' | '?' | '!')
                && chars.peek().is_some_and(|(_, next)| next.is_whitespace()));
        if ends {
            let mut end = at + c.len_utf8();
            while let Some((space_at, space)) = chars.peek().copied() {
                if !space.is_whitespace() {
                    break;
                }
                end = space_at + space.len_utf8();
                chars.next();
            }
            out.push(&text[start..end]);
            start = end;
        }
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

/// A clause's words, lower case (letters and digits of any script).
fn words_of(clause: &str) -> BTreeSet<String> {
    clause
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// An earlier clause holds nearly all of `words`, and every number in it.
fn repeats(words: &BTreeSet<String>, said: &[BTreeSet<String>]) -> bool {
    if words.len() < WORDS_MIN {
        return false;
    }
    let numbers: Vec<&String> = words
        .iter()
        .filter(|w| w.chars().any(|c| c.is_ascii_digit()))
        .collect();
    said.iter().any(|before| {
        let held = words.iter().filter(|w| before.contains(*w)).count();
        held * 10 >= words.len() * HELD_TENTHS && numbers.iter().all(|n| before.contains(*n))
    })
}

/// What's left of a sentence, ended as the sentence was when a dropped
/// clause took its end mark ("A; B." without "B." is "A.").
fn ended(kept: &str, whole: &str) -> String {
    let Some(last) = kept.chars().last() else {
        return String::new();
    };
    if matches!(last, ';' | ',' | ':') {
        let mark = whole
            .trim_end()
            .chars()
            .last()
            .filter(|c| matches!(c, '.' | '?' | '!'))
            .unwrap_or('.');
        let mut out = kept[..kept.len() - last.len_utf8()].trim_end().to_owned();
        out.push(mark);
        return out;
    }
    kept.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(text: &str) -> Vec<String> {
        let mut sentences = vec![(text.to_owned(), vec!["r1".to_owned()])];
        without_repeats(&mut sentences);
        sentences.into_iter().map(|(t, _)| t).collect()
    }

    #[test]
    fn the_floor_line_said_twice_is_said_once() {
        let said = one(
            "I see the Floor window hasn\u{2019}t been opened since AI Juggler started, and it shows your AI work as an office: each App an office, its sessions at desks, pools as shared rooms; The Floor window hasn\u{2019}t been opened since AI Juggler started; what it would show: 2 sessions running, 1 session waiting on you, 5 pools.",
        );
        let text = &said[0];
        assert_eq!(text.matches("opened since").count(), 1, "{text}");
        assert!(text.contains("2 sessions running"), "{text}");
        assert!(text.ends_with("5 pools."), "{text}");
    }

    #[test]
    fn a_fact_line_the_model_already_said_is_not_added_again() {
        let mut sentences = vec![
            (
                "5 pools. 1 more is empty, so Pools doesn't list it yet: \u{201c}No project\u{201d}.".to_owned(),
                vec!["r1".to_owned()],
            ),
            (
                "1 more is empty, so Pools doesn't list it yet: \u{201c}No project\u{201d}.".to_owned(),
                vec!["r2".to_owned()],
            ),
        ];
        without_repeats(&mut sentences);
        assert_eq!(sentences.len(), 1, "{sentences:?}");
        assert_eq!(sentences[0].1, vec!["r1".to_owned(), "r2".to_owned()]);
    }

    #[test]
    fn any_language_and_other_numbers_are_kept() {
        // German, said twice: one is left out.
        let said = one(
            "Das Floor-Fenster wurde seit dem Start nicht ge\u{f6}ffnet; das Floor-Fenster wurde seit dem Start nicht ge\u{f6}ffnet.",
        );
        assert_eq!(said[0].matches("Start").count(), 1, "{said:?}");
        // The same words with another number is another fact.
        let counts = one(
            "2 tasks are blocked in the release pool; 3 tasks are blocked in the release pool.",
        );
        assert!(
            counts[0].contains('2') && counts[0].contains('3'),
            "{counts:?}"
        );
        // Short clauses are never repeats.
        let short = one("Yes; yes.");
        assert_eq!(short[0], "Yes; yes.");
    }
}
