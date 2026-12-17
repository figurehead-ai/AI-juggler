//! 0.5.7 smart context's whole-prompt search (`docs/design/bot-north-star.md`
//! §1: keyword, phrase and whole-prompt search): how near a question's
//! meaning is to each section's own description, from the embeddings the
//! engine Bot runs on has on this Mac (Apple's: the sentence and word
//! embeddings macOS ships, through its helper; never a download). The
//! words' search ([`super::seed::relevance`]) adds to it; where there are
//! no embeddings (another engine, another language, the helper busy) the
//! words rank alone and one log line names the engine.
//!
//! How a section is scored, the same for every one:
//! - its description is split into its clauses (and kept whole); each is
//!   embedded once and kept for the app's life;
//! - every sentence vector is centred on the mean of all the
//!   descriptions' clause vectors, so what every question shares ("what
//!   is …") weighs nothing;
//! - a section's nearness is its best clause's cosine to the question;
//!   from the sentence vector, and from the mean vector of the content
//!   words (nouns, verbs, adjectives, adverbs) when both have one;
//! - its **margin** is that nearness less the best other section's: what
//!   ranks is a section the question is nearer to than to any other.
//!
//! Privacy: a question's vector lives for its turn only; it is never
//! stored, logged or sent. The descriptions' vectors are the app's own
//! words.
//!
//! [`nearness`] holds any texts against groups of the app's own lines the
//! same way (0.5.7: the answer check's refusals, `agent::sense`): a
//! draft's vectors live for its turn only too.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use super::dto::BotLang;
use super::model::BotModel;
use super::seed::Section;
use crate::features::ai::engine::Embedding;

/// How near a question is to each section, beyond the others.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Meaning {
    /// Each section's margin over the best other, by key, and its nearest
    /// clause.
    margins: HashMap<&'static str, (f32, String)>,
    /// How long the question's embedding took, in ms.
    pub took_ms: u64,
    /// The question's sentence embedding, for the world model's seed by
    /// meaning (it lives for the turn only, like this whole value).
    asked: Vec<f32>,
    /// The question's content words' mean vector, when it has one (for
    /// [`join`]).
    asked_words: Option<Vec<f32>>,
    /// 0.5.9 (AJ-E3872, the ruling "passages, not titles"): the guide's
    /// chunks nearest the question, best first, at most [`GUIDE_RANKED`],
    /// each with its score (`guide_chunks::ranked_by_meaning`) and the
    /// line it was nearest (`guide::passage` reads them).
    guide: Vec<(usize, f32, String)>,
    /// 0.5.10 (AJ-E3872 req. 1): each FAQ entry's nearness to the
    /// question (`guide::faq::entries`), best first (`guide::faq::found`
    /// reads them).
    faq: Vec<(usize, f32)>,
    /// An aside turn's ([`Meaning::set_aside`]).
    aside: bool,
}

impl Meaning {
    /// `key`'s margin and nearest clause, when it was scored.
    #[must_use]
    pub fn margin(&self, key: &str) -> Option<(f32, &str)> {
        self.margins
            .get(key)
            .map(|(m, clause)| (*m, clause.as_str()))
    }

    /// 0.5.9 (AJ-E3872): the guide's chunks nearest the question, best
    /// first, each with its score and the line it was nearest.
    #[must_use]
    pub fn guide_chunks(&self) -> &[(usize, f32, String)] {
        &self.guide
    }

    /// 0.5.10 (AJ-E3872 req. 1): each FAQ entry's nearness to the
    /// question, best first.
    #[must_use]
    pub fn faq(&self) -> &[(usize, f32)] {
        &self.faq
    }

    /// A meaning with FAQ entry `entry` scored `score` (tests).
    #[must_use]
    pub fn with_faq(mut self, entry: usize, score: f32) -> Self {
        self.faq.push((entry, score));
        self.faq.sort_by(|a, b| b.1.total_cmp(&a.1));
        self
    }

    /// 0.5.9 (AJ-E3872): an aside turn (a how-to about AI Juggler reads as
    /// no question about the user's work, so a passage past the floor
    /// still comes: "How do I add another Claude profile?" did, on the
    /// real model).
    pub fn set_aside(&mut self) {
        self.aside = true;
    }

    /// Whether this is an aside turn's meaning ([`Meaning::set_aside`]).
    #[must_use]
    pub const fn aside(&self) -> bool {
        self.aside
    }

