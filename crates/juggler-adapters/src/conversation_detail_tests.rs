//! AJ-E3401 R1: a call's detail by offset (output, diff, plan, web),
//! for Claude Code transcripts and Codex rollouts; fixtures only.

use super::*;
use crate::conversation_feed::{Block, Detail, FeedTurn, Step, TurnLog};
use crate::transcript_tail::TranscriptTail;

const AT: &str = "2026-11-30T10:00:00Z";

fn write(dir: &Path, lines: &[String]) -> (std::path::PathBuf, Vec<u64>) {
    let path = dir.join("s.jsonl");
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    let mut at = vec![0];
    for line in lines {
        at.push(at.last().unwrap() + line.len() as u64 + 1);
    }
    (path, at)
}

fn claude_user(words: &str) -> String {
    serde_json::json!({"type": "user", "timestamp": AT, "message": {"role": "user", "content": words}}).to_string()
}

fn claude_call(id: &str, name: &str, input: &Value) -> String {
    serde_json::json!({"type": "assistant", "timestamp": AT, "message": {"id": format!("m-{id}"), "role": "assistant", "model": "claude-opus-5-5",
        "content": [{"type": "tool_use", "id": id, "name": name, "input": input}],
        "usage": {"input_tokens": 100, "output_tokens": 20, "cache_read_input_tokens": 1000, "cache_creation_input_tokens": 50}}})
    .to_string()
}

fn claude_result(id: &str, content: &str, extra: Option<Value>) -> String {
    let mut line = serde_json::json!({"type": "user", "timestamp": AT, "message": {"role": "user", "content": [
        {"type": "tool_result", "tool_use_id": id, "content": content}]}});
    if let Some(extra) = extra {
        line["toolUseResult"] = extra;
    }
    line.to_string()
}

fn steps(turn: &FeedTurn) -> Vec<&Step> {
    turn.blocks
        .iter()
        .filter_map(|block| match block {
            Block::Steps(run) => Some(run.steps.iter()),
            _ => None,
        })
        .flatten()
        .collect()
}

fn read(path: &Path) -> TurnLog {
    let mut tail = TranscriptTail::<TurnLog>::default();
    tail.read_all(path).unwrap();
    tail.log().clone()
}

fn detail_of(path: &Path, detail: &Detail, call_id: &str) -> CallDetail {
    call_detail(
        path,
        detail.kind,
        detail.call_line,
        detail.result_line,
        call_id,
    )
    .unwrap()
    .unwrap()
}

#[test]
fn a_claude_session_carries_each_detail_by_offset() {
    let dir = tempfile::tempdir().unwrap();
    let output: String = (1..=10_000).map(|n| format!("line {n}\n")).collect();
    let lines = vec![
        claude_user("do it"),
        claude_call(
            "t1",
            "Bash",
            &serde_json::json!({"command": "make test", "description": "Run the tests"}),
        ),
        claude_result("t1", &output, None),
        claude_call(
            "t2",
            "Edit",
            &serde_json::json!({"file_path": "/w/a.ts", "old_string": "a\nb\nc", "new_string": "a\nB\nc\nd"}),
        ),
        claude_result(
            "t2",
            "ok",
            Some(serde_json::json!({"type": "update", "filePath": "/w/a.ts"})),
        ),
        claude_call(
            "t3",
            "TodoWrite",
            &serde_json::json!({"todos": [
            {"content": "Read the code", "status": "completed", "activeForm": "Reading"},
            {"content": "Fix the bug", "status": "in_progress", "activeForm": "Fixing"},
            {"content": "Ship", "status": "pending", "activeForm": "Shipping"}]}),
        ),
        claude_call(
            "t4",
            "ExitPlanMode",
            &serde_json::json!({"plan": "# Plan\n\n1. Fix\n2. Test"}),
        ),
        claude_call(
            "t5",
            "WebFetch",
            &serde_json::json!({"url": "https://example.com", "prompt": "summary"}),
        ),
        claude_result("t5", "Example Domain: for use in examples.", None),
        claude_call(
            "t6",
            "Write",
            &serde_json::json!({"file_path": "/w/new.md", "content": "one\ntwo\n"}),
        ),
    ];
    let (path, at) = write(dir.path(), &lines);
    let log = read(&path);
    let turn = &log.turns()[1];
    let all = steps(turn);
    assert_eq!(all.len(), 6);

    // The command: its output by its result's offset, head and tail.
    let bash = all[0].detail.as_ref().unwrap();
    assert_eq!(bash.kind, DetailKind::Output);
    assert_eq!(
        (bash.call_line, bash.result_line, bash.lines),
        (Some(at[1]), Some(at[2]), Some(10_000))
    );
    let started = std::time::Instant::now();
    let shown = detail_of(&path, bash, "t1");
    let took = started.elapsed();
    assert_eq!(shown.lines, 10_000);
    assert!(shown.text.starts_with("line 1\nline 2\n"));
    assert!(shown.text.ends_with("line 10000\n"));
    assert_eq!(shown.cut_lines, 0, "70 KB is under the cap: all of it");
    // The budget is 50 ms in the app's release build; a debug test on a
    // shared Mac is held to a looser bound and the time recorded.
    eprintln!("10,000-line output read in {took:?}");
    assert!(took < std::time::Duration::from_millis(500));

    // The edit: its size on the line, its diff on demand.
    let edit = all[1].detail.as_ref().unwrap();
    assert_eq!(edit.kind, DetailKind::Diff);
    assert_eq!(
        edit.diff,
        Some(DiffCount {
            added: 2,
            removed: 1
        })
    );
    assert_eq!(
        (edit.call_line, edit.result_line),
        (Some(at[3]), Some(at[4]))
    );
    let diff = detail_of(&path, edit, "t2").text;
    assert_eq!(
        diff,
        "--- /w/a.ts\n+++ /w/a.ts\n@@ -1,3 +1,4 @@\n a\n-b\n+B\n c\n+d\n"
    );

    // The task list: its items on the step itself.
    let plan = all[2].plan.as_ref().unwrap();
    assert_eq!(plan.items.len(), 3);
    assert_eq!(
        (plan.items[0].done, plan.items[1].doing, plan.items[2].done),
        (true, true, false)
    );
    assert_eq!(plan.items[1].text, "Fix the bug");

    // The plan it wrote: by its call's offset.
    let written = all[3].detail.as_ref().unwrap();
    assert_eq!(written.kind, DetailKind::Plan);
    assert_eq!(
        detail_of(&path, written, "t4").text,
        "# Plan\n\n1. Fix\n2. Test"
    );

    // The web call.
    let web = all[4].detail.as_ref().unwrap();
    assert_eq!(web.kind, DetailKind::Web);
    assert_eq!(
        detail_of(&path, web, "t5").text,
        "Example Domain: for use in examples."
    );

    // A new file: all of it added.
    let write = all[5].detail.as_ref().unwrap();
    assert_eq!(
        write.diff,
        Some(DiffCount {
            added: 2,
            removed: 0
        })
    );
    assert!(
        detail_of(&path, write, "t6")
            .text
            .ends_with("@@ -0,0 +1,2 @@\n+one\n+two\n")
    );

    // Tokens: each message counted once (Claude Code repeats a
    // message's usage on each of its lines).
    let usage = turn.usage.unwrap();
    assert_eq!(
        (
            usage.input,
            usage.output,
            usage.cache_read,
            usage.cache_write
        ),
        (600, 120, 6000, 300)
    );
}

