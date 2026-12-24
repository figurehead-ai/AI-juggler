#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use super::*;
use crate::features::bot::fake::{Fake, ScriptStep};
use crate::features::bot::personas::bank::Screen;

fn lines(path: &Path) -> Vec<Value> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[test]
fn off_records_nothing_and_on_writes_each_turn_whole() {
    let dir = tempfile::tempdir().unwrap();
    let file = path(dir.path());
    assert!(begin(dir.path(), false, || serde_json::json!({})).is_none());
    note("step", || panic!("off: a step's fields are never made"));
    assert!(!file.exists(), "off: nothing is written");

    for (i, question) in ["first", "second"].into_iter().enumerate() {
        let turn = begin(
            dir.path(),
            true,
            || serde_json::json!({ "question": question }),
        );
        assert!(turn.is_some());
        assert!(
            begin(dir.path(), true, || serde_json::json!({})).is_none(),
            "one turn a thread"
        );
        note("request", || serde_json::json!({ "prompt": "p" }));
        assert_eq!(lines(&file).len(), i * 3, "a turn is written when it ends");
        note("final", || serde_json::json!({ "path": "answer" }));
        drop(turn);
    }
    let written = lines(&file);
    assert_eq!(written.len(), 6, "{written:?}");
    let ids: Vec<&str> = written
        .iter()
        .map(|l| l["turn"].as_str().unwrap())
        .collect();
    assert!(ids[..3].iter().all(|id| *id == ids[0]));
    assert!(ids[3..].iter().all(|id| *id == ids[3]) && ids[0] != ids[3]);
    let kinds: Vec<&str> = written
        .iter()
        .map(|l| l["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        ["turn", "request", "final", "turn", "request", "final"]
    );
    assert_eq!(written[2]["seq"], 3);
    assert!(written[1]["t_ms"].is_u64() && written[1]["gap_ms"].is_u64());
    assert_eq!(written[3]["data"]["question"], "second");
    note("step", || panic!("after the turn: nothing is recorded"));

    let now = info(dir.path(), true);
    assert_eq!(now.turns, 2);
    assert!(now.bytes > 0);
    clear(dir.path()).unwrap();
    assert!(!file.exists());
    assert_eq!(info(dir.path(), false).bytes, 0);
    clear(dir.path()).unwrap();
}

#[test]
fn a_key_in_a_tool_result_never_reaches_the_file() {
    let dir = tempfile::tempdir().unwrap();
    {
        let _turn = begin(dir.path(), true, || serde_json::json!({})).unwrap();
        note("tool_result", || {
            serde_json::json!({
                "tool": "records",
                "result": [
                    "Session Deploy: logs say token sk-FAKE0000NOTAREALKEY111",
                    "Authorization: Bearer ghp_abcdefghijklmnopqrstuvwxyz0123456789",
                ],
            })
        });
    }
    let text = std::fs::read_to_string(path(dir.path())).unwrap();
    assert!(text.contains("Session Deploy: logs say token"), "{text}");
    assert!(!text.contains("NOTAREALKEY"), "{text}");
    assert!(!text.contains("ghp_abcdefghijklmnopqrstuvwxyz"), "{text}");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = std::fs::metadata(path(dir.path()))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "the owner's alone");
    }
}

#[test]
fn past_the_cap_the_oldest_turns_go_whole() {
    let dir = tempfile::tempdir().unwrap();
    let file = path(dir.path());
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let line = |turn: &str, n: usize| {
        format!("{{\"turn\":\"{turn}\",\"seq\":{n},\"pad\":\"xxxxxxxx\"}}\n")
    };
    let mut text = String::new();
    for turn in ["a", "b", "c"] {
        for n in 1..=2 {
            text.push_str(&line(turn, n));
        }
    }
    let per_turn = (line("a", 1).len() * 2) as u64;
    std::fs::write(&file, &text).unwrap();
    trim(&file, per_turn * 2).unwrap();
    let kept = std::fs::read_to_string(&file).unwrap();
    assert!(kept.starts_with("{\"turn\":\"b\",\"seq\":1"), "{kept}");
    assert_eq!(kept.lines().count(), 4, "b and c, whole");

    // The newest turn stays even when it alone is over.
    trim(&file, 1).unwrap();
    let kept = std::fs::read_to_string(&file).unwrap();
    assert_eq!(kept.lines().count(), 2);
    assert!(kept.lines().all(|l| turn_of(l) == "c"), "{kept}");
}

