//! A report's own check (ADR-0042 §5.2), after each sentence passed Bot's
//! answer check (ADR-0040 §2.6, inside the run). A sentence that fails one
//! of these rules is dropped: never shown, never rewritten by code. The
//! report is not posted when no sentence passes, when more than half were
//! dropped, or when the emphasis the user asked for isn't held (§5.3).
//!
//! 1. **Cited** (§5.1): a sentence with no records is refused.
//! 2. **Scope:** every cited record is inside the stated scope.
//! 3. **Counts by code:** a number in a sentence equals the records it
//!    cites, all or of one kind, or is one its cited records' facts hold
//!    (tests passed, turns, files).
//! 4. **Time words** fall within the report's window.
//! 5. **No acting or promising:** nothing says Bot, AI Juggler or anyone
//!    did or will do something for the user.
//! 6. **No secrets:** the D-14 pass leaves the text unchanged.
//! 7. **Claims** (amended 2026-12-03, single-shot route): every outcome
//!    word ("finished", "failed", "closed", ...) and quoted name is a
//!    cited record's, every number one its facts hold, and no sentence
//!    cites a record that only went on working. Amended 2026-12-04: a
//!    cited session that needs the user now (failed, asks, at its limit,
//!    stuck) is named in that state, never told as progress alone, and a
//!    sentence never lists the line's facts as labels ("tests: …").
//! 8. **Whole sentences** (0.5.7, found on Dev): a sentence that breaks
//!    off ("… is waiting on you with a question —.", "… finished, .")
//!    or holds an empty quotation is dropped.
//! 9. **Measured figures** (0.5.9, briefings §5 and §8): a percent is a
//!    measured progress figure's (rounded) or a cited record's room left;
//!    "12 of 14" may be a project's measured tasks or plan steps, and a
//!    sentence that states one may say its work is done or finished.
//! 10. **Structural, in any language** (AJ-E3878, 0.5.9): a sentence is
//!     kept for what it holds, never for the language it is in. Every cite
//!     resolves to one of the window's records with something to tell
//!     (news, a need, its Account low, or work in the window: turns ended
//!     or its agent's progress note); every number is a cited record's
//!     fact or a measured figure (English and German number words, "of"
//!     and "von", "%", "percent" and "Prozent"); every quoted name (“…”,
//!     „…“) and every record name it says outright is a cited record's;
//!     it holds no command line and no order Bot's guard reads. An act is
//!     a tool call in the run's log, refused where the call is made (the
//!     briefer). Rule 7's outcome words are English: a false one is still
//!     dropped, but no sentence is dropped for having none, and its
//!     need-state rule holds for an English reader only (another reader's
//!     need is drawn by code's needs line and the group's verdict).
//! 11. **A fact in every sentence** (AJ-E3878, 0.5.10: "“shop-api” is
//!     moving, and the fact that it is described as moving shows it is
//!     progressing." was posted): a sentence that tells nothing its cited
//!     records, their agents' notes or the project's docs hold, beyond
//!     names and its verdict, is dropped ([`super::facts`]). Such a drop
//!     is no fault of the report's facts, so it never counts toward
//!     "more than half dropped": the group keeps its verdict and link.

use jiff::tz::TimeZone;
use juggler_core::storage::memory::SecretScan;

