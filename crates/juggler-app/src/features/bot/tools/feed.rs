//! `feed_item` and `history` (ADR-0040 §3.4): Home's feed as the feed
//! shows it (named, redacted, the agent's words only while Last messages
//! is on), read through [`crate::features::ai::tools::reads::Reads`].
//! "Ask Bot" on a post sends its chip, and the run expands it here
//! (D-162: never the post's words pasted into the question).

use serde::Deserialize;

use super::{PAGE, Since, handle_shape, since_shape};
use crate::features::ai::tools::reads::FeedAsk;
use crate::features::ai::tools::{
    Cost, Quoted, RefKind, StepLine, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, given,
    line_quote, shape, within,
};
use crate::features::bot::dto::{BotRowInfo, BotRowKind, BotState};
use crate::features::bot::world::{empty_row, guarded_into};
use crate::features::feed::dto::FeedItemInfo;

/// A post's state, by its kind (the catalogue's,
/// `docs/research/home-feed/events.md`); none for a kind with no state.
#[must_use]
pub fn state_of(kind: &str) -> Option<BotState> {
    Some(match kind {
        "finished" | "reviewed" | "answered" => BotState::Finished,
        "failed" | "crashed" | "switch_failed" => BotState::Failed,
        "ended" | "stopped" | "archived" => BotState::Ended,
        "quota" => BotState::Limit,
        "task_done" => BotState::Done,
        "task_review" => BotState::InReview,
        "task_blocked" => BotState::Blocked,
        _ => return None,
    })
}

/// A post as a row: its subject through the guard, its kind's state, its
/// time, its project and App.
#[must_use]
pub fn row_of(item: &FeedItemInfo, removed: &mut Vec<String>) -> BotRowInfo {
    let (title, hidden) = guarded_into(&item.subject, removed);
    BotRowInfo {
        name_hidden: hidden,
        state: state_of(&item.kind),
        at_ms: Some(item.at_ms),
        provider: item.author.provider.clone(),
        app_label: item.author.folder_label.clone(),
        desktop: item.author.desktop,
        project: item.facts.project.clone(),
        project_id: item.facts.project_id.clone(),
        pool: item.facts.pool.clone(),
        pool_id: item.facts.pool_id.clone(),
        window: item.facts.window.clone(),
        resets_at_ms: item.facts.resets_at_ms,
        ..empty_row(BotRowKind::FeedItem, item.id.clone(), title)
    }
}

/// The agent's words a post carries, through the cleaner and the guard,
/// only while Last messages is on (ADR-0040 §9).
fn quoted_of(item: &FeedItemInfo, cx: &ToolCx<'_>, removed: &mut Vec<String>) -> Vec<Quoted> {
    if !cx.last_messages {
        return Vec::new();
    }
    [item.facts.quote.as_deref(), item.facts.line.as_deref()]
        .into_iter()
        .flatten()
        .filter_map(|text| {
            let guarded =
                crate::features::bot::guard::guard(&crate::features::bot::clean::clean(text));
            removed.extend(guarded.removed);
            given(&guarded.cleaned).map(|t| Quoted {
                row: Some(0),
                by: "agent",
                text: t.chars().take(600).collect(),
            })
        })
        .collect()
}

/// One post: its row, the session it is about (when the records hold
/// it), and its agent's words as quoted data.
///
/// # Errors
///
/// The feed can't be read.
pub fn item_output(id: &str, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
    let mut removed = Vec::new();
    let Some(item) = cx.reads.feed_item(id)? else {
        let name = cx
            .refs
            .chips()
            .iter()
            .find(|c| c.kind == RefKind::FeedItem && c.id == id)
            .map_or_else(String::new, |c| c.name.clone());
        return Ok(ToolOutput {
            rows: vec![BotRowInfo {
                gone: true,
                ..empty_row(BotRowKind::FeedItem, id.to_owned(), name.clone())
            }],
            total: 1,
            line: StepLine {
                key: "read_post",
                args: vec![line_quote(&name)],
            },
            ..ToolOutput::default()
        });
    };
    let mut rows = vec![row_of(&item, &mut removed)];
    if let Some(session) = item.target.session_id.as_deref() {
        let world = cx.reads.world()?;
        if let Some(row) = world.sessions.iter().find(|row| row.id == session) {
            rows.push(row.clone());
        }
    }
    let quoted = quoted_of(&item, cx, &mut removed);
    Ok(ToolOutput {
        removed,
        total: u32::try_from(rows.len()).unwrap_or(u32::MAX),
        untrusted: !quoted.is_empty(),
        quoted,
        line: StepLine {
            key: "read_post",
            args: vec![line_quote(&item.subject)],
        },
        rows,
        ..ToolOutput::default()
    })
}

/// `feed_item`'s arguments.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemArgs {
    /// A feed post's handle.
    #[serde(rename = "ref")]
    pub handle: String,
}

