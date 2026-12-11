//! ADR-0040 §2.6 and §2.3: how a run's answer ends. A draft that passes
//! the check is shown. One that fails goes back to the model once, with
//! the exact part that failed and why (0.5.7: every check, not only the
//! tone ones), and the run always keeps a step for that rewrite: a budget
//! reached with a rewrite owed asks for it rather than offering a
//! background job.
//!
//! **No refusal box** (0.5.7, the maintainer: "talking to Bot should feel
//! like talking to a human assistant"). When a question's last draft still
//! fails, the user sees, in this order: the checked first draft (its tone
//! checks off: the 0.5.6 ruling); else the sentences of the last draft,
//! then of the first, that pass on their own (the failing ones dropped);
//! else Bot says what it found, its records as linked rows ("Here's what
//! I found:"), or what it read about itself. The real engine's runs
//! decided the order: last-draft sentences first showed "what needs me"
//! as its lone clarifying question where the first draft answered it.
//! Other runs (sub-agents, background jobs, reports) end as before: their
//! callers read [`Outcome::Unchecked`] and [`Outcome::Budget`].

use super::answer::{self, CheckCx, Checked, Refusal};
use super::budget::{Reached, RunKind};
use super::protocol::{self, ANSWER, Holds};
use super::{Next, Outcome, Run, RunSink, StepKind, StepRecord, masked_args};
use crate::features::ai::tools::{ConfirmDraft, StepLine};
use crate::features::bot::dto::{BotLang, BotWrittenPart};

/// The most records "Here's what I found:" shows (the rest are a list's
/// "Show all" on their own screen).
const FOUND_MAX: usize = 8;

/// The most of Bot's own facts shown when it found no record.
const FACTS_MAX: usize = 3;

impl Run<'_, '_> {
    /// The answer's check (§2.6): shown, sent back once with what failed,
    /// or (a question's) the best of what checks.
    pub(super) fn answer(&mut self, args: &serde_json::Value, sink: &mut dyn RunSink) -> Next {
        match self.check(args) {
            Ok(checked) => {
                let refs = self.checked_refs(&checked);
                self.record_answer(sink, args, "answer", &refs);
                Next::Done(Outcome::Answered(checked))
            }
            Err(refusal) => {
                self.record_answer(sink, args, refusal.code(), &[]);
                if self.answer_failed {
                    return Next::Done(self.settled(
                        sink,
                        Some(args),
                        Outcome::Unchecked(refusal.code()),
                    ));
                }
                self.answer_failed = true;
                self.redraft_only = rewords(refusal);
                self.retry = Some(self.told(args, refusal));
                let first = self.with_cx(false, true, |cx| answer::check(args, cx)).ok();
                // 0.5.7 (P1, must 6, 30 and 37: the forced step kept "I'm
                // not sure what you mean" though what was found answers):
                // a question back is never the fallback, only the last
                // resort before "I couldn't find anything".
                if matches!(refusal, Refusal::ReadFirst | Refusal::AskedBack) {
                    self.asked_back = first;
                } else if refusal != Refusal::Language {
                    // 0.5.8 (the gate: "Zeige meine Sitzungen." showed the
                    // English first draft after the German redraft failed
                    // another check): a draft in the wrong language is
                    // never the one shown.
                    self.fallback = first;
                }
                self.first_draft = Some(args.clone());
                Next::Again
            }
        }
    }

