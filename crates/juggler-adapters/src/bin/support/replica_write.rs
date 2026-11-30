//! `fake-harness write` — a live session for the replica (AJ-E1531).
//!
//! Copied into a replica HOME under the names the app's process reader
//! knows (`claude`, `codex`), it appends real-shaped lines to one
//! transcript while a walk runs, so the app sees a live session started
//! outside it:
//!
//! ```text
//! fake-harness write --format claude|codex --file PATH --cwd DIR
//!                    --session-id ID [--every-ms MS] [--used FIVE WEEK]
//!                    [--idle]
//! ```
//!
//! `--idle` runs without writing: a resumed session left waiting, whose
//! conversation only its `--resume` id names (nothing newer is written).
//!
//! `--work` (AJ-E805 R3a, 0.5.3; `claude` only) writes each turn as a
//! working Claude Code 2.1.3xx session does: a tool step's lines (its
//! data-flow record, an attachment, the assistant's tool call with its
//! usage, the tool's result, the request's blob and record), the thinking
//! and the reply every third turn, a large attachment every fifth: about
//! 7.5 lines and 22 KB a turn, 110 lines and 330 KB a minute at the 4 s
//! cadence, as a real session measured in the lab (`docs/qa/evidence/
//! AJ-E805/idle-0.5.3.md`). Every 90 s it runs a short child process, as
//! a tool call runs one. The default turn (two short lines) is the
//! replica's walks' as before.
//!
//! `--subagents N` (AJ-E805 R3, 0.5.4; with `--work`) runs subagents as a
//! working Claude Code 2.1.3xx session does, its files beside the
//! session's transcript (`<id>/subagents/agent-<agent>.meta.json` and
//! `.jsonl`): N finished ones from before this run (each with its start,
//! its answer and a 40 KB transcript), then a background one started every
//! fifth turn, writing a tool step into its own transcript every turn, and
//! ended by a `<task-notification>` in the session's after 15 turns (one
//! minute at the 4 s cadence): two or three run at any time. A real
//! session that works with subagents on the reference Mac keeps hundreds
//! of finished ones beside it (`docs/qa/evidence/AJ-E805/idle-0.5.4.md`).
//!
//! `claude` writes Claude Code's `projects/<cwd>/<id>.jsonl` lines (user
//! and assistant turns, with `message.usage`); `codex` writes a rollout
//! (`session_meta`, then `turn_context`, `token_usage_record` and
//! `token_count` with `rate_limits`, from `--used`). The content is
//! placeholder text, never real. It exits when whoever started it goes
//! away, so a walk never leaves one behind.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

struct WriteOptions {
    format: String,
    file: PathBuf,
    cwd: String,
    session_id: String,
    every_ms: u64,
    used: (f64, f64),
    /// The first thing the user asks (a fresh session's title).
    ask: Option<String>,
    /// Running, writing nothing.
    idle: bool,
    /// Each turn as a working session writes it (`--work`).
    work: bool,
    /// Finished subagents to start with, and run more (`--subagents`).
    subagents: Option<u64>,
    /// When this run started (epoch s): a resumed thread's new responses
    /// get ids of their own.
    started: u64,
}

