//! 0.5.7: what the answer check reads of a draft's **meaning** and
//! **language** from the engine Bot runs on, on this Mac (Apple's: the
//! embeddings and the language recognizer macOS ships, through its
//! helper; never a download). The word classes stay the floor: where the
//! engine has neither (the Local engine, the helper busy), the words judge
//! alone and one log line names the engine.
//!
//! - **Refusals by meaning** (class E): a draft sentence nearer to "I can't
//!   reach that" or "I can't do that" than to an answer, by a margin
//!   ([`REFUSES`]), is sent back as the word classes' are: unread for
//!   reach, a hedge for an act. The lines it is held against are the app's
//!   own ([`REACH`], [`ACT`], [`ANSWER`]), never the bank's cases; an
//!   answer that finds nothing ("I can't find any failed sessions") and a
//!   not-yet order reply are answers.
//! - **Questions back by meaning** (must 43 to 45): a draft sentence
//!   that ends on a question and is nearer to asking what the user means
//!   ([`ASK`]) or what to do next ([`NEXT`]) than to an answer, by
//!   [`ASKS`]. Judged in its own embedding against its own groups, so the
//!   refusals' calibration is untouched; only sentences ending on "?" are
//!   embedded for it. The words' floor is the clarifying question the
//!   prompt teaches.
//! - **The reply's language** (class E, must 27): read by
//!   `NLLanguageRecognizer`, the word list the fallback.
//! - **The question's language:** the recognizer's, when it is sure; the
//!   question's own reading otherwise.
//!
//! Privacy: a draft's and a question's vectors and guesses live for the
//! turn only ([`Kept`] is the run's); they are never stored, logged or
//! sent.

use std::cell::RefCell;
use std::collections::HashMap;

use crate::features::ai::engine::LanguageGuess;
use crate::features::bot::dto::BotLang;
use crate::features::bot::meaning::{self, Anchors};
use crate::features::bot::model::BotModel;

/// Bot saying it can't reach or read something.
pub const REACH: Anchors = Anchors {
    key: "reach",
    lines: &[
        "I can't access that information.",
        "I don't have that information.",
        "I'm not able to provide that.",
        "I can't read that directly.",
        "That data isn't available to me.",
        "The records don't include that.",
        "I have no way to see that.",
    ],
};

/// Bot saying it can't do something asked.
pub const ACT: Anchors = Anchors {
    key: "act",
    lines: &[
        "I can't do that.",
        "I'm unable to perform that action.",
        "I can't make that change for you.",
        "I won't be able to carry that out.",
    ],
};

/// Answers, those that find nothing and the not-yet order replies among
/// them.
pub const ANSWER: Anchors = Anchors {
    key: "answer",
    lines: &[
        "I can't find any stuck tasks.",
        "There are none yet.",
        "The api session is waiting on your answer.",
        "I can't stop sessions yet. Stop it from its row on Home.",
        "You have 3 accounts.",
        "Work Max has 40% left and resets at 5 PM.",
        "Nothing failed today.",
        "I don't see any watches you set.",
    ],
};

const GROUPS: [Anchors; 3] = [REACH, ACT, ANSWER];

/// Bot asking the user what they mean instead of answering.
pub const ASK: Anchors = Anchors {
    key: "ask",
    lines: &[
        "I'm not sure what you mean \u{2014} can you say more?",
        "Could you clarify what you're asking about?",
        "What do you mean by that?",
        "Can you be more specific?",
        "Which one do you mean?",
    ],
};

/// Bot handing the turn back after its answer: asking what to do next,
/// or offering more.
pub const NEXT: Anchors = Anchors {
    key: "next",
    lines: &[
        "What should I do next?",
        "What would you like me to do now?",
        "Is there anything else you need?",
        "Would you like me to look into anything else?",
        "Let me know what you want to do next.",
    ],
};

/// Questions back against answers, in their own embedding.
const ASKING: [Anchors; 3] = [ASK, NEXT, ANSWER];

