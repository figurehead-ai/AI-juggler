//! The reader's small parts: words, stems, forms and quotes, over a text
//! whose byte offsets every part shares. A text is first made plain
//! ([`plain`]: a curly apostrophe said as a straight one) so that a
//! lowered copy ([`lower`]) keeps every offset.

use super::grammar::Grammar;

/// A text as the reader reads it: the curly apostrophe said straight.
#[must_use]
pub fn plain(text: &str) -> String {
    text.replace('\u{2019}', "'")
}

/// A word character, as a regular expression's `\w` reads one.
#[must_use]
pub fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// A text lowered without moving any offset: a character whose lower
/// case is another length stays as it is.
#[must_use]
pub fn lower(text: &str) -> String {
    text.chars()
        .map(|c| {
            let mut low = c.to_lowercase();
            match (low.next(), low.next()) {
                (Some(l), None) if l.len_utf8() == c.len_utf8() => l,
                _ => c,
            }
        })
        .collect()
}

/// The character before `at`, if any.
#[must_use]
pub fn before(text: &str, at: usize) -> Option<char> {
    text.get(..at).and_then(|t| t.chars().next_back())
}

/// The character at `at`, if any.
#[must_use]
pub fn at(text: &str, at: usize) -> Option<char> {
    text.get(at..).and_then(|t| t.chars().next())
}

/// The text's words, lowered: runs of word characters, apostrophes and
/// hyphens, each with where it starts and ends.
#[must_use]
pub fn word_spans(text: &str) -> Vec<(usize, usize, String)> {
    let low = lower(text);
    let mut out = Vec::new();
    let mut start = None;
    for (i, c) in low.char_indices() {
        let part = is_word(c) || c == '\'' || c == '-';
        match (part, start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                out.push((s, i, low[s..i].to_owned()));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        out.push((s, low.len(), low[s..].to_owned()));
    }
    out
}

/// The text's words, lowered.
#[must_use]
pub fn words(text: &str) -> Vec<String> {
    word_spans(text).into_iter().map(|(_, _, w)| w).collect()
}

/// A word's stem: its lemma, else the word less one suffix of the
/// language's (keeping four letters at least).
#[must_use]
pub fn stem(word: &str, g: &Grammar) -> String {
    let w = lower(&plain(word));
    let lemma = |w: &str| {
        [g.lemmas, super::grammar::DE.lemmas]
            .iter()
            .flat_map(|l| l.iter())
            .find(|(from, _)| *from == w)
            .map(|(_, to)| (*to).to_owned())
    };
    if let Some(l) = lemma(&w) {
        return l;
    }
    let w = w.strip_suffix("'s").map_or(w.clone(), str::to_owned);
    if let Some(l) = lemma(&w) {
        return l;
    }
    for suffix in g.suffixes {
        if let Some(rest) = w.strip_suffix(suffix)
            && rest.chars().count() >= 4
        {
            return rest.to_owned();
        }
    }
    w
}

/// Whether a word carries no fact of its own, in `g` or English.
#[must_use]
pub fn function(word: &str, g: &Grammar) -> bool {
    g.function.contains(&word) || super::grammar::EN.function.contains(&word)
}

/// The stems of a text's content words: no function word, no number.
#[must_use]
pub fn content(text: &str, g: &Grammar) -> Vec<String> {
    content_less(text, g, &[])
}

/// [`content`], less the words of `drop`.
#[must_use]
pub fn content_less(text: &str, g: &Grammar, drop: &[&str]) -> Vec<String> {
    words(text)
        .into_iter()
        .filter(|w| {
            !function(w, g) && !drop.contains(&w.as_str()) && !w.chars().all(|c| c.is_ascii_digit())
        })
        .map(|w| stem(&w, g))
        .collect()
}

/// Where `form` stands in `low` as a whole form: not inside a word on
/// either side (a form starting with an apostrophe, or "n't", may follow
/// a word). Every place, in order.
#[must_use]
pub fn find_form(low: &str, form: &str) -> Vec<usize> {
    let glued = form.starts_with('\'') || form == "n't";
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = low.get(from..).and_then(|t| t.find(form)) {
        let s = from + i;
        let e = s + form.len();
        let left_ok = glued || before(low, s).is_none_or(|c| !(is_word(c) || c == '\''));
        let right_ok = glued || at(low, e).is_none_or(|c| !is_word(c));
        if left_ok && right_ok {
            out.push(s);
        }
        from = s + form.chars().next().map_or(1, char::len_utf8);
    }
    out
}

/// Whether a text holds one of `forms` as a whole form (lowered).
#[must_use]
pub fn has_form(text: &str, forms: &[&str]) -> bool {
    let low = lower(&plain(text));
    forms.iter().any(|f| !find_form(&low, f).is_empty())
}

/// Whether a text holds a form of `g`'s field, or English's.
#[must_use]
pub fn has_form_in(
    text: &str,
    g: &Grammar,
    field: fn(&Grammar) -> &'static [&'static str],
) -> bool {
    let mut forms: Vec<&str> = field(g).to_vec();
    if !std::ptr::eq(g, &raw const super::grammar::EN) {
        forms.extend(field(&super::grammar::EN));
    }
    has_form(text, &forms)
}

