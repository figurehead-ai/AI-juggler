//! The rows of the tree of who works for a session: what works now, what
//! finished by day, the sessions it started and theirs, and that every
//! count says the same things.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test's failure is its panic"
)]

use std::sync::Arc;

use juggler_adapter::subagents::SubagentStatus;
use juggler_core::model::{ConversationId, SessionStatus, Timestamp};

use super::count;
use super::dto::{SubagentRowInfo, SubagentsInfo, SubagentsQuery};
use super::standing::Standing;
use super::tests::{alone, at, found_for, found_turns, info, keys, listed, rows_for, session};
use super::tree::{NO_KIND, Part, SESSION_KIND};
use crate::features::conversations::scan::{LiveEntry, LiveModel, StartedLink, State};
use crate::features::notifications::{
    centre::{self, Snooze},
    needs,
};
use crate::paging::PageRequest;
use crate::state::AppState;
use crate::test_support::{instance, launch_settings};

/// The day every fixture's subagents ended on.
const DAY: &str = "day:2026-10-27";

fn ask(parts: &[Part], query: SubagentsQuery) -> (Vec<String>, SubagentsInfo) {
    let info = listed(parts, &query, &PageRequest::first(200)).unwrap();
    (keys(&info.page.items), info)
}

fn row<'a>(info: &'a SubagentsInfo, key: &str) -> &'a SubagentRowInfo {
    info.page
        .items
        .iter()
        .find(|row| row.key == key)
        .unwrap_or_else(|| unreachable!("{key} in {:?}", keys(&info.page.items)))
}

/// A session started by the part at `parent`, in `state`.
fn started(id: &str, state: Option<&str>, parent: usize) -> Part {
    let mut session = info(id, state);
    session.started = true;
    Part {
        session,
        found: None,
        parent: Some(parent),
        own: false,
        counted: false,
    }
}

/// The page's session with four subagents (a1 and the n1 it started run,
/// a2 failed, a3 is done) and none started.
fn four(dir: &tempfile::TempDir) -> Vec<Part> {
    alone(found_turns(dir.path()))
}

#[test]
fn what_works_comes_first_then_what_finished_with_the_newest_day_open() {
    let dir = tempfile::tempdir().unwrap();
    let parts = four(&dir);
    let (rows, info) = ask(&parts, SubagentsQuery::default());
    assert_eq!(
        rows,
        [
            "g:working",
            "a:a1",
            "a:n1",
            "g:finished",
            &format!("g:{DAY}"),
            "a:a3",
            "a:a2"
        ]
    );
    let day = row(&info, &format!("g:{DAY}")).section.clone().unwrap();
    assert_eq!(
        (day.what.as_str(), day.count, day.done, day.failed),
        ("day", 2, 1, 1)
    );
    assert_eq!(day.tokens, Some(550));
    assert!(day.open);
    let n1 = row(&info, "a:n1");
    assert_eq!((n1.guides.clone(), n1.last), (vec![false], true));
    let a1 = row(&info, "a:a1").agent.as_ref().unwrap();
    assert_eq!(
        (a1.tokens, a1.own_tokens, a1.children),
        (Some(450), Some(400), 1),
        "a parent's tokens include its children's"
    );
    assert_eq!(a1.model.as_deref(), Some("claude-sonnet-4-5"));
    assert_eq!((info.summary.working, info.running), (2, 2));
}

#[test]
fn an_older_day_is_folded_and_opens_on_asking() {
    let dir = tempfile::tempdir().unwrap();
    let mut found = found_turns(dir.path());
    let yesterday = 24 * 3_600_000;
    for agent in &mut found.agents {
        if agent.id == "a2" {
            agent.ended_ms = agent.ended_ms.map(|ended| ended - yesterday);
        }
    }
    let parts = alone(found);
    let (rows, info) = ask(&parts, SubagentsQuery::default());
    assert_eq!(
        rows[3..],
        ["g:finished", "g:day:2026-10-27", "a:a3", "g:day:2026-10-26"]
    );
    let older = row(&info, "g:day:2026-10-26").section.clone().unwrap();
    assert_eq!((older.count, older.failed, older.open), (1, 1, false));
    let (rows, _) = ask(
        &parts,
        SubagentsQuery {
            open: vec!["day:2026-10-26".to_owned()],
            closed: vec!["working".to_owned(), "day:2026-10-27".to_owned()],
            ..SubagentsQuery::default()
        },
    );
    assert_eq!(
        rows,
        [
            "g:working",
            "g:finished",
            "g:day:2026-10-27",
            "g:day:2026-10-26",
            "a:a2"
        ]
    );
}

