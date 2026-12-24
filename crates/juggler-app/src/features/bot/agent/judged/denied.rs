//! A sentence that says Bot, or its records, lacks a thing (§3.6, the
//! reviewer's four conditions). Hard when all hold: Bot, its records or
//! "there" lacks it; the whole object resolves to given lines (owner
//! included; "of you" to the user's node, told and noticed apart); that
//! line holds something; the sentence doesn't go on to give the held
//! value or a route. A "can't `<act>`" is hard only when an ability line
//! says Bot does that act on that thing. A line that settles it (one
//! saying there is none, or the user's own route) passes it; an object
//! that doesn't resolve is never judged; what's left is a note.

use std::collections::BTreeSet;

use super::grammar::{self, DenyForm, Grammar};
use super::holds;
use super::reader::{self, Read};
use super::record::{Line, Section};
use super::text::{self, at, before, content, is_word, lower, stem, words};
use crate::features::ai::world::pack::{kind as pack_kind, kinds as pack_kinds};
use crate::features::bot::abilities::{BOT_DOES, ROW_OPENS, USER_DOES};
use crate::features::bot::dto::BotLang;
use crate::features::bot::features::BY_TELLING_ME;

/// A denial found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Denial {
    /// Hard (else a note).
    pub hard: bool,
    /// The record lines that hold the denied thing, nearest first (up to
    /// three), or the ability line.
    pub lines: Vec<String>,
}

/// A denial form found in a sentence.
#[derive(Clone, Debug)]
struct Found {
    start: usize,
    end: usize,
    /// Where its negation starts.
    neg: Option<usize>,
    /// Its verb: where, and the word.
    verb: Option<(usize, String)>,
    /// "Can't".
    modal: bool,
}

/// `phrase` at `i` in `low`, its spaces matching any run of spaces.
fn lit(low: &str, i: usize, phrase: &str) -> Option<usize> {
    let mut j = i;
    for (k, part) in phrase.split(' ').enumerate() {
        if k > 0 {
            let n = ws(low, j);
            if n == j {
                return None;
            }
            j = n;
        }
        if !low.get(j..)?.starts_with(part) {
            return None;
        }
        j += part.len();
    }
    Some(j)
}

fn ws(low: &str, i: usize) -> usize {
    i + low.get(i..).map_or(0, |t| {
        t.chars()
            .take_while(|c| c.is_whitespace())
            .map(char::len_utf8)
            .sum()
    })
}

fn word_end(low: &str, i: usize) -> Option<usize> {
    let n: usize = low
        .get(i..)?
        .chars()
        .take_while(|c| is_word(*c))
        .map(char::len_utf8)
        .sum();
    (n > 0).then_some(i + n)
}

fn ends_word(low: &str, e: usize) -> bool {
    at(low, e).is_none_or(|c| !is_word(c))
}

/// One of `list` at `i`, in the list's order.
/// A subject of `subjects` at `i`, a space, then one of `verbs` followed
/// by a space: the verb's start and end.
fn subject_then_verb(
    low: &str,
    i: usize,
    subjects: &[&str],
    verbs: &[&str],
) -> Option<(usize, usize)> {
    let j = one_of(low, i, subjects)?;
    let v = ws(low, j);
    if v == j {
        return None;
    }
    let ve = verbs
        .iter()
        .find_map(|w| lit(low, v, w).filter(|e| ws(low, *e) > *e))?;
    Some((v, ve))
}

/// The end of one of `negs` standing as whole words at `n`.
fn neg_end(low: &str, n: usize, negs: &[&str]) -> Option<usize> {
    negs.iter()
        .find_map(|w| lit(low, n, w).filter(|e| ends_word(low, *e)))
}

/// A denial found over `start..end`, its negation at `neg` after the verb
/// at `v..ve` (never modal).
fn negated_verb(
    low: &str,
    (start, end): (usize, usize),
    neg: usize,
    (v, ve): (usize, usize),
) -> Found {
    Found {
        start,
        end,
        neg: Some(neg),
        verb: Some((v, low[v..ve].to_owned())),
        modal: false,
    }
}

fn one_of(low: &str, i: usize, list: &[&str]) -> Option<usize> {
    list.iter().find_map(|p| lit(low, i, p))
}

/// Past an adverb ("really") at `j` that a word follows.
fn past_adverb(low: &str, j: usize) -> usize {
    match word_end(low, j) {
        Some(e)
            if low[j..e].ends_with("ly")
                && ws(low, e) > e
                && word_end(low, ws(low, e)).is_some() =>
        {
            ws(low, e)
        }
        _ => j,
    }
}

