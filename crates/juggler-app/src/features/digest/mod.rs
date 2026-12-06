//! The agent digest (AJ-E3712, D-132, ADR-0036 §1): every so often while
//! agents work, a few short lines on Home's feed saying what each agent
//! is on and what is notable, and one notification for the calm news it
//! carries, so seven agents finishing are one ping, not seven.
//!
//! - [`scheduler`]: the report's trigger state (ADR-0042 §2), event-driven
//!   and pure: whichever comes first, something important, a time of day
//!   or enough progress; none while the user is away and one on return.
//! - [`rollup`]: the non-AI digest, deterministic, every agent accounted
//!   for, needs and failures first, with round 3's rules on state words.
//!   It is a report's facts and needs lines, and, where no engine writes
//!   reports, AI Juggler's own summary under All (ADR-0042 §3.1).
//! - [`clock`]: the local day and quiet hours the triggers read.
//! - [`wrong`]: "This is wrong" about a line the model wrote (D-157).
//! - [`store`]: each digest on ADR-0037's store, kept 30 days.
//! - [`source`]: the feed's digest item, one more `FeedSource`.
//! - [`runtime`]: the thread, the facts gathered, the notification
//!   handed to the existing path (the batch, quiet hours, the user's
//!   kinds; "The digest" is off by default).
//!
//! Its input: what the observation bus hears (a session's states, its
//! ending, processes left, a crash's restart, the pool messages it sent
//! and the tasks it moved), the session rows (name, App, files changed),
//! and [`turn_facts`]: each turn that ended in the window, its tests and
//! the agent's own words (A's excerpt), read from the session's own
//! transcript through the feed's one turn reading (AJ-E3705, AJ-E3708)
//! while Last messages is on. What isn't known is left out.

pub mod clock;
mod outside;
pub mod rollup;
pub mod runtime;
pub mod scheduler;
pub mod source;
pub mod store;
pub mod turn_facts;
pub mod wrong;

pub use runtime::{Digests, carries_finishes};
