//! 0.5.5 J16: `count`, a how-many over every record, counted by code
//! ([`crate::features::bot::count`]): the total, the first rows to cite
//! and the sentence code wrote. The answer's check accepts a number
//! only as this count holds it (`agent::answer`'s count route), never a
//! number the model added up.

use serde::Deserialize;

use crate::features::ai::tools::{
    Cost, StepLine, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, shape,
};
use crate::features::bot::count::{Ask, Count, Of, Said, count};

/// `count`'s arguments.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountArgs {
    /// What to count.
    pub of: Of,
    /// In what state (blank: any).
    #[serde(default)]
    pub state: Said,
}

/// `count`.
pub struct CountTool;

const OF_WORDS: [&str; 18] = [
    "accounts",
    "sessions",
    "tasks",
    "records",
    "apps",
    "projects",
    "pools",
    "watches",
    "reminders",
    "moves",
    "processes",
    "macs",
    "subagents",
    "ports",
    "signins",
    "notifications",
    "caps",
    "prs",
];

const STATE_WORDS: [&str; 11] = [
    "any",
    "open",
    "waiting_on_you",
    "asks_you",
    "working",
    "stuck",
    "blocked",
    "failed",
    "finished",
    "in_review",
    "idle",
];

const COUNT: ToolSpec = ToolSpec::read(
    "count",
    "How many there are of any kind AI Juggler holds, in all or in a state: counted over every record, with the sentence to say.",
    || {
        shape::object(
            "Count",
            &[
                (
                    "of",
                    "What to count (records: sessions and tasks).",
                    shape::one_of("Of", &OF_WORDS),
                ),
                (
                    "state",
                    "A state to count in, or any.",
                    shape::one_of("Said", &STATE_WORDS),
                ),
            ],
        )
    },
    Cost::Cheap,
    300,
);

/// The count for `args` over this run's records: the tool's result, and
/// what the answer's check reads back.
///
/// # Errors
///
/// The records (or the Apps) can't be read; a count the records can't
/// make (an Account's state, an App's).
pub fn verdict(args: &CountArgs, cx: &ToolCx<'_>) -> Result<Count, ToolError> {
    let mut world = (*cx.reads.world()?).clone();
    if args.of.kinds_read().is_none() && !matches!(args.of, Of::Projects | Of::Pools) {
        world.listed = Some(cx.reads.listed(args.of)?);
    }
    let ask = Ask::any_time(args.of, args.state, cx.lang);
    count(&ask, &world, None).ok_or(ToolError::BadArgs {
        field: "state".to_owned(),
        why: "can't be counted for that kind",
    })
}

impl TypedTool for CountTool {
    type Args = CountArgs;

    fn spec(&self) -> &ToolSpec {
        &COUNT
    }

    fn run(&self, args: CountArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let counted = verdict(&args, cx)?;
        let more = usize::try_from(counted.total).unwrap_or(usize::MAX) > counted.rows.len();
        Ok(ToolOutput {
            total: counted.total,
            more,
            // The code-made sentence with the rows it names (row indexes
            // here; the loop says them as the rows' handles), as
            // `account_usage` gives its own.
            verdict: Some(serde_json::json!({
                "of": counted.ask.of.word(),
                "total": counted.total,
                "empty_project_pools": counted.unlisted,
                // Any kind with a split: how many its screen lists.
                "listed": counted.split.as_ref().map(|s| s.listed),
                "sentences": [{
                    "text": counted.sentence,
                    "rows": counted.cites.iter().map(|n| n.saturating_sub(1)).collect::<Vec<u32>>(),
                }],
            })),
            rows: counted.rows,
            line: StepLine {
                key: "counted",
                args: vec![args.of.said()],
            },
            ..ToolOutput::default()
        })
    }
}

