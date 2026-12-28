//! Bot v3 §3.6: **a chat turn's answer step.** Each draft is read by what
//! is left of the answer's check and by the two tiers ([`judged`]):
//!
//! - **Hard** (a refusal of the check; a secret; a figure, name or count
//!   nothing given holds; a denial of what the context holds; an act said
//!   done that no tool did): the draft never ships.
//! - **Notes** (every other class, and a run-on, asked once): the draft
//!   may ship.
//!
//! **One budget, one note.** A turn has [`REDRAFTS`] redrafts in all,
//! shared by the check, the tiers, the run-on and the output cap. Each
//! redraft is sent back with one note holding everything open at that
//! point: hard faults first, then notes, then the run-on (a cap-cut step
//! is told to say it shorter, [`super::SAY_IT_SHORTER`]).
//! A turn whose only open notes are style ones
//! ([`super::judged::Class::is_style`]: talk of how Bot works, a training
//! disclaimer, a question back, the user's records said as Bot's, the
//! run-on) gets one redraft of the two (the reviewer's cause-2 ruling).
//!
//! **Which draft ships.** A draft with nothing open ships at once. With
//! the budget used, the drafts with no hard fault are the candidates: the
//! one with the fewest open notes ships, the latest among equals, and each
//! note still open is its own step of Bot debug log. The last resort only
//! when every draft had a hard fault.
//!
//! **Earlier turns' lines.** The lines the conversation's last answered
//! turns were given ([`crate::features::bot::given_before`]) hold a
//! figure while they are still true: each is read again by its record's
//! key; the same, it holds; changed, a note quotes the line as it is now;
//! unreadable, a note.
//!
//! Every draft's verdict is a step of Bot debug log (`judged`): the route,
//! the budget left, the check's refusal, each fault with its sentence and
//! given line, what each check found, both drafts and the note sent back.
//! Code never writes or edits the answer here (D-200).

use std::collections::BTreeSet;

use serde_json::{Value, json};

use super::{Checked, Next, Outcome, Refusal, Run, RunSink, StepKind, answer, verdict_noted};
use crate::features::bot::agent::judged::record::{self, Line, Section};
use crate::features::bot::agent::judged::{self, Draft, Fault, Now, Verdict};
use crate::features::bot::debug_log::note;
use crate::features::bot::given_before::{GivenBefore, LINES_KEPT, Source, lead as lead_of};
use crate::features::bot::tools::forget;

/// The redrafts one chat turn may ask for, in all.
pub(in crate::features::bot::agent) const REDRAFTS: u8 = 2;

/// A chat turn's draft that may ship: it had no hard fault.
#[derive(Clone, Debug)]
pub(in crate::features::bot::agent) struct Kept {
    /// The draft as the check left it.
    checked: Checked,
    /// The `answer` call.
    args: Value,
    /// Its notes still open.
    notes: Vec<Fault>,
    /// A kept check's note still open (the kept-checks ruling).
    front: Option<answer::FrontNote>,
    /// It runs on (asked once).
    run_on: bool,
    /// It answers: a fact in it is held by a line given (a figure or a
    /// name the tiers found held), or it cites a record. The reviewer's
    /// code review, point 6: between kept drafts, one that answers wins.
    answers: bool,
}

/// 0.5.11: a note on a sentence misstating forget on a turn without a
/// card ([`judged::card`]): a card promised that isn't there, or a record
/// that isn't a memory offered for forgetting.
fn misstates_the_card(n: &Fault) -> bool {
    matches!(
        n.class,
        judged::Class::Unshown | judged::Class::NotMemory | judged::Class::KeptQuoted
    )
}

impl Kept {
    /// It misstates the card ([`misstates_the_card`]).
    fn promises(&self) -> bool {
        self.notes.iter().any(misstates_the_card)
    }

    fn open(&self) -> usize {
        self.notes.len() + usize::from(self.front.is_some()) + usize::from(self.run_on)
    }
}

/// What a draft comes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Route {
    /// Nothing open: it ships.
    Pass,
    /// Sent back with the one note.
    Redraft,
    /// The budget is used: the best draft ships, or the last resort.
    Settle,
}

impl Route {
    const fn name(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Redraft => "redraft",
            Self::Settle => "settle",
        }
    }
}

fn fault_json(f: &Fault) -> Value {
    json!({
        "class": f.class.name(),
        "sentence": f.sentence,
        "given": f.detail,
        "said": f.said,
    })
}

