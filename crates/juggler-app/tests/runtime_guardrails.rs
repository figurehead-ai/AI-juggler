//! AJ-E2307 (D-28 as amended by D-40): AI Juggler never answers a tool's
//! prompt by itself. The source holds one path to an answer: the
//! `runtime_answer` command, run by the user's click, through `answer_impl`
//! to the driver. No timer, rule, agent or default reaches it: nothing
//! else builds an answer command or calls the driver's answer, and the
//! agent bridge and the pools never touch the runtime.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// Each source file under `src/`, without its inline test module.
fn shipped() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&root, &mut files);
    files
        .into_iter()
        .map(|path| {
            let text = std::fs::read_to_string(&path).unwrap();
            let text = text
                .split("\n#[cfg(test)]\nmod tests")
                .next()
                .unwrap()
                .to_owned();
            let rel = path
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            (rel, text)
        })
        .collect()
}

fn files_with(needle: &str) -> Vec<String> {
    shipped()
        .into_iter()
        .filter(|(_, text)| text.contains(needle))
        .map(|(rel, _)| rel)
        .collect()
}

#[test]
fn only_the_users_click_reaches_an_answer() {
    assert_eq!(
        files_with("Command::Answer("),
        ["features/runtime/driver.rs"],
        "only the driver builds an answer command (from Driver::answer)"
    );
    assert_eq!(
        files_with(".answer(AskId("),
        ["features/runtime/commands.rs"],
        "only answer_impl calls the driver's answer"
    );
    assert!(
        files_with("runtime::commands::answer_impl").is_empty()
            && files_with("runtime::commands::*").is_empty(),
        "the runtime's answer_impl is reached only from its own IPC command"
    );
    let commands = shipped()
        .into_iter()
        .find(|(rel, _)| rel == "features/runtime/commands.rs")
        .unwrap()
        .1;
    let callers = commands.matches("answer_impl(").count();
    assert_eq!(callers, 2, "its definition and runtime_answer's one call");
    assert!(commands.contains("pub async fn runtime_answer("));
}

#[test]
fn agents_and_pools_never_reach_the_runtime() {
    for (rel, text) in shipped() {
        if rel.starts_with("features/agent_bridge/") || rel.starts_with("features/pools/") {
            // A tool hook's report may set its own session's state
            // (`runtime::reports::handle`); nothing else of the runtime.
            let other = text
                .replace("crate::features::runtime::reports::handle(", "")
                .contains("features::runtime");
            assert!(
                !other && !text.contains("state.runtime"),
                "{rel} reaches the runtime"
            );
        }
    }
    // The bridge program itself has no word for an answer.
    let bridge = Path::new(env!("CARGO_MANIFEST_DIR")).join("../juggler-agentbridge/src");
    let mut files = Vec::new();
    sources(&bridge, &mut files);
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(
            !text.contains("runtime_answer") && !text.contains("AskAnswer"),
            "{} can answer a tool's prompt",
            path.display()
        );
    }
}

#[test]
fn no_launch_bypasses_a_tools_prompts() {
    // A driven or terminal launch never passes a bypass flag: the
    // adapters' specs are checked by the conformance kit; here, nothing in
    // the app adds one.
    for (rel, text) in shipped() {
        for bad in juggler_adapter::runtime::FORBIDDEN_ARGS {
            assert!(
                !text.contains(&format!("\"{bad}\"")),
                "{rel} names the bypass {bad}"
            );
        }
    }
}

/// The rc29 walk, D-28: Codex confirms the Open restricted the user chose
/// in AI Juggler ("Folder access … 1. Open restricted / 2. Quit") on
/// every launch. That screen asks the user at once; AI Juggler never
/// presses a key for them, a kept answer or not. The one path that writes
/// to a session's terminal is the user's own typing in it.
#[test]
fn a_kept_answer_never_sends_a_key_to_a_tools_screen() {
    assert_eq!(
        files_with(".write_input("),
        ["terminal.rs"],
        "only the user's typing (terminal_input) writes to a terminal"
    );
    let terminal = shipped()
        .into_iter()
        .find(|(rel, _)| rel == "terminal.rs")
        .unwrap()
        .1;
    assert_eq!(terminal.matches(".write_input(").count(), 1);
    // D-29 (rc31): the one other writer is a delivered message typed at
    // the tool's idle prompt, through `runtime::typed` alone.
    assert_eq!(
        files_with("terminal::type_prompt("),
        ["features/runtime/typed.rs"]
    );
    let typed = shipped()
        .into_iter()
        .find(|(rel, _)| rel.ends_with("typed.rs"))
        .unwrap()
        .1;
    assert!(typed.contains("at_its_prompt") && typed.contains("typed_prompt(text)"));
    assert!(
        files_with("screen_answer").is_empty() && files_with("users_answer").is_empty(),
        "no answer is built for a tool's screen"
    );
}

/// AJ-E3403 (D-28): only a user's gesture in AI Juggler sends. The
/// composer's one way in is the `reply_send` command, run by their Send
/// (or ⌘↩): nothing else calls the reply feature's `send_impl`, and the
/// reply feature types into a terminal only through `runtime::typed`
/// (never the terminal's writer), after its own check of the tool's
/// exact state (`terminal_ready`), with control characters taken out.
#[test]
fn only_the_users_send_reaches_a_session_from_the_composer() {
    assert_eq!(
        files_with("reply::send_impl").len() + files_with("super::send_impl(").len(),
        1,
        "only the reply_send command calls it"
    );
    let commands = shipped()
        .into_iter()
        .find(|(rel, _)| rel == "features/reply/commands.rs")
        .unwrap()
        .1;
    assert_eq!(commands.matches("send_impl(").count(), 1);
    assert!(commands.contains("pub async fn reply_send("));
    let reply = shipped()
        .into_iter()
        .find(|(rel, _)| rel == "features/reply/mod.rs")
        .unwrap()
        .1;
    for needle in [
        "write_input",
        "terminal::type_prompt",
        ".answer(",
        "Command::Answer",
    ] {
        assert!(!reply.contains(needle), "the composer never uses {needle}");
    }
    // Each typed send is preceded by its state check and its cleaning.
    assert_eq!(
        reply.matches("typed::type_turn(").count(),
        reply.matches("without_controls(text)").count()
    );
    let typed_at = reply.find("typed::type_turn(state, &id").unwrap();
    let checked_at = reply[..typed_at]
        .rfind("terminal_ready(state, &id)")
        .unwrap();
    assert!(
        checked_at < typed_at,
        "the state is checked again just before the keys go"
    );
}