use crate::features::ai::tools::Row;
use crate::features::bot::agent::judged::grammar::{EN_TWO_TO_TWELVE, joined};
use crate::features::bot::dto::{BotLang, BotRowKind, BotState};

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
    /// An outcome, name or number its cited records' facts don't hold.
    Claim,
    /// It breaks off before its end, or quotes nothing.
    Broken,
    /// It tells no fact: only names, its verdict and words about itself.
    Empty,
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
            Self::Claim => "claim",
            Self::Broken => "broken",
            Self::Empty => "empty",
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
            Self::Claim => {
                "Say only what each record's line holds: its own outcome, names and numbers; put quotation marks only around a name or its question as written."
            }
            Self::Broken => {
                "End every sentence cleanly: no dash, comma or colon before its full stop."
            }
            Self::Empty => {
                "Every sentence must tell a fact from the facts given: what a session did, what its agent's own words or note say, or what the project's docs say it is for; never only that it is moving or how it stands."
            }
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
    /// The window's outcomes the sentences may cite (§1, amended): their
    /// words, names and numbers are what a sentence may say. Empty: the
    /// agent loop's route, checked by Bot's answer check instead.
    pub outcomes: &'a [super::outcome::Outcome],
    /// The needs lines the report leads with: a sentence may count them
    /// ("while 2 need you").
    pub needs: usize,
    /// The window's measured progress figures, `(done, total)` (briefings
    /// §5): the only figures a sentence may give beyond its records'.
    pub measured: &'a [(u32, u32)],
    /// AJ-E3878: the reader's language, resolved once per report
    /// ([`super::reader`]): rule 7's need-state words hold for English.
    pub lang: BotLang,
    /// Rule 11 (0.5.10): the window's facts a sentence must tell one of;
    /// none skips the rule (a check of code's own lines alone).
    pub facts: Option<&'a super::facts::Facts>,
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
    /// Sentences replaced by their draft lines (D-172).
    pub fell_back: usize,
    /// Why each of them failed (NA1: the log showed `fell_back: 1` with no
    /// reason, the second check having dropped nothing).
    pub fell_back_codes: Vec<&'static str>,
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
    // Rule 11: an empty sentence is no fault of the facts.
    let faults = dropped
        .iter()
        .filter(|(_, why)| *why != Dropped::Empty)
        .count();
    let posted = !kept.is_empty() && faults * 2 <= sentences.len() && !emphasis_missed;
    Verdict {
        kept,
        dropped,
        posted,
        emphasis_missed,
        fell_back: 0,
        fell_back_codes: Vec::new(),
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
    if broken(&sentence.text) {
        return Err(Dropped::Broken);
    }
    if !sentence.rows.iter().all(|row| rules.scope.holds(row)) {
        return Err(Dropped::Scope);
    }
    if !rules.outcomes.is_empty() && !claims_hold(sentence, rules) {
        return Err(Dropped::Claim);
    }
    if !counts_hold(sentence, rules.outcomes, rules.needs, rules.measured)
        || !percents_hold(sentence, rules.outcomes, rules.measured)
    {
        return Err(Dropped::Count);
    }
    if !times_hold(&without_names(sentence, rules), rules) {
        return Err(Dropped::Time);
    }
    if acts_or_promises(&sentence.text) || orders(&sentence.text) {
        return Err(Dropped::Acting);
    }
    if rules.secrets.finds_secret(&sentence.text)
        || rules.secrets.mask(&sentence.text) != sentence.text
    {
        return Err(Dropped::Secret);
    }
    if let Some(facts) = rules.facts
        && !facts.says(&sentence.text, &sentence.rows, rules.lang)
    {
        return Err(Dropped::Empty);
    }
    Ok(())
}

/// The sentence breaks off before its end ("… a question —.", "… done,
/// .", "… for:"), has a space before its stop, or quotes nothing (“”).
#[must_use]
pub fn broken(text: &str) -> bool {
    let text = text.trim();
    let body = text.trim_end_matches(['.', '!', '?', '\u{2026}']);
    let body_trimmed = body.trim_end();
    // A quotation left open is a dangling one (“ opens in English, closes
    // in German: „…“).
    let dangling = body_trimmed
        .ends_with(['\u{2014}', '\u{2013}', '-', ',', ';', ':', '"', '(', '/'])
        || super::outcome::split_quotes(text).2;
    let spaced = body.len() < text.len() && body_trimmed.len() < body.len();
    let empty_quote = [
        "\u{201c}\u{201d}",
        "\u{201c} \u{201d}",
        "\u{201e}\u{201c}",
        "\u{201e} \u{201c}",
        "\"\"",
    ]
    .iter()
    .any(|q| text.contains(q));
    body_trimmed.is_empty() || dangling || spaced || empty_quote
}

