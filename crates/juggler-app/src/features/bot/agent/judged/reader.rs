//! The one reader (§3.6): a draft's sentences as the user sees them,
//! and each sentence's figures (a value, the words it is said with and
//! the time frame it is counted in), names and negation. Given lines are
//! read by the same reader, so a draft and its record are read alike.

use std::collections::BTreeMap;

use super::grammar::{self, Grammar, Slot};
use super::text::{self, at, before, is_word, lower, quotes, word_spans, words};
use crate::features::bot::dto::BotLang;

/// A figure a text says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Figure {
    /// Its value: digits ("18", "4.5", "65%"), or a clock time ("t21:15").
    pub value: String,
    /// A clock said without AM or PM: the other half of the day.
    pub alt: Option<String>,
    /// Where it starts, in the text it was read from (made plain, its
    /// number words joined: [`compounds`]).
    pub at: usize,
    /// The content words said right after it (its unit), up to five.
    pub after: Vec<String>,
    /// Every word said right after it, up to six.
    pub all_after: Vec<String>,
    /// The content words right before it, up to two.
    pub before: Vec<String>,
    /// The time frames it is counted in.
    pub frames: Vec<String>,
    /// How it is written.
    pub text: String,
}

/// A sentence as read.
#[derive(Clone, Debug)]
pub struct Read {
    /// As the user sees it.
    pub shown: String,
    /// Made plain ([`text::plain`]): what every check reads. Its figures'
    /// offsets are in it with its number words joined ([`compounds`]).
    pub text: String,
    /// Its names: quoted, "#N", and mixed tokens ("Mac17,15", "r4").
    pub names: Vec<String>,
    /// Its figures.
    pub figures: Vec<Figure>,
    /// It holds a negation.
    pub negated: bool,
}

fn list_mark(line: &str) -> usize {
    let t = line.trim_start();
    let lead = line.len() - t.len();
    let mark = match t.chars().next() {
        Some(c @ ('-' | '*' | '\u{2022}')) => c.len_utf8(),
        Some(c) if c.is_ascii_digit() => {
            let digits = t.chars().take_while(char::is_ascii_digit).count();
            match t[digits..].chars().next() {
                Some('.' | ')') => digits + 1,
                _ => return 0,
            }
        }
        _ => return 0,
    };
    let rest = &t[mark..];
    let space = rest.len() - rest.trim_start().len();
    if space == 0 {
        return 0;
    }
    lead + mark + space
}

fn opens_sentence(rest: &str, also: &[char]) -> bool {
    let trimmed = rest.trim_start();
    trimmed.len() < rest.len()
        && trimmed.chars().next().is_some_and(|c| {
            c.is_ascii_uppercase() || matches!(c, 'Ä' | 'Ö' | 'Ü') || also.contains(&c)
        })
}

/// The draft's sentences: each line its own, a list item its own
/// sentence, then sentence ends (never inside a quote, never after
/// "e.g."); a "; " starts one too.
#[must_use]
pub fn sentences(draft: &str) -> Vec<String> {
    const AFTER_END: [char; 14] = [
        '"', '\u{201c}', '\u{201e}', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '*',
    ];
    let pair = |c: char| match c {
        '\u{201c}' => Some('\u{201d}'),
        '\u{201e}' => Some('\u{201c}'),
        '\u{ab}' => Some('\u{bb}'),
        _ => None,
    };
    let mut out = Vec::new();
    for raw in draft.lines() {
        let line = raw[list_mark(raw)..].replace("**", "");
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = Vec::new();
        let mut buf = String::new();
        let mut stack: Vec<char> = Vec::new();
        for (i, c) in line.char_indices() {
            buf.push(c);
            let rest = &line[i + c.len_utf8()..];
            if let Some(&open) = stack.last()
                && pair(open) == Some(c)
            {
                stack.pop();
                let ended = buf
                    .chars()
                    .rev()
                    .nth(1)
                    .is_some_and(|p| matches!(p, '.' | '!' | '?'));
                if stack.is_empty() && ended && opens_sentence(rest, &[]) {
                    parts.push(buf.trim().to_owned());
                    buf.clear();
                }
                continue;
            }
            if pair(c).is_some() {
                stack.push(c);
            } else if matches!(c, '.' | '!' | '?') && stack.is_empty() {
                let abbrev = ["e.g.", "i.e.", "vs.", "Mr.", "Dr.", "St."]
                    .iter()
                    .any(|a| {
                        buf.ends_with(a)
                            && before(&buf, buf.len() - a.len()).is_none_or(|p| !is_word(p))
                    });
                if opens_sentence(rest, &AFTER_END) && !abbrev {
                    parts.push(buf.trim().to_owned());
                    buf.clear();
                }
            }
        }
        if !buf.trim().is_empty() {
            parts.push(buf.trim().to_owned());
        }
        for p in parts {
            out.extend(
                p.split("; ")
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned),
            );
        }
    }
    out
}

