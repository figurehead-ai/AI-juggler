//! 0.5.10 (AJ-E3872 req. 1): the guide's FAQ, made from its pages'
//! hidden `<!-- asks: … -->` lines: one entry per question, each pointing
//! at the page and section that answers it (a page's own questions at its
//! opening, a section's at that section). Built once from the bundle.
//!
//! Smart context finds an entry the three ways the north star names
//! (§1 step 2), each held to its own bar, and never decides the answer:
//! - **phrase:** the question says an entry's whole question, word for
//!   word (or the entry says the whole of a question of four words or
//!   more);
//! - **whole prompt:** the question's own embedding (the one the smart
//!   context already makes, `meaning::of`) against each entry's, clear of
//!   every entry pointing elsewhere by [`MEANT_BY`], the margin the pages'
//!   questions were calibrated with;
//! - **keywords:** BM25 over each entry's words and its section's heading,
//!   as a share of what the question's words could score, clear of every
//!   entry pointing elsewhere by [`WORDS_BY`] (the fallback every engine
//!   without embeddings gets).
//!
//! The one entry found becomes one line ([`line`]): the question as the
//! guide asks it and where the guide answers it, with that section's
//! opening when no guide passage came, for the model to read, cite as a
//! link or leave. Beside a passage from its own page it adds nothing (the
//! passage says it better, and a 4K row has no room to spare), unless the
//! question says the entry's question whole.

use std::sync::OnceLock;

use super::{PAGES, page_title, terms};

/// How an FAQ line starts.
pub const FAQ_LEAD: &str = "From the guide's FAQ,";

/// One question of the FAQ.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The question, as the page asks it.
    pub question: String,
    /// Its page's name (`accounts`).
    pub page: &'static str,
    /// The section that answers it (its page's title for the opening).
    pub heading: String,
    /// That section's first chunk (`chunks::chunks`).
    pub chunk: usize,
}

/// Every entry of the FAQ, built once: each page's own questions (its
/// opening answers them), then each section's.
#[must_use]
pub fn entries() -> &'static [Entry] {
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        let all = super::chunks();
        let mut out = Vec::new();
        for (page, body) in PAGES {
            let Some(opening) = all.iter().position(|c| c.page == *page) else {
                continue;
            };
            out.extend(super::chunks::page_asks(body).into_iter().map(|q| Entry {
                question: q,
                page,
                heading: page_title(page).to_owned(),
                chunk: opening,
            }));
        }
        for (at, chunk) in all.iter().enumerate() {
            out.extend(chunk.asks.iter().map(|q| Entry {
                question: q.clone(),
                page: chunk.page,
                heading: chunk.heading.clone(),
                chunk: at,
            }));
        }
        out
    })
}

/// How an entry was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// The question says the entry's question whole.
    Phrase,
    /// The question's embedding is nearest it.
    Meaning,
    /// The question's words.
    Words,
}

impl By {
    /// As "What Bot looked at" and the line say it.
    #[must_use]
    pub const fn said(self) -> &'static str {
        match self {
            Self::Phrase => "the question says it",
            Self::Meaning => "close in meaning",
            Self::Words => "the question's words",
        }
    }
}

/// The margin an entry's meaning must stand clear of every entry pointing
/// elsewhere (the pages' questions' calibration on Apple's embedding,
/// 2026-12-11: right pages +0.054 to +0.248, the nearest wrong +0.040).
pub const MEANT_BY: f32 = 0.05;

/// The floor of an entry's words share.
pub const WORDS_FLOOR: f32 = 0.4;

/// How far the best entry's words share must stand above the best entry
/// pointing elsewhere ("which session started first" is as near "How do I
/// start a new session?" as "Can I start a session on another Mac?").
pub const WORDS_BY: f32 = 0.12;

/// Lower-case words, for the phrase match.
fn plain_words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Whether `outer` holds `inner` as consecutive whole words.
fn holds(outer: &[String], inner: &[String]) -> bool {
    !inner.is_empty() && outer.windows(inner.len()).any(|w| w == inner)
}

/// The entry the question says whole, if any (the longest first).
fn by_phrase(question: &str) -> Option<usize> {
    let asked = plain_words(question);
    entries()
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            let entry = plain_words(&e.question);
            holds(&asked, &entry) || (asked.len() >= 4 && holds(&entry, &asked))
        })
        .max_by_key(|(at, e)| (plain_words(&e.question).len(), std::cmp::Reverse(*at)))
        .map(|(at, _)| at)
}

/// Each entry's words: its question's, and its section's heading's.
fn word_docs() -> &'static [Vec<String>] {
    static DOCS: OnceLock<Vec<Vec<String>>> = OnceLock::new();
    DOCS.get_or_init(|| {
        entries()
            .iter()
            .map(|e| {
                let mut words = terms(&e.question);
                words.extend(terms(&e.heading));
                words
            })
            .collect()
    })
}