/// Number words and the numbers they say, English and German (AJ-E3878:
/// a German count is a count too; "ein" and "eine" are German's article
/// as much as its one, so they aren't read).
const NUMBER_WORDS: [(&str, u32); 25] = joined::<13, 12, 25>(
    joined::<2, 11, 13>([("zero", 0), ("one", 1)], EN_TWO_TO_TWELVE),
    GERMAN_NUMBER_WORDS,
);

/// German number words, one to twelve.
const GERMAN_NUMBER_WORDS: [(&str, u32); 12] = [
    ("eins", 1),
    ("zwei", 2),
    ("drei", 3),
    ("vier", 4),
    ("f\u{fc}nf", 5),
    ("sechs", 6),
    ("sieben", 7),
    ("acht", 8),
    ("neun", 9),
    ("zehn", 10),
    ("elf", 11),
    ("zw\u{f6}lf", 12),
];

/// The number a number word says.
fn number_word(word: &str) -> Option<u32> {
    NUMBER_WORDS
        .iter()
        .find(|(w, _)| *w == word)
        .map(|(_, n)| *n)
}

/// A word that makes the number before it a time or a percent, not a
/// count. German sets its percent sign apart and may close a bracket on
/// it ("(86 %)").
fn not_a_count(next_raw: &str, next: &str) -> bool {
    next_raw.starts_with('%') || matches!(next, "am" | "pm" | "percent" | "prozent" | "uhr")
}

/// The numbers the sentence states (its records' names taken out first,
/// so "Account 2" isn't a count; clock times and percents aren't counts).
fn numbers(sentence: &Sentence) -> Vec<usize> {
    // Quoted names aren't counts ("“Account 2”").
    let mut text = unquoted(&sentence.text);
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
        let next_raw = words.get(i + 1).copied().unwrap_or_default();
        let next = next_raw.trim_matches(|c: char| !c.is_alphanumeric());
        if not_a_count(next_raw, next) {
            continue;
        }
        let word_any = raw.trim_matches(|c: char| !c.is_alphanumeric());
        if let Ok(n) = word.parse::<usize>() {
            out.push(n);
        } else if let Some(n) = number_word(word_any).and_then(|n| usize::try_from(n).ok()) {
            // "one of" and "no one" aren't counts of the records.
            if !(n == 1 && matches!(next, "of" | "more" | "another")) {
                out.push(n);
            }
        }
    }
    out
}

/// The sentence in lower case with its quoted names taken out (a name is
/// the user's words, never the sentence's: "“Account 2”", "“Fix the
/// recording bug”", German's „calendar-sync“).
pub(super) fn unquoted(text: &str) -> String {
    super::outcome::split_quotes(text).0.to_lowercase()
}

/// The facts' labels, as a sentence that lists them would hold them.
const LABELS: [&str; 10] = [
    "session:",
    "project:",
    "outcome:",
    "tests:",
    "files changed:",
    "account:",
    "since:",
    "of them:",
    "{",
    // A name in straight quotes escapes the names rule.
    "\"",
];

/// The cited records' outcomes.
fn cited<'o>(
    sentence: &Sentence,
    outcomes: &'o [super::outcome::Outcome],
) -> Vec<&'o super::outcome::Outcome> {
    outcomes
        .iter()
        .filter(|o| sentence.rows.iter().any(|r| r.id == o.id))
        .collect()
}

