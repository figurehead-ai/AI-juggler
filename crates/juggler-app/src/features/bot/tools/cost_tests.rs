//! AJ-E3805 R7: each of Bot's read tools measured on the 5,000-event
//! fixture (the feed's own: 5,000 events over 2,000 sessions) by **work
//! done, in rows read**: the records, posts, names and lines the app's
//! read services handed the tool for one call, through [`AppReads`] as a
//! question's run uses it (one snapshot of the records a run, so a second
//! tool in the same run reads none of them again). No wall-clock bound
//! (AJ-E817); the 50 ms time is `just load-gate`'s. Printed as one line a
//! tool for the evidence manifest; the assertions hold every tool to a
//! bounded read: one snapshot of the records plus at most the feed walk's
//! cap, never the whole journal.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use serde_json::json;

use super::app_reads::AppReads;
use crate::features::ai::tools::reads::{FeedAsk, FeedWindow, PoolBrief, Reads, TurnBrief};
use crate::features::ai::tools::registry::register_all;
use crate::features::ai::tools::{RefTable, Row, ToolCx, ToolError};
use crate::features::bot::dto::{BotLang, BotRowKind};
use crate::features::bot::environment::{ClockEnv, MachineStatus};
use crate::features::bot::world::{Listed, World, empty_row};
use crate::features::feed::dto::FeedItemInfo;

/// [`AppReads`], counting the rows each read hands back.
struct Counted<'a> {
    inner: &'a AppReads,
    rows: AtomicUsize,
    world_read: AtomicBool,
}

impl Counted<'_> {
    fn add(&self, n: usize) {
        self.rows.fetch_add(n, Ordering::Relaxed);
    }

    /// The feed posts `read` walked.
    fn walking<T>(&self, read: impl FnOnce() -> T) -> T {
        let before = self.inner.walked();
        let out = read();
        self.add(self.inner.walked() - before);
        out
    }
}

impl Reads for Counted<'_> {
    fn world(&self) -> Result<Arc<World>, ToolError> {
        let world = self.inner.world()?;
        // The snapshot is read once a run (AppReads keeps it).
        if !self.world_read.swap(true, Ordering::Relaxed) {
            self.add(
                world.sessions.len()
                    + world.tasks.len()
                    + world.accounts.len()
                    + world.pools.len()
                    + world.removed.len(),
            );
        }
        Ok(world)
    }

    fn record(
        &self,
        kind: crate::features::ai::tools::RefKind,
        id: &str,
    ) -> Result<Option<Row>, ToolError> {
        // A record read alone is one row; one found in the snapshot is the
        // snapshot's read (counted once, by `world`).
        let out = self.inner.record(kind, id)?;
        if self.world_read.load(Ordering::Relaxed) || self.inner.world_read() {
            let _ = self.world()?;
        } else {
            self.add(usize::from(out.is_some()));
        }
        Ok(out)
    }

    fn feed_item(&self, id: &str) -> Result<Option<FeedItemInfo>, ToolError> {
        self.walking(|| self.inner.feed_item(id))
    }

    fn feed_window(&self, ask: &FeedAsk) -> Result<FeedWindow, ToolError> {
        self.walking(|| self.inner.feed_window(ask))
    }

    fn pools(&self) -> Result<Vec<PoolBrief>, ToolError> {
        let out = self.inner.pools()?;
        self.add(out.len());
        Ok(out)
    }

    fn listed(&self, of: crate::features::bot::count::Of) -> Result<Listed, ToolError> {
        let out = self.inner.listed(of)?;
        self.add(usize::try_from(out.total).unwrap());
        Ok(out)
    }

    fn clock(&self) -> ClockEnv {
        self.inner.clock()
    }

    fn machine(&self) -> MachineStatus {
        self.inner.machine()
    }

    fn memories(&self, query: &str) -> Result<Vec<Row>, ToolError> {
        let out = self.inner.memories(query)?;
        self.add(out.len());
        Ok(out)
    }

    fn session_turns(
        &self,
        session: &str,
        last: usize,
        words: bool,
    ) -> Result<Option<Vec<TurnBrief>>, ToolError> {
        let out = self.inner.session_turns(session, last, words)?;
        self.add(out.as_ref().map_or(0, Vec::len));
        Ok(out)
    }

    fn report_schedule(&self) -> Option<crate::features::ai::tools::reads::ReportSchedule> {
        self.inner.report_schedule()
    }

    fn report_prefs(&self) -> Result<(Vec<String>, Vec<String>), ToolError> {
        let out = self.inner.report_prefs()?;
        self.add(out.0.len() + out.1.len());
        Ok(out)
    }

    fn pool_messages(
        &self,
        pool: &str,
        limit: u32,
    ) -> Result<Vec<(String, String, i64, String)>, ToolError> {
        let out = self.inner.pool_messages(pool, limit)?;
        self.add(out.len());
        Ok(out)
    }

    fn settings(&self, area: &str) -> Result<Vec<String>, ToolError> {
        let out = self.inner.settings(area)?;
        self.add(out.len());
        Ok(out)
    }

    fn world_model(&self, query: &str, about: &[Row]) -> Result<Vec<String>, ToolError> {
        let out = self.inner.world_model(query, about)?;
        self.add(out.len());
        Ok(out)
    }

    fn world_cited(
        &self,
        query: &str,
        about: &[Row],
    ) -> Result<Vec<(String, Vec<Row>)>, ToolError> {
        let out = self.inner.world_cited(query, about)?;
        self.add(out.len());
        Ok(out)
    }
}

