//! Bot (D-136, AJ-E3804..E3808, E3815, E3819): one continuous
//! conversation about what is going on in AI Juggler, in a docked panel
//! and a full page. It looks things up in AI Juggler's own records by
//! code, links every row to its source, says "I don't know" rather than
//! answering a nearby question, and acts only through a confirm card.

pub mod abilities;
pub mod about;
pub mod about_reports;
pub mod accounts;
pub mod acting;
pub mod agent;
pub mod background;
mod bind;
pub mod check;
pub mod claims;
pub mod clause;
pub mod clean;
pub mod commands;
pub mod cost;
pub mod count;
pub mod debug_log;
pub mod dream_log;
pub mod dto;
pub mod environment;
pub mod feature_nodes;
pub mod features;
#[cfg(test)]
mod gate_case;
#[cfg(test)]
pub(crate) mod gate_words;
pub mod general;
pub mod given_before;
pub mod graph_meaning;
pub mod guard;
pub mod history;
pub mod history_cache;
pub mod job_list;
pub mod jobs;
pub mod keyed;
pub mod ledger;
pub mod listed_more;
pub mod lookup;
#[cfg(test)]
pub(crate) mod matrix;
pub mod meaning;
pub mod memory;
pub mod memory_commands;
pub mod memory_map;
pub mod memory_screen;
pub mod mention;
pub mod model;
pub(crate) mod names;
pub mod open_card;
pub mod question;
pub mod ready;
pub(crate) mod repeats;
pub mod reply_lang;
pub mod report_card;
pub mod run_turn;
pub mod running;
pub mod search;
pub mod seed;
pub mod setup;
pub mod setup_commands;
pub mod status;
pub mod talked;
pub mod tools;
pub mod usage;
pub mod user_card;
#[cfg(test)]
mod user_card_tests;
pub mod watch_draft;
pub mod world;
#[cfg(test)]
mod world_facts_tests;
pub mod written;

#[cfg(test)]
mod capability_fixture;
#[cfg(test)]
pub(crate) mod fake;
#[cfg(test)]
mod fake_embeddings;
#[cfg(test)]
mod open_targets_tests;
#[cfg(test)]
pub(crate) mod personas;
#[cfg(test)]
mod real_model_guard_tests;
#[cfg(test)]
mod real_model_loop_tests;
#[cfg(test)]
pub(crate) mod real_model_tests;
#[cfg(test)]
mod router_boundary_tests;
#[cfg(test)]
mod setup_run11_tests;
#[cfg(test)]
mod setup_turn_tests;
#[cfg(test)]
pub(crate) mod tests;