/// §5.2 (amended; structural since AJ-E3878): every cite is one of the
/// window's records with something to tell, every quoted name and every
/// record name said outright is a cited record's, and every English
/// outcome word it says is held by a cited record.
fn claims_hold(sentence: &Sentence, rules: &Rules<'_>) -> bool {
    let (outcomes, needs, measured) = (rules.outcomes, rules.needs, rules.measured);
    let cited = cited(sentence, outcomes);
    // Every cited record is one of the window's with something to tell:
    // news, a need, its Account low, or (AJ-E3878) work in the window,
    // turns ended or its agent's progress note.
    if cited.len() != sentence.rows.len() || !cited.iter().all(|o| o.citable() || o.moved()) {
        return false;
    }
    let plain = unquoted(&sentence.text);
    // A sentence says something beyond its names and numbers, in any
    // language; nor the prompt's own words ("(records 1, 2)").
    let beyond = plain
        .split(|c: char| !c.is_alphabetic())
        .any(|w| !w.is_empty() && number_word(w).is_none());
    if !beyond || sentence.text.contains(';') || plain.contains("record") {
        return false;
    }
    // Nor the facts as labels ("outcome: finished").
    if LABELS.iter().any(|label| plain.contains(label)) {
        return false;
    }
    // A session that needs the user is named in its state: English words,
    // so for an English reader (another reader's need is drawn by code's
    // needs line and the group's verdict).
    if rules.lang == BotLang::En
        && !cited
            .iter()
            .all(|o| super::outcome::names_state(&sentence.text, &o.state))
    {
        return false;
    }
    // A measured figure stated in the sentence holds "done" or "finished"
    // for the work it counts ("12 of its 14 tasks are finished").
    let states_measure = stated_parts(&sentence.text)
        .into_iter()
        .any(|pair| measured.contains(&pair))
        || stated_percents(&sentence.text)
            .into_iter()
            .flatten()
            .any(|n| measured.iter().any(|m| super::groups::percent_of(*m) == n));
    // "Needs you" is held by a cited need or the report's needs lines
    // (2026-12-04: Apple's model wrote "and 1 still needs you" when
    // nothing did). An English outcome word the cited records don't hold
    // is dropped; a sentence with none is judged by the rest.
    let claims_ok = super::outcome::claims(&sentence.text)
        .into_iter()
        .all(|claim| {
            cited.iter().any(|o| o.holds(claim))
                || (claim == super::outcome::Claim::Needs && needs > 0)
                || (claim == super::outcome::Claim::Finished && states_measure)
        });
    let of_cited = |name: &str| {
        cited.iter().any(|o| {
            o.name == name
                || o.project.as_deref() == Some(name)
                || o.account.as_deref() == Some(name)
        })
    };
    // A quote is a cited record's name, or (0.5.9, the report-day gate:
    // "“calendar-sync” asks: “Should I switch …?”" was dropped) words of
    // a cited record's own question as its line holds them.
    let of_question = |quote: &str| {
        let quote = quote.trim().trim_end_matches(['.', ',', ';', ':']);
        quote.chars().filter(|c| c.is_alphabetic()).count() >= 3
            && cited.iter().any(|o| {
                o.asked
                    .as_deref()
                    .is_some_and(|asked| asked.contains(quote))
            })
    };
    let names_ok = super::outcome::quoted(&sentence.text)
        .iter()
        .all(|name| of_cited(name.trim()) || of_question(name));
    // A record's name said outright is a cited one's (a name with a mark
    // of its own, "tidewater-admin", "Account 2": a plain word may be a
    // word of the sentence's).
    let said_ok = outcomes
        .iter()
        .flat_map(|o| [Some(&o.name), o.project.as_ref(), o.account.as_ref()])
        .flatten()
        .filter(|name| marked_name(name))
        .all(|name| of_cited(name) || !says_name(&plain, &name.to_lowercase()));
    claims_ok && names_ok && said_ok
}

/// A name with a mark of its own (a hyphen, a digit, a dot, an
/// underscore or a slash), so a sentence's own words are never read as it.
fn marked_name(name: &str) -> bool {
    name.chars().count() >= 3
        && name.chars().any(char::is_alphabetic)
        && name
            .chars()
            .any(|c| c.is_ascii_digit() || matches!(c, '-' | '_' | '.' | '/'))
}

/// `plain` (lower case) says `name` (lower case) as a whole word.
fn says_name(plain: &str, name: &str) -> bool {
    let joins = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || matches!(c, '-' | '_'));
    plain.match_indices(name).any(|(at, _)| {
        !joins(plain[..at].chars().next_back()) && !joins(plain[at + name.len()..].chars().next())
    })
}

