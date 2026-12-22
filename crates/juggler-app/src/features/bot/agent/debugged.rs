//! 0.5.11: what Bot debug log ([`crate::features::bot::debug_log`]) is
//! told about a run: the smart context once it is gathered, and each
//! step's request in its sections, with what the row cut or dropped.
//! Read only while a turn is being recorded; nothing here changes the run.

use serde_json::{Value, json};

use super::Run;
use crate::features::ai::context::Assembled;
use crate::features::bot::debug_log::note;

/// A context line's reason, as the smart context wrote it (`… (why: …)`).
fn why_of(line: &str) -> Option<&str> {
    let start = line.find("(why: ")? + "(why: ".len();
    let rest = &line[start..];
    // Up to the parenthesis that closes it.
    let mut depth = 0_i32;
    for (at, c) in rest.char_indices() {
        match c {
            '(' => depth += 1,
            ')' if depth == 0 => return Some(&rest[..at]),
            ')' => depth -= 1,
            _ => {}
        }
    }
    Some(rest)
}

impl Run<'_, '_> {
    /// A step's record, while a turn is recorded.
    pub(super) fn noted_step(&self, step: &super::StepRecord) {
        note("step", || json!({ "run": self.cx.kind, "step": step }));
    }

    /// A step's request as assembled, while a turn is recorded.
    pub(super) fn noted_sections(
        &self,
        assembled: &Assembled,
        pieces: &[crate::features::ai::context::Piece],
    ) {
        note("sections", || {
            self.debug_sections(assembled, pieces, self.note_sent.borrow().as_deref())
        });
    }

    /// A step's draft, while a turn is recorded.
    pub(super) fn noted_draft(
        &self,
        generated: &crate::features::ai::run::Generated,
        tokens: (u32, u32),
    ) {
        note("draft", || self.debug_draft(generated, tokens));
    }