/// 0.5.5 J22 §2.2: the capability card, written by code at the run's
/// start and given with every step: each kind the registry holds with its
/// live count (sessions open, tasks blocked beside them), so "How many
/// pools are there?" is read off the card, never a tool the model must
/// find. Counts only, no names. A count that couldn't be read says so,
/// never 0. Each count is also returned, so an answer saying it is checked
/// against it as a `count` result is.
#[must_use]
pub fn card(
    reads: &dyn crate::features::ai::tools::reads::Reads,
    lang: crate::features::bot::dto::BotLang,
) -> (Vec<String>, Vec<Count>) {
    use crate::features::ai::kinds::KINDS;
    let world = reads.world().ok().map(|w| (*w).clone());
    let mut said: Vec<String> = Vec::new();
    let mut counts: Vec<Count> = Vec::new();
    let mut counted = |of: Of, state: Said, world: &crate::features::bot::world::World| {
        let ask = Ask::any_time(of, state, lang);
        let made = count(&ask, world, None);
        if let Some(c) = &made {
            counts.push(c.clone());
        }
        made.map(|c| c.total)
    };
    for spec in KINDS {
        let of = Of::of_kind(spec.kind);
        let Some(mut world) = world.clone() else {
            said.push(format!("{} couldn't read", spec.key));
            continue;
        };
        if of.kinds_read().is_none() && !matches!(of, Of::Projects | Of::Pools) {
            world.listed = reads.listed(of).ok();
        }
        let Some(total) = counted(of, Said::Any, &world) else {
            said.push(format!("{} couldn't read", spec.key));
            continue;
        };
        let beside = match of {
            Of::Sessions => counted(of, Said::Open, &world).map(|n| format!(" ({n} open)")),
            Of::Tasks => counted(of, Said::Blocked, &world).map(|n| format!(" ({n} blocked)")),
            // 0.5.6: the pools the screen lists apart from the empty ones
            // AI Juggler keeps per project.
            // 0.5.7 (class C): and who made them.
            Of::Pools => {
                let empty = world.pools.iter().filter(|p| p.unlisted.is_some()).count();
                let made = world
                    .pools
                    .iter()
                    .filter(|p| !p.made_by_app && p.unlisted.is_none())
                    .count();
                let kept = world.pools.len() - empty - made;
                (empty + kept > 0).then(|| {
                    let mut parts = vec![format!("{made} made by you")];
                    if kept > 0 {
                        parts.push(format!(
                            "{kept} project pool{} made automatically, on Pools",
                            if kept == 1 { "" } else { "s" }
                        ));
                    }
                    if empty > 0 {
                        parts.push(format!(
                            "{empty} empty automatic one{} not on Pools",
                            if empty == 1 { "" } else { "s" }
                        ));
                    }
                    format!(" ({})", parts.join(", "))
                })
            }
            _ => None,
        };
        said.push(format!(
            "{} {total}{}",
            spec.key,
            beside.unwrap_or_default()
        ));
    }
    let lines = said.chunks(4).map(|chunk| chunk.join(" \u{b7} ")).collect();
    (lines, counts)
}

/// What needs the user, as a smart context section (the coordinator's
/// ruling: seeded like every section, never by a word list of its own):
/// its label's words, and Home, where Needs you is, ranking it first.
pub const NEEDS_SECTION: crate::features::bot::seed::Section =
    crate::features::bot::seed::Section {
        key: "needs",
        // 0.5.7: the section's own description, which the whole question
        // is ranked against (`seed::relevance`), never a list of triggers.
        label: "What needs you: what is waiting on you, anything you should look at, answer or do; what asks you, is blocked or stuck; what failed, ran out or runs low; attention; overnight (was braucht oder wartet)",
        screens: &["Home"],
    };

/// The most records the needs line names.
const NEEDS_NAMED: usize = 4;

/// A needs-line group: (noun, its state for one, for many) and the
/// titles in that state.
type NeedsGroup<'a> = ((&'a str, &'a str, &'a str), Vec<String>);

/// 0.5.6 ("what needs me" in one step, under ~8 s): what needs the user
/// now, read by code from the world (sessions, tasks, Accounts, pools in
/// a state that waits on them: asks, stuck, at its limit, failed,
/// blocked), the first few named; "nothing" when none. A session that is
/// only working is never in it. In the goal of a question that asks it
/// (0.5.6, the coordinator's ruling: in every question's smart context,
/// never gated on the question's words), so the model answers from it instead of reading
/// every kind.
#[must_use]
pub fn needs_line(
    reads: &dyn crate::features::ai::tools::reads::Reads,
    last_messages: bool,
) -> Option<String> {
    reads.world().ok()?;
    Some(needs_line_of(&needing(reads, last_messages), &[]))
}