fn digits_at(t: &str, i: usize) -> usize {
    t.get(i..)
        .map_or(0, |s| s.chars().take_while(char::is_ascii_digit).count())
}

fn spaces(t: &str, i: usize) -> usize {
    i + t[i..]
        .chars()
        .take_while(|c| c.is_whitespace())
        .map(char::len_utf8)
        .sum::<usize>()
}

fn hour(t: &str, i: usize) -> Option<(u32, usize)> {
    if before(t, i).is_some_and(is_word) {
        return None;
    }
    let n = digits_at(t, i);
    if n == 0 || n > 2 {
        return None;
    }
    Some((t[i..i + n].parse().ok()?, i + n))
}

fn minutes(t: &str, i: usize) -> Option<(u32, usize)> {
    if !t[i..].starts_with(':') || digits_at(t, i + 1) < 2 {
        return None;
    }
    Some((t[i + 1..i + 3].parse().ok()?, i + 3))
}

fn half(t: &str, i: usize) -> Option<(bool, usize)> {
    let j = spaces(t, i);
    let pm = match t.get(j..j + 2)? {
        "AM" => false,
        "PM" => true,
        _ => return None,
    };
    at(t, j + 2)
        .is_none_or(|c| !is_word(c))
        .then_some((pm, j + 2))
}

fn uhr(t: &str, i: usize) -> Option<usize> {
    let j = spaces(t, i);
    (t.get(j..j + 3) == Some("Uhr") && at(t, j + 3).is_none_or(|c| !is_word(c))).then_some(j + 3)
}

type ClockForm = fn(&str, usize) -> Option<(u32, u32, Option<bool>, usize)>;

const CLOCK_FORMS: [ClockForm; 5] = [
    // "9:15 PM"
    |t, i| {
        let (h, j) = hour(t, i)?;
        let (m, j) = minutes(t, j)?;
        let (pm, e) = half(t, j)?;
        Some((h, m, Some(pm), e))
    },
    // "9 PM"
    |t, i| {
        let (h, j) = hour(t, i)?;
        let (pm, e) = half(t, j)?;
        Some((h, 0, Some(pm), e))
    },
    // "21:15"
    |t, i| {
        let (h, j) = hour(t, i)?;
        let (m, e) = minutes(t, j)?;
        if at(t, e).is_some_and(is_word) || half(t, e).is_some() || uhr(t, e).is_some() {
            return None;
        }
        Some((h, m, None, e))
    },
    // "9:15 Uhr"
    |t, i| {
        let (h, j) = hour(t, i)?;
        let (m, j) = minutes(t, j)?;
        Some((h, m, None, uhr(t, j)?))
    },
    // "9 Uhr"
    |t, i| {
        let (h, j) = hour(t, i)?;
        Some((h, 0, None, uhr(t, j)?))
    },
];

/// A clock time a text says: where, its value ("t21:15") and, said
/// without AM or PM at 12 or before, the other half of the day.
pub type Clock = (usize, usize, String, Option<String>);

