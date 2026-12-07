//! 0.5.6: the smart context's seeded sections in a run (the coordinator's
//! ruling): where the question was asked from, and what needs the user
//! brought in like every section ([`crate::features::bot::seed`]).

use crate::features::ai::tools::{Issued, StepLine};

use super::budget::RunKind;

/// The most needs named in brief.
const IN_BRIEF: usize = 3;

/// What needs the user, in one line: how many, and by name only the ones
/// the question names ("3 wait on you now, among them “Work Max”, which
/// runs low."). The bank's run on Apple's model: a brief line naming the first
/// few was recited as the answer of follow-ups ("and the other one?" got
/// "three sessions wait on you…"). No handles: seen, not led by (and the
/// handles of the question's own reads stay in their order); an answer
/// about them reads them first.
fn in_brief(picked: &[&crate::features::bot::dto::BotRowInfo], all: usize) -> String {
    use crate::features::bot::dto::{BotRowKind, BotState};
    if all == 0 {
        return "In brief, nothing waits on you now.".to_owned();
    }
    let named: Vec<String> = picked
        .iter()
        .map(|row| {
            let name: String = row
                .title
                .split(" \u{b7} ")
                .next()
                .unwrap_or(&row.title)
                .chars()
                .take(48)
                .collect();
            let what = match row.state {
                Some(BotState::AsksYou) => "asks you",
                Some(BotState::Stuck) => "looks stuck",
                Some(BotState::Limit) => "reached its limit",
                Some(BotState::Failed) => "failed",
                _ if row.kind == BotRowKind::Account => "runs low",
                _ => "is blocked",
            };
            format!("\u{201c}{name}\u{201d}, which {what}")
        })
        .collect();
    let waits = if all == 1 { "waits" } else { "wait" };
    if named.is_empty() {
        return format!("In brief, {all} {waits} on you now.");
    }
    format!(
        "In brief, {all} {waits} on you now, among them {}.",
        named.join(", ")
    )
}
use super::{Run, RunSink, StepKind, StepRecord};

/// Where a question was asked from, for the smart context's seeding.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// The screen ("Home").
    pub screen: Option<String>,
    /// Its filter or view ("Bot reports").
    pub filter: Option<String>,
    /// The record the screen is about.
    pub about: Option<Issued>,
}

impl Place {
    /// The place of `here`, the screen the question was asked from.
    #[must_use]
    pub fn of(here: Option<&crate::features::bot::dto::BotHere>) -> Self {
        Self {
            screen: here.map(|h| h.screen.clone()),
            filter: here.and_then(|h| h.filter.clone()),
            about: here
                .and_then(|h| h.about.as_ref())
                .map(crate::features::bot::dto::BotRef::issued),
        }
    }
}

impl Run<'_, '_> {
    /// 0.5.7: the thread (the last exchanges and the records talked
    /// about, as they are now), each record issued its handle so an
    /// answer cites it without a read ("and the other one?" needs no
    /// search). Context, not records checked, until a tool returns them.
    pub(super) fn give_thread(&mut self) {
        if self.cx.kind == RunKind::Sub {
            return;
        }
        let world = self.cx.reads.world().ok();
        let offset = self.offset_with(world.as_deref());
        let now = self.cx.now_ms;
        let thread = &self.goal.thread;
        let mut lines = super::given::ThreadLines {
            recent: thread
                .recent
                .iter()
                .map(|(q, a)| super::given::exchange_line(q, a))
                .collect(),
            ..super::given::ThreadLines::default()
        };
        for (rows, out) in [
            (&thread.talked, &mut lines.talked),
            (&thread.others, &mut lines.others),
        ] {
            for row in rows {
                let handle = self.refs.issue(row);
                out.push(format!(
                    "- {}",
                    super::prompt::row_line(&handle, row, now, offset)
                ));
                if !self.pre_issued.contains(&handle) {
                    self.pre_issued.push(handle);
                }
            }
        }
        self.thread = lines;
    }

