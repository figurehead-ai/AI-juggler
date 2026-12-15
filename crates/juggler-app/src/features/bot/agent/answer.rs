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

#[cfg(test)]
use super::counted::miscounted;
pub use super::counted::{count_spoken, unlisted_said};
use super::counted::{counts_said, miscounted_in, state_key, states_a_count};
pub(super) use super::disclaims::hedges;

#[path = "called.rs"]
mod called;
#[path = "held.rs"]
mod held;
#[path = "kept.rs"]
mod kept;
#[cfg(test)]
#[path = "run8_tests.rs"]
mod run8_tests;
#[path = "said_states.rs"]
mod said_states;
#[cfg(test)]
pub use super::disclaims::{denies_reach_for_test, disclaims_acting_for_test};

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
    /// AJ-E3879: the acts the answer says Bot did ([`super::did`]), read
    /// leniently by [`super::did::of`] from the arguments themselves.
    #[serde(default, rename = "did")]
    _did: serde_json::Value,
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
    /// 0.5.9 (the coordinator's ruling: a draft is never refused for its
    /// tone): nothing in it was left once its talk of Bot's own steps
    /// (a read, its arguments, an opener) was taken out.
    Hedge,
    /// 0.5.6: it said a count of a kind the rows shown under it don't
    /// hold ("2 blocked tasks" over 3 rows).
    Miscount,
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
    /// 0.5.8: a plain reply speaking only of kinds not asked about.
    OtherKind,
    /// 0.5.10 (run 8, 14 and 55): a record said to be called a name that
    /// the complete listing of its kind holds for none.
    NotCalled,
    /// 0.5.10 (run 8, 195, 133 and 184): a share used or left, or "out of
    /// usage", said of an Account AI Juggler has no usage reading for.
    NoReading,
    /// 0.5.10 (run 10, 2): no usage reading said of an Account that has
    /// one (a case twin of one that has none).
    HasReading,
    /// 0.5.9 (AJ-E3873, the maintainer's "My name is …" answered with a
    /// count of sessions): a count of records said to a turn that wasn't
    /// about them (aside by its meaning, or one that kept a memory), with
    /// nothing read.
    Unasked,
    /// 0.5.10 (run 9, 227: "You asked to remember something" over an
    /// empty memory): it said the user asked or told Bot to keep
    /// something, and Bot's memory holds nothing they told it.
    NothingTold,
    /// 0.5.10 (run 11): it pushed a setup walk the user paused or skipped.
    WalkPushed,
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
            Self::Hedge => "hedge",
            Self::OtherKind => "other_kind",
            Self::Unasked => "unasked",
            Self::NothingTold => "nothing_told",
            Self::WalkPushed => "walk_pushed",
            Self::NotCalled => "not_called",
            Self::NoReading => "no_reading",
            Self::HasReading => "has_reading",
            Self::Miscount => "miscount",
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
                "Your answer said you kept or forgot something, but nothing was kept or forgotten in this turn. If the user asked you just now to keep or forget something, call remember (or forget) with their words; otherwise leave that claim out."
            }
            Self::Miscount => {
                "Your answer's count doesn't match the records the result holds. Say the number the result gives, of the kind it gives."
            }
            Self::Hedge => {
                "Your answer only spoke of your own steps (what you read, how you read it). Answer the question itself, in a sentence or two."
            }
            Self::Acting => {
                "Your answer said you did or will do something to the user's records that no tool did in this conversation. Leave out that claim and keep the rest; what you do on your own (your reports, your memory) you may say as you were given it."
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
                "You said you can't read or don't have something you can read, or that there is none of something nothing read in this conversation showed: the lines you were given (this computer's line: its chip, memory and system; the counts; the context) are read already, so answer from them; records reads usage (usage, with an account's handle), spend, settings, status and history; about_bot reads what you remember. Read it, then answer."
            }
            Self::Language => "The user asked in German: write the whole answer in German.",
            Self::ReadFirst => {
                "You asked the user what they mean before reading anything. A thanks or a greeting gets a few words back (\u{201c}Anytime.\u{201d}), never a question. Otherwise read what you can first (what needs the user, their sessions), then answer, or ask if the reads don't settle it."
            }
            Self::AskedBack => {
                "You asked the user what they mean, but what you read bears on it: say what it shows in a sentence or two. Ask only about what it leaves open, naming the choices."
            }
            Self::ReadBack => {
                "Your answer said a figure or a label otherwise than the line you were given. Say it as the line does."
            }
            Self::OtherKind => {
                "They asked about one kind of record and your answer spoke only of other kinds. Answer about the kind they asked: from the list you were given of them, say which fits, or that none is called that."
            }
            Self::NotCalled => {
                "Your answer said a record is called that name, but the complete list you were given of that kind holds none called so. Say that none of that kind is called that, and nothing found."
            }
            Self::NoReading => {
                "Your answer gave an account a share used or left, or said it is out of usage, but AI Juggler has no usage reading for that account. Say it has no usage reading, as the room line does."
            }
            Self::HasReading => {
                "Your answer said an account has no usage reading, but the room line gives it one. Names that differ only in case are different accounts: say each one's reading as the room line does, in its exact case."
            }
            Self::Unasked => {
                "They didn't ask about their records. Reply to what they said, in a sentence or two, and say no count of their sessions, tasks or Accounts."
            }
            Self::WalkPushed => {
                "The user paused setting AI Juggler up: never bring it up or ask its next step. Answer what they asked, in a sentence or two."
            }
            Self::NothingTold => {
                "Your answer said the user asked or told you to keep something, but your memory holds nothing they told you. Say they haven't told you anything to remember yet, and that saying \u{201c}remember \u{2026}\u{201d} keeps something."
            }
        }
    }
}

