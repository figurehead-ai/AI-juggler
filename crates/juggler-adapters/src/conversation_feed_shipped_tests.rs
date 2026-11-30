//! AJ-E3706: a turn's calls carry what they shipped (a commit, a pull
//! request), read from the command and its result's head by the one
//! parser, and Claude Code's `pr-link` lines land on the turn that ran.

use super::*;
use crate::transcript_tail::TailLog as _;

fn line(value: &serde_json::Value) -> String {
    value.to_string() + "\n"
}

fn ask(at: &str, words: &str) -> String {
    line(&serde_json::json!({
        "type": "user", "timestamp": at,
        "message": {"role": "user", "content": [{"type": "text", "text": words}]},
    }))
}

fn bash(at: &str, id: &str, command: &str) -> String {
    line(&serde_json::json!({
        "type": "assistant", "timestamp": at,
        "message": {"role": "assistant", "content": [{"type": "tool_use", "id": id, "name": "Bash", "input": {"command": command}}]},
    }))
}

fn result(at: &str, id: &str, output: &str, error: bool) -> String {
    line(&serde_json::json!({
        "type": "user", "timestamp": at,
        "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": id, "content": output, "is_error": error}]},
    }))
}

fn pr_link(at: &str, number: u64) -> String {
    line(&serde_json::json!({
        "type": "pr-link", "prNumber": number, "prRepository": "acme/web-app",
        "prUrl": format!("https://github.com/acme/web-app/pull/{number}"),
        "sessionId": "s", "timestamp": at,
    }))
}

fn shipped_of(log: &TurnLog) -> Vec<juggler_adapter::shipped::Shipped> {
    log.turns()
        .iter()
        .flat_map(|turn| &turn.blocks)
        .filter_map(|block| match block {
            Block::Steps(run) => Some(&run.steps),
            _ => None,
        })
        .flatten()
        .filter_map(|step| step.result.as_ref())
        .flat_map(|result| result.shipped.clone())
        .collect()
}

#[test]
fn a_commit_and_a_pull_request_ride_on_their_calls() {
    use juggler_adapter::shipped::Shipped;
    let mut log = TurnLog::new(Lines::Session);
    let lines = [
        ask("2026-11-30T09:00:00Z", "ship it"),
        bash(
            "2026-11-30T09:01:00Z",
            "t1",
            "git commit -m 'Fix the login race'",
        ),
        result(
            "2026-11-30T09:01:02Z",
            "t1",
            "[feat/export a1b2c3d] Fix the login race\n 1 file changed",
            false,
        ),
        bash(
            "2026-11-30T09:02:00Z",
            "t2",
            "gh pr create --title 'Add the export button' --fill",
        ),
        result(
            "2026-11-30T09:02:05Z",
            "t2",
            "https://github.com/acme/web-app/pull/142\n",
            false,
        ),
        // A commit that failed ships nothing.
        bash("2026-11-30T09:03:00Z", "t3", "git commit -m again"),
        result(
            "2026-11-30T09:03:01Z",
            "t3",
            "[feat/export b2c3d4e] again",
            true,
        ),
    ]
    .concat();
    log.feed_at(lines.as_bytes(), 0);
    let shipped = shipped_of(&log);
    assert_eq!(shipped.len(), 2, "{shipped:?}");
    assert!(
        matches!(&shipped[0], Shipped::Commit(c) if c.sha == "a1b2c3d" && c.branch.as_deref() == Some("feat/export"))
    );
    assert!(
        matches!(&shipped[1], Shipped::PullRequest(pr) if pr.number == 142 && pr.title.as_deref() == Some("Add the export button"))
    );
}

struct Stars;

impl Scrub for Stars {
    fn scrub(&self, pieces: &mut [String]) -> u32 {
        let mut count = 0;
        for piece in pieces {
            if piece.contains("SECRET") {
                *piece = piece.replace("SECRET", "•••");
                count += 1;
            }
        }
        count
    }
}

#[test]
fn what_shipped_is_redacted_as_every_turn_word_is() {
    use juggler_adapter::shipped::Shipped;
    let mut log = TurnLog::new(Lines::Session).with_scrub(std::sync::Arc::new(Stars));
    let lines = [
        ask("2026-11-30T09:00:00Z", "commit"),
        bash("2026-11-30T09:01:00Z", "t1", "git commit -m x"),
        result(
            "2026-11-30T09:01:02Z",
            "t1",
            "[main a1b2c3d] Rotate SECRET\n",
            false,
        ),
    ]
    .concat();
    log.feed_at(lines.as_bytes(), 0);
    let shipped = shipped_of(&log);
    assert!(matches!(&shipped[..], [Shipped::Commit(c)] if c.subject == "Rotate •••"));
    assert_eq!(log.turns()[1].redacted, 1);
}

#[test]
fn a_pr_link_lands_on_the_turn_that_ran_once() {
    let mut log = TurnLog::new(Lines::Session);
    let lines = [
        // Linked before any request this window holds: never put on a later turn.
        pr_link("2026-11-30T08:00:00Z", 7),
        ask("2026-11-30T09:00:00Z", "open a PR"),
        bash("2026-11-30T09:01:00Z", "t1", "gh pr create --fill"),
        // The tool links it while the turn runs (after its last message).
        pr_link("2026-11-30T09:01:30Z", 142),
        result("2026-11-30T09:01:31Z", "t1", "done", false),
        ask("2026-11-30T09:10:00Z", "thanks"),
        line(&serde_json::json!({
            "type": "assistant", "timestamp": "2026-11-30T09:10:05Z",
            "message": {"role": "assistant", "content": [{"type": "text", "text": "You're welcome."}]},
        })),
        // Written again later: told once.
        pr_link("2026-11-30T09:10:06Z", 142),
    ]
    .concat();
    log.feed_at(lines.as_bytes(), 0);
    let linked: Vec<(usize, u64)> = log
        .turns()
        .iter()
        .enumerate()
        .flat_map(|(at, turn)| turn.linked_prs.iter().map(move |pr| (at, pr.number)))
        .collect();
    assert_eq!(linked, [(1, 142)]);
}

#[test]
fn a_codex_command_ships_from_its_output() {
    use juggler_adapter::shipped::Shipped;
    let mut log = TurnLog::new(Lines::Session);
    let call = serde_json::json!({"type": "response_item", "timestamp": "2026-11-30T09:01:00Z", "payload": {
        "type": "function_call", "name": "shell", "call_id": "c1",
        "arguments": serde_json::json!({"command": ["bash", "-lc", "git commit -m 'Fix it'"]}).to_string(),
    }});
    let output = serde_json::json!({"type": "response_item", "timestamp": "2026-11-30T09:01:02Z", "payload": {
        "type": "function_call_output", "call_id": "c1",
        "output": serde_json::json!({"output": "[main 0f1e2d3] Fix it\n 1 file changed\n", "metadata": {"exit_code": 0}}).to_string(),
    }});
    let ask = serde_json::json!({"type": "response_item", "timestamp": "2026-11-30T09:00:00Z", "payload": {
        "type": "message", "role": "user", "content": [{"type": "input_text", "text": "commit it"}],
    }});
    log.feed_at(
        format!("{}{}{}", line(&ask), line(&call), line(&output)).as_bytes(),
        0,
    );
    let shipped = shipped_of(&log);
    assert!(
        matches!(&shipped[..], [Shipped::Commit(c)] if c.sha == "0f1e2d3"),
        "{shipped:?}"
    );
}
