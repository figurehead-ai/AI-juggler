//! 0.5.9 (AJ-E3872, the coordinator's ruling "passages, not titles"):
//! the guide cut into passages, and the one or two that answer a
//! question, as one line of Bot's smart context.
//!
//! - **Chunks.** Every page is cut at its `#`, `##` and `###` headings
//!   (a `####` stays in its section); a section longer than
//!   [`CHUNK_CHARS`] is cut again between paragraphs, each part with its
//!   heading's line first. A page's opening, before its first `##`, is a
//!   chunk headed by its title.
//! - **What each is matched by.** Its heading (with its page's title),
//!   each of its sentences, and its section's own `<!-- asks: … -->`
//!   questions; its page's title and page-level `asks:` questions count
//!   for every chunk of the page by meaning, at [`PAGE_WEIGHT`]
//!   ([`material`]); by words, the title for every chunk and the page's
//!   questions for its opening only.
//! - **Ranked by meaning** (`meaning::of`, the engine's embeddings on
//!   this Mac): a chunk's score is its nearest own line plus
//!   [`PAGE_WEIGHT`] of its page's nearest, each held against the whole
//!   prompt's vector. **Without embeddings** (another engine, another
//!   language, the helper busy) the words rank alone: BM25 over the same
//!   material, as a share of what the question's words could score
//!   ([`by_words`]); `meaning::of` logs that once per engine.
//! - **Into the context.** The best chunk, and the next when it comes
//!   within [`MEANT_CLOSE`] (or [`WORDS_CLOSE`]), each from its start (a
//!   section's first paragraph is always kept), cut at a sentence end,
//!   within [`PASSAGE_CHARS`] together, after its place ("“Switch
//!   account” › Start a switch"), which is how an answer names it. Below
//!   the floor ([`MEANT_FLOOR`], [`WORDS_FLOOR`]), or not clear of every
//!   other page by [`MEANT_BY`] ([`WORDS_BY`]), nothing comes: no titles,
//!   no teasers. The run puts the line first when the guide is the clear
//!   answer ([`clear_answer`]), else below the answer-ready facts.

use std::collections::HashMap;
use std::sync::OnceLock;

use super::{PAGES, at_a_sentence_end, cut_at_word, link_texts, page_title, terms};

/// The most characters of markdown one chunk holds, its heading's line
/// apart (a paragraph longer than this is a chunk of its own).
pub const CHUNK_CHARS: usize = 700;

/// The most characters the passages of one smart-context line say
/// together (their places and the lead apart): the line stays near 110
/// tokens, under a third of the 4K row's 380-token `world` share, so the
/// records the question read (an Account's room) still fit beside it.
pub const PASSAGE_CHARS: usize = 300;

/// How a passage line starts (the run finds it by this to put it first).
pub const PASSAGE_LEAD: &str = "From the guide,";

/// One passage of the guide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chunk {
    /// Its page's name (`switching`).
    pub page: &'static str,
    /// Its heading, as written (its page's title for the opening).
    pub heading: String,
    /// Its markdown, its heading's line first.
    pub text: String,
    /// Its section's own `asks:` questions (its first part only).
    pub asks: Vec<String>,
}

/// Whose a line of [`material`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    /// A page's (its index in [`PAGES`]): its title and its `asks:`.
    Page(usize),
    /// A chunk's (its index in [`chunks`]).
    Chunk(usize),
}

