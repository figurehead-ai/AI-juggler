//! Tauri application shell (ADR-0001).
//!
//! Hosts the Tauri 2 commands and typed events that connect the webview UI (React +
//! `TypeScript`) to the Rust core, plus updater wiring (M5) and the desktop entry point. The
//! UI is a view: it holds no business logic; all state originates in Rust and arrives as
//! pre-aggregated, typed events (`docs/plan/QUALITY.md` §4).
//!
//! Must not know: any tool's files, names or formats (it asks the adapters)
//! or an operating system's specifics (it asks juggler-platform).

#![cfg_attr(
    test,
    allow(clippy::pedantic, clippy::unwrap_used, clippy::expect_used)
)]

pub mod activation;
pub mod app_relaunch;
pub mod app_ticks;
pub mod backup;
pub mod cloud_backup;
mod command_access;
pub use command_access::CommandAccess;
// AJ-E2019: writes ui/src/types/generated/commands.ts when the tests run.
#[cfg(test)]
mod command_types;
pub mod commands;
pub mod crash;
pub mod crash_native;
#[cfg(any(crash_sender, test))]
pub mod crash_send;
pub mod crash_sentry;
pub mod crossmachine;
pub mod ids;
pub mod startup;
#[cfg(test)]
mod test_support;
// The read-only test bridge (docs/qa/DEV-BRIDGE.md): debug builds with the `dev-bridge` feature only.
#[cfg(all(debug_assertions, feature = "dev-bridge"))]
pub mod dev_bridge;
pub mod edition;
pub mod env_overlay;
pub mod error;
pub mod error_log;
pub mod error_words;
pub mod events;
pub mod features;
pub mod figurehead;
pub mod fleet;
pub mod fleet_account;
pub mod focus;
pub mod handover;
pub mod held;
pub mod history;
pub mod identity;
pub mod import_report;
pub mod in_place;
pub mod ipc;
pub mod lab_scope;
pub mod launch_alert;
pub mod lifecycle;
pub mod link;
pub mod machine_alerts;
pub mod machine_health;
pub mod machine_memory;
pub mod machine_recommendations;
pub mod machine_tools;
pub mod main_window;
pub mod manage;
pub mod newer_data;
pub mod os_access;
pub mod os_prompts;
pub mod overnight;
pub mod paging;
pub mod parked;
pub mod picked;
pub mod preview;
pub mod quit;
pub mod remote;
pub mod running_setups;
pub mod settings_policy;
pub mod state;
pub mod terminal;
pub mod test_launch;
pub mod ticks;
pub mod transcript_readers;
pub mod transcript_text;
pub mod updates;
pub mod usage_pipeline;
pub mod usage_stats;
pub mod vault;
pub mod webview_guard;
pub mod window_frame;
pub mod worktree;

// Never in a release build: with the feature on, it doesn't compile.
#[cfg(all(feature = "dev-bridge", not(debug_assertions)))]
compile_error!("the `dev-bridge` feature is for debug builds only (docs/qa/DEV-BRIDGE.md)");

use crate::events::{AppEvent, EmitEvent as _};
use std::sync::Arc;

/// Name of the event emitted once the backend is ready; the payload is the `AppInfo` value.
pub const EVENT_APP_READY: &str = AppEvent::AppReady.name();

/// Name of the event carrying the refreshed session list.
pub const EVENT_SESSIONS_UPDATED: &str = AppEvent::SessionsUpdated.name();

/// Name of the 5 s resource tick (I-07/I-08 deltas, AJ-E401): one
/// coalesced payload per tick for every active Instance.
pub const EVENT_SESSIONS_RESOURCES: &str = AppEvent::SessionsResources.name();
/// This Mac (AJ-E1403) on the 5 s resource cadence.
pub const EVENT_THIS_MAC: &str = AppEvent::ThisMac.name();

/// Name of the 30 s quota tick (I-05 deltas, AJ-E401): one coalesced payload per tick;
/// per-Instance `quota` stays `null` until a feed exists (AJ-E606+).
pub const EVENT_SESSIONS_QUOTA: &str = AppEvent::SessionsQuota.name();

/// Name of the event emitted when the global "Go to instance…" hotkey fires (AJ-E414
/// Req.4): the payload is empty — the UI lists live instances itself.
pub const EVENT_GO_TO: &str = AppEvent::GoTo.name();

/// The app-settings key holding the "Go to instance…" hotkey binding.
pub const GO_TO_HOTKEY_KEY: &str = "go_to_hotkey";

/// Name of the live-preview frame event (AJ-E415): payload `PreviewFrameInfo`.
pub const EVENT_PREVIEW_FRAME: &str = AppEvent::PreviewFrame.name();

/// Name of the live-preview phase event (AJ-E415): payload `PreviewStateInfo`.
pub const EVENT_PREVIEW_STATE: &str = AppEvent::PreviewState.name();

