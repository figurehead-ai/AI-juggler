//! ADR-0040 §2.6 and §2.3: how a run's answer ends. A draft that passes
//! the check is shown. One that fails goes back to the model once, with
//! the exact part that failed and why (0.5.7: every check, not only the
//! tone ones), and the run always keeps a step for that rewrite: a budget
//! reached with a rewrite owed asks for it rather than offering a
//! background job.
//!
//! **No refusal box** (0.5.7, the maintainer: "talking to Bot should feel
//! like talking to a human assistant"), and **the model writes every
//! answer** (Bot v3, principle 1). When a question's last draft still
//! fails, the user sees, in this order: the sentences of the last draft,
//! then of the first, that pass on their own (the failing ones dropped);
//! else the records the run found as linked rows
//! under one neutral lead line ([`super::resort`]); else the model's own
//! last draft if it passes the hard checks; else one short line that Bot
//! couldn't answer. Code writes no sentence about the records, makes no
//! second call and picks no fixed reply by the question's words. 0.5.9: **a
//! draft the check refused never ships** as it stands; 0.5.10 (run 10):
//! nor does a sentence saying a claim a send-back refused ([`refused`]).
//! Other runs (sub-agents, background jobs, reports) end as before: their
//! callers read [`Outcome::Unchecked`] and [`Outcome::Budget`].

use super::answer::{self, CheckCx, Checked, Refusal};
use super::budget::{Reached, RunKind};
use super::protocol::{self, ANSWER, Holds};
use super::{Next, Outcome, Run, RunSink, StepKind, StepRecord, masked_args};
use crate::features::ai::tools::{ConfirmDraft, StepLine};
use crate::features::bot::dto::{BotLang, BotWrittenPart};

#[path = "refused.rs"]
mod refused;

#[path = "tiers.rs"]
mod tiers;

pub(super) use tiers::{Kept, REDRAFTS};

#[cfg(test)]
#[path = "known_tests.rs"]
mod known_tests;

/// The most records the last resort shows (the rest are a list's "Show
/// all" on their own screen).
const FOUND_MAX: usize = 8;

/// 0.5.11 (item 7): the most habits the last resort of a turn about the
/// user links, before this week's projects: the card's own few strongest.
const HABITS_MAX: usize = crate::features::bot::user_card::NOTICED_MAX;

/// Where a last resort that found nothing ends ([`Run::resort`]).
enum Resort {
    /// Step 1: the records the question's own seeds found.
    Seeded(Vec<String>),
    /// Step 1: a guide passage the question's seeds found, with nothing
    /// to link.
    Passage,
    /// Step 2: what the request held of the user.
    User(Vec<crate::features::ai::tools::Row>),
    /// Step 3: nothing.
    Nothing,
}

/// 0.5.11: a check's verdict, for Bot debug log (only while a turn is
/// recorded): `pass`, or the refusal's code and its reason.
fn verdict_noted(refusal: Option<Refusal>, tone: bool) {
    crate::features::bot::debug_log::note("check", || {
        serde_json::json!({
            "verdict": refusal.map_or("pass", Refusal::code),
            "reason": refusal.map(Refusal::told),
            "tone_checks": tone,
        })
    });
}