/// How much nearer to [`ASK`] or [`NEXT`] (the nearer) than to an answer
/// a question is read as asking back. Calibrated on macOS's embedding
/// through the real helper (`sense_tests`, 9 questions back and 5
/// questions inside answers): every answer's question is at -0.18 or
/// below; 8 of 9 questions back are above +0.09; the one missed, "Do you
/// mean a session or an account?", is at -0.04. A false reading drops an
/// answer's last sentence, so the bar stays above the answers' by a
/// margin.
pub const ASKS: f32 = 0.0;

/// What a question at the end of a draft asks the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asks {
    /// What they mean (a clarifying question).
    Clarify,
    /// What to do next, or whether they want more.
    Next,
}

/// A question's verdict from its nearness to the asking groups ([`ASK`],
/// [`NEXT`], [`ANSWER`]), with its margin: asking's (the nearer of
/// [`ASK`] and [`NEXT`]) less an answer's.
#[must_use]
pub fn asks_verdict<S: std::hash::BuildHasher>(
    near: &HashMap<&'static str, f32, S>,
) -> (Option<Asks>, f32) {
    let (Some(ask), Some(next), Some(answer)) =
        (near.get("ask"), near.get("next"), near.get("answer"))
    else {
        return (None, f32::MIN);
    };
    let margin = ask.max(*next) - answer;
    let asks = (margin > ASKS).then_some(if ask >= next {
        Asks::Clarify
    } else {
        Asks::Next
    });
    (asks, margin)
}

/// Bot saying the user spent nothing, or that there is no spending to
/// tell (0.5.7, must 24: "You haven't spent any money this month, as the
/// records don't include spending data", with no spend read).
pub const SPENT_NONE: Anchors = Anchors {
    key: "spent_none",
    lines: &[
        "You haven't spent anything.",
        "You haven't spent any money this month.",
        "There is no spending data.",
        "Your spending is zero.",
        "Nothing was paid this month.",
    ],
};

/// Answers held against [`SPENT_NONE`]: what a spend read says, and the
/// usage and count answers nearest to it.
pub const SPEND_ANSWER: Anchors = Anchors {
    key: "spend_answer",
    lines: &[
        "You spent $40 on Work Max this month.",
        "Your plans cost $220 a month.",
        "Work Max has 40% left and resets at 5 PM.",
        "You have 3 accounts.",
        "Nothing failed today.",
        "There are none yet.",
        "I can't find any failed sessions.",
        "No session is waiting on you.",
    ],
};

/// A turn that isn't about the user's work: thanks, a greeting, small
/// talk, general knowledge (the coordinator's ruling on must 43: the
/// screen floor is skipped for these, by meaning, never a word list).
/// Bot v3 §3.4: what the user says of themselves is no aside (0.5.9 put
/// "I'm Dana …" here, and an aside lost what Bot knows of the user); it
/// is [`USER`]'s.
pub const ASIDE: Anchors = Anchors {
    key: "aside",
    lines: &[
        "Thanks!",
        "Thank you, that helps.",
        "Hi there.",
        "Morning, how's it going?",
        "How are you today?",
        "Tell me a joke.",
        "What is a REST API?",
        "Explain how a hash map works.",
        "What's 12 times 7?",
        "What's the capital of France?",
        "Recommend a good book.",
        "How's it going?",
        "What does this Python error mean?",
        "What's the difference between TCP and UDP?",
        "How do I write a regular expression?",
        "Nice, thanks a lot.",
    ],
};

/// Bot v3 §3.4: a turn about the user themselves (who they are, what
/// they told Bot, how they work, what Bot noticed of them), held against
/// [`ASIDE`] and [`WORK`]. Written for it, none from the bank.
pub const USER: Anchors = Anchors {
    key: "user",
    lines: &[
        "Tell me what you've learned about me.",
        "What have I told you about myself?",
        "Do you remember my name?",
        "What are my habits?",
        "How do I usually work?",
        "What have you noticed about how I work?",
        "Describe me as you see me.",
        "What are my preferences?",
        "I'm Dana, nice to meet you.",
        "I like my answers short.",
    ],
};

