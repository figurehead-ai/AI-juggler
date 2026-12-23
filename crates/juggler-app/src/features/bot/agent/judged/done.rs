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
use crate::features::bot::dto::BotLang;
use crate::features::bot::tools::more::ACTS;

/// The act tool whose act the sentence says done, though it didn't run.
#[must_use]
pub fn claimed(r: &Read, ran: &BTreeSet<String>, rec: &[Line], lang: BotLang) -> Option<String> {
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
    for act in ACTS {
        let done = act.done_in(code(lang));
        let said = |d: &str| {
            leads.iter().any(|lead| {
                let mut from = 0;
                while let Some(i) = low.get(from..).and_then(|t| t.find(lead)).map(|i| from + i) {
                    from = i + 1;
                    if before(&low, i).is_some_and(|c| is_word(c) || c == '\'') {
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
    None
}