impl Run<'_, '_> {
    /// The answer's check (§2.6): shown, sent back once with what failed,
    /// or (a question's) the best of what checks. A chat turn's draft is
    /// read by the check and §3.6's tiers together ([`tiers`]).
    pub(super) fn answer(&mut self, args: &serde_json::Value, sink: &mut dyn RunSink) -> Next {
        if self.cx.kind == RunKind::Turn {
            return self.turn_answer(args, sink, true, true);
        }
        // 0.5.10 (run 11, the coordinator's ruling): the walk's first step,
        // a pause and a skip are code's words, whatever the model wrote.
        if let Some(fixed) = self.setup_said(sink, true) {
            return Next::Done(Outcome::Answered(fixed));
        }
        let checked = self.check(args);
        verdict_noted(checked.as_ref().err().copied(), true);
        match checked {
            Ok(checked) => {
                // 0.5.10 (run 11): a redraft that mended nothing its
                // send-back asked never posts as it stands.
                if self.answer_failed
                    && let Some(refusal) = self.unmended(args)
                {
                    self.record_answer(sink, args, refusal.code(), &[]);
                    return Next::Done(self.settled_unmended(sink, refusal, checked));
                }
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
                // 0.5.9 (the coordinator's ruling, rows 65 and 66): a
                // redraft keeps every tool (remember, about_bot, the
                // reads): what the send-back asks may need one.
                self.redraft_only = false;
                self.retry = Some(self.told(args, refusal));
                // A sub-agent's, a background job's or a report's run keeps
                // its checked first draft for its caller; a chat turn never
                // shows a refused draft (0.5.9). Never a question back
                // (0.5.7) nor a draft in the wrong language (0.5.8).
                // 0.5.10 (run 10): never a claim refused, whose tone-off
                // check could let it through (a read denied).
                if self.cx.kind != RunKind::Turn
                    && !refused::of_a_claim(refusal)
                    && !matches!(
                        refusal,
                        Refusal::ReadFirst | Refusal::AskedBack | Refusal::Language
                    )
                {
                    self.fallback = self.with_cx(false, true, |cx| answer::check(args, cx)).ok();
                }
                self.first_draft = Some(args.clone());
                Next::Again
            }
        }
    }

    /// What a run ends on when its last draft failed (or none came):
    /// the checked first draft; then, for a question, the sentences that
    /// pass, then the last resort ([`super::resort`]); else `otherwise` (a
    /// sub-agent's, a background job's or a report's caller reads it).
    pub(super) fn settled(
        &mut self,
        sink: &mut dyn RunSink,
        last: Option<&serde_json::Value>,
        otherwise: Outcome,
    ) -> Outcome {
        // Bot v3 §3.6: a chat turn settles on its kept drafts.
        if self.cx.kind == RunKind::Turn {
            return self.turn_settled(sink);
        }
        let outcome = self.settled_on(sink, last, otherwise);
        // 0.5.10 (run 12): a question's reply never ends on a lead-in
        // alone over some of what it found ("Here's what I found:" over 2
        // of 3 tasks): the last resort shows every record found.
        match outcome {
            Outcome::Answered(checked)
                if self.cx.kind == RunKind::Turn
                    && super::found::lead_in_only(
                        checked.parts.iter().map(|p| p.text.as_str()),
                    ) =>
            {
                Outcome::Answered(self.last_resort().0)
            }
            other => other,
        }
    }

