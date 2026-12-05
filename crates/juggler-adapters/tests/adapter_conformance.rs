//! AJ-E1521: the conformance kit (`conformance/mod.rs`) run for every
//! adapter. A new adapter adds a [`Subject`] here and one
//! `conformance!` line; it may not merge until its module passes.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use juggler_adapter::ToolQuota;
mod conformance;
mod grok_fixture;
mod hermes_fixture;
mod kimi_fixture;
mod muse_fixture;
mod opencode_fixture;
mod subagent_fixture;
mod zcode_fixture;

use std::path::{Path, PathBuf};

use conformance::{Sandbox, Subject, UsageSubject};
use juggler_adapter::HarnessAdapter;
use juggler_adapters::{
    ClaudeCodeAdapter, CodexAdapter, FakeHarnessAdapter, GrokBuildAdapter, HermesAdapter,
    KimiCodeAdapter, MuseAdapter, OpenCodeAdapter, ZCodeAdapter,
};
use juggler_core::quota::{UsageEvent, UsageSource};
use opencode_fixture::Line;

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn jsonl_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(jsonl_files(&path));
        } else if path.extension().is_some_and(|ext| ext == "jsonl") {
            out.push(path);
        }
    }
    out.sort();
    out
}

// ---------------------------------------------------------------------------
// Claude Code

struct Claude;

impl Subject for Claude {
    fn task_list_call(&self) -> Option<(&'static str, serde_json::Value)> {
        Some((
            "TodoWrite",
            serde_json::json!({"todos": [
                {"content": "a", "status": "completed"},
                {"content": "b", "status": "pending"},
            ]}),
        ))
    }

    fn switchable(&self) -> bool {
        true
    }

    fn adapter(&self, sandbox: &Sandbox) -> Box<dyn HarnessAdapter> {
        Box::new(ClaudeCodeAdapter::with_bin(
            sandbox.stub("claude", "2.1.80 (Claude Code)"),
        ))
    }

    fn write_session(&self, state_dir: &Path, cwd: &Path, n: u32) -> String {
        let id = format!("0b1c2d3e-0000-4000-8000-00000000000{n}");
        let line = serde_json::json!({
            "type": "user",
            "sessionId": id,
            "cwd": cwd,
            "uuid": format!("u-{n}"),
            "timestamp": "2026-10-21T10:00:00.000Z",
            "message": {"role": "user", "content": "hello"},
        });
        write(
            &state_dir.join(format!("projects/-kit-project/{id}.jsonl")),
            &format!("{line}\n"),
        );
        id
    }

    fn seed_source(&self, sandbox: &Sandbox, canary: &str) -> Option<PathBuf> {
        let source = sandbox.home.join(".claude-work");
        write(&source.join("settings.json"), r#"{"model":"opus"}"#);
        write(
            &source.join(".credentials.json"),
            &format!(
                r#"{{"claudeAiOauth":{{"accessToken":"{canary}","refreshToken":"{canary}","expiresAt":4102444800000}}}}"#
            ),
        );
        self.write_session(&source, &sandbox.project, 1);
        Some(source)
    }

    fn credential_files(&self) -> &'static [&'static str] {
        &[".credentials.json"]
    }

    fn write_subagents(&self, state_dir: &Path, cwd: &Path) -> Option<(PathBuf, String)> {
        Some(subagent_fixture::claude(state_dir, cwd))
    }

    /// What Claude Code writes when a turn stops at a limit (key paths
    /// and types as it writes them; every value invented), then a reply.
    fn limit_tails(&self) -> Option<(String, String)> {
        let hit = serde_json::json!({
            "type": "assistant", "isSidechain": false, "uuid": "u-hit",
            "timestamp": "2026-10-21T10:00:00.000Z",
            "message": {"model": "<synthetic>", "role": "assistant",
                "content": [{"type": "text", "text": "kit"}]},
            "error": "rate_limit", "isApiErrorMessage": true,
            "quotaLimits": {"status": "rejected", "rateLimitType": "five_hour",
                "resetsAt": 1_793_000_000},
        });
        let reply = serde_json::json!({
            "type": "assistant", "isSidechain": false, "uuid": "u-reply",
            "timestamp": "2026-10-21T15:00:00.000Z",
            "message": {"model": "claude-kit", "role": "assistant",
                "content": [{"type": "text", "text": "kit"}]},
        });
        Some((format!("{hit}\n"), format!("{hit}\n{reply}\n")))
    }

