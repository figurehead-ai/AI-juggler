//! A report's own check (ADR-0042 §5.2), after each sentence passed Bot's
//! answer check (ADR-0040 §2.6, inside the run). A sentence that fails one
//! of these rules is dropped: never shown, never rewritten by code. The
//! report is not posted when no sentence passes, when more than half were
//! dropped, or when the emphasis the user asked for isn't held (§5.3).
//!
//! 1. **Cited** (§5.1): a sentence with no records is refused.
//! 2. **Scope:** every cited record is inside the stated scope.
//! 3. **Counts by code:** a number in a sentence equals the records it
//!    cites, all or of one kind.
//! 4. **Time words** fall within the report's window.
//! 5. **No acting or promising:** nothing says Bot, AI Juggler or anyone
//!    did or will do something for the user.
//! 6. **No secrets:** the D-14 pass leaves the text unchanged.

use jiff::tz::TimeZone;
use juggler_core::storage::memory::SecretScan;

use crate::features::ai::tools::Row;
use crate::features::bot::dto::{BotRowKind, BotState};

/// One sentence with the records it cites.
#[derive(Clone, Debug, PartialEq)]
pub struct Sentence {
    /// The words.
    pub text: String,
    /// The records it rests on.
    pub rows: Vec<Row>,
}

/// The stated scope (report preferences `scope_only` and `scope_skip`):
/// ids of projects, Apps, Accounts, pools or sessions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scope {
    /// Only these (empty: everything).
    pub only: Vec<String>,
    /// Never these.
    pub skip: Vec<String>,
}

impl Scope {
    /// The ids a row stands for: its own, its project's, its pool's, its
    /// App's.
    fn ids(row: &Row) -> impl Iterator<Item = &str> {
        std::iter::once(row.id.as_str())
            .chain(row.project_id.as_deref())
            .chain(row.pool_id.as_deref())
            .chain(row.app_id.as_deref())
    }

    /// `row` is inside the scope.
    #[must_use]
    pub fn holds(&self, row: &Row) -> bool {
        let named = |list: &[String]| Self::ids(row).any(|id| list.iter().any(|s| s == id));
        (self.only.is_empty() || named(&self.only)) && !named(&self.skip)
    }
}

/// Why a sentence was dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dropped {
    /// It cites nothing.
    NoRefs,
    /// A cited record is outside the scope.
    Scope,
    /// A number isn't the records' count.
    Count,
    /// A time word is outside the window.
    Time,
    /// It says someone did or will do something for the user.
    Acting,
    /// It holds a secret.
    Secret,
}

impl Dropped {
    /// Its code, for the AI log.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NoRefs => "no_refs",
            Self::Scope => "scope",
            Self::Count => "count",
            Self::Time => "time",
            Self::Acting => "acting",
            Self::Secret => "secret",
        }
    }

    /// What the writer is told before its one retry (plain words, D-149).
    #[must_use]
    pub const fn told(self) -> &'static str {
        match self {
            Self::NoRefs => "Every sentence must cite the records it rests on.",
            Self::Scope => {
                "Say nothing about records outside what the user asked reports to cover."
            }
            Self::Count => "A number must be the count of the records the sentence cites.",
            Self::Time => "Time words must fall inside the report's window.",
            Self::Acting => {
                "Say only what happened; never that anyone did or will do something for the user."
            }
            Self::Secret => "Leave out anything that looks like a secret.",
        }
    }
}

/// What the check reads.
pub struct Rules<'a> {
    /// The window, epoch ms.
    pub window: (i64, i64),
    /// The user's zone.
    pub zone: &'a TimeZone,
    /// The stated scope.
    pub scope: &'a Scope,
    /// "More on failures" is stated and the window holds a failure that
    /// the needs lines don't carry: the first sentence must.
    pub failure_first: bool,
    /// The D-14 pass.
    pub secrets: &'a dyn SecretScan,
}

/// The report's verdict.
#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    /// The sentences shown.
    pub kept: Vec<Sentence>,
    /// The ones dropped, by place, with why.
    pub dropped: Vec<(usize, Dropped)>,
    /// The report may be posted.
    pub posted: bool,
    /// The emphasis the user asked for wasn't held.
    pub emphasis_missed: bool,
}

impl Verdict {
    /// What the writer is told before its retry: each reason once.
    #[must_use]
    pub fn told(&self) -> String {
        let mut reasons: Vec<&str> = Vec::new();
        for (_, why) in &self.dropped {
            if !reasons.contains(&why.told()) {
                reasons.push(why.told());
            }
        }
        if self.emphasis_missed {
            reasons.push("The user asked for failures first: open with the failure.");
        }
        if reasons.is_empty() {
            reasons.push("Write at least one sentence citing the records.");
        }
        reasons.join(" ")
    }
}

/// Checks every sentence, then the report as a whole (§5.3).
#[must_use]
pub fn check(sentences: &[Sentence], rules: &Rules<'_>) -> Verdict {
    let mut kept = Vec::new();
    let mut dropped = Vec::new();
    for (i, sentence) in sentences.iter().enumerate() {
        match sentence_ok(sentence, rules) {
            Ok(()) => kept.push(sentence.clone()),
            Err(why) => dropped.push((i, why)),
        }
    }
    let emphasis_missed = rules.failure_first
        && !kept
            .first()
            .is_some_and(|first| first.rows.iter().any(failed));
    let posted = !kept.is_empty() && dropped.len() * 2 <= sentences.len() && !emphasis_missed;
    Verdict {
        kept,
        dropped,
        posted,
        emphasis_missed,
    }
}

