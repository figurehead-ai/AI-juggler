//! 0.5.11 (the coordinator's ruling on the forget card): the user's own
//! reply to an open forget card, read with the grammar's classes in every
//! language Bot answers in (`judged::grammar`, EN and DE), never a list of
//! its own. The model calling `forget` and this reading together decide;
//! a message about something else gets its answer, and anything unsure
//! shows the card again (its own button always works).

use crate::features::bot::agent::judged::grammar::{self, Grammar};

/// What the user's reply to an open forget card says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    /// A yes, with nothing else left in it.
    Agrees,
    /// With several shown: the one their words name, clearly ahead.
    Picks(usize),
    /// With several shown: all of them ("both"); one turn forgets one.
    All,
    /// A no ("no, keep it", "never mind"), with nothing else left in it.
    Declines,
    /// Forget's verb with words of their own: a new ask ("forget my
    /// name").
    Asks,
    /// A question, or words of their own: they asked something else, and
    /// that gets its answer.
    Elsewhere,
    /// Nothing that decides: a lone "thanks", "that one", or "forget it"
    /// without a clear yes ("ok, forget it" commonly means "never mind";
    /// "delete it" doesn't, and agrees).
    Again,
}

/// What one word of the reply is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Asks,
    No,
    Yes,
    Act,
    All,
    Points,
    Aside,
    Other,
}

/// The grammars read: every language Bot answers in.
const GRAMMARS: [&Grammar; 2] = [&grammar::EN, &grammar::DE];

fn in_class(word: &str, class: fn(&Grammar) -> &'static [&'static str]) -> bool {
    GRAMMARS.iter().any(|g| class(g).contains(&word))
}

/// The words of `text`: lower case, curly apostrophes made straight (what
/// macOS types), punctuation dropped.
#[must_use]
pub fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace(['\u{2019}', '\u{2018}'], "'")
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .map(|w| w.trim_matches('\'').to_owned())
        .filter(|w| !w.is_empty())
        .collect()
}

fn part(word: &str, act: &[&str], several: bool) -> Part {
    if in_class(word, |g| g.asks) {
        Part::Asks
    } else if in_class(word, |g| g.negation)
        || in_class(word, |g| g.declines)
        || word.ends_with("n't")
    {
        Part::No
    } else if in_class(word, |g| g.agrees) {
        Part::Yes
    } else if act.contains(&word) {
        Part::Act
    } else if in_class(word, |g| g.pronouns) {
        Part::Points
    } else if in_class(word, |g| g.asides)
        || in_class(word, |g| g.articles)
        || in_class(word, |g| g.thanks)
    {
        Part::Aside
    } else if several && in_class(word, |g| g.quantity) {
        // "both", "all of them" (the quantity words left once pointing,
        // polite and article words are set aside).
        Part::All
    } else if in_class(word, |g| g.function) {
        Part::Aside
    } else {
        Part::Other
    }
}

/// The user's `reply` to a card showing `shown` (each memory's own words
/// and its kind's labels); `act` is forget's own verbs in every language.
#[must_use]
pub fn read(reply: &str, shown: &[Vec<String>], act: &[&str]) -> Reply {
    let question = reply.contains('?');
    let said = words(reply);
    let several = shown.len() > 1;
    let mut seen: Vec<Part> = Vec::new();
    let mut named = vec![0_usize; shown.len()];
    let (mut left, mut clear, mut dismissed) = (0_usize, false, false);
    let mut at = 0;
    while let Some(word) = said.get(at) {
        let pair = said
            .get(at + 1)
            .map(|next| format!("{word} {next}"))
            .unwrap_or_default();
        let paired = if in_class(&pair, |g| g.agrees) {
            Some(Part::Yes)
        } else if in_class(&pair, |g| g.declines) {
            Some(Part::No)
        } else if in_class(&pair, |g| g.dismissals) {
            // "forget it": forget's act, said as "never mind" might be.
            dismissed = true;
            Some(Part::Act)
        } else {
            None
        };
        if let Some(found) = paired {
            seen.push(found);
            at += 2;
            continue;
        }
        at += 1;
        let found = part(word, act, several);
        if found == Part::Asks {
            return Reply::Elsewhere;
        }
        clear |= found == Part::Yes && in_class(word, |g| g.affirms);
        if found == Part::Other {
            let mut hit = false;
            for (count, memory) in named.iter_mut().zip(shown) {
                if memory.iter().any(|m| m == word) {
                    *count += 1;
                    hit = true;
                }
            }
            left += usize::from(!hit);
        }
        seen.push(found);
    }
    let has = |p: Part| seen.contains(&p);
    if left > 0 {
        return if has(Part::Act) {
            Reply::Asks
        } else {
            Reply::Elsewhere
        };
    }
    // A question of set-aside words only ("that one?", "ok?") never agrees.
    if question {
        return Reply::Again;
    }
    if has(Part::No) {
        return Reply::Declines;
    }
    if several && has(Part::All) {
        return Reply::All;
    }
    // "forget it" commonly means "never mind": beside it only a clear yes
    // ("yes, forget it") agrees; "ok, forget it" asks again.
    if dismissed && !clear {
        return Reply::Again;
    }
    if several && let Some(lead) = leader(&named) {
        return Reply::Picks(lead);
    }
    if has(Part::Yes) || has(Part::Act) {
        Reply::Agrees
    } else {
        Reply::Again
    }
}

/// Whether the `reply` says what it agrees to: forget's own verb ("yes,
/// forget it", "delete it") or a word of a memory shown ("the release
/// one"). 0.5.11 (the coordinator's ruling on the card carried over): once
/// the user asked something else, a bare "yes", "ok" or "sure" may answer
/// Bot's last words rather than the card, so only a backed yes forgets.
#[must_use]
pub fn backed(reply: &str, shown: &[Vec<String>], act: &[&str]) -> bool {
    let said = words(reply);
    let several = shown.len() > 1;
    said.iter().enumerate().any(|(at, word)| {
        let pair = said
            .get(at + 1)
            .map(|next| format!("{word} {next}"))
            .unwrap_or_default();
        in_class(&pair, |g| g.dismissals)
            || match part(word, act, several) {
                Part::Act => true,
                Part::Other => shown.iter().any(|memory| memory.iter().any(|m| m == word)),
                _ => false,
            }
    })
}

/// The one memory named most, strictly ahead of the rest; none on a tie
/// or when none is named.
fn leader(named: &[usize]) -> Option<usize> {
    let best = *named.iter().max()?;
    if best == 0 || named.iter().filter(|n| **n == best).count() > 1 {
        return None;
    }
    named.iter().position(|n| *n == best)
}