/// What the check reads.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is its own fact of the turn the check reads"
)]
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
    /// 0.5.9 (the coordinator's ruling: an act is judged against the
    /// turn's tool log, never a verb list alone): a tool that acts in the
    /// user's apps ran in this turn, so an answer may say it was done.
    pub acted: bool,
    /// AJ-E3879: the turn's tool log, the calls that ran: each act the
    /// answer's `did` states is held to one of them ([`super::did`]).
    pub log: &'a [super::did::Logged],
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
    /// 0.5.9 (must 66): Bot's reports' schedule, that what Bot says of
    /// it is held to (`own_schedule`).
    pub reports: Option<&'a crate::features::ai::tools::reads::ReportSchedule>,
    /// 0.5.10 (run 9, 227): how many things the user told Bot to keep, as
    /// code read Bot's memory (`None`: not read).
    pub told: Option<u64>,
}

fn cleaned(text: &str) -> String {
    // Handles first: the JSON tail's strip would take a closing "]".
    // 0.5.10 (run 11: "“Team” [0 tasks]" went back): so would words in
    // brackets, the sentence's own, said as parentheses before it (a bare
    // mark like "[1]" is still a citation).
    let text = super::fields::worded_brackets(&super::fields::without_handles(text.trim()));
    let text = super::fields::without_json_tail(&text);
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
    let sentences: Vec<(String, Vec<String>)> = if parsed.plain {
        let text: Vec<&str> = parsed.sentences.iter().map(|s| s.text.as_str()).collect();
        super::given::sentences(&super::given::tidy(&text.join("\n")))
            .into_iter()
            .map(|s| (s, Vec::new()))
            .collect()
    } else {
        parsed
            .sentences
            .iter()
            .map(|s| (s.text.clone(), s.refs.clone()))
            .collect()
    };
    // AJ-E3879: a draft that states its acts gives each sentence the acts
    // it states on its own; one that states none, none.
    let did = super::did::of(args);
    let carried = did.as_deref().map_or_else(
        || vec![None; sentences.len()],
        |did| {
            super::did::per_sentence(did, &sentences)
                .into_iter()
                .map(Some)
                .collect()
        },
    );
    sentences
        .into_iter()
        .zip(carried)
        .map(|((text, refs), did)| {
            let mut alone = serde_json::json!({
                "sentences": [{ "text": text, "refs": refs }],
                "about_their_work": parsed.about_their_work,
                "plain": parsed.plain,
            });
            if let Some(did) = did {
                alone["did"] = if did.is_empty() {
                    serde_json::json!([{ "act": super::did::NONE, "record": super::did::NONE }])
                } else {
                    did.iter().map(super::did::Did::to_value).collect()
                };
            }
            (text, alone)
        })
        .collect()
}

/// Whether a sentence says Bot can't reach something (class E), by its
/// words or, said of Bot itself, by its meaning; never a question back,
/// nor an act's "not yet" with where the user does it.
fn denies_a_read(text: &str, sense: &super::sense::Sense<'_>) -> bool {
    use super::disclaims::{denies_reach, of_itself, then_where};
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    let not_yet = crate::features::bot::acting::not_yet(text) || then_where(&lower);
    if not_yet || sense.asks(text) == Some(super::sense::Asks::Clarify) {
        return false;
    }
    denies_reach(&lower)
        || (of_itself(&lower) && sense.refused(text) == Some(super::sense::Refused::Reach))
}

