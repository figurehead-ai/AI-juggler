//! AJ-E3402: find in a conversation: what it finds is what the page
//! shows (the feed's turns, the page's markdown), newest first, bounded,
//! and going on from where it stopped finds the rest.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::*;
use crate::conversation_feed::{Block, FeedTurn, TurnLog};
use crate::last_turns::{Back, scan_back};

const AT: &str = "2026-11-30T10:00:00Z";

fn said(kind: &str, uuid: &str, words: &str) -> String {
    serde_json::json!({
        "type": kind, "uuid": uuid, "sessionId": "s", "timestamp": AT,
        "message": {"role": kind, "content": [{"type": "text", "text": words}]},
    })
    .to_string()
}

fn call(id: &str, command: &str) -> String {
    serde_json::json!({
        "type": "assistant", "uuid": format!("u-{id}"), "timestamp": AT,
        "message": {"role": "assistant", "model": "m", "content": [{"type": "tool_use", "id": id, "name": "Bash", "input": {"command": command}}]},
    })
    .to_string()
}

fn result(id: &str, output: &str) -> String {
    serde_json::json!({
        "type": "user", "timestamp": AT,
        "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": id, "content": output}]},
    })
    .to_string()
}

fn thought(uuid: &str, words: &str) -> String {
    serde_json::json!({
        "type": "assistant", "uuid": uuid, "timestamp": AT,
        "message": {"role": "assistant", "content": [{"type": "thinking", "thinking": words}]},
    })
    .to_string()
}

fn sidechain(words: &str) -> String {
    serde_json::json!({
        "type": "assistant", "isSidechain": true, "timestamp": AT,
        "message": {"role": "assistant", "content": [{"type": "text", "text": words}]},
    })
    .to_string()
}

fn pasted(uuid: &str, words: &str) -> String {
    let data = "iVBORw0KGgo".to_owned() + &"A".repeat(200_000);
    serde_json::json!({
        "type": "user", "uuid": uuid, "timestamp": AT,
        "message": {"role": "user", "content": [
            {"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": data}},
            {"type": "text", "text": words},
        ]},
    })
    .to_string()
}

fn write(lines: &[String]) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.jsonl");
    let mut file = std::fs::File::create(&path).unwrap();
    for line in lines {
        writeln!(file, "{line}").unwrap();
    }
    (dir, path)
}

/// A conversation with every kind of line a find must judge.
fn conversation() -> Vec<String> {
    vec![
        said("user", "a1", "The webhook retry is broken"),
        said(
            "assistant",
            "a2",
            "I'll look at the **webhook** handler.\n\n```rust\nfn webhook_retry() {}\n```",
        ),
        call("t1", "cargo test webhook"),
        result("t1", "test webhook ... FAILED (the output isn't on screen)"),
        thought("a3", "the webhook's backoff is too short"),
        sidechain("a subagent says webhook too"),
        said("user", "a4", "<command-name>/webhook</command-name>"),
        said(
            "assistant",
            "a5",
            "Fixed it: see [the webhook docs](https://example.com/hooks).",
        ),
        // Written again (Claude Code repeats a line on resume): shown once.
        said(
            "assistant",
            "a5",
            "Fixed it: see [the webhook docs](https://example.com/hooks).",
        ),
        pasted("a6", "Does the webhook look right in this screenshot?"),
        said("assistant", "a7", "Nothing else to say here."),
    ]
}

fn find_all(path: &Path, query: &str, lines: Lines) -> Vec<FoundLine> {
    let needle = Needle::new(query).unwrap();
    match find_back(path, None, &needle, lines, None, FindBudget::default()).unwrap() {
        FindBack::Page(page) => {
            assert_eq!(page.further, None, "read to the start");
            page.lines
        }
        FindBack::Compressed => unreachable!("not compressed"),
    }
}

/// The words the page shows for a turn (the feed's blocks, drawn as the
/// page draws them: your words as written, the agent's as markdown, each
/// step's line, each thought).
fn turn_words(turn: &FeedTurn) -> Vec<String> {
    let agent = turn.speaker == Speaker::Assistant;
    turn.blocks
        .iter()
        .flat_map(|block| match block {
            Block::Text(text) | Block::Narration(text) => {
                let words = text.text();
                vec![if agent { shown_text(&words) } else { words }]
            }
            Block::Steps(run) => run
                .steps
                .iter()
                .map(|step| step.line.clone())
                .chain(run.thoughts.iter().cloned())
                .collect(),
            Block::Image(_) => Vec::new(),
        })
        .collect()
}

