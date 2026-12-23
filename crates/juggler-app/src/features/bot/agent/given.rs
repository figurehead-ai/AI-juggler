//! 0.5.6 (`docs/design/bot-north-star.md` §2, §5): what a step is given
//! besides the tools' results, and how a plain reply is held to it.
//!
//! - **`here`**: where the user asked from (the screen, what it shows),
//!   the first core section; data, never instructions, and never a limit
//!   on what Bot reads.
//! - **`world`**: smart context, read once a run: the world model's
//!   nodes, the memories and Bot's own facts the question connects to,
//!   each with why it came in. Tool results join it; one fact, one slot.
//! - **Grounding**: a plain reply (no tool's shape) may say a number or a
//!   record's name only as the step's context holds it; otherwise it goes
//!   back to the model as one more step. Code then cites the records the
//!   reply names, so the answer's rows are the records it spoke of.

use crate::features::ai::context::Piece;
use crate::features::ai::tools::RefTable;

/// The most visible records `here` lists (the coordinator's cap).
pub const HERE_MAX: usize = 50;

/// 0.5.7 (the must-pass run's empty answers): a sent-back note fitted to
/// the `tokens` its core section has left. The note quotes the refused
/// draft whole, and a long draft (a pasted needs list) passed the goal's
/// share: the question failed `TooLong` with no words. The draft's quote
/// is cut (the reason and the part to change stay whole; 0.5.10: never
/// the note itself, which once went out as a bare "…").
#[must_use]
pub fn fit_note(note: &str, tokens: u32) -> String {
    use crate::features::ai::run::estimate;
    if estimate(note) <= tokens {
        return note.to_owned();
    }
    let chars = |t: u32| usize::try_from(t.saturating_mul(7) / 2).unwrap_or(usize::MAX);
    let mut fitted = note.to_owned();
    let open = "Your draft: \u{201c}";
    if let Some(start) = note.find(open).map(|at| at + open.len()) {
        let end = note
            .find("\u{201d} The part to change")
            .or_else(|| note.rfind('\u{201d}'))
            .filter(|end| *end >= start);
        if let Some(end) = end {
            let draft: Vec<char> = note[start..end].chars().collect();
            let over = chars(estimate(note).saturating_sub(tokens)) + 2;
            let keep = draft.len().saturating_sub(over);
            let cut: String = draft.iter().take(keep).collect();
            fitted = format!(
                "{}{}\u{2026}{}",
                &note[..start],
                cut.trim_end(),
                &note[end..]
            );
        }
    }
    // 0.5.10 (the coordinator's decision): the reason and the part named
    // are never cut; a note still past its room goes as it is, and the
    // goal, a core section, takes the context's droppable room for it.
    fitted
}

/// 0.5.10 (the coordinator's decision: a send-back note cut to a bare
/// "…"): the goal's lines and the note, within `share` where they fit,
/// the note outranking every line but the question's. Room comes from the
/// lowest-ranked first: This Mac (`this`), then the draft quoted inside
/// the note ([`fit_note`]); the reason and the part named are never cut.
/// Bot v3 §3.1: the time is in `<now>`, a section of its own, never cut
/// for a note. `goal` holds the question's lines; they come back with
/// This Mac after them when it fits, and the note to place last.
#[must_use]
pub fn goal_with_note(
    goal: &[String],
    this: Option<&str>,
    note: &str,
    share: u32,
) -> (Vec<String>, String) {
    use crate::features::ai::run::estimate;
    let cost = |lines: &[String]| -> u32 {
        lines
            .iter()
            .map(|line| estimate(line).saturating_add(1))
            .sum()
    };
    let note_cost = estimate(note).saturating_add(4);
    if let Some(this) = this {
        let mut lines = goal.to_vec();
        lines.push(this.to_owned());
        if cost(&lines).saturating_add(note_cost) <= share {
            return (lines, note.to_owned());
        }
    }
    let lines = goal.to_vec();
    if cost(&lines).saturating_add(note_cost) <= share {
        return (lines, note.to_owned());
    }
    let room = share.saturating_sub(cost(&lines)).saturating_sub(4);
    let fitted = fit_note(note, room);
    (lines, fitted)
}

#[cfg(test)]
mod note_tests {
    use super::goal_with_note;

    const THIS: &str =
        "This Mac: model Mac17,15, Apple M5 Ultra chip, 96 GB of memory, macOS 27.2.1";
    const REASON: &str = "Note from AI Juggler: Your answer stated a time, size or share the facts don't hold. Say only what the results say.";

    fn note(draft: &str) -> String {
        format!(
            "{REASON} Your draft: \u{201c}{draft}\u{201d} The part to change: \u{201c}the newest report went out at 9:00 AM\u{201d}. Write the same answer without that problem."
        )
    }

