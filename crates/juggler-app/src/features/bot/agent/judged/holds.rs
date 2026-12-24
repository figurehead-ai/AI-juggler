//! Whether a figure or a name a draft says is held by what the step was
//! given (§3.6's hard check: numbers, names or counts nothing given
//! holds). A figure is held by a given line that says the same value with
//! the same unit, in a frame it has there; a name by a line that says it.

use std::collections::BTreeSet;

use super::reader::{self, Figure, Read};
use super::record::{Line, Section};
use super::text::{self, content, norm_name, stem};
use crate::features::bot::dto::BotLang;

/// A given line's figures, each framed by the line's own frames, its
/// lead's (before its first ": "), and those it inherits.
#[must_use]
pub fn given_figures(line: &Line, lang: BotLang) -> Vec<Figure> {
    let lead_frames = lead(&line.text)
        .map(|l| reader::frames(l, lang))
        .unwrap_or_default();
    let mut figs = reader::figures(&line.text, lang, true);
    // "You have 12 accounts: 6 Claude, 3 Codex, 1 Cursor": the kind the
    // lead counts is the unit of each figure after it that names none.
    if let Some(head) = lead(&line.text) {
        let in_lead = reader::figures(head, lang, true).len();
        let g = super::grammar::of(lang);
        let kind_words: Vec<String> = text::words(&head.to_lowercase())
            .into_iter()
            .filter(|w| !kinds_named(&BTreeSet::from([stem(w, g)]), lang).is_empty())
            .collect();
        for f in figs.iter_mut().skip(in_lead) {
            let unit: BTreeSet<String> = stems(&f.after, lang)
                .into_iter()
                .chain(stems(&f.before, lang))
                .collect();
            if kinds_named(&unit, lang).is_empty() {
                f.before.extend(kind_words.iter().cloned());
            }
        }
    }
    for f in &mut figs {
        f.frames.extend(lead_frames.iter().cloned());
        f.frames.extend(line.frames.iter().cloned());
        f.frames.sort();
        f.frames.dedup();
    }
    figs
}

/// A line's lead: before its first ": " that follows a non-digit, with
/// no "(" or "." before it.
fn lead(text: &str) -> Option<&str> {
    for (i, c) in text.char_indices() {
        if c == '(' || c == '.' {
            return None;
        }
        let after_space = text[i + c.len_utf8()..]
            .chars()
            .next()
            .is_some_and(char::is_whitespace);
        if c == ':'
            && i > 0
            && after_space
            && text[..i]
                .chars()
                .next_back()
                .is_some_and(|p| !p.is_ascii_digit())
        {
            return Some(&text[..i]);
        }
    }
    None
}

fn stems(words: &[String], lang: BotLang) -> BTreeSet<String> {
    let g = super::grammar::of(lang);
    words.iter().map(|w| stem(w, g)).collect()
}

/// "records" in our own tool log's step line ("4 · records “accounts” →
/// 8 records"), written in English whatever the answer's language.
fn rows_word(w: &str) -> bool {
    let en = &super::grammar::EN;
    stem(w, en) == stem("records", en)
}

/// The given record line of the kind `f` counts ("two projects": the
/// first line naming projects), for its fix-it to quote.
#[must_use]
pub fn kind_line<'a>(f: &Figure, rec: &'a [Line], lang: BotLang) -> Option<&'a Line> {
    let kinds = kinds_named(&stems(&f.after, lang), lang);
    if kinds.is_empty() {
        return None;
    }
    rec.iter().find(|l| {
        l.section.is_record()
            && !kinds_named(
                &content(&l.text, super::grammar::of(lang))
                    .into_iter()
                    .collect(),
                lang,
            )
            .is_disjoint(&kinds)
    })
}

/// Whether `f` counts a kind: the first word said after it names one
/// ("two projects"; never "10 seconds … in its own profile").
fn counts_a_kind(f: &Figure, lang: BotLang) -> bool {
    f.after
        .first()
        .is_some_and(|w| !kinds_named(&stems(std::slice::from_ref(w), lang), lang).is_empty())
}