#[test]
fn claude_codes_own_patch_is_preferred_with_the_files_line_numbers() {
    let dir = tempfile::tempdir().unwrap();
    let lines = vec![
        claude_user("rename"),
        claude_call(
            "t1",
            "Edit",
            &serde_json::json!({"file_path": "/w/a.rs", "old_string": "foo", "new_string": "bar"}),
        ),
        claude_result(
            "t1",
            "ok",
            Some(serde_json::json!({"type": "update", "filePath": "/w/a.rs",
            "structuredPatch": [{"oldStart": 40, "oldLines": 3, "newStart": 40, "newLines": 3, "lines": [" x", "-foo", "+bar", " y"]}]})),
        ),
    ];
    let (path, _) = write(dir.path(), &lines);
    let log = read(&path);
    let step = steps(&log.turns()[1])[0];
    let text = detail_of(&path, step.detail.as_ref().unwrap(), "t1").text;
    assert_eq!(
        text,
        "--- /w/a.rs\n+++ /w/a.rs\n@@ -40,3 +40,3 @@\n x\n-foo\n+bar\n y\n"
    );
}

#[test]
fn a_huge_output_keeps_its_head_and_its_tail() {
    let dir = tempfile::tempdir().unwrap();
    let output: String = (1..=200_000).map(|n| format!("row {n:06}\n")).collect();
    let lines = vec![
        claude_user("go"),
        claude_call("t1", "Bash", &serde_json::json!({"command": "seq"})),
        claude_result("t1", &output, None),
    ];
    let (path, _) = write(dir.path(), &lines);
    let log = read(&path);
    let step = steps(&log.turns()[1])[0];
    let shown = detail_of(&path, step.detail.as_ref().unwrap(), "t1");
    assert!(shown.text.len() <= TEXT_MAX + 64);
    assert!(shown.text.starts_with("row 000001\n"));
    assert!(shown.text.ends_with("row 200000\n"));
    assert!(shown.cut_lines > 150_000);
    assert!(shown.text.contains(&format!(
        "\u{2026} {} lines not shown \u{2026}",
        shown.cut_lines
    )));
}

fn codex(payload: &Value) -> String {
    serde_json::json!({"timestamp": AT, "type": "response_item", "payload": payload}).to_string()
}