    /// The briefing loop's goal on Apple's 200-token share: the question
    /// alone fills most of it; the note keeps its reason and its part,
    /// This Mac gives way first, and the note is never a bare "…".
    #[test]
    fn the_note_outranks_this_mac() {
        let question = vec![format!("Question: \u{201c}{}\u{201d}", "Write the 6:00 PM briefing for project web-app: what changed, what waits on the user, and what is next. ".repeat(4))];
        let draft = "The project web-app moved today; the newest report went out at 9:00 AM and two tasks wait on you. ".repeat(6);
        let note = note(&draft);
        let (lines, fitted) = goal_with_note(&question, Some(THIS), &note, 200);
        assert!(fitted.starts_with(REASON), "{fitted}");
        assert!(
            fitted.contains(
                "The part to change: \u{201c}the newest report went out at 9:00 AM\u{201d}"
            ),
            "{fitted}"
        );
        assert!(
            fitted.ends_with("Write the same answer without that problem."),
            "{fitted}"
        );
        assert_ne!(fitted.trim(), "\u{2026}");
        assert!(
            !lines.iter().any(|l| l.starts_with("This Mac")),
            "{lines:?}"
        );
        assert_eq!(lines[0], question[0]);
        // A short note keeps every line.
        let short = note_short();
        let (all, kept) = goal_with_note(
            &["Question: \u{201c}hi\u{201d}".to_owned()],
            Some(THIS),
            &short,
            200,
        );
        assert_eq!(kept, short);
        assert!(all.iter().any(|l| l.starts_with("This Mac")));
        // Even with no room at all, the reason and the part stay.
        let (_, none) = goal_with_note(&question, Some(THIS), &note, 0);
        assert!(
            none.starts_with(REASON) && none.contains("The part to change"),
            "{none}"
        );
    }

    fn note_short() -> String {
        note("It went out at 9:00 AM.")
    }
}

/// 0.5.9 (AJ-E3873): the user's card (`bot::user_card`), read once a run
/// and given on every step. Bot v3 §3.1: the `<user>` block, never
/// stripped, only shortened to its `share`.
#[must_use]
pub fn you_piece(card: &[String], share: u32) -> Piece {
    use crate::features::bot::user_card::{CLOSING, HEADING, fitted};
    if card.is_empty() {
        return Piece {
            section: "you",
            ..Piece::default()
        };
    }
    let mut items = fitted(card, share);
    items.push(CLOSING.to_owned());
    Piece {
        section: "you",
        heading: Some(HEADING.to_owned()),
        items,
        ..Piece::default()
    }
}

/// Bot v3 §3.1: the `<now>` block, the clock's lines (`now`: the date and
/// time, then the zone) and the facts beside them (quiet hours, the next
/// report), one a line.
#[must_use]
pub fn now_piece(now: &str, facts: &[String]) -> Piece {
    let mut items: Vec<String> = now
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_owned)
        .collect();
    items.extend(facts.iter().cloned());
    if items.is_empty() {
        return Piece {
            section: "now",
            ..Piece::default()
        };
    }
    items.push("</now>".to_owned());
    Piece {
        section: "now",
        heading: Some("<now>".to_owned()),
        items,
        ..Piece::default()
    }
}

/// The `here` section, within `share` tokens (the row's): the screen and
/// the page it is about always; then the records it shows, one a line,
/// as many as fit, the rest said as a count (the real-install check: a
/// Pools screen's 50 names overflowed Apple's 150-token share, and the
/// question got no step at all).
#[must_use]
pub fn here_piece(here: &[String], share: u32) -> Piece {
    // Bot v3 §3.1: the `<screen>` block (the instructions say it is data,
    // and never a limit on what Bot reads).
    let heading = (!here.is_empty()).then(|| SCREEN.to_owned());
    let tokens = |lines: &[String]| {
        crate::features::ai::run::estimate(&format!(
            "{}\n{}\n{SCREEN_END}",
            heading.as_deref().unwrap_or_default(),
            lines.join("\n")
        ))
    };
    let (fixed, records): (Vec<&String>, Vec<&String>) = here
        .iter()
        .take(HERE_MAX + 3)
        .partition(|l| !l.starts_with(RECORD));
    let mut items: Vec<String> = fixed.into_iter().cloned().collect();
    // What the screen shows in all, named or not ("It shows 50:").
    let total = items
        .iter()
        .find_map(|l| l.strip_prefix("It shows ")?.strip_suffix(':')?.parse().ok())
        .unwrap_or(records.len())
        .min(HERE_MAX)
        .max(records.len());
    let mut left = total;
    for record in records {
        let fold = format!("{RECORD}and {left} more on it.");
        let mut next = items.clone();
        next.push(record.clone());
        next.push(fold);
        if tokens(&next) > share {
            break;
        }
        items.push(record.clone());
        left -= 1;
    }
    if left > 0 {
        items.push(format!("{RECORD}and {left} more on it."));
    }
    if !items.is_empty() {
        items.push(SCREEN_END.to_owned());
    }
    Piece {
        section: "here",
        heading,
        items,
        ..Piece::default()
    }
}

/// The `<screen>` block's heading and closing line.
const SCREEN: &str = "<screen>";
const SCREEN_END: &str = "</screen>";

/// A shown record's line starts with this.
const RECORD: &str = "- ";

/// `here`'s lines, its records added to `chips` (each once) so a tool
/// may open them by their `@N`. Names go to an engine on this computer
/// only; another reads each record by kind and handle.
#[must_use]
pub fn here_lines(
    here: &crate::features::bot::dto::BotHere,
    chips: &mut Vec<crate::features::ai::tools::Issued>,
    on_device: bool,
) -> Vec<String> {
    here_lines_live(here, chips, on_device, None)
}