#[test]
fn a_started_session_that_works_is_listed_and_counted_with_no_subagent_running() {
    // The report: the Overview said one was working, the tab said nothing.
    let dir = tempfile::tempdir().unwrap();
    let mut parts = alone(found_for(&session(dir.path(), 0), false));
    parts.push(started("side", Some("working"), 0));
    let (rows, info) = ask(&parts, SubagentsQuery::default());
    assert_eq!(rows[..2], ["g:working", "s:side"]);
    assert_eq!(
        (
            info.summary.working,
            info.summary.running,
            info.summary.sessions_working
        ),
        (1, 0, 1)
    );
    assert_eq!(
        (info.summary.sessions, info.summary.sessions_further),
        (1, 0)
    );
    assert_eq!(
        row(&info, "g:working").section.as_ref().unwrap().sessions,
        1
    );
}

#[test]
fn a_started_sessions_own_subagents_nest_under_it_and_its_tokens_stay_its_own() {
    let (dir, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let mut parts = alone(found_for(&session(dir.path(), 1), true));
    let before = listed(&parts, &SubagentsQuery::default(), &PageRequest::first(50))
        .unwrap()
        .summary;
    let mut side = started("side", Some("working"), 0);
    side.found = Some(found_turns(other.path()));
    parts.push(side);
    parts.push(started("deeper", Some("working"), 1));
    let (rows, info) = ask(&parts, SubagentsQuery::default());
    assert_eq!(
        rows[..6],
        [
            "g:working",
            "s:side",
            "s:deeper",
            "a:side/a1",
            "a:side/n1",
            "a:a0@working",
        ]
    );
    assert_eq!(
        [1, 2, 3, 4].map(|n| info.page.items[n].guides.len()),
        [0, 1, 1, 2],
        "each a level under what started it"
    );
    let summary = &info.summary;
    assert_eq!(
        summary.working, 5,
        "both sessions, a1, n1 and the page's own n0"
    );
    assert_eq!((summary.sessions, summary.sessions_further), (1, 1));
    assert_eq!(
        summary.total,
        before.total + 2,
        "the subagents listed are counted: its working a1 and n1 too"
    );
    assert_eq!(
        (summary.tokens, summary.share_pct),
        (before.tokens, before.share_pct),
        "its tokens are never this session's"
    );
    let side = row(&info, "s:side");
    assert_eq!(side.open, Some(false), "its finished ones: on asking");
    let a1 = row(&info, "a:side/a1").agent.as_ref().unwrap();
    assert_eq!(a1.session.as_ref().unwrap().conversation_id, "side");
    // Opened, its finished ones too: counted nowhere but there.
    let query = SubagentsQuery {
        open: vec!["s:side".to_owned()],
        ..SubagentsQuery::default()
    };
    let (rows, info) = ask(&parts, query);
    assert!(rows.contains(&"a:side/a2".to_owned()) && rows.contains(&"a:side/a3".to_owned()));
    assert_eq!(info.summary.working, 5);
    assert_eq!(row(&info, "g:working").section.as_ref().unwrap().count, 5);
}

/// The headings' counts added up: what the header's numbers say together.
fn headings_sum(info: &SubagentsInfo) -> u32 {
    info.page
        .items
        .iter()
        .filter_map(|row| row.section.as_ref())
        .filter(|section| section.what != "day")
        .map(|section| section.count)
        .sum()
}

#[test]
fn the_headers_numbers_add_up_to_its_headings_three_levels_deep() {
    let (dir, other, third) = (
        tempfile::tempdir().unwrap(),
        tempfile::tempdir().unwrap(),
        tempfile::tempdir().unwrap(),
    );
    // The page's session, one it started with subagents of its own, and one
    // that one started, with its own too.
    let mut parts = alone(found_for(&session(dir.path(), 1), true));
    let mut side = started("side", Some("working"), 0);
    side.found = Some(found_turns(other.path()));
    parts.push(side);
    let mut deeper = started("deeper", Some("working"), 1);
    deeper.found = Some(found_turns(third.path()));
    parts.push(deeper);
    let (_, info) = ask(&parts, SubagentsQuery::default());
    let summary = &info.summary;
    assert_eq!(
        summary.total + summary.sessions + summary.sessions_further,
        headings_sum(&info),
        "one count, one meaning: subagents and sessions are what the headings list"
    );
    assert_eq!((summary.sessions, summary.sessions_further), (1, 1));
    assert_eq!(
        summary.working,
        row(&info, "g:working").section.as_ref().unwrap().count,
        "working now is the Working now heading"
    );
}

#[test]
fn a_session_waiting_on_the_user_and_a_closed_one_have_their_own_places() {
    let dir = tempfile::tempdir().unwrap();
    let mut parts = four(&dir);
    parts.push(started("asks", Some("asks_you"), 0));
    parts.push(started("shut", None, 0));
    let mut paused = started("paused", Some("idle"), 0);
    paused.session.standing = Standing::Paused;
    parts.push(paused);
    let (rows, info) = ask(&parts, SubagentsQuery::default());
    let place = |key: &str| rows.iter().position(|row| row == key).unwrap();
    assert!(place("g:working") < place("g:waiting") && place("g:waiting") < place("g:finished"));
    assert_eq!(rows[place("g:waiting") + 1], "s:asks");
    assert!(place("s:shut") > place("g:finished"));
    assert_eq!(rows[place("g:paused") + 1], "s:paused");
    assert!(place("g:waiting") < place("g:paused") && place("g:paused") < place("g:finished"));
    assert_eq!(
        (info.summary.sessions, info.summary.sessions_waiting),
        (3, 1)
    );
    assert_eq!(
        info.summary.attention, 2,
        "a2 failed, one session waits, the paused one is calm"
    );
}

/// One that did nothing for more than 12 hours was left on: after what
/// works, under its own heading, and in no count of what works or needs
/// attention. Its last activity says so, never its start.
#[test]
fn one_left_on_has_its_own_place_and_is_in_no_count_of_what_works() {
    const HOUR: i64 = 60 * 60 * 1000;
    let dir = tempfile::tempdir().unwrap();
    let mut found = found_turns(dir.path());
    let now = found.now_ms;
    for agent in &mut found.agents {
        if agent.status == SubagentStatus::Running {
            agent.started_ms = Some(now - 40 * HOUR);
            let quiet = if agent.id == "n1" { 1 } else { 13 };
            agent.details.last_activity_ms = Some(now - quiet * HOUR);
        }
    }
    let mut parts = alone(found);
    parts.push(started("asks", Some("asks_you"), 0));
    let (rows, info) = ask(&parts, SubagentsQuery::default());
    assert_eq!(
        rows[..7],
        [
            "g:working",
            "a:a1@working",
            "a:n1",
            "g:left",
            "a:a1",
            "g:waiting",
            "s:asks"
        ]
    );
    let a1 = row(&info, "a:a1").agent.as_ref().unwrap();
    assert_eq!(a1.status, "left");
    assert_eq!(a1.duration_ms, Some(27 * HOUR), "to its last activity");
    let summary = &info.summary;
    assert_eq!((summary.working, summary.running, info.running), (1, 1, 1));
    assert_eq!(summary.total, 4);
    assert_eq!(row(&info, "g:left").section.as_ref().unwrap().count, 1);
    assert_eq!(summary.attention, 2, "a2 failed and one waits");
}

#[test]
fn a_finished_subagent_whose_parent_still_works_says_who_started_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut found = found_turns(dir.path());
    for agent in &mut found.agents {
        if agent.id == "n1" {
            agent.status = SubagentStatus::Done;
            agent.ended_ms = juggler_core::time::timestamp_ms(&at(40));
        }
    }
    let (rows, info) = ask(&alone(found), SubagentsQuery::default());
    assert_eq!(rows[..2], ["g:working", "a:a1"]);
    let n1 = row(&info, "a:n1");
    assert_eq!(n1.by.as_deref(), Some("Audit the cart"));
    assert!(n1.guides.is_empty());
    assert_eq!(
        row(&info, "a:a3").by,
        None,
        "the session's own: nothing to say"
    );
}

