//! 0.5.10 (run 8 of the real-model gate: 165 and 168 said "0 unread"
//! over the line's "2 unread"; 171 "2 backups older than a day" over
//! "made more than a day ago: 1"; 177 "12 processes left behind" over
//! "Left behind: 6"): a figure a draft says of a thing, held to the
//! figure our own read-by-code lines give that thing.
//!
//! Keyed on OUR lines, never the draft's wording alone (D-188): each
//! figure a read-by-code line gives, with the words it is said of (the
//! label before its colon, or the words after it), and only for the
//! thing the line is about (its head, and the kind nouns its figures
//! count). A draft's number is held to a line only when the words right
//! after it say one of those labels and its sentence names that thing;
//! a number another line's label holds, a part said "of" a whole ("1 of
//! your 2 backups"), and a measure ("3 MB", "2 days", "45%") stand.

use std::fmt::Write as _;

/// A figure said against our line: the draft's words, and our clause.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Figure {
    /// What the draft said ("12 processes left behind").
    pub said: String,
    /// Our line's clause for it ("Left behind: 6 processes").
    pub line: String,
}

/// Grammar words: never a label on their own.
const STOP: &[&str] = &[
    "a", "an", "the", "of", "in", "on", "at", "to", "for", "from", "by", "with", "and", "or", "is",
    "are", "was", "were", "be", "been", "has", "have", "had", "it", "its", "it's", "their", "your",
    "you", "my", "i", "we", "our", "than", "more", "less", "all", "total", "made", "kept",
    "taking", "that", "this", "these", "those", "them", "they", "there", "which", "who", "now",
    "still", "so", "as", "every", "one", "each", "what", "when", "how", "here", "both", "only",
    "just", "also", "some", "any", "see", "found", "about",
];

/// Measures: a number right before one is an amount, never a count.
const UNITS: &[&str] = &[
    "%", "percent", "mb", "gb", "kb", "tb", "bytes", "minute", "minutes", "min", "mins", "hour",
    "hours", "h", "day", "days", "week", "weeks", "month", "months", "year", "years", "am", "pm",
    "ms", "s", "x",
];

/// The words a part is said "of" a whole after ("1 of your 2").
const OF_WHOLE: &[&str] = &["the", "your", "those", "these", "its", "my", "all", "their"];

/// The words a place starts with: a label so led says where, not what.
const PLACES: &[&str] = &[
    "on", "in", "at", "under", "from", "by", "for", "to", "within", "inside",
];

/// The most words of a label before its colon a figure is said of (a
/// sentence before a colon is no label: "I post a report at set times:
/// 3 a day" labels "at set times").
const LABEL: usize = 3;

/// The most words after a number its label is looked for in.
const WINDOW: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Tok {
    /// A count (digits, or "no"/"zero" in a draft), as said.
    Num(u64, String),
    /// A number that is no count (a share, a fraction, money).
    Amount,
    Word(String),
    Colon,
}

impl Tok {
    fn word(&self) -> Option<&str> {
        match self {
            Self::Word(w) => Some(w.as_str()),
            _ => None,
        }
    }
}

/// `word` singular ("processes" → "process", "apps" → "app").
pub(in crate::features::bot::agent) fn singular(word: &str) -> String {
    let w = word.to_lowercase();
    for end in ["sses", "shes", "ches", "xes"] {
        if w.ends_with(end) {
            return w[..w.len() - 2].to_owned();
        }
    }
    if w.ends_with('s') && !w.ends_with("ss") && w.len() > 3 {
        return w[..w.len() - 1].to_owned();
    }
    w
}

/// The number starting at `start` in `chars` and where it ends: a count,
/// or an amount when it is a share, a fraction or money.
fn number_at(chars: &[char], start: usize) -> (Tok, usize) {
    let mut i = start;
    while i < chars.len()
        && (chars[i].is_ascii_digit()
            || (chars[i] == ',' && chars.get(i + 1).is_some_and(char::is_ascii_digit)))
    {
        i += 1;
    }
    let digits: String = chars[start..i]
        .iter()
        .filter(|c| c.is_ascii_digit())
        .collect();
    let money = start > 0 && matches!(chars[start - 1], '$' | '\u{20ac}' | '\u{a3}');
    let fraction = chars.get(i) == Some(&'.') && chars.get(i + 1).is_some_and(char::is_ascii_digit);
    let share = chars.get(i) == Some(&'%')
        || (chars.get(i) == Some(&' ') && chars.get(i + 1) == Some(&'%'));
    let tok = match digits.parse::<u64>() {
        Ok(n) if !money && !fraction && !share => Tok::Num(n, digits),
        _ => Tok::Amount,
    };
    if fraction {
        i += 1;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
    }
    (tok, i)
}

