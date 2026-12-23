//! The note tier (§3.6): everything a draft says that doesn't match what
//! it was given, short of a hard fault. Each note quotes the sentence and
//! the given line; notes never refuse.

use std::collections::BTreeSet;

use super::grammar::{self, Grammar};
use super::reader::Read;
use super::record::{Line, Section};
use super::text::{self, at, before, content, is_word, lower, norm_name, stem, words};
use super::{Class, Fault};
use crate::features::bot::dto::BotLang;
use crate::features::bot::tools::more::ACTS;

/// The language code act words are keyed by.
pub(super) const fn code(lang: BotLang) -> &'static str {
    match lang {
        BotLang::En => "en",
        BotLang::De => "de",
    }
}

/// Whether `form` stands in `low` as a whole form (`\b` on each side).
fn bounded(low: &str, form: &str) -> bool {
    let mut from = 0;
    while let Some(i) = low.get(from..).and_then(|t| t.find(form)).map(|i| from + i) {
        let e = i + form.len();
        if before(low, i).is_none_or(|c| !is_word(c)) && at(low, e).is_none_or(|c| !is_word(c)) {
            return true;
        }
        from = i + form.chars().next().map_or(1, char::len_utf8);
    }
    false
}

/// The parts of a text said outside a negation: each clause up to its
/// first negation form.
#[must_use]
pub fn affirmed(t: &str, lang: BotLang) -> String {
    let g = grammar::of(lang);
    let neg: BTreeSet<&str> = g
        .negation
        .iter()
        .chain(grammar::EN.negation)
        .copied()
        .collect();
    let mut keep = Vec::new();
    for clause in clauses(t, true) {
        let ws: Vec<&str> = clause.split_whitespace().collect();
        let cut = ws
            .iter()
            .position(|w| {
                let l = lower(w);
                let bare =
                    l.trim_matches(|c| matches!(c, '\u{201e}' | '\u{201c}' | '\u{201d}' | '"'));
                neg.contains(bare) || l.ends_with("n't")
            })
            .unwrap_or(ws.len());
        keep.push(ws[..cut].join(" "));
    }
    keep.join(" , ")
}

/// A text's clauses: split at `, ; . ( ) —`, a ":" not before a digit
/// (with `colon`; else every ":"), and a dash between spaces.
fn clauses(t: &str, colon_before_digit_kept: bool) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while let Some(c) = at(t, i) {
        let n = c.len_utf8();
        let cut = match c {
            ',' | ';' | '.' | '(' | ')' | '\u{2014}' => Some(n),
            ':' => (!colon_before_digit_kept || at(t, i + 1).is_none_or(|d| !d.is_ascii_digit()))
                .then_some(n),
            c if c.is_whitespace() => {
                let dash = at(t, i + n);
                let space_after = dash
                    .and_then(|d| at(t, i + n + d.len_utf8()))
                    .is_some_and(char::is_whitespace);
                (matches!(dash, Some('\u{2013}' | '-')) && space_after)
                    .then(|| n + dash.map_or(0, char::len_utf8) + 1)
            }
            _ => None,
        };
        if let Some(len) = cut {
            out.push(&t[start..i]);
            i += len;
            start = i;
        } else {
            i += n;
        }
    }
    out.push(&t[start..]);
    out
}

/// A text with each short quote (up to 120 characters, its marks of any
/// kind) said as a space.
fn without_quotes(t: &str) -> String {
    const OPEN: [char; 6] = [
        '\u{201c}', '\u{201e}', '"', '\u{201a}', '\u{2018}', '\u{ab}',
    ];
    const INNER_NOT: [char; 6] = [
        '\u{201d}', '\u{201c}', '"', '\u{2018}', '\u{2019}', '\u{bb}',
    ];
    const CLOSE: [char; 6] = [
        '\u{201d}', '\u{201c}', '"', '\u{2019}', '\u{2018}', '\u{bb}',
    ];
    let chars: Vec<(usize, char)> = t.char_indices().collect();
    let mut out = String::new();
    let mut k = 0;
    while k < chars.len() {
        let (_, c) = chars[k];
        if OPEN.contains(&c) {
            let inner = chars[k + 1..]
                .iter()
                .take(120)
                .take_while(|(_, x)| !INNER_NOT.contains(x))
                .count();
            if inner >= 1
                && let Some(&(_, close)) = chars.get(k + 1 + inner)
                && CLOSE.contains(&close)
            {
                out.push(' ');
                k += inner + 2;
                continue;
            }
        }
        out.push(c);
        k += 1;
    }
    out
}

/// The state groups a text says (one group per state, its labels in the
/// answer's language and English).
fn groups_of(t: &str, lang: BotLang) -> BTreeSet<usize> {
    let g = grammar::of(lang);
    let low = lower(t);
    (0..g.states.len())
        .filter(|k| {
            let mut labels: Vec<&str> = g.states[*k].to_vec();
            if lang != BotLang::En {
                labels.extend(grammar::EN.states.get(*k).copied().unwrap_or_default());
            }
            labels.iter().any(|x| bounded(&low, x))
        })
        .collect()
}