/// `feed_item`.
pub struct FeedItem;

const ITEM: ToolSpec = ToolSpec::read(
    "feed_item",
    "Read one post of the user's feed by its handle: what happened, when, and the session it is about.",
    || {
        shape::object(
            "FeedItem",
            &[("ref", "The post's handle, such as @1.", handle_shape())],
        )
    },
    Cost::Cheap,
    300,
);

impl TypedTool for FeedItem {
    type Args = ItemArgs;

    fn spec(&self) -> &ToolSpec {
        &ITEM
    }

    fn run(&self, args: ItemArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let issued = cx.resolve(&args.handle)?;
        if issued.kind != RefKind::FeedItem {
            return Err(ToolError::BadArgs {
                field: "ref".to_owned(),
                why: "must be a feed post's handle",
            });
        }
        item_output(&issued.id.clone(), cx)
    }
}

/// `history`'s arguments.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct HistoryArgs {
    /// The window (`any` reads the last week).
    pub window: Since,
    /// A record's handle (blank: everything).
    pub about: String,
    /// A filter chip (`any`, `needs`, `sessions`, `tasks`, `pools`,
    /// `switches`, `mac`).
    pub category: String,
    /// The page, from 0.
    pub page: u32,
}

impl Default for HistoryArgs {
    fn default() -> Self {
        Self {
            window: Since::Today,
            about: String::new(),
            category: "any".to_owned(),
            page: 0,
        }
    }
}

const CATEGORIES: [&str; 7] = [
    "any", "needs", "sessions", "tasks", "pools", "switches", "mac",
];

/// `history`.
pub struct History;

const HISTORY: ToolSpec = ToolSpec::read(
    "history",
    "What happened in a time window, from the feed: posts counted by kind, 8 a page, about one record or all.",
    || {
        shape::object(
            "History",
            &[
                ("window", "The time window.", since_shape()),
                (
                    "about",
                    "A record's handle, or blank for everything.",
                    handle_shape(),
                ),
                (
                    "category",
                    "A kind of post, or any.",
                    shape::one_of("Category", &CATEGORIES),
                ),
                ("page", "The page, from 0.", shape::integer(0, 20)),
            ],
        )
    },
    Cost::Heavy,
    600,
);

impl TypedTool for History {
    type Args = HistoryArgs;

    fn spec(&self) -> &ToolSpec {
        &HISTORY
    }

    fn validate(&self, args: &HistoryArgs) -> Result<(), ToolError> {
        within("page", args.page, 0, 20)?;
        if !CATEGORIES.contains(&args.category.as_str()) {
            return Err(ToolError::BadArgs {
                field: "category".to_owned(),
                why: "is not a kind of post",
            });
        }
        Ok(())
    }

    fn run(&self, args: HistoryArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let world = cx.reads.world()?;
        let window = match args.window {
            Since::Any => Since::LastWeek,
            other => other,
        };
        let (since_ms, until_ms) = window
            .bounds(cx.now_ms, world.offset_hours)
            .unwrap_or((cx.now_ms, cx.now_ms));
        let about = given(&args.about)
            .map(|handle| cx.resolve(handle))
            .transpose()?;
        let named = about.clone();
        let read = cx.reads.feed_window(&FeedAsk {
            since_ms,
            until_ms,
            about,
            category: (args.category != "any").then(|| args.category.clone()),
            page: args.page,
        })?;
        let mut removed = Vec::new();
        let mut rows: Vec<BotRowInfo> = read
            .items
            .iter()
            .take(PAGE)
            .map(|item| row_of(item, &mut removed))
            .collect();
        // 0.5.7 (control run, must 11: "invoice-pdf" finished today, but
        // its history read a bare "Nothing found." that overrode the
        // finished line): no posts about a named record say so, and the
        // record comes as it is now.
        let mut facts = Vec::new();
        if rows.is_empty()
            && let Some(named) = &named
            && let Some(row) = super::records::every_row(&world)
                .find(|row| row.id == named.id)
                .cloned()
        {
            facts.push(format!(
                "- No posts about \u{201c}{}\u{201d} in that window; it as it is now:",
                row.title
            ));
            rows.push(row);
        }
        let facts = if read.counts.is_empty() {
            facts
        } else {
            vec![format!(
                "- Posts in the window by kind: {}",
                read.counts
                    .iter()
                    .map(|(kind, n)| format!("{kind} {n}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )]
        };
        let total = read
            .total
            .max(u32::try_from(rows.len()).unwrap_or(u32::MAX));
        Ok(ToolOutput {
            rows,
            removed,
            total,
            more: read.more,
            facts,
            line: StepLine {
                key: "read_history",
                args: vec![window.word().to_owned()],
            },
            ..ToolOutput::default()
        })
    }
}
