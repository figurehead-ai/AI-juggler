//! AJ-E3829 (D-160): an Accounts question about usage, answered by code.
//! "Which accounts are out of usage" answered "Nothing matches 'out'" in
//! 0.5.3; the model was never the one to work out which Account is out,
//! near its limit, when a window resets or which has the most room.
//!
//! Code reads every Account row's tracked windows (`used_percent`,
//! `window`, `resets_at`: the usage pipeline's own numbers), decides the
//! answer and writes it as sentences citing those rows
//! ([`account_usage`]). The model says only that (the loop's `records`
//! reads); its reply is shown
//! only when [`check`] finds every name, number, time and claim in it in
//! what code decided for the rows it names. Out of usage means a window at
//! 100 %; near the limit, one at [`NEAR`] % or more.

use std::fmt::Write as _;

use jiff::Timestamp;

use super::check::{quoted, words};
use super::dto::{BotLang, BotRowInfo, BotWindow, BotWrittenPart};
use super::environment::{Also, ClockEnv, Environment, month_name, weekday_name};
use super::question::Usage;

/// A window this full or more is near its limit.
pub const NEAR: u32 = 80;

/// The most rows one usage answer names (the check allows three
/// sentences).
const MOST: usize = 3;

/// What an Account is, by its fullest window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Status {
    Out,
    Near,
    Room,
    /// No usage reading to judge by (no claim about it holds).
    Unread,
}

/// What code decided: the rows (numbered from 1 as cited) and the
/// sentences it found, each with its records.
#[derive(Clone, Debug, Default)]
pub struct Verdict {
    /// The rows the sentences cite, in order.
    pub rows: Vec<BotRowInfo>,
    /// The sentences, each with its record numbers.
    pub sentences: Vec<(String, Vec<u32>)>,
    /// The times, days, dates and shares the sentences say (for the facts
    /// check).
    pub also: Also,
    /// Per row: its status and whether it has the most room.
    marks: Vec<(Status, bool)>,
}

impl Verdict {
    /// 0.5.11 (the 0.5.90 gate's row-loss check, must 10 on a session's
    /// screen: "which account has room" was answered with the first
    /// Account alone, the room list holding two with room): how many of
    /// the rows have room, are near or out of their limit, or have no
    /// reading, in that order, those with none left out ("2 with room and
    /// 1 near its limit"); `None` with no rows.
    #[must_use]
    pub fn tally(&self) -> Option<String> {
        let count = |status: Status| self.marks.iter().filter(|(s, _)| *s == status).count();
        let said: Vec<String> = [
            (count(Status::Room), "with room", "with room"),
            (count(Status::Near), "near its limit", "near their limits"),
            (count(Status::Out), "out of usage", "out of usage"),
            (count(Status::Unread), "with no reading", "with no reading"),
        ]
        .into_iter()
        .filter(|(n, _, _)| *n > 0)
        .map(|(n, one, many)| format!("{n} {}", if n == 1 { one } else { many }))
        .collect();
        let (last, rest) = said.split_last()?;
        Some(if rest.is_empty() {
            last.clone()
        } else {
            format!("{} and {last}", rest.join(", "))
        })
    }

    /// D-184 (bank4, maya 33 and 14): the row with the most room, by its
    /// index in [`Self::rows`], when one has it.
    #[must_use]
    pub fn most_room(&self) -> Option<usize> {
        self.marks.iter().position(|(_, most)| *most)
    }
}

/// An Account's windows: its tracked ones, else the one the row shows.
fn windows(row: &BotRowInfo) -> Vec<BotWindow> {
    if !row.windows.is_empty() {
        return row.windows.clone();
    }
    match (row.used_percent, row.window.as_deref()) {
        (Some(used), Some(window)) => vec![BotWindow {
            window: if window == "weekly" {
                "weekly"
            } else {
                "five_hour"
            },
            used_percent: used,
            resets_at_ms: row.resets_at_ms,
        }],
        _ => Vec::new(),
    }
}

/// Its fullest window.
fn fullest(row: &BotRowInfo) -> Option<BotWindow> {
    windows(row).into_iter().max_by_key(|w| w.used_percent)
}