    /// What a run ends on when its last draft failed (or none came):
    /// the checked first draft; then, for a question, the sentences that
    /// pass, then what it found; else `otherwise` (a sub-agent's, a
    /// background job's or a report's caller reads it).
    fn settled(
        &mut self,
        sink: &mut dyn RunSink,
        last: Option<&serde_json::Value>,
        otherwise: Outcome,
    ) -> Outcome {
        let kept = match last {
            Some(args) => self.kept_draft(args),
            None => self.fallback.take().map(|c| (c, "answer_first_draft")),
        };
        if let Some((kept, code)) = kept {
            let refs = self.checked_refs(&kept);
            self.record_answer(sink, last.unwrap_or(&serde_json::Value::Null), code, &refs);
            return Outcome::Answered(kept);
        }
        if self.cx.kind != RunKind::Turn {
            return otherwise;
        }
        let drafts: Vec<serde_json::Value> =
            last.into_iter().chain(&self.first_draft).cloned().collect();
        for draft in &drafts {
            let passing = self.with_cx(true, true, |cx| {
                super::partial::passing(draft, cx).filter(|c| {
                    !answer::asks_back_only(c.parts.iter().map(|p| p.text.as_str()), cx.sense)
                })
            });
            if let Some(passing) = passing {
                let refs = self.checked_refs(&passing);
                self.record_answer(sink, draft, "answer_passing", &refs);
                return Outcome::Answered(passing);
            }
        }
        // Class C: a draft that counted a kind code counted ends on code's
        // own sentence for it, never on "I couldn't find anything". 0.5.8
        // (the gate: "what is 3+5" drafted "You have 4 accounts." off the
        // card and ended on "You have 1 account."): never on a turn whose
        // meaning is aside; a general answer is never a record count.
        if let Some(counted) = drafts
            .iter()
            .filter(|_| !self.aside)
            .find_map(|d| answer::count_spoken(&answer::draft_words(d), &self.counts))
        {
            let checked = Checked {
                parts: vec![BotWrittenPart {
                    text: counted.sentence.clone(),
                    cites: counted.cites.clone(),
                }],
                rows: counted.rows.clone(),
                general: counted.rows.is_empty(),
            };
            let refs = self.checked_refs(&checked);
            self.record_answer(sink, &serde_json::Value::Null, "answer_count", &refs);
            return Outcome::Answered(checked);
        }
        let found = self.found();
        if found.rows.is_empty()
            && self.about_facts.is_empty()
            && let Some(asked) = self.asked_back.take()
        {
            let refs = self.checked_refs(&asked);
            self.record_answer(sink, &serde_json::Value::Null, "answer_asked_back", &refs);
            return Outcome::Answered(asked);
        }
        let refs = self.checked_refs(&found);
        self.record_answer(sink, &serde_json::Value::Null, "answer_found", &refs);
        Outcome::Answered(found)
    }

    /// What the run found, in Bot's own words: the records it read as
    /// linked rows under "Here's what I found:" (the last list first);
    /// else what it read about itself; else that it found nothing.
    fn found(&self) -> Checked {
        let de = self.goal.lang == BotLang::De;
        let mut handles: Vec<String> = self.listed.clone();
        for at in 0..self.refs.rows().count() {
            let handle = format!("r{}", at + 1);
            if self.read.contains(&handle) && !handles.contains(&handle) {
                handles.push(handle);
            }
        }
        let rows: Vec<_> = handles
            .iter()
            .filter_map(|h| self.refs.row(h).cloned())
            .take(FOUND_MAX)
            .collect();
        if !rows.is_empty() {
            let cites = (1..=rows.len())
                .filter_map(|n| u32::try_from(n).ok())
                .collect();
            return Checked {
                parts: vec![BotWrittenPart {
                    text: if de {
                        "Das habe ich gefunden:"
                    } else {
                        "Here's what I found:"
                    }
                    .to_owned(),
                    cites,
                }],
                rows,
                general: false,
            };
        }
        let mut parts: Vec<BotWrittenPart> = self
            .about_facts
            .iter()
            .take(FACTS_MAX)
            .map(|fact| BotWrittenPart {
                text: fact.clone(),
                cites: Vec::new(),
            })
            .collect();
        if parts.is_empty() {
            parts.push(BotWrittenPart {
                text: if de {
                    "Dazu habe ich nichts gefunden."
                } else {
                    "I couldn't find anything on that."
                }
                .to_owned(),
                cites: Vec::new(),
            });
        }
        Checked {
            parts,
            rows: Vec::new(),
            general: true,
        }
    }

    fn record_answer(
        &mut self,
        sink: &mut dyn RunSink,
        args: &serde_json::Value,
        outcome: &str,
        refs: &[String],
    ) {
        self.record(
            sink,
            StepRecord {
                kind: Some(StepKind::Answer),
                tool: Some(ANSWER.to_owned()),
                args: (!args.is_null()).then(|| masked_args(args)),
                outcome: outcome.to_owned(),
                refs: refs.to_vec(),
                line: StepLine {
                    key: "answered",
                    args: Vec::new(),
                },
                ..StepRecord::default()
            },
        );
    }

    /// The handles an answer cites, for its step row.
    fn checked_refs(&self, checked: &Checked) -> Vec<String> {
        checked
            .rows
            .iter()
            .filter_map(|row| {
                self.refs.handle_of(
                    crate::features::ai::tools::RefKind::of_row(row.kind),
                    &row.id,
                )
            })
            .collect()
    }