    fn session_record(&self, state_dir: &Path, id: &str) -> Option<PathBuf> {
        subagent_fixture::find(state_dir, &format!("{id}.jsonl"))
    }

    fn usage(&self) -> Option<&dyn UsageSubject> {
        Some(&ClaudeUsage)
    }

    fn sandboxed_default(&self) -> bool {
        false // its default folder is the real ~/.claude; never touched here
    }

    /// Claude Code 2.1.302: "When using --print, --output-format=stream-json
    /// requires --verbose" (the lab of 2026-10-25).
    fn flag_rules(&self) -> &'static [(&'static str, &'static str)] {
        &[("stream-json", "--verbose")]
    }

    /// Claude Code keeps the trust answer in `.claude.json`.
    fn trust(&self, state_dir: &Path, cwd: &Path) {
        let projects =
            serde_json::json!({ cwd.to_string_lossy(): {"hasTrustDialogAccepted": true} });
        write(
            &state_dir.join(".claude.json"),
            &serde_json::json!({ "projects": projects }).to_string(),
        );
    }
}

struct ClaudeUsage;

impl UsageSubject for ClaudeUsage {
    fn seed(&self, state_dir: &Path) {
        let assistant = |uuid: &str, model: &str, input: u64| {
            serde_json::json!({
                "type": "assistant",
                "sessionId": "0b1c2d3e-0000-4000-8000-000000000001",
                "uuid": uuid,
                "timestamp": "2026-10-21T10:00:05.000Z",
                "message": {"model": model, "usage": {
                    "input_tokens": input, "output_tokens": 20,
                    "cache_read_input_tokens": 5, "cache_creation_input_tokens": 1}},
            })
            .to_string()
        };
        // A resumed file repeats history: one message appears twice.
        let lines = [
            assistant("m-1", "claude-opus-5-5", 100),
            assistant("m-2", "claude-sonnet-5-5", 200),
            assistant("m-1", "claude-opus-5-5", 100),
        ];
        write(
            &state_dir.join("projects/-kit-project/usage.jsonl"),
            &(lines.join("\n") + "\n"),
        );
    }

    fn read(&self, account: &str, state_dir: &Path) -> Vec<UsageEvent> {
        jsonl_files(&state_dir.join("projects"))
            .iter()
            .flat_map(|path| juggler_adapters::tail_transcript(path, account, 0).events)
            .collect()
    }

    fn source(&self) -> UsageSource {
        UsageSource::Transcript
    }

    fn distinct_messages(&self) -> usize {
        2
    }
}

// ---------------------------------------------------------------------------
// Codex

struct Codex;

fn codex_rollout(state_dir: &Path, n: u32, lines: &[serde_json::Value]) -> String {
    let id = format!("0199a2b3-0000-7000-8000-00000000000{n}");
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    write(
        &state_dir.join(format!(
            "sessions/2026/10/21/rollout-2026-10-21T10-00-0{n}-{id}.jsonl"
        )),
        &text,
    );
    id
}

impl Subject for Codex {
    fn task_list_call(&self) -> Option<(&'static str, serde_json::Value)> {
        Some((
            "update_plan",
            serde_json::json!({"plan": [
                {"step": "a", "status": "completed"},
                {"step": "b", "status": "pending"},
            ]}),
        ))
    }

    fn switchable(&self) -> bool {
        true
    }

    fn adapter(&self, sandbox: &Sandbox) -> Box<dyn HarnessAdapter> {
        Box::new(
            CodexAdapter::with_bin(sandbox.stub("codex", "codex-cli 0.163.0"))
                .with_home(&sandbox.home),
        )
    }

    fn write_session(&self, state_dir: &Path, cwd: &Path, n: u32) -> String {
        let id = format!("0199a2b3-0000-7000-8000-00000000000{n}");
        codex_rollout(
            state_dir,
            n,
            &[serde_json::json!({
                "timestamp": "2026-10-21T10:00:00.000Z",
                "type": "session_meta",
                "payload": {"id": id, "cwd": cwd, "originator": "codex_cli_rs"},
            })],
        )
    }

