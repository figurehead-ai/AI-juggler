//! `search_records`, `get_record`, `tasks` and `pools` (ADR-0040 §3.4):
//! the records Bot's look-up already reads ([`super::super::world`],
//! [`super::super::lookup`]), one look-up and never a copy (D-144).

use serde::Deserialize;

use super::{
    KindArg, Listed, PAGE, Since, StateArg, handle_shape, kinds_shape, listed_shape, since_shape,
    state_shape, states_shape,
};
use crate::features::ai::tools::{
    Cost, RefKind, StepLine, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, given, line_quote,
    shape, within,
};
use crate::features::bot::dto::{BotRowInfo, BotRowKind};
use crate::features::bot::lookup::{named_words, names_hold};
use crate::features::bot::world::{World, empty_row, guarded_into};

/// Rows newest first, cut to `limit`: the output with its total.
fn page_of(mut rows: Vec<BotRowInfo>, limit: usize, line: StepLine) -> ToolOutput {
    rows.sort_by_key(|row| std::cmp::Reverse(row.at_ms.unwrap_or(i64::MIN)));
    let total = u32::try_from(rows.len()).unwrap_or(u32::MAX);
    let more = rows.len() > limit;
    rows.truncate(limit);
    ToolOutput {
        rows,
        total,
        more,
        line,
        ..ToolOutput::default()
    }
}

/// Every session, task, Account and pool the world holds (0.5.5 J21:
/// a pool is a record of its own).
pub(super) fn every_row(world: &World) -> impl Iterator<Item = &BotRowInfo> {
    world
        .sessions
        .iter()
        .chain(&world.tasks)
        .chain(&world.accounts)
        .chain(&world.pools)
}

fn in_window(row: &BotRowInfo, window: Option<(i64, i64)>) -> bool {
    window.is_none_or(|(from, to)| row.at_ms.is_some_and(|at| at >= from && at <= to))
}

/// `search_records`' arguments.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SearchArgs {
    /// The words to match (blank: every record of the kinds asked).
    pub query: String,
    /// The kinds to keep (empty: all).
    pub kinds: Vec<KindArg>,
    /// The state to keep.
    pub state: StateArg,
    /// 0.5.11 (no keyword routing): several states, a record in any of
    /// them kept (a grouped state: "blocked", "finished or done"); empty:
    /// `state` alone.
    pub states: Vec<StateArg>,
    /// The time to keep.
    pub since: Since,
    /// 0.5.11: every record, or only those their screens list.
    pub listed: Listed,
    /// The most rows, 1 to 8.
    pub limit: u32,
}

impl Default for SearchArgs {
    fn default() -> Self {
        Self {
            query: String::new(),
            kinds: Vec::new(),
            state: StateArg::Any,
            states: Vec::new(),
            since: Since::Any,
            listed: Listed::All,
            limit: 8,
        }
    }
}

impl SearchArgs {
    /// Whether `row` is kept by the typed arguments (kinds, states, time,
    /// listed), whatever the words say.
    fn keeps(&self, row: &BotRowInfo, window: Option<(i64, i64)>) -> bool {
        (self.kinds.is_empty() || self.kinds.iter().any(|k| k.holds(row.kind)))
            && self.state.holds(row)
            && (self.states.is_empty() || self.states.iter().any(|s| s.holds(row)))
            && self.listed.holds(row)
            && in_window(row, window)
    }
}

/// `search_records`.
pub struct SearchRecords;

const SEARCH: ToolSpec = ToolSpec::read(
    "search_records",
    "Find any record (sessions, tasks, accounts, pools) by kind, words, state or time.",
    || {
        shape::object(
            "SearchRecords",
            &[
                (
                    "query",
                    "Name words to match (states and times go in their fields); blank for every record of the kinds.",
                    shape::text(),
                ),
                ("kinds", "Kinds to keep; empty for all.", kinds_shape()),
                ("state", "A state to keep, or any.", state_shape()),
                (
                    "states",
                    "Several states, any of them kept; empty: state alone.",
                    states_shape(),
                ),
                ("since", "A time to keep, or any.", since_shape()),
                (
                    "listed",
                    "all, or listed: only what their screens list.",
                    listed_shape(),
                ),
                ("limit", "The most records, 1 to 8.", shape::integer(1, 8)),
            ],
        )
    },
    Cost::Cheap,
    400,
);

impl TypedTool for SearchRecords {
    type Args = SearchArgs;

    fn spec(&self) -> &ToolSpec {
        &SEARCH
    }

    fn validate(&self, args: &SearchArgs) -> Result<(), ToolError> {
        within("limit", args.limit, 1, 8)?;
        within(
            "states",
            u32::try_from(args.states.len()).unwrap_or(u32::MAX),
            0,
            6,
        )?;
        super::query_within(&args.query)
    }

