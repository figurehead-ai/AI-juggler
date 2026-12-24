//! 0.5.7 (D-TBD, the coordinator's ruling on follow-ups): **what the
//! conversation carries into every question's smart context**, built by
//! code from the topic's kept turns and the records now.
//!
//! - **Recent exchanges** (ADR-0037 §5.3's `recent turns`, never built
//!   for the loop before): the last [`RECENT`] questions with what Bot
//!   said then, so "how long", "do it" and "why?" have their thread.
//!   Older turns stay in the ledger ([`super::ledger`]), question only.
//!   0.5.11 (the maintainer's "What do you know about me ?", answered
//!   word for word as four days before, the old answer copied from the
//!   thread): Bot's own words go in only from **the current sitting**
//!   ([`SITTING_GAP_MS`]), and never the answer to an earlier question
//!   that asks the same thing as this one ([`Asked::again`]): asked again,
//!   it is asked to be answered again. An older or repeated turn gives its
//!   question and the records it talked about, never Bot's old words. By
//!   time and by the questions themselves, never by what the words say.
//!   The same rule (`joins`) decides which exchange joins what the
//!   smart context searches by meaning, and which records talked about
//!   seed it: an older sitting's are named in the conversation part only.
//! - **Talked about**: the records the last answers cited or named,
//!   newest turn first and, within a turn, in the order the answer named
//!   them ("first one" is the first one said). Each is read again from
//!   the records now (live over stored, ADR-0037 §3), so a state said
//!   then never passes as now.
//! - **The others of its kind**: when a record talked about is of a kind
//!   with only a few records (Accounts, usually), the rest of that kind;
//!   of a large kind (Sessions), the few open or needing the user. So
//!   "the other one" and "no, the business one" have their candidates in
//!   view (north star §1 step 3, expand by the kind).
//!
//! This is retrieval: it decides what the model sees, never the answer.

use juggler_core::storage::memory::Turn;

use super::dto::{BotRowInfo, BotRowKind};
use super::history::Meta;
use super::world::World;

/// How many of the newest turns go in with their answers.
pub const RECENT: usize = 3;
/// The most records talked about.
pub const TALKED_MAX: usize = 6;
/// The most other records of a small kind.
pub const OTHERS_MAX: usize = 4;
/// A kind with at most this many records lists the others.
const FEW: usize = 5;
/// The most words kept of an earlier answer.
const ANSWER_WORDS: usize = 45;
/// The most words kept of an earlier question.
const QUESTION_WORDS: usize = 20;

/// 0.5.11: a pause longer than this between one turn and the next (or
/// this question) ends a sitting: Bot's earlier words go in only from the
/// turns after the last such pause. Half an hour is the inactivity limit
/// web analytics count a visit by (a "session" ends after 30 minutes
/// idle): a follow-up ("and the other one?", "shorter please") comes
/// within minutes of the answer it follows, while a question after lunch
/// or the next day is a fresh look at the records, whose old answer may
/// be stale or wrong (the maintainer's was four days old). The questions
/// and the records talked about still go in, whatever their age.
pub const SITTING_GAP_MS: i64 = 30 * 60_000;

/// 0.5.11: an earlier question asks the same thing as this one when its
/// sentence vector is at least this near ([`super::meaning::cosine`] on
/// the engine's own embeddings). Picked from measured pairs on Apple's
/// sentence embeddings (`apple_embeddings_tell_a_question_asked_again`):
/// near questions that ask different things reach 0.93 ("how much is
/// left on Work?" / "… on Personal?" 0.932, "how much room on Work Max" /
/// "… Personal Max" 0.927, "how many sessions ran today?" / "…
/// yesterday?" 0.921), so meaning alone has no gap between them and a
/// reworded repeat ("Tell me what you know about me." 0.817). The bar
/// sits just above the highest different-thing pair: a near rewording
/// ("what do you remember about me?" 0.951) counts, the same words
/// retyped are caught by the words, and a looser rewording keeps its old
/// answer, as before. Follow-ups score 0.24 to 0.60. A false match only
/// drops Bot's earlier answer from the thread; its question and the
/// records talked about stay.
pub const SAME_MEANING: f32 = 0.94;