const fn status(used: u32) -> Status {
    if used >= 100 {
        Status::Out
    } else if used >= NEAR {
        Status::Near
    } else {
        Status::Room
    }
}

/// A usage window's name in `lang` (`weekly`, else the five-hour one).
pub(crate) const fn window_words(window: &str, lang: BotLang) -> &'static str {
    match (window.as_bytes(), lang) {
        (b"weekly", BotLang::En) => "weekly window",
        (_, BotLang::En) => "five-hour window",
        (b"weekly", BotLang::De) => "Wochenfenster",
        (_, BotLang::De) => "Fünf-Stunden-Fenster",
    }
}

/// [`when_words`], for the judge's tests of every form a reset is
/// written in.
#[cfg(test)]
pub(crate) fn when_words_of(ms: i64, env: &ClockEnv, lang: BotLang) -> Option<String> {
    when_words(ms, env, lang, &mut Also::default())
}

/// When `ms` comes, in words, seen from now ("today at 7:00 PM",
/// "tomorrow at 9:00 AM", "on Tuesday at 7:00 PM", "on Tuesday, 8
/// December at 7:00 PM"); noted in `also` for the facts check.
fn when_words(ms: i64, env: &ClockEnv, lang: BotLang, also: &mut Also) -> Option<String> {
    let zone = env.zone.clone();
    let at = Timestamp::from_millisecond(ms).ok()?.to_zoned(zone.clone());
    let now = Timestamp::from_millisecond(env.now_ms).ok()?.to_zoned(zone);
    let days = (at.date() - now.date()).get_days();
    let hour = at.hour();
    let (h12, ampm) = match hour {
        0 => (12, "AM"),
        1..=11 => (hour, "AM"),
        12 => (12, "PM"),
        _ => (hour - 12, "PM"),
    };
    also.clock
        .push(i64::from(hour) * 60 + i64::from(at.minute()));
    let weekday = usize::try_from(at.weekday().to_monday_zero_offset()).unwrap_or(0);
    also.weekdays.push(weekday);
    also.dates.push((at.month(), at.day()));
    let clock = match lang {
        BotLang::En => format!("{h12}:{:02} {ampm}", at.minute()),
        BotLang::De => format!("{hour}:{:02} Uhr", at.minute()),
    };
    let day = weekday_name(at.weekday(), lang);
    Some(match (lang, days) {
        (BotLang::En, ..=0) => format!("today at {clock}"),
        (BotLang::En, 1) => format!("tomorrow at {clock}"),
        (BotLang::En, 2..=6) => format!("on {day} at {clock}"),
        (BotLang::En, _) => format!(
            "on {day}, {} {} at {clock}",
            at.day(),
            month_name(at.month(), lang)
        ),
        (BotLang::De, ..=0) => format!("heute um {clock}"),
        (BotLang::De, 1) => format!("morgen um {clock}"),
        (BotLang::De, 2..=6) => format!("am {day} um {clock}"),
        (BotLang::De, _) => format!(
            "am {day}, {}. {} um {clock}",
            at.day(),
            month_name(at.month(), lang)
        ),
    })
}

/// A sentence about one row: its claim, its fullest (or asked) window's
/// share, and when that window resets.
fn row_sentence(
    row: &BotRowInfo,
    window: &BotWindow,
    lead: &str,
    env: &ClockEnv,
    lang: BotLang,
    also: &mut Also,
) -> String {
    let name = super::written::neutral(&row.title);
    // 0.5.7 (must 7): an Account that can't run for its sign-in says that
    // first, never "has room" ("needs a sign-in since 10:05 AM today"),
    // its time noted for the facts check.
    let lead = match &row.sign_in {
        Some(sign_in) => {
            if let Some(at) = row.at_ms {
                let _ = when_words(at, env, lang, also);
            }
            sign_in.as_str()
        }
        None => lead,
    };
    // 0.5.7 (class D): room said as what is left, the share used beside.
    let left = 100_u32.saturating_sub(window.used_percent);
    also.percents.push(window.used_percent);
    also.percents.push(left);
    // AJ-E3874 (the maintainer's "most usage left" on a reading 12 hours
    // old): an old reading's age goes with the claim, never only on the
    // row ("has the most room (as of 12 hours ago)").
    let age = aged(row, lang, also);
    let mut out = match lang {
        BotLang::En => format!(
            "\u{201c}{name}\u{201d} {lead}{age}: {left}% of its {} is left, {}% used",
            window_words(window.window, lang),
            window.used_percent
        ),
        BotLang::De => format!(
            "\u{201e}{name}\u{201c} {lead}{age}: {left} % seines {}s sind frei, {} % genutzt",
            window_words(window.window, lang),
            window.used_percent
        ),
    };
    if let Some(when) = window
        .resets_at_ms
        .and_then(|ms| when_words(ms, env, lang, also))
    {
        let _ = match lang {
            BotLang::En => write!(out, ", and it resets {when}"),
            BotLang::De => write!(out, ", und es wird {when} zurückgesetzt"),
        };
    }
    out.push('.');
    out
}

