//! The smart context's line helpers (split from `seeded`, 0.5.10): a
//! record's quoted name and the records changed last. 0.5.11 (no keyword
//! routing): the kinds' complete listings went with the kind words that
//! chose them; a find's result is the listing.

pub(super) use crate::features::bot::names::quoted;

/// The records changed last, every one of them on a tie, in their order
/// (run 8, case 40: a stable sort said "Team" where `max_by_key` said
/// "Release", both changed at 2:01 AM).
pub(super) fn newest_rows(
    rows: &[crate::features::bot::dto::BotRowInfo],
) -> Vec<(i64, &crate::features::bot::dto::BotRowInfo)> {
    let timed: Vec<_> = rows
        .iter()
        .filter(|r| !r.name_hidden)
        .filter_map(|r| r.at_ms.map(|at| (at, r)))
        .collect();
    let Some(top) = timed.iter().map(|(at, _)| *at).max() else {
        return Vec::new();
    };
    timed.into_iter().filter(|(at, _)| *at == top).collect()
}
