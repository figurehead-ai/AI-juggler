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
    /// A clock time held for another day.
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
        }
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
    let sentences = args
        .get("sentences")
        .and_then(serde_json::Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    fn text_of(x: &serde_json::Value) -> Option<&str> {
        x.get("text").and_then(serde_json::Value::as_str)
    }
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
            let by_record = holds::figure_held(f, lines.iter().copied(), lang)
                .or_else(|| {
                    if all_lines {
                        None
                    } else {
                        holds::figure_held(f, &rec, lang)
                    }
                })
                .or_else(|| holds::derived_held(f, &rec, lang))
                .map(|l| l.text.clone());
            let by_record = by_record.or_else(|| {
                let alt = f.alt.as_ref()?;
                let other = Figure {
                    value: alt.clone(),
                    alt: None,
                    ..f.clone()
                };
                holds::figure_held(&other, &rec, lang).map(|l| l.text.clone())
            });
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
            let earlier = holds::figure_held(f, mine.iter().copied(), lang).or_else(|| {
                let alt = f.alt.as_ref()?;
                let other = Figure {
                    value: alt.clone(),
                    alt: None,
                    ..f.clone()
                };
                holds::figure_held(&other, mine.iter().copied(), lang)
            });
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
                if let Some(l) = holds::figure_held(&any_day, &rec, lang) {
                    v.notes.push(Fault {
                        said: f.text.clone(),
                        ..Fault::new(Class::Frame, r, l.text.clone())
                    });
                    continue;
                }
            }
            let why = holds::frame_reason(f, &compounded, &rec, lang)
                .map_or_else(String::new, |(why, line)| format!("{why}\n{line}"));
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
        if let Some(why) = done::claimed(r, &d.ran, &acts_rec, lang) {
            v.hard.push(Fault::new(Class::Done, r, why));
        }
    }
    let mut unsettled = Vec::new();
    v.notes.extend(noted::notes_of(
        &reads,
        &rec_no_bot,
        &d.ran,
        lang,
        &mut unsettled,
    ));
    // A sentence the state check notes isn't noted again for its clock's day.
    let stated: BTreeSet<String> = v
        .notes
        .iter()
        .filter(|n| n.class == Class::State)
        .map(|n| n.sentence.clone())
        .collect();
    v.notes
        .retain(|n| !(n.class == Class::Frame && stated.contains(&n.sentence)));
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
            Some((why, line)) => format!("{q}: {why}: \u{201c}{line}\u{201d}."),
            None => format!(
                "{q} says \u{201c}{}\u{201d}, but nothing you were given holds it.",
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
    for f in faults {
        out.push_str("\n- ");
        out.push_str(&fix_line(f, v.denial_is_all));
    }
    Some(out)
}
