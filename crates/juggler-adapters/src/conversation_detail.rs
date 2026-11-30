//! AJ-E3401: a call's detail, read on demand by where its lines start
//! (ADR-0024, amended): what a command printed, what an edit changed,
//! the plan it wrote, what a web call found. The feed carries only a
//! reference and a few counts (`+12 −3`, `1,204 lines`); the page asks for
//! the detail when the reader opens it, and [`call_detail`] reads the
//! call's line and its result's again, read-only.
//!
//! Each tool's lines are read by their own rules here, in the adapters
//! (Claude Code's `tool_use` inputs, `tool_result` content and
//! `toolUseResult.structuredPatch`; Codex's call arguments, `apply_patch`
//! text and `*_output` lines), so the page and the app stay tool-blind.
//!
//! Bounded: an edit's two sides are compared line by line within
//! [`COMPARE_MAX`] cells (past that, every old line out and every new line
//! in); the text given back is at most [`TEXT_MAX`] bytes, its head and
//! its tail kept (a 10,000-line output reads its start and end at once).
//! The caller redacts it (D-14) before it reaches a page.

use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

use crate::conversation_media::{LineAt, read_line_at};
use crate::transcript::{TranscriptFormat, line_format};

/// The most bytes of detail given back (its head and tail kept).
pub const TEXT_MAX: usize = 256 * 1024;

/// The longest line read for a detail (inline pictures left out).
const LINE_MAX: usize = 64 * 1024 * 1024;

/// The most cells (old lines × new lines) an edit is compared in.
const COMPARE_MAX: usize = 1_000_000;

/// Lines of context around a change.
const CONTEXT: usize = 3;

/// What a call's detail is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetailKind {
    /// What it printed or answered.
    Output,
    /// What it changed in a file, as a unified diff.
    Diff,
    /// The plan it wrote (markdown).
    Plan,
    /// What a web search or fetch found.
    Web,
}

impl DetailKind {
    /// Its wire name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Output => "output",
            Self::Diff => "diff",
            Self::Plan => "plan",
            Self::Web => "web",
        }
    }

    /// The kind a wire name names.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "output" => Some(Self::Output),
            "diff" => Some(Self::Diff),
            "plan" => Some(Self::Plan),
            "web" => Some(Self::Web),
            _ => None,
        }
    }
}

/// An edit's size: lines added and removed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiffCount {
    /// Lines added.
    pub added: u32,
    /// Lines removed.
    pub removed: u32,
}

/// A call's detail, read again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallDetail {
    /// What it is.
    pub kind: DetailKind,
    /// Its text (a unified diff for [`DetailKind::Diff`]), at most
    /// [`TEXT_MAX`] bytes, head and tail kept.
    pub text: String,
    /// How many lines the whole of it has.
    pub lines: u32,
    /// Lines left out between its head and its tail.
    pub cut_lines: u32,
    /// The command's exit code, when its tool records it.
    pub exit_code: Option<i64>,
}

/// Why a detail can't be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    /// Its line is no longer where the reference says.
    Gone,
    /// Its line holds nothing of that kind for that call.
    Nothing,
}

/// The `kind` detail of call `call_id`, whose call is on the line at
/// `call_line` and its result (when it came) on the line at
/// `result_line`, in the transcript `path`. Read-only.
///
/// # Errors
///
/// The transcript can't be read.
pub fn call_detail(
    path: &Path,
    kind: DetailKind,
    call_line: Option<u64>,
    result_line: Option<u64>,
    call_id: &str,
) -> std::io::Result<Result<CallDetail, Missing>> {
    let read = |at: Option<u64>| -> std::io::Result<Option<Value>> {
        let Some(at) = at else {
            return Ok(None);
        };
        Ok(match read_line_at(path, at, LINE_MAX, true)? {
            LineAt::Line(bytes) => serde_json::from_slice(&bytes).ok(),
            LineAt::TooLong | LineAt::NotALine => None,
        })
    };
    let call = read(call_line)?;
    let result = read(result_line)?;
    if call.is_none() && result.is_none() {
        return Ok(Err(Missing::Gone));
    }
    let found = match kind {
        DetailKind::Output | DetailKind::Web => {
            result.as_ref().and_then(|line| output_of(line, call_id))
        }
        DetailKind::Diff => result
            .as_ref()
            .and_then(|line| structured_patch(line, call_id))
            .or_else(|| call.as_ref().and_then(|line| diff_of_call(line, call_id)))
            .map(|text| (text, None)),
        DetailKind::Plan => call
            .as_ref()
            .and_then(|line| input_of(line, call_id))
            .and_then(|(_, input)| input.get("plan").and_then(Value::as_str).map(str::to_owned))
            .map(|text| (text, None)),
    };
    Ok(match found {
        Some((text, exit_code)) => Ok(bounded(kind, &text, exit_code)),
        None => Err(Missing::Nothing),
    })
}

