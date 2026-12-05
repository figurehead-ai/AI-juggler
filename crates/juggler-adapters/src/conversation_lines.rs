//! One transcript line as the conversation feed reads it (ADR-0024): who
//! spoke and what their message holds, in order (words, thinking, tool
//! calls with the inputs a title needs), or which calls a line answers.
//! Parsed once per line, from the line itself: no position among other
//! lines is needed, so a line means the same read alone, in a window, or
//! as it is appended.
//!
//! Claude Code's lines and Codex's rollout lines are read here, each by
//! its own rules (the ones `claude_transcript` and `codex_transcript`
//! apply to a whole file, and what the Claude app draws:
//! `docs/research/native-conversation-display.md` §1); what makes a turn
//! is the feed's business ([`crate::conversation_feed`]).

use juggler_core::model::TokenCounts;
use serde_json::Value;

use crate::conversation_detail::{self, DetailKind, DiffCount};
use crate::conversation_feed::{CallInput, PlanCard, PlanItem, Speaker};
use crate::conversation_media::{self, Seen};

/// What one line says to the conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Said {
    /// Nothing: a progress record, a line the tool marks as its own, an
    /// unknown kind.
    Nothing,
    /// The model the replies after it run on (a rollout's `turn_context`).
    Model(String),
    /// A message.
    Message(Message),
    /// AJ-E3401: tokens a reply used (a rollout's `token_count`); 0.5.5
    /// J18: with the limit its reading found used up, when one is (the
    /// window the runway reads from the same line, the one resetting
    /// last), so a stop after it names its window and reset.
    Usage {
        /// The reply's tokens, when the line counts them.
        usage: Option<TokenCounts>,
        /// A limit used up at the reading, else `None`.
        spent: Option<juggler_adapter::live::LimitHit>,
    },
    /// Results of earlier calls (a Claude Code `tool_result` line, a
    /// rollout's call output).
    Results {
        /// Which calls, and how they ended.
        results: Vec<CallResult>,
        /// A subagent's line.
        sidechain: bool,
    },
    /// 0.5.5 J18: the tool stopped the turn at a limit, in its own record
    /// (Claude Code's `error: "rate_limit"` line; a rollout's limit
    /// reading at 100%): a stop, never the agent's words.
    Limit {
        /// The limit, its window and reset when the record names them.
        hit: juggler_adapter::live::LimitHit,
        /// A subagent's line.
        sidechain: bool,
        /// The line's own id (a repeated line is read once).
        uuid: Option<String>,
    },
    /// AJ-E3706: a pull request the tool linked the session to (Claude
    /// Code's `pr-link` line), and when the line says it was written.
    PrLink {
        /// The pull request.
        pr: juggler_adapter::shipped::PullRequest,
        /// When, epoch ms.
        at_ms: Option<i64>,
    },
}

/// A message: its parts in order, raw (the feed redacts them).
#[allow(clippy::struct_field_names)] // `message_id` is the transcript's own name
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Message {
    pub speaker: Speaker,
    pub parts: Vec<Part>,
    /// A subagent's line (Claude Code's `isSidechain`).
    pub sidechain: bool,
    /// The line's own id, when it has one (repeated lines share it).
    pub uuid: Option<String>,
    /// The message's id (several lines of one reply share it).
    pub message_id: Option<String>,
    /// The model it ran on, when the line says.
    pub model: Option<String>,
    /// When it was written (epoch ms), when the line says.
    pub at_ms: Option<i64>,
    /// AJ-E3106 Req.3: the tool marked it its turn's reply (Codex's
    /// `phase: "final_answer"`); its commentary folds with the work.
    pub final_answer: bool,
    /// AJ-E3401: the tokens this message used, when the line says
    /// (Claude Code repeats a message's on each of its lines).
    pub usage: Option<TokenCounts>,
}

