//! The old checks that stay in front of the tiers (Bot v3 §3.6, the
//! reviewer's closing rule): a miss a complaint test covers keeps its old
//! check, as a refusal and never an edit (D-200), each listed with its
//! row and reason. Every other miss is a known gap in bot-v3 §6.
//!
//! - [`bare_names`]: run 13 ("Here's what I found: “Grok”."): a lead-in
//!   over bare names says no fact, and nothing in it is false for a tier
//!   to hold. "Here's what I found:" before a real answer still ships.
//! - [`disclaimer_lead`]: must 24 ("I can't directly access the spending
//!   records …, but here's what I read: Your plans cost $220.00 a
//!   month."): a denial that goes on to give the value is no hard denial
//!   by the reviewer's conditions.
//! - [`speaks_of_the_pipeline`]: D-184's bank and P1–P4 ("The forget
//!   action was refused.", "(records: today)", "I'm looking at the
//!   session …", "… because the tool for switching accounts isn't
//!   available"): talk of Bot's own steps the grammar's workings forms
//!   don't read. A sentence the tiers' workings note reads is left to it.
//! - A question back before an answer: must 33 ("I'm not sure what you
//!   mean by “codex” — can you clarify which account? … ChatGPT Plus has
//!   45% left."): with nothing given that answers it, no tier notes it.
//! - [`untold_after_a_time`]: must 40 ("… resets at 7:04 AM today. I
//!   can't tell you when it will be back."): the denial's object is a
//!   pronoun, so no tier binds it to the reset given.
//!
//! Only on the checked route (`tone`): with the tone checks off (the
//! forced last step, the first draft kept) the words stand (ruling C).

use super::answer::Refusal;
use crate::features::bot::dto::BotLang;

/// The refusal one of the old checks in front gives `sentences` (a
/// draft's, in order), or none.
pub(super) fn refused(sentences: &[&str], lang: BotLang) -> Option<Refusal> {
    let sense = super::sense::Sense::words_only();
    let asks: Vec<Option<super::sense::Asks>> = sentences.iter().map(|t| sense.asks(t)).collect();
    for (at, text) in sentences.iter().enumerate() {
        if asks[at] == Some(super::sense::Asks::Clarify)
            && asks[at + 1..].iter().any(Option::is_none)
        {
            return Some(Refusal::Hedge);
        }
        let lower = text.to_lowercase();
        let caught = bare_names(text)
            || disclaimer_lead(text)
            || untold_after_a_time(&lower, &sentences[..at])
            || (speaks_of_the_pipeline(text)
                && super::judged::noted::workings(text, lang).is_none());
        if caught {
            return Some(Refusal::Hedge);
        }
    }
    None
}

/// Run 13: a lead-in over bare names and nothing else.
fn bare_names(text: &str) -> bool {
    let text = text.trim();
    !text.is_empty() && !text.ends_with(':') && super::found::bare_names(text)
}

/// Must 24: a reach denial or a hedge joined by ", but" (", as", ",
/// because", ", since") to what follows; none when the lead says "can't …
/// yet" or where (the answer to an act asked for), or disclaims acting.
fn disclaimer_lead(text: &str) -> bool {
    let Some((at_but, join)) = [", but ", ", as ", ", because ", ", since "]
        .iter()
        .filter_map(|join| text.find(join).map(|at| (at, join.len())))
        .min_by_key(|(at, _)| *at)
    else {
        return false;
    };
    let lead = &text[..at_but];
    let lower = lead.to_lowercase().replace('\u{2019}', "'");
    if crate::features::bot::acting::not_yet(lead)
        || super::disclaims::then_where(&lower)
        || super::disclaims::disclaims_acting(&lower)
    {
        return false;
    }
    (super::disclaims::denies_reach(&lower) || super::disclaims::hedges(lead))
        && !text[at_but + join..].trim().is_empty()
}