/// Every IPC command, registered once, each with its [`CommandAccess`]:
/// the one table both the invoke handler and the read-only test bridge's
/// allowlist test come from. A new command is classed when it is added;
/// when in doubt it is `Write`.
macro_rules! app_commands {
    ($then:ident) => {
        $then! {
            Read  features::app::commands::app_info,
            // The first paint: the start's heavy work waits for it.
            Write features::app::commands::app_painted,
            Read  usage_stats::usage_stats_info,
            Write usage_stats::usage_stats_set,
            Write usage_stats::usage_stats_ui_event,
            Write usage_stats::usage_stats_ui_gauge,
            Write usage_stats::usage_stats_overview,
            Read  usage_stats::usage_stats_report,
            Write usage_stats::usage_stats_delete_local,
            Write usage_stats::usage_stats_open_docs,
            Write usage_stats::usage_stats_set_sync,
            Read  crash::crash_info,
            Write crash::crash_set,
            Write crash::crash_answer,
            // A screen's error to the crash-report path (kept only if allowed).
            Write crash::crash_ui_error,
            Read  features::quota::commands::usage_source_health,
            Read  features::cost::commands::cost_rollups,
            Read  features::cost::commands::cost_rows_page,
            Write features::cost::commands::cost_csv_export,
            Write features::pricing::commands::pricing_override_set,
            Write features::pricing::commands::pricing_override_clear,
            Read  features::pricing::commands::pricing_catalog_info,
            Read  features::quota::commands::quota_display,
            Read  features::quota::commands::quota_display_all,
            Read  features::quota::commands::quota_app_launch_block,
            Read  features::quota::unlinked::quota_unlinked_hits,
            Read  features::quota::capture::quota_capture_status,
            Read  features::quota::capture::quota_capture_preview,
            Write features::quota::capture::quota_capture_turn_on,
            Write features::quota::capture::quota_capture_turn_off,
            Read  features::quota::probe::quota_probe_status,
            Write features::quota::probe::quota_probe_turn_on,
            Write features::quota::probe::quota_probe_turn_off,
            Write features::quota::probe::quota_probe_run,
            Write features::app::uninstall::app_prepare_uninstall,
            Write features::account::commands::account_set_fee,
            Read  features::ranking::commands::ranking_rows,
            Write features::alerts::commands::alerts_tick,
            Write features::reset_queue::commands::reset_queue_queue,
            Read  features::reset_queue::commands::reset_queue_list,
            Write features::reset_queue::commands::reset_queue_dismiss,
            Read  features::harnesses::commands::harnesses_list,
            Read  features::harnesses::commands::harnesses_list_alias,
            Read  features::account::commands::accounts_list,
            Write features::account::commands::account_create,
            Read  features::account::commands::account_login_state,
            Read  features::account::commands::account_login_command,
            Read  features::environment::commands::environment_scan,
            Write features::account::commands::account_import,
            Write features::account::commands::account_use_original,
            Write manage::account_rename,
            Write manage::account_remove,
            Write manage::account_set_default,
            Write manage::project_set_default_account,
            Read  manage::account_audit,
            Write features::account::commands::source_inspect,
            Write features::isolation::commands::isolation_check,
            Write fleet::fleet_self,
            Write fleet::fleet_peers,
            Write fleet::fleet_unpair,
            Write fleet::fleet_set_label,
            Write fleet::fleet_reset_trust,
            Write fleet::fleet_reset_identity,
            Read  link::link_status,
            Write link::link_set_enabled,
            Write link::fleet_discovered,
            Write link::pairing::pairing_host_open,
            Write link::pairing::pairing_host_state,
            Write link::pairing::pairing_host_decide,
            Write link::pairing::pairing_host_close,
            Write link::pairing::pairing_re_enable,
            Write link::pairing::pairing_join_start,
            Read  link::pairing::pairing_join_state,
            Write link::pairing::pairing_join_decide,
            Write link::pairing::pairing_join_reset,
            Write figurehead::figurehead_status,
            Write figurehead::figurehead_link_start,
            Write figurehead::figurehead_link_poll,
            Write figurehead::figurehead_link_cancel,
            Write figurehead::figurehead_claim,
            Write figurehead::figurehead_refresh,
            Write figurehead::figurehead_rename,
            Write figurehead::figurehead_unlink,
            Write figurehead::figurehead_dismiss_notice,
            Write figurehead::figurehead_save_choices,
            Write figurehead::figurehead_open_page,
            Write remote::fleet_remote,
            Read  link::fleet_prompts,
            Write link::fleet_prompt_decide,
            Write fleet::fleet_set_permission,
            Write remote::fleet_remote_stop,
            Write remote::fleet_remote_focus,
            Write remote::fleet_remote_clean,
            Read  overnight::overnight_summary,
            Read  features::feed::commands::feed_page,
            Write features::feed::commands::feed_pr_look_up,
            Write features::feed::commands::prefs::feed_lean,
            Read  features::feed::commands::prefs::feed_leans,
            Write features::feed::commands::prefs::feed_unlean,
            Read  features::feed::summary::feed_line,
            Write features::feed::summary::feed_line_wrong,
            Write features::digest::wrong::digest_line_wrong,
            Write features::reports::commands::reports_react,
            Write features::reports::commands::reports_pin,
            Write features::reports::commands::reports_seen,
            Write features::reports::commands::reports_wrong,
            Write features::reports::commands::reports_opened,
            Write features::learning::commands::learning_opened,
            Write features::learning::commands::learning_opened_record,
            Read  features::reports::commands::reports_prefs_get,
            Read  features::reports::next::reports_next,
            Write features::reports::commands::reports_prefs_save,
            Write features::reports::commands::reports_prefs_forget,
            Read  features::learning::commands::learning_get,
            Write features::learning::commands::learning_forget,
            Write features::learning::commands::learning_forget_all,
            Write features::learning::commands::learning_set,
            Read  features::review::commands::review_turn,
            Read  features::review::commands::review_turn_ai,
            Write features::review::commands::review_wrong,
            Write features::bot::commands::bot_ask,
            Read  features::bot::setup_commands::bot_setup_get,
            Write features::bot::setup_commands::bot_setup_offered,
            Write features::bot::setup_commands::bot_setup_mark,
            Write features::bot::setup_commands::bot_setup_skip,
            Write features::bot::setup_commands::bot_setup_again,
            Write features::bot::commands::bot_stop,
            Write features::bot::commands::bot_job_start,
            Write features::bot::commands::bot_job_stop,
            Read  features::bot::commands::bot_run_steps,
            Read  features::bot::job_list::bot_jobs_live,
            Read  features::bot::mention::bot_mention,
            Read  features::bot::report_card::bot_report_rule,
            Read  features::bot::commands::bot_page,
            Read  features::bot::commands::bot_find,
            Read  features::bot::commands::bot_count,
            Read  features::bot::commands::bot_topic_usage,
            Write features::bot::commands::bot_new_topic,
            Write features::bot::commands::bot_clear,
            Write features::bot::commands::bot_wrong,
            Write features::bot::commands::bot_card_closed,
            Read  features::bot::commands::bot_memories,
            Write features::bot::commands::bot_forget,
            Read  features::bot::memory_commands::bot_memory_summary,
            Read  features::bot::memory_commands::bot_memory_page,
            Read  features::bot::memory_commands::bot_memory_subjects,
            Read  features::bot::memory_commands::bot_memory_detail,
            Read  features::bot::memory_commands::bot_world_neighbourhood,
            Read  features::bot::memory_commands::bot_dream_log_page,
            Write features::bot::memory_commands::bot_memory_forget_all,
            Write features::bot::memory_commands::bot_memory_forget_item,
            Read  features::bot::search::bot_search,
            Read  features::watches::commands::watches_list,
            Read  features::watches::commands::watches_catalogue,
            Read  features::watches::commands::watches_preview,
            Read  features::watches::commands::watches_summary,
            Write features::watches::commands::watches_create,
            Write features::watches::commands::watches_update,
            Write features::watches::commands::watches_pause,
            Write features::watches::commands::watches_remove,
            Write features::watches::commands::watches_restore,
            Write features::schedule::commands::schedule_remind,
            Read  features::schedule::commands::schedule_list,
            Read  features::schedule::commands::schedule_summary,
            Write features::schedule::commands::schedule_update,
            Write features::schedule::commands::schedule_pause,
            Write features::schedule::commands::schedule_pause_all,
            Write features::schedule::commands::schedule_remove,
            Write overnight::overnight_summary_seen,
            Write parked::instance_park,
            Write lifecycle::instance_mark_reviewed,
            Write fleet_account::fleet_account_macs,
            Write fleet_account::fleet_account_pin,
            Write cloud_backup::cloud_backup_status,
            Write cloud_backup::cloud_backup_set_schedule,
            Write cloud_backup::cloud_backup_now,
            Write cloud_backup::cloud_backup_list,
            Write cloud_backup::cloud_backup_prepare_restore,
            Write vault::vault_status,
            Write vault::vault_setup,
            Write vault::vault_confirm_saved,
            Write vault::vault_save_code,
            Write vault::vault_enter_code,
            Read  updates::update_status,
            Write updates::update_set_check_on_launch,
            Write updates::update_set_channel,
            Write updates::update_check,
            Write updates::update_install,
            Write updates::update_restart,
            Read  newer_data::going_back_options,
            Write newer_data::going_back_prepare,
            Write newer_data::going_back_open_releases,
            Write backup::backup_export,
            Write backup::backup_verify,
            Write backup::backup_restore,
            Write history::instance_archive,
            Write history::instance_unarchive,
            Write history::instance_delete_preview,
            Write history::instance_delete,
            Read  history::transcript_search,
            Read  history::instance_replay,
            Read  history::instance_replay_page,
            Read  features::sessions::commands::sessions_history,
            Read  history::account_storage,
            Write history::retention_set,
            Write history::retention_preview,
            Write history::retention_apply,
            Read  parked::parked_list,
            Write parked::parked_offers,
            Write parked::parked_dismiss,
            Write parked::parked_check_now,
            Write parked::parked_resume,
            Write worktree::isolation_offer,
            Write worktree::worktree_create,
            Write worktree::worktree_removal_preview,
            Write worktree::worktree_remove,
            Write worktree::git_status_refresh,
            Read  identity::identity_check,
            Write identity::account_forget_identity,
            Write crossmachine::fleet_switch_targets,
            Write crossmachine::fleet_switch_execute,
            Write crossmachine::fleet_switch_cancel,
            Write crossmachine::switch_back::fleet_switch_back_plan,
            Write crossmachine::switch_back::fleet_switch_back_execute,
            Read  crossmachine::switch_back::fleet_divergences,
            Write crossmachine::switch_back::fleet_divergence_keep_theirs,
            Read  features::funnel::commands::funnel_export,
            Write features::funnel::commands::funnel_event,
            Write features::expert::commands::expert_setup_info,
            Write features::expert::commands::expert_reveal,
            Write features::launch::commands::launch_recipe_env_get,
            Write features::launch::commands::launch_recipe_env_set,
            Write features::account::commands::login_open_web,
            Read  features::profile::commands::profiles_list,
            Read  features::profile::commands::profiles_list_alias,
            Write features::profile::commands::profile_create,
            Write features::profile::commands::profile_delete,
            Write features::launch::commands::launch_session,
            Read  features::sessions::commands::sessions_list,
            Read  features::sessions::commands::sessions_list_alias,
            Read  features::projects::commands::projects_list,
            Read  features::projects::commands::projects_page,
            Write features::projects::commands::projects_backfill,
            Write features::handover::commands::session_handover,
            Read  features::switch::commands::switch_preflight,
            Read  features::switch::moves::switch_move_offer,
            Write features::switch::moves::switch_move_execute,
            Write features::switch::moves::switch_move_undo,
            Write features::switch::moves::switch_move_finish,
            Write features::switch::moves::switch_move_delete_backup,
            Write features::switch::moves::switch_move_clear_old,
            Read  features::switch::moves::switch_move_backups,
            Read  features::switch::moves::switch_moves,
            Read  features::switch::moves::switch_ownership,
            Write features::switch::moves::switch_ownership_repair,
            Write features::switch::commands::switch_door_count,
            Read  features::switch_setup::switch_setup_check,
            Read  features::switch_space::switch_space_check,
            Read  features::switch_cut::switch_cut_preview,
            Read  features::switch_setup::switch_setup_list,
            Write features::switch_setup::switch_setup_apply,
            Write features::switch_setup::switch_setup_undo,
            Write features::switch_setup::switch_setup_forget,
            Write features::switch_setup::turn_ons::switch_setup_turn_ons,
            Write features::switch_setup::turn_ons::switch_setup_turn_on_dismiss,
            Write features::switch_setup::turn_ons::switch_setup_open,
            Read  features::account_settings::commands::account_settings_check,
            Write features::account_settings::commands::account_settings_apply,
            Write features::trust::commands::trust_open,
            Read  features::budgets::commands::budgets_list,
            Read  features::usage_history::commands::usage_history_summary,
            Read  features::usage_history::commands::usage_history_kept,
            Read  features::usage_history::commands::usage_history_sessions,
            Read  features::usage_history::commands::usage_history_cuts,
            Read  features::quality::commands::quality_rollup,
            Read  features::usage_history::commands::usage_history_wasted,
            Read  features::usage_history::commands::usage_history_first,
            Read  features::usage_history::commands::usage_history_limits,
            Read  features::usage_history::commands::usage_history_session,
            Write features::budgets::commands::budgets_save,
            Write features::budgets::commands::budgets_remove,
            Write features::budgets::commands::budgets_seen,
            Read  features::pools::commands::pools_list,
            Read  features::pools::commands::pools_members,
            Read  features::pools::commands::pools_place,
            Write features::pools::commands::pools_create,
            Write features::pools::commands::pools_rename,
            Write features::pools::commands::pools_delete,
            Write features::pools::commands::pools_move,
            Write features::pools::commands::pools_set_role,
            Write features::pools::commands::pools_set_access,
            Write features::pools::commands::pools_set_delivery,
            Write features::pools::commands::pools_set_spans_macs,
            Write features::pools::commands::pools_revoke_rule,
            Write features::pools::commands::pools_join,
            Write features::pools::commands::pools_leave,
            Write features::pools::commands::pools_set_scope,
            Write features::pools::commands::pools_set_sealed,
            Write features::pools::commands::pools_set_skip_held,
            Write features::pools::commands::pools_set_talk,
            Write features::pools::commands::pools_set_lead_next,
            Read  features::pools::commands::pools_rules,
            Read  features::pools::commands::pools_of_session,
            Read  features::pools::commands::pools_watched,
            Read  features::pools::commands::pools_edge_talk,
            Read  features::pools::commands::pools_switch_lines,
            Read  features::pools::commands::pools_canvas,
            Read  features::pools::commands::pools_canvas_previews,
            Write features::pools::commands::pools_canvas_place,
            Write features::pools::commands::pools_canvas_tidy,
            Read  features::messages::commands::messages_threads,
            Write features::messages::commands::messages_thread,
            Write features::messages::commands::messages_send,
            Write features::messages::commands::messages_deliver,
            Write features::messages::commands::messages_deliver_waiting,
            Write features::messages::commands::messages_set_thread,
            Write features::messages::commands::messages_set_pool,
            Read  features::messages::commands::messages_needs,
            Write features::messages::commands::messages_answer,
            Read  features::messages::commands::messages_docs,
            Read  features::messages::commands::messages_doc,
            Write features::messages::commands::messages_typing,
            Read  features::messages::commands::messages_search,
            Read  features::messages::commands::messages_links,
            Write features::messages::commands::messages_link,
            Read  features::tasks::commands::tasks_list,
            Read  features::tasks::commands::tasks_counts,
            Read  features::tasks::commands::tasks_across,
            Read  features::tasks::commands::tasks_across_counts,
            Read  features::tasks::commands::tasks_project_counts,
            Read  features::tasks::commands::tasks_plan,
            Read  features::tasks::commands::tasks_children,
            Read  features::tasks::commands::tasks_session,
            Read  features::tasks::commands::tasks_detail,
            Read  features::tasks::commands::tasks_history,
            Write features::tasks::commands::tasks_approve,
            Write features::tasks::commands::tasks_send_back,
            Write features::tasks::commands::tasks_free,
            Write features::tasks::commands::tasks_cancel,
            Read  features::tasks::commands::tasks_needs,
            Write features::tasks::commands::tasks_answer,
            Write features::tasks::commands::tasks_dismiss,
            Write features::tasks::commands::tasks_start,
            Write features::tasks::commands::tasks_look_up,
            Read  features::agent_bridge::commands::agent_bridge_get,
            Write features::agent_bridge::commands::agent_bridge_answer,
            Write features::agent_bridge::commands::agent_bridge_set,
            // AJ-E3013 (D-116): AI Juggler's connector in a desktop App, and
            // a pool's desktop members.
            Read  features::connector::commands::connector_preview,
            Write features::connector::commands::connector_add,
            Write features::connector::commands::connector_remove,
            Write features::connector::commands::connector_remove_anyway,
            Read  features::connector::commands::connector_status,
            Read  features::connector::commands::connector_desktop_members,
            Read  features::connector::commands::connector_desktop_sessions,
            Read  features::runtime::commands::runtime_get,
            Read  features::processes::commands::processes_page,
            Read  features::processes::commands::processes_counts,
            Read  features::processes::commands::processes_status,
            Write features::processes::commands::processes_mark,
            Read  features::processes::commands::processes_observed_verify,
            Write features::processes::commands::processes_observed_stop,
            Read  features::processes::commands::processes_history,
            Read  features::processes::commands::processes_dry_run,
            Read  features::processes::commands::processes_policy,
            Read  features::processes::commands::processes_snapshot,
            Write features::processes::commands::processes_reveal,
            Write features::processes::commands::processes_activity_monitor,
            Read  features::runtime::commands::runtime_asks,
            Write features::runtime::commands::runtime_answer,
            Write features::runtime::commands::runtime_send,
            // AJ-E3403: the composer: how a session can be answered, the
            // user's message to it (their Send only), the `@` list.
            Write features::reply::commands::reply_caps,
            Write features::reply::commands::reply_send,
            Write features::reply::commands::reply_files,
            Write features::runtime::commands::runtime_interrupt,
            Write features::runtime::commands::runtime_handover,
            Write features::runtime::pickup::runtime_resume,
            Write features::runtime::pickup::runtime_end,
            Read  features::runtime::trust::runtime_trust,
            Write features::runtime::trust::runtime_trust_choose,
            Read  features::runtime::commands::runtime_choices,
            Write features::runtime::commands::runtime_choose,
            Write features::runtime::commands::runtime_beta,
            Read  features::outside_search::commands::outside_search_status,
            Read  features::outside_search::commands::outside_search_estimate,
            Write features::outside_search::commands::outside_search_set,
            Read  features::cache::commands::cache_status,
            Write features::cache::commands::cache_set_on,
            Write features::cache::commands::cache_set_limit,
            Write features::cache::commands::cache_clear,
            Read  features::remote_config::commands::remote_config_values,
            Read  features::remote_config::commands::remote_config_about,
            Write features::remote_config::commands::remote_config_set_check,
            Read  features::notices::commands::notices_list,
            Write features::notices::commands::notices_dismiss,
            Read  features::ai::commands::ai_jobs,
            Write features::ai::commands::ai_beta_set,
            Write features::ai::commands::ai_job_pick_set,
            Read  features::ai::commands::ai_engine_status,
            Read  features::ai::commands::ai_broker_status,
            Write features::ai::commands::ai_engine_start,
            Read  features::ai::models::commands::ai_models_installed,
            Read  features::ai::models::commands::ai_models_catalog,
            Read  features::ai::models::commands::ai_engines_check,
            Write features::ai::models::commands::ai_open_system_page,
            Write features::ai::models::commands::ai_model_download_start,
            Write features::ai::models::commands::ai_model_download_cancel,
            Write features::ai::models::commands::ai_model_remove,
            Write features::ai::models::commands::ai_model_approve_extra,
            Write features::ai::models::commands::ai_model_decline_extra,
            Write features::switch::commands::switch_execute,
            Write features::switch::commands::switch_undo,
            Read  features::switch::commands::switch_back_plan,
            Write features::switch::commands::switch_back_execute,
            Read  features::switch::commands::switch_back_suggestions,
            Read  features::redaction::commands::redaction_policy_get,
            Write features::redaction::commands::redaction_policy_set_global,
            Write features::redaction::commands::redaction_policy_set_override,
            Read  features::switch::commands::switch_targets,
            Read  features::switch::commands::switch_graph_overview,
            Write features::switch::commands::epoch_resume,
            // AJ-E2908: an ended session continued on its own account.
            Write features::switch::commands::session_resume,
            Write features::packs::commands::pack_export,
            Write features::validation::commands::validation_matrix,
            Write features::validation::commands::validation_dogfood_record,
            Write features::providers::commands::providers_discover,
            Read  features::providers::commands::providers_capabilities,
            Write features::environment::commands::environment_scan_full,
            Write features::environment::commands::scan_cancel,
            Write features::environment::commands::recommendation_for,
            Write features::sessions::commands::stop_session,
            Read  features::dashboard::commands::dashboard_stats,
            Write features::terminal::commands::terminal_spawn_login,
            // AJ-E1553: the sign-ins, their pages and their outcomes.
            Read  features::sign_ins::commands::sign_ins_list,
            Write features::sign_ins::commands::sign_ins_open_page,
            Write features::sign_ins::commands::sign_ins_dismiss,
            Write features::terminal::commands::terminal_attach,
            Write features::terminal::commands::terminal_write,
            Write features::terminal::commands::terminal_resize,
            Write features::terminal::commands::terminal_kill,
            Write features::terminal::commands::terminal_snapshot,
            Write features::terminal::commands::terminal_open_link,
            Write features::terminal::commands::terminal_pop_out,
            Write features::terminal::commands::terminal_pop_in,
            Read  features::terminal::commands::terminal_windows,
            Read  features::quality::commands::instance_quality,
            Read  features::cleanup::commands::cleanup_audit_export,
            Read  features::port::commands::port_inventory,
            Read  features::launch::commands::launch_port_warning,
            Write features::kill::commands::kill_verify,
            Write features::kill::commands::kill_execute,
            Write features::kill::commands::kill_cancel,
            Read  features::kill::commands::kill_liveness,
            Read  features::cleanup::commands::cleanup_status,
            Write features::cleanup::commands::cleanup_pause_set,
            Write features::cleanup::commands::cleanup_tier2_decide,
            Write features::cleanup::commands::cleanup_resume_after_crash,
            Read  features::cleanup::commands::cleanup_tiers_get,
            Write features::cleanup::commands::cleanup_tiers_set,
            Write features::cleanup::commands::cleanup_alerts,
            Read  features::recovery::commands::recovery_summary_get,
            Write features::recovery::commands::recovery_summary_dismiss,
            Write features::account::commands::account_set_cleanup,
            Write features::account::commands::account_set_renewal,
            Write features::desktop::commands::desktop_launch,
            Write features::desktop::commands::desktop_focus,
            Read  features::app::commands::app_setting_get,
            Write features::app::commands::app_setting_set,
            Read  machine_health::machine_health,
            Read  machine_health::this_mac,
            Read  machine_health::machine_advice,
            Read  os_access::os_access_list,
            Write os_access::os_access_request,
            Write os_access::os_access_open_settings,
            Read  os_prompts::os_prompts_list,
            Read  os_prompts::os_prompt_status,
            Write os_prompts::os_prompt_prime,
            Write os_prompts::os_prompt_request,
            Write os_prompts::os_prompt_answer,
            // Relaunches the app: never from the read-only bridge.
            Write app_relaunch::app_relaunch,
            Read  settings_policy::notification_prefs_get,
            Write settings_policy::notification_prefs_set,
            Read  settings_policy::cleanup_default_get,
            Write settings_policy::cleanup_default_set,
            Write features::app::hotkey::app_go_to_hotkey_set,
            Write features::app::commands::open_accessibility_settings,
            Write features::preview::commands::preview_start,
            Write features::preview::commands::preview_stop,
            Write features::account::commands::account_set_preview_opt_in,
            // release/0.1 (AJ-E1503 quit; E1502 manage; E1504 session
            // prefs; E1525 tools; E1529 conversations; E1533 project git).
            Read  quit::app_quit_plan,
            Write quit::app_quit,
            Write quit::app_quit_ack,
            Write quit::app_quit_cancel,
            // D-112: the toast the first close that hid the window owes.
            Read  main_window::app_close_note_due,
            Write main_window::app_close_note_told,
            Read  settings_policy::session_prefs_get,
            Write settings_policy::session_prefs_set,
            Read  features::tools::commands::tools_catalog,
            Read  features::tool_updates::commands::tool_updates_status,
            Write features::tool_updates::commands::tool_updates_set_check,
            Write lifecycle::instance_unmark_reviewed,
            // AJ-E2910: Home's Mark all reviewed, and its Undo.
            Write lifecycle::instances_mark_reviewed,
            Write lifecycle::instances_unmark_reviewed,
            // F-K2-7a: every one its list holds, and its Undo.
            Write lifecycle::sessions_mark_reviewed,
            Write lifecycle::sessions_unmark_reviewed,
            Read  manage::editor_choices,
            Write manage::editor_set,
            Write manage::project_rename,
            Write manage::project_set_pinned,
            Write manage::project_forget,
            // Opens Finder or the editor: never from the read-only bridge.
            Write manage::project_open,
            Write manage::project_relocate,
            Write manage::session_rename,
            Write manage::session_set_pinned,
            Read  features::conversations::commands::conversations_list,
            Read  features::conversations::commands::conversations_building,
            Write features::conversations::commands::conversations_build_again,
            Read  features::conversations::commands::conversations_get,
            Read  features::conversations::commands::conversations_started,
            Read  features::conversations::commands::conversations_resume_command,
            // AJ-E2108: reads message text: never over the bridge.
            Write features::conversations::commands::conversations_last_messages,
            // 0.3.5 (ADR-0024): the conversation followed while its page
            // shows it (message text: never over the bridge).
            Write features::conversations::commands::conversations_follow,
            Write features::conversations::commands::conversations_unfollow,
            Write features::conversations::commands::conversations_keep,
            Write features::conversations::commands::conversations_earlier,
            // AJ-E3402: find in a conversation (its words: never over the
            // bridge).
            Write features::conversations::commands::conversations_find,
            // AJ-E3401: a call's detail and a conversation's pictures (its
            // words and images: never over the bridge); a link opened after
            // the user confirmed it; a picture saved where they pick.
            Write features::conversations::commands::conversations_call_detail,
            Write features::conversations::commands::conversations_image,
            Write features::conversations::commands::conversations_image_save,
            Write features::conversations::commands::conversations_open_link,
            // 0.4.1: AI Juggler's own Archive for another app's session.
            Write features::conversations::archive::conversations_archive,
            // AJ-E1520 (0.2): the Subagents tab (a session's words: like its
            // last messages, never served without the window).
            Write features::subagents::commands::subagents_list,
            Write features::subagents::commands::subagents_conversation,
            Write features::subagents::commands::subagents_follow,
            // AJ-E1520 (0.3): a subagent's page and a project's subagents
            // (their words, as the tab's).
            Write features::subagents::commands::subagents_detail,
            Write features::subagents::commands::subagents_project,
            Write features::conversations::commands::conversations_go_to,
            // Brings a running app forward (never launches it).
            Write features::conversations::commands::conversations_bring_forward,
            // 0.3.3: the apps and profiles remembered; Open starts one
            // that isn't running; Keep alive starts it again. Never from
            // the read-only bridge (each may start an app).
            // D-62 (AJ-E3204): the Apps; naming one changes nothing it runs.
            Read  features::apps::commands::apps_list,
            // AJ-E3505: the Floor's snapshot, for its list (reads only).
            Read  features::floor::commands::floor_snapshot,
            // AJ-E3517: one Floor list row's question or latest step, read
            // when the row is focused (the last-messages setting applies).
            Read  features::floor::card::floor_said,
            // AJ-E3501: opens the Floor's window (or brings it forward).
            Write features::floor::commands::floor_open,
            // AJ-E3511, AJ-E3512 (D-78): Settings › The Floor and the Floor list.
            Read  features::floor::controls::floor_settings,
            Write features::floor::controls::floor_setting_set,
            Write features::floor::controls::floor_recreate,
            Write features::floor::controls::floor_app_hidden_set,
            Read  features::floor::controls::floor_places,
            Write features::floor::controls::floor_reset_view,
            Write features::floor::controls::floor_show_app,
            // AJ-E3508: keeps a floor logo the window drew (a cache entry).
            Write features::floor::commands::floor_logo_put,
            Write features::apps::commands::apps_rename,
            Read  features::places::commands::places_list,
            Read  features::places::commands::places_find,
            // D-84: what AI Juggler found running, offered, never added by itself.
            Read  features::places::commands::places_offers,
            Write features::places::commands::places_offer_answer,
            // AJ-E2327: Choose its folder… (a picked folder only), and each
            // profile paired with its folder by evidence (first run's apps).
            Write features::places::commands::places_choose_folder,
            Read  features::places::commands::places_pairings,
            Write features::places::commands::places_open,
            // 0.3.8: quits and starts again one that lost its window when
            // macOS restarted its display (asked first, in the toast).
            Write features::places::commands::places_restart,
            // 0.5.1 F98: Quit…, a running App closed and left closed.
            Write features::places::commands::places_quit,
            Write features::places::commands::places_keep_alive,
            Write features::places::commands::places_forget,
            // AJ-E3203: the user's yes to reading the folder names beside
            // a profile; never from the read-only bridge.
            Read  features::places::commands::places_profiles,
            Write features::places::commands::places_profiles_set,
            // Launches a session: never from the read-only bridge.
            Write features::conversations::commands::conversations_continue,
            Read  features::subscriptions::commands::subscriptions_list,
            Write features::subscriptions::commands::subscriptions_rename,
            Write features::subscriptions::commands::subscriptions_set_term,
            // AJ-E1601: the services' published facts; no key, no secret.
            Read  features::service_accounts::commands::service_accounts_catalog,
            // Takes a key into the Keychain: never over the bridge.
            Write features::service_accounts::commands::service_accounts_add,
            Write features::service_accounts::commands::service_accounts_set_key,
            Read  features::sessions::commands::sessions_resume_command,
            Write features::sessions::commands::sessions_restart_choice_set,
            Read  features::sessions::commands::sessions_page,
            Read  features::sessions::commands::sessions_counts,
            Read  features::sessions::commands::sessions_facets,
            Read  features::relations::commands::relations_counts,
            Read  features::relations::commands::relations_related,
            Read  features::sessions::commands::sessions_get,
            Read  features::app::login_item::app_login_item_get,
            Write features::app::login_item::app_login_item_set,
            // AJ-E1517: reads the logs (scrubbed): never over the bridge.
            Write features::app::diagnostics::app_diagnostics_preview,
            Write features::app::diagnostics::app_diagnostics_export,
            // AJ-E2911/E2912: a bug report and debug mode read the logs
            // (scrubbed) and open a browser: never over the bridge.
            Write features::app::diagnostics::app_bug_report_preview,
            Write features::app::diagnostics::app_bug_report_compose,
            Write features::app::diagnostics::app_bug_report_open,
            Write features::app::diagnostics::app_debug_mode_get,
            Write features::app::diagnostics::app_debug_mode_set,
            Write features::app::diagnostics::app_debug_log_clear,
            Write features::app::diagnostics::app_debug_log_show,
            // 0.5.11: Bot debug log: what each Bot turn was given, on this
            // Mac only (never over the bridge, never in a report).
            Write features::bot::debug_log::bot_debug_log_get,
            Write features::bot::debug_log::bot_debug_log_set,
            Write features::bot::debug_log::bot_debug_log_clear,
            Write features::bot::debug_log::bot_debug_log_reveal,
            // AJ-E1511: reads a folder the user picked; starts a session.
            Write features::packs::packs_open_preview,
            Write features::packs::packs_open_start,
            // 0.3: what a switch's handover told the other tool. The line
            // is counts only; the handover is the conversation's words
            // (never over the bridge), and saving or revealing one writes
            // or opens Finder.
            Write features::handover::view::handover_summary,
            Write features::handover::view::handover_open,
            Write features::handover::view::handover_save,
            Write features::handover::view::handover_reveal,
            // AJ-E1515: what a paired Mac offers; starting there; usage by machine.
            Read  features::fleet::fleet_launch_options,
            Write features::fleet::fleet_launch_start,
            Read  features::fleet::fleet_usage_by_machine,
            Read  features::staging::staging_ready,
            Read  features::notifications::prefs::notifications_get,
            Write features::notifications::prefs::notifications_set,
            // AJ-E2501: the one notification model (the centre, banners,
            // bell); the window keeps Needs you in step with it.
            Read  features::notifications::commands::notifications_summary,
            Read  features::notifications::commands::notifications_page,
            Read  features::notifications::commands::notifications_mutes,
            // AJ-E2904: shows a system notification: never over the bridge.
            Write features::notifications::commands::notifications_send_test,
            Write features::notifications::commands::notifications_read,
            Write features::notifications::commands::notifications_snooze,
            Read  features::notifications::commands::notifications_snoozes,
            Write features::notifications::commands::notifications_dismiss,
            Write features::notifications::commands::notifications_mute,
            Write features::notifications::commands::notifications_unmute,
            // AJ-E2507: the user menu's name (the system's, never stored).
            Read  features::app::user::app_user_get,
            // Opens the browser: never from the read-only bridge.
            Write features::app::user::app_help_open,
            // Reads `git status` (the 2 s cache, like a session's).
            Read  features::projects::git::projects_git_status,
            Read  features::projects::icon::projects_icon_read,
            // D-38: an app's icon, read from its bundle on this Mac.
            Read  features::app_icons::app_icons_read,
            Write features::projects::mark::projects_mark_set,
            Read  features::project_sync::commands::project_sync_rules,
            Read  features::project_sync::commands::project_sync_diff,
            Write features::project_sync::commands::project_sync_apply,
            Read  features::project_sync::commands::project_sync_servers,
            Write features::project_sync::commands::project_sync_servers_apply,
            // AJ-E2003: the native pickers, from Rust; a pick is remembered
            // so a command can tell the user chose that path.
            Write picked::pick_path,
        }
    };
}