#[test]
fn a_codex_rollout_carries_output_patch_plan_reasoning_and_tokens() {
    let dir = tempfile::tempdir().unwrap();
    let patch = "*** Begin Patch\n*** Update File: a.py\n@@\n-x = 1\n+x = 2\n+y = 3\n*** End Patch";
    let lines = vec![
        serde_json::json!({"timestamp": AT, "type": "turn_context", "payload": {"model": "gpt-6"}}).to_string(),
        codex(&serde_json::json!({"type": "message", "role": "user", "content": [{"type": "input_text", "text": "fix it"}]})),
        codex(&serde_json::json!({"type": "reasoning", "summary": [{"type": "summary_text", "text": "**Looking at the tests**"}], "encrypted_content": "x"})),
        codex(&serde_json::json!({"type": "function_call", "name": "shell", "call_id": "c1", "arguments": "{\"command\":[\"pytest\",\"-q\"]}"})),
        codex(&serde_json::json!({"type": "function_call_output", "call_id": "c1", "output": "{\"output\":\"1 failed\\n2 passed\\n\",\"metadata\":{\"exit_code\":1,\"duration_seconds\":0.4}}"})),
        codex(&serde_json::json!({"type": "custom_tool_call", "name": "apply_patch", "call_id": "c2", "input": patch})),
        codex(&serde_json::json!({"type": "custom_tool_call_output", "call_id": "c2", "output": "Success. Updated a.py"})),
        codex(&serde_json::json!({"type": "function_call", "name": "update_plan", "call_id": "c3", "arguments": "{\"explanation\":\"Two steps\",\"plan\":[{\"step\":\"Fix\",\"status\":\"completed\"},{\"step\":\"Test\",\"status\":\"in_progress\"}]}"})),
        serde_json::json!({"timestamp": AT, "type": "event_msg", "payload": {"type": "token_count", "info": {"last_token_usage": {"input_tokens": 1200, "cached_input_tokens": 1000, "output_tokens": 80, "reasoning_output_tokens": 30}}}}).to_string(),
        codex(&serde_json::json!({"type": "message", "role": "assistant", "phase": "final_answer", "content": [{"type": "output_text", "text": "Fixed."}]})),
    ];
    let (path, at) = write(dir.path(), &lines);
    let log = read(&path);
    let turn = &log.turns()[1];
    let all = steps(turn);
    // The command: failed by its exit code, its output by offset.
    assert!(all[0].result.as_ref().unwrap().failed);
    let shell = all[0].detail.as_ref().unwrap();
    assert_eq!(
        (shell.kind, shell.exit_code, shell.result_line),
        (DetailKind::Output, Some(1), Some(at[4]))
    );
    let shown = detail_of(&path, shell, "c1");
    assert_eq!(
        (shown.text.as_str(), shown.exit_code),
        ("1 failed\n2 passed\n", Some(1))
    );
    // The patch, as Codex wrote it.
    let edit = all[1].detail.as_ref().unwrap();
    assert_eq!(
        (edit.kind, edit.diff),
        (
            DetailKind::Diff,
            Some(DiffCount {
                added: 2,
                removed: 1
            })
        )
    );
    assert_eq!(detail_of(&path, edit, "c2").text, patch);
    // The plan, with its explanation.
    let plan = all[2].plan.as_ref().unwrap();
    assert_eq!(plan.explanation.as_deref(), Some("Two steps"));
    assert_eq!((plan.items[0].done, plan.items[1].doing), (true, true));
    // Its reasoning summary is readable thinking.
    let Block::Steps(run) = &turn.blocks[0] else {
        unreachable!("a run")
    };
    assert_eq!(run.thoughts, vec!["**Looking at the tests**".to_owned()]);
    // Tokens: cached input apart from fresh input.
    let usage = turn.usage.unwrap();
    assert_eq!(
        (usage.input, usage.cache_read, usage.output, usage.reasoning),
        (200, 1000, 80, 30)
    );
}

#[test]
fn a_detail_whose_line_moved_is_gone_not_wrong() {
    let dir = tempfile::tempdir().unwrap();
    let lines = vec![
        claude_user("go"),
        claude_call("t1", "Bash", &serde_json::json!({"command": "ls"})),
        claude_result("t1", "a\nb", None),
    ];
    let (path, at) = write(dir.path(), &lines);
    assert_eq!(
        call_detail(
            &path,
            DetailKind::Output,
            Some(at[1] + 3),
            Some(at[2] + 3),
            "t1"
        )
        .unwrap(),
        Err(Missing::Gone)
    );
    assert_eq!(
        call_detail(&path, DetailKind::Output, Some(at[1]), Some(at[2]), "t9").unwrap(),
        Err(Missing::Nothing)
    );
}

#[test]
fn the_line_diff_keeps_context_and_splits_far_apart_changes() {
    let old: String = (1..=30).map(|n| format!("{n}\n")).collect();
    let new: String = (1..=30)
        .map(|n| match n {
            5 => "five\n".to_owned(),
            25 => "twenty-five\n".to_owned(),
            n => format!("{n}\n"),
        })
        .collect();
    let diff = unified(&old, &new);
    assert_eq!(diff.matches("@@ ").count(), 2, "{diff}");
    assert!(diff.starts_with("@@ -2,7 +2,7 @@\n 2\n 3\n 4\n-5\n+five\n 6\n"));
    assert_eq!(unified("same\n", "same\n"), "");
}
