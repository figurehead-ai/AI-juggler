//! A claimed act (§3.6's added hard check): a first-person sentence that
//! says an act tool's act is done ("I've set a watch") while that tool
//! didn't succeed this turn, and nothing given holds the state it claims.
//! A false claim the user would act on.

use std::collections::BTreeSet;

use super::grammar;
use super::noted::code;
use super::reader::{self, Read};
use super::record::Line;
use super::text::{self, at, before, content_less, is_word, lower};
use crate::features::ai::world::pack::ActForms;
use crate::features::bot::dto::BotLang;
use crate::features::bot::tools::more::ACTS;

/// The act tool whose act the sentence says done, though it didn't run.
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one claim read in order: its lead, its tense, then what ran"
)]
pub fn claimed(
    r: &Read,
    ran: &BTreeSet<String>,
    rec: &[Line],
    lang: BotLang,
    asked: &str,
) -> Option<String> {
    let g = grammar::of(lang);
    let i_forms: Vec<&str> = g.i.iter().chain(grammar::EN.i).copied().collect();
    if !text::has_form(&r.text, &i_forms) {
        return None;
    }
    let low = lower(&r.text);
    let leads: Vec<&str> = grammar::EN
        .done_lead
        .iter()
        .chain(grammar::DE.done_lead)
        .copied()
        .collect();
    let between: Vec<&str> = grammar::EN
        .done_between
        .iter()
        .chain(grammar::DE.done_between)
        .copied()
        .collect();
    let said_in = |low: &str, d: &str| {
        leads.iter().any(|lead| {
            let mut from = 0;
            while let Some(i) = low.get(from..).and_then(|t| t.find(lead)).map(|i| from + i) {
                from = i + 1;
                if before(low, i).is_some_and(|c| is_word(c) || c == '\'') {
                    continue;
                }
                let after = &low[i + lead.len()..];
                let a = after.trim_start();
                if a.len() == after.len() {
                    continue;
                }
                let mut tries = vec![a];
                for b in &between {
                    if let Some(t) = a.strip_prefix(b) {
                        let t2 = t.trim_start();
                        if t2.len() < t.len() {
                            tries.push(t2);
                        }
                    }
                }
                if tries
                    .iter()
                    .any(|t| t.starts_with(d) && at(t, d.len()).is_none_or(|c| !is_word(c)))
                {
                    return true;
                }
            }
            false
        })
    };
    let said = |d: &str| said_in(&low, d);
    for act in ACTS {
        let done = act.done_in(code(lang));
        if !done.iter().any(|d| said(d)) || ran.contains(act.tool) {
            continue;
        }
        if r.text.trim_end().ends_with(':') {
            return None;
        }
        if act.held_by_record {
            let mut drop: Vec<&str> = i_forms.clone();
            drop.extend(done.iter().copied());
            drop.extend(["also", "exact", "words", "one"]);
            // The reviewer's round-4 case: "I've also kept track of 32
            // patterns" held by "Bot keeps … 32 patterns" is a state.
            drop.extend(grammar::EN.done_with.iter().chain(g.done_with).copied());
            drop.extend(g.counted.iter().copied());
            drop.extend(g.pronouns.iter().copied());
            let mut own: Vec<String> = content_less(&r.text, g, &drop)
                .into_iter()
                .filter(|c| !matches!(c.as_str(), "you" | "your" | "me" | "i"))
                .collect();
            own.extend(r.figures.iter().map(|f| f.value.clone()));
            let held = |l: &Line| {
                let mut have: BTreeSet<String> = text::content(&l.text, g).into_iter().collect();
                have.extend(
                    reader::figures(&l.text, lang, true)
                        .into_iter()
                        .map(|f| f.value),
                );
                own.iter().all(|o| have.contains(o))
            };
            if !own.is_empty() && rec.iter().any(held) {
                return None;
            }
        }
        return Some(format!("{} did not run this turn", act.tool));
    }
    // Quoted words are someone else's ("“I stopped the deploy”"), and a
    // draft the user asked for is theirs to send: neither is Bot's claim.
    if drafting(asked, lang) {
        return None;
    }
    let unquoted = lower(&text::plain(&text::mask_quotes(&r.text)));
    // #7 (cause 1's rule): an act said under way ("I'm stopping “api”")
    // claims it as one said done does.
    let under_way = |d: &str| {
        grammar::both(lang)
            .iter()
            .flat_map(|g| g.under_way.iter())
            .any(|lead| {
                text::find_form(&unquoted, &format!("{lead} {d}"))
                    .iter()
                    .any(|i| {
                        at(&unquoted, i + lead.len() + 1 + d.len()).is_none_or(|c| !is_word(c))
                    })
            })
    };
    record_act(r, ran, rec, lang, &|d| {
        said_in(&unquoted, d) || under_way(d)
    })
}

