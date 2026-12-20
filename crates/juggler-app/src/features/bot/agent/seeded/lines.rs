//! The smart context's listing lines (split from `seeded`, 0.5.10): a
//! kind's complete listing, its head with the counts by state, the names
//! none of a kind has, and the records changed last.

use super::LISTED_MAX;
use crate::features::bot::abilities::ITEM;

/// A record's name as a listing says it: neutral, in quotation marks.
pub(super) fn quoted(name: &str) -> String {
    format!(
        "\u{201c}{}\u{201d}",
        crate::features::bot::written::neutral(name)
    )
}

/// A counted kind's listing (Apps, watches, processes, …), from its own
/// page's source: the names it keeps, processes' clean-up split, and the
/// newest, with the names; `None` when it couldn't be read.
pub(super) fn listed_listing(
    cx: &super::super::RunCx<'_>,
    kind: crate::features::ai::kinds::Kind,
    noun: &str,
) -> Option<(String, Option<Vec<String>>)> {
    use std::fmt::Write as _;
    let listed = cx
        .reads
        .listed(crate::features::bot::count::Of::of_kind(kind))
        .ok()?;
    let said: Vec<String> = listed
        .names
        .iter()
        .take(LISTED_MAX)
        .map(|n| quoted(n))
        .collect();
    let mut beside = String::new();
    if listed.stuck > 0 {
        let _ = write!(
            beside,
            "{ITEM}{} to clean up: {} left behind, {} didn't stop",
            listed.stuck, listed.left_behind, listed.didnt_stop
        );
    }
    match &listed.newest {
        Some((name, _)) => {
            let _ = write!(beside, "{ITEM}the newest is {}", quoted(name));
        }
        // 0.5.10 (run 8, cases 10 and 12: "Which app changed most
        // recently?" named a pool and an Account): an App keeps no time
        // of its own, said as the record kinds' listings say it.
        None if kind == crate::features::ai::kinds::Kind::App => {
            let _ = write!(
                beside,
                "{ITEM}AI Juggler keeps no time of change for {noun}"
            );
        }
        None => {}
    }
    let total = usize::try_from(listed.total).unwrap_or(usize::MAX);
    let mut line = listing(noun, total, &said, 0, &beside);
    // 0.5.10 (run 9, case 84: "all read" while 2 were unread; the
    // alerts line saying so was cut for room): the states the names
    // carry, counted, lead the listing, so they stay with its rows.
    if listed.names.len() == total
        && let Some(counts) = state_counts(&listed.names)
    {
        line = with_note(&line, &counts);
    }
    // A kind that keeps only its number can't say what none is called.
    let names = (total == 0 || !listed.names.is_empty()).then_some(listed.names);
    Some((line, names))
}

/// How many of `names` carry each state mark (" · unread", " · open"),
/// the most first: "2 unread"; none when no name carries one. Only for a
/// complete list: a count of part of one would be wrong.
pub(super) fn state_counts(names: &[String]) -> Option<String> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for mark in names
        .iter()
        .filter_map(|n| n.rsplit_once(" \u{b7} ").map(|(_, m)| m))
    {
        match counts.iter_mut().find(|(m, _)| m == mark) {
            Some((_, n)) => *n += 1,
            None => counts.push((mark.to_owned(), 1)),
        }
    }
    counts.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    (!counts.is_empty()).then(|| {
        counts
            .iter()
            .map(|(mark, n)| format!("{n} {mark}"))
            .collect::<Vec<_>>()
            .join(", ")
    })
}