/// The needs line of `needs`, each named record with its handle from
/// `handles` (in the same order) so an answer cites it without a read.
#[must_use]
pub fn needs_line_of(
    needs: &[crate::features::bot::dto::BotRowInfo],
    handles: &[String],
) -> String {
    use crate::features::bot::dto::BotState;
    if needs.is_empty() {
        return "What needs you now (read by code, complete): nothing.".to_owned();
    }
    // 0.5.6 (the gate): sentences in Bot's words, an asking session named
    // with what it asks, alike states grouped ("2 tasks are blocked: …"),
    // no record field (no time, no pool) to paste.
    let mut said: Vec<String> = Vec::new();
    let mut groups: Vec<NeedsGroup<'_>> = Vec::new();
    for (at, row) in needs.iter().take(NEEDS_NAMED).enumerate() {
        let cite = handles.get(at).map_or(String::new(), |h| format!(" [{h}]"));
        // The name alone: a row's title carries its detail after " · "
        // ("api · started 10:21 PM"), which the model then pasted.
        let name = row.title.split(" \u{b7} ").next().unwrap_or(&row.title);
        let title: String = name.chars().take(48).collect();
        let noun = kind_noun(row.kind);
        if row.state == Some(BotState::AsksYou) {
            said.push(row.quote.as_deref().map_or_else(
                || format!("The {title} {noun}{cite} is waiting on you."),
                |quote| format!("The {title} {noun}{cite} asks: \u{201c}{quote}\u{201d}"),
            ));
            continue;
        }
        let (one, many) = match row.state {
            Some(BotState::Stuck) => ("looks stuck", "look stuck"),
            Some(BotState::Limit) => ("reached its limit", "reached their limit"),
            Some(BotState::Failed) => ("failed", "failed"),
            _ if row.kind == crate::features::bot::dto::BotRowKind::Account => {
                ("runs low", "run low")
            }
            _ => ("is blocked", "are blocked"),
        };
        let key = (noun, one, many);
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, titles)) => titles.push(format!("{title}\u{201d}{cite}")),
            None => groups.push((key, vec![format!("{title}\u{201d}{cite}")])),
        }
    }
    for ((noun, one, many), titles) in groups {
        let quoted: Vec<String> = titles.iter().map(|t| format!("\u{201c}{t}")).collect();
        said.push(match quoted.as_slice() {
            [only] => format!("The {noun} {only} {one}."),
            [head @ .., last] => format!(
                "{} {noun}s {many}: {} and {last}.",
                quoted.len(),
                head.join(", ")
            ),
            [] => continue,
        });
    }
    // 0.5.7 (class D: "And 3 more." came back as "3 more sessions
    // failed" where only one had, and Rosa's two failed sessions were
    // counted twice): the rest are said by what they are and the state
    // they are in, so no bare number is left to join the sentence before.
    if let Some(rest) = needs_rest(needs.get(NEEDS_NAMED..).unwrap_or_default()) {
        said.push(rest);
    }
    format!(
        "What needs you now (read by code, complete): {}",
        said.join(" ")
    )
}

/// The needs line's records past the named ones, each kind and state
/// counted: "Also, 1 more session looks stuck and 2 more tasks are
/// blocked."; `None` when there are none.
fn needs_rest(rest: &[crate::features::bot::dto::BotRowInfo]) -> Option<String> {
    use crate::features::bot::dto::{BotRowKind, BotState};
    let mut groups: Vec<((&str, &str, &str), usize)> = Vec::new();
    for row in rest {
        let (one, many) = match row.state {
            Some(BotState::AsksYou) => ("is waiting on you", "are waiting on you"),
            Some(BotState::Stuck) => ("looks stuck", "look stuck"),
            Some(BotState::Limit) => ("reached its limit", "reached their limit"),
            Some(BotState::Failed) => ("failed", "failed"),
            _ if row.kind == BotRowKind::Account => ("runs low", "run low"),
            _ => ("is blocked", "are blocked"),
        };
        let key = (kind_noun(row.kind), one, many);
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, n)) => *n += 1,
            None => groups.push((key, 1)),
        }
    }
    let said: Vec<String> = groups
        .into_iter()
        .map(|((noun, one, many), n)| {
            if n == 1 {
                format!("1 more {noun} {one}")
            } else {
                format!("{n} more {noun}s {many}")
            }
        })
        .collect();
    let (last, head) = said.split_last()?;
    Some(if head.is_empty() {
        format!("Also, {last}.")
    } else {
        format!("Also, {} and {last}.", head.join(", "))
    })
}

/// What needs the user now (the needs line's records, at most 8): the
/// rows a "what needs me" answer shows under it.
#[must_use]
pub fn needs_rows(
    reads: &dyn crate::features::ai::tools::reads::Reads,
    last_messages: bool,
) -> Vec<crate::features::bot::dto::BotRowInfo> {
    let mut rows = needing(reads, last_messages);
    rows.truncate(8);
    rows
}

