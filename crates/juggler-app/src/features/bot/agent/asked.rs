//! 0.5.5 J22 (`docs/research/bot-capability-context.md` §2.2, §3.2,
//! §3.3): what a run reads from the question by code before any step:
//! the kinds it asks about (the one kind registry), the goal's "Asked
//! about:" line, the specialist tools it routes in, and the capability
//! card's section.

use crate::features::ai::context::Piece;
use crate::features::ai::kinds::{self, Kind};

/// The kinds `question` asks about.
#[must_use]
pub fn kinds_of(question: &str) -> Vec<Kind> {
    kinds::asked(&crate::features::bot::check::words(question))
}

/// The goal's "Asked about: pools." line (none when the question names
/// no kind).
#[must_use]
pub fn line(question: &str) -> Option<String> {
    let asked = kinds_of(question);
    (!asked.is_empty()).then(|| {
        let keys: Vec<&str> = asked.iter().map(|k| kinds::spec(*k).key).collect();
        format!("Asked about: {}.", keys.join(", "))
    })
}

/// The counts' block heading (the gate on slices 2-4: under "say these
/// numbers as they are" 75 of 253 replies read them out, asked or not).
pub const COUNTS: &str = "<counts> (how many of each kind AI Juggler holds, counted by code: data for a question about how many)";
/// The line that closes it.
pub const COUNTS_END: &str = "</counts>";

/// The capability card's section of a step: the counts as a `<counts>`
/// block of data, then the model line. 0.5.8 (the gate: "what is 3+5",
/// its card cut to the model line, still under "say these numbers as
/// they are", drafted "You have 8 accounts."): a card with no counts (an
/// `aside` turn's, or one not about amounts) gets a heading that asks for
/// none.
#[must_use]
pub fn card_piece(card: &[String], aside: bool) -> Piece {
    // 0.5.9: a run given its facts holds no card, and no heading for one.
    if card.is_empty() {
        return Piece {
            section: "card",
            ..Piece::default()
        };
    }
    let model = |line: &String| line.starts_with("Bot runs on");
    if aside || card.iter().all(model) {
        return Piece {
            section: "card",
            heading: aside.then(|| "About Bot itself:".to_owned()),
            items: card.to_vec(),
            ..Piece::default()
        };
    }
    let mut items: Vec<String> = card.iter().filter(|l| !model(l)).cloned().collect();
    items.push(COUNTS_END.to_owned());
    items.extend(card.iter().filter(|l| model(l)).cloned());
    Piece {
        section: "card",
        heading: Some(COUNTS.to_owned()),
        items,
        ..Piece::default()
    }
}

/// 0.5.8: whether `parts` speak of kinds of record (the one kind
/// registry), every one of them other than those `question` asks about.
/// A reply naming no kind, or the asked one, stands. A check on the
/// draft, not a route: the loop and its reads are the same either way.
#[must_use]
pub fn speaks_of_other_kinds(
    parts: &[crate::features::bot::dto::BotWrittenPart],
    question: &str,
) -> bool {
    let words = crate::features::bot::check::words;
    let asked = kinds::asked(&words(question));
    if asked.is_empty() {
        return false;
    }
    // Words inside quotation marks are a record's own name or title
    // ("“Pull request 8 is closed”" is a notification), not what the
    // reply is about (the gate's German redraft quoted its notifications).
    let spoken: Vec<kinds::Kind> = parts
        .iter()
        .flat_map(|p| kinds::named(&words(&unquoted(&p.text))))
        .collect();
    // 0.5.10 (run 10: "What did agents ship this week?" answered with the
    // pull requests the sessions opened went back): a kind that is about
    // an asked one (a pull request is a session's, by the kinds' own
    // `within`) answers it too, as the asked kind's own `within` does.
    // 0.5.10 (run 11, the reports' briefing loop: "“tidewater-admin” is
    // moving with 12 of 14 tasks done (86%)" went back twice as another
    // kind): a project holds its sessions, tasks and pools (its `linked`
    // rows), so they answer a question about it. Only a project's: another
    // kind's `linked` rows are what it may cite, not what it holds ("Find
    // the mac called web." answered with a session still goes back).
    !spoken.is_empty()
        && !spoken.iter().any(|k| {
            asked.contains(k)
                || asked.iter().any(|a| {
                    kinds::spec(*a).within.contains(k)
                        || kinds::spec(*k).within.contains(a)
                        || (*a == kinds::Kind::Project
                            && kinds::spec(*k)
                                .row
                                .is_some_and(|row| kinds::spec(*a).linked.contains(&row)))
                })
        })
}

/// 0.5.10 (run 11: "Here are your pools by code: - “Team” \[r2\], 0 tasks
/// …" went back twice as another kind, its lead taken off as an opener):
/// whether the reply cites a record of a kind `question` asks for. A
/// reply listing the asked records speaks of them, whatever their counts
/// name.
#[must_use]
pub fn cites_asked(rows: &[crate::features::ai::tools::Row], question: &str) -> bool {
    let asked = kinds::asked(&crate::features::bot::check::words(question));
    rows.iter()
        .any(|r| asked.iter().any(|a| kinds::spec(*a).row == Some(r.kind)))
}

/// `text` without what its quotation marks hold (“…”, „…“, "…", «…»).
fn unquoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut closing: Option<char> = None;
    for c in text.chars() {
        match closing {
            Some(end) if c == end => closing = None,
            Some(_) => {}
            None => match c {
                '\u{201c}' => closing = Some('\u{201d}'),
                '\u{201e}' => closing = Some('\u{201c}'),
                '"' => closing = Some('"'),
                '\u{ab}' => closing = Some('\u{bb}'),
                _ => out.push(c),
            },
        }
    }
    out
}
