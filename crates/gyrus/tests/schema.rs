//! The schema is frozen once shipped: a host applies it as one of its own
//! migrations, and a migration's text never changes. A change here is a
//! new `SCHEMA_V2` batch, never an edit of V1.

#![allow(
    missing_docs,
    clippy::expect_used,
    reason = "a test: a failed step fails the test"
)]

fn fnv(text: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

#[test]
fn schema_v1_is_frozen() {
    assert_eq!(
        format!("{:016x}", fnv(gyrus::SCHEMA_V1)),
        "3b4ccc03b5fa1bd6",
        "SCHEMA_V1 changed: add a new batch instead"
    );
}

#[test]
fn schema_v1_installs_twice() {
    #[allow(clippy::disallowed_methods, reason = "gyrus's own in-memory database")]
    let conn = rusqlite::Connection::open_in_memory().expect("open");
    gyrus::schema::install(&conn).expect("first");
    gyrus::schema::install(&conn).expect("again");
    assert!(gyrus::schema::installed(&conn).expect("installed"));
    let buckets: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name GLOB 'gyrus_fts_[0-9][0-9]'",
            [],
            |row| row.get(0),
        )
        .expect("count");
    assert_eq!(buckets, gyrus::FTS_BUCKETS);
}

#[test]
fn schema_v2_is_frozen() {
    assert_eq!(
        format!("{:016x}", fnv(gyrus::SCHEMA_V2)),
        "d377fce0f693540e",
        "SCHEMA_V2 changed: add a new batch instead"
    );
}

/// A database made by V1 (a 0.5.6 user's) takes V2: its rows stay, with
/// no importance (the kind's rule stands in) and no outcome.
#[test]
fn schema_v2_upgrades_a_v1_database_and_installs_twice() {
    #[allow(clippy::disallowed_methods, reason = "gyrus's own in-memory database")]
    let conn = rusqlite::Connection::open_in_memory().expect("open");
    conn.execute_batch(gyrus::SCHEMA_V1).expect("v1");
    conn.execute(
        "INSERT INTO gyrus_nodes (kind, key, tier, authority, as_of, created)
         VALUES ('note', 'note:old', 'mid', 'app', 1, 1)",
        [],
    )
    .expect("a 0.5.6 row");
    gyrus::schema::install(&conn).expect("v2");
    gyrus::schema::install(&conn).expect("again");
    let row: (Option<f64>, f64, i64, String, Option<i64>) = conn
        .query_row(
            "SELECT importance, intensity, valence, matters, rated
             FROM gyrus_nodes WHERE key = 'note:old'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .expect("read");
    assert_eq!(row, (None, 0.0, 0, String::new(), None));
}