/// Each clock time a text says ("9:15 PM", "9 PM", "21:15", "9:15 Uhr",
/// "9 Uhr"), the forms read in that order, none over another.
#[must_use]
#[expect(
    clippy::many_single_char_names,
    reason = "a parser's offsets, named as the regular expressions it mirrors name them"
)]
pub fn clocks(t: &str) -> Vec<Clock> {
    let mut out: Vec<Clock> = Vec::new();
    for form in CLOCK_FORMS {
        let mut i = 0;
        while i < t.len() {
            if !t.is_char_boundary(i) || !t[i..].starts_with(|c: char| c.is_ascii_digit()) {
                i += 1;
                continue;
            }
            let Some((h, m, pm, e)) = form(t, i) else {
                i += 1;
                continue;
            };
            let h = pm.map_or(h, |p| h % 12 + if p { 12 } else { 0 });
            if !out
                .iter()
                .any(|(a, b, ..)| (*a <= i && i < *b) || (*a < e && e <= *b))
            {
                let alt =
                    (pm.is_none() && h <= 12).then(|| format!("t{:02}:{m:02}", (h + 12) % 24));
                out.push((i, e, format!("t{h:02}:{m:02}"), alt));
            }
            i = e;
        }
    }
    out
}

/// A text's plain words (split at hyphens and apostrophes too), lowered,
/// with where each stands.
fn frame_words(low: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    for (s, _, w) in word_spans(low) {
        let mut off = s;
        for p in w.split(['-', '\'']) {
            if !p.is_empty() {
                out.push((off, off + p.len(), p.to_owned()));
            }
            off += p.len() + 1;
        }
    }
    out
}

/// Each time frame a text says, by its name, with where it stands.
#[must_use]
pub fn frame_spans(t: &str, lang: BotLang) -> Vec<(usize, usize, String)> {
    let low = lower(t);
    let ws = frame_words(&low);
    let gap_ok = |a: usize, b: usize, dot: bool| {
        let gap = &low[a..b];
        if dot {
            gap.strip_prefix('.')
                .is_some_and(|g| g.chars().all(char::is_whitespace))
        } else {
            !gap.is_empty() && gap.chars().all(char::is_whitespace)
        }
    };
    let mut out = Vec::new();
    for g in grammar::both(lang) {
        for frame in g.frames {
            for start in 0..ws.len() {
                if let Some(nb) = frame.not_after
                    && start > 0
                    && ws[start - 1].2 == nb
                    && gap_ok(ws[start - 1].1, ws[start].0, false)
                {
                    continue;
                }
                let mut k = start;
                let mut fills: Vec<String> = Vec::new();
                let mut ok = true;
                let mut prev: Option<(usize, bool)> = None;
                for slot in frame.pat {
                    let w = ws.get(k);
                    let joined = |w: &(usize, usize, String)| {
                        prev.is_none_or(|(e, dot)| gap_ok(e, w.0, dot))
                    };
                    let hit = w.is_some_and(|w| {
                        joined(w)
                            && match slot {
                                Slot::W(list) | Slot::Opt(list) => list.contains(&w.2.as_str()),
                                Slot::N | Slot::NDot => w.2.chars().all(|c| c.is_ascii_digit()),
                                Slot::Mon => {
                                    w.2.chars().count() >= 3 && w.2.chars().all(char::is_alphabetic)
                                }
                            }
                    });
                    if !hit {
                        if matches!(slot, Slot::Opt(_)) {
                            continue;
                        }
                        ok = false;
                        break;
                    }
                    let w = &ws[k];
                    match slot {
                        Slot::N | Slot::NDot => fills.push(w.2.clone()),
                        Slot::Mon => {
                            let three: String = w.2.chars().take(3).collect();
                            fills.push(grammar::month_en(&three).to_owned());
                        }
                        Slot::W(_) | Slot::Opt(_) => {}
                    }
                    prev = Some((w.1, matches!(slot, Slot::NDot)));
                    k += 1;
                }
                if !ok || k == start {
                    continue;
                }
                let mut name = frame.name.to_owned();
                for f in &fills {
                    name = name.replacen("{}", f, 1);
                }
                if let Some(n) = name.strip_prefix("last ").and_then(|r| r.strip_suffix('w'))
                    && let Ok(n) = n.parse::<u32>()
                {
                    name = format!("last {} days", n * 7);
                }
                // The reviewer's ruling 3 (2026-12-23): a day word that is
                // also a noun ("morgen", "Morgen") counts only as written in
                // lower case, and a frame another word beats in the same
                // clause ("heute Morgen", "heute … morgen") is left out.
                let written = &t[ws[start].0..ws[k - 1].1];
                let as_noun = g
                    .frame_as_written
                    .iter()
                    .any(|w| written.to_lowercase() == *w && written != *w);
                let clause = clause_of(&low, ws[start].0);
                let beaten = g.frame_beaten_by.iter().any(|(fr, by)| {
                    *fr == name && clause.split(|c: char| !is_word(c)).any(|w| w == *by)
                });
                if as_noun || beaten {
                    crate::features::bot::debug_log::note(
                        "day_frame_unclear",
                        || serde_json::json!({ "said": written, "frame": name, "as_noun": as_noun }),
                    );
                    continue;
                }
                out.push((ws[start].0, ws[k - 1].1, name));
            }
        }
    }
    out
}