fn all_turns(path: &Path) -> Vec<FeedTurn> {
    let template = TurnLog::new(Lines::Session);
    match scan_back(path, None, 10_000, &template).unwrap() {
        Back::Page(page) => page.log.turns().iter().cloned().collect(),
        Back::Compressed => unreachable!("not compressed"),
    }
}

#[test]
fn it_finds_the_shown_words_newest_first() {
    let (_dir, path) = write(&conversation());
    let hits = find_all(&path, "WEBHOOK", Lines::Session);
    let offsets: Vec<u64> = hits.iter().map(|hit| hit.offset).collect();
    let mut sorted = offsets.clone();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(offsets, sorted, "newest first");
    // Your two lines, the agent's reply (words and code), the step's
    // line, the thought, the fixed reply: six lines. Never the step's
    // output, the subagent's line, the tool's own `<tag>` line.
    assert_eq!(hits.len(), 6, "{hits:?}");
    let words: Vec<&str> = hits.iter().map(|hit| hit.snippet.as_str()).collect();
    assert!(words.iter().all(|w| !w.contains("FAILED")), "{words:?}");
    assert!(words.iter().all(|w| !w.contains("subagent")), "{words:?}");
    assert!(
        words.iter().all(|w| !w.contains("command-name")),
        "{words:?}"
    );
    // The reply's words come off their marks, as the page draws them.
    assert!(
        words
            .iter()
            .any(|w| w.contains("Fixed it: see the webhook docs.")),
        "{words:?}"
    );
    assert!(
        words
            .iter()
            .any(|w| w.contains("look at the webhook handler")),
        "{words:?}"
    );
    // Its two mentions (the words and the code block) are counted.
    let reply = hits
        .iter()
        .find(|hit| hit.snippet.contains("handler"))
        .unwrap();
    assert_eq!(reply.count, 2);
}

#[test]
fn a_line_written_twice_is_found_once_where_the_page_shows_it() {
    let lines = conversation();
    let (_dir, path) = write(&lines);
    let hits = find_all(&path, "webhook docs", Lines::Session);
    assert_eq!(hits.len(), 1);
    let first = lines[..7]
        .iter()
        .map(|line| line.len() as u64 + 1)
        .sum::<u64>();
    assert_eq!(hits[0].offset, first, "the first of the two");
}

#[test]
fn hits_agree_with_the_turns_the_page_shows() {
    let (_dir, path) = write(&conversation());
    let turns = all_turns(&path);
    for query in [
        "webhook",
        "the",
        "fixed it",
        "backoff",
        "cargo test",
        "screenshot",
        "nothing else",
        "e",
    ] {
        let needle = Needle::new(query).unwrap();
        let hits = find_all(&path, query, Lines::Session);
        for turn in &turns {
            let shown: u32 = turn_words(turn)
                .iter()
                .map(|words| needle.count_in(&fold(words)).0)
                .sum();
            let next = turns
                .iter()
                .map(|t| t.offset)
                .find(|offset| *offset > turn.offset)
                .unwrap_or(u64::MAX);
            let found: u32 = hits
                .iter()
                .filter(|hit| hit.offset >= turn.offset && hit.offset < next)
                .map(|hit| hit.count)
                .sum();
            assert_eq!(found, shown, "{query:?} in the turn at {}", turn.offset);
        }
    }
}

#[test]
fn a_subagents_conversation_finds_its_own_lines() {
    let (_dir, path) = write(&conversation());
    let hits = find_all(&path, "subagent says", Lines::Subagent);
    assert_eq!(hits.len(), 1);
}

struct Keys;

impl Scrub for Keys {
    fn scrub(&self, pieces: &mut [String]) -> u32 {
        let mut count = 0;
        for piece in pieces {
            if piece.contains("sk-FAKE0000") {
                *piece = piece.replace("sk-FAKE0000", "[key]");
                count += 1;
            }
        }
        count
    }
}