#[test]
fn a_parent_the_records_dont_name_is_said_never_guessed() {
    let dir = tempfile::tempdir().unwrap();
    let mut found = found_turns(dir.path());
    for agent in &mut found.agents {
        if agent.id == "n1" {
            agent.parent = None;
        }
    }
    let (_, info) = ask(&alone(found), SubagentsQuery::default());
    let said = |key: &str| row(&info, key).agent.as_ref().unwrap().parent_unrecorded;
    assert!(said("a:n1"), "a subagent started it, not which");
    assert!(!said("a:a1"), "the session started it");
}

#[test]
fn views_search_type_and_order_narrow_and_keep_the_tree() {
    let dir = tempfile::tempdir().unwrap();
    let mut parts = four(&dir);
    parts.push(started("side", Some("idle"), 0));
    let search = |text: &str| SubagentsQuery {
        search: Some(text.to_owned()),
        ..SubagentsQuery::default()
    };
    let (rows, info) = ask(
        &parts,
        SubagentsQuery {
            view: Some("attention".to_owned()),
            ..SubagentsQuery::default()
        },
    );
    assert_eq!(rows, ["g:finished", &format!("g:{DAY}"), "a:a2"]);
    assert_eq!(info.matched, 1);
    // A nested match shows its parent, dimmed.
    let (rows, info) = ask(&parts, search("file:tax.ts"));
    assert_eq!(rows, ["g:working", "a:a1@working", "a:n1"]);
    assert_eq!(info.matched, 1);
    assert!(row(&info, "a:a1@working").context && !row(&info, "a:n1").context);
    let (rows, _) = ask(&parts, search("type:explore checkout"));
    assert_eq!(rows.last().unwrap(), "a:a3");
    let (rows, _) = ask(&parts, search("result of a3"));
    assert_eq!(rows.last().unwrap(), "a:a3", "the result is searched");
    let (rows, _) = ask(&parts, search("Session side"));
    assert_eq!(rows.last().unwrap(), "s:side", "a session by its title");
    let kind = |kind: &str| SubagentsQuery {
        kind: Some(kind.to_owned()),
        ..SubagentsQuery::default()
    };
    let (rows, _) = ask(&parts, kind("Explore"));
    assert_eq!(
        rows,
        [
            "g:working",
            "a:a1@working",
            "a:n1",
            "g:finished",
            &format!("g:{DAY}"),
            "a:a3"
        ]
    );
    let (rows, _) = ask(&parts, kind(SESSION_KIND));
    assert_eq!(rows, ["g:finished", &format!("g:{DAY}"), "s:side"]);
    // Most tokens first: one list, no days.
    let (rows, info) = ask(
        &parts,
        SubagentsQuery {
            sort: Some("tokens".to_owned()),
            ..SubagentsQuery::default()
        },
    );
    assert_eq!(
        rows,
        [
            "g:working",
            "a:a1",
            "a:n1",
            "g:finished",
            "a:a2",
            "a:a3",
            "s:side"
        ]
    );
    assert_eq!(
        info.kinds
            .iter()
            .map(|k| (k.kind.as_str(), k.count))
            .collect::<Vec<_>>(),
        [("Explore", 2), ("general-purpose", 2), (SESSION_KIND, 1)]
    );
}