/// Each entry's words share for `question` (BM25, k1 1.2, b 0.75, as a
/// share of the most the question's words could score), best first.
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    reason = "word counts of a few hundred, read as scores"
)]
pub fn by_words(question: &str) -> Vec<(usize, f32)> {
    let docs = word_docs();
    let count = docs.len().max(1) as f64;
    let average = docs.iter().map(Vec::len).sum::<usize>() as f64 / count;
    let mut asked = terms(question);
    asked.sort();
    asked.dedup();
    if asked.is_empty() {
        return Vec::new();
    }
    let idf = |term: &String| {
        let holding = docs.iter().filter(|d| d.contains(term)).count() as f64;
        ((count - holding + 0.5) / (holding + 0.5) + 1.0).ln()
    };
    let idfs: Vec<f64> = asked.iter().map(idf).collect();
    let most: f64 = idfs.iter().map(|i| i * 2.2).sum();
    let mut out: Vec<(usize, f32)> = docs
        .iter()
        .enumerate()
        .map(|(at, doc)| {
            let length = doc.len() as f64;
            let score: f64 = asked
                .iter()
                .zip(&idfs)
                .map(|(term, idf)| {
                    let tf = doc.iter().filter(|w| *w == term).count() as f64;
                    if tf == 0.0 {
                        return 0.0;
                    }
                    idf * tf * 2.2 / (tf + 1.2 * (0.25 + 0.75 * length / average.max(1.0)))
                })
                .sum();
            #[expect(clippy::cast_possible_truncation, reason = "a share in [0, 1]")]
            let share = (score / most.max(f64::EPSILON)) as f32;
            (at, share)
        })
        .filter(|(_, s)| *s > 0.0)
        .collect();
    out.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}

/// The best of `ranked` (best first) when it reaches `floor` and stands
/// `by` clear of the best entry pointing at another section.
fn clear_best(ranked: &[(usize, f32)], floor: f32, by: f32) -> Option<usize> {
    let all = entries();
    let &(first, top) = ranked.first().filter(|(_, s)| *s >= floor)?;
    let place = |at: usize| all.get(at).map(|e| e.chunk);
    let rival = ranked
        .iter()
        .find(|(at, _)| place(*at) != place(first))
        .map_or(f32::MIN, |(_, s)| *s);
    (top - rival >= by).then_some(first)
}

/// The FAQ entry `question` finds, and how: by phrase, else by meaning
/// (when the engine has embeddings), else by words; none when no search
/// is sure of one.
#[must_use]
pub fn found(
    question: &str,
    meaning: Option<&crate::features::bot::meaning::Meaning>,
) -> Option<(usize, By)> {
    if let Some(at) = by_phrase(question) {
        return Some((at, By::Phrase));
    }
    if let Some(at) = meaning
        .map(crate::features::bot::meaning::Meaning::faq)
        .and_then(|ranked| clear_best(ranked, 0.0, MEANT_BY))
    {
        return Some((at, By::Meaning));
    }
    clear_best(&by_words(question), WORDS_FLOOR, WORDS_BY).map(|at| (at, By::Words))
}

/// The most characters of the section's opening an FAQ line says.
pub const OPENING_CHARS: usize = 220;

/// The FAQ line for `question`, or `None` when no entry is found (or a
/// passage of its page came, unless by phrase): the entry's question,
/// where the guide answers it, and that section's opening when no passage
/// came.
#[must_use]
pub fn line(
    question: &str,
    meaning: Option<&crate::features::bot::meaning::Meaning>,
) -> Option<String> {
    let (at, by) = found(question, meaning)?;
    let entry = entries().get(at)?;
    let all = super::chunks();
    let chunk = all.get(entry.chunk)?;
    // The passage's pages: on one of them, the passage says it better,
    // unless the question says the entry's question whole.
    let passage: Vec<&str> = super::chosen(question, meaning)
        .into_iter()
        .filter_map(|c| all.get(c).map(|c| c.page))
        .collect();
    if passage.contains(&entry.page) && by != By::Phrase {
        return None;
    }
    let mut out = format!(
        "{FAQ_LEAD} \u{201c}{}\u{201d} is answered in {} (general; why: {})",
        entry.question,
        super::place(chunk),
        by.said()
    );
    if passage.is_empty() {
        let opening = super::chunks::said(chunk, OPENING_CHARS);
        if !opening.is_empty() {
            out.push_str(": ");
            out.push_str(&opening);
        }
    }
    Some(out)
}

#[cfg(test)]
#[path = "guide_faq_tests.rs"]
mod tests;