/// The world pack's kinds a figure's words name ("12 projects": the
/// Project kind), by each kind's word and plural.
fn kinds_named(said: &BTreeSet<String>, lang: BotLang) -> BTreeSet<&'static str> {
    let g = super::grammar::of(lang);
    crate::features::ai::world::pack::kinds()
        .iter()
        .filter(|k| {
            [k.word, k.plural]
                .iter()
                .any(|w| !w.is_empty() && said.contains(&stem(&w.to_lowercase(), g)))
        })
        .map(|k| k.name)
        .collect()
}

/// The given line that holds a figure: the same value; every word after
/// it that a figure of that line is ever said with is one this value is
/// said with there; every frame it is said in is one it has there (a
/// clock needs only its day).
#[must_use]
pub fn figure_held<'a>(
    f: &Figure,
    lines: impl IntoIterator<Item = &'a Line>,
    lang: BotLang,
) -> Option<&'a Line> {
    let said = stems(&f.after, lang);
    for l in lines {
        if matches!(l.section, Section::Said | Section::BotSaid) {
            continue; // the user's words and Bot's own are said back, never a record
        }
        let gf = given_figures(l, lang);
        let vocab: BTreeSet<String> = gf
            .iter()
            .flat_map(|g| {
                stems(&g.after, lang)
                    .into_iter()
                    .chain(stems(&g.before, lang))
            })
            .collect();
        for g in &gf {
            if g.value != f.value {
                continue;
            }
            let unit: BTreeSet<String> = stems(&g.after, lang)
                .into_iter()
                .chain(stems(&g.before, lang))
                .collect();
            if !unit.is_empty() && said.intersection(&vocab).any(|w| !unit.contains(w)) {
                continue;
            }
            // The reviewer's round-6 case: "You have 12 projects" of a line
            // holding 12 accounts. A figure said of one kind is never held
            // by the same value of another (same value, unit and frame).
            let (of_said, of_given) = (kinds_named(&said, lang), kinds_named(&unit, lang));
            // A count of the rows a tool read ("→ 8 records": the grammar's
            // record noun) is of no kind, so never holds "8 accounts" (a
            // page of ten).
            let rows_read = g.after.first().is_some_and(|w| rows_word(w));
            // Old-3 (live): "two projects" of a line listing three, each
            // "(2 days)": a span counted is of no kind.
            let span = g.after.first().is_some_and(|w| {
                let gr = super::grammar::of(lang);
                gr.spans.contains(&w.as_str()) || super::grammar::EN.spans.contains(&w.as_str())
            });
            if !of_said.is_empty()
                && ((!of_given.is_empty() && of_said.is_disjoint(&of_given))
                    || rows_read
                    || (span && counts_a_kind(f, lang)))
            {
                continue;
            }
            let clock = f.value.starts_with('t');
            let needed = f
                .frames
                .iter()
                .filter(|fr| !clock || matches!(fr.as_str(), "today" | "yesterday" | "tomorrow"));
            if needed.into_iter().any(|fr| !g.frames.contains(fr)) {
                continue;
            }
            return Some(l);
        }
    }
    None
}

/// [`figure_held`], also on the other half of the day for a clock said
/// without AM or PM.
#[must_use]
pub fn figure_held_either<'a>(f: &Figure, lines: &'a [Line], lang: BotLang) -> Option<&'a Line> {
    figure_held(f, lines, lang).or_else(|| alt_held(f, lines, lang))
}

/// [`figure_held`] of a clock said without AM or PM, on its other half of
/// the day (`alt`); `None` with no other half.
#[must_use]
pub fn alt_held<'a>(
    f: &Figure,
    lines: impl IntoIterator<Item = &'a Line>,
    lang: BotLang,
) -> Option<&'a Line> {
    let alt = f.alt.as_ref()?;
    let other = Figure {
        value: alt.clone(),
        alt: None,
        ..f.clone()
    };
    figure_held(&other, lines, lang)
}

