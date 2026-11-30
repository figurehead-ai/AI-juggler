//! AJ-E3402: find in a followed conversation: the follow's own read
//! only, redacted, Last messages off answered, going on to the start,
//! and the outside-conversation index's candidates checked against what
//! the page shows. Synthetic transcripts only.

use super::*;
use crate::features::conversations::feed::test_kit::follow_lines;

const AT: &str = "2026-11-30T10:00:00Z";

fn said(kind: &str, words: &str) -> String {
    serde_json::json!({"type": kind, "timestamp": AT, "message": {"role": kind, "content": [{"type": "text", "text": words}]}})
        .to_string()
}

struct Fixture {
    _dir: tempfile::TempDir,
    state: Arc<AppState>,
    feeds: Feeds,
    path: std::path::PathBuf,
    subscription: u64,
    generation: u32,
    at: Vec<u64>,
}

fn fixture(lines: &[String]) -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().join("data"));
    let followed = follow_lines(dir.path(), lines);
    Fixture {
        _dir: dir,
        state,
        feeds: followed.feeds,
        path: followed.path,
        subscription: followed.subscription,
        generation: followed.generation,
        at: followed.at,
    }
}

#[test]
fn it_finds_in_the_follows_read_redacted_newest_first() {
    let f = fixture(&[
        said(
            "user",
            "Deploy the cart with sk-ant-api03-abcdefghijklmnopqrstu please",
        ),
        said("assistant", "Deploying the **cart** now."),
        said("user", "Is the cart up?"),
    ]);
    let page = find_impl(
        &f.state,
        &f.feeds,
        f.subscription,
        f.generation,
        "cart",
        None,
    );
    assert_eq!(page.state, "shown");
    assert_eq!(page.further, None);
    let offsets: Vec<u64> = page.hits.iter().map(|hit| hit.offset).collect();
    assert_eq!(offsets, [f.at[2], f.at[1], f.at[0]]);
    assert_eq!(page.hits[1].snippet, "Deploying the cart now.");
    assert!(
        !page.hits[2].snippet.contains("abcdefghijklmnopqrstu"),
        "the key is taken out: {}",
        page.hits[2].snippet
    );
    let key = find_impl(
        &f.state,
        &f.feeds,
        f.subscription,
        f.generation,
        "abcdefghijklmnopqrstu",
        None,
    );
    assert!(key.hits.is_empty(), "a key taken out isn't found");
}

#[test]
fn another_read_or_last_messages_off_finds_nothing() {
    let f = fixture(&[said("user", "the cart")]);
    let stale = find_impl(
        &f.state,
        &f.feeds,
        f.subscription,
        f.generation.wrapping_add(1),
        "cart",
        None,
    );
    assert_eq!(stale.state, "gone");
    let unknown = find_impl(
        &f.state,
        &f.feeds,
        f.subscription + 99,
        f.generation,
        "cart",
        None,
    );
    assert_eq!(unknown.state, "gone");
    let empty = find_impl(
        &f.state,
        &f.feeds,
        f.subscription,
        f.generation,
        "   ",
        None,
    );
    assert_eq!((empty.state.as_str(), empty.hits.len()), ("shown", 0));
    crate::settings_policy::app_setting_set_impl(&f.state, last_messages::SETTING_KEY, "0")
        .unwrap();
    let off = find_impl(
        &f.state,
        &f.feeds,
        f.subscription,
        f.generation,
        "cart",
        None,
    );
    assert_eq!(off.state, "off");
    assert!(off.hits.is_empty());
}

#[test]
fn going_on_before_an_offset_finds_the_older_ones() {
    let f = fixture(&[
        said("user", "old cart"),
        said("assistant", "middle"),
        said("user", "new cart"),
    ]);
    let page = find_impl(
        &f.state,
        &f.feeds,
        f.subscription,
        f.generation,
        "cart",
        Some(f.at[1]),
    );
    let offsets: Vec<u64> = page.hits.iter().map(|hit| hit.offset).collect();
    assert_eq!(offsets, [0]);
    assert!(!page.from_index, "the index is off: the file is read");
}

/// With the outside index on, the part past the newest read comes from
/// the index's candidates, each checked against what the page shows: a
/// candidate whose shown words don't hold the query (a step's output, a
/// tool's own line) is never a hit.
#[test]
fn the_outside_index_names_candidates_that_are_checked() {
    let filler = said("assistant", &"lorem ipsum ".repeat(200));
    let lines = vec![
        said("user", "the cart is slow"),
        serde_json::json!({"type": "user", "timestamp": AT, "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": "t", "content": "cart output, not shown"}]}}).to_string(),
        said("user", "<command-name>/cart</command-name>"),
        filler.clone(),
        filler,
        said("user", "new cart words"),
    ];
    let f = fixture(&lines);
    crate::features::outside_search::set_impl(&f.state, true).unwrap();
    let index = juggler_core::storage::SearchIndexFile::open(
        &f.state.data_dir.join("outside-search.sqlite"),
    )
    .unwrap();
    let key = juggler_core::model::SessionId::new("acc:c1");
    let indexed: Vec<(u64, u64, String)> = lines
        .iter()
        .zip(&f.at)
        .map(|(line, at)| {
            (
                *at,
                line.len() as u64,
                juggler_core::storage::line_text(line),
            )
        })
        .collect();
    let size = std::fs::metadata(&f.path).unwrap().len();
    index
        .repo()
        .append(&key, &f.path.to_string_lossy(), &indexed, size)
        .unwrap();
    // Before the fillers: more than the newest part from the end.
    let page = find_impl(
        &f.state,
        &f.feeds,
        f.subscription,
        f.generation,
        "cart",
        Some(f.at[3]),
    );
    assert!(page.from_index, "{page:?}");
    let offsets: Vec<u64> = page.hits.iter().map(|hit| hit.offset).collect();
    assert_eq!(offsets, [0], "only the line whose shown words hold it");
    // The newest part is always read from the file.
    let newest = find_impl(
        &f.state,
        &f.feeds,
        f.subscription,
        f.generation,
        "cart",
        None,
    );
    assert!(!newest.from_index);
    assert_eq!(newest.hits.len(), 2);
}