/// `text` without a leading handle ("r3: "): a record's line the same
/// whatever handle the run gave it.
fn without_handle(text: &str) -> &str {
    let t = text.trim_start_matches(['-', ' ']);
    match t.split_once(": ") {
        Some((h, rest))
            if h.len() > 1 && h.starts_with('r') && h[1..].chars().all(|c| c.is_ascii_digit()) =>
        {
            rest
        }
        _ => t,
    }
}

impl Run<'_, '_> {
    /// The tiers' verdict on an `answer` call's draft: against the prompt
    /// as last sent (the send-back left out), this turn's tool log and
    /// the lines the conversation's last turns were given, each read
    /// again by its key.
    fn judged(&self, args: &Value) -> Verdict {
        let (text, cited) = judged::of_answer(args);
        let ran: BTreeSet<String> = self
            .steps
            .iter()
            .filter(|s| s.kind == Some(StepKind::Tool) && s.outcome == "ok")
            // 0.5.11: a drafting step whose keep changes nothing backs no
            // claim that it was done.
            .filter(|s| !s.changed_nothing)
            .filter_map(|s| s.tool.clone())
            .collect();
        let given = &self.goal.thread.given;
        let earlier: Vec<Line> = given
            .iter()
            .map(|g| Line {
                section: Section::Earlier,
                ..g.line.clone()
            })
            .collect();
        let reread = |l: &Line| {
            given
                .iter()
                .find(|g| g.line.text == l.text)
                .map_or(Now::Unreadable, |g| self.reread(g))
        };
        let mut verdict = judged::judge(&Draft {
            prompt: &self.sent(),
            text: &text,
            cited: &cited,
            question: &self.goal.question,
            lang: self.goal.lang,
            ran,
            earlier: &earlier,
            reread: &reread,
        });
        let misstated = if self.shows_a_card() {
            Vec::new()
        } else {
            let mut faults = judged::card::unshown(&text, self.goal.lang);
            if !self.forget_called() {
                let kept: Vec<String> = self
                    .cx
                    .reads
                    .memories("")
                    .unwrap_or_default()
                    .into_iter()
                    .map(|row| row.title)
                    .collect();
                for f in judged::card::quotes_kept(&text, self.goal.lang, &kept) {
                    if !faults.iter().any(|u| u.sentence == f.sentence) {
                        faults.push(f);
                    }
                }
            }
            faults
        };
        // Its own note replaces the will-do note on the same sentence ("I
        // will forget your name").
        verdict.notes.retain(|n| {
            n.class != judged::Class::Acting || !misstated.iter().any(|u| u.sentence == n.sentence)
        });
        verdict.notes.extend(misstated);
        verdict
    }

    /// 0.5.11 (the coordinator's ruling: under a card the only true thing
    /// to say is its question): whether this turn is the forget card's, and
    /// whether the card holds several memories. It is when this run's
    /// `forget` made the card, or when the card is still open, the message
    /// answers it ([`forget::about_asked`]: "yes", "no, keep it") and the
    /// model didn't call `forget`. A message about something else gets its
    /// own answer.
    pub(super) fn card_turn(&self) -> Option<bool> {
        match &self.draft {
            Some(crate::features::ai::tools::ConfirmDraft::ForgetAsk { keys, .. }) => {
                Some(keys.len() > 1)
            }
            Some(_) => None,
            None => {
                let open = self.cx.reads.asked_forget();
                (!open.is_empty()
                    && !self.forget_called()
                    && forget::about_asked(self.cx.reads, &self.goal.question, &open))
                .then_some(open.len() > 1)
            }
        }
    }

    /// Whether this run called `forget` (run or refused).
    fn forget_called(&self) -> bool {
        self.seen.iter().any(|s| s.0 == forget::FORGET.name)
            || self.failures.iter().any(|(t, _)| t == forget::FORGET.name)
    }

    /// 0.5.11 (the coordinator's ruling on the rerun of d99524322: p2's
    /// drafts after the send-back said the same in other words, "I cannot
    /// forget what the user said …", an account offered to confirm in the
    /// project menu): once a draft misstating forget was sent back, the
    /// next draft of a turn with no `forget` call ends on the fixed line,
    /// whatever it says. The note leaves two ways: call `forget`, or say
    /// none was found, and the fixed line is true for the second too. A
    /// draft after a `forget` call (nothing found) stands.
    fn forget_note_unheeded(&self) -> bool {
        self.card_told && !self.forget_called()
    }

