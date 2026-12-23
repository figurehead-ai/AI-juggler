//! ADR-0040 §2.6: the final answer, checked by the existing guard before
//! it is shown. A sentence that cites records goes through
//! [`written::decide_parts`] over the rows its handles name, as the tools
//! returned them (or [`usage::check`](crate::features::bot::usage::check)
//! when every row it cites is one `account_usage` decided on); a sentence
//! citing none goes through the general route's checks
//! ([`general::guard`], [`general::plain`]); every sentence stating a
//! time, a memory size or a share is checked by [`environment::check`]
//! against the facts this run read. An answer saying a count the `count`
//! tool made is checked against that count
//! ([`count::check`](crate::features::bot::count::check), 0.5.5 J16). A
//! handle the run never issued fails the whole answer.

use serde::Deserialize;

use crate::features::ai::tools::{RefTable, Row};
use crate::features::bot::abilities;
#[cfg(test)]
use crate::features::bot::count;
use crate::features::bot::dto::{BotRowKind, BotWrittenPart};
use crate::features::bot::environment::{self, Also, Environment};
use crate::features::bot::general;
use crate::features::bot::usage::Verdict;
use crate::features::bot::written::{self, Decided};

pub use super::counted::count_spoken;
#[cfg(test)]
use super::counted::miscounted;
use super::counted::{counts_said, miscounted_in, state_key, states_a_count};
pub(super) use super::disclaims::hedges;