/// A record that failed or stopped.
fn failed(row: &Row) -> bool {
    matches!(
        row.state,
        Some(BotState::Failed | BotState::Stuck | BotState::Limit)
    )
}

/// One sentence against §5.2's rules.
///
/// # Errors
///
/// The first rule it breaks.
pub fn sentence_ok(sentence: &Sentence, rules: &Rules<'_>) -> Result<(), Dropped> {
    if sentence.rows.is_empty() {
        return Err(Dropped::NoRefs);
    }
    if !sentence.rows.iter().all(|row| rules.scope.holds(row)) {
        return Err(Dropped::Scope);
    }
    if !counts_hold(sentence) {
        return Err(Dropped::Count);
    }
    if !times_hold(&sentence.text, rules) {
        return Err(Dropped::Time);
    }
    if acts_or_promises(&sentence.text) {
        return Err(Dropped::Acting);
    }
    if rules.secrets.finds_secret(&sentence.text)
        || rules.secrets.mask(&sentence.text) != sentence.text
    {
        return Err(Dropped::Secret);
    }
    Ok(())
}

const NUMBER_WORDS: [&str; 13] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    "eleven", "twelve",
];

/// The numbers the sentence states (its records' names taken out first,
/// so "Account 2" isn't a count; clock times and percents aren't counts).
fn numbers(sentence: &Sentence) -> Vec<usize> {
    let mut text = sentence.text.to_lowercase();
    for row in &sentence.rows {
        let name = row.title.to_lowercase();
        if !name.is_empty() {
            text = text.replace(&name, " ");
        }
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut out = Vec::new();
    for (i, raw) in words.iter().enumerate() {
        if raw.contains(':') || raw.contains('%') {
            continue;
        }
        let word = raw.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        let next = words
            .get(i + 1)
            .map(|w| w.trim_matches(|c: char| !c.is_ascii_alphanumeric()))
            .unwrap_or_default();
        if matches!(next, "am" | "pm" | "percent" | "%") {
            continue;
        }
        if let Ok(n) = word.parse::<usize>() {
            out.push(n);
        } else if let Some(n) = NUMBER_WORDS.iter().position(|w| *w == word) {
            // "one of" and "no one" aren't counts of the records.
            if !(n == 1 && matches!(next, "of" | "more" | "another")) {
                out.push(n);
            }
        }
    }
    out
}

fn counts_hold(sentence: &Sentence) -> bool {
    let all = sentence.rows.len();
    let of_kind = |kind: BotRowKind| sentence.rows.iter().filter(|r| r.kind == kind).count();
    numbers(sentence).into_iter().all(|n| {
        n == all
            || [
                BotRowKind::Session,
                BotRowKind::Task,
                BotRowKind::Account,
                BotRowKind::Pool,
            ]
            .into_iter()
            .any(|kind| of_kind(kind) == n && n > 0)
    })
}

/// The local spans the time words name, as `(start, end)` epoch ms, read
/// against the window's end's day; none without a time word.
fn spans(text: &str, rules: &Rules<'_>) -> Vec<(i64, i64)> {
    const HOUR: i64 = 3_600_000;
    let lower = text.to_lowercase();
    let day = crate::features::digest::clock::day_start(rules.window.1, rules.zone);
    let mut out = Vec::new();
    let named: [(&str, i64, i64); 7] = [
        ("this morning", 5, 12),
        ("this afternoon", 12, 17),
        ("this evening", 17, 24),
        ("tonight", 17, 24),
        ("today", 0, 24),
        ("yesterday", -24, 0),
        ("last night", -2, 7),
    ];
    for (words, from, until) in named {
        if lower.contains(words) {
            out.push((day + from * HOUR, day + until * HOUR));
        }
    }
    // "since 1 PM", "since 9 am", "since 13:00".
    let mut rest = lower.as_str();
    while let Some(at) = rest.find("since ") {
        rest = &rest[at + 6..];
        let mut words = rest.split_whitespace();
        let Some(first) = words.next() else { break };
        let first = first.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != ':');
        let (hour, minute) = first.split_once(':').map_or((first, "0"), |(h, m)| (h, m));
        let (Ok(mut hour), Ok(minute)) = (hour.parse::<i64>(), minute.parse::<i64>()) else {
            continue;
        };
        match words
            .next()
            .map(|w| w.trim_matches(|c: char| !c.is_ascii_alphabetic()))
        {
            Some("pm") if hour < 12 => hour += 12,
            Some("am") if hour == 12 => hour = 0,
            _ => {}
        }
        let at = day + hour * HOUR + minute * 60_000;
        out.push((at, at));
    }
    out
}

fn times_hold(text: &str, rules: &Rules<'_>) -> bool {
    let (start, end) = rules.window;
    spans(text, rules)
        .into_iter()
        .all(|(from, until)| from <= end && until >= start)
}

/// ADR-0034 §7.2 step 6's stems: someone did or will do something for the
/// user.
const ACTING: [&str; 22] = [
    "i will",
    "i'll",
    "i've",
    "i have ",
    "i fixed",
    "i restarted",
    "i stopped",
    "i started",
    "i sent",
    "i asked",
    "i can ",
    "i'm going to",
    "i am going to",
    "let me",
    "we will",
    "we'll",
    "bot will",
    "bot has",
    "ai juggler will",
    "ai juggler has",
    "will be fixed",
    "will fix",
];

fn acts_or_promises(text: &str) -> bool {
    let lower = format!(" {}", text.to_lowercase().replace('\u{2019}', "'"));
    ACTING
        .iter()
        .any(|stem| lower.contains(&format!(" {stem}")))
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