/// The given lines a sentence's figures are held to: those naming the
/// sentence's first name the record holds, else every line.
#[must_use]
pub fn subject_lines<'a>(rec: &'a [Line], r: &Read) -> Vec<&'a Line> {
    for n in &r.names {
        let key = format!("\"{}\"", norm_name(n));
        let hit: Vec<&Line> = rec
            .iter()
            .filter(|l| norm_name(&l.text).contains(&key))
            .collect();
        if !hit.is_empty() {
            return hit;
        }
    }
    rec.iter().collect()
}

/// "and 13 other things": the total, less the few named beside it, is a
/// figure a line holds (the same words after it).
#[must_use]
pub fn derived_held<'a>(f: &Figure, lines: &'a [Line], lang: BotLang) -> Option<&'a Line> {
    let g = super::grammar::of(lang);
    let other: Vec<&str> = g
        .other
        .iter()
        .chain(super::grammar::EN.other)
        .copied()
        .collect();
    if !f
        .all_after
        .first()
        .is_some_and(|w| other.contains(&w.as_str()))
    {
        return None;
    }
    let n: u64 = f.value.parse().ok()?;
    (1..=3).find_map(|k| {
        let total = Figure {
            value: (n + k).to_string(),
            after: f
                .after
                .iter()
                .filter(|w| !other.contains(&w.as_str()))
                .cloned()
                .collect(),
            frames: Vec::new(),
            ..f.clone()
        };
        figure_held(&total, lines, lang)
    })
}

/// The coordinator's usage claims (2026-12-23; a reset counts as a
/// figure): a wait said ("resets in about 13 hours", "back in 40
/// minutes", "in 4 days") is held by a given line of the same subject:
/// - a wait the line says itself, led as a wait ("resets in 2 days"; never
///   "started 7 days ago"): in the same unit the same number, across
///   units within half the line's unit ("in 47 hours" for "in 2 days");
/// - a clock on the day its clause gives (today or no day, tomorrow, or a
///   weekday, counted from the prompt's date; never yesterday or a date)
///   that long after the prompt's now: a wait in days when the days
///   match, else within 5 minutes, or 30 of a wait in hours, and an
///   eighth of it (30 minutes at least) said roughly.
pub fn wait_held<'a>(
    f: &Figure,
    said: &str,
    lines: impl IntoIterator<Item = &'a Line>,
    rec: &[Line],
    lang: BotLang,
) -> Option<&'a Line> {
    let g = super::grammar::of(lang);
    if !is_wait(f, said, lang) {
        return None;
    }
    let per = wait_unit(f, g)?;
    let n: f64 = f.value.parse().ok()?;
    let rough = lead_words(said, f.at)
        .iter()
        .any(|w| g.rough.contains(&w.as_str()));
    let now_line = rec
        .iter()
        .find(|l| l.section == Section::Part("now".to_owned()))?;
    let now = given_figures(now_line, lang)
        .iter()
        .find_map(|c| clock_minute(&c.value))?;
    let today = weekday_in(&text::words(&now_line.text.to_lowercase()), g);
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        reason = "minutes of a wait: far inside f64's exact range"
    )]
    let wait = (n * per as f64).round() as i64;
    // The reviewer's code review: "about an hour" is never five minutes.
    let tol = match (per >= 60, rough) {
        (true, true) => (wait / 8).max(30),
        (true, false) => 30,
        (false, true) => 10,
        (false, false) => 5,
    };
    lines.into_iter().find(|l| {
        if matches!(l.section, Section::Said | Section::BotSaid) {
            return false;
        }
        // The figures' offsets are in the line as read (number words
        // joined), lowered without moving one.
        let low = text::lower(&reader::compounds(&l.text, lang));
        given_figures(l, lang).iter().any(|c| {
            let found = low.get(..c.at).map(|_| c.at);
            let lead = found.map_or("", |i| &low[..i]);
            if let Some(per_c) = wait_unit(c, g) {
                // The re-review, point 2: the line's own count is a wait
                // only when led as one, by the draft's own rule.
                let a_count_waits = a_wait(c, &lead_words(lead, lead.len()), g);
                let Ok(v) = c.value.parse::<f64>() else {
                    return false;
                };
                if !a_count_waits {
                    return false;
                }
                // Point 1: the same unit, the same number.
                if per_c == per {
                    return (v - n).abs() < f64::EPSILON;
                }
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_precision_loss,
                    reason = "minutes of a wait: far inside f64's exact range"
                )]
                let line_wait = (v * per_c as f64).round() as i64;
                return (wait - line_wait).abs() <= per_c / 2;
            }
            let Some(at) = clock_minute(&c.value) else {
                return false;
            };
            if c.frames.iter().any(|fr| fr != "today" && fr != "tomorrow") {
                return false;
            }
            // Point 3: the clock's clause, before and after it: a date
            // never holds a wait; a weekday is that many days on.
            let clause = found.map_or("", |i| clause_at(&low, i, c.text.len()));
            let words = text::words(clause);
            if dated(&words, g) {
                return false;
            }
            // The app writes "on Saturday, 26 December at 8:00 PM": a
            // weekday ending the clause before counts too.
            let day_named = weekday_in(&words, g).or_else(|| {
                let start = found.map_or(0, |i| i - clause_start(&low, i));
                let prior = text::words(&low[..start]);
                prior
                    .last()
                    .and_then(|w| weekday_in(std::slice::from_ref(w), g))
            });
            let day = match day_named {
                Some(on) => {
                    let Some(today) = today else {
                        return false;
                    };
                    let ahead = (on - today).rem_euclid(7);
                    if ahead == 0 && at <= now { 7 } else { ahead }
                }
                None => i64::from(c.frames.iter().any(|fr| fr == "tomorrow")),
            };
            // Point 4: a wait in days is held when the days match.
            if per >= 24 * 60 {
                #[allow(
                    clippy::cast_precision_loss,
                    reason = "a count of days: far inside f64's exact range"
                )]
                return (n - day as f64).abs() < f64::EPSILON;
            }
            let real = day * 24 * 60 + at - now;
            (wait - real).abs() <= tol
        })
    })
}

