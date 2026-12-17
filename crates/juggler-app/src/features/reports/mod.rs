//! Bot reports (ADR-0042, D-169): one cross-account report on whichever
//! comes first, something important, a time of day or enough progress.
//!
//! - **The trigger state** is the digest's scheduler, extended
//!   ([`crate::features::digest::scheduler`]): the window, the three
//!   triggers, gaps, the daily cap, quiet hours and away.
//! - **The times of day** ([`slots`]): `Calendar` rows on the one
//!   scheduler (ADR-0039), handler `bot_report`, titled "Bot report" and
//!   shown in the Schedules list; each one that runs offers the trigger
//!   state a scheduled report.

pub mod briefer;
pub mod briefing;
pub mod check;
pub mod commands;
pub mod facts;
pub mod groups;
pub mod model;
pub mod next;
pub mod note_turns;
pub mod notes;
pub mod outcome;
pub mod outline;
pub mod prefs;
pub mod reader;
pub mod remembered;
pub mod runtime;
pub mod single;
pub mod slots;
pub mod source;
pub mod writer;

#[cfg(test)]
mod gate_case;
#[cfg(test)]
mod morning;
#[cfg(test)]
mod real_model_brief_tests;
#[cfg(test)]
mod real_model_loop_tests;
#[cfg(test)]
mod real_model_tests;
#[cfg(test)]
mod run11_brief_tests;
#[cfg(test)]
mod run12_note_tests;

#[cfg(test)]
pub(crate) mod fleet;
#[cfg(test)]
pub(crate) mod report_day;