    fn seed_source(&self, sandbox: &Sandbox, canary: &str) -> Option<PathBuf> {
        let source = sandbox.home.join(".codex-work");
        write(&source.join("config.toml"), "model = \"gpt-6\"\n");
        write(
            &source.join("auth.json"),
            &format!(
                r#"{{"auth_mode":"chatgpt","tokens":{{"access_token":"{canary}","refresh_token":"{canary}","account_id":"acct-1"}}}}"#
            ),
        );
        write(&source.join("history.jsonl"), "{\"text\":\"hi\"}\n");
        self.write_session(&source, &sandbox.project, 1);
        Some(source)
    }

    fn credential_files(&self) -> &'static [&'static str] {
        &["auth.json"]
    }

    fn write_subagents(&self, state_dir: &Path, cwd: &Path) -> Option<(PathBuf, String)> {
        Some(subagent_fixture::codex(state_dir, cwd))
    }

    fn session_record(&self, state_dir: &Path, id: &str) -> Option<PathBuf> {
        subagent_fixture::find(state_dir, &format!("-{id}.jsonl"))
    }

    fn usage(&self) -> Option<&dyn UsageSubject> {
        Some(&CodexUsage)
    }

    fn sandboxed_default(&self) -> bool {
        true
    }
}

struct CodexUsage;

impl UsageSubject for CodexUsage {
    fn seed(&self, state_dir: &Path) {
        let record = |turn: &str, response: &str, input: u64| {
            serde_json::json!({
                "timestamp": "2026-10-21T10:00:05.000Z",
                "type": "token_usage_record",
                "payload": {
                    "thread_id": "0199a2b3-0000-7000-8000-000000000009",
                    "turn_id": turn, "response_id": response,
                    "usage": {"input_tokens": input, "output_tokens": 30,
                              "cached_input_tokens": 10, "reasoning_output_tokens": 4},
                },
            })
        };
        codex_rollout(
            state_dir,
            9,
            &[
                record("t1", "r1", 100),
                record("t2", "r2", 200),
                record("t1", "r1", 100),
            ],
        );
    }

    fn read(&self, account: &str, state_dir: &Path) -> Vec<UsageEvent> {
        jsonl_files(&state_dir.join("sessions"))
            .iter()
            .flat_map(|path| {
                juggler_adapters::tail_rollout(path, account, 0, &Default::default()).events
            })
            .collect()
    }

    fn source(&self) -> UsageSource {
        UsageSource::Rollout
    }

    fn distinct_messages(&self) -> usize {
        2
    }
}

// ---------------------------------------------------------------------------
// The fake harness

struct Fake;

impl Subject for Fake {
    fn adapter(&self, sandbox: &Sandbox) -> Box<dyn HarnessAdapter> {
        Box::new(FakeHarnessAdapter::new(
            sandbox.stub("fake-harness", "fake-harness 0.1.0"),
        ))
    }

    fn write_session(&self, state_dir: &Path, cwd: &Path, n: u32) -> String {
        // What `fake-harness run` writes (src/bin/fake_harness.rs).
        let id = format!("sess-kit-{n}");
        let meta = serde_json::json!({
            "type": "session_meta", "id": id, "cwd": cwd, "prompt": "",
        });
        write(
            &state_dir.join(format!("transcripts/{id}.jsonl")),
            &format!("{meta}\n"),
        );
        id
    }

    fn seed_source(&self, _sandbox: &Sandbox, _canary: &str) -> Option<PathBuf> {
        None
    }

    fn credential_files(&self) -> &'static [&'static str] {
        &[]
    }

    fn usage(&self) -> Option<&dyn UsageSubject> {
        None
    }

    fn sandboxed_default(&self) -> bool {
        false
    }

    /// What `fake-harness run --limit-hit-ms` writes, then a reply.
    fn limit_tails(&self) -> Option<(String, String)> {
        let hit = r#"{"type":"limit","at_ms":1792000000000,"resets_at_ms":1792003600000}"#;
        let reply = r#"{"type":"assistant","turn":3,"usage":{"input_tokens":1,"output_tokens":1}}"#;
        Some((format!("{hit}\n"), format!("{hit}\n{reply}\n")))
    }
}