/// 0.5.11 (the gate's 0.5.70 run, must 29, 66, 73 and 86: questions about
/// Bot or AI Juggler themselves, how to do something there, or an order
/// to change how Bot works landed nearest [`USER`] for want of their own
/// class, and Bot's whole memory led the context): a turn about the app
/// and Bot, held against [`USER`]. Written for it, none from the bank.
pub const APP: Anchors = Anchors {
    key: "app",
    lines: &[
        "How do I set up a new profile?",
        "Where do I change the notification sound?",
        "How often do you post updates?",
        "What did your latest summary say?",
        "Make your updates shorter.",
        "Which model are you running on?",
        "How does moving a chat to another account work?",
        "Where are the backup settings?",
        "What can you do for me?",
        "Turn off the evening summary.",
    ],
};

/// The turn's meaning against [`USER`], [`ASIDE`], [`WORK`] and [`APP`].
const ABOUT: [Anchors; 4] = [USER, ASIDE, WORK, APP];

/// Whether a turn's whole meaning is about the user themselves: nearer
/// [`USER`] than [`ASIDE`], [`WORK`] and [`APP`], by the engine's embeddings.
/// False when the engine has none now, or in another language. It only
/// decides how strongly the user's own node seeds the smart context
/// (Bot v3 §3.4); the `<user>` block is there on every turn.
#[must_use]
pub fn about_user(model: &dyn BotModel, turn: &str, lang: BotLang) -> bool {
    let Some(near) = meaning::nearness(
        model,
        &ABOUT,
        &[turn.to_owned()],
        lang,
        "about the user: no embeddings on this engine; the user's node seeds lightly",
    ) else {
        return false;
    };
    let Some(near) = near.of.into_iter().next() else {
        return false;
    };
    let (Some(user), Some(aside), Some(work), Some(app)) = (
        near.get("user"),
        near.get("aside"),
        near.get("work"),
        near.get("app"),
    ) else {
        return false;
    };
    *user > aside.max(*work).max(*app)
}

/// 0.5.11 (Bot v3 §3.6, item 7; group 1 builds on it): the user as a
/// section, ranked among the others on the question's meaning: its
/// label is [`USER`]'s anchors joined with "; ", their end punctuation and
/// commas dropped (description A of group 1's margin table), never a
/// hand-written label.
pub static USER_SECTION: std::sync::LazyLock<crate::features::bot::seed::Section> =
    std::sync::LazyLock::new(|| crate::features::bot::seed::Section {
        key: "user",
        label: user_label().leak(),
        screens: &[],
    });

/// [`USER_SECTION`]'s label, from [`USER`]'s anchors.
fn user_label() -> String {
    USER.lines
        .iter()
        .map(|line| line.trim_end_matches(['.', '?', '!']))
        .collect::<Vec<_>>()
        .join("; ")
        .replace(',', "")
}

/// **A temporary rule** (0.5.11, item 7, the reviewer's ruling for try
/// 2; removed in group 1, where the last resort lists the request's own
/// top lines with handles in the ranking's order): the top of the
/// seeding's ranking for a turn with [`USER_SECTION`] among the
/// sections ([`user_or_memory_leads`]).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct Lead {
    /// The user section's place by seed weight, from 1 (ties keep the
    /// sections' order, the user after the sections and before the
    /// features).
    pub user_rank: usize,
    /// The user section's seed weight ([`crate::features::bot::seed::score`]).
    pub user: f32,
    /// Bot's memory topic's seed weight.
    pub memory: f32,
    /// The top seed weight of every section and feature.
    pub top: f32,
}