/// Two fresh `maintainer` fixtures (the same seed, the same pinned clock)
/// asked the same question, the log off for one and on for the other.
fn requests_with_log(on: bool) -> (Vec<String>, Vec<Value>) {
    let fx = crate::features::bot::personas::fixture("maintainer").unwrap();
    // Both runs write the setting, so their stores take the same steps.
    set(&fx.state.storage.lock().unwrap(), on).unwrap();
    let fake = Fake::steps(vec![
        ScriptStep::call("about_bot", serde_json::json!({ "topic": "memory" })),
        ScriptStep::answer(&[("You run several projects with Bot.", &[])], false),
    ]);
    let _ = fake.first_request_on(&fx, &Screen::Home, "What do you know about me ?");
    let requests = fake
        .requests
        .borrow()
        .iter()
        .map(|r| serde_json::to_string(r).unwrap())
        .collect();
    (requests, lines(&path(&fx.state.data_dir)))
}

/// The log off and on sent the engine the same requests, byte for byte
/// (at least a read and an answer), and off wrote nothing: on's requests
/// and lines.
fn same_requests(
    (off, off_lines): (Vec<String>, Vec<Value>),
    (on, on_lines): (Vec<String>, Vec<Value>),
) -> (Vec<String>, Vec<Value>) {
    assert!(off.len() >= 2, "a read, then an answer: {}", off.len());
    assert_eq!(off.len(), on.len(), "the same number of requests");
    for (i, (a, b)) in off.iter().zip(&on).enumerate() {
        assert!(a == b, "request {i} differs with the log on");
    }
    assert!(off_lines.is_empty(), "off: no file");
    (on, on_lines)
}

/// 0.5.11: **the log changes no answer.** The same persona turn, log off
/// and on: every request the engine got is the same, byte for byte; off
/// writes nothing, on writes the turn from its head to its final line.
#[test]
fn the_debug_log_leaves_every_request_byte_identical() {
    let (on, on_lines) = same_requests(requests_with_log(false), requests_with_log(true));

    let kinds: Vec<&str> = on_lines
        .iter()
        .map(|l| l["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds.first(), Some(&"turn"), "{kinds:?}");
    assert_eq!(kinds.last(), Some(&"final"), "{kinds:?}");
    for kind in [
        "context",
        "sections",
        "request",
        "draft",
        "tool_result",
        "check",
        "step",
    ] {
        assert!(kinds.contains(&kind), "{kind} missing: {kinds:?}");
    }
    let head = &on_lines[0]["data"];
    assert_eq!(head["question"], "What do you know about me ?");
    assert_eq!(
        head["prompt_version"],
        super::super::agent::prompt::AGENT_PROMPT_VERSION
    );
    // The version About shows (the build's stamped one on a Nightly).
    assert_eq!(
        head["app_version"].as_str(),
        Some(
            crate::features::app::dto::AppInfo::current()
                .version
                .as_str()
        )
    );
    // Each request is written as the engine got it.
    let sent: Vec<String> = on_lines
        .iter()
        .filter(|l| l["kind"] == "request")
        .map(|l| serde_json::to_string(&l["data"]["request"]).unwrap())
        .collect();
    let got: Vec<String> = on
        .iter()
        .map(|r| serde_json::to_string(&serde_json::from_str::<Value>(r).unwrap()).unwrap())
        .collect();
    assert_eq!(sent, got, "the requests in the log are the engine's");
    let last = &on_lines.last().unwrap()["data"];
    assert!(last["path"].is_string(), "{last}");
    // The evidence: the fixture turn's log, for `scripts/qa/bot_debug_page.py`.
    if let Ok(out) = std::env::var("AIJ_BOT_DEBUG_SAMPLE") {
        let text: String = on_lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(out, text).unwrap();
    }
}

/// Evidence only (`--ignored`): one fixture turn's log written to
/// `AIJ_BOT_DEBUG_SAMPLE`, the question `AIJ_BOT_DEBUG_QUESTION` asked on
/// the `AIJ_BOT_DEBUG_FIXTURE` persona (default `maintainer`), for
/// `scripts/qa/bot_debug_page.py`.
#[test]
#[ignore = "writes an evidence file when asked"]
fn writes_a_sample_turn() {
    let Ok(out) = std::env::var("AIJ_BOT_DEBUG_SAMPLE") else {
        return;
    };
    let persona = std::env::var("AIJ_BOT_DEBUG_FIXTURE").unwrap_or_else(|_| "maintainer".into());
    let question =
        std::env::var("AIJ_BOT_DEBUG_QUESTION").unwrap_or_else(|_| "What needs me?".into());
    let fx = crate::features::bot::personas::fixture(&persona).unwrap();
    set(&fx.state.storage.lock().unwrap(), true).unwrap();
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "records",
            serde_json::json!({ "action": "list", "kind": "session" }),
        ),
        ScriptStep::answer(&[("Two sessions wait on you.", &[])], true),
    ]);
    let _ = fake.first_request_on(&fx, &Screen::Home, &question);
    std::fs::copy(path(&fx.state.data_dir), out).unwrap();
}