/// The form at `i`, if it matches there.
#[expect(
    clippy::too_many_lines,
    reason = "one arm per denial form, each read whole"
)]
fn form_at(low: &str, i: usize, form: &DenyForm) -> Option<Found> {
    match form {
        DenyForm::Aux { subjects, negs } => {
            let j = one_of(low, i, subjects)?;
            let j2 = ws(low, j);
            if j2 == j {
                return None;
            }
            let neg_at = j2;
            let mut j = negs
                .iter()
                .find_map(|n| lit(low, j2, n).filter(|e| ws(low, *e) > *e))?;
            j = ws(low, j);
            // An adverb ("really"), "yet", "been", each maybe.
            j = past_adverb(low, j);
            for skip in ["yet", "been"] {
                if let Some(e) =
                    lit(low, j, skip).filter(|e| ws(low, *e) > *e && ends_word(low, *e))
                {
                    j = ws(low, e);
                }
            }
            let e = word_end(low, j)?;
            Some(Found {
                start: i,
                end: e,
                neg: Some(neg_at),
                verb: Some((j, low[j..e].to_owned())),
                modal: false,
            })
        }
        DenyForm::Cannot { subjects, cans } => {
            let j = one_of(low, i, subjects)?;
            let j = ws(low, j);
            let mut j = cans
                .iter()
                .find_map(|c| lit(low, j, c).filter(|e| ws(low, *e) > *e))?;
            j = ws(low, j);
            j = past_adverb(low, j);
            let e = word_end(low, j)?;
            Some(Found {
                start: i,
                end: e,
                neg: None,
                verb: Some((j, low[j..e].to_owned())),
                modal: true,
            })
        }
        DenyForm::HaveNo {
            subjects,
            verbs,
            negs,
        } => {
            let (v, ve) = subject_then_verb(low, i, subjects, verbs)?;
            let n = ws(low, ve);
            let e = neg_end(low, n, negs)?;
            Some(negated_verb(low, (i, e), n, (v, ve)))
        }
        DenyForm::VerbThenNeg {
            subjects,
            verbs,
            negs,
        } => {
            let (v, ve) = subject_then_verb(low, i, subjects, verbs)?;
            let n0 = ws(low, ve);
            let neg_at = |n: usize| neg_end(low, n, negs);
            // One word may stand between ("ich habe leider keine").
            let one_more = word_end(low, n0).map(|e| ws(low, e)).filter(|n| *n > n0);
            let (n, e) = one_more
                .and_then(|n| neg_at(n).map(|e| (n, e)))
                .or_else(|| neg_at(n0).map(|e| (n0, e)))?;
            Some(negated_verb(low, (i, e), n, (v, ve)))
        }
        DenyForm::CanThenNeg {
            subjects,
            cans,
            negs,
        } => {
            let j = one_of(low, i, subjects)?;
            let c = ws(low, j);
            if c == j {
                return None;
            }
            let ce = cans
                .iter()
                .find_map(|w| lit(low, c, w).filter(|e| ws(low, *e) > *e))?;
            let mut starts = vec![ws(low, ce)];
            for _ in 0..2 {
                let last = *starts.last()?;
                if let Some(e) = word_end(low, last) {
                    let n = ws(low, e);
                    if n > e {
                        starts.push(n);
                    }
                }
            }
            starts.reverse(); // most words between first, as the pattern tries
            for n in starts {
                if let Some(ne) = negs
                    .iter()
                    .find_map(|w| lit(low, n, w).filter(|e| ws(low, *e) > *e))
                {
                    let v = ws(low, ne);
                    if let Some(e) = word_end(low, v) {
                        return Some(Found {
                            start: i,
                            end: e,
                            neg: Some(n),
                            verb: Some((v, low[v..e].to_owned())),
                            modal: true,
                        });
                    }
                }
            }
            None
        }
        DenyForm::There { forms } => forms.iter().find_map(|(lead, neg)| {
            let j = lit(low, i, lead)?;
            let n = ws(low, j);
            if n == j {
                return None;
            }
            let e = lit(low, n, neg).filter(|e| ends_word(low, *e))?;
            Some(Found {
                start: i,
                end: e,
                neg: Some(n),
                verb: None,
                modal: false,
            })
        }),
    }
}

/// Every denial form a (masked, lowered) sentence holds, by where each
/// starts: each form read left to right, none over itself.
fn forms(low: &str, lang: BotLang) -> Vec<Found> {
    let mut out = Vec::new();
    for g in grammar::both(lang) {
        for form in g.deny {
            let mut i = 0;
            let mut last_end = 0;
            while i < low.len() {
                if !low.is_char_boundary(i) || i < last_end || before(low, i).is_some_and(is_word) {
                    i += 1;
                    continue;
                }
                if let Some(f) = form_at(low, i, form) {
                    last_end = f.end;
                    out.push(f);
                }
                i += 1;
            }
        }
    }
    out.sort_by_key(|f| f.start);
    out
}

/// Whether the phrase from a denial's verb to the sentence's end is a
/// question of the user's said back: the whole phrase (three words at
/// least, one of them the user naming themself: "me", "mich") in one
/// question of theirs, this turn's or the thread's, whatever its order.
fn echoed(from: &str, rec: &[Line], g: &Grammar) -> bool {
    let end = from.find(['.', '?', '!', ';']).unwrap_or(from.len());
    let phrase = words(&lower(&from[..end]));
    let selves: Vec<&str> = g
        .user_self
        .iter()
        .chain(grammar::EN.user_self)
        .copied()
        .collect();
    if phrase.len() < 3 || !phrase.iter().any(|w| selves.contains(&w.as_str())) {
        return false;
    }
    rec.iter().filter(|l| l.section == Section::Said).any(|l| {
        let asked: BTreeSet<String> = words(&lower(&l.text)).into_iter().collect();
        phrase.iter().all(|w| asked.contains(w))
    })
}

