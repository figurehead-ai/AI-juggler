//! Bot (D-136, AJ-E3804..E3808, E3815, E3819): one continuous
//! conversation about what is going on in AI Juggler, in a docked panel
//! and a full page. It looks things up in AI Juggler's own records by
//! code, links every row to its source, says "I don't know" rather than
//! answering a nearby question, and acts only through a confirm card.

pub mod acts;
pub mod agent;
pub mod answer;
pub mod background;
mod bind;
mod by_code;
pub mod check;
pub mod claims;
pub mod clause;
pub mod clean;
pub mod commands;
pub mod count;
pub mod direct;
pub mod dto;
pub mod environment;
pub mod general;
pub mod guard;
pub mod history;
pub mod history_cache;
pub mod job_list;
pub mod jobs;
pub mod ledger;
pub mod listed_more;
pub mod lookup;
pub mod matrix;
#[cfg(test)]
pub(crate) mod matrix_facts;
#[cfg(test)]
pub(crate) mod matrix_score;
pub mod memory;
pub mod mention;
pub mod model;
pub mod planned;
pub mod planned_job;
pub mod question;
pub mod report_card;
pub mod run_turn;
pub mod running;
pub mod search;
pub mod status;
pub mod tools;
pub mod usage;
pub mod watch_draft;
pub mod world;
pub mod written;

#[cfg(test)]
mod capability_fixture;
#[cfg(test)]
pub(crate) mod fake;
#[cfg(test)]
mod real_model_guard_tests;
#[cfg(test)]
pub(crate) mod real_model_tests;
#[cfg(test)]
mod tests;