    /// What needs the user, read by code, as a smart context section
    /// ranked like every other ([`crate::features::bot::seed`]: the whole
    /// question against its label, Home and a selected record of it
    /// adding to that): whole and first when it ranks, else one line in
    /// brief; each record with its handle so an answer cites it without a
    /// read. What brought it in whole is a step, so What Bot looked at
    /// shows it.
    /// The coordinator's ruling: context only; the rows under an answer
    /// are what it cites or the model read, and when the seeding misses
    /// the model has `records(state: needs_you)`. A sub-agent sees only
    /// its task.
    pub(super) fn give_needs(&mut self, sink: &mut dyn RunSink) {
        use crate::features::bot::tools::count;
        let cx = self.cx;
        if cx.kind == RunKind::Sub || cx.reads.world().is_err() {
            return;
        }
        let needs = count::needing(cx.reads, cx.last_messages);
        let place = &self.goal.place;
        let here = crate::features::bot::seed::Here {
            screen: place.screen.as_deref(),
            filter: place.filter.as_deref(),
            holds_selected: place.about.as_ref().is_some_and(|about| {
                needs.iter().any(|row| {
                    crate::features::ai::tools::RefKind::of_row(row.kind) == about.kind
                        && row.id == about.id
                })
            }),
        };
        // 0.5.7 (the coordinator's ruling): needs are context, ranked like
        // any item on the whole question (`seed::relevance`), never on one
        // word. A question they rank for ("anything for me to look at?",
        // "whats wating on me") gets them whole, first; any other gets one
        // line in brief after its own hits, so the model sees them without
        // being led by them ("thx", "what finished today"). The bank's run:
        // given whole and first on Home and session pages, they were
        // recited whatever was asked.
        let ranked =
            crate::features::bot::seed::seeded(&count::NEEDS_SECTION, &self.goal.question, here);
        if let Some(why) = ranked {
            let picked: Vec<crate::features::bot::dto::BotRowInfo> =
                needs.iter().take(8).cloned().collect();
            let handles: Vec<String> = picked.iter().map(|row| self.refs.issue(row)).collect();
            // Why it came in, beside it, as What Bot looked at shows it
            // (the accepted gate, runs 51 to 54; without it Apple's greedy
            // step asked "what needs me" back, runs 57 and 58).
            let line = format!(
                "{} (why: {})",
                count::needs_line_of(&picked, &handles),
                why.said()
            );
            self.world.insert(0, line);
            self.record(
                sink,
                StepRecord {
                    kind: Some(StepKind::Tool),
                    tool: Some("smart_context".to_owned()),
                    outcome: "ok".to_owned(),
                    refs: handles.clone(),
                    count: u32::try_from(picked.len()).ok(),
                    line: StepLine {
                        key: "seeded_needs",
                        args: vec![why.said()],
                    },
                    ..StepRecord::default()
                },
            );
            for handle in handles {
                if !self.pre_issued.contains(&handle) {
                    self.pre_issued.push(handle);
                }
            }
        } else {
            // In brief: by name only the ones the question names.
            let picked: Vec<&crate::features::bot::dto::BotRowInfo> = needs
                .iter()
                .filter(|row| crate::features::bot::seed::names(&self.goal.question, &row.title))
                .take(IN_BRIEF)
                .collect();
            self.world.push(in_brief(&picked, needs.len()));
        }
    }

    /// 0.5.7: what the smart context brought in about Bot itself (its
    /// memory, its reports, its model) is a step, so What Bot looked at
    /// shows it and the answer links its screen; its lines are what Bot
    /// read about itself, said when nothing else checks.
    pub(super) fn give_about(&mut self, sink: &mut dyn RunSink) {
        const LEAD: &str = "About you, Bot (";
        const SAID: &str = "), in your own words: ";
        let mut topics: Vec<String> = Vec::new();
        for line in &self.world {
            let Some((topic, said)) = line.strip_prefix(LEAD).and_then(|r| r.split_once(SAID))
            else {
                continue;
            };
            self.about_facts.push(said.trim().to_owned());
            if !topics.iter().any(|t| t == topic) {
                topics.push(topic.to_owned());
            }
        }
        for topic in topics {
            self.record(
                sink,
                StepRecord {
                    kind: Some(StepKind::Tool),
                    tool: Some("smart_context".to_owned()),
                    args: Some(serde_json::json!({ "topic": topic }).to_string()),
                    outcome: "ok".to_owned(),
                    line: StepLine {
                        key: "seeded_about",
                        args: vec![topic],
                    },
                    ..StepRecord::default()
                },
            );
        }
    }

    /// After a second failed check, the draft shown: the first, checked
    /// as the fallback is, else this one if it passes that check and says
    /// more than a hedge (never no words when a checked draft exists; the
    /// real-install check, ADR-0040 2026-12-06).
    pub(super) fn kept_draft(
        &mut self,
        args: &serde_json::Value,
    ) -> Option<(super::answer::Checked, &'static str)> {
        if let Some(first) = self.fallback.take() {
            return Some((first, "answer_first_draft"));
        }
        self.with_cx(false, true, |cx| super::answer::check(args, cx))
            .ok()
            .filter(|c| c.parts.iter().any(|p| !super::answer::hedges(&p.text)))
            .map(|second| (second, "answer_second_draft"))
    }
}