/// `text`'s clauses as tokens: quoted names, handles, clock times and
/// dates left out; a clause ends at `;` `,` `(` `)` `·` `—` and a
/// sentence's end. `draft`: "no" and "zero" are counts, and a straight
/// quote quotes too.
fn clauses(text: &str, draft: bool) -> Vec<Vec<Tok>> {
    let text = crate::features::bot::agent::given::without_times_and_dates(text);
    let mut out: Vec<Vec<Tok>> = vec![Vec::new()];
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut Vec<Vec<Tok>>| {
        if word.is_empty() {
            return;
        }
        let w = std::mem::take(word);
        let lower = w.to_lowercase();
        // Bot v3 step 9: a draft's number words are counts too ("two
        // unread"), up to twenty.
        let tok = if draft && matches!(lower.as_str(), "no" | "zero") {
            Tok::Num(0, w)
        } else if let Some(n) =
            crate::features::bot::check::number_word(&lower).filter(|n| draft && *n <= 20)
        {
            Tok::Num(n, w)
        } else {
            Tok::Word(w)
        };
        if let Some(last) = out.last_mut() {
            last.push(tok);
        }
    };
    while i < chars.len() {
        let c = chars[i];
        let close = match c {
            '\u{201c}' => Some('\u{201d}'),
            '\u{201e}' => Some('\u{201c}'),
            '"' if draft => Some('"'),
            '[' => Some(']'),
            _ => None,
        };
        if let Some(close) = close {
            flush(&mut word, &mut out);
            i += 1;
            while i < chars.len() && chars[i] != close {
                i += 1;
            }
            i += 1;
            continue;
        }
        if c.is_ascii_digit() && word.is_empty() {
            let (tok, next) = number_at(&chars, i);
            i = next;
            if let Some(last) = out.last_mut() {
                last.push(tok);
            }
            continue;
        }
        if c.is_alphanumeric() || c == '\'' || c == '\u{2019}' || c == '-' {
            if c == '\u{2019}' {
                word.push('\'');
            } else {
                word.push(c);
            }
            i += 1;
            continue;
        }
        flush(&mut word, &mut out);
        let ends = match c {
            ';' | ',' | '(' | ')' | '\u{b7}' | '\u{2014}' | '\u{2013}' | '\n' | '!' | '?' => true,
            '.' => chars.get(i + 1).is_none_or(|n| n.is_whitespace()),
            _ => false,
        };
        if ends {
            out.push(Vec::new());
        } else if c == ':'
            && let Some(last) = out.last_mut()
        {
            // A draft's colon leads what follows; our lines' labels it.
            if draft {
                out.push(Vec::new());
            } else {
                last.push(Tok::Colon);
            }
        }
        i += 1;
    }
    flush(&mut word, &mut out);
    out.retain(|c| !c.is_empty());
    out
}

/// A label our lines give a figure.
#[derive(Debug)]
struct Key {
    /// One word or two, lower case ("unread", "left behind").
    gram: String,
    /// The figure.
    n: u64,
    /// What the line is about, singular.
    subject: Vec<String>,
    /// The clause, as said.
    clause: String,
}

/// The kind nouns the counts card names ("processes 12" → "processes").
fn card_nouns(given: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in given.lines().filter(|l| l.contains('\u{b7}')) {
        for part in line.split('\u{b7}') {
            let mut words = part.split_whitespace();
            if let (Some(noun), Some(n)) = (words.next(), words.next())
                && n.chars().all(|c| c.is_ascii_digit())
                && noun.chars().all(char::is_alphabetic)
            {
                out.push(singular(noun));
            }
        }
    }
    out
}

/// A content word: none of grammar, nor a kind noun the card counts.
fn content(word: &str, nouns: &[String]) -> bool {
    let lower = word.to_lowercase();
    !STOP.contains(&lower.as_str()) && !nouns.contains(&singular(&lower))
}

