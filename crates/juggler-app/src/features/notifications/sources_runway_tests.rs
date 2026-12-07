#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]
//! AJ-E3704 G3: runway crossings as the feed's history: one per Account,
//! window, reset and phase (two folders on one Account tell one), told
//! again for a new window, never a need, never in the bell.

use juggler_core::storage::Storage;
use juggler_core::storage::feed::FeedScope;

use super::{AccountPass, Group};
use crate::features::alerts::dto::AlertEventInfo;
use crate::features::quota::alert_words::AlertQuotaInfo;

const RESETS: i64 = 1_800_000_000_000;

fn event(folder: &str, kind: &str, left: f64, resets: i64) -> AlertEventInfo {
    AlertEventInfo {
        kind: kind.to_owned(),
        account: folder.to_owned(),
        text: String::new(),
        at_ms: 0,
        quota: Some(AlertQuotaInfo {
            account_label: folder.to_owned(),
            window: "five_hour".to_owned(),
            left_pct: Some(left),
            estimate: false,
            minutes_left: None,
            resets_at_ms: Some(resets),
        }),
    }
}

fn crossings(storage: &Storage) -> Vec<(String, Option<i64>, String)> {
    storage
        .feed()
        .notices(None, &FeedScope::default(), &["runway".to_owned()], &[], 20)
        .unwrap()
        .into_iter()
        .map(|row| (row.notice.title, row.notice.meter, row.notice.key))
        .collect()
}

#[test]
fn a_crossing_is_told_once_per_account_window_and_phase() {
    let storage = Storage::open_in_memory().unwrap();
    let dir = std::path::PathBuf::from("/x");
    let work = crate::test_support::account("work", "claude-code", "work", dir.join("w"));
    let work2 = crate::test_support::account("work-2", "claude-code", "work-2", dir.join("w2"));
    let group = Group {
        id: "acct:anthropic:team".to_owned(),
        name: "Team Max".to_owned(),
        folders: vec![&work, &work2],
    };
    let pass = |emitted: &[AlertEventInfo], now: i64| {
        AccountPass {
            storage: &storage,
            emitted,
            open: &[],
            others: &super::IndexedOpen::new(),
            now,
        }
        .crossings(&group);
    };
    // Both folders of the Account cross the first warning; one the last.
    pass(
        &[
            event("work", "tray-amber", 22.0, RESETS),
            event("work-2", "tray-amber", 22.0, RESETS),
            event("work", "actionable", 9.4, RESETS),
        ],
        1_000,
    );
    // The same crossing heard again on a later pass: nothing new.
    pass(&[event("work-2", "actionable", 9.0, RESETS)], 2_000);
    let told = crossings(&storage);
    let titles: Vec<&str> = told.iter().map(|(title, _, _)| title.as_str()).collect();
    assert_eq!(
        titles,
        vec![
            "Team Max dropped to 9% of its 5-hour window",
            "Team Max dropped to 22% of its 5-hour window"
        ]
    );
    assert_eq!(told[0].1, Some(9));
    // The next window (after its reset) tells its phases again.
    pass(
        &[event("work", "tray-amber", 20.0, RESETS + 18_000_000)],
        3_000,
    );
    pass(
        &[event("work", "exhausted", 0.0, RESETS + 18_000_000)],
        4_000,
    );
    let told = crossings(&storage);
    assert_eq!(told.len(), 4);
    assert_eq!(told[0].0, "Team Max ran out of its 5-hour window");
    // History only: never a need, never in the bell's Earlier list.
    assert!(storage.notices().open_needs().unwrap().is_empty());
    assert!(storage.notices().earlier(None, 50).unwrap().is_empty());
    assert_eq!(storage.notices().earlier_count().unwrap(), 0);
    assert!(storage.notices().earlier_kinds_since(0).unwrap().is_empty());
}

/// One pass over `group` hearing `emitted` (`others`: the conversation
/// index's open sessions by folder), and the runway rows it left.
fn crossed(
    storage: &Storage,
    group: &Group<'_>,
    emitted: &[AlertEventInfo],
    others: &super::IndexedOpen,
) -> Vec<juggler_core::storage::feed::FeedNotice> {
    AccountPass {
        storage,
        emitted,
        open: &[],
        others,
        now: 1_000,
    }
    .crossings(group);
    storage
        .feed()
        .notices(None, &FeedScope::default(), &["runway".to_owned()], &[], 5)
        .unwrap()
}