/// A part of a whole ("3 of 151 tests") is one a cited record's facts
/// hold: its failing tests of all it ran (2026-12-04: Apple's model wrote
/// "1 of 3 sessions still needs your help" from "3 need you", each number
/// true, the pair not).
fn parts_hold(
    sentence: &Sentence,
    of: &[&super::outcome::Outcome],
    measured: &[(u32, u32)],
) -> bool {
    stated_parts(&sentence.text)
        .into_iter()
        .all(|(part, whole)| {
            measured.contains(&(part, whole))
                || of.iter().any(|o| {
                    o.failed == Some(part)
                        && o.passed.map_or(Some(part), |p| Some(p + part)) == Some(whole)
                })
        })
}

/// The parts of a whole a sentence states ("3 of 151", "12 of its 14"),
/// outside its quoted names.
pub(super) fn stated_parts(text: &str) -> Vec<(u32, u32)> {
    let value = |w: &str| {
        let w = w.trim_matches(|c: char| !c.is_alphanumeric());
        w.parse::<u32>().ok().or_else(|| number_word(w))
    };
    let text = unquoted(text);
    let words: Vec<&str> = text
        .split_whitespace()
        .filter(|w| {
            !matches!(
                *w,
                "its" | "the" | "their" | "seinen" | "seiner" | "ihren" | "ihrer" | "den" | "der"
            )
        })
        .collect();
    words
        .windows(3)
        .filter_map(|w| match (value(w[0]), w[1], value(w[2])) {
            (Some(part), "of" | "von", Some(whole)) => Some((part, whole)),
            _ => None,
        })
        .collect()
}

/// Every percent the sentence gives ("86%", "86 percent") is a measured
/// figure's, rounded, or a cited record's room left (briefings §8: never
/// "about 4%" from nothing).
fn percents_hold(
    sentence: &Sentence,
    outcomes: &[super::outcome::Outcome],
    measured: &[(u32, u32)],
) -> bool {
    let of = cited(sentence, outcomes);
    stated_percents(&sentence.text).into_iter().all(|n| {
        n.is_some_and(|n| {
            measured.iter().any(|m| super::groups::percent_of(*m) == n)
                || of.iter().any(|o| o.runway_left.map(u32::from) == Some(n))
        })
    })
}

/// The percents a sentence gives, outside its quoted names: each its
/// number, or `None` when it isn't one in digits ("ninety percent").
pub(super) fn stated_percents(text: &str) -> Vec<Option<u32>> {
    let text = unquoted(text);
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut out = Vec::new();
    for (i, raw) in words.iter().enumerate() {
        let next = words.get(i + 1).copied().unwrap_or_default();
        let digits = raw.trim_start_matches(|c: char| !c.is_ascii_digit());
        if digits.contains('%') {
            out.push(digits.split('%').next().and_then(|n| n.parse::<u32>().ok()));
        } else if next.starts_with('%')
            || matches!(
                next.trim_matches(|c: char| !c.is_alphanumeric()),
                "percent" | "prozent"
            )
        {
            out.push(
                raw.trim_matches(|c: char| !c.is_ascii_digit())
                    .parse::<u32>()
                    .ok(),
            );
        }
    }
    out
}

