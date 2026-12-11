//! The maintainer's PERMANENT ruling (2026-12-06, D-176): there is no
//! "AI Juggler started / didn't start" distinction. There are only
//! Desktop apps and CLI apps, and every session is treated alike however
//! it was started. A source key (`conversation:<account>:<id>`) only says
//! where a session's row lives (the conversations index), so asking
//! whether an id is one is allowed only where a session is addressed:
//! keyed, reached or resolved to its store. Branching on it anywhere else
//! is how sessions in the user's own apps were left out of reports, the
//! digest, search, This Mac and more.
//!
//! This holds every non-test use of the key's helpers to the addressing
//! sites below, at most as many uses as each has. A new use fails here:
//! resolve a key through `sessions::seen::outside_of` or
//! `conversations::commands::rows_by_key` instead, and treat the row like
//! any other session's. If a use truly only addresses a session, add it
//! here with the reason in the commit.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Addressing sites, with their most uses (Rust, then the interface).
const ALLOWED: &[(&str, usize)] = &[
    // The key itself: made and read here.
    (
        "crates/juggler-app/src/features/conversations/switch_source.rs",
        6,
    ),
    // The one place a key resolves to its conversation row.
    ("crates/juggler-app/src/features/sessions/seen.rs", 2),
    // A session's name, read from its store.
    ("crates/juggler-app/src/features/sessions/names.rs", 1),
    // A notice's target and words, read from its store; and its Account,
    // read from the key (so a left-out Account holds it, as every
    // session's).
    ("crates/juggler-app/src/features/notifications/mod.rs", 2),
    (
        "crates/juggler-app/src/features/notifications/watch_alerts.rs",
        1,
    ),
    // A report's session folders, from its key.
    ("crates/juggler-app/src/features/reports/runtime.rs", 1),
    // A watch's subject and whether it still exists, from its store.
    ("crates/juggler-app/src/features/watches/runtime.rs", 5),
    // A switch's or hand-over's source: its row or its conversation.
    ("crates/juggler-app/src/features/handover/source.rs", 1),
    ("crates/juggler-app/src/features/pools/switching.rs", 1),
    ("crates/juggler-app/src/features/switch/execute.rs", 1),
    ("crates/juggler-app/src/features/switch/source_app.rs", 2),
    ("crates/juggler-app/src/features/switch/edges.rs", 1),
    ("crates/juggler-app/src/features/switch/resume.rs", 1),
    ("crates/juggler-app/src/features/switch_setup/mod.rs", 1),
    // The interface: the key made and read, and a switch's copy opened.
    ("ui/src/lib/ipc/conversations.ts", 2),
    ("ui/src/components/switch/WhereChoice.tsx", 2),
];

const RUST_NAMES: [&str; 2] = ["is_source_key", "parse_source_key"];
const UI_NAMES: [&str; 2] = ["isSourceKey", "parseSourceKey"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn is_test(path: &str) -> bool {
    path.ends_with("_tests.rs")
        || path.ends_with("/tests.rs")
        || path.contains("/tests/")
        || path.contains(".test.")
        || path.contains("/test/")
}

/// Whole-word uses of `names` in `text`.
fn uses(text: &str, names: &[&str]) -> usize {
    names
        .iter()
        .map(|name| {
            text.match_indices(name)
                .filter(|(at, _)| {
                    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
                    let before = text[..*at].chars().next_back().is_none_or(|c| !word(c));
                    let after = text[at + name.len()..]
                        .chars()
                        .next()
                        .is_none_or(|c| !word(c));
                    before && after
                })
                .count()
        })
        .sum()
}

fn walk(dir: &Path, root: &Path, ext: &[&str], names: &[&str], out: &mut BTreeMap<String, usize>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, root, ext, names, out);
            continue;
        }
        let shown = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let wanted = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| ext.contains(&e));
        if !wanted || is_test(&shown) {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let count = uses(&text, names);
        if count > 0 {
            out.insert(shown, count);
        }
    }
}

#[test]
fn the_source_keys_helpers_are_used_only_where_a_session_is_addressed() {
    let root = root().canonicalize().expect("the workspace root");
    let mut found = BTreeMap::new();
    let crates = root.join("crates");
    for krate in std::fs::read_dir(&crates).expect("crates/").flatten() {
        walk(
            &krate.path().join("src"),
            &root,
            &["rs"],
            &RUST_NAMES,
            &mut found,
        );
    }
    walk(
        &root.join("ui/src"),
        &root,
        &["ts", "tsx"],
        &UI_NAMES,
        &mut found,
    );
    let allowed: BTreeMap<&str, usize> = ALLOWED.iter().copied().collect();
    let wrong: Vec<String> = found
        .iter()
        .filter(|(file, count)| allowed.get(file.as_str()).is_none_or(|most| *count > most))
        .map(|(file, count)| {
            format!(
                "{file}: {count} use(s), {} allowed",
                allowed.get(file.as_str()).copied().unwrap_or(0)
            )
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "A source key's helpers are for addressing a session only. The maintainer's \
         permanent ruling (D-176): no \"AI Juggler started / didn't start\" distinction; \
         every session is treated alike. Resolve the key through \
         sessions::seen::outside_of or conversations::commands::rows_by_key and treat the \
         row like any other session's:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn the_guard_counts_whole_words_only() {
    assert_eq!(
        uses("parse_source_key(x); is_source_key(y)", &RUST_NAMES),
        2
    );
    assert_eq!(uses("my_parse_source_key_x is_source_keys", &RUST_NAMES), 0);
}
