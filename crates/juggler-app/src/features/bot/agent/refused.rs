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

use super::answer::{CheckCx, Checked, Refusal, check, each_sentence};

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

/// Whether `last` only left sentences out of `first`: each of its
/// sentences mostly (two thirds of its words or more) one of `first`'s
/// (0.5.10, run 11: "how much memory this machine has ?" was sent back
/// for "I don't have memory details for the machine.", and the redraft
/// was the same counts without it, the memory still unsaid).
#[must_use]
pub fn only_dropped(last: &serde_json::Value, first: &serde_json::Value) -> bool {
    let set = |t: &str| -> std::collections::BTreeSet<String> {
        crate::features::bot::check::words(t).into_iter().collect()
    };
    let was: Vec<_> = each_sentence(first)
        .into_iter()
        .map(|(t, _)| set(&t))
        .collect();
    let now = each_sentence(last);
    !now.is_empty()
        && now.iter().all(|(t, _)| {
            let said = set(t);
            !said.is_empty()
                && was
                    .iter()
                    .any(|w| said.intersection(w).count() * 3 >= said.len() * 2)
        })
}

/// Whether `last` is `first` again, as a whole (most of its words the
/// same): a redraft that mended nothing.
#[must_use]
pub fn same_draft(last: &serde_json::Value, first: &serde_json::Value) -> bool {
    near_copy(
        &super::answer::draft_words(last),
        &super::answer::draft_words(first),
    )
}

impl super::Run<'_, '_> {
    /// 0.5.10 (run 11, the coordinator's ruling): a redraft that says a
    /// refused claim again loses only the sentences the checks refused.
    /// Every sentence of the last draft (then the first) that passes all
    /// checks is kept, and code's found lines lead when what is left
    /// doesn't answer the question (its lead went, or the refused claim
    /// was that it couldn't read what was asked). `None` when no checked
    /// sentence is left: the caller ends on code's found lines.
    pub(super) fn checked_left(
        &mut self,
        sink: &mut dyn super::RunSink,
        last: Option<&serde_json::Value>,
        refused: &[Refusal],
    ) -> Option<Checked> {
        let drafts: Vec<serde_json::Value> =
            last.into_iter().chain(&self.first_draft).cloned().collect();
        for draft in &drafts {
            let without = self.with_cx(true, false, |cx| claiming(draft, refused, cx));
            let kept = self.with_cx(true, false, |cx| {
                super::super::partial::kept_sentences(draft, cx, &without).filter(|(c, _)| {
                    !super::answer::asks_back_only(
                        c.parts.iter().map(|p| p.text.as_str()),
                        cx.sense,
                    )
                })
            });
            let Some((kept, lead)) = kept else {
                continue;
            };
            let unanswered = !lead || refused.contains(&Refusal::Unread);
            let kept = if unanswered {
                self.found_first(kept)
            } else {
                kept
            };
            let refs = self.checked_refs(&kept);
            self.record_answer(sink, draft, "answer_checked_left", &refs);
            return Some(kept);
        }
        None
    }

    /// `kept` under code's found lines for the question (a chat turn's;
    /// another run's caller reads its own lines), their rows first.
    pub(super) fn found_first(&self, kept: Checked) -> Checked {
        let found = (self.cx.kind == super::RunKind::Turn)
            .then(|| self.found_lines())
            .flatten();
        let Some(mut found) = found else {
            return kept;
        };
        let offset = u32::try_from(found.rows.len()).unwrap_or(u32::MAX);
        found.parts.extend(kept.parts.into_iter().map(|mut part| {
            for cite in &mut part.cites {
                *cite = cite.saturating_add(offset);
            }
            part
        }));
        found.rows.extend(kept.rows);
        found.general = found.rows.is_empty();
        // 0.5.11 (the persona bank's real run: "can you report less
        // often" ended on 7 lines, 148 words, one said twice): a sentence
        // an earlier one already says goes, and what a general answer
        // shows is held to a plain reply's most (PLAIN_MAX).
        let mut said: Vec<String> = Vec::new();
        found.parts.retain(|part| {
            let key = part.text.trim().trim_end_matches('.').to_lowercase();
            let again = said.iter().any(|s| s.contains(&key));
            if !again {
                said.push(key);
            }
            !again
        });
        if found.general {
            found.parts.truncate(super::super::given::PLAIN_MAX);
        }
        found
    }
}

impl super::Run<'_, '_> {
    /// Whether a redraft that passed mended nothing its send-back asked
    /// (0.5.10, run 11): after "you said you can't read …" it only left
    /// that sentence out (the thing asked still unsaid), or after "write
    /// the whole answer in German" it is the same draft again ("“api”
    /// and “web.”" made "“api” und “web.”", which the recognizer read as
    /// German).
    pub(super) fn unmended(&self, last: &serde_json::Value) -> Option<Refusal> {
        let first = self.first_draft.as_ref()?;
        let refusal = self.with_cx(true, false, |cx| check(first, cx).err())?;
        match refusal {
            Refusal::Unread => only_dropped(last, first),
            Refusal::Language => same_draft(last, first),
            _ => false,
        }
        .then_some(refusal)
    }

    /// How an unmended redraft ends: a read denied, its checked sentences
    /// under code's found lines for the question (this computer's line
    /// for its memory); a language, code's found lines in the reader's
    /// language, never the draft. Another run's caller reads `Unchecked`.
    pub(super) fn settled_unmended(
        &mut self,
        sink: &mut dyn super::RunSink,
        refusal: Refusal,
        checked: Checked,
    ) -> super::Outcome {
        let language = refusal == Refusal::Language;
        if self.cx.kind != super::RunKind::Turn {
            return if language {
                super::Outcome::Unchecked(Refusal::Language.code())
            } else {
                super::Outcome::Answered(checked)
            };
        }
        let out = if language {
            self.found()
        } else {
            self.found_first(checked)
        };
        let refs = self.checked_refs(&out);
        self.record_answer(sink, &serde_json::Value::Null, "answer_found", &refs);
        super::Outcome::Answered(out)
    }
}
