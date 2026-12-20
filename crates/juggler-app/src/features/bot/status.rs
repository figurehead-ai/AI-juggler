//! 0.5.5 J22's follow-up ("tools for Bot for all the features AI Juggler
//! has, available in chat"): **`status_read`'s areas**, the figures a
//! count can't say. Each area is code-written lines from the read its own
//! screen uses, read-only; never a path, a key, a code or anyone's words:
//!
//! | Area | What it says | Its screen's read |
//! |---|---|---|
//! | `cost` | the estimate at list prices, each monthly cap this month | `cost::cost_rollups_impl`, `budgets::list_impl` |
//! | `floor` | what the Floor shows: Apps, sessions, who waits, pools, this Mac | `floor::kept` (else Bot's own records) |
//! | `cleanup` | what is left behind, automatic cleanup, decisions waiting | `processes`, `cleanup::status`, `cleanup::alerts`, `port` |
//! | `shipped` | pull requests by state and commits, the last 7 days | Home's feed (`feed_page_impl`) |
//! | `alerts` | AI Juggler's notices, this Mac, usage warnings, cleanup alerts | `notices::active_now`, `environment`, `notifications::centre`, `cleanup` |
//! | `notification_centre` | what needs you, unread, snoozed, muted, quiet hours, the newest | `notifications::centre` |
//! | `backups` | move backups, their size, the older ones | `handover::moving::retention::backups` |
//!
//! Which model does which job is `settings_read`'s `ai` area. Nothing here
//! starts, stops, cleans or changes anything (D-123: acting comes later).

use std::sync::Arc;

use crate::paging::PageRequest;
use crate::state::AppState;

/// Every area, as the tool's argument offers them.
pub const AREAS: [&str; 7] = [
    "cost",
    "floor",
    "cleanup",
    "shipped",
    "alerts",
    "notification_centre",
    "backups",
];

const DAY_MS: i64 = 86_400_000;

/// `area`'s lines now (none for an area it doesn't know).
#[must_use]
pub fn lines(state: &Arc<AppState>, area: &str, now_ms: i64) -> Vec<String> {
    match area {
        "cost" => cost(state, now_ms),
        "floor" => floor(state),
        "cleanup" => cleanup(state),
        "shipped" => shipped(state, now_ms),
        "alerts" => alerts(state, now_ms),
        "notification_centre" => notifications(state, now_ms),
        "backups" => backups(state, now_ms),
        // 0.5.9 (AJ-E3872): a feature node's live facts.
        _ => area
            .strip_prefix("feature:")
            .map(|key| super::features::facts(state, key, now_ms))
            .unwrap_or_default(),
    }
}

/// What this system calls the computer ("Mac").
fn computer() -> &'static str {
    juggler_platform::system::computer_noun().0
}

/// "$12.40".
fn usd(amount: f64) -> String {
    format!("${amount:.2}")
}