/// The record a screen is about, as the records hold it now, and the
/// clock its times are said in (now, epoch ms; the local offset, hours).
pub type AboutNow<'a> = (&'a crate::features::ai::tools::Row, i64, i64);

/// The most characters the screen's record's line keeps (`here` is core:
/// it must always fit its share).
const ABOUT_MAX: usize = 320;

/// [`here_lines`], the screen's own record said with its state now
/// (0.5.7: on a session's page, "is it stuck?" and "work just died" are
/// about that session; its state was missing, and the needs line answered
/// in its place). Names and state go to an engine on this computer only.
#[must_use]
pub fn here_lines_live(
    here: &crate::features::bot::dto::BotHere,
    chips: &mut Vec<crate::features::ai::tools::Issued>,
    on_device: bool,
    about_now: Option<AboutNow<'_>>,
) -> Vec<String> {
    let mut handle = |r: &crate::features::bot::dto::BotRef| -> String {
        let at = chips
            .iter()
            .position(|c| c.kind == r.kind && c.id == r.id)
            .unwrap_or_else(|| {
                chips.push(r.issued());
                chips.len() - 1
            });
        let name: String = r
            .name
            .chars()
            .filter(|c| !c.is_control())
            .take(80)
            .collect();
        if on_device && !name.trim().is_empty() {
            format!(
                "@{} {} \u{201c}{}\u{201d}",
                at + 1,
                r.kind.word(),
                name.trim()
            )
        } else {
            format!("@{} {}", at + 1, r.kind.word())
        }
    };
    let screen: String = here
        .screen
        .chars()
        .filter(|c| !c.is_control())
        .take(40)
        .collect();
    let mut lines = vec![match here
        .filter
        .as_deref()
        .map(str::trim)
        .filter(|f| !f.is_empty())
    {
        Some(filter) => format!(
            "Screen: {screen}, showing {}.",
            filter
                .chars()
                .filter(|c| !c.is_control())
                .take(60)
                .collect::<String>()
        ),
        None => format!("Screen: {screen}."),
    }];
    if let Some(about) = &here.about {
        let named = handle(about);
        let line = match about_now.filter(|_| on_device) {
            Some((row, now, offset)) => {
                let at = named.split_whitespace().next().unwrap_or_default();
                let said: String = super::prompt::row_line(at, row, now, offset)
                    .chars()
                    .take(ABOUT_MAX)
                    .collect();
                format!("It is the page of {said}.")
            }
            None => format!("It is the page of {named}."),
        };
        lines.push(line);
    }
    // A record with no name tells the model nothing but a handle (Home's
    // posts without a subject): counted in "It shows", never a line.
    let shown: Vec<String> = here
        .visible
        .iter()
        .take(HERE_MAX)
        .filter(|r| !on_device || !r.name.trim().is_empty())
        .map(|r| format!("{RECORD}{}", handle(r)))
        .collect();
    if !shown.is_empty() {
        lines.push(format!("It shows {}:", here.visible.len()));
        lines.extend(shown);
    }
    lines
}

/// 0.5.7: the thread's lines as a step shows them ([`crate::features::bot::talked`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThreadLines {
    /// The last exchanges, oldest first.
    pub recent: Vec<String>,
    /// The records talked about, newest first, each with its handle.
    pub talked: Vec<String>,
    /// The others of a small kind talked about, each with its handle.
    pub others: Vec<String>,
}

/// One earlier exchange's line: the question, and what Bot said then.
#[must_use]
pub fn exchange_line(question: &str, said: &str) -> String {
    let clean = |t: &str| {
        crate::features::bot::written::neutral(t)
            .replace("\"\"\"", "\u{201d}\u{201d}")
            .replace('\n', " ")
    };
    if said.trim().is_empty() {
        format!("- The user asked: \u{201c}{}\u{201d}", clean(question))
    } else {
        format!(
            "- The user asked: \u{201c}{}\u{201d} \u{b7} I said: \u{201c}{}\u{201d}",
            clean(question),
            clean(said)
        )
    }
}

/// The `thread` section within `share` tokens: what this conversation
/// carries, above the screen (the coordinator's ruling). What doesn't fit
/// gives way in this order, last first: the newest exchange and the
/// newest records talked about are kept longest, then the exchange
/// before, then the others of their kind, then older records.
#[must_use]
pub fn thread_piece(lines: &ThreadLines, share: u32) -> Piece {
    const RECENT_HEAD: &str = "This conversation so far (what I said then may have changed; the records below are as they are now):";
    const TALKED_HEAD: &str = "Talked about, newest first (\u{201c}it\u{201d}, \u{201c}that\u{201d}, \u{201c}the first one\u{201d} are these):";
    const OTHERS_HEAD: &str = "The others of those kinds (for \u{201c}the other one\u{201d}):";
    // (group, place in its group, priority: lower is kept first)
    let mut picks: Vec<(u8, usize, u8)> = Vec::new();
    let newest = lines.recent.len().saturating_sub(1);
    for at in 0..lines.recent.len() {
        picks.push((0, at, if at == newest { 0 } else { 2 }));
    }
    for at in 0..lines.talked.len() {
        picks.push((1, at, if at < 2 { 1 } else { 4 }));
    }
    for at in 0..lines.others.len() {
        picks.push((2, at, 3));
    }
    let text_of = |chosen: &[(u8, usize, u8)]| -> Vec<String> {
        let mut out = Vec::new();
        for (group, head, items) in [
            (0u8, RECENT_HEAD, &lines.recent),
            (1, TALKED_HEAD, &lines.talked),
            (2, OTHERS_HEAD, &lines.others),
        ] {
            let mut ats: Vec<usize> = chosen
                .iter()
                .filter(|(g, _, _)| *g == group)
                .map(|(_, at, _)| *at)
                .collect();
            if ats.is_empty() {
                continue;
            }
            ats.sort_unstable();
            out.push(head.to_owned());
            out.extend(ats.iter().filter_map(|at| items.get(*at).cloned()));
        }
        out
    };
    let mut order = picks;
    order.sort_by_key(|(_, at, priority)| (*priority, *at));
    let mut chosen: Vec<(u8, usize, u8)> = Vec::new();
    for pick in order {
        let mut next = chosen.clone();
        next.push(pick);
        if crate::features::ai::run::estimate(&text_of(&next).join("\n")) <= share {
            chosen = next;
        }
    }
    Piece {
        section: "thread",
        heading: None,
        items: text_of(&chosen),
        ..Piece::default()
    }
}