/// 0.5.11: this question against the conversation before it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    /// When it is asked, epoch ms.
    pub now_ms: i64,
    /// The ids of the earlier turns whose question asks the same thing
    /// ([`asked_again`]).
    pub again: Vec<String>,
}

/// 0.5.11: the newest [`RECENT`] kept turns whose question asks the same
/// thing as `question`: the same words (case, spacing and punctuation
/// aside), or the same meaning by `model`'s sentence embeddings (an
/// English question only, as the smart context's whole-prompt search;
/// [`SAME_MEANING`]). No embeddings: by the words alone.
#[must_use]
pub fn asked_again(
    model: &dyn super::model::BotModel,
    question: &str,
    lang: super::dto::BotLang,
    turns: &[Turn],
) -> Vec<String> {
    let recent: Vec<&Turn> = turns.iter().filter(|t| !t.redacted).take(RECENT).collect();
    if recent.is_empty() {
        return Vec::new();
    }
    let mut again: Vec<String> = recent
        .iter()
        .filter(|t| same_words(&t.question, question))
        .map(|t| t.id.clone())
        .collect();
    if lang != super::dto::BotLang::En {
        return again;
    }
    let mut texts = vec![question.to_owned()];
    texts.extend(recent.iter().map(|t| t.question.clone()));
    let Ok(vectors) = model.embed(&texts, "en") else {
        return again;
    };
    let Some((asked, earlier)) = vectors.split_first() else {
        return again;
    };
    if asked.sentence.is_empty() || earlier.len() != recent.len() {
        return again;
    }
    for (turn, vector) in recent.iter().zip(earlier) {
        if !vector.sentence.is_empty()
            && super::meaning::cosine(&asked.sentence, &vector.sentence) >= SAME_MEANING
            && !again.contains(&turn.id)
        {
            again.push(turn.id.clone());
        }
    }
    again
}

/// Whether `a` and `b` are the same words, case, spacing and punctuation
/// aside (in any language).
fn same_words(a: &str, b: &str) -> bool {
    use crate::features::review::lines::plain_words;
    let a = plain_words(a);
    !a.is_empty() && a == plain_words(b)
}

/// How many of `kept` (newest first) are in the current sitting: the
/// newest turns while no pause from one to the next, or from the newest
/// to `now_ms`, is longer than [`SITTING_GAP_MS`].
fn in_sitting(kept: &[&Turn], now_ms: i64) -> usize {
    let mut after = now_ms;
    let mut n = 0;
    for turn in kept {
        if after.saturating_sub(turn.at_ms) > SITTING_GAP_MS {
            break;
        }
        after = turn.at_ms;
        n += 1;
    }
    n
}

/// What the conversation carries.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Thread {
    /// The last exchanges, oldest first: the question and what Bot said.
    pub recent: Vec<(String, String)>,
    /// 0.5.11: for each of [`Self::recent`], whether it is of the
    /// current sitting and asks something else (`joins`): only such an
    /// exchange joins what the smart context searches by meaning.
    pub current: Vec<bool>,
    /// 0.5.11 (Bot debug log): for each of [`Self::recent`], why Bot's
    /// answer was left out of it, when the sitting rule left it out
    /// ("Bot's answer left out: older sitting (95 min ago)", "… same
    /// question asked again").
    pub left_out: Vec<Option<String>>,
    /// The records talked about in the current sitting, newest first, as
    /// they are now: they seed the smart context.
    pub talked: Vec<BotRowInfo>,
    /// 0.5.11 (the reviewer: an old conversation brought another day's
    /// records into "What do you know about me?"): the records talked
    /// about in an older sitting or under the same question, newest
    /// first, as they are now: named in the conversation part only (so
    /// "the other one" after lunch has something to point at), never a
    /// seed of the smart context, the room section or the others' lines.
    pub earlier: Vec<BotRowInfo>,
    /// The other records of a small kind talked about in the current
    /// sitting, as they are now.
    pub others: Vec<BotRowInfo>,
    /// Bot v3 §3.6: the lines the conversation's last answered turns were
    /// given that hold a figure, each with where it came from
    /// ([`super::given_before`]); read again by that key before a figure
    /// one of them holds is trusted.
    pub given: Vec<super::given_before::GivenBefore>,
}