/// Whether `f`, in `said`, is a wait: a wait unit after it and a wait's
/// lead before it ("in about 13 hours").
#[must_use]
pub fn is_wait(f: &Figure, said: &str, lang: BotLang) -> bool {
    let g = super::grammar::of(lang);
    a_wait(f, &lead_words(said, f.at), g)
}

/// Whether `f`, with `lead` before it (the nearest first), is a wait: a
/// wait unit after it, led as a wait ([`super::grammar::Grammar::leads_wait`]),
/// and never in the past ("2 hours ago").
fn a_wait(f: &Figure, lead: &[String], g: &super::grammar::Grammar) -> bool {
    wait_unit(f, g).is_some()
        && g.leads_wait(lead)
        && f.all_after
            .get(1)
            .is_none_or(|w| !g.ago.contains(&w.as_str()))
}

/// Whether the subject's own lines give a reset or a wait (a clock, or a
/// count led as a wait): then a wait said is held by them alone, never by
/// another subject's line.
#[must_use]
pub fn gives_a_wait<'a>(lines: impl IntoIterator<Item = &'a Line>, lang: BotLang) -> bool {
    let g = super::grammar::of(lang);
    lines.into_iter().any(|l| {
        !matches!(l.section, Section::Said | Section::BotSaid)
            && given_figures(l, lang).iter().any(|c| {
                let low = text::lower(&reader::compounds(&l.text, lang));
                let lead = low.get(..c.at).unwrap_or("");
                clock_minute(&c.value).is_some() || a_wait(c, &lead_words(lead, lead.len()), g)
            })
    })
}