    /// A meaning with guide chunk `chunk` scored `score` (tests, and a
    /// fake engine's).
    #[must_use]
    pub fn with_guide(mut self, chunk: usize, score: f32) -> Self {
        self.guide.push((chunk, score, String::new()));
        self.guide.sort_by(|a, b| b.1.total_cmp(&a.1));
        self
    }

    /// The question's sentence embedding (`None` when it has none).
    #[must_use]
    pub fn vector(&self) -> Option<&[f32]> {
        (!self.asked.is_empty()).then_some(self.asked.as_slice())
    }

    /// A meaning with these margins (tests, and a fake engine's).
    #[must_use]
    pub fn of_margins(margins: &[(&'static str, f32, &str)]) -> Self {
        Self {
            margins: margins
                .iter()
                .map(|(key, m, clause)| (*key, (*m, (*clause).to_owned())))
                .collect(),
            took_ms: 0,
            asked: Vec::new(),
            asked_words: None,
            guide: Vec::new(),
            faq: Vec::new(),
            aside: false,
        }
    }
}

/// The descriptions' clauses' embeddings, by engine and text: computed
/// once (the app's own words, never a question's).
fn kept() -> &'static Mutex<HashMap<String, Embedding>> {
    static KEPT: OnceLock<Mutex<HashMap<String, Embedding>>> = OnceLock::new();
    KEPT.get_or_init(|| Mutex::new(HashMap::new()))
}

/// The engines already logged as having no embeddings (one line each).
fn logged() -> &'static Mutex<Vec<String>> {
    static LOGGED: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
    LOGGED.get_or_init(|| Mutex::new(Vec::new()))
}

/// A description's clauses: the whole of it, then each part between its
/// colons, semicolons and commas.
#[must_use]
pub fn clauses(label: &str) -> Vec<String> {
    let mut out = vec![label.to_owned()];
    out.extend(
        label
            .split([':', ';', ','])
            .map(str::trim)
            .filter(|part| !part.is_empty() && *part != label)
            .map(str::to_owned),
    );
    out
}

