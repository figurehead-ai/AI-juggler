//! ADR-0040 §2.6: the final answer, checked by the existing guard before
//! it is shown. A sentence that cites records goes through
//! [`written::decide_parts`] over the rows its handles name, as the tools
//! returned them (or [`usage::check`] when every row it cites is one
//! `account_usage` decided on); a sentence citing none goes through the
//! general route's checks ([`general::guard`], [`general::plain`]); every
//! sentence stating a time, a memory size or a share is checked by
//! [`environment::check`] against the facts this run read. An answer
//! saying a count the `count` tool made is checked against that count
//! ([`count::check`], 0.5.5 J16). A handle the run never issued fails the
//! whole answer.

use serde::Deserialize;

use crate::features::ai::tools::{RefTable, Row};
use crate::features::bot::count;
use crate::features::bot::dto::{BotRowKind, BotWrittenPart};
use crate::features::bot::environment::{self, Also, Environment};
use crate::features::bot::general;
use crate::features::bot::usage::{self, Verdict};
use crate::features::bot::written::{self, Decided};

use super::counted::{a_code_total, counted_nouns, counts_said, split_counts};
pub use super::counted::{count_spoken, unlisted_said};
pub(super) use super::disclaims::hedges;
use super::disclaims::{denies_reach, disclaims_acting, only_disclaims, then_where};
#[cfg(test)]
pub use super::disclaims::{denies_reach_for_test, disclaims_acting_for_test};
use super::mend::without_rows;

/// One sentence as the model gives it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SentenceArg {
    text: String,
    #[serde(default)]
    refs: Vec<String>,
}

/// `answer`'s arguments.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AnswerArgs {
    sentences: Vec<SentenceArg>,
    #[serde(default)]
    about_their_work: bool,
    /// 0.5.6: a native engine's plain reply (no tool's shape): held to
    /// the step's context ([`super::given`]), its records cited by code.
    #[serde(default)]
    plain: bool,
    /// v2 (D-186): the model's yes or no to each reasoning question, in
    /// order, written before its sentences; kept in the step's arguments,
    /// never shown.
    #[serde(default, rename = "checks")]
    _checks: Vec<bool>,
}

/// A checked answer: its sentences with their cites (1-based into
/// `rows`), the rows cited (in first-cited order), and whether it cites
/// none (a general answer, Bot's own words).
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    /// The sentences.
    pub parts: Vec<BotWrittenPart>,
    /// The rows they cite.
    pub rows: Vec<Row>,
    /// It cites no record.
    pub general: bool,
}

/// Why an answer wasn't shown: a code for the step row, and what the
/// model is told on its one retry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Not the answer's shape.
    Shape,
    /// It cites a handle this run never issued.
    UnknownRef,
    /// It speaks of the user's work and cites nothing.
    WorkWithoutRefs,
    /// It states a time, size or share the facts don't hold.
    Fact,
    /// It holds a secret.
    Secret,
    /// The records' check refused it (its code).
    Check(&'static str),
    /// 0.5.6: a plain reply said a number or a name nothing given holds.
    Ungrounded,
    /// 0.5.6: it said Bot kept or forgot something no `remember` or
    /// `forget` did (the gate: "I kept …" after a refused call).
    Unkept,
    /// 0.5.6: every sentence listed records or their fields (they show
    /// as linked rows under the lead sentence).
    Dump,
    /// 0.5.6: every sentence hedged against a tool's own result or was a
    /// disclaimer.
    Hedge,
    /// 0.5.6: it said a count of a kind the rows shown under it don't
    /// hold ("2 blocked tasks" over 3 rows).
    Miscount,
    /// 0.5.6: it said there is none more than once.
    Zero,
    /// 0.5.6: it said more after asking the user what they mean.
    AfterAsk,
    /// 0.5.6: Bot spoke of itself as "Bot" (runs 43 to 46).
    ThirdPerson,
    /// 0.5.6 (north star §6): it said a kind's total as if its screen
    /// listed them all ("You have 82 pools." while Pools lists none).
    Unlisted,
    /// 0.5.7: it claimed an act, done or promised ("I stopped “api”",
    /// "I'll pause it"); Bot only reads ([`crate::features::bot::acting`]).
    Acting,
    /// 0.5.7: it named AI Juggler's internals (a tool, a handle, a field:
    /// `about_bot`, "r3", "(why: …)").
    Internals,
    /// 0.5.7 (class D): it said an Account has room while its fullest
    /// window is 90 % used or more (`super::room`).
    Room,
    /// 0.5.7 (class D): the question names an Account and the answer
    /// spoke of others only.
    OtherAccount,
    /// 0.5.7 (class D, real run: "“Personal Max” has 22% left … with 78%
    /// used" of an Account 22 % used): a share left or used that isn't
    /// the named Account's.
    RoomFigure,
    /// 0.5.7 (class D): room credited to an Account when another has
    /// more, the question naming none.
    RoomNotMost,
    /// 0.5.7 (class E: "I can't directly read the cost", "I don't have
    /// access to that information" of what `records` reads): Bot said it
    /// can't read or reach something.
    Unread,
    /// 0.5.7 (class E, must 27): a German question answered in English.
    Language,
    /// 0.5.7 (must 43 and 44: "whats up with my stuff" asked back "I'm not
    /// sure what you mean by “your stuff”" with nothing read): a draft
    /// that only asks the user what they mean, before any read.
    ReadFirst,
    /// 0.5.7 (P1, must 5: "What needs me?" read the records, then asked
    /// "I'm not sure what you mean — can you say more?"): a draft that
    /// only asks the user what they mean after something was read.
    AskedBack,
    /// 0.5.7 (D-184, the control run, must 11 and 24): a figure or label
    /// said against the line the context gave (`super::read_back`).
    ReadBack,
    /// 0.5.7 (the coordinator, must 38: "I can't directly move the login
    /// to Team B, but here's what I found" went back as a hedge and the
    /// redraft dropped the clause): asked to act, Bot disclaimed it
    /// without "yet" or where the user does it.
    NotYet,
    /// 0.5.8: a plain reply speaking only of kinds not asked about.
    OtherKind,
    /// 0.5.8: the act example said for another question.
    Example,
}

impl Refusal {
    /// Its code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Shape => "shape",
            Self::UnknownRef => "unknown_ref",
            Self::WorkWithoutRefs => "work_without_refs",
            Self::Fact => "fact",
            Self::Secret => "secret",
            Self::Check(code) => code,
            Self::Ungrounded => "ungrounded",
            Self::Unkept => "unkept",
            Self::Dump => "dump",
            Self::Hedge => "hedge",
            Self::NotYet => "not_yet",
            Self::Example => "example",
            Self::OtherKind => "other_kind",
            Self::Miscount => "miscount",
            Self::Zero => "zero",
            Self::AfterAsk => "after_ask",
            Self::ThirdPerson => "third_person",
            Self::Unlisted => "unlisted",
            Self::Acting => "acting",
            Self::Internals => "internals",
            Self::Room => "room",
            Self::OtherAccount => "other_account",
            Self::RoomFigure => "room_figure",
            Self::RoomNotMost => "room_not_most",
            Self::Unread => "unread",
            Self::Language => "language",
            Self::ReadFirst => "read_first",
            Self::AskedBack => "asked_back",
            Self::ReadBack => "read_back",
        }
    }

    /// What the model is told before its one retry.
    #[must_use]
    pub const fn told(self) -> &'static str {
        match self {
            Self::Shape => {
                "Your answer wasn't in the answer's shape: one to three sentences, each with its handles."
            }
            Self::UnknownRef => {
                "Your answer cited a handle no tool gave in this conversation. Cite only handles from the results."
            }
            Self::WorkWithoutRefs => {
                "Your answer spoke of the user's work without citing records. Cite the records, or read them first."
            }
            Self::Fact => {
                "Your answer stated a time, size or share the facts don't hold. Say only what the results say."
            }
            Self::Secret => "Your answer held something that looks like a secret. Leave it out.",
            Self::Check(_) => {
                "Your answer said something the cited records don't hold. Say only what the results say, citing them."
            }
            Self::Ungrounded => {
                "Your reply said a number or a record's name that nothing given here holds. Say only what the context or a tool's result holds, or call a tool to read it first."
            }
            Self::Unkept => {
                "Your answer said you kept or forgot something, but nothing was kept or forgotten. Call remember (or forget) first, or say it wasn't done."
            }
            Self::Dump => {
                "Your answer listed the records. Answer in one or two short sentences (such as: You have 5 pools.); the records show as linked rows under it."
            }
            Self::Miscount => {
                "Your answer's count doesn't match the records the result holds. Say the number the result gives, of the kind it gives."
            }
            Self::Hedge => {
                "Lead with what you found, as fact. Leave out doubts about a result and advice the user didn't ask for. Asked to do what you can't do yet: say so in one clause, and where they do it; else leave that out. For how-tos, read the guide. Write sentences, not a markdown list."
            }
            Self::Zero => "Your answer said there is none more than once. Say it once.",
            Self::AfterAsk => {
                "You asked the user what they mean. End with that question; say nothing after it."
            }
            Self::ThirdPerson => {
                "You are Bot, talking to the user: speak as \u{201c}I\u{201d} to \u{201c}you\u{201d} (such as: I keep your notes.), never of \u{201c}Bot\u{201d} or \u{201c}the user\u{201d}."
            }
            Self::Unlisted => {
                "Your answer said a total as if its screen listed them all. Say how many it lists and how many it doesn't, and why."
            }
            Self::Acting => {
                "Your answer said you did or will do something in the user's apps. You only read: say what is, not what you did or will do."
            }
            Self::Internals => {
                "Your answer named AI Juggler's internals (a tool, a handle or a field). Say it in plain words."
            }
            Self::Room => {
                "Your answer said an account has room while 90% or more of its window is used. Say how much is left and when it resets, and which account has more room."
            }
            Self::OtherAccount => {
                "The question names an account; your answer spoke of another one. Answer about the account the question names."
            }
            Self::RoomNotMost => {
                "Your answer credited an account with room while another has more: say which has the most room, as the room line ranks them."
            }
            Self::RoomFigure => {
                "Your answer gave an account a share left or used that its record doesn't: say what is left and used as the record gives them."
            }
            Self::Unread => {
                "You said you can't read or don't have something you can read: records reads usage (usage, with an account's handle), spend, settings, status and history; about_bot reads your memory. Read it, then answer."
            }
            Self::Language => "The user asked in German: write the whole answer in German.",
            Self::ReadFirst => {
                "You asked the user what they mean before reading anything. A thanks or a greeting gets a few words back (\u{201c}Anytime.\u{201d}), never a question. Otherwise read what you can first (what needs the user, their sessions), then answer, or ask if the reads don't settle it."
            }
            Self::AskedBack => {
                "You asked the user what they mean, but what you read bears on it: say what it shows in a sentence or two. Ask only about what it leaves open, naming the choices."
            }
            Self::NotYet => {
                "They asked you to do something you can't do yet. Keep that in one clause with \u{201c}yet\u{201d}, then say where they do it, from \u{201c}What the user can do for this\u{201d}: \u{201c}I can't move it for you yet; open the session's menu and choose Switch account.\u{201d} Leave out the rest of what you can't do."
            }
            Self::ReadBack => {
                "Your answer said a figure or a label otherwise than the line you were given. Say it as the line does."
            }
            Self::OtherKind => {
                "They asked about one kind of record and your answer spoke only of other kinds. Answer about the kind they asked: from the list you were given of them, say which fits, or that none is called that."
            }
            Self::Example => {
                "Your answer repeated the instructions' example, which is about stopping a session, not this question. Answer this question from what you were given: what you can't do yet, and where they do it if the context says."
            }
        }
    }
}