impl Message {
    /// Its words, the text parts joined (trimmed).
    pub fn text(&self) -> String {
        self.parts
            .iter()
            .filter_map(|part| match part {
                Part::Text(text) => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// A part of a message.
#[allow(clippy::large_enum_variant)] // one per part of one line, never stored
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Part {
    /// Words (trimmed, never empty).
    Text(String),
    /// The model thought: its words when the line keeps them, and
    /// whether its signature marks them as narration (drawn like words).
    Thought { text: String, narration: bool },
    /// A tool call.
    Call(Call),
    /// AJ-E3401: a picture in the message (its header only).
    Image(Seen),
}

/// One tool call.
#[allow(clippy::struct_field_names)] // `call_id` is the transcript's own name
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Call {
    /// What it did in a few words (`ran "pnpm test"`, `Edit a.ts`).
    pub line: String,
    /// The tool's name as the transcript gives it.
    pub tool: String,
    /// Its id, which its result names.
    pub call_id: Option<String>,
    /// The inputs a title needs.
    pub input: CallInput,
    /// AJ-E3401: the detail it has by its line (a diff, a plan, a web
    /// call's), with an edit's size.
    pub detail: Option<(DetailKind, Option<DiffCount>)>,
    /// AJ-E3401: the task list or plan it wrote, as items.
    pub plan: Option<PlanCard>,
    /// AJ-E3401: pictures the call shows (Codex's `view_image`).
    pub images: Vec<Seen>,
}

/// What a call printed or answered: its size, when its result has words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OutputSeen {
    /// How many lines.
    pub lines: u32,
    /// Its exit code, when the tool records it.
    pub exit_code: Option<i64>,
}

/// How a call ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CallResult {
    pub call_id: String,
    pub failed: bool,
    /// What it did to a file (`create`, `update`), when it says; `blocked`
    /// for a call the tool refused to run pending the user's approval
    /// ([`refused_for_approval`], 0.5.2 G48).
    pub kind: Option<String>,
    /// AJ-E3401: what it printed, when its result has words.
    pub output: Option<OutputSeen>,
    /// AJ-E3401: pictures in its result (a screenshot).
    pub images: Vec<Seen>,
    /// AJ-E3706: the head of what it printed, kept only when it may show
    /// what the call shipped (a commit's line, a link: [`shipping_head`]),
    /// for the one parser (`common::shipped`); never shown.
    pub head: Option<String>,
}

/// AJ-E3706: the head of a call's output when it may show what the call
/// shipped (a `[branch sha]` line or an `https` link); none otherwise, so
/// nothing else of any output is kept.
fn shipping_head(text: &str) -> Option<String> {
    let head = crate::common::shipped::head(text);
    (head.contains("] ") || head.contains("https://")).then(|| head.to_owned())
}

/// What Claude Code answers in place of a call's output when it didn't run
/// the call: a permission not granted, a sandbox refusal, the user's no.
const NOT_RUN: &[&str] = &[
    "requested permissions",
    "haven't granted",
    "have not granted",
    "requires approval",
    "needs approval",
    "permission to use",
    "permission denied by",
    "has been denied",
    "was denied",
    "tool use was rejected",
    "doesn't want to proceed",
    "was blocked by",
    "blocked by the sandbox",
    "not allowed to run",
];

/// G48: the result says the tool didn't run the call (approval, sandbox
/// or the user's refusal), not that the call ran and failed.
fn refused_for_approval(item: &Value) -> bool {
    let text = match item.get("content") {
        Some(Value::String(text)) => text.to_lowercase(),
        Some(Value::Array(parts)) => parts
            .iter()
            .filter_map(|p| p.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase(),
        _ => return false,
    };
    let head: String = text.chars().take(400).collect();
    NOT_RUN.iter().any(|p| head.contains(p))
}

/// A Claude Code line.
pub(crate) fn claude(value: &Value) -> Said {
    let kind = string(value, "type");
    // A line the tool marks as its own (the caveats around a local
    // command, a peer's message) is not the person's.
    if value.get("isMeta").and_then(Value::as_bool) == Some(true) {
        return Said::Nothing;
    }
    let sidechain = value.get("isSidechain").and_then(Value::as_bool) == Some(true);
    match kind.as_deref() {
        // 0.5.5 J18: a limit's refusal is the tool's own line, not a reply.
        Some("assistant") if value.get("error").is_some() => return claude_stop(value, sidechain),
        Some("user" | "assistant") => {}
        Some("attachment") => return queued_prompt(value, sidechain),
        // AJ-E3706: the pull request it opened, in its known shape only.
        Some("pr-link") => {
            return crate::common::shipped::pr_link(value).map_or(Said::Nothing, |pr| {
                Said::PrLink {
                    pr,
                    at_ms: at_ms(value),
                }
            });
        }
        _ => return Said::Nothing,
    }
    claude_message(value, kind.as_deref(), sidechain)
}

/// A Claude Code `user` or `assistant` line's message (`kind`, its type).
fn claude_message(value: &Value, kind: Option<&str>, sidechain: bool) -> Said {
    let Some(message) = value.get("message") else {
        return Said::Nothing;
    };
    let speaker = match message.get("role").and_then(Value::as_str) {
        Some("user" | "human") => Speaker::You,
        Some("assistant") => Speaker::Assistant,
        Some(_) => return Said::Nothing,
        None if kind == Some("user") => Speaker::You,
        None => Speaker::Assistant,
    };
    let mut parts: Vec<Part> = Vec::new();
    let mut results = Vec::new();
    let mut seen = conversation_media::seen_in(value);
    match message.get("content") {
        Some(Value::String(words)) => push_words(&mut parts, words, speaker),
        Some(Value::Array(items)) => {
            for item in items {
                match item.get("type").and_then(Value::as_str) {
                    Some("text") => {
                        if let Some(words) = item.get("text").and_then(Value::as_str) {
                            push_words(&mut parts, words, speaker);
                        }
                    }
                    Some("thinking" | "redacted_thinking") if speaker == Speaker::Assistant => {
                        parts.push(Part::Thought {
                            text: string(item, "thinking")
                                .unwrap_or_default()
                                .trim()
                                .to_owned(),
                            narration: item
                                .get("signature")
                                .and_then(Value::as_str)
                                .is_some_and(is_narration),
                        });
                    }
                    Some("tool_use") if speaker == Speaker::Assistant => {
                        if let Some(name) = item.get("name").and_then(Value::as_str) {
                            let input = item.get("input").unwrap_or(&Value::Null);
                            let mut made = call(name, string(item, "id"), input);
                            // AJ-E3708: the task list it wrote, as a count.
                            made.input.tasks = crate::task_lists::tally(name, input);
                            parts.push(Part::Call(made));
                        }
                    }
                    Some("tool_result") => {
                        if let Some(result) = tool_result(value, item, &mut seen) {
                            results.push(result);
                        }
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    // The message's own pictures (yours, pasted), after its words.
    parts.extend(
        seen.into_iter()
            .filter(|image| image.call_id.is_none())
            .map(Part::Image),
    );
    if parts.is_empty() {
        return if results.is_empty() {
            Said::Nothing
        } else {
            Said::Results { results, sidechain }
        };
    }
    let uuid = string(value, "uuid");
    Said::Message(Message {
        speaker,
        parts,
        sidechain,
        message_id: string(message, "id").or_else(|| uuid.clone()),
        uuid,
        model: string(value, "model").or_else(|| string(message, "model")),
        at_ms: at_ms(value),
        final_answer: false,
        usage: (speaker == Speaker::Assistant)
            .then(|| claude_usage(message.get("usage")))
            .flatten(),
    })
}

/// 0.5.5 J18: a Claude Code line a limit wrote in place of a reply (its
/// words, "You've hit your weekly limit · resets …", are the tool's), as
/// a stop ([`crate::claude_limits::limit_stop`]).
/// Another error line is read as any line is.
fn claude_stop(value: &Value, sidechain: bool) -> Said {
    match crate::claude_limits::limit_stop(value) {
        Some(hit) => Said::Limit {
            hit,
            sidechain,
            uuid: string(value, "uuid"),
        },
        None => claude_message(value, Some("assistant"), sidechain),
    }
}

/// A Claude Code message's `usage`.
fn claude_usage(usage: Option<&Value>) -> Option<TokenCounts> {
    let usage = usage?.as_object()?;
    let read = |key: &str| usage.get(key).and_then(Value::as_u64).unwrap_or_default();
    Some(TokenCounts {
        input: read("input_tokens"),
        output: read("output_tokens"),
        cache_read: read("cache_read_input_tokens"),
        cache_write: read("cache_creation_input_tokens"),
        reasoning: 0,
    })
}

/// A rollout's `token_count`: the reply's own (`last_token_usage`);
/// Codex counts its cached input inside its input.
fn codex_usage(payload: &Value) -> Option<TokenCounts> {
    let last = payload.get("info")?.get("last_token_usage")?.as_object()?;
    let read = |key: &str| last.get(key).and_then(Value::as_u64).unwrap_or_default();
    let cached = read("cached_input_tokens");
    Some(TokenCounts {
        input: read("input_tokens").saturating_sub(cached),
        output: read("output_tokens"),
        cache_read: cached,
        cache_write: 0,
        reasoning: read("reasoning_output_tokens"),
    })
}

/// 0.5.5 J18: the limit a rollout's `token_count` reading found used up:
/// its windows read by the runway's own parser
/// ([`crate::quota_ingest::codex_rate_limits`]), the one at 100% that
/// resets last (the one that holds the stop); `None` when none is.
fn codex_spent(value: &Value, payload: &Value) -> Option<juggler_adapter::live::LimitHit> {
    let limits = payload
        .get("rate_limits")
        .filter(|limits| !limits.is_null())?;
    let at = at_ms(value)?;
    let (samples, _) = crate::quota_ingest::codex_rate_limits(at, limits);
    samples
        .into_iter()
        .filter(|(_, sample)| sample.used_pct >= 100.0)
        .max_by_key(|(_, sample)| sample.resets_at.unwrap_or(i64::MIN))
        .map(|(window, sample)| juggler_adapter::live::LimitHit {
            at_ms: at,
            resets_at_ms: sample.resets_at,
            window: Some(window),
        })
}

/// 0.5.5 J18: a rollout's turn end Codex stopped at a limit:
/// `task_complete` whose `error.codex_error_info` is
/// `usage_limit_exceeded` (or `rate_limit_exceeded`; the word, or an
/// object keyed by it). Its message ("You've hit your usage limit…") is
/// the tool's, never read; the window and reset come from the reading
/// before it (the log's, [`codex_spent`]).
fn codex_stop(value: &Value, payload: &Value) -> Option<juggler_adapter::live::LimitHit> {
    let info = payload.get("error")?.get("codex_error_info")?;
    let word = info.as_str().or_else(|| {
        info.as_object()
            .and_then(|map| map.keys().next().map(String::as_str))
    })?;
    matches!(
        word,
        "usage_limit_exceeded" | "usageLimitExceeded" | "rate_limit_exceeded" | "rateLimitExceeded"
    )
    .then(|| juggler_adapter::live::LimitHit {
        at_ms: at_ms(value).unwrap_or_default(),
        resets_at_ms: None,
        window: None,
    })
}

/// How many lines `text` has.
fn lines_of(text: &str) -> u32 {
    u32::try_from(text.lines().count()).unwrap_or(u32::MAX)
}

/// A Claude Code `tool_result` part of `value`: how its call ended, what
/// it printed, and its pictures (taken from `seen`).
fn tool_result(value: &Value, item: &Value, seen: &mut Vec<Seen>) -> Option<CallResult> {
    let call_id = string(item, "tool_use_id")?;
    let failed = item.get("is_error").and_then(Value::as_bool) == Some(true);
    let text = conversation_detail::content_text(item.get("content"))
        .filter(|text| !text.trim().is_empty());
    let output = text.as_deref().map(|text| OutputSeen {
        lines: lines_of(text),
        exit_code: None,
    });
    let head = text.as_deref().and_then(shipping_head);
    let (images, rest): (Vec<Seen>, Vec<Seen>) = std::mem::take(seen)
        .into_iter()
        .partition(|image| image.call_id.as_deref() == Some(call_id.as_str()));
    *seen = rest;
    Some(CallResult {
        kind: if failed && refused_for_approval(item) {
            Some("blocked".to_owned())
        } else {
            value
                .get("toolUseResult")
                .and_then(|result| string(result, "type"))
        },
        call_id,
        failed,
        output,
        images,
        head,
    })
}

/// A message the person sent while the model worked: queued, then given
/// to it (`attachment.type` `queued_command`, from a person, as a
/// prompt). Task notifications are queued the same way but aren't the
/// person's.
fn queued_prompt(value: &Value, sidechain: bool) -> Said {
    let Some(attachment) = value.get("attachment") else {
        return Said::Nothing;
    };
    let human = attachment
        .get("origin")
        .and_then(|origin| string(origin, "kind"))
        .as_deref()
        == Some("human");
    if string(attachment, "type").as_deref() != Some("queued_command")
        || !human
        || string(attachment, "commandMode").as_deref() != Some("prompt")
    {
        return Said::Nothing;
    }
    let mut parts = Vec::new();
    match attachment.get("prompt") {
        Some(Value::String(words)) => push_words(&mut parts, words, Speaker::You),
        Some(Value::Array(items)) => {
            for item in items {
                if let Some(words) = item.get("text").and_then(Value::as_str) {
                    push_words(&mut parts, words, Speaker::You);
                }
            }
        }
        _ => {}
    }
    if parts.is_empty() {
        return Said::Nothing;
    }
    let uuid = string(value, "uuid");
    Said::Message(Message {
        speaker: Speaker::You,
        parts,
        sidechain,
        message_id: uuid.clone(),
        uuid,
        model: None,
        at_ms: at_ms(value),
        final_answer: false,
        usage: None,
    })
}

/// Adds `words` (trimmed; a person's without the tool's
/// `<system-reminder>` blocks), joined to the text part before it.
fn push_words(parts: &mut Vec<Part>, words: &str, speaker: Speaker) {
    let words = if speaker == Speaker::You {
        without_reminders(words)
    } else {
        words.to_owned()
    };
    let words = words.trim();
    if words.is_empty() {
        return;
    }
    if let Some(Part::Text(last)) = parts.last_mut() {
        last.push('\n');
        last.push_str(words);
    } else {
        parts.push(Part::Text(words.to_owned()));
    }
}

/// `text` without the `<system-reminder>…</system-reminder>` blocks the
/// tool adds to the person's messages.
fn without_reminders(text: &str) -> String {
    const OPEN: &str = "<system-reminder>";
    const CLOSE: &str = "</system-reminder>";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(OPEN) {
        out.push_str(&rest[..start]);
        if let Some(end) = rest[start..].find(CLOSE) {
            rest = &rest[start + end + CLOSE.len()..];
        } else {
            rest = "";
            break;
        }
    }
    out.push_str(rest);
    out
}

/// A Codex rollout line; `model` is the one its last `turn_context` set.
pub(crate) fn codex(value: &Value, model: Option<&str>) -> Said {
    let null = Value::Null;
    let payload = value.get("payload").unwrap_or(&null);
    match string(value, "type").as_deref() {
        Some("turn_context") => string(payload, "model").map_or(Said::Nothing, Said::Model),
        // AJ-E3401: the tokens the reply before it used.
        Some("event_msg") if string(payload, "type").as_deref() == Some("token_count") => {
            let usage = codex_usage(payload);
            let spent = codex_spent(value, payload);
            // A reading of the limits (even an empty one) replaces the last.
            let read = payload
                .get("rate_limits")
                .is_some_and(|limits| !limits.is_null());
            if usage.is_none() && !read {
                Said::Nothing
            } else {
                Said::Usage { usage, spent }
            }
        }
        // 0.5.5 J18: a turn Codex ended at a limit (its own error record).
        Some("event_msg") if string(payload, "type").as_deref() == Some("task_complete") => {
            codex_stop(value, payload).map_or(Said::Nothing, |hit| Said::Limit {
                hit,
                sidechain: false,
                uuid: None,
            })
        }
        Some("response_item") => match string(payload, "type").as_deref() {
            Some("message") => codex_message(value, payload, model),
            Some("function_call" | "custom_tool_call") => {
                let Some((name, input)) = crate::codex_transcript::call_of(payload) else {
                    return Said::Nothing;
                };
                Said::Message(Message {
                    speaker: Speaker::Assistant,
                    parts: vec![Part::Call({
                        let mut made = call(&name, string(payload, "call_id"), &input);
                        // AJ-E3708: its plan, as a count.
                        made.input.tasks = crate::task_lists::tally(&name, &input);
                        // AJ-E3401: the picture it shows (`view_image`).
                        made.images = conversation_media::seen_in(value);
                        made
                    })],
                    sidechain: false,
                    uuid: None,
                    message_id: string(payload, "id"),
                    model: model.map(str::to_owned),
                    at_ms: at_ms(value),
                    final_answer: false,
                    usage: None,
                })
            }
            // AJ-E3401: what a call printed, and how it ended.
            Some(
                "function_call_output" | "custom_tool_call_output" | "local_shell_call_output",
            ) => {
                let Some(call_id) = string(payload, "call_id") else {
                    return Said::Nothing;
                };
                let (text, exit_code) = match payload.get("output") {
                    Some(Value::String(output)) => conversation_detail::codex_output(output),
                    other => (
                        conversation_detail::content_text(other).unwrap_or_default(),
                        None,
                    ),
                };
                Said::Results {
                    results: vec![CallResult {
                        call_id,
                        failed: exit_code.is_some_and(|code| code != 0),
                        kind: None,
                        output: (!text.trim().is_empty()).then(|| OutputSeen {
                            lines: lines_of(&text),
                            exit_code,
                        }),
                        images: Vec::new(),
                        head: shipping_head(&text),
                    }],
                    sidechain: false,
                }
            }
            // Its reasoning: the summary Codex keeps in words, when it
            // keeps one; else a mark only.
            Some("reasoning") => Said::Message(Message {
                speaker: Speaker::Assistant,
                parts: vec![Part::Thought {
                    text: reasoning_summary(payload),
                    narration: false,
                }],
                sidechain: false,
                uuid: None,
                message_id: None,
                model: None,
                at_ms: at_ms(value),
                final_answer: false,
                usage: None,
            }),
            _ => Said::Nothing,
        },
        _ => Said::Nothing,
    }
}

/// A rollout reasoning item's summary words (`summary[].text`), joined.
fn reasoning_summary(payload: &Value) -> String {
    payload
        .get("summary")
        .and_then(Value::as_array)
        .map(|parts| {
            parts
                .iter()
                .filter_map(|part| part.get("text").and_then(Value::as_str))
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .collect::<Vec<_>>()
                .join("\n\n")
        })
        .unwrap_or_default()
}

fn codex_message(value: &Value, payload: &Value, model: Option<&str>) -> Said {
    let speaker = match string(payload, "role").as_deref() {
        Some("user") => Speaker::You,
        Some("assistant") => Speaker::Assistant,
        // Developer and system instructions.
        _ => return Said::Nothing,
    };
    let body = crate::codex_transcript::message_text(payload.get("content"));
    let images = conversation_media::seen_in(value);
    // What Codex injects itself (its environment, instructions) is
    // context, not something the person typed.
    if (body.trim().is_empty() && images.is_empty())
        || (speaker == Speaker::You && crate::codex_transcript::is_codex_context(&body))
    {
        return Said::Nothing;
    }
    let mut parts = Vec::new();
    if !body.trim().is_empty() {
        parts.push(Part::Text(body.trim().to_owned()));
    }
    parts.extend(images.into_iter().map(Part::Image));
    Said::Message(Message {
        speaker,
        parts,
        sidechain: false,
        uuid: None,
        message_id: string(payload, "id"),
        model: (speaker == Speaker::Assistant)
            .then(|| model.map(str::to_owned))
            .flatten(),
        at_ms: at_ms(value),
        final_answer: speaker == Speaker::Assistant
            && string(payload, "phase").as_deref() == Some("final_answer"),
        usage: None,
    })
}

fn call(name: &str, call_id: Option<String>, input: &Value) -> Call {
    let field = |key: &str| {
        input
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|words| !words.is_empty())
            .map(|words| words.chars().take(INPUT_CHARS).collect::<String>())
    };
    Call {
        line: crate::tool_summary::summarize(name, input),
        tool: name.to_owned(),
        call_id,
        input: CallInput {
            description: field("description"),
            command: field("command").or_else(|| {
                // Codex's shell takes an argument vector.
                input.get("command").and_then(Value::as_array).map(|words| {
                    words
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(" ")
                        .chars()
                        .take(INPUT_CHARS)
                        .collect()
                })
            }),
            file_path: field("file_path").or_else(|| field("notebook_path")),
            path: field("path"),
            pattern: field("pattern"),
            query: field("query"),
            subagent_type: field("subagent_type"),
            action: input.get("action").and_then(identifier),
            batch: input
                .get("actions")
                .and_then(Value::as_array)
                .map(|actions| {
                    actions
                        .iter()
                        .take(BATCH_MAX)
                        .map(|step| {
                            let action = step
                                .get("input")
                                .and_then(|input| input.get("action"))
                                .or_else(|| step.get("action"))
                                .and_then(identifier)
                                .unwrap_or_default();
                            (
                                step.get("name").and_then(identifier).unwrap_or_default(),
                                action,
                            )
                        })
                        .collect()
                })
                .unwrap_or_default(),
            url_without_name: field("url").is_some() && field("name").is_none(),
            tasks: None,
        },
        detail: detail_hint(name, input),
        plan: plan_of(name, input),
        images: Vec::new(),
    }
}

/// AJ-E3401: the detail a call has by its line: an edit's diff (with
/// its size), a plan's text, a web call's findings. Commands and the
/// rest get theirs from their result ([`CallResult::output`]).
fn detail_hint(name: &str, input: &Value) -> Option<(DetailKind, Option<DiffCount>)> {
    if let Some(count) = conversation_detail::edit_count(name, input) {
        return Some((DetailKind::Diff, Some(count)));
    }
    match name {
        "ExitPlanMode" if input.get("plan").and_then(Value::as_str).is_some() => {
            Some((DetailKind::Plan, None))
        }
        "WebFetch" | "WebSearch" | "web_search" | "web_fetch" => Some((DetailKind::Web, None)),
        _ => None,
    }
}

/// The most items of a plan kept, and characters of each.
const PLAN_ITEMS: usize = 50;
const PLAN_CHARS: usize = 300;

/// AJ-E3401: the task list or plan a call writes, as items (the one
/// task-list reading, [`crate::tool_summary::task_list`]).
fn plan_of(name: &str, input: &Value) -> Option<PlanCard> {
    let items = crate::tool_summary::task_list(name, input)?;
    if items.is_empty() {
        return None;
    }
    Some(PlanCard {
        hidden: u32::try_from(items.len().saturating_sub(PLAN_ITEMS)).unwrap_or(u32::MAX),
        items: items
            .into_iter()
            .take(PLAN_ITEMS)
            .map(|item| PlanItem {
                text: item.text.chars().take(PLAN_CHARS).collect(),
                done: item.done,
                doing: item.in_progress,
            })
            .collect(),
        explanation: input
            .get("explanation")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|words| !words.is_empty())
            .map(|words| words.chars().take(PLAN_CHARS * 2).collect()),
    })
}

/// The most actions of a batch kept.
const BATCH_MAX: usize = 32;

/// A value that is a plain identifier (`left_click`, `read_page`): what
/// a title may name. Anything else (words, an address) is left out.
fn identifier(value: &Value) -> Option<String> {
    value
        .as_str()
        .filter(|word| {
            (1..=40).contains(&word.len())
                && word.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        })
        .map(str::to_owned)
}

/// The most characters one call input keeps.
const INPUT_CHARS: usize = 300;

/// Whether a thinking block's signature marks it as narration: the
/// signature is a base64 protobuf whose field 2 → 1 → 8 reads
/// `narration` (the Claude app draws those like words).
fn is_narration(signature: &str) -> bool {
    let Some(bytes) = conversation_media::decode_base64(signature, signature.len()) else {
        return false;
    };
    let mut found = false;
    for outer in fields(&bytes, 2) {
        for inner in fields(outer, 1) {
            found |= fields(inner, 8).any(|value| value == b"narration");
        }
    }
    found
}

/// The length-delimited values of field `number` in a protobuf message
/// (anything malformed ends the walk).
fn fields(bytes: &[u8], number: u64) -> impl Iterator<Item = &[u8]> {
    let mut at = 0;
    std::iter::from_fn(move || {
        while at < bytes.len() {
            let key = varint(bytes, &mut at)?;
            let (field, wire) = (key >> 3, key & 7);
            match wire {
                0 => {
                    varint(bytes, &mut at)?;
                }
                1 => at += 8,
                5 => at += 4,
                2 => {
                    let len = usize::try_from(varint(bytes, &mut at)?).ok()?;
                    let value = bytes.get(at..at.checked_add(len)?)?;
                    at += len;
                    if field == number {
                        return Some(value);
                    }
                }
                _ => return None,
            }
        }
        None
    })
}

fn varint(bytes: &[u8], at: &mut usize) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let byte = *bytes.get(*at)?;
        *at += 1;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

fn at_ms(value: &Value) -> Option<i64> {
    value
        .get("timestamp")
        .and_then(Value::as_str)
        .and_then(juggler_core::time::timestamp_ms)
}

fn string(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
#[path = "conversation_lines_tests.rs"]
mod tests;
