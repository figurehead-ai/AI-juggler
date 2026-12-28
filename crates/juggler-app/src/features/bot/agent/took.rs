//! A tool's result taken into the run, and the model's `note` (§2.5)
//! (moved here from `mod.rs`, 0.5.11, the file size budget).

#[allow(
    clippy::wildcard_imports,
    reason = "the run's own module: its types and imports"
)]
use super::*;

impl Run<'_, '_> {
    pub(super) fn took(
        &mut self,
        call: &ToolCallDraft,
        key: String,
        out: crate::features::ai::tools::ToolOutput,
        ms: u64,
        sink: &mut dyn RunSink,
    ) {
        if !self.kept_card(call, out.draft.as_ref(), sink) {
            return;
        }
        let changed_nothing = self.changed_nothing(&call.name, out.draft.as_ref());
        if let Some((_, n)) = self.failures.iter_mut().find(|(t, _)| *t == call.name) {
            *n = 0;
        }
        if call.name == "spend"
            || (call.name == "records"
                && call.arguments.get("action").and_then(|a| a.as_str()) == Some("spend"))
        {
            self.spend_read = true;
        }
        // A count's or a usage reading's verdict is a fact too.
        let verdict = out.verdict.as_ref().map(ToString::to_string);
        let (facts_before, known_before) = (self.facts_seen.len(), self.refs.issued());
        for fact in out.facts.iter().chain(verdict.iter()) {
            if self.facts_seen.insert(fact.clone()) {
                self.new_facts = true;
            }
        }
        let handles: Vec<String> = out.rows.iter().map(|row| self.refs.issue(row)).collect();
        if handles.is_empty() && call.name != "answer" {
            self.read_empty = true;
        }
        self.read.extend(handles.iter().cloned());
        // A read that brings back only what the context already holds
        // says so, so the model answers (the gate: "what needs me" read
        // the same sessions four times with the needs line given).
        let already = !handles.is_empty()
            && self.refs.issued() == known_before
            && self.facts_seen.len() == facts_before;
        // A read that finds nothing after one that answered points back
        // to it (runs 42 to 46: "what's in your memory?" read about_bot,
        // then world twice, and pasted world's "Nothing found." beside
        // about_bot's own "nothing yet").
        let empty = handles.is_empty() && out.facts.is_empty() && out.quoted.is_empty();
        if empty && facts_before > 0 {
            self.last.push(
                "Already in your context: what you read earlier in this question answers it. Answer from that."
                    .to_owned(),
            );
        }
        // 0.5.7: said without the needs line (repeating it here made the
        // needs the answer of questions that weren't about them).
        if already {
            self.last.push(
                "Already in your context: these records were read earlier in this question. Answer from what you have."
                    .to_owned(),
            );
        }
        // The rows a list answer shows: the latest result the model read.
        if matches!(call.name.as_str(), "records" | "count") && !handles.is_empty() {
            self.listed.clone_from(&handles);
        }
        self.removed.extend(out.removed.iter().cloned());
        let world = self.cx.reads.world().ok();
        let offset = self.offset_with(world.as_deref());
        if let Some(world) = &world {
            for gone in &world.removed {
                if !self.removed.contains(gone) {
                    self.removed.push(gone.clone());
                }
            }
        }
        let block = prompt::result_block(
            &call.name,
            &out,
            &handles,
            &self.refs,
            self.cx.now_ms,
            offset,
        );
        debugged::noted_tool(call, ms, &out, &handles, &block);
        self.last.extend(block);
        let summary = prompt::summary(
            &out.line,
            &call.name,
            &out,
            &handles,
            &self.refs,
            self.cx.now_ms,
            offset,
        );
        self.pending.push(summary.clone());
        let (seq, said) = (self.next_seq(), prompt::read_outcome(&out, &handles));
        self.ledger.push(prompt::ledger_line(
            seq, &call.name, &out.line, said, &handles,
        ));
        self.seen.push((call.name.clone(), key, 1, summary.clone()));
        self.record(
            sink,
            StepRecord {
                kind: Some(StepKind::Tool),
                tool: Some(call.name.clone()),
                args: Some(masked_args(&call.arguments)),
                outcome: "ok".to_owned(),
                refs: handles,
                count: Some(out.total),
                summary: Some(cut_bytes(&summary, 2048)),
                ms,
                untrusted: out.untrusted,
                changed_nothing,
                line: out.line,
                ..StepRecord::default()
            },
        );
    }

    /// 0.5.11: whether `tool` drafts and keeping its result changes
    /// nothing (a card that only asks, or no card at all): it backs no
    /// claim that it was done.
    fn changed_nothing(&self, tool: &str, draft: Option<&ConfirmDraft>) -> bool {
        let drafts = self.cx.registry.specs().any(|spec| {
            spec.name == tool && spec.access == crate::features::ai::tools::Access::Draft
        });
        drafts && !draft.is_some_and(ConfirmDraft::changes_on_keep)
    }

    /// A `note` (§2.5): the model's working memory, cut, masked and
    /// guarded; refs must be issued.
    pub(super) fn note(&mut self, args: &serde_json::Value, sink: &mut dyn RunSink) {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct NoteArgs {
            text: String,
            #[serde(default)]
            refs: Vec<String>,
        }
        let call = ToolCallDraft {
            name: NOTE.to_owned(),
            arguments: args.clone(),
        };
        let Ok(note) = serde_json::from_value::<NoteArgs>(args.clone()) else {
            self.refused(
                sink,
                &call,
                &ToolError::BadArgs {
                    field: "text".to_owned(),
                    why: "is required",
                },
            );
            return;
        };
        let refs: Vec<String> = note
            .refs
            .into_iter()
            .filter(|r| !r.trim().is_empty())
            .collect();
        if let Some(unknown) = refs.iter().find(|r| self.refs.get(r).is_none()) {
            let error =
                ToolError::UnknownRef(crate::features::ai::tools::refs::shown_handle(unknown));
            self.refused(sink, &call, &error);
            return;
        }
        let masked = crate::features::ai::memory::RedactionSecrets.mask(&note.text);
        let guarded =
            crate::features::bot::guard::guard(&crate::features::bot::clean::clean(&masked));
        let text: String = guarded.cleaned.trim().chars().take(NOTE_MAX).collect();
        if text.is_empty() {
            self.refused(sink, &call, &ToolError::Refused("empty note"));
            return;
        }
        self.notes.push(Note {
            text,
            refs: refs.clone(),
        });
        self.record(
            sink,
            StepRecord {
                kind: Some(StepKind::Note),
                tool: Some(NOTE.to_owned()),
                outcome: "ok".to_owned(),
                refs,
                line: StepLine {
                    key: "noted",
                    args: Vec::new(),
                },
                ..StepRecord::default()
            },
        );
    }
}