/// AJ-E3874: an old reading's age, in brackets after the claim it
/// qualifies; empty for a fresh one. A figure the note names (an
/// estimate's last reading) is held for the facts check.
fn aged(row: &BotRowInfo, lang: BotLang, also: &mut Also) -> String {
    let Some(note) = row.used_note.as_deref() else {
        return String::new();
    };
    also.percents.extend(
        numbers(note)
            .into_iter()
            .filter_map(|n| u32::try_from(n).ok()),
    );
    match lang {
        BotLang::En => format!(" ({note})"),
        // The note's words are English; German says the reading is old.
        BotLang::De => " (laut einer älteren Messung)".to_owned(),
    }
}

fn lead(status: Status, most_room: bool, lang: BotLang) -> &'static str {
    match (status, most_room, lang) {
        (_, true, BotLang::En) => "has the most room",
        (_, true, BotLang::De) => "hat den meisten Platz",
        (Status::Out, _, BotLang::En) => "is out of usage",
        (Status::Out, _, BotLang::De) => "ist am Limit",
        (Status::Near, _, BotLang::En) => "is near its limit",
        (Status::Near, _, BotLang::De) => "ist nah am Limit",
        (Status::Room, _, BotLang::En) => "has room",
        (Status::Room, _, BotLang::De) => "hat Platz",
        (Status::Unread, _, BotLang::En) => "has no usage reading",
        (Status::Unread, _, BotLang::De) => "hat keinen Nutzungswert",
    }
}