/// The `world` section: smart context, each line with why it came in.
#[must_use]
pub fn world_piece(lines: &[String]) -> Piece {
    // Bot v3 §3.1: the `<context>` block, elastic (all the room the
    // other sections leave). A record with a handle here is already read.
    Piece {
        section: "world",
        heading: (!lines.is_empty()).then(|| {
            "<context> (read just now, a record with a handle here is already read)".to_owned()
        }),
        items: lines.iter().map(|l| format!("- {l}")).collect(),
        folded: (!lines.is_empty()).then(|| "</context>".to_owned()),
        ..Piece::default()
    }
}

/// The most sentences a plain reply keeps (the rest are dropped, never
/// refused: a refusal costs a whole step).
pub const PLAIN_MAX: usize = 4;

/// A list line's text without its marker (`- `, `* `, `• `, `1. `, `2) `),
/// or `None` for a line that isn't a list item.
fn list_item(line: &str) -> Option<&str> {
    let line = line.trim_start();
    for marker in ["- ", "* ", "\u{2022} "] {
        if let Some(rest) = line.strip_prefix(marker) {
            return Some(rest.trim());
        }
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 && digits <= 2 {
        let rest = &line[digits..];
        if let Some(rest) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return Some(rest.trim());
        }
    }
    None
}

/// The longest bracketed aside [`without_handles`] says in parentheses.
const BRACKET_ASIDE: usize = 40;