/// The clause of `low` around byte `at`: between the nearest ",", ";",
/// "." or line break on each side.
fn clause_of(low: &str, at: usize) -> &str {
    let stops = |c: char| matches!(c, ',' | ';' | '.' | '\n' | '!' | '?');
    let from = low[..at].rfind(stops).map_or(0, |i| i + 1);
    let to = low[at..].find(stops).map_or(low.len(), |i| at + i);
    &low[from..to]
}

/// The frames a text says, each once, sorted.
#[must_use]
pub fn frames(t: &str, lang: BotLang) -> Vec<String> {
    let mut out: Vec<String> = frame_spans(t, lang)
        .into_iter()
        .map(|(_, _, n)| n)
        .collect();
    out.sort();
    out.dedup();
    out
}

/// "five-hour" and "5-hour" are one word: a number word joined to a unit
/// by a hyphen is said in digits, and is no figure of its own; "3-mal" is
/// "3 mal".
#[must_use]
pub fn compounds(t: &str, lang: BotLang) -> String {
    let mut out = t.to_owned();
    for g in grammar::both(lang) {
        for (word, n) in g.numbers {
            let digits = n.to_string();
            let mut from = 0;
            loop {
                let low = lower(&out);
                let needle = format!("{word}-");
                let Some(i) = low
                    .get(from..)
                    .and_then(|s| s.find(&needle))
                    .map(|i| from + i)
                else {
                    break;
                };
                let e = i + needle.len();
                if before(&low, i).is_none_or(|c| !is_word(c))
                    && at(&low, e).is_some_and(|c| c.is_ascii_alphabetic())
                {
                    out.replace_range(i..i + word.len(), &digits);
                    from = i + digits.len() + 1;
                } else {
                    from = e;
                }
            }
        }
        // The coordinator (2026-12-23): "in about an hour" is a wait of
        // 1 hour; the article is read as 1 only after a wait's lead.
        for one in g.wait_ones {
            for (unit, _) in g.waits {
                let needle = format!("{one} {unit}");
                let mut from = 0;
                loop {
                    let low = lower(&out);
                    let Some(i) = low
                        .get(from..)
                        .and_then(|s| s.find(&needle))
                        .map(|i| from + i)
                    else {
                        break;
                    };
                    let e = i + needle.len();
                    let led = words(&low[..i])
                        .iter()
                        .rev()
                        .take(3)
                        .any(|w| g.wait_lead.contains(&w.as_str()));
                    if led
                        && before(&low, i).is_none_or(|c| !is_word(c))
                        && at(&low, e).is_none_or(|c| !is_word(c))
                    {
                        out.replace_range(i..i + one.len(), "1");
                        from = i + 1;
                    } else {
                        from = e;
                    }
                }
            }
        }
        for suffix in g.times_suffix {
            let mut from = 0;
            while let Some(i) = out
                .get(from..)
                .and_then(|s| s.find(suffix))
                .map(|i| from + i)
            {
                let e = i + suffix.len();
                if before(&out, i).is_some_and(|c| c.is_ascii_digit())
                    && at(&out, e).is_none_or(|c| !is_word(c))
                {
                    out.replace_range(i..=i, " ");
                }
                from = e;
            }
        }
    }
    out
}

