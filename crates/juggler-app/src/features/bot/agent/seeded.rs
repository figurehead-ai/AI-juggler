//! 0.5.6: the smart context's seeded sections in a run (the coordinator's
//! ruling): where the question was asked from, and what needs the user
//! brought in like every section ([`crate::features::bot::seed`]).

use crate::features::ai::tools::{Issued, StepLine};

use super::budget::RunKind;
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
    /// What needs the user, read by code, as a smart context section
    /// seeded like every other ([`crate::features::bot::seed`]: its
    /// label's words, or Home and a selected record of it ranking it
    /// first), each record with its handle so an answer cites it without a
    /// read. What brought it in is a step, so What Bot looked at shows it.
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
        let Some(why) =
            crate::features::bot::seed::seeded(&count::NEEDS_SECTION, &self.goal.question, here)
        else {
            return;
        };
        let handles: Vec<String> = needs
            .iter()
            .take(8)
            .map(|row| self.refs.issue(row))
            .collect();
        // Why it came in, beside it, as What Bot looked at shows it (the
        // accepted gate, runs 51 to 54; without it Apple's greedy step
        // asked "what needs me" back, runs 57 and 58).
        let line = format!(
            "{} (why: {})",
            count::needs_line_of(&needs, &handles),
            why.said()
        );
        if why.ranks_first() {
            self.world.insert(0, line.clone());
        } else {
            self.world.push(line.clone());
        }
        self.needs = Some(line);
        self.record(
            sink,
            StepRecord {
                kind: Some(StepKind::Tool),
                tool: Some("smart_context".to_owned()),
                outcome: "ok".to_owned(),
                refs: handles.clone(),
                count: u32::try_from(needs.len()).ok(),
                line: StepLine {
                    key: "seeded_needs",
                    args: vec![why.said()],
                },
                ..StepRecord::default()
            },
        );
        self.pre_issued = handles;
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