    /// 0.5.11: whether the user sees a card this turn: one this run made,
    /// or the forget card still open from an earlier turn.
    fn shows_a_card(&self) -> bool {
        self.draft.is_some() || !self.cx.reads.asked_forget().is_empty()
    }

    /// 0.5.11 (the coordinator's ruling): a draft still misstating the
    /// card after its one send-back ends on one fixed line in the turn's
    /// language: with the forget card on screen, the card's own question;
    /// with none, that nothing was forgotten and where everything kept is.
    pub(in crate::features::bot::agent) fn card_end(&mut self, sink: &mut dyn RunSink) -> Outcome {
        use crate::features::bot::agent::resort;
        let (text, code) = match self.card_turn() {
            Some(several) => (
                resort::card_question_for(several, self.goal.lang),
                "answer_card_question",
            ),
            None => (resort::unshown(self.goal.lang), "answer_unshown"),
        };
        self.fixed_end(sink, text, code)
    }

    /// 0.5.11: `forget` found nothing and no card is up: one fixed line
    /// (D-200: a fixed line saying what a tool did).
    pub(in crate::features::bot::agent) fn found_none_end(
        &mut self,
        sink: &mut dyn RunSink,
    ) -> Outcome {
        use crate::features::bot::agent::resort;
        self.fixed_end(
            sink,
            resort::found_none(self.goal.lang),
            "answer_found_none",
        )
    }

    /// The turn ends on one fixed line, recorded under `code`.
    fn fixed_end(&mut self, sink: &mut dyn RunSink, text: &str, code: &str) -> Outcome {
        let out = Checked {
            parts: vec![crate::features::bot::dto::BotWrittenPart {
                text: text.to_owned(),
                cites: Vec::new(),
            }],
            rows: Vec::new(),
            general: true,
        };
        self.record_answer(sink, &Value::Null, code, &[]);
        Outcome::Answered(out)
    }

    /// An earlier turn's line, read again by its key: a record's line from
    /// the record now; the user block's or another line from the lines
    /// this run built now, by its lead (and its nodes).
    fn reread(&self, given: &GivenBefore) -> Now {
        let same = |now: &str| {
            if without_handle(now) == without_handle(&given.line.text) {
                Now::Same
            } else {
                Now::Changed(without_handle(now).to_owned())
            }
        };
        match &given.source {
            Source::Record { kind, id } => match self.cx.reads.record(*kind, id) {
                Ok(Some(row)) => {
                    let offset = self.offset_with(self.cx.reads.world().ok().as_deref());
                    same(&crate::features::bot::agent::prompt::row_line(
                        "r0",
                        &row,
                        self.cx.now_ms,
                        offset,
                    ))
                }
                _ => Now::Unreadable,
            },
            Source::You { nodes, lead } => self
                .you
                .iter()
                .find(|l| l.nodes == *nodes && lead_of(&l.text) == *lead)
                .map_or(Now::Unreadable, |l| same(&l.text)),
            Source::Line { lead } => self
                .world
                .iter()
                .chain(&self.facts_read)
                .chain(&self.card)
                .chain(&self.now_facts)
                .find(|l| lead_of(l) == *lead)
                .map_or(Now::Unreadable, |l| same(l)),
        }
    }

    /// The lines the last request gave that hold a figure, each with where
    /// it came from: kept on the conversation's thread for the next turns.
    pub(in crate::features::bot::agent) fn given_lines(&self) -> Vec<GivenBefore> {
        if self.cx.kind != super::RunKind::Turn {
            return Vec::new();
        }
        record::figure_lines(&self.sent())
            .map(|line| GivenBefore {
                source: self.source_of(&line.text),
                line,
            })
            .take(LINES_KEPT)
            .collect()
    }

    fn source_of(&self, text: &str) -> Source {
        let t = text.trim_start_matches(['-', ' ']);
        if let Some((handle, _)) = t.split_once(": ")
            && let Some(row) = self.refs.row(handle)
        {
            return Source::Record {
                kind: crate::features::ai::tools::RefKind::of_row(row.kind),
                id: row.id.clone(),
            };
        }
        let lead = lead_of(text);
        match self
            .you
            .iter()
            .find(|l| l.text.trim_start_matches(['-', ' ']).trim() == t.trim())
        {
            Some(l) => Source::You {
                nodes: l.nodes.clone(),
                lead: lead_of(&l.text),
            },
            None => Source::Line { lead },
        }
    }

