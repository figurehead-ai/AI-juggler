//! ADR-0040 §3.4 (AJ-E3836): Bot's read tools, contributed to the one
//! registry ([`crate::features::ai::tools::registry::register_all`]).
//! Each wraps code Bot already has, through
//! [`crate::features::ai::tools::reads::Reads`], never a storage table:
//!
//! | File | Tools |
//! |---|---|
//! | [`records`] | `search_records`, `get_record`, `tasks`, `pools` |
//! | [`feed`] | `feed_item`, `history` |
//! | [`facts`] | D-160's `clock_env`, `machine_status`, `account_usage` |
//! | [`count`] | 0.5.5 J16's `count`: how many, counted by code |
//! | [`guide`] | 0.5.5 J22's `guide`: the user guide's sections |
//! | [`settings`], [`pool_messages`], [`status`] | J22's `settings_read`, `pool_messages` and `status_read` |
//! | [`fixed`] | 0.5.6's fixed set: `records`, `world`, `draft` |
//! | [`about`] | 0.5.6's `about_bot`: Bot's memory, reports and model |
//! | [`spend`] | 0.5.7's `spend`: plans and usage at list prices, by account, project and period |
//! | [`setup_draft`] | AJ-E3871's `draft` `what: setup`: a step of setting AI Juggler up |
//! | [`app_reads`] | the app's `Reads`, over its read models |

pub mod about;
pub mod app_reads;
pub mod count;
pub mod facts;
pub mod feed;
pub mod fixed;
pub mod forget;
pub mod forget_reply;
pub mod guide;
pub mod more;
pub mod pool_messages;
pub mod records;
pub mod report_draft;
pub mod reports;
pub mod settings;
pub mod setup_draft;
pub mod spend;
pub mod status;

/// AJ-E3805 R7: each read tool's cost in rows read on the 5,000-event fixture.
#[cfg(test)]
mod cost_tests;
#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod typed_tests;

use serde::Deserialize;

use super::dto::{BotRowInfo, BotRowKind, BotState};
use crate::features::ai::tools::registry::ToolRegistry;
use crate::features::ai::tools::shape;

/// Bot's tools, in the order a step offers them.
///
/// # Errors
///
/// A name registered twice.
pub fn contribute(registry: &mut ToolRegistry) -> Result<(), String> {
    registry.add(records::SearchRecords)?;
    registry.add(records::GetRecord)?;
    registry.add(feed::FeedItem)?;
    registry.add(feed::History)?;
    registry.add(records::Tasks)?;
    registry.add(records::Pools)?;
    registry.add(facts::AccountUsage)?;
    registry.add(count::CountTool)?;
    registry.add(guide::Guide)?;
    registry.add(facts::MachineStatusTool)?;
    registry.add(facts::ClockEnvTool)?;
    registry.add(more::SessionTurns)?;
    registry.add(more::MemoryRecall)?;
    registry.add(more::DraftWatch)?;
    registry.add(more::DraftReminder)?;
    registry.add(more::Remember)?;
    registry.add(forget::Forget)?;
    // ADR-0042 §4.2: the report writer's reads.
    registry.add(reports::WindowFacts)?;
    registry.add(reports::ReportPrefsTool)?;
    // ADR-0042 §6.2: how Bot reports, drafted for the user's Save.
    registry.add(report_draft::DraftReportPrefs)?;
    // 0.5.5 J22: an allowed list of the user's settings.
    registry.add(settings::SettingsRead)?;
    registry.add(pool_messages::PoolMessages)?;
    // 0.5.5 J22's follow-up: the figures by area.
    registry.add(status::StatusRead)?;
    // 0.5.6: the fixed set every step offers (north star §4).
    registry.add(fixed::Records)?;
    // `world` is the fixed set's (it reads `more::WorldTool` and the
    // memories together).
    registry.add(fixed::World)?;
    registry.add(fixed::Draft)?;
    registry.add(about::AboutBot)?;
    // 0.5.7 (class E): what the user pays and spends.
    registry.add(spend::SpendRead)?;
    Ok(())
}