/// A denial's object: from `at` to the clause's end.
fn object_len(masked: &str, at: usize, g: &Grammar) -> usize {
    let rest = &masked[at..];
    let mut cut = [",", ";", ".", ":", "\u{2014}", " \u{2013} ", " - "]
        .iter()
        .filter_map(|c| rest.find(c))
        .min()
        .unwrap_or(rest.len());
    let low = lower(&rest[..cut]);
    for c in g.clause_end {
        if let Some(i) = text::find_form(&low, c).first() {
            cut = cut.min(*i);
        }
    }
    cut
}

/// The owner a denial's object names, one or two words before its "'s",
/// an article before them left out ("your dog's name": "dog"; "last
/// month's numbers": "last month").
fn owner(obj_low: &str) -> Option<String> {
    let mut from = 0;
    while let Some(i) = obj_low
        .get(from..)
        .and_then(|t| t.find("'s"))
        .map(|i| from + i)
    {
        from = i + 2;
        if !ends_word(obj_low, i + 2) {
            continue;
        }
        // The words just before, said with single spaces.
        let head = &obj_low[..i];
        let mut run: Vec<&str> = Vec::new();
        let mut end = head.len();
        loop {
            let w_start = head[..end]
                .char_indices()
                .rev()
                .take_while(|(_, c)| is_word(*c) || *c == '-')
                .last()
                .map(|(k, _)| k);
            let Some(k) = w_start else { break };
            run.push(&head[k..end]);
            if run.len() == 3
                || k == 0
                || !head[..k].ends_with(' ')
                || head[..k - 1].ends_with(char::is_whitespace)
            {
                break;
            }
            end = k - 1;
        }
        if run.is_empty() {
            continue;
        }
        run.reverse();
        let art = |w: &str| matches!(w, "your" | "my" | "the");
        let k = run.len();
        return Some(if k == 3 && art(run[0]) {
            format!("{} {}", run[1], run[2])
        } else if k >= 2 && art(run[k - 2]) {
            run[k - 1].to_owned()
        } else if k >= 2 {
            format!("{} {}", run[k - 2], run[k - 1])
        } else {
            run[0].to_owned()
        });
    }
    None
}

/// The language code a kind's words are keyed by.
const fn code(lang: BotLang) -> &'static str {
    match lang {
        BotLang::En => "en",
        BotLang::De => "de",
    }
}

/// The nouns that name the user's node as a whole, as its kind declares
/// them (the answer's language, and English).
fn whole_nouns(lang: BotLang, g: &Grammar) -> BTreeSet<String> {
    let Some(user) = pack_kind("user") else {
        return BTreeSet::new();
    };
    user.whole
        .iter()
        .filter(|(c, _)| *c == code(lang) || *c == "en")
        .flat_map(|(_, ws)| ws.iter())
        .map(|w| stem(w, g))
        .collect()
}

/// The nouns a line's facts are spoken of with: those its kind declares
/// (a line, or the heading it stands under, led by the kind's word:
/// "Account “Work Max”: …", "Accounts' room now …"), and the computer's
/// own line's (bot-v3 §3.6, the reviewer's ruling (a)), in the answer's
/// language and English.
pub(super) fn kind_nouns(l: &Line, lang: BotLang) -> Vec<&'static str> {
    let langs = [code(lang), "en"];
    let pick = |table: &'static [(&'static str, &'static [&'static str])]| {
        table
            .iter()
            .filter(|(c, _)| langs.contains(c))
            .flat_map(|(_, ws)| ws.iter().copied())
            .collect::<Vec<&'static str>>()
    };
    let led = |t: &str, w: &str| {
        let t = lower(t.trim_start_matches(['-', ' ']));
        let w = lower(w);
        !w.is_empty()
            && t.strip_prefix(w.as_str())
                .is_some_and(|r| r.chars().next().is_none_or(|c| !is_word(c)))
    };
    let mut out = Vec::new();
    for k in pack_kinds().iter().filter(|k| !k.nouns.is_empty()) {
        if [k.word, k.plural]
            .iter()
            .any(|w| led(&l.text, w) || led(&l.parent, w))
        {
            out.extend(pick(k.nouns));
        }
    }
    if crate::features::bot::environment::is_machine_line(&l.text) {
        out.extend(pick(crate::features::bot::environment::MACHINE_NOUNS));
    }
    out
}

/// A line's stems: its words, its frames, its kind's nouns
/// ([`kind_nouns`]), and its heading's words (a line under "What you pay
/// and spend this month:" is read with it).
fn stems_of(l: &Line, lang: BotLang, g: &Grammar) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = content(&l.text, g).into_iter().collect();
    out.extend(kind_nouns(l, lang).into_iter().map(|w| stem(w, g)));
    out.extend(l.frames.iter().cloned());
    out.extend(reader::frames(&l.text, lang));
    if l.parent.trim_end().ends_with(':') {
        out.extend(content(&l.parent, g));
    }
    out
}

