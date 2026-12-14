//! AJ-E3715: a day's repeats of one notice fold on the server, across the
//! paging cursor. The gate is NA1's shape (`docs/qa/scenarios/NA1-back-
//! after-a-night-away.toml`, the 0.5.9 lab finding): a night of one This
//! Mac alert and a swap alert, Bot's reports every two hours, then a day
//! of Dev running on the lab (the alert over again and again, keep alive
//! starting an App again, two crash pick-ups). Home's All read its first
//! page (30) as notices, and the reports were all on page two.

use std::collections::{HashMap, HashSet};

use jiff::tz::TimeZone;
use juggler_core::storage::Storage;
use juggler_core::storage::memory::reports::{NewReport, PostedReport};

use super::dto::{FeedFiltersInfo, FeedItemInfo};
use super::folds::fold_of;
use super::page::{self, FEED_PAGE, Read};
use super::tests::{ended, message, notice, read, session, store};
use super::usage_days::day_of;
use crate::paging::PageRequest;

const MIN: i64 = 60_000;
const HOUR: i64 = 60 * MIN;

/// A local day two days back (a report's keep and the zone's day are
/// real): its midnight.
fn midnight() -> i64 {
    let now = crate::commands::now_millis();
    day_of(now - 48 * HOUR, &TimeZone::system())
        .unwrap()
        .start_ms
}

/// This Mac's alert `alert` told over at `at` (`sources::machine_notice`'s
/// key: the alert and when it began).
fn over(storage: &Storage, alert: &str, at: i64) {
    notice(
        storage,
        &format!("this-mac:{alert}:{}", at - 10 * MIN),
        "this-mac",
        false,
        r#"{"target":{"page":"this_mac"}}"#,
        at,
    );
}

/// A Bot report posted at `at`.
fn report(storage: &Storage, id: &str, at: i64) {
    let topic = storage.chat().reports_topic(at).unwrap();
    storage
        .bot_reports()
        .insert_writing(&NewReport {
            id,
            conversation_id: &topic,
            trigger: "scheduled",
            trigger_ids: "[]",
            window_start_ms: at - 2 * HOUR,
            window_end_ms: at,
            prompt_version: 1,
            now_ms: at,
            ..NewReport::default()
        })
        .unwrap();
    storage
        .bot_reports()
        .post(
            id,
            &PostedReport {
                needs: "[]",
                sentences: r#"[{"text":"shop finished.","cites":[0]}]"#,
                cites: r#"[{"kind":"session","id":"s-ok","name":"shop","project":"proj-web"}]"#,
                records_checked: 3,
                now_ms: at,
                ..PostedReport::default()
            },
        )
        .unwrap();
}

/// NA1's night and the day after it, on the local day starting `day`.
/// The night: the memory alert over 9 times an hour apart from 00:40 and
/// the swap alert once; 7 reports, 01:01 to 13:01, two hours apart. The
/// day: the memory alert over every 15 minutes 13:15–22:30, keep alive
/// starting the Work App again every hour, two crash pick-ups. Returns
/// how many memory alerts were told over.
fn na1_day(storage: &Storage, day: i64) -> usize {
    let mut memory = 0;
    for n in 0..9 {
        over(storage, "memory_pressure", day + 40 * MIN + n * HOUR);
        memory += 1;
    }
    over(storage, "swap", day + 3 * HOUR + 20 * MIN);
    for n in 0..7 {
        report(
            storage,
            &format!("night-{n}"),
            day + HOUR + MIN + n * 2 * HOUR,
        );
    }
    let mut at = day + 13 * HOUR + 15 * MIN;
    while at <= day + 22 * HOUR + 30 * MIN {
        over(storage, "memory_pressure", at);
        memory += 1;
        at += 15 * MIN;
    }
    for n in 0..9 {
        notice(
            storage,
            &format!("app-started:app-work:{n}"),
            "app-started",
            false,
            r#"{"target":{"account_id":"acc-work"}}"#,
            day + 14 * HOUR + n * HOUR,
        );
    }
    session(storage, "s-bad", "prof-work", "proj-web", day);
    for (n, at) in [(1, day + 15 * HOUR), (2, day + 19 * HOUR)] {
        ended(storage, "s-bad", "ended: crashed (signal 9)", at - MIN);
        notice(
            storage,
            &format!("restarted:s-bad:{n}"),
            "restarted",
            false,
            r#"{"target":{"session_id":"s-bad"},"facts":{"attempt":1,"tries":3}}"#,
            at,
        );
    }
    memory
}

fn all() -> FeedFiltersInfo {
    FeedFiltersInfo::default()
}

/// Every page of All from the top, `limit` at a time.
fn walk(storage: &Storage, limit: u32) -> Vec<FeedItemInfo> {
    let mut items = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let page = read(storage, cursor.as_deref(), limit, &all());
        items.extend(page.items);
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => return items,
        }
    }
}

