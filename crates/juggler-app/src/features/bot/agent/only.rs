//! 0.5.10 (run 10 of the real-model gate, 12 and 130): "the only …" and
//! "the one …" held to OUR complete listing of that kind, as "all" and
//! "none" are. "The only app listed is “claude-code CLI · personal”" over
//! a listing of 4 Apps; "It's the only pool with no tasks" over a listing
//! where four pools hold 0 tasks.
//!
//! Judged only where our line settles it: a complete listing, the kind
//! the clause names right after the word, and either nothing qualifying
//! it ("the only app listed"), a state our listing marks ("the only
//! blocked task"), or a count of something our line says of every name
//! ("with no tasks", "with 3 tasks", "with tasks"). Any other qualifier
//! ("the only app called “web”", "the only one in “Work”") isn't judged.

use super::Listing;
use super::singular;

/// After "the only <noun>": words that leave it unqualified, a claim
/// about the whole listing ("the only app listed", "the only pool you
/// have").
const WHOLE: [&str; 10] = [
    "listed", "is", "was", "here", "there", "shown", "you", "we", "that's", "it's",
];

/// "the one <noun>" is read more strictly ("the one app I opened" says
/// what Bot did): only these leave it unqualified.
const WHOLE_STRICT: [&str; 4] = ["listed", "is", "here", "there"];

/// Our listing's line when `said` (a clause's own words, quotes out) says
/// one record is the only one of `list`'s kind, or the only one with
/// something, and our listing holds another count of them.
pub(super) fn against(said: &[String], list: &Listing) -> Option<String> {
    if !list.complete {
        return None;
    }
    let n = list.noun.len();
    for (at, word) in said.iter().enumerate() {
        let before = at.checked_sub(1).map(|b| said[b].as_str());
        let next = said.get(at + 1).map(String::as_str);
        let (strict, start) = match word.as_str() {
            // "the only app", "your only pool", "only one app".
            "only" | "sole" if matches!(before, Some("the" | "your" | "my" | "its" | "their")) => {
                (false, at + 1)
            }
            "only" if next == Some("one") => (false, at + 2),
            "one" | "single" if before == Some("the") => (true, at + 1),
            _ => continue,
        };
        let Some(noun_at) = list.noun_at(said, start) else {
            continue;
        };
        let marks = list.marks();
        let between = &said[start..noun_at];
        let state = between.iter().find(|w| marks.contains(w));
        // A word between we can't read ("the only Claude app"): not judged.
        if between.len() > usize::from(state.is_some()) {
            continue;
        }
        let rest = &said[noun_at + n..];
        let held = match state {
            Some(state) => Some(list.marked(state).len()),
            None => qualified(rest, list, strict),
        };
        if held.is_some_and(|held| held != 1) {
            return Some(list.line.clone());
        }
    }
    None
}

/// How many of `list`'s names fit what `rest` (the words after the
/// noun) says of them; `None` when our line doesn't settle it.
fn qualified(rest: &[String], list: &Listing, strict: bool) -> Option<usize> {
    let first = rest.first().map(String::as_str);
    let whole: &[&str] = if strict { &WHOLE_STRICT } else { &WHOLE };
    if first.is_none_or(|w| whole.contains(&w)) {
        // 0.5.10 (run 11: "The only move listed is “work → personal”"
        // over two moves both called so): one name listed is one, said.
        let mut distinct: Vec<&String> = list.names.iter().map(|(name, _)| name).collect();
        distinct.sort();
        distinct.dedup();
        return Some(distinct.len());
    }
    // "with no tasks", "that has 3 tasks", "without tasks", "with tasks".
    let mut words = rest
        .iter()
        .map(String::as_str)
        .skip_while(|w| matches!(*w, "that" | "which"));
    let lead = words.next()?;
    let mut how: Option<Option<usize>> = match lead {
        "without" => Some(Some(0)),
        "with" | "has" | "have" | "having" | "holds" | "holding" => None,
        _ => return None,
    };
    let mut item = None;
    for word in words {
        match word {
            "a" | "an" | "any" => {}
            "no" | "zero" if how.is_none() => how = Some(Some(0)),
            w if how.is_none() && w.parse::<usize>().is_ok() => how = Some(w.parse().ok()),
            w => {
                item = Some(singular(w));
                break;
            }
        }
    }
    let item = item?;
    // None given: at least one ("the only pool with tasks").
    let how = how.unwrap_or(None);
    let mut fit = 0;
    for after in &list.afters {
        let held = held_count(after, &item)?;
        if how.map_or(held > 0, |want| held == want) {
            fit += 1;
        }
    }
    Some(fit)
}

/// How many of `item` our line says a name holds ("[r1], 0 tasks" → 0,
/// "no messages" → 0); `None` when it doesn't say.
fn held_count(after: &str, item: &str) -> Option<usize> {
    let words = crate::features::bot::check::words(after);
    words.windows(2).find_map(|pair| {
        (singular(&pair[1]) == item)
            .then(|| match pair[0].as_str() {
                "no" => Some(0),
                n => n.parse().ok(),
            })
            .flatten()
    })
}