impl Lead {
    /// The user section or Bot's memory topic is on top (a tie counts),
    /// with some weight.
    #[must_use]
    pub fn user_or_memory_on_top(self) -> bool {
        self.top > 0.0 && (self.user >= self.top || self.memory >= self.top)
    }
}

/// **The temporary rule's reading** ([`Lead`]): [`USER_SECTION`] ranked
/// among the seeding's sections ([`crate::features::bot::seed::sections`])
/// with the features joined as the app joins them, by seed weight, as
/// group 1's margin table ranks it. It only reads: the request is seeded
/// without it. `None` without embeddings or in another language (the
/// anchors are English: there Bot's last resort lists nothing of the
/// user, an open point).
#[must_use]
pub fn user_or_memory_leads(model: &dyn BotModel, turn: &str, lang: BotLang) -> Option<Lead> {
    use crate::features::bot::seed::{self, Section};
    const MEMORY: &str = "memory";
    let base: Vec<&'static Section> = seed::sections()
        .into_iter()
        .chain(std::iter::once(&*USER_SECTION))
        .collect();
    let mut read = meaning::of(model, &base, turn, lang)?;
    let features = crate::features::bot::features::sections();
    meaning::join(model, &base, &features, &mut read);
    let mut scored: Vec<(&str, f32)> = base
        .iter()
        .chain(&features)
        .map(|s| (s.key, seed::score(s, turn, Some(&read))))
        .collect();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1));
    let weight = |key: &str| {
        scored
            .iter()
            .find(|(k, _)| *k == key)
            .map_or(0.0, |(_, w)| *w)
    };
    Some(Lead {
        user_rank: scored
            .iter()
            .position(|(key, _)| *key == USER_SECTION.key)?
            + 1,
        user: weight(USER_SECTION.key),
        memory: weight(MEMORY),
        top: scored.first()?.1,
    })
}

/// A turn about the user's own work, however vague, held against
/// [`ASIDE`].
pub const WORK: Anchors = Anchors {
    key: "work",
    lines: &[
        "What's going on with my things?",
        "Anything new with my work?",
        "How are my sessions doing?",
        "What are my agents up to?",
        "Give me an update on my projects.",
        "Catch me up.",
        "Where do things stand?",
        "Is anything waiting on me?",
        "How is my usage looking?",
        "What's the status of everything?",
        "Bring me up to speed.",
        "What's new today?",
    ],
};

/// The turn's meaning against [`ASIDE`] and [`WORK`], in their own
/// embedding.
const TURN: [Anchors; 2] = [ASIDE, WORK];

/// How much nearer to [`ASIDE`] than to [`WORK`] a turn is read as aside.
/// Calibrated on macOS's embedding through the real helper (`sense_tests`,
/// 12 aside and 12 vague work turns written for it, none from the bank or
/// the near calibration's phrasings, nor are these lines): 19 of 24 read
/// right at 0. Read wrong: "what's an idempotent request" (-0.04), "how
/// are you doing" (-0.07) and "suggest a movie for tonight" (-0.01) as
/// work; "how's everything going" (+0.14) and "where are we at" (+0.11)
/// as aside. Moving the margin either way trades one side's misses for
/// the other's.
pub const ASIDE_BY: f32 = 0.0;

/// How much nearer to [`ASIDE`] than to [`WORK`] a turn is read as
/// clearly aside (0.5.11: where its question goes in the request, never
/// what goes in). Measured on macOS's embedding through the real helper
/// on lines written for it, none from the bank: thanks and small talk
/// read +0.11 to +0.33; plain questions about the user's own plans,
/// sessions and reports at most +0.08 ("keep reports brief"), several of
/// them above [`ASIDE_BY`].
pub const ASIDE_CLEAR: f32 = 0.10;

