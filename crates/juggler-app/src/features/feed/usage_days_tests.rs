#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]
//! AJ-E3704 G6 (W10): one item per local day with usage, summed only when
//! a page reaches it, kept once settled and summed again only for the day
//! a late ingest reached; a DST day is the local day; the walk is bounded;
//! an Account's filter keeps the item, a project's drops it.

use jiff::tz::TimeZone;
use juggler_core::storage::Storage;
use juggler_core::storage::feed::{FeedKey, FeedScope};
use rusqlite::params;

use super::{HORIZON_DAYS, UsageDays, day_of, summed};
use crate::features::feed::page::Ask;

fn zone() -> TimeZone {
    TimeZone::get("America/New_York").unwrap()
}

/// Local noon of 2026-`month`-`day` in New York, epoch ms.
fn noon(month: i8, day: i8) -> i64 {
    jiff::civil::date(2026, month, day)
        .at(12, 0, 0, 0)
        .to_zoned(zone())
        .unwrap()
        .timestamp()
        .as_millisecond()
}

/// Two folders on one Account and one alone, a project, and a session of
/// it on `work` with conversation `conv-web`.
fn store() -> Storage {
    let storage = Storage::open_in_memory().unwrap();
    storage
        .raw_conn()
        .execute_batch(
            "INSERT INTO subscriptions (id, vendor, identity_hash, created_at)
                 VALUES ('acct:anthropic:team', 'anthropic', 'team', 1);
             INSERT INTO accounts (id, provider_id, label, state_dir, created_at, subscription_id) VALUES
                ('work', 'claude-code', 'work', '/x/w', 0, 'acct:anthropic:team'),
                ('work-2', 'claude-code', 'work-2', '/x/w2', 0, 'acct:anthropic:team'),
                ('home', 'codex', 'home', '/x/h', 0, NULL);
             INSERT INTO launch_recipes (id, account_id, settings_json, created_at) VALUES
                ('p-work', 'work', '{}', 0);
             INSERT INTO projects (id, root, name, created_at) VALUES ('proj-web', '/dev/web-app', 'web-app', 0);
             INSERT INTO instances (id, launch_recipe_id, machine, cwd, status, started_at, usage_json, project, conversation_id)
                VALUES ('s-web', 'p-work', 'this', '/dev/web-app', 'finished', 0, '{}', 'proj-web', 'conv-web');",
        )
        .unwrap();
    storage
}

fn call(storage: &Storage, folder: &str, conv: &str, at: i64, tokens: i64) {
    storage
        .raw_conn()
        .execute(
            "INSERT INTO usage_events (account, session, ts, input, output, source, confidence)
             VALUES (?1, ?2, ?3, ?4, ?4, 'transcript', 'measured')",
            params![folder, conv, at, tokens],
        )
        .unwrap();
}

fn read(storage: &Storage, ask: &Ask, now: i64) -> Vec<super::FeedItemInfo> {
    UsageDays::read_at(storage, None, None, ask, 30, now, &zone())
        .unwrap()
        .items
        .into_iter()
        .map(|(_, item)| item)
        .collect()
}

#[test]
fn a_dst_day_is_the_local_day() {
    // 2026-03-08: New York's clocks go forward, a 23-hour day.
    let day = day_of(noon(3, 8), &zone()).unwrap();
    assert_eq!(day.end_ms - day.start_ms, 23 * 3_600_000);
    let fall = day_of(noon(11, 1), &zone()).unwrap();
    assert_eq!(fall.end_ms - fall.start_ms, 25 * 3_600_000);
    let plain = day_of(noon(6, 1), &zone()).unwrap();
    assert_eq!(plain.end_ms - plain.start_ms, 24 * 3_600_000);
}

#[test]
fn each_day_with_usage_is_one_item_and_an_empty_day_none() {
    let storage = store();
    // Yesterday (Jun 9): two folders of one Account, and the lone one.
    call(&storage, "work", "conv-web", noon(6, 9), 1_000);
    call(&storage, "work-2", "conv-b", noon(6, 9) + 60_000, 500);
    call(&storage, "home", "conv-c", noon(6, 9) + 120_000, 250);
    // Jun 8 had none; Jun 7 one call.
    call(&storage, "home", "conv-d", noon(6, 7), 10);
    // Today's usage has no item (its day isn't over).
    call(&storage, "work", "conv-web", noon(6, 10), 99_999);
    let items = read(&storage, &Ask::default(), noon(6, 10));
    let days: Vec<i64> = items
        .iter()
        .map(|item| item.facts.usage_day.as_ref().unwrap().day_ms)
        .collect();
    let start = |at: i64| day_of(at, &zone()).unwrap().start_ms;
    assert_eq!(days, vec![start(noon(6, 9)), start(noon(6, 7))]);
    let yesterday = items[0].facts.usage_day.as_ref().unwrap();
    assert_eq!(yesterday.tokens, 2 * (1_000 + 500 + 250));
    assert_eq!(yesterday.sessions, 3);
    assert_eq!(
        yesterday.accounts, 2,
        "work and work-2 are one Account (D-62)"
    );
    assert_eq!(yesterday.busiest.as_deref(), Some("web-app"));
    assert_eq!(items[0].kind, "usage_day");
    // It sits under its own day, at its last moment.
    assert_eq!(
        items[0].at_ms,
        day_of(noon(6, 9), &zone()).unwrap().end_ms - 1
    );
}

