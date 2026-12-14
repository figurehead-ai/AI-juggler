//! 0.5.10 (Bot memory v2 §10a, AJ-E3885): what the smart context ranked
//! in and couldn't read now (what it points at is gone) is said, never
//! dropped silently: one step in What Bot looked at, counted and named.

use crate::features::ai::tools::StepLine;

use super::{Run, RunSink, StepKind, StepRecord};

impl Run<'_, '_> {
    /// 0.5.10 (Bot memory v2 §10a): what the smart context couldn't read
    /// now is a step: how many were left out, and the first few by name.
    pub(super) fn give_skipped(&mut self, sink: &mut dyn RunSink) {
        const SKIPPED_NAMED: usize = 3;
        let skipped = self.cx.reads.smart_skipped(&self.goal.question);
        let mut args = vec![skipped.len().to_string()];
        args.extend(skipped.into_iter().take(SKIPPED_NAMED));
        if args.len() == 1 {
            return;
        }
        self.record(
            sink,
            StepRecord {
                kind: Some(StepKind::Tool),
                tool: Some("smart_context".to_owned()),
                outcome: "ok".to_owned(),
                line: StepLine {
                    key: "seeded_skipped",
                    args,
                },
                ..StepRecord::default()
            },
        );
    }
}