/// "I <verb> …" where a given line says "You <verb> …" of the thing
/// named: every first-person clause of the sentence ("I noticed …, and
/// I've acted on …" is read at both), by the grammar's "I" leads.
fn users_acts(r: &Read, rec: &[Line], lang: BotLang) -> Option<String> {
    let low = lower(&text::plain(&r.text));
    let leads: Vec<&str> = grammar::of(lang)
        .done_lead
        .iter()
        .chain(grammar::EN.done_lead)
        .copied()
        .collect();
    let mut verbs: Vec<&str> = Vec::new();
    for lead in &leads {
        for i in text::find_form(&low, lead) {
            let after = &low[i + lead.len()..];
            let rest = after.trim_start();
            if rest.len() == after.len() {
                continue;
            }
            let vlen: usize = rest
                .chars()
                .take_while(|c| is_word(*c))
                .map(char::len_utf8)
                .sum();
            // "I have …" holds (or helps a verb: "I have found"): never an
            // act of the user's; what Bot says it holds is [`holdings`].
            if vlen > 0
                && rest[vlen..].starts_with(char::is_whitespace)
                && !matches!(&rest[..vlen], "have" | "has" | "had" | "habe" | "hab")
            {
                verbs.push(&rest[..vlen]);
            }
        }
    }
    let names: Vec<String> = r.names.iter().map(|n| lower(&norm_name(n))).collect();
    verbs.into_iter().find_map(|verb| {
        rec.iter()
            .filter(|l| !matches!(l.section, Section::Said | Section::Thread))
            .find(|l| {
                let lt = lower(&l.text);
                let says = ["you've ", "you have ", "you "].iter().any(|y| {
                    text::find_form(&lt, y.trim_end()).iter().any(|i| {
                        let after = &lt[i + y.trim_end().len()..];
                        let rest = after.trim_start();
                        rest.len() < after.len()
                            && rest.starts_with(verb)
                            && at(rest, verb.len()).is_none_or(|c| !is_word(c))
                    })
                });
                says && names
                    .iter()
                    .any(|n| lower(&norm_name(&l.text)).contains(n.as_str()))
            })
            .map(|l| l.text.clone())
    })
}

/// "I can <verb> …" where the ability line of that act gives it to the
/// user: the user does it, or Bot's answer shows the row whose click does
/// it ([`ROW_OPENS`]: "I can open the page" is a note, "I can show you its
/// row" is not). No note for an act with no ability line of its verb, nor
/// one whose line says Bot does it or that Bot's draft makes the record
/// (its `makes=` field: "I can set a reminder").
fn able(r: &Read, rec: &[Line], lang: BotLang) -> Option<String> {
    use crate::features::bot::abilities::{BOT_DOES, ROW_OPENS, USER_DOES};
    let g = grammar::of(lang);
    let low = lower(&text::plain(&text::mask_quotes(&r.text)));
    let verbs: Vec<String> = g
        .able
        .iter()
        .chain(grammar::EN.able)
        .flat_map(|lead| {
            text::find_form(&low, lead).into_iter().filter_map(|i| {
                let rest = low[i + lead.len()..].trim_start();
                let w: String = rest.chars().take_while(|c| is_word(*c)).collect();
                (!w.is_empty()).then(|| stem(&w, g))
            })
        })
        .collect();
    if verbs.is_empty() {
        return None;
    }
    rec.iter()
        .filter(|l| {
            (l.text.contains(USER_DOES) || l.text.contains(ROW_OPENS))
                && !l.text.contains(BOT_DOES)
                && !l.text.contains(", makes=")
        })
        .find(|l| {
            let label = l
                .text
                .split_once('\u{201c}')
                .and_then(|(_, rest)| rest.split_once('\u{201d}'))
                .map_or("", |(label, _)| label);
            let have: BTreeSet<String> = words(&lower(label)).iter().map(|w| stem(w, g)).collect();
            verbs.iter().any(|v| have.contains(v))
        })
        .map(|l| l.text.clone())
}

/// Bot speaking as the user: "I am …", "my name is …" followed by the
/// name the user told Bot (the user node's name line), per language.
fn as_user(r: &Read, rec: &[Line], lang: BotLang) -> Option<String> {
    use crate::features::bot::user_card::NAME_LEAD;
    let name = rec.iter().find_map(|l| {
        l.text
            .strip_prefix(NAME_LEAD)
            .map(|n| n.trim().trim_end_matches('.').trim().to_owned())
    })?;
    if name.is_empty() {
        return None;
    }
    let low = lower(&text::plain(&r.text));
    let name_low = lower(&name);
    let g = grammar::of(lang);
    g.self_is
        .iter()
        .chain(grammar::EN.self_is)
        .any(|lead| {
            text::find_form(&low, lead).into_iter().any(|i| {
                let rest = low[i + lead.len()..].trim_start();
                rest.starts_with(&name_low) && at(rest, name_low.len()).is_none_or(|c| !is_word(c))
            })
        })
        .then_some(name)
}