#[test]
fn a_subagent_with_no_type_recorded_can_be_picked_by_type() {
    // 0.3.4: the Type picker listed only recorded types, so these could
    // not be reached; now they're "-" (No type recorded), last.
    let dir = tempfile::tempdir().unwrap();
    let mut found = found_turns(dir.path());
    let id = found.agents[0].id.clone();
    found.agents[0].kind = None;
    let parts = alone(found);
    let (_, info) = ask(&parts, SubagentsQuery::default());
    let last = info.kinds.last().unwrap();
    assert_eq!((last.kind.as_str(), last.count), (NO_KIND, 1));
    let picked: Vec<String> = rows_for(
        &parts,
        &SubagentsQuery {
            kind: Some(NO_KIND.to_owned()),
            ..SubagentsQuery::default()
        },
        50,
    )
    .into_iter()
    .filter(|row| !row.context)
    .filter_map(|row| row.agent.map(|agent| agent.id))
    .collect();
    assert_eq!(
        picked,
        [id],
        "only the untyped one (a parent shows as context)"
    );
}

#[test]
fn the_longest_first_ranks_sessions_and_subagents_by_one_time() {
    let ran = |id: &str, ms| {
        let mut part = started(id, Some("working"), 0);
        part.session.duration_ms = ms;
        part
    };
    let dir = tempfile::tempdir().unwrap();
    let mut parts = four(&dir);
    parts.extend([
        ran("unknown", None),
        ran("short", Some(1)),
        ran("long", Some(i64::MAX)),
    ]);
    let (rows, _) = ask(
        &parts,
        SubagentsQuery {
            sort: Some("longest".to_owned()),
            ..SubagentsQuery::default()
        },
    );
    let place = |key: &str| rows.iter().position(|row| row == key).unwrap();
    assert_eq!(place("s:long"), 1, "under its heading: {rows:?}");
    assert!(place("s:long") < place("a:a1"), "{rows:?}");
    assert!(place("a:a1") < place("s:short"), "{rows:?}");
    assert!(place("s:short") < place("s:unknown"), "{rows:?}");
}

