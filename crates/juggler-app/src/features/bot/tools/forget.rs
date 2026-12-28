//! `forget` (0.5.6, split from `more` in 0.5.11): the user asked Bot to
//! forget something it was told. It only drafts: the card asks, and the
//! memory goes only on the user's own yes.

use serde::Deserialize;

use super::handle_shape;
use super::more::{ActWords, kept_out, lowered};
use crate::features::ai::tools::{
    ConfirmDraft, StepLine, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, given, line_quote,
    shape,
};

/// `forget`'s arguments: the memory's handle when a result gave one, else
/// the user's words about it.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ForgetArgs {
    /// A memory row's handle (from a result), or blank.
    #[serde(rename = "ref")]
    pub handle: String,
    /// The user's words about the memory ("that I like short answers").
    pub words: String,
}

/// `forget`'s act, said.
pub const FORGET_ACT: ActWords = ActWords {
    tool: FORGET.name,
    done: &[
        (
            "en",
            &["forgot", "forgotten", "removed", "deleted", "dropped"],
        ),
        ("de", &["vergessen", "gelöscht", "entfernt"]),
    ],
    will: &[
        ("en", &["forget", "remove", "delete"]),
        // 0.5.11: and the imperatives a reply to the card says ("vergiss es").
        (
            "de",
            &["vergessen", "löschen", "vergiss", "lösche", "lösch"],
        ),
    ],
    held_by_record: false,
};

/// `forget` (0.5.6): the user asked Bot to forget something it was told.
/// 0.5.11 (the coordinator's ruling: the released code deleted the best
/// one-word match unasked): nothing goes before the user's yes. A new ask
/// gives a card with the memory in its own words (by its handle, else the
/// user's own memories sharing the most words with theirs, at most three,
/// best first); the user's yes, on the card or in their next message
/// (the model calls `forget` again and their own words agree), forgets
/// it, every version, when that turn is kept.
pub struct Forget;

pub(crate) const FORGET: ToolSpec = ToolSpec::draft(
    "forget",
    "The user asks you to forget something they told you: pass their words or its handle. The app then shows them a card to confirm. \"Don't forget\" is remember.",
    || {
        shape::object(
            "Forget",
            &[
                ("words", "The user's words about the memory.", shape::text()),
                ("ref", "The memory's handle, or blank.", handle_shape()),
            ],
        )
    },
);

impl TypedTool for Forget {
    type Args = ForgetArgs;

    fn spec(&self) -> &ToolSpec {
        &FORGET
    }

    fn run(&self, args: ForgetArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let open = cx.reads.asked_forget();
        if open.is_empty() {
            return new_ask(&args, cx);
        }
        answered(&args, &open, cx)
    }
}

/// A new ask: the card with the memories the user's words or handle mean.
fn new_ask(args: &ForgetArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
    let found = match by_handle(args, cx) {
        Some(memory) => Found {
            choices: vec![memory],
            more: 0,
        },
        None => found_memories(args, cx)?,
    };
    if found.choices.is_empty() {
        return Err(none_found(cx));
    }
    Ok(asked(&found, None))
}

const ASKED_FORGET: &str = "asked_forget";
const KEPT_MEMORY: &str = "kept_memory";
const OTHER_ASK: &str = "forget_other_ask";

/// The memories a forget might mean (key and words, best first) and how
/// many more matched than the card shows.
struct Found {
    choices: Vec<(String, String)>,
    more: usize,
}

/// The memory a handle names, when it is one of the user's own.
fn by_handle(args: &ForgetArgs, cx: &ToolCx<'_>) -> Option<(String, String)> {
    let handle = given(&args.handle)?;
    let issued = cx.resolve(handle).ok()?;
    let key = cx.refs.row(handle)?.memory_key.clone()?;
    (issued.kind == crate::features::ai::tools::RefKind::Memory
        && crate::features::bot::memory::forgettable(&key))
    .then(|| (key, issued.name.clone()))
}