/// D-162's `account_usage` (AJ-E3829): which of `accounts` are out of
/// usage (a window at 100 %), near the limit ([`NEAR`] % or more), when
/// their windows reset (all, or the one named), or which has the most
/// room, read by code from each row's tracked windows; the answer as
/// sentences citing the rows (numbered from 1 in [`Verdict::rows`]), reset
/// times in `clock`'s zone.
#[must_use]
pub fn account_usage(
    usage: Usage,
    lang: BotLang,
    accounts: &[BotRowInfo],
    clock: &ClockEnv,
) -> Verdict {
    let env = clock;
    let mut known: Vec<(&BotRowInfo, BotWindow)> = accounts
        .iter()
        .filter_map(|row| fullest(row).map(|w| (row, w)))
        .collect();
    known.sort_by_key(|(row, w)| (std::cmp::Reverse(w.used_percent), row.title.to_lowercase()));
    let mut out = Verdict::default();
    let none = |out: &mut Verdict, en: &str, de: &str| {
        out.sentences.push((
            match lang {
                BotLang::En => en.to_owned(),
                BotLang::De => de.to_owned(),
            },
            Vec::new(),
        ));
    };
    if known.is_empty() {
        none(
            &mut out,
            "AI Juggler has no usage reading for any Account yet.",
            "AI Juggler hat noch für kein Konto eine Nutzung gemessen.",
        );
        return out;
    }
    let add = |out: &mut Verdict, row: &BotRowInfo, window: &BotWindow, most_room: bool| {
        let status = status(window.used_percent);
        let sentence = row_sentence(
            row,
            window,
            lead(status, most_room, lang),
            env,
            lang,
            &mut out.also,
        );
        out.rows.push(row.clone());
        out.marks.push((status, most_room));
        let n = u32::try_from(out.rows.len()).unwrap_or(u32::MAX);
        out.sentences.push((sentence, vec![n]));
    };
    match usage {
        Usage::Out | Usage::Near => {
            let wanted: Vec<&(&BotRowInfo, BotWindow)> = known
                .iter()
                .filter(|(_, w)| match usage {
                    Usage::Out => w.used_percent >= 100,
                    _ => w.used_percent >= NEAR,
                })
                .take(MOST)
                .collect();
            if wanted.is_empty() {
                match usage {
                    Usage::Out => none(
                        &mut out,
                        "No Account is out of usage right now.",
                        "Gerade ist kein Konto am Limit.",
                    ),
                    _ => none(
                        &mut out,
                        "No Account is near its limit right now.",
                        "Gerade ist kein Konto nah am Limit.",
                    ),
                }
                // The fullest, so the answer still says where things stand.
                if let Some((row, window)) = known.first() {
                    add(&mut out, row, window, false);
                }
            } else {
                for (row, window) in wanted {
                    add(&mut out, row, window, false);
                }
            }
        }
        Usage::MostRoom => {
            if let Some((row, window)) = most_room(&known) {
                add(&mut out, row, window, row.sign_in.is_none());
            }
        }
        Usage::Left => {
            for (row, window) in known.iter().take(MOST) {
                add(&mut out, row, window, false);
            }
        }
        Usage::Resets(asked) => {
            let resets = resetting(&known, asked);
            if resets.is_empty() {
                none(
                    &mut out,
                    "AI Juggler doesn't know when that window resets for any Account yet.",
                    "AI Juggler weiß noch für kein Konto, wann dieses Fenster zurückgesetzt wird.",
                );
            }
            let said: Vec<&str> = resets.iter().map(|(row, _)| row.id.as_str()).collect();
            for (row, window) in resets.into_iter().take(MOST) {
                add(&mut out, row, &window, false);
            }
            // J22's second read ("When does my weekly usage reset?" named
            // one Account of three): the Accounts without that window say
            // so, each citing its row.
            if let Some(name) = asked {
                without_window(&mut out, &known, &said, name, lang);
            }
        }
    }
    out
}

/// The Account with the most room of `known` (fullest first): never one
/// that can't run for its sign-in (must 7), unless every one is such.
fn most_room<'r>(
    known: &'r [(&'r BotRowInfo, BotWindow)],
) -> Option<&'r (&'r BotRowInfo, BotWindow)> {
    known
        .iter()
        .rev()
        .find(|(row, _)| row.sign_in.is_none())
        .or_else(|| known.last())
}

/// 0.5.7 (answer-ready facts, the coordinator's control run): every
/// Account's room by its fullest window, the most room first: each one's
/// share used and when it resets, the first "has the most room", the
/// rest as they stand ("is near its limit", "is out of usage"). The
/// smart context gives it when a question is about Accounts, so "which
/// account has room" is answered without a read; the run keeps it as its
/// usage verdict (D-160), as a read's.
#[must_use]
pub fn room(lang: BotLang, accounts: &[BotRowInfo], clock: &ClockEnv) -> Verdict {
    let mut known: Vec<(&BotRowInfo, BotWindow)> = accounts
        .iter()
        .filter_map(|row| fullest(row).map(|w| (row, w)))
        .collect();
    // 0.5.7 (must 7): one that can't run for its sign-in comes last.
    known.sort_by_key(|(row, w)| {
        (
            row.sign_in.is_some(),
            w.used_percent,
            row.title.to_lowercase(),
        )
    });
    let mut out = Verdict::default();
    let many = known.len() > 1;
    for (at, (row, window)) in known.iter().enumerate() {
        let status = status(window.used_percent);
        let most_room = many && at == 0 && status == Status::Room && row.sign_in.is_none();
        let sentence = row_sentence(
            row,
            window,
            lead(status, most_room, lang),
            clock,
            lang,
            &mut out.also,
        );
        out.rows.push((*row).clone());
        out.marks.push((status, most_room));
        let n = u32::try_from(out.rows.len()).unwrap_or(u32::MAX);
        out.sentences.push((sentence, vec![n]));
    }
    unread(&mut out, accounts, clock, lang);
    out
}