    /// A chat turn's draft (an `answer` call), checked, judged and then
    /// shipped, sent back or settled ([`Route`]); `may_redraft` false on
    /// the forced last step. `tone`: the check's tone checks.
    pub(super) fn turn_answer(
        &mut self,
        args: &Value,
        sink: &mut dyn RunSink,
        may_redraft: bool,
        tone: bool,
    ) -> Next {
        if let Some(fixed) = self.setup_said(sink, true) {
            return Next::Done(Outcome::Answered(fixed));
        }
        if self.card_turn().is_some() {
            self.record_answer(sink, args, "card_asks", &[]);
            return Next::Done(self.card_end(sink));
        }
        if self.forget_note_unheeded() {
            self.record_answer(sink, args, "judged_note", &[]);
            return Next::Done(self.card_end(sink));
        }
        let (checked, front) = match self.check_noted_with(args, tone) {
            Ok((checked, front)) => (Ok(checked), front),
            Err(refusal) => (Err(refusal), None),
        };
        verdict_noted(checked.as_ref().err().copied(), tone);
        let refused = checked.as_ref().err().copied();
        let verdict = self.judged(args);
        let run_on = !self.asked_run_on && checked.as_ref().is_ok_and(answer::runs_on);
        let hard = refused.is_some() || !verdict.hard.is_empty();
        let open = hard || !verdict.notes.is_empty() || front.is_some() || run_on;
        self.drafts_seen.push(args.clone());
        if let Ok(c) = &checked
            && verdict.hard.is_empty()
            && open
        {
            self.kept.push(Kept {
                checked: c.clone(),
                args: args.clone(),
                notes: verdict.notes.clone(),
                front: front.clone(),
                run_on,
                answers: !c.rows.is_empty() || verdict.log.iter().any(|s| s.line.is_some()),
            });
        }
        // The reviewer's cause-2 ruling: a redraft costs the user ~10 s, so
        // a turn whose only open notes are style ones gets one, not two.
        // The reviewer's code review, point 5: a kept check's note is sent
        // back once, as a style note is.
        let misstates = verdict.notes.iter().any(misstates_the_card);
        if misstates && self.card_told {
            self.record_answer(sink, args, "judged_note", &[]);
            return Next::Done(self.card_end(sink));
        }
        let style_only = !hard && verdict.notes.iter().all(|n| n.class.is_style());
        let budget_left = if style_only {
            self.redrafts_left.saturating_sub(REDRAFTS - 1)
        } else {
            self.redrafts_left
        };
        let route = if !open {
            Route::Pass
        } else if may_redraft && budget_left > 0 && self.step_fits("redraft") {
            Route::Redraft
        } else {
            Route::Settle
        };
        let told = (route == Route::Redraft)
            .then(|| self.one_note(args, refused, &verdict, front.as_ref(), run_on));
        self.noted_tiers(
            args,
            refused,
            &verdict,
            front.as_ref(),
            run_on,
            told.as_deref(),
            route,
        );
        match (route, checked) {
            (Route::Pass, Ok(checked)) => {
                let refs = self.checked_refs(&checked);
                self.record_answer(sink, args, "answer", &refs);
                Next::Done(Outcome::Answered(checked))
            }
            (Route::Redraft, _) => {
                let code = match refused {
                    Some(r) => r.code(),
                    None if !verdict.hard.is_empty() => "judged_hard",
                    None if front.is_some() => "kept_note",
                    None if !verdict.notes.is_empty() => "judged_note",
                    None => Refusal::RunOn.code(),
                };
                self.record_answer(sink, args, code, &[]);
                self.redrafting(sink);
                self.redrafts_left = self.redrafts_left.saturating_sub(1);
                self.answer_failed = true;
                // A redraft keeps every tool: what the note asks may need
                // a read.
                self.redraft_only = false;
                self.asked_run_on |= run_on;
                self.card_told |= misstates;
                self.retry = told;
                if self.first_draft.is_none() {
                    self.first_draft = Some(args.clone());
                }
                Next::Again
            }
            _ => {
                let code = refused.map_or(
                    if hard { "judged_hard" } else { "judged_note" },
                    Refusal::code,
                );
                self.record_answer(sink, args, code, &[]);
                Next::Done(self.turn_settled(sink))
            }
        }
    }