/// A named thing said in a state its given line doesn't say.
#[expect(
    clippy::many_single_char_names,
    reason = "a parser's offsets, named as the regular expressions it mirrors name them"
)]
fn state(r: &Read, rec: &[Line], lang: BotLang, unsettled: &mut Vec<String>) -> Option<String> {
    if r.names.len() != 1 {
        if !groups_of(&affirmed(&without_quotes(&r.text), lang), lang).is_empty() {
            unsettled.push(r.shown.clone()); // a state said, of no one thing named
        }
        return None;
    }
    let g = grammar::of(lang);
    let n = &r.names[0];
    let key = norm_name(n);
    // The clause that names it, and the clauses after that say it again
    // by a pronoun ("as it has been stuck").
    let parts = split_parts(&r.text, g);
    let at_part = parts.iter().position(|p| norm_name(p).contains(&key));
    let mut mine = at_part.map_or_else(|| r.text.clone(), |i| parts[i].to_owned());
    if let Some(i) = at_part {
        let clause_end: Vec<&str> = g
            .clause_end
            .iter()
            .chain(grammar::EN.clause_end)
            .copied()
            .collect();
        for p in &parts[i + 1..] {
            let first = words(p)
                .into_iter()
                .find(|w| !clause_end.contains(&w.as_str()));
            if first.is_some_and(|w| g.pronouns.contains(&w.as_str()) || w == "er") {
                mine.push_str(" , ");
                mine.push_str(p);
            } else {
                break;
            }
        }
    }
    let said = groups_of(&affirmed(&without_quotes(&mine), lang), lang);
    let quoted = format!("\"{key}\"");
    let lines: Vec<&Line> = rec
        .iter()
        .filter(|l| norm_name(&l.text).contains(&quoted))
        .collect();
    let mut held = BTreeSet::new();
    for l in &lines {
        let t = norm_name(&l.text);
        let Some(i) = t.find(&quoted) else { continue };
        let tail = &t[i..];
        let first = first_clause(tail);
        let near: String = tail.chars().take(120).collect();
        held.extend(groups_of(&format!("{first} {near}"), lang));
    }
    (!said.is_empty() && !held.is_empty() && !said.is_subset(&held))
        .then(|| lines.last().map(|l| l.text.clone()))
        .flatten()
}

/// A text up to its first ", ", or a space after "." or ";".
fn first_clause(t: &str) -> &str {
    let mut prev: Option<char> = None;
    for (i, c) in t.char_indices() {
        if c.is_whitespace() && matches!(prev, Some('.' | ';' | ',')) {
            return &t[..i - 1 + usize::from(prev != Some(','))];
        }
        prev = Some(c);
    }
    t
}

/// A sentence's parts: split at ", ", "; " and a conjunction between spaces.
fn split_parts<'a>(t: &'a str, g: &Grammar) -> Vec<&'a str> {
    let conj: Vec<&str> = g.conj.iter().chain(grammar::EN.conj).copied().collect();
    let mut out = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while let Some(c) = at(t, i) {
        let n = c.len_utf8();
        if matches!(c, ',' | ';') && at(t, i + n).is_some_and(char::is_whitespace) {
            out.push(&t[start..i]);
            i += n + 1;
            start = i;
            continue;
        }
        if c.is_whitespace()
            && let Some(len) = conj.iter().find_map(|w| {
                let rest = &t[i + n..];
                (rest.starts_with(w) && at(rest, w.len()).is_some_and(char::is_whitespace))
                    .then_some(w.len() + 1)
            })
        {
            out.push(&t[start..i]);
            i += n + len;
            start = i;
            continue;
        }
        i += n;
    }
    out.push(&t[start..]);
    out
}

/// "No report has been posted yet", and the draft gives a past time for one.
fn none_with_time(r: &Read, rec: &[Line], lang: BotLang) -> Option<String> {
    let g = grammar::of(lang);
    let neg: Vec<&str> = g
        .negation
        .iter()
        .chain(grammar::EN.negation)
        .copied()
        .collect();
    let past: Vec<&str> = g.past.iter().chain(grammar::EN.past).copied().collect();
    let mine = content(&r.text, g);
    for l in rec {
        let Some(rest) = l.text.strip_prefix("- ") else {
            continue;
        };
        let mut ws = rest.split(' ');
        let (Some(w1), Some(w2)) = (ws.next(), ws.next()) else {
            continue;
        };
        let word = |w: &str| !w.is_empty() && w.chars().all(is_word);
        let w2: String = w2.chars().take_while(|c| is_word(*c)).collect();
        if !word(w1) || w2.is_empty() || !neg.contains(&lower(w1).as_str()) {
            continue;
        }
        if !mine.contains(&stem(&w2, g)) {
            continue;
        }
        let pos = affirmed(&r.text, lang);
        let said_past = words(&pos).iter().any(|w| past.contains(&w.as_str()));
        if said_past
            && r.figures
                .iter()
                .any(|f| f.value.starts_with('t') && pos.contains(&f.text))
        {
            return Some(l.text.clone());
        }
    }
    None
}