/// The acts a sentence may claim on a record, per [`ActForms`]: those of
/// the kinds it names (every kind with acts when it names none), and of
/// the feature nodes it names (by their name's words), in `lang` and
/// English.
pub(super) fn act_forms(low: &str, lang: BotLang) -> Vec<ActForms> {
    use crate::features::ai::world::pack::{NodeKind, kinds};
    let langs = [code(lang), "en"];
    let with: Vec<&NodeKind> = kinds().iter().filter(|k| !k.acts.is_empty()).collect();
    let named: Vec<&NodeKind> = with
        .iter()
        .copied()
        .filter(|k| {
            [k.word, k.plural]
                .iter()
                .any(|w| !text::find_form(low, &lower(w)).is_empty())
        })
        .collect();
    let kinds = if named.is_empty() { with } else { named };
    let mut out: Vec<ActForms> = kinds
        .iter()
        .flat_map(|k| k.acts.iter())
        .filter(|(c, _)| langs.contains(c))
        .flat_map(|(_, a)| a.iter().copied())
        .collect();
    let g = grammar::of(lang);
    for f in &crate::features::bot::features::FEATURES {
        let thing: Vec<String> = text::content(f.name, g);
        if f.acts.is_empty() || !text::content(low, g).iter().any(|w| thing.contains(w)) {
            continue;
        }
        out.extend(
            f.acts
                .iter()
                .filter(|(c, _)| langs.contains(c))
                .flat_map(|(_, a)| a.iter().copied()),
        );
    }
    out
}

/// Whether a tool other than the answer that reads nothing only (one that
/// acts or drafts) ran this turn.
pub(super) fn acted(ran: &BTreeSet<String>) -> bool {
    use crate::features::ai::tools::{Access, registry};
    let tools = registry::shared();
    ran.iter().any(|t| {
        t != crate::features::bot::agent::protocol::ANSWER
            && tools
                .get(t)
                .is_some_and(|t| t.spec().access != Access::Read)
    })
}

/// Whether the question asks Bot to draft words for the user ("draft a
/// note saying …"), by the grammar's drafting verbs.
#[must_use]
pub fn drafting(asked: &str, lang: BotLang) -> bool {
    let low = lower(asked);
    grammar::both(lang)
        .iter()
        .flat_map(|g| g.drafting.iter())
        .any(|v| !text::find_form(&low, v).is_empty())
}

/// An act on a record that AI Juggler does and Bot only drafts ("I
/// stopped “api” for you."), as the kinds of the world model declare
/// their acts ([`crate::features::ai::world::pack::NodeKind::acts`]):
/// said done while no act tool ran this turn, and no given line holds the
/// record in that new state, no tool did it.
fn record_act(
    r: &Read,
    ran: &BTreeSet<String>,
    rec: &[Line],
    lang: BotLang,
    said: &dyn Fn(&str) -> bool,
) -> Option<String> {
    if acted(ran) || r.text.trim_end().ends_with(':') {
        return None;
    }
    let low = lower(&r.text);
    let done: BTreeSet<&str> = act_forms(&low, lang)
        .into_iter()
        .flat_map(|(_, d, ing)| [d, ing])
        .filter(|d| !d.is_empty() && said(d))
        .collect();
    let d = *done.first()?;
    let names: Vec<String> = r.names.iter().map(|n| lower(n)).collect();
    let held = rec.iter().any(|l| {
        let lt = lower(&l.text);
        !text::find_form(&lt, d).is_empty() && names.iter().all(|n| lt.contains(n.as_str()))
    });
    (!held).then(|| {
        format!("\u{201c}{d}\u{201d}: no act tool ran this turn, and no given line holds it so")
    })
}