/// 0.5.7 (the control run, must 7 and 10: the room line said "complete"
/// yet left out the Accounts with no reading, so the answer dropped
/// them): each Account with no usage reading says so, with its sign-in
/// when it has one, after the read ones.
fn unread(out: &mut Verdict, accounts: &[BotRowInfo], clock: &ClockEnv, lang: BotLang) {
    for row in accounts.iter().filter(|row| fullest(row).is_none()) {
        let name = super::written::neutral(&row.title);
        let lead = lead(Status::Unread, false, lang);
        let sentence = match (&row.sign_in, lang) {
            (Some(sign_in), BotLang::En) => {
                if let Some(at) = row.at_ms {
                    let _ = when_words(at, clock, lang, &mut out.also);
                }
                format!("\u{201c}{name}\u{201d} {sign_in}, and {lead}.")
            }
            (Some(sign_in), BotLang::De) => {
                if let Some(at) = row.at_ms {
                    let _ = when_words(at, clock, lang, &mut out.also);
                }
                format!("\u{201e}{name}\u{201c} {sign_in}, und {lead}.")
            }
            (None, BotLang::En) => format!("\u{201c}{name}\u{201d} {lead}."),
            (None, BotLang::De) => format!("\u{201e}{name}\u{201c} {lead}."),
        };
        out.rows.push(row.clone());
        out.marks.push((Status::Unread, false));
        let n = u32::try_from(out.rows.len()).unwrap_or(u32::MAX);
        out.sentences.push((sentence, vec![n]));
    }
}

/// The Accounts of `known` not in `said`: each one says it has no `name`
/// window tracked, citing its row.
fn without_window(
    out: &mut Verdict,
    known: &[(&BotRowInfo, BotWindow)],
    said: &[&str],
    name: &str,
    lang: BotLang,
) {
    for (row, _) in known
        .iter()
        .filter(|(row, _)| !said.contains(&row.id.as_str()))
    {
        let title = super::written::neutral(&row.title);
        let words = window_words(name, lang);
        out.rows.push((*row).clone());
        out.marks.push((Status::Room, false));
        let n = u32::try_from(out.rows.len()).unwrap_or(u32::MAX);
        out.sentences.push((
            match lang {
                BotLang::En => format!("\u{201c}{title}\u{201d} has no {words} tracked."),
                BotLang::De => format!("\u{201e}{title}\u{201c} hat kein {words} erfasst."),
            },
            vec![n],
        ));
    }
}