/// Each mixed token ("Mac17,15", "r4", "5h"), where it stands.
#[must_use]
pub fn name_tokens(t: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(c) = at(t, i) {
        if !is_word(c) {
            i += c.len_utf8();
            continue;
        }
        let end = i + t[i..]
            .chars()
            .take_while(|c| is_word(*c))
            .map(char::len_utf8)
            .sum::<usize>();
        let run = &t[i..end];
        let letters = run.chars().take_while(char::is_ascii_alphabetic).count();
        let digits = run.chars().take_while(char::is_ascii_digit).count();
        let lettered = letters > 0 && run[letters..].starts_with(|c: char| c.is_ascii_digit());
        let numbered = digits > 0 && run[digits..].starts_with(|c: char| c.is_ascii_alphabetic());
        if lettered || numbered {
            let mut e = end;
            if lettered && t[e..].starts_with(',') {
                let d = digits_at(t, e + 1);
                if d > 0 && at(t, e + 1 + d).is_none_or(|c| !is_word(c)) {
                    e += 1 + d;
                }
            }
            out.push((i, e));
        }
        i = end;
    }
    out
}

/// Each number a text says in digits ("$1,080.00", "4.5", "18").
fn numbers(t: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(c) = at(t, i) {
        let start_ok = before(t, i).is_none_or(|p| !(is_word(p) || p == '.' || p == ','));
        let dollar = c == '$' && t[i + 1..].starts_with(|d: char| d.is_ascii_digit());
        if !(start_ok && (c.is_ascii_digit() || dollar)) {
            i += c.len_utf8();
            continue;
        }
        let mut e = i + usize::from(dollar);
        let lead = digits_at(t, e);
        e += lead;
        if lead <= 3 {
            while t[e..].starts_with(',') && digits_at(t, e + 1) >= 3 {
                e += 4;
            }
        }
        if t[e..].starts_with('.') && digits_at(t, e + 1) > 0 {
            e += 1 + digits_at(t, e + 1);
        }
        out.push((i, e));
        i = e;
    }
    out
}

/// Where a figure's unit ends: a mark, a dash between spaces, or a
/// conjunction between spaces ("or more" is still the unit).
fn unit_end(text: &str) -> usize {
    let mut cut = text.find([',', ';', '(', ')', '\n']).unwrap_or(text.len());
    // A list's lead ends its unit ("5 pools in your app: “Release”,
    // “api” …": the names listed are no word of the count's).
    if let Some(i) = text.find(": ") {
        cut = cut.min(i);
    }
    for dash in [" \u{2013} ", " \u{2014} ", " - "] {
        if let Some(i) = text.find(dash) {
            cut = cut.min(i);
        }
    }
    for g in [&grammar::EN, &grammar::DE] {
        for conj in g.conj {
            let pat = format!(" {conj} ");
            let mut from = 0;
            while let Some(i) = text
                .get(from..)
                .and_then(|t| t.find(&pat))
                .map(|i| from + i)
            {
                let next = text[i + pat.len()..]
                    .split_whitespace()
                    .next()
                    .unwrap_or("");
                let kept = g
                    .conj_keep
                    .iter()
                    .any(|(c, after)| c == conj && after.contains(&next));
                if !kept {
                    cut = cut.min(i);
                    break;
                }
                from = i + 1;
            }
        }
    }
    cut
}

const MONTH_HEADS: [&str; 16] = [
    "jan", "feb", "mar", "mär", "apr", "may", "mai", "jun", "jul", "aug", "sep", "oct", "okt",
    "nov", "dec", "dez",
];