/// Each quoted span, outermost (nested quotes kept inside): its start,
/// its end and what it quotes. Curly, German and guillemet pairs, and
/// straight double quotes.
#[must_use]
pub fn quotes(text: &str) -> Vec<(usize, usize, String)> {
    let close = |open: char| match open {
        '\u{201c}' => Some('\u{201d}'),
        '\u{201e}' => Some('\u{201c}'),
        '\u{ab}' => Some('\u{bb}'),
        '"' => Some('"'),
        _ => None,
    };
    let mut out = Vec::new();
    let mut stack: Vec<(usize, char)> = Vec::new();
    for (i, c) in text.char_indices() {
        if let Some(&(start, open)) = stack.last()
            && close(open) == Some(c)
            && !(c == '\u{201c}' && open == '\u{201c}')
        {
            stack.pop();
            if stack.is_empty() {
                out.push((
                    start,
                    i + c.len_utf8(),
                    text[start + open.len_utf8()..i].to_owned(),
                ));
            }
            continue;
        }
        if close(c).is_some() && !(c == '"' && stack.last().is_some_and(|(_, o)| *o == '"')) {
            stack.push((i, c));
        }
    }
    out
}

/// A name as compared: every kind of quote said as a straight double
/// quote, spaces collapsed, stray punctuation off its ends.
#[must_use]
pub fn norm_name(name: &str) -> String {
    let swapped: String = name
        .chars()
        .map(|c| match c {
            '\u{201c}' | '\u{201d}' | '\u{201e}' | '\u{201f}' | '\u{ab}' | '\u{bb}'
            | '\u{201a}' | '\u{2018}' | '\u{2019}' | '\'' => '"',
            c => c,
        })
        .collect();
    let collapsed = swapped.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed
        .trim()
        .trim_matches(|c| matches!(c, ',' | '.' | ':' | ';'))
        .trim()
        .to_owned()
}

/// A text with each quoted span's inside blanked, offsets kept.
#[must_use]
pub fn blank_quotes(text: &str, fill: char) -> String {
    let mut out = text.to_owned();
    for (s, e, _) in quotes(text) {
        let blank: String = text[s..e]
            .chars()
            .map(|c| fill.to_string().repeat(c.len_utf8()))
            .collect();
        out.replace_range(s..e, &blank);
    }
    out
}

/// A text with each quoted span's inside said as `x`s, its marks kept as
/// straight quotes, offsets kept (a denial's object never reads a quote).
#[must_use]
pub fn mask_quotes(text: &str) -> String {
    let mut out = text.to_owned();
    for (s, e, _) in quotes(text) {
        let span = &text[s..e];
        let n = span.chars().count();
        let masked: String = span
            .chars()
            .enumerate()
            .map(|(k, c)| {
                let mark = if k == 0 || k + 1 == n { '"' } else { 'x' };
                mark.to_string().repeat(c.len_utf8())
            })
            .collect();
        out.replace_range(s..e, &masked);
    }
    out
}

/// The earliest place of any of `needles` in `hay` at or after `from`.
#[must_use]
pub fn find_any(hay: &str, needles: &[&str], from: usize) -> Option<usize> {
    needles
        .iter()
        .filter_map(|n| hay.get(from..)?.find(n).map(|i| from + i))
        .min()
}

/// The words a set of stems shares with another.
#[must_use]
pub fn shared(a: &[String], b: &[String]) -> usize {
    let b: std::collections::BTreeSet<&String> = b.iter().collect();
    a.iter()
        .collect::<std::collections::BTreeSet<_>>()
        .iter()
        .filter(|w| b.contains(*w))
        .count()
}