/// "1.2 GB", "340 MB".
fn size(bytes: u64) -> String {
    #[expect(clippy::cast_precision_loss, reason = "a size said to one decimal")]
    let gb = bytes as f64 / 1_000_000_000.0;
    if gb >= 1.0 {
        format!("{gb:.1} GB")
    } else {
        format!("{} MB", bytes / 1_000_000)
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The estimate and each monthly cap.
fn cost(state: &Arc<AppState>, now_ms: i64) -> Vec<String> {
    let mut out = Vec::new();
    let rolled = crate::features::cost::cost_rollups_impl(state, None);
    match rolled.total_usd {
        Some(total) => out.push(format!(
            "- Usage estimate at the AI providers' list prices, everything recorded on this {}: {}",
            computer(),
            usd(total)
        )),
        None => out.push("- Usage estimate: nothing priced recorded yet".to_owned()),
    }
    if !rolled.unpriced_models.is_empty() {
        out.push(format!(
            "- Models with no list price, left out of it: {}",
            rolled.unpriced_models.len()
        ));
    }
    let caps = super::listed_more::month_start_ms(now_ms)
        .and_then(|start| crate::features::budgets::list_impl(state, start).ok())
        .unwrap_or_default();
    if caps.is_empty() {
        out.push("- Monthly caps: none set (Usage › Set a monthly cap)".to_owned());
    }
    for cap in caps {
        let spent = cap
            .spent_usd
            .map_or_else(|| "nothing priced yet".to_owned(), usd);
        let level = match cap.level.as_str() {
            "over" => "over the cap",
            "near" => "near the cap (80 % or more)",
            _ => "under the cap",
        };
        out.push(format!(
            "- Monthly cap \u{201c}{}\u{201d}: {spent} of {} this month, {level}",
            cap.name,
            usd(cap.monthly_usd)
        ));
    }
    out
}

/// What the Floor shows, as last built; else the same from Bot's records.
fn floor(state: &Arc<AppState>) -> Vec<String> {
    // J22's follow-up: "This Mac is a rack" was all a reply kept of the
    // picture's last part; the rack is said where it has a state.
    let mut out = vec![
        "- The Floor shows your AI work as an office: each App an office, its sessions at desks, pools as shared rooms"
            .to_owned(),
    ];
    if let Some(snapshot) = crate::features::floor::kept(state) {
        let sessions: usize = snapshot.apps.iter().map(|a| a.sessions.len()).sum();
        // 0.5.11 (the maintainer's ruling: Bot's counts match the
        // screens): its pools as Pools counts them (`pools::is_listed`),
        // never an empty project pool the screen hides.
        let listed = state.storage.lock().ok().map_or(0, |storage| {
            crate::features::pools::listed_pools(&storage).map_or(0, |pools| {
                snapshot
                    .pools
                    .iter()
                    .filter(|p| pools.iter().any(|(pool, _)| pool.id == p.id))
                    .count()
            })
        });
        out.push(format!(
            "- On it now: {}, {}, {}, {}",
            plural(snapshot.apps.len(), "App", "Apps"),
            plural(sessions, "session", "sessions"),
            plural(
                snapshot.waiting().len(),
                "session waiting on you",
                "sessions waiting on you"
            ),
            plural(listed, "pool", "pools"),
        ));
        if let Some(room) = &snapshot.machine.room {
            out.push(format!("- This {}'s rack: {room}", computer()));
        }
        if let Some(alert) = &snapshot.machine.alert {
            out.push(format!("- This {}'s alert: {alert}", computer()));
        }
        out.push(format!("- Notes on its notice board: {}", snapshot.notices));
    } else if let Ok(world) = super::world::gather(state) {
        let open = world
            .sessions
            .iter()
            .filter(|s| s.state.is_some_and(|st| super::check::OPEN.contains(&st)))
            .count();
        let waiting = world
            .sessions
            .iter()
            .filter(|s| s.state == Some(super::dto::BotState::AsksYou))
            .count();
        // 0.5.10 (run 8, case 202: "2 sessions running" counted the one
        // waiting on you, and the reply said 2 waiting): waiting leads,
        // out of the open ones.
        out.push(format!(
            "- The Floor window hasn't been opened since AI Juggler started; what it would show: {} of {open} open, {}",
            plural(waiting, "session waiting on you", "sessions waiting on you"),
            plural(world.pools.len(), "pool", "pools"),
        ));
    }
    out
}

/// Automatic cleanup as the Accounts' settings have it: "off (no
/// Account's settings turn it on)" or "on for “work”".
fn automatic_cleanup(state: &Arc<AppState>) -> String {
    let accounts = crate::features::account::every_account(state);
    let on: Vec<String> = accounts
        .iter()
        .filter(|account| {
            state
                .cleanup_settings
                .get(account.id.as_str())
                .is_ok_and(|s| s.tier1_opt_in || s.tier2_opt_in)
        })
        .map(|account| format!("\u{201c}{}\u{201d}", account.label))
        .collect();
    if on.is_empty() {
        "off (no Account's settings turn it on)".to_owned()
    } else {
        format!("on for {}", on.join(", "))
    }
}

/// What is left behind, and automatic cleanup.
fn cleanup(state: &Arc<AppState>) -> Vec<String> {
    let mut out = Vec::new();
    let graph = state.processes.graph();
    let counts = &graph.counts;
    // The number first, as a sentence says it: "some processes" was all a
    // reply kept of "To clean up …: 7 of 12 processes".
    // J22's follow-up ("7 processes are left behind" where 1 didn't
    // stop): each state apart.
    out.push(format!(
        "- Left behind: {}",
        plural(
            usize::try_from(counts.left_behind).unwrap_or(0),
            "process",
            "processes"
        )
    ));
    out.push(format!(
        "- Didn't stop when asked: {}",
        plural(
            usize::try_from(counts.didnt_stop).unwrap_or(0),
            "process",
            "processes"
        )
    ));
    out.push(format!(
        "- To clean up in all, on the Processes page: {} of your {}",
        counts.to_clean,
        plural(
            usize::try_from(counts.processes).unwrap_or(0),
            "process",
            "processes"
        )
    ));
    let status = crate::features::cleanup::status::cleanup_status_inner(state).ok();
    let automatic = automatic_cleanup(state);
    if let Some(status) = status {
        out.push(format!(
            "- Automatic cleanup: {}",
            if status.paused {
                "paused"
            } else if status.suspended {
                "held for now"
            } else {
                // J22's follow-up ("off unless turned on. The setting is
                // not active"): on or off as each Account's settings say.
                &automatic
            }
        ));
        out.push(format!(
            "- Stops waiting for you to decide on them: {}",
            status.tier2_pending.len()
        ));
    }
    out.push(format!(
        "- Cleanup alerts: {}",
        crate::features::cleanup::alerts::cleanup_alerts_inner(state)
            .alerts
            .len()
    ));
    out
}

/// Pull requests and commits in Home's feed, the last 7 days.
fn shipped(state: &Arc<AppState>, now_ms: i64) -> Vec<String> {
    let since = now_ms - 7 * DAY_MS;
    let reads = super::tools::app_reads::AppReads::new(state, now_ms);
    let mut prs: Vec<(String, String, String)> = Vec::new();
    let (mut commits, mut posts) = (0_u64, 0_usize);
    let walked = reads.walk(None, |item| {
        if item.at_ms < since {
            return false;
        }
        if let Some(pr) = item.facts.pr.as_ref().filter(|_| item.kind == "pr")
            && !prs.iter().any(|(url, _, _)| *url == pr.url)
        {
            let state_word = pr.state.clone().unwrap_or_else(|| "open".to_owned());
            prs.push((
                pr.url.clone(),
                super::listed_more::pr_base_name(pr),
                state_word,
            ));
        }
        if let Some(c) = item
            .facts
            .commits
            .as_ref()
            .filter(|_| item.kind == "commits")
        {
            commits = commits.saturating_add(u64::from(c.count));
            posts += 1;
        }
        true
    });
    if walked.is_err() {
        return vec!["- Home's feed couldn't be read".to_owned()];
    }
    let by_state = |word: &str| prs.iter().filter(|(_, _, s)| s == word).count();
    let mut out = vec![format!(
        "- Pull requests in the last 7 days: {} ({} open, {} merged, {} closed)",
        prs.len(),
        by_state("open"),
        by_state("merged"),
        by_state("closed")
    )];
    // J22's follow-up ("PR 7 and another one" merged, though one was):
    // each state's own pull requests on its own line, so a reply names
    // only those.
    for (word, label) in [
        ("merged", "Merged"),
        ("open", "Still open"),
        ("closed", "Closed without a merge"),
    ] {
        let names: Vec<String> = prs
            .iter()
            .filter(|(_, _, s)| s == word)
            .take(5)
            .map(|(_, name, _)| format!("\u{201c}{name}\u{201d}"))
            .collect();
        out.push(if names.is_empty() {
            format!("- {label}: none")
        } else {
            format!("- {label} ({}): {}", names.len(), names.join(", "))
        });
    }
    out.push(format!(
        "- Commits made while sessions ran, the last 7 days: {commits}, in {}",
        plural(posts, "post", "posts")
    ));
    out
}

/// AI Juggler's notices, this Mac, usage warnings and cleanup alerts.
fn alerts(state: &Arc<AppState>, now_ms: i64) -> Vec<String> {
    let mut out = Vec::new();
    let notices = crate::features::notices::active_now(state).unwrap_or_default();
    // J22's follow-up ("ai juggler's own notices now: 0." said as is).
    out.push(if notices.is_empty() {
        "- AI Juggler's own notices: none now".to_owned()
    } else {
        format!("- AI Juggler's own notices now: {}", notices.len())
    });
    for notice in notices.iter().take(3) {
        out.push(format!(
            "- Notice \u{201c}{}\u{201d}",
            super::listed_more::without_marks(&notice.title)
        ));
    }
    let machine = super::environment::machine_status(state);
    if let Some(room) = machine.room.as_deref().or(machine.pressure.as_deref()) {
        out.push(format!("- This {}: {room}", computer()));
    }
    if let Some(alert) = crate::features::floor::kept(state).and_then(|s| s.machine.alert.clone()) {
        out.push(format!("- This {}'s alert: {alert}", computer()));
    }
    let usage = state.storage.lock().ok().and_then(|storage| {
        crate::features::notifications::centre::page(
            &storage,
            "needs",
            &PageRequest::first(200),
            now_ms,
        )
        .ok()
    });
    if let Some(page) = usage {
        let warnings = page.items.iter().filter(|n| n.kind == "quota").count();
        out.push(format!("- Usage warnings needing you: {warnings}"));
    }
    out.push(format!(
        "- Cleanup alerts: {}",
        crate::features::cleanup::alerts::cleanup_alerts_inner(state)
            .alerts
            .len()
    ));
    out
}

/// The notification centre now.
fn notifications(state: &Arc<AppState>, now_ms: i64) -> Vec<String> {
    use crate::features::notifications::centre;
    let Ok(storage) = state.storage.lock() else {
        return vec!["- The notifications couldn't be read".to_owned()];
    };
    let summary = centre::summary(&storage, state.notifier.clock()).ok();
    let newest = centre::page(&storage, "earlier", &PageRequest::first(3), now_ms).ok();
    drop(storage);
    let mut out = Vec::new();
    if let Some(s) = summary {
        // 0.5.10 (run 8, cases 165 and 168: "Needing you now: 0 (2
        // unread, …)" answered "0 unread"): unread leads a line of its
        // own; which ones the notifications' list marks (" · unread").
        out.push(format!("- Unread: {}", s.unread));
        out.push(format!(
            "- Needing you now: {} ({} snoozed, {} muted)",
            s.count, s.snoozed, s.muted
        ));
        out.push(format!(
            "- {}",
            if s.quiet {
                "Inside quiet hours now"
            } else {
                "Not inside quiet hours now"
            }
        ));
    }
    if let Some(page) = newest {
        out.push(format!(
            "- Earlier notifications kept: {}",
            page.total.unwrap_or(page.items.len() as u64)
        ));
        // Newest first, the first one said as the latest.
        for (i, n) in page.items.into_iter().enumerate() {
            out.push(format!(
                "- {}\u{201c}{}\u{201d}, {}",
                if i == 0 {
                    "The latest: "
                } else {
                    "Before it: "
                },
                super::listed_more::without_marks(&n.title),
                super::environment::time_words(n.created_ms, now_ms)
            ));
        }
    }
    out
}

/// Move backups.
fn backups(state: &Arc<AppState>, now_ms: i64) -> Vec<String> {
    let b = crate::features::handover::moving::retention::backups(state, now_ms);
    let about = if b.exact { "" } else { "at most " };
    vec![
        format!(
            "- Move backups kept (Undo works from them): {}, taking {about}{} in all",
            b.count,
            size(b.bytes)
        ),
        // J22's second read: "Backups take 4 MB total" added the two
        // lines up; the second says it is part of the first. 0.5.10 (run
        // 8, case 171: "Of those 2, … 1" answered "2 older than a day"):
        // the answer leads.
        format!(
            "- Older than a day: {} of the {} ({about}{} of {})",
            b.old_count,
            plural(
                usize::try_from(b.count).unwrap_or(usize::MAX),
                "backup",
                "backups"
            ),
            size(b.old_bytes),
            size(b.bytes)
        ),
        "- How long they're kept: Settings › Desktop apps › Moves".to_owned(),
    ]
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

    use super::*;

    /// On a fresh install every area answers in code's lines, a figure it
    /// can't read said as such, never an error and never a made-up figure.
    #[test]
    fn each_area_says_its_figures_on_a_fresh_install() {
        let (_dir, state) = crate::features::bot::tests::state();
        let now = state.notifier.clock().now;
        for area in AREAS {
            let said = lines(&state, area, now);
            assert!(!said.is_empty(), "{area} said nothing");
            for line in &said {
                assert!(!line.to_lowercase().contains("error"), "{area}: {line}");
            }
        }
        assert!(lines(&state, "nowhere", now).is_empty());
        for of in [
            super::super::count::Of::Caps,
            super::super::count::Of::Signins,
            super::super::count::Of::Notifications,
            super::super::count::Of::Prs,
        ] {
            let (total, names) = super::super::listed_more::listed(&state, of, now).unwrap();
            assert_eq!((total, names.len()), (0, 0), "{of:?}");
        }
    }
}
