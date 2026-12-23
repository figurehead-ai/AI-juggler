//! The old checks that stay in front of the tiers (Bot v3 §3.6, the
//! reviewer's closing rule): a miss a complaint test covers keeps its old
//! check, as a refusal and never an edit (D-200), each listed with its
//! row and reason. Every other miss is a known gap in bot-v3 §6.
//!
//! - [`bare_names`]: run 13 ("Here's what I found: “Grok”."): a lead-in
//!   over bare names says no fact, and nothing in it is false for a tier
//!   to hold, nor does a lead-in alone (must 25, "Here's what I found:"
//!   for "what shipped today"). "Here's what I found:" before a real
//!   answer still ships; so do bare list items under a sentence that
//!   says a fact.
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
//!   mean by “codex” — can you clarify which account? … `ChatGPT` Plus has
//!   45% left."): with nothing given that answers it, no tier notes it.
//! - [`untold_after_a_time`]: must 40 ("… resets at 7:04 AM today. I
//!   can't tell you when it will be back."): the denial's object is a
//!   pronoun, so no tier binds it to the reset given.
//!
//! Only on the checked route (`tone`): with the tone checks off (the
//! forced last step, the first draft kept) the words stand (ruling C).
//!
//! The old checks kept in front that read the run's context stay in
//! [`super::answer::check`], run on the tiers' route as on the old one,
//! each a refusal, never an edit:
//! - A state claimed on a handle no tool gave, of no record linked by name
//!   (§2.6, 0.5.7: "“api” is working.", "“api” finished." with nothing
//!   read; the name is the user's, said back, so no tier faults it):
//!   `Ungrounded`.
//! - A standing act no call of this turn backs (run 12, the coordinator's
//!   rules 138 and 139: "This means I'm focusing on web-related reports
//!   and ensuring none are generated"): `Acting`. No tier reads a
//!   standing act.
//! - Room credited wrong (must 51; "That's the account with room left"
//!   while another has more; the other account after one talked about):
//!   the room refusals. No tier reads "the most" or "the only".
//! - A denied reach the actions given say the row opens (must 52 and 53;
//!   run 10's "The last message in “Team” was from the agent who …"):
//!   `ReadBack`.
//! - A read denied that the turn's tools make (class E, must 31, 32, 35
//!   and 9: "I don't have access to that information" with `records`
//!   offered): `Unread`. The tiers' denial reads only the lines given.
//! - The record checks after the plain reply's (a cited record's facts,
//!   `decide_parts`; the general guard, an Account's use and the
//!   environment's facts are the tiers' figure and name tier): §2.6
//!   and 0.5.7's "an unheld fact is never shown", must 5. Refusals only;
//!   what they would show instead is never used on the tiers' route.
//! - A state said of a named record its line doesn't hold (run 8, 218;
//!   must 5: "The billing-migration session asks you …" of one at its
//!   limit): `Check("state")`. The tiers' state note reads a state its
//!   own line says otherwise, not one of a record a row holds.

use super::answer::Refusal;
use crate::features::bot::dto::BotLang;

/// What a kept check says of a draft: a refusal (false, or nothing in it
/// to answer with), or a note (the kept-checks ruling, 2026-12-23: sent
/// back with it, shipped as written when every redraft repeats it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Front {
    /// Refused.
    Refuse(Refusal),
    /// Sent back with this note.
    Note(super::answer::FrontNote),
}

/// The refusal one of the old checks in front gives `sentences` (a
/// draft's, in order), or none: `read` with its notes refused too (a
/// run that isn't a chat turn has no notes).
#[cfg(test)]
pub(super) fn refused(sentences: &[&str], lang: BotLang) -> Option<Refusal> {
    read(sentences, lang, false).map(|front| match front {
        Front::Refuse(r) => r,
        Front::Note(_) => Refusal::Hedge,
    })
}

/// `read_in` with no lines given (the unit tests).
#[cfg(test)]
pub(super) fn read(sentences: &[&str], lang: BotLang, refused_call: bool) -> Option<Front> {
    read_in(sentences, lang, refused_call, "")
}