/// `text` as a detail: its head and tail within [`TEXT_MAX`].
fn bounded(kind: DetailKind, text: &str, exit_code: Option<i64>) -> CallDetail {
    let lines = count(text.lines().count());
    if text.len() <= TEXT_MAX {
        return CallDetail {
            kind,
            text: text.to_owned(),
            lines,
            cut_lines: 0,
            exit_code,
        };
    }
    let half = TEXT_MAX / 2;
    let mut head_end = half;
    while !text.is_char_boundary(head_end) {
        head_end -= 1;
    }
    let head_end = text[..head_end].rfind('\n').map_or(head_end, |at| at + 1);
    let mut tail_start = text.len() - half;
    while !text.is_char_boundary(tail_start) {
        tail_start += 1;
    }
    let tail_start = text[tail_start..]
        .find('\n')
        .map_or(tail_start, |at| tail_start + at + 1);
    let head = &text[..head_end];
    let tail = &text[tail_start..];
    let kept = count(head.lines().count() + tail.lines().count());
    let cut_lines = lines.saturating_sub(kept);
    CallDetail {
        kind,
        text: format!("{head}\u{2026} {cut_lines} lines not shown \u{2026}\n{tail}"),
        lines,
        cut_lines,
        exit_code,
    }
}

fn count(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

fn str_of<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

/// Words of a result's `content`: a string, or its text parts joined.
pub(crate) fn content_text(content: Option<&Value>) -> Option<String> {
    match content? {
        Value::String(text) => Some(text.clone()),
        Value::Array(parts) => {
            let words: Vec<&str> = parts
                .iter()
                .filter(|part| str_of(part, "type").is_none_or(|kind| kind == "text"))
                .filter_map(|part| str_of(part, "text"))
                .collect();
            (!words.is_empty()).then(|| words.join("\n"))
        }
        _ => None,
    }
}

/// A Codex call output's words and exit code: its `output` is plain
/// text, or JSON holding `output` and `metadata.exit_code`.
pub(crate) fn codex_output(output: &str) -> (String, Option<i64>) {
    if output.trim_start().starts_with('{')
        && let Ok(value) = serde_json::from_str::<Value>(output)
        && let Some(text) = str_of(&value, "output")
    {
        let exit = value
            .get("metadata")
            .and_then(|meta| meta.get("exit_code"))
            .and_then(Value::as_i64);
        return (text.to_owned(), exit);
    }
    (output.to_owned(), None)
}

/// The output of `call_id` on its result line.
fn output_of(line: &Value, call_id: &str) -> Option<(String, Option<i64>)> {
    match line_format(line) {
        TranscriptFormat::ClaudeCode => {
            let items = line.get("message")?.get("content")?.as_array()?;
            let item = items.iter().find(|item| {
                str_of(item, "type") == Some("tool_result")
                    && str_of(item, "tool_use_id") == Some(call_id)
            })?;
            content_text(item.get("content")).map(|text| (text, None))
        }
        TranscriptFormat::CodexRollout => {
            let payload = line.get("payload")?;
            if str_of(payload, "call_id") != Some(call_id) {
                return None;
            }
            let output = payload.get("output")?;
            match output {
                Value::String(text) => Some(codex_output(text)),
                other => content_text(Some(other)).map(|text| (text, None)),
            }
        }
    }
}

/// The tool and input of `call_id` on its call line.
fn input_of(line: &Value, call_id: &str) -> Option<(String, Value)> {
    match line_format(line) {
        TranscriptFormat::ClaudeCode => {
            let items = line.get("message")?.get("content")?.as_array()?;
            let item = items.iter().find(|item| {
                str_of(item, "type") == Some("tool_use") && str_of(item, "id") == Some(call_id)
            })?;
            Some((str_of(item, "name")?.to_owned(), item.get("input")?.clone()))
        }
        TranscriptFormat::CodexRollout => {
            let payload = line.get("payload")?;
            if str_of(payload, "call_id") != Some(call_id) {
                return None;
            }
            crate::codex_transcript::call_of(payload)
        }
    }
}

/// Claude Code's own diff of an edit, on its result line
/// (`toolUseResult.structuredPatch`), with the file's line numbers.
fn structured_patch(line: &Value, call_id: &str) -> Option<String> {
    if line_format(line) != TranscriptFormat::ClaudeCode {
        return None;
    }
    let answers = line
        .get("message")?
        .get("content")?
        .as_array()?
        .iter()
        .any(|item| str_of(item, "tool_use_id") == Some(call_id));
    if !answers {
        return None;
    }
    let result = line.get("toolUseResult")?;
    let hunks = result.get("structuredPatch")?.as_array()?;
    if hunks.is_empty() {
        return None;
    }
    let file = str_of(result, "filePath").unwrap_or("file");
    let mut out = format!("--- {file}\n+++ {file}\n");
    for hunk in hunks {
        let n = |key: &str| hunk.get(key).and_then(Value::as_u64).unwrap_or(0);
        let _ = writeln!(
            out,
            "@@ -{},{} +{},{} @@",
            n("oldStart"),
            n("oldLines"),
            n("newStart"),
            n("newLines")
        );
        for text in hunk
            .get("lines")?
            .as_array()?
            .iter()
            .filter_map(Value::as_str)
        {
            out.push_str(text);
            out.push('\n');
        }
    }
    Some(out)
}

/// An edit's diff from its call's input: Claude Code's `Edit`,
/// `MultiEdit` and `Write`; Codex's `apply_patch` text as it wrote it.
fn diff_of_call(line: &Value, call_id: &str) -> Option<String> {
    let (tool, input) = input_of(line, call_id)?;
    if let Some(patch) = patch_text(&tool, &input) {
        return Some(patch.to_owned());
    }
    let file = str_of(&input, "file_path").unwrap_or("file");
    let header = format!("--- {file}\n+++ {file}\n");
    match tool.as_str() {
        "Edit" => {
            Some(header + &unified(str_of(&input, "old_string")?, str_of(&input, "new_string")?))
        }
        "MultiEdit" => {
            let edits = input.get("edits")?.as_array()?;
            let mut out = header;
            for edit in edits {
                out.push_str(&unified(
                    str_of(edit, "old_string")?,
                    str_of(edit, "new_string")?,
                ));
            }
            Some(out)
        }
        "Write" => Some(header + &unified("", str_of(&input, "content")?)),
        _ => None,
    }
}

/// A Codex `apply_patch` call's patch text: its `input`, or the second
/// word of a shell call that runs `apply_patch`.
pub(crate) fn patch_text<'a>(tool: &str, input: &'a Value) -> Option<&'a str> {
    if tool == "apply_patch" {
        return str_of(input, "input").or_else(|| str_of(input, "patch"));
    }
    if matches!(tool, "shell" | "exec_command" | "local_shell") {
        let words = input.get("command")?.as_array()?;
        if words.first().and_then(Value::as_str) == Some("apply_patch") {
            return words.get(1).and_then(Value::as_str);
        }
    }
    None
}