/// How many notices each fold stands for, by its key.
fn told(items: &[FeedItemInfo]) -> HashMap<String, u32> {
    let mut out = HashMap::new();
    for item in items.iter().filter(|item| item.facts.times.is_some()) {
        *out.entry(item.coalesce.clone().unwrap()).or_default() += item.facts.times.unwrap();
    }
    out
}

fn ids(items: &[FeedItemInfo]) -> Vec<String> {
    items.iter().map(|item| item.id.clone()).collect()
}

/// R1, R4 (NA1): after a day of notices, the night's reports are on page
/// one of All, each its own item; the day's memory alerts are one item
/// that says how many and since when.
#[test]
fn a_report_is_on_page_one_of_all_after_a_day_of_notices() {
    let storage = store();
    let day = midnight();
    let memory = na1_day(&storage, day);
    let page = read(&storage, None, u32::try_from(FEED_PAGE).unwrap(), &all());
    let reports: Vec<&FeedItemInfo> = page
        .items
        .iter()
        .filter(|item| item.kind == "bot_report")
        .collect();
    assert_eq!(
        reports.len(),
        7,
        "every overnight report on page one: {:?}",
        super::tests::kinds(&page.items)
    );
    assert!(
        reports.iter().all(|item| item.facts.times.is_none()),
        "R3: a report is never folded"
    );
    let folds: Vec<&FeedItemInfo> = page
        .items
        .iter()
        .filter(|item| item.kind == "this_mac")
        .collect();
    assert_eq!(folds.len(), 2, "one item per alert in the day: {folds:?}");
    let pressure = folds
        .iter()
        .find(|item| {
            item.coalesce
                .as_deref()
                .unwrap()
                .contains("memory_pressure")
        })
        .unwrap();
    assert_eq!(pressure.facts.times, Some(u32::try_from(memory).unwrap()));
    assert_eq!(pressure.at_ms, day + 22 * HOUR + 30 * MIN, "at the newest");
    assert_eq!(
        pressure.facts.first_ms,
        Some(day + 40 * MIN),
        "since the first"
    );
    assert_eq!(pressure.facts.line.as_deref(), Some("A line"));
    assert_eq!(
        pressure.rollup, None,
        "folded here, not again in the window"
    );
    let started: Vec<&FeedItemInfo> = page
        .items
        .iter()
        .filter(|item| item.kind == "app_started")
        .collect();
    assert_eq!(started.len(), 1);
    assert_eq!(started[0].facts.times, Some(9));
    // R3: a crash pick-up (level 3) is never folded: each stands alone.
    let restarts: Vec<&FeedItemInfo> = page
        .items
        .iter()
        .filter(|item| item.kind == "restarted")
        .collect();
    assert_eq!(restarts.len(), 2);
    assert!(
        restarts
            .iter()
            .all(|item| item.level == 3 && item.facts.times.is_none())
    );
    assert!(page.next_cursor.is_none(), "the whole day is one page now");
}

/// R1: a fold never crosses its local day (the day separators' day).
#[test]
fn a_fold_is_one_local_day() {
    let storage = store();
    let day = midnight();
    let next = day_of(day + 30 * HOUR, &TimeZone::system())
        .unwrap()
        .start_ms;
    over(&storage, "memory_pressure", next - HOUR);
    over(&storage, "memory_pressure", next - 20 * MIN);
    over(&storage, "memory_pressure", next + 20 * MIN);
    let items = read(&storage, None, 30, &all()).items;
    let times: Vec<Option<u32>> = items.iter().map(|item| item.facts.times).collect();
    assert_eq!(times, [Some(1), Some(2)], "{items:?}");
    assert_ne!(items[0].coalesce, items[1].coalesce);
}

/// R2: walked a few at a time, every notice is told once: a fold that
/// straddles a page is told on the page of its newest notice and never
/// again, and nothing else is skipped.
#[test]
fn a_fold_straddling_a_page_is_told_once_and_nothing_is_skipped() {
    let storage = store();
    let day = midnight();
    let memory = na1_day(&storage, day);
    let whole = read(&storage, None, 200, &all()).items;
    for limit in [1, 2, 3, 5, 7] {
        let walked = walk(&storage, limit);
        let seen = ids(&walked);
        let unique: HashSet<&String> = seen.iter().collect();
        assert_eq!(
            unique.len(),
            seen.len(),
            "no item twice at {limit}: {seen:?}"
        );
        assert_eq!(
            seen,
            ids(&whole),
            "the same items in the same order at {limit}"
        );
        let counts = told(&walked);
        assert_eq!(
            counts.values().sum::<u32>(),
            u32::try_from(memory + 1 + 9).unwrap(),
            "every repeat counted once at {limit}: {counts:?}"
        );
    }
}

