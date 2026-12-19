//! 0.5.10 (run 9 of the real-model gate): what a draft says of a kind's
//! records, held to OUR complete listing of that kind ("Every one of your
//! … (read by code, complete: N): …"). D-188: the facts our line holds,
//! never the draft's exact words.
//!
//! - **Newest** (3, 17): "the account that changed most recently is
//!   “team-a”" where the listing says AI Juggler keeps no time of change
//!   for Accounts; "the project … is “web”" where it says the newest is
//!   “api”.
//! - **A state over all or none** (84): "9 notifications, all read" over
//!   names marked " · unread".
//! - **A count in a state** (160): "3 pull requests still open" over one
//!   name marked " · open".
//! - **A state said not kept** (93): "doesn't record whether any are
//!   open" over names marked " · open".
//!
//! Keyed on our lines: a state is judged only when our listing marks a
//! name with it (or with its "un-" opposite), a newest only where our
//! listing says it, and a count only over a complete listing. A clause
//! with a negation stands (save the not-kept claim, which is one), and a
//! sentence about no listed kind is never judged.

use super::figures::singular;

#[path = "only.rs"]
mod only;
use crate::features::bot::agent::given::lowered_words;
use crate::features::bot::check::{number_word, quote_segments, split_quotes, words};

/// What a draft said against a listing: its words, and our line's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Listed {
    /// The draft's clause.
    pub said: String,
    /// Our line's words for it.
    pub line: String,
}

/// A clause with one of these says what isn't so.
const NEGATION: [&str; 11] = [
    "not", "no", "never", "none", "nothing", "neither", "nor", "without", "cannot", "can't",
    "unknown",
];

/// Words saying which changed last.
const RECENT: [&str; 9] = [
    " most recent",
    " most recently",
    " newest",
    " latest",
    " last changed",
    " changed last",
    " last updated",
    " updated last",
    " last to change",
];

/// Words saying a state isn't kept (93), each followed by the state.
const NOT_KEPT: [&str; 10] = [
    " doesn't record",
    " does not record",
    " don't record",
    " isn't recorded",
    " aren't recorded",
    " not recorded",
    " doesn't keep",
    " doesn't track",
    " isn't tracked",
    " no record of",
];

/// One complete listing of ours.
struct Listing {
    /// The line as given.
    line: String,
    /// Its noun, each word singular ("pull request").
    noun: Vec<String>,
    /// Each name and its mark (" · open", or the state after its handle).
    names: Vec<(String, Option<String>)>,
    /// What our line says after each name, up to the next ("[r1], 0
    /// tasks"), in the order of `names`.
    afters: Vec<String>,
    /// Every record is named ("; no other …").
    complete: bool,
    /// The newest, or each changed last on a tie, when it says so.
    newest: Option<Vec<String>>,
    /// It says AI Juggler keeps no time of change for the kind: its words.
    untimed: Option<String>,
}

impl Listing {
    fn speaks_of(&self, said: &[String]) -> bool {
        let n = self.noun.len();
        n > 0
            && said
                .windows(n)
                .any(|w| w.iter().zip(&self.noun).all(|(a, b)| singular(a) == *b))
    }

    /// The names `text` says (each by its first part, whole words).
    fn named(&self, text: &str) -> Vec<&str> {
        let said = lowered_words(text);
        self.names
            .iter()
            .map(|(name, _)| name.as_str())
            .filter(|name| {
                let head = lowered_words(name.split(" \u{b7} ").next().unwrap_or(name));
                head.trim().chars().count() >= 2 && said.contains(&head)
            })
            .collect()
    }

    /// Each mark's first word ("closed" of "closed without a merge").
    fn marks(&self) -> Vec<String> {
        self.names
            .iter()
            .filter_map(|(_, mark)| mark.as_deref().and_then(|m| words(m).into_iter().next()))
            .collect()
    }