/// The lines a patch text adds and removes.
#[must_use]
pub(crate) fn patch_count(patch: &str) -> DiffCount {
    let mut count = DiffCount::default();
    for line in patch.lines() {
        if line.starts_with("+++") || line.starts_with("---") {
            continue;
        }
        if line.starts_with('+') {
            count.added += 1;
        } else if line.starts_with('-') {
            count.removed += 1;
        }
    }
    count
}

/// What the call `tool` with `input` changes, counted (an edit's lines
/// added and removed), when it is an edit.
#[must_use]
pub(crate) fn edit_count(tool: &str, input: &Value) -> Option<DiffCount> {
    if let Some(patch) = patch_text(tool, input) {
        return Some(patch_count(patch));
    }
    let pair = |value: &Value| -> Option<DiffCount> {
        Some(patch_count(&unified(
            str_of(value, "old_string")?,
            str_of(value, "new_string")?,
        )))
    };
    match tool {
        "Edit" => pair(input),
        "MultiEdit" => {
            let mut total = DiffCount::default();
            for edit in input.get("edits")?.as_array()? {
                let one = pair(edit)?;
                total.added += one.added;
                total.removed += one.removed;
            }
            Some(total)
        }
        "Write" => Some(DiffCount {
            added: count(str_of(input, "content")?.lines().count()),
            removed: 0,
        }),
        _ => None,
    }
}