/// 0.5.11: whether the kept turn `turn`, the `at`-th newest, joins this
/// question's context: it is of the current sitting (the newest
/// `sitting`, [`SITTING_GAP_MS`]) and asks something else than the
/// question now ([`Asked::again`]). The one rule for Bot's earlier words,
/// the records talked about and what the smart context searches by
/// meaning.
fn joins(at: usize, sitting: usize, turn: &Turn, asked: &Asked) -> bool {
    at < sitting && !asked.again.contains(&turn.id)
}

/// The thread of `turns` (the topic's kept turns, newest first) against
/// the records now, for the question `asked`: Bot's words and the
/// records talked about of the current sitting only (`joins`), never
/// those answering the same question before.
#[must_use]
pub fn thread(turns: &[Turn], world: Option<&World>, asked: &Asked) -> Thread {
    let kept: Vec<&Turn> = turns.iter().filter(|t| !t.redacted).collect();
    let sitting = in_sitting(&kept, asked.now_ms);
    let mut left_out: Vec<Option<String>> = Vec::new();
    let (recent, current): (Vec<(String, String)>, Vec<bool>) = kept
        .iter()
        .take(RECENT)
        .enumerate()
        .rev()
        .map(|(at, t)| {
            let joined = joins(at, sitting, t, asked);
            let said = if joined {
                cut_words(t.shown.as_deref().unwrap_or_default(), ANSWER_WORDS)
            } else {
                String::new()
            };
            left_out.push((!joined).then(|| {
                if at < sitting {
                    "Bot's answer left out: same question asked again".to_owned()
                } else {
                    format!(
                        "Bot's answer left out: older sitting ({} min ago)",
                        asked.now_ms.saturating_sub(t.at_ms) / 60_000
                    )
                }
            }));
            ((cut_words(&t.question, QUESTION_WORDS), said), joined)
        })
        .unzip();
    let mut talked: Vec<BotRowInfo> = Vec::new();
    let mut earlier: Vec<BotRowInfo> = Vec::new();
    let said = |list: &[BotRowInfo], row: &BotRowInfo| {
        list.iter().any(|t| t.kind == row.kind && t.id == row.id)
    };
    for (at, turn) in kept.iter().enumerate() {
        let joined = joins(at, sitting, turn, asked);
        for row in named_in(turn, world) {
            if said(&talked, &row) || said(&earlier, &row) {
                continue;
            }
            let list = if joined { &mut talked } else { &mut earlier };
            if list.len() < TALKED_MAX {
                list.push(row);
            }
        }
    }
    let others = world.map_or_else(Vec::new, |w| others_of(&talked, w));
    Thread {
        recent,
        current,
        left_out,
        talked,
        earlier,
        others,
        given: Vec::new(),
    }
}

/// `text`'s first `max` words on one line ("…" when cut).
fn cut_words(text: &str, max: usize) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut out = words
        .iter()
        .take(max)
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    if words.len() > max {
        out.push('\u{2026}');
    }
    out
}

/// A record's name without the detail its title carries after " · "
/// ("api · started 10:21 PM").
fn base_name(title: &str) -> &str {
    title.split(" \u{b7} ").next().unwrap_or(title).trim()
}

/// Every record a question may name, by kind (memories are the memory
/// tools' own; projects and Apps aren't rows).
fn records(world: &World) -> impl Iterator<Item = &BotRowInfo> {
    world
        .sessions
        .iter()
        .chain(&world.tasks)
        .chain(&world.accounts)
        .chain(&world.pools)
}