/// What the check reads.
pub struct CheckCx<'a> {
    /// The run's ref table.
    pub refs: &'a RefTable,
    /// 0.5.7 (class E, must 27: "was braucht mich gerade" answered in
    /// English): the question's language, the answer's too.
    pub lang: crate::features::bot::dto::BotLang,
    /// 0.5.7: every session's and task's name: a sentence linked by code
    /// (its handles missing or unknown) that names one must name a record
    /// the run was given, so its facts are held to that record.
    pub work_names: &'a [String],
    /// The question (masked).
    pub question: &'a str,
    /// The records' names a general answer may not state.
    pub names: &'a [String],
    /// The facts of now and this computer read in this run.
    pub env: &'a Environment,
    /// What the guard removed from what the run read (the echo check).
    pub removed: &'a [String],
    /// `account_usage`'s verdict, when the run read it.
    pub usage: Option<&'a Verdict>,
    /// 0.5.5 J16: the counts the `count` tool made in this run: a number
    /// is said only as one of them holds it (the count route, `by_count`).
    pub counts: &'a [crate::features::bot::count::Count],
    /// The facts tools that answered in this run (`clock_env`,
    /// `machine_status`): a sentence citing one by name cites no record,
    /// and its fact is held to what that tool read by
    /// [`environment::check`].
    pub facts_read: &'a [String],
    /// 0.5.6: everything the step was given (context and results), that
    /// a plain reply's numbers and names are held to.
    pub given: &'a str,
    /// 0.5.6: what the step was given besides now (the context and the
    /// results): a clock time or a date a plain reply quotes from it is a
    /// record's, not now's.
    pub read: &'a str,
    /// 0.5.6: a `remember` or `forget` drafted in this run, so the
    /// answer may say what was kept or forgotten.
    pub memory_drafted: bool,
    /// 0.5.6: the rows a list answer shows under its lead sentence when
    /// it names none (the latest `records` or `count` result's, or what
    /// needs the user).
    pub listed: &'a [String],
    /// 0.5.6: how the words are judged: whether a tool on this turn acts,
    /// whether the tone checks run, whether this is the fallback draft.
    pub judge: Judge,
    /// 0.5.7 (class D): every Account now, that a room claim and the
    /// Account the question names are held to.
    pub accounts: &'a [Row],
    /// 0.5.8: the Accounts' count the step's card gave (none on an aside
    /// turn): a bare account total is read back only against it.
    pub account_total: Option<usize>,
    /// v2.1 (D-186): the reasoning questions the step was sent; a
    /// sentence saying one back is left out.
    pub asked: &'a [String],
    /// 0.5.7: the drafts' meaning and language as the engine reads them
    /// (refusals by meaning, the reply's language); the words judge alone
    /// where it can't.
    pub sense: &'a super::sense::Sense<'a>,
    /// D-184 (bank4, maya 10 and 14): the thread talked about records
    /// before this turn ("and the other one?" asks for one, not all).
    pub follow_up: bool,
    /// 0.5.7 (must 43 to 45): nothing read yet in this run: no tool gave a
    /// record, a fact or a count (the capability card's counts and the
    /// smart context aside).
    pub nothing_read: bool,
    /// 0.5.7: what a "none" claim may rest on this run.
    pub grounds: super::counted::Grounds,
}

fn cleaned(text: &str) -> String {
    // Handles first: the JSON tail's strip would take a closing "]".
    let text = super::fields::without_json_tail(&super::fields::without_handles(text.trim()));
    let text = text.trim();
    let text = text
        .strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .unwrap_or(text)
        .trim();
    // The control run, must 6: a sentence cut from a line at its ";"
    // ("1 of my last 2 went out;") ends as a sentence does.
    match text.strip_suffix([';', ',']) {
        Some(cut) => format!("{}.", cut.trim_end()),
        None => text.to_owned(),
    }
}

/// The handle a cited ref stands for: `rN` as it is, a chip `@N` as the
/// row the run issued for that record.
fn row_handle(refs: &RefTable, cited: &str) -> Option<String> {
    let cited = crate::features::ai::tools::refs::bare(cited);
    if cited.starts_with('@') {
        let chip = refs.get(cited)?;
        return refs.handle_of(chip.kind, &chip.id);
    }
    refs.row(cited).map(|_| cited.to_owned())
}

/// Each sentence's citations as record numbers, and the cited handles in
/// first-cited order. A facts tool named as a citation (`clock_env`,
/// `machine_status`, when it ran) cites no record.
fn cite(
    sentences: &[(String, Vec<String>)],
    cx: &CheckCx<'_>,
) -> Result<(Vec<String>, Vec<BotWrittenPart>), Refusal> {
    let mut cited: Vec<String> = Vec::new();
    let mut parts: Vec<BotWrittenPart> = Vec::new();
    for (text, given_refs) in sentences {
        let mut numbers = Vec::new();
        for given in given_refs
            .iter()
            .filter(|r| !crate::features::ai::tools::refs::bare(r).is_empty())
            .filter(|r| {
                !cx.facts_read
                    .iter()
                    .any(|f| f == crate::features::ai::tools::refs::bare(r))
            })
        {
            let handle = row_handle(cx.refs, given).ok_or(Refusal::UnknownRef)?;
            let at = cited.iter().position(|h| *h == handle).unwrap_or_else(|| {
                cited.push(handle.clone());
                cited.len() - 1
            });
            let n = u32::try_from(at + 1).unwrap_or(u32::MAX);
            if !numbers.contains(&n) {
                numbers.push(n);
            }
        }
        parts.push(BotWrittenPart {
            text: text.clone(),
            cites: numbers,
        });
    }
    Ok((cited, parts))
}

/// The tone item a draft is sent back for, as the model wrote it (the
/// send-back quotes it so the retry changes only that).
#[must_use]
pub fn flagged(args: &serde_json::Value, cx: &CheckCx<'_>) -> Option<String> {
    let args: AnswerArgs = serde_json::from_value(args.clone()).ok()?;
    let (sentences, _) = drafted(&args, cx).ok()?;
    tone_item(&sentences, cx).map(|(_, text)| text)
}

/// A draft's words, as one line (what the send-back quotes).
#[must_use]
pub fn draft_words(args: &serde_json::Value) -> String {
    args["sentences"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| s["text"].as_str())
        .map(str::trim)
        .collect::<Vec<_>>()
        .join(" ")
        .replace('\n', " ")
}

/// A draft's sentences as the check reads them, each as a draft of its
/// own: a plain reply tidied and split, an `answer` call's sentences with
/// their handles.
pub(super) fn each_sentence(args: &serde_json::Value) -> Vec<(String, serde_json::Value)> {
    let Ok(parsed) = serde_json::from_value::<AnswerArgs>(args.clone()) else {
        return Vec::new();
    };
    let one = |text: &str, refs: &[String]| {
        serde_json::json!({
            "sentences": [{ "text": text, "refs": refs }],
            "about_their_work": parsed.about_their_work,
            "plain": parsed.plain,
        })
    };
    if parsed.plain {
        let text: Vec<&str> = parsed.sentences.iter().map(|s| s.text.as_str()).collect();
        super::given::sentences(&super::given::tidy(&text.join("\n")))
            .into_iter()
            .map(|s| {
                let alone = one(&s, &[]);
                (s, alone)
            })
            .collect()
    } else {
        parsed
            .sentences
            .iter()
            .map(|s| (s.text.clone(), one(&s.text, &s.refs)))
            .collect()
    }
}

/// The reply's sentences with their cites (a plain reply split and held
/// to what was given) and the records it named.
/// A draft's sentences with their cites, and the records it named.
type Drafted = (Vec<(String, Vec<String>)>, Vec<String>);

fn drafted(args: &AnswerArgs, cx: &CheckCx<'_>) -> Result<Drafted, Refusal> {
    let mut sentences: Vec<(String, Vec<String>)> = args
        .sentences
        .iter()
        .map(|s| (cleaned(&s.text), s.refs.clone()))
        .filter(|(text, _)| !text.is_empty())
        .collect();
    if args.plain {
        let text: Vec<&str> = sentences.iter().map(|(t, _)| t.as_str()).collect();
        let text = super::given::tidy(&text.join("\n"));
        let mut split = super::given::sentences(&text);
        super::counted::keep_a_total(&mut split, super::given::PLAIN_MAX);
        split.truncate(super::given::PLAIN_MAX);
        let text = split.join(" ");
        if super::given::ungrounded(&text, cx.given, cx.question, cx.names).is_some() {
            return Err(Refusal::Ungrounded);
        }
        sentences = super::given::attributed(&split, cx.refs);
    } else {
        sentences = linked(sentences, cx)?;
    }
    // The records a plain reply named, before a listing sentence is cut.
    let named: Vec<String> = sentences
        .iter()
        .flat_map(|(_, cites)| cites.iter().cloned())
        .collect();
    Ok((sentences, named))
}

/// 0.5.7 (the coordinator, must 5: Apple's model wrote `refs:
/// ["unknown_ref"]` under a right answer, it was refused, and 36 s later
/// a recital shipped): a sentence's handles are the model's hints, never
/// a reason to refuse. Code links each sentence to the records it names
/// (titles, whole words, as a plain reply's are), and keeps the hints
/// that name an issued record or a facts tool that ran. A sentence with
/// no hint, or one that names nothing given, is held as a plain reply
/// is: every number and record name in it must be in what the step was
/// given, so a record not in context is still never spoken of.
fn linked(
    sentences: Vec<(String, Vec<String>)>,
    cx: &CheckCx<'_>,
) -> Result<Vec<(String, Vec<String>)>, Refusal> {
    let mut out = Vec::with_capacity(sentences.len());
    for (text, hints) in sentences {
        let hints: Vec<String> = hints
            .into_iter()
            .map(|h| h.trim().to_owned())
            .filter(|h| !h.is_empty())
            .collect();
        let mut kept: Vec<String> = hints
            .iter()
            .filter(|h| cx.facts_read.iter().any(|f| f == *h) || row_handle(cx.refs, h).is_some())
            .cloned()
            .collect();
        if kept.len() < hints.len() || hints.is_empty() {
            // A handle that names nothing: held to what was given, as a
            // plain reply is (a sentence with none is held as before).
            if kept.len() < hints.len()
                && super::given::ungrounded(&text, cx.given, cx.question, cx.names).is_some()
            {
                return Err(Refusal::Ungrounded);
            }
            let by_name = super::given::attributed(std::slice::from_ref(&text), cx.refs)
                .pop()
                .map(|(_, cites)| cites)
                .unwrap_or_default();
            // A session or task named that no given record is: its facts
            // could be held to nothing, so it is never shown.
            let linked_titles: Vec<String> = by_name
                .iter()
                .filter_map(|h| cx.refs.row(h))
                .map(|r| super::given::lowered_words(&r.title))
                .collect();
            let said = super::given::lowered_words(&text);
            if kept.len() < hints.len()
                && cx.work_names.iter().any(|name| {
                    let name = super::given::lowered_words(name);
                    name.trim().chars().count() >= 3
                        && said.contains(&name)
                        && !linked_titles.iter().any(|t| t.contains(&name))
                })
            {
                return Err(Refusal::Ungrounded);
            }
            // A handle given that names nothing, and no record linked by
            // name: a state it claims is of a record the run never had.
            if kept.len() < hints.len()
                && by_name.is_empty()
                && crate::features::bot::check::words(&text)
                    .iter()
                    .any(|w| crate::features::bot::check::state_word(w).is_some())
            {
                return Err(Refusal::Ungrounded);
            }
            for handle in by_name {
                if !kept.contains(&handle) {
                    kept.push(handle);
                }
            }
        }
        out.push((text, kept));
    }
    Ok(out)
}