    /// The one note a redraft is sent back with: the check's refusal and
    /// the tiers' hard faults first, then their notes, then the run-on;
    /// the draft quoted once.
    fn one_note(
        &self,
        args: &Value,
        refused: Option<Refusal>,
        v: &Verdict,
        front: Option<&answer::FrontNote>,
        run_on: bool,
    ) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(r) = refused {
            // The check's own send-back: its reason, the draft quoted and
            // the part to change.
            parts.push(self.told(args, r));
        }
        if let Some(fix) = judged::fix_it(v) {
            parts.push(fix);
        }
        if let Some(front) = front {
            parts.push(front.told());
        }
        if run_on {
            parts.push(Refusal::RunOn.told().to_owned());
        }
        if refused.is_none() {
            let (draft, _) = judged::of_answer(args);
            parts.push(format!("Your draft: \u{201c}{draft}\u{201d}"));
        }
        parts.join("\n\n")
    }

    /// A chat turn whose budget is used, or whose next draft never came
    /// (the model failed, the steps ran out): the setup step's own words;
    /// else the kept draft that answers (`Kept::answers`) with the fewest
    /// open notes, the latest among equals, its open notes logged; else
    /// the last resort (every draft had
    /// a hard fault): the records found as linked rows, else its end.
    pub(in crate::features::bot::agent) fn turn_settled(
        &mut self,
        sink: &mut dyn RunSink,
    ) -> Outcome {
        if let Some(fixed) = self.setup_said(sink, true) {
            return Outcome::Answered(fixed);
        }
        // 0.5.11: a kept draft misstating the card never ships; with only
        // those, the fixed line.
        let best = self
            .kept
            .iter()
            .enumerate()
            .filter(|(_, k)| !k.promises())
            .min_by_key(|(at, k)| (!k.answers, k.open(), std::cmp::Reverse(*at)))
            .map(|(at, _)| at);
        if best.is_none() && (self.card_told || self.kept.iter().any(Kept::promises)) {
            return self.card_end(sink);
        }
        if let Some(at) = best {
            let kept = self.kept.swap_remove(at);
            for open in &kept.notes {
                note(
                    "judged_open",
                    || json!({ "site": "answer", "redrafts_left": self.redrafts_left, "note": fault_json(open) }),
                );
            }
            if let Some(front) = &kept.front {
                note(
                    "judged_open",
                    || json!({ "site": "answer", "redrafts_left": self.redrafts_left, "note": { "class": "kept_check", "sentence": front.sentence, "why": front.why } }),
                );
            }
            if kept.run_on {
                note(
                    "judged_open",
                    || json!({ "site": "answer", "redrafts_left": self.redrafts_left, "note": { "class": "run_on" } }),
                );
            }
            let refs = self.checked_refs(&kept.checked);
            self.record_answer(sink, &kept.args, "answer_kept_draft", &refs);
            return Outcome::Answered(kept.checked);
        }
        if let Some(setup) = self.setup_said(sink, false) {
            return Outcome::Answered(setup);
        }
        let drafts = self.drafts_seen.clone();
        let handles = self.resort_handles(&drafts);
        if !handles.is_empty() {
            let found = self.with_rows(&handles);
            let refs = self.checked_refs(&found);
            self.record_answer(sink, &Value::Null, "answer_found", &refs);
            return Outcome::Answered(found);
        }
        let (out, code) = self.resort_end();
        let refs = self.checked_refs(&out);
        self.record_answer(sink, &Value::Null, code, &refs);
        Outcome::Answered(out)
    }

    /// The draft's step of Bot debug log (only while a turn is recorded).
    #[expect(
        clippy::too_many_arguments,
        reason = "one log entry of the draft's every verdict, each its own part"
    )]
    fn noted_tiers(
        &self,
        args: &Value,
        refused: Option<Refusal>,
        v: &Verdict,
        front: Option<&answer::FrontNote>,
        run_on: bool,
        told: Option<&str>,
        route: Route,
    ) {
        note("judged", || {
            let first = self.first_draft.as_ref().map(|d| judged::of_answer(d).0);
            json!({
                "site": "answer",
                "route": route.name(),
                "redrafts_left": self.redrafts_left,
                "draft": judged::of_answer(args).0,
                "first_draft": first,
                "refused": refused.map(Refusal::code),
                "hard": v.hard.iter().map(fault_json).collect::<Vec<_>>(),
                "notes": v.notes.iter().map(fault_json).collect::<Vec<_>>(),
                "kept_note": front.map(|f| json!({ "sentence": f.sentence, "why": f.why })),
                "run_on": run_on,
                "found": v.log.iter().map(|s| json!({
                    "what": s.what,
                    "sentence": s.sentence,
                    "said": s.said,
                    "line": s.line,
                })).collect::<Vec<_>>(),
                "denial_is_all": v.denial_is_all,
                "earlier_lines": self.goal.thread.given.len(),
                "fix_it": told,
            })
        });
    }
}