/// A two-question conversation on the same fixture, each question with a
/// fresh fake: every request the engine got, and the log's lines.
fn conversation_with_log(on: bool, questions: &[&str]) -> (Vec<String>, Vec<Value>) {
    let fx = crate::features::bot::personas::fixture("maintainer").unwrap();
    set(&fx.state.storage.lock().unwrap(), on).unwrap();
    let mut requests = Vec::new();
    for question in questions {
        let fake = Fake::steps(vec![ScriptStep::answer(
            &[("Two accounts hit their limit this week.", &[])],
            false,
        )]);
        let _ = fake.first_request_on(&fx, &Screen::Home, question);
        requests.extend(
            fake.requests
                .borrow()
                .iter()
                .map(|r| serde_json::to_string(r).unwrap()),
        );
    }
    (requests, lines(&path(&fx.state.data_dir)))
}

/// 0.5.11: the same with much left out: a broad question and a follow-up,
/// where the smart context finds more than it keeps. Log off and on, every
/// request is the same, byte for byte, and the log names what was left out.
#[test]
fn a_conversation_with_records_left_out_is_byte_identical_with_the_log() {
    let questions = [
        "What is going on with my projects and accounts this week?",
        "and which account hit its limit?",
    ];
    let (_, on_lines) = same_requests(
        conversation_with_log(false, &questions),
        conversation_with_log(true, &questions),
    );
    let left: usize = on_lines
        .iter()
        .filter(|l| l["kind"] == "left_out")
        .map(|l| l["data"]["items"].as_array().map_or(0, Vec::len))
        .sum();
    assert!(left > 0, "the log names what was left out");
    let turns = on_lines.iter().filter(|l| l["kind"] == "turn").count();
    assert_eq!(turns, 2, "one turn per question");
    // 0.5.11 (the design check: Expand, the memory tiers, the per-block
    // budgets and what brought each line in were "not there" for want of
    // a log line): the walk says its seeds, and each node kept or left
    // out says its seed, how the seed was found, its path, rule and tier.
    let walks: Vec<&Value> = on_lines.iter().filter(|l| l["kind"] == "walk").collect();
    assert!(!walks.is_empty(), "the walk is logged");
    let found = walks
        .iter()
        .flat_map(|w| {
            w["data"]["seeds"]["found"]
                .as_array()
                .cloned()
                .unwrap_or_default()
        })
        .count();
    assert!(found > 0, "the walk's seeds are logged");
    let reached: Vec<Value> = walks
        .iter()
        .flat_map(|w| w["data"]["kept"].as_array().cloned().unwrap_or_default())
        .chain(
            on_lines
                .iter()
                .filter(|l| l["kind"] == "left_out" && l["data"]["by"] == "world_walk")
                .flat_map(|l| l["data"]["items"].as_array().cloned().unwrap_or_default()),
        )
        .collect();
    assert!(!reached.is_empty());
    for item in &reached {
        for field in ["seed", "via", "path", "kind"] {
            assert!(!item[field].is_null(), "{field} missing on {item}");
        }
    }
    assert!(
        reached.iter().any(|i| i["tier"].is_string()),
        "a reached node says its tier"
    );
    let budgets: Vec<Value> = on_lines
        .iter()
        .filter(|l| l["kind"] == "sections")
        .flat_map(|l| l["data"]["budgets"].as_array().cloned().unwrap_or_default())
        .collect();
    assert!(
        budgets
            .iter()
            .any(|b| b["section"] == "world" && b["budget"].as_u64() > Some(0)),
        "each block's budget and tokens are logged: {budgets:?}"
    );
}