/// The questions an `<!-- asks: … | … -->` line lists.
fn asks_line(line: &str) -> Option<Vec<String>> {
    let rest = line
        .trim()
        .strip_prefix("<!-- asks:")?
        .strip_suffix("-->")?;
    Some(
        rest.split('|')
            .map(str::trim)
            .filter(|q| !q.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

/// `body`'s page-level `asks:` questions (before its first `##`).
#[must_use]
pub fn page_asks(body: &str) -> Vec<String> {
    body.lines()
        .take_while(|l| !l.starts_with("## "))
        .find_map(asks_line)
        .unwrap_or_default()
}

/// A heading line's level and words (`#` to `###`).
fn heading_of(line: &str) -> Option<(usize, &str)> {
    let level = line.chars().take_while(|c| *c == '#').count();
    (1..=3)
        .contains(&level)
        .then(|| line[level..].strip_prefix(' '))
        .flatten()
        .map(|words| (level, words.trim()))
}

/// Every chunk of the guide, built once.
#[must_use]
pub fn chunks() -> &'static [Chunk] {
    static CHUNKS: OnceLock<Vec<Chunk>> = OnceLock::new();
    CHUNKS.get_or_init(|| {
        let mut out = Vec::new();
        for (page, body) in PAGES {
            for (heading, lines, asks) in page_sections(page, body) {
                out.extend(parts(page, &heading, &lines, asks));
            }
        }
        out
    })
}

/// A page's sections: each heading, its lines (the heading's first) and
/// its own `asks:` questions.
fn page_sections(page: &'static str, body: &str) -> Vec<(String, Vec<String>, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>, Vec<String>)> =
        vec![(page_title(page).to_owned(), Vec::new(), Vec::new())];
    let mut fenced = false;
    for line in body.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        if !fenced {
            if line.trim_start().starts_with("<!--") {
                // A section's own questions; the page's are its material.
                if out.len() > 1
                    && let Some(asks) = asks_line(line)
                    && let Some(last) = out.last_mut()
                {
                    last.2.extend(asks);
                }
                continue;
            }
            if let Some((level, words)) = heading_of(line)
                && level > 1
            {
                out.push((words.to_owned(), Vec::new(), Vec::new()));
            }
        }
        if let Some(last) = out.last_mut() {
            last.1.push(line.to_owned());
        }
    }
    out
}

/// A section's chunks: its paragraphs, in order, at most [`CHUNK_CHARS`]
/// a chunk, each with the heading's line first.
fn parts(page: &'static str, heading: &str, lines: &[String], asks: Vec<String>) -> Vec<Chunk> {
    // The heading's line (the opening's title line), then paragraphs.
    let (head, rest): (String, &[String]) = match lines.first() {
        Some(first) if first.starts_with('#') => (first.clone(), &lines[1..]),
        _ => (format!("# {heading}"), lines),
    };
    let mut paragraphs: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut fenced = false;
    for line in rest {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        if line.trim().is_empty() && !fenced {
            if !current.trim().is_empty() {
                paragraphs.push(std::mem::take(&mut current));
            }
            current.clear();
            continue;
        }
        current.push_str(line);
        current.push('\n');
    }
    if !current.trim().is_empty() {
        paragraphs.push(current);
    }
    let mut out: Vec<Chunk> = Vec::new();
    let mut body = String::new();
    for paragraph in paragraphs {
        if !body.is_empty() && body.len() + paragraph.len() > CHUNK_CHARS {
            out.push(chunk(page, heading, &head, &body));
            body.clear();
        }
        if !body.is_empty() {
            body.push('\n');
        }
        body.push_str(&paragraph);
    }
    if !body.trim().is_empty() {
        out.push(chunk(page, heading, &head, &body));
    }
    if let Some(first) = out.first_mut() {
        first.asks = asks;
    }
    out
}

fn chunk(page: &'static str, heading: &str, head: &str, body: &str) -> Chunk {
    Chunk {
        page,
        heading: heading.to_owned(),
        text: format!("{head}\n\n{}", body.trim_end()),
        asks: Vec::new(),
    }
}

/// `chunk`'s words as plain sentences: no headings, list marks, bold,
/// code marks or link targets; a list item that ends without a stop gets
/// one, so items read as sentences.
#[must_use]
pub fn plain(chunk: &Chunk) -> String {
    plain_lines(chunk.text.lines().skip(1))
}

/// 0.5.11 (must 48 on Sam's Accounts screen: `guide` gave the section as
/// written, its `### Start with your usual settings` run into the text,
/// and the answer said "sign in using your usual settings" and lost "a
/// fresh app starts empty"): a guide passage's markdown `text` as plain
/// sentences, read as [`plain`] reads a chunk, heading line included.
/// Every word stays; only the marks go.
#[must_use]
pub fn plain_text(text: &str) -> String {
    plain_lines(text.lines())
}

fn plain_lines<'a>(lines: impl Iterator<Item = &'a str>) -> String {
    let mut out = String::new();
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("```") {
            continue;
        }
        let (item, words) = list_item(trimmed);
        let words = words.trim_start_matches('#').trim();
        if item && !out.is_empty() && !out.ends_with(['.', '!', '?', ':', ';']) {
            out.push(';');
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(words);
    }
    let out = link_texts(&out.replace("**", "").replace('`', ""));
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether `line` is a list item, and its words.
fn list_item(line: &str) -> (bool, &str) {
    if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
        return (true, rest);
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits > 0
        && let Some(rest) = line[digits..].strip_prefix(". ")
    {
        return (true, rest);
    }
    (false, line)
}

/// `text`'s sentences, each at least a few words.
fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut start = 0;
    let bytes: Vec<(usize, char)> = text.char_indices().collect();
    for (i, (at, c)) in bytes.iter().enumerate() {
        let ends = matches!(c, '.' | '!' | '?' | ';' | ':')
            && bytes
                .get(i + 1)
                .is_none_or(|(_, next)| next.is_whitespace());
        if ends {
            let end = at + c.len_utf8();
            out.push(text[start..end].trim().to_owned());
            start = end;
        }
    }
    out.push(text[start..].trim().to_owned());
    out.retain(|s| s.split_whitespace().count() >= 3);
    out
}

