//! ADR-0040 §2.6 and §2.3: how a run's answer ends. A draft that passes
//! the check is shown. One that fails goes back to the model once, with
//! the exact part that failed and why (0.5.7: every check, not only the
//! tone ones), and the run always keeps a step for that rewrite: a budget
//! reached with a rewrite owed asks for it rather than offering a
//! background job.
//!
//! **No refusal box** (0.5.7, the maintainer: "talking to Bot should feel
//! like talking to a human assistant"). When a question's last draft still
//! fails, the user sees, in this order: the sentences of the last draft,
//! then of the first, that pass on their own (the failing ones dropped;
//! never on an aside turn); else Bot says what it found, its records as
//! linked rows ("Here's what I found:"), or what it read about itself;
//! else, on an aside turn (small talk: "I couldn't find anything" answers
//! nothing there), one more call with
//! nothing read and a plain frame, checked as any draft; else a line code
//! writes that states nothing ("You're welcome."). 0.5.9 (the
//! coordinator, "thx" answered with the user card read back): **a draft
//! the check refused never ships**, whole or tone-checks-off (the 0.5.6
//! fallback, and 0.5.7's question back, are gone from a chat turn).
//! 0.5.10 (run 10): nor does a sentence saying a claim a send-back refused,
//! and a redraft repeating one ends on code's own lines ([`refused`]).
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

/// The most records "Here's what I found:" shows (the rest are a list's
/// "Show all" on their own screen).
const FOUND_MAX: usize = 8;

/// The most of Bot's own facts shown when it found no record.
const FACTS_MAX: usize = 3;

/// The plain reply's room ([`Run::plain_reply`]): a sentence or two.
const PLAIN_TOKENS: u32 = 80;

/// 0.5.9: the line code writes when no draft passed and the plain reply
/// didn't either: it states nothing, never a count. Thanks get "You're
/// welcome."; anything else is asked to say a bit more.
fn quiet_line(question: &str, lang: BotLang) -> &'static str {
    const THANKS: [&str; 7] = ["thx", "thanks", "thank", "ty", "cheers", "danke", "merci"];
    let thanks = crate::features::bot::check::words(question)
        .iter()
        .any(|w| THANKS.contains(&w.as_str()));
    match (lang == BotLang::De, thanks) {
        (false, true) => "You're welcome.",
        (false, false) => "I'm not sure how to answer that. Could you say a bit more?",
        (true, true) => "Gern geschehen.",
        (true, false) => {
            "Ich bin nicht sicher, wie ich darauf antworten soll. Kannst du etwas mehr dazu sagen?"
        }
    }
}