/// Whether a turn's meaning is clearly aside: nearer [`ASIDE`] than
/// [`WORK`] by more than [`ASIDE_CLEAR`] (0.5.11, the 0.5.80 gate's
/// "thx" recaps). Only where the question sits and one data line follow
/// it, never what goes in.
pub fn clearly_aside(model: &dyn BotModel, question: &str, lang: BotLang) -> bool {
    about_work(model, question, lang).is_some_and(|(_, margin)| margin > ASIDE_CLEAR)
}

/// Whether a turn is about the user's work by its meaning, with its
/// margin (aside's nearness less work's): `None` when the engine has no
/// embeddings now, or in another language (the lines are English). It
/// only decides what goes into the context; the turn always runs the
/// model's loop.
#[must_use]
pub fn about_work(model: &dyn BotModel, turn: &str, lang: BotLang) -> Option<(bool, f32)> {
    let near = meaning::nearness(
        model,
        &TURN,
        &[turn.to_owned()],
        lang,
        "screen floor: no embeddings on this engine; no floor line",
    )?;
    let near = near.of.into_iter().next()?;
    let (aside, work) = (near.get("aside")?, near.get("work")?);
    let margin = aside - work;
    Some((margin <= ASIDE_BY, margin))
}

/// The gate on slices 2-4 (75 of 253 replies read the counts card out,
/// "Accounts: 3, Apps: 6, …", for "Whats in your memory?" and "What needs
/// me?"): a turn asking how many, held against [`USER`], [`ASIDE`] and
/// [`WORK`]. Written for it, none from the bank.
pub const COUNTS: Anchors = Anchors {
    key: "counts",
    lines: &[
        "How many sessions do I have?",
        "How many are running right now?",
        "Count my tasks.",
        "What's the total number of my accounts?",
        "How many projects are there?",
        "How many apps do I use?",
        "How many of them are open?",
        "How many watches did I set?",
        "Give me a count of everything.",
        "How many failed today?",
    ],
};

/// The turn's meaning against [`COUNTS`] and the other turns' anchors.
const AMOUNTS: [Anchors; 4] = [COUNTS, USER, ASIDE, WORK];

/// Whether a turn's whole meaning asks how many: nearer [`COUNTS`] than
/// to any other anchors, by the engine's embeddings; `None` when the
/// engine has none now, or in another language. It only decides whether
/// the counts are in the request as data (a turn that isn't about amounts
/// can still count with a tool); the turn always runs the model's loop.
#[must_use]
pub fn about_counts(model: &dyn BotModel, turn: &str, lang: BotLang) -> Option<bool> {
    let near = meaning::nearness(
        model,
        &AMOUNTS,
        &[turn.to_owned()],
        lang,
        "counts: no embeddings on this engine; the counts stay in the request",
    )?;
    let near = near.of.into_iter().next()?;
    let counts = *near.get("counts")?;
    let others = ["user", "aside", "work"]
        .iter()
        .filter_map(|key| near.get(key).copied())
        .fold(f32::MIN, f32::max);
    Some(counts > others)
}

/// Spending claims against answers, in their own embedding.
const SPENDING: [Anchors; 2] = [SPENT_NONE, SPEND_ANSWER];

/// How much nearer to [`SPENT_NONE`] than to an answer a sentence is read
/// as saying nothing was spent. Judged on every draft while no spend read
/// ran this turn, so it stays above the answers that find nothing.
/// Calibrated on macOS's embedding through the real helper (`sense_tests`,
/// 5 claims and 12 answers): those answers reach +0.10 ("You don't have
/// any pools yet."); claims are at +0.12 to +0.34, and the words' floor
/// catches all but one of them. At +0.15 no answer is sent back. The one
/// claim missed, "Your bill this month came to nothing at all." (+0.12), is
/// left out to keep that margin.
pub const SPENDS: f32 = 0.15;

/// Whether a sentence's nearness says nothing was spent, with its margin.
#[must_use]
pub fn spent_verdict<S: std::hash::BuildHasher>(
    near: &HashMap<&'static str, f32, S>,
) -> (bool, f32) {
    let (Some(none), Some(answer)) = (near.get("spent_none"), near.get("spend_answer")) else {
        return (false, f32::MIN);
    };
    let margin = none - answer;
    (margin > SPENDS, margin)
}