/// An on-device read's subject: the issued record `handle` names, which
/// must be of `kind` (`field` and `why` say so when it isn't).
///
/// # Errors
///
/// Off this computer, an unissued handle, or another kind.
pub fn on_device_ref(
    cx: &crate::features::ai::tools::ToolCx<'_>,
    handle: &str,
    kind: crate::features::ai::tools::RefKind,
    (field, why): (&str, &'static str),
) -> Result<crate::features::ai::tools::Issued, crate::features::ai::tools::ToolError> {
    use crate::features::ai::tools::ToolError;
    if !cx.on_device {
        return Err(ToolError::NotOffered);
    }
    let issued = cx.resolve(handle)?;
    if issued.kind != kind {
        return Err(ToolError::BadArgs {
            field: field.to_owned(),
            why,
        });
    }
    Ok(issued)
}

/// The issued record `issued` as `rows` hold it now, else a row of
/// `kind` with only its id and name.
#[must_use]
pub fn row_now(
    rows: &[BotRowInfo],
    issued: &crate::features::ai::tools::Issued,
    kind: crate::features::bot::dto::BotRowKind,
) -> BotRowInfo {
    rows.iter()
        .find(|r| r.id == issued.id)
        .cloned()
        .unwrap_or_else(|| {
            crate::features::bot::world::empty_row(kind, issued.id.clone(), issued.name.clone())
        })
}

/// Words a person or an agent wrote, as a result quotes them (ADR-0040
/// §9): cleaned and guarded, at most `max` characters, the guard's
/// removed sentences kept in `removed` for the answer's echo check; none
/// when nothing is left.
pub fn quote(
    text: &str,
    by: &'static str,
    max: usize,
    removed: &mut Vec<String>,
) -> Option<crate::features::ai::tools::Quoted> {
    let guarded = crate::features::bot::guard::guard(&crate::features::bot::clean::clean(text));
    removed.extend(guarded.removed);
    crate::features::ai::tools::given(&guarded.cleaned).map(|words| {
        crate::features::ai::tools::Quoted {
            row: Some(0),
            by,
            text: words.chars().take(max).collect(),
        }
    })
}

/// A quoting read's result: its one record, its facts and the quoted
/// words, marked untrusted when it quotes any.
#[must_use]
pub fn quoted_output(
    row: BotRowInfo,
    quoted: Vec<crate::features::ai::tools::Quoted>,
    facts: Vec<String>,
    removed: Vec<String>,
    line: crate::features::ai::tools::StepLine,
) -> crate::features::ai::tools::ToolOutput {
    crate::features::ai::tools::ToolOutput {
        rows: vec![row],
        total: 1,
        untrusted: !quoted.is_empty(),
        quoted,
        facts,
        removed,
        line,
        ..crate::features::ai::tools::ToolOutput::default()
    }
}

/// The record a handle argument names, as a row (blank: none): an issued
/// row as returned, a chip as the records hold it now.
///
/// # Errors
///
/// A handle the run never issued.
pub fn records_of_refs(
    cx: &crate::features::ai::tools::ToolCx<'_>,
    handle: &str,
) -> Result<Vec<BotRowInfo>, crate::features::ai::tools::ToolError> {
    use crate::features::ai::tools::RefKind;
    let Some(handle) = crate::features::ai::tools::given(handle) else {
        return Ok(Vec::new());
    };
    let issued = cx.resolve(handle)?;
    if let Some(row) = cx.refs.row(handle) {
        return Ok(vec![row.clone()]);
    }
    let world = cx.reads.world()?;
    let rows = match issued.kind {
        RefKind::Session => &world.sessions,
        RefKind::Task => &world.tasks,
        RefKind::Account => &world.accounts,
        _ => return Ok(Vec::new()),
    };
    Ok(rows.iter().filter(|r| r.id == issued.id).cloned().collect())
}

/// A record kind a search may be narrowed to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KindArg {
    /// Sessions.
    Session,
    /// Tasks.
    Task,
    /// Accounts.
    Account,
    /// Projects (their sessions and tasks).
    Project,
    /// Pools.
    Pool,
    /// Apps (their sessions).
    App,
    /// Feed posts.
    FeedItem,
}

/// Every kind's word, as the shape offers them.
pub const KIND_WORDS: [&str; 7] = [
    "session",
    "task",
    "account",
    "project",
    "pool",
    "app",
    "feed_item",
];

impl KindArg {
    /// Whether a row of `kind` is one of these.
    #[must_use]
    pub fn holds(self, kind: BotRowKind) -> bool {
        matches!(
            (self, kind),
            (
                Self::Session | Self::Project | Self::App,
                BotRowKind::Session
            ) | (Self::Task | Self::Project, BotRowKind::Task)
                | (Self::Account, BotRowKind::Account)
                | (Self::Pool, BotRowKind::Pool)
                | (Self::FeedItem, BotRowKind::FeedItem)
        )
    }
}