    /// The names marked `state`, as our line quotes them.
    fn marked(&self, state: &str) -> Vec<String> {
        self.names
            .iter()
            .filter(|(_, mark)| {
                mark.as_deref()
                    .is_some_and(|m| words(m).first().is_some_and(|w| w == state))
            })
            .map(|(name, _)| format!("\u{201c}{name}\u{201d}"))
            .collect()
    }

    /// 0.5.10 (run 12: "with the newest message from “api”" went back
    /// against the pools' newest change, where our line says "“Team”:
    /// newest message from “api”"): whether one of our line's own clauses
    /// says what `clause` does: its recent word with the same word after
    /// it, and every name it quotes.
    fn holds(&self, clause: &str) -> bool {
        let (names, own) = split_quotes(clause);
        let own = words(&own);
        let Some(at) = own
            .iter()
            .position(|w| matches!(w.as_str(), "newest" | "latest" | "recent" | "last"))
        else {
            return false;
        };
        let Some(next) = own.get(at + 1) else {
            return false;
        };
        let name = |n: &String| crate::features::bot::check::name_quoted(n).to_lowercase();
        self.line.split("; ").any(|ours| {
            let (held, rest) = split_quotes(ours);
            let rest = words(&rest);
            let held: Vec<String> = held.iter().map(name).collect();
            rest.windows(2)
                .any(|pair| pair[0] == own[at] && pair[1] == *next)
                && !names.is_empty()
                && names.iter().all(|n| held.contains(&name(n)))
        })
    }

    /// Where the listing's noun starts in `said`, at `from` or one word
    /// after (a state between: "3 open pull requests").
    fn noun_at(&self, said: &[String], from: usize) -> Option<usize> {
        let n = self.noun.len();
        (from..=from + 1).find(|&j| {
            said.get(j..j + n)
                .is_some_and(|w| w.iter().zip(&self.noun).all(|(a, b)| singular(a) == *b))
        })
    }
}

/// Whether a listing's item is one of its names (or says it has none).
pub(crate) fn is_name_item(item: &str) -> bool {
    item.starts_with('\u{201c}') || item == "none" || item.starts_with("their names aren't kept")
}

/// Whether a listing's item says what it left out, right after its names.
fn is_rest(item: &str) -> bool {
    item.starts_with("no other ")
        || (item.starts_with("and ")
            && (item.ends_with(" more") || item.ends_with(" whose names are hidden")))
}

/// Bot v3 (one item a line): `given` with each listing block, its head
/// ("Every one of your tasks (read by code, complete: 3):") and the items
/// indented under it, read back as the one line the checks parse: the
/// facts before its names inside the head's brackets, the names joined
/// by ", ", the facts after them by "; ". Every other line as it is.
#[must_use]
pub(crate) fn flat(given: &str) -> String {
    const ITEM: &str = "  - ";
    let mut out: Vec<String> = Vec::new();
    let mut lines = given.lines().peekable();
    while let Some(line) = lines.next() {
        let Some(head) = line
            .strip_suffix("):")
            .filter(|h| h.contains("Every one of your ") && h.contains(" (read by code"))
        else {
            out.push(line.to_owned());
            continue;
        };
        let mut items: Vec<&str> = Vec::new();
        // Each item ends with a full stop in the block; the line the
        // checks parse holds none.
        while let Some(item) = lines.peek().and_then(|l| l.strip_prefix(ITEM)) {
            items.push(item.strip_suffix('.').unwrap_or(item));
            lines.next();
        }
        let first = items
            .iter()
            .position(|i| is_name_item(i))
            .unwrap_or(items.len());
        let (notes, rest) = items.split_at(first);
        // The names end where the listing says what it left out ("no
        // other tasks", "and 3 more"), which always follows them; in a
        // listing cut for room, with the last quoted name.
        let names_end = rest.iter().position(|i| is_rest(i)).unwrap_or_else(|| {
            rest.iter()
                .take_while(|i| i.starts_with('\u{201c}'))
                .count()
                .max(rest.len().min(1))
        });
        let (names, clauses) = rest.split_at(names_end);
        let mut flat = head.to_owned();
        for note in notes {
            flat.push_str("; ");
            flat.push_str(note);
        }
        flat.push_str("): ");
        flat.push_str(&names.join(", "));
        for clause in clauses {
            flat.push_str("; ");
            flat.push_str(clause);
        }
        out.push(flat);
    }
    out.join("\n")
}