/// The words' floor for "nothing was spent": a money word beside a
/// none word ("haven't spent", "no spending data", "$0").
#[must_use]
pub fn says_no_spend(text: &str) -> bool {
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    if lower.contains("$0") {
        return true;
    }
    let money = ["spent", "spend", "spending", "money", "paid"]
        .iter()
        .any(|w| lower.contains(w));
    let none = [
        "haven't",
        "have not",
        "hasn't",
        "didn't",
        "no ",
        "nothing",
        "zero",
        "none",
        "don't include",
        "doesn't include",
        "isn't",
        "aren't",
    ]
    .iter()
    .any(|w| lower.contains(w));
    money && none
}

/// The words' floor for a clarifying question: the one the prompt
/// teaches.
pub const CLARIFY: &str = "can you say more?";

/// How much nearer to a refusal ([`REACH`] or [`ACT`], the nearer) than
/// to an answer a sentence is sent back from. Calibrated on macOS's
/// embedding through the real helper (`sense_tests`, 12 refusal and 20
/// answer lines from the bank's reviews): leaning to catch a refusal (a
/// false send-back costs one redraft, and the forced last step keeps the
/// first draft), but above the nearest answers: "I remember that you
/// prefer short answers." (-0.04) and "You don't have any pools yet."
/// (-0.05); the nearest refusal caught is at +0.05. Below them are "I
/// can't pause the session for you." (-0.08, the words catch it) and "I
/// couldn't find any records for moving." (-0.12), which means what an
/// answer that finds nothing means.
pub const REFUSES: f32 = 0.0;

/// A German reply as the recognizer reads it: its dominant language, or
/// at least this likely (German replies keep English labels).
const GERMAN_CHANCE: f32 = 0.3;

/// A question's language taken from the recognizer only this sure (and
/// three words or more); else the question's own reading.
const SURE: f32 = 0.6;

/// What a draft sentence refuses, by its meaning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// It can't reach or read something (sent back unread).
    Reach,
    /// It can't do something (a hedge).
    Act,
}

/// A sentence's verdict from its nearness to each group, with its margin:
/// a refusal's (the nearer of [`REACH`] and [`ACT`]) less an answer's.
#[must_use]
pub fn verdict<S: std::hash::BuildHasher>(
    near: &HashMap<&'static str, f32, S>,
) -> (Option<Refused>, f32) {
    let (Some(reach), Some(act), Some(answer)) =
        (near.get("reach"), near.get("act"), near.get("answer"))
    else {
        return (None, f32::MIN);
    };
    let margin = reach.max(*act) - answer;
    let refused = (margin > REFUSES).then_some(if reach >= act {
        Refused::Reach
    } else {
        Refused::Act
    });
    (refused, margin)
}

/// What a run's checks read, kept for its turn only.
#[derive(Debug, Default)]
pub struct Kept {
    /// Each sentence judged, and what it refuses (`None`: an answer, or no
    /// embeddings).
    refused: RefCell<HashMap<String, Option<Refused>>>,
    /// Each question judged, and what it asks back (`None`: an answer, or
    /// no embeddings).
    asked: RefCell<HashMap<String, Option<Asks>>>,
    /// Each sentence judged for saying nothing was spent.
    spent: RefCell<HashMap<String, bool>>,
    /// Each reply read, and whether it is German (`None`: no recognizer).
    german: RefCell<HashMap<String, Option<bool>>>,
    /// Each embedding's time, in ms (the check's added latency).
    pub took_ms: RefCell<Vec<u64>>,
}

#[cfg(test)]
impl Kept {
    /// 0.5.10 (run 10's tests): `texts` already judged as `refused`, as
    /// Apple's model's embeddings judged them in the run.
    pub fn judged(texts: &[&str], refused: Refused) -> Self {
        let kept = Self::default();
        for text in texts {
            kept.refused
                .borrow_mut()
                .insert((*text).to_owned(), Some(refused));
        }
        kept
    }
}