fn parse(args: &[String]) -> Result<WriteOptions, String> {
    let mut opts = WriteOptions {
        format: String::new(),
        file: PathBuf::new(),
        cwd: String::new(),
        session_id: String::new(),
        every_ms: 4000,
        used: (0.0, 0.0),
        ask: None,
        idle: false,
        work: false,
        subagents: None,
        started: now_secs(),
    };
    let mut i = 0;
    while i < args.len() {
        let value = |at: usize| {
            args.get(at)
                .cloned()
                .ok_or_else(|| format!("missing value for {}", args[i]))
        };
        if args[i] == "--idle" {
            opts.idle = true;
            i += 1;
            continue;
        }
        if args[i] == "--work" {
            opts.work = true;
            i += 1;
            continue;
        }
        match args[i].as_str() {
            "--format" => opts.format = value(i + 1)?,
            "--file" => opts.file = PathBuf::from(value(i + 1)?),
            "--cwd" => opts.cwd = value(i + 1)?,
            "--session-id" => opts.session_id = value(i + 1)?,
            "--ask" => opts.ask = Some(value(i + 1)?),
            "--subagents" => {
                opts.subagents = Some(
                    value(i + 1)?
                        .parse()
                        .map_err(|e| format!("--subagents: {e}"))?,
                );
            }
            "--every-ms" => {
                opts.every_ms = value(i + 1)?
                    .parse()
                    .map_err(|e| format!("--every-ms: {e}"))?;
            }
            "--used" => {
                let five = value(i + 1)?.parse().map_err(|e| format!("--used: {e}"))?;
                let week = value(i + 2)?.parse().map_err(|e| format!("--used: {e}"))?;
                opts.used = (five, week);
                i += 1;
            }
            other => return Err(format!("unknown option {other}")),
        }
        i += 2;
    }
    if !matches!(opts.format.as_str(), "claude" | "codex") {
        return Err("--format is claude or codex".into());
    }
    if opts.file.as_os_str().is_empty() || opts.session_id.is_empty() {
        return Err("--file and --session-id are required".into());
    }
    Ok(opts)
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// RFC 3339 in UTC with milliseconds, from epoch seconds (no date crate:
/// civil-from-days, Howard Hinnant's algorithm).
fn stamp(secs: u64) -> String {
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.000Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

fn claude_lines(
    opts: &WriteOptions,
    turn: u64,
    parent: &mut Option<String>,
) -> Vec<serde_json::Value> {
    let at = stamp(now_secs());
    let mut out = Vec::new();
    let ask = if turn == 0 { opts.ask.as_deref() } else { None };
    for (kind, text) in [
        ("user", ask.unwrap_or("Keep going (replica).")),
        ("assistant", "Done (replica)."),
    ] {
        let uuid = format!("{}-{turn}-{kind}", opts.session_id);
        let mut line = serde_json::json!({
            "parentUuid": parent, "isSidechain": false, "userType": "external",
            "cwd": opts.cwd, "sessionId": opts.session_id, "version": "2.1.296",
            "gitBranch": "main", "uuid": uuid, "timestamp": at, "type": kind,
        });
        line["message"] = if kind == "user" {
            serde_json::json!({"role": "user", "content": text})
        } else {
            serde_json::json!({
                "id": format!("msg_{turn}"), "type": "message", "role": "assistant",
                "model": "claude-opus-4-6", "content": [{"type": "text", "text": text}],
                "stop_reason": "end_turn",
                "usage": {"input_tokens": 1200 + turn * 7, "cache_creation_input_tokens": 0,
                          "cache_read_input_tokens": 8000, "output_tokens": 300, "service_tier": "standard"},
            })
        };
        *parent = Some(uuid);
        out.push(line);
    }
    out
}

/// What makes this run's ids its own: the session's id and when the run
/// started. Each id the vendor writes is unique (a response's
/// `message.id`, an agent's id); stand-ins started in the same second
/// shared theirs (AJ-E805 R3, 0.5.4), so the usage store took every one of
/// their responses for a copy shared between sessions.
fn run_tag(opts: &WriteOptions) -> String {
    let session: String = opts
        .session_id
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(12)
        .collect();
    format!("{session}{:x}", opts.started)
}

/// Placeholder words `bytes` long (never real content).
fn filler(bytes: usize) -> String {
    const WORDS: &str = "replica placeholder text for a working session's tool output ";
    WORDS.repeat(bytes / WORDS.len() + 1)[..bytes].to_owned()
}

/// `--work`: one turn's lines as a working Claude Code session writes
/// them (see the module's doc): sizes and kinds as measured, words
/// placeholder.
fn claude_work_lines(
    opts: &WriteOptions,
    turn: u64,
    parent: &mut Option<String>,
) -> Vec<serde_json::Value> {
    let at = stamp(now_secs());
    let base = |kind: &str, uuid: &str, parent: &Option<String>| {
        serde_json::json!({
            "parentUuid": parent, "isSidechain": false, "userType": "external",
            "cwd": opts.cwd, "sessionId": opts.session_id, "version": "2.1.330",
            "gitBranch": "main", "uuid": uuid, "timestamp": at, "type": kind,
            "entrypoint": "cli",
        })
    };
    let message = format!("msg_{}_{turn}", run_tag(opts));
    let request = format!("req_{}_{turn}", run_tag(opts));
    let usage = serde_json::json!({"input_tokens": 6 + turn % 5, "cache_creation_input_tokens": 900,
        "cache_read_input_tokens": 24_000 + turn * 40, "output_tokens": 180, "service_tier": "standard"});
    let assistant = |content: serde_json::Value| {
        serde_json::json!({"id": message, "type": "message", "role": "assistant",
            "model": "claude-opus-4-6", "content": [content], "stop_reason": "tool_use",
            "usage": usage})
    };
    let mut out = Vec::new();
    // One chained line (each names the one before as its parent).
    let mut next = |out: &mut Vec<serde_json::Value>,
                    kind: &str,
                    part: &str,
                    fill: &dyn Fn(&mut serde_json::Value)| {
        let uuid = format!("{}-{turn}-{part}", opts.session_id);
        let mut line = base(kind, &uuid, parent);
        fill(&mut line);
        *parent = Some(uuid);
        out.push(line);
    };
    if turn == 0
        && let Some(ask) = opts.ask.as_deref()
    {
        next(&mut out, "user", "ask", &|line| {
            line["message"] = serde_json::json!({"role": "user", "content": ask});
        });
    }
    out.push(
        serde_json::json!({"type": "data-flow-records", "sessionId": opts.session_id, "v": 1,
        "records": [{"kind": "tool", "at": at, "note": filler(60)}]}),
    );
    let big = turn % 5 == 4;
    next(&mut out, "attachment", "attachment", &|line| {
        line["attachment"] = serde_json::json!({"type": "environment", "content": filler(if big { 20_000 } else { 300 })});
    });
    if turn.is_multiple_of(3) {
        next(&mut out, "assistant", "thinking", &|line| {
            line["requestId"] = serde_json::json!(request);
            line["message"] = assistant(
                serde_json::json!({"type": "thinking", "thinking": filler(2_200), "signature": filler(200)}),
            );
        });
        next(&mut out, "assistant", "text", &|line| {
            line["requestId"] = serde_json::json!(request);
            line["message"] = assistant(serde_json::json!({"type": "text", "text": filler(1_200)}));
        });
    }
    let tool = format!("toolu_{}_{turn}", run_tag(opts));
    next(&mut out, "assistant", "tool", &|line| {
        line["requestId"] = serde_json::json!(request);
        line["message"] = assistant(
            serde_json::json!({"type": "tool_use", "id": tool, "name": "Bash",
            "input": {"command": "python3 -m unittest", "description": filler(1_800)}}),
        );
    });
    next(&mut out, "user", "result", &|line| {
        line["message"] = serde_json::json!({"role": "user", "content": [{"type": "tool_result",
            "tool_use_id": tool, "content": filler(5_000)}]});
        line["toolUseResult"] =
            serde_json::json!({"stdout": filler(4_500), "stderr": "", "interrupted": false});
    });
    out.push(
        serde_json::json!({"type": "api-request-blob", "sessionId": opts.session_id,
        "hash": format!("{:016x}", turn.wrapping_mul(0x9e37_79b9)),
        "message": {"role": "user", "content": [{"type": "tool_result", "content": filler(500)}]}}),
    );
    out.push(
        serde_json::json!({"type": "api-request", "sessionId": opts.session_id, "id": request,
        "timestamp": at, "version": "2.1.330", "querySource": "repl_main_thread",
        "params": {"model": "claude-opus-4-6", "max_tokens": 32_000}, "tail": filler(1_200)}),
    );
    out
}

/// How many turns a subagent of `--subagents` runs before it ends.
const AGENT_TURNS: u64 = 15;

/// A subagent's files' folder: `<id>/subagents/` beside the transcript.
fn agents_folder(opts: &WriteOptions) -> PathBuf {
    opts.file.with_extension("").join("subagents")
}

/// One tool step in a subagent's own transcript (placeholder words).
fn agent_step(opts: &WriteOptions, agent: &str, step: u64) -> String {
    let at = stamp(now_secs());
    let call = format!("toolu_{agent}_{step}");
    let base = |kind: &str, part: &str| {
        serde_json::json!({"parentUuid": null, "isSidechain": true, "userType": "external",
            "cwd": opts.cwd, "sessionId": opts.session_id, "version": "2.1.330", "agentId": agent,
            "uuid": format!("{agent}-{step}-{part}"), "timestamp": at, "type": kind})
    };
    let mut call_line = base("assistant", "tool");
    call_line["message"] = serde_json::json!({"id": format!("msg_{agent}_{step}"), "type": "message",
        "role": "assistant", "model": "claude-sonnet-4-6", "stop_reason": "tool_use",
        "content": [{"type": "tool_use", "id": call, "name": "Bash",
            "input": {"command": format!("python3 -m unittest -k step{step}")}}],
        "usage": {"input_tokens": 4, "cache_creation_input_tokens": 300,
            "cache_read_input_tokens": 9_000 + step * 20, "output_tokens": 90}});
    let mut result = base("user", "result");
    result["message"] = serde_json::json!({"role": "user",
        "content": [{"type": "tool_result", "tool_use_id": call, "content": filler(1_500)}]});
    result["toolUseResult"] =
        serde_json::json!({"stdout": filler(1_200), "stderr": "", "interrupted": false});
    format!("{call_line}\n{result}\n")
}

/// A subagent's first line (its prompt) and `steps` tool steps.
fn agent_transcript(opts: &WriteOptions, agent: &str, steps: u64) -> String {
    let mut first = serde_json::json!({"parentUuid": null, "isSidechain": true, "userType": "external",
        "cwd": opts.cwd, "sessionId": opts.session_id, "version": "2.1.330", "agentId": agent,
        "uuid": format!("{agent}-prompt"), "timestamp": stamp(now_secs()), "type": "user"});
    first["message"] = serde_json::json!({"role": "user", "content": format!("Replica task {agent}: {}", filler(400))});
    let mut out = format!("{first}\n");
    for step in 0..steps {
        out.push_str(&agent_step(opts, agent, step));
    }
    out
}

/// The session's lines that start `agent` in the background (its Agent
/// call and the answer that names it).
fn agent_start_lines(opts: &WriteOptions, agent: &str) -> Vec<serde_json::Value> {
    let at = stamp(now_secs());
    let call = format!("toolu_start_{agent}");
    vec![
        serde_json::json!({"parentUuid": null, "isSidechain": false, "userType": "external",
            "cwd": opts.cwd, "sessionId": opts.session_id, "version": "2.1.330",
            "uuid": format!("{agent}-start"), "timestamp": at, "type": "assistant",
            "message": {"id": format!("msg_start_{agent}"), "type": "message", "role": "assistant",
                "model": "claude-opus-4-6", "stop_reason": "tool_use",
                "content": [{"type": "tool_use", "id": call, "name": "Agent", "input": {
                    "description": format!("Replica task {agent}"), "prompt": filler(600),
                    "subagent_type": "general-purpose", "run_in_background": true}}],
                "usage": {"input_tokens": 3, "cache_creation_input_tokens": 200,
                    "cache_read_input_tokens": 30_000, "output_tokens": 120}}}),
        serde_json::json!({"parentUuid": null, "isSidechain": false, "userType": "external",
            "cwd": opts.cwd, "sessionId": opts.session_id, "version": "2.1.330",
            "uuid": format!("{agent}-launched"), "timestamp": at, "type": "user",
            "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": call,
                "content": "Async agent launched successfully."}]},
            "toolUseResult": {"status": "async_launched", "agentId": agent,
                "description": format!("Replica task {agent}")}}),
    ]
}