/// Our complete listings in `given`.
fn listings(given: &str) -> Vec<Listing> {
    flat(given)
        .lines()
        .filter_map(|line| {
            let line = line.trim().trim_start_matches("- ");
            let rest = line.strip_prefix("Every one of your ")?;
            let (noun, _) = rest.split_once(" (read by code")?;
            let (_, body) = rest.split_once("): ")?;
            let mut clauses = body.split("; ");
            let first = clauses.next()?;
            // A pool a task is in ("in pool “Release”") is no name here.
            let mut before = String::new();
            let mut names = Vec::new();
            let mut afters = Vec::new();
            for (name, after) in quote_segments(first) {
                if let Some(name) = name.filter(|_| !before.trim_end().ends_with(" pool")) {
                    let mark = name
                        .rsplit_once(" \u{b7} ")
                        .map(|(_, m)| m.to_owned())
                        .or_else(|| state_after(&after));
                    names.push((name, mark));
                    afters.push(after.clone());
                }
                before = after;
            }
            let mut listing = Listing {
                line: line.to_owned(),
                noun: words(noun).iter().map(|w| singular(w)).collect(),
                names,
                afters,
                complete: false,
                newest: None,
                untimed: None,
            };
            for clause in clauses {
                if clause.starts_with("no other ") {
                    listing.complete = true;
                } else if let Some(name) = clause.strip_prefix("the newest is ") {
                    listing.newest =
                        Some(vec![name.trim_matches(['\u{201c}', '\u{201d}']).to_owned()]);
                } else if clause.starts_with("AI Juggler keeps no time of change") {
                    listing.untimed = Some(clause.to_owned());
                } else if clause.contains(" changed at ") {
                    listing.newest = Some(crate::features::bot::check::quoted(clause));
                }
            }
            Some(listing)
        })
        .collect()
}

/// The state a rows listing says after a name's handle ("[r2], blocked,
/// in pool …" → "blocked"): its first part, never a place or a count.
pub(crate) fn state_after(after: &str) -> Option<String> {
    let after = after.trim_start();
    let after = after
        .strip_prefix('[')
        .and_then(|a| a.split_once(']'))
        .map_or(after, |(_, rest)| rest);
    let part = after.trim_start_matches(',').split(',').next()?.trim();
    let first = part.chars().next()?;
    (!part.starts_with("in ") && !first.is_ascii_digit()).then(|| part.to_owned())
}

/// `text`'s clauses (quotes kept: a name holds no clause mark it ends).
fn clauses(text: &str) -> Vec<&str> {
    text.split([',', ';', ':', '\u{2014}'])
        .flat_map(|c| c.split(" but "))
        .filter(|c| !c.trim().is_empty())
        .collect()
}

/// The listings `said` speaks of; none named, every one.
fn about<'l>(all: &'l [Listing], said: &[String]) -> Vec<&'l Listing> {
    let spoken: Vec<&Listing> = all.iter().filter(|l| l.speaks_of(said)).collect();
    if spoken.is_empty() {
        all.iter().collect()
    } else {
        spoken
    }
}