/// The most feed posts one read walks (`app_reads`' 14 pages of 30).
const WALK_CAP: usize = 14 * 30;

#[test]
fn each_read_tools_cost_in_rows_read_on_the_5000_event_fixture() {
    let (_dir, state) = crate::features::feed::tests::busy_app();
    let now = crate::features::feed::tests::BUSY_LAST + 60_000;
    let registry = register_all().unwrap();
    // The handles a question would hold: a session, a pool, a feed post.
    let (session, pool, records) = {
        let world = crate::features::bot::world::gather(&state).unwrap();
        let records = world.sessions.len()
            + world.tasks.len()
            + world.accounts.len()
            + world.pools.len()
            + world.removed.len();
        (
            world.sessions[0].clone(),
            world.pools.first().cloned(),
            records,
        )
    };
    let post = crate::features::feed::commands::feed_page_impl(
        &state,
        &crate::paging::PageRequest::first(30),
        &crate::features::feed::dto::FeedFiltersInfo::default(),
    )
    .unwrap()
    .items[0]
        .clone();
    let mut refs = RefTable::default();
    let session_handle = refs.issue(&session);
    let post_handle = refs.issue(&empty_row(
        BotRowKind::FeedItem,
        post.id.clone(),
        post.subject,
    ));
    let pool_handle = pool.as_ref().map(|p| refs.issue(p)).unwrap_or_default();
    let calls = [
        ("search_records", json!({ "query": "web" })),
        ("get_record", json!({ "ref": session_handle })),
        ("count", json!({ "of": "sessions" })),
        ("tasks", json!({})),
        ("pools", json!({})),
        ("pool_messages", json!({ "pool": pool_handle })),
        ("history", json!({})),
        ("feed_item", json!({ "ref": post_handle })),
        ("account_usage", json!({})),
        ("machine_status", json!({})),
        ("clock_env", json!({})),
        ("session_turns", json!({ "ref": session_handle, "last": 5 })),
        ("world", json!({ "words": "web" })),
        ("records", json!({ "action": "count", "kind": "sessions" })),
        ("about_bot", json!({ "topic": "all" })),
        ("memory_recall", json!({})),
        ("guide", json!({ "query": "add a pool" })),
        ("settings_read", json!({ "area": "notifications" })),
        ("window_facts", json!({})),
        ("report_prefs", json!({})),
    ];
    let stop = crate::features::ai::engine::Stop::at(
        std::time::Instant::now() + std::time::Duration::from_mins(1),
    );
    println!("cost-fixture: the snapshot's records, 5,000 feed events");
    for (name, args) in calls {
        // Each tool alone, as the first read of a run (its own snapshot).
        let reads = AppReads::new(&state, now);
        let counted = Counted {
            inner: &reads,
            rows: AtomicUsize::new(0),
            world_read: AtomicBool::new(false),
        };
        let cx = ToolCx {
            reads: &counted,
            refs: &refs,
            on_device: true,
            last_messages: true,
            stop: &stop,
            now_ms: now,
            lang: BotLang::En,
            user_words: &[],
            model: None,
            embed: None,
        };
        let tool = registry.get(name).unwrap();
        let out = tool.call(&args, &cx);
        let rows = counted.rows.load(Ordering::Relaxed);
        println!(
            "cost {name}: {rows} rows read; {} shown; {}",
            out.as_ref().map_or(0, |o| o.rows.len()),
            out.as_ref()
                .map_or_else(|e| format!("error {}", e.code()), |_| "ok".to_owned())
        );
        assert!(out.is_ok(), "{name}: {:?}", out.err());
        assert!(
            rows <= records + WALK_CAP,
            "{name} read {rows} rows: more than one snapshot and one walk"
        );
        // A record by its id reads that one record.
        if name == "get_record" {
            assert_eq!(rows, 1, "get_record by id reads one row");
        }
    }
}

/// 0.5.5: a session and a task read alone by id are the rows the
/// snapshot holds for them (name, state, project, pool, need).
#[test]
fn a_record_read_alone_is_the_snapshots_row() {
    let (_dir, state) = crate::features::feed::tests::busy_app();
    let world = crate::features::bot::world::gather(&state).unwrap();
    let now = crate::features::feed::tests::BUSY_LAST + 60_000;
    for (kind, row) in [
        (
            crate::features::ai::tools::RefKind::Session,
            &world.sessions[0],
        ),
        (crate::features::ai::tools::RefKind::Task, &world.tasks[0]),
    ] {
        let alone = AppReads::new(&state, now)
            .record(kind, &row.id)
            .unwrap()
            .unwrap();
        assert_eq!(
            (
                &alone.title,
                alone.state,
                &alone.project,
                &alone.pool,
                alone.need
            ),
            (&row.title, row.state, &row.project, &row.pool, row.need),
            "{kind:?}"
        );
    }
}
