//! 0.5.5 J22 (the capability matrix's last misses, 2026-12-03): two
//! questions code answers itself, the model saying code's sentence:
//!
//! - **"When did my last task change?"**: the kind's newest change from
//!   its rows, said as a time ("“Sign the build” changed last, at 7:44
//!   PM."); a pool's last change is its newest task's, else when it was
//!   made.
//! - **"Find the task called web."**: the kind's names searched for the
//!   name; the matches named, or plainly "No task is called “web”."
//!
//! Like a count, the reply is shown only when it says code's sentence: its
//! names, its time, nothing else (`check`).

use super::dto::{BotLang, BotRowInfo, BotRowKind};
use super::world::World;
use crate::features::ai::kinds::{self, Kind};

/// Code's answer: the rows it rests on and the sentence.
#[derive(Clone, Debug, PartialEq)]
pub struct Direct {
    /// The rows the sentence names (cited by their places).
    pub rows: Vec<BotRowInfo>,
    /// Code's sentence.
    pub sentence: String,
}

fn rows_of(world: &World, kind: Kind) -> Option<&[BotRowInfo]> {
    Some(match kind {
        Kind::Session => &world.sessions,
        Kind::Task => &world.tasks,
        Kind::Pool => &world.pools,
        Kind::Account => &world.accounts,
        _ => return None,
    })
}

/// The kind's English noun, one or many.
fn noun(kind: Kind, many: bool) -> &'static str {
    kinds::spec(kind).noun(if many { 2 } else { 1 }, BotLang::En)
}

/// The one kind a question asks about, when it has rows.
fn kind_of(question: &str) -> Option<Kind> {
    match kinds::asked(&super::check::words(question)).as_slice() {
        [kind]
            if matches!(
                kind,
                Kind::Session | Kind::Task | Kind::Pool | Kind::Account
            ) =>
        {
            Some(*kind)
        }
        _ => None,
    }
}

/// "7:44 PM today", "7:44 PM yesterday", "7:44 PM on 1 Dec", in this
/// computer's own time zone (the gate's run said UTC from the clock's
/// offset, which a test clock doesn't hold).
#[must_use]
pub fn time_words(at_ms: i64, now_ms: i64) -> String {
    let zone = crate::features::schedule::zone::local();
    let zoned = |ms: i64| {
        jiff::Timestamp::from_millisecond(ms)
            .ok()
            .map(|t| t.to_zoned(zone.clone()))
    };
    let (Some(at), Some(now)) = (zoned(at_ms), zoned(now_ms)) else {
        return String::new();
    };
    let h = i64::from(at.hour());
    let (h12, half) = match h {
        0 => (12, "AM"),
        1..=11 => (h, "AM"),
        12 => (12, "PM"),
        _ => (h - 12, "PM"),
    };
    let clock = format!("{h12}:{:02} {half}", at.minute());
    let days = at
        .date()
        .until(now.date())
        .map_or(i32::MAX, |span| span.get_days());
    match days {
        0 => format!("{clock} today"),
        1 => format!("{clock} yesterday"),
        _ => format!("{clock} on {} {}", at.day(), month(at.month())),
    }
}

fn month(m: i8) -> &'static str {
    [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .get(usize::try_from(m - 1).unwrap_or(0))
    .copied()
    .unwrap_or("")
}

/// A pool's last change: its newest task's, else when it was made.
fn last_change(row: &BotRowInfo, world: &World) -> Option<i64> {
    if row.kind != BotRowKind::Pool {
        return row.at_ms;
    }
    world
        .tasks
        .iter()
        .filter(|t| t.pool_id.as_deref() == Some(row.id.as_str()))
        .filter_map(|t| t.at_ms)
        .chain(row.at_ms)
        .max()
}

/// "When did my last task change?": the kind's newest change, said as a
/// time.
#[must_use]
pub fn when_last(question: &str, world: &World, lang: BotLang) -> Option<Direct> {
    let lower = question.trim().to_lowercase();
    let asks = lower.starts_with("when") && (lower.contains("last") || lower.contains("latest"));
    if !asks || lang != BotLang::En {
        return None;
    }
    let kind = kind_of(question)?;
    let rows = rows_of(world, kind)?;
    let newest = rows
        .iter()
        .filter(|r| !r.name_hidden && !r.title.trim().is_empty())
        .filter_map(|r| last_change(r, world).map(|at| (at, r)))
        .max_by_key(|(at, _)| *at);
    Some(match newest {
        None if rows.is_empty() => Direct {
            rows: Vec::new(),
            sentence: format!("You have no {}.", noun(kind, true)),
        },
        None => Direct {
            rows: Vec::new(),
            sentence: format!(
                "None of your {} has a time AI Juggler records.",
                noun(kind, true)
            ),
        },
        Some((at, row)) => Direct {
            rows: vec![row.clone()],
            sentence: format!(
                "\u{201c}{}\u{201d} changed last, at {}.",
                row.title,
                time_words(at, world.now_ms)
            ),
        },
    })
}

/// The name a find question gives: the words after "called" or "named".
fn name_asked(question: &str) -> Option<String> {
    let lower = question.to_lowercase();
    let at = ["called ", "named "]
        .iter()
        .find_map(|w| lower.find(w).map(|i| i + w.len()))?;
    let name: String = question[at..]
        .trim()
        .trim_end_matches(['.', '?', '!'])
        .trim_matches(['"', '\u{201c}', '\u{201d}', '\''])
        .trim()
        .to_owned();
    (!name.is_empty() && name.chars().count() <= 80).then_some(name)
}