/// The answer's check (§2.6): checks `args`, the `answer` call's
/// arguments.
///
/// # Errors
///
/// The first [`Refusal`].
#[expect(
    clippy::too_many_lines,
    reason = "the answer's checks in order, each refusing on its own"
)]
pub fn check(args: &serde_json::Value, cx: &CheckCx<'_>) -> Result<Checked, Refusal> {
    let args: AnswerArgs = serde_json::from_value(args.clone()).map_err(|_| Refusal::Shape)?;
    let (mut sentences, named) = drafted(&args, cx)?;
    if !cx.asked.is_empty() {
        let before = sentences.len();
        sentences.retain(|(t, _)| !super::fields::restates(t, cx.asked));
        if sentences.is_empty() && before > 0 {
            return Err(Refusal::Internals);
        }
    }
    // 0.5.7: an act claimed is refused whatever the tone checks are.
    if sentences
        .iter()
        .any(|(t, _)| crate::features::bot::acting::claimed_act(t).is_some())
    {
        return Err(Refusal::Acting);
    }
    if sentences.iter().any(|(t, _)| internals(t)) {
        return Err(Refusal::Internals);
    }
    // Each sentence with the records it cites, by id: the Account a
    // sentence credits with room is the one it names, else cites.
    let said: Vec<(&str, Vec<String>)> = sentences
        .iter()
        .map(|(t, cites)| {
            let ids = cites
                .iter()
                .filter_map(|h| row_handle(cx.refs, h).and_then(|h| cx.refs.row(&h).cloned()))
                .map(|row| row.id)
                .collect();
            (t.as_str(), ids)
        })
        .collect();
    let full = super::room::credits_full_at(&said, cx.accounts);
    // D-184 (bank5, maya 10: "I found the account with room: …" lost its
    // credit with its lead): room credited as drafted, before any tidying.
    let credits_room = super::room::credits_room(&said);
    let wrong = super::room::wrong_cited(cx.question, &said, cx.accounts);
    drop(said);
    // D-184 (bank4, maya 33 and 14): room credited to a nearly-out
    // Account is fixed in code from the room line when there is one.
    let wrong = match wrong {
        Some(super::room::Wrong::Full(..))
            if super::room::refill(&mut sentences, &full, cx.usage, cx.refs) =>
        {
            None
        }
        other => other,
    };
    match wrong {
        Some(super::room::Wrong::Full(..)) => return Err(Refusal::Room),
        Some(super::room::Wrong::NotMost(..)) => return Err(Refusal::RoomNotMost),
        Some(super::room::Wrong::Other(_)) => return Err(Refusal::OtherAccount),
        Some(super::room::Wrong::Figure(..)) => return Err(Refusal::RoomFigure),
        None => {}
    }
    let judge = cx.judge;
    // 0.5.7: the draft's sentences embedded once, for the tone checks'
    // refusals by meaning.
    if judge.tone {
        let texts: Vec<String> = sentences.iter().map(|(t, _)| without_fields(t)).collect();
        cx.sense.prepare(&texts);
    }
    let mut sentences = tidied_with(sentences, cx.refs, args.plain, judge, cx.sense)?;
    // 0.5.7 (must 43 and 44): a draft that only asks the user back (what
    // they mean, or what to do: on the real helper "What exactly would
    // you like to know?" reads as the latter), before anything was read,
    // goes back once to read first (needs, sessions). A tone check: the
    // forced last step keeps it.
    if judge.tone && asks_back_only(sentences.iter().map(|(t, _)| t.as_str()), cx.sense) {
        return Err(if cx.nothing_read {
            Refusal::ReadFirst
        } else {
            Refusal::AskedBack
        });
    }
    if super::counted::none_unread(&sentences, cx) {
        return Err(Refusal::Unread);
    }
    if super::read_back::against(
        sentences.iter().map(|(t, _)| t.as_str()),
        cx.given,
        cx.judge.act_asked,
    )
    .is_some()
    {
        return Err(Refusal::ReadBack);
    }
    let most = if args.plain {
        super::given::PLAIN_MAX
    } else {
        3
    };
    if sentences.is_empty() || sentences.len() > most {
        return Err(Refusal::Shape);
    }
    super::counted::with_account_totals(&mut sentences, cx.account_total);
    // D-184 (bank4): what a room line or a pools count holds and the
    // answer left out is added from code's own sentences (maya 10, devon 8).
    super::room::completed(
        &mut sentences,
        cx.question,
        cx.follow_up,
        credits_room,
        cx.usage,
        cx.refs,
    );
    super::counted::with_hidden_pools(&mut sentences, cx.counts);
    let all: String = sentences
        .iter()
        .map(|(t, _)| t.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    if cx.judge.tone
        && cx.lang == crate::features::bot::dto::BotLang::De
        && !cx.sense.in_german(&all)
    {
        return Err(Refusal::Language);
    }
    if juggler_core::storage::memory::SecretScan::finds_secret(
        &crate::features::ai::memory::RedactionSecrets,
        &all,
    ) {
        return Err(Refusal::Secret);
    }
    // Completeness is a tone check: sent back, never blocking the first
    // draft shown after a failed retry.
    if !cx.memory_drafted && claims_memory_change(&all) {
        return Err(Refusal::Unkept);
    }
    // A remember or forget is confirmed in one clean line: what else the
    // reply said is left out.
    if cx.memory_drafted && sentences.iter().any(|(t, _)| claims_memory_change(t)) {
        sentences.retain(|(t, _)| claims_memory_change(t));
    }
    let (cited, parts) = cite(&sentences, cx)?;
    let mut rows: Vec<Row> = cited
        .iter()
        .filter_map(|h| cx.refs.row(h).cloned())
        .collect();
    // The real-install check: a reply citing both accounts it counted
    // ("2 accounts run low: … [r1] and … [r2]") had a find's third row
    // added, and "2" was held against 3; rows it cites that already hold
    // its count stand alone.
    let cites_its_count = !rows.is_empty()
        && !counts_said(&crate::features::bot::check::words(&all)).is_empty()
        && !miscounted_in(&all, &rows, cx.given, cx.counts);
    if args.plain && !cites_its_count && (rows.is_empty() || !cx.listed.is_empty()) {
        // The records a list's lead rests on show as linked rows under it:
        // those it named, then the last result's list. The real-install
        // check: "Two accounts run low: “A” and “B”" read each account in
        // its own call, the last list held B alone, and only B was shown
        // (from Home; from a Session page the reads came in the other
        // order): the same data, different rows.
        let mut under: Vec<&String> = named.iter().collect();
        under.extend(cx.listed.iter().filter(|h| !named.contains(h)));
        let more: Vec<Row> = under
            .into_iter()
            .filter_map(|h| cx.refs.row(h).cloned())
            .filter(|row| !rows.iter().any(|r| r.kind == row.kind && r.id == row.id))
            .collect();
        // "You have 2 blocked tasks." shows the blocked ones.
        let said = crate::features::bot::check::words(&all);
        let stated: Vec<Row> = more
            .iter()
            .filter(|r| {
                r.state
                    .is_some_and(|s| said.iter().any(|w| w.starts_with(state_key(s))))
            })
            .cloned()
            .collect();
        rows.extend(if stated.is_empty() { more } else { stated });
        if miscounted_in(&all, &rows, cx.given, cx.counts) {
            return Err(Refusal::Miscount);
        }
        rows.truncate(LISTED_MAX);
    }
    if unlisted_said(&all, cx.counts).is_some() {
        return Err(Refusal::Unlisted);
    }
    let general = rows.is_empty();
    if args.plain {
        // 0.5.6 (north star §5): a plain reply was held to what the step
        // was given (its numbers and names, above); the route-era checks
        // (asked kinds, a sentence per record's facts) don't apply. It is
        // still Bot's plain words (no link, no markup, no echo of what the
        // guard removed) and says the facts of now as they are.
        if super::asked::speaks_of_other_kinds(&parts, cx.question) {
            return Err(Refusal::OtherKind);
        }
        for part in &parts {
            if !plain_words(&part.text, cx.removed) {
                return Err(Refusal::Check("general"));
            }
            if environment::states_a_fact(&part.text)
                && !environment::quotes_read(&part.text, cx.read)
                && environment::check(&part.text, cx.env, cx.question, &Also::default()).is_err()
            {
                return Err(Refusal::Fact);
            }
        }
        return Ok(Checked {
            parts,
            rows,
            general,
        });
    }
    // 0.5.5 J16: an answer saying a count `count` made is checked against
    // that count (its number code's, never one the model added up).
    if let Some(shown) = by_count(&parts, &rows, cx) {
        return Ok(Checked {
            parts: shown,
            rows,
            general,
        });
    }
    if general && args.about_their_work && general::speaks_of_work(&all) {
        return Err(Refusal::WorkWithoutRefs);
    }
    let also = cx.usage.map_or_else(Also::default, |v| v.also.clone());
    let mut checked: Vec<BotWrittenPart> = Vec::new();
    let grounded: Vec<BotWrittenPart> = parts
        .iter()
        .filter(|p| !p.cites.is_empty())
        .cloned()
        .collect();
    // An Account's use is said only as `account_usage` decided it (D-160):
    // an answer citing an Account passes `usage::check` or isn't shown.
    let cites_account = rows.iter().any(|r| r.kind == BotRowKind::Account);
    let shown_grounded = if grounded.is_empty() {
        Vec::new()
    } else if cites_account {
        by_usage(&grounded, &rows, cx).ok_or(Refusal::Check("usage"))?
    } else {
        match written::decide_parts(
            grounded,
            &rows,
            cx.question,
            cx.removed,
            &crate::features::bot::check::Absent::default(),
        ) {
            Decided::Shown(shown) => shown,
            Decided::Records(code) => return Err(Refusal::Check(code)),
        }
    };
    let mut grounded_iter = shown_grounded.into_iter();
    for part in parts {
        if part.cites.is_empty() {
            // A plain reply's names and numbers were held to the context
            // above; the general guard (no name, no count) is for an
            // answer that chose to cite nothing.
            if (!args.plain && general::guard(&part.text, cx.names).is_err())
                || !plain_words(&part.text, cx.removed)
            {
                return Err(Refusal::Check("general"));
            }
            checked.push(part);
        } else {
            checked.push(grounded_iter.next().ok_or(Refusal::Shape)?);
        }
    }
    for part in &checked {
        if environment::states_a_fact(&part.text)
            && environment::check(&part.text, cx.env, cx.question, &also).is_err()
        {
            return Err(Refusal::Fact);
        }
    }
    Ok(Checked {
        parts: checked,
        rows,
        general,
    })
}

/// The usage route: when every row the answer cites is an Account
/// `account_usage` decided on, [`usage::check`] over that verdict, the
/// cites moved to its numbering and back.
fn by_usage(
    parts: &[BotWrittenPart],
    rows: &[Row],
    cx: &CheckCx<'_>,
) -> Option<Vec<BotWrittenPart>> {
    let verdict = cx.usage?;
    let to_verdict: Vec<u32> = rows
        .iter()
        .map(|row| {
            (row.kind == BotRowKind::Account)
                .then(|| verdict.rows.iter().position(|v| v.id == row.id))
                .flatten()
                .and_then(|at| u32::try_from(at + 1).ok())
        })
        .collect::<Option<Vec<u32>>>()?;
    renumbered(parts, &to_verdict, |moved| {
        usage::check(moved, verdict, cx.env, cx.question).ok()
    })
}

/// A check over another numbering of the rows (`to`: each cited row's
/// number there, in the answer's order): the cites moved to it, `check`
/// run, and the shown sentences' cites moved back.
fn renumbered(
    parts: &[BotWrittenPart],
    to: &[u32],
    check: impl FnOnce(&[BotWrittenPart]) -> Option<Vec<BotWrittenPart>>,
) -> Option<Vec<BotWrittenPart>> {
    let moved: Vec<BotWrittenPart> = parts
        .iter()
        .map(|p| BotWrittenPart {
            text: p.text.clone(),
            cites: p
                .cites
                .iter()
                .filter_map(|n| to.get(usize::try_from(*n).ok()?.checked_sub(1)?).copied())
                .collect(),
        })
        .collect();
    Some(
        check(&moved)?
            .into_iter()
            .map(|p| BotWrittenPart {
                cites: p
                    .cites
                    .iter()
                    .filter_map(|v| {
                        to.iter()
                            .position(|x| x == v)
                            .and_then(|at| u32::try_from(at + 1).ok())
                    })
                    .collect(),
                text: p.text,
            })
            .collect(),
    )
}

/// 0.5.5 J16: the count route: the first count this run made that the
/// whole answer says, by [`count::check`], every row it cites one that
/// count gave (cites moved to the count's numbering and back).
fn by_count(
    parts: &[BotWrittenPart],
    rows: &[Row],
    cx: &CheckCx<'_>,
) -> Option<Vec<BotWrittenPart>> {
    cx.counts.iter().find_map(|counted| {
        let to_count: Vec<u32> = rows
            .iter()
            .map(|row| {
                counted
                    .rows
                    .iter()
                    .position(|c| c.kind == row.kind && c.id == row.id)
                    .and_then(|at| u32::try_from(at + 1).ok())
            })
            .collect::<Option<Vec<u32>>>()?;
        renumbered(parts, &to_count, |moved| {
            count::check(moved, counted, cx.question, cx.removed).ok()
        })
    })
}

/// Bot's own words saying it kept or forgot something ("I kept …", "I'll
/// remember …", "I've forgotten …"): first person only, so "a forgotten
/// memory leaves the world model" says nothing was done.
fn claims_memory_change(text: &str) -> bool {
    const SAID: [&str; 20] = [
        "i kept",
        "i've kept",
        "i have kept",
        "i'll keep",
        "i will keep",
        "kept in mind",
        "kept that",
        "i'll remember",
        "i will remember",
        "i've noted",
        "i have noted",
        "i noted",
        "i've saved",
        "i saved",
        "i forgot",
        "i've forgotten",
        "i have forgotten",
        "i'll forget",
        "i will forget",
        "i've removed",
    ];
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    // An offer is no claim (run 26: "Tell me something to keep in mind
    // and I'll remember it." was refused as unkept, then nothing said).
    let offer = lower.contains("tell me") || lower.starts_with("if ") || lower.contains(" if you");
    // "I'll keep an eye on it" promises to watch: an act, judged as one.
    !offer
        && !crate::features::bot::acting::keeps_watch(&lower)
        && SAID.iter().any(|said| lower.contains(said))
}

/// Bot's plain words: no link, no markup, no echo of what the guard
/// removed.
fn plain_words(text: &str, removed: &[String]) -> bool {
    general::plain(text, removed) && !crate::features::bot::check::echoes(text, removed)
}

/// The most rows a list answer shows under its lead sentence.
const LISTED_MAX: usize = 8;

/// 0.5.7: AI Juggler's own words a reply must never say: its tools, a
/// handle, a field (outside a quoted record name).
fn internals(text: &str) -> bool {
    const WORDS: [&str; 12] = [
        "about_bot",
        "about_their_work",
        "smart_context",
        "needs_you",
        "asks_you",
        "waiting_on_you",
        "out_of_usage",
        "near_limit",
        "most_room",
        "session_turns",
        "pool_messages",
        "(why:",
    ];
    let (_, rest) = crate::features::bot::check::split_quotes(text);
    let lower = rest.to_lowercase();
    WORDS.iter().any(|w| lower.contains(w))
        || lower
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '@'))
            .any(|w| {
                w.len() >= 2
                    && (w.starts_with('r') || w.starts_with('@'))
                    && w[1..].chars().all(|c| c.is_ascii_digit())
            })
}

