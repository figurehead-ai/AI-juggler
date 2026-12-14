//! AJ-E3015 (D-198, ADR-0020's CLI addendum): a session of a Claude Code
//! CLI App, however it was opened, is a full pool member through the same
//! connector and the same attestation as a Claude app profile's Code tab.
//! The fake harness: this test's own process chain against a fixture
//! registry in a temporary CLI App folder (nothing launched, no real
//! folder read). What a live run adds is named in the evidence manifest.

use std::path::Path;
use std::sync::Arc;

use juggler_agentbridge::wire::Refusal;
use juggler_core::agent_access::AccessLevel;
use juggler_core::model::SessionId;
use juggler_core::storage::attested::attested_id;
use juggler_core::storage::{MemberRef, PoolRole, Storage};

use super::attest_tests::ctime;
use crate::state::AppState;

const FOLDER: &str = "acc-term";
const CONVERSATION: &str = "conv-term-1";

/// A state that knows Claude Code and Codex, its agent tools turned on.
fn tools_state(dir: &Path) -> Arc<AppState> {
    let state = crate::test_support::state_with(
        dir.join("data"),
        vec![
            Arc::new(juggler_adapters::ClaudeCodeAdapter::new()),
            Arc::new(juggler_adapters::CodexAdapter::new()),
        ],
    );
    crate::features::agent_bridge::settings::answer_impl(&state, true).unwrap();
    state
}

/// Claude Code's registry entry for process `pid` in `config`, a terminal
/// session's (`entrypoint`), naming its start as `start`.
fn registry_entry(config: &Path, pid: u32, start: i64, entrypoint: &str) {
    std::fs::create_dir_all(config.join("sessions")).unwrap();
    std::fs::write(
        config.join(format!("sessions/{pid}.json")),
        format!(
            r#"{{"pid":{pid},"sessionId":"{CONVERSATION}","cwd":"/Users/you/lab/web","status":"busy","procStart":"{}","entrypoint":"{entrypoint}","kind":"interactive"}}"#,
            ctime(start)
        ),
    )
    .unwrap();
}

/// A pool "Team" at Full with the CLI App's conversation and the terminal
/// session `s-cli` in it; the pool's id.
fn team(storage: &Storage, dir: &Path) -> String {
    storage
        .accounts()
        .insert(&crate::test_support::account(
            "acc-cli",
            juggler_adapters::CLAUDE_CODE_ID,
            "acc-cli",
            dir.join("cli"),
        ))
        .unwrap();
    crate::test_support::cli_session(storage, dir);
    let pool = storage.pools().create("Team", None).unwrap().id;
    for member in [
        MemberRef::Session(SessionId::new("s-cli")),
        MemberRef::Conversation {
            folder: FOLDER.into(),
            id: CONVERSATION.into(),
        },
    ] {
        storage
            .pools()
            .join(&pool, &member, &[], PoolRole::Member, None)
            .unwrap();
    }
    storage
        .agent_access()
        .set_level(&pool, AccessLevel::Full, &std::collections::BTreeSet::new())
        .unwrap();
    pool
}

/// The CLI App's candidates as the attestation sees them: kind CLI, no
/// instance of its own; a Codex CLI App is one too, and refuses.
#[test]
fn a_cli_app_is_a_candidate_and_its_registry_decides() {
    use juggler_adapter::peer::{AppKind, PeerVerdict, ProcStep};
    let dir = tempfile::tempdir().unwrap();
    let state = tools_state(dir.path());
    let config = dir.path().join("term");
    {
        let storage = state.storage.lock().unwrap();
        crate::test_support::cli_app(&storage, FOLDER, "Terminal", config.clone());
        storage
            .accounts()
            .insert(&crate::test_support::account(
                "acc-codex",
                juggler_adapters::CODEX_ID,
                "acc-codex",
                dir.path().join("codex"),
            ))
            .unwrap();
        storage
            .apps()
            .upsert_cli(juggler_adapters::CODEX_ID, "acc-codex", 1)
            .unwrap();
    }
    let candidates = super::attest::candidates(&state);
    assert_eq!(candidates.len(), 2, "both CLI Apps, whatever opened them");
    assert!(candidates.iter().all(|one| one.kind == AppKind::Cli));
    assert!(candidates.iter().all(|one| one.instance_dir.is_none()));
    let start = 1_793_000_000;
    registry_entry(&config, 4242, start, "cli");
    let chain = [
        ProcStep {
            pid: 5000,
            start_secs: start + 5,
        },
        ProcStep {
            pid: 4242,
            start_secs: start,
        },
    ];
    let (found, stale) = super::attest::decide(&candidates, &chain);
    let (at, session) = found.unwrap();
    assert_eq!(candidates[at].folder, FOLDER);
    assert_eq!(session.conversation, CONVERSATION);
    assert_eq!(session.host_session, None);
    assert!(stale.is_empty());
    // The Codex CLI App stays Watched with the Codex app's reason.
    let codex = candidates
        .iter()
        .find(|one| one.folder == "acc-codex")
        .unwrap();
    let peer = codex.peer().unwrap();
    assert!(!peer.attests());
    assert_eq!(
        peer.not_offered().as_deref(),
        Some("Codex can't yet tell which thread is calling")
    );
    assert!(matches!(
        peer.attest(&codex.place(), &chain),
        PeerVerdict::Unattested { .. }
    ));
    // A Code tab's entry in the same folder is never the CLI App's.
    registry_entry(&config, 4242, start, "claude-desktop");
    assert!(super::attest::decide(&candidates, &chain).0.is_err());
}