/// R2: a notice that joins a fold a page already told isn't told again
/// below it, and the fold's older notices never come back; read from the
/// top again, the fold leads with the new one, under the same key (one
/// card in the window).
#[test]
fn a_new_notice_joining_a_fold_already_read_repeats_and_skips_nothing() {
    let storage = store();
    let day = midnight();
    for n in 0..6 {
        over(&storage, "memory_pressure", day + HOUR + n * HOUR);
        message(
            &storage,
            &format!("msg-{n}"),
            "status",
            day + HOUR + n * HOUR + MIN,
        );
    }
    let first = read(&storage, None, 3, &all());
    let fold = first
        .items
        .iter()
        .find(|item| item.kind == "this_mac")
        .unwrap()
        .clone();
    assert_eq!(fold.facts.times, Some(6));
    // Meanwhile the alert is over once more, and a message comes.
    over(&storage, "memory_pressure", day + 9 * HOUR);
    message(&storage, "msg-new", "status", day + 9 * HOUR + MIN);
    let mut walked = first.items.clone();
    let mut cursor = first.next_cursor;
    while let Some(at) = cursor {
        let next = read(&storage, Some(&at), 3, &all());
        walked.extend(next.items);
        cursor = next.next_cursor;
    }
    let seen = ids(&walked);
    assert_eq!(
        seen.iter().collect::<HashSet<_>>().len(),
        seen.len(),
        "{seen:?}"
    );
    assert_eq!(
        walked.iter().filter(|item| item.kind == "this_mac").count(),
        1,
        "the fold once: {seen:?}"
    );
    assert_eq!(
        walked.iter().filter(|item| item.kind == "message").count(),
        6
    );
    assert!(
        !seen.contains(&"m:7".to_owned()),
        "the new message waits for the top"
    );
    let top = read(&storage, None, 3, &all());
    assert_eq!(top.items[1].kind, "this_mac", "{:?}", top.items);
    assert_eq!(top.items[1].facts.times, Some(7));
    assert_eq!(
        top.items[1].coalesce, fold.coalesce,
        "one card in the window"
    );
}

/// R2: a notice that joins a fold the walk hasn't reached yet leaves that
/// fold where it was: the walk tells it with the notices it had when the
/// walk began (no notice skipped), and the top tells the new one.
#[test]
fn a_new_notice_joining_a_fold_not_yet_read_skips_nothing() {
    let storage = store();
    let day = midnight();
    for n in 0..4 {
        over(&storage, "memory_pressure", day + HOUR + n * MIN);
    }
    for n in 0..6 {
        message(
            &storage,
            &format!("msg-{n}"),
            "status",
            day + 2 * HOUR + n * MIN,
        );
    }
    let first = read(&storage, None, 3, &all());
    assert!(first.items.iter().all(|item| item.kind == "message"));
    over(&storage, "memory_pressure", day + 5 * HOUR);
    let mut walked = first.items.clone();
    let mut cursor = first.next_cursor;
    while let Some(at) = cursor {
        let next = read(&storage, Some(&at), 3, &all());
        walked.extend(next.items);
        cursor = next.next_cursor;
    }
    let folds: Vec<&FeedItemInfo> = walked
        .iter()
        .filter(|item| item.kind == "this_mac")
        .collect();
    assert_eq!(folds.len(), 1, "{walked:?}");
    assert_eq!(
        folds[0].facts.times,
        Some(4),
        "what it had when the walk began"
    );
    let top = read(&storage, None, 1, &all());
    assert_eq!(top.items[0].facts.times, Some(5));
    assert_eq!(
        top.items[0].coalesce, folds[0].coalesce,
        "one card in the window"
    );
}

/// R3: nothing at level 3 folds, whatever its window says.
#[test]
fn nothing_broken_folds() {
    let zone = TimeZone::system();
    let mut item = super::items::item(
        "n:1".to_owned(),
        midnight() + HOUR,
        "this_mac",
        0,
        super::dto::FeedAuthorInfo::default(),
        String::new(),
    );
    item.rollup = Some("tm:memory_pressure:L0".to_owned());
    item.rollup_window_ms = super::items::DAY_MS;
    assert!(fold_of(&item, &zone).is_some());
    item.level = 3;
    assert!(
        fold_of(&item, &zone).is_none(),
        "a broken item stands alone"
    );
    item.level = 0;
    item.rollup_window_ms = super::items::SAME_VERB_MS;
    assert!(fold_of(&item, &zone).is_none(), "only a day's rollup folds");
}

/// A cursor made before 0.5.10 (no `as_of`) still reads on.
#[test]
fn a_cursor_from_before_still_reads() {
    let storage = store();
    let day = midnight();
    na1_day(&storage, day);
    let first = read(&storage, None, 5, &all());
    let cursor = first.next_cursor.unwrap();
    let (key, as_of) = page::start_of(&cursor).unwrap();
    assert!(as_of.is_some());
    let old = crate::paging::SortKey::new(
        [-key.at_ms, -key.source, -key.rowid],
        first.items.last().unwrap().id.clone(),
    )
    .cursor();
    let request = PageRequest {
        cursor: Some(old),
        limit: Some(5),
    };
    let next = page::page(&storage, &request, &all(), Read::default()).unwrap();
    assert_eq!(
        ids(&next.items),
        ids(&read(&storage, Some(&cursor), 5, &all()).items)
    );
}