#[path = "called.rs"]
mod called;
#[path = "held.rs"]
mod held;
#[path = "kept.rs"]
pub(super) mod kept;
use kept::claims_memory_change;
#[path = "routed.rs"]
mod routed;
#[cfg(test)]
#[path = "run8_tests.rs"]
mod run8_tests;
use routed::{by_count, by_usage};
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
    /// The coordinator's usage claims (2026-12-23): an Account's state said
    /// against its record ("is out of usage" with 40% left, "has usage
    /// left" at its limit; `super::usage_said`).
    UsageState,
    /// 0.5.7 (class E: "I can't directly read the cost", "I don't have
    /// access to that information" of what `records` reads): Bot said it
    /// can't read or reach something.
    Unread,
    /// 0.5.11 (the gate, must 52 and 53: "I cannot directly open the
    /// account"): it said it can't open a record while the context says
    /// the row under the answer opens it.
    Opens,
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
    /// about them (one that kept a memory: what the run did, never its
    /// words), with nothing read.
    Unasked,
    /// 0.5.10 (run 9, 227: "You asked to remember something" over an
    /// empty memory): it said the user asked or told Bot to keep
    /// something, and Bot's memory holds nothing they told it.
    NothingTold,
    /// 0.5.11 (the reviewers: "I've worked on 24 projects this week"): it
    /// said the user's own acts as Bot's.
    UsersActs,
    /// 0.5.10 (run 11): it pushed a setup walk the user paused or skipped.
    WalkPushed,
    /// 0.5.11 (the maintainer: a ~130-word paragraph of facts joined by
    /// "; "): an answer that cites no record runs on ([`runs_on`]). Sent
    /// back once to be reshaped; the redraft ships as it is.
    RunOn,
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
            Self::Unasked => "unasked",
            Self::NothingTold => "nothing_told",
            Self::UsersActs => "users_acts",
            Self::WalkPushed => "walk_pushed",
            Self::RunOn => "run_on",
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
            Self::UsageState => "usage_state",
            Self::Unread => "unread",
            Self::Opens => "opens",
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
            Self::RunOn => {
                "Your answer was hard to read: a long sentence, or facts strung together with \u{201c};\u{201d}. Write the same facts again: the answer to the question first, in one short sentence, then at most three short sentences, one fact each."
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
                "Your answer named AI Juggler's internals (a tool, a handle, a field or a state's code). Say it in plain words: a state as the record's own line says it."
            }
            Self::Room => {
                "Your answer said an account has room while 90% or more of its window is used. Say how much is left and when it resets, and which account the room list in <context> puts first."
            }
            Self::OtherAccount => {
                "The question names an account; your answer spoke of another one. Answer about the account the question names."
            }
            Self::UsageState => {
                "Your answer said an account is out of usage, or has usage left, while its record says otherwise: say its state as the record gives it."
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
            Self::Opens => {
                "You said you can't open it, but the record's row goes under your answer and one click on that row opens its page. Name the record in your answer and say its row opens it."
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
                "Your answer said the user told, mentioned or asked you to keep something, but your memory holds nothing they told you (0 things told). Say they haven't told you anything yet, and that saying \u{201c}remember \u{2026}\u{201d} keeps something; what you noticed you may say as noticed."
            }
            Self::UsersActs => {
                "Your answer said the user's own acts as yours (\u{201c}I've \u{2026}\u{201d}): the user did them, and you noticed them. Say them as the user's (\u{201c}You \u{2026}\u{201d}), everything else kept."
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
    /// A tool call of this turn was refused or failed (the kept-checks
    /// ruling: talk of a refusal stays refused only when the run had none).
    pub refused_call: bool,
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
    /// 0.5.8: the Accounts' count the step's card gave: a bare account
    /// total is read back only against it.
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
    /// Bot v3 §3.6: a chat turn's draft, judged next in two tiers
    /// ([`super::judged`]): the checks the tiers read are left to them
    /// (a memory or act claimed, things told, the user's acts as Bot's,
    /// internals, a name or figure nothing holds, a read or an open
    /// denied, a figure read back wrong, a question back). Off: every
    /// other run, which reads them here as before.
    pub tiers: bool,
}

/// `text` without a list mark before it ("- ", "* ", "• "): 0.5.11 (the
/// persona bank's real run: a fact line copied from the context kept its
/// "- ", and the window, which lists the sentences after the first,
/// showed two marks). The window lays the sentences out itself.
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

/// The lines of `read` that name every record `handles` cite, by its
/// quoted name: what was read of those records themselves (a time on
/// another record's line is no fact of theirs).
fn lines_naming(read: &str, handles: &[String], refs: &RefTable) -> String {
    let names: Vec<String> = handles
        .iter()
        .filter_map(|h| refs.row(h))
        .map(|row| format!("\u{201c}{}\u{201d}", row.title))
        .collect();
    if names.is_empty() {
        return String::new();
    }
    read.lines()
        .filter(|line| names.iter().all(|name| line.contains(name.as_str())))
        .collect::<Vec<_>>()
        .join("\n")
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
            .map(|s| (super::given::without_mark(&s).to_owned(), Vec::new()))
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
        let split: Vec<String> = super::given::sentences(&text)
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect();
        // 0.5.11 (D-200, the reviewers' q5): every sentence the model
        // wrote is kept, never cut to a count.
        let text = split.join(" ");
        if !cx.tiers && super::given::ungrounded(&text, cx.given, cx.question, cx.names).is_some() {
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
            if !cx.tiers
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
            if !cx.tiers
                && kept.len() < hints.len()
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
            // Kept in front of the tiers (§2.6; `in_front`'s list).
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
/// arguments, then the old checks a complaint test covers, kept in front
/// of the tiers as refusals ([`super::in_front`]; last, so a check of its
/// own says why first).
///
/// # Errors
///
/// The first [`Refusal`].
pub fn check(args: &serde_json::Value, cx: &CheckCx<'_>) -> Result<Checked, Refusal> {
    match check_noted(args, cx)? {
        (checked, None) => Ok(checked),
        // A run with no notes (not a chat turn) refuses what a turn notes.
        (_, Some(_)) => Err(Refusal::Hedge),
    }
}

/// A kept check's note (the reviewer's kept-checks ruling, 2026-12-23):
/// the sentence and what is wrong with it. The draft goes back with it
/// once; a redraft that repeats it ships as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrontNote {
    /// The sentence, as the draft wrote it.
    pub sentence: String,
    /// What is wrong with it, and what to do.
    pub why: String,
}

impl FrontNote {
    /// The note as the model is told it.
    #[must_use]
    pub fn told(&self) -> String {
        format!("\u{201c}{}\u{201d}: {}.", self.sentence, self.why)
    }
}

/// [`check`], a kept check's note returned beside the checked draft
/// rather than refusing it (a chat turn's tiers send it back with it).
///
/// # Errors
///
/// The [`Refusal`] of the first check the draft fails.
pub fn check_noted(
    args: &serde_json::Value,
    cx: &CheckCx<'_>,
) -> Result<(Checked, Option<FrontNote>), Refusal> {
    let moved = cites_follow_names(args, cx);
    let args = moved.as_ref().unwrap_or(args);
    let checked = checked(args, cx)?;
    let mut noted = None;
    if cx.judge.tone {
        let texts: Vec<String> = checked
            .parts
            .iter()
            .flat_map(|p| super::given::sentences(&p.text))
            .collect();
        let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
        match super::in_front::read_in(&texts, cx.sense.lang(), cx.refused_call, cx.given) {
            Some(super::in_front::Front::Refuse(refusal)) => return Err(refusal),
            Some(super::in_front::Front::Note(note)) => noted = Some(note),
            None => {}
        }
    }
    if noted.is_none() && cx.tiers {
        noted = other_account_unshown(&checked, cx);
    }
    Ok((checked, noted))
}

/// The reviewer's rows ruling (2026-12-23): the words name the record, so
/// the link follows the words. A sentence that names, in quotes, exactly
/// one record of a kind while citing another record of that kind it
/// doesn't name cites the one it names: the row shown and every check
/// after this read the named record, never the cited one (`cite_moved` in
/// Bot debug log). A quoted name that fits no record of the kind, or
/// several, drops that cite (no link). A sentence naming the cited record
/// too ("“work” is out, so use “team”") keeps its cites. `None`: nothing
/// moved.
fn cites_follow_names(args: &serde_json::Value, cx: &CheckCx<'_>) -> Option<serde_json::Value> {
    let mut args = args.clone();
    let mut moved = false;
    let records: Vec<&Row> = cx.refs.rows().chain(cx.accounts.iter()).collect();
    let sentences = args.get_mut("sentences")?.as_array_mut()?;
    for sentence in sentences.iter_mut() {
        let Some(text) = sentence.get("text").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let text = text.to_owned();
        let (quoted, _) = crate::features::bot::check::split_quotes(&text);
        if quoted.is_empty() {
            continue;
        }
        let Some(cites) = sentence
            .get_mut("refs")
            .and_then(serde_json::Value::as_array_mut)
        else {
            continue;
        };
        // The reviewer's code review, point 4 ("“work” has the most left"
        // citing work and team): a cite moves only when the record named
        // isn't cited already.
        let cited_ids: Vec<String> = cites
            .iter()
            .filter_map(|c| c.as_str().and_then(|h| row_handle(cx.refs, h)))
            .filter_map(|h| cx.refs.row(&h).map(|r| r.id.clone()))
            .collect();
        let mut kept: Vec<serde_json::Value> = Vec::new();
        for cite in cites.iter() {
            let Some(handle) = cite.as_str().and_then(|h| row_handle(cx.refs, h)) else {
                kept.push(cite.clone());
                continue;
            };
            let Some(was_cited) = cx.refs.row(&handle) else {
                kept.push(cite.clone());
                continue;
            };
            let named_title = |r: &Row| {
                !r.title.trim().is_empty()
                    && quoted
                        .iter()
                        .any(|q| q.trim().eq_ignore_ascii_case(r.title.trim()))
            };
            if named_title(was_cited) {
                kept.push(cite.clone());
                continue;
            }
            let mut named: Vec<&Row> = records
                .iter()
                .copied()
                .filter(|r| r.kind == was_cited.kind && named_title(r))
                .collect();
            named.dedup_by(|a, b| a.id == b.id);
            if named.is_empty() || named.iter().any(|r| cited_ids.contains(&r.id)) {
                // Names no record of the cited kind (the cite is of
                // something else the sentence says), or the one it names
                // is cited too (a comparison): it stands.
                kept.push(cite.clone());
                continue;
            }
            moved = true;
            let to = match named.as_slice() {
                [one] => cx.refs.handle_of(
                    crate::features::ai::tools::RefKind::of_row(one.kind),
                    &one.id,
                ),
                _ => None,
            };
            crate::features::bot::debug_log::note("cite_moved", || {
                serde_json::json!({
                    "sentence": text,
                    "from": handle,
                    "from_title": was_cited.title,
                    "to": to,
                    "named": named.iter().map(|r| r.title.clone()).collect::<Vec<_>>(),
                })
            });
            if let Some(to) = to {
                kept.push(serde_json::Value::String(to));
            }
        }
        *cites = kept;
    }
    moved.then_some(args)
}

/// Row 10 of the kept-checks ruling: the question names an Account and the
/// answer speaks of another only, while the Account asked has no row this
/// turn to show: a note, never a refusal (the answer can't link it).
fn other_account_unshown(checked: &Checked, cx: &CheckCx<'_>) -> Option<FrontNote> {
    let said: Vec<(&str, Vec<String>)> = checked
        .parts
        .iter()
        .map(|p| (p.text.as_str(), Vec::new()))
        .collect();
    let Some(super::room::Wrong::Other(asked)) =
        super::room::wrong_cited(cx.question, &said, cx.accounts)
    else {
        return None;
    };
    let sentence = checked
        .parts
        .first()
        .map(|p| p.text.clone())
        .unwrap_or_default();
    Some(FrontNote {
        sentence,
        why: format!(
            "the question names \u{201c}{asked}\u{201d}, and your answer speaks of another account: answer about \u{201c}{asked}\u{201d}, or say what you were given about it"
        ),
    })
}

/// Whether the Account titled `title` has a row this turn could show.
fn has_a_row(title: &str, cx: &CheckCx<'_>) -> bool {
    cx.accounts
        .iter()
        .filter(|a| a.title == title)
        .any(|a| cx.refs.rows().any(|r| r.id == a.id))
}

/// [`check`]'s own checks, in order.
#[expect(
    clippy::too_many_lines,
    reason = "the answer's checks in order, each refusing on its own"
)]
fn checked(args: &serde_json::Value, cx: &CheckCx<'_>) -> Result<Checked, Refusal> {
    let raw = args;
    let args: AnswerArgs = serde_json::from_value(args.clone()).map_err(|_| Refusal::Shape)?;
    // 0.5.9 (the coordinator's ruling, rows 65 and 30): the provable
    // faults first, before any other check. A memory kept or forgotten
    // that no `remember` or `forget` drafted in this turn (the turn's own
    // tool log) goes back first, so the redraft is told to keep it.
    // Each sentence on its own (run 9, 275: a plain reply is one text,
    // and an offer in one sentence excused a claim in another).
    if !cx.tiers
        && !cx.memory_drafted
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
    // 0.5.11 (the reviewers): "you told me" or "you mentioned" over an
    // empty memory, in a thread with nothing said before it.
    if !cx.tiers
        && cx.told == Some(0)
        && !cx.memory_drafted
        && args.sentences.iter().any(|s| {
            kept::claims_told(&s.text) || (!cx.follow_up && kept::claims_said_to_bot(&s.text))
        })
    {
        return Err(Refusal::NothingTold);
    }
    // 0.5.11 (the reviewers: "I've acted on “web” 16 times", "I've worked
    // on 24 projects"): the user's acts, as the step was given them, said
    // as Bot's own, with no tool of this turn acting.
    if !cx.tiers
        && args
            .sentences
            .iter()
            .any(|s| kept::users_act_as_own(&s.text, cx.given, cx.acted).is_some())
    {
        return Err(Refusal::UsersActs);
    }
    let (mut sentences, named) = drafted(&args, cx)?;
    if !cx.tiers && !cx.asked.is_empty() {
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
            // Kept in front of the tiers (`in_front`'s list).
            if did.iter().all(super::did::Did::is_none)
                && super::did::standing_unbacked(sentences.iter().map(|(t, _)| t.as_str()), cx.log)
            {
                return Err(Refusal::Acting);
            }
        }
        // 0.5.10 (run 9, 275): each claimed act matched to a call of this
        // turn (one that acts, or a draft on what the sentence names),
        // never excused by some other call having run.
        // The standing act is kept in front of the tiers (`in_front`'s
        // list); a claimed act is the tiers' `done`.
        None if (!cx.tiers
            && sentences.iter().any(|(t, _)| {
                crate::features::bot::acting::claimed_act(t).is_some()
                    && !super::did::backs_plain(t, cx.log)
            }))
            || super::did::standing_unbacked(sentences.iter().map(|(t, _)| t.as_str()), cx.log) =>
        {
            return Err(Refusal::Acting);
        }
        None => {}
    }
    if !cx.tiers && sentences.iter().any(|(t, _)| internals(t)) {
        return Err(Refusal::Internals);
    }
    // 0.5.9 (must 66, the coordinator's condition (b)): a sentence about
    // Bot's own reports says the days, times and number a day the
    // Bot-reports node holds ("I don't create reports on weekends
    // anymore" of an every-day schedule is a fact said wrong).
    if !cx.tiers
        && let Some(schedule) = cx.reports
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
    if !cx.tiers
        && let Some(schedule) = cx.reports
    {
        let texts: Vec<&str> = sentences.iter().map(|(t, _)| t.as_str()).collect();
        if texts
            .iter()
            .any(|t| super::own_schedule::misstates_written(t, &schedule.written))
            || super::own_schedule::denies_change(&texts)
        {
            return Err(Refusal::Fact);
        }
    }
    if !cx.tiers && quotes_the_unseen(sentences.iter().map(|(t, _)| t.as_str()), cx) {
        return Err(Refusal::Ungrounded);
    }
    // 0.5.10 (run 8, 10): when a record changed, said of records that
    // keep no time of change. 0.5.11 (the gate's 0.5.46 run, must 78 and
    // V1: "…7 times since 27 Nov, the last time yesterday at 2:30 PM",
    // the memory line's own time, went back twice): a clock time the
    // context or a tool's result says is theirs, never a change time made
    // up, so a time a line naming the cited record says is left out.
    if !cx.tiers
        && sentences.iter().any(|(t, cites)| {
            let handles: Vec<String> = cites
                .iter()
                .filter_map(|h| row_handle(cx.refs, h))
                .collect();
            said_states::untimed_change(
                &environment::without_read_times(t, &lines_naming(cx.read, &handles, cx.refs)),
                &handles,
                cx.refs,
            )
        })
    {
        return Err(Refusal::Fact);
    }
    // 0.5.10 (run 8, 14 and 55): "the app called “web”" when every App
    // was listed and none is.
    let all_said: Vec<&str> = sentences.iter().map(|(t, _)| t.as_str()).collect();
    if !cx.tiers
        && (sentences
            .iter()
            .any(|(t, _)| called::uncalled(t, cx.given).is_some())
            || called::asked_uncalled(cx.question, &all_said.join(" "), cx.given).is_some())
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
    // 0.5.11 (the gate's 0.5.70 run, must 51 on the long-running fixture:
    // D-184's fix in code left the wrong credit out and pasted the room
    // line's sentences in, so the answer opened "However, it is out of
    // usage" and ran to 95 words): room credited wrong goes back to the
    // model with the reason, like every other claim; code writes no
    // sentence of the answer (Bot v3 §3.6).
    // Kept in front of the tiers (`in_front`'s list).
    let wrong = super::room::wrong_cited(cx.question, &said, cx.accounts);
    drop(said);
    match wrong {
        Some(super::room::Wrong::Full(..)) => return Err(Refusal::Room),
        Some(super::room::Wrong::NotMost(..)) => return Err(Refusal::RoomNotMost),
        // Row 10 of the kept-checks ruling: on a chat turn, an Account
        // asked with no row to show is a note (`other_account_unshown`).
        Some(super::room::Wrong::Other(asked)) if !cx.tiers || has_a_row(&asked, cx) => {
            return Err(Refusal::OtherAccount);
        }
        // A room figure is the tiers' figure tier (held, or the changed
        // figure's note), never this check's on their route.
        Some(super::room::Wrong::Figure(..)) if !cx.tiers => return Err(Refusal::RoomFigure),
        Some(super::room::Wrong::NoReading(_)) => return Err(Refusal::NoReading),
        Some(super::room::Wrong::HasReading(_)) => return Err(Refusal::HasReading),
        Some(super::room::Wrong::Other(_) | super::room::Wrong::Figure(..)) | None => {}
    }
    // The coordinator's usage claims (2026-12-23): the state D-160's word
    // match guarded, held to the Account's own record.
    let texts: Vec<&str> = sentences.iter().map(|(t, _)| t.as_str()).collect();
    if super::usage_said::against_record(&texts, cx.accounts, cx.env.clock.now_ms, cx.lang)
        .is_some()
    {
        return Err(Refusal::UsageState);
    }
    let judge = cx.judge;
    // 0.5.7: the draft's sentences embedded once, for the tone checks'
    // refusals by meaning.
    if judge.tone {
        let texts: Vec<String> = sentences.iter().map(|(t, _)| without_fields(t)).collect();
        cx.sense.prepare(&texts);
    }
    // 0.5.11 (the gate's 0.5.70 run, must 53: "I cannot directly open
    // “Personal Max” …" was tidied away as a disclaimer lead, and what was
    // left, "Alternatively, you can open its page …", was shown): a denied
    // open is read on the draft as written, before any tidying.
    let denied =
        |(t, _): &(String, Vec<String>)| super::disclaims::denies_opening(&t.to_lowercase());
    if !cx.tiers
        && judge.tone
        && cx.given.contains(abilities::ROW_OPENS)
        && sentences.iter().any(denied)
    {
        return Err(Refusal::Opens);
    }
    let mut sentences = tidied_with(sentences, cx.refs, args.plain, judge, cx.sense)?;
    // 0.5.7 (must 43 and 44): a draft that only asks the user back (what
    // they mean, or what to do: on the real helper "What exactly would
    // you like to know?" reads as the latter), before anything was read,
    // goes back once to read first (needs, sessions). A tone check: the
    // forced last step keeps it.
    //
    // Bot v3 §3.6, kept in front of the tiers (the reviewer's closing
    // rule; must 5, 6, 30 and 37): after a read, a draft that only asks
    // back would ship as the tiers' kept draft, since notes never refuse.
    // Before any read it is the model's own call (read_first removed).
    if (!cx.tiers || !cx.nothing_read)
        && judge.tone
        && asks_back_only(sentences.iter().map(|(t, _)| t.as_str()), cx.sense)
    {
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
    // Kept in front of the tiers (the closing rule; P20 and maya 24 Bot):
    // a none or zero no read holds ("You haven't spent any money this
    // month") names no figure or name the tiers can hold to a line.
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
    // Kept in front of the tiers (`in_front`'s list): the tiers' denial
    // reads only the lines given, not what a read would give.
    if judge.tone
        && !cx.acted
        && !cx.memory_drafted
        && unheld.iter().any(|(t, _)| denies_a_read(t, cx.sense))
    {
        return Err(Refusal::Unread);
    }
    // 0.5.11 (the gate, must 52 and 53): "I cannot directly open the
    // account" while the actions given say the row under the answer opens
    // it. A tone send-back, once: the fallback keeps the draft.
    // Kept in front of the tiers (`in_front`'s list).
    if super::read_back::against(sentences.iter().map(|(t, _)| t.as_str()), cx.given).is_some() {
        return Err(Refusal::ReadBack);
    }
    // 0.5.9 (the coordinator's ruling, rows 212 and 219): a list or a
    // which answer is never refused for its length; only an empty one is
    // no answer.
    if sentences.is_empty() {
        return Err(Refusal::Shape);
    }
    let joined = |s: &[(String, Vec<String>)]| {
        s.iter()
            .map(|(t, _)| t.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let before = joined(&sentences);
    // 0.5.10: nothing is said twice.
    crate::features::bot::repeats::without_repeats(&mut sentences);
    edited("repeats", &before, &joined(&sentences));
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
    if !cx.tiers && cx.memory_drafted && sentences.iter().any(|(t, _)| claims_memory_change(t)) {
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
        if !cx.tiers && miscounted_in(&all, &held, cx.given, cx.counts) {
            return Err(Refusal::Miscount);
        }
        rows.truncate(LISTED_MAX);
    }
    // 0.5.9 (AJ-E3873): a greeting, a thanks or a name is answered as
    // what it is. The model decides whether to read; with nothing read, a
    // count of records said to it goes back once (a tone check). Kept in
    // front of the tiers (the closing rule; AJ-E3873, the maintainer's
    // complaint): the count is true, so no tier faults it.
    if cx.judge.tone
        && cx.memory_drafted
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
        // 0.5.10 (run 8, 218): a state said of the records the reply names
        // is one they, or the records in them, hold.
        // Kept in front of the tiers (`in_front`'s list).
        if said_states::unheld(&sentences, cx.refs).is_some() {
            return Err(Refusal::Check("state"));
        }
        for part in &parts {
            if !plain_words(&part.text, cx.removed) {
                return Err(Refusal::Check("general"));
            }
            let own = environment::without_read_times(&part.text, cx.read);
            if !cx.tiers
                && environment::states_a_fact(&own)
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
    // Kept in front of the tiers (`in_front`'s list): the record checks
    // below run on the tiers' route for their refusals only; what they
    // would show instead is never used there (D-200: the model's words and
    // rows stand as it wrote them).
    let as_written = cx.tiers.then(|| Checked {
        parts: parts.clone(),
        rows: rows.clone(),
        general,
    });
    // 0.5.5 J16: an answer saying a count `count` made is checked against
    // that count (its number code's, never one the model added up).
    if let Some(shown) = by_count(&parts, &rows, cx) {
        return Ok(as_written.unwrap_or(Checked {
            parts: shown,
            rows,
            general,
        }));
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
    } else if cites_account && cx.tiers {
        // An Account's figures are the tiers' figure tier (held, or the
        // changed figure's note).
        grounded.clone()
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
            // (The guard is the tiers' figure and name tier on their
            // route.)
            if (!cx.tiers && !args.plain && general::guard(&part.text, cx.names).is_err())
                || !plain_words(&part.text, cx.removed)
            {
                return Err(Refusal::Check("general"));
            }
            checked.push(part);
        } else {
            checked.push(grounded_iter.next().ok_or(Refusal::Shape)?);
        }
    }
    // The environment's facts are the tiers' figure tier on their route,
    // as on a plain reply's.
    for part in checked.iter().filter(|_| !cx.tiers) {
        if environment::states_a_fact(&part.text)
            && environment::check(&part.text, cx.env, cx.question, &also).is_err()
        {
            return Err(Refusal::Fact);
        }
    }
    Ok(as_written.unwrap_or(Checked {
        parts: checked,
        rows,
        general,
    }))
}

pub use super::run_on::{run_on, runs_on};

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
    let (quoted, rest) = crate::features::bot::check::split_quotes(text);
    let lower = rest.to_lowercase();
    // 0.5.11 (the gate, must 13 and 31 on Apple's model: "The session
    // “billing-migration” is in the state “needs_you”"): a tool's own
    // word quoted alone is no record's name; it is said as internals too.
    let wire = |q: &String| {
        let q = q.trim().to_lowercase();
        q.contains('_')
            && WORDS
                .iter()
                .chain(&crate::features::bot::tools::STATE_WORDS)
                .any(|w| *w == q)
    };
    WORDS.iter().any(|w| lower.contains(w))
        || quoted.iter().any(wire)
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

use super::fields::without_fields;

/// What the Check step judges a reply's words by.
#[derive(Clone, Copy, Debug)]
pub struct Judge {
    /// Whether the relevance send-backs run (a question back before any
    /// read, the answer's language, a count said to small talk): once, on a first draft; off on the forced last
    /// step and in the fallback, where only a provable fault drops a
    /// sentence (0.5.9, the coordinator's ruling).
    pub tone: bool,
    /// The first draft shown after a failed send-back: a narrated opener
    /// is left out (the coordinator's ruling, runs 39 and 40).
    pub fallback: bool,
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

/// The Check step's tidying of the reply's words (north star §2.6).
///
/// 0.5.10 (Bot v3 §3.6, D-200): code never writes or edits the answer.
/// It takes off only handles, field names and codes, JSON and list marks
/// ([`without_fields`]), and says a sentence said twice once (0.5.7, must
/// 37: "Nothing found. Nothing found."). Whether a sentence is the
/// pipeline's talk, a lead-in, a hedge or a hand-back is the tiers' note,
/// and the model says it again. `refs`, `plain`, `judge` and `sense` are
/// kept for the callers that read them on the old route.
#[expect(
    clippy::unnecessary_wraps,
    reason = "D-200 left it no refusal; the old route's callers and tests take its Result"
)]
pub(super) fn tidied_with(
    sentences: Vec<(String, Vec<String>)>,
    _refs: &RefTable,
    _plain: bool,
    _judge: Judge,
    _sense: &super::sense::Sense<'_>,
) -> Result<Vec<(String, Vec<String>)>, Refusal> {
    let mut kept = Vec::new();
    let mut said: Vec<String> = Vec::new();
    for (written, cites) in sentences {
        let text = without_fields(&written);
        edited("fields", &written, &text);
        let once = text.trim().to_lowercase();
        if !once.is_empty() && said.contains(&once) {
            edited("repeat", &text, "");
            continue;
        }
        said.push(once);
        if text.is_empty() {
            continue;
        }
        kept.push((text, cites));
    }
    Ok(kept)
}

/// Bot v3 §3.6: each edit code makes to a draft's text is its own step
/// of Bot debug log (only while a turn is recorded), `after` empty for a
/// sentence left out.
fn edited(what: &str, before: &str, after: &str) {
    if before != after {
        crate::features::bot::debug_log::note(
            "code_edit",
            || serde_json::json!({ "edit": what, "before": before, "after": after }),
        );
    }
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

    /// The tiers' classes on `text` over a small context (bot-v3 §3.6 and
    /// D-200: what a removed edit did to an answer, the tiers now send
    /// back with a note).
    fn tiered(text: &str, question: &str) -> Vec<&'static str> {
        use super::super::judged;
        const GIVEN: &str = "<context>
- Session \u{201c}api\u{201d}: asks you whether to migrate the users table to staging or production
- You have 2 sessions: api and web.
- Two tasks are blocked: \u{201c}Sign the build\u{201d} and \u{201c}Write the release notes\u{201d}
- Account \u{201c}team-a\u{201d}: 4% left of its 5-hour window
- What you pay and spend this month:
  - Your plans cost $220.00 a month.
- Account \u{201c}Fernleaf Pro\u{201d}: 0% left of its 5-hour window, resets at 7:04 AM today
</context>";
        let prompt = format!("{GIVEN}\nQuestion: \u{201c}{question}\u{201d}");
        let v = judged::judge(&judged::Draft {
            prompt: &prompt,
            text,
            cited: &[],
            question,
            lang: crate::features::bot::dto::BotLang::En,
            ran: std::collections::BTreeSet::new(),
            earlier: &[],
            reread: &judged::unchanged,
        });
        v.hard
            .iter()
            .chain(&v.notes)
            .map(|f| f.class.name())
            .collect()
    }

    /// The refusal of the old checks kept in front of the tiers.
    /// The coordinator's live turns 4 to 10: the old read check sent back
    /// "You haven't told me anything to remember yet." (the request's own
    /// told line said back) as a denied read, and the redraft swapped
    /// roles. Saying nothing was told denies no read.
    #[test]
    fn nothing_told_said_back_denies_no_read() {
        let sense = super::super::sense::Sense::words_only();
        for said in [
            "You haven't told me anything to remember yet.",
            "You haven\u{2019}t told Bot anything to keep yet.",
            "You have not told me anything specific to remember.",
        ] {
            assert!(!super::denies_a_read(said, &sense), "{said}");
        }
        assert!(super::denies_a_read(
            "I don't have access to that information.",
            &sense
        ));
    }

    fn front(texts: &[&str]) -> Option<Refusal> {
        super::super::in_front::refused(texts, crate::features::bot::dto::BotLang::En)
    }

    /// Every one of `texts` the tiers find no fault in.
    fn untiered<'t>(texts: &[&'t str], question: &str) -> Vec<&'t str> {
        texts
            .iter()
            .copied()
            .filter(|t| tiered(t, question).is_empty())
            .collect()
    }

    /// 0.5.11 (the maintainer's ruling: Bot's counts match the screens):
    /// a count is of what its screen lists, so an archived session is in
    /// no total; the parts of a pools count by who made them, said over
    /// the rows, are no miscount.
    #[test]
    fn a_count_is_of_what_its_screen_lists_and_its_parts_are_no_miscount() {
        use crate::features::bot::count::{Ask, Of, PoolSplit, Said};
        use crate::features::bot::dto::BotLang;
        use crate::features::bot::world::{World, empty_row};
        let counted = |world: &World, of: Of| {
            count::count(&Ask::any_time(of, Said::Any, BotLang::En), world, None).unwrap()
        };
        let pool = |id: &str, auto: bool| {
            let mut row = empty_row(BotRowKind::Pool, id.to_owned(), id.to_owned());
            row.made_by_app = auto;
            row
        };
        let devon = World {
            pools: vec![pool("Release", false), pool("api", true), pool("web", true)],
            ..World::default()
        };
        let c = counted(&devon, Of::Pools);
        assert_eq!(c.total, 3);
        assert_eq!(c.pools.as_ref().map(PoolSplit::sizes), Some([1, 2]));
        assert!(!miscounted_in(
            "You made 1 pool, and 2 project pools were made automatically.",
            &[],
            "",
            std::slice::from_ref(&c)
        ));
        // Sessions: an archived one the rail leaves out is in no total.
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
        assert_eq!(c.total, 2);
        assert!(!c.sentence.contains("docs"), "{}", c.sentence);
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
        // D-200: the spelling stays as written.
        assert_eq!(
            one(vec![work.clone()]),
            Ok("\u{201c}Work\u{201d} is out of usage.".to_owned())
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
    /// The coordinator, must 38: a disclaimer is never refused for its
    /// words. 0.5.11 (no keyword routing): no turn is judged an order by
    /// its first word.
    #[test]
    fn a_disclaimer_is_kept() {
        let refs = RefTable::default();
        let asked = TODAY;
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
    }

    /// 0.5.9 (the coordinator's ruling): the instructions' act example
    /// said for another question is no provable fault; its words stand
    /// (the prompt, not the check, steers it).
    #[test]
    fn the_instructions_example_is_never_refused_for_its_words() {
        let refs = RefTable::default();
        let copied = "I can't stop sessions yet: Stop this session, in its menu.";
        let asked = TODAY;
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
        // D-200: code never edits the answer; the opener stays as written,
        // and the tiers send it back (bot-v3 §3.6, the style notes).
        assert_eq!(shown, split);
        assert_eq!(
            untiered(&[split[0].as_str()], "what needs me"),
            Vec::<&str>::new()
        );
        // The control run, must 24: a denial joined to the figures read
        // stays as written on the fallback; on the checked route the old
        // check in front of the tiers refuses it (the reviewer's closing
        // rule: no tier reads it).
        let draft = "I can't directly access the spending records for this month, but here's what I read: Your plans cost $220.00 a month.";
        let shown: Vec<String> = tidied(said(&[draft]), &refs, true, fallback)
            .unwrap()
            .into_iter()
            .map(|(text, _)| text)
            .collect();
        assert_eq!(shown, [draft]);
        assert_eq!(front(&[draft]), Some(Refusal::Hedge));
        // The reviewer's kept-checks ruling (row 3): on a chat turn it is
        // a note naming the sentence, shipped if every redraft repeats it.
        assert!(matches!(
            super::super::in_front::read(&[draft], crate::features::bot::dto::BotLang::En, false),
            Some(super::super::in_front::Front::Note(n)) if n.sentence == draft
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
            // D-200: kept as written; the tiers send the talk of what was
            // given back (a name nothing gives; the training disclaimer).
            said(&[
                "I don't have a direct definition for \"webhook\" from the given data.",
                "I can only rely on what I know from my training.",
                "A webhook is a message one server sends another when something happens.",
            ])
        );
        assert_eq!(
            untiered(
                &[
                    "I don't have a direct definition for \"webhook\" from the given data.",
                    "I can only rely on what I know from my training.",
                ],
                "whats a webhook"
            ),
            Vec::<&str>::new()
        );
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
        let mut steps = Vec::new();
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
            // D-200: the step stays as written; the tiers send it back, or
            // the old check in front of them refuses the draft where no
            // tier reads it (the reviewer's closing rule).
            assert_eq!(
                tidied(said(&[step, "You have 2 sessions."]), &refs, true, TODAY).unwrap(),
                said(&[step, "You have 2 sessions."]),
                "{step}"
            );
            if front(&[step, "You have 2 sessions."]).is_none() {
                steps.push(step);
            }
        }
        assert_eq!(untiered(&steps, "what needs me"), Vec::<&str>::new());
        // P1 run: the narrated lead is refused in front of the tiers; with
        // the tone checks off only the exact repeat goes.
        let untoned = Judge {
            tone: false,
            fallback: false,
        };
        assert_eq!(
            front(&["I've read the live usage for the accounts: you have 2 sessions."]),
            Some(Refusal::Hedge)
        );
        // The reviewer's kept-checks ruling (row 5): on a chat turn, talk
        // of Bot's own steps that nothing in the run contradicts is a note;
        // a refusal the run never had stays refused.
        let en = crate::features::bot::dto::BotLang::En;
        assert!(matches!(
            super::super::in_front::read(
                &["I've read the live usage for the accounts: you have 2 sessions."],
                en,
                false
            ),
            Some(super::super::in_front::Front::Note(_))
        ));
        assert_eq!(
            super::super::in_front::read(
                &["The forget action was refused.", "You have 2 sessions."],
                en,
                false
            ),
            Some(super::super::in_front::Front::Refuse(Refusal::Hedge))
        );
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
                untoned
            )
            .unwrap(),
            // D-200: only the exact repeat goes; the lead and the
            // narration stay as written, and the tiers send them back.
            said(&[
                "I've read the live usage for the accounts: you have 2 sessions.",
                "The question is about what it's doing right now.",
                "Nothing found.",
            ])
        );
        // P4 run, must 28, and P3: Bot's looking at a record, and a reason
        // about Bot's steps, stay as written; the tiers send them back.
        let looking = "I\u{2019}m looking at the session \u{201c}billing-migration,\u{201d} which hit its limit, and it\u{2019}s tied to project \u{201c}shop\u{201d}.";
        let reason = "I can't move it to Team B yet because the tool for switching accounts isn't available.";
        for kept in [looking, reason] {
            assert_eq!(
                tidied(said(&[kept]), &refs, true, untoned).unwrap(),
                said(&[kept])
            );
            assert_eq!(front(&[kept]), Some(Refusal::Hedge), "{kept}");
        }
        assert_eq!(
            untiered(
                &["The question is about what it's doing right now."],
                "what needs me"
            ),
            Vec::<&str>::new()
        );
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
            // D-200: kept as written; the tiers send the opener back.
            Ok(vec![
                "Two tasks are blocked.".to_owned(),
                "I read the records and the question: the api session asks you.".to_owned()
            ])
        );
        assert!(
            tiered(
                "I read the records and the question: the api session asks you.",
                "what needs me"
            )
            .contains(&"workings")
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
        assert_eq!(
            tidied(
                said(&[
                    "I cannot confirm if anyone is waiting on the Floor.",
                    "Two tasks are blocked."
                ]),
                &refs,
                true,
                TODAY
            )
            .unwrap(),
            // D-200: kept as written; the tiers judge it a denial when the
            // Floor's line answers it (judged::tests).
            said(&[
                "I cannot confirm if anyone is waiting on the Floor.",
                "Two tasks are blocked."
            ])
        );
        // Its tools, handles and fields are never said; a quoted name is.
        assert!(internals("I read about_bot for that."));
        assert!(internals("Your session r2 is running."));
        assert!(internals("It came in (why: Home)."));
        assert!(!internals("“r2 api” is running."));
        // 0.5.11 (the gate, must 31): a state's wire word quoted alone is
        // internals; a name that holds one among other words stays a name.
        assert!(internals(
            "The session \u{201c}billing-migration\u{201d} is in the state \u{201c}needs_you\u{201d}."
        ));
        assert!(internals("It is \u{201c}in_review\u{201d} now."));
        assert!(!internals(
            "\u{201c}fix needs_you banner\u{201d} is working."
        ));
        assert!(!internals("\u{201c}working\u{201d} is its state."));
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
        // Run 37: D-200, the narrated opener stays as written; the tiers
        // send it back (workings).
        assert_eq!(
            tidied(
                said(&["I read the records: the api session asks you."]),
                &refs,
                true,
                TODAY
            ),
            Ok(said(&["I read the records: the api session asks you."]))
        );
        assert!(
            tiered(
                "I read the records: the api session asks you.",
                "what needs me"
            )
            .contains(&"workings")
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
        // D-200: the question back stays as written; the tiers send it
        // back when what was given answers it (the reviewer's ruling).
        assert_eq!(
            tidied(said(&[ask, answer]), &refs, true, TODAY).unwrap(),
            said(&[ask, answer])
        );
        assert!(tiered(ask, "is api stuck").contains(&"asked_back"));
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
            // D-200: kept as written; the tiers send the question said back
            // and the contradicted "can't" back.
            said(&[
                "The question \u{201c}is it stuck?\u{201d} refers to the session's state.",
                state
            ])
        );
        // Must 40: the old check stays in front of the tiers (the
        // reviewer's closing rule), a refusal and never an edit.
        let reset = "Fernleaf Pro has 0% left and resets at 7:04 AM today.";
        let untold = "I can't tell you when it will be back.";
        assert_eq!(front(&[reset, untold]), Some(Refusal::Hedge));
        assert_eq!(
            untiered(
                &["The question \u{201c}is it stuck?\u{201d} refers to the session's state."],
                "is it stuck"
            ),
            Vec::<&str>::new()
        );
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
        // D-200: "I have 4 accounts." stays as written; the tiers note the
        // user's records said as Bot's (the reviewer's holdings ruling).
        assert_eq!(
            tidied(said(&["I have 4 accounts."]), &refs, true, TODAY).unwrap(),
            said(&["I have 4 accounts."])
        );
        assert!(tiered("I have 4 accounts.", "list my accounts").contains(&"holdings"));
    }
}