    /// The smart context as gathered: each line with why it came in, the
    /// user block, `<now>`'s facts, the capability card, the thread, and
    /// the handles given before any step. Only what the run already holds
    /// (`<now>` itself is in each request's sections): nothing is read
    /// again for the log.
    pub(super) fn debug_context(&self) -> Value {
        let lines: Vec<Value> = self
            .world
            .iter()
            .map(|line| json!({ "line": line, "why": why_of(line) }))
            .collect();
        let meaning: Vec<Value> = self
            .meaning
            .as_ref()
            .map(|meaning| {
                crate::features::bot::seed::sections()
                    .iter()
                    .filter_map(|section| {
                        meaning.margin(section.key).map(|(margin, clause)| {
                            json!({ "section": section.key, "margin": margin, "clause": clause })
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        // What brought each part in: the smart context's own steps (the
        // matcher and its words, as "What Bot looked at" lists them), and
        // what it found but couldn't read now (`seeded_skipped`).
        let seeded: Vec<Value> = self
            .steps
            .iter()
            .filter(|s| s.tool.as_deref() == Some("smart_context"))
            .map(|s| json!({ "by": s.line.key, "words": s.line.args, "handles": s.refs }))
            .collect();
        json!({
            "run": self.cx.kind,
            "seeded": seeded,
            "window_tokens": self.window,
            "row_window": self.row.window,
            "row_output": self.row.output,
            "protocol": self.protocol,
            "aside": self.aside,
            // 0.5.11 (item 7): the lines' nodes the last resort may link.
            "nodes": self
                .you
                .iter()
                .chain(&self.known.held)
                .filter(|line| !line.nodes.is_empty())
                .map(|line| json!({ "line": line.text, "nodes": line.nodes }))
                .collect::<Vec<Value>>(),
            "context": lines,
            "you": crate::features::bot::keyed::texts(&self.you),
            "now_facts": self.now_facts,
            "card": self.card,
            "thread": {
                "recent": self.thread.recent,
                "talked": self.thread.talked,
                "others": self.thread.others,
            },
            "pre_issued": self.pre_issued,
            "meaning_margins": meaning,
        })
    }

    /// The request the engine is sent, whole, with the tools offered.
    pub(super) fn debug_request(
        &self,
        offered: &[super::protocol::Offered],
        request: &crate::features::ai::engine::Request,
    ) -> Value {
        json!({
            "run": self.cx.kind,
            "step": self.next_seq(),
            "offered": offered.iter().map(|o| o.name).collect::<Vec<_>>(),
            "request": request,
        })
    }

    /// What the engine gave back: its text and calls, its time and tokens.
    pub(super) fn debug_draft(
        &self,
        generated: &crate::features::ai::run::Generated,
        (tokens_in, tokens_out): (u32, u32),
    ) -> Value {
        json!({
            "run": self.cx.kind,
            "model_name": generated.model_name,
            "ms": generated.ms,
            "tokens_in": tokens_in,
            "tokens_out": tokens_out,
            "draft": generated.draft,
        })
    }

    /// One step's request as assembled: each section's text as sent, the
    /// items the row cut from each, the sections it dropped whole, and the
    /// send-back note it carries, if one.
    pub(super) fn debug_sections(
        &self,
        assembled: &Assembled,
        pieces: &[crate::features::ai::context::Piece],
        note: Option<&str>,
    ) -> Value {
        json!({
            "run": self.cx.kind,
            "step": self.next_seq(),
            "tokens": assembled.tokens,
            "sections": assembled
                .sections
                .iter()
                .map(|(name, text)| json!({ "name": name, "text": text }))
                .collect::<Vec<_>>(),
            "cut": assembled
                .cut
                .iter()
                .map(|(name, n)| json!({ "section": name, "items_cut": n }))
                .collect::<Vec<_>>(),
            "dropped": assembled.dropped,
            "budgets": assembled
                .budgets
                .iter()
                .map(|(name, budget, took)| {
                    json!({ "section": name, "budget": budget, "tokens": took })
                })
                .collect::<Vec<_>>(),
            "left_out": left_out(assembled, pieces),
            "send_back": self.retry.as_ref().map(|told| json!({ "told": told, "sent": note })),
        })
    }
}

/// The items the row left out of a step's request: every item of a
/// section dropped whole, and each item of a section the row cut that the
/// sent text no longer holds.
fn left_out(assembled: &Assembled, pieces: &[crate::features::ai::context::Piece]) -> Vec<Value> {
    let mut out = Vec::new();
    for piece in pieces {
        let dropped = assembled.dropped.contains(&piece.section);
        let cut = assembled
            .cut
            .iter()
            .any(|(name, n)| *name == piece.section && *n > 0);
        if !dropped && !cut {
            continue;
        }
        let sent = assembled.section(piece.section).unwrap_or("");
        for item in piece.items.iter().filter(|i| !i.trim().is_empty()) {
            if dropped || !sent.contains(item.trim()) {
                out.push(json!({
                    "section": piece.section,
                    "why": if dropped { "section dropped for room" } else { "cut for room" },
                    "item": item,
                }));
            }
        }
    }
    out
}

/// A tool's result as the next step reads it.
/// The engine failed a step, while a turn is recorded.
pub(super) fn failed(code: &str, ms: u64) {
    note("engine_failed", || json!({ "failure": code, "ms": ms }));
}

/// A tool's result as the next step reads it, while a turn is recorded.
pub(super) fn noted_tool(
    call: &crate::features::ai::engine::ToolCallDraft,
    ms: u64,
    out: &crate::features::ai::tools::ToolOutput,
    handles: &[String],
    block: &[String],
) {
    note("tool_result", || {
        json!({
            "tool": call.name,
            "args": super::masked_args(&call.arguments),
            "ms": ms,
            "total": out.total,
            "handles": handles,
            "facts": out.facts,
            "untrusted": out.untrusted,
            "result": block,
        })
    });
}

#[cfg(test)]
mod tests {
    use super::why_of;

    #[test]
    fn a_lines_why_is_read_to_its_closing_parenthesis() {
        assert_eq!(
            why_of("Needs you (why: asked on Home (the summary)): 2 sessions"),
            Some("asked on Home (the summary)")
        );
        assert_eq!(why_of("No reason here"), None);
    }
}
