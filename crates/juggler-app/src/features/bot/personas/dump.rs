//! 0.5.11 (the gate's two heads asked on different seeded data: the
//! branch gave Cursor a reading that main didn't): every fixture's seeded
//! data, as sorted JSON, so two builds' gate runs can show they asked on
//! the same data. Each fixture is its store, every table's rows sorted,
//! and every file under its folder with its SHA-256 (the store's own files
//! aside); the fixture's temporary folder reads `<fixture>`, so two runs
//! compare. `scripts/qa/fixture_dump.sh` runs it, `scripts/qa/bot_gate.sh`
//! writes its SHA-256 into the report, and `scripts/qa/bot_gate.py
//! compare` refuses two reports whose data differ.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;
use sha2::Digest as _;

use super::Fixture;

fn sha(bytes: &[u8]) -> String {
    sha2::Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// How the dump says what differs from build to build: the fixture's
/// folder as `<fixture>`, and each project id by its order in the store.
struct Said {
    roots: Vec<String>,
    projects: BTreeMap<String, usize>,
}

/// `text` as [`Said`] says it.
fn masked(text: &str, said: &Said) -> String {
    let text = said.roots.iter().fold(text.to_owned(), |text, root| {
        text.replace(root.as_str(), "<fixture>")
    });
    projects_by_order(&text, &said.projects)
}

fn cell(value: rusqlite::types::ValueRef<'_>, said: &Said) -> Value {
    use rusqlite::types::ValueRef;
    match value {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(n) => Value::from(n),
        ValueRef::Real(x) => Value::from(x),
        ValueRef::Text(t) => Value::from(masked(&String::from_utf8_lossy(t), said)),
        ValueRef::Blob(b) => Value::from(format!("blob of {} bytes, sha256 {}", b.len(), sha(b))),
    }
}

/// Every table of the fixture's store: its rows (column → value), sorted.
fn tables(fx: &Fixture, said: &Said) -> BTreeMap<String, Vec<Value>> {
    let storage = fx.state.storage.lock().unwrap();
    let conn = storage.raw_conn();
    let mut names = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
        .unwrap();
    let names: Vec<String> = names
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let mut out = BTreeMap::new();
    for name in names {
        let mut query = conn
            .prepare(&format!("SELECT * FROM \"{}\"", name.replace('"', "\"\"")))
            .unwrap();
        let columns: Vec<String> = query.column_names().map(str::to_owned).collect();
        let mut rows: Vec<(String, Value)> = query
            .query_map([], |row| {
                let mut line = serde_json::Map::new();
                for (at, column) in columns.iter().enumerate() {
                    line.insert(column.clone(), cell(row.get_ref(at)?, said));
                }
                Ok(Value::Object(line))
            })
            .unwrap()
            .map(Result::unwrap)
            .map(|row| (row.to_string(), row))
            .collect();
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        out.insert(name, rows.into_iter().map(|(_, row)| row).collect());
    }
    out
}

/// A store's own file: the database and its journal.
fn is_store(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    if [".db", ".sqlite", ".sqlite3", "-wal", "-shm", "-journal"]
        .iter()
        .any(|end| name.ends_with(end))
    {
        return true;
    }
    std::fs::read(path).is_ok_and(|bytes| bytes.starts_with(b"SQLite format 3\0"))
}

/// Every file under `dir` but the store's, by its path from the folder:
/// its SHA-256, the folder said as `<fixture>` in a text file first.
fn files(dir: &Path, base: &Path, said: &Said, out: &mut BTreeMap<String, Value>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.map(Result::unwrap) {
        let path = entry.path();
        if path.is_dir() {
            files(&path, base, said, out);
        } else if !is_store(&path) {
            let bytes = std::fs::read(&path).unwrap_or_default();
            let hashed = match std::str::from_utf8(&bytes) {
                Ok(text) => sha(masked(text, said).as_bytes()),
                Err(_) => sha(&bytes),
            };
            let at = path
                .strip_prefix(base)
                .unwrap_or(&path)
                .to_string_lossy()
                .into_owned();
            out.insert(masked(&at, said), Value::from(hashed));
        }
    }
}

/// `text` with each project id said by its order in the store
/// (`proj-1`, `proj-2`, …): a project's id carries a counter the whole
/// process shares (`juggler_core::storage::projects::suffix`), so the same
/// fixture built after another reads other ids for the same projects.
fn projects_by_order(text: &str, order: &BTreeMap<String, usize>) -> String {
    order.iter().rev().fold(text.to_owned(), |text, (id, n)| {
        text.replace(id.as_str(), &format!("proj-{n}"))
    })
}

/// One fixture's seeded data.
pub(super) fn data(fx: &Fixture) -> Value {
    let dir = fx._dir.path();
    let mut roots = vec![dir.to_string_lossy().into_owned()];
    if let Ok(real) = dir.canonicalize() {
        roots.insert(0, real.to_string_lossy().into_owned());
    }
    // The store's projects in the order they were made (rowid), longest
    // id first so no id is replaced inside another.
    let order: BTreeMap<String, usize> = {
        let storage = fx.state.storage.lock().unwrap();
        let mut query = storage
            .raw_conn()
            .prepare("SELECT id FROM projects ORDER BY rowid")
            .unwrap();
        query
            .query_map([], |row| row.get::<_, String>(0))
            .unwrap()
            .map(Result::unwrap)
            .enumerate()
            .map(|(n, id)| (id, n + 1))
            .collect()
    };
    let said = Said {
        roots,
        projects: order,
    };
    let mut on_disk = BTreeMap::new();
    files(dir, dir, &said, &mut on_disk);
    serde_json::json!({
        "now": super::clock_words(fx.spec_now),
        "tables": tables(fx, &said),
        "files": on_disk,
    })
}

/// One throwaway build first: the app's once-only reads (the adapters'
/// registry, caches) read the pinned clock on the first build in a
/// process only, which moves the first fixture's clock-made ids; every
/// dumped fixture is built after it, so its ids are its own seeding's.
fn warm() {
    drop(super::fixture("sam").unwrap());
}

/// A fixture's data as two builds of it agree: each cell or file the two
/// builds give differently (an id the store makes at random or from the
/// wall clock, never from the seeding) reads `<differs per build>`, and is
/// named in `varies` ("table.column"). Rows are paired in their sorted
/// order; two builds with other row counts are a difference left in.
pub(super) fn steady(name: &str) -> Value {
    let mut first = data(&super::fixture(name).unwrap());
    // A store's id made from the wall clock's second (this Mac's) differs
    // between two builds only a second apart, so the second build waits
    // for the next second: a value that differs per build always shows.
    std::thread::sleep(std::time::Duration::from_millis(1_100));
    let second = data(&super::fixture(name).unwrap());
    let mut varies = std::collections::BTreeSet::new();
    if let (Some(tables), Some(again)) = (
        first["tables"].as_object_mut(),
        second["tables"].as_object(),
    ) {
        for (table, rows) in tables.iter_mut() {
            let (Some(rows), Some(other)) = (
                rows.as_array_mut(),
                again.get(table).and_then(Value::as_array),
            ) else {
                continue;
            };
            if rows.len() != other.len() {
                continue;
            }
            for (row, twin) in rows.iter_mut().zip(other) {
                let (Some(row), Some(twin)) = (row.as_object_mut(), twin.as_object()) else {
                    continue;
                };
                for (column, value) in row.iter_mut() {
                    if twin.get(column) != Some(value) {
                        *value = Value::from("<differs per build>");
                        varies.insert(format!("{table}.{column}"));
                    }
                }
            }
        }
    }
    if let (Some(files), Some(again)) =
        (first["files"].as_object_mut(), second["files"].as_object())
    {
        for (path, hash) in files.iter_mut() {
            if again.get(path) != Some(hash) {
                *hash = Value::from("<differs per build>");
                varies.insert(format!("file {path}"));
            }
        }
    }
    first["varies"] = Value::from(varies.into_iter().collect::<Vec<_>>());
    first
}

/// Writes every fixture's data (each as two builds agree, [`steady`]) to
/// `AIJ_FIXTURE_DUMP` (one JSON object by fixture, keys sorted) and prints
/// each fixture's SHA-256 and the whole file's, for the gate's report.
#[test]
#[ignore = "the gate's data dump: scripts/qa/fixture_dump.sh runs it"]
fn the_fixtures_seeded_data() {
    let path = std::env::var_os("AIJ_FIXTURE_DUMP").expect("AIJ_FIXTURE_DUMP: where to write it");
    warm();
    let mut all = BTreeMap::new();
    for name in super::FIXTURES {
        let data = steady(name);
        println!(
            "fixture-data {name} sha256 {}",
            sha(data.to_string().as_bytes())
        );
        all.insert(name, data);
    }
    let text = serde_json::to_string_pretty(&all).unwrap() + "\n";
    std::fs::write(&path, &text).unwrap();
    println!("fixture-data all sha256 {}", sha(text.as_bytes()));
}

/// The dump says what was seeded, never when or where: a fixture's data,
/// as two builds agree, is the same each time it is taken. The cells two
/// builds give differently are the store's own ids and identity (this
/// Mac's id from the wall clock, the usage history's random epoch, a
/// schedule's random id and the log lines naming it): printed, and few.
#[test]
fn a_fixture_dumps_the_same_data_each_time() {
    warm();
    for name in ["sam", "longrun"] {
        let first = steady(name);
        let second = steady(name);
        assert!(
            first["tables"].as_object().is_some_and(|t| !t.is_empty()),
            "{name}"
        );
        assert!(
            first == second,
            "{name}: the steady data differs between two takes"
        );
        let varies = first["varies"].as_array().map_or(0, Vec::len);
        println!("{name} varies per build: {}", first["varies"]);
        assert!((1..=6).contains(&varies), "{name}: {}", first["varies"]);
    }
}