// ---------------------------------------------------------------------------
// OpenCode (AJ-E1602), once per line: the database differs.

struct OpenCode(Line);

fn opencode_db(state_dir: &Path) -> PathBuf {
    // A managed account keeps it under data/; the default folder is the
    // data folder itself.
    let managed = state_dir.join("data/opencode");
    if managed.is_dir() {
        managed.join("opencode.db")
    } else {
        state_dir.join("opencode.db")
    }
}

impl Subject for OpenCode {
    fn task_list_call(&self) -> Option<(&'static str, serde_json::Value)> {
        Some((
            "todowrite",
            serde_json::json!({"todos": [
                {"content": "a", "status": "completed"},
                {"content": "b", "status": "pending"},
            ]}),
        ))
    }

    fn adapter(&self, sandbox: &Sandbox) -> Box<dyn HarnessAdapter> {
        let version = match self.0 {
            Line::V1 => "1.19.3",
            Line::V2 => "2.1.2",
        };
        Box::new(
            OpenCodeAdapter::with_bin(sandbox.stub("opencode", version)).with_home(&sandbox.home),
        )
    }

    fn write_session(&self, state_dir: &Path, cwd: &Path, n: u32) -> String {
        let id = format!("ses_kit{n:04}");
        let conn = opencode_fixture::create(&opencode_db(state_dir), self.0);
        opencode_fixture::add_session(&conn, self.0, &id, cwd, None, opencode_fixture::now_ms());
        // A sub-agent's session in the same folder is never the one.
        opencode_fixture::add_session(
            &conn,
            self.0,
            &format!("ses_kit{n:04}_child"),
            cwd,
            Some(&id),
            opencode_fixture::now_ms(),
        );
        id
    }

    fn seed_source(&self, sandbox: &Sandbox, canary: &str) -> Option<PathBuf> {
        let source = sandbox.home.join(".local/share/opencode");
        write(
            &source.join("auth.json"),
            &opencode_fixture::auth_json(canary),
        );
        write(
            &source.join("mcp-auth.json"),
            &format!(r#"{{"github":{{"tokens":{{"accessToken":"{canary}"}}}}}}"#),
        );
        write(&source.join("log/2026-10-21.log"), "started\n");
        let conn = opencode_fixture::create(&source.join("opencode.db"), self.0);
        opencode_fixture::add_session(&conn, self.0, "ses_old", &sandbox.project, None, 1);
        opencode_fixture::add_sign_ins(&conn, canary, true);
        drop(conn);
        write(
            &sandbox.home.join(".config/opencode/opencode.json"),
            r#"{"$schema":"https://opencode.ai/config.json","theme":"system"}"#,
        );
        // A key written into a settings file is a sign-in too.
        write(
            &sandbox.home.join(".config/opencode/opencode.jsonc"),
            &format!(
                "{{\n  // mine\n  \"provider\": {{\"x\": {{\"options\": {{\"apiKey\": \"{canary}\"}}}}}}\n}}\n"
            ),
        );
        Some(source)
    }

    fn credential_files(&self) -> &'static [&'static str] {
        &["auth.json", "mcp-auth.json"]
    }

    fn write_subagents(&self, state_dir: &Path, cwd: &Path) -> Option<(PathBuf, String)> {
        Some(subagent_fixture::opencode(
            &opencode_db(state_dir),
            self.0,
            cwd,
        ))
    }

    fn session_record(&self, state_dir: &Path, id: &str) -> Option<PathBuf> {
        Some(juggler_adapters::opencode_store::session_ref(
            &opencode_db(state_dir),
            id,
        ))
    }

    /// `write_session` adds a sub-agent's session beside it.
    fn session_subagents(&self) -> usize {
        1
    }

    fn usage(&self) -> Option<&dyn UsageSubject> {
        match self.0 {
            Line::V1 => Some(&OpenCodeUsage(Line::V1)),
            Line::V2 => Some(&OpenCodeUsage(Line::V2)),
        }
    }

    fn sandboxed_default(&self) -> bool {
        true
    }
}

struct OpenCodeUsage(Line);