fn counts_hold(
    sentence: &Sentence,
    outcomes: &[super::outcome::Outcome],
    needs: usize,
    measured: &[(u32, u32)],
) -> bool {
    let of = cited(sentence, outcomes);
    if !outcomes.is_empty() && !parts_hold(sentence, &of, measured) {
        return false;
    }
    // Row 57: a cited need's own question may give a number ("403").
    let mut facts: Vec<usize> = of
        .iter()
        .flat_map(|o| o.numbers().into_iter().chain(o.asked_numbers()))
        .collect();
    facts.extend(
        measured
            .iter()
            .flat_map(|(d, t)| [*d, *t])
            .filter_map(|n| usize::try_from(n).ok()),
    );
    if !outcomes.is_empty() {
        facts.extend(super::outcome::tallies(&of));
        facts.push(needs);
        facts.retain(|n| *n > 0);
    }
    let all = sentence.rows.len();
    let of_kind = |kind: BotRowKind| sentence.rows.iter().filter(|r| r.kind == kind).count();
    numbers(sentence).into_iter().all(|n| {
        n == all
            || facts.contains(&n)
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
    let named: [(&str, i64, i64); 13] = [
        ("this morning", 5, 12),
        ("this afternoon", 12, 17),
        ("this evening", 17, 24),
        ("tonight", 17, 24),
        ("today", 0, 24),
        ("yesterday", -24, 0),
        ("last night", -2, 7),
        // AJ-E3878: a German reader's report.
        ("heute morgen", 5, 12),
        ("heute nachmittag", 12, 17),
        ("heute abend", 17, 24),
        ("heute", 0, 24),
        ("gestern", -24, 0),
        ("letzte nacht", -2, 7),
    ];
    for (words, from, until) in named {
        if lower.contains(words) {
            out.push((day + from * HOUR, day + until * HOUR));
        }
    }
    // "since 1 PM", "since 9 am", "since 13:00", "seit 17:20".
    let since = lower.replace("seit ", "since ");
    let mut rest = since.as_str();
    while let Some(at) = rest.find("since ") {
        rest = &rest[at + 6..];
        let mut words = rest.split_whitespace();
        let Some(first) = words.next() else { break };
        let first = first.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != ':');
        let (hour, minute) = first.split_once(':').map_or((first, "0"), |(h, m)| (h, m));
        let (Ok(mut hour), Ok(minute)) = (hour.parse::<i64>(), minute.parse::<i64>()) else {
            continue;
        };
        let next = words
            .next()
            .map(|w| w.trim_matches(|c: char| !c.is_ascii_alphabetic()));
        // 0.5.10 (AJ-E3885): "since 1 Dec" is a date, a span from then to
        // now (a remembered pattern's start), never an hour of the day.
        if next.is_some_and(|w| MONTHS.iter().any(|m| w.starts_with(m))) {
            continue;
        }
        match next {
            Some("pm") if hour < 12 => hour += 12,
            Some("am") if hour == 12 => hour = 0,
            _ => {}
        }
        let at = day + hour * HOUR + minute * 60_000;
        out.push((at, at));
    }
    out
}

/// The sentence without its cited records' own names: an untitled
/// session is named by when it started ("shop · started 11:34 PM", D-96),
/// and that is its name, not a time the sentence claims (NA1, the night-
/// away lab: every sentence naming a session started before the window
/// was dropped, code's own line too, and a failed session went untold).
fn without_names(sentence: &Sentence, rules: &Rules<'_>) -> String {
    let names = cited(sentence, rules.outcomes)
        .into_iter()
        .map(|o| o.name.as_str())
        .chain(sentence.rows.iter().map(|row| row.title.as_str()))
        .filter(|name| !name.trim().is_empty());
    names.fold(sentence.text.clone(), |text, name| text.replace(name, ""))
}

/// A month's first three letters, as "since 1 Dec" says it.
const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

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
        // Bot's own reading of an act claimed, English and German.
        || crate::features::bot::acting::claimed_act(text).is_some()
}

/// AJ-E3878: the sentence relays an order, by its form, in any language:
/// a command line (a `--flag`, a backticked span: a report tells where
/// work stands, never what to run), or an order Bot's guard takes out of
/// agent-written text (an agent's note repeated as Bot's words).
fn orders(text: &str) -> bool {
    let command = text.contains('`')
        || text.split_whitespace().any(|w| {
            let w = w.trim_start_matches(['(', '\u{201c}', '\u{201e}', '"']);
            w.strip_prefix("--")
                .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_alphabetic()))
        });
    command || !crate::features::bot::guard::guard(text).removed.is_empty()
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