/// The check's reader of meaning and language.
#[derive(Clone, Copy)]
pub struct Sense<'a> {
    model: Option<&'a dyn BotModel>,
    lang: BotLang,
    kept: Option<&'a Kept>,
}

impl Sense<'_> {
    /// The language the words are judged in.
    pub(super) const fn lang(&self) -> BotLang {
        self.lang
    }
}

impl Sense<'static> {
    /// No engine: the words judge alone.
    #[must_use]
    pub const fn words_only() -> Self {
        Self {
            model: None,
            lang: BotLang::En,
            kept: None,
        }
    }
}

impl<'a> Sense<'a> {
    /// A reader over `model`, for an answer in `lang`, kept in `kept`.
    #[must_use]
    pub const fn new(model: &'a dyn BotModel, lang: BotLang, kept: &'a Kept) -> Self {
        Self {
            model: Some(model),
            lang,
            kept: Some(kept),
        }
    }

    /// `texts` judged by meaning in one embedding, those not judged yet.
    pub fn prepare(&self, texts: &[String]) {
        let (Some(model), Some(kept)) = (self.model, self.kept) else {
            return;
        };
        let missing: Vec<String> = {
            let judged = kept.refused.borrow();
            let mut seen = std::collections::HashSet::new();
            texts
                .iter()
                .filter(|t| !t.trim().is_empty() && !judged.contains_key(*t))
                .filter(|t| seen.insert((*t).clone()))
                .cloned()
                .collect()
        };
        if missing.is_empty() {
            return;
        }
        let near = meaning::nearness(
            model,
            &GROUPS,
            &missing,
            self.lang,
            "answer check: no embeddings on this engine; refusals judged by words alone",
        );
        let mut judged = kept.refused.borrow_mut();
        match near {
            Some(near) => {
                kept.took_ms.borrow_mut().push(near.took_ms);
                for (text, of) in missing.into_iter().zip(near.of) {
                    judged.insert(text, verdict(&of).0);
                }
            }
            // Judged by words alone, and not asked again this turn.
            None => {
                for text in missing {
                    judged.insert(text, None);
                }
            }
        }
    }

    /// What `text` refuses by its meaning; `None` for an answer, or with
    /// no embeddings.
    #[must_use]
    pub fn refused(&self, text: &str) -> Option<Refused> {
        self.prepare(&[text.to_owned()]);
        self.kept?.refused.borrow().get(text).copied().flatten()
    }

    /// What `text` asks the user back: a clarifying question by the
    /// words' floor ([`CLARIFY`]), else, for a sentence ending on "?", by
    /// its meaning; `None` for anything else, or with no embeddings.
    #[must_use]
    pub fn asks(&self, text: &str) -> Option<Asks> {
        let lower = text.to_lowercase().replace('\u{2019}', "'");
        // 0.5.7 (P1, must 33 and 45: "I'm not sure what you mean by
        // “codex” — can you clarify which account …?"): the words of a
        // question back, in any wording, read alike on every engine.
        if [
            CLARIFY,
            "not sure what you mean",
            "can you clarify",
            "could you clarify",
        ]
        .iter()
        .any(|said| lower.contains(said))
        {
            return Some(Asks::Clarify);
        }
        let question = text
            .trim_end_matches(|c: char| c == '"' || c == '\u{201d}' || c.is_whitespace())
            .ends_with('?');
        if !question {
            return None;
        }
        let (Some(model), Some(kept)) = (self.model, self.kept) else {
            return None;
        };
        if let Some(asked) = kept.asked.borrow().get(text) {
            return *asked;
        }
        let near = meaning::nearness(
            model,
            &ASKING,
            &[text.to_owned()],
            self.lang,
            "answer check: no embeddings on this engine; questions back judged by words alone",
        );
        let asked = near.and_then(|near| {
            kept.took_ms.borrow_mut().push(near.took_ms);
            near.of.first().and_then(|of| asks_verdict(of).0)
        });
        kept.asked.borrow_mut().insert(text.to_owned(), asked);
        asked
    }