#[test]
fn a_crossing_carries_its_phase_window_and_reset_for_the_feed() {
    let storage = Storage::open_in_memory().unwrap();
    let solo = crate::test_support::account("home", "codex", "home", "/x/h".into());
    let group = Group {
        id: "home".to_owned(),
        name: "home".to_owned(),
        folders: vec![&solo],
    };
    let mut low = event("home", "actionable", 12.0, RESETS);
    low.quota.as_mut().unwrap().estimate = true;
    let rows = crossed(&storage, &group, &[low], &super::IndexedOpen::new());
    let item = crate::features::feed::items::of_notice(&rows[0]).unwrap();
    assert_eq!(item.kind, "runway");
    assert_eq!(item.category, "switches");
    assert_eq!(item.facts.phase.as_deref(), Some("lower"));
    assert!(item.facts.estimate);
    assert_eq!(item.facts.meter, Some(12));
    assert_eq!(item.facts.window.as_deref(), Some("5-hour"));
    assert_eq!(item.author.kind, "account");
    assert_eq!(item.level, 1, "no session lives on it: a note");
    assert_eq!(
        item.coalesce,
        Some(format!("rw:home:5-hour:{}", RESETS / 60_000)),
        "one card per Account window"
    );
    assert_eq!(
        rows[0].notice.title,
        "home dropped to about 12% of its 5-hour window"
    );
}

/// 0.5.7 (D-176): every session is treated alike, however it started. A
/// session open in the user's own app on the Account's folder (its Claude
/// app profile, or a terminal) lives on it as one AI Juggler launched does.
#[test]
fn a_crossing_counts_every_open_session_on_the_account_however_it_started() {
    let level = |launched: bool, others: &super::IndexedOpen| {
        let storage = Storage::open_in_memory().unwrap();
        let home = crate::test_support::account("home", "claude-code", "home", "/x/h".into());
        storage.accounts().insert(&home).unwrap();
        if launched {
            storage
                .profiles()
                .insert(&crate::test_support::launch_settings("rec", "Main", "home"))
                .unwrap();
            storage
                .sessions()
                .insert(&crate::test_support::instance(
                    "s-launched",
                    "rec",
                    juggler_core::model::SessionStatus::Running,
                    "/x/w".into(),
                ))
                .unwrap();
        }
        let group = Group {
            id: "home".to_owned(),
            name: "home".to_owned(),
            folders: vec![&home],
        };
        let emitted = [event("home", "actionable", 8.0, RESETS)];
        let rows = crossed(&storage, &group, &emitted, others);
        crate::features::feed::items::of_notice(&rows[0])
            .unwrap()
            .level
    };
    let none = level(false, &super::IndexedOpen::new());
    let launched = level(true, &super::IndexedOpen::new());
    assert_eq!(
        (none, launched),
        (1, 2),
        "a live session raises the crossing"
    );
    // One open in the user's own app on the folder, Desktop or CLI alike
    // (the conversation index's open rows, counted by folder).
    let own: super::IndexedOpen = [("home".to_owned(), 1)].into();
    assert_eq!(level(false, &own), launched);
}

#[test]
fn a_reset_joins_its_windows_crossings_card() {
    let subject = super::QuotaSubject {
        id: "home".to_owned(),
        name: "home".to_owned(),
        folder: "home".to_owned(),
        short: None,
    };
    let mut notice = super::reset_notice(&subject, "5-hour", RESETS + 60_000, None);
    notice.data = super::super::runway::reset_data(&subject, "5-hour", None, Some(RESETS));
    let storage = Storage::open_in_memory().unwrap();
    crate::features::notifications::centre::record(&storage, &notice, RESETS + 60_000).unwrap();
    let rows = storage
        .feed()
        .notices(None, &FeedScope::default(), &["reset".to_owned()], &[], 5)
        .unwrap();
    let item = crate::features::feed::items::of_notice(&rows[0]).unwrap();
    assert_eq!(
        item.coalesce,
        Some(format!("rw:home:5-hour:{}", RESETS / 60_000))
    );
}