    /// The send-back: the check's reason, the model's own draft quoted,
    /// and the exact part to change with what is wrong in it (0.5.7:
    /// every check names its phrase), so the retry gives the same answer
    /// without it instead of starting over.
    fn told(&self, args: &serde_json::Value, refusal: Refusal) -> String {
        if let Some(split) = (refusal == Refusal::Unlisted)
            .then(|| answer::unlisted_said(&answer::draft_words(args), &self.counts))
            .flatten()
        {
            return split;
        }
        if let Some(against) = (refusal == Refusal::ReadBack)
            .then(|| {
                let draft = answer::draft_words(args);
                super::read_back::against(
                    [draft.as_str()],
                    &self.given_text(),
                    self.with_cx(true, false, |cx| cx.judge.act_asked),
                )
            })
            .flatten()
        {
            let draft = answer::draft_words(args);
            return format!(
                "{} Your draft: \u{201c}{draft}\u{201d} Write the same answer, everything else kept, with only that changed.",
                against.told()
            );
        }
        let reason = refusal.told();
        let tone = matches!(
            refusal,
            Refusal::Hedge
                | Refusal::Zero
                | Refusal::AfterAsk
                | Refusal::Dump
                | Refusal::ThirdPerson
                | Refusal::NotYet
        );
        let flagged = tone
            .then(|| self.with_cx(true, false, |cx| answer::flagged(args, cx)))
            .flatten()
            .map(|item| (item, None))
            .or_else(|| {
                self.with_cx(true, false, |cx| super::partial::failing_part(args, cx))
                    .map(|(part, what)| (part, Some(what).filter(|w| w != reason)))
            });
        let draft = answer::draft_words(args);
        match flagged {
            // Asked to act: the disclaimer is kept and mended, never
            // dropped (must 38: "without that problem" took it out).
            Some((part, _)) if refusal == Refusal::NotYet => format!(
                "{reason} Your draft: \u{201c}{draft}\u{201d} The part to mend, never drop: \u{201c}{part}\u{201d}. Say it with \u{201c}yet\u{201d}, then where they do it; keep the rest that answers."
            ),
            Some((part, what)) => format!(
                "{reason} Your draft: \u{201c}{draft}\u{201d} The part to change: \u{201c}{part}\u{201d}{}. Write the same answer without that problem.",
                what.map(|w| format!(" \u{2014} {}", w.trim_end_matches('.')))
                    .unwrap_or_default()
            ),
            None => format!("{reason} Your draft: \u{201c}{draft}\u{201d}"),
        }
    }

    fn check(&self, args: &serde_json::Value) -> Result<Checked, Refusal> {
        self.check_with(args, true)
    }

    /// The check, its tone checks on or off (off: the forced last step,
    /// the first draft kept as the fallback).
    fn check_with(&self, args: &serde_json::Value, tone: bool) -> Result<Checked, Refusal> {
        self.with_cx(tone, false, |cx| answer::check(args, cx))
    }