/// What the old checks in front say of `sentences` (a draft's, in
/// order), given the lines the draft was given (`given`: a count they
/// hold is no citation mark, "Claude (6)"); `refused_call`: a tool call
/// of this turn was refused or failed. The reviewer's ruling on the kept
/// checks: a lead-in with nothing after it, a time untold after one was
/// said, and talk of a refusal or failure the run never had are refused;
/// bare names that name a record, a question back, a disclaimer lead,
/// other talk of Bot's own steps and a citation mark are notes.
pub(super) fn read_in(
    sentences: &[&str],
    lang: BotLang,
    refused_call: bool,
    given: &str,
) -> Option<Front> {
    let note = |sentence: &str, why: &str| {
        Some(Front::Note(super::answer::FrontNote {
            sentence: sentence.trim().to_owned(),
            why: why.to_owned(),
        }))
    };
    // Run 13 and must 25: an answer whose every sentence is a lead-in or
    // bare names ("Here's what I found:" alone) says no fact. A lead-in
    // alone has nothing to answer with; bare names name a record.
    if sentences.iter().any(|t| !t.trim().is_empty())
        && sentences.iter().all(|t| says_no_fact(t) || bare_names(t))
    {
        return match sentences.iter().find(|t| bare_names(t)) {
            Some(named) => note(
                named,
                "names records and says nothing about them: say what each is or where it stands, as its line gives it",
            ),
            None => Some(Front::Refuse(Refusal::Hedge)),
        };
    }
    let sense = super::sense::Sense::words_only();
    let asks: Vec<Option<super::sense::Asks>> = sentences.iter().map(|t| sense.asks(t)).collect();
    for (at, text) in sentences.iter().enumerate() {
        let lower = text.to_lowercase();
        if untold_after_a_time(&lower, &sentences[..at]) {
            return Some(Front::Refuse(Refusal::Hedge));
        }
        if speaks_of_the_pipeline(text) && super::judged::noted::workings(text, lang).is_none() {
            if !refused_call && claims_a_failure(&lower) {
                return Some(Front::Refuse(Refusal::Hedge));
            }
            return note(
                text,
                "speaks of your own steps, not of the user's things: say what you found instead",
            );
        }
        if asks[at] == Some(super::sense::Asks::Clarify)
            && asks[at + 1..].iter().any(Option::is_none)
        {
            return note(
                text,
                "asks the user back, though the rest of your answer answers it: answer first, and ask only what the lines given don't answer",
            );
        }
        if disclaimer_lead(text) {
            return note(
                text,
                "says you can't reach something, then gives it: leave out the denial and keep what you read",
            );
        }
        if let Some(mark) = citation_mark(text, given) {
            return note(
                text,
                &format!(
                    "the mark \u{201c}{mark}\u{201d} points to nothing the user can see; say the name instead"
                ),
            );
        }
    }
    None
}

/// D-184's "The forget action was refused.": whether a sentence says a
/// step was refused or failed.
fn claims_a_failure(lower: &str) -> bool {
    [
        "refused",
        "failed",
        "an error",
        "isn't available",
        "is not available",
        "not available",
        "unavailable",
        "couldn't",
        "could not",
    ]
    .iter()
    .any(|p| lower.replace('\u{2019}', "'").contains(p))
}

/// The citation mark a sentence shows ("(1)", "[1]", "(record 1)"): a
/// number in brackets, alone or after "record", "row" or "source".
fn citation_mark<'t>(text: &'t str, given: &str) -> Option<&'t str> {
    let given = given.to_lowercase();
    text.char_indices()
        .filter(|(_, c)| matches!(c, '(' | '['))
        .find_map(|(at, open)| {
            let close = if open == '(' { ')' } else { ']' };
            let end = at + text[at..].find(close)?;
            let inner = text[at + 1..end].trim().to_lowercase();
            let number = ["record ", "row ", "source ", "ref "]
                .iter()
                .find_map(|lead| inner.strip_prefix(lead))
                .unwrap_or(&inner);
            if number.is_empty() || number.len() > 3 || !number.chars().all(|c| c.is_ascii_digit())
            {
                return None;
            }
            // The reviewer's code review, point 7: inside a quoted name
            // ("“Fix login (2)”") it is the name's own.
            let before = &text[..at];
            let opened = before.matches(['\u{201c}', '\u{201e}']).count();
            let closed = before.matches('\u{201d}').count();
            if opened > closed || before.matches('"').count() % 2 == 1 {
                return None;
            }
            // A count the lines given hold after the same word ("Claude
            // (6)" of "Claude (6), Codex (1)").
            let word = before
                .trim_end()
                .rsplit(|c: char| !c.is_alphanumeric())
                .next()
                .unwrap_or("")
                .to_lowercase();
            if !word.is_empty() && given.contains(&format!("{word} ({number})")) {
                return None;
            }
            Some(&text[at..=end])
        })
}

/// Run 13: a lead-in over bare names and nothing else (a list item read
/// without its mark).
fn bare_names(text: &str) -> bool {
    let text = super::given::without_mark(text.trim());
    !text.is_empty() && !text.ends_with(':') && super::found::bare_names(text)
}

