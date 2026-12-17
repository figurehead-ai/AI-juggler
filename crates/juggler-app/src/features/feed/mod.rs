//! D-118 (AJ-E3702) — Home's activity feed: one read model over the
//! journals AI Juggler already keeps (F1), a page at a time.
//!
//! - [`page`]: the sources ([`page::FeedSource`], one per journal) read
//!   past the page's start, merged newest first; never a load-all.
//! - [`items`]: each journal's rows as items: their type, level (the one
//!   attention table, D-117), filter chip, and the keys that coalesce and
//!   roll them up. A rollup key carries the level, so nothing broken is
//!   ever folded into a quiet rollup.
//! - [`folds`]: a day's repeats of one notice as one item with its count
//!   (AJ-E3715), so a page of 30 is 30 things; the cursor stays exact.
//! - [`conversations`]: other apps' conversations, from the index: each
//!   turn that ended a post, at its transcript's own time (AJ-E3705).
//! - [`turns`]: each turn's end and what the turn was, read from its
//!   transcript (kept by the file's stamp, read from its end).
//! - [`changes`]: a turn's diff stat, from its session's own transcript
//!   (AJ-E3713 R6a; never git).
//! - [`excerpts`]: each item's excerpt from the sources its adapter
//!   declares (AJ-E3708: the turn-end hook's words, the tool's own
//!   history, its task list), and the local cache that keeps them.
//! - [`excerpt_text`]: what of the agent's own words a post shows (A's
//!   rules, eval-4), over [`structure`]'s caveats and failures.
//! - [`usage_days`]: each local day's usage, summed when a page reaches
//!   it (AJ-E3704 G6).
//! - [`shipped`]: what agents shipped (AJ-E3706): a pull request's card
//!   by its states, a folder's commits at a session's end.
//! - Facts only: every sentence is the window's (`ui/src/lib/feed-words.ts`).
//!
//! F2 (AJ-E3704, AJ-E3705) and F3 (AJ-E3706) add their journals as more
//! sources here, recorded by the modules that own those facts.

pub mod changes;
pub mod commands;
pub mod conversations;
pub mod dto;
pub mod excerpt_text;
pub mod excerpts;
pub mod folds;
pub mod items;
pub mod line;
pub mod page;
pub mod pick;
pub mod shipped;
pub mod structure;
pub mod summary;
pub mod turn_reads;
pub mod turns;
pub mod usage_days;

#[cfg(test)]
mod folds_tests;
#[cfg(test)]
pub(crate) mod tests;