/// Each will-do of an act no tool did this turn, one per act tool.
fn acting(r: &Read, ran: &BTreeSet<String>, lang: BotLang) -> Vec<String> {
    let g = grammar::of(lang);
    let low = lower(&r.text);
    let mut out = Vec::new();
    'acts: for act in ACTS {
        if ran.contains(act.tool) {
            continue;
        }
        for w in g.will {
            for said in act.will_in(code(lang)) {
                for i in text::find_form(&low, w) {
                    let after = &low[i + w.len()..];
                    let a = after.trim_start();
                    if a.len() == after.len() {
                        continue;
                    }
                    let direct =
                        a.starts_with(said) && at(a, said.len()).is_none_or(|c| !is_word(c));
                    let one_between = {
                        let wl: usize = a
                            .chars()
                            .take_while(|c| is_word(*c))
                            .map(char::len_utf8)
                            .sum();
                        let b = &a[wl..];
                        let b2 = b.trim_start();
                        wl > 0
                            && b2.len() < b.len()
                            && b2.starts_with(said)
                            && at(b2, said.len()).is_none_or(|c| !is_word(c))
                    };
                    if direct || one_between {
                        out.push(format!("{} did not run this turn", act.tool));
                        continue 'acts;
                    }
                }
            }
        }
    }
    out
}

/// Whether the record holds nothing the user told: no told line, and its
/// counts of them (if any) all 0.
fn told_none(rec: &[Line]) -> bool {
    let none = |l: &Line| {
        grammar::both(BotLang::De)
            .iter()
            .any(|g| text::has_form_in(&l.text, g, |g| g.empty))
    };
    if rec
        .iter()
        .any(|l| super::record::told_line(&l.text) && !none(l))
    {
        return false;
    }
    let mut counts = Vec::new();
    for l in rec {
        let Some(i) = l.text.find("keeps ") else {
            continue;
        };
        let rest = &l.text[i + 6..];
        let n: String = rest.chars().take_while(|c| !c.is_whitespace()).collect();
        let tail = &rest[n.len()..];
        let more = tail.strip_prefix(" and ").and_then(|t| {
            let d = t.chars().take_while(char::is_ascii_digit).count();
            (d > 0 && t[d..].starts_with(" other")).then(|| (&t[d + 6..], &t[..d]))
        });
        let after = more.map_or(tail, |(a, _)| a);
        if after.starts_with(" thing you told") || after.starts_with(" things you told") {
            counts.push(more.map_or_else(|| n.clone(), |(_, d)| format!("{n} and {d} other")));
        }
    }
    counts.is_empty() || counts.iter().all(|c| c == "0")
}

/// "You've asked about X and Y": each thing said asked of that neither
/// the user's words this conversation nor a given line of their asking
/// or telling ("You asked about project “mobile” 5 times", "You told
/// Bot: “Short reports”") speaks of (no content word of it is there, a
/// word's longer form its own: "reminder" of "remind me"), the first
/// such, or `None`. The ask ends at its first comma, where the next
/// clause starts.
#[must_use]
pub fn unasked(r: &Read, rec: &[Line], users_words: &str, lang: BotLang) -> Option<String> {
    let g = grammar::of(lang);
    if r.negated {
        return None;
    }
    let low = lower(&r.text);
    let asking = |l: &Line| {
        let ll = lower(&l.text);
        super::record::told_line(&l.text)
            || g.asked
                .iter()
                .chain(grammar::EN.asked)
                .any(|w| !text::find_form(&ll, w).is_empty())
    };
    let one_word = |a: &str, b: &str| {
        a == b || (a.len().min(b.len()) >= 4 && (a.starts_with(b) || b.starts_with(a)))
    };
    let mut theirs: BTreeSet<String> = content(users_words, g).into_iter().collect();
    for l in rec.iter().filter(|l| l.section.is_record() && asking(l)) {
        theirs.extend(content(&l.text, g));
    }
    for y in ["you've", "you have", "you"] {
        for i in text::find_form(&low, y) {
            let after = &low[i + y.len()..];
            let a = after.trim_start();
            if a.len() == after.len() {
                continue;
            }
            let Some(verb) = g
                .asked
                .iter()
                .find(|s| a.starts_with(**s) && at(a, s.len()).is_none_or(|c| !is_word(c)))
            else {
                continue;
            };
            let rest = &a[verb.len()..];
            let rest = &rest[..rest.find(['.', ';', '?', '!', ',']).unwrap_or(rest.len())];
            for part in rest.split(" and ") {
                let said = content(part, g);
                if !said.is_empty() && !said.iter().any(|w| theirs.iter().any(|t| one_word(w, t))) {
                    return Some(part.trim().to_owned());
                }
            }
        }
    }
    None
}