    fn settled_on(
        &mut self,
        sink: &mut dyn RunSink,
        last: Option<&serde_json::Value>,
        otherwise: Outcome,
    ) -> Outcome {
        // 0.5.10 (run 10, 127 and 185): the claims this run's drafts were
        // refused for, judged as the first draft was; a redraft saying one
        // of the first draft's again never shows it.
        if let Some(fixed) = self.setup_said(sink, true) {
            return Outcome::Answered(fixed);
        }
        let first = self.first_draft.clone();
        let (refused, repeated) = self.with_cx(true, false, |cx| {
            let refused = refused::claims_refused(last.into_iter().chain(&first), cx);
            let repeated = last
                .zip(first.as_ref())
                .is_some_and(|(last, first)| refused::repeats(last, first, cx));
            (refused, repeated)
        });
        // 0.5.11 (D-200, the reviewers' q5: a refused draft said again had
        // its first sentence cut and the rest shown): a repeat of a
        // refused claim ends on the last resort below, never on a part of
        // the draft.
        let kept = match last {
            Some(args) if !repeated => self.kept_draft(args),
            _ => self.fallback.take().map(|c| (c, "answer_first_draft")),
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
        // 0.5.11 (D-200, the reviewer on 40669b279): a chat turn's two
        // refused drafts never post a part of either (the sentences that
        // passed, `answer_passing`, were the same cut as the one left
        // after a repeat): the last resort below. Reports and background
        // runs returned above, unchanged.
        // A setup step taken this turn ends on code's words for it, never
        // on what the run found (AJ-E3888).
        if let Some(setup) = self.setup_said(sink, false) {
            return Outcome::Answered(setup);
        }
        // Bot v3 §3.6: the last resort. The records found, as linked rows
        // under one neutral line.
        let handles = self.resort_handles(&drafts);
        if !handles.is_empty() {
            let found = self.with_rows(&handles);
            let refs = self.checked_refs(&found);
            self.record_answer(sink, &serde_json::Value::Null, "answer_found", &refs);
            return Outcome::Answered(found);
        }
        if let Some(own) = self.own_draft(sink, &drafts, &refused) {
            return Outcome::Answered(own);
        }
        // 0.5.11 (item 7): what the question's own seeds found, else what
        // the request held of the user, else the one fixed line.
        let (out, code) = self.resort_end();
        let refs = self.checked_refs(&out);
        self.record_answer(sink, &serde_json::Value::Null, code, &refs);
        Outcome::Answered(out)
    }

    /// Code's own words for the setup step taken this turn (only a
    /// [`crate::features::bot::setup::fixed`] one when `fixed_only`),
    /// recorded as the answer; `None` when no such step was taken.
    fn setup_said(&mut self, sink: &mut dyn RunSink, fixed_only: bool) -> Option<Checked> {
        let Some(ConfirmDraft::Setup { act }) = &self.draft else {
            return None;
        };
        if fixed_only && !crate::features::bot::setup::fixed(act) {
            return None;
        }
        let setup = Checked {
            parts: vec![BotWrittenPart {
                text: crate::features::bot::setup::said(act),
                cites: Vec::new(),
            }],
            rows: Vec::new(),
            general: true,
        };
        self.record_answer(sink, &serde_json::Value::Null, "answer_setup", &[]);
        Some(setup)
    }

    /// The last resort's records: those the run found; else, for a draft
    /// that counted a kind, the records code counted (never code's
    /// sentence for the count).
    fn resort_handles(&self, drafts: &[serde_json::Value]) -> Vec<String> {
        let handles = self.found_handles();
        if !handles.is_empty() {
            return handles;
        }
        drafts
            .iter()
            .find_map(|d| {
                answer::count_spoken(&answer::draft_words(d), &self.counts)
                    .filter(|counted| !counted.rows.is_empty())
            })
            .map(|counted| self.handles_of(&counted.rows))
            .unwrap_or_default()
    }

    /// Nothing found: the model's own last draft, then its first, when it
    /// passes the hard checks (the tone and relevance send-backs off),
    /// recorded as the answer. Never one refused for a claim it makes (a
    /// fact, a count or a name nothing holds, a count said to small talk:
    /// 0.5.9's "thx" answered with the user card) nor for its language,
    /// and never only a question back.
    fn own_draft(
        &mut self,
        sink: &mut dyn RunSink,
        drafts: &[serde_json::Value],
        refused: &[Refusal],
    ) -> Option<Checked> {
        for draft in drafts {
            let claims = self.with_cx(true, false, |cx| {
                answer::check(draft, cx)
                    .err()
                    .is_some_and(|r| refused::of_a_claim(r) || r == Refusal::Language)
                    || !refused::claiming(draft, refused, cx).is_empty()
            });
            if claims {
                continue;
            }
            let own = self.with_cx(false, true, |cx| {
                answer::check(draft, cx).ok().filter(|c| {
                    !answer::asks_back_only(c.parts.iter().map(|p| p.text.as_str()), cx.sense)
                })
            });
            if let Some(own) = own {
                let refs = self.checked_refs(&own);
                self.record_answer(sink, draft, "answer_draft", &refs);
                return Some(own);
            }
        }
        None
    }

    /// Bot v3 §3.6: the last resort without a draft, with its answer
    /// step's outcome. The records found under one neutral line; else
    /// [`Self::resort_end`].
    pub(super) fn last_resort(&self) -> (Checked, &'static str) {
        let handles = self.found_handles();
        if handles.is_empty() {
            self.resort_end()
        } else {
            (self.with_rows(&handles), "answer_found")
        }
    }

    /// Bot v3 §3.6 (0.5.11, item 7: "What's your picture of me?" ended on
    /// the bare line while the request held the user's habits and
    /// projects): the last resort when the run found nothing, in the
    /// reviewer's order ([`Self::resort`]), with its answer step's
    /// outcome. Code never writes the answer (D-200): the rows go under
    /// the one neutral lead line, or the one fixed line says Bot couldn't
    /// answer.
    fn resort_end(&self) -> (Checked, &'static str) {
        match self.resort() {
            Resort::Seeded(handles) => (self.with_rows(&handles), "answer_found"),
            Resort::User(rows) => (self.led(rows), "answer_known"),
            Resort::Passage | Resort::Nothing => (self.unanswered(), "answer_none"),
        }
    }

    /// Which step the last resort ends on when the run found nothing, by
    /// what the request already holds and the question's meaning, never
    /// its words. Bot debug log notes it.
    ///
    /// 1. What the question's own seeds found: the records the smart
    ///    context's sections brought in for it (what needs the user, the
    ///    Accounts' room, …), linked; a guide passage (a how-to) has
    ///    nothing to link, so the fixed line, never the user's records.
    /// 2. **A temporary rule** (the reviewer's for try 2; removed in group
    ///    1, where the last resort lists the request's own top lines with
    ///    handles in the ranking's order): only when they found nothing,
    ///    the turn isn't clearly aside ([`super::sense::clearly_aside`])
    ///    and the user section or Bot's memory topic is on top of every
    ///    section and feature ([`super::sense::user_or_memory_leads`]):
    ///    what the request held of the user ([`Self::known_rows`]).
    /// 3. Otherwise nothing: the fixed line. So with no embeddings, or in
    ///    another language, the fixed line (an open point).
    fn resort(&self) -> Resort {
        use super::sense;
        use crate::features::bot::tools::guide;
        let seeded = self.seeded_handles();
        let (question, lang) = (&self.goal.question, self.goal.lang);
        let held = self
            .world
            .iter()
            .any(|line| line.starts_with(guide::PASSAGE_LEAD));
        let clear = held && guide::clear_answer(question, self.meaning.as_ref());
        // Any passage counts (the reviewer's "a guide passage for a
        // how-to": "how do I pair another Mac?" ranks the user first, and
        // its passage isn't the guide's clear answer).
        let passage = held;
        let aside =
            seeded.is_empty() && !passage && sense::clearly_aside(self.model, question, lang);
        let lead = (seeded.is_empty() && !passage && !aside)
            .then(|| sense::user_or_memory_leads(self.model, question, lang))
            .flatten();
        let resort = if !seeded.is_empty() {
            Resort::Seeded(seeded)
        } else if passage {
            Resort::Passage
        } else if lead.is_some_and(sense::Lead::user_or_memory_on_top) {
            let rows = self.known_rows();
            if rows.is_empty() {
                Resort::Nothing
            } else {
                Resort::User(rows)
            }
        } else {
            Resort::Nothing
        };
        crate::features::bot::debug_log::note("last_resort", || {
            let (step, linked): (u8, Vec<&str>) = match &resort {
                Resort::Seeded(handles) => (1, handles.iter().map(String::as_str).collect()),
                Resort::Passage => (1, Vec::new()),
                Resort::User(rows) => (2, rows.iter().map(|r| r.title.as_str()).collect()),
                Resort::Nothing => (3, Vec::new()),
            };
            serde_json::json!({
                "step": step,
                "seeded": !matches!(resort, Resort::User(_) | Resort::Nothing),
                // The guide's passage the request held, and whether the
                // guide is the question's clear answer.
                "passage": held,
                "passage_place": self.world.iter().find_map(|line| {
                    line.strip_prefix(guide::PASSAGE_LEAD)?
                        .split(" (")
                        .next()
                        .map(str::trim)
                }),
                "guide_clear": clear,
                "faq": self
                    .world
                    .iter()
                    .any(|line| line.starts_with(guide::faq::FAQ_LEAD)),
                "clearly_aside": aside,
                "lead": lead,
                "linked": linked,
            })
        });
        resort
    }

    /// The handles the smart context's sections gave the question before
    /// any read (its `seeded_*` steps: what needs the user, the Accounts'
    /// room, what shipped, …), in their order, each naming a record.
    fn seeded_handles(&self) -> Vec<String> {
        let mut handles: Vec<String> = Vec::new();
        for step in self.steps.iter().filter(|step| {
            step.tool.as_deref() == Some("smart_context") && step.line.key.starts_with("seeded_")
        }) {
            for handle in &step.refs {
                let named = self
                    .refs
                    .row(handle)
                    .is_some_and(|row| !row.title.trim().is_empty());
                if named && !handles.contains(handle) {
                    handles.push(handle.clone());
                }
            }
        }
        handles.truncate(FOUND_MAX);
        handles
    }

    /// The records the request named of the user, by the node keys their
    /// lines carry ([`crate::features::bot::keyed`]), each group in the
    /// request's order (`<user>`, then `<context>`): what they told Bot
    /// first, then what Bot noticed of them (their habits, each named with
    /// its count; at most [`HABITS_MAX`]), then the records those lines
    /// name (this week's projects), [`FOUND_MAX`] in all.
    fn known_rows(&self) -> Vec<crate::features::ai::tools::Row> {
        use crate::features::bot::keyed::of_a_record;
        let mut nodes: Vec<String> = Vec::new();
        for node in self
            .you
            .iter()
            .chain(&self.known.held)
            .flat_map(|line| &line.nodes)
        {
            if !nodes.contains(node) {
                nodes.push(node.clone());
            }
        }
        let (records, memories): (Vec<String>, Vec<String>) =
            nodes.into_iter().partition(|node| of_a_record(node));
        let (told, mut noticed): (Vec<_>, Vec<_>) = self
            .cx
            .reads
            .node_rows(&memories)
            .into_iter()
            .partition(|row| !row.noticed);
        noticed.truncate(HABITS_MAX);
        let mut rows = told;
        rows.extend(noticed);
        rows.extend(self.cx.reads.node_rows(&records));
        rows.retain(|row| !row.title.trim().is_empty());
        rows.truncate(FOUND_MAX);
        rows
    }

    /// The one fixed line when nothing passed and nothing was found: an
    /// error state in the turn's language, never an answer; on a turn that
    /// shows the forget card, the card's own question (0.5.11).
    fn unanswered(&self) -> Checked {
        Checked {
            parts: vec![BotWrittenPart {
                text: self
                    .forget_card_shown()
                    .map_or(super::resort::unanswered(self.goal.lang), |several| {
                        super::resort::card_question_for(several, self.goal.lang)
                    })
                    .to_owned(),
                cites: Vec::new(),
            }],
            rows: Vec::new(),
            general: true,
        }
    }

    /// The records `handles` name, as linked rows (at most
    /// [`FOUND_MAX`]) under the neutral lead line in the turn's language.
    fn with_rows(&self, handles: &[String]) -> Checked {
        let rows: Vec<_> = handles
            .iter()
            .filter_map(|h| self.refs.row(h).cloned())
            .filter(|row| !row.title.trim().is_empty())
            .take(FOUND_MAX)
            .collect();
        self.led(rows)
    }

    /// `rows` under the neutral lead line in the turn's language.
    fn led(&self, rows: Vec<crate::features::ai::tools::Row>) -> Checked {
        Checked {
            parts: vec![BotWrittenPart {
                text: super::resort::lead(self.goal.lang).to_owned(),
                cites: Vec::new(),
            }],
            general: rows.is_empty(),
            rows,
        }
    }

    /// The handles of the records the run found, never a sentence about
    /// them (0.5.10, run 12: "List my tasks." showed 2 of its 3 tasks). In
    /// order: the records the run read of the kinds its own calls asked
    /// for (the last list first); else the records the question or the
    /// screen points at, of those kinds. Empty when it found none. 0.5.11
    /// (no keyword routing): the kinds are the model's calls' typed
    /// arguments ([`super::queried`]), never the question's kind words.
    pub(super) fn found_handles(&self) -> Vec<String> {
        let asked: Vec<crate::features::ai::kinds::Kind> =
            self.queried_kinds.iter().map(|q| q.kind).collect();
        let of_asked = |row: &crate::features::bot::dto::BotRowInfo| {
            asked.is_empty()
                || asked
                    .iter()
                    .any(|k| crate::features::ai::kinds::spec(*k).row == Some(row.kind))
        };
        let mut handles: Vec<String> = self.listed.clone();
        for at in 0..self.refs.rows().count() {
            let handle = format!("r{}", at + 1);
            if self.read.contains(&handle) && !handles.contains(&handle) {
                handles.push(handle);
            }
        }
        handles.retain(|h| self.refs.row(h).is_some_and(of_asked));
        handles.truncate(FOUND_MAX);
        if !handles.is_empty() {
            return handles;
        }
        // 0.5.10 (AJ-E3888, the coordinator's ruling: "when did Work last
        // hit its limit?"): the record asked or talked about.
        for line in self
            .world
            .iter()
            .filter(|line| super::seeded::pointed_at(line))
        {
            if let Some(handle) = super::found::pointed(line, &asked)
                && !handles.contains(&handle)
            {
                handles.push(handle);
            }
        }
        handles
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
        self.handles_of(&checked.rows)
    }

    /// The handles of `rows` this run issued (a row it never issued has
    /// none).
    fn handles_of(&self, rows: &[crate::features::ai::tools::Row]) -> Vec<String> {
        rows.iter()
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
        if let Some(against) = (refusal == Refusal::ReadBack)
            .then(|| {
                let draft = answer::draft_words(args);
                super::read_back::against([draft.as_str()], &self.given_text())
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
        // 0.5.9 (row 30: "thx" was told to call remember, another
        // sentence's refusal): the part named is one this refusal found.
        let flagged = self
            .with_cx(true, false, |cx| {
                super::partial::failing_part(args, refusal, cx)
            })
            .map(|(part, what)| (part, Some(what).filter(|w| w != reason)));
        let draft = answer::draft_words(args);
        match flagged {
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

    /// [`Self::check_with`], a kept check's note beside the draft (a chat
    /// turn's tiers send it back with it).
    pub(super) fn check_noted_with(
        &self,
        args: &serde_json::Value,
        tone: bool,
    ) -> Result<(Checked, Option<answer::FrontNote>), Refusal> {
        self.with_cx(tone, false, |cx| answer::check_noted(args, cx))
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
        let reports = self.cx.reads.report_schedule();
        let log = self.tool_log();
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
            memory_drafted: self
                .draft
                .as_ref()
                .is_some_and(ConfirmDraft::changes_memory),
            // 0.5.9 (the coordinator's ruling): an act is judged against
            // this turn's tool log: a tool that acts ran here, and ran.
            acted: self.steps.iter().any(|step| {
                step.kind == Some(StepKind::Tool)
                    && step.outcome == "ok"
                    && step.tool.as_deref().is_some_and(|name| {
                        self.cx
                            .registry
                            .specs()
                            .any(|spec| spec.name == name && spec.access.acts())
                    })
            }),
            log: &log,
            refused_call: self
                .steps
                .iter()
                .any(|step| step.kind == Some(StepKind::Tool) && step.outcome != "ok"),
            judge: answer::Judge { tone, fallback },
            accounts: &accounts,
            // 0.5.11 (no keyword routing): read back only against a card
            // that gave the step its counts (what the run was given,
            // never what its words or meaning were judged to be).
            account_total: self
                .card
                .iter()
                .any(|line| !line.starts_with("Bot runs on"))
                .then_some(accounts.len()),
            asked: &crate::features::ai::world::questions::asked_questions(&self.world),
            sense: &super::sense::Sense::new(self.model, self.goal.lang, &self.sensed),
            follow_up: !self.goal.thread.talked.is_empty(),
            nothing_read: self.read.is_empty()
                && self.facts_read.is_empty()
                && self.counts.len() <= self.card_counts,
            grounds: super::counted::Grounds {
                spend: self.spend_read,
                zero_unread: self.read_refused && !self.read_empty,
                unread_kinds: self.unread_kinds,
            },
            reports: reports.as_ref(),
            told: self.cx.reads.told_count(),
            tiers: self.cx.kind == RunKind::Turn,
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
        // Bot v3: the listings, given one item a line, read as the one
        // line each check parses.
        super::read_back::listing::flat(&format!("{}\n{}\n{counted}", self.sent(), self.now_line()))
    }

    /// The prompt as last sent, the send-back left out: it quotes the
    /// model's own draft, never something the answer may rest on (0.5.7:
    /// a miscount quoted back made its own number "given").
    fn sent(&self) -> String {
        match &self.retry {
            Some(told) => {
                let whole = self
                    .shown
                    .replace(&format!("Note from AI Juggler: {told}"), "");
                // The note as placed, its quoted draft perhaps shortened.
                match self.note_sent.borrow().as_deref() {
                    Some(placed) => whole.replace(placed, ""),
                    None => whole,
                }
            }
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
        // The bar ([`super::limits`]): a chat turn's forced last step runs
        // only if it can end under it; otherwise the turn ends at once.
        if self.cx.kind == RunKind::Turn && !self.step_fits("forced") {
            return self.turn_settled(sink);
        }
        let holds = Holds {
            window: self.window,
            on_device: self.cx.on_device,
            answer_only: true,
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
            // A chat turn's cap-cut last step settled it already.
            Err(settled @ Outcome::Answered(_)) if self.cx.kind == RunKind::Turn => return settled,
            Err(_) => return self.settled(sink, None, Outcome::Budget(why)),
        };
        let Some(call) = calls.iter().find(|c| c.name == ANSWER) else {
            return self.settled(sink, None, Outcome::Budget(why));
        };
        // Bot v3 §3.6: a chat turn's last draft, read as every draft is,
        // with no step left for a redraft.
        if self.cx.kind == RunKind::Turn {
            let args = call.arguments.clone();
            return match self.turn_answer(&args, sink, false, false) {
                Next::Done(outcome) => outcome,
                Next::Again | Next::Force => self.turn_settled(sink),
            };
        }
        let checked = self.check_with(&call.arguments, false);
        verdict_noted(checked.as_ref().err().copied(), false);
        match checked {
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

impl super::RunEnd {
    /// No context row fits the model's window: nothing ran.
    pub(super) fn without_row(carried: super::Carried, now_ms: i64, lang: BotLang) -> Self {
        Self {
            outcome: Outcome::NoRow,
            steps: Vec::new(),
            used: carried.used,
            records_checked: 0,
            refs: carried.refs,
            model_name: None,
            draft: None,
            notes: carried.notes,
            now_ms,
            offset_hours: 0,
            lang,
            queried_kinds: Vec::new(),
            given: Vec::new(),
        }
    }
}

#[cfg(test)]
#[path = "loop_regressions_tests.rs"]
mod loop_regressions_tests;

#[cfg(test)]
#[path = "run11_tests.rs"]
pub(super) mod run11_tests;