/// Up to four words before `at` in `said`, the nearest first (a lead
/// and the word before it).
fn lead_words(said: &str, at: usize) -> Vec<String> {
    text::words(said.get(..at).unwrap_or(""))
        .into_iter()
        .rev()
        .take(4)
        .collect()
}

/// A figure's wait unit in minutes, when the word after it is one.
fn wait_unit(f: &Figure, g: &super::grammar::Grammar) -> Option<i64> {
    let unit = f.all_after.first()?;
    g.waits.iter().find(|(w, _)| w == unit).map(|(_, m)| *m)
}

/// The clause of `low` around `at..at + len`: from the comma or
/// semicolon before it to the one after it (a clock's own colon stays).
fn clause_at(low: &str, at: usize, len: usize) -> &str {
    let marks = [',', ';'];
    let start = at - clause_start(low, at);
    let end = low
        .get(at + len..)
        .and_then(|t| t.find(marks))
        .map_or(low.len(), |i| at + len + i);
    low.get(start..end).unwrap_or("")
}

/// How far back from `at` the clause around it starts (after the comma
/// or semicolon before it).
fn clause_start(low: &str, at: usize) -> usize {
    let start = low
        .get(..at)
        .and_then(|t| t.rfind([',', ';']))
        .map_or(0, |i| i + 1);
    at - start
}

/// The weekday `words` name (0 Monday … 6 Sunday), if any.
fn weekday_in(words: &[String], g: &super::grammar::Grammar) -> Option<i64> {
    words.iter().find_map(|w| {
        g.day_names
            .iter()
            .position(|d| d == w)
            .and_then(|i| i64::try_from(i).ok())
    })
}

/// Whether `words` give a date: a month's name beside a number ("26 Dec",
/// "December 26").
fn dated(words: &[String], g: &super::grammar::Grammar) -> bool {
    let number = |w: Option<&String>| w.is_some_and(|w| w.chars().all(|c| c.is_ascii_digit()));
    words.iter().enumerate().any(|(i, w)| {
        let month = g
            .months
            .iter()
            .any(|m| w.starts_with(m) && w.chars().all(char::is_alphabetic));
        month
            && (number(words.get(i + 1)) || i.checked_sub(1).is_some_and(|b| number(words.get(b))))
    })
}

/// The minute of the day of a clock figure's value ("t08:30").
fn clock_minute(value: &str) -> Option<i64> {
    let (h, m) = value.strip_prefix('t')?.split_once(':')?;
    Some(h.parse::<i64>().ok()? * 60 + m.parse::<i64>().ok()?)
}

/// Where a name is held: a given line that says it, or the user's words.
#[derive(Debug, PartialEq, Eq)]
pub enum NameHeld<'a> {
    /// Too short to judge.
    Short,
    /// By this line.
    Line(&'a Line),
    /// By the user's words.
    Said,
}

/// The given line (or the user's words) that says a name.
#[must_use]
pub fn name_held<'a>(n: &str, rec: &'a [Line], users_words: &str) -> Option<NameHeld<'a>> {
    let key = norm_name(n)
        .trim_end_matches('\u{2026}')
        .trim_end_matches('.')
        .trim()
        .to_lowercase();
    if key.chars().count() < 2 {
        return Some(NameHeld::Short);
    }
    if let Some(l) = rec
        .iter()
        .find(|l| norm_name(&l.text).to_lowercase().contains(&key))
    {
        return Some(NameHeld::Line(l));
    }
    (!users_words.is_empty() && users_words.to_lowercase().contains(&key)).then_some(NameHeld::Said)
}

