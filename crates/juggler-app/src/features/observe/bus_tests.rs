#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

//! AJ-E3712 (ADR-0036 §2.3): a pool's messages and a task's moves on the
//! observation bus, published where they are written. An agent's message
//! stored by `messages::send` and a task moved by `tasks::apply` reach
//! both subscribers: a watch on that pool fires (and a watch on another
//! pool the agent is also in does not), and the digest hears the agent.
//! The user's own message isn't published; a move to in progress isn't.
//! Fixture sessions of the fake terminal tool; nothing launched.

use std::sync::Arc;
use std::time::{Duration, Instant};

use juggler_agentbridge::wire::{TaskCreateArgs, TaskUpdateArgs};
use juggler_core::agent_access::AccessLevel;
use juggler_core::model::{SessionId, SessionStatus};
use juggler_core::storage::memory::Writers;
use juggler_core::storage::{MemberRef, PoolRole};

use super::*;
use crate::features::ai::memory::RedactionSecrets;
use crate::features::messages::send::{self, Author, Outgoing};
use crate::features::tasks::{Actor, apply};
use crate::features::watches::conditions::Registry;
use crate::features::watches::model::{
    Condition, Lifetime, Matching, Param, Watch, WatchId, WatchTarget,
};
use crate::features::watches::runtime::Facts;
use crate::features::watches::store::{Origin, WatchStore};

struct Lab {
    _dir: tempfile::TempDir,
    state: Arc<AppState>,
    team: String,
    other: String,
    writers: Writers,
}

/// Two running sessions of the fake terminal tool, `s1` and `s2`, both in
/// two pools, "Team" (at Full) and "Other".
fn lab() -> Lab {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::state_with(
        dir.path().join("data"),
        vec![Arc::new(juggler_adapters::fake::FakeHarnessAdapter::new(
            "/bin/true",
        ))],
    );
    let (team, other) = {
        let storage = state.storage.lock().unwrap();
        storage
            .accounts()
            .insert(&crate::test_support::account(
                "acct-1",
                juggler_adapters::fake::FAKE_HARNESS_ID,
                "Lab",
                dir.path().join("acct"),
            ))
            .unwrap();
        storage
            .profiles()
            .insert(&crate::test_support::launch_settings("p1", "Lab", "acct-1"))
            .unwrap();
        for id in ["s1", "s2"] {
            storage
                .sessions()
                .insert(&crate::test_support::instance(
                    id,
                    "p1",
                    SessionStatus::Running,
                    dir.path().join(id),
                ))
                .unwrap();
        }
        let team = storage.pools().create("Team", None).unwrap().id;
        let other = storage.pools().create("Other", None).unwrap().id;
        for pool in [&team, &other] {
            for (id, role) in [("s1", PoolRole::Lead), ("s2", PoolRole::Member)] {
                storage
                    .pools()
                    .join(
                        pool,
                        &MemberRef::Session(SessionId::new(id)),
                        &[],
                        role,
                        None,
                    )
                    .unwrap();
            }
        }
        storage
            .agent_access()
            .set_level(&team, AccessLevel::Full, &std::collections::BTreeSet::new())
            .unwrap();
        (team, other)
    };
    Lab {
        _dir: dir,
        state,
        team,
        other,
        writers: Writers::for_tests(),
    }
}

impl Lab {
    /// A watch on `pool` for `condition`, told even in quiet hours.
    fn watch(&self, id: &str, pool: &str, code: &str, param: Option<Param>) {
        let now = crate::commands::now_millis();
        let watch = Watch {
            id: WatchId(id.into()),
            targets: vec![WatchTarget::Pool(pool.to_owned())],
            matching: Matching::Each,
            conditions: vec![Condition {
                code: code.into(),
                param,
            }],
            lifetime: Lifetime::Always,
            paused: false,
            even_in_quiet_hours: true,
            created_ms: now,
        };
        let storage = self.state.storage.lock().unwrap();
        WatchStore::new(&storage, &Registry::shipped())
            .create(
                &self.writers.watches,
                &RedactionSecrets,
                &watch,
                &Origin::WatchesView,
                now,
            )
            .unwrap();
    }