#[test]
fn a_late_ingest_sums_that_day_again_and_only_that_day() {
    let storage = store();
    call(&storage, "work", "conv-web", noon(6, 2), 100);
    call(&storage, "home", "conv-c", noon(6, 3), 200);
    let now = noon(6, 10);
    let before = summed();
    assert_eq!(read(&storage, &Ask::default(), now).len(), 2);
    // Every day the page walked (its 30), each once: an empty day is kept
    // too.
    assert_eq!(
        summed() - before,
        u64::try_from(HORIZON_DAYS).unwrap(),
        "each settled day summed once"
    );
    let before = summed();
    read(&storage, &Ask::default(), now);
    assert_eq!(summed(), before, "kept: nothing summed again");
    // A late call into Jun 2 (settled long ago) moves the store's stamp.
    call(&storage, "work", "conv-web", noon(6, 2) + 1_000, 50);
    let before = summed();
    let items = read(&storage, &Ask::default(), now);
    assert_eq!(summed() - before, 1, "only the day it reached");
    let jun2 = items
        .iter()
        .find(|item| {
            item.facts.usage_day.as_ref().unwrap().day_ms
                == day_of(noon(6, 2), &zone()).unwrap().start_ms
        })
        .unwrap();
    assert_eq!(jun2.facts.usage_day.as_ref().unwrap().tokens, 2 * 150);
}

#[test]
fn the_walk_is_bounded() {
    let storage = store();
    // Usage on 40 days back: a page reaches at most 30 of them.
    for back in 1..=40 {
        call(
            &storage,
            "home",
            "conv-c",
            noon(6, 10) - back * 86_400_000,
            1,
        );
    }
    let items = read(&storage, &Ask::default(), noon(6, 10));
    assert!(items.len() <= HORIZON_DAYS);
    // A page's limit holds too.
    let page = UsageDays::read_at(
        &storage,
        None,
        None,
        &Ask::default(),
        5,
        noon(6, 10),
        &zone(),
    )
    .unwrap();
    assert_eq!(page.items.len(), 5);
    assert!(page.full);
    // The next page starts after the last day given.
    let last = page.items.last().unwrap().0;
    let next = UsageDays::read_at(
        &storage,
        Some(last),
        None,
        &Ask::default(),
        5,
        noon(6, 10),
        &zone(),
    )
    .unwrap();
    assert!(next.items.iter().all(|(key, _)| *key < last));
    assert_eq!(next.items.len(), 5);
}

#[test]
fn an_accounts_filter_keeps_the_item_and_a_project_drops_it() {
    let storage = store();
    call(&storage, "work", "conv-web", noon(6, 9), 1_000);
    call(&storage, "home", "conv-c", noon(6, 9), 250);
    let account = Ask {
        scope: FeedScope {
            folders: Some(vec!["home".to_owned()]),
            ..FeedScope::default()
        },
        ..Ask::default()
    };
    let items = read(&storage, &account, noon(6, 10));
    assert_eq!(items.len(), 1);
    assert_eq!(
        items[0].facts.usage_day.as_ref().unwrap().tokens,
        500,
        "its folders only"
    );
    let project = Ask {
        scope: FeedScope {
            project: Some("proj-web".to_owned()),
            ..FeedScope::default()
        },
        ..Ask::default()
    };
    assert!(read(&storage, &project, noon(6, 10)).is_empty());
    let chip = Ask {
        category: Some("sessions".to_owned()),
        ..Ask::default()
    };
    assert!(read(&storage, &chip, noon(6, 10)).is_empty());
}

#[test]
fn a_day_is_summed_within_its_budget() {
    let storage = store();
    // A busy day: 5,000 calls across the three folders.
    for n in 0..5_000_i64 {
        let folder = ["work", "work-2", "home"][usize::try_from(n % 3).unwrap()];
        call(
            &storage,
            folder,
            &format!("conv-{}", n % 40),
            noon(6, 9) + n * 1_000,
            10,
        );
    }
    let day = day_of(noon(6, 9), &zone()).unwrap();
    let started = std::time::Instant::now();
    let usage = storage
        .usage_history()
        .day(day.start_ms, day.end_ms, None)
        .unwrap()
        .unwrap();
    let took = started.elapsed();
    // Each folder's conversations, apart: 3 folders and 40 conversations
    // whose numbers share no factor, so every pair occurs.
    assert_eq!(usage.sessions, 120);
    // The budget is 30 ms in a release build (measured in the evidence);
    // a test build on a shared machine gets room.
    eprintln!("a 5,000-call day summed in {took:?}");
    assert!(took < std::time::Duration::from_millis(250), "{took:?}");
}

/// 0.5.7: read below the page's floor (the other journals filled the page
/// down to it), a day older than the floor isn't summed, and the read says
/// it's full so the cursor comes back for it (Dev: 30 days summed at each
/// start held storage for 7.6 s).
#[test]
fn a_page_floor_stops_the_walk_before_any_older_day_is_summed() {
    let storage = store();
    for day in 1..=9 {
        call(&storage, "work", "conv-web", noon(6, day), 1_000);
    }
    let now = noon(6, 10);
    // Another journal's item at noon on the 8th is the page's last.
    let floor = FeedKey {
        at_ms: noon(6, 8),
        source: 0,
        rowid: 1,
    };
    let before = summed();
    let page = UsageDays::read_at(
        &storage,
        None,
        Some(floor),
        &Ask::default(),
        30,
        now,
        &zone(),
    )
    .unwrap();
    let days: Vec<i64> = page.items.iter().map(|(key, _)| key.rowid).collect();
    assert_eq!(days.len(), 2, "the 9th and the 8th only: {days:?}");
    assert!(page.items.iter().all(|(key, _)| *key > floor));
    assert!(page.full, "more below the floor: the cursor goes on");
    assert_eq!(summed() - before, 2, "no older day summed");
}