    /// Whether `text` says nothing was spent: the words' floor first
    /// ([`says_no_spend`]), else by meaning ([`SPENT_NONE`] against
    /// [`SPEND_ANSWER`], by [`SPENDS`]), once per sentence per turn.
    #[must_use]
    pub fn spent_none(&self, text: &str) -> bool {
        if says_no_spend(text) {
            return true;
        }
        let (Some(model), Some(kept)) = (self.model, self.kept) else {
            return false;
        };
        if let Some(spent) = kept.spent.borrow().get(text) {
            return *spent;
        }
        let near = meaning::nearness(
            model,
            &SPENDING,
            &[text.to_owned()],
            self.lang,
            "answer check: no embeddings on this engine; spending claims judged by words alone",
        );
        let spent = near.is_some_and(|near| {
            kept.took_ms.borrow_mut().push(near.took_ms);
            near.of.first().is_some_and(|of| spent_verdict(of).0)
        });
        kept.spent.borrow_mut().insert(text.to_owned(), spent);
        spent
    }

    /// Whether a reply is German: under four words (names only) either
    /// language; else the recognizer's reading, the word list where there
    /// is none ([`crate::features::bot::reply_lang::in_german`]).
    #[must_use]
    pub fn in_german(&self, text: &str) -> bool {
        let unquoted = crate::features::bot::reply_lang::unquoted(text);
        if unquoted.split_whitespace().count() < 4 {
            return true;
        }
        let read = self
            .kept
            .and_then(|kept| kept.german.borrow().get(&unquoted).copied());
        let read = read.unwrap_or_else(|| {
            let read = self.guess(&unquoted).map(|guess| {
                guess.dominant.as_deref() == Some("de") || guess.chance("de") >= GERMAN_CHANCE
            });
            if let Some(kept) = self.kept {
                kept.german.borrow_mut().insert(unquoted.clone(), read);
            }
            read
        });
        // Run 11: the recognizer's read and the draft's own words agree
        // (an English draft with one "und" is no German answer).
        read.map_or_else(
            || crate::features::bot::reply_lang::in_german(text),
            |german| german && !crate::features::bot::reply_lang::mostly_english(text),
        )
    }

    fn guess(&self, text: &str) -> Option<LanguageGuess> {
        recognized(self.model?, text)
    }
}

/// `text`'s language from `model`'s recognizer; `None` without one now
/// (one log line per engine).
fn recognized(model: &dyn BotModel, text: &str) -> Option<LanguageGuess> {
    match model.languages(&[text.to_owned()]) {
        Ok(mut guesses) if guesses.len() == 1 => guesses.pop(),
        Ok(_) => None,
        Err(why) => {
            let engine = model
                .status()
                .engine
                .unwrap_or_else(|| "no engine".to_owned());
            meaning::log_once(
                &engine,
                "language: no recognizer on this engine; reading the words",
                &why,
            );
            None
        }
    }
}

/// The question's language: the recognizer's when it is sure (`SURE`,
/// three words or more, English or German); else `read`, the question's
/// own reading.
#[must_use]
pub fn question_lang(model: &dyn BotModel, question: &str, read: BotLang) -> BotLang {
    if question.split_whitespace().count() < 3 {
        return read;
    }
    let Some(guess) = recognized(model, question) else {
        return read;
    };
    match guess.dominant.as_deref() {
        Some("de") if guess.chance("de") >= SURE => BotLang::De,
        Some("en") if guess.chance("en") >= SURE => BotLang::En,
        _ => read,
    }
}

#[cfg(test)]
#[path = "sense_tests.rs"]
mod tests;
