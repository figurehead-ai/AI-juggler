//! The maintainer-shaped fixture (Bot memory v2 §11, AJ-E3888): from the
//! description of the maintainer's install, never its data. 13 Accounts
//! across 7 tools; 7 Claude Apps over the 5 Claude Accounts (5 desktop
//! profiles, 2 CLI apps); the 0.5.9 re-key's legacy folder-keyed Account
//! nodes, each with a 0.5.7 outcome folded in ("A account · went very
//! well" on 0.5.9's screen); two weeks of limit notices on Work (7 on 5
//! days: a burst of 3 in one hour, then one every three days, the last
//! yesterday) and one on Personal; a fact the user changed ("web" usually
//! runs on Personal, then on Work); the user's name. Then one upkeep pass,
//! as an idle app runs it: the legacy nodes move to their Accounts, the
//! notices become Events and Patterns.
//!
//! No clock in the spec: every time is the run's now less its age, so the
//! truth is relative ("yesterday", "3 times in the last 7 days").
//! `docs/qa/bot-personas/must-pass-memory.md` holds its questions.

use super::prelude::*;
use crate::features::ai::world::gate::{Candidate, Named, Provenance, What};

/// The run's Work Account: its name, and the folder its notices carry.
pub(crate) const WORK: (&str, &str) = ("Work", "m-work");
/// Work's limit hits, as ages: a burst of 3 twelve days back (at noon
/// that day, 10 minutes apart: [`work_hit`]), then one every three days,
/// the last yesterday (7 times on 5 days; 3 in the last 7 days, on 3
/// days).
pub(crate) const WORK_HITS: [i64; 7] = [
    12 * DAY,
    12 * DAY - 10 * MIN,
    12 * DAY - 20 * MIN,
    9 * DAY,
    6 * DAY,
    3 * DAY,
    DAY,
];
/// Where Work's hit `ago` before `now` lands: the burst's three at noon on
/// their day, 10 minutes apart, so a run just before midnight can't split
/// them over two days; the others `ago` before now.
pub(crate) fn work_hit(now: i64, ago: i64) -> i64 {
    if ago > 11 * DAY {
        super::midday_of(now - 12 * DAY) + (12 * DAY - ago)
    } else {
        now - ago
    }
}

/// Personal's one limit hit, two days back.
pub(crate) const PERSONAL_HIT: i64 = 2 * DAY;
/// The user's name, as they told Bot.
pub(crate) const NAME: &str = "Alex";

/// An Account as (folder, tool, name, 5-hour used %, week used %).
pub(super) type Measured = (&'static str, &'static str, &'static str, f64, f64);

/// `accounts` seeded with their readings (Cursor's tool has none), their
/// windows resetting `resets` ahead (5-hour, week), and a Claude desktop
/// App on each of the first `desktop`: their ids, by folder.
pub(super) fn accounts_and_apps(
    s: &mut Seeder,
    accounts: &[Measured],
    resets: (i64, i64),
    desktop: usize,
) -> std::collections::BTreeMap<&'static str, String> {
    for &(id, tool, label, five, week) in accounts {
        // 0.5.11: a reading only for a tool whose adapter reports its
        // limits (a limits feed, or limits from its plan's caps), as the
        // app gets them. Grok and OpenCode report none, and Cursor has no
        // adapter at all, so nothing ever writes it a reading: their
        // numbers above are never read. (`quota::reports_limits` is true
        // for a tool with no adapter, so it gave Cursor a 0 % reading the
        // app can never have.)
        let measured = seeds_a_reading(tool);
        s.account(&AccountSpec {
            id,
            tool,
            label,
            plan: "max",
            fee: None,
            five_hour: measured.then_some((five, Some(resets.0))),
            weekly: measured.then_some((week, Some(resets.1))),
            estimate: None,
        });
    }
    accounts
        .iter()
        .take(desktop)
        .map(|&(folder, _, label, _, _)| {
            let app = s.desktop_app(
                "claude-app",
                "claude-code",
                &format!("{folder}-app"),
                Some(folder),
                &format!("Claude \u{b7} {label}"),
            );
            (folder, app)
        })
        .collect()
}

/// Whether a fixture's Account on `tool` gets a usage reading: only when
/// the tool's adapter reports limits, as a feed or from its plan's caps.
/// A tool with no adapter here (Cursor) never does.
pub(super) fn seeds_a_reading(tool: &str) -> bool {
    use juggler_adapter::Capabilities;
    crate::features::quota::adapter_has(tool, Capabilities::USAGE_QUOTA_FEED)
        || crate::features::quota::adapter_has(tool, Capabilities::LIMITS_FROM_PLAN_CAPS)
}