/// The question's meaning against `sections` (each section scored against
/// the others), from `model`'s embeddings; `None` when it has none for
/// `lang` now (the words rank alone).
#[must_use]
pub fn of(
    model: &dyn BotModel,
    sections: &[&'static Section],
    question: &str,
    lang: BotLang,
) -> Option<Meaning> {
    // The descriptions are English: another language's vectors would be
    // compared across two spaces.
    if lang != BotLang::En || question.trim().is_empty() {
        return None;
    }
    let all: Vec<(usize, String)> = sections
        .iter()
        .enumerate()
        .flat_map(|(i, s)| clauses(s.label).into_iter().map(move |c| (i, c)))
        .collect();
    let lines: Vec<String> = all.iter().map(|(_, c)| c.clone()).collect();
    let (asked, kept, took_ms) = embedded(
        model,
        &[question.to_owned()],
        &lines,
        "smart context: no embeddings on this engine; ranking by words alone",
    )?;
    let asked = asked.into_iter().next()?;
    if asked.sentence.is_empty() {
        return None;
    }
    // A clause the embedding has no vector for is left out.
    let vectors: Vec<(usize, String, Embedding)> = all
        .iter()
        .filter_map(|(i, c)| kept.get(c).map(|v| (*i, c.clone(), v.clone())))
        .filter(|(_, _, v)| !v.sentence.is_empty())
        .collect();
    let keys: Vec<&'static str> = sections.iter().map(|s| s.key).collect();
    let margins = margins(&keys, &asked, &vectors)?;
    // 0.5.9 (AJ-E3872): the guide's chunks against the same question
    // vector; their lines embedded in a call of their own, once for the
    // app's life, so a failure there never takes the sections' meaning
    // with it (the passages then rank by words alone).
    let material = super::tools::guide::material();
    let guide_lines: Vec<String> = material.iter().map(|(_, line)| line.clone()).collect();
    let guide = embedded(
        model,
        &[],
        &guide_lines,
        "guide: no embeddings for its passages on this engine; ranking them by words alone",
    )
    .map(|(_, kept, _)| nearest_chunks(material, &asked, &kept))
    .unwrap_or_default();
    let (guide, faq) = guide;
    Some(Meaning {
        margins,
        took_ms,
        asked_words: asked.words,
        asked: asked.sentence,
        guide,
        faq,
        aside: false,
    })
}

/// 0.5.9 (AJ-E3872, the world model's feature nodes and facets): `more`
/// sections' margins over every section (`base` and `more`), from the
/// question's own embedding already made, added to `meaning`. The `base`
/// sections' margins stay exactly as [`of`] made them (they were
/// calibrated against each other); a `more` section's own margin is said
/// against all of them, so it ranks like any section. The labels are
/// embedded once for the app's life; nothing when the engine has none.
pub fn join(
    model: &dyn BotModel,
    base: &[&'static Section],
    more: &[&'static Section],
    meaning: &mut Meaning,
) {
    if meaning.asked.is_empty() || more.is_empty() {
        return;
    }
    let all: Vec<&'static Section> = base.iter().chain(more).copied().collect();
    let clauses: Vec<(usize, String)> = all
        .iter()
        .enumerate()
        .flat_map(|(i, s)| clauses(s.label).into_iter().map(move |c| (i, c)))
        .collect();
    let lines: Vec<String> = clauses.iter().map(|(_, c)| c.clone()).collect();
    let Some((_, kept, _)) = embedded(
        model,
        &[],
        &lines,
        "world model: no embeddings for its feature nodes on this engine; ranking them by words alone",
    ) else {
        return;
    };
    let vectors: Vec<(usize, String, Embedding)> = clauses
        .iter()
        .filter_map(|(i, c)| kept.get(c).map(|v| (*i, c.clone(), v.clone())))
        .filter(|(_, _, v)| !v.sentence.is_empty())
        .collect();
    let asked = Embedding {
        sentence: meaning.asked.clone(),
        words: meaning.asked_words.clone(),
    };
    let keys: Vec<&'static str> = all.iter().map(|s| s.key).collect();
    let Some(found) = margins(&keys, &asked, &vectors) else {
        return;
    };
    for section in more {
        if let Some(margin) = found.get(section.key) {
            meaning.margins.insert(section.key, margin.clone());
        }
    }
}

/// The guide's chunks, best first: each with its score and its nearest line.
type Ranked = Vec<(usize, f32, String)>;

/// How many guide chunks a meaning keeps, best first (enough that the
/// best of another page is among them, for the passage's margin).
pub const GUIDE_RANKED: usize = 64;

/// The guide's chunks nearest `asked`, best first, at most
/// [`GUIDE_RANKED`]: each line of `material` held against the question as
/// a section's clauses are (its sentence vector centred on the mean of
/// all the lines', midpoint with the content words' when both have them),
/// then scored by `guide_chunks::ranked_by_meaning`; empty with no
/// vectors. 0.5.10: with each FAQ entry's nearness, best first (its
/// question is one of the lines).
fn nearest_chunks(
    material: &[(super::tools::guide::Owner, String)],
    asked: &Embedding,
    kept: &HashMap<String, Embedding>,
) -> (Ranked, Vec<(usize, f32)>) {
    let vectors: Vec<(super::tools::guide::Owner, &str, &Embedding)> = material
        .iter()
        .filter_map(|(owner, line)| kept.get(line).map(|v| (*owner, line.as_str(), v)))
        .filter(|(_, _, v)| !v.sentence.is_empty())
        .collect();
    let Some(centre) = mean(vectors.iter().map(|(_, _, v)| v.sentence.as_slice())) else {
        return (Vec::new(), Vec::new());
    };
    let question = minus(&asked.sentence, &centre);
    let near: Vec<(super::tools::guide::Owner, f32, &str)> = vectors
        .iter()
        .map(|(owner, line, v)| {
            let by_sentence = cosine(&question, &minus(&v.sentence, &centre));
            let near = match (&asked.words, &v.words) {
                (Some(a), Some(b)) => f32::midpoint(by_sentence, cosine(a, b)),
                _ => by_sentence,
            };
            (*owner, near, *line)
        })
        .collect();
    let by_line: HashMap<&str, f32> = near
        .iter()
        .map(|(_, score, line)| (*line, *score))
        .collect();
    let mut faq: Vec<(usize, f32)> = super::tools::guide::faq::entries()
        .iter()
        .enumerate()
        .filter_map(|(at, entry)| by_line.get(entry.question.as_str()).map(|s| (at, *s)))
        .collect();
    faq.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    (
        super::tools::guide::ranked_by_meaning(&near, GUIDE_RANKED),
        faq,
    )
}

/// `asked`'s embeddings, and `lines`' (the app's own words, each embedded
/// once and kept for the app's life, by engine), in one call to `model`;
/// with the call's time in ms. `None` when the engine has none now: one
/// log line per engine and use (`fallback` says what is done instead).
fn embedded(
    model: &dyn BotModel,
    asked: &[String],
    lines: &[String],
    fallback: &str,
) -> Option<(Vec<Embedding>, HashMap<String, Embedding>, u64)> {
    let engine = model
        .status()
        .engine
        .unwrap_or_else(|| "no engine".to_owned());
    let key = |text: &str| format!("{engine}\u{0}{text}");
    let missing: Vec<String> = {
        let kept = kept().lock().ok()?;
        let mut seen = std::collections::HashSet::new();
        lines
            .iter()
            .filter(|l| !kept.contains_key(&key(l)) && seen.insert((*l).clone()))
            .cloned()
            .collect()
    };
    let mut texts = asked.to_vec();
    texts.extend(missing.iter().cloned());
    let started = Instant::now();
    // Nothing new to embed: every line is kept (the guide's, after its
    // first question).
    let embedded = if texts.is_empty() {
        Vec::new()
    } else {
        match model.embed(&texts, "en") {
            Ok(embedded) if embedded.len() == texts.len() => embedded,
            Ok(_) => return None,
            Err(why) => {
                log_once(&engine, fallback, &why);
                return None;
            }
        }
    };
    let took_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let mut embedded = embedded.into_iter();
    let asked: Vec<Embedding> = embedded.by_ref().take(asked.len()).collect();
    // A line the embedding has no vector for is kept empty, so it isn't
    // asked again.
    let mut kept = kept().lock().ok()?;
    for (text, vector) in missing.iter().zip(embedded) {
        kept.insert(key(text), vector);
    }
    let lines = lines
        .iter()
        .filter_map(|l| kept.get(&key(l)).map(|v| (l.clone(), v.clone())))
        .collect();
    Some((asked, lines, took_ms))
}

/// One log line per engine and use: `what` it does without `why`'s
/// embeddings or recognizer (never the text asked).
pub(crate) fn log_once(engine: &str, what: &str, why: &str) {
    let key = format!("{engine}\u{0}{what}");
    if let Ok(mut logged) = logged().lock()
        && !logged.contains(&key)
    {
        logged.push(key);
        tracing::info!(target: "bot", engine = %engine, why = %why, "{what}");
    }
}

/// A group of the app's own lines a text is held against.
#[derive(Debug, Clone, Copy)]
pub struct Anchors {
    /// The group's key.
    pub key: &'static str,
    /// Its lines.
    pub lines: &'static [&'static str],
}

/// Each text's nearness to each group, by key, and how long the texts'
/// embedding took.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Nearness {
    /// Per text asked, in order: each group's nearness (empty where the
    /// text had no vector).
    pub of: Vec<HashMap<&'static str, f32>>,
    /// The embedding's time, in ms.
    pub took_ms: u64,
}

/// `texts` held against `groups`, as a question is against the sections:
/// a group's nearness is its best line's cosine, from the sentence
/// vectors centred on the mean of every line's (what all share weighs
/// nothing) and, when every vector has one, from the content words' (the
/// two averaged). `None` without embeddings now, or in another language
/// (the lines are English); `fallback` names what is done instead.
#[must_use]
pub fn nearness(
    model: &dyn BotModel,
    groups: &[Anchors],
    texts: &[String],
    lang: BotLang,
    fallback: &str,
) -> Option<Nearness> {
    if lang != BotLang::En || texts.is_empty() {
        return None;
    }
    let lines: Vec<String> = groups
        .iter()
        .flat_map(|g| g.lines.iter().map(|l| (*l).to_owned()))
        .collect();
    let (asked, kept, took_ms) = embedded(model, texts, &lines, fallback)?;
    let vectors: Vec<(&'static str, &Embedding)> = groups
        .iter()
        .flat_map(|g| g.lines.iter().map(move |l| (g.key, *l)))
        .filter_map(|(key, l)| kept.get(l).map(|v| (key, v)))
        .filter(|(_, v)| !v.sentence.is_empty())
        .collect();
    let centre = mean(vectors.iter().map(|(_, v)| v.sentence.as_slice()))?;
    let centred: Vec<Vec<f32>> = vectors
        .iter()
        .map(|(_, v)| minus(&v.sentence, &centre))
        .collect();
    let lines_words = vectors.iter().all(|(_, v)| v.words.is_some());
    let of = asked
        .iter()
        .map(|text| {
            if text.sentence.is_empty() {
                return HashMap::new();
            }
            let question = minus(&text.sentence, &centre);
            let words = text.words.as_ref().filter(|_| lines_words);
            let mut best: HashMap<&'static str, (f32, f32)> = HashMap::new();
            for ((key, vector), line) in vectors.iter().zip(&centred) {
                let entry = best.entry(key).or_insert((f32::MIN, f32::MIN));
                entry.0 = entry.0.max(cosine(&question, line));
                if let (Some(words), Some(line_words)) = (words, &vector.words) {
                    entry.1 = entry.1.max(cosine(words, line_words));
                }
            }
            best.into_iter()
                .map(|(key, (by_sentence, by_words))| {
                    let near = if words.is_some() {
                        f32::midpoint(by_sentence, by_words)
                    } else {
                        by_sentence
                    };
                    (key, near)
                })
                .collect()
        })
        .collect();
    Some(Nearness { of, took_ms })
}

/// Each section's margin over the best other, from the question's and the
/// clauses' vectors (each clause's section, its words and its vectors); a
/// section with no clause vector isn't scored.
fn margins(
    sections: &[&'static str],
    asked: &Embedding,
    vectors: &[(usize, String, Embedding)],
) -> Option<HashMap<&'static str, (f32, String)>> {
    let centre = mean(vectors.iter().map(|(_, _, v)| v.sentence.as_slice()))?;
    let question = minus(&asked.sentence, &centre);
    let mut sentence_best = vec![(f32::MIN, String::new()); sections.len()];
    let mut words_best = vec![f32::MIN; sections.len()];
    for (i, clause, vector) in vectors {
        let near = cosine(&question, &minus(&vector.sentence, &centre));
        if let Some(best) = sentence_best.get_mut(*i)
            && near > best.0
        {
            *best = (near, clause.clone());
        }
        // The content words' mean as it is: few words, no shared form
        // to take out.
        if let (Some(words), Some(asked_words)) = (&vector.words, &asked.words) {
            let near = cosine(asked_words, words);
            if let Some(best) = words_best.get_mut(*i) {
                *best = best.max(near);
            }
        }
    }
    let over_others = |scores: &[f32], i: usize| -> f32 {
        let others = scores
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, s)| *s)
            .fold(f32::MIN, f32::max);
        scores.get(i).copied().unwrap_or(f32::MIN) - others
    };
    let sentence_scores: Vec<f32> = sentence_best.iter().map(|(s, _)| *s).collect();
    let words_known = words_best.iter().all(|s| *s > f32::MIN);
    Some(
        sections
            .iter()
            .enumerate()
            .filter(|(i, _)| sentence_scores.get(*i).is_some_and(|s| *s > f32::MIN))
            .map(|(i, section)| {
                let by_sentence = over_others(&sentence_scores, i);
                let margin = if words_known {
                    f32::midpoint(by_sentence, over_others(&words_best, i))
                } else {
                    by_sentence
                };
                let clause = sentence_best
                    .get(i)
                    .map(|(_, c)| c.clone())
                    .unwrap_or_default();
                (*section, (margin, clause))
            })
            .collect(),
    )
}