    /// The `watch` notices' keys told so far.
    fn told(&self) -> Vec<String> {
        let storage = self.state.storage.lock().unwrap();
        let mut stmt = storage
            .raw_conn()
            .prepare("SELECT key FROM notices WHERE kind = 'watch' ORDER BY id")
            .unwrap();
        stmt.query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    /// Waits until `n` watch notices are told (10 s at most).
    fn wait_told(&self, n: usize) -> Vec<String> {
        let started = Instant::now();
        loop {
            let told = self.told();
            if told.len() >= n || started.elapsed() > Duration::from_secs(10) {
                return told;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn send(&self, from: Author, body: &str) {
        send::send(
            &self.state,
            &Outgoing {
                pool_id: self.team.clone(),
                from,
                to: "pool".into(),
                kind: None,
                subject: Some(body.into()),
                body: body.into(),
                thread: None,
                reply_to: None,
                deliver: false,
            },
        )
        .unwrap_or_else(|refused| panic!("not sent: {refused:?}"));
    }
}

fn agent(session: &str) -> Author {
    Author::Agent {
        session: SessionId::new(session),
        member_ref: format!("session:{session}"),
        name: session.to_owned(),
        tool: "Fake".into(),
    }
}

fn lead() -> Actor {
    Actor {
        session: Some(SessionId::new("s1")),
        member_ref: "session:s1".into(),
        name: "s1".into(),
        role: juggler_core::tasks::Role::Lead,
        refs: vec!["session:s1".into()],
    }
}

/// Waits until the digest has a due time (the bus's thread fanned out).
fn wait_due(state: &AppState) -> Option<i64> {
    let started = Instant::now();
    loop {
        let due = state.digests.due_at();
        if due.is_some() || started.elapsed() > Duration::from_secs(10) {
            return due;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_pool_fact_is_about_that_pool_alone_and_its_agent() {
    let lab = lab();
    let storage = lab.state.storage.lock().unwrap();
    let facts = Facts::new(&storage, &lab.state);
    let about = facts.pool_subject(&lab.team, Some("s1"));
    assert_eq!(
        about.pools,
        std::slice::from_ref(&lab.team),
        "never the agent's other pools"
    );
    assert_eq!(about.session.as_deref(), Some("s1"));
    assert_eq!(about.account.as_deref(), Some("acct-1"));
    let users = facts.pool_subject(&lab.team, None);
    assert_eq!(users.session, None);
    assert_eq!(users.pools, std::slice::from_ref(&lab.team));
}

#[test]
fn an_agents_message_is_heard_by_its_pools_watch_and_the_digest() {
    let lab = lab();
    lab.watch("w-a1", &lab.team, "pool_message", None);
    lab.watch("w-a2", &lab.other, "pool_message", None);
    lab.watch(
        "w-a3",
        &lab.team,
        "pool_message",
        Some(Param::Agent("s2".into())),
    );
    // The user's own message isn't news: nothing is published.
    lab.send(Author::User, "Morning, both");
    std::thread::sleep(Duration::from_millis(200));
    assert!(lab.told().is_empty(), "{:?}", lab.told());
    assert_eq!(lab.state.digests.due_at(), None);
    let before = crate::commands::now_millis();
    lab.send(agent("s1"), "The schema is ready for review");
    let told = lab.wait_told(1);
    std::thread::sleep(Duration::from_millis(200));
    let told_now = lab.told();
    assert_eq!(told_now.len(), 1, "{told_now:?}");
    assert!(told[0].starts_with("watch:w-a1:"), "{told:?}");
    // The report's triggers heard s1 (ADR-0042 §2): a message is calm
    // news, so it waits for a time of day or enough progress.
    let started = Instant::now();
    while lab.state.digests.changed() == 0 && started.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(lab.state.digests.changed(), 1, "the report heard the agent");
    assert_eq!(lab.state.digests.due_at(), None, "a message is calm news");
    let _ = before;
}

#[test]
fn a_task_moved_to_blocked_done_or_in_review_is_heard_and_blocked_is_notable() {
    let lab = lab();
    // No quiet hours: a due time held to their end would make the test
    // depend on the hour it runs (it failed after 10 PM, 2026-12-03).
    lab.state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set("alert_quiet_hours", "0-0")
        .unwrap();
    lab.watch(
        "w-b1",
        &lab.team,
        "task_changes",
        Some(Param::TaskState(TaskState::Blocked)),
    );
    lab.watch(
        "w-b2",
        &lab.team,
        "task_changes",
        Some(Param::TaskState(TaskState::InReview)),
    );
    let actor = lead();
    let id = apply::create(
        &lab.state,
        &actor,
        &lab.team,
        &TaskCreateArgs {
            title: "Build the orders API".into(),
            ..TaskCreateArgs::default()
        },
    )
    .unwrap()
    .id;
    apply::claim(&lab.state, &actor, &lab.team, &id).unwrap();
    let update = |status: &str| {
        apply::update(
            &lab.state,
            &actor,
            &lab.team,
            &TaskUpdateArgs {
                task: id.clone(),
                status: Some(status.into()),
                note: (status == "blocked").then(|| "waiting on the schema".into()),
                ..TaskUpdateArgs::default()
            },
        )
        .unwrap_or_else(|refused| panic!("{status}: {refused:?}"))
    };
    let before = crate::commands::now_millis();
    update("blocked");
    let told = lab.wait_told(1);
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].starts_with("watch:w-b1:"), "{told:?}");
    let due = wait_due(&lab.state).expect("the report heard the move");
    let wait = crate::features::digest::scheduler::NEED_WAIT_MS;
    assert!(
        due - before <= wait + 5_000 && due - before >= wait - 5_000,
        "a blocked task is a need: Important if left 10 minutes (ADR-0042 §2.1)"
    );
    // Back to work: no state a watch names, nothing told.
    update("in_progress");
    update("in_review");
    let told = lab.wait_told(2);
    std::thread::sleep(Duration::from_millis(200));
    let told = if told.len() == 2 { lab.told() } else { told };
    assert_eq!(told.len(), 2, "{told:?}");
    assert!(told[1].starts_with("watch:w-b2:"), "{told:?}");
}