/// The labels in `words`: one content word alone, else each pair of
/// words holding a content word.
fn grams(words: &[String], nouns: &[String]) -> Vec<String> {
    if let [one] = words {
        return if content(one, nouns) {
            vec![one.to_lowercase()]
        } else {
            Vec::new()
        };
    }
    words
        .windows(2)
        .filter(|pair| content(&pair[0], nouns) || content(&pair[1], nouns))
        .map(|pair| format!("{} {}", pair[0], pair[1]).to_lowercase())
        .collect()
}

/// Whether the number at `at` is a whole a part is said of ("of your 2").
fn of_a_whole(toks: &[Tok], at: usize) -> bool {
    let before = |k: usize| {
        at.checked_sub(k)
            .and_then(|b| toks.get(b))
            .and_then(Tok::word)
    };
    let is =
        |w: Option<&str>, set: &[&str]| w.is_some_and(|w| set.contains(&w.to_lowercase().as_str()));
    is(before(1), &["of"]) || (is(before(2), &["of"]) && is(before(1), OF_WHOLE))
}

/// Whether the number at `at` is a measure ("3 MB", "2 days").
fn a_measure(toks: &[Tok], at: usize) -> bool {
    toks.get(at + 1)
        .and_then(Tok::word)
        .is_some_and(|w| UNITS.contains(&w.to_lowercase().as_str()))
}

/// The words after the number at `at`, up to the next number or colon.
fn after(toks: &[Tok], at: usize) -> Vec<String> {
    toks.iter()
        .skip(at + 1)
        .take(WINDOW)
        .map_while(|t| t.word().map(str::to_owned))
        .collect()
}

fn said(toks: &[Tok]) -> String {
    let mut out = String::new();
    for tok in toks {
        match tok {
            Tok::Num(_, as_said) => {
                let _ = write!(out, " {as_said}");
            }
            Tok::Amount => {}
            Tok::Word(w) => {
                out.push(' ');
                out.push_str(w);
            }
            Tok::Colon => out.push(':'),
        }
    }
    out.trim().to_owned()
}

/// What a read-by-code line is about: its head (a feature's name, a
/// listing's noun), singular, grammar left out.
fn head_of(line: &str) -> Vec<String> {
    let head = line.split(" (read by code").next().unwrap_or("");
    let head = head
        .split(", a feature of AI Juggler")
        .next()
        .unwrap_or(head);
    let head = head.strip_prefix("Every one of your ").unwrap_or(head);
    head.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && content(w, &[]))
        .map(singular)
        .collect()
}

/// `given`'s lines with a feature node's fact lines (indented under its
/// head, [`crate::features::bot::features::NODE_FACT`]) joined back to
/// their head by "; ", so each node reads as one line here.
fn with_fact_lines(given: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let given = super::listing::flat(given);
    for raw in given.lines() {
        match (raw.strip_prefix("  - "), out.last_mut()) {
            (Some(fact), Some(head)) => {
                head.push_str(if head.ends_with(':') { " " } else { "; " });
                head.push_str(fact.trim());
            }
            _ => out.push(raw.to_owned()),
        }
    }
    out
}

/// Every figure our read-by-code lines give, with its label.
fn ours(given: &str) -> Vec<Key> {
    let nouns = card_nouns(given);
    let mut keys = Vec::new();
    for line in with_fact_lines(given).iter().map(|l| l.trim()) {
        let Some(line) = line.strip_prefix("- ") else {
            continue;
        };
        let Some(at) = line.find("(read by code") else {
            continue;
        };
        let rest = &line[at..];
        let body = rest.find("):").map_or_else(
            || rest.find(')').map_or("", |e| &rest[e + 1..]),
            |e| &rest[e + 2..],
        );
        let mut subject = head_of(line);
        let mut found: Vec<(String, u64, String)> = Vec::new();
        for clause in clauses(body, false) {
            let text = said(&clause);
            for (i, tok) in clause.iter().enumerate() {
                let Tok::Num(n, _) = tok else { continue };
                if of_a_whole(&clause, i) || a_measure(&clause, i) {
                    continue;
                }
                // "Label: N": the label before the colon.
                if i > 0 && clause[i - 1] == Tok::Colon {
                    let mut label: Vec<String> = clause[..i - 1]
                        .iter()
                        .rev()
                        .map_while(|t| t.word().map(str::to_owned))
                        .collect();
                    label.reverse();
                    // A place is no label ("on the Processes page: 7").
                    let place = label
                        .first()
                        .is_some_and(|w| PLACES.contains(&w.to_lowercase().as_str()));
                    let label = &label[label.len().saturating_sub(LABEL)..];
                    for gram in grams(label, &nouns).into_iter().filter(|_| !place) {
                        found.push((gram, *n, text.clone()));
                    }
                }
                // "N noun words": the words after it, its noun the thing.
                let mut words = after(&clause, i);
                if let Some(first) = words.first()
                    && nouns.contains(&singular(first))
                {
                    subject.push(singular(first));
                    words.remove(0);
                }
                for gram in grams(&words, &nouns) {
                    found.push((gram, *n, text.clone()));
                }
            }
        }
        keys.extend(found.into_iter().map(|(gram, n, clause)| Key {
            gram,
            n,
            subject: subject.clone(),
            clause,
        }));
    }
    keys
}