#[test]
fn a_projects_page_is_its_sessions_together_each_a_row() {
    let (dir, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let own = |id: &str, state, found| Part {
        session: info(id, state),
        found: Some(found),
        parent: None,
        own: false,
        counted: true,
    };
    let parts = [
        own("one", Some("working"), found_turns(dir.path())),
        own("two", None, found_for(&session(other.path(), 3), false)),
    ];
    let (rows, info) = ask(&parts, SubagentsQuery::default());
    assert_eq!(
        rows[..4],
        ["g:working", "s:one@working", "a:one/a1", "a:one/n1"]
    );
    assert!(
        !row(&info, "s:one@working").context,
        "what its rows hang from, not dimmed"
    );
    assert_eq!(info.summary.total, 4 + 5);
    // The ended session's still-running one is unknown, not running.
    assert_eq!(
        (info.summary.working, info.summary.sessions),
        (2, 0),
        "a project starts none"
    );
    let named = row(&info, "a:one/a1").agent.as_ref().unwrap();
    assert_eq!(named.session.as_ref().unwrap().conversation_id, "one");
}

#[test]
fn the_rows_dont_depend_on_the_page_size_and_none_repeats() {
    let (dir, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let mut parts = alone(found_for(&session(dir.path(), 40), true));
    let mut side = started("side", Some("working"), 0);
    side.found = Some(found_for(&session(other.path(), 12), true));
    parts.push(side);
    let query = SubagentsQuery {
        open: vec!["s:side".to_owned()],
        ..SubagentsQuery::default()
    };
    let whole = keys(&rows_for(&parts, &query, 200));
    assert_eq!(keys(&rows_for(&parts, &query, 7)), whole);
    let unique: std::collections::HashSet<&String> = whole.iter().collect();
    assert_eq!(unique.len(), whole.len());
}

/// Two sessions in one repo of an account, `side` with one subagent its
/// records never saw end, all written at `when`.
fn lab_at(root: &std::path::Path, when: &str) -> (Arc<AppState>, String) {
    let state = crate::test_support::claude_repo(root, &["plan", "side"], &|id, repo| {
        let line = |kind: &str, content: serde_json::Value| {
            serde_json::json!({"type": kind, "sessionId": id, "cwd": repo, "timestamp": when,
                "message": {"role": kind, "content": content}})
            .to_string()
                + "\n"
        };
        let mut text = line("user", id.into());
        if id == "side" {
            text += &line(
                "assistant",
                serde_json::json!([{"type": "tool_use", "id": "t1", "name": "Agent",
                    "input": {"description": "Map the parsers", "prompt": "p", "subagent_type": "worker"}}]),
            );
        }
        text
    });
    crate::features::conversations::tick(&state).unwrap();
    let account = state.conversations.all().unwrap()[0].account_id.clone();
    (state, account)
}

/// A live look with `plan` idle and `side` in `side`'s state.
fn look(state: &Arc<AppState>, account: &str, side: Option<State>) {
    look_at(state, account, &[("side", side)]);
}

/// A live look with `plan` idle and each session it started in its state
/// (`None`: not open in an app).
fn look_at(state: &Arc<AppState>, account: &str, started: &[(&str, Option<State>)]) {
    let entry = |id: &str, state| LiveEntry {
        tool: "claude-code".into(),
        account_id: Some(account.to_owned()),
        session_id: id.into(),
        places: Vec::new(),
        state: Some(state),
        ..LiveEntry::default()
    };
    let model = LiveModel {
        entries: std::iter::once(entry("plan", State::Idle))
            .chain(
                started
                    .iter()
                    .filter_map(|(id, state)| Some(entry(id, (*state)?))),
            )
            .collect(),
        started: started
            .iter()
            .map(|(id, _)| StartedLink {
                tool: "claude-code".into(),
                parent: "plan".into(),
                session_id: (*id).into(),
                title: Some("Fix the totals".into()),
                last_activity_ms: None,
            })
            .collect(),
        ..LiveModel::default()
    };
    crate::features::conversations::ConversationIndex::look_for_test(state, model).unwrap();
}

#[test]
fn the_rail_and_the_tab_count_a_started_session_the_same() {
    let root = tempfile::tempdir().unwrap();
    let when = jiff::Timestamp::now().to_string();
    let (state, account) = lab_at(&root.path().canonicalize().unwrap(), &when);
    let rail = || {
        count::tick(&state);
        let rows = crate::features::conversations::commands::list_impl(&state).unwrap();
        let plan = count::counted_conversations(&state, rows)
            .into_iter()
            .find(|row| row.id == "plan")
            .unwrap();
        let started = plan.started_work.unwrap_or_default();
        (plan.subtask_count, started.sessions, started.subagents)
    };
    let tab = || {
        super::list_impl(
            &state,
            &account,
            "plan",
            &SubagentsQuery::default(),
            &PageRequest::first(50),
        )
        .unwrap()
    };
    look(&state, &account, Some(State::Working));
    assert_eq!(rail(), (Some(0), 1, 1));
    let info = tab();
    assert_eq!(info.state, "listed");
    let rows = keys(&info.page.items);
    assert_eq!(rows[..2], ["g:working", "s:side"]);
    assert_eq!(rows.len(), 3, "its running subagent under it: {rows:?}");
    assert_eq!(info.summary.working, 2, "as the rail's 0 + 1 + 1");
    let side = row(&info, "s:side").session.as_ref().unwrap();
    assert_eq!(side.title.as_deref(), Some("side"), "its name in the rail");
    let start = juggler_core::time::timestamp_ms(&when).unwrap();
    let ran = side.duration_ms.unwrap();
    let now = crate::commands::now_millis();
    assert!(
        (now - start - 60_000..=now - start).contains(&ran),
        "it works: from its start to now, {ran}"
    );
    assert_eq!(
        side.account_id.as_deref(),
        Some(account.as_str()),
        "it opens by its own id"
    );
    assert_eq!(side.state.as_deref(), Some("working"));

    // Its turn ended, its subagent still runs: it works in the background.
    look(&state, &account, Some(State::Idle));
    assert_eq!(rail(), (Some(0), 1, 1));
    assert_eq!(tab().summary.working, 2);

    // Closed: nothing works, and it is still said to be there.
    look(&state, &account, None);
    assert_eq!(rail(), (Some(0), 0, 0));
    let info = tab();
    assert_eq!((info.summary.working, info.summary.sessions), (0, 1));
    assert_eq!(keys(&info.page.items)[0], "g:finished");
}

/// A started session says and stands as its rail row does: a session at
/// its limit read Idle under Finished while the rail said "Limit reached".
#[test]
fn a_started_session_stands_where_its_rail_row_says() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path().canonicalize().unwrap();
    // Each own session, how it is, its need and where it stands.
    let own = [
        (
            "limit",
            SessionStatus::QuotaBlocked,
            Some("limit"),
            Standing::Waiting,
        ),
        (
            "stuck",
            SessionStatus::Stuck,
            Some("stuck"),
            Standing::Waiting,
        ),
        (
            "broke",
            SessionStatus::Failed,
            Some("failed"),
            Standing::Waiting,
        ),
        ("runs", SessionStatus::Running, None, Standing::Working),
        ("ended", SessionStatus::Finished, None, Standing::Finished),
    ];
    let ids: Vec<&str> = own
        .iter()
        .map(|(id, ..)| *id)
        .chain(["plan", "paused", "asks"])
        .collect();
    let state = crate::test_support::claude_repo(&root, &ids, &|id, repo| {
        let mut text =
            serde_json::json!({"type": "user", "sessionId": id, "cwd": repo, "timestamp": at(1),
            "message": {"role": "user", "content": id}})
            .to_string()
                + "\n";
        if id == "paused" {
            text += &serde_json::json!({"type": "assistant", "sessionId": id, "timestamp": at(9),
                "message": {"role": "assistant", "content": [{"type": "text", "text": "Stopped"}]},
                "error": "rate_limit", "isApiErrorMessage": true,
                "quotaLimits": {"status": "rejected", "rateLimitType": "five_hour", "resetsAt": 4_102_444_800_i64}})
            .to_string();
            text += "\n";
        }
        text
    });
    crate::features::conversations::tick(&state).unwrap();
    let account = state.conversations.all().unwrap()[0].account_id.clone();
    let now = crate::commands::now_millis();
    let project = {
        let storage = state.storage.lock().unwrap();
        storage
            .profiles()
            .insert(&launch_settings("rec", "Main", &account))
            .unwrap();
        for (id, status, ..) in own {
            let mut record = instance(&format!("own-{id}"), "rec", status, root.join("Dev/app"));
            record.conversation = Some(ConversationId::new(id));
            record.last_activity = Some(Timestamp::from_millis(now));
            storage.sessions().insert(&record).unwrap();
        }
        let project = storage.projects().ensure(&root.join("Dev/app")).unwrap();
        project.id.to_string()
    };
    look_at(
        &state,
        &account,
        &ids.iter()
            .filter(|id| **id != "plan")
            .map(|id| {
                let open = match *id {
                    "paused" => Some(State::DoneReview),
                    "asks" => Some(State::AsksYou),
                    _ => None,
                };
                (*id, open)
            })
            .collect::<Vec<_>>(),
    );
    let mut sources = needs::read_sources(&state, now);
    needs::refresh_from(&state, &sources, now);
    let page = PageRequest::first(100);
    let query = SubagentsQuery::default();
    let tab = || super::list_impl(&state, &account, "plan", &query, &page).unwrap();
    let info = tab();
    let of = |info: &SubagentsInfo, id: &str| {
        let session = row(info, &format!("s:{id}")).session.clone().unwrap();
        (session.need, session.standing, session.snoozed)
    };
    let on_project = super::project::project_impl(&state, &project, &query, &page).unwrap();
    for (id, _, need, standing) in own {
        let wanted = (need.map(str::to_owned), standing, false);
        assert_eq!(of(&info, id), wanted, "{id} in the tab");
        assert_eq!(of(&on_project, id), wanted, "{id} on the project page");
        let session = row(&info, &format!("s:{id}")).session.clone().unwrap();
        assert_eq!(session.instance.unwrap().id, format!("own-{id}"));
        assert!(session.conversation.is_none(), "one row, its session's");
    }
    assert_eq!(
        of(&info, "asks"),
        (Some("asks".to_owned()), Standing::Waiting, false)
    );
    // Its turn ended at the limit: nothing in it is done to review.
    assert_eq!(of(&info, "paused"), (None, Standing::Paused, false));
    let paused = row(&info, "s:paused").session.clone().unwrap();
    assert!(paused.conversation.unwrap().paused.is_some());

    let headings: Vec<&str> = info
        .page
        .items
        .iter()
        .filter_map(|row| Some(row.section.as_ref()?.what.as_str()))
        .collect();
    assert_eq!(
        headings,
        ["working", "waiting", "paused", "finished", "day"]
    );
    assert_eq!(
        info.summary.sessions_waiting, 4,
        "limit, stuck, broke, asks"
    );
    assert_eq!(info.summary.attention, 4, "the paused one is calm");
    let attention = SubagentsQuery {
        view: Some("attention".to_owned()),
        ..SubagentsQuery::default()
    };
    let asked = super::list_impl(&state, &account, "plan", &attention, &page).unwrap();
    assert_eq!(asked.matched, 4);

    // The rail counts the one that runs, as the tab does.
    count::tick(&state);
    let rows = crate::features::conversations::commands::list_impl(&state).unwrap();
    let plan = rows.into_iter().find(|row| row.id == "plan").unwrap();
    let started = plan.started_work.unwrap_or_default();
    assert_eq!((started.sessions, info.summary.sessions_working), (1, 1));

    // Snoozed, it keeps its word and its place, and nothing counts it.
    centre::snooze(
        &state.storage.lock().unwrap(),
        "s:own-limit",
        Snooze::Until(now + 600_000),
        now,
    )
    .unwrap();
    let info = tab();
    let limit = Some("limit".to_owned());
    assert_eq!(of(&info, "limit"), (limit, Standing::Waiting, true));
    assert_eq!(
        (info.summary.sessions_waiting, info.summary.attention),
        (3, 3)
    );

    // Its need ended: it leaves with it.
    sources.sessions.retain(|row| row.id != "own-stuck");
    needs::refresh_from(&state, &sources, now + 1);
    assert_eq!(of(&tab(), "stuck"), (None, Standing::Finished, false));
}

/// From the records to the word: a started session whose reply ended with a
/// subagent running works in the background, in its row and its place in
/// the tree; the session that started it is idle, since a session it
/// started isn't its own work. The subagent ends, and it goes Idle by
/// itself.
#[test]
fn a_session_with_only_its_subagents_running_works_in_the_background() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path().canonicalize().unwrap();
    let now = jiff::Timestamp::now().to_string();
    let (state, account) = lab_at(&root, &now);
    let conversation = state
        .conversations
        .all()
        .unwrap()
        .into_iter()
        .find(|one| one.summary.id == "side")
        .unwrap();
    // Followed once it is seen open, then read by the next look.
    let looked = || {
        look(&state, &account, Some(State::Idle));
        count::tick(&state);
        look(&state, &account, Some(State::Idle));
        count::tick(&state);
        let rows = crate::features::conversations::commands::list_impl(&state).unwrap();
        let rows = count::counted_conversations(&state, rows);
        let of = |id: &str| rows.iter().find(|row| row.id == id).unwrap().clone();
        let page = PageRequest::first(50);
        let info =
            super::list_impl(&state, &account, "plan", &SubagentsQuery::default(), &page).unwrap();
        let side = row(&info, "s:side").session.clone().unwrap();
        (of("plan"), of("side"), side, info.summary)
    };
    let (plan, side, row, summary) = looked();
    assert_eq!(side.state.as_deref(), Some("working_background"));
    assert_eq!(side.still_running.unwrap().note, "1 subagent still running");
    assert_eq!(plan.state.as_deref(), Some("idle"));
    assert!(plan.still_running.is_none());
    assert_eq!(row.standing, Standing::Working);
    let started = plan.started_work.unwrap();
    assert_eq!((started.sessions, started.subagents), (1, 1));
    assert_eq!(summary.working, 2, "as the rail's 0 + 1 + 1");

    let ended = serde_json::json!({"type": "user", "sessionId": "side", "timestamp": now,
        "message": {"role": "user", "content":
            [{"type": "tool_result", "tool_use_id": "t1", "content": "Mapped"}]}});
    let path = &conversation.path;
    std::fs::write(
        path,
        std::fs::read_to_string(path).unwrap() + &format!("{ended}\n"),
    )
    .unwrap();
    let (plan, side, row, summary) = looked();
    assert_eq!(side.state.as_deref(), Some("idle"));
    assert!(side.still_running.is_none());
    assert_eq!(row.standing, Standing::Finished);
    assert!(plan.started_work.is_none());
    assert_eq!(summary.working, 0);
}