impl UsageSubject for OpenCodeUsage {
    fn seed(&self, state_dir: &Path) {
        let conn = opencode_fixture::create(&opencode_db(state_dir), self.0);
        let at = 1_792_580_400_000; // 2026-10-21
        opencode_fixture::add_session(&conn, self.0, "ses_use", Path::new("/w"), None, at);
        opencode_fixture::add_user(&conn, self.0, "msg_u1", "ses_use", at);
        for (id, model, input, completed) in [
            ("msg_a1", "claude-sonnet-5-5", 1000, true),
            ("msg_a2", "kimi-k3", 400, true),
            // Still running: its counts may grow, so it isn't read yet.
            ("msg_a3", "kimi-k3", 50, false),
        ] {
            opencode_fixture::add_assistant(
                &conn,
                self.0,
                &opencode_fixture::Assistant {
                    id,
                    session: "ses_use",
                    created_ms: at + 10,
                    provider: "opencode-go",
                    model,
                    input,
                    output: 120,
                    cache_read: 30,
                    cost: 0.012,
                    completed,
                },
            );
        }
    }

    /// What the usage pipeline runs: the adapter's store read.
    fn read(&self, account: &str, state_dir: &Path) -> Vec<UsageEvent> {
        let adapter = OpenCodeAdapter::new();
        let mut record = conformance::account(&adapter, state_dir);
        record.id = juggler_core::model::AccountId::new(account);
        adapter
            .usage_since(&record, 0)
            .expect("OpenCode reads its usage from its store")
            .unwrap()
    }

    fn source(&self) -> UsageSource {
        UsageSource::Sqlite
    }

    fn distinct_messages(&self) -> usize {
        2
    }
}

// Kimi Code (AJ-E1603): exact tokens from each session's event log
// (`wire.jsonl`); its plan's quota stays unread (the maintainer's ruling).

struct Kimi;

impl Subject for Kimi {
    fn adapter(&self, sandbox: &Sandbox) -> Box<dyn HarnessAdapter> {
        Box::new(KimiCodeAdapter::with_bin(sandbox.stub("kimi", "2.3.0")).with_home(&sandbox.home))
    }

    fn write_session(&self, state_dir: &Path, cwd: &Path, n: u32) -> String {
        let id = format!("kit-kimi-session-{n}");
        let state = kimi_fixture::add_session(state_dir, &id, cwd, "kit session");
        // AJ-E1617: its event log opens with its version, as Kimi Code
        // writes it (check 16 reads its turns: none yet).
        kimi_fixture::append_wire(&state, "main", &[kimi_fixture::WIRE_META.to_owned()]);
        id
    }

    fn seed_source(&self, sandbox: &Sandbox, canary: &str) -> Option<PathBuf> {
        let source = sandbox.home.join(".kimi-code");
        kimi_fixture::settings(&source, canary);
        kimi_fixture::sign_in_membership(&source, canary);
        write(
            &source.join("credentials/mcp/files.json"),
            &format!(r#"{{"token":"{canary}"}}"#),
        );
        kimi_fixture::add_session(&source, "ses-old", &sandbox.project, "old");
        Some(source)
    }

    fn credential_files(&self) -> &'static [&'static str] {
        &["credentials/kimi-code.json", "server.token"]
    }

    fn write_subagents(&self, state_dir: &Path, cwd: &Path) -> Option<(PathBuf, String)> {
        Some(subagent_fixture::kimi(state_dir, cwd))
    }

    fn session_record(&self, state_dir: &Path, id: &str) -> Option<PathBuf> {
        subagent_fixture::find(state_dir, &format!("/{id}/state.json"))
    }

    fn usage(&self) -> Option<&dyn UsageSubject> {
        Some(&KimiUsage)
    }

    fn sandboxed_default(&self) -> bool {
        true
    }

    /// AJ-E1603 R3: a turn that failed at the 5-hour limit, as Kimi Code
    /// writes it in the event log (every value invented), then a turn
    /// that completed.
    fn limit_tails(&self) -> Option<(String, String)> {
        let hit = kimi_fixture::record(
            "turn.ended",
            1_792_580_460_000,
            serde_json::json!({
                "agentId": "main", "turnId": 1, "reason": "failed",
                "error": {"code": "provider.api_error",
                    "message": "You've reached your 5-hour usage limit. kit",
                    "name": "APIProviderQuotaExhaustedError",
                    "details": {"statusCode": 429}, "retryable": false},
            }),
        );
        let done = kimi_fixture::record(
            "turn.ended",
            1_792_580_500_000,
            serde_json::json!({"agentId": "main", "turnId": 2, "reason": "completed"}),
        );
        let meta = kimi_fixture::WIRE_META;
        Some((
            format!("{meta}\n{hit}\n"),
            format!("{meta}\n{hit}\n{done}\n"),
        ))
    }
}