/// The first figure `text` says that our read-by-code lines in `given`
/// give otherwise: a number whose next words say one of our labels, in a
/// sentence naming the thing that line is about, where no such line
/// gives that number for that label.
pub(super) fn contradicted(text: &str, given: &str) -> Option<Figure> {
    let keys = ours(given);
    if keys.is_empty() {
        return None;
    }
    for clause in clauses(
        &crate::features::bot::agent::counted::without_list_marks(text),
        true,
    ) {
        let named: Vec<String> = clause.iter().filter_map(Tok::word).map(singular).collect();
        for (i, tok) in clause.iter().enumerate() {
            let Tok::Num(n, as_said) = tok else { continue };
            if of_a_whole(&clause, i) || a_measure(&clause, i) {
                continue;
            }
            let window = after(&clause, i);
            let mut said_grams: Vec<String> = window.iter().map(|w| w.to_lowercase()).collect();
            said_grams.extend(
                window
                    .windows(2)
                    .map(|p| format!("{} {}", p[0], p[1]).to_lowercase()),
            );
            for gram in &said_grams {
                let of: Vec<&Key> = keys
                    .iter()
                    .filter(|k| &k.gram == gram && k.subject.iter().any(|s| named.contains(s)))
                    .collect();
                if let Some(first) = of.first()
                    && !of.iter().any(|k| k.n == *n)
                {
                    return Some(Figure {
                        said: format!("{as_said} {}", window.join(" ")),
                        line: first.clause.clone(),
                    });
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{Figure, contradicted};

    const CARD: &str = "accounts 4 \u{b7} apps 4 \u{b7} projects 2 \u{b7} sessions 2 (2 open)\ntasks 3 (2 blocked) \u{b7} pools 5 \u{b7} watches 0 \u{b7} reminders 0\nmoves 2 \u{b7} processes 12 \u{b7} macs 0 \u{b7} subagents 2\nports 2 \u{b7} signins 1 \u{b7} notifications 9 \u{b7} caps 2";

    /// Run 8's 165 and 168: the alerts line, word for word.
    const ALERTS: &str = "- Alerts and the notification centre, a feature of AI Juggler, now (read by code, why: the question says \u{201c}unread\u{201d}): Needing you now: 0 (2 unread, 0 snoozed, 0 muted); Alerts and the notification centre is changed in the notification centre (the bell), where an item is snoozed or muted; Not inside quiet hours now; Earlier notifications kept: 8; The latest: \u{201c}Pull request 8 in acme/web-app is closed\u{201d}, 2:01 AM today; AI Juggler's own notices: none now; This Mac: Plenty of room; Usage warnings needing you: 1; Cleanup alerts: 0.\n- Every one of your notifications (read by code, complete: 9): \u{201c}Pull request 8 in acme/web-app is closed\u{201d}, \u{201c}team-a is almost out of room\u{201d}; and 7 more";

    /// Run 8's 171: the backups line, word for word.
    const BACKUPS: &str = "- From the guide, \u{201c}Moves\u{201d} \u{203a} Backups and how long they're kept (general, a fact here about this user wins): Keep move backups for (Settings \u{203a} Desktop apps \u{203a} Moves): 1 day, 7 days (the default), 30 days or Until you delete them.\n- Backups, a feature of AI Juggler, now (read by code, why: the question says \u{201c}backups\u{201d}): A backup to a file is made with Back up now, whenever you choose; Backups is changed in Settings \u{203a} Advanced; Move backups kept (Undo works from them): 2, taking 3 MB in all; Of those 2, made more than a day ago: 1, taking 1 MB of the 3 MB; How long they're kept: Settings \u{203a} Desktop apps \u{203a} Moves.";

    /// Run 8's 177: the cleanup line and the processes listing.
    const PROCESSES: &str = "- Automatic cleanup, a feature of AI Juggler, now (read by code, why: the question says \u{201c}clean\u{201d}): No app has an automatic cleanup rule on (each is off until you turn it on), so nothing is stopped by itself; Automatic cleanup is changed on the Processes page, under Automatic cleanup, for each app; Left behind: 6 processes; Didn't stop when asked: 1 process; To clean up in all, on the Processes page: 7 of your 12 processes; Automatic cleanup: off (no Account's settings turn it on); Stops waiting for you to decide on them: 0; Cleanup alerts: 0.\n- Every one of your processes (read by code, complete: 12): \u{201c}cargo test \u{b7} left behind\u{201d}, \u{201c}claude \u{b7} running\u{201d}; no other processes; 7 to clean up: 6 left behind, 1 didn't stop";

    fn given(line: &str) -> String {
        format!("{CARD}\n\nWhat AI Juggler connects to this question:\n{line}\n")
    }

    /// Run 8's own drafts are held to our lines, each quoting the clause.
    #[test]
    fn run_8_figures_are_held_to_our_lines() {
        let unread = contradicted("You have 0 unread notifications.", &given(ALERTS)).unwrap();
        assert_eq!(unread.line, "2 unread");
        // Bot v3 step 9: number words are counts too.
        assert_eq!(
            contradicted("You have three unread notifications.", &given(ALERTS)).map(|f| f.line),
            Some("2 unread".to_owned())
        );
        assert_eq!(
            contradicted("You have two unread notifications.", &given(ALERTS)),
            None
        );
        assert_eq!(
            contradicted("You have no unread notifications.", &given(ALERTS)).map(|f| f.line),
            Some("2 unread".to_owned())
        );
        let older = contradicted(
            "I have 2 backups older than a day: one taking 1 MB of the 3 MB total.",
            &given(BACKUPS),
        )
        .unwrap();
        assert_eq!(older.line, "made more than a day ago: 1");
        let behind = contradicted(
            "I see 12 processes left behind, with 7 needing cleanup: 6 left behind, 1 didn't stop. You can clean them by choosing \"Clean up\" on the Processes page or pressing \u{2318}\u{21e7}C.",
            &given(PROCESSES),
        )
        .unwrap();
        assert_eq!(
            behind,
            Figure {
                said: "12 processes left behind".to_owned(),
                line: "Left behind: 6 processes".to_owned(),
            }
        );
    }

    /// The right answers, worded otherwise, stand.
    #[test]
    fn right_figures_worded_otherwise_stand() {
        for (text, line) in [
            ("You have 2 unread notifications.", ALERTS),
            (
                "2 of your notifications are unread, and none needs you now.",
                ALERTS,
            ),
            ("You have 9 notifications; 2 are unread.", ALERTS),
            ("Nothing needs you now: 0 notifications, 2 unread.", ALERTS),
            (
                "You have 8 earlier notifications kept and 1 usage warning needing you.",
                ALERTS,
            ),
            (
                "Yes: 1 of your 2 backups was made more than a day ago.",
                BACKUPS,
            ),
            (
                "1 backup is older than a day, taking 1 MB of the 3 MB.",
                BACKUPS,
            ),
            (
                "You have 2 move backups, taking 3 MB in all; 1 is older than a day.",
                BACKUPS,
            ),
            (
                "Of your 12 processes, 6 are left behind and 1 didn't stop.",
                PROCESSES,
            ),
            (
                "6 processes are left behind and 1 didn't stop: 7 to clean up.",
                PROCESSES,
            ),
            (
                "You have 12 processes on the Processes page; 7 need cleaning up.",
                PROCESSES,
            ),
            (
                "I can't clean them up yet: choose Clean up on the Processes page.",
                PROCESSES,
            ),
        ] {
            assert_eq!(contradicted(text, &given(line)), None, "{text}");
        }
        // Another thing than the line's: never held to it.
        assert_eq!(
            contradicted("1 session is waiting for you to decide.", &given(PROCESSES)),
            None
        );
        // The guide's general lines are no figures of the user's.
        assert_eq!(
            contradicted("Backups are kept for 30 days by default.", &given(BACKUPS)),
            None
        );
    }
}