/// The first thing `text` says against our listings in `given`.
pub(super) fn against(text: &str, given: &str) -> Option<Listed> {
    let all = listings(given);
    if all.is_empty() {
        return None;
    }
    // Our words only: a name ("No project · all sessions") says nothing.
    let said = words(&split_quotes(text).1);
    let spoken: Vec<&Listing> = all.iter().filter(|l| l.speaks_of(&said)).collect();
    let lists = about(&all, &said);
    if let Some(wrong) = marked_otherwise(text, &said, &spoken) {
        return Some(wrong);
    }
    clauses(text).into_iter().find_map(|clause| {
        let own = words(&split_quotes(clause).1);
        let lowered = format!(" {}", own.join(" "));
        let negated = own
            .iter()
            .any(|w| w.ends_with("n't") || NEGATION.contains(&w.as_str()));
        let hit = |line: String| {
            Some(Listed {
                said: clause.trim().to_owned(),
                line,
            })
        };
        // 0.5.10 (run 11, 12 and 53: "Your last app change was for
        // “claude-code CLI · personal,” with no exact time recorded.",
        // "Your last reminder change was for task “Tag the release,” …"
        // over no reminders): "last … change" says which changed last
        // too, and a "no time" said with it denies only the time.
        let last_change = own.iter().any(|w| w == "last")
            && own
                .iter()
                .any(|w| matches!(w.as_str(), "change" | "changed" | "update" | "updated"));
        let denies_more = own.iter().enumerate().any(|(at, w)| {
            (w.ends_with("n't") || NEGATION.contains(&w.as_str()))
                && !own
                    .iter()
                    .skip(at + 1)
                    .take(2)
                    .any(|n| n == "time" || n == "timestamp")
        });
        if !denies_more && (last_change || RECENT.iter().any(|r| lowered.contains(r))) {
            for list in spoken.iter().filter(|list| !list.holds(clause)) {
                let named = list.named(clause);
                if list.complete
                    && list.names.is_empty()
                    && clause.contains(['\u{201c}', '"', '\u{201e}'])
                {
                    return hit(list.line.clone());
                }
                if named.is_empty() {
                    continue;
                }
                if let Some(untimed) = &list.untimed {
                    return hit(untimed.clone());
                }
                if let Some(newest) = &list.newest
                    && !named.iter().any(|n| newest.iter().any(|m| m == n))
                {
                    let quoted: Vec<String> = newest
                        .iter()
                        .map(|n| format!("\u{201c}{n}\u{201d}"))
                        .collect();
                    return hit(format!("the newest is {}", quoted.join(" and ")));
                }
            }
        }
        if let Some(at) = NOT_KEPT.iter().find_map(|p| lowered.find(p)) {
            let after: Vec<String> = words(&lowered[at..]).into_iter().skip(2).take(6).collect();
            for list in &lists {
                if let Some(state) = list.marks().into_iter().find(|m| after.contains(m)) {
                    return hit(list.marked(&state).join(", "));
                }
            }
        }
        // 0.5.10 (run 10, 12 and 130): "the only …", held as "all" is.
        if let Some(line) = spoken.iter().find_map(|list| only::against(&own, list)) {
            return hit(line);
        }
        if negated && !quantifies_none(&own) {
            return None;
        }
        spoken
            .iter()
            .find_map(|list| quantified(&own, list).or_else(|| counted(&own, list)))
            .and_then(hit)
    })
}