/// The mean of `vectors` (all one length), `None` when there are none.
fn mean<'a>(vectors: impl Iterator<Item = &'a [f32]>) -> Option<Vec<f32>> {
    let mut sum: Vec<f32> = Vec::new();
    let mut n = 0_u32;
    for v in vectors {
        if sum.is_empty() {
            sum = vec![0.0; v.len()];
        }
        if v.len() != sum.len() {
            return None;
        }
        for (s, x) in sum.iter_mut().zip(v) {
            *s += x;
        }
        n += 1;
    }
    if n == 0 {
        return None;
    }
    #[expect(clippy::cast_precision_loss, reason = "a few dozen vectors")]
    let n = n as f32;
    Some(sum.into_iter().map(|s| s / n).collect())
}

fn minus(a: &[f32], b: &[f32]) -> Vec<f32> {
    a.iter().zip(b).map(|(x, y)| x - y).collect()
}

/// The cosine of two vectors, 0 when either is zero.
#[must_use]
pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    let (mut dot, mut na, mut nb) = (0.0_f32, 0.0_f32, 0.0_f32);
    for (x, y) in a.iter().zip(b) {
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    if na <= f32::EPSILON || nb <= f32::EPSILON {
        0.0
    } else {
        dot / (na.sqrt() * nb.sqrt())
    }
}

#[cfg(test)]
#[path = "meaning_tests.rs"]
mod tests;