/// A line that says how or where the user does a thing: the ability
/// lines' own marks, and the places the app's menus are.
fn route(l: &Line) -> bool {
    let t = &l.text;
    let row = ROW_OPENS
        .find("one click on")
        .map_or(ROW_OPENS, |i| &ROW_OPENS[i..i + "one click on".len()]);
    if [BY_TELLING_ME, USER_DOES, row]
        .iter()
        .any(|m| t.contains(m))
    {
        return true;
    }
    // "in the … menu": words, apostrophes and spaces between.
    for i in text::find_form(t, "in the") {
        let run_start = i + "in the".len();
        let run_len: usize = t[run_start..]
            .chars()
            .take_while(|c| is_word(*c) || matches!(c, '\'' | '\u{2019}' | ' '))
            .map(char::len_utf8)
            .sum();
        let run = &t[run_start..run_start + run_len];
        if run.starts_with(' ') || run.is_empty() {
            let mut from = 0;
            while let Some(k) = run
                .get(from..)
                .and_then(|r| r.find("menu"))
                .map(|k| from + k)
            {
                if ends_word(t, run_start + k + 4) {
                    return true;
                }
                from = k + 1;
            }
        }
    }
    false
}

/// `phrase` in `low`, a word's edge before it.
fn said_from_edge(low: &str, phrase: &str) -> bool {
    let mut from = 0;
    while let Some(i) = low
        .get(from..)
        .and_then(|t| t.find(phrase))
        .map(|i| from + i)
    {
        if before(low, i).is_none_or(|c| !is_word(c)) {
            return true;
        }
        from = i + 1;
    }
    false
}

fn positive(l: &Line, lang: BotLang, g: &Grammar) -> bool {
    !text::has_form_in(&l.text, g, |g| g.empty)
        && !reader::figures(&l.text, lang, true)
            .iter()
            .any(|f| f.value == "0")
}

/// The feature node a line is a fact of: the one its heading (or the
/// line itself) is led by ([`crate::features::bot::features::node_line`]).
fn feature_of(l: &Line) -> Option<&'static crate::features::bot::features::Feature> {
    let lead = |t: &str| t.trim_start_matches(['-', ' ']).to_owned();
    crate::features::bot::features::FEATURES.iter().find(|f| {
        [lead(&l.parent), lead(&l.text)]
            .iter()
            .any(|t| t.starts_with(f.name) && t[f.name.len()..].starts_with(", a feature"))
    })
}

/// A sentence denying what a feature's fact holds (the reviewer's ruling,
/// must 66: "I don't create reports on weekends anymore" where its fact
/// says "Report days: every day"): a negation, the feature's thing named,
/// and a word the fact holds. Hard, citing the fact. A sentence saying it
/// without a negation ("every day, including weekends") is no denial.
fn feature_field(r: &Read, rec: &[Line], lang: BotLang) -> Option<Denial> {
    let g = grammar::of(lang);
    let low = lower(&text::mask_quotes(&r.text));
    let said = words(&low);
    let negated = g
        .negation
        .iter()
        .chain(grammar::EN.negation)
        .any(|n| !text::find_form(&low, n).is_empty());
    if !negated {
        return None;
    }
    rec.iter()
        .filter(|l| l.section.is_record() && l.section != Section::Earlier)
        .find_map(|l| {
            let f = feature_of(l)?;
            let thing: BTreeSet<String> = content(f.name, g).into_iter().collect();
            if !said.iter().any(|w| thing.contains(&stem(w, g))) {
                return None;
            }
            let lt = lower(&l.text);
            f.holds
                .iter()
                .filter(|(c, _, _)| *c == code(lang) || *c == "en")
                .find(|(_, fact, held)| {
                    lt.contains(fact) && held.iter().any(|h| said.iter().any(|w| w == h))
                })
                .map(|_| Denial {
                    hard: true,
                    lines: vec![l.text.clone()],
                })
        })
}

/// `text` with the user kind's third-person names ("the user") said as
/// "you", or `None` when it has none.
fn as_you(text: &str, lang: BotLang) -> Option<String> {
    let user = pack_kind("user")?;
    let you = grammar::of(lang).you.first().copied().unwrap_or("you");
    let mut out = text.to_owned();
    let mut any = false;
    for alias in user
        .aliases
        .iter()
        .filter(|(c, _)| *c == code(lang) || *c == "en")
        .flat_map(|(_, ws)| ws.iter())
    {
        while let Some(&at) = text::find_form(&lower(&out), alias).first() {
            let end = at + alias.len();
            if out.get(at..end).is_none_or(|w| w.to_lowercase() != **alias) {
                break; // a lowered letter of another length before it
            }
            out.replace_range(at..end, you);
            any = true;
        }
    }
    any.then_some(out)
}

/// The denial a sentence makes, hard first.
#[must_use]
pub fn denial(r: &Read, rec: &[Line], lang: BotLang) -> Option<Denial> {
    // "what the user is working on": the user kind's third-person names
    // read as its you, the word its node is said with.
    let said_as_you;
    let r = match as_you(&r.text, lang) {
        Some(text) => {
            said_as_you = Read { text, ..r.clone() };
            &said_as_you
        }
        None => r,
    };
    if let Some(d) = feature_field(r, rec, lang) {
        return Some(d);
    }
    let masked = text::mask_quotes(&r.text);
    let low = lower(&masked);
    let found: Vec<Denial> = forms(&low, lang)
        .iter()
        .filter_map(|f| one(r, rec, lang, &masked, f))
        .collect();
    found
        .iter()
        .find(|d| d.hard)
        .cloned()
        .or_else(|| found.into_iter().next())
}