    fn run(&self, args: SearchArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let world = cx.reads.world()?;
        let window = args.since.bounds(cx.now_ms, world.offset_hours);
        let keep = |row: &BotRowInfo| args.keeps(row, window);
        let line = StepLine {
            key: "searched",
            args: vec![
                line_quote(&args.query),
                args.kinds
                    .first()
                    .map_or("records", |k| super::KIND_WORDS[*k as usize])
                    .to_owned(),
            ],
        };
        // 0.5.11 (no keyword routing): the words are read as names only
        // (the look-up's own match, D-144); the kinds, states, time and
        // listed choice are the typed arguments alone, so "running" with
        // `state: any` keeps every state. Words no record's names hold
        // match nothing and are said so.
        let (subject, unnamed) = given(&args.query)
            .map(|query| named_words(query, &world))
            .unwrap_or_default();
        let mut rows: Vec<BotRowInfo> = every_row(&world)
            .filter(|row| keep(row) && names_hold(row, &subject))
            .cloned()
            .collect();
        // J22's follow-up ("the latest messages in the Team pool" read
        // "Release"): a pool named by the words comes first.
        if args.kinds.contains(&KindArg::Pool) {
            let named = pool_rows(cx, args.query.as_str())?;
            rows.retain(|r| {
                !named
                    .iter()
                    .any(|pool| r.kind == pool.kind && r.id == pool.id)
            });
            rows.splice(0..0, named);
        }
        let limit = usize::try_from(args.limit).unwrap_or(PAGE).min(PAGE);
        let mut facts = found_facts(&mut rows, limit);
        if !unnamed.is_empty() {
            facts.push(format!(
                "words naming no record: \u{201c}{}\u{201d}",
                unnamed.join(" ")
            ));
        }
        facts.extend(none_called(&args, &world));
        let mut out = page_of(rows, limit, line);
        out.facts.extend(facts);
        Ok(out)
    }
}

/// 0.5.11 (no keyword routing: the find is the listing): a find's total
/// when its rows don't hold every match, and the names past them, up to
/// [`LISTED_MAX`](crate::features::bot::names::LISTED_MAX) in all, the
/// rest counted, as data lines (`rows` sorted as the page shows them).
fn found_facts(rows: &mut [BotRowInfo], shown: usize) -> Vec<String> {
    use crate::features::bot::names::{LISTED_MAX, quoted};
    rows.sort_by_key(|row| std::cmp::Reverse(row.at_ms.unwrap_or(i64::MIN)));
    // Every row shown is the whole list: its rows are its total.
    if rows.len() <= shown {
        return Vec::new();
    }
    let mut facts = vec![format!("in all: {}", rows.len())];
    let past = rows.get(shown..).unwrap_or_default();
    let named: Vec<String> = past
        .iter()
        .filter(|row| !row.name_hidden && !row.title.trim().is_empty())
        .take(LISTED_MAX.saturating_sub(shown))
        .map(|row| quoted(&row.title))
        .collect();
    let rest = past.len().saturating_sub(named.len());
    if !named.is_empty() || rest > 0 {
        let mut said = named.join(", ");
        if rest > 0 {
            said = if said.is_empty() {
                format!("{rest} more")
            } else {
                format!("{said} and {rest} more")
            };
        }
        facts.push(format!("past these: {said}"));
    }
    facts
}