/// A state a search may be narrowed to: `any`, or one of Bot's states.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StateArg {
    /// Any state.
    #[default]
    Any,
    /// Asks the user.
    AsksYou,
    /// Looks stuck.
    Stuck,
    /// Hit its limit.
    Limit,
    /// Failed.
    Failed,
    /// Blocked.
    Blocked,
    /// In review.
    InReview,
    /// Working.
    Working,
    /// Idle.
    Idle,
    /// 0.5.11: parked until its limit resets.
    Parked,
    /// 0.5.11: running in the background (a headless run, not open).
    Background,
    /// Finished.
    Finished,
    /// Ended.
    Ended,
    /// Done.
    Done,
    /// Ready.
    Ready,
    /// To do.
    Todo,
    /// Cancelled.
    Cancelled,
    /// 0.5.6: needs the user (asks, stuck, at its limit, failed or
    /// blocked): "what needs me" in one read.
    NeedsYou,
    /// 0.5.11 (no keyword routing): open, not over (`check::OPEN`'s states;
    /// an Account or a pool is always open): what "what's going on" asks,
    /// chosen by the model, never read from the question's words.
    Open,
}

/// Every state's word, `any` first.
pub const STATE_WORDS: [&str; 19] = [
    "any",
    "needs_you",
    "open",
    "asks_you",
    "stuck",
    "limit",
    "failed",
    "blocked",
    "in_review",
    "working",
    "idle",
    "parked",
    "background",
    "finished",
    "ended",
    "done",
    "ready",
    "todo",
    "cancelled",
];

impl StateArg {
    /// The state it names; `None` for any.
    #[must_use]
    pub const fn state(self) -> Option<BotState> {
        Some(match self {
            Self::Any | Self::NeedsYou | Self::Open => return None,
            Self::AsksYou => BotState::AsksYou,
            Self::Stuck => BotState::Stuck,
            Self::Limit => BotState::Limit,
            Self::Failed => BotState::Failed,
            Self::Blocked => BotState::Blocked,
            Self::InReview => BotState::InReview,
            Self::Working => BotState::Working,
            Self::Idle => BotState::Idle,
            Self::Parked => BotState::Parked,
            Self::Background => BotState::Background,
            Self::Finished => BotState::Finished,
            Self::Ended => BotState::Ended,
            Self::Done => BotState::Done,
            Self::Ready => BotState::Ready,
            Self::Todo => BotState::Todo,
            Self::Cancelled => BotState::Cancelled,
        })
    }

    /// Whether `row` is in it.
    #[must_use]
    pub fn holds(self, row: &BotRowInfo) -> bool {
        if self == Self::Open {
            return matches!(
                row.kind,
                crate::features::bot::dto::BotRowKind::Account
                    | crate::features::bot::dto::BotRowKind::Pool
            ) || row
                .state
                .is_some_and(|s| crate::features::bot::check::OPEN.contains(&s));
        }
        if self == Self::NeedsYou {
            // An Account has no state: one running low on its window
            // needs the user too (usage's "near", 80 %).
            if row.kind == crate::features::bot::dto::BotRowKind::Account {
                return row
                    .used_percent
                    .is_some_and(|used| used >= crate::features::bot::usage::NEAR);
            }
            // A session by its own need, Needs you's one rule (room again
            // and finished work to review included).
            if row.kind == crate::features::bot::dto::BotRowKind::Session {
                return row.need.is_some();
            }
            return matches!(
                row.state,
                Some(
                    BotState::AsksYou
                        | BotState::Stuck
                        | BotState::Limit
                        | BotState::Failed
                        | BotState::Blocked
                )
            );
        }
        self.state().is_none_or(|state| row.state == Some(state))
    }
}

/// A time window a search or the history may be narrowed to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Since {
    /// Any time.
    #[default]
    Any,
    /// The last hour.
    LastHour,
    /// Today, in this computer's zone.
    Today,
    /// Yesterday.
    Yesterday,
    /// The last seven days.
    LastWeek,
    /// 0.5.11 (no keyword routing): this week, from Monday's midnight in
    /// this computer's zone: "this week" chosen by the model.
    ThisWeek,
}

/// Every window's word, `any` first.
pub const SINCE_WORDS: [&str; 6] = [
    "any",
    "last_hour",
    "today",
    "yesterday",
    "last_week",
    "this_week",
];

const HOUR_MS: i64 = 3_600_000;
const DAY_MS: i64 = 86_400_000;