/// The session's line that says `agent` ended.
fn agent_end_line(opts: &WriteOptions, agent: &str) -> serde_json::Value {
    serde_json::json!({"parentUuid": null, "isSidechain": false, "userType": "external",
        "cwd": opts.cwd, "sessionId": opts.session_id, "version": "2.1.330",
        "uuid": format!("{agent}-ended"), "timestamp": stamp(now_secs()), "type": "user",
        "origin": {"kind": "task-notification"},
        "message": {"role": "user", "content": format!(
            "<task-notification>\n<task-id>{agent}</task-id>\n<status>completed</status>\n<summary>Replica task {agent} done</summary>\n</task-notification>")}})
}

/// Writes `agent`'s meta and its transcript (`steps` tool steps).
fn agent_files(opts: &WriteOptions, agent: &str, steps: u64) -> Result<(), String> {
    let folder = agents_folder(opts);
    fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let meta = serde_json::json!({"agentType": "general-purpose",
        "description": format!("Replica task {agent}"), "toolUseId": format!("toolu_start_{agent}"),
        "spawnDepth": 1, "requestShape": "background", "requestNonInteractive": true});
    fs::write(
        folder.join(format!("agent-{agent}.meta.json")),
        meta.to_string(),
    )
    .map_err(|e| e.to_string())?;
    fs::write(
        folder.join(format!("agent-{agent}.jsonl")),
        agent_transcript(opts, agent, steps),
    )
    .map_err(|e| e.to_string())
}

