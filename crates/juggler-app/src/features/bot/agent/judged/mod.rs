//! What a draft says, judged against what its step was given (bot-v3
//! §3.6): one record of what was given ([`record`]), one reader
//! ([`reader`]), and two tiers.
//!
//! - **Hard:** a secret; a figure, name or count nothing given holds; a
//!   denial of what the context holds; a claim that Bot did something
//!   this turn that no tool did. Two redrafts, then the last resort.
//! - **Note:** everything else, folded into one fix-it note per draft
//!   that quotes each sentence and its given line. Two redrafts, then the
//!   draft ships; notes never lead to the last resort.
//!
//! Code never writes or edits the answer (D-200): a check only says what
//! doesn't match, and the model says it again.

pub mod card;
pub mod denied;
pub mod done;
pub mod grammar;
pub mod holds;
pub mod noted;
pub mod reader;
pub mod record;
pub mod text;

#[cfg(test)]
mod replay_tests;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use self::reader::{Figure, Read};
use self::record::{Line, Section};
use self::text::norm_name;
use crate::features::bot::dto::BotLang;

/// What a fault is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    /// A figure nothing given holds.
    Figure,
    /// A name nothing given says.
    Name,
    /// A denial of what the context holds.
    Denial,
    /// An act said done that no tool did.
    Done,
    /// Said only in Bot's own earlier reply.
    SaidBefore,
    /// A clock time held only for another day (hard: the day is the frame).
    Frame,
    /// Held in an earlier turn, and different now.
    Changed,
    /// Held in an earlier turn, and not readable now.
    Unread,
    /// A thing said in a state its line doesn't say.
    State,
    /// The user's act said as Bot's.
    UsersActs,
    /// Our own tags or codes.
    Internals,
    /// Things the user told, while none is held.
    NothingTold,
    /// A will-do of an act no tool did.
    Acting,
    /// Over 60 words.
    RunOn,
    /// What a named source says, and it doesn't.
    Source,
    /// Bot says it can do what its ability line says the user does.
    Ability,
    /// Bot speaks as the user ("I'm Jordan").
    AsUser,
    /// A figure an earlier turn gave for one named subject, said of more.
    EarlierPart,
    /// Talk of how Bot works inside (a style note).
    Workings,
    /// Answering from training while context was given (a style note).
    Training,
    /// A question back that what was given answers (a style note).
    AskedBack,
    /// The user's records said as Bot's ("I have 4 accounts"; a style
    /// note).
    Holdings,
    /// 0.5.11: a card or a forget promised on a turn that shows no card
    /// ([`card`]).
    Unshown,
    /// 0.5.11: a record that isn't a memory (an account, a session)
    /// offered as what Bot would forget, on a turn that shows no card
    /// ([`card`]).
    NotMemory,
    /// 0.5.11: a memory Bot keeps, quoted as what Bot would forget, on a
    /// turn with no card and no `forget` call ([`card::quotes_kept`]).
    KeptQuoted,
}

impl Class {
    /// Its name in the debug log.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Figure => "figure",
            Self::Name => "name",
            Self::Denial => "denial",
            Self::Done => "done",
            Self::SaidBefore => "said_before",
            Self::Frame => "frame",
            Self::Changed => "changed",
            Self::Unread => "unread",
            Self::State => "state",
            Self::UsersActs => "users_acts",
            Self::Internals => "internals",
            Self::NothingTold => "nothing_told",
            Self::Acting => "acting",
            Self::RunOn => "run_on",
            Self::Source => "source",
            Self::Ability => "ability",
            Self::AsUser => "speaks_as_user",
            Self::EarlierPart => "earlier_part",
            Self::Workings => "workings",
            Self::Training => "training",
            Self::AskedBack => "asked_back",
            Self::Holdings => "holdings",
            Self::Unshown => "card_unshown",
            Self::NotMemory => "forget_not_memory",
            Self::KeptQuoted => "forget_kept_quoted",
        }
    }

    /// A style note (the reviewer's cause-2 ruling): a turn whose only
    /// open notes are these gets one redraft, not two.
    #[must_use]
    pub const fn is_style(self) -> bool {
        matches!(
            self,
            Self::Workings | Self::Training | Self::AskedBack | Self::Holdings | Self::RunOn
        )
    }
}