#[expect(
    clippy::too_many_lines,
    reason = "the four conditions, read in order as the ruling sets them"
)]
#[expect(
    clippy::many_single_char_names,
    reason = "a parser's offsets, named as the regular expressions it mirrors name them"
)]
fn one(r: &Read, rec: &[Line], lang: BotLang, masked: &str, m: &Found) -> Option<Denial> {
    let g = grammar::of(lang);
    let en = &grammar::EN;
    let stem_set =
        |list: &[&str]| -> BTreeSet<String> { list.iter().map(|w| stem(w, g)).collect() };
    let holding: BTreeSet<String> = stem_set(g.holding)
        .union(&stem_set(en.holding))
        .cloned()
        .collect();
    // Without "can't", a denial is of holding: "I don't send your stuff
    // anywhere" says what Bot does, and denies nothing it holds.
    if let Some((_, v)) = &m.verb
        && !m.modal
        && !holding.contains(&stem(v, g))
    {
        return None;
    }
    let at = match (&m.verb, m.neg) {
        (Some((v, _)), _) if m.modal => *v,
        (Some((v, _)), Some(n)) if *v > n => *v,
        _ => m.end,
    };
    let len = object_len(masked, at, g);
    let obj = &r.text[at..at + len];
    let rest = &r.text[at + len..];
    let obj_low = lower(obj);
    let fw = |w: &str| text::function(w, g);
    let filler = |w: &str| g.filler.contains(&w) || en.filler.contains(&w);
    // "you've", "you'd": the user as a subject, never a thing named.
    // "they've" of the user said in the third person: a pronoun's
    // contraction names nothing either.
    let contraction =
        |w: &str| w.starts_with("you'") || w.split_once('\'').is_some_and(|(head, _)| fw(head));
    let obj_low_early = lower(obj);
    let of_user_early = text::has_form_in(&obj_low_early, g, |g| g.of_you)
        || words(&obj_low_early)
            .iter()
            .any(|w| g.you.contains(&w.as_str()) || en.you.contains(&w.as_str()));
    let vague = |w: &str| !of_user_early && (g.vague.contains(&w) || en.vague.contains(&w));
    let mut ow: Vec<String> = words(obj)
        .into_iter()
        .filter(|w| !fw(w) && !filler(w) && !contraction(w) && !vague(w))
        .collect();
    if let Some((v, w)) = &m.verb
        && !m.modal
        && *v < at
    {
        ow.insert(0, w.clone()); // "I have no X": the verb came before
    }
    // An owner said by a pronoun is never carried over: not resolved.
    let owner_of: Vec<&str> = en
        .owner_of
        .iter()
        .chain(grammar::DE.owner_of)
        .copied()
        .collect();
    let obj_words = words(&obj_low);
    if obj_words
        .windows(2)
        .any(|p| owner_of.contains(&p[0].as_str()) && g.pronouns.contains(&p[1].as_str()))
    {
        return None;
    }
    // Nouns that name a record as a whole: the user node's declared ones,
    // and the grammar's verbs of holding said as nouns ("records").
    let whole = whole_nouns(lang, g);
    // The user node's whole nouns ("memory", "information") name a record
    // only of the user ("what I know about you"); of anything else they
    // are its own ("memory details for the machine": the Mac's memory).
    let of_the_user = text::has_form_in(&obj_low, g, |g| g.of_you)
        || obj_words
            .iter()
            .any(|w| g.you.contains(&w.as_str()) || en.you.contains(&w.as_str()));
    let record_nouns: BTreeSet<String> = if of_the_user {
        whole.union(&holding).cloned().collect()
    } else {
        holding.clone()
    };
    let mut verb: Option<String> = None;
    if let Some(first) = ow.first()
        && (m.modal || !record_nouns.contains(&stem(first, g)))
    {
        verb = Some(ow.remove(0));
    }
    let name_words: BTreeSet<String> = r
        .names
        .iter()
        .flat_map(|n| words(n))
        .map(|w| stem(&w, g))
        .collect();
    let fr = reader::frames(obj, lang);
    let mut frame_words: BTreeSet<String> = fr
        .iter()
        .flat_map(|f| f.split(' ').map(str::to_owned))
        .collect();
    frame_words.extend(["month", "week", "day", "last", "this"].map(str::to_owned));
    let mut nouns: Vec<String> = ow
        .iter()
        .filter(|w| !frame_words.contains(*w))
        .map(|w| stem(w, g))
        .collect();
    // "your spending records": a record of a thing; the thing must resolve.
    if nouns.iter().any(|n| !record_nouns.contains(n)) {
        nouns.retain(|n| !record_nouns.contains(n));
    }
    let common: Vec<String> = nouns
        .iter()
        .filter(|n| !name_words.contains(*n))
        .cloned()
        .collect();
    // Told and noticed are separate records: "what you told me" is held
    // only by told lines, "what you've done" by noticed ones.
    let mut obj_set: BTreeSet<String> = obj_words.iter().cloned().collect();
    if let Some((v, w)) = &m.verb
        && at == *v
    {
        obj_set.remove(w); // the denial's own verb ("tell you the cost") names no record
    }
    let in_either =
        |w: &String, a: &[&str], b: &[&str]| a.contains(&w.as_str()) || b.contains(&w.as_str());
    let told: BTreeSet<String> = obj_set
        .iter()
        .filter(|w| in_either(w, g.told_words, en.told_words))
        .cloned()
        .collect();
    let mut did: BTreeSet<String> = obj_set
        .iter()
        .filter(|w| in_either(w, g.noticed_words, en.noticed_words))
        .cloned()
        .collect();
    // "I haven't learned anything about you yet" (the reviewer, the
    // user-block ruling): what Bot learned is only what a line says it
    // noticed (a pattern among them); the accounts and sessions set up
    // in the app are no learning (bot-v3 §6: projects and apps a block
    // lists from activity aren't told apart from them yet).
    let mut learned = false;
    if let Some((_, v)) = &m.verb {
        let noticing: BTreeSet<String> = stem_set(g.noticing)
            .union(&stem_set(en.noticing))
            .cloned()
            .collect();
        if !m.modal && noticing.contains(&stem(v, g)) {
            did.insert(v.clone()); // "I haven't noticed anything": the noticed records
            learned = true;
        }
    }
    let you = obj_set
        .iter()
        .any(|w| in_either(w, g.you, en.you) || in_either(w, grammar::DE.you, &[]));
    // The user's own question said back ("I don't know what you know
    // about me" to "What do you know about me ?"): its words are the
    // user's, "me" the user (the approved echo rule).
    let echo = echoed(&r.text[at..], rec, g);
    let of_you = echo
        || text::has_form_in(&obj_low, g, |g| g.of_you)
        || (you && (!told.is_empty() || !did.is_empty()));
    let reading_verbs: BTreeSet<String> = stem_set(g.reading)
        .union(&stem_set(en.reading))
        .cloned()
        .collect();
    let reading = verb
        .as_ref()
        .is_none_or(|v| reading_verbs.contains(&stem(v, g)));
    let rest_c = content(rest, g);
    let route_in_rest = |l: &Line| route(l) && text::shared(&rest_c, &content(&l.text, g)) >= 3;
    if m.modal && !reading {
        let verb = verb?;
        let about = |l: &Line| {
            let mut s = stems_of(l, lang, g);
            s.extend(content(&l.parent, g));
            s
        };
        let on_thing: Vec<&Line> = rec
            .iter()
            .filter(|l| common.iter().any(|n| about(l).contains(n)))
            .collect();
        let vs = stem(&verb, g);
        // A feature's fact saying Bot changes it when told acts on it for
        // every act its node declares (the reviewer's ruling, must 66:
        // "control" against "you change them by telling me").
        let told_to = |l: &Line| {
            lower(&l.text).contains(&lower(BY_TELLING_ME))
                && feature_of(l).is_some_and(|f| {
                    f.acts
                        .iter()
                        .filter(|(c, _)| *c == code(lang) || *c == "en")
                        .flat_map(|(_, a)| a.iter())
                        .any(|(base, _, _)| stem(base, g) == vs)
                })
        };
        let acts: Vec<&Line> = on_thing
            .iter()
            .copied()
            .filter(|l| stems_of(l, lang, g).contains(&vs) || told_to(l))
            .collect();
        let bot_mark = lower(BOT_DOES.split(" for ").next().unwrap_or(BOT_DOES));
        let bot_does = acts
            .iter()
            .find(|l| !text::find_form(&lower(&l.text), &bot_mark).is_empty() || told_to(l));
        let user_does = acts.iter().any(|l| {
            let lt = lower(&l.text);
            !text::find_form(&lt, &lower(USER_DOES)).is_empty()
                || said_from_edge(&lt, &format!("you {verb}"))
        });
        if rec.iter().any(&route_in_rest) || user_does {
            return None;
        }
        if let Some(l) = bot_does {
            return Some(Denial {
                hard: true,
                lines: vec![l.text.clone()],
            });
        }
        let ability = on_thing.iter().find(|l| {
            let lt = lower(&l.text);
            lt.contains(&lower(BY_TELLING_ME))
                || !text::find_form(&lt, &bot_mark).is_empty()
                || lt.contains(&lower(USER_DOES))
        });
        return if acts.is_empty() {
            None
        } else {
            ability.map(|l| Denial {
                hard: false,
                lines: vec![l.text.clone()],
            })
        };
    }
    let mut want: Vec<String> = verb
        .iter()
        .filter(|_| !m.modal)
        .map(|v| stem(v, g))
        .collect();
    want.extend(nouns.iter().cloned());
    want.extend(fr.iter().cloned());
    if nouns.is_empty() && fr.is_empty() && !of_you {
        return None; // nothing named that it lacks
    }
    // The owner ("your dog's name", "last month's numbers"): it must
    // resolve, or the sentence isn't judged.
    let owner = owner(&obj_low);
    let owner_frames = owner
        .as_deref()
        .map(|o| reader::frames(o, lang))
        .unwrap_or_default();
    let owner_last: Option<String> = owner.as_deref().and_then(|o| {
        words(o)
            .into_iter()
            .filter(|w| !fw(w))
            .map(|w| stem(&w, g))
            .next_back()
    });
    let resolves = |l: &Line| -> bool {
        if owner.is_none() || of_you {
            return true;
        }
        if owner_frames.is_empty() {
            owner_last
                .as_ref()
                .is_none_or(|o| stems_of(l, lang, g).contains(o))
        } else {
            let mut lf: BTreeSet<String> = l.frames.iter().cloned().collect();
            lf.extend(reader::frames(&l.text, lang));
            owner_frames.iter().any(|f| lf.contains(f))
        }
    };
    if owner.is_some() && !of_you && !rec.iter().any(&resolves) {
        return None;
    }
    // Bot's and the user's own words are no record of it, nor a heading.
    let rec: Vec<&Line> = rec
        .iter()
        .filter(|l| {
            l.section.is_record()
                && l.section != Section::Earlier
                && !l.text.trim_end().ends_with(':')
        })
        .collect();
    let (full, part): (Vec<&Line>, Vec<&Line>) = if of_you {
        // The user's node: what Bot was told and noticed (its "how Bot
        // works" lines say how memory works, and count it).
        let mut node: Vec<&Line> = rec
            .iter()
            .copied()
            .filter(|l| l.section == Section::UserNode)
            .collect();
        if !told.is_empty() || !did.is_empty() {
            let told_line = |l: &Line| super::record::told_line(&l.text);
            let noticed_line = |l: &Line| {
                let low = lower(&l.text);
                g.noticing
                    .iter()
                    .chain(en.noticing)
                    .any(|w| !text::find_form(&low, w).is_empty())
            };
            node.retain(|l| {
                (!told.is_empty() && told_line(l))
                    || (!did.is_empty() && !told_line(l) && (!learned || noticed_line(l)))
            });
            if verb
                .as_ref()
                .is_some_and(|v| told.contains(v) || did.contains(v))
            {
                verb = None;
            }
        }
        // What the object names of the user: the node as a whole (a noun
        // its kind declares, alone), or nothing settled: silence.
        let quiet = [
            "any",
            "anything",
            "something",
            "much",
            "more",
            "yet",
            "really",
            "directly",
            "currently",
            "actually",
            "t",
            "a",
            "be",
            "been",
            "able",
            "exact",
            "beyond",
            "else",
            "other",
            "at",
            "all",
        ];
        let own_words: Vec<String> = words(obj)
            .into_iter()
            .filter(|w| {
                !(fw(w)
                    || contraction(w)
                    || told.contains(w)
                    || did.contains(w)
                    || m.verb.as_ref().is_some_and(|(_, v)| v == w))
            })
            .collect();
        let here: Vec<String> = own_words
            .iter()
            .filter(|w| !quiet.contains(&w.as_str()) && !filler(w))
            .map(|w| stem(w, g))
            .collect();
        let settled = echo
            || here.is_empty()
            || (here.len() == 1
                && whole.contains(&here[0])
                && own_words
                    .iter()
                    .all(|w| quiet.contains(&w.as_str()) || whole.contains(&stem(w, g))));
        if !settled {
            return None;
        }
        let key: Vec<String> = verb
            .iter()
            .filter(|_| !m.modal)
            .map(|v| stem(v, g))
            .filter(|v| !whole.contains(v))
            .collect();
        let how: Vec<&Line> = if told.is_empty() && did.is_empty() {
            rec.iter()
                .copied()
                .filter(|l| l.section == Section::UserNodeHow)
                .collect()
        } else {
            Vec::new()
        };
        let narrowed: Vec<&Line> = node
            .iter()
            .chain(how.iter())
            .copied()
            .filter(|l| key.iter().any(|k| stems_of(l, lang, g).contains(k)))
            .collect();
        let full = if narrowed.is_empty() { node } else { narrowed };
        // "I have no other information about you beyond that" (the
        // reviewer's round-5 case): "other" is beyond what the draft
        // itself says. A line it already says (its words, its time aside)
        // is no other thing; Bot's own count of what it keeps is one.
        let other = obj_words.iter().any(|w| in_either(w, g.other, en.other));
        let full: Vec<&Line> = if other {
            let said: BTreeSet<String> = content(&r.text, g).iter().map(|w| stem(w, g)).collect();
            let lead: BTreeSet<String> = g
                .told_words
                .iter()
                .chain(en.told_words)
                .chain(g.noticing)
                .chain(en.noticing)
                .chain(&["bot", "bot's", "user", "user's"])
                .map(|w| stem(w, g))
                .collect();
            let unsaid = |l: &&Line| {
                let t = l.text.trim_end();
                let t = match t.rfind(" (") {
                    Some(i) if t.ends_with(')') || t.ends_with(").") => &t[..i],
                    _ => t,
                };
                content(t, g)
                    .iter()
                    .map(|w| stem(w, g))
                    .any(|w| !lead.contains(&w) && !said.contains(&w))
            };
            // A line saying there is none of something ("Besides your
            // name, you haven't told Bot anything") is no other thing,
            // and never makes "no other" true on its own.

            full.into_iter()
                .chain(how.iter().copied())
                .filter(|l| positive(l, lang, g))
                .filter(unsaid)
                .collect()
        } else {
            full
        };
        // A line of none ("the user hasn't told Bot anything") settles it
        // only when no line of the node holds something.
        let full: Vec<&Line> = full.into_iter().filter(|l| positive(l, lang, g)).collect();
        if full.is_empty() {
            return None;
        }
        (full, Vec::new())
    } else {
        let thing: Vec<String> = common.iter().chain(fr.iter()).cloned().collect();
        let mut full = Vec::new();
        let mut part = Vec::new();
        for l in &rec {
            let st = stems_of(l, lang, g);
            let have = want.iter().filter(|n| st.contains(*n)).count();
            let some = thing.iter().filter(|n| st.contains(*n)).count();
            if !want.is_empty() && have == want.len() && resolves(l) {
                full.push(*l);
            } else if (owner.is_some() && resolves(l) && some > 0)
                || (owner.is_none() && some > 0 && some * 2 >= thing.len())
            {
                part.push(*l);
            }
        }
        (full, part)
    };
    // A given line that says there is none of the very thing (all its
    // words, the verb of holding aside), in its own words, settles it.
    let mut hold_st = holding.clone();
    hold_st.extend(stem_set(&["record", "keep"]));
    let thing: Vec<String> = common
        .iter()
        .chain(fr.iter())
        .filter(|n| !hold_st.contains(*n))
        .cloned()
        .collect();
    let own = |l: &Line| {
        content(&l.text, g)
            .into_iter()
            .collect::<BTreeSet<String>>()
    };
    if !of_you {
        let none_of = |l: &Line, of: &[String]| {
            !positive(l, lang, g) && of.iter().all(|n| own(l).contains(n))
        };
        if !thing.is_empty() && part.iter().any(|l| none_of(l, &thing)) {
            return None;
        }
        let of: &[String] = if thing.is_empty() { &want } else { &thing };
        if full.iter().any(|l| none_of(l, of)) {
            return None; // a given line says it is empty: the denial is true
        }
    }
    let pos_full: Vec<&Line> = full
        .iter()
        .copied()
        .filter(|l| positive(l, lang, g))
        .collect();
    let pos_part: Vec<&Line> = part
        .iter()
        .copied()
        .filter(|l| positive(l, lang, g))
        .collect();
    if pos_full.is_empty() && pos_part.is_empty() {
        return None;
    }
    // The lines cited: a record of this user before a general guide line,
    // the nearest the denied thing first; how Bot works settles a denial
    // but is never cited.
    let guide = |l: &Line| {
        l.text.starts_with("- From the ")
            || l.text.starts_with("- Also from the ")
            || l.text.starts_with("- from the ")
            || l.text.starts_with("- Also From the ")
    };
    let mut kind_words = BTreeSet::new();
    if of_you && !told.is_empty() {
        kind_words.extend(
            stem_set(g.told_words)
                .union(&stem_set(en.told_words))
                .cloned(),
        );
    }
    if of_you && !did.is_empty() {
        kind_words.extend(
            stem_set(g.noticed_words)
                .union(&stem_set(en.noticed_words))
                .cloned(),
        );
    }
    let near: BTreeSet<String> = want.iter().cloned().chain(kind_words).collect();
    let mut pick: Vec<&Line> = if pos_full.is_empty() {
        pos_part.clone()
    } else {
        pos_full.clone()
    };
    pick.sort_by_key(|l| {
        let own_n = own(l).intersection(&near).count();
        let all_n = stems_of(l, lang, g).intersection(&near).count();
        (
            guide(l),
            l.section == Section::UserNodeHow,
            std::cmp::Reverse(own_n),
            std::cmp::Reverse(all_n),
        )
    });
    pick.retain(|l| l.section != Section::UserNodeHow);
    let line = *pick.first()?;
    if guide(line) {
        return None; // only a general guide line: no record this user holds
    }
    let goes_on = text::shared(&rest_c, &content(&line.text, g)) >= 3
        || r.figures
            .iter()
            .any(|f| holds::figure_held(f, [line], lang).is_some())
        || r.names.iter().any(|n| {
            !obj_low.contains(&lower(n))
                && holds::name_held(n, std::slice::from_ref(line), "").is_some()
        })
        || rec.iter().copied().any(&route_in_rest);
    let ends_colon = r.text.trim_end().ends_with(':');
    let cited: Vec<String> = pick
        .iter()
        .take(3)
        .filter(|l| !guide(l))
        .map(|l| l.text.clone())
        .collect();
    // The reviewer's cause-3 rulings (#1, #2, the Floor): "I can't
    // determine how much room is left" is as hard as "I don't have it"
    // when a line holds it whole; the acts' "can't" was read above.
    if !pos_full.is_empty() && !goes_on && !ends_colon {
        return Some(Denial {
            hard: true,
            lines: cited,
        });
    }
    // Goes on to give the held value or a route: a note (the reviewer's
    // ruling), as is a lead into a list; never when the object doesn't
    // resolve to a held record (condition 2).
    (!pos_full.is_empty()).then_some(Denial {
        hard: false,
        lines: cited,
    })
}