impl Since {
    /// The window's bounds in epoch ms at `now_ms`, with `offset_hours`
    /// the local zone's; `None` for any time.
    #[must_use]
    pub fn bounds(self, now_ms: i64, offset_hours: i64) -> Option<(i64, i64)> {
        let offset = offset_hours * HOUR_MS;
        let midnight = (now_ms + offset).div_euclid(DAY_MS) * DAY_MS - offset;
        match self {
            Self::Any => None,
            Self::LastHour => Some((now_ms - HOUR_MS, now_ms)),
            Self::Today => Some((midnight, now_ms)),
            Self::Yesterday => Some((midnight - DAY_MS, midnight)),
            Self::LastWeek => Some((now_ms - 7 * DAY_MS, now_ms)),
            Self::ThisWeek => {
                // 1970-01-01 was a Thursday: Monday is 3 days before.
                let days = ((now_ms + offset).div_euclid(DAY_MS) + 3).rem_euclid(7);
                Some((midnight - days * DAY_MS, now_ms))
            }
        }
    }

    /// Its word, for the step list.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Any => "any",
            Self::LastHour => "last_hour",
            Self::Today => "today",
            Self::Yesterday => "yesterday",
            Self::LastWeek => "last_week",
            Self::ThisWeek => "this_week",
        }
    }
}

/// 0.5.11 (no keyword routing): which records a search keeps by whether
/// their screen lists them, chosen by the model ("how many" or "list
/// all" once switched it by their words).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Listed {
    /// Every record, those their screen leaves out (archived, forgotten)
    /// marked so.
    #[default]
    All,
    /// Only the records their screens list, as a count of a kind counts
    /// them.
    Listed,
}

/// Every [`Listed`]'s word, `all` first.
pub const LISTED_WORDS: [&str; 2] = ["all", "listed"];

impl Listed {
    /// Whether `row` is kept.
    #[must_use]
    pub const fn holds(self, row: &BotRowInfo) -> bool {
        matches!(self, Self::All) || row.unlisted.is_none()
    }
}

/// The shapes the tools share.
fn kinds_shape() -> serde_json::Value {
    shape::list(shape::one_of("Kind", &KIND_WORDS), 0, 3)
}

fn state_shape() -> serde_json::Value {
    shape::one_of("State", &STATE_WORDS)
}

fn since_shape() -> serde_json::Value {
    shape::one_of("Since", &SINCE_WORDS)
}

/// A list of states, any of them kept (a grouped state: finished or done).
fn states_shape() -> serde_json::Value {
    shape::list(state_shape(), 0, 6)
}

fn listed_shape() -> serde_json::Value {
    shape::one_of("Listed", &LISTED_WORDS)
}

/// A handle argument's shape: blank for none.
fn handle_shape() -> serde_json::Value {
    shape::text()
}

/// A query argument of at most 200 characters.
///
/// # Errors
///
/// A longer one.
pub fn query_within(query: &str) -> Result<(), crate::features::ai::tools::ToolError> {
    if query.chars().count() > 200 {
        return Err(crate::features::ai::tools::ToolError::BadArgs {
            field: "query".to_owned(),
            why: "must be at most 200 characters",
        });
    }
    Ok(())
}

/// An area tool's step (`settings_read`, `status_read`): `given` checked
/// against `areas`, then that area's code-written lines read and said
/// under `key`.
///
/// # Errors
///
/// An area not offered, or the read's own.
pub fn area_read(
    areas: &[&'static str],
    given: &str,
    why: &'static str,
    key: &'static str,
    read: impl FnOnce(&'static str) -> Result<Vec<String>, crate::features::ai::tools::ToolError>,
) -> Result<crate::features::ai::tools::ToolOutput, crate::features::ai::tools::ToolError> {
    use crate::features::ai::tools::{StepLine, ToolError, ToolOutput};
    let area = areas
        .iter()
        .find(|a| **a == given.trim())
        .copied()
        .ok_or(ToolError::BadArgs {
            field: "area".to_owned(),
            why,
        })?;
    let facts = read(area)?;
    Ok(ToolOutput {
        total: u32::try_from(facts.len()).unwrap_or(0),
        facts,
        line: StepLine {
            key,
            args: vec![area.to_owned()],
        },
        ..ToolOutput::default()
    })
}

/// The most rows a tool returns in one call (ADR-0034 §6.2).
pub const PAGE: usize = super::lookup::SHOWN;
