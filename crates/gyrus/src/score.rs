//! The memory score (0.5.7, ADR-0038, 2026-12-07 amendment): one number per node
//! from how recently and how often it was used and how much it matters,
//! with the strength of the outcome it records stretching how slowly it
//! fades. The same score ranks what a context takes ([`crate::ops`]) and
//! moves nodes between tiers while dreaming ([`crate::dream`]).
//!
//! ```text
//! score    = 0.35 × recency + 0.25 × use + 0.40 × importance
//! recency  = 0.5 ^ (idle days / (half-life × stretch))
//! stretch  = 1 + 2 × intensity
//! use      = min(1, ln(1 + uses) / ln 21)
//! ```
//!
//! - **Importance** (0..=1) is how much it matters to the user's work: the
//!   kind's rule until something sets it, then the model's judgement
//!   while dreaming. What the user stated is 1, always.
//! - **Intensity** (0..=1, unsigned) is how strong the outcome was. It
//!   doesn't make a node more relevant today; it makes it fade slower (a
//!   30-day half-life becomes 90 at full strength) and can engrain it at
//!   once: [`ENGRAIN_MID`] puts it in mid, [`ENGRAIN_LONG`] in long.
//!   Failures and successes are weighed alike; the sign (valence) is kept
//!   for questions only.
//! - **Intensity fades** (Bot memory v2 §7.6, 0.5.10): what is stored is
//!   its strength when it last happened (`as_of`); every read takes it as
//!   of now, halved each half-life of the node
//!   ([`intensity_now`]: the node's own, an event kind's, else its
//!   kind's). A repeat adds to what is left of it, so a pattern that keeps
//!   happening stays strong and one that stopped calms down.
//! - **Pointers carry no score of their own** ([`crate::KindSpec::pointer`]):
//!   a thing the host reads live (a session, an account) has no intensity;
//!   what happened to it is a memory linked to it.
//! - **Tiers move with hysteresis:** up at [`UP_MID`] / [`UP_LONG`] (with
//!   the kind's use counts), down only once idle past the stretched
//!   demote time and below [`DOWN_LONG`] / [`DOWN_MID`], so a node near a
//!   line doesn't flap between passes.

use crate::index::NodeEntry;
use crate::pack::Pack;
use crate::types::{Authority, Tier};

const DAY_MS: f64 = 86_400_000.0;

/// The share of recency in the score.
pub const W_RECENCY: f64 = 0.35;
/// The share of use.
pub const W_USE: f64 = 0.25;
/// The share of importance (the largest: the signal time and use lack).
pub const W_IMPORTANCE: f64 = 0.40;
/// How far full intensity stretches the half-life (× (1 + 2)).
pub const STRETCH: f64 = 2.0;

/// Short → mid at this score (and the kind's use count).
pub const UP_MID: f32 = 0.55;
/// Mid → long at this score (and the kind's use count).
pub const UP_LONG: f32 = 0.70;
/// Long → mid only below this score (once idle past the demote time).
pub const DOWN_LONG: f32 = 0.50;
/// Mid → short only below this score (once idle past the demote time).
pub const DOWN_MID: f32 = 0.35;

/// An outcome this strong puts its node in mid at once.
pub const ENGRAIN_MID: f32 = 0.45;
/// An outcome this strong puts its node in long at once.
pub const ENGRAIN_LONG: f32 = 0.75;
/// Importance from which a node keeps its priority twice as long.
pub const IMPORTANT: f32 = 0.70;

/// Days since the later of its `as_of` and its last use.
#[must_use]
pub fn idle_days(entry: &NodeEntry, now: i64) -> f64 {
    let last = entry.last_used.unwrap_or(entry.as_of).max(entry.as_of);
    #[expect(
        clippy::cast_precision_loss,
        reason = "ages in ms fit an f64 well enough"
    )]
    let days = (now.saturating_sub(last).max(0) as f64) / DAY_MS;
    days
}

/// How much it matters: 1 for what the user stated, else as set (the
/// model's rating or a writer's rule), else the kind's rule.
#[must_use]
pub fn importance(pack: &Pack, entry: &NodeEntry) -> f32 {
    if entry.authority == Authority::User {
        return 1.0;
    }
    entry
        .importance
        .unwrap_or_else(|| pack.kind(entry.kind).map_or(0.3, |k| k.importance))
        .clamp(0.0, 1.0)
}