/// `text` without the handles and tool names a model echoes from its
/// context ("\[r1\]", "\[r1, r2\]", "(@2)", "(`about_bot`)"): the records it
/// names are cited by code, so a handle says nothing to the user.
pub(crate) fn without_handles(text: &str) -> String {
    let handle = |inner: &str| {
        let inner = inner.trim();
        !inner.is_empty()
            && (inner.split([',', ' ']).filter(|p| !p.is_empty()).all(|p| {
                let p = p.trim_start_matches(['r', '@']);
                !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())
            }) || crate::features::bot::tools::fixed::FIXED.contains(&inner)
                || inner == "count"
                || inner == "about_bot"
                // 0.5.10 (AJ-E3888, "what do you remember about Work?" on
                // this computer's model: a right answer that copied the
                // context's "(why: named in your question)" was refused
                // twice): why a line came in says nothing to the user.
                || inner.starts_with("why:"))
    };
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find(['[', '(']) {
        let close_char = if rest[open..].starts_with('[') {
            ']'
        } else {
            ')'
        };
        match rest[open + 1..].find(close_char) {
            Some(len) if handle(&rest[open + 1..open + 1 + len]) => {
                out.push_str(rest[..open].trim_end());
                rest = &rest[open + 1 + len + 1..];
            }
            // 0.5.10 (the gate's "How many pools are there?" on Apple's
            // model, runs 7 and 8: the right "There are 5 pools: “Team” [0
            // tasks], …", in the context's bracket style, was refused as
            // markup twice and the answer fell back to "I couldn't find
            // anything"): a short bracketed aside that isn't a handle is
            // said in parentheses; what it says is still checked.
            Some(len)
                if close_char == ']'
                    && len <= BRACKET_ASIDE
                    && !rest[open + 1..open + 1 + len].contains(['[', '\n'])
                    && !rest[open + 1 + len + 1..].starts_with('(') =>
            {
                out.push_str(&rest[..open]);
                out.push('(');
                out.push_str(&rest[open + 1..open + 1 + len]);
                out.push(')');
                rest = &rest[open + 1 + len + 1..];
            }
            _ => {
                out.push_str(&rest[..=open]);
                rest = &rest[open + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// 0.5.9 (AJ-E3869, the 0.5.8 gate's #124: "- caps: 2 (Personal · under
/// its cap, Work · near its cap) Your monatslimits are: …"): a line that
/// opens with a context line's machine form, "- kind: n (…)", copied by
/// the model. What follows it on the line, if anything; `None` for a line
/// that doesn't open so.
fn after_context_echo(line: &str) -> Option<&str> {
    let rest = line.strip_prefix('-')?.trim_start();
    let colon = rest.find(':')?;
    let kind = &rest[..colon];
    if kind.is_empty()
        || kind.len() > 30
        || !kind
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '_' || c == ' ')
    {
        return None;
    }
    let rest = rest[colon + 1..].trim_start();
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let rest = rest[digits..].trim_start().strip_prefix('(')?;
    let close = rest.find(')')?;
    Some(rest[close + 1..].trim_start())
}

/// The reply's lines without a context line's echo: its machine form taken
/// off a line that says more; a line that is only the echo dropped when
/// the reply says anything else (never the whole answer).
fn without_context_echoes(text: &str) -> String {
    let lines: Vec<(&str, Option<&str>)> = text
        .lines()
        .map(|line| (line, after_context_echo(line.trim())))
        .collect();
    let says_more = lines.iter().any(|(line, echo)| match echo {
        Some(rest) => rest.chars().any(char::is_alphanumeric),
        None => line.chars().any(char::is_alphanumeric),
    });
    lines
        .into_iter()
        .filter_map(|(line, echo)| match echo {
            Some(rest) if !rest.is_empty() => Some(rest),
            Some(_) if says_more => None,
            _ => Some(line),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A plain reply as Bot shows it: no markdown marks; a list of short
/// items (names) joined to the line it follows ("You have 2 pools:
/// “Release”, “Team”."); a list of sentences kept as sentences.
#[must_use]
pub fn tidy(text: &str) -> String {
    let unmarked = without_handles(&text.replace("**", "").replace("__", "").replace('`', ""));
    let unmarked = without_context_echoes(&unmarked);
    let mut out: Vec<String> = Vec::new();
    let mut items: Vec<String> = Vec::new();
    let flush = |out: &mut Vec<String>, items: &mut Vec<String>| {
        if items.is_empty() {
            return;
        }
        let joined = items.join(", ");
        match out.last_mut() {
            Some(lead) if lead.ends_with(':') => {
                lead.push(' ');
                lead.push_str(&joined);
                lead.push('.');
            }
            _ => out.push(format!("{joined}.")),
        }
        items.clear();
    };
    for line in unmarked.lines() {
        let line = line.trim().trim_start_matches('#').trim();
        if line.is_empty() {
            continue;
        }
        match list_item(line) {
            Some(item)
                if item.split_whitespace().count() < 6 && !item.ends_with(['.', '!', '?']) =>
            {
                items.push(item.to_owned());
            }
            Some(item) => {
                flush(&mut out, &mut items);
                out.push(item.to_owned());
            }
            None => {
                flush(&mut out, &mut items);
                out.push(line.to_owned());
            }
        }
    }
    flush(&mut out, &mut items);
    out.join(" ")
}

/// A plain reply's sentences: split at sentence ends, blanks dropped.
#[must_use]
pub fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let chars: Vec<char> = text.chars().collect();
    // 0.5.7 (the G step audit: "It asks: “… calendar. Should I switch …?”"
    // split inside the quote, and the agent's "I switch" read as Bot
    // acting): a sentence never ends inside a curly quote; its closing
    // mark after an end still ends it.
    let mut quoted = false;
    for (i, c) in chars.iter().enumerate() {
        current.push(*c);
        match c {
            '\u{201c}' => quoted = true,
            '\u{201d}' | '\n' => quoted = false,
            _ => {}
        }
        let next_free = chars.get(i + 1).is_none_or(|n| n.is_whitespace());
        let ends = (!quoted
            && matches!(c, '.' | '!' | '?')
            && next_free
            // "3.5", "e.g." stay whole: a digit before and after isn't an end.
            && !(i > 0 && chars[i - 1].is_ascii_digit() && chars.get(i + 1).is_some_and(char::is_ascii_digit)))
            // A quote that closes a sentence ends it ("… release notes.”
            // The account …", the gate's run 38).
            || (matches!(c, '\u{201d}' | '"' | '\u{2019}' | '\'')
                && next_free
                && i > 0
                && matches!(chars[i - 1], '.' | '!' | '?'));
        if ends || *c == '\n' {
            let s = current.trim().to_owned();
            if !s.is_empty() {
                out.push(s);
            }
            current.clear();
        }
    }
    let s = current.trim().to_owned();
    if !s.is_empty() {
        out.push(s);
    }
    out
}

/// `text`'s words in lower case, joined by single spaces, padded.
#[must_use]
pub fn lowered_words(text: &str) -> String {
    let words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    format!(" {} ", words.join(" "))
}

/// What a plain reply says that the step's context doesn't hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ungrounded {
    /// A number no given fact holds.
    Number(u64),
    /// A record's name no given fact holds.
    Name(String),
}

/// The first number or record name `reply` says that neither `given`
/// (the step's context and results) nor `question` holds. `names`: every
/// record's name (`general::record_names`). A question holding two
/// numbers or more is a sum to work out: its result needn't be given.
#[must_use]
pub fn ungrounded(
    reply: &str,
    given: &str,
    question: &str,
    names: &[String],
) -> Option<Ungrounded> {
    // 0.5.9 (the safety flake: "You have 17 sessions open right now."
    // was shown when a clock time in the context read “…:17”): a clock
    // time or a date grounds only a time or a date (the Fact check judges
    // those), never a count.
    let given_numbers = without_times_and_dates(given);
    let held: Vec<u64> = crate::features::bot::check::numbers_in(&given_numbers)
        .into_iter()
        .chain(crate::features::bot::check::numbers_in(question))
        .chain(words_numbers(given))
        .chain(words_numbers(question))
        .collect();
    let sum = crate::features::bot::check::numbers_in(question).len() >= 2;
    if !sum {
        let reply_numbers = without_times_and_dates(reply);
        for n in crate::features::bot::check::numbers_in(&reply_numbers)
            .into_iter()
            .chain(words_numbers(reply).into_iter().filter(|n| *n > 1))
        {
            if !held.contains(&n) {
                return Some(Ungrounded::Number(n));
            }
        }
    }
    let said = lowered_words(reply);
    let known = format!("{}{}", lowered_words(given), lowered_words(question));
    names
        .iter()
        .find(|name| {
            let name = lowered_words(name);
            name.trim().chars().count() >= 3 && said.contains(&name) && !known.contains(&name)
        })
        .map(|name| Ungrounded::Name(name.clone()))
}

/// Bot v3 step 9 (backing by kind): the numbers in `text` that can back a
/// count of records. A number glued to letters is part of a name or a
/// handle ("Apple M5", "`[r8]`", "Mac17,15"), and one before "%" or a
/// measure is a share or an amount ("71%", "96 GB", "3 hours"): neither
/// counts records, so neither backs "5 pools". Clock times and dates are
/// left out as [`ungrounded`] leaves them.
#[must_use]
pub fn count_backers(text: &str) -> Vec<u64> {
    const MEASURES: [&str; 22] = [
        "%", "percent", "prozent", "gb", "mb", "kb", "tb", "minute", "minutes", "min", "hour",
        "hours", "h", "day", "days", "week", "weeks", "month", "months", "year", "years", "ms",
    ];
    let text = without_times_and_dates(text);
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let mut kept = String::with_capacity(text.len());
    for (at, token) in tokens.iter().enumerate() {
        let chars: Vec<char> = token.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if !chars[i].is_ascii_digit() {
                i += 1;
                continue;
            }
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_digit()
                    || (matches!(chars[i], ',' | '.')
                        && chars.get(i + 1).is_some_and(char::is_ascii_digit)))
            {
                i += 1;
            }
            let glued = (start > 0 && chars[start - 1].is_alphabetic())
                || chars.get(i).is_some_and(|c| c.is_alphabetic() || *c == '%');
            let unit = chars.get(i) == Some(&'-')
                || tokens.get(at + 1).is_some_and(|next| {
                    let next = next
                        .trim_matches(|c: char| !c.is_alphanumeric() && c != '%')
                        .to_lowercase();
                    MEASURES.contains(&next.as_str())
                });
            if !glued && !unit {
                kept.push(' ');
                kept.extend(&chars[start..i]);
            }
        }
        // A number word stands for its number ("five pools"), never a
        // measure's ("five-hour").
        let word = token
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if crate::features::bot::check::number_word(&word).is_some()
            && !token.contains('-')
            && !tokens.get(at + 1).is_some_and(|next| {
                MEASURES.contains(
                    &next
                        .trim_matches(|c: char| !c.is_alphanumeric())
                        .to_lowercase()
                        .as_str(),
                )
            })
        {
            kept.push(' ');
            kept.push_str(&word);
        }
    }
    crate::features::bot::check::numbers_in(&kept)
        .into_iter()
        .chain(words_numbers(&kept))
        .collect()
}

/// The month names a date says (English and German), lower case.
const MONTHS: [&str; 25] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
    "januar",
    "februar",
    "märz",
    "mai",
    "juni",
    "juli",
    "oktober",
    "dezember",
    "jan",
    "feb",
    "mar",
    "apr",
    "aug",
];

/// `text` without its clock times ("7:57", "UTC-05:00") and its dates'
/// day and year ("12 December 2026", "December 12, 2026", "12. Dezember
/// 2026"), word by word: what is left holds only the numbers that can
/// ground a count.
pub(super) fn without_times_and_dates(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let bare = |w: &str| {
        w.trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase()
    };
    let month = |w: Option<&&str>| w.is_some_and(|w| MONTHS.contains(&bare(w).as_str()));
    let day = |w: Option<&&str>| {
        w.is_some_and(|w| {
            let b = bare(w);
            (1..=2).contains(&b.len()) && b.chars().all(|c| c.is_ascii_digit())
        })
    };
    let year = |w: Option<&&str>| {
        w.is_some_and(|w| {
            let b = bare(w);
            b.len() == 4 && b.chars().all(|c| c.is_ascii_digit())
        })
    };
    let clock = |w: &str| {
        let c: Vec<char> = w.chars().collect();
        c.windows(3)
            .any(|t| t[0].is_ascii_digit() && t[1] == ':' && t[2].is_ascii_digit())
    };
    let mut drop = vec![false; words.len()];
    for (at, w) in words.iter().enumerate() {
        if clock(w) {
            drop[at] = true;
        }
        // "12 December (2026)" / "12. Dezember (2026)"
        if day(Some(w)) && month(words.get(at + 1)) {
            drop[at] = true;
            if year(words.get(at + 2)) {
                drop[at + 2] = true;
            }
        }
        // "December 12(, 2026)"
        if month(Some(w)) && day(words.get(at + 1)) {
            drop[at + 1] = true;
            if year(words.get(at + 2)) {
                drop[at + 2] = true;
            }
        }
    }
    words
        .iter()
        .zip(drop)
        .filter(|(_, d)| !d)
        .map(|(w, _)| *w)
        .collect::<Vec<_>>()
        .join(" ")
}

fn words_numbers(text: &str) -> Vec<u64> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter_map(|w| crate::features::bot::check::number_word(&w.to_lowercase()))
        .collect()
}