/// The card that asks: each memory said back in its own words, how many
/// more there are and where. `again`: why it asks again, in the answer's
/// words. 0.5.11 (the real model's three runs): no "nothing is forgotten
/// until…" (the model said it as "I cannot forget …"), and no "say yes"
/// (a typed yes gets no call on the real model yet): the card is the way.
fn asked(found: &Found, again: Option<&str>) -> ToolOutput {
    let said: Vec<String> = found
        .choices
        .iter()
        .map(|(_, text)| format!("\u{201c}{text}\u{201d}"))
        .collect();
    let first = said.first().cloned().unwrap_or_default();
    let more = match found.more {
        0 => String::new(),
        n => format!(" ({n} more like it are in What Bot remembers)"),
    };
    let fact = match (said.len(), again) {
        (_, Some(why)) => format!(
            "- Asked again on the card: {}{more}. Answer in one sentence: {why}",
            said.join(", ")
        ),
        (1, None) => format!(
            "- Asked on a card: forget {first}?{more} Answer in one sentence, such as: Forget {first}? Choose on the card."
        ),
        _ => format!(
            "- Asked on a card which to forget: {}{more}. Answer in one sentence, such as: Which one should I forget? Pick it on the card.",
            said.join(", ")
        ),
    };
    ToolOutput {
        draft: Some(ConfirmDraft::ForgetAsk {
            keys: found.choices.iter().map(|(key, _)| key.clone()).collect(),
            more: u32::try_from(found.more).unwrap_or(u32::MAX),
        }),
        facts: vec![fact],
        line: StepLine {
            key: ASKED_FORGET,
            args: found
                .choices
                .iter()
                .map(|(_, text)| line_quote(text))
                .collect(),
        },
        ..ToolOutput::default()
    }
}

/// How many more matched than a forget card shows.
#[must_use]
pub fn forget_more(out: &ToolOutput) -> u32 {
    match &out.draft {
        Some(ConfirmDraft::ForgetAsk { more, .. }) => *more,
        _ => 0,
    }
}

/// The user's message asks something else: nothing forgotten, the card
/// stays open (0.5.11: carried to this turn), and the model answers that.
fn asked_else() -> ToolOutput {
    ToolOutput {
        facts: vec![
            "- Nothing was forgotten: the user's message asks something else, not about the forget card, which stays open. Answer what they asked.".to_owned(),
        ],
        line: StepLine {
            key: OTHER_ASK,
            args: Vec::new(),
        },
        ..ToolOutput::default()
    }
}

/// The user's no to the card: nothing forgotten.
fn kept_back() -> ToolOutput {
    ToolOutput {
        facts: vec![
            "- Nothing was forgotten: the user said to keep it. Answer in one short sentence that it stays.".to_owned(),
        ],
        line: StepLine {
            key: KEPT_MEMORY,
            args: Vec::new(),
        },
        ..ToolOutput::default()
    }
}

/// The user's reply to the card the last answer showed (`open`, its
/// keys). The model called `forget`; the user's own last message decides
/// ([`super::forget_reply`]): a yes forgets the one shown; with several,
/// only their own words pick, one clearly ahead. A no keeps it; forget's
/// verb with words of their own is a new ask; a question or words of
/// their own get their answer; anything else shows the card again.
fn answered(args: &ForgetArgs, open: &[String], cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
    use super::forget_reply::Reply;
    let mut shown = Vec::new();
    for key in open {
        if let Some(text) = cx.reads.memory_text(key)? {
            shown.push((key.clone(), text));
        }
    }
    if shown.is_empty() {
        return Err(none_found(cx));
    }
    let words = card_words(&shown);
    let act = act_words();
    let reply = cx.user_words.last().map_or("", String::as_str);
    let found = |choices: Vec<(String, String)>| Found { choices, more: 0 };
    // 0.5.11 (the coordinator's ruling on the card carried over): after
    // something else was asked, a bare yes may answer Bot's last words, so
    // it shows the card again; the act or the memory's words still decide.
    let bare = !cx.reads.forget_card_fresh() && !super::forget_reply::backed(reply, &words, &act);
    let pick = match super::forget_reply::read(reply, &words, &act) {
        Reply::Declines => return Ok(kept_back()),
        Reply::Asks => return new_ask(args, cx),
        Reply::Elsewhere => return Ok(asked_else()),
        Reply::Agrees if bare => None,
        Reply::Agrees if shown.len() == 1 => shown.first().cloned(),
        Reply::Picks(at) => shown.get(at).cloned(),
        Reply::All => {
            return Ok(asked(
                &found(shown),
                Some("Pick each one on the card: one answer forgets one memory."),
            ));
        }
        Reply::Agrees => {
            return Ok(asked(
                &found(shown),
                Some("Which one should I forget? Pick it on the card."),
            ));
        }
        Reply::Again => None,
    };
    let Some((key, text)) = pick else {
        return Ok(asked(&found(shown), None));
    };
    Ok(kept_out(
        ConfirmDraft::Forget {
            key,
            text: text.clone(),
        },
        "forgot",
        format!(
            "- Forgotten: \u{201c}{text}\u{201d}. Answer in one sentence, such as: Done, I've forgotten about {}.",
            lowered(&text)
        ),
        &text,
    ))
}

