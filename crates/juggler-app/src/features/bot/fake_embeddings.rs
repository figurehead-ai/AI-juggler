//! Fake embeddings for the offline tests of Bot's meaning paths (smart
//! context's whole-prompt search, the aside sense, the guide's
//! passages): enough to test the plumbing and the scoring, never a model.

use crate::features::ai::engine::Embedding;
use crate::features::bot::agent::sense::{ASIDE, WORK};

/// By the text's words, each word one of 256 places (its letters
/// summed): texts that share words are near; nothing else is.
pub(crate) fn by_words(text: &str) -> Embedding {
    let mut v = vec![0.0_f32; 256];
    for word in text
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() > 2)
    {
        let at = word.bytes().map(usize::from).sum::<usize>() % 256;
        if let Some(x) = v.get_mut(at) {
            *x += 1.0;
        }
    }
    Embedding {
        sentence: v,
        words: None,
    }
}

/// `asides` beside the aside turns' lines ([`ASIDE`]), `work` beside
/// the work turns' lines ([`WORK`]), every other text apart.
pub(crate) fn aside_or_work(text: &str, asides: &[&str], work: &[&str]) -> Embedding {
    let mut v = vec![0.0_f32; 64];
    let at = if asides.contains(&text) || ASIDE.lines.contains(&text) {
        0
    } else if work.contains(&text) || WORK.lines.contains(&text) {
        1
    } else {
        2 + text.bytes().map(usize::from).sum::<usize>() % 62
    };
    if let Some(x) = v.get_mut(at) {
        *x = 1.0;
    }
    Embedding {
        sentence: v,
        words: None,
    }
}