struct KimiUsage;

impl UsageSubject for KimiUsage {
    fn seed(&self, state_dir: &Path) {
        let at = 1_792_580_400_000; // 2026-10-21
        let first = kimi_fixture::add_session(state_dir, "ses-use", Path::new("/w"), "use");
        kimi_fixture::append_wire(
            &first,
            "main",
            &[
                kimi_fixture::WIRE_META.to_owned(),
                kimi_fixture::usage_line("kimi-k3", at + 10, 1000, 120, 30),
                kimi_fixture::usage_line("kimi-k3", at + 20, 400, 80, 0),
            ],
        );
        // A fork's copy carries the first call again: one message, twice.
        let fork = kimi_fixture::add_session(state_dir, "ses-fork", Path::new("/w"), "fork");
        kimi_fixture::append_wire(
            &fork,
            "main",
            &[
                kimi_fixture::WIRE_META.to_owned(),
                kimi_fixture::usage_line("kimi-k3", at + 10, 1000, 120, 30),
            ],
        );
    }

    /// What the usage pipeline runs: the adapter's store read.
    fn read(&self, account: &str, state_dir: &Path) -> Vec<UsageEvent> {
        let adapter = KimiCodeAdapter::new();
        let mut record = conformance::account(&adapter, state_dir);
        record.id = juggler_core::model::AccountId::new(account);
        adapter
            .usage_since(&record, 0)
            .expect("Kimi Code reads its usage from its event logs")
            .unwrap()
    }

    fn source(&self) -> UsageSource {
        UsageSource::Transcript
    }

    fn distinct_messages(&self) -> usize {
        2
    }
}

// Grok Build (AJ-E1604): no usage reader yet (`signals.json`'s fields
// aren't documented), so it must claim none.

struct Grok;

impl Subject for Grok {
    fn adapter(&self, sandbox: &Sandbox) -> Box<dyn HarnessAdapter> {
        Box::new(
            GrokBuildAdapter::with_bin(sandbox.stub("grok", "grok 1.0.45"))
                .with_home(&sandbox.home),
        )
    }

    fn write_session(&self, state_dir: &Path, cwd: &Path, n: u32) -> String {
        let id = format!("0199aa00-0000-7000-8000-00000000000{n}");
        grok_fixture::add_session(state_dir, &id, cwd, "kit session");
        id
    }

    fn seed_source(&self, sandbox: &Sandbox, canary: &str) -> Option<PathBuf> {
        let source = sandbox.home.join(".grok");
        grok_fixture::settings(&source, canary);
        grok_fixture::sign_in(&source, canary);
        grok_fixture::add_session(&source, "ses-old", &sandbox.project, "old");
        Some(source)
    }

    fn credential_files(&self) -> &'static [&'static str] {
        &["auth.json", "mcp_credentials.json"]
    }

    fn write_subagents(&self, state_dir: &Path, cwd: &Path) -> Option<(PathBuf, String)> {
        Some(subagent_fixture::grok(state_dir, cwd))
    }

    fn session_record(&self, state_dir: &Path, id: &str) -> Option<PathBuf> {
        subagent_fixture::find(state_dir, &format!("/{id}/summary.json"))
    }

    fn usage(&self) -> Option<&dyn UsageSubject> {
        None
    }

    fn sandboxed_default(&self) -> bool {
        true
    }
}

// ZCode (AJ-E1605): its engine run on its app's own runtime and driven
// over its app-server (round 3: no terminal UI ships), sessions and usage from
// the App's own store (`<tree>/cli/db/db.sqlite`); a tree brought in is
// `~/.zcode` where it is, or a copy without its sign-in or store.

struct ZCode;

impl Subject for ZCode {
    fn task_list_call(&self) -> Option<(&'static str, serde_json::Value)> {
        Some((
            "TodoWrite",
            serde_json::json!({"todos": [
                {"content": "a", "status": "completed"},
                {"content": "b", "status": "pending"},
            ]}),
        ))
    }