/// D-184 (the bank on af0793dc9, P1–P4): whether a sentence speaks of
/// Bot's own steps (its reads, their arguments, a refusal, the records it
/// was handed, a name's matches) rather than of the user's things. Quoted
/// words are a record's own and never count. A hand-back after an answer
/// ("Let me know if …") ships (the reviewer's cause-2 ruling), so it is
/// none of these.
fn speaks_of_the_pipeline(text: &str) -> bool {
    const STEPS: [&str; 51] = [
        "the arguments",
        "an argument",
        "wrong type",
        "was refused",
        "were refused",
        "possible references",
        "possible matches",
        "the reference",
        "does not appear in any",
        "doesn't appear in any",
        "did not match any",
        "didn't match any",
        "the records",
        "records show",
        "records mention",
        "mentioned records",
        "the forget action",
        "the remember action",
        "the tool",
        "a tool",
        "the handle",
        "the lookup",
        // P1 run: the reasoning questions' "Read its live state", and the
        // context's whys, said back to the user.
        "live state",
        "live usage",
        "i've read",
        "i have read",
        "i'm looking at",
        "i am looking at",
        "the question is about",
        "named in your question",
        "still hold?",
        "still current?",
        // P1 run 2.
        "the question was about",
        "the question about",
        "the phrase",
        "bad argument",
        "doesn't match any",
        "does not match any",
        "(records:",
        "what needs you now?",
        // P2 run.
        "i read the",
        // P3 run, must 23 on Home.
        "current records",
        "not documented",
        // v2 (D-186): the reasoning questions' own word.
        "your checks",
        "the checks",
        // The final bank (audit5).
        "the question asks",
        "the question says",
        "the question is asking",
        "come from the",
        "comes from the",
        "recorded in",
    ];
    let (_, rest) = crate::features::bot::check::split_quotes(text);
    let lower = rest.to_lowercase().replace('\u{2019}', "'");
    if lower.trim_start().starts_with("the question") || lower.contains("about you, bot") {
        return true;
    }
    let words: Vec<&str> = lower
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .collect();
    // Run 8, 55: a denial of something in the user's records is the
    // user's answer.
    let denies = words.iter().any(|w| {
        matches!(
            *w,
            "not" | "no" | "none" | "never" | "doesn" | "isn" | "aren" | "don" | "didn" | "couldn"
        )
    });
    let nouns = words.iter().enumerate().any(|(at, w)| match *w {
        "section" | "sections" | "unknown_ref" | "bad_args" => true,
        "record" | "records"
            if denies && at.checked_sub(1).and_then(|b| words.get(b)) == Some(&"your") =>
        {
            false
        }
        "record" | "records" => {
            at + 1 == words.len()
                || at
                    .checked_sub(1)
                    .and_then(|b| words.get(b))
                    .is_some_and(|before| {
                        matches!(*before, "no" | "any" | "these" | "those")
                            || before.parse::<u32>().is_ok()
                            || crate::features::bot::check::number_word(before).is_some()
                    })
        }
        _ => false,
    });
    nouns || STEPS.iter().any(|said| lower.contains(said))
}

/// Must 40: whether `lower` (a sentence, lowercased) says Bot can't tell
/// when, after an earlier sentence of the same answer said a time.
/// Without a time said it is the honest answer and stays.
fn untold_after_a_time(lower: &str, before: &[&str]) -> bool {
    let untold = [
        "can't tell you when",
        "cannot tell you when",
        "can't say when",
        "cannot say when",
    ]
    .iter()
    .any(|p| lower.replace('\u{2019}', "'").contains(p));
    let a_time = |t: &str| {
        let t = t.to_lowercase();
        t.contains(" am")
            || t.contains(" pm")
            || t.split_whitespace().any(|w| {
                let w = w.trim_matches(|c: char| !c.is_ascii_digit() && c != ':');
                w.split_once(':').is_some_and(|(h, m)| {
                    !h.is_empty()
                        && h.chars().all(|c| c.is_ascii_digit())
                        && m.len() == 2
                        && m.chars().all(|c| c.is_ascii_digit())
                })
            })
    };
    untold && before.iter().any(|t| a_time(t))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kept_check_refuses_its_complaints_shape_only() {
        let en = BotLang::En;
        // Run 13.
        assert!(refused(&["Here's what I found: \u{201c}Grok\u{201d}."], en).is_some());
        assert!(refused(&["Here's what I found:", "You have 2 sessions."], en).is_none());
        // Must 24.
        assert!(
            refused(
                &["I can't directly access the spending records for this month, but here's what I read: Your plans cost $220.00 a month."],
                en
            )
            .is_some()
        );
        assert!(refused(&["Your plans cost $220.00 a month."], en).is_none());
        // Must 33: a question back before an answer; after it, a
        // hand-back ships.
        assert!(
            refused(
                &["I'm not sure what you mean by \u{201c}codex\u{201d} \u{2014} can you clarify which account?", "You have 2 sessions."],
                en
            )
            .is_some()
        );
        assert!(
            refused(
                &["You have 2 sessions.", "Shall I dig into anything more?"],
                en
            )
            .is_none()
        );
        // Must 40.
        let reset = "Fernleaf Pro has 0% left and resets at 7:04 AM today.";
        assert!(refused(&[reset, "I can't tell you when it will be back."], en).is_some());
        assert!(refused(&["I can't tell you when it will be back."], en).is_none());
        // D-184: a step the workings note doesn't read; one it reads is
        // left to it.
        assert!(refused(&["The forget action was refused."], en).is_some());
        assert!(refused(&["There was an error in the arguments."], en).is_none());
        // A hand-back after an answer ships.
        assert!(
            refused(
                &["You have 2 sessions.", "Let me know if you want more."],
                en
            )
            .is_none()
        );
    }
}