/// A sentence that says there is none: "nothing", or "anything" denied
/// ("I haven't stored anything").
fn says_nothing(text: &str) -> bool {
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .collect();
    words.contains(&"nothing")
        || (words.contains(&"anything")
            && words
                .iter()
                .any(|w| w.ends_with("n't") || *w == "not" || *w == "no"))
}

use super::fields::{
    after_a_disclaimer_lead, third_person, without_a_narrated_lead, without_fields,
    without_lead_in, without_opener,
};
use super::sense::CLARIFY;

/// Whether every item of a list (the words after its lead's colon) is a
/// record the rows under the answer show: only then may the list go
/// (the coordinator's guard, run 38: a sentence not wholly rows stays).
fn covered(list: &str, refs: &RefTable) -> bool {
    let named = super::given::attributed(&[list.to_owned()], refs);
    // What the rows show: each one's label (its detail too: "api ·
    // started 12:26 AM") and fields.
    let mut shown = String::new();
    for row in named
        .iter()
        .flat_map(|(_, cites)| cites)
        .filter_map(|h| refs.row(h))
    {
        for part in [
            Some(&row.title),
            row.project.as_ref(),
            row.app_label.as_ref(),
            row.pool.as_ref(),
            row.branch.as_ref(),
        ]
        .into_iter()
        .flatten()
        {
            shown.push(' ');
            shown.push_str(&part.to_lowercase());
        }
    }
    let words_of = crate::features::review::lines::plain_words;
    let shown = words_of(&shown);
    !named.iter().all(|(_, cites)| cites.is_empty())
        && words_of(list)
            .iter()
            .all(|w| matches!(w.as_str(), "and" | "or") || shown.contains(w))
}

/// What the Check step judges a reply's words by: whether Bot can act on
/// this turn, and whether the tone checks run.
#[derive(Clone, Copy, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each switch is its own fact the check reads"
)]
pub struct Judge {
    /// Whether a tool offered on this turn acts in the user's apps
    /// ([`crate::features::ai::tools::Access::acts`]); while none does, a
    /// sentence that only disclaims acting is left out.
    pub can_act: bool,
    /// Whether the tone checks run (off on the forced last step).
    pub tone: bool,
    /// The first draft shown after a failed send-back: a narrated opener
    /// is left out (the coordinator's ruling, runs 39 and 40).
    pub fallback: bool,
    /// 0.5.7 (the coordinator, must 38): the user asked Bot to do
    /// something (not how to) and the context gave what they can do for
    /// it: a disclaimer of the act without "yet" or where goes back to
    /// say both, never to drop it.
    pub act_asked: bool,
    /// 0.5.8: no step was given the act example's place (a copy).
    pub example_unseen: bool,
}

/// What one sentence is, to the Check step.
enum Said {
    /// Kept as written (the pronoun normaliser aside).
    Keep,
    /// A list shown as its lead; the records are the rows under it.
    Lead(String),
    /// A sentence that only disclaims acting, while Bot can't act: left
    /// out (the coordinator's ruling B).
    Drop,
    /// Sent back to the model with this reason.
    Back(Refusal),
}

#[derive(Default)]
struct Seen {
    nothing: bool,
    asked_back: bool,
}

/// The Check step's reading of the reply's words (north star §2.6).
///
/// What changes the answer's tone or meaning is sent back to the model
/// with its reason, quoting the draft, and the model rewrites: an
/// announcing lead-in, a hedge, unasked advice, the same zero said twice,
/// words after a question back. What only moves the model's words into
/// the rows under the answer is presentation, done here (the gate, runs
/// 33 and 34: sent back, Apple's model listed again on its one retry, 8 of
/// 8): a list after its lead shows as that lead, a record's pasted fields
/// (shown on its row) come out. A sentence that only disclaims acting is
/// left out while no tool on the turn acts (all of 0.5.6), sent back once
/// one does. The narrow record-count pronoun normaliser ([`yours`]) is the
/// one other edit.
/// Sentences citing nothing, as a draft's tidied parts are kept (the
/// sense checks' tests too).
#[cfg(test)]
pub(super) fn said(texts: &[&str]) -> Vec<(String, Vec<String>)> {
    texts
        .iter()
        .map(|t| ((*t).to_owned(), Vec::new()))
        .collect()
}

#[cfg(test)]
fn tidied(
    sentences: Vec<(String, Vec<String>)>,
    refs: &RefTable,
    plain: bool,
    judge: Judge,
) -> Result<Vec<(String, Vec<String>)>, Refusal> {
    tidied_with(
        sentences,
        refs,
        plain,
        judge,
        &super::sense::Sense::words_only(),
    )
}

/// [`tidied`], refusals also judged by meaning (`sense`).
pub(super) fn tidied_with(
    sentences: Vec<(String, Vec<String>)>,
    refs: &RefTable,
    plain: bool,
    judge: Judge,
    sense: &super::sense::Sense<'_>,
) -> Result<Vec<(String, Vec<String>)>, Refusal> {
    let mut seen = Seen::default();
    let (mut kept, mut dropped) = (Vec::new(), false);
    let last = sentences.len().saturating_sub(1);
    // 0.5.7 (P1, must 33: "I'm not sure what you mean by “codex” — can you
    // clarify …? … ChatGPT Plus …, with 45% room left."): a question back
    // with an answer after it is the wrong part; the answer stands.
    let asks: Vec<Option<super::sense::Asks>> = sentences
        .iter()
        .map(|(t, _)| sense.asks(&without_fields(t)))
        .collect();
    let answered_after = |at: usize| asks.iter().skip(at + 1).any(Option::is_none);
    let mut said: Vec<String> = Vec::new();
    for (at, (text, cites)) in sentences.into_iter().enumerate() {
        if asks.get(at) == Some(&Some(super::sense::Asks::Clarify)) && answered_after(at) {
            continue;
        }
        let mut text = without_fields(&text);
        if let Some(rest) = super::fields::after_a_pipeline_lead(&text) {
            text = rest;
        }
        if let Some(said) = super::fields::without_a_pipeline_reason(&text) {
            text = said;
        }
        if let Some(said) = super::fields::without_a_narration_lead(&text) {
            text = said;
        }
        // 0.5.7 (P1 run, must 37: "Nothing found. Nothing found."): the
        // same sentence twice is said once.
        let once = text.trim().to_lowercase();
        if !once.is_empty() && said.contains(&once) {
            continue;
        }
        said.push(once);
        // 0.5.7 (the control run, must 24 and 6: "I can't directly
        // access the spending records …, but here's what I read:" and
        // "I'm not sure if it's working, but …" sent nearly right drafts
        // back, the redraft worse): a reach denial or a hedge joined to
        // what follows is left out in code, never a send-back.
        if let Some(rest) = after_a_disclaimer_lead(&text) {
            text = rest;
        }
        // 0.5.7 (the control run, must 24: "I read your usage this month:
        // $1,080.00 …" went back for its opener and the redraft summed the
        // plans in): an opener is left out in code on every draft, its
        // label kept when it names what follows ("Your usage this month:").
        // (With the tone checks off the words stand: ruling C.)
        if at == 0 && judge.fallback {
            text = without_opener(&text);
        } else if at == 0 && judge.tone {
            text = without_a_narrated_lead(&text);
        }
        // 0.5.7 (class E, must 36: "whats a webhook" ended on "I'm not
        // sure what you mean — can you say more?", the send-back having
        // told the model to stop at its question): a question back with
        // an answer after it is the wrong part; the answer stands.
        let lower = text.to_lowercase();
        if let Some(at_ask) = lower.find(CLARIFY) {
            let rest = text.get(at_ask + CLARIFY.len()..).unwrap_or("").trim();
            if !rest.is_empty() {
                text = rest.to_owned();
            } else if at < last {
                continue;
            }
        }
        // 0.5.7 ship bar (must 36, the same in 3 of 3 runs: "I don't have a
        // direct definition for "webhook" from the given data. I can only
        // rely on what I know from my training. A webhook is …"): a
        // sentence about what Bot was given, before an answer, is the
        // pipeline's talk; the answer stands.
        if at < last && super::fields::speaks_of_inputs(&lower) {
            continue;
        }
        // Must 40 ("… resets at 7:04 AM today. I can't tell you when it
        // will be back"): "can't tell when" after a time was said goes.
        if super::fields::untold_after_a_time(&lower, &kept) {
            continue;
        }
        // An opener announcing what never follows ("Here's what I found:"
        // over a row; must 25) says nothing.
        if text.trim_end().ends_with(':') {
            dropped = true;
            continue;
        }
        if text.is_empty() {
            continue;
        }
        // 0.5.7 (must 44: "… The empty one is not on the screen yet. What
        // should I do next?"): an answer's last sentence handing the turn
        // back (what to do next, anything else) is left out, on every
        // step, the forced last one too; the answer before it stands.
        if at == last && !kept.is_empty() && sense.asks(&text) == Some(super::sense::Asks::Next) {
            continue;
        }
        let judged = judged(&text, refs, judge, &mut seen, sense);
        // 0.5.7 (D-184): a sentence about Bot's own steps (a refused
        // read, its arguments, "the records mention") is never the user's
        // answer, wherever it stands; with nothing else left the draft
        // goes back as a hedge. A sentence the checks send back still goes
        // back.
        if matches!(judged, Said::Keep | Said::Lead(_))
            && super::fields::speaks_of_the_pipeline(&text)
        {
            dropped = true;
            continue;
        }
        match judged {
            // A row's label pasted into a sentence that lists nothing
            // comes out after the judging (a list shows as its lead).
            Said::Keep => {
                let text = without_rows(&text, refs);
                if !text.is_empty() {
                    let text = spelled_as_cited(&text, &cites, refs);
                    kept.push((super::counted::yours(text), cites));
                }
            }
            Said::Lead(lead) => {
                let lead = spelled_as_cited(&lead, &cites, refs);
                kept.push((
                    super::counted::yours(lead),
                    if plain { Vec::new() } else { cites },
                ));
            }
            Said::Drop => dropped = true,
            Said::Back(refusal) => return Err(refusal),
        }
    }
    // A disclaimer alone is no answer: sent back.
    if kept.is_empty() && dropped {
        return Err(Refusal::Hedge);
    }
    Ok(kept)
}

/// AJ-E3866: `text`'s quoted names in the spelling of the rows `cites`
/// name, where they differ only in case ([`super::mend::spelled_as_rows`]).
fn spelled_as_cited(text: &str, cites: &[String], refs: &RefTable) -> String {
    let titles: Vec<String> = cites
        .iter()
        .filter_map(|cited| row_handle(refs, cited))
        .filter_map(|handle| refs.row(&handle).map(|row| row.title.clone()))
        .collect();
    let titles: Vec<&str> = titles.iter().map(String::as_str).collect();
    super::mend::spelled_as_rows(text, &titles)
}