/// One fault: its class, the sentence as the user sees it, and what it
/// is held against (the given line or lines, or why).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    /// Its class.
    pub class: Class,
    /// The sentence, as shown.
    pub sentence: String,
    /// The given line (lines joined by a line break), or why.
    pub detail: String,
    /// What it says that nothing holds (a figure's or a name's text).
    pub said: String,
}

impl Fault {
    pub(crate) fn new(class: Class, r: &Read, detail: String) -> Self {
        Self {
            class,
            sentence: r.shown.clone(),
            detail,
            said: String::new(),
        }
    }
}

/// One step of the judge's log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// What was found: "figure", "held by an earlier turn", "subject not
    /// settled".
    pub what: &'static str,
    /// The sentence.
    pub sentence: String,
    /// What it says (a figure's text), if any.
    pub said: String,
    /// The line that holds it, if any.
    pub line: Option<String>,
}

/// A draft's verdict.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Verdict {
    /// The hard faults.
    pub hard: Vec<Fault>,
    /// The notes.
    pub notes: Vec<Fault>,
    /// What each check found.
    pub log: Vec<Step>,
    /// A denial is the whole answer: once its sentence is gone, no other
    /// sentence carries a held figure, a held name or a cited record.
    pub denial_is_all: bool,
    /// Every sentence of the draft has a fault: the faults are the whole
    /// answer (ruling 3: the note asks for the answer from the lines).
    pub whole: bool,
}

/// What an earlier turn's line says now, read again by its record's key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Now {
    /// The same: held.
    Same,
    /// Changed: this is its line now.
    Changed(String),
    /// Not readable now.
    Unreadable,
}

/// A draft and what its step was given.
pub struct Draft<'a> {
    /// The prompt, as sent.
    pub prompt: &'a str,
    /// The draft's text.
    pub text: &'a str,
    /// The draft's sentences that cite a record, as it wrote them.
    pub cited: &'a [String],
    /// The user's question.
    pub question: &'a str,
    /// The answer's language.
    pub lang: BotLang,
    /// The tools that succeeded this turn.
    pub ran: BTreeSet<String>,
    /// The lines earlier turns of this conversation were given.
    pub earlier: &'a [Line],
    /// What an earlier turn's line says now.
    pub reread: &'a dyn Fn(&Line) -> Now,
}

/// An `answer` call's text (its sentences joined, as the model wrote
/// them) and the sentences that cite a record.
#[must_use]
pub fn of_answer(args: &serde_json::Value) -> (String, Vec<String>) {
    fn text_of(x: &serde_json::Value) -> Option<&str> {
        x.get("text").and_then(serde_json::Value::as_str)
    }
    let sentences = args
        .get("sentences")
        .and_then(serde_json::Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let text = sentences
        .iter()
        .filter_map(text_of)
        .collect::<Vec<_>>()
        .join(" ");
    let cited = sentences
        .iter()
        .filter(|x| {
            x.get("refs")
                .and_then(serde_json::Value::as_array)
                .is_some_and(|r| !r.is_empty())
        })
        .filter_map(|x| text_of(x).map(str::to_owned))
        .collect();
    (text, cited)
}

/// A replay's or sweep's reread: nothing has changed since.
#[must_use]
pub fn unchanged(_: &Line) -> Now {
    Now::Same
}

/// Bot's own earlier replies, as lines a figure may be held by.
fn as_held(lines: &[&Line]) -> Vec<Line> {
    lines
        .iter()
        .map(|l| Line {
            section: Section::Part("bot".to_owned()),
            ..(*l).clone()
        })
        .collect()
}

/// A code of ours (`smart_context`): the internals note's, not a name.
fn is_code(n: &str) -> bool {
    let n = norm_name(n);
    let parts: Vec<&str> = n.split('_').collect();
    parts.len() > 1
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_lowercase()))
}