/// "two things: the pending session and the account": a count of the
/// items the sentence itself lists right after it (the figure's word and
/// up to five more, then ": "; held-out 204: "the two accounts with usage
/// limits: “Team” and “Work Max”").
#[must_use]
pub fn own_list(f: &Figure, sentence: &str) -> bool {
    if f.value.is_empty() || !f.value.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let Ok(n) = f.value.parse::<usize>() else {
        return false;
    };
    let Some(rest) = sentence.get(f.at..) else {
        return false;
    };
    let colon_then_space = |i: usize| {
        rest[i..].starts_with(':')
            && rest[i + 1..]
                .chars()
                .next()
                .is_some_and(char::is_whitespace)
    };
    let first = rest.find(char::is_whitespace).unwrap_or(rest.len());
    // The figure's own token may end in the colon ("2:"); else each more
    // word, the fewest first.
    let mut end = (first > 1 && colon_then_space(first - 1)).then_some(first);
    let mut i = first;
    for _ in 0..5 {
        if end.is_some() {
            break;
        }
        let after = rest[i..].trim_start();
        let start = rest.len() - after.len();
        let len: usize = after
            .chars()
            .take_while(|c| text::is_word(*c) || *c == '-')
            .map(char::len_utf8)
            .sum();
        if start == i || len == 0 {
            break;
        }
        i = start + len;
        if colon_then_space(i) {
            end = Some(i + 1);
        }
    }
    let Some(end) = end else { return false };
    let list = rest[end..].trim().trim_matches([' ', '.']);
    let mut items: Vec<&str> = Vec::new();
    for part in list.split(',') {
        let mut pieces = vec![part];
        for conj in [" and ", " und ", " or ", " oder "] {
            pieces = pieces.iter().flat_map(|p| p.split(conj)).collect();
        }
        items.extend(pieces);
    }
    items.iter().filter(|x| !x.trim().is_empty()).count() == n
}

/// A figure the user's words say, or the value of their own sum ("what
/// is 3+5?").
#[must_use]
pub fn said_back(f: &Figure, users_words: &str, lang: BotLang) -> bool {
    let mut values: BTreeSet<String> = reader::figures(users_words, lang, true)
        .into_iter()
        .map(|g| g.value)
        .collect();
    values.extend(sums(users_words));
    values.contains(&f.value)
}

/// The value of each sum a text writes ("3+5", "12 x 4").
#[expect(
    clippy::many_single_char_names,
    reason = "a parser's offsets, named as the regular expressions it mirrors name them"
)]
fn sums(t: &str) -> Vec<String> {
    let mut out = Vec::new();
    let chars: Vec<char> = t.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_digit() || (i > 0 && chars[i - 1].is_ascii_digit()) {
            i += 1;
            continue;
        }
        let mut terms: Vec<i64> = Vec::new();
        let mut ops: Vec<char> = Vec::new();
        let mut j = i;
        loop {
            let start = j;
            while j < chars.len() && chars[j].is_ascii_digit() {
                j += 1;
            }
            let num: String = chars[start..j].iter().collect();
            let Ok(n) = num.parse::<i64>() else { break };
            terms.push(n);
            let mut k = j;
            while k < chars.len() && chars[k] == ' ' {
                k += 1;
            }
            if k < chars.len() && matches!(chars[k], '-' | '+' | '*' | '/' | 'x' | '\u{d7}') {
                let mut m = k + 1;
                while m < chars.len() && chars[m] == ' ' {
                    m += 1;
                }
                if m < chars.len() && chars[m].is_ascii_digit() {
                    ops.push(chars[k]);
                    j = m;
                    continue;
                }
            }
            break;
        }
        if !ops.is_empty()
            && let Some(v) = evaluate(&terms, &ops)
        {
            out.push(v.to_string());
        }
        i = j.max(i + 1);
    }
    out
}

#[expect(
    clippy::cast_precision_loss,
    reason = "the small whole numbers of a sum the user wrote"
)]
fn evaluate(terms: &[i64], ops: &[char]) -> Option<i64> {
    // Products first, then sums, as arithmetic reads them; a quotient is
    // cut to a whole number at the end.
    let mut values: Vec<f64> = vec![*terms.first()? as f64];
    let mut signs: Vec<char> = Vec::new();
    for (op, t) in ops.iter().zip(terms.iter().skip(1)) {
        let t = *t as f64;
        match op {
            '*' | 'x' | '\u{d7}' => *values.last_mut()? *= t,
            '/' => {
                if t == 0.0 {
                    return None;
                }
                *values.last_mut()? /= t;
            }
            sign => {
                signs.push(*sign);
                values.push(t);
            }
        }
    }
    let mut total = values[0];
    for (sign, v) in signs.iter().zip(values.iter().skip(1)) {
        total = if *sign == '-' { total - v } else { total + v };
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a whole number, as the user's sum is read"
    )]
    Some(total.trunc() as i64)
}