/// 0.5.10 (run 11, 168: "You have 2 unread notifications: “Pull request
/// 8 in acme/web-app is closed”, “team-a is almost out of room ·
/// unread”." where our listing marks only others unread): a sentence
/// saying a state of the names it quotes, one of them listed by us
/// without that state while others carry it. Our marked names.
fn marked_otherwise(text: &str, said: &[String], spoken: &[&Listing]) -> Option<Listed> {
    if said
        .iter()
        .any(|w| w.ends_with("n't") || NEGATION.contains(&w.as_str()))
    {
        return None;
    }
    let first = |m: &Option<String>| m.as_deref().and_then(|m| words(m).into_iter().next());
    // 0.5.10 (run 12: "Your tasks: “Tag the release” [r1], ready, …,
    // “Sign the build” [r2], blocked, …" went back as saying "ready" of
    // every task): a name the draft gives its own state right after, the
    // one our listing marks it with, is said as listed.
    let quoted: Vec<(String, Option<String>)> = quote_segments(text)
        .into_iter()
        .filter_map(|(name, after)| name.map(|n| (n, state_after(&after))))
        .collect();
    spoken.iter().find_map(|list| {
        list.marks().into_iter().find_map(|mark| {
            let marked = list.marked(&mark);
            let otherwise = quoted.iter().any(|(q, own)| {
                list.names.iter().any(|(n, m)| {
                    n == q
                        && first(m).as_deref() != Some(mark.as_str())
                        && !(own.is_some() && first(own) == first(m))
                })
            });
            (said.contains(&mark) && otherwise && !marked.is_empty()).then(|| Listed {
                said: text.trim().to_owned(),
                line: marked.join(", "),
            })
        })
    })
}

/// Whether `clause` says none of them is in a state ("none are unread",
/// "no pull request is open"): its negation is the claim.
fn quantifies_none(said: &[String]) -> bool {
    said.iter()
        .any(|w| matches!(w.as_str(), "none" | "no" | "nothing"))
        && !said.iter().any(|w| w == "not" || w.ends_with("n't"))
}

/// "all read" or "none unread" said against the marks of `list`: our
/// clause for it when they don't hold it.
fn quantified(said: &[String], list: &Listing) -> Option<String> {
    let marks = list.marks();
    for (at, word) in said.iter().enumerate() {
        let all = matches!(word.as_str(), "all" | "every");
        let none = matches!(word.as_str(), "none" | "no" | "nothing");
        if !(all || none) || at.checked_sub(1).is_some_and(|b| said[b] == "not") {
            continue;
        }
        // "no other pull request is open" speaks of the rest only.
        if matches!(
            said.get(at + 1).map(String::as_str),
            Some("other" | "more" | "longer")
        ) {
            continue;
        }
        for state in said.iter().skip(at + 1).take(5) {
            let opposite = format!("un{state}");
            if all && marks.contains(&opposite) {
                return Some(list.marked(&opposite).join(", "));
            }
            let every_marked = list.complete && list.names.iter().all(|(_, m)| m.is_some());
            if all && every_marked && marks.contains(state) && marks.iter().any(|m| m != state) {
                let other = marks.iter().find(|m| *m != state)?;
                return Some(list.marked(other).join(", "));
            }
            if none && marks.contains(state) {
                return Some(list.marked(state).join(", "));
            }
        }
    }
    None
}

/// "3 pull requests still open" held to how many names of a complete
/// `list` its marks say are open: our names for them when it isn't so.
fn counted(said: &[String], list: &Listing) -> Option<String> {
    if !list.complete {
        return None;
    }
    let marks = list.marks();
    let n = list.noun.len();
    for (at, word) in said.iter().enumerate() {
        let Some(number) = word
            .parse::<usize>()
            .ok()
            .or_else(|| number_word(word).and_then(|v| usize::try_from(v).ok()))
        else {
            continue;
        };
        let before = |k: usize| at.checked_sub(k).map(|b| said[b].as_str());
        if before(1) == Some("of") || before(2) == Some("of") {
            continue;
        }
        // The noun right after the number, or after one word (its state).
        let Some(noun_at) = list.noun_at(said, at + 1) else {
            continue;
        };
        let Some(state) = said[at + 1..noun_at]
            .iter()
            .chain(said.iter().skip(noun_at + n).take(3))
            .find(|w| marks.contains(w))
        else {
            continue;
        };
        let held = list.marked(state);
        if held.len() != number {
            return Some(if held.is_empty() {
                format!("none is {state}: {}", list.line)
            } else {
                held.join(", ")
            });
        }
    }
    None
}