/// 0.5.11 (the reviewers on the install-shaped fixture's follow-ups:
/// "Lab" inside "Codex Lab", "1 Grok, 1 Opencode" and "how I work" each
/// pulled a record in): where `name` first stands in `text` **whole**:
/// as whole words, in its own case (a first letter raised or lowered at
/// the start of a sentence aside), never inside a longer record name said
/// there (`longer`: "Lab" in "Codex Lab"), and, for a name that is also
/// its tool's word (`quoted_only`: the Account "Grok" on Grok), only in
/// quotation marks, as a name is said, never as a tool counted.
fn position(text: &str, name: &str, longer: &[&str], quoted_only: bool) -> Option<usize> {
    let name = name.trim();
    if name.chars().count() < 3 {
        return None;
    }
    let joins = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    let opens = |c: char| matches!(c, '\u{201c}' | '"' | '\u{2018}' | '\'' | '\u{ab}');
    let closes = |c: char| matches!(c, '\u{201d}' | '"' | '\u{2019}' | '\'' | '\u{bb}');
    let same = |at: usize| -> bool {
        let Some(said) = text.get(at..at + name.len()) else {
            return false;
        };
        if said == name {
            return true;
        }
        // The first letter's case may differ only at a sentence's start.
        let starts = text[..at]
            .trim_end_matches(|c: char| c.is_whitespace() || opens(c))
            .chars()
            .next_back()
            .is_none_or(|c| matches!(c, '.' | '!' | '?' | ':' | '\n'));
        let mut a = said.chars();
        let mut b = name.chars();
        starts
            && a.next()
                .zip(b.next())
                .is_some_and(|(x, y)| x.to_lowercase().eq(y.to_lowercase()))
            && a.as_str() == b.as_str()
    };
    let inside_longer = |start: usize, end: usize| {
        longer.iter().any(|long| {
            text.char_indices().any(|(s, _)| {
                s <= start
                    && end <= s + long.len()
                    && text
                        .get(s..s + long.len())
                        .is_some_and(|t| t.eq_ignore_ascii_case(long))
            })
        })
    };
    for (start, _) in text.char_indices() {
        if !same(start) {
            continue;
        }
        let end = start + name.len();
        let before = text[..start].chars().next_back();
        let after = text[end..].chars().next();
        if before.is_some_and(joins) || after.is_some_and(joins) {
            continue;
        }
        if quoted_only && !(before.is_some_and(opens) && after.is_some_and(closes)) {
            continue;
        }
        if inside_longer(start, end) {
            continue;
        }
        return Some(start);
    }
    None
}