    /// The check's context: tone checks on or off, and whether this is the
    /// first draft kept as the fallback after a send-back.
    pub(super) fn with_cx<T>(
        &self,
        tone: bool,
        fallback: bool,
        f: impl FnOnce(&CheckCx<'_>) -> T,
    ) -> T {
        let world = self.cx.reads.world().ok();
        let names = world
            .as_ref()
            .map(|w| crate::features::bot::general::record_names(w, &self.goal.question))
            .unwrap_or_default();
        let accounts = world
            .as_ref()
            .map(|w| w.accounts.clone())
            .unwrap_or_default();
        let work_names: Vec<String> = world
            .as_ref()
            .map(|w| {
                w.sessions
                    .iter()
                    .chain(&w.tasks)
                    .map(|r| {
                        r.title
                            .split(" \u{b7} ")
                            .next()
                            .unwrap_or(&r.title)
                            .to_owned()
                    })
                    .collect()
            })
            .unwrap_or_default();
        let env = self.environment();
        f(&CheckCx {
            refs: &self.refs,
            lang: self.goal.lang,
            work_names: &work_names,
            question: &self.goal.question,
            names: &names,
            env: &env,
            removed: &self.removed,
            usage: self.usage.as_ref(),
            counts: &self.counts,
            facts_read: &self.facts_read,
            given: &self.given_text(),
            read: &self.sent().replace(&self.now_line(), ""),
            listed: &self.listed,
            memory_drafted: matches!(
                self.draft,
                Some(ConfirmDraft::Remember { .. } | ConfirmDraft::Forget { .. })
            ),
            judge: answer::Judge {
                can_act: self.cx.registry.specs().any(|spec| spec.access.acts()),
                tone,
                fallback,
                // The final bank (must 19: "forget that" ran forget, and
                // "Done, I've forgotten the feed thing" went back as
                // can't-yet, the project menu's "Forget…" matched by its
                // word): a turn where Bot drafted its own card acted.
                act_asked: crate::features::bot::acting::asks_to_act(&self.goal.question)
                    && self.draft.is_none()
                    && self
                        .sent()
                        .contains(crate::features::bot::abilities::LINE_HEAD),
                // The prompt as sent (never the instructions, where the
                // example itself is).
                example_unseen: !self
                    .given_text()
                    .to_lowercase()
                    .contains(super::prompt::ACT_EXAMPLE_PLACE),
                aside: self.aside,
            },
            accounts: &accounts,
            account_total: (!self.aside).then_some(accounts.len()),
            asked: &crate::features::ai::world::questions::asked_questions(&self.world),
            sense: &super::sense::Sense::new(self.model, self.goal.lang, &self.sensed),
            follow_up: !self.goal.thread.talked.is_empty(),
            nothing_read: self.read.is_empty()
                && self.facts_read.is_empty()
                && self.counts.len() <= self.card_counts,
            grounds: super::counted::Grounds {
                spend: self.spend_read,
                zero_unread: self.read_refused && !self.read_empty,
            },
        })
    }

    /// 0.5.6: everything the last step was shown that a plain reply may
    /// say (the prompt as sent: the screen, the card, the smart context,
    /// the results, the conversation) and now.
    fn given_text(&self) -> String {
        // P4 (must 4): the send-back is left out of what was sent, but the
        // count it gives to say is code's own words, and given (the retry
        // that said it, pools' names and all, was cut as ungrounded).
        let counted = self
            .retry
            .as_deref()
            .and_then(|told| told.split_once(super::counted::SAY_AS_COUNTED))
            .map_or("", |(_, said)| said);
        format!("{}\n{}\n{counted}", self.sent(), self.now_line())
    }

    /// The prompt as last sent, the send-back left out: it quotes the
    /// model's own draft, never something the answer may rest on (0.5.7:
    /// a miscount quoted back made its own number "given").
    fn sent(&self) -> String {
        match &self.retry {
            Some(told) => self
                .shown
                .replace(&format!("Note from AI Juggler: {told}"), ""),
            None => self.shown.clone(),
        }
    }

    /// The forced last step (§2.3): long work offers the background job
    /// (a foreground question with no rewrite owed); otherwise one step
    /// with only `answer` offered, checked like any answer (its tone
    /// checks off), then [`Self::settled`].
    pub(super) fn forced(&mut self, sink: &mut dyn RunSink, reached: Option<Reached>) -> Outcome {
        let long = reached.is_some_and(|r| r != Reached::Errors)
            && self.called_tools
            && !self.answer_failed;
        if long && self.cx.kind == RunKind::Turn {
            self.draft = Some(ConfirmDraft::BackgroundJob);
            self.record(
                sink,
                StepRecord {
                    kind: Some(StepKind::Stop),
                    outcome: "offer_job".to_owned(),
                    ..StepRecord::default()
                },
            );
            return Outcome::OfferJob;
        }
        let holds = Holds {
            window: self.window,
            on_device: self.cx.on_device,
            answer_only: true,
            checks: super::protocol::answered_checks(&self.world),
            ..Holds::default()
        };
        let offered = protocol::offer(self.cx.registry, holds, &self.out);
        let why = reached.unwrap_or(Reached::Steps);
        // Never nothing when a checked answer exists (the coordinator's
        // ruling; run 43: the wall ran out on the forced step after a
        // sent-back draft, and the checked first draft was lost).
        let calls = match self.generate(&offered, sink) {
            Ok(calls) => calls,
            Err(Outcome::Stopped) => return Outcome::Stopped,
            Err(_) => return self.settled(sink, None, Outcome::Budget(why)),
        };
        let Some(call) = calls.iter().find(|c| c.name == ANSWER) else {
            return self.settled(sink, None, Outcome::Budget(why));
        };
        match self.check_with(&call.arguments, false) {
            Ok(checked) => {
                let refs = self.checked_refs(&checked);
                self.record_answer(sink, &call.arguments, "answer", &refs);
                Outcome::Answered(checked)
            }
            Err(refusal) => {
                self.record_answer(sink, &call.arguments, refusal.code(), &[]);
                // A question's last draft may still show its passing
                // sentences; other runs keep the first draft or end.
                let args = call.arguments.clone();
                let last = (self.cx.kind == RunKind::Turn).then_some(&args);
                self.settled(sink, last, Outcome::Budget(why))
            }
        }
    }
}

/// 0.5.7 (turn budget): whether a refused draft needs only rewording (its
/// facts hold; its form doesn't), so its one redraft needs no read. One
/// that cites or states what nothing read holds may read first.
const fn rewords(refusal: Refusal) -> bool {
    matches!(
        refusal,
        Refusal::Shape
            | Refusal::Dump
            | Refusal::Hedge
            | Refusal::Miscount
            | Refusal::Zero
            | Refusal::AfterAsk
            | Refusal::ThirdPerson
            | Refusal::Unlisted
            | Refusal::ReadBack
            | Refusal::NotYet
            | Refusal::Acting
            | Refusal::Internals
    )
}