/// The live proof's shape on the fake harness: a terminal session's own
/// chain is refused when its registry entry is forged for a process that
/// isn't Claude Code, then (with that check set aside, tested on its own)
/// attested through its CLI App: it reads its pool message and sends one,
/// as the same kind of session a Code tab's is; a reused pid and two Apps
/// claiming it are refused.
#[cfg(target_os = "macos")]
#[test]
fn a_terminal_sessions_own_chain_reads_and_sends_pool_messages_through_its_cli_app() {
    use juggler_core::storage::{NewMessage, RecipientState};
    let dir = tempfile::tempdir().unwrap();
    let state = tools_state(dir.path());
    let config = dir.path().join("term");
    let me = std::process::id();
    let table = juggler_proc_list::list().unwrap();
    let parent = table.iter().find(|p| p.pid == me).unwrap().ppid;
    let start = i64::try_from(table.iter().find(|p| p.pid == parent).unwrap().start_secs).unwrap();
    registry_entry(&config, parent, start, "cli");
    let pool = {
        let storage = state.storage.lock().unwrap();
        crate::test_support::cli_app(&storage, FOLDER, "Terminal", config.clone());
        let pool = team(&storage, dir.path());
        let repo = storage.messages();
        repo.create_thread("t-1", &pool, "s", "session:s-cli")
            .unwrap();
        repo.insert_message(&NewMessage {
            id: "m-1",
            thread_id: "t-1",
            pool_id: &pool,
            sender_ref: "session:s-cli",
            sender_kind: "agent",
            sender_name: "Planner",
            kind: "note",
            subject: "s",
            body: "the review is done",
            body_sha256: "m-1",
            hop: 1,
            reply_to: None,
            to_all: false,
            redacted: 0,
            recipients: &[(
                format!("conversation:{FOLDER}/{CONVERSATION}"),
                "Terminal".into(),
                RecipientState::Unread,
            )],
        })
        .unwrap();
        pool
    };
    let peer = juggler_platform::local_ipc::Peer {
        pid: Some(me),
        pid_version: juggler_proc_list::pid_version(me),
        accepted: std::time::SystemTime::now(),
    };
    // D-198: the entry above names this test's runner, which isn't
    // Anthropic's signed Claude Code: a forger, refused.
    let forged = super::attest::attest(&state, peer).unwrap_err();
    assert!(forged.contains("Claude Code"), "{forged}");
    super::attest::ACCEPT_ANY_TOOL.with(|accept| accept.set(true));
    let caller = super::attest::attest(&state, peer).unwrap();
    let id = attested_id(FOLDER, CONVERSATION);
    assert_eq!(caller.session, id);
    assert!(!id.as_str().contains("desktop"), "one session kind");
    assert_eq!(caller.tool_pid, parent);
    assert!(!caller.can_wake, "a terminal member reads on its next turn");
    let call = |line: &str| super::calls::handle_line_from(&state, line, Some(peer));
    let whoami = call(r#"{"v":1,"token":"","call":"whoami"}"#);
    let result = whoami.result.expect("whoami");
    assert_eq!(result["pool"]["id"], pool.as_str());
    assert_eq!(result["session_id"], id.as_str());
    let inbox = call(r#"{"v":1,"token":"","call":"read_inbox","inbox":{}}"#);
    let inbox = serde_json::to_string(&inbox.result.expect("read_inbox")).unwrap();
    assert!(inbox.contains("m-1"), "{inbox}");
    let sent = call(
        r#"{"v":1,"token":"","call":"send_message","send":{"to":"pool","body":"On it from my terminal."}}"#,
    );
    assert!(sent.result.is_some(), "{sent:?}");
    let posted = state
        .storage
        .lock()
        .unwrap()
        .messages()
        .search(&pool, "terminal", 10)
        .unwrap_or_default();
    assert_eq!(
        posted.first().map(|message| message.sender_ref.as_str()),
        Some(format!("conversation:{FOLDER}/{CONVERSATION}").as_str()),
        "the pool holds the terminal's message, from its conversation"
    );
    // Two Apps claiming the session: refused, never a guess.
    let config2 = dir.path().join("term2");
    std::fs::create_dir_all(config2.join("sessions")).unwrap();
    std::fs::copy(
        config.join(format!("sessions/{parent}.json")),
        config2.join(format!("sessions/{parent}.json")),
    )
    .unwrap();
    crate::test_support::cli_app(
        &state.storage.lock().unwrap(),
        "acc-term2",
        "Other",
        config2.clone(),
    );
    let two = super::attest::attest(&state, peer).unwrap_err();
    assert_eq!(two, "more than one app claims this session");
    std::fs::remove_dir_all(&config2).unwrap();
    // The pid reused since: refused, and what was kept goes.
    registry_entry(&config, parent, start - 3600, "cli");
    let refused = call(r#"{"v":1,"token":"","call":"whoami"}"#);
    assert_eq!(refused.refused, Some(Refusal::Unattested));
    assert!(state.storage.lock().unwrap().attested().get(&id).is_none());
}
