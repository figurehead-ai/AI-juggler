//! 0.5.10 (run 10, 127 and 185 on Apple's model): **a refused claim
//! never reaches the user.** The send-back fired ("You said you can't read
//! … Read it, then answer."), the redraft said the same ("I cannot read
//! the area named …", "I don't have memory details for the machine."), and
//! the fallback, whose tone checks are off, kept it as a passing sentence.
//!
//! One path, whatever check refused the claim and on every engine: the
//! refusals a run's drafts got are read again, the tone checks on, as the
//! first draft was judged. A sentence of any draft that is refused alone
//! for one of them never shows; a redraft that says a refused claim again
//! ends the turn on code's own found lines, never on that draft or a near
//! copy of it.

use super::answer::{CheckCx, Refusal, check, each_sentence};

/// Whether `refusal` is of something the draft said (a fact said wrong,
/// a read denied that Bot can make, an act no tool did, a name nothing
/// holds, records of a kind not asked about, a count said to small talk),
/// not of its form (its shape, a question back, its language, only its
/// own steps): those are judged on the whole draft, never a sentence
/// alone, and a redraft mends them.
#[must_use]
pub const fn of_a_claim(refusal: Refusal) -> bool {
    !matches!(
        refusal,
        Refusal::Shape
            | Refusal::UnknownRef
            | Refusal::WorkWithoutRefs
            | Refusal::Hedge
            | Refusal::ReadFirst
            | Refusal::AskedBack
            | Refusal::Language
    )
}

/// The claim refusals of `drafts`, each checked whole as a first draft is
/// (`cx`: the tone checks on).
#[must_use]
pub fn claims_refused<'d>(
    drafts: impl IntoIterator<Item = &'d serde_json::Value>,
    cx: &CheckCx<'_>,
) -> Vec<Refusal> {
    let mut out = Vec::new();
    for refusal in drafts
        .into_iter()
        .filter_map(|draft| check(draft, cx).err())
    {
        if of_a_claim(refusal) && !out.contains(&refusal) {
            out.push(refusal);
        }
    }
    out
}

/// The sentences of `draft` that, checked alone (`cx`: the tone checks
/// on), are refused for one of `refused`: each says a claim already sent
/// back, so it never shows.
#[must_use]
pub fn claiming(draft: &serde_json::Value, refused: &[Refusal], cx: &CheckCx<'_>) -> Vec<String> {
    if refused.is_empty() {
        return Vec::new();
    }
    each_sentence(draft)
        .into_iter()
        .filter(|(_, one)| check(one, cx).err().is_some_and(|r| refused.contains(&r)))
        .map(|(text, _)| text)
        .collect()
}

/// Whether `last` says again a claim `first` was refused for: a sentence
/// of each refused alone for that refusal, the same sentence or a near
/// copy of it (most of its words the same). A new claim refused for the
/// same reason ("977 sessions" after "4321 pools") is no repeat.
#[must_use]
pub fn repeats(last: &serde_json::Value, first: &serde_json::Value, cx: &CheckCx<'_>) -> bool {
    let before = claims_refused([first], cx);
    let was = claiming(first, &before, cx);
    claiming(last, &before, cx)
        .iter()
        .any(|again| was.iter().any(|said| near_copy(again, said)))
}

/// Two sentences with most of their words the same (a Jaccard overlap of
/// two thirds or more of their words).
fn near_copy(a: &str, b: &str) -> bool {
    let set = |t: &str| -> std::collections::BTreeSet<String> {
        crate::features::bot::check::words(t).into_iter().collect()
    };
    let (a, b) = (set(a), set(b));
    let union = a.union(&b).count();
    union > 0 && a.intersection(&b).count() * 3 >= union * 2
}