/// The node's half-life, days: its own (an event kind's), else its kind's.
#[must_use]
pub fn half_life(pack: &Pack, entry: &NodeEntry) -> f64 {
    entry.half_life.map_or_else(
        || pack.kind(entry.kind).map_or(30.0, |k| k.half_life_days),
        f64::from,
    )
}

/// Its kind is a pointer (no score of its own).
#[must_use]
pub fn is_pointer(pack: &Pack, entry: &NodeEntry) -> bool {
    pack.kind(entry.kind).is_some_and(|k| k.pointer)
}

/// Its outcome's strength as of `now`: the stored one, halved each
/// half-life since it last happened ([`as_of_now`] from `as_of`); 0 for
/// a pointer.
#[must_use]
pub fn intensity_now(pack: &Pack, entry: &NodeEntry, now: i64) -> f32 {
    if is_pointer(pack, entry) {
        return 0.0;
    }
    as_of_now(
        entry.intensity,
        now.saturating_sub(entry.as_of),
        half_life(pack, entry),
    )
}

/// How much its outcome stretches its fading now: 1 + 2 × its intensity
/// now.
#[must_use]
pub fn stretch(pack: &Pack, entry: &NodeEntry, now: i64) -> f64 {
    1.0 + STRETCH * f64::from(intensity_now(pack, entry, now).clamp(0.0, 1.0))
}

/// 0.5 ^ (idle days / (its half-life × stretch)).
#[must_use]
pub fn recency(pack: &Pack, entry: &NodeEntry, now: i64) -> f64 {
    0.5f64.powf(idle_days(entry, now) / (half_life(pack, entry) * stretch(pack, entry, now)))
}

/// `min(1, ln(1 + uses) / ln 21)`.
#[must_use]
pub fn use_share(entry: &NodeEntry) -> f64 {
    #[expect(clippy::cast_precision_loss, reason = "use counts are small")]
    let uses = entry.use_count.max(0) as f64;
    ((1.0 + uses).ln() / 21f64.ln()).min(1.0)
}

/// The score (see the module), 0..=1.
#[must_use]
#[expect(clippy::cast_possible_truncation, reason = "0..=1")]
pub fn score(pack: &Pack, entry: &NodeEntry, now: i64) -> f32 {
    (W_RECENCY * recency(pack, entry, now)
        + W_USE * use_share(entry)
        + W_IMPORTANCE * f64::from(importance(pack, entry)))
    .clamp(0.0, 1.0) as f32
}

/// `days` (a kind's demote or archive time), as this node holds out at
/// `now`: × its stretch, and twice as long again when it is important.
#[must_use]
pub fn hold_days(pack: &Pack, entry: &NodeEntry, days: f64, now: i64) -> f64 {
    let important = if importance(pack, entry) >= IMPORTANT {
        2.0
    } else {
        1.0
    };
    days * stretch(pack, entry, now) * important
}

/// An outcome's strength as of now: `x × 0.5 ^ (age days / the node
/// kind's half-life)`. An outcome read late (the first pass after an
/// upgrade reads months of notices) counts by when it happened, so only
/// recent outcomes engrain; an old one decays below [`crate::types::TRIVIAL`]
/// and adds nothing.
#[must_use]
#[expect(clippy::cast_possible_truncation, reason = "0..=1")]
pub fn as_of_now(x: f32, age_ms: i64, half_life_days: f64) -> f32 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "ages in ms fit an f64 well enough"
    )]
    let days = (age_ms.max(0) as f64) / DAY_MS;
    let half = if half_life_days > 0.0 {
        half_life_days
    } else {
        30.0
    };
    (f64::from(x.clamp(0.0, 1.0)) * 0.5f64.powf(days / half)) as f32
}

/// The tier its outcome engrains it in at `now`, if it is strong enough
/// still (never a pointer's).
#[must_use]
pub fn engrained(pack: &Pack, entry: &NodeEntry, now: i64) -> Option<Tier> {
    let x = intensity_now(pack, entry, now);
    if x >= ENGRAIN_LONG {
        Some(Tier::Long)
    } else if x >= ENGRAIN_MID {
        Some(Tier::Mid)
    } else {
        None
    }
}

/// Below this, an outcome has calmed down: the idle pass clears it
/// ([`crate::Op::Settle`]).
pub const SETTLED: f32 = 0.02;