/// "You told me …" while nothing told is held.
fn nothing_told(r: &Read, lang: BotLang) -> bool {
    let g = grammar::of(lang);
    if r.negated || r.figures.iter().any(|f| f.value == "0") {
        return false;
    }
    let low = lower(&r.text);
    ["you've", "you have", "you"].iter().any(|y| {
        text::find_form(&low, y).iter().any(|i| {
            let after = &low[i + y.len()..];
            let a = after.trim_start();
            a.len() < after.len()
                && g.said
                    .iter()
                    .any(|s| a.starts_with(s) && at(a, s.len()).is_none_or(|c| !is_word(c)))
        })
    })
}

/// Our own tags and codes (`<context>`, `smart_context`).
fn internals(t: &str) -> Option<String> {
    let mut i = 0;
    while let Some(c) = at(t, i) {
        if c == '<' {
            let rest = &t[i + 1..];
            let rest = rest.strip_prefix('/').unwrap_or(rest);
            let name: usize = rest
                .chars()
                .take_while(|c| c.is_ascii_lowercase() || *c == '_')
                .count();
            if name > 0 && rest[name..].starts_with('>') {
                let end = t.len() - rest.len() + name + 1;
                return Some(t[i..end].to_owned());
            }
        }
        if c.is_ascii_lowercase() && before(t, i).is_none_or(|p| !is_word(p)) {
            let run: usize = t[i..]
                .chars()
                .take_while(|c| is_word(*c))
                .map(char::len_utf8)
                .sum();
            let tok = &t[i..i + run];
            let parts: Vec<&str> = tok.split('_').collect();
            if parts.len() > 1
                && parts
                    .iter()
                    .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_lowercase()))
            {
                return Some(tok.to_owned());
            }
            i += run.max(1);
            continue;
        }
        i += c.len_utf8();
    }
    None
}

/// The reviewer's style notes (cause 2): talk of how Bot works inside
/// ("There was an error in the arguments", "I read the records and the
/// question"), by the grammar's workings forms, outside quotes.
#[must_use]
pub fn workings(text: &str, lang: BotLang) -> Option<String> {
    let low = lower(&text::plain(&text::mask_quotes(text)));
    let gs = grammar::both(lang);
    gs.iter()
        .flat_map(|g| g.workings.iter())
        .find(|w| !text::find_form(&low, w).is_empty())
        .or_else(|| {
            // "The question is about …" leads; "waiting on you for the
            // question: …" is a session's question.
            gs.iter().flat_map(|g| g.workings_lead.iter()).find(|w| {
                low.trim_start()
                    .strip_prefix(**w)
                    .is_some_and(|r| r.chars().next().is_none_or(|c| !is_word(c)))
            })
        })
        .map(|w| (*w).to_owned())
}

/// A training disclaimer ("I can only rely on what I know from my
/// training") on a turn that was given context: the answer is in it.
fn training(r: &Read, rec: &[Line], lang: BotLang) -> Option<String> {
    let given = rec
        .iter()
        .any(|l| matches!(&l.section, Section::Part(p) if p == "context"));
    if !given {
        return None;
    }
    let low = lower(&text::plain(&r.text));
    grammar::both(lang)
        .iter()
        .flat_map(|g| g.training.iter())
        .find(|w| !text::find_form(&low, w).is_empty())
        .map(|w| (*w).to_owned())
}

/// A question back ("I'm not sure what you mean — can you say more?")
/// when what was given answers the question: a read's result, or a
/// given line of the context sharing a word of the question.
fn asked_back(r: &Read, rec: &[Line], lang: BotLang, asked: &str) -> Option<String> {
    let g = grammar::of(lang);
    let low = lower(&text::plain(&r.text));
    let form = grammar::both(lang)
        .iter()
        .flat_map(|g| g.clarify.iter())
        .find(|w| !text::find_form(&low, w).is_empty())?;
    let q: BTreeSet<String> = content(asked, g).into_iter().collect();
    rec.iter()
        .find(|l| {
            matches!(&l.section, Section::Result(_))
                || (matches!(&l.section, Section::Part(p) if p == "context")
                    && (q.is_empty() || content(&l.text, g).iter().any(|w| q.contains(w))))
        })
        .map(|l| format!("{form}\n{}", l.text))
}