/// 0.5.10 (run 8, cases 7, 14 and 55: "Find the account called web."
/// named an Account): the names the question names that none of `names`
/// (a kind's records) is called, each with the kinds that hold it: "none
/// is called “web”, a project's and a pool's name". Crossed from the
/// records the question named, never its words alone.
pub(super) fn not_called(resolved: &[(&'static str, String)], names: &[String]) -> Option<String> {
    let norm = |s: &str| s.trim().to_lowercase();
    let mut said: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for (_, name) in resolved {
        let key = norm(name);
        if seen.contains(&key) {
            continue;
        }
        seen.push(key.clone());
        let held = names
            .iter()
            .any(|n| n.split(" \u{b7} ").any(|part| norm(part) == key));
        if held {
            continue;
        }
        let mut kinds: Vec<String> = Vec::new();
        for (kind, other) in resolved {
            let owner = format!(
                "{} {kind}'s",
                if kind.starts_with(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U']) {
                    "an"
                } else {
                    "a"
                }
            );
            if norm(other) == key && !kinds.contains(&owner) {
                kinds.push(owner);
            }
        }
        said.push(format!(
            "none is called {}, {} name",
            quoted(name),
            juggler_core::words::and_list(&kinds)
        ));
    }
    // Each a line of its own (Bot v3, never "; "-joined).
    (!said.is_empty()).then(|| said.join(ITEM))
}

/// `line` (a [`listing`]) with `note` as a fact before its names, after
/// any noted before it, so it leads: "Every one of your accounts (read
/// by code, complete: 4):" then "none is called “web”, …".
pub(super) fn with_note(line: &str, note: &str) -> String {
    use crate::features::bot::agent::read_back::listing::is_name_item;
    let item = ITEM.trim_start_matches('\n');
    let mut lines: Vec<&str> = line.split('\n').collect();
    let at = lines
        .iter()
        .skip(1)
        .position(|l| {
            l.strip_prefix(item)
                .is_none_or(|said| is_name_item(said.strip_suffix('.').unwrap_or(said)))
        })
        .map_or(lines.len(), |i| i + 1);
    let noted = format!("{item}{}", ended(note));
    lines.insert(at, &noted);
    lines.join("\n")
}

/// An item with its end: a full stop unless it has one (the gate on
/// slices 2-4: items with no end were run together in answers, "“api ·
/// all sessions”, 0 tasks “billing-svc · all sessions”, 0 tasks").
/// [`flat`](crate::features::bot::agent::read_back::listing::flat) reads
/// it back without.
fn ended(item: &str) -> String {
    if item.ends_with(['.', '!', '?']) {
        item.to_owned()
    } else {
        format!("{item}.")
    }
}

/// `block` with every item line ended ([`ended`]).
fn items_ended(block: &str) -> String {
    let item = ITEM.trim_start_matches('\n');
    block
        .split('\n')
        .map(|line| match line.strip_prefix(item) {
            Some(said) => format!("{item}{}", ended(said)),
            None => line.to_owned(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A listing section's block: its head with `total` `noun`, then a line
/// for each name `said`, one for those not said (past the cap, or
/// hidden), then `beside`'s lines (each starts with [`ITEM`]). Bot v3:
/// one item a line, never joined by "; ".
pub(super) fn listing(
    noun: &str,
    total: usize,
    said: &[String],
    hidden: usize,
    beside: &str,
) -> String {
    let head = format!("Every one of your {noun} (read by code, complete: {total}):");
    if said.is_empty() && total > 0 {
        // A kind that keeps only its number.
        return items_ended(&format!("{head}{ITEM}their names aren't kept{beside}"));
    }
    let unsaid = total.saturating_sub(said.len());
    let rest = if unsaid == 0 {
        format!("no other {noun}")
    } else if hidden > 0 && hidden == unsaid {
        format!("and {unsaid} whose names are hidden")
    } else {
        format!("and {unsaid} more")
    };
    let mut out = head;
    if said.is_empty() {
        out.push_str(ITEM);
        out.push_str("none");
    }
    for name in said {
        out.push_str(ITEM);
        out.push_str(name);
    }
    out.push_str(ITEM);
    out.push_str(&rest);
    out.push_str(beside);
    items_ended(&out)
}

/// The records changed last, every one of them on a tie, in their order
/// (run 8, case 40: a stable sort said "Team" where `max_by_key` said
/// "Release", both changed at 2:01 AM).
pub(super) fn newest_rows(
    rows: &[crate::features::bot::dto::BotRowInfo],
) -> Vec<(i64, &crate::features::bot::dto::BotRowInfo)> {
    let timed: Vec<_> = rows
        .iter()
        .filter(|r| !r.name_hidden)
        .filter_map(|r| r.at_ms.map(|at| (at, r)))
        .collect();
    let Some(top) = timed.iter().map(|(at, _)| *at).max() else {
        return Vec::new();
    };
    timed.into_iter().filter(|(at, _)| *at == top).collect()
}
