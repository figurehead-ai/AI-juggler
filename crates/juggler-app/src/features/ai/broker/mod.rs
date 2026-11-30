//! ADR-0041 (AJ-E3835, D-163): one AI broker, the only caller of an
//! engine. Every generation goes through one queue with priority lanes
//! (§4), one warm instance per model (§5), lanes 3 and 4 paused while the
//! Mac is busy and kept to a duty cycle (§6).
//!
//! | File | What it holds |
//! |---|---|
//! | [`queue`] | the scheduling rule: pure, no I/O, now passed in |
//! | [`pause`] | the busy-Mac pause and the duty cycle for lanes 3 and 4 |

pub mod pause;
pub mod queue;

use serde::{Deserialize, Serialize};

/// A request's lane (ADR-0041 §3): fixed by its job, never chosen per
/// call. Lower is sooner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lane {
    /// The question the user waits on (Bot's first step, a watch draft).
    Interactive = 1,
    /// An agent's later steps and sub-agents.
    Agent = 2,
    /// Attention work: the turn review that feeds Needs you.
    Attention = 3,
    /// Background: the feed's lines, the digest, background jobs.
    Background = 4,
}

impl Lane {
    /// Every lane, in order.
    pub const ALL: [Self; 4] = [
        Self::Interactive,
        Self::Agent,
        Self::Attention,
        Self::Background,
    ];

    /// Its number, 1 to 4 (logs and tests; never shown).
    #[must_use]
    pub const fn number(self) -> u8 {
        self as u8
    }

    /// The lane numbered `n` (1 to 4).
    #[must_use]
    pub const fn of_number(n: u8) -> Option<Self> {
        match n {
            1 => Some(Self::Interactive),
            2 => Some(Self::Agent),
            3 => Some(Self::Attention),
            4 => Some(Self::Background),
            _ => None,
        }
    }

    /// Lanes 3 and 4: capped at [`BG_OUTPUT_MAX`], paused while the Mac
    /// is busy, kept to the duty cycle.
    #[must_use]
    pub const fn background(self) -> bool {
        matches!(self, Self::Attention | Self::Background)
    }
}

/// The most output tokens a lane 3 or 4 request may ask for (ADR-0041
/// §4, the coordinating session's review): about 2 s of Apple's model warm
/// on the reference Mac, so a question waits for at most one such piece.
/// Work that needs more is split by its caller into pieces of this size.
pub const BG_OUTPUT_MAX: u32 = 192;

/// One generation at a time across the whole Mac (ADR-0041 §4); it rises
/// per engine only on a measurement.
pub const IN_FLIGHT_MAX: usize = 1;
