//! The one-card rule (split from the agent loop in 0.5.11): a conversation
//! turn keeps one card, a second report setting joins it, and the half a
//! refused card leaves unsaid is said after the answer.

use super::{Outcome, Run, RunKind, RunSink, resort};
use crate::features::ai::engine::ToolCallDraft;
use crate::features::ai::tools::{ConfirmDraft, ToolError};

impl Run<'_, '_> {
    /// A call's result taken in: its draft card, its rows issued, its
    /// block for the next step, its summary, ledger line and step.
    /// 0.5.7 (class H: "make them only about tidewater on weekdays" is
    /// two report settings): a second report setting joins the card
    /// already drafted, one card still; the same setting is replaced.
    /// Whether `card` joined it.
    fn joined_card(&mut self, card: Option<&ConfirmDraft>) -> bool {
        let (
            Some(ConfirmDraft::ReportPrefs { changes }),
            Some(ConfirmDraft::ReportPrefs { changes: more }),
        ) = (&mut self.draft, card)
        else {
            return false;
        };
        for change in more {
            changes.retain(|c| c.slot != change.slot || c.subject != change.subject);
            changes.push(change.clone());
        }
        true
    }

    /// 0.5.11 (the coordinator's reading of the refused half): what the
    /// card `refused`, a call's under the one-card rule, leaves unsaid. A
    /// second `forget` under the forget card that finds only memories on
    /// it leaves nothing; one finding another leaves "the other one"; a
    /// `forget` under another card leaves "nothing forgotten"; a
    /// `remember`, "not kept".
    fn refused_half(&self, call: &ToolCallDraft, refused: &ConfirmDraft) -> Option<&'static str> {
        if call.name == crate::features::bot::tools::forget::FORGET.name {
            return match (&self.draft, refused) {
                (
                    Some(ConfirmDraft::ForgetAsk { keys: shown, .. }),
                    ConfirmDraft::ForgetAsk { keys, .. },
                ) => (!keys.iter().all(|k| shown.contains(k))).then_some("forget_other"),
                _ => Some("forget"),
            };
        }
        (call.name == "remember").then_some("remember")
    }

    /// 0.5.11 (the coordinator's ruling: an act nobody mentions isn't
    /// allowed): the half the one-card rule refused is said, one sentence
    /// after the answer.
    pub(super) fn with_refused_half(&self, outcome: Outcome) -> Outcome {
        let Outcome::Answered(mut checked) = outcome else {
            return outcome;
        };
        if let Some(line) = self
            .card_refused
            .and_then(|half| resort::refused_half(half, self.goal.lang))
        {
            checked
                .parts
                .push(crate::features::bot::dto::BotWrittenPart {
                    text: line.to_owned(),
                    cites: Vec::new(),
                });
        }
        Outcome::Answered(checked)
    }

    /// A result's card kept (one a conversation turn at most; a second
    /// report setting joins the first); `false`: refused.
    pub(super) fn kept_card(
        &mut self,
        call: &ToolCallDraft,
        card: Option<&ConfirmDraft>,
        sink: &mut dyn RunSink,
    ) -> bool {
        if self.joined_card(card) {
            return true;
        }
        let Some(card) = card else { return true };
        if self.draft.is_some() || self.cx.kind == RunKind::Sub {
            if let Some(half) = self.refused_half(call, card) {
                self.card_refused.get_or_insert(half);
            }
            self.refused(
                sink,
                call,
                &ToolError::Refused("one card a conversation turn at most"),
            );
            return false;
        }
        self.draft = Some(card.clone());
        true
    }
}