/// "Find the task called web.": the kind's records with that name, or
/// plainly none.
#[must_use]
pub fn find_named(question: &str, world: &World, lang: BotLang) -> Option<Direct> {
    if lang != BotLang::En {
        return None;
    }
    let name = name_asked(question)?;
    let kind = kind_of(question)?;
    let rows = rows_of(world, kind)?;
    let wanted = name.to_lowercase();
    let found: Vec<BotRowInfo> = rows
        .iter()
        .filter(|r| !r.name_hidden && r.title.to_lowercase().contains(&wanted))
        .take(3)
        .cloned()
        .collect();
    let sentence = match found.as_slice() {
        [] => format!("No {} is called \u{201c}{name}\u{201d}.", noun(kind, false)),
        [one] => format!(
            "\u{201c}{}\u{201d} is the {} called \u{201c}{name}\u{201d}.",
            one.title,
            noun(kind, false)
        ),
        many => format!(
            "{} are the {} called \u{201c}{name}\u{201d}.",
            many.iter()
                .map(|r| format!("\u{201c}{}\u{201d}", r.title))
                .collect::<Vec<_>>()
                .join(" and "),
            noun(kind, true)
        ),
    };
    Some(Direct {
        rows: found,
        sentence,
    })
}

/// Words a reply may join code's sentence with.
const JOINING: [&str; 12] = [
    "the", "a", "your", "you", "it", "was", "is", "at", "of", "in", "called", "named",
];

/// The reply says code's sentence: every quoted name and time in it is
/// code's, and nothing quoted or numbered beyond them.
#[must_use]
pub fn says(text: &str, direct: &Direct) -> bool {
    let quoted = |s: &str| -> Vec<String> {
        s.split(['\u{201c}', '\u{201d}', '"'])
            .skip(1)
            .step_by(2)
            .map(|q| q.trim().to_lowercase())
            .filter(|q| !q.is_empty())
            .collect()
    };
    let own = quoted(&direct.sentence);
    let said = quoted(text);
    let numbers = |s: &str| -> Vec<String> {
        s.split(|c: char| !c.is_ascii_digit())
            .filter(|n| !n.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let own_numbers = numbers(&direct.sentence);
    // Its words are code's sentence's, give or take a few joining ones
    // (the gate's run echoed the note: "AI Juggler found this by code…").
    let own_words = super::check::words(&direct.sentence);
    let only_code_words = super::check::words(text).iter().all(|w| {
        own_words.contains(w)
            || JOINING.contains(&w.as_str())
            || kinds::of_word(w).is_some()
            || w.chars().all(|c| c.is_ascii_digit())
    });
    only_code_words
        && own.iter().all(|q| said.contains(q))
        && said.iter().all(|q| own.contains(q))
        && numbers(text).iter().all(|n| own_numbers.contains(n))
        && numbers(text).len() >= own_numbers.len().min(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::bot::world::empty_row;

    fn world() -> World {
        let task = |id: &str, title: &str, at: i64, pool: &str| BotRowInfo {
            at_ms: Some(at),
            pool_id: Some(pool.to_owned()),
            ..empty_row(BotRowKind::Task, id.to_owned(), title.to_owned())
        };
        World {
            now_ms: 1_000_000_000_000,
            tasks: vec![
                task("t1", "Sign the build", 1_000_000_000_000 - 3_600_000, "p1"),
                task("t2", "Write notes", 1_000_000_000_000 - 7_200_000, "p1"),
            ],
            pools: vec![BotRowInfo {
                at_ms: Some(1),
                ..empty_row(BotRowKind::Pool, "p1".to_owned(), "Release".to_owned())
            }],
            ..World::default()
        }
    }

    /// The when-question: the newest change, as a time; a pool's is its
    /// newest task's.
    #[test]
    fn the_last_change_is_said_as_a_time() {
        let w = world();
        let task = when_last("When did my last task change?", &w, BotLang::En).unwrap();
        assert!(
            task.sentence
                .starts_with("\u{201c}Sign the build\u{201d} changed last, at "),
            "{}",
            task.sentence
        );
        assert!(
            task.sentence.contains(" today") || task.sentence.contains(" yesterday"),
            "{}",
            task.sentence
        );
        let pool = when_last("When did my last pool change?", &w, BotLang::En).unwrap();
        assert!(
            pool.sentence
                .starts_with("\u{201c}Release\u{201d} changed last")
        );
        assert!(says(&pool.sentence, &pool));
        assert!(
            !says("\u{201c}Release\u{201d} changed last.", &pool),
            "the time is code's"
        );
        let echoed = format!(
            "AI Juggler found this by code, in the records: {}",
            pool.sentence
        );
        assert!(!says(&echoed, &pool), "the note isn't the answer");
        let plain = pool.sentence.replace(
            "\u{201c}Release\u{201d}",
            "The pool \u{201c}Release\u{201d}",
        );
        assert!(says(&plain, &pool), "a kind's own word may join it");
    }

    /// Find by name: the match named, or plainly none.
    #[test]
    fn find_names_the_match_or_says_none() {
        let w = world();
        let none = find_named("Find the task called web.", &w, BotLang::En).unwrap();
        assert_eq!(none.sentence, "No task is called \u{201c}web\u{201d}.");
        assert!(says("No task is called \u{201c}web\u{201d}.", &none));
        assert!(!says(
            "\u{201c}Sign the build\u{201d} is called web.",
            &none
        ));
        let one = find_named("Find the pool called release.", &w, BotLang::En).unwrap();
        assert_eq!(
            one.sentence,
            "\u{201c}Release\u{201d} is the pool called \u{201c}release\u{201d}."
        );
    }
}