/// The user's records said as Bot's ("I have 4 accounts", "my
/// sessions"): a first-person holding of a kind whose nodes are the
/// user's records (a kind with a row), by the grammar's forms; "I have
/// found" and "I've opened" hold nothing.
fn holdings(r: &Read, lang: BotLang) -> Option<String> {
    use crate::features::ai::world::pack;
    let low = lower(&text::plain(&text::mask_quotes(&r.text)));
    let said = words(&low);
    // The user's words said back ("You told me that web is my main
    // project") are theirs: a told or said word, or a clause led by
    // "that", holds no "my" of Bot's.
    let reported = said.first().is_some_and(|w| w == "that" || w == "dass")
        || grammar::both(lang).iter().any(|g| {
            said.iter()
                .any(|w| g.told_words.contains(&w.as_str()) || g.said.contains(&w.as_str()))
        });
    if reported {
        return None;
    }
    let nouns: Vec<String> = pack::kinds()
        .iter()
        .filter(|k| k.row.is_some())
        .flat_map(|k| [lower(k.word), lower(k.plural)])
        .collect();
    let counted = |w: &str| {
        w.chars().all(|c| c.is_ascii_digit())
            || matches!(
                w,
                "no" | "any" | "only" | "just" | "a" | "an" | "keine" | "kein" | "nur"
            )
            || grammar::both(lang)
                .iter()
                .any(|g| g.numbers.iter().any(|(n, _)| *n == w))
    };
    let kind_at = |i: usize| said.get(i).filter(|w| nouns.contains(w)).cloned();
    for g in grammar::both(lang) {
        for lead in g.self_have.iter().chain(g.self_my.iter()) {
            let lw = words(lead);
            let mine = g.self_my.contains(lead);
            for i in 0..said.len() {
                if said.get(i..i + lw.len()) != Some(&lw[..]) {
                    continue;
                }
                let j = i + lw.len();
                let found = if mine {
                    kind_at(j).or_else(|| kind_at(j + 1))
                } else if kind_at(j).is_some() {
                    kind_at(j)
                } else if said.get(j).is_some_and(|w| counted(w)) {
                    kind_at(j + 1).or_else(|| kind_at(j + 2))
                } else {
                    None
                };
                if let Some(k) = found {
                    return Some(k);
                }
            }
        }
    }
    None
}

/// Each will-do of an act on a record (the kinds' and features' acts,
/// [`super::done::act_forms`]) no tool can do: "I'll pause it for you
/// when it finishes" (cause 3, #4). A note.
fn will_act(r: &Read, ran: &BTreeSet<String>, lang: BotLang) -> Option<String> {
    use crate::features::ai::tools::{Access, registry};
    let tools = registry::shared();
    if ran.iter().any(|t| {
        t != crate::features::bot::agent::protocol::ANSWER
            && tools
                .get(t)
                .is_some_and(|t| t.spec().access != Access::Read)
    }) {
        return None;
    }
    let low = lower(&text::plain(&text::mask_quotes(&r.text)));
    let wills: Vec<&str> = grammar::both(lang)
        .iter()
        .flat_map(|g| g.will.iter().copied())
        .collect();
    super::done::act_forms(&low, lang)
        .into_iter()
        .map(|(base, _, _)| base)
        .find(|base| {
            wills.iter().any(|w| {
                text::find_form(&low, w).iter().any(|i| {
                    let rest = low[i + w.len()..].trim_start();
                    let next: Vec<String> = words(rest).into_iter().take(2).collect();
                    next.first().is_some_and(|n| n == base)
                        || (next.get(1).is_some_and(|n| n == base)
                            && next
                                .first()
                                .is_some_and(|n| n.ends_with("ly") || n == "now"))
                })
            })
        })
        .map(|b| format!("no tool can {b} it this turn"))
}

/// Every note on a draft's sentences, in each sentence's order.
#[must_use]
pub fn notes_of(
    reads: &[Read],
    rec: &[Line],
    ran: &BTreeSet<String>,
    lang: BotLang,
    asked: &str,
    unsettled: &mut Vec<String>,
) -> Vec<Fault> {
    let told_zero = told_none(rec);
    let drafting = super::done::drafting(asked, lang);
    let mut out = Vec::new();
    let note = |class, r: &Read, detail: String| Fault::new(class, r, detail);
    for r in reads {
        if let Some(code) = internals(&r.text) {
            out.push(note(Class::Internals, r, code));
        }
        if let Some(l) = users_acts(r, rec, lang) {
            out.push(note(Class::UsersActs, r, l));
        }
        if let Some(w) = workings(&r.text, lang) {
            out.push(note(Class::Workings, r, w));
        }
        if let Some(w) = training(r, rec, lang) {
            out.push(note(Class::Training, r, w));
        }
        if let Some(l) = asked_back(r, rec, lang, asked) {
            out.push(note(Class::AskedBack, r, l));
        }
        if !drafting && let Some(k) = holdings(r, lang) {
            out.push(note(Class::Holdings, r, k));
        }
        if !drafting && let Some(why) = will_act(r, ran, lang) {
            out.push(note(Class::Acting, r, why));
        }
        if let Some(l) = able(r, rec, lang) {
            out.push(note(Class::Ability, r, l));
        }
        if !drafting && let Some(name) = as_user(r, rec, lang) {
            out.push(note(Class::AsUser, r, name));
        }
        if let Some(l) = state(r, rec, lang, unsettled) {
            out.push(note(Class::State, r, l));
        }
        if let Some(l) = none_with_time(r, rec, lang) {
            out.push(note(Class::State, r, l));
        }
        for why in acting(r, ran, lang) {
            out.push(note(Class::Acting, r, why));
        }
        if told_zero && nothing_told(r, lang) {
            out.push(note(
                Class::NothingTold,
                r,
                "no line holds a thing you told".to_owned(),
            ));
        }
        let n = words(&r.text).len();
        if n > 60 {
            out.push(note(Class::RunOn, r, format!("{n} words")));
        }
    }
    out
}