/// 0.5.11: each record of the thread says where it was talked about, so a
/// reviewer tells an older sitting's records (the conversation part only)
/// from the current sitting's (the smart context's seeds).
#[test]
fn the_thread_records_say_where_they_were_talked_about() {
    use crate::features::bot::dto::BotRowKind;
    use crate::features::bot::world::empty_row;
    let row = |id: &str| empty_row(BotRowKind::Account, id.to_owned(), id.to_owned());
    let thread = crate::features::bot::talked::Thread {
        talked: vec![row("Work")],
        earlier: vec![row("Team")],
        ..crate::features::bot::talked::Thread::default()
    };
    let records = thread_records(&thread);
    let from: Vec<(&str, &str)> = records
        .iter()
        .map(|r| (r["title"].as_str().unwrap(), r["from"].as_str().unwrap()))
        .collect();
    assert_eq!(
        from,
        [
            ("Work", "current sitting"),
            ("Team", "older sitting or same question")
        ]
    );
}

/// A test run's own file (the persona harness, `AIJ_BANK_DEBUG_LOG`): every
/// turn goes there with its case, the switch off and the app's file never
/// written, past the app's size cap with every turn kept.
#[test]
fn a_run_file_takes_every_turn_with_its_case_and_no_cap() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("run").join("bot-debug.jsonl");
    let fx = crate::features::bot::personas::fixture("maintainer").unwrap();
    run_file::set(Some(file.clone()));
    for n in 0..2 {
        run_file::set_case(Some(format!("must {n}")));
        let fake = Fake::steps(vec![ScriptStep::answer(&[("8.", &[])], false)]);
        let _ = fake.first_request_on(&fx, &Screen::Home, "What needs me?");
    }
    run_file::set(None);
    run_file::set_case(None);
    let text = std::fs::read_to_string(&file).unwrap();
    let cases: Vec<&str> = text
        .lines()
        .filter(|l| l.contains("\"kind\":\"case\""))
        .collect();
    assert_eq!(cases.len(), 2, "{cases:?}");
    assert!(cases[1].contains("must 1"));
    let last = run_file::last_turn().unwrap();
    assert!(cases[1].contains(&last));
    assert!(!path(&fx.state.data_dir).exists(), "the app's own file");
    // Past the app's cap, a run's file keeps every turn.
    let big = vec![
        format!(
            "{{\"turn\":\"bt-x\",\"kind\":\"turn\",\"pad\":\"{}\"}}",
            "x".repeat(1024 * 1024)
        );
        1
    ];
    for _ in 0..22 {
        write_turn(&file, &big, false).unwrap();
    }
    assert!(std::fs::metadata(&file).unwrap().len() > MAX_BYTES);
    assert!(std::fs::read_to_string(&file).unwrap().contains("must 0"));
}