/// The most sentences of one chunk matched by meaning (the rest of a long
/// list adds little and costs an embedding each).
const SENTENCES_PER_CHUNK: usize = 14;

/// What each page and chunk is matched by, built once: each page's title
/// and page-level `asks:`; each chunk's heading with its page's title,
/// its sentences and its section's `asks:`.
#[must_use]
pub fn material() -> &'static [(Owner, String)] {
    static MATERIAL: OnceLock<Vec<(Owner, String)>> = OnceLock::new();
    MATERIAL.get_or_init(|| {
        let mut out = Vec::new();
        for (i, (page, body)) in PAGES.iter().enumerate() {
            out.push((Owner::Page(i), page_title(page).to_owned()));
            out.extend(page_asks(body).into_iter().map(|q| (Owner::Page(i), q)));
        }
        for (i, chunk) in chunks().iter().enumerate() {
            let title = page_title(chunk.page);
            let heading = if chunk.heading == title {
                title.to_owned()
            } else {
                format!("{title}: {}", chunk.heading)
            };
            out.push((Owner::Chunk(i), heading));
            out.extend(chunk.asks.iter().map(|q| (Owner::Chunk(i), q.clone())));
            out.extend(
                sentences(&plain(chunk))
                    .into_iter()
                    .take(SENTENCES_PER_CHUNK)
                    .map(|s| (Owner::Chunk(i), s)),
            );
        }
        out
    })
}

/// The share of a page's nearness a chunk's score takes (its own
/// nearest line counts whole): the page says which area the question is
/// about, the chunk which part of it answers.
pub const PAGE_WEIGHT: f32 = 0.5;

/// The page a chunk is on, by its index in [`PAGES`].
fn page_index(page: &str) -> usize {
    PAGES.iter().position(|(p, _)| *p == page).unwrap_or(0)
}

/// Each chunk's score from its own nearest line and its page's (each
/// `None` when it had no vector): best first, at most `n`, with the line
/// it was nearest.
#[must_use]
pub fn ranked_by_meaning(near: &[(Owner, f32, &str)], n: usize) -> Vec<(usize, f32, String)> {
    let mut page_best: HashMap<usize, f32> = HashMap::new();
    let mut chunk_best: HashMap<usize, (f32, &str)> = HashMap::new();
    for (owner, score, line) in near {
        match owner {
            Owner::Page(p) => {
                let best = page_best.entry(*p).or_insert(f32::MIN);
                *best = best.max(*score);
            }
            Owner::Chunk(c) => {
                let best = chunk_best.entry(*c).or_insert((f32::MIN, ""));
                if *score > best.0 {
                    *best = (*score, line);
                }
            }
        }
    }
    let all = chunks();
    let out: Vec<(usize, f32, String)> = chunk_best
        .into_iter()
        .filter_map(|(c, (own, line))| {
            let page = page_index(all.get(c)?.page);
            let page_near = page_best.get(&page).copied().unwrap_or(0.0);
            Some((c, own + PAGE_WEIGHT * page_near, line.to_owned()))
        })
        .collect();
    best_first(out, n, |(c, score, _)| (*c, *score))
}