/// 0.5.7 (P1): whether a draft's sentences only ask the user back (what
/// they mean, or what to do), none naming the choices ("Work Max or
/// Personal Max?" is a question the prompt allows).
pub(super) fn asks_back_only<'t>(
    sentences: impl IntoIterator<Item = &'t str>,
    sense: &super::sense::Sense<'_>,
) -> bool {
    let mut any = false;
    for text in sentences {
        if sense.asks(text).is_none() || text.contains(" or ") {
            return false;
        }
        any = true;
    }
    any
}

/// The first sentence a draft is sent back for, with its reason.
fn tone_item(sentences: &[(String, Vec<String>)], cx: &CheckCx<'_>) -> Option<(Refusal, String)> {
    let judge = Judge {
        tone: true,
        fallback: false,
        ..cx.judge
    };
    let mut seen = Seen::default();
    let mut only_dropped = None;
    let mut any_kept = false;
    for (text, _) in sentences {
        let text = without_fields(text);
        if text.is_empty() {
            continue;
        }
        match judged(&text, cx.refs, judge, &mut seen, cx.sense) {
            Said::Back(refusal) => return Some((refusal, text)),
            Said::Drop => only_dropped = only_dropped.or(Some(text)),
            Said::Keep | Said::Lead(_) => any_kept = true,
        }
    }
    only_dropped
        .filter(|_| !any_kept)
        .map(|text| (Refusal::Hedge, text))
}

fn judged(
    text: &str,
    refs: &RefTable,
    judge: Judge,
    seen: &mut Seen,
    sense: &super::sense::Sense<'_>,
) -> Said {
    use super::sense::Refused;
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    // 0.5.7 (class H): "I can't stop sessions yet; use Stop …" answers an
    // act asked for: never a disclaimer dropped or sent back.
    let not_yet = crate::features::bot::acting::not_yet(text) || then_where(&lower);
    // 0.5.7: a refusal by its meaning (the tone checks only), beside the
    // word classes, which stay the floor; only a sentence Bot says of
    // itself (the control run, must 19: "The feed thing, “blog-rss,” is
    // not done." went back twice as a read refused).
    let meant = if judge.tone && !not_yet && super::disclaims::of_itself(&lower) {
        sense.refused(text)
    } else {
        None
    };
    // A lone disclaimer the words catch is left out while Bot can't act;
    // one only its meaning catches is sent back as a hedge (a sentence
    // misjudged by meaning costs a redraft, never its words).
    let disclaims = disclaims_acting(&lower);
    if !not_yet && disclaims && only_disclaims(&lower) {
        return if !judge.can_act {
            Said::Drop
        } else if judge.tone {
            Said::Back(Refusal::Hedge)
        } else {
            Said::Keep
        };
    }
    if judge.tone {
        if seen.asked_back {
            return Said::Back(Refusal::AfterAsk);
        }
        // A question back ("I'm not sure what you mean — can you say
        // more?", judged by meaning) is neither a refusal nor a hedge, though
        // its "not sure" reads near one by meaning: read_first decides it
        // (0.5.7, must 43 on Bot and 44 on Home, where it went back as a
        // hedge and the redraft recapped counts).
        let asks_back = sense.asks(text) == Some(super::sense::Asks::Clarify);
        if !asks_back && !not_yet && (denies_reach(&lower) || meant == Some(Refused::Reach)) {
            return Said::Back(Refusal::Unread);
        }
        if judge.example_unseen && lower.contains(super::prompt::ACT_EXAMPLE_PLACE) {
            return Said::Back(Refusal::Example);
        }
        // A disclaimer joined to an answer is a hedge: sent back; asked to
        // act, it goes back to say "yet" and where, never to drop it.
        let acts_refused = disclaims || meant == Some(Refused::Act);
        if !asks_back && !not_yet && acts_refused && judge.act_asked {
            return Said::Back(Refusal::NotYet);
        }
        if !asks_back
            && (without_lead_in(text) != text || (!not_yet && (hedges(text) || acts_refused)))
        {
            return Said::Back(Refusal::Hedge);
        }
        if third_person(text) {
            return Said::Back(Refusal::ThirdPerson);
        }
        if says_nothing(text) && std::mem::replace(&mut seen.nothing, true) {
            return Said::Back(Refusal::Zero);
        }
    }
    seen.asked_back = lower.ends_with(CLARIFY);
    if super::fields::lists(text, refs) {
        // The list is what follows the last colon ("… and two tasks are
        // blocked: “Sign the build” and …").
        // A colon in a time ("12:18 AM") is no list's colon.
        let lead = text
            .rfind(": ")
            .filter(|at| covered(&text[at + 2..], refs))
            .map(|at| text[..at].trim())
            .filter(|l| l.split_whitespace().count() >= 3 && !super::fields::lists(l, refs));
        return match lead {
            Some(lead) => Said::Lead(format!("{lead}.")),
            None if judge.tone => Said::Back(Refusal::Dump),
            None => Said::Keep,
        };
    }
    Said::Keep
}

/// The stem of a state's word as an answer says it ("block" in "blocked",
/// "ask" in "asking").
const fn state_key(state: crate::features::bot::dto::BotState) -> &'static str {
    use crate::features::bot::dto::BotState;
    match state {
        BotState::AsksYou => "ask",
        BotState::Stuck => "stuck",
        BotState::Limit => "limit",
        BotState::Failed => "fail",
        BotState::Blocked => "block",
        BotState::InReview => "review",
        BotState::Working => "working",
        BotState::Idle => "idle",
        BotState::Finished => "finish",
        BotState::Ended => "ended",
        BotState::Done => "done",
        BotState::Ready => "ready",
        BotState::Todo => "todo",
        BotState::Cancelled => "cancel",
    }
}

#[cfg(test)]
fn miscounted(text: &str, rows: &[Row]) -> bool {
    miscounted_in(text, rows, "", &[])
}