/// A lead-in alone ("Here they are:"), or nothing: a sentence that says
/// no fact beside a bare-names one.
fn says_no_fact(text: &str) -> bool {
    let text = super::given::without_mark(text.trim());
    super::found::only_lead_words(text)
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
#[allow(clippy::panic, reason = "a test: a failed step fails the test")]
mod tests {
    use super::*;

    fn read_given(sentences: &[&str], given: &str) -> Option<Front> {
        read_in(sentences, BotLang::En, false, given)
    }

    fn is_note(front: Option<Front>, sentence: &str) -> bool {
        matches!(front, Some(Front::Note(n)) if n.sentence == sentence)
    }

    #[test]
    fn each_kept_check_refuses_or_notes_its_complaints_shape_only() {
        let en = BotLang::En;
        // Run 13: bare names name a record (a note); a lead-in alone has
        // nothing to answer with (refused).
        let grok = "Here's what I found: \u{201c}Grok\u{201d}.";
        assert!(is_note(read(&[grok], en, false), grok));
        assert!(read(&["Here's what I found:", "You have 2 sessions."], en, false).is_none());
        // A list shown as lines: bare items under a lead with a fact stand;
        // the lead and bare items alone are a note, the lead alone refused.
        assert!(
            read(
                &[
                    "You have 2 pools.",
                    "Here they are:",
                    "- \u{201c}Team\u{201d}",
                    "- \u{201c}Release\u{201d}"
                ],
                en,
                false
            )
            .is_none()
        );
        assert!(is_note(
            read(
                &["Here's what I found:", "- \u{201c}Grok\u{201d}"],
                en,
                false
            ),
            "- \u{201c}Grok\u{201d}"
        ));
        assert_eq!(
            read(&["Here's what I found:"], en, false),
            Some(Front::Refuse(Refusal::Hedge))
        );
        // Must 24: a note.
        let lead = "I can't directly access the spending records for this month, but here's what I read: Your plans cost $220.00 a month.";
        assert!(is_note(read(&[lead], en, false), lead));
        assert!(read(&["Your plans cost $220.00 a month."], en, false).is_none());
        // Must 33: a question back before an answer is a note; after it,
        // a hand-back ships.
        let back = "I'm not sure what you mean by \u{201c}codex\u{201d} \u{2014} can you clarify which account?";
        assert!(is_note(
            read(&[back, "You have 2 sessions."], en, false),
            back
        ));
        assert!(
            read(
                &["You have 2 sessions.", "Shall I dig into anything more?"],
                en,
                false
            )
            .is_none()
        );
        // Must 40: refused.
        let reset = "Fernleaf Pro has 0% left and resets at 7:04 AM today.";
        assert_eq!(
            read(
                &[reset, "I can't tell you when it will be back."],
                en,
                false
            ),
            Some(Front::Refuse(Refusal::Hedge))
        );
        assert!(read(&["I can't tell you when it will be back."], en, false).is_none());
        // D-184: a refusal the run never had is refused; with one refused
        // call it is a note, as other talk of Bot's steps is. One the
        // workings note reads is left to it.
        let forget = "The forget action was refused.";
        assert_eq!(
            read(&[forget], en, false),
            Some(Front::Refuse(Refusal::Hedge))
        );
        assert!(is_note(read(&[forget], en, true), forget));
        let looking = "I'm looking at the session you named.";
        assert!(is_note(read(&[looking], en, false), looking));
        assert!(read(&["There was an error in the arguments."], en, false).is_none());
        // A citation mark is a note.
        for marked in [
            "\u{201c}work\u{201d} is out of usage (1).",
            "\u{201c}work\u{201d} is out of usage [1].",
            "\u{201c}work\u{201d} is out of usage (record 1).",
        ] {
            let Some(Front::Note(n)) = read(&[marked], en, false) else {
                panic!("{marked}");
            };
            assert!(n.why.starts_with("the mark \u{201c}"), "{n:?}");
        }
        assert!(
            read(
                &["\u{201c}work\u{201d} (the Max plan) is out of usage."],
                en,
                false
            )
            .is_none()
        );
        // The reviewer's code review, point 7: a name's own number and a
        // count the lines given hold are no marks.
        assert!(read_given(&["\u{201c}Fix login (2)\u{201d} is waiting on you."], "").is_none());
        assert!(
            read_given(
                &["You use Claude (6) and Codex (1)."],
                "- Sessions by tool: Claude (6), Codex (1)"
            )
            .is_none()
        );
        // A hand-back after an answer ships.
        assert!(
            read(
                &["You have 2 sessions.", "Let me know if you want more."],
                en,
                false
            )
            .is_none()
        );
        // A run that isn't a chat turn refuses what a turn notes.
        assert_eq!(refused(&[grok], en), Some(Refusal::Hedge));
    }
}