#[test]
fn a_key_taken_out_is_not_found() {
    let (_dir, path) = write(&[said("user", "k1", "deploy with sk-FAKE0000 now")]);
    let scrub: Arc<dyn Scrub> = Arc::new(Keys);
    let found = |query: &str| {
        let needle = Needle::new(query).unwrap();
        let budget = FindBudget::default();
        match find_back(
            &path,
            None,
            &needle,
            Lines::Session,
            Some(scrub.as_ref()),
            budget,
        ) {
            Ok(FindBack::Page(page)) => page.lines,
            other => unreachable!("{other:?}"),
        }
    };
    assert!(found("FAKE0000").is_empty());
    assert_eq!(found("deploy with")[0].snippet, "deploy with [key] now");
}

#[test]
fn a_last_line_still_being_written_is_left_out() {
    let (_dir, path) = write(&[said("user", "p1", "first webhook")]);
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(&path)
        .unwrap();
    write!(file, "{}", &said("assistant", "p2", "second webhook")[..40]).unwrap();
    let hits = find_all(&path, "webhook", Lines::Session);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].offset, 0);
}

#[test]
fn going_on_from_where_it_stopped_finds_the_rest() {
    let mut lines = Vec::new();
    for n in 0..3_000 {
        lines.push(said(
            "user",
            &format!("q{n}"),
            &format!("question {n} about the cart"),
        ));
        lines.push(result("x", &"o".repeat(2_000)));
    }
    let (_dir, path) = write(&lines);
    let needle = Needle::new("about the cart").unwrap();
    let budget = FindBudget {
        bytes: 1_000_000,
        lines: 400,
        time: Duration::from_secs(30),
    };
    let mut seen = Vec::new();
    let mut before = None;
    let mut calls = 0;
    loop {
        calls += 1;
        let FindBack::Page(page) =
            find_back(&path, before, &needle, Lines::Session, None, budget).unwrap()
        else {
            unreachable!("not compressed");
        };
        assert!(page.lines.len() <= 400);
        if let (Some(last), Some(further)) = (page.lines.last(), page.further) {
            assert!(last.offset >= further, "it goes on before what it found");
        }
        seen.extend(page.lines.iter().map(|hit| hit.offset));
        match page.further {
            Some(further) => before = Some(further),
            None => break,
        }
    }
    assert!(calls > 3, "bounded: {calls} calls");
    seen.dedup();
    assert_eq!(seen.len(), 3_000, "each question once");
    assert!(
        seen.windows(2).all(|pair| pair[0] > pair[1]),
        "newest first across calls"
    );
}

#[test]
fn a_codex_rollout_is_found_too() {
    let item = |payload: serde_json::Value| {
        serde_json::json!({"timestamp": AT, "type": "response_item", "payload": payload})
            .to_string()
    };
    let lines = vec![
        item(
            serde_json::json!({"type": "message", "role": "user", "content": [{"type": "input_text", "text": "Why is the cart slow?"}]}),
        ),
        item(
            serde_json::json!({"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "The **cart** query has no index."}]}),
        ),
    ];
    let (_dir, path) = write(&lines);
    let hits = find_all(&path, "cart query", Lines::Session);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].snippet, "The cart query has no index.");
}

#[test]
fn a_compressed_transcript_is_not_read() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rollout.jsonl.zst");
    std::fs::write(
        &path,
        zstd::encode_all(said("user", "z", "cart").as_bytes(), 3).unwrap(),
    )
    .unwrap();
    let needle = Needle::new("cart").unwrap();
    assert_eq!(
        find_back(
            &path,
            None,
            &needle,
            Lines::Session,
            None,
            FindBudget::default()
        )
        .unwrap(),
        FindBack::Compressed
    );
}

#[test]
fn an_index_candidate_is_checked_against_what_is_shown() {
    let lines = conversation();
    let (_dir, path) = write(&lines);
    let needle = Needle::new("webhook").unwrap();
    let output_line = lines[..3]
        .iter()
        .map(|line| line.len() as u64 + 1)
        .sum::<u64>();
    assert_eq!(
        find_line(&path, output_line, &needle, Lines::Session, None).unwrap(),
        None,
        "a step's output isn't shown"
    );
    let hit = find_line(&path, 0, &needle, Lines::Session, None)
        .unwrap()
        .unwrap();
    assert_eq!(hit.snippet, "The webhook retry is broken");
}