/// The rows whose window `asked` (or fullest window) has a known reset,
/// soonest first.
fn resetting<'r>(
    known: &[(&'r BotRowInfo, BotWindow)],
    asked: Option<&str>,
) -> Vec<(&'r BotRowInfo, BotWindow)> {
    let mut resets: Vec<(&BotRowInfo, BotWindow)> = known
        .iter()
        .filter_map(|(row, fullest)| {
            let window = match asked {
                Some(name) => windows(row).into_iter().find(|w| w.window == name)?,
                None => fullest.clone(),
            };
            window.resets_at_ms.is_some().then_some((*row, window))
        })
        .collect();
    resets.sort_by_key(|(_, w)| w.resets_at_ms);
    resets
}

/// The words any usage sentence may use besides what code decided.
const GRAMMAR: &[&str] = &[
    "a",
    "an",
    "the",
    "is",
    "are",
    "was",
    "has",
    "have",
    "and",
    "or",
    "at",
    "of",
    "its",
    "it",
    "it's",
    "their",
    "your",
    "you",
    "on",
    "in",
    "with",
    "now",
    "right",
    "currently",
    "until",
    "by",
    "which",
    "that",
    "this",
    "so",
    "still",
    "will",
    "be",
    "account",
    "accounts",
    "window",
    "windows",
    "usage",
    "used",
    "use",
    "left",
    "frei",
    "limit",
    "limits",
    "percent",
    "s",
    "already",
    "also",
    "both",
    "ist",
    "sind",
    "hat",
    "um",
    "und",
    "am",
    "konto",
    "konten",
    "fenster",
    "nutzung",
    "genutzt",
    "prozent",
    "sein",
    "seine",
    "seines",
    "noch",
    "jetzt",
    "gerade",
    "es",
    "wird",
    "der",
    "die",
    "das",
    "dein",
    "deine",
];

/// Phrases that claim a status, and the status each claims.
const CLAIMS: &[(&str, Status)] = &[
    ("out of", Status::Out),
    ("at its limit", Status::Out),
    ("at the limit", Status::Out),
    ("at their limit", Status::Out),
    ("hit", Status::Out),
    ("reached", Status::Out),
    ("maxed", Status::Out),
    ("used up", Status::Out),
    ("no room", Status::Out),
    ("full", Status::Out),
    ("exhausted", Status::Out),
    ("ran out", Status::Out),
    ("run out", Status::Out),
    ("am limit", Status::Out),
    ("aufgebraucht", Status::Out),
    ("near", Status::Near),
    ("close to", Status::Near),
    ("almost", Status::Near),
    ("nearly", Status::Near),
    ("running low", Status::Near),
    ("nah am", Status::Near),
];

/// Phrases that claim the most room.
const MOST_ROOM: &[&str] = &[
    "most room",
    "most left",
    "least used",
    "most usage left",
    "meisten platz",
];

/// The numbers in `text` (digit runs; "7:00" is 7 and 0).
fn numbers(text: &str) -> Vec<u64> {
    text.split(|c: char| !c.is_ascii_digit())
        .filter(|d| !d.is_empty())
        .filter_map(|d| d.parse().ok())
        .collect()
}

/// Why a usage reply was refused (a code, for the log).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused(pub String);

/// The check a model's usage reply must pass: each sentence names only
/// rows code decided on (or says, citing none, what code said with none),
/// and every word, number and claim in it is in what code decided for
/// each row it names. The sentences come back with their cites (a named
/// row is cited).
///
/// # Errors
///
/// The first word, number, claim or record it can't back.
pub fn check(
    parts: &[BotWrittenPart],
    verdict: &Verdict,
    env: &Environment,
    question: &str,
) -> Result<Vec<BotWrittenPart>, Refused> {
    if parts.is_empty() || parts.len() > 3 {
        return Err(Refused("shape".to_owned()));
    }
    let question_words = words(question);
    parts
        .iter()
        .map(|part| check_part(part, verdict, env, question, &question_words))
        .collect()
}

/// The closing quote of the note's own sentence, echoed after the
/// sentence's end ("… at 12:18 AM.”." from "Say only this sentence: “…”"),
/// taken off; any other unbalanced quote stays, and is refused.
fn stray_close_out(text: &str) -> String {
    if super::check::well_quoted(text) {
        return text.to_owned();
    }
    let trimmed = text.trim_end_matches([' ', ',', '.', ';']);
    match trimmed.strip_suffix('\u{201d}') {
        Some(cut) if super::check::well_quoted(cut) => {
            let cut = cut.trim_end();
            if cut.ends_with(['.', '!', '?']) {
                cut.to_owned()
            } else {
                format!("{cut}.")
            }
        }
        _ => text.to_owned(),
    }
}

/// [`check`] for one sentence.
fn check_part(
    part: &BotWrittenPart,
    verdict: &Verdict,
    env: &Environment,
    question: &str,
    question_words: &[String],
) -> Result<BotWrittenPart, Refused> {
    // A sentence's own citation written into its text ("… (record 1)") is
    // its cite, not words it says (Apple's model writes one).
    // A mark naming a row the draft didn't list ("… (record 1)" with no
    // records) is a cite all the same: the rows a verdict holds, 1 to 9.
    let marks: Vec<u32> = if part.cites.is_empty() {
        (1..=9).collect()
    } else {
        part.cites.clone()
    };
    let part = &BotWrittenPart {
        text: stray_close_out(&super::written::cite_marks_out(&part.text, &marks)),
        cites: part.cites.clone(),
    };
    // 0.5.5 (the round showed "… at 12:18 AM.”."): every quote opened and
    // closed in turn, as Bot's other answers are checked.
    if !super::check::well_quoted(&part.text) {
        return Err(Refused("shape".to_owned()));
    }
    if !super::general::plain(&part.text, &[]) {
        return Err(Refused("shape".to_owned()));
    }
    if let Some(&bad) = part
        .cites
        .iter()
        .find(|&&c| c == 0 || c as usize > verdict.rows.len())
    {
        return Err(Refused(format!("cite {bad}")));
    }
    let names = quoted(&part.text);
    let mut rows_named: Vec<usize> = Vec::new();
    for name in &names {
        let at = verdict
            .rows
            .iter()
            .position(|r| r.title.trim().eq_ignore_ascii_case(name.trim()))
            .ok_or_else(|| Refused(format!("name {name}")))?;
        rows_named.push(at);
    }
    if rows_named.is_empty() {
        rows_named = part
            .cites
            .iter()
            .map(|&c| (c as usize).saturating_sub(1))
            .collect();
    }
    rows_named.sort_unstable();
    rows_named.dedup();
    let picked = rows_named;
    // The sentences code wrote for these rows (or, naming none, the
    // ones it wrote citing none).
    let own: Vec<&String> = if picked.is_empty() {
        verdict
            .sentences
            .iter()
            .filter(|(_, cites)| cites.is_empty())
            .map(|(s, _)| s)
            .collect()
    } else {
        picked
            .iter()
            .filter_map(|i| {
                let n = u32::try_from(i + 1).ok()?;
                verdict
                    .sentences
                    .iter()
                    .find(|(_, cites)| cites.contains(&n))
                    .map(|(s, _)| s)
            })
            .collect()
    };
    if own.is_empty() {
        return Err(Refused("uncited".to_owned()));
    }
    words_held(part, &names, &own, question_words)?;
    claims_held(&part.text, &picked, &own, verdict)?;
    super::environment::check(&part.text, env, question, &verdict.also)
        .map_err(|wrong| Refused(format!("fact {}", wrong.0)))?;
    let cites = if part.cites.is_empty() {
        picked
            .iter()
            .filter_map(|i| u32::try_from(i + 1).ok())
            .collect()
    } else {
        part.cites.clone()
    };
    Ok(BotWrittenPart {
        text: part.text.clone(),
        cites,
    })
}

/// Every word and number of `part` outside its quoted names is grammar,
/// the question's, or in each of `own` (what code said of the rows it
/// names).
fn words_held(
    part: &BotWrittenPart,
    names: &[String],
    own: &[&String],
    question_words: &[String],
) -> Result<(), Refused> {
    // A word said of several rows holds for each.
    let held = |word: &String| own.iter().all(|s| words(s).contains(word));
    let mut rest = part.text.clone();
    for name in names {
        rest = rest.replace(name.as_str(), " ");
    }
    for word in words(&rest) {
        if word.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if !(GRAMMAR.contains(&word.as_str()) || question_words.contains(&word) || held(&word)) {
            return Err(Refused(format!("word {word}")));
        }
    }
    let held_numbers: Vec<Vec<u64>> = own.iter().map(|s| numbers(s)).collect();
    for n in numbers(&rest) {
        if !held_numbers.iter().all(|h| h.contains(&n)) {
            return Err(Refused(format!("number {n}")));
        }
    }
    Ok(())
}

/// Every claim ("out of", "near", "most room") in `text` is what code
/// decided for each row it names (`picked`), or, naming none, what code
/// said citing none.
fn claims_held(
    text: &str,
    picked: &[usize],
    own: &[&String],
    verdict: &Verdict,
) -> Result<(), Refused> {
    let said = format!(" {} ", words(text).join(" "));
    let says = |phrase: &str| said.contains(&format!(" {phrase} "));
    for (phrase, claimed) in CLAIMS {
        if says(phrase)
            && !picked
                .iter()
                .all(|i| verdict.marks.get(*i).is_some_and(|(s, _)| s == claimed))
            && !(picked.is_empty()
                && own
                    .iter()
                    .all(|s| format!(" {} ", words(s).join(" ")).contains(&format!(" {phrase} "))))
        {
            return Err(Refused(format!("claim {phrase}")));
        }
    }
    if MOST_ROOM.iter().any(|p| says(p))
        && !picked
            .iter()
            .all(|i| verdict.marks.get(*i).is_some_and(|(_, most)| *most))
    {
        return Err(Refused("claim most room".to_owned()));
    }
    Ok(())
}

#[cfg(test)]
#[path = "usage_tests.rs"]
pub(crate) mod tests;