/// Each figure a text says. `given`: a given line (its quotes are read,
/// its clauses whole); else a draft's sentence (what it quotes is a name,
/// and each figure's clause ends at the next figure).
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one reading of a figure, its parts in the prototype's order"
)]
pub fn figures(raw: &str, lang: BotLang, given: bool) -> Vec<Figure> {
    let g: &Grammar = grammar::of(lang);
    let gs = grammar::both(lang);
    let t = compounds(raw, lang);
    let low = lower(&t);
    let mut spans: Vec<(usize, usize)> = Vec::new();
    // "5-hour": a number joined to a word.
    for (s, _, w) in word_spans(&t) {
        let d = w.chars().take_while(char::is_ascii_digit).count();
        if d > 0 && w[d..].starts_with('-') {
            let tail = w[d + 1..]
                .chars()
                .take_while(char::is_ascii_alphabetic)
                .count();
            if tail > 0 {
                spans.push((s, s + d + 1 + tail));
            }
        }
    }
    let qspans = quotes(&t);
    let plain = if given {
        t.clone()
    } else {
        text::blank_quotes(&t, ' ')
    };
    if !given {
        spans.extend(qspans.iter().map(|(a, b, _)| (*a, *b)));
    }
    let mut i = 0;
    while let Some(k) = t.get(i..).and_then(|s| s.find('#')).map(|k| i + k) {
        let d = digits_at(&t, k + 1);
        if d > 0 {
            spans.push((k, k + 1 + d));
        }
        i = k + 1;
    }
    spans.extend(name_tokens(&t));
    let clock = clocks(&t);
    spans.extend(clock.iter().map(|(a, b, ..)| (*a, *b)));
    let fspans: Vec<(usize, usize)> = frame_spans(&t, lang)
        .into_iter()
        .map(|(a, b, _)| (a, b))
        .collect();
    spans.extend(&fspans);
    let inside = |a: usize, b: usize| spans.iter().any(|(s, e)| *s <= a && b <= *e);
    let mut found: Vec<(usize, usize, String)> = Vec::new();
    let mut alts = BTreeMap::new();
    for (s, e, v, alt) in &clock {
        let in_frame = fspans.iter().any(|(a, b)| a <= s && e <= b);
        let in_quote = qspans.iter().any(|(a, b, _)| a <= s && e <= b);
        if !in_frame && (given || !in_quote) {
            found.push((*s, *e, v.clone()));
            if let Some(alt) = alt {
                alts.insert(*s, alt.clone());
            }
        }
    }
    for (s, e) in numbers(&t) {
        let rest = low[e..].strip_prefix('.').unwrap_or(&low[e..]).trim_start();
        if inside(s, e) || MONTH_HEADS.iter().any(|m| rest.starts_with(m)) {
            continue;
        }
        let mut v: String = t[s..e].trim_start_matches('$').replace(',', "");
        if v.contains('.') {
            let kept = v.trim_end_matches('0').trim_end_matches('.').len();
            v.truncate(kept);
        }
        if t[e..].starts_with('%') || t[e..].starts_with(" %") {
            v.push('%');
        }
        found.push((s, e, v));
    }
    for (word, n) in g.numbers {
        let mut from = 0;
        while let Some(k) = low.get(from..).and_then(|x| x.find(word)).map(|k| from + k) {
            let e = k + word.len();
            let left = before(&low, k).is_none_or(|c| !(is_word(c) || c == '-'));
            let right = at(&low, e).is_none_or(|c| !(is_word(c) || c == '-'));
            if left && right && !inside(k, e) {
                found.push((k, e, n.to_string()));
            }
            from = e;
        }
    }
    found.sort();
    let mut seps: Vec<String> = [",", ";", "(", ")", "\n"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    seps.extend(g.conj.iter().map(|c| format!(" {c} ")));
    let counted: Vec<&str> = gs.iter().flat_map(|x| x.counted.iter().copied()).collect();
    let partitive: Vec<&str> = gs
        .iter()
        .flat_map(|x| x.partitive.iter().copied())
        .collect();
    let mut out: Vec<Figure> = Vec::new();
    for (k, (s, e, v)) in found.iter().enumerate() {
        let next_start = found.get(k + 1).map_or(t.len(), |f| f.0);
        let nxt = std::iter::once(next_start)
            .chain(fspans.iter().map(|(a, _)| *a).filter(|a| a >= e))
            .chain(qspans.iter().map(|(a, ..)| *a).filter(|a| a >= e))
            .min()
            .unwrap_or(t.len())
            .max(*e);
        let raw_after = &t[*e..nxt];
        let mut after_text = lower(&raw_after[..unit_end(raw_after)]);
        if let Some(cut) = word_spans(&after_text)
            .iter()
            .find(|(_, _, w)| counted.contains(&w.as_str()))
            .map(|w| w.0)
        {
            after_text.truncate(cut);
        }
        let clause_start = seps
            .iter()
            .filter_map(|c| low[..*s].rfind(c.as_str()).map(|i| i + c.len()))
            .max()
            .unwrap_or(0);
        let clause_end = seps
            .iter()
            .filter_map(|c| low[*e..].find(c.as_str()).map(|i| e + i))
            .min()
            .unwrap_or(t.len());
        let prev_end = if k > 0 { found[k - 1].1 } else { 0 };
        let (lo, hi) = if given {
            (clause_start, clause_end)
        } else {
            (clause_start.max(prev_end), clause_end.min(next_start))
        };
        let mut unit: Vec<String> = words(&after_text)
            .into_iter()
            .filter(|w| !text::function(w, g))
            .collect();
        let before_from = if given {
            prev_end
        } else {
            clause_start.max(prev_end)
        }
        .min(*s);
        let before_text = t[before_from..*s]
            .rsplit([',', ';', ':'])
            .next()
            .unwrap_or("");
        let before_words: Vec<String> = words(before_text)
            .into_iter()
            .filter(|w| !text::function(w, g))
            .collect();
        if partitive.iter().any(|p| after_text.trim().starts_with(p)) && !out.is_empty() {
            unit = out.iter().flat_map(|o| o.after.clone()).collect();
        }
        let skip = before_words.len().saturating_sub(2);
        out.push(Figure {
            value: v.clone(),
            alt: alts.get(s).cloned(),
            at: *s,
            after: unit.into_iter().take(5).collect(),
            all_after: words(&after_text).into_iter().take(6).collect(),
            before: before_words.into_iter().skip(skip).collect(),
            frames: frames(plain.get(lo.min(hi)..hi).unwrap_or(""), lang),
            text: t[*s..*e].to_owned(),
        });
    }
    out
}

/// A text's names: what it quotes, "#N", and mixed tokens (not "2nd",
/// "5h", "3x").
#[must_use]
pub fn names(t: &str) -> Vec<String> {
    let mut out: Vec<String> = quotes(t)
        .into_iter()
        .map(|(_, _, q)| q.trim().trim_end_matches([',', '.']).to_owned())
        .collect();
    let mut i = 0;
    while let Some(k) = t.get(i..).and_then(|s| s.find('#')).map(|k| i + k) {
        let d = digits_at(t, k + 1);
        if d > 0 {
            out.push(t[k..k + 1 + d].to_owned());
        }
        i = k + 1;
    }
    for (s, e) in name_tokens(t) {
        let tok = lower(&t[s..e]);
        let d = tok.chars().take_while(char::is_ascii_digit).count();
        let unit = d > 0
            && [
                "st", "nd", "rd", "th", "h", "m", "s", "x", "k", "gb", "tb", "mb",
            ]
            .contains(&&tok[d..]);
        if !unit {
            out.push(t[s..e].to_owned());
        }
    }
    out.retain(|n| !n.is_empty());
    out
}

/// A draft read: each sentence, its names, its figures (a lead holding a
/// frame and no figure, "This week, …", frames them all).
#[must_use]
pub fn read(draft: &str, lang: BotLang) -> Vec<Read> {
    let g = grammar::of(lang);
    sentences(draft)
        .into_iter()
        .map(|shown| {
            let plain = text::plain(&shown);
            let lead_frames = plain
                .split_once(',')
                .map(|(l, _)| l)
                .filter(|l| figures(l, lang, false).is_empty())
                .map(|l| frames(l, lang))
                .unwrap_or_default();
            let mut figs = figures(&plain, lang, false);
            for f in &mut figs {
                f.frames.extend(lead_frames.iter().cloned());
                f.frames.sort();
                f.frames.dedup();
            }
            Read {
                names: names(&plain),
                negated: text::has_form(&plain, g.negation),
                figures: figs,
                text: plain,
                shown,
            }
        })
        .collect()
}