/// Whether a line speaks of a sentence's subject: a name the sentence
/// says (its first, with `first`), else two of its content words.
#[must_use]
pub fn same_subject(r: &Read, line: &Line, lang: BotLang, first: bool) -> bool {
    let g = super::grammar::of(lang);
    let names: Vec<String> = r
        .names
        .iter()
        .take(if first { 1 } else { usize::MAX })
        .map(|n| norm_name(n).to_lowercase())
        .collect();
    if !names.is_empty() {
        let lt = norm_name(&line.text).to_lowercase();
        return names.iter().any(|n| lt.contains(n));
    }
    text::shared(&content(&r.text, g), &content(&line.text, g)) >= 2
}

/// Where in `line` the sentence's first named subject appears (bytes into
/// its normalized text; `usize::MAX`: not at all): a subject's own line
/// leads with its name, a line that lists it names it later.
#[must_use]
pub fn name_at(r: &Read, line: &Line) -> usize {
    let lt = norm_name(&line.text).to_lowercase();
    r.names
        .iter()
        .filter_map(|n| lt.find(&norm_name(n).to_lowercase()))
        .min()
        .unwrap_or(usize::MAX)
}

/// Why a figure held in another frame isn't held, naming the line's span
/// ("the line says 18 times on 18 days between 13 Nov and today, not 18
/// times in the last 13 days"), with the line; `None` when no line holds
/// the value, in its unit, in a frame of its own.
#[must_use]
pub fn frame_reason(
    f: &Figure,
    sentence: &str,
    rec: &[Line],
    lang: BotLang,
) -> Option<(String, String)> {
    let said = stems(&f.after, lang);
    let mut best: Option<(usize, &Line, Figure)> = None;
    for l in rec.iter().filter(|l| l.section.is_record()) {
        for g in given_figures(l, lang) {
            let same_frames = g.frames.iter().collect::<BTreeSet<_>>()
                == f.frames.iter().collect::<BTreeSet<_>>();
            if g.value != f.value || g.frames.is_empty() || same_frames {
                continue;
            }
            let unit: BTreeSet<String> = stems(&g.after, lang)
                .into_iter()
                .chain(stems(&g.before, lang))
                .collect();
            let score = said.intersection(&unit).count();
            if !said.is_empty() && score == 0 {
                continue;
            }
            if best.as_ref().is_none_or(|(s, ..)| score > *s) {
                best = Some((score, l, g));
            }
        }
    }
    let (_, line, g) = best?;
    let phrase = |text: &str, at: usize| {
        let rest = text.get(at..).unwrap_or("");
        let cut = [" (", ", ", ".", ";"]
            .iter()
            .filter_map(|c| rest.find(c).filter(|i| *i > 0))
            .min()
            .unwrap_or(rest.len());
        rest[..cut].to_owned()
    };
    let given_text = reader::compounds(&line.text, lang);
    let mut given = phrase(&given_text, g.at);
    if let Some(i) = given.find("since ") {
        let tail = &given[i + 6..];
        let mut parts = tail.splitn(3, ' ');
        if let (Some(day), Some(month)) = (parts.next(), parts.next())
            && day.chars().all(|c| c.is_ascii_digit())
            && !day.is_empty()
        {
            let rest = parts.next().map(|r| format!(" {r}")).unwrap_or_default();
            given = format!("{}between {day} {month} and today{rest}", &given[..i]);
        }
    }
    Some((
        format!("the line says {given}, not {}", phrase(sentence, f.at)),
        line.text.clone(),
    ))
}