/// `scored` best first by the score `key` reads (a tie by the lower
/// chunk index), at most `n`.
fn best_first<T>(mut scored: Vec<T>, n: usize, key: impl Fn(&T) -> (usize, f32)) -> Vec<T> {
    scored.sort_by(|a, b| {
        let ((a_at, a_score), (b_at, b_score)) = (key(a), key(b));
        b_score.total_cmp(&a_score).then(a_at.cmp(&b_at))
    });
    scored.truncate(n);
    scored
}

/// The floor a chunk's meaning score must reach to come in: nearer the
/// question than the guide's lines are on average (the vectors are
/// centred on their mean, so 0 is "no nearer than any"). Not yet
/// calibrated on the real helper (`guide_passages_calibrate`): the margin
/// ([`MEANT_BY`]) decides, as the page margin did before.
pub const MEANT_FLOOR: f32 = 0.0;

/// How near the second chunk's meaning score must come to the first's
/// for it to come in too.
pub const MEANT_CLOSE: f32 = 0.03;

/// The floor of a chunk's words score ([`by_words`]: the share of what
/// the question's words could score).
pub const WORDS_FLOOR: f32 = 0.3;

/// How near the second chunk's words score must come to the first's.
pub const WORDS_CLOSE: f32 = 0.05;

/// The fallback without embeddings: each chunk's BM25 over its words,
/// its heading's twice, its section's `asks:` and its page's title and
/// `asks:`, as a share of the most the question's words could score
/// (`shares`): best first, at most `n`.
#[must_use]
pub fn by_words(question: &str, n: usize) -> Vec<(usize, f32)> {
    best_first(shares(word_docs(), question), n, |&scored| scored)
}

/// Each of `docs`' BM25 (k1 1.2, b 0.75) for `question`'s words, as a
/// share of the most they could score (each word's idf times k1 + 1; a
/// word no doc says counts at the rarest's), unordered; the docs that
/// score nothing left out. The guide's chunks and its FAQ rank by it.
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    reason = "word counts of a few thousand, read as scores"
)]
pub(super) fn shares(docs: &[Vec<String>], question: &str) -> Vec<(usize, f32)> {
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
    docs.iter()
        .enumerate()
        .map(|(i, doc)| {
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
            (i, share)
        })
        .filter(|(_, s)| *s > 0.0)
        .collect()
}

/// Each chunk's words for [`by_words`], built once.
fn word_docs() -> &'static [Vec<String>] {
    static DOCS: OnceLock<Vec<Vec<String>>> = OnceLock::new();
    DOCS.get_or_init(|| {
        // A page's questions stand where it opens (its `asks:` line is
        // there): they go with its opening chunk, its title with every one.
        let page_asks: HashMap<&str, Vec<String>> = PAGES
            .iter()
            .map(|(page, body)| {
                let words = page_asks(body).iter().flat_map(|ask| terms(ask)).collect();
                (*page, words)
            })
            .collect();
        let mut opened: Vec<&str> = Vec::new();
        chunks()
            .iter()
            .map(|chunk| {
                let mut words = terms(&plain(chunk));
                for _ in 0..2 {
                    words.extend(terms(&chunk.heading));
                }
                for ask in &chunk.asks {
                    words.extend(terms(ask));
                }
                words.extend(terms(page_title(chunk.page)));
                if !opened.contains(&chunk.page) {
                    opened.push(chunk.page);
                    words.extend(page_asks.get(chunk.page).cloned().unwrap_or_default());
                }
                words
            })
            .collect()
    })
}