    fn adapter(&self, sandbox: &Sandbox) -> Box<dyn HarnessAdapter> {
        let engine = zcode_fixture::app(&sandbox.bin.join("Applications"), "dev.zcode.app");
        Box::new(
            ZCodeAdapter::with_engine(engine)
                .with_runtime(sandbox.stub("ZCode", "0.16.9"))
                .with_home(&sandbox.home),
        )
    }

    fn write_session(&self, state_dir: &Path, cwd: &Path, n: u32) -> String {
        let id = format!("sess_kit{n:04}");
        // A sub-agent's session in the same folder is never the one.
        zcode_fixture::add_session(state_dir, &id, cwd);
        id
    }

    fn seed_source(&self, sandbox: &Sandbox, canary: &str) -> Option<PathBuf> {
        let source = sandbox.home.join(".zcode");
        zcode_fixture::settings(&source);
        zcode_fixture::sign_in(&source, canary);
        zcode_fixture::add_session(&source, "sess_old", &sandbox.project);
        Some(source)
    }

    fn credential_files(&self) -> &'static [&'static str] {
        &["v2/credentials.json"]
    }

    fn session_record(&self, state_dir: &Path, id: &str) -> Option<PathBuf> {
        Some(juggler_adapters::zcode_sessions::session_ref(
            &zcode_fixture::db(state_dir),
            id,
        ))
    }

    fn usage(&self) -> Option<&dyn UsageSubject> {
        Some(&ZCodeUsage)
    }

    fn sandboxed_default(&self) -> bool {
        true
    }

    /// AJ-E1605 R3: a session whose last call Z.ai refused at the 5-hour
    /// limit, and one that was answered after such a refusal (every value
    /// made up; the message's shape as measured).
    fn limit_records(&self, state_dir: &Path, cwd: &Path) -> Option<(PathBuf, PathBuf)> {
        zcode_fixture::add_session(state_dir, "sess_hit", cwd);
        zcode_fixture::add_session(state_dir, "sess_on", cwd);
        let conn = zcode_fixture::create(state_dir);
        // 2026-10-21 10:00 UTC; the reset 18:30 UTC+8 is 10:30 UTC.
        let at = 1_792_576_800_000;
        let message = zcode_fixture::five_hour("2026-10-21 18:30:00");
        zcode_fixture::refused(&conn, "mu_hit", "sess_hit", at, "rate_limited", &message);
        zcode_fixture::refused(&conn, "mu_was", "sess_on", at, "rate_limited", &message);
        zcode_fixture::answered(&conn, "mu_on", "sess_on", at + 60_000);
        let db = zcode_fixture::db(state_dir);
        Some((
            juggler_adapters::zcode_sessions::session_ref(&db, "sess_hit"),
            juggler_adapters::zcode_sessions::session_ref(&db, "sess_on"),
        ))
    }
}

struct ZCodeUsage;

impl UsageSubject for ZCodeUsage {
    fn seed(&self, state_dir: &Path) {
        let conn = zcode_fixture::create(state_dir);
        let at = 1_792_580_400_000; // 2026-10-21
        zcode_fixture::usage(&conn, "mu_1", "GLM-5.3", "completed", at + 10, 1000);
        zcode_fixture::usage(&conn, "mu_2", "GLM-5.3-Flash", "completed", at + 20, 400);
        // Still streaming: its counts may grow, so it isn't read yet.
        zcode_fixture::usage(&conn, "mu_3", "GLM-5.3", "streaming", at + 30, 50);
    }

    /// What the usage pipeline runs: the adapter's store read.
    fn read(&self, account: &str, state_dir: &Path) -> Vec<UsageEvent> {
        let adapter = ZCodeAdapter::new();
        let mut record = conformance::account(&adapter, state_dir);
        record.id = juggler_core::model::AccountId::new(account);
        adapter
            .usage_since(&record, 0)
            .expect("ZCode reads its usage from its store")
            .unwrap()
    }

    fn source(&self) -> UsageSource {
        UsageSource::Sqlite
    }

    fn distinct_messages(&self) -> usize {
        2
    }
}