/// `old` to `new` as unified diff hunks (3 lines of context; line
/// numbers counted from the snippet's own first line).
#[must_use]
pub fn unified(old: &str, new: &str) -> String {
    let old: Vec<&str> = old.lines().collect();
    let new: Vec<&str> = new.lines().collect();
    let ops = line_ops(&old, &new);
    let mut out = String::new();
    // Group changes with their context into hunks.
    let changed: Vec<usize> = ops
        .iter()
        .enumerate()
        .filter(|(_, op)| !matches!(op, Op::Same(..)))
        .map(|(at, _)| at)
        .collect();
    let mut index = 0;
    while index < changed.len() {
        let start = changed[index].saturating_sub(CONTEXT);
        let mut end = changed[index] + 1;
        while index + 1 < changed.len() && changed[index + 1] <= end + 2 * CONTEXT {
            index += 1;
            end = changed[index] + 1;
        }
        let end = (end + CONTEXT).min(ops.len());
        let (mut old_from, mut new_from) = (None, None);
        let (mut old_len, mut new_len) = (0, 0);
        let mut body = String::new();
        for op in &ops[start..end] {
            match op {
                Op::Same(a, b) => {
                    old_from.get_or_insert(*a);
                    new_from.get_or_insert(*b);
                    old_len += 1;
                    new_len += 1;
                    body.push(' ');
                    body.push_str(old[*a]);
                }
                Op::Removed(a, b) => {
                    old_from.get_or_insert(*a);
                    new_from.get_or_insert(*b);
                    old_len += 1;
                    body.push('-');
                    body.push_str(old[*a]);
                }
                Op::Added(a, b) => {
                    old_from.get_or_insert(*a);
                    new_from.get_or_insert(*b);
                    new_len += 1;
                    body.push('+');
                    body.push_str(new[*b]);
                }
            }
            body.push('\n');
        }
        let from = |at: Option<usize>, len: usize| at.map_or(0, |at| at + usize::from(len > 0));
        let _ = writeln!(
            out,
            "@@ -{},{old_len} +{},{new_len} @@",
            from(old_from, old_len),
            from(new_from, new_len)
        );
        out.push_str(&body);
        index += 1;
    }
    out
}

/// One step of a line diff: positions in old and new.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Same(usize, usize),
    Removed(usize, usize),
    Added(usize, usize),
}

/// The line diff of `old` to `new`: their common start and end kept,
/// the middle by longest common subsequence within [`COMPARE_MAX`] cells.
fn line_ops(old: &[&str], new: &[&str]) -> Vec<Op> {
    let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let suffix = old[prefix..]
        .iter()
        .rev()
        .zip(new[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let old_mid = &old[prefix..old.len() - suffix];
    let new_mid = &new[prefix..new.len() - suffix];
    let mut ops: Vec<Op> = (0..prefix).map(|at| Op::Same(at, at)).collect();
    let (n, m) = (old_mid.len(), new_mid.len());
    if n.saturating_mul(m) <= COMPARE_MAX && n > 0 && m > 0 {
        // lengths[i][j]: the longest common run of old_mid[i..], new_mid[j..].
        let width = m + 1;
        let mut lengths = vec![0u32; (n + 1) * width];
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                lengths[i * width + j] = if old_mid[i] == new_mid[j] {
                    lengths[(i + 1) * width + j + 1] + 1
                } else {
                    lengths[(i + 1) * width + j].max(lengths[i * width + j + 1])
                };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < n && j < m {
            if old_mid[i] == new_mid[j] {
                ops.push(Op::Same(prefix + i, prefix + j));
                i += 1;
                j += 1;
            } else if lengths[(i + 1) * width + j] >= lengths[i * width + j + 1] {
                ops.push(Op::Removed(prefix + i, prefix + j));
                i += 1;
            } else {
                ops.push(Op::Added(prefix + i, prefix + j));
                j += 1;
            }
        }
        ops.extend((i..n).map(|i| Op::Removed(prefix + i, prefix + m)));
        ops.extend((j..m).map(|j| Op::Added(prefix + n, prefix + j)));
    } else {
        ops.extend((0..n).map(|i| Op::Removed(prefix + i, prefix)));
        ops.extend((0..m).map(|j| Op::Added(prefix + n, prefix + j)));
    }
    ops.extend((0..suffix).map(|k| Op::Same(old.len() - suffix + k, new.len() - suffix + k)));
    ops
}

#[cfg(test)]
#[path = "conversation_detail_tests.rs"]
mod tests;