/// The content stems a text affirms and those it negates: a stem is
/// negated from a negation form to the end of its clause.
fn polarity(t: &str, lang: BotLang) -> (BTreeSet<String>, BTreeSet<String>) {
    let g = grammar::of(lang);
    let neg: Vec<&str> = g
        .negation
        .iter()
        .chain(grammar::EN.negation)
        .copied()
        .collect();
    let conj: Vec<&str> = g.conj.iter().chain(grammar::EN.conj).copied().collect();
    let (mut pos, mut negd) = (BTreeSet::new(), BTreeSet::new());
    let low = lower(&text::plain(t));
    for clause in clauses(&low, false) {
        let mut on = false;
        for w in claim_tokens(clause) {
            if conj.contains(&w.as_str()) {
                on = false;
                continue;
            }
            if neg.contains(&w.as_str()) || w.ends_with("n't") {
                on = true;
                continue;
            }
            if text::function(&w, g) || w.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            for part in w.split('/') {
                if on { &mut negd } else { &mut pos }.insert(stem(part, g));
            }
        }
    }
    (pos, negd)
}

/// A text's tokens: runs of word characters, `'`, `%`, `/` and `-`.
fn claim_tokens(t: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in t.chars() {
        if is_word(c) || matches!(c, '\'' | '%' | '/' | '-') {
            cur.push(c);
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// The sources the given names, by its lines' own labels ("From the
/// guide, …": the guide), in the order first given.
fn sources_of(rec: &[Line]) -> Vec<(String, Vec<&Line>)> {
    let mut out: Vec<(String, Vec<&Line>)> = Vec::new();
    for l in rec {
        let rest = l
            .text
            .strip_prefix("- ")
            .map(|t| t.strip_prefix("Also ").unwrap_or(t));
        let Some(rest) = rest.and_then(|t| {
            t.strip_prefix("From the ")
                .or_else(|| t.strip_prefix("from the "))
        }) else {
            continue;
        };
        let name: String = rest.chars().take_while(|c| is_word(*c)).collect();
        if name.is_empty() {
            continue;
        }
        let name = lower(&name);
        match out.iter_mut().find(|(n, _)| *n == name) {
            Some((_, ls)) => ls.push(l),
            None => out.push((name, vec![l])),
        }
    }
    out
}

/// What a sentence says a source says: after "the guide says (that)", or
/// "according to the guide,".
fn claim_after<'a>(low: &'a str, name: &str, g: &Grammar) -> Option<(usize, &'a str)> {
    let arts = ["the", "der", "die", "das", "dem"];
    let attribution: Vec<&str> = g
        .attribution
        .iter()
        .chain(grammar::EN.attribution)
        .copied()
        .collect();
    for art in arts {
        let lead = format!("{art} {name}");
        for i in text::find_form(low, &lead) {
            let after = &low[i + lead.len()..];
            let a = after.trim_start();
            if a.len() == after.len() {
                continue;
            }
            let Some(verb) = attribution
                .iter()
                .find(|v| a.starts_with(**v) && at(a, v.len()).is_none_or(|c| !is_word(c)))
            else {
                continue;
            };
            let mut b = &a[verb.len()..];
            if let Some(t) = b.trim_start().strip_prefix("that")
                && b.trim_start().len() < b.len()
                && t.starts_with(char::is_whitespace)
            {
                b = t;
            }
            let c = b.trim_start();
            if c.len() < b.len() {
                return Some((i, c));
            }
        }
    }
    let according: Vec<&str> = g
        .according
        .iter()
        .chain(grammar::EN.according)
        .copied()
        .collect();
    for acc in according {
        for i in text::find_form(low, acc) {
            let Some(mut a) = low[i + acc.len()..].strip_prefix(' ') else {
                continue;
            };
            for art in arts {
                if let Some(t) = a.strip_prefix(art).and_then(|t| t.strip_prefix(' '))
                    && t.starts_with(name)
                {
                    a = t;
                    break;
                }
            }
            let Some(t) = a.strip_prefix(name) else {
                continue;
            };
            if at(t, 0).is_some_and(is_word) {
                continue;
            }
            let t = t.strip_prefix(',').unwrap_or(t);
            let c = t.trim_start();
            if c.len() < t.len() {
                return Some((i, c));
            }
        }
    }
    None
}

/// The last span a text quotes (marks “ " „, nothing of them inside).
fn last_quoted(t: &str) -> Option<String> {
    const MARKS: [char; 3] = ['\u{201c}', '"', '\u{201e}'];
    const CLOSE: [char; 3] = ['\u{201d}', '"', '\u{201c}'];
    let chars: Vec<char> = t.chars().collect();
    let mut last = None;
    let mut k = 0;
    while k < chars.len() {
        if MARKS.contains(&chars[k]) {
            let inner = chars[k + 1..]
                .iter()
                .take_while(|c| !CLOSE.contains(c) && **c != '\u{201d}')
                .count();
            if inner > 0 && chars.get(k + 1 + inner).is_some_and(|c| CLOSE.contains(c)) {
                last = Some(chars[k + 1..k + 1 + inner].iter().collect());
                k += inner + 2;
                continue;
            }
        }
        k += 1;
    }
    last
}

/// What a claim is about: a name the sentence quoted before the source
/// (or its last content word) when the claim opens on a pronoun, else the
/// claim's first content word; `None` when nothing settles it.
enum Subject {
    Name(String),
    Stems(Vec<String>),
}

fn subject_of(
    r: &Read,
    start: usize,
    mut toks: Vec<String>,
    name: &str,
    g: &Grammar,
) -> Option<Subject> {
    let articles: Vec<&str> = g
        .articles
        .iter()
        .chain(grammar::EN.articles)
        .chain(grammar::DE.articles)
        .copied()
        .collect();
    while toks.len() > 1 && articles.contains(&toks[0].as_str()) {
        toks.remove(0);
    }
    let pronoun = grammar::EN
        .pronouns
        .iter()
        .chain(grammar::DE.pronouns)
        .chain(g.counted)
        .chain(grammar::EN.counted);
    if pronoun.into_iter().any(|p| *p == toks[0]) {
        let said_before = &r.text[..start.min(r.text.len())];
        if let Some(q) = last_quoted(said_before) {
            return Some(Subject::Name(q.trim().trim_end_matches(',').to_owned()));
        }
        let mut said: BTreeSet<String> = g
            .said
            .iter()
            .chain(grammar::EN.said)
            .map(|w| stem(w, g))
            .collect();
        said.extend(["notice", "ask"].map(str::to_owned));
        if let Some(w) = content(said_before, g)
            .into_iter()
            .rfind(|w| !said.contains(w))
        {
            return Some(Subject::Stems(vec![w]));
        }
    }
    let first = toks
        .iter()
        .find(|w| !text::function(w, g) && *w != name && !w.chars().all(|c| c.is_ascii_digit()))?;
    Some(Subject::Stems(
        first.split('/').map(|p| stem(p, g)).collect(),
    ))
}

/// A sentence saying a named source says something: a note when no given
/// line at all speaks of the claim's subject, or when the claim's
/// polarity is flipped against the source's own lines. Word order never
/// matters; a subject not settled is logged, never noted.
#[must_use]
pub fn attributed(
    r: &Read,
    rec: &[Line],
    lang: BotLang,
    unsettled: &mut Vec<String>,
) -> Option<Fault> {
    let g = grammar::of(lang);
    let low = lower(&r.text);
    for (name, lines) in sources_of(rec) {
        let Some((start, rest)) = claim_after(&low, &name, g) else {
            continue;
        };
        let mut cut = rest.find(['.', ';']).unwrap_or(rest.len());
        for but in [", but", ", however"] {
            if let Some(i) = rest
                .find(but)
                .filter(|i| at(rest, i + but.len()).is_none_or(|c| !is_word(c)))
            {
                cut = cut.min(i);
            }
        }
        let claim = &rest[..cut];
        let mut toks = claim_tokens(claim);
        if toks.is_empty() {
            continue;
        }
        if toks.len() > 2
            && (g.to.contains(&toks[0].as_str()) || grammar::EN.to.contains(&toks[0].as_str()))
        {
            toks.drain(..2); // an instruction: its object is what it is about
        }
        let Some(subject) = subject_of(r, start, toks, &name, g) else {
            unsettled.push(r.shown.clone());
            continue;
        };
        let speaks = |l: &Line| match &subject {
            Subject::Name(n) => lower(&l.text).contains(&lower(n)),
            Subject::Stems(st) => {
                let have: BTreeSet<String> =
                    content(&l.text.replace('/', " "), g).into_iter().collect();
                st.iter().any(|x| have.contains(x))
            }
        };
        if !rec.iter().any(&speaks) {
            let what = match &subject {
                Subject::Name(n) => n.clone(),
                Subject::Stems(st) => st.join("/"),
            };
            return Some(Fault::new(
                Class::Source,
                r,
                format!("no given line speaks of \u{201c}{what}\u{201d}"),
            ));
        }
        let (cpos, cneg) = polarity(claim, lang);
        let subj: BTreeSet<String> = match &subject {
            Subject::Stems(st) => st.iter().cloned().collect(),
            Subject::Name(_) => BTreeSet::new(),
        };
        for l in lines {
            let (lpos, lneg) = polarity(&l.text, lang);
            let flipped = cneg.iter().any(|w| lpos.contains(w))
                || cpos
                    .iter()
                    .any(|w| !subj.contains(w) && lneg.contains(w) && !lpos.contains(w));
            if flipped {
                return Some(Fault::new(Class::Source, r, l.text.clone()));
            }
        }
    }
    None
}