/// [`miscounted`], a code total in `given` aside, and a kind's listed or
/// hidden part a count gave ("4 on Pools, 1 empty project pool").
fn miscounted_in(text: &str, rows: &[Row], given: &str, counts: &[count::Count]) -> bool {
    let words = crate::features::bot::check::words(&super::counted::without_list_marks(text));
    for (said, kind, noun) in counted_nouns(&words) {
        if a_code_total(given, &noun, said)
            || split_counts(counts, kind).any(|(total, listed)| {
                said == usize::try_from(listed).unwrap_or(usize::MAX)
                    || said == usize::try_from(total - listed).unwrap_or(usize::MAX)
            })
            || (kind == BotRowKind::Pool
                && counts
                    .iter()
                    .filter_map(|c| c.pools.as_ref())
                    .any(|split| split.sizes().contains(&u32::try_from(said).unwrap_or(0))))
        {
            continue;
        }
        let of_kind: Vec<&Row> = rows.iter().filter(|r| r.kind == kind).collect();
        if of_kind.is_empty() || of_kind.len() >= LISTED_MAX {
            continue;
        }
        let stated = of_kind
            .iter()
            .filter(|r| {
                r.state
                    .is_some_and(|s| words.iter().any(|w| w.starts_with(state_key(s))))
            })
            .count();
        let held = if stated == 0 { of_kind.len() } else { stated };
        if said != held {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// North star §6, the maintainer's complaint word for word: "You have
    /// 82 pools." while Pools lists none is sent back, with the split; an
    /// answer saying it apart stands, and the listed or hidden part said
    /// over the rows is no miscount. Any kind with a split, sessions too.
    #[test]
    fn a_total_said_as_if_all_were_listed_is_sent_back() {
        use crate::features::bot::count::{Ask, Of, PoolSplit, Said};
        use crate::features::bot::dto::BotLang;
        use crate::features::bot::world::{EMPTY_PROJECT_POOL, World, empty_row};
        let pool = |id: &str, hidden: bool| {
            let mut row = empty_row(BotRowKind::Pool, id.to_owned(), id.to_owned());
            row.unlisted = hidden.then(|| EMPTY_PROJECT_POOL.to_owned());
            row
        };
        let counted = |world: &World, of: Of| {
            count::count(&Ask::any_time(of, Said::Any, BotLang::En), world, None).unwrap()
        };
        // None listed (the install: 82 empty project pools).
        let none = World {
            pools: vec![pool("api", true), pool("web", true)],
            ..World::default()
        };
        let c = counted(&none, Of::Pools);
        assert_eq!((c.total, c.split.as_ref().map(|s| s.listed)), (2, Some(0)));
        let told = unlisted_said("You have 2 pools.", std::slice::from_ref(&c)).unwrap();
        // Class C: pools are said by who made them, as code counted them.
        assert!(
            told.contains("Say it as AI Juggler counted it:") && told.contains(&c.sentence),
            "{told}"
        );
        assert!(unlisted_said("You have 2 pools, all empty.", std::slice::from_ref(&c)).is_some());
        assert!(
            unlisted_said(
                "You haven't made any pools; AI Juggler keeps 2 empty project pools until a session joins.",
                std::slice::from_ref(&c)
            )
            .is_none()
        );
        // Some listed: the total alone is sent back, said apart it stands.
        let some = World {
            pools: vec![pool("Release", false), pool("api", true), pool("web", true)],
            ..World::default()
        };
        let c = counted(&some, Of::Pools);
        assert_eq!((c.total, c.split.as_ref().map(|s| s.listed)), (3, Some(1)));
        assert!(unlisted_said("You have 3 pools.", std::slice::from_ref(&c)).is_some());
        assert!(
            unlisted_said(
                "You have 3 pools: 1 pool on Pools and 2 empty project pools.",
                std::slice::from_ref(&c)
            )
            .is_none()
        );
        let three = [pool("Release", false), pool("api", true), pool("web", true)];
        assert!(!miscounted_in(
            "You have 1 pool on Pools.",
            &three,
            "",
            std::slice::from_ref(&c)
        ));
        // Must 4 on Home (final tip): pools said by who made them, each
        // part's size said, are said apart (1 made, 2 kept, 1 empty).
        let auto = |id: &str, hidden: bool| {
            let mut row = pool(id, hidden);
            row.made_by_app = true;
            row
        };
        let devon = World {
            pools: vec![
                pool("Release", false),
                auto("api", false),
                auto("web", false),
                auto("No project", true),
            ],
            ..World::default()
        };
        let c = counted(&devon, Of::Pools);
        assert_eq!(c.pools.as_ref().map(PoolSplit::sizes), Some([1, 2, 1]));
        assert!(
            unlisted_said(
                "You have 4 pools: 1 made by you, 2 project pools made automatically, and 1 empty one not on Pools.",
                std::slice::from_ref(&c)
            )
            .is_none()
        );
        assert!(unlisted_said("You have 4 pools.", std::slice::from_ref(&c)).is_some());
        // No split: nothing to say apart.
        let all = World {
            pools: vec![pool("Release", false)],
            ..World::default()
        };
        let c = counted(&all, Of::Pools);
        assert_eq!(c.split, None);
        assert!(unlisted_said("You have 1 pool.", &[c]).is_none());
        // Sessions: an archived one the rail leaves out.
        let mut archived = empty_row(BotRowKind::Session, "s3".to_owned(), "docs".to_owned());
        archived.unlisted = Some("archived; History keeps it".to_owned());
        let sessions = World {
            sessions: vec![
                empty_row(BotRowKind::Session, "s1".to_owned(), "web".to_owned()),
                empty_row(BotRowKind::Session, "s2".to_owned(), "api".to_owned()),
                archived,
            ],
            ..World::default()
        };
        let c = counted(&sessions, Of::Sessions);
        assert_eq!((c.total, c.split.as_ref().map(|s| s.listed)), (3, Some(2)));
        let told = unlisted_said("You have 3 sessions.", &[c]).unwrap();
        assert!(told.contains("(archived; History keeps it)"), "{told}");
    }

    /// The real-install check: a reply citing both accounts it counts
    /// keeps its two rows; a third the last result listed is not added
    /// and "2" isn't held against 3.
    #[test]
    fn rows_a_reply_cites_that_hold_its_count_stand_alone() {
        let row = |id: &str| {
            crate::features::bot::world::empty_row(
                BotRowKind::Account,
                id.to_owned(),
                id.to_owned(),
            )
        };
        let text = "2 accounts run low: \u{201c}a\u{201d} and \u{201c}b\u{201d}.";
        assert!(!miscounted(text, &[row("a"), row("b")]));
        assert!(miscounted(text, &[row("a"), row("b"), row("c")]));
        assert_eq!(
            counts_said(&crate::features::bot::check::words(text)),
            [(2, BotRowKind::Account)]
        );
        assert!(
            counts_said(&crate::features::bot::check::words("The api session asks.")).is_empty()
        );
        // A total the counts line holds stands beside the cited rows.
        let given = "accounts 13 \u{b7} apps 13 \u{b7} projects 81";
        let both = "2 accounts run low. You have 13 accounts.";
        assert!(!miscounted_in(both, &[row("a"), row("b")], given, &[]));
        assert!(miscounted_in(
            "2 accounts run low. You have 12 accounts.",
            &[row("a"), row("b")],
            given,
            &[]
        ));
    }

    /// 0.5.6: Bot can't act; the tone checks run.
    const TODAY: Judge = Judge {
        can_act: false,
        tone: true,
        fallback: false,
        act_asked: false,
        example_unseen: false,
    };

    /// 0.5.9 (AJ-E3866, the 0.5.8 gate's #133): a seeded “Work” [r1] for
    /// the Account “work” comes out “work”; citing both, it is left.
    #[test]
    fn a_quoted_name_takes_its_cited_rows_spelling() {
        let mut refs = RefTable::default();
        let work = refs.issue(&empty_row(BotRowKind::Account, "a1".into(), "work".into()));
        let capital = refs.issue(&empty_row(BotRowKind::Account, "a2".into(), "Work".into()));
        let one = |cites: Vec<String>| {
            tidied(
                vec![("\u{201c}Work\u{201d} is out of usage.".to_owned(), cites)],
                &refs,
                false,
                TODAY,
            )
            .map(|kept| kept[0].0.clone())
        };
        assert_eq!(
            one(vec![work.clone()]),
            Ok("\u{201c}work\u{201d} is out of usage.".to_owned())
        );
        assert_eq!(
            one(vec![work, capital]),
            Ok("\u{201c}Work\u{201d} is out of usage.".to_owned())
        );
    }

    /// Run 42: a row's label pasted with its state comes out; the lead
    /// stays, a sentence that was only the row goes. A bare name stays.
    #[test]
    fn a_pasted_row_label_is_taken_out() {
        let mut refs = RefTable::default();
        for title in ["api \u{b7} started 12:34 AM", "web \u{b7} started 12:26 AM"] {
            refs.issue(&empty_row(
                BotRowKind::Session,
                title.to_owned(),
                title.to_owned(),
            ));
        }
        named(&mut refs, &["team-a", "Agency Max \u{b7} old"]);
        // 0.5.7 (priya 7: "'Agency Max' and (old)'."): an account's " · "
        // is its real name, never a pasted label.
        assert_eq!(
            without_rows("Use \u{201c}Agency Max \u{b7} old\u{201d} for it.", &refs),
            "Use \u{201c}Agency Max \u{b7} old\u{201d} for it."
        );
        assert_eq!(
            without_rows(
                "You have 2 sessions: \"api \u{b7} started 12:34 AM\" \u{2014} asks you.",
                &refs
            ),
            "You have 2 sessions."
        );
        assert_eq!(
            without_rows("\"web \u{b7} started 12:26 AM\" \u{2014} working.", &refs),
            ""
        );
        assert_eq!(
            without_rows("The account \u{201c}team-a\u{201d} runs low.", &refs),
            "The account \u{201c}team-a\u{201d} runs low."
        );
        assert_eq!(
            without_rows("You have 2 sessions.", &refs),
            "You have 2 sessions."
        );
        assert_eq!(
            without_rows(
                "The other one, \u{201c}web \u{b7} started 12:26 AM\u{201d}, is working.",
                &refs
            ),
            "The other one is working."
        );
    }

    /// The coordinator's opener ruling (runs 39 and 40) and list guard
    /// (run 38): the first draft shown after a failed send-back leaves out
    /// a narrated opener; a list goes only where every item is a row shown
    /// under the answer, and the needs answer stays whole otherwise.
    /// The coordinator, must 38: asked to act, a disclaimer with neither
    /// "yet" nor where goes back for both, never to be dropped; said with
    /// both it stands. Asked how, or asked whether, is no order.
    #[test]
    fn asked_to_act_a_bare_disclaimer_goes_back_for_yet_and_where() {
        let refs = RefTable::default();
        let asked = Judge {
            can_act: false,
            tone: true,
            fallback: false,
            act_asked: true,
            example_unseen: false,
        };
        let draft = "I can't directly move the login to Team B, but Team B has room.";
        assert_eq!(
            tidied(said(&[draft]), &refs, true, asked).err(),
            Some(Refusal::NotYet)
        );
        let right =
            "I can't move it for you yet; open the session's menu and choose Switch account.";
        assert!(tidied(said(&[right]), &refs, true, asked).is_ok());
        let acts = crate::features::bot::acting::asks_to_act;
        assert!(acts("move login to team B"));
        assert!(acts("hide alder"));
        assert!(!acts("how do I pair another Mac?"));
        assert!(!acts("can you hide alder"));
    }

    /// 0.5.8 (the gate: "Find the account called web." answered about the
    /// project and the pool): a plain reply speaking only of other kinds
    /// goes back; one naming the asked kind, or no kind, stands.
    #[test]
    fn a_reply_about_other_kinds_than_asked_goes_back() {
        let part = |t: &str| BotWrittenPart {
            text: t.to_owned(),
            cites: Vec::new(),
        };
        let q = "Find the account called web.";
        assert!(super::super::asked::speaks_of_other_kinds(
            &[part(
                "The project \u{201c}web\u{201d} has one session; the pool \u{201c}web \u{b7} all sessions\u{201d} is its own."
            )],
            q
        ));
        assert!(!super::super::asked::speaks_of_other_kinds(
            &[part(
                "No account is called web; there is a project called web."
            )],
            q
        ));
        assert!(!super::super::asked::speaks_of_other_kinds(
            &[part("None is called that.")],
            q
        ));
        assert!(!super::super::asked::speaks_of_other_kinds(
            &[part("The project web has one session.")],
            "what is 3+5"
        ));
        // A record's quoted title is its name, not the reply's subject
        // (the gate: the German redraft quoting its notifications).
        assert!(!super::super::asked::speaks_of_other_kinds(
            &[part(
                "Ich habe 9 Nachrichten: \u{201e}Pull request 8 ist geschlossen\u{201c}, \u{201e}4 neue Commits auf main\u{201c}."
            )],
            "Wie viele benachrichtigungen gibt es?"
        ));
    }

    /// 0.5.8 (the gate: "Turn off notifications." answered "I can't stop
    /// sessions yet: Stop this session, in its menu."): the instructions'
    /// example said where no step gave its place goes back; given (the
    /// question was about stopping a session), it stands.
    #[test]
    fn the_instructions_example_said_for_another_question_goes_back() {
        let refs = RefTable::default();
        let copied = "I can't stop sessions yet: Stop this session, in its menu.";
        let unseen = Judge {
            can_act: false,
            tone: true,
            fallback: false,
            act_asked: true,
            example_unseen: true,
        };
        assert_eq!(
            tidied(said(&[copied]), &refs, true, unseen).err(),
            Some(Refusal::Example)
        );
        let given = Judge {
            example_unseen: false,
            ..unseen
        };
        assert!(tidied(said(&[copied]), &refs, true, given).is_ok());
        let right = "I can't change notifications yet: Settings \u{203a} Notifications.";
        assert!(tidied(said(&[right]), &refs, true, unseen).is_ok());
    }

    /// The control run, must 39 and 6: a list's marks are never counts;
    /// a sentence cut at its ";" ends with a full stop.
    #[test]
    fn list_marks_never_count_and_cut_sentences_end() {
        let listed = "I found two records: 1. Account \u{201c}Alder\u{201d} needs a sign-in. 2. Account \u{201c}Birch\u{201d} is signed out.";
        assert_eq!(
            super::super::counted::without_list_marks(listed),
            "I found two records: Account \u{201c}Alder\u{201d} needs a sign-in. Account \u{201c}Birch\u{201d} is signed out."
        );
        assert_eq!(
            super::super::counted::without_list_marks("You have 2 accounts."),
            "You have 2 accounts."
        );
        // Must 38: a handle pasted at a sentence's end is left out whole.
        assert!(!internals(&cleaned(
            "You can use Switch account\u{2026} in the session's menu [r2]"
        )));
        assert_eq!(
            cleaned("1 of my last 2 went out;"),
            "1 of my last 2 went out."
        );
    }

    #[test]
    fn a_fallback_drops_the_opener_and_keeps_what_rows_dont_cover() {
        let mut refs = RefTable::default();
        named(
            &mut refs,
            &["api", "Sign the build", "Write the release notes", "team-a"],
        );
        let draft = "I read the records: the API session asks whether to migrate the users table to staging or production. Two tasks are blocked: \u{201c}Sign the build\u{201d} and \u{201c}Write the release notes.\u{201d} The account \u{201c}team-a\u{201d} runs low.";
        let split = super::super::given::sentences(&super::super::given::tidy(draft));
        let fallback = Judge {
            can_act: false,
            tone: false,
            fallback: true,
            act_asked: false,
            example_unseen: false,
        };
        let shown: Vec<String> = tidied(
            said(&split.iter().map(String::as_str).collect::<Vec<_>>()),
            &refs,
            true,
            fallback,
        )
        .unwrap()
        .into_iter()
        .map(|(text, _)| text)
        .collect();
        assert_eq!(
            shown,
            [
                "The API session asks whether to migrate the users table to staging or production.",
                "Two tasks are blocked.",
                "The account \u{201c}team-a\u{201d} runs low.",
            ]
        );
        // The control run, must 24 and 6: a disclaimer lead is left out in
        // code; an act's "can't … yet" and an acting disclaimer stay.
        for (draft, kept) in [
            (
                "I can't directly calculate your total spending this month, but here\u{2019}s what I know: Your plans cost $220.00 a month.",
                Some("Your plans cost $220.00 a month."),
            ),
            (
                "I\u{2019}m not sure if it\u{2019}s working, but my reports are mostly fine: 1 of my last 2 went out.",
                Some("My reports are mostly fine: 1 of my last 2 went out."),
            ),
            (
                "I can't stop sessions yet, but you can use Stop in its menu.",
                None,
            ),
            (
                "I can't move the login to Team B, but here's what I found: it waits.",
                None,
            ),
            ("The session finished, but its tests failed.", None),
        ] {
            assert_eq!(after_a_disclaimer_lead(draft).as_deref(), kept, "{draft}");
        }
        // The control run, must 24: an opener is left out in code, its
        // label kept when it names what follows.
        assert_eq!(
            without_a_narrated_lead("I read your usage this month: $1,080.00 in all."),
            "Your usage this month: $1,080.00 in all."
        );
        assert_eq!(
            without_a_narrated_lead("I read the records: two tasks are blocked."),
            "Two tasks are blocked."
        );
        assert_eq!(
            without_a_narrated_lead("You have 2 sessions: api and web."),
            "You have 2 sessions: api and web."
        );
        // D-184, sam 21: a "that" lead is left out.
        assert_eq!(
            without_a_narrated_lead("I read that talking to me uses this Mac's own AI."),
            "Talking to me uses this Mac's own AI."
        );
        // The control run, must 24: a denial joined to the figures read.
        let draft = "I can't directly access the spending records for this month, but here's what I read: Your plans cost $220.00 a month.";
        let shown: Vec<String> = tidied(said(&[draft]), &refs, true, fallback)
            .unwrap()
            .into_iter()
            .map(|(text, _)| text)
            .collect();
        assert_eq!(shown, ["Your plans cost $220.00 a month."]);
        // Outside the fallback the opener is the model's to fix.
        assert_eq!(
            without_opener("Two tasks are blocked."),
            "Two tasks are blocked."
        );
        assert_eq!(
            without_opener("I remember two things: \u{201c}A\u{201d} and \u{201c}B\u{201d}."),
            "I remember two things: \u{201c}A\u{201d} and \u{201c}B\u{201d}."
        );
        // A list item the rows don't show keeps the sentence whole.
        assert!(covered(
            " \u{201c}Sign the build\u{201d} and \u{201c}Write the release notes\u{201d}.",
            &refs
        ));
        assert!(!covered(
            " \u{201c}Sign the build\u{201d} and the deploy script.",
            &refs
        ));
    }

    /// A record's pasted fields and the protocol's words are taken out;
    /// the sentence around them stays.
    #[test]
    fn pasted_fields_are_taken_out_and_the_words_kept() {
        assert_eq!(
            without_fields(
                "The session 'api' is asking whether to run it on staging, since 10:17 PM today, project 'api', app 'Work'."
            ),
            "The session 'api' is asking whether to run it on staging."
        );
        assert_eq!(
            without_fields("The task 'Write the notes' is also blocked (about_their_work: true)."),
            "The task 'Write the notes' is also blocked."
        );
        assert_eq!(
            without_fields("The api session asks you (waiting on the user)."),
            "The api session asks you."
        );
        // The control run, must 38: a cite written into the words.
        assert_eq!(
            without_fields(
                "It is in 'Team A' (handles: sessions.login-flow, accounts.Team B). Switch it in ⌘K."
            ),
            "It is in 'Team A'. Switch it in ⌘K."
        );
        // A plain comma clause is no field.
        assert_eq!(
            without_fields("You have 2 sessions, and one asks you."),
            "You have 2 sessions, and one asks you."
        );
        // Run 17: a pasted pool goes; 0.5.7 (the control run, must 19): a
        // time in the sentence's own words stays.
        assert_eq!(
            without_fields(
                "The task to sign the build is blocked since 10:26 PM today, in pool 'Release'."
            ),
            "The task to sign the build is blocked since 10:26 PM today."
        );
        assert_eq!(
            without_fields("It has been active since 3:29 PM today."),
            "It has been active since 3:29 PM today."
        );
        // 0.5.7 (rosa 5): the project after a time stays whole, no stray
        // quote.
        assert_eq!(
            without_fields(
                "It needs you since 7:09 PM today for the project \u{201c}tidewater-booking,\u{201d} which waits."
            ),
            "It needs you since 7:09 PM today for the project \u{201c}tidewater-booking,\u{201d} which waits."
        );
        // "since" before words is no field.
        assert_eq!(
            without_fields("It is quiet since you asked."),
            "It is quiet since you asked."
        );
        assert_eq!(
            without_fields(
                "This comes from the account record for Work Max (unknown_ref). It resets at 4:23 PM [timed_out]."
            ),
            "This comes from the account record for Work Max. It resets at 4:23 PM."
        );
        assert_eq!(
            without_fields("export-bookings (failed) ran twice."),
            "export-bookings (failed) ran twice."
        );
        // The final-tip bank: a tool's name before the code goes with it.
        assert_eq!(
            without_fields(
                "It is tied to 'alder-portal' (records: unknown_ref). It resets at 4 PM [world unknown_ref]."
            ),
            "It is tied to 'alder-portal'. It resets at 4 PM."
        );
        assert_eq!(
            without_fields("That read bad_args failed."),
            "That read failed."
        );
    }

    /// The final-tip bank: the protocol's JSON run on at a sentence's end
    /// comes off; a quote the words opened stays closed.
    #[test]
    fn a_json_tail_comes_off_a_sentence() {
        use super::super::fields::without_json_tail;
        assert_eq!(
            without_json_tail("An empty pool, 'No project', is not listed yet'},."),
            "An empty pool, 'No project', is not listed yet."
        );
        assert_eq!(
            without_json_tail("It resets on Friday at 4:52 PM\u{201d}}, {."),
            "It resets on Friday at 4:52 PM."
        );
        assert_eq!(
            without_json_tail("It is in \u{201c}shop\u{201d}}]"),
            "It is in \u{201c}shop\u{201d}."
        );
        assert_eq!(
            without_json_tail("It is in \u{201c}shop.\u{201d}"),
            "It is in \u{201c}shop.\u{201d}"
        );
    }

    /// Must 36 (final tip): a sentence about what Bot was given goes when
    /// an answer follows it; alone it is left to the other checks.
    #[test]
    fn talk_of_what_bot_was_given_goes_before_an_answer() {
        let refs = RefTable::default();
        assert_eq!(
            tidied(
                said(&[
                    "I don't have a direct definition for \"webhook\" from the given data.",
                    "I can only rely on what I know from my training.",
                    "A webhook is a message one server sends another when something happens.",
                ]),
                &refs,
                true,
                TODAY
            )
            .unwrap(),
            said(&["A webhook is a message one server sends another when something happens."])
        );
        assert!(!super::super::fields::speaks_of_inputs(
            "the context window of web is full."
        ));
    }

    /// v2.1 (D-186, the ablation's replies): a sentence saying back a
    /// question the step was sent goes; an answer using its words stays.
    #[test]
    fn a_question_said_back_is_left_out() {
        let asked = [
            "Does \u{201c}the stripe one\u{201d} change your answer?".to_owned(),
            "Is \u{201c}login-flow\u{201d} working, waiting on the user, stuck or done now?"
                .to_owned(),
        ];
        let asked = [
            asked[0].clone(),
            asked[1].clone(),
            "Does \u{201c}Tell you when an account has\u{2026}\u{201d} change your answer?"
                .to_owned(),
        ];
        for back in [
            "Does \u{201c}Tell you when an account has room again.",
            "Does \u{201c}the stripe one\u{201d} change my answer?",
            "Is \u{201c}login-flow\u{201d} working, waiting on you, stuck, or done now?",
        ] {
            assert!(super::super::fields::restates(back, &asked), "{back}");
        }
        for answer in [
            "login-flow is waiting on you: it asks whether to keep the old tokens.",
            "blog-rss is working now.",
            "The stripe one finished at 9:12 AM.",
        ] {
            assert!(!super::super::fields::restates(answer, &asked), "{answer}");
        }
    }

    /// 0.5.7 (D-184, the bank on af0793dc9): a sentence about Bot's own
    /// steps goes wherever it stands, the answer beside it stays; alone,
    /// the draft goes back; a record's quoted words never count.
    #[test]
    fn a_sentence_about_bot_s_own_steps_is_left_out() {
        let refs = RefTable::default();
        for step in [
            "There was an error in the arguments.",
            "The forget action was refused.",
            "The records mention two sessions.",
            "Macs may be one of the two possible references.",
            "The term \u{2018}macs\u{2019} does not appear in any of your things.",
            // P1 run 2.
            "The question was about \u{201c}codex,\u{201d} so I checked \u{201c}ChatGPT Plus.\u{201d}",
            "The phrase \u{201c}fans are going nuts\u{201d} matches a task named \u{201c}logout everywhere.\u{201d}",
            "The session \u{2018}billing-migration\u{2019} is failing due to bad arguments involving \u{2018}area\u{2019}.",
            "No sessions from project \u{2018}shop\u{2019} are currently working (records: today).",
            "The question about last month's numbers doesn't match any records.",
            "What needs you now?",
            "I read the checkout-tests session and the billing-migration session.",
        ] {
            assert_eq!(
                tidied(said(&[step, "You have 2 sessions."]), &refs, true, TODAY).unwrap(),
                said(&["You have 2 sessions."]),
                "{step}"
            );
            assert_eq!(
                tidied(said(&["You have 2 sessions.", step]), &refs, true, TODAY).unwrap(),
                said(&["You have 2 sessions."]),
                "{step}"
            );
            assert!(matches!(
                tidied(said(&[step]), &refs, true, TODAY),
                Err(Refusal::Hedge)
            ));
        }
        // P1 run: a narrated lead before the answer goes, the answer
        // stays; narrating a check, or the same sentence twice, goes.
        assert_eq!(
            tidied(
                said(&[
                    "I've read the live usage for the accounts: you have 2 sessions.",
                    "The question is about what it's doing right now.",
                    "Nothing found.",
                    "Nothing found.",
                ]),
                &refs,
                true,
                TODAY
            )
            .unwrap(),
            said(&["You have 2 sessions.", "Nothing found."])
        );
        // P4 run, must 28: Bot's looking at a record goes, what the record
        // does stays.
        assert_eq!(
            tidied(
                said(&["I\u{2019}m looking at the session \u{201c}billing-migration,\u{201d} which hit its limit, and it\u{2019}s tied to project \u{201c}shop\u{201d}."]),
                &refs,
                true,
                TODAY
            )
            .unwrap(),
            said(&["The session \u{201c}billing-migration\u{201d} hit its limit, and it\u{2019}s tied to project \u{201c}shop\u{201d}."])
        );
        // P3 run: a reason about Bot's steps goes, what it says stays.
        assert_eq!(
            tidied(
                said(&["I can't move it to Team B yet because the tool for switching accounts isn't available."]),
                &refs,
                true,
                TODAY
            )
            .unwrap(),
            said(&["I can't move it to Team B yet."])
        );
        for answer in [
            "You have 2 sessions.",
            "The session \u{201c}fix the records page\u{201d} is done.",
            "Your account record for Work Max resets at 4 PM.",
        ] {
            assert!(
                !super::super::fields::speaks_of_the_pipeline(answer),
                "{answer}"
            );
        }
    }

    /// The protocol's "the user" reads as "you" in a reply; a sentence
    /// glossing its own field goes; a name's words stay.
    #[test]
    fn a_reply_speaks_to_the_user_never_of_them() {
        assert_eq!(
            without_fields("That session is waiting on the user and needs you."),
            "That session is waiting on you and needs you."
        );
        assert_eq!(
            without_fields("This means the user has reached a usage cap for Claude."),
            "This means you have reached a usage cap for Claude."
        );
        assert_eq!(
            without_fields("The user\u{2019}s account runs low."),
            "Your account runs low."
        );
        assert_eq!(
            without_fields(
                "This is about the user's work, as it concerns the app 'Work Max' and its usage."
            ),
            ""
        );
        assert_eq!(
            without_fields("The api session asks whether to migrate the users table."),
            "The api session asks whether to migrate the users table."
        );
    }

    /// The narrow normalisers touch only what they name.
    #[test]
    fn only_a_record_count_and_an_i_know_opener_are_normalised() {
        assert_eq!(
            super::super::counted::yours("I have 5 pools.".to_owned()),
            "You have 5 pools."
        );
        assert_eq!(
            super::super::counted::yours("I have 2 open sessions.".to_owned()),
            "You have 2 open sessions."
        );
        // Not a record kind, not a number: as said.
        assert_eq!(
            super::super::counted::yours("I have 2 things to say.".to_owned()),
            "I have 2 things to say."
        );
        assert_eq!(
            super::super::counted::yours("I have no idea.".to_owned()),
            "I have no idea."
        );
        assert_eq!(
            super::super::counted::yours("I know it's 9:38 PM.".to_owned()),
            "It's 9:38 PM."
        );
        assert_eq!(
            super::super::counted::yours("I know the time is 9:53 PM on Saturday.".to_owned()),
            "The time is 9:53 PM on Saturday."
        );
        assert_eq!(
            super::super::counted::yours("I know what you mean.".to_owned()),
            "I know what you mean."
        );
    }

    /// A count of a kind is held to the rows shown of that kind.
    #[test]
    fn a_count_the_rows_dont_hold_is_sent_back() {
        use crate::features::bot::dto::BotState;
        let task = |title: &str, state: BotState| Row {
            state: Some(state),
            ..empty_row(BotRowKind::Task, title.to_owned(), title.to_owned())
        };
        let rows = vec![
            task("notes", BotState::Blocked),
            task("sign", BotState::Blocked),
            task("tag", BotState::Ready),
        ];
        assert!(!miscounted("2 tasks are blocked.", &rows));
        assert!(!miscounted("You have 3 tasks.", &rows));
        assert!(miscounted("You have 2 tasks.", &rows));
        assert!(miscounted("4 tasks are blocked.", &rows));
        // No kind named, or a kind none of the rows are: not counted.
        assert!(!miscounted("I remember 2 things.", &rows));
        assert!(!miscounted("You have 5 pools.", &rows));
    }
    use crate::features::bot::world::empty_row;

    fn named(refs: &mut RefTable, titles: &[&str]) {
        for title in titles {
            refs.issue(&empty_row(
                BotRowKind::Account,
                (*title).to_owned(),
                (*title).to_owned(),
            ));
        }
    }

    /// 0.5.6 (the coordinator's rulings, runs 24, 25, 35, 36): an
    /// announcing lead-in, unasked advice and a hedge are sent back; a
    /// sentence that only disclaims acting is left out while Bot can't
    /// act, sent back once a tool acts (0.6), and sent back when it is
    /// the whole answer. "I can't find …" is an answer.
    #[test]
    fn tone_is_sent_back_and_a_disclaimer_of_acting_left_out_while_bot_cant_act() {
        let refs = RefTable::default();
        for words in [
            "I have the following information: The API session asks whether to migrate.",
            "You may need to address these separately.",
            "Bot doesn't directly explain how reports are built.",
            "The records show 4 accounts, but the data doesn't confirm it.",
            "I can't run the migration, but the api session is waiting.",
            // Run 46: a plan narrated.
            "I'll now delegate the task to a sub-agent.",
        ] {
            assert_eq!(
                tidied(said(&["Two tasks are blocked.", words]), &refs, true, TODAY),
                Err(Refusal::Hedge),
                "{words}"
            );
        }
        // Run 45's opener about Bot's own steps is left out before its
        // colon (0.5.7, P1); the answer after it stands, with no step back.
        assert_eq!(
            tidied(
                said(&[
                    "Two tasks are blocked.",
                    "I read the records and the question: the api session asks you."
                ]),
                &refs,
                true,
                TODAY
            )
            .map(|kept| kept.into_iter().map(|(t, _)| t).collect::<Vec<_>>()),
            Ok(vec![
                "Two tasks are blocked.".to_owned(),
                "The api session asks you.".to_owned()
            ])
        );
        let disclaimer = "I cannot run the migration or resolve the blocked tasks.";
        assert_eq!(
            tidied(
                said(&["Two tasks are blocked.", disclaimer]),
                &refs,
                true,
                TODAY
            )
            .unwrap(),
            said(&["Two tasks are blocked."])
        );
        // Once a tool acts (0.6), the same sentence may be true: sent back.
        let acting = Judge {
            can_act: true,
            tone: true,
            fallback: false,
            act_asked: false,
            example_unseen: false,
        };
        assert_eq!(
            tidied(
                said(&["Two tasks are blocked.", disclaimer]),
                &refs,
                true,
                acting
            ),
            Err(Refusal::Hedge)
        );
        // Alone it is no answer.
        assert_eq!(
            tidied(said(&[disclaimer]), &refs, true, TODAY),
            Err(Refusal::Hedge)
        );
        assert!(!hedges("I can't find a session named billing."));
        // Runs 43 to 46: Bot spoke of itself as "Bot"; the name of a
        // screen ("Bot reports are …") is no self.
        assert_eq!(
            tidied(
                said(&["Bot posts a report at 9:00 AM every day."]),
                &refs,
                true,
                TODAY
            ),
            Err(Refusal::ThirdPerson)
        );
        assert!(!third_person("Bot reports are built from what changed."));
        assert!(third_person("Bot keeps this conversation short term."));
        // 0.5.7 (the 0.5.6 Nightly's memory answer): Bot's things as
        // Bot's, and the user as "the user", are third person; a record's
        // "waiting on the user" is not.
        assert!(third_person("Bot's memory includes 18 summaries."));
        assert!(third_person("I keep what the user told me."));
        assert!(!third_person("“api” is waiting on the user."));
        assert!(!third_person(
            "The api session asks: \u{201c}I drafted the migration for the users table.\u{201d}"
        ));
        assert!(!third_person("I keep what you told me."));
        // Its tools, handles and fields are never said; a quoted name is.
        assert!(internals("I read about_bot for that."));
        assert!(internals("Your session r2 is running."));
        assert!(internals("It came in (why: Home)."));
        assert!(!internals("“r2 api” is running."));
        assert!(!internals("You have 2 sessions."));
        // Run 39: a time's colon is no list's.
        let mut named_refs = RefTable::default();
        named(
            &mut named_refs,
            &["api \u{b7} started 12:26 AM", "web \u{b7} started 12:18 AM"],
        );
        assert_eq!(
            tidied(
                said(&["You have 2 sessions: api, started 12:26 AM, and web, started 12:18 AM."]),
                &named_refs,
                true,
                TODAY
            )
            .unwrap(),
            said(&["You have 2 sessions."])
        );
        // Run 37: a narrated opener is left out before its colon (0.5.7,
        // P1), the answer after it stands; a list's lead stays.
        assert_eq!(
            tidied(
                said(&["I read the records: the api session asks you."]),
                &refs,
                true,
                TODAY
            ),
            Ok(said(&["The api session asks you."]))
        );
        assert_eq!(
            without_lead_in("I found 2 blocked tasks: A and B."),
            "I found 2 blocked tasks: A and B."
        );
        // Run 39: a count in words leads a list too.
        let kept = "I remember two things: \u{201c}A\u{201d} and \u{201c}B.\u{201d}";
        assert_eq!(without_lead_in(kept), kept);
        // No offered tool acts in 0.5.6.
        assert!(
            !crate::features::ai::tools::Access::Read.acts()
                && !crate::features::ai::tools::Access::Draft.acts()
        );
    }

    /// The coordinator's ruling C: with the tone checks off (the forced
    /// last step, the first draft kept as the fallback) a lead-in, a
    /// repeated zero and a bare list stand as written; the presentation
    /// and the disclaimer rule still apply.
    #[test]
    fn with_tone_off_the_words_stand() {
        let refs = RefTable::default();
        let off = Judge {
            can_act: false,
            tone: false,
            fallback: false,
            act_asked: false,
            example_unseen: false,
        };
        let words = said(&[
            "I have the following: The api session asks you.",
            "Nothing else waits.",
            "Nothing is blocked.",
            "I cannot run the migration.",
        ]);
        assert_eq!(
            tidied(words, &refs, true, off).unwrap(),
            said(&[
                "I have the following: The api session asks you.",
                "Nothing else waits.",
                "Nothing is blocked.",
            ])
        );
    }

    /// 0.5.6 (run 26): an offer to remember is no claim of having kept
    /// anything; "I'll remember that you …" still is.
    #[test]
    fn an_offer_to_remember_is_no_claim() {
        assert!(!claims_memory_change(
            "Tell me something to keep in mind and I'll remember it."
        ));
        assert!(!claims_memory_change("If you tell me, I'll remember it."));
        // The control run, must 6: a promise to watch keeps no memory.
        assert!(!claims_memory_change("I'll keep an eye on it."));
        assert!(claims_memory_change("I'll keep that in mind."));
        assert!(claims_memory_change(
            "Got it, I'll remember that you like short answers."
        ));
    }

    /// 0.5.6 (runs 20, 22): the same zero said twice, in any words, is
    /// sent back; said once it is the answer.
    #[test]
    fn a_zero_said_twice_is_sent_back() {
        let refs = RefTable::default();
        for second in [
            "Long term, I have nothing to remember.",
            "Long term, I haven't stored anything.",
        ] {
            assert_eq!(
                tidied(
                    said(&["I have nothing in my memory yet.", second]),
                    &refs,
                    true,
                    TODAY
                ),
                Err(Refusal::Zero)
            );
        }
        assert_eq!(
            tidied(
                said(&[
                    "I have nothing in my memory yet.",
                    "Tell me something to remember, and I will."
                ]),
                &refs,
                true,
                TODAY
            )
            .unwrap()
            .len(),
            2
        );
        assert!(!says_nothing("Is there anything else?"));
    }

    /// 0.5.6 (runs 17, 18): words after a question back are sent back.
    /// Class E (must 36, "whats a webhook"): a question back with an
    /// answer after it, in its own sentence or the same one, shows the
    /// answer; a question back alone stands.
    #[test]
    fn a_question_back_with_an_answer_after_it_shows_the_answer() {
        let refs = RefTable::default();
        let ask = "I'm not sure what you mean \u{2014} can you say more?";
        let answer = "A webhook is a message one app sends another when something happens.";
        assert_eq!(
            tidied(said(&[ask, answer]), &refs, true, TODAY).unwrap(),
            said(&[answer])
        );
        assert_eq!(
            tidied(said(&[&format!("{ask} {answer}")]), &refs, true, TODAY).unwrap(),
            said(&[answer])
        );
        assert_eq!(
            tidied(said(&[ask]), &refs, true, TODAY).unwrap(),
            said(&[ask])
        );
    }

    /// The final bank (must 44): each record said with its own state is a
    /// summary, kept; the same names standing bare are still a list.
    #[test]
    fn records_said_with_their_states_are_no_list() {
        let mut refs = RefTable::default();
        named(&mut refs, &["e2e-flake", "login-flow", "retry-backoff"]);
        let summary = "Things are a bit unstable: the session \u{201c}e2e-flake\u{201d} is out of usage until 2:58 AM, the session \u{201c}login-flow\u{201d} is waiting on you, and the session \u{201c}retry-backoff\u{201d} failed.";
        assert_eq!(
            tidied(said(&[summary]), &refs, true, TODAY).unwrap(),
            said(&[summary])
        );
        assert_eq!(
            tidied(
                said(&["e2e-flake, login-flow and retry-backoff."]),
                &refs,
                true,
                TODAY
            ),
            Err(Refusal::Dump)
        );
        // The G step audit, maya 1: memories said back are no list.
        let mut kept = RefTable::default();
        for title in ["the stripe one", "I review PRs", "shop matters most"] {
            kept.issue(&empty_row(
                BotRowKind::Memory,
                title.to_owned(),
                title.to_owned(),
            ));
        }
        let told = "I keep three things: \u{201c}the stripe one\u{201d}, \u{201c}I review PRs\u{201d} and \u{201c}shop matters most\u{201d}.";
        assert_eq!(
            tidied(said(&[told]), &kept, true, TODAY).unwrap(),
            said(&[told])
        );
    }

    /// The bank (must 13, 40, rosa 2): the question said back and the old
    /// memory label echoed are narration; "can't tell you when" goes only
    /// after the same answer said a time.
    #[test]
    fn the_question_said_back_and_a_contradicted_cant_are_left_out() {
        let refs = RefTable::default();
        let state = "It is asking whether to delete the old fixtures.";
        assert_eq!(
            tidied(
                said(&[
                    "The question \u{201c}is it stuck?\u{201d} refers to the session's state.",
                    state
                ]),
                &refs,
                true,
                TODAY
            )
            .unwrap(),
            said(&[state])
        );
        let reset = "Fernleaf Pro has 0% left and resets at 7:04 AM today.";
        let untold = "I can't tell you when it will be back.";
        assert_eq!(
            tidied(said(&[reset, untold]), &refs, true, TODAY).unwrap(),
            said(&[reset])
        );
        assert!(!super::super::fields::untold_after_a_time(
            &untold.to_lowercase(),
            &[("Fernleaf Pro has no usage reading.".to_owned(), ())]
        ));
    }

    /// Presentation (runs 33, 34): a list after its lead shows as the lead,
    /// the records as linked rows; a record's pasted fields come out; a
    /// bare list with no lead is sent back.
    #[test]
    fn a_listing_shows_as_its_lead_and_a_bare_list_is_sent_back() {
        let mut refs = RefTable::default();
        named(&mut refs, &["work", "home", "lab", "spare"]);
        assert_eq!(
            tidied(
                said(&["You have 4 accounts: work, home, lab and spare."]),
                &refs,
                true,
                TODAY
            )
            .unwrap(),
            said(&["You have 4 accounts."])
        );
        assert_eq!(
            tidied(said(&["work, home and lab."]), &refs, true, TODAY),
            Err(Refusal::Dump)
        );
        // The control run, must 24: a figure beside each name is a
        // breakdown.
        let breakdown = "You pay $100.00 for work, $20.00 for home and $5.00 for lab.";
        assert_eq!(
            tidied(said(&[breakdown]), &refs, true, TODAY).unwrap(),
            said(&[breakdown])
        );
        assert_eq!(
            tidied(
                said(&[
                    "The task to sign the build is blocked since 10:26 PM today, in pool 'Release'."
                ]),
                &refs,
                true,
                TODAY
            )
            .unwrap(),
            said(&["The task to sign the build is blocked since 10:26 PM today."])
        );
        // Two named is an answer, not a list; "You have" stays the user's.
        assert_eq!(
            tidied(said(&["work and home are low."]), &refs, true, TODAY).unwrap(),
            said(&["work and home are low."])
        );
        assert_eq!(
            tidied(said(&["I have 4 accounts."]), &refs, true, TODAY).unwrap(),
            said(&["You have 4 accounts."])
        );
    }
}