/// Each memory's own words and its kind's labels, as the reply reader
/// reads a card.
fn card_words(shown: &[(String, String)]) -> Vec<Vec<String>> {
    shown
        .iter()
        .map(|(key, text)| {
            let mut words = super::forget_reply::words(text);
            words.extend(crate::features::bot::memory::labels_of(key).map(str::to_owned));
            words
        })
        .collect()
}

/// Forget's own verbs, every language.
fn act_words() -> Vec<&'static str> {
    FORGET_ACT
        .will
        .iter()
        .flat_map(|(_, verbs)| verbs.iter().copied())
        .collect()
}

/// 0.5.11: whether the user's `reply` reads as an answer to the open
/// forget card (`shown`: its keys and words): a yes, a no, a pick, or
/// nothing that decides; not a question or words of their own. A card
/// carried past a reply about it still takes a bare yes next.
#[must_use]
pub fn about_card(reply: &str, shown: &[(String, String)]) -> bool {
    !matches!(
        super::forget_reply::read(reply, &card_words(shown), &act_words()),
        super::forget_reply::Reply::Elsewhere | super::forget_reply::Reply::Asks
    )
}

/// 0.5.11: whether `question` answers the open forget card asking for
/// `keys` ([`about_card`], with each memory's words read by key).
#[must_use]
pub fn about_asked(
    reads: &dyn crate::features::ai::tools::reads::Reads,
    question: &str,
    keys: &[String],
) -> bool {
    let shown: Vec<(String, String)> = keys
        .iter()
        .filter_map(|key| Some((key.clone(), reads.memory_text(key).ok().flatten()?)))
        .collect();
    about_card(question, &shown)
}

/// The step-line keys of forget's outcomes that close its card: forgotten
/// and kept (a new ask shows a card of its own).
pub const CLOSES_CARD: [(&str, &str); 2] = [("forgot", "forgotten"), (KEPT_MEMORY, "kept")];

/// `forget`'s refusal when nothing matches: Bot didn't find one (never
/// that nothing like it is kept: "what I like to be called" shares no
/// word with "Your name is …"), where everything is, by the screen's own
/// name, and what "don't forget" asks (the gate: the model took it for
/// forget).
/// 0.5.11 (the coordinator's reading: "don't forget X" asks to keep X):
/// `forget` found nothing, and the user's own message asks not to forget
/// ([`crate::features::bot::search::asks_not_to_forget`]): keep it. The
/// loop ends on its found-nothing line only for [`FORGET_NONE`], so this
/// turn goes on to the model's `remember`.
pub(crate) const FORGET_KEEP: &str = "the user asked you not to forget this, so it is something to keep, not to forget: call remember with their words";

/// The refusal when `forget` found nothing: [`FORGET_KEEP`] when the
/// user's own message asks not to forget, else [`FORGET_NONE`].
fn none_found(cx: &ToolCx<'_>) -> ToolError {
    let keep = cx
        .user_words
        .last()
        .is_some_and(|m| crate::features::bot::search::asks_not_to_forget(m));
    ToolError::Refused(if keep { FORGET_KEEP } else { FORGET_NONE })
}