#[test]
fn an_empty_or_huge_query_finds_nothing() {
    assert!(Needle::new("   ").is_none());
    assert!(Needle::new(&"x".repeat(QUERY_MAX + 1)).is_none());
    let needle = Needle::new("  Two   Words ").unwrap();
    assert_eq!(needle.count_in(&fold("two words, TWO\nwords")).0, 2);
}

/// The budget: a 50 MB transcript's first hit in at most 300 ms when the
/// only hit is at its very start (the whole file read). Measured as
/// users get it in a release build; a debug build is held to correctness
/// and a loose bound.
#[test]
fn the_first_hit_of_a_50_mb_transcript_comes_within_the_budget() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("big.jsonl");
    let mut file = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    writeln!(file, "{}", said("user", "first", "the needle is here")).unwrap();
    let filler = said("assistant", "f", &"lorem ipsum dolor sit amet ".repeat(80));
    let mut size = 0;
    let mut n = 0;
    while size < 50 * 1024 * 1024 {
        let line = filler.replacen("\"f\"", &format!("\"f{n}\""), 1);
        writeln!(file, "{line}").unwrap();
        size += line.len() + 1;
        n += 1;
    }
    drop(file);
    let needle = Needle::new("needle").unwrap();
    let started = Instant::now();
    let FindBack::Page(page) = find_back(
        &path,
        None,
        &needle,
        Lines::Session,
        None,
        FindBudget::default(),
    )
    .unwrap() else {
        unreachable!("not compressed");
    };
    let took = started.elapsed();
    assert_eq!(page.lines.len(), 1);
    assert_eq!(page.lines[0].offset, 0);
    eprintln!("first hit of a 50 MB transcript: {took:?}");
    let bound = if cfg!(debug_assertions) {
        Duration::from_secs(5)
    } else {
        Duration::from_millis(300)
    };
    assert!(took <= bound, "{took:?}");
}

/// `find` run on its own thread: `None` when it takes over `secs`, so a
/// find that never ends fails its test instead of hanging the run.
fn within_secs<T: Send + 'static>(
    secs: u64,
    find: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(find());
    });
    rx.recv_timeout(Duration::from_secs(secs)).ok()
}

/// One line of `bytes` bytes holding no words (a huge tool output).
fn long_line(bytes: usize) -> String {
    let head = r#"{"type":"progress","data":{"text":""#;
    let tail = r#""}}"#;
    format!(
        "{head}{}{tail}",
        "p".repeat(bytes - head.len() - tail.len())
    )
}

/// 0.5.11: a conversation ending on a line longer than a window (5 MB):
/// the find from the end passes it and finds the words before it. Before,
/// the line's own newline, the window's last byte, was taken as a line's
/// start: an empty window at the end, read again forever.
#[test]
fn a_find_from_the_end_passes_a_last_line_longer_than_a_window() {
    let (_dir, path) = write(&[
        said("user", "u1", "The webhook is down again"),
        long_line(5 * 1024 * 1024),
    ]);
    let found = within_secs(60, move || {
        let needle = Needle::new("webhook").unwrap();
        match find_back(
            &path,
            None,
            &needle,
            Lines::Session,
            None,
            FindBudget::default(),
        )
        .unwrap()
        {
            FindBack::Page(page) => (page.lines.len(), page.further),
            FindBack::Compressed => unreachable!("not compressed"),
        }
    })
    .expect("the find ends");
    assert_eq!(found, (1, None));
}

/// 0.5.11: a line longer than a window in the middle: the find reads past
/// it and finds the words on both sides, to the start.
#[test]
fn a_find_reads_past_a_line_longer_than_a_window_to_the_words_before_it() {
    let (_dir, path) = write(&[
        said("user", "u1", "The webhook is down again"),
        long_line(5 * 1024 * 1024),
        said("user", "u2", "Is the webhook back?"),
    ]);
    let found = within_secs(60, move || {
        let needle = Needle::new("webhook").unwrap();
        match find_back(
            &path,
            None,
            &needle,
            Lines::Session,
            None,
            FindBudget::default(),
        )
        .unwrap()
        {
            FindBack::Page(page) => (page.lines.len(), page.further),
            FindBack::Compressed => unreachable!("not compressed"),
        }
    })
    .expect("the find ends");
    assert_eq!(found, (2, None));
}