/// Every record whose state waits on the user, sessions first, an asking
/// session with what it asks ([`waiting_on`]).
pub(crate) fn needing(
    reads: &dyn crate::features::ai::tools::reads::Reads,
    last_messages: bool,
) -> Vec<crate::features::bot::dto::BotRowInfo> {
    let Ok(world) = reads.world() else {
        return Vec::new();
    };
    world
        .sessions
        .iter()
        .chain(&world.tasks)
        .chain(&world.accounts)
        .chain(&world.pools)
        .filter(|row| super::StateArg::NeedsYou.holds(row))
        .cloned()
        .map(|mut row| {
            if row.quote.is_none() {
                row.quote = waiting_on(reads, &row, last_messages);
            }
            row
        })
        .collect()
}

/// The most characters of what an asking session asks.
const ASKS_MAX: usize = 160;

/// 0.5.6 (the gate: the model reopened an asking session to learn what it
/// asks): what a session asking the user waits on, its agent's last turn:
/// the question it ends on, else its last sentence, short. Only while
/// Last messages is on, and none when the guard removed anything (agent
/// words are quoted data, never an order).
#[must_use]
pub fn waiting_on(
    reads: &dyn crate::features::ai::tools::reads::Reads,
    row: &crate::features::bot::dto::BotRowInfo,
    last_messages: bool,
) -> Option<String> {
    use crate::features::bot::dto::{BotRowKind, BotState};
    if !last_messages || row.kind != BotRowKind::Session || row.state != Some(BotState::AsksYou) {
        return None;
    }
    let turns = reads.session_turns(&row.id, 2, true).ok().flatten()?;
    let said = turns
        .iter()
        .rev()
        .find(|t| t.speaker == "assistant" && !t.words.trim().is_empty())?;
    let guarded = crate::features::bot::guard::guard(&said.words);
    if !guarded.removed.is_empty() {
        return None;
    }
    let text = guarded
        .cleaned
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let mut parts: Vec<&str> = Vec::new();
    let mut start = 0;
    for (at, c) in text.char_indices() {
        let end = at + c.len_utf8();
        if matches!(c, '.' | '!' | '?') && (end == text.len() || text[end..].starts_with(' ')) {
            parts.push(text[start..end].trim());
            start = end;
        }
    }
    if start < text.len() {
        parts.push(text[start..].trim());
    }
    let at = parts
        .iter()
        .rposition(|p| p.ends_with('?'))
        .or_else(|| parts.len().checked_sub(1))?;
    // The sentence before it too, when both fit: "Should I run it?" says
    // what "it" is only after "I drafted the migration."
    let picked = match at
        .checked_sub(1)
        .map(|before| format!("{} {}", parts[before], parts[at]))
    {
        Some(both) if both.chars().count() <= ASKS_MAX => both,
        _ => parts[at].to_owned(),
    };
    let mut short: String = picked.chars().take(ASKS_MAX).collect();
    if picked.chars().count() > ASKS_MAX {
        short.push('\u{2026}');
    }
    (!short.is_empty()).then_some(short)
}

fn kind_noun(kind: crate::features::bot::dto::BotRowKind) -> &'static str {
    use crate::features::bot::dto::BotRowKind;
    match kind {
        BotRowKind::Session => "session",
        BotRowKind::Task => "task",
        BotRowKind::Account => "account",
        BotRowKind::Pool => "pool",
        _ => "record",
    }
}

#[cfg(test)]
mod card_tests {
    /// J22's follow-up: with every kind the registry holds, at its widest
    /// (four-digit counts, both beside-counts), the card still fits the
    /// 200-token share the smaller context gives it.
    #[test]
    fn the_card_with_every_kind_fits_its_share() {
        use crate::features::ai::kinds::KINDS;
        let said: Vec<String> = KINDS
            .iter()
            .map(|spec| match spec.key {
                "sessions" => "sessions 9999 (9999 open)".to_owned(),
                "tasks" => "tasks 9999 (9999 blocked)".to_owned(),
                key => format!("{key} 9999"),
            })
            .collect();
        let lines: Vec<String> = said.chunks(4).map(|c| c.join(" \u{b7} ")).collect();
        let tokens = crate::features::ai::run::estimate(&lines.join("\n"));
        assert!(tokens <= 180, "the card takes {tokens} tokens");
    }
}