/// Judge a draft.
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "each check in the order the tiers are read"
)]
pub fn judge(d: &Draft<'_>) -> Verdict {
    let lang = d.lang;
    let rec = record::record(d.prompt);
    let reads = reader::read(d.text, lang);
    let mut v = Verdict::default();
    // What the user said this conversation, said back as theirs; Bot's
    // own earlier replies.
    let mut users_words = d.question.to_owned();
    for l in rec.iter().filter(|l| l.section == Section::Said) {
        users_words.push(' ');
        users_words.push_str(l.text.trim_matches(['\u{201c}', '\u{201d}']));
    }
    let bot_said: Vec<&Line> = rec
        .iter()
        .filter(|l| l.section == Section::BotSaid)
        .collect();
    let rec_no_bot: Vec<Line> = rec
        .iter()
        .filter(|l| l.section != Section::BotSaid)
        .cloned()
        .collect();
    let mut carries = vec![false; reads.len()];
    let mut denied_at: Vec<usize> = Vec::new();
    for (k, r) in reads.iter().enumerate() {
        carries[k] = d
            .cited
            .iter()
            .any(|c| text::plain(c).contains(r.text.as_str()));
        let lines = holds::subject_lines(&rec, r);
        let all_lines = lines.len() == rec.len();
        let compounded = reader::compounds(&r.text, lang);
        for f in &r.figures {
            // The re-review, point 2: a wait said ("in 7 days") is held
            // only as a wait, never by the same count said otherwise
            // ("started 7 days ago").
            let wait = holds::is_wait(f, &compounded, lang);
            let by_record = (!wait)
                .then(|| holds::figure_held(f, lines.iter().copied(), lang))
                .flatten()
                .or_else(|| {
                    if wait || all_lines {
                        None
                    } else {
                        holds::figure_held(f, &rec, lang)
                    }
                })
                .or_else(|| {
                    (!wait)
                        .then(|| holds::derived_held(f, &rec, lang))
                        .flatten()
                })
                .or_else(|| holds::wait_held(f, &compounded, lines.iter().copied(), &rec, lang))
                .or_else(|| {
                    // A wait is held by any given line, as a figure is
                    // when its subject's lines don't.
                    // The reviewer: only when the subject's own lines
                    // give no reset or wait ("team" resets in 3 days never
                    // holds "work" resets in 3 days).
                    (wait && !all_lines && !holds::gives_a_wait(lines.iter().copied(), lang))
                        .then(|| holds::wait_held(f, &compounded, &rec, &rec, lang))
                        .flatten()
                })
                .map(|l| l.text.clone());
            let by_record =
                by_record.or_else(|| holds::alt_held(f, &rec, lang).map(|l| l.text.clone()));
            let said_back = by_record.is_none()
                && (holds::said_back(f, &users_words, lang) || holds::own_list(f, &compounded));
            carries[k] |= by_record.is_some();
            v.log.push(Step {
                what: "figure",
                sentence: r.shown.clone(),
                said: f.text.clone(),
                line: by_record
                    .clone()
                    .or_else(|| said_back.then(|| d.question.to_owned())),
            });
            if by_record.is_some() || said_back {
                continue;
            }
            // Given in an earlier turn of this conversation: read its
            // record again (here only, when this turn doesn't hold it).
            let mine: Vec<&Line> = d
                .earlier
                .iter()
                .filter(|l| holds::same_subject(r, l, lang, true))
                .collect();
            let earlier = holds::figure_held(f, mine.iter().copied(), lang)
                .or_else(|| holds::alt_held(f, mine.iter().copied(), lang));
            if let Some(line) = earlier {
                carries[k] = true;
                match (d.reread)(line) {
                    Now::Same => v.log.push(Step {
                        what: "held by an earlier turn",
                        sentence: r.shown.clone(),
                        said: f.text.clone(),
                        line: Some(line.text.clone()),
                    }),
                    Now::Changed(now) => v.notes.push(Fault {
                        said: f.text.clone(),
                        ..Fault::new(Class::Changed, r, now)
                    }),
                    Now::Unreadable => v.notes.push(Fault {
                        said: f.text.clone(),
                        ..Fault::new(Class::Unread, r, line.text.clone())
                    }),
                }
                continue;
            }
            // Said only in Bot's own earlier reply, of the same subject.
            let same: Vec<&Line> = bot_said
                .iter()
                .copied()
                .filter(|l| holds::same_subject(r, l, lang, false))
                .collect();
            let held_before = as_held(&same);
            if let Some(l) = holds::figure_held(f, &held_before, lang) {
                // Ruling 1 (N5, N6): when an earlier turn's line gave it for
                // one of the subjects named, the note quotes that line and
                // says what it is about, never "only in your own reply". A
                // figure no reply of Bot's said stays as the rest decide.
                let part: Vec<&Line> = d
                    .earlier
                    .iter()
                    .filter(|l| holds::same_subject(r, l, lang, false))
                    .collect();
                if let Some(line) = holds::figure_held(f, part.iter().copied(), lang) {
                    let lt = norm_name(&line.text).to_lowercase();
                    let about = r
                        .names
                        .iter()
                        .find(|n| lt.contains(&norm_name(n).to_lowercase()))
                        .cloned()
                        .unwrap_or_default();
                    v.notes.push(Fault {
                        said: f.text.clone(),
                        ..Fault::new(Class::EarlierPart, r, format!("{about}\n{}", line.text))
                    });
                    continue;
                }
                v.notes.push(Fault {
                    said: f.text.clone(),
                    ..Fault::new(Class::SaidBefore, r, l.text.clone())
                });
                continue;
            }
            // A clock time held on another day than the one said.
            if f.value.starts_with('t') && !f.frames.is_empty() {
                let any_day = Figure {
                    frames: Vec::new(),
                    ..f.clone()
                };
                // Ruling 2 (bt-…145): the day is the frame, so a clock
                // held only on another day is hard.
                // The line of the sentence's own subject first ("work"'s
                // reset, never "team"'s at the same time).
                if let Some(l) = holds::figure_held(&any_day, lines.iter().copied(), lang)
                    .or_else(|| holds::figure_held(&any_day, &rec, lang))
                {
                    v.hard.push(Fault {
                        said: f.text.clone(),
                        ..Fault::new(Class::Frame, r, l.text.clone())
                    });
                    continue;
                }
            }
            // Ruling 3: with no frame to name, the fix-it quotes the
            // nearest given line of the same subject, or says none is.
            let why = holds::frame_reason(f, &compounded, &rec, lang).map_or_else(
                || {
                    let named = lines.len() < rec.len();
                    // Old-3 (live): with no name, the line of the kind the
                    // figure counts ("two projects": the projects line).
                    // The subject's own line first (its name leading it),
                    // a line that merely names it last (the reviewer,
                    // 2026-12-23: the note quoted "You have 3 accounts …"
                    // for an account's figure, and the model wrote the
                    // same draft three times).
                    lines
                        .iter()
                        .filter(|l| named && l.section.is_record())
                        .min_by_key(|l| holds::name_at(r, l))
                        .copied()
                        .or_else(|| holds::kind_line(f, &rec, lang))
                        .map_or_else(String::new, |l| {
                            format!("nothing you were given holds it; the line given of the same subject says\n{}", l.text)
                        })
                },
                |(why, line)| format!("{why}\n{line}"),
            );
            v.hard.push(Fault {
                said: f.text.clone(),
                ..Fault::new(Class::Figure, r, why)
            });
        }
        for n in &r.names {
            if is_code(n) {
                continue;
            }
            match holds::name_held(n, &rec_no_bot, &users_words) {
                Some(holds::NameHeld::Line(_)) => carries[k] = true,
                Some(_) => {}
                None => {
                    let held_before = as_held(&bot_said);
                    if let Some(holds::NameHeld::Line(l)) = holds::name_held(n, &held_before, "") {
                        v.notes.push(Fault {
                            said: n.clone(),
                            ..Fault::new(Class::SaidBefore, r, l.text.clone())
                        });
                    } else {
                        v.hard.push(Fault {
                            said: n.clone(),
                            ..Fault::new(Class::Name, r, String::new())
                        });
                    }
                }
            }
        }
        if let Some(dn) = denied::denial(r, &rec, lang) {
            denied_at.push(k);
            let fault = Fault::new(Class::Denial, r, dn.lines.join("\n"));
            if dn.hard {
                v.hard.push(fault);
            } else {
                v.notes.push(fault);
            }
        }
        let acts_rec: Vec<Line> = rec_no_bot
            .iter()
            .filter(|l| l.section != Section::Said)
            .cloned()
            .collect();
        if let Some(why) = done::claimed(r, &d.ran, &acts_rec, lang, d.question) {
            v.hard.push(Fault::new(Class::Done, r, why));
        }
    }
    let mut unsettled = Vec::new();
    v.notes.extend(noted::notes_of(
        &reads,
        &rec_no_bot,
        &d.ran,
        lang,
        d.question,
        &mut unsettled,
    ));
    for r in &reads {
        if let Some(a) = noted::attributed(r, &rec_no_bot, lang, &mut unsettled) {
            v.notes.push(a);
        }
    }
    for s in unsettled {
        v.log.push(Step {
            what: "subject not settled",
            sentence: s,
            said: String::new(),
            line: None,
        });
    }
    let mut seen = BTreeSet::new();
    v.notes
        .retain(|n| seen.insert((n.class, n.sentence.clone(), n.detail.clone())));
    let faulted: BTreeSet<&str> = v
        .hard
        .iter()
        .chain(&v.notes)
        .map(|f| f.sentence.as_str())
        .collect();
    v.whole = !reads.is_empty() && reads.iter().all(|r| faulted.contains(r.shown.as_str()));
    v.denial_is_all = !denied_at.is_empty()
        && carries
            .iter()
            .enumerate()
            .all(|(k, c)| denied_at.contains(&k) || !c);
    v
}