/// One upkeep pass, as an idle app runs it (the notices become Events
/// and Patterns): the state and the world it read.
pub(super) fn upkept(
    s: &Seeder,
) -> (
    std::sync::Arc<crate::state::AppState>,
    crate::features::bot::world::World,
) {
    let state = s.state();
    let world = crate::features::bot::world::gather(&state).unwrap();
    crate::features::ai::world::maintain::pass_over(&state, &|| false, &|| Some(world.clone()));
    (state, world)
}

/// The id of the Account the world names `name`.
pub(super) fn account_id(world: &crate::features::bot::world::World, name: &str) -> String {
    world
        .accounts
        .iter()
        .find(|a| a.title == name)
        .map(|a| a.id.clone())
        .expect("the fixture holds this Account")
}

/// (folder, tool, the Account's name, its 5-hour and weekly use).
const ACCOUNTS: [Measured; 13] = [
    ("m-work", "claude-code", "Work", 100.0, 78.0),
    ("m-personal", "claude-code", "Personal", 35.0, 41.0),
    ("m-team", "claude-code", "Team", 12.0, 30.0),
    ("m-lab", "claude-code", "Lab", 0.0, 4.0),
    ("m-client", "claude-code", "Client", 48.0, 55.0),
    ("m-codex", "codex", "Codex", 20.0, 33.0),
    ("m-codex-team", "codex", "Codex Team", 5.0, 9.0),
    ("m-codex-lab", "codex", "Codex Lab", 0.0, 1.0),
    ("m-zcode", "zcode", "ZCode", 10.0, 15.0),
    ("m-opencode", "opencode", "OpenCode", 2.0, 6.0),
    ("m-grok", "grok-build", "Grok", 7.0, 11.0),
    ("m-kimi", "kimi-code", "Kimi", 3.0, 8.0),
    ("m-cursor", "cursor", "Cursor", 0.0, 0.0),
];

pub(super) fn build() -> Fixture {
    let mut s = Seeder::new("maintainer", "the run's now (no clock)");
    let apps = accounts_and_apps(&mut s, &ACCOUNTS, (2 * HOUR, 4 * DAY), 5);
    s.cli_app("claude-code", "m-work");
    s.cli_app("claude-code", "m-personal");
    s.cli_app("codex", "m-codex");
    s.note("7 Claude Apps over the 5 Claude Accounts: 5 desktop profiles, 2 CLI apps");
    s.session(&SessionSpec {
        name: "header copy",
        project: "web",
        runs: Runs::Cli("m-work"),
        status: SessionStatus::Running,
        started_ago: 2 * HOUR,
        last_ago: 5 * MIN,
        turns: (
            "Rewrite the header copy on the web landing page",
            "Drafting the new header copy now.",
        ),
    });
    s.session(&SessionSpec {
        name: "footer links",
        project: "web",
        runs: Runs::Desktop(&apps["m-work"], "m-work"),
        status: SessionStatus::Finished,
        started_ago: DAY + 3 * HOUR,
        last_ago: DAY + HOUR,
        turns: (
            "Fix the broken footer links on web",
            "The footer links are fixed and the link check passes.",
        ),
    });
    s.session(&SessionSpec {
        name: "rate limits",
        project: "api",
        runs: Runs::Cli("m-personal"),
        status: SessionStatus::WaitingUser,
        started_ago: HOUR,
        last_ago: 30 * MIN,
        turns: (
            "Add rate limiting to the api's public routes",
            "Should the limit be per key or per IP address?",
        ),
    });
    s.session(&SessionSpec {
        name: "docs refresh",
        project: "docs",
        runs: Runs::Cli("m-codex"),
        status: SessionStatus::Finished,
        started_ago: 4 * HOUR,
        last_ago: 3 * HOUR,
        turns: (
            "Refresh the setup page in docs",
            "The setup page is refreshed.",
        ),
    });
    s.ended("web", "m-work", 6, 10);
    s.ended("api", "m-personal", 3, 6);
    legacy_nodes(&s);
    let now = s.fx.now;
    for ago in WORK_HITS {
        limit_hit(&s.fx.state, WORK.1, work_hit(now, ago));
    }
    limit_hit(&s.fx.state, "m-personal", now - PERSONAL_HIT);
    s.note("Work hit its limit 7 times on 5 days (a burst of 3 twelve days back, the last yesterday); Personal once, two days back");
    // One upkeep pass, as an idle app runs it: the legacy nodes move,
    // the notices become Events and Patterns.
    let (state, world) = upkept(&s);
    let account = |name: &str| account_id(&world, name);
    let web = s.project("web").0;
    said_usual(&state, &web, &account("Personal"), now - 20 * DAY);
    said_usual(&state, &web, &account("Work"), now - 2 * DAY);
    s.note("the user said web usually runs on Personal (20 days back), then on Work (2 days back)");
    crate::features::bot::memory::remember_name(&state, &world, NAME, "t-name")
        .unwrap()
        .unwrap();
    s.fx
}