/// The records `turn`'s answer cited, chipped or named whole
/// ([`position`]), in the order the answer said them (then the cites'),
/// each as it is now. The question's words name none: an answer that
/// talked about a record names or cites it.
fn named_in(turn: &Turn, world: Option<&World>) -> Vec<BotRowInfo> {
    let answer = turn.shown.as_deref().unwrap_or_default();
    let all: Vec<&BotRowInfo> = world.map(|w| records(w).collect()).unwrap_or_default();
    let names: Vec<&str> = all.iter().map(|r| base_name(&r.title)).collect();
    // The record names that hold `name` inside them.
    let longer = |name: &str| -> Vec<&str> {
        names
            .iter()
            .copied()
            .filter(|n| n.len() > name.len() && n.to_lowercase().contains(&name.to_lowercase()))
            .collect()
    };
    // A name that is also its own tool's word ("Grok" on Grok).
    let tool_named = |row: &BotRowInfo| {
        row.provider
            .as_deref()
            .and_then(super::ready::tool_word)
            .is_some_and(|tool| tool.eq_ignore_ascii_case(base_name(&row.title)))
    };
    let at_of = |row: &BotRowInfo| {
        let name = base_name(&row.title);
        position(answer, name, &longer(name), tool_named(row))
    };
    let mut found: Vec<(usize, BotRowInfo)> = Vec::new();
    let mut add = |row: BotRowInfo, at: Option<usize>, fallback: usize| {
        if row.kind == BotRowKind::Memory || row.name_hidden {
            return;
        }
        if found
            .iter()
            .any(|(_, r)| r.kind == row.kind && r.id == row.id)
        {
            return;
        }
        found.push((at.unwrap_or(20_000 + fallback), row));
    };
    let cited: Vec<BotRowInfo> = serde_json::from_str(&turn.cites).unwrap_or_default();
    for (n, row) in cited.into_iter().enumerate() {
        let row = live(row, world);
        let at = at_of(&row);
        add(row, at, n);
    }
    let meta: Meta = serde_json::from_str(&turn.entities).unwrap_or_default();
    for (n, chip) in meta.refs.iter().enumerate() {
        if let Some(kind) = super::background::row_kind(chip.kind) {
            let row = live(
                super::world::empty_row(kind, chip.id.clone(), chip.name.clone()),
                world,
            );
            let at = at_of(&row);
            add(row, at, 100 + n);
        }
    }
    // Names said whole in the answer, each of one record only (a name
    // several records share says none of them).
    for (n, row) in all.iter().enumerate() {
        let name = base_name(&row.title);
        let shared = names
            .iter()
            .filter(|o| o.eq_ignore_ascii_case(name))
            .count()
            > 1;
        if shared || row.name_hidden {
            continue;
        }
        if let Some(at) = at_of(row) {
            add((*row).clone(), Some(at), 1_000 + n);
        }
    }
    found.sort_by_key(|(at, _)| *at);
    found.into_iter().map(|(_, row)| row).collect()
}

/// `row` as the records hold it now; one no longer read keeps only its
/// kind and name (a state of then never passes as now).
fn live(row: BotRowInfo, world: Option<&World>) -> BotRowInfo {
    // AJ-E3875: an Account kept by its folder's id (before 0.5.9) is now
    // the Account that folder is in.
    if let Some(now) = world.and_then(|w| {
        records(w).find(|r| r.kind == row.kind && (r.id == row.id || r.folders.contains(&row.id)))
    }) {
        return now.clone();
    }
    super::world::empty_row(row.kind, row.id, row.title)
}

/// The other records of each small kind talked about, as they are now.
fn others_of(talked: &[BotRowInfo], world: &World) -> Vec<BotRowInfo> {
    let mut out: Vec<BotRowInfo> = Vec::new();
    let mut kinds: Vec<BotRowKind> = Vec::new();
    for row in talked {
        if !kinds.contains(&row.kind) {
            kinds.push(row.kind);
        }
    }
    for kind in kinds {
        let mut of_kind: Vec<&BotRowInfo> = records(world).filter(|r| r.kind == kind).collect();
        if of_kind.len() > FEW {
            // A large kind (Sessions): the ones in play, open or needing
            // the user, are what "the other one" can mean (the bank's
            // S-C5: rsvp-form at its limit, login-with-google asking).
            of_kind.retain(|r| in_play(r));
            if of_kind.len() > FEW {
                continue;
            }
        }
        for row in &of_kind {
            if out.len() >= OTHERS_MAX {
                return out;
            }
            // A name several records share tells "the other one" nothing.
            let shared = of_kind
                .iter()
                .filter(|o| base_name(&o.title).eq_ignore_ascii_case(base_name(&row.title)))
                .count()
                > 1;
            if !shared && !talked.iter().any(|t| t.kind == row.kind && t.id == row.id) {
                out.push((*row).clone());
            }
        }
    }
    out
}

/// Whether `row` is open or needs the user.
fn in_play(row: &BotRowInfo) -> bool {
    row.state
        .is_some_and(|state| super::check::OPEN.contains(&state))
        || crate::features::bot::tools::StateArg::NeedsYou.holds(row)
}

#[cfg(test)]
#[path = "talked_tests.rs"]
mod tests;