/// The lead of the one fix-it note a draft goes back with.
pub const NOTE_HEAD: &str = "Some sentences in your draft don't match what you were given. Say each one again so it \
     matches the line quoted, or leave it out. Keep the rest of your answer as it is.";

fn quoted(lines: &str) -> String {
    lines
        .lines()
        .map(|l| format!("\u{201c}{l}\u{201d}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A fault's line in the fix-it note.
#[must_use]
pub fn fix_line(f: &Fault, denial_is_all: bool) -> String {
    let q = format!("\u{201c}{}\u{201d}", f.sentence);
    let d = &f.detail;
    match f.class {
        Class::Denial if denial_is_all => format!(
            "{q}: this isn't so: you were given the lines below. Answer the question from them, in your own words. {}",
            quoted(d)
        ),
        Class::Denial => {
            format!(
                "{q} says you don't have this, but you do: {}. Drop this sentence and keep the rest of your answer.",
                quoted(d)
            )
        }
        Class::Figure => match d.split_once('\n') {
            // Old-3 (live): the note names the figure and the line.
            Some((why, line)) if why.starts_with("nothing you were given") => format!(
                "{q} says \u{201c}{}\u{201d}, but {why}: \u{201c}{line}\u{201d}.",
                f.said
            ),
            Some((why, line)) => format!("{q}: {why}: \u{201c}{line}\u{201d}."),
            None => format!(
                "{q} says \u{201c}{}\u{201d}, but nothing you were given holds it, and no line of the same subject is given.",
                f.said
            ),
        },
        Class::Name => format!(
            "{q} names \u{201c}{}\u{201d}, but nothing you were given does.",
            f.said
        ),
        Class::Done => format!(
            "{q} says you did something no tool did this turn ({d}). Say only what was done."
        ),
        Class::SaidBefore => {
            format!(
                "{q}: this is only in your own earlier reply (\u{201c}{d}\u{201d}), not in what you were given now."
            )
        }
        Class::Frame => format!("{q}: the time is given for another day: \u{201c}{d}\u{201d}."),
        Class::Changed => {
            format!("{q}: this was so in an earlier turn; it is now: \u{201c}{d}\u{201d}.")
        }
        Class::Unread => format!(
            "{q}: this was so in an earlier turn, and can't be read now: \u{201c}{d}\u{201d}."
        ),
        Class::State => {
            format!("{q} says something this line says otherwise: \u{201c}{d}\u{201d}.")
        }
        Class::UsersActs => format!("{q} says you did what the user did: \u{201c}{d}\u{201d}."),
        Class::RunOn => format!("{q} is {d} long. Say it shorter."),
        Class::Internals => {
            format!("{q} names an internal code (\u{201c}{d}\u{201d}). Say it in plain words.")
        }
        Class::NothingTold => {
            format!("{q} speaks of things the user told you, but no line holds one.")
        }
        Class::Acting => format!("{q} says you will do something no tool did this turn ({d})."),
        Class::Unshown => format!("{q}: {}", card::UNSHOWN_NOTE),
        Class::NotMemory => format!("{q}: {}", card::NOT_MEMORY_NOTE),
        Class::KeptQuoted => format!("{q}: {}", card::KEPT_NOTE),
        Class::Ability => format!(
            "{q} says you can do this, but the line given says how it is done: \u{201c}{d}\u{201d}."
        ),
        Class::AsUser => {
            format!("{q}: You are Bot. {d} is the user; say it to them as \u{2018}you\u{2019}.")
        }
        Class::Workings => format!(
            "{q} speaks of how you work inside (\u{201c}{d}\u{201d}). Say only the answer, in plain words."
        ),
        Class::Training => format!(
            "{q} says you answer from your training (\u{201c}{d}\u{201d}), but you were given lines for this. Answer from them."
        ),
        Class::AskedBack => match d.split_once('\n') {
            Some((_, line)) => format!(
                "{q} asks the user back, but what you were given answers it: \u{201c}{line}\u{201d}. Answer from it."
            ),
            None => format!("{q} asks the user back, but what you were given answers it."),
        },
        Class::Holdings => format!(
            "{q} says the user's {d} as yours. They are the user's: say \u{2018}you have\u{2019} and \u{2018}your\u{2019}."
        ),
        Class::EarlierPart => match d.split_once('\n') {
            Some((about, line)) => format!(
                "{q}: an earlier turn gave this of \u{201c}{about}\u{201d} only, not of the rest this sentence names: \u{201c}{line}\u{201d}."
            ),
            None => {
                format!("{q}: an earlier turn gave this of one thing only: \u{201c}{d}\u{201d}.")
            }
        },
        Class::Source => match d.strip_prefix("no given line speaks of ") {
            Some(what) => {
                format!("{q} says what a source says, but no given line speaks of {what}.")
            }
            None => format!(
                "{q} says what a source says, but its line says otherwise: \u{201c}{d}\u{201d}."
            ),
        },
    }
}

/// The one fix-it note for a draft's faults (hard first), `None` for none.
#[must_use]
pub fn fix_it(v: &Verdict) -> Option<String> {
    let faults: Vec<&Fault> = v.hard.iter().chain(&v.notes).collect();
    if faults.is_empty() {
        return None;
    }
    if v.denial_is_all && faults.iter().all(|f| f.class == Class::Denial) {
        let lines: Vec<&str> = faults.iter().flat_map(|f| f.detail.lines()).collect();
        return Some(format!(
            "This isn't so: you were given the lines below. Answer the question from them, in your own words.\n{}",
            lines
                .iter()
                .map(|l| format!("\u{201c}{l}\u{201d}"))
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }
    let mut out = NOTE_HEAD.to_owned();
    for f in &faults {
        out.push_str("\n- ");
        out.push_str(&fix_line(f, v.denial_is_all));
    }
    // Ruling 3: a note on a sentence that is the whole answer asks for the
    // answer from the lines it was held against, quoted.
    if v.whole && v.hard.is_empty() {
        let lines: BTreeSet<&str> = faults
            .iter()
            .filter(|f| {
                !matches!(
                    f.class,
                    Class::RunOn | Class::Internals | Class::NothingTold
                )
            })
            .flat_map(|f| f.detail.lines())
            .filter(|l| l.starts_with("- "))
            .collect();
        if !lines.is_empty() {
            out.push_str("\nAnswer from these lines, in your own words:");
            for l in lines {
                out.push_str("\n\u{201c}");
                out.push_str(l);
                out.push('\u{201d}');
            }
        }
    }
    Some(out)
}