/// 0.5.9 (the coordinator's ruling: a name that isn't a record is a
/// provable fault): a name the draft quotes that nothing the step was
/// given holds (no record's title, no fact or read, not the question's
/// own words). A quote is held to its words, never its spelling.
fn quotes_the_unseen<'t>(sentences: impl Iterator<Item = &'t str>, cx: &CheckCx<'_>) -> bool {
    use super::given::lowered_words;
    let quotes: Vec<String> = sentences
        .flat_map(crate::features::bot::check::quoted)
        .map(|q| lowered_words(crate::features::bot::check::name_quoted(&q)))
        .filter(|q| q.trim().chars().count() >= 3)
        .collect();
    if quotes.is_empty() {
        return false;
    }
    let known = [cx.given, cx.read, cx.question]
        .iter()
        .map(|text| lowered_words(text))
        .chain(cx.refs.rows().map(|row| lowered_words(&row.title)))
        .collect::<Vec<_>>();
    quotes
        .iter()
        .any(|q| !known.iter().any(|text| text.contains(q.as_str())))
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
            // 0.5.9 (the coordinator's ruling: a number with no source is a
            // provable fault): a sentence with no handle is held too.
            if super::given::ungrounded(&text, cx.given, cx.question, cx.names).is_some() {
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
    let raw = args;
    let args: AnswerArgs = serde_json::from_value(args.clone()).map_err(|_| Refusal::Shape)?;
    // 0.5.9 (the coordinator's ruling, rows 65 and 30): the provable
    // faults first, before any other check. A memory kept or forgotten
    // that no `remember` or `forget` drafted in this turn (the turn's own
    // tool log) goes back first, so the redraft is told to keep it.
    // Each sentence on its own (run 9, 275: a plain reply is one text,
    // and an offer in one sentence excused a claim in another).
    if !cx.memory_drafted
        && args
            .sentences
            .iter()
            .flat_map(|s| super::given::sentences(&s.text))
            .any(|s| claims_memory_change(&s))
    {
        return Err(Refusal::Unkept);
    }
    // 0.5.10 (run 9, 227: "You asked to remember something" with nothing
    // told): a claim that the user asked or told Bot to keep something,
    // held to Bot's memory as code read it.
    if cx.told == Some(0)
        && !cx.memory_drafted
        && args.sentences.iter().any(|s| kept::claims_told(&s.text))
    {
        return Err(Refusal::NothingTold);
    }
    let (mut sentences, named) = drafted(&args, cx)?;
    if !cx.asked.is_empty() {
        let before = sentences.len();
        sentences.retain(|(t, _)| !super::fields::restates(t, cx.asked));
        if sentences.is_empty() && before > 0 {
            return Err(Refusal::Internals);
        }
    }
    // AJ-E3879: every act the answer states (its `did`, the model's own
    // structured claim, in any language) is held to the turn's tool log:
    // the same act on the same record. One no call backs is a claimed
    // act; a memory kept or forgotten that no call kept goes back to call
    // the tool. Bot saying what it does on its own ("I post a report at
    // 9:00 AM") states no act in this turn, and is held as any fact is
    // (`own_schedule`, below). A reply that states none (a native
    // engine's plain reply) is read as 0.5.9 read it: a claimed act
    // (`acting::claimed_act`) with no tool that acts behind it in this
    // turn's log, and no remember or forget Bot drafted (must 65: "I'll
    // call you Rosa from now on").
    match super::did::of(raw) {
        Some(did) => {
            if let Some(claimed) = super::did::unbacked(&did, cx.log) {
                return Err(if claimed.is_memory() {
                    Refusal::Unkept
                } else {
                    Refusal::Acting
                });
            }
            // 0.5.10 (run 12, the coordinator's rules 138 and 139): an
            // answer stating no act that still says Bot is now filtering
            // or focusing, or made a record, is held as a plain reply's
            // claim is: a call of this turn backs it, or it goes back.
            if did.iter().all(super::did::Did::is_none)
                && super::did::standing_unbacked(sentences.iter().map(|(t, _)| t.as_str()), cx.log)
            {
                return Err(Refusal::Acting);
            }
        }
        // 0.5.10 (run 9, 275): each claimed act matched to a call of this
        // turn (one that acts, or a draft on what the sentence names),
        // never excused by some other call having run.
        None if sentences.iter().any(|(t, _)| {
            crate::features::bot::acting::claimed_act(t).is_some()
                && !super::did::backs_plain(t, cx.log)
        }) || super::did::standing_unbacked(
            sentences.iter().map(|(t, _)| t.as_str()),
            cx.log,
        ) =>
        {
            return Err(Refusal::Acting);
        }
        None => {}
    }
    if sentences.iter().any(|(t, _)| internals(t)) {
        return Err(Refusal::Internals);
    }
    // 0.5.9 (must 66, the coordinator's condition (b)): a sentence about
    // Bot's own reports says the days, times and number a day the
    // Bot-reports node holds ("I don't create reports on weekends
    // anymore" of an every-day schedule is a fact said wrong).
    if let Some(schedule) = cx.reports
        && sentences
            .iter()
            .any(|(t, _)| super::own_schedule::contradicts(t, schedule))
    {
        return Err(Refusal::Fact);
    }
    // 0.5.10 (AJ-E3888, must 68 and 69 on the real model): a report of
    // Bot's said as gone out or held back against its records ("the report
    // was posted at 4:53 PM" of one that didn't go out, a 7:40 report
    // "held back" that Bot never wrote), and "I can't change how often I
    // report" with no word of how, when the node says by telling Bot.
    if let Some(schedule) = cx.reports {
        let texts: Vec<&str> = sentences.iter().map(|(t, _)| t.as_str()).collect();
        if texts
            .iter()
            .any(|t| super::own_schedule::misstates_written(t, &schedule.written))
            || super::own_schedule::denies_change(&texts)
        {
            return Err(Refusal::Fact);
        }
    }
    if quotes_the_unseen(sentences.iter().map(|(t, _)| t.as_str()), cx) {
        return Err(Refusal::Ungrounded);
    }
    // 0.5.10 (run 8, 10): when a record changed, said of records that
    // keep no time of change.
    if sentences.iter().any(|(t, cites)| {
        let handles: Vec<String> = cites
            .iter()
            .filter_map(|h| row_handle(cx.refs, h))
            .collect();
        said_states::untimed_change(t, &handles, cx.refs)
    }) {
        return Err(Refusal::Fact);
    }
    // 0.5.10 (run 8, 14 and 55): "the app called “web”" when every App
    // was listed and none is.
    let all_said: Vec<&str> = sentences.iter().map(|(t, _)| t.as_str()).collect();
    if sentences
        .iter()
        .any(|(t, _)| called::uncalled(t, cx.given).is_some())
        || called::asked_uncalled(cx.question, &all_said.join(" "), cx.given).is_some()
    {
        return Err(Refusal::NotCalled);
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
        Some(super::room::Wrong::NoReading(_)) => return Err(Refusal::NoReading),
        Some(super::room::Wrong::HasReading(_)) => return Err(Refusal::HasReading),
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
    // 0.5.10 (run 10): a none, or a record not kept, that our own lines
    // hold ("no reminders" over a listing of 0) is a fact, not unread.
    let unheld: Vec<(String, Vec<String>)> = sentences
        .iter()
        .filter(|(t, _)| !held::by_our_lines(t, cx.given))
        .cloned()
        .collect();
    if super::counted::none_unread(&unheld, cx) {
        return Err(Refusal::Unread);
    }
    // Class E (must 31, 32, 35, 9): Bot saying it can't read what its
    // reads read ("I don't have access to that information") goes back
    // once to read it, its tools kept. A relevance send-back (the tone
    // checks only): the fallback keeps the draft as written, so no answer
    // is lost to it. Never a disclaimer of an act (row 46).
    // A turn whose own tool did what was asked (a name kept: must 65 on
    // the real engine, "I can't proceed further as the name was already
    // remembered") denies no read.
    if judge.tone
        && !cx.acted
        && !cx.memory_drafted
        && unheld.iter().any(|(t, _)| denies_a_read(t, cx.sense))
    {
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
    // 0.5.9 (the coordinator's ruling, rows 212 and 219): a list or a
    // which answer is never refused for its length; only an empty one is
    // no answer.
    if sentences.is_empty() {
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
    // 0.5.10: once code's lines are in, nothing is said twice.
    crate::features::bot::repeats::without_repeats(&mut sentences);
    let all: String = sentences
        .iter()
        .map(|(t, _)| t.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    // 0.5.8: a draft in the wrong language is never shown, the fallback's
    // sentences included (0.5.9 keeps that: the reader can't read it).
    if (cx.judge.tone || cx.judge.fallback)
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
    // 0.5.10 (run 11): a paused or skipped walk is never pushed again.
    let stepped = cx
        .log
        .iter()
        .any(|l| l.tool == "draft" && l.args.contains("setup"));
    let pushes = |t: &str| crate::features::bot::setup::pushes_paused_walk(t, cx.given, stepped);
    if pushes(&all) || sentences.iter().any(|(t, _)| pushes(t)) {
        return Err(Refusal::WalkPushed);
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
        // 0.5.10 (run 8, 202): a reply naming no record that counts those
        // of a kind in a state is held to the rows its complete listing
        // gave (a count scoped by a record it names is left as before).
        let mut held = rows.clone();
        if rows.is_empty() {
            for kind in super::counted::stated_kinds(&all) {
                if !held.iter().any(|r| r.kind == kind) {
                    held.extend(super::counted::listed_rows(cx.given, cx.refs, kind));
                }
            }
        }
        if miscounted_in(&all, &held, cx.given, cx.counts) {
            return Err(Refusal::Miscount);
        }
        rows.truncate(LISTED_MAX);
    }
    // 0.5.9 (AJ-E3873): a greeting, a thanks or a name is answered as
    // what it is. The model decides whether to read; with nothing read, a
    // count of records said to it goes back once (a tone check).
    if cx.judge.tone
        && (cx.judge.aside || cx.memory_drafted)
        && cx.nothing_read
        && parts.iter().any(|p| states_a_count(&p.text))
    {
        return Err(Refusal::Unasked);
    }
    let general = rows.is_empty();
    if args.plain {
        // 0.5.6 (north star §5): a plain reply was held to what the step
        // was given (its numbers and names, above); the route-era checks
        // (asked kinds, a sentence per record's facts) don't apply. It is
        // still Bot's plain words (no link, no markup, no echo of what the
        // guard removed) and says the facts of now as they are.
        if cx.judge.tone
            && !super::asked::cites_asked(&rows, cx.question)
            && super::asked::speaks_of_other_kinds(&parts, cx.question)
        {
            return Err(Refusal::OtherKind);
        }
        // 0.5.10 (run 8, 218): a state said of the records the reply names
        // is one they, or the records in them, hold.
        if said_states::unheld(&sentences, cx.refs).is_some() {
            return Err(Refusal::Check("state"));
        }
        for part in &parts {
            if !plain_words(&part.text, cx.removed) {
                return Err(Refusal::Check("general"));
            }
            let own = environment::without_read_times(&part.text, cx.read);
            if environment::states_a_fact(&own)
                && !environment::quotes_read(&part.text, cx.read)
                && environment::check(&own, cx.env, cx.question, &Also::default()).is_err()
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
    // "Say “remember …” and I'll keep it." (Bot's own line) offers too.
    let offer = lower.contains("tell me")
        || lower.starts_with("if ")
        || lower.contains(" if you")
        || lower.starts_with("say ")
        || lower.starts_with("when you")
        || lower.contains(" when you ask");
    // "I'll keep an eye on it" promises to watch: an act, judged as one.
    // 0.5.10 (run 9, 275): "I've also noted …" is read by its grammar.
    !offer
        && !crate::features::bot::acting::keeps_watch(&lower)
        && (SAID.iter().any(|said| lower.contains(said))
            || crate::features::bot::acting::claimed_keep(text))
}

/// Bot's plain words: no link, no markup, no echo of what the guard
/// removed.
fn plain_words(text: &str, removed: &[String]) -> bool {
    general::plain(text, removed) && !crate::features::bot::check::echoes(text, removed)
}

/// The most rows a list answer shows under its lead sentence.
pub(super) const LISTED_MAX: usize = 8;

/// 0.5.7: AI Juggler's own words a reply must never say: its tools, a
/// handle, a field (outside a quoted record name).
fn internals(text: &str) -> bool {
    // 0.5.10 (the gate's "flurble wibbit quantum toaster?" on Apple's
    // model: the answer was the `unknown_ref` error's own words, "that
    // argument isn't a handle given in this conversation or a record's
    // exact name"): a tool's error, said back, is internals too.
    const WORDS: [&str; 16] = [
        "unknown_ref",
        "bad_args",
        "isn't a handle",
        "a record's exact name",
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
        || tool_labels(&lower) >= 2
        || lower
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '@'))
            .any(|w| {
                w.len() >= 2
                    && (w.starts_with('r') || w.starts_with('@'))
                    && w[1..].chars().all(|c| c.is_ascii_digit())
            })
}

/// 0.5.10 (case 68, Apple's model: "I can draft a reminder to you to set
/// it: What: Report setting, Ref: Reports, Words: “less often”, When:
/// Now, Slot: length"): how many of the draft tool's argument names
/// `lower` (lower case, quotes out) sets out as labels, a word ending in
/// a colon. One alone ("When: tomorrow") is plain words.
fn tool_labels(lower: &str) -> usize {
    crate::features::bot::tools::fixed::DRAFT_FIELDS
        .iter()
        .filter(|field| {
            lower.match_indices(&format!("{field}:")).any(|(at, _)| {
                lower[..at]
                    .chars()
                    .next_back()
                    .is_none_or(|c| !c.is_alphanumeric())
            })
        })
        .count()
}

use super::fields::{without_a_narrated_lead, without_fields, without_opener};
use super::sense::CLARIFY;

/// What the Check step judges a reply's words by.
#[derive(Clone, Copy, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each switch is its own fact the check reads"
)]
pub struct Judge {
    /// Whether the relevance send-backs run (a question back before any
    /// read, the answer's language, a count said to small talk, other
    /// kinds than asked): once, on a first draft; off on the forced last
    /// step and in the fallback, where only a provable fault drops a
    /// sentence (0.5.9, the coordinator's ruling).
    pub tone: bool,
    /// The first draft shown after a failed send-back: a narrated opener
    /// is left out (the coordinator's ruling, runs 39 and 40).
    pub fallback: bool,
    /// 0.5.7 (the coordinator, must 38): the user asked Bot to do
    /// something (not how to) and the context gave what they can do for
    /// it (the read-back of that line).
    pub act_asked: bool,
    /// 0.5.9 (AJ-E3873): the turn isn't about the user's work by its
    /// meaning (`Run::card_aside`).
    pub aside: bool,
}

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

/// The Check step's reading of the reply's words (north star §2.6).
///
/// 0.5.9 (the coordinator's ruling, the misses audit's 212, 219 and 220,
/// the complaints' 46 and 65): the words are **never refused for their
/// tone, a list, a hedge or a disclaimer**, and **never cut inside a
/// sentence**. Whole sentences are kept, or left out when they only talk
/// of Bot's own steps (a read, its arguments, what it was given, an
/// opener announcing what follows, the same sentence twice, a question
/// back with an answer after it); a lead-in or a trailing source ("as
/// shown in the records") is taken off a sentence that says something
/// besides. A disclaimer is kept: on a can or does question it is the
/// answer ("No, AI Juggler never switches for you."). With nothing left
/// but that talk, the draft goes back ([`Refusal::Hedge`]). `plain`: the
/// draft was a plain reply (its cites code's).
pub(super) fn tidied_with(
    sentences: Vec<(String, Vec<String>)>,
    refs: &RefTable,
    plain: bool,
    judge: Judge,
    sense: &super::sense::Sense<'_>,
) -> Result<Vec<(String, Vec<String>)>, Refusal> {
    let _ = plain;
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
        // 0.5.9 (the misses audit, 220: "The pool “Release” has the most
        // tasks among the 5 pools, as shown in the records." went back as
        // a hedge): where it was read from comes off; the answer stays.
        if let Some(said) = super::mend::without_a_pipeline_source(&text) {
            text = said;
        }
        // 0.5.7 (P1 run, must 37: "Nothing found. Nothing found."): the
        // same sentence twice is said once.
        let once = text.trim().to_lowercase();
        if !once.is_empty() && said.contains(&once) {
            continue;
        }
        said.push(once);
        // 0.5.7 (the control run, must 24 and 6): a reach denial or a
        // hedge leading what follows ("I can't directly access the
        // spending records, but here's what I read: …") is a lead-in, off
        // in code. A disclaimer of an act is never one: on a can or does
        // question it is the answer (0.5.9, row 46), and it stays whole.
        if let Some(rest) = super::fields::after_a_disclaimer_lead(&text) {
            text = rest;
        }
        // 0.5.7 (the control run, must 24): an opener is left out in code
        // on every draft, its label kept when it names what follows
        // ("Your usage this month:"). With the tone checks off the words
        // stand (ruling C).
        if at == 0 && judge.fallback {
            text = without_opener(&text);
        } else if at == 0 && judge.tone {
            text = without_a_narrated_lead(&text);
        }
        // 0.5.7 (class E, must 36): a question back with an answer after
        // it in the same sentence: the answer stands.
        let lower = text.to_lowercase();
        if let Some(at_ask) = lower.find(CLARIFY) {
            let rest = text.get(at_ask + CLARIFY.len()..).unwrap_or("").trim();
            if !rest.is_empty() {
                text = rest.to_owned();
            } else if at < last {
                continue;
            }
        }
        // 0.5.7 ship bar (must 36): a sentence about what Bot was given,
        // before an answer, is the pipeline's talk; the answer stands.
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
        // 0.5.7 (must 44): an answer's last sentence handing the turn back
        // (what to do next, anything else) is left out; the answer before
        // it stands.
        if at == last && !kept.is_empty() && sense.asks(&text) == Some(super::sense::Asks::Next) {
            continue;
        }
        // 0.5.7 (D-184): a sentence about Bot's own steps (a refused read,
        // its arguments, "the records mention") is never the user's
        // answer; with nothing else left the draft goes back.
        if super::fields::speaks_of_the_pipeline(&text) {
            let Some(result) = super::fields::result_after_a_read(&text) else {
                dropped = true;
                continue;
            };
            text = result;
        }
        // 0.5.10 (run 12): a fragment that starts inside a quote ("No
        // reports before 9.” This means …") was cut from a sentence; it
        // never shows.
        if super::fields::starts_mid_quote(&text) {
            dropped = true;
            continue;
        }
        let text = spelled_as_cited(&text, &cites, refs);
        kept.push((super::counted::yours(text), cites));
    }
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
        tone: true,
        fallback: false,
        act_asked: false,
        aside: false,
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

    /// 0.5.9 (the coordinator's ruling: never cut inside a sentence; the
    /// misses audit's 228, "… is the one named as it is …"): a row's
    /// label pasted with its state stays whole.
    #[test]
    fn a_pasted_row_label_stays_whole() {
        let mut refs = RefTable::default();
        for title in ["api \u{b7} started 12:34 AM", "web \u{b7} started 12:26 AM"] {
            refs.issue(&empty_row(
                BotRowKind::Session,
                title.to_owned(),
                title.to_owned(),
            ));
        }
        for whole in [
            "You have 2 sessions: \"api \u{b7} started 12:34 AM\" \u{2014} asks you.",
            "The other one, \u{201c}web \u{b7} started 12:26 AM\u{201d}, is working.",
        ] {
            assert_eq!(
                tidied(said(&[whole]), &refs, true, TODAY).unwrap(),
                said(&[whole]),
                "{whole}"
            );
        }
    }

    /// The coordinator's opener ruling (runs 39 and 40) and list guard
    /// (run 38): the first draft shown after a failed send-back leaves out
    /// a narrated opener; a list goes only where every item is a row shown
    /// under the answer, and the needs answer stays whole otherwise.
    /// The coordinator, must 38: asked to act, a disclaimer with neither
    /// "yet" nor where goes back for both, never to be dropped; said with
    /// both it stands. Asked how, or asked whether, is no order.
    #[test]
    fn asked_to_act_a_disclaimer_is_kept() {
        let refs = RefTable::default();
        let asked = Judge {
            act_asked: true,
            ..TODAY
        };
        // 0.5.9 (the coordinator's ruling): never refused for its words.
        for draft in [
            "I can't directly move the login to Team B, but Team B has room.",
            "I can't move it for you yet; open the session's menu and choose Switch account.",
        ] {
            assert_eq!(
                tidied(said(&[draft]), &refs, true, asked).unwrap(),
                said(&[draft])
            );
        }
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

    /// 0.5.9 (the coordinator's ruling): the instructions' act example
    /// said for another question is no provable fault; its words stand
    /// (the prompt, not the check, steers it).
    #[test]
    fn the_instructions_example_is_never_refused_for_its_words() {
        let refs = RefTable::default();
        let copied = "I can't stop sessions yet: Stop this session, in its menu.";
        let asked = Judge {
            act_asked: true,
            ..TODAY
        };
        assert_eq!(
            tidied(said(&[copied]), &refs, true, asked).unwrap(),
            said(&[copied])
        );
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
            tone: false,
            fallback: true,
            ..TODAY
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
                // 0.5.9: a list stays whole.
                "Two tasks are blocked: \u{201c}Sign the build\u{201d} and \u{201c}Write the release notes.\u{201d}",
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
            assert_eq!(
                super::super::fields::after_a_disclaimer_lead(draft).as_deref(),
                kept,
                "{draft}"
            );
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

    /// 0.5.9 (the coordinator's ruling, rows 46 and 65): a lead-in,
    /// unasked advice, a hedge and a disclaimer are kept, never sent back;
    /// a disclaimer alone is the answer to a can or does question. Talk
    /// of Bot's own steps still goes, and Bot's internals are never said.
    #[test]
    fn tone_and_disclaimers_are_kept_whole() {
        let refs = RefTable::default();
        for words in [
            "You may need to address these separately.",
            "Bot doesn't directly explain how reports are built.",
            "I can't run the migration, but the api session is waiting.",
            "I'll now delegate the task to a sub-agent.",
            "Bot posts a report at 9:00 AM every day.",
        ] {
            assert_eq!(
                tidied(said(&["Two tasks are blocked.", words]), &refs, true, TODAY).unwrap(),
                said(&["Two tasks are blocked.", words]),
                "{words}"
            );
        }
        // Run 45's opener about Bot's own steps is left out before its
        // colon (0.5.7, P1); the answer after it stands.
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
            said(&["Two tasks are blocked.", disclaimer])
        );
        assert_eq!(
            tidied(said(&[disclaimer]), &refs, true, TODAY).unwrap(),
            said(&[disclaimer])
        );
        assert!(!hedges("I can't find a session named billing."));
        // Its tools, handles and fields are never said; a quoted name is.
        assert!(internals("I read about_bot for that."));
        assert!(internals("Your session r2 is running."));
        assert!(internals("It came in (why: Home)."));
        assert!(!internals("“r2 api” is running."));
        assert!(!internals("You have 2 sessions."));
        // 0.5.10: a tool's error said back, as Apple's model did.
        assert!(internals(
            "that argument isn't a handle given in this conversation or a record's exact name"
        ));
        assert!(internals(
            "use a handle a result gave or a record's exact name, or leave it blank"
        ));
        assert!(!internals("I couldn't find a record with that name."));
        // Case 68: the draft tool's call set out as labels.
        assert!(internals(
            "I can draft a reminder to you to set it: What: Report setting, Ref: Reports, Words: \u{201c}less often\u{201d}, When: Now, Slot: length, Options: detailed, normal, short."
        ));
        assert!(!internals("When: tomorrow at 9, as you asked."));
        assert!(!internals("Somewhat: fine. Whenever: later."));
        // Run 39: a time's colon is no list's; the list stays whole.
        let mut named_refs = RefTable::default();
        named(
            &mut named_refs,
            &["api \u{b7} started 12:26 AM", "web \u{b7} started 12:18 AM"],
        );
        let listed = "You have 2 sessions: api, started 12:26 AM, and web, started 12:18 AM.";
        assert_eq!(
            tidied(said(&[listed]), &named_refs, true, TODAY).unwrap(),
            said(&[listed])
        );
        // Run 37: a narrated opener is left out before its colon (0.5.7,
        // P1), the answer after it stands.
        assert_eq!(
            tidied(
                said(&["I read the records: the api session asks you."]),
                &refs,
                true,
                TODAY
            ),
            Ok(said(&["The api session asks you."]))
        );
        // No offered tool acts in 0.5.9.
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
            tone: false,
            ..TODAY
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
                "I cannot run the migration.",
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

    /// 0.5.9 (the coordinator's ruling): the same zero said twice in other
    /// words is tone, never refused; both stand.
    #[test]
    fn a_zero_said_twice_is_kept() {
        let refs = RefTable::default();
        let words = said(&[
            "I have nothing in my memory yet.",
            "Long term, I haven't stored anything.",
        ]);
        assert_eq!(tidied(words.clone(), &refs, true, TODAY).unwrap(), words);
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
            )
            .unwrap(),
            said(&["e2e-flake, login-flow and retry-backoff."])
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

    /// 0.5.9 (the coordinator's ruling, the misses audit's 212 and 219):
    /// a listing stays whole, its names cited as rows, and a bare list is
    /// an answer; a record's pasted fields still come out.
    #[test]
    fn a_listing_stays_whole() {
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
            said(&["You have 4 accounts: work, home, lab and spare."])
        );
        assert_eq!(
            tidied(said(&["work, home and lab."]), &refs, true, TODAY).unwrap(),
            said(&["work, home and lab."])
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