impl Run<'_, '_> {
    /// The answer's check (§2.6): shown, sent back once with what failed,
    /// or (a question's) the best of what checks.
    pub(super) fn answer(&mut self, args: &serde_json::Value, sink: &mut dyn RunSink) -> Next {
        // 0.5.10 (run 11, the coordinator's ruling): the walk's first step,
        // a pause and a skip are code's words, whatever the model wrote.
        if let Some(fixed) = self.setup_said(sink, true) {
            return Next::Done(Outcome::Answered(fixed));
        }
        match self.check(args) {
            Ok(checked) => {
                // 0.5.10 (run 11): a redraft that mended nothing its
                // send-back asked never posts as it stands.
                if self.answer_failed
                    && let Some(refusal) = self.unmended(args)
                {
                    self.record_answer(sink, args, refusal.code(), &[]);
                    return Next::Done(self.settled_unmended(sink, refusal, checked));
                }
                // 0.5.11 (the maintainer: one ~130-word paragraph of facts
                // joined by "; "): a chat answer that runs on goes back
                // once to be reshaped, its facts already checked; the
                // redraft ships as it is (never a fixed line), and a
                // redraft that fails a check settles on this one.
                if !self.answer_failed && self.cx.kind == RunKind::Turn && answer::runs_on(&checked)
                {
                    self.record_answer(sink, args, Refusal::RunOn.code(), &[]);
                    self.answer_failed = true;
                    self.redraft_only = false;
                    self.retry = Some(self.told(args, Refusal::RunOn));
                    self.first_draft = Some(args.clone());
                    return Next::Again;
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
                if matches!(refusal, Refusal::ReadFirst | Refusal::AskedBack) {
                    self.asked_back = true;
                }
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
    /// pass, then what it found; else `otherwise` (a sub-agent's, a
    /// background job's or a report's caller reads it).
    pub(super) fn settled(
        &mut self,
        sink: &mut dyn RunSink,
        last: Option<&serde_json::Value>,
        otherwise: Outcome,
    ) -> Outcome {
        let outcome = self.settled_on(sink, last, otherwise);
        // 0.5.10 (run 12): a question's reply never ends on a lead-in
        // alone ("Here's what I found:"), whatever path made it: code's
        // found lines for the question say what it holds.
        match outcome {
            Outcome::Answered(checked)
                if self.cx.kind == RunKind::Turn
                    && super::found::lead_in_only(
                        checked.parts.iter().map(|p| p.text.as_str()),
                    ) =>
            {
                Outcome::Answered(self.found())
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
        // of the first draft's again ends on code's own lines.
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
        // 0.5.10 (run 11, the coordinator's ruling): a repeat loses only
        // the sentences refused; what checks stays, on every run.
        if repeated
            && !self.aside
            && let Some(kept) = self.checked_left(sink, last, &refused)
        {
            return Outcome::Answered(kept);
        }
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
        // Never on an aside turn: a refused small-talk draft's pieces
        // ("I run on Apple's model.") answer nothing they said.
        for draft in drafts.iter().filter(|_| !self.aside && !repeated) {
            // 0.5.9 (the coordinator's ruling): in the fallback only a
            // provable fault drops a sentence (the relevance send-backs
            // are off), and whole sentences are kept or dropped; 0.5.10:
            // never one saying a claim this run refused.
            let without = self.with_cx(true, false, |cx| refused::claiming(draft, &refused, cx));
            let passing = self.with_cx(false, true, |cx| {
                super::partial::passing_without(draft, cx, &without).filter(|c| {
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
        // 0.5.9 (the misses audit, 220: "which pool has the most tasks"
        // ended on the pools' count): only for a draft whose own count
        // isn't code's (a number nothing gave, or one code counted
        // otherwise), never by reading the question's words.
        let miscounted = |d: &serde_json::Value| {
            let text = answer::draft_words(d);
            let words = crate::features::bot::check::words(&text);
            answer::count_spoken(&text, &self.counts).is_some_and(|code| {
                !super::counted::counted_nouns(&words)
                    .iter()
                    .any(|(said, _, _)| u32::try_from(*said).ok() == Some(code.total))
            })
        };
        if let Some(counted) = drafts
            .iter()
            .filter(|d| !self.aside && miscounted(d))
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
        // A setup step taken this turn ends on code's words for it, never
        // on what the run found (AJ-E3888).
        if let Some(setup) = self.setup_said(sink, false) {
            return Outcome::Answered(setup);
        }
        let found = self.found();
        let nothing_found = found.rows.is_empty() && self.about_facts.is_empty();
        // 0.5.7 (P1): a turn that only asked back, with nothing read or
        // found, ends asking for more, in code's words (never the refused
        // question itself).
        let asked_only = self.asked_back && self.read.is_empty();
        if nothing_found && (self.aside || asked_only) {
            // 0.5.9 (the misses audit, 214: a context-free reply invented
            // "the technology branch" after the world was read): never
            // after a read.
            let plain = (self.aside && !self.read_something())
                .then(|| self.plain_reply())
                .flatten();
            if let Some(plain) = plain {
                let refs = self.checked_refs(&plain);
                self.record_answer(sink, &serde_json::Value::Null, "answer_plain", &refs);
                return Outcome::Answered(plain);
            }
            let quiet = Checked {
                parts: vec![BotWrittenPart {
                    text: quiet_line(&self.goal.question, self.goal.lang).to_owned(),
                    cites: Vec::new(),
                }],
                rows: Vec::new(),
                general: true,
            };
            self.record_answer(sink, &serde_json::Value::Null, "answer_quiet", &[]);
            return Outcome::Answered(quiet);
        }
        let refs = self.checked_refs(&found);
        self.record_answer(sink, &serde_json::Value::Null, "answer_found", &refs);
        Outcome::Answered(found)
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

    /// Whether this turn read anything by a read tool the model called
    /// (the smart context, seeded by code, and a draft such as remember,
    /// aside).
    fn read_something(&self) -> bool {
        !self.read.is_empty()
            || !self.facts_read.is_empty()
            || self.steps.iter().any(|step| {
                step.kind == Some(StepKind::Tool)
                    && step.outcome == "ok"
                    && step.tool.as_deref().is_some_and(|name| {
                        name != "smart_context"
                            && self.cx.registry.specs().any(|spec| {
                                spec.name == name
                                    && spec.access == crate::features::ai::tools::Access::Read
                            })
                    })
            })
    }

    /// 0.5.9: after two refused drafts with nothing to show, one more call
    /// with nothing read and a plain frame ("reply briefly and kindly"),
    /// its reply checked as any draft; `None` when it fails or is refused.
    fn plain_reply(&mut self) -> Option<Checked> {
        use crate::features::ai::engine::{Decoding, Request};
        let language = if self.goal.lang == BotLang::De {
            "German"
        } else {
            "English"
        };
        let request = Request {
            instructions: format!(
                "You are Bot, the assistant inside AI Juggler. Reply to the user's message briefly and kindly, in one or two sentences, in {language}. Say no number, name, time or record of theirs, and nothing about their sessions, tasks or Accounts."
            ),
            prompt: format!("The user said: \u{201c}{}\u{201d}", self.goal.question),
            shape: None,
            max_tokens: PLAIN_TOKENS,
            decoding: Decoding::Tested,
            tools: None,
        };
        let generated = self
            .model
            .generate_in(&request, self.cx.stop, self.cx.lane)
            .ok()?;
        self.used.ms = self.used.ms.saturating_add(generated.ms);
        let text = generated.draft.text.trim();
        if text.is_empty() {
            return None;
        }
        let args = serde_json::json!({
            "about_their_work": false,
            "plain": true,
            "sentences": [{"refs": [], "text": text}],
        });
        self.with_cx(true, false, |cx| answer::check(&args, cx))
            .ok()
    }

    /// What the run found, in Bot's own words ([`Self::found_lines`]);
    /// else that it found nothing.
    fn found(&self) -> Checked {
        self.found_lines().unwrap_or_else(|| Checked {
            parts: vec![BotWrittenPart {
                text: if self.goal.lang == BotLang::De {
                    "Dazu habe ich nichts gefunden."
                } else {
                    "I couldn't find anything on that."
                }
                .to_owned(),
                cites: Vec::new(),
            }],
            rows: Vec::new(),
            general: true,
        })
    }

    /// What the run found, in Bot's own words, never a lead-in alone
    /// (0.5.10, run 12: "List my tasks." posted "Here's what I found:"
    /// over 2 of the 3 tasks; "Find the app called web." pasted context
    /// lines about a project and a pool). In order: the records the run
    /// read of the kind asked, named (the last list first), then this
    /// computer's line for a question about it and the asked kind's
    /// complete listing, which the context holds, said by code with every
    /// record it names linked ([`super::found::listing`]); else the
    /// records the question or the screen points at, of the kind asked,
    /// one plain sentence each; else what it read about itself. `None`
    /// when it found none of those.
    pub(super) fn found_lines(&self) -> Option<Checked> {
        let lang = self.goal.lang;
        let asked = super::asked::kinds_of(&self.goal.question);
        let asked_words = crate::features::bot::check::words(&self.goal.question);
        let mut sentences: Vec<String> = Vec::new();
        let mut handles: Vec<String> = Vec::new();
        // The records the run read, of the kind asked (any, when none
        // is), named (the last list first).
        let of_asked = |row: &crate::features::bot::dto::BotRowInfo| {
            asked.is_empty()
                || asked
                    .iter()
                    .any(|k| crate::features::ai::kinds::spec(*k).row == Some(row.kind))
        };
        let mut read: Vec<String> = self.listed.clone();
        for at in 0..self.refs.rows().count() {
            let handle = format!("r{}", at + 1);
            if self.read.contains(&handle) && !read.contains(&handle) {
                read.push(handle);
            }
        }
        read.retain(|h| self.refs.row(h).is_some_and(of_asked));
        read.truncate(FOUND_MAX);
        if !read.is_empty() {
            // 0.5.10 (run 13): each record one plain sentence of its kind
            // and its facts, never a lead-in over bare names.
            let rows: Vec<_> = read.iter().filter_map(|h| self.refs.row(h)).collect();
            let offset = self.offset_with(self.cx.reads.world().ok().as_deref());
            sentences.extend(super::found::rows_said(&rows, self.cx.now_ms, offset, lang));
            handles.extend(read);
        }
        // This computer's own line for a question about it (run 11: "how
        // much memory this machine has ?" ended on a count of every kind),
        // and the asked kind's complete listing, which the context holds
        // (run 12: "List my tasks." posted 2 of its 3 tasks).
        if crate::features::ai::kinds::this_computer(&asked_words) {
            sentences.extend(
                self.this_computer_line()
                    .map(|l| super::found::sentence(&l)),
            );
        }
        for line in &self.world {
            if let Some(said) = super::found::listing(line, &asked, lang) {
                sentences.extend(said.sentences);
                for handle in said.handles {
                    if !handles.contains(&handle) {
                        handles.push(handle);
                    }
                }
            }
        }
        if !sentences.is_empty() {
            return Some(self.said_with_rows(sentences, &handles));
        }
        // 0.5.10 (AJ-E3888, the coordinator's ruling: "when did Work last
        // hit its limit?" fell back to Bot's report node's line): the
        // record asked or talked about comes first; Bot's own facts only
        // when none is. Run 12: one plain sentence per record, of the
        // kind asked, its facts on its linked row; never the line pasted.
        for line in self
            .world
            .iter()
            .filter(|line| super::seeded::pointed_at(line))
        {
            if let Some((text, handle)) = super::found::pointed(line, &asked, lang) {
                // 0.5.10 (run 13's memory rerun: "I found the account
                // “Work”. I found the account “Work”."): a record code
                // holds is said with its kind and facts, and once.
                if handle.as_ref().is_some_and(|h| handles.contains(h)) {
                    continue;
                }
                let row = handle.as_deref().and_then(|h| self.refs.row(h));
                let text = row.map_or(text, |row| {
                    let offset = self.offset_with(self.cx.reads.world().ok().as_deref());
                    super::found::row_said(row, self.cx.now_ms, offset, lang)
                });
                if !sentences.contains(&text) {
                    sentences.push(text);
                    handles.extend(handle);
                }
            }
        }
        if !sentences.is_empty() {
            return Some(self.said_with_rows(sentences, &handles));
        }
        let parts: Vec<BotWrittenPart> = self
            .about_facts
            .iter()
            .take(FACTS_MAX)
            .map(|fact| BotWrittenPart {
                text: super::found::sentence(fact),
                cites: Vec::new(),
            })
            .filter(|part| !part.text.is_empty())
            .collect();
        (!parts.is_empty()).then_some(Checked {
            parts,
            rows: Vec::new(),
            general: true,
        })
    }

    /// Code's `sentences`, each its own part, the records `handles` name
    /// as linked rows (each sentence citing the rows its names are), in
    /// order; general when none is a record.
    fn said_with_rows(&self, sentences: Vec<String>, handles: &[String]) -> Checked {
        let rows: Vec<_> = handles
            .iter()
            .filter_map(|h| self.refs.row(h).cloned())
            .take(FOUND_MAX)
            .collect();
        let parts = sentences
            .into_iter()
            .map(|text| {
                let cites = rows
                    .iter()
                    .enumerate()
                    .filter(|(_, row)| {
                        !row.title.is_empty()
                            && (text.contains(&format!("\u{201c}{}\u{201d}", row.title))
                                || text.contains(&format!("\u{201e}{}\u{201c}", row.title)))
                    })
                    .filter_map(|(at, _)| u32::try_from(at + 1).ok())
                    .collect();
                BotWrittenPart { text, cites }
            })
            .collect();
        Checked {
            general: rows.is_empty(),
            parts,
            rows,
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
            memory_drafted: matches!(
                self.draft,
                Some(ConfirmDraft::Remember { .. } | ConfirmDraft::Forget { .. })
            ),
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
            judge: answer::Judge {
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
            reports: reports.as_ref(),
            told: self.cx.reads.told_count(),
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

impl super::RunEnd {
    /// No context row fits the model's window: nothing ran.
    pub(super) fn without_row(carried: super::Carried, now_ms: i64) -> Self {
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
        }
    }
}

#[cfg(test)]
#[path = "loop_regressions_tests.rs"]
mod loop_regressions_tests;

#[cfg(test)]
#[path = "run11_tests.rs"]
pub(super) mod run11_tests;