pub(crate) const FORGET_NONE: &str = "no memory the user gave was found for those words: say you didn't find one, and that everything you keep is in What Bot remembers; \"don't forget X\" asks you to keep X: call remember with their words";

/// The memory `forget` means when no handle named one: by the user's
/// words, else by their own last message, else by the name passed as a
/// handle when they said it ("blog-rss"), else, when
/// the words only point ("forget that"), by what the user said before,
/// newest first. 0.5.7 (P3 run, must 19: "forget that", right after
/// "remember: call blog-rss the feed thing", was refused: the model
/// passed the session's name, and "forget that" shares no word with it).
fn found_memories(args: &ForgetArgs, cx: &ToolCx<'_>) -> Result<Found, ToolError> {
    // 0.5.11 (the coordinator, after p9: "forget what I just told you"
    // came with five memories' own words as `words`, and the card showed
    // memories the user never named): the words pick a memory only when
    // the user's own message holds them, as a handle's name does (with no
    // message known, a call without a conversation, the words stand).
    // Words that only point ("what I just told you") pick nothing here:
    // what they point at is what was said before, below.
    let mine = cx
        .user_words
        .last()
        .map(std::slice::from_ref)
        .unwrap_or_default();
    let theirs =
        if (mine.is_empty() || said_by_user(&args.words, mine)) && !only_points(&args.words) {
            args.words.as_str()
        } else {
            ""
        };
    let found = best_memories(theirs, cx)?;
    if !found.choices.is_empty() {
        return Ok(found);
    }
    // 0.5.11 (the coordinator, after the real runs: "forget what I like to
    // be called" came with words that matched nothing and the made-up
    // handle "Work", and the card showed the two work notes): the user's
    // own last message, read the same way (the model may have shortened or
    // translated it); then the handle's name only when the user said its
    // words in this conversation ("blog-rss", a message earlier).
    if let Some(last) = cx.user_words.last().filter(|m| !only_points(m)) {
        let found = best_memories(last, cx)?;
        if !found.choices.is_empty() {
            return Ok(found);
        }
    }
    // 0.5.11 (the coordinator, after the final p9k runs: the model's ref
    // "Rosa", said earlier in the conversation, won over the api note the
    // user had just told Bot): when the user's own message only points
    // ("forget that", "forget what I just told you"), what they said
    // before comes first, newest first, and a handle's name only after.
    let points = cx.user_words.last().is_some_and(|m| only_points(m));
    if points {
        if let Some(found) = said_before(cx)? {
            return Ok(found);
        }
    }
    if let Some(name) = given(&args.handle).filter(|name| said_by_user(name, cx.user_words)) {
        let found = best_memories(name, cx)?;
        if !found.choices.is_empty() {
            return Ok(found);
        }
    }
    // Only the model's words point (the message didn't): what they said
    // before.
    if only_points(&args.words) && !points {
        if let Some(found) = said_before(cx)? {
            return Ok(found);
        }
    }
    Ok(found)
}