/// "none is called “web”, a project's name": the names the words give
/// that no record of the kinds asked has, crossed from the records they
/// name ([`crate::features::ai::world::assemble::named_records`]), never
/// the words alone.
fn none_called(args: &SearchArgs, world: &World) -> Vec<String> {
    // A project's or an App's find reads their sessions: no name of
    // theirs to cross.
    let records = !args.kinds.is_empty()
        && args.kinds.iter().all(|k| {
            matches!(
                k,
                KindArg::Session | KindArg::Task | KindArg::Account | KindArg::Pool
            )
        });
    let Some(query) = given(&args.query).filter(|_| records) else {
        return Vec::new();
    };
    let resolved = crate::features::ai::world::assemble::named_records(world, query);
    let names: Vec<String> = every_row(world)
        .filter(|row| args.kinds.iter().any(|k| k.holds(row.kind)))
        .map(|row| row.title.clone())
        .collect();
    crate::features::bot::names::not_called(&resolved, &names)
        .map(|said| {
            said.split(crate::features::bot::abilities::ITEM)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// Pools whose name holds `query`'s words (every pool Pools lists when
/// blank), as rows through the guard. 0.5.11: a pool the Pools screen
/// doesn't list (an empty project pool) is found by its name only.
fn pool_rows(cx: &ToolCx<'_>, query: &str) -> Result<Vec<BotRowInfo>, ToolError> {
    let words: Vec<String> = query
        .split_whitespace()
        .map(str::to_lowercase)
        .filter(|w| w.chars().count() > 2)
        .collect();
    let mut removed = Vec::new();
    let mut pools: Vec<_> = cx
        .reads
        .pools()?
        .into_iter()
        .filter(|pool| {
            let name = pool.name.to_lowercase();
            if words.is_empty() {
                pool.listed
            } else {
                words.iter().any(|w| name.contains(w.as_str()))
            }
        })
        .collect();
    // "My pool", no name: the one its members wrote in last first.
    if words.is_empty() {
        let newest = |id: &str| {
            cx.reads
                .pool_messages(id, 1)
                .ok()
                .and_then(|m| m.first().map(|(_, _, at, _)| *at))
                .unwrap_or(i64::MIN)
        };
        pools.sort_by_cached_key(|pool| std::cmp::Reverse(newest(pool.id.as_str())));
    }
    Ok(pools
        .into_iter()
        .map(|pool| {
            let (title, hidden) = guarded_into(&pool.name, &mut removed);
            BotRowInfo {
                name_hidden: hidden,
                ..empty_row(BotRowKind::Pool, pool.id, title)
            }
        })
        .collect())
}

/// `get_record`'s arguments.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefArgs {
    /// The handle (`@1`, `r3`).
    #[serde(rename = "ref")]
    pub handle: String,
}

/// `get_record`.
pub struct GetRecord;

const GET: ToolSpec = ToolSpec::read(
    "get_record",
    "Read one record now by its handle (@1, r3): a project, app or pool gives its records.",
    || {
        shape::object(
            "GetRecord",
            &[(
                "ref",
                "The record's handle, such as @1 or r3.",
                handle_shape(),
            )],
        )
    },
    Cost::Cheap,
    300,
);

impl TypedTool for GetRecord {
    type Args = RefArgs;

    fn spec(&self) -> &ToolSpec {
        &GET
    }

    fn run(&self, args: RefArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        match cx.resolve(&args.handle) {
            Ok(issued) => read_one(&issued, cx),
            // The G step audit (rosa 45: two sessions named
            // "export-bookings"; rosa 41: a project and its own pool): a
            // read on a name several records share reads each of them, a
            // step the model would spend picking one. An act still names
            // one record by its handle.
            Err(ToolError::Candidates { of, .. }) => {
                let mut out = ToolOutput::default();
                for issued in &of {
                    let one = read_one(issued, cx)?;
                    out.line = one.line;
                    for row in one.rows {
                        if !out
                            .rows
                            .iter()
                            .any(|r| r.kind == row.kind && r.id == row.id)
                        {
                            out.rows.push(row);
                        }
                    }
                }
                out.total = u32::try_from(out.rows.len()).unwrap_or(u32::MAX);
                out.facts.insert(
                    0,
                    format!("that name is shared by {} records; each follows", of.len()),
                );
                Ok(out)
            }
            Err(other) => Err(other),
        }
    }
}

/// One record read by its issued handle.
fn read_one(
    issued: &crate::features::ai::tools::refs::Issued,
    cx: &ToolCx<'_>,
) -> Result<ToolOutput, ToolError> {
    let line = StepLine {
        key: "read_record",
        args: vec![line_quote(&issued.name)],
    };
    if issued.kind == RefKind::FeedItem {
        return super::feed::item_output(&issued.id, cx);
    }
    // 0.5.5: one record by its id reads that record (the service reads
    // it alone where it can), never every session.
    let one = |kind: BotRowKind| -> Result<ToolOutput, ToolError> {
        let row = cx.reads.record(issued.kind, &issued.id)?;
        let row = row.unwrap_or_else(|| BotRowInfo {
            gone: true,
            ..empty_row(kind, issued.id.clone(), issued.name.clone())
        });
        Ok(page_of(vec![row], 1, line.clone()))
    };
    match issued.kind {
        RefKind::Session => return one(BotRowKind::Session),
        RefKind::Task => return one(BotRowKind::Task),
        RefKind::Account => return one(BotRowKind::Account),
        _ => {}
    }
    let world = cx.reads.world()?;
    Ok(match issued.kind {
        RefKind::Memory => {
            let memories = cx.reads.memories("")?;
            let row = memories
                .into_iter()
                .find(|row| row.id == issued.id)
                .unwrap_or_else(|| BotRowInfo {
                    gone: true,
                    ..empty_row(BotRowKind::Memory, issued.id.clone(), issued.name.clone())
                });
            page_of(vec![row], 1, line)
        }
        RefKind::Project => page_of(
            every_row(&world)
                .filter(|row| row.project_id.as_deref() == Some(issued.id.as_str()))
                .cloned()
                .collect(),
            PAGE,
            line,
        ),
        RefKind::App => page_of(
            world
                .sessions
                .iter()
                .filter(|row| row.app_id.as_deref() == Some(issued.id.as_str()))
                .cloned()
                .collect(),
            PAGE,
            line,
        ),
        RefKind::Pool => pool_output(&world, &issued.id, &issued.name, PAGE, line),
        RefKind::Session | RefKind::Task | RefKind::Account | RefKind::FeedItem => {
            ToolOutput::default()
        }
    })
}

/// A pool's row first, then its tasks newest first.
fn pool_output(world: &World, pool: &str, name: &str, limit: usize, line: StepLine) -> ToolOutput {
    let tasks: Vec<BotRowInfo> = world
        .tasks
        .iter()
        .filter(|row| row.pool_id.as_deref() == Some(pool))
        .cloned()
        .collect();
    let mut out = page_of(tasks, limit.saturating_sub(1), line);
    out.rows.insert(
        0,
        empty_row(BotRowKind::Pool, pool.to_owned(), name.to_owned()),
    );
    out.total = out.total.saturating_add(1);
    out
}

/// `tasks`' arguments.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct TasksArgs {
    /// A pool's handle (blank: every pool).
    pub pool: String,
    /// The state to keep.
    pub state: StateArg,
    /// Words in the task's title (blank: any).
    pub text: String,
    /// The most rows, 1 to 8.
    pub limit: u32,
}

impl Default for TasksArgs {
    fn default() -> Self {
        Self {
            pool: String::new(),
            state: StateArg::Any,
            text: String::new(),
            limit: 8,
        }
    }
}

/// `tasks`.
pub struct Tasks;

const TASKS: ToolSpec = ToolSpec::read(
    "tasks",
    "List tasks, in one pool or all, by state or words in their titles.",
    || {
        shape::object(
            "Tasks",
            &[
                ("pool", "A pool's handle, or blank for all.", handle_shape()),
                ("state", "A state to keep, or any.", state_shape()),
                ("text", "Words in the title, or blank.", shape::text()),
                ("limit", "The most tasks, 1 to 8.", shape::integer(1, 8)),
            ],
        )
    },
    Cost::Cheap,
    400,
);

impl TypedTool for Tasks {
    type Args = TasksArgs;

    fn spec(&self) -> &ToolSpec {
        &TASKS
    }

    fn validate(&self, args: &TasksArgs) -> Result<(), ToolError> {
        within("limit", args.limit, 1, 8)
    }

    fn run(&self, args: TasksArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let pool = match given(&args.pool) {
            Some(handle) => {
                let issued = cx.resolve(handle)?;
                if issued.kind != RefKind::Pool {
                    return Err(ToolError::BadArgs {
                        field: "pool".to_owned(),
                        why: "must be a pool's handle",
                    });
                }
                Some(issued.id.clone())
            }
            None => None,
        };
        let text = args.text.trim().to_lowercase();
        let world = cx.reads.world()?;
        let rows = world
            .tasks
            .iter()
            .filter(|row| pool.is_none() || row.pool_id == pool)
            .filter(|row| args.state.holds(row))
            .filter(|row| text.is_empty() || row.title.to_lowercase().contains(&text))
            .cloned()
            .collect();
        let line = StepLine {
            key: "listed_tasks",
            args: vec![line_quote(&args.text)],
        };
        let limit = usize::try_from(args.limit).unwrap_or(PAGE).min(PAGE);
        Ok(page_of(rows, limit, line))
    }
}

/// `pools`' arguments.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct PoolsArgs {
    /// A pool's handle (blank: every pool).
    pub pool: String,
}

/// `pools`.
pub struct Pools;

const POOLS: ToolSpec = ToolSpec::read(
    "pools",
    "List the pools, or read one pool's tasks by its handle.",
    || {
        shape::object(
            "Pools",
            &[(
                "pool",
                "A pool's handle, or blank for every pool.",
                handle_shape(),
            )],
        )
    },
    Cost::Cheap,
    300,
);

impl TypedTool for Pools {
    type Args = PoolsArgs;

    fn spec(&self) -> &ToolSpec {
        &POOLS
    }

    fn run(&self, args: PoolsArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let line = StepLine {
            key: "listed_pools",
            args: Vec::new(),
        };
        if let Some(handle) = given(&args.pool) {
            let issued = cx.resolve(handle)?;
            if issued.kind != RefKind::Pool {
                return Err(ToolError::BadArgs {
                    field: "pool".to_owned(),
                    why: "must be a pool's handle",
                });
            }
            let world = cx.reads.world()?;
            return Ok(pool_output(&world, &issued.id, &issued.name, PAGE, line));
        }
        let rows = pool_rows(cx, "")?;
        Ok(page_of(rows, PAGE, line))
    }
}
