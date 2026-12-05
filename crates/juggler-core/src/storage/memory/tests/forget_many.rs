#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

use super::*;

/// `n` notes `note:many{i}`, each holding `{word}{i}` once.
fn notes(storage: &Storage, word: &str, n: usize) {
    let tx = crate::storage::write_transaction(&storage.conn).unwrap();
    for i in 0..n {
        tx.execute(
            "INSERT INTO memory_records (id, subject_key, subject_id, version, kind, scope_kind,
                 tier, priority, authority, untrusted, source_kind, confidence, as_of_ms, text,
                 created_ms)
             VALUES (?1, ?2, ?3, 1, 'note', 'global', 'long', 1, 'user', 0, 'settings', 1, 0,
                     ?4, 0)",
            rusqlite::params![
                format!("many-{i}"),
                format!("note:many{i}"),
                format!("sub-many-{i}"),
                format!("{word}{i:06}q and other words")
            ],
        )
        .unwrap();
    }
    tx.commit().unwrap();
    super::super::erase::reindex(&storage.conn).unwrap();
}

fn reindexes() -> usize {
    super::super::erase::REINDEXES.with(std::cell::Cell::get)
}

/// AJ-E3819 R7 (the carried N7): fifty subjects forgotten in one call
/// rebuild the index once (fifty single forgets rebuilt it fifty times),
/// each subject gets its tombstone and its event, the words leave the
/// index, and a key with nothing stored is skipped.
#[test]
fn forgetting_many_rebuilds_the_index_once() {
    let storage = installed_storage();
    notes(&storage, "zqmany", 60);
    let keys: Vec<String> = (0..50).map(|i| format!("note:many{i}")).collect();
    let mut asked: Vec<&str> = keys.iter().map(String::as_str).collect();
    asked.push("note:nothing-here");
    let before = reindexes();
    let gone = storage
        .memory()
        .forget_many(&asked, &Actor::User, NOW)
        .unwrap();
    assert_eq!(reindexes() - before, 1, "one rebuild for the batch");
    assert_eq!(gone.subjects, 50);
    assert_eq!(gone.versions, 50);
    assert_eq!(
        count(&storage, "SELECT COUNT(*) FROM memory_forgotten"),
        50,
        "a tombstone each"
    );
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM ai_log WHERE stream = 'memory' AND verb = 'forgot'"
        ),
        50,
        "an event each"
    );
    assert_eq!(
        count(&storage, "SELECT COUNT(*) FROM memory_records"),
        10,
        "the ten not asked are kept"
    );
    // Nothing forgotten is found again; what was kept still is.
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM memory_fts WHERE memory_fts MATCH '\"zqmany000007q\"'"
        ),
        0
    );
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM memory_fts WHERE memory_fts MATCH '\"zqmany000055q\"'"
        ),
        1
    );
    // Nothing to forget: no rebuild at all.
    let before = reindexes();
    let none = storage
        .memory()
        .forget_many(&["note:many3"], &Actor::User, NOW)
        .unwrap();
    assert_eq!((none.subjects, reindexes() - before), (0, 0));
}

/// AJ-E3819 R7's time budget (N7: 50 subjects at 100k records, one
/// rebuild instead of 50, about 17 s of storage lock before). Timed, so
/// it runs by hand only (AJ-E817: no wall-clock bounds in gates); its
/// numbers are recorded in the task's evidence manifest.
#[test]
#[ignore = "a timing run at 100k records, by hand: AJ-E3819 R7"]
fn forgetting_fifty_at_100k_records_by_hand() {
    let storage = installed_storage();
    notes(&storage, "zqbig", 100_000);
    let keys: Vec<String> = (0..50).map(|i| format!("note:many{}", i * 1_000)).collect();
    let asked: Vec<&str> = keys.iter().map(String::as_str).collect();
    let started = std::time::Instant::now();
    let gone = storage
        .memory()
        .forget_many(&asked, &Actor::User, NOW)
        .unwrap();
    let batch = started.elapsed();
    assert_eq!(gone.subjects, 50);
    let started = std::time::Instant::now();
    storage
        .memory()
        .forget("note:many99999", &Actor::User, NOW)
        .unwrap();
    let one = started.elapsed();
    println!(
        "forget_many: 50 subjects at 100k records in {} ms (one rebuild); one single forget {} ms, so 50 singles about {} ms",
        batch.as_millis(),
        one.as_millis(),
        one.as_millis() * 50
    );
}
