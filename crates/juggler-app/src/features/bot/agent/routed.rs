//! The answer check's two renumbering routes, moved out of `answer.rs`
//! whole (0.5.10, the file size budget): an answer whose cited rows are
//! all ones `account_usage` decided on, or ones a `count` made, is checked
//! over that numbering and its cites moved back.

use super::CheckCx;
use crate::features::ai::tools::Row;
use crate::features::bot::count;
use crate::features::bot::dto::{BotRowKind, BotWrittenPart};
use crate::features::bot::usage;

/// The usage route: when every row the answer cites is an Account
/// `account_usage` decided on, [`usage::check`] over that verdict, the
/// cites moved to its numbering and back.
pub(super) fn by_usage(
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
pub(super) fn by_count(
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