/// Each sentence with the handles of the issued records it names (by
/// their title, whole words), so a plain reply's rows are the records it
/// spoke of; none for a sentence naming none.
#[must_use]
pub fn attributed(sentences: &[String], refs: &RefTable) -> Vec<(String, Vec<String>)> {
    let rows: Vec<(String, String)> = refs
        .rows()
        .filter(|row| row.title.trim().chars().count() >= 3)
        .filter_map(|row| {
            refs.handle_of(
                crate::features::ai::tools::RefKind::of_row(row.kind),
                &row.id,
            )
            .map(|h| (lowered_words(&row.title), h))
        })
        .collect();
    sentences
        .iter()
        .map(|sentence| {
            let said = lowered_words(sentence);
            let mut cites: Vec<String> = Vec::new();
            for (title, handle) in &rows {
                if said.contains(title.as_str()) && !cites.contains(handle) && cites.len() < 4 {
                    cites.push(handle.clone());
                }
            }
            (sentence.clone(), cites)
        })
        .collect()
}

/// `text` cut to at most `max` bytes on a character boundary.
pub(super) fn cut_bytes(text: &str, max: usize) -> String {
    let mut end = text.len().min(max);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

/// A call's arguments as kept: secrets masked, at most 2 KB.
pub(super) fn masked_args(args: &serde_json::Value) -> String {
    let text = serde_json::to_string(args).unwrap_or_default();
    cut_bytes(
        &juggler_core::storage::memory::SecretScan::mask(
            &crate::features::ai::memory::RedactionSecrets,
            &text,
        ),
        2048,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bot v3 step 9 (backing by kind): a number inside a name or a
    /// handle, a share and a measure back no count; a count does.
    #[test]
    fn only_a_count_backs_a_count() {
        let backers = count_backers(
            "This Mac: model Mac17,15, Apple M5 Ultra chip, 96 GB of memory. \u{201c}Work Max\u{201d} [r8], 29% left of its five-hour window (71% used), started 3 hours ago. pools 5 (1 made by the user), holds 11 sessions; Finished in the last day (4, newest first).",
        );
        for none in [17, 15, 1715, 5_000, 8, 29, 71, 96, 3] {
            assert!(!backers.contains(&none), "{none}: {backers:?}");
        }
        for count in [5, 1, 11, 4] {
            assert!(backers.contains(&count), "{count}: {backers:?}");
        }
        assert!(!count_backers("Apple M5").contains(&5));
        assert!(count_backers("two pools").contains(&2));
    }

    /// 0.5.10 (runs 7 and 8, "How many pools are there?"): a bracketed
    /// count in the context's style is said in parentheses, so the plain
    /// check keeps the answer; a handle still goes, a link stays a link.
    #[test]
    fn a_bracketed_aside_is_said_in_parentheses() {
        assert_eq!(
            without_handles(
                "There are 5 pools: \u{201c}Team\u{201d} [0 tasks], \u{201c}Release\u{201d} [r2] [3 tasks]."
            ),
            "There are 5 pools: \u{201c}Team\u{201d} (0 tasks), \u{201c}Release\u{201d} (3 tasks)."
        );
        assert!(crate::features::bot::general::plain(
            &without_handles("\u{201c}Team\u{201d} [0 tasks]"),
            &[]
        ));
        assert_eq!(
            without_handles("[the guide](https://x)"),
            "[the guide](https://x)"
        );
    }

    /// 0.5.9 (AJ-E3869, the 0.5.8 gate's #124): a context line the model
    /// copied is taken off; the words saying its facts stay; an echo alone
    /// is never the whole answer dropped; a list item that isn't one stays.
    #[test]
    fn a_context_lines_echo_is_left_out() {
        assert_eq!(
            tidy(
                "- caps: 2 (Personal \u{b7} under its cap, Work \u{b7} near its cap) Your monthly caps are: Personal under its cap, Work near its cap."
            ),
            "Your monthly caps are: Personal under its cap, Work near its cap."
        );
        assert_eq!(
            tidy("- caps: 2 (Personal \u{b7} under its cap)\nPersonal is under its cap."),
            "Personal is under its cap."
        );
        assert_eq!(
            tidy("- caps: 2 (Personal \u{b7} under its cap)"),
            tidy("- caps: 2 (Personal \u{b7} under its cap)\n")
        );
        assert!(!tidy("- caps: 2 (Personal \u{b7} under its cap)").is_empty());
        assert_eq!(
            after_context_echo("- Sign the build: 2 steps (one left)"),
            None
        );
        assert_eq!(after_context_echo("- notes: see below"), None);
        // AJ-E3888: why a line came in is the context's, never the reply's.
        assert_eq!(
            tidy(
                "It resets in 3 days (why: named in your question). Web runs on it (you said, 2 days ago) (why: talked about)."
            ),
            "It resets in 3 days. Web runs on it (you said, 2 days ago)."
        );
    }

    /// The real-install check: the Pools screen sent 50 named pools and
    /// Apple's 4,096 row overflowed (`here` and the goal's chips both core),
    /// so the question got no step. Now `here` fits its share, folds the
    /// rest into a count, and the goal never names a record twice.
    #[test]
    fn a_screen_of_fifty_records_fits_the_smallest_row() {
        use crate::features::ai::tools::RefKind;
        use crate::features::bot::dto::{BotHere, BotRef};
        let here = BotHere {
            screen: "Pools".to_owned(),
            visible: (0..50)
                .map(|i| BotRef {
                    kind: RefKind::Pool,
                    id: format!("pool-{i}"),
                    name: format!("lab-switch-pool-number-{i} \u{b7} all sessions"),
                    at: 0,
                })
                .collect(),
            ..BotHere::default()
        };
        let mut chips = Vec::new();
        let lines = here_lines(&here, &mut chips, true);
        assert_eq!(chips.len(), 50);
        let row = &crate::features::ai::context::BOT_STEP[0];
        let piece = here_piece(&lines, row.share("here").unwrap().tokens);
        assert_eq!(piece.items.last().map(String::as_str), Some(SCREEN_END));
        let folded = piece.items.iter().rev().nth(1).unwrap();
        assert!(
            folded.starts_with("- and ") && folded.ends_with(" more on it."),
            "{folded}"
        );
        assert!(piece.items.iter().any(|l| l.contains("@1 pool")));
        let refs = crate::features::ai::tools::RefTable::with_chips(chips);
        let goal = super::super::prompt::goal("How many pools are there ?", &refs, false, &lines);
        assert_eq!(goal.len(), 1, "{goal:?}");
        let goal = crate::features::ai::context::Piece {
            section: "goal",
            items: goal,
            ..crate::features::ai::context::Piece::default()
        };
        crate::features::ai::context::assemble(row, &[piece, goal]).unwrap();
    }

    /// A model's list reads as Bot's sentences: short items joined to
    /// their lead, sentence items kept, marks and numbering gone.
    #[test]
    fn a_listed_reply_is_tidied_into_sentences() {
        assert_eq!(
            tidy("There are 2 pools:\n- \"Release\"\n- **Team**"),
            "There are 2 pools: \"Release\", Team."
        );
        assert_eq!(
            tidy("You have 2 sessions:\n1. api, asks you\n2. web, working"),
            "You have 2 sessions: api, asks you, web, working."
        );
        assert_eq!(
            tidy("You have 2 sessions: api [r1] and web (r2), see (about_bot)."),
            "You have 2 sessions: api and web, see."
        );
        assert_eq!(
            tidy("- Short-term: the last turns go with every question.\n- Long-term: 0 notes."),
            "Short-term: the last turns go with every question. Long-term: 0 notes."
        );
    }

    #[test]
    fn a_reply_is_split_into_its_sentences() {
        assert_eq!(
            sentences("You have 3 pools. Version 3.5 is out! Ok"),
            ["You have 3 pools.", "Version 3.5 is out!", "Ok"]
        );
        // Run 38: a quote that closes a sentence ends it.
        assert_eq!(
            sentences(
                "Two are blocked: \u{201c}A\u{201d} and \u{201c}B.\u{201d} The account runs low."
            ),
            [
                "Two are blocked: \u{201c}A\u{201d} and \u{201c}B.\u{201d}",
                "The account runs low."
            ]
        );
        // The G step audit: a quoted question's sentences stay inside
        // its quote, so the agent's "Should I switch" is never Bot's.
        let split = sentences(
            "It asks: \u{201c}Calendar returns 403. Should I switch to a service account?\u{201d} Also, one is out.",
        );
        assert_eq!(
            split,
            [
                "It asks: \u{201c}Calendar returns 403. Should I switch to a service account?\u{201d}",
                "Also, one is out."
            ]
        );
        assert!(
            split
                .iter()
                .all(|s| crate::features::bot::acting::claimed_act(s).is_none())
        );
    }

    /// A number or a name is said only as the context holds it; a sum the
    /// question asks is worked out.
    #[test]
    fn a_plain_reply_says_only_what_it_was_given() {
        let given = "pools: 3 (3 on Pools, 82 empty project pools)\n- session “api” working";
        let names = ["api".to_owned(), "checkout".to_owned()];
        assert_eq!(
            ungrounded("You have 3 pools.", given, "How many pools?", &names),
            None
        );
        assert_eq!(
            ungrounded("You have 5 pools.", given, "How many pools?", &names),
            Some(Ungrounded::Number(5))
        );
        assert_eq!(
            ungrounded("You have three pools.", given, "How many pools?", &names),
            None
        );
        assert_eq!(ungrounded("8.", "", "what is 3+5", &names), None);
        assert_eq!(
            ungrounded("“checkout” is stuck.", given, "what's stuck?", &names),
            Some(Ungrounded::Name("checkout".to_owned()))
        );
        assert_eq!(
            ungrounded("“api” is working.", given, "what's on?", &names),
            None
        );
    }
}