/// How far the best chunk's meaning score must stand above the best
/// chunk of any other page: a question the guide answers is nearer one
/// page than the rest; one about the user's own records is near many.
/// From the page calibration on Apple's embedding (2026-12-11, 16
/// questions): right pages stood +0.054 to +0.248 clear, the nearest wrong
/// one +0.040 and small talk at most +0.027.
pub const MEANT_BY: f32 = 0.05;

/// How far the best chunk's words share must stand above the best chunk
/// of any other page.
pub const WORDS_BY: f32 = 0.04;

/// How far the best chunk must stand above every other page's for the
/// guide to be the clear answer, so its passage goes first in the smart
/// context, above the answer-ready facts code read by the question's words
/// (`passage_first`): rows 47 and 48 stand +0.18 and +0.20 clear by words,
/// a data question ("which account has room", "how much room on work max")
/// +0.06 and +0.13, row 46 +0.05.
pub const WORDS_CLEAR: f32 = 0.15;

/// [`WORDS_CLEAR`] by meaning: right pages stood +0.054 to +0.248 clear in
/// the page calibration; not yet calibrated on chunks.
pub const MEANT_CLEAR: f32 = 0.12;

/// The guide's chunks ranked for `question`, best first, by meaning when
/// there is one, else by words, with that ranking's floor, margin, close
/// and clear bars.
fn ranking(
    question: &str,
    meaning: Option<&crate::features::bot::meaning::Meaning>,
) -> (Vec<(usize, f32)>, [f32; 4]) {
    match meaning.filter(|m| !m.guide_chunks().is_empty()) {
        Some(meaning) => (
            meaning
                .guide_chunks()
                .iter()
                .map(|(chunk, score, _)| (*chunk, *score))
                .collect(),
            [MEANT_FLOOR, MEANT_BY, MEANT_CLOSE, MEANT_CLEAR],
        ),
        None => (
            by_words(question, usize::MAX),
            [WORDS_FLOOR, WORDS_BY, WORDS_CLOSE, WORDS_CLEAR],
        ),
    }
}

/// The best chunk, its score and how far it stands above the best chunk
/// of any other page, when it reaches the floor.
fn best(ranked: &[(usize, f32)], floor: f32) -> Option<(usize, f32, f32)> {
    let all = chunks();
    let page = |chunk: usize| all.get(chunk).map(|c| c.page);
    let &(first, top) = ranked.first().filter(|(_, s)| *s >= floor)?;
    let rival = ranked
        .iter()
        .find(|(c, _)| page(*c) != page(first))
        .map_or(f32::MIN, |(_, s)| *s);
    Some((first, top, top - rival))
}

/// The chunks that come in for `question`, best first (one or two), by
/// meaning when there is one, else by words: the best when it reaches the
/// floor and stands clear of every other page by its margin, and the next
/// when it comes close; none otherwise.
#[must_use]
pub fn chosen(
    question: &str,
    meaning: Option<&crate::features::bot::meaning::Meaning>,
) -> Vec<usize> {
    let (ranked, [floor, by, close, _]) = ranking(question, meaning);
    let Some((first, top, _)) = best(&ranked, floor).filter(|b| b.2 >= by) else {
        return Vec::new();
    };
    let mut out = vec![first];
    if let Some(&(second, score)) = ranked.get(1)
        && second != first
        && score >= floor
        && top - score <= close
    {
        out.push(second);
    }
    out
}

/// Whether the guide is the clear answer to `question`: its passage then
/// leads the smart context (`WORDS_CLEAR`, `MEANT_CLEAR`).
#[must_use]
pub fn clear_answer(
    question: &str,
    meaning: Option<&crate::features::bot::meaning::Meaning>,
) -> bool {
    let (ranked, [floor, _, _, clear]) = ranking(question, meaning);
    best(&ranked, floor).is_some_and(|(_, _, margin)| margin >= clear)
}