/// One decision for the icon, the state, the Overview and the tab: a
/// subagent its records never saw end, last seen weeks ago, was left on in
/// all of them. The rail said "1 agent" and "Idle" on one row.
#[test]
fn a_subagent_left_on_is_at_work_nowhere() {
    let root = tempfile::tempdir().unwrap();
    let (state, account) = lab_at(&root.path().canonicalize().unwrap(), &at(1));
    let looked = || {
        look(&state, &account, Some(State::Idle));
        count::tick(&state);
    };
    looked();
    looked();
    let rows = crate::features::conversations::commands::list_impl(&state).unwrap();
    let rows = count::counted_conversations(&state, rows);
    let of = |id: &str| rows.iter().find(|row| row.id == id).unwrap();
    let side = of("side");
    assert_eq!(side.state.as_deref(), Some("idle"));
    assert_eq!(
        side.subtask_count,
        Some(0),
        "the icon agrees with the state"
    );
    let still = side.still_running.as_ref().unwrap();
    assert_eq!((still.at_work, still.short.as_deref()), (false, None));
    assert_eq!(still.note, "1 subagent left running");
    assert!(of("plan").started_work.is_none(), "nor in what started it");
    let tab = |id: &str| {
        let page = PageRequest::first(50);
        super::list_impl(&state, &account, id, &SubagentsQuery::default(), &page).unwrap()
    };
    let own = tab("side");
    assert_eq!(own.summary.working, 0);
    assert_eq!(keys(&own.page.items)[0], "g:left");
    let above = tab("plan");
    assert_eq!(above.summary.working, 0);
    assert_eq!(keys(&above.page.items)[..2], ["g:left", "s:side@left"]);
}