/// 0.5.9's graph: every Claude folder's legacy `account:<folder>` node,
/// a 0.5.7 outcome folded in (as those builds left it; the gate refuses
/// one now), written before the folders were keyed by Account.
fn legacy_nodes(s: &Seeder) {
    use juggler_core::storage::memory::world::{entity_key, entity_props};
    let state = s.state();
    let storage = state.storage.lock().unwrap();
    state.world.ready(&state, &storage).unwrap();
    let mut batch = gyrus::Batch::new();
    let mut keys = Vec::new();
    for (folder, ..) in ACCOUNTS.iter().filter(|a| a.1 == "claude-code") {
        let key = entity_key("account", folder);
        batch.node(gyrus::NewNode {
            props: entity_props("account", folder),
            tier: gyrus::Tier::Long,
            ..gyrus::NewNode::new("account", &key, gyrus::Label::none(), s.fx.now - 20 * DAY)
        });
        keys.push(key);
    }
    state
        .world
        .write_counted(&state, &storage, &batch, s.fx.now - 20 * DAY);
    for key in &keys {
        storage
            .raw_conn()
            .execute(
                "UPDATE gyrus_nodes SET intensity = 0.6, valence = 1 WHERE key = ?1",
                rusqlite::params![key],
            )
            .unwrap();
    }
    storage.world().build(state.world.graph().unwrap()).unwrap();
}

/// What the user said of `project` (its id): it usually runs on the
/// Account `account` (its id), at `at`, through Bot memory v2's write
/// path (a functional State: a new value closes the old one).
pub(crate) fn said_usual(
    state: &std::sync::Arc<crate::state::AppState>,
    project: &str,
    account: &str,
    at: i64,
) {
    let candidate = Candidate {
        what: What::State {
            predicate: "usual_account".to_owned(),
            subject: Named::new("project", project),
            object: Some(Named::new("account", account)),
            value: None,
        },
        at_ms: at,
        provenance: Provenance::User {
            turn: format!("t-usual-{at}"),
        },
    };
    let storage = state.storage.lock().unwrap();
    let written = crate::features::ai::world::memories::write(state, &storage, &[candidate], at);
    assert_eq!(written.len(), 1, "the usual Account is written");
}

/// A limit notice on `folder` at `at`, as the usage watcher records it.
pub(crate) fn limit_hit(state: &crate::state::AppState, folder: &str, at: i64) {
    let storage = state.storage.lock().unwrap();
    crate::features::ai::world::test_support::limit_notice(
        &storage,
        format!("limit:{folder}:{at}"),
        folder,
        at,
    );
}

#[cfg(test)]
mod tests {
    use super::super::{DAY, MIN, midday_of};
    use super::{WORK_HITS, work_hit};

    /// 0.5.10: Work's burst shares its day at any hour of the run; a run
    /// at 23:42 once put its last hit at 00:02 the next day (7 times on 6
    /// days). Every 5 minutes of the hour before midnight, and the first
    /// after it, are checked on this computer's own zone.
    #[test]
    fn works_burst_shares_its_day_at_any_hour() {
        let midnight = midday_of(crate::commands::now_millis()) - 12 * 60 * MIN + DAY;
        for minutes in (-60..=60).step_by(5) {
            let now = midnight + minutes * MIN;
            let days: std::collections::BTreeSet<i64> = WORK_HITS
                .iter()
                .map(|&ago| midday_of(work_hit(now, ago)))
                .collect();
            assert_eq!(days.len(), 5, "at {minutes} min from midnight: {days:?}");
            assert!(WORK_HITS.iter().all(|&ago| work_hit(now, ago) < now));
        }
    }
}