/// 0.5.9 (AJ-E3872): the guide's passages for `question` as one line of
/// the smart context, or `None` when no chunk reaches the floor. Each
/// passage gives its place (page title › heading, how an answer names
/// it) and its chunk from the start, cut at a sentence end; the first
/// takes what it needs of [`PASSAGE_CHARS`], at most three fifths when a
/// second comes. The line says a live fact wins where they differ (the
/// guide is general; the context's facts are this user's).
#[must_use]
pub fn passage(
    question: &str,
    meaning: Option<&crate::features::bot::meaning::Meaning>,
) -> Option<String> {
    let all = chunks();
    let picked = chosen(question, meaning);
    let chosen: Vec<&Chunk> = picked.iter().filter_map(|i| all.get(*i)).collect();
    let first = chosen.first()?;
    // 0.5.10 (AJ-E3888, must 72 on the real model: "what does Keep alive
    // do" got the passage's first sentence only, so "off until you turn
    // it on" and "at most 3 times in 10 minutes" never reached it): a
    // question that says an FAQ question whole is the guide's to answer,
    // so its passage has three times the room (twice still ended before
    // the section's list, where "at most 3 times in 10 minutes" is).
    let whole =
        super::faq::found(question, meaning).is_some_and(|(_, by)| by == super::faq::By::Phrase);
    let room = if whole {
        PASSAGE_CHARS * 3
    } else {
        PASSAGE_CHARS
    };
    let first_room = if chosen.len() > 1 { room * 3 / 5 } else { room };
    // 0.5.11 (the gate's 0.5.70 run, must 72: a section longer than a
    // chunk is split, and its list, where "at most 3 times in 10 minutes"
    // is, was a chunk of its own that never came): a question the guide's
    // FAQ answers whole reads its section on past the first chunk.
    let first_said = match picked.first() {
        Some(at) if whole => said_text(&section_text(all, *at), first_room),
        _ => said(first, first_room),
    };
    let mut line = format!(
        "{PASSAGE_LEAD} {} (general, a fact here about this user wins): {first_said}",
        place(first)
    );
    if let Some(second) = chosen.get(1) {
        let room = room.saturating_sub(first_said.chars().count());
        let second_said = said(second, room);
        if !second_said.is_empty() {
            line.push_str(" Also from the guide, ");
            line.push_str(&place(second));
            line.push_str(": ");
            line.push_str(&second_said);
        }
    }
    Some(line)
}

/// `chunk`'s place: “Page title” › heading (the title alone for a page's
/// opening).
#[must_use]
pub fn place(chunk: &Chunk) -> String {
    let title = page_title(chunk.page);
    if chunk.heading == title {
        format!("\u{201c}{title}\u{201d}")
    } else {
        format!("\u{201c}{title}\u{201d} \u{203a} {}", chunk.heading)
    }
}

/// `chunk`'s plain words from the start, at most `room` characters, cut
/// at a sentence end (at a word, with "…", when its first sentence is
/// longer than that).
pub(super) fn said(chunk: &Chunk, room: usize) -> String {
    said_text(&plain(chunk), room)
}

/// The plain words of chunk `at` and the chunks after it under the same
/// page and heading (one section split at [`CHUNK_CHARS`]), in order.
fn section_text(all: &[Chunk], at: usize) -> String {
    let Some(first) = all.get(at) else {
        return String::new();
    };
    all.iter()
        .skip(at)
        .take_while(|c| c.page == first.page && c.heading == first.heading)
        .map(plain)
        .collect::<Vec<_>>()
        .join(" ")
}

/// `text` at most `room` characters, cut at a sentence end (at a word,
/// with "…", when its first sentence is longer than that).
fn said_text(text: &str, room: usize) -> String {
    let text = text.to_owned();
    if text.chars().count() <= room {
        return text;
    }
    let cut: String = text.chars().take(room).collect();
    let ended = at_a_sentence_end(&cut, true);
    if ended.len() < cut.len() && ended.ends_with(['.', '!', '?']) {
        ended
    } else {
        cut_at_word(&text, room)
    }
}

/// Whether `line` is one of the guide's: its passage or its FAQ entry
/// (0.5.10, `faq::line`).
#[must_use]
pub fn is_guide_line(line: &str) -> bool {
    line.starts_with(PASSAGE_LEAD) || line.starts_with(super::faq::FAQ_LEAD)
}