// Muse Code (AJ-E1608): Meta's `muse`, each account a home of its own,
// sessions from Muse's own index, driven over `muse serve`. Its
// subscription sign-in is one per Mac (the Keychain), so an account other
// than the user's own runs on its own API key from its Launch settings;
// no copy is offered (the sign-in can't move), only the user's own setup
// where it is.

struct Muse;

impl Subject for Muse {
    fn adapter(&self, sandbox: &Sandbox) -> Box<dyn HarnessAdapter> {
        Box::new(
            MuseAdapter::with_bin(sandbox.stub("muse", "Muse Code 1.4.13 (1.4.13-R6996.1)"))
                .with_home(&sandbox.home),
        )
    }

    fn write_session(&self, state_dir: &Path, cwd: &Path, n: u32) -> String {
        let id = format!("01a1d5e2-0000-7000-8000-00000000000{n}");
        muse_fixture::add_session(state_dir, &id, cwd, "kit session");
        id
    }

    fn seed_source(&self, _sandbox: &Sandbox, _canary: &str) -> Option<PathBuf> {
        None
    }

    fn credential_files(&self) -> &'static [&'static str] {
        &["auth.json"]
    }

    fn session_record(&self, state_dir: &Path, id: &str) -> Option<PathBuf> {
        Some(juggler_adapters::muse_sessions::session_ref(
            &muse_fixture::index(state_dir),
            id,
        ))
    }

    fn usage(&self) -> Option<&dyn UsageSubject> {
        None
    }

    fn sandboxed_default(&self) -> bool {
        true
    }

    fn launch_env(&self) -> std::collections::BTreeMap<String, String> {
        [(
            juggler_adapters::muse::ENV_API_KEY.to_owned(),
            "kit-made-up-meta-key".to_owned(),
        )]
        .into()
    }
}

// Hermes Agent (AJ-E1607): Nous Research's `hermes`, each account a
// HERMES_HOME of its own with its own gateway lock folder and the guard
// that keeps it away from Codex's and Claude's homes; sessions from its
// `state.db`. Its sign-ins (`auth.json`, keys in `.env`) never move in a
// copy.

struct Hermes;

impl Subject for Hermes {
    fn adapter(&self, sandbox: &Sandbox) -> Box<dyn HarnessAdapter> {
        let bin = sandbox.bin.join("hermes");
        hermes_fixture::stub(&bin);
        Box::new(
            HermesAdapter::with_bin(bin)
                .with_home(&sandbox.home)
                .with_system_policy(sandbox.home.join("no-etc-hermes")),
        )
    }

    fn write_session(&self, state_dir: &Path, cwd: &Path, n: u32) -> String {
        let id = format!("20261113_kit{n}");
        hermes_fixture::add_session(state_dir, &id, cwd, "kit session");
        id
    }

    fn seed_source(&self, sandbox: &Sandbox, canary: &str) -> Option<PathBuf> {
        let home = sandbox.home.join(".hermes");
        hermes_fixture::settings(&home);
        hermes_fixture::sign_in(&home, canary);
        Some(home)
    }

    fn credential_files(&self) -> &'static [&'static str] {
        &["auth.json", ".env"]
    }

    /// AJ-E1619: Hermes' `todo_list` call, replacing the list.
    fn task_list_call(&self) -> Option<(&'static str, serde_json::Value)> {
        Some((
            "todo_list",
            serde_json::json!({"todos": [
                {"id": "1", "content": "a", "status": "completed"},
                {"id": "2", "content": "b", "status": "pending"},
            ]}),
        ))
    }

    fn session_record(&self, state_dir: &Path, id: &str) -> Option<PathBuf> {
        Some(juggler_adapters::hermes_sessions::session_ref(
            &hermes_fixture::store(state_dir),
            id,
        ))
    }

    fn usage(&self) -> Option<&dyn UsageSubject> {
        None
    }

    fn sandboxed_default(&self) -> bool {
        true
    }
}

conformance!(claude_code, Claude);
conformance!(hermes_agent, Hermes);
conformance!(muse_code, Muse);
conformance!(grok_build, Grok);
conformance!(kimi_code, Kimi);
conformance!(opencode_v1, OpenCode(Line::V1));
conformance!(opencode_v2, OpenCode(Line::V2));
conformance!(codex, Codex);
conformance!(zcode, ZCode);
conformance!(fake, Fake);