/// Appends `text` to `path`.
fn append(path: &std::path::Path, text: &str) -> Result<(), String> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut file| file.write_all(text.as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// `--subagents`: this run's subagents (the ones running, by id and the
/// turn each started).
#[derive(Default)]
struct Agents {
    running: Vec<(String, u64)>,
}

impl Agents {
    /// Before the first turn: `finished` subagents from before this run,
    /// each started and ended in the session's transcript.
    fn seed(opts: &WriteOptions, finished: u64) -> Result<Vec<serde_json::Value>, String> {
        let mut lines = Vec::new();
        for n in 0..finished {
            let agent = format!("a{}{n:04}", run_tag(opts));
            agent_files(opts, &agent, 12)?;
            lines.extend(agent_start_lines(opts, &agent));
            lines.push(agent_end_line(opts, &agent));
        }
        Ok(lines)
    }

    /// One turn: every fifth starts one; each running one takes a step;
    /// one that ran [`AGENT_TURNS`] ends. The session's lines for it.
    fn turn(&mut self, opts: &WriteOptions, turn: u64) -> Result<Vec<serde_json::Value>, String> {
        let mut lines = Vec::new();
        let folder = agents_folder(opts);
        let (ended, going): (Vec<_>, Vec<_>) = std::mem::take(&mut self.running)
            .into_iter()
            .partition(|(_, from)| turn - from >= AGENT_TURNS);
        for (agent, _) in ended {
            lines.push(agent_end_line(opts, &agent));
        }
        self.running = going;
        for (agent, from) in &self.running {
            append(
                &folder.join(format!("agent-{agent}.jsonl")),
                &agent_step(opts, agent, turn - from),
            )?;
        }
        if turn.is_multiple_of(5) {
            let agent = format!("r{}{turn:05}", run_tag(opts));
            agent_files(opts, &agent, 0)?;
            lines.extend(agent_start_lines(opts, &agent));
            self.running.push((agent, turn));
        }
        Ok(lines)
    }
}

fn codex_lines(opts: &WriteOptions, turn: u64) -> Vec<serde_json::Value> {
    let secs = now_secs();
    let at = stamp(secs);
    let mut out = Vec::new();
    if turn == 0 {
        out.push(
            serde_json::json!({"timestamp": at, "type": "session_meta", "payload": {
            "id": opts.session_id, "cwd": opts.cwd, "cli_version": "0.160.0",
            "originator": "codex_cli_rs", "history_mode": "paginated"}}),
        );
    }
    let usage = serde_json::json!({"input_tokens": 4000 + turn * 11, "cached_input_tokens": 1200,
        "output_tokens": 250, "reasoning_output_tokens": 60, "total_tokens": 4250 + turn * 11});
    out.push(serde_json::json!({"timestamp": at, "type": "turn_context",
        "payload": {"cwd": opts.cwd, "model": "gpt-5-codex"}}));
    if turn == 0
        && let Some(ask) = &opts.ask
    {
        out.push(
            serde_json::json!({"timestamp": at, "type": "response_item", "payload": {
            "type": "message", "role": "user", "content": [{"type": "input_text", "text": ask}]}}),
        );
    }
    // As Codex writes it: each response's usage once, keyed by its ids.
    out.push(serde_json::json!({"timestamp": at, "type": "token_usage_record", "payload": {
        "thread_id": opts.session_id, "turn_id": turn.to_string(),
        "response_id": format!("resp_{}_{}_{turn}", opts.session_id, opts.started), "usage": usage}}));
    out.push(serde_json::json!({"timestamp": at, "type": "event_msg", "payload": {
        "type": "token_count", "info": {"total_token_usage": usage, "last_token_usage": usage},
        "rate_limits": {
            "primary": {"used_percent": opts.used.0, "window_minutes": 300, "resets_at": secs + 3 * 3600},
            "secondary": {"used_percent": opts.used.1, "window_minutes": 10_080, "resets_at": secs + 4 * 86_400},
        }}}));
    out
}

/// Runs the writer until its parent goes away (or it is signalled).
pub fn run(args: &[String]) -> Result<(), String> {
    let opts = parse(args)?;
    #[cfg(unix)]
    let parent = std::os::unix::process::parent_id();
    if let Some(dir) = opts.file.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let mut previous: Option<String> = None;
    let mut turn: u64 = 0;
    let with_agents = opts
        .subagents
        .filter(|_| opts.format == "claude" && opts.work && !opts.idle);
    let mut agents = Agents::default();
    if let Some(finished) = with_agents {
        let seeded = Agents::seed(&opts, finished)?;
        let mut text = String::new();
        for line in &seeded {
            text.push_str(&line.to_string());
            text.push('\n');
        }
        append(&opts.file, &text)?;
    }
    loop {
        let lines = if opts.idle {
            Vec::new()
        } else if opts.format == "claude" && opts.work {
            let mut lines = claude_work_lines(&opts, turn, &mut previous);
            if with_agents.is_some() {
                lines.extend(agents.turn(&opts, turn)?);
            }
            lines
        } else if opts.format == "claude" {
            claude_lines(&opts, turn, &mut previous)
        } else {
            codex_lines(&opts, turn)
        };
        if !lines.is_empty() {
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&opts.file)
                .map_err(|e| format!("{}: {e}", opts.file.display()))?;
            for line in lines {
                writeln!(file, "{line}").map_err(|e| e.to_string())?;
            }
        }
        // `--work`: a tool call's short child process, every 90 s, waited
        // for as it ends (as a tool's is), so none is left a zombie.
        if opts.work
            && !opts.idle
            && (turn * opts.every_ms) % 90_000 < opts.every_ms
            && let Ok(mut child) = std::process::Command::new("/bin/sleep").arg("1.5").spawn()
        {
            thread::spawn(move || child.wait());
        }
        thread::sleep(Duration::from_millis(opts.every_ms));
        #[cfg(unix)]
        if std::os::unix::process::parent_id() != parent {
            return Ok(()); // whoever started it is gone
        }
        turn += 1;
    }
}