/// The registry as Tauri's invoke handler.
macro_rules! tauri_handler {
    ($($access:ident $($segment:ident)::+,)*) => {
        tauri::generate_handler![$($($segment)::+),*]
    };
}

/// The registry as data: `(module::function, access)`.
macro_rules! command_table {
    ($($access:ident $($segment:ident)::+,)*) => {
        &[$((stringify!($($segment)::+), CommandAccess::$access)),*]
    };
}

/// Every registered command and its access class (see [`CommandAccess`]).
pub const COMMANDS: &[(&str, CommandAccess)] = app_commands!(command_table);

/// Says `text` on stderr, for what happens before the app log exists
/// (resolving the data folder, the single-instance hand-over, a start that
/// can't go on) or in a process of AI Juggler's own that has no log (the
/// watchdog, the alert). Everything else goes through `tracing` (AJ-E2013).
#[allow(
    clippy::print_stderr,
    reason = "before the app log exists, stderr is the only place to say it"
)]
pub(crate) fn early_note(text: &str) {
    eprintln!("ai-juggler: {text}");
}

/// Builds and runs the desktop application.
#[allow(clippy::too_many_lines)] // the command registry is one flat list by design
pub fn run() {
    // A test's launch ends with its test, before anything runs here.
    test_launch::bind_to_launcher();
    // AJ-E1509: a launch that only watches for this app's crash.
    features::app::crash::watch_if_asked();
    // A launch that only shows another launch's "can't start" alert.
    launch_alert::show_if_asked();
    // 0.4.1: a launch that only shows the first open's startup window.
    startup::window_if_asked();
    // AJ-E1103: cold start runs from here to the end of setup.
    let launched = std::time::Instant::now();
    // The user's PATH from their login shell, on its own thread: opened
    // from Finder, the app inherits one where `node` (and so any
    // npm-installed CLI) isn't found. Probes and launches use it.
    juggler_adapter::user_path::resolve_at_startup();
    // D-23: the edition comes from the identifier this build carries, and
    // decides everything that must never be shared between editions.
    let mut context = tauri::generate_context!();
    let current =
        edition::Edition::from_identifier(&context.config().identifier, cfg!(debug_assertions));
    edition::set_current(current);
    // 0.4.1: a build that is the Dev edition (any debug build) carries the
    // Dev identifier too. A plain `cargo build`/`cargo run` reads the main
    // tauri.conf.json, and its single-instance check then found the
    // installed AI Juggler running, brought that window forward and quit:
    // a lab or test run never started, and nudged the user's own app.
    if current == edition::Edition::Dev {
        edition::Edition::Dev
            .identifier()
            .clone_into(&mut context.config_mut().identifier);
    }
    // AJ-E2005: this Mac's Fleet identity lives in the edition's keychain
    // (set before anything can load it).
    fleet::keep_in_keychain();
    let data_dir = bootstrap_data_dir();
    // AJ-E1010: this edition's data folder is ours until we quit, taken
    // before the data is opened. A second launch while another AI Juggler
    // of this edition holds it touches nothing — no migration, no
    // recovery — and only hands over to the running one.
    // 0.0.11 walk (Q8): the hand-over socket is this data folder's; a
    // second launch asks the running app to come forward and waits for
    // its answer.
    let handover = handover::Handover::for_data_dir(&context.config().identifier, &data_dir);
    if !newer_data::hold_instance_lock(&data_dir) {
        match handover.as_ref().map(|h| h.ask(handover::ANSWER_WAIT)) {
            Some(handover::Answer::Answered) => std::process::exit(0),
            // QA batch 9: an AI Juggler that was just force-quit can hold
            // the lock a moment longer: wait for it before calling it open,
            // and keep offering Try again while it really is.
            Some(handover::Answer::NotAnswering) => {
                not_answering(&data_dir, handover.as_ref());
            }
            // One still starting (a quick double-click), an older AI
            // Juggler (no such socket), or one just ended: wait for it.
            // A socket that isn't ours is never asked, only waited past.
            answer @ (Some(handover::Answer::NoneListening | handover::Answer::Untrusted)
            | None) => {
                if answer == Some(handover::Answer::Untrusted) {
                    crate::early_note("the hand-over socket isn't ours; not asking it");
                }
                if wait_for_an_answer(&data_dir, handover.as_ref(), &context.config().identifier)
                    == Waited::OlderApp
                {
                    context.config_mut().app.windows.clear();
                    hand_over_to_the_running_instance(context);
                }
            }
        }
    }
    // Live-preview frames an earlier version left in the temp folder.
    preview::sweep_frames(&std::env::temp_dir());
    // 0.4.1: the first open after an update can take seconds; a window
    // says what it is doing while it does (src/startup.rs).
    let window = !test_launch::headless();
    let (app_state, open_notes) = match startup::init_state(data_dir.clone(), launched, window) {
        Ok((state, notes)) => (Ok(state), notes),
        Err(error) => (Err(error), Vec::new()),
    };
    let app_state = Arc::new(match app_state {
        Ok(state) => state,
        // AJ-E1010: an older AI Juggler opened data a newer one saved — say
        // so, and offer the copy or backup from before the update (never a
        // silent quit).
        Err(error::AppError::Core(juggler_core::CoreError::SchemaTooNew { found, supported })) => {
            newer_data::at_launch(&data_dir, found, supported)
        }
        Err(error) => {
            crate::early_note(&format!("fatal: {error}"));
            newer_data::cannot_start(&error.to_string());
            std::process::exit(1);
        }
    });

    // AJ-E1601 (D-34): the keys of accounts through another service live
    // in this edition's own Keychain items (tests keep them in memory).
    app_state
        .service_keys
        .install(Arc::new(edition::current().service_keys()));
    // D-20: the chosen update channel, for reports built without state.
    let _ = updates::channel_of(&app_state);
    // AJ-E1107: keep a scrubbed crash report if the user allows it.
    crash::install(&app_state);
    error_log::install(&data_dir);
    // AJ-E2912: the flow steps' layer (in memory; on disk in debug mode).
    if let Ok(storage) = app_state.storage.lock() {
        features::app::diagnostics::debug_log::install(&data_dir, &storage);
    }
    // What opening the data noted (a tidy skipped, and why).
    for note in &open_notes {
        tracing::info!(target: "aij::flow", flow = "open", step = "note", said = %note);
        // The app log keeps them too (the rc8 walk looked there).
        tracing::info!("first open: {note}");
    }
    // AJ-E1516: a crash outside Rust last time, from macOS's own report;
    // and, in a build given the service's address, sending what the user
    // chose to send.
    {
        let state = Arc::clone(&app_state);
        let bundle_id = context.config().identifier.clone();
        std::thread::spawn(move || {
            let Some(reports) = crash_native::system_reports() else {
                return;
            };
            // Again a minute on: after a crash, the watchdog can reopen the
            // app before macOS has written its report.
            for wait in [0, 60] {
                std::thread::sleep(std::time::Duration::from_secs(wait));
                let _ = crash_native::collect(
                    &reports,
                    &crash::reports_dir(&state),
                    &bundle_id,
                    &crash::effective(&state),
                    juggler_core::model::Timestamp::now().millis(),
                );
            }
        });
    }
    #[cfg(crash_sender)]
    crash_send::start(&app_state);
    features::sessions::lifecycle::spawn_forwarder(Arc::clone(&app_state));
    // AJ-E1509: the watchdog that reopens the app after a crash (when on),
    // and the sessions the last crash ended, resumed where that's on.
    {
        let reopen = app_state
            .storage
            .lock()
            .is_ok_and(|storage| settings_policy::always_on(&storage).reopen_after_crash);
        features::app::crash::follow_setting(&app_state, reopen);
        features::app::crash::restore_at_start(&app_state);
    }
    // AJ-E1513: prepared switches a crash left for sessions now ended.
    features::staging::sweep_at_startup(&app_state);
    // 0.4.9: an undone move's backups (a refused move kept its own).
    features::handover::moving::sweep_at_startup(&app_state);
    // 0.4.1: the user's own install, with no keychain reachable, says
    // once where its keys went.
    features::notifications::sources::secrets_in_files_if_fallen_back(&app_state);
    features::notifications::sources::broad_leads_moved_once(&app_state);
    // AJ-E1907 R2: task briefs read long ago, or whose task closed.
    features::tasks::launch::sweep_briefs(&app_state, commands::now_millis());

    let attention_state = Arc::clone(&app_state);
    let heuristic_tick_state = Arc::clone(&app_state);
    let resource_tick_state = Arc::clone(&app_state);
    let processes_tick_state = Arc::clone(&app_state);
    let quota_tick_state = Arc::clone(&app_state);
    let pipeline_state = Arc::clone(&app_state);
    let link_state = Arc::clone(&app_state);
    let figurehead_state = Arc::clone(&app_state);
    let update_state = Arc::clone(&app_state);
    let cloud_backup_state = Arc::clone(&app_state);
    let stats_state = Arc::clone(&app_state);

    let serving = handover.clone();
    let builder = tauri::Builder::default();
    // Registered first: a second launch defers to the running app (focus
    // its window) instead of stacking ghost instances. Not in a lab Dev:
    // the plugin's socket is the identifier's (`/tmp/<id>_si.sock`), so a
    // lab started while the maintainer's Dev ran handed over to it and
    // quit (the P1 step 6 lab, 2026-11-07). The lab's own data folder's
    // hand-over, above, still keeps it one instance.
    let builder = if current == edition::Edition::Dev && lab_scope::in_a_lab_home() {
        builder
    } else {
        builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            main_window::bring_forward(app);
        }))
    };
    let mut app = builder
        .plugin(tauri_plugin_dialog::init())
        // AJ-E1510: system notifications; the webview gets no permission
        // for them (the backend shows them, and only when asked).
        .plugin(tauri_plugin_notification::init())
        // AJ-E1010: registering the updater makes no request. The feed is
        // only built in release builds that carry the signing key, and
        // the webview gets no updater permission.
        .plugin(tauri_plugin_updater::Builder::new().build())
        // The global "Go to instance…" hotkey (AJ-E414 Req.4): the
        // registration itself happens in setup (stored binding or the
        // default); a conflict there logs and leaves the in-app ⌘K path.
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        // §4.17: AI Juggler comes forward, then the
                        // palette opens in it (on the main thread, where
                        // window calls belong).
                        let handle = app.clone();
                        let _ = app.run_on_main_thread(move || {
                            use tauri::Manager;
                            let window = handle.get_webview_window(main_window::MAIN);
                            main_window::go_to_pressed(window.as_ref(), || {
                                handle.emit_event(AppEvent::GoTo, ());
                            });
                        });
                    }
                })
                .build(),
        )
        .manage(app_state)
        // 0.3.5 (ADR-0024, T2): the conversations pages follow.
        .manage(Arc::new(features::conversations::feed::Feeds::default()))
        // AJ-E1503: ⌘Q asks first while sessions are live (the
        // predefined Quit item would quit without asking); D-112: the
        // close button hides the window (main_window.rs).
        .menu(quit::app_menu)
        .on_menu_event(|app, event| {
            if event.id() == quit::QUIT_MENU_ID {
                let _ = quit::request(app);
            }
            if event.id() == features::floor::window::MENU_ID {
                features::floor::window::toggle(app);
            }
            if event.id() == quit::REPORT_MENU_ID {
                crate::main_window::bring_forward(app);
                app.emit_event_to("main", AppEvent::ReportBug, ());
            }
        })
        .on_window_event(|window, event| {
            // AJ-E2003: a folder dropped onto a window counts as chosen.
            if let tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) = event {
                picked::record_dropped(paths);
            }
            if window.label() == features::floor::window::LABEL {
                features::floor::window::on_window_event(window, event);
                return;
            }
            // D-112: its close hides it; AJ-E1510: its focus.
            if window.label() == main_window::MAIN {
                main_window::on_window_event(window, event);
            }
        })
        .invoke_handler(app_commands!(tauri_handler))
        .setup(move |app| {
            // AJ-E2003: the main window, built guarded (tauri.conf.json's
            // entry has `create: false`).
            webview_guard::create_main(app.handle())?;
            app.emit_event(AppEvent::AppReady, features::app::dto::AppInfo::current());
            // Q8: answer a second launch only once the window really came
            // forward on the main thread (a stuck app stays silent, and the
            // second launch says so).
            let raise_handle = app.handle().clone();
            let served = serving.as_ref().map(|h| {
                h.serve(move || {
                    let (done, came) = std::sync::mpsc::channel();
                    let window_handle = raise_handle.clone();
                    let queued = raise_handle.run_on_main_thread(move || {
                        main_window::bring_forward(&window_handle);
                        let _ = done.send(());
                    });
                    queued.is_ok() && came.recv_timeout(handover::RAISE_WAIT).is_ok()
                })
            });
            if let Some(Err(error)) = served {
                // Without it a second launch uses the plugin's hand-over.
                tracing::warn!("no hand-over socket: {error}");
            }
            // 0.1.5: Go to it hands activation over on the main thread.
            // 0.3.9: the switch dialog shows each step as it runs.
            let steps = app.handle().clone();
            juggler_handover::pipeline::on_progress(Box::new(move |step| {
                let _ = tauri::Emitter::emit(&steps, "switch://progress", step.as_str());
            }));
            let main_handle = app.handle().clone();
            activation::install_main_thread(move |job| main_handle.run_on_main_thread(job).is_ok());
            features::app::hotkey::register_go_to_hotkey(app.handle());
            // A log out's or a `kill`'s TERM is a quit, never a crash.
            quit::on_quit_signals(app.handle());
            // AJ-E1704: the agent bridge's socket, only if sessions that
            // outlived the last run still hold keys (else lazily).
            features::agent_bridge::resume(&tauri::Manager::state::<Arc<state::AppState>>(app));
            // AJ-E3505: the Floor keeps the handle; nothing of it runs
            // until the Floor or its list first asks.
            tauri::Manager::state::<Arc<state::AppState>>(app)
                .floor
                .attach(app.handle().clone());
            features::floor::window::listen(
                app.handle(),
                &tauri::Manager::state::<Arc<state::AppState>>(app),
            );
            #[cfg(feature = "floor-harness")]
            features::floor::harness::start(app.handle());
            // AJ-E3514: the persona walk's input (a lab or replica only).
            #[cfg(feature = "floor-harness")]
            features::floor::drive::start(app.handle());
            // rc22: a silent terminal session asks at 20 s, on its own timer.
            features::runtime::reports::arm(&tauri::Manager::state::<Arc<state::AppState>>(app));
            // AJ-E2302: driven sessions tell the window what changed.
            features::runtime::start_emitter(
                &tauri::Manager::state::<Arc<state::AppState>>(app),
                app.handle().clone(),
            );
            // E18: messages tell the window what changed.
            features::messages::start_emitter(
                &tauri::Manager::state::<Arc<state::AppState>>(app),
                app.handle().clone(),
            );
            // E19: and so do tasks.
            features::tasks::start_emitter(
                &tauri::Manager::state::<Arc<state::AppState>>(app),
                app.handle().clone(),
            );
            // AJ-E1547: the system prompts' gate, before anything can ask.
            os_prompts::install(
                app.handle(),
                &tauri::Manager::state::<Arc<state::AppState>>(app),
            );
            features::notifications::connect(
                app.handle(),
                &tauri::Manager::state::<Arc<state::AppState>>(app),
            );
            // AJ-E2501: the badge, the menu-bar item and the bell follow
            // the notification model from here on.
            features::notifications::views::connect(
                app.handle(),
                &tauri::Manager::state::<Arc<state::AppState>>(app),
            );
            // AJ-E3814: the watches hear the observation bus from here on.
            features::watches::runtime::start(&tauri::Manager::state::<Arc<state::AppState>>(app));
            // ADR-0040 §6.2 (AJ-E3836): a question's run a closed app left
            // is marked interrupted; background jobs resume on the scheduler.
            features::bot::jobs::at_start(&tauri::Manager::state::<Arc<state::AppState>>(app));
            // AJ-E2027 (ADR-0039): the one scheduler; what came due while
            // AI Juggler was closed runs under its policy now.
            features::schedule::start(&tauri::Manager::state::<Arc<state::AppState>>(app));
            // ADR-0040 §6.4 (AJ-E3836): a background job left without its
            // next slice gets one now.
            features::bot::background::resume_orphans(
                &tauri::Manager::state::<Arc<state::AppState>>(app),
            );
            // 0.5.2 G30: each run ends with the window's lists read again.
            {
                let handle = app.handle().clone();
                tauri::Manager::state::<Arc<state::AppState>>(app)
                    .schedules
                    .on_ran(Box::new(move || {
                        handle.emit_event(AppEvent::SchedulesChanged, ());
                    }));
            }
            // QA on real data: only with AIJ_DEV_BRIDGE=1, in a debug
            // build with the feature (docs/qa/DEV-BRIDGE.md). Before the
            // read model's first pass: a lab's scope (ADR-0027 conditions
            // 6 and 7) holds from that pass on (its review found the first
            // pass indexed the adopted folder unscoped).
            #[cfg(all(debug_assertions, feature = "lab-bridge"))]
            dev_bridge::lab::arm(app.handle());
            #[cfg(all(debug_assertions, feature = "dev-bridge"))]
            dev_bridge::start_if_enabled(app.handle());
            app_ticks::spawn_read_model_ticks(
                app.handle().clone(),
                resource_tick_state,
                quota_tick_state,
                attention_state,
                heuristic_tick_state,
                processes_tick_state,
            );
            // AJ-E607: the ingest pipeline — passive, single-writer,
            // 1 s spool cadence (event→engine ≤2 s budget).
            usage_pipeline::spawn(pipeline_state);
            // AJ-E704: Link resumes only if the user left it on.
            link::resume_if_enabled(link_state);
            // AJ-E1202: refresh the Figurehead account only if linked —
            // signed out, nothing runs and nothing is sent.
            figurehead::resume_if_linked(figurehead_state);
            // AJ-E1010, AJ-E1026: release builds check for an update in
            // the background (at launch, about every 6 hours, after a
            // wake), if the user left that on; never installs.
            updates::spawn_checks(app.handle().clone(), update_state);
            // AJ-E1205: the backup schedule (nothing runs while Cloud
            // backup is off or the recovery code isn't saved).
            // ADR-0037 §1.5: what a crash left goes; kept copies hold no memory.
            backup::sweep_kept_copies(
                &cloud_backup_state.data_dir,
                juggler_core::model::Timestamp::now().millis(),
            );
            // AJ-E2027: its hourly check is a schedule (`schedule::upkeep`).
            // AJ-E1102: usage stats start only if the user opted in (and
            // no override says off); off creates nothing.
            usage_stats::start(stats_state, launched.elapsed());
            Ok(())
        })
        .build(context)
        .unwrap_or_else(|error| {
            tracing::error!("fatal: {error}");
            std::process::exit(1);
        });
    test_launch::keep_out_of_sight(&mut app);
    app.run(move |app, event| {
        // 0.3.3: quitting (⌘Q, a log out, a shut down) stops Keep
        // alive first: nothing is started on the way out.
        if matches!(
            event,
            tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit
        ) {
            features::places::keep::stand_down();
        }
        // D-112: a click on the Dock icon brings a hidden window back.
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = event {
            main_window::reopened(app);
        }
        // D-113: the Dock's Quit asks as ⌘Q does (once launched).
        if let tauri::RunEvent::Ready = event {
            quit::answer_quit_events(app);
        }
        if let tauri::RunEvent::Exit = event {
            // AJ-E1509: quit as asked — the run is clean and the
            // watchdog ends with the app.
            use tauri::Manager;
            match app.try_state::<Arc<state::AppState>>() {
                Some(state) => {
                    // 0.5.3 (AJ-E805 R3): the usage reading kept in memory.
                    usage_pipeline::save_kept(&state);
                    // An app opened for a usage reading is quit first.
                    features::quota::app_launch::before_exit(&state);
                    features::app::crash::before_exit(&state);
                }
                None => features::app::crash::end_run(&data_dir),
            }
            if let Some(handover) = &handover {
                handover.stop();
            }
            #[cfg(all(debug_assertions, feature = "dev-bridge"))]
            dev_bridge::remove_token_file(&data_dir);
            usage_stats::shutdown();
        }
    });
}