/// The memories the user's messages before the last one find, the newest
/// message first ("forget that" after "call me Rosa" finds the name; after
/// a note, then "thanks", the note).
fn said_before(cx: &ToolCx<'_>) -> Result<Option<Found>, ToolError> {
    for said in cx.user_words.iter().rev().skip(1) {
        let found = best_memories(said, cx)?;
        if !found.choices.is_empty() {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

/// Whether every word of `name` is in one thing the user said in this
/// conversation (a name the model made up is not: p7's "Work").
fn said_by_user(name: &str, said: &[String]) -> bool {
    let wanted = super::forget_reply::words(name);
    !wanted.is_empty()
        && said.iter().any(|s| {
            let theirs = super::forget_reply::words(s);
            wanted.iter().all(|w| theirs.contains(w))
        })
}

/// Whether a request to forget names nothing of its own ("forget that",
/// "please forget it", "forget what I just told you"): every word is in
/// the grammar's [`points_back`](crate::features::bot::agent::judged::grammar::Grammar::points_back)
/// class, either language's.
fn only_points(words: &str) -> bool {
    use crate::features::bot::agent::judged::grammar;
    let grammars = [&grammar::EN, &grammar::DE];
    let words: Vec<String> = words
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    // "forget me" points at nothing: a word that stands for the thing.
    let at = words
        .iter()
        .any(|w| grammars.iter().any(|g| g.points_at.contains(&w.as_str())));
    (words.is_empty() || at) && words.iter().all(|w| pointing(w, &grammars))
}

/// Whether `word` (lower case) is one of the grammars' pointing words.
fn pointing(
    word: &str,
    grammars: &[&crate::features::bot::agent::judged::grammar::Grammar],
) -> bool {
    grammars.iter().any(|g| g.points_back.contains(&word))
}

/// The most memories a forget card offers.
const FORGET_CHOICES: usize = 3;

/// The user's own memories (key and words) sharing words with `words`,
/// the most shared first (the first read on a tie), at most
/// [`FORGET_CHOICES`], and how many more matched; none when none shares
/// one. The count only orders the card: the user picks, so no threshold
/// decides.
fn best_memories(words: &str, cx: &ToolCx<'_>) -> Result<Found, ToolError> {
    // The search's own rows, then the newest of each kind (a kind's label
    // finds it, "meinen Namen", though its words don't hold it).
    let mut mine: Vec<(String, i64, String)> = Vec::new();
    for row in cx
        .reads
        .memories(words)?
        .into_iter()
        .chain(cx.reads.memories("")?)
    {
        if let Some(key) = row.memory_key.clone()
            && crate::features::bot::memory::forgettable(&key)
            && !mine.iter().any(|(k, _, _)| *k == key)
        {
            mine.push((key, row.at_ms.unwrap_or_default(), row.title));
        }
    }
    // 0.5.11 (the coordinator, on p9k: every memory reads "just now"):
    // between memories sharing as many words, the newest first by its
    // exact time, never by its kind's order.
    mine.sort_by_key(|(_, at, _)| std::cmp::Reverse(*at));
    let mine: Vec<(String, String)> = mine.into_iter().map(|(k, _, t)| (k, t)).collect();
    let mut choices = ranked(words, &mine);
    let more = choices.len().saturating_sub(FORGET_CHOICES);
    choices.truncate(FORGET_CHOICES);
    Ok(Found { choices, more })
}

/// `memories` sharing whole words with `words` (none of the little ones
/// every note has), the most shared first, ties in their order. A
/// memory's words include its kind's labels (the kind table's own data).
fn ranked(words: &str, memories: &[(String, String)]) -> Vec<(String, String)> {
    // 0.5.7 (the ablation run: "forget that" after "remember: call blog-rss
    // the feed thing" forgot "the stripe one", sharing "the"): whole
    // words, and none of the little ones every note has.
    const LITTLE: [&str; 12] = [
        "the", "and", "for", "that", "this", "with", "you", "your", "call", "remember", "forget",
        "about",
    ];
    let wanted: Vec<String> = super::forget_reply::words(words)
        .into_iter()
        .filter(|w| w.chars().count() > 2 && !LITTLE.contains(&w.as_str()))
        // 0.5.11: nor the words that only point ("what you said about the
        // api" is about the api).
        .filter(|w| {
            use crate::features::bot::agent::judged::grammar;
            !pointing(w, &[&grammar::EN, &grammar::DE])
        })
        .collect();
    let mut scored: Vec<(usize, &(String, String))> = memories
        .iter()
        .map(|memory| {
            let mut title = super::forget_reply::words(&memory.1);
            title.extend(crate::features::bot::memory::labels_of(&memory.0).map(str::to_owned));
            (wanted.iter().filter(|w| title.contains(w)).count(), memory)
        })
        .filter(|(shared, _)| *shared > 0)
        .collect();
    scored.sort_by_key(|(shared, _)| std::cmp::Reverse(*shared));
    scored
        .into_iter()
        .map(|(_, memory)| memory.clone())
        .collect()
}