/// A second launch while another AI Juggler of this edition holds the
/// data: a bare app (no state, no windows) whose single-instance plugin
/// tells the running one to come forward, then exits. If the running one
/// doesn't answer — it is still starting up, sitting on its launch
/// message, closing, or stuck — this launch has become the plugin's
/// "running instance" itself: it lets go of that at once (so the other one
/// keeps working as the single instance once it is ready), says what to
/// do, and quits without opening the data.
fn hand_over_to_the_running_instance(context: tauri::Context<tauri::Wry>) -> ! {
    let built = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_, _, _| {}))
        .build(context);
    if let Ok(app) = &built {
        // On macOS the plugin binds its socket a moment later, on its own
        // task: wait for it (up to a second), or releasing it now would
        // miss it and leave this launch answering hand-overs while its
        // message is up.
        #[cfg(target_os = "macos")]
        {
            let socket = std::path::PathBuf::from(format!(
                "/tmp/{}_si.sock",
                app.config().identifier.replace(['.', '-'], "_")
            ));
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(1);
            while !socket.exists() && std::time::Instant::now() < deadline {
                // poll: the plugin's socket appearing (bound on its own
                // task, within moments); a second launch only, 1 s at most.
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
        tauri_plugin_single_instance::destroy(app);
    }
    drop(built);
    let app = edition::current().app_name();
    // A Tauri app was built and dropped here: the alert shows from a
    // fresh launch (see `launch_alert::in_fresh_process`).
    launch_alert::in_fresh_process(
        &format!("{app} can't start"),
        &not_answering_words(&format!("Then open {app} again.")),
    );
}

/// How long a second launch waits for an AI Juggler that holds the data to answer: one still
/// starting (a quick double-click) opens its socket within moments.
const STARTING_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

/// How a second launch's wait for the open AI Juggler ended.
#[derive(Debug, PartialEq, Eq)]
enum Waited {
    /// The data is free (it ended): this launch goes on, holding it.
    Free,
    /// An older AI Juggler, which answers only on Tauri's single-instance
    /// socket: hand over through the plugin.
    OlderApp,
}

/// The data is held and nothing answers on its hand-over socket yet. Asks
/// again until [`STARTING_WAIT`]: an AI Juggler still starting answers
/// (this launch then quits), an older one is found on the plugin's socket
/// (macOS), or the data comes free. Past it, the "isn't answering" alert
/// (Try again, Quit): never a launch left running without a window
/// (the coordinator, 2026-10-22).
fn wait_for_an_answer(
    data_dir: &std::path::Path,
    handover: Option<&handover::Handover>,
    identifier: &str,
) -> Waited {
    let deadline = std::time::Instant::now() + STARTING_WAIT;
    loop {
        if newer_data::hold_instance_lock(data_dir) {
            return Waited::Free;
        }
        match handover.map(|h| h.ask(handover::ANSWER_WAIT)) {
            Some(handover::Answer::Answered) => std::process::exit(0),
            Some(handover::Answer::NotAnswering) => {
                not_answering(data_dir, handover);
                return Waited::Free;
            }
            _ => {}
        }
        if older_app_listening(identifier) {
            crate::early_note(
                "an older AI Juggler answers on the single-instance socket; handing over",
            );
            return Waited::OlderApp;
        }
        if std::time::Instant::now() >= deadline {
            not_answering(data_dir, handover);
            return Waited::Free;
        }
        // poll: a starting app's socket has no "ready" event; a second
        // launch only, until the deadline above.
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}

/// An older AI Juggler (before its own hand-over socket) answering on
/// Tauri's single-instance socket. macOS only; elsewhere the plugin's
/// hand-over ends with its own alert.
fn older_app_listening(identifier: &str) -> bool {
    #[cfg(target_os = "macos")]
    {
        let socket = format!("/tmp/{}_si.sock", identifier.replace(['.', '-'], "_"));
        std::os::unix::net::UnixStream::connect(socket).is_ok()
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = identifier;
        true
    }
}

/// The open AI Juggler isn't answering. If it lets go of the data within
/// a few seconds (it was ending), this launch goes on; else it says how to
/// quit it and offers Try again, and Quit quits without opening the data.
fn not_answering(data_dir: &std::path::Path, handover: Option<&handover::Handover>) {
    let mut asked = false;
    loop {
        if newer_data::wait_for_instance_lock(data_dir, newer_data::LOCK_GRACE) {
            // The alert made this process an app before Tauri's own: start
            // again in a fresh one, which finds the data free.
            if asked {
                relaunch();
            }
            return;
        }
        if handover.is_some_and(|h| h.ask(handover::ANSWER_WAIT) == handover::Answer::Answered) {
            std::process::exit(0);
        }
        if !newer_data::try_again_or_quit(&not_answering_words("Then choose Try again.")) {
            std::process::exit(1);
        }
        asked = true;
    }
}

/// Starts this app again, as it was started, and quits this launch.
fn relaunch() -> ! {
    // Before the app log exists (a second launch, still at its start):
    // through `tracing` it would say nothing at all.
    crate::early_note("starting again");
    let started = std::env::current_exe().and_then(|exe| {
        std::process::Command::new(exe)
            .args(std::env::args_os().skip(1))
            .spawn()
    });
    if let Err(error) = started {
        newer_data::cannot_start(&format!("It couldn't start again: {error}"));
        std::process::exit(1);
    }
    std::process::exit(0);
}

/// What to do when the open AI Juggler isn't answering, in words, ending
/// with `then`.
fn not_answering_words(then: &str) -> String {
    let app = edition::current().app_name();
    let how = if cfg!(target_os = "macos") {
        format!(
            "Switch to it and quit it ({app} › Quit, or ⌘Q). If it doesn't respond, force it to quit: press ⌥⌘Esc, choose {app}, then Force Quit."
        )
    } else if cfg!(windows) {
        format!(
            "Switch to it and quit it. If it doesn't respond, end it in Task Manager (Ctrl+Shift+Esc), under {app}."
        )
    } else {
        format!(
            "Switch to it and quit it. If it doesn't respond, end it from your system monitor ({app})."
        )
    };
    format!(
        "Another {app} is open with this data and isn't answering. It may be showing a message, or be stuck.\n\n{how}\n\n{then}"
    )
}

/// Resolves and creates the data dir, exiting with a plain-language
/// message on failure (the shell entry point's first duty).
fn bootstrap_data_dir() -> std::path::PathBuf {
    let data_dir = state::resolve_data_dir().unwrap_or_else(|message| {
        crate::early_note(&format!("cannot resolve data dir: {message}"));
        std::process::exit(1);
    });
    if let Err(message) = std::fs::create_dir_all(&data_dir) {
        crate::early_note(&format!("cannot create {}: {message}", data_dir.display()));
        std::process::exit(1);
    }
    data_dir
}
