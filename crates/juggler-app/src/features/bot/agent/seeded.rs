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
    /// 0.5.10 (AJ-E3888): the setup way in the user clicked (`start`,
    /// `resume`, `next`), taken by code before the model's first step.
    pub setup: Option<String>,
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
            setup: None,
        }
    }

    /// This place with the setup way in the user clicked, if one was.
    #[must_use]
    pub fn clicked(self, setup: Option<String>) -> Self {
        Self { setup, ..self }
    }
}

mod lines;
mod passage;
mod showing;
mod walk;
use lines::{newest_rows, quoted, untimed_kinds};
pub(super) use passage::pointed_at;
use showing::showing_choices;

/// The most records "what changed lately" names.
const RECENT_MAX: usize = 5;

impl Run<'_, '_> {
    /// The lines of now: the clock's date and time, then its zone, one a
    /// line (Bot v3: never joined by "; ").
    pub(super) fn now_line(&self) -> String {
        self.environment().now_lines(self.goal.lang)
    }

    /// 0.5.8 (the gate: "how much memory does this Mac have" had no figure
    /// in any step): this computer's own line (model, chip, memory,
    /// system), given beside Now with every question; `None` when the
    /// clock knows none of it.
    pub(super) fn this_computer_line(&self) -> Option<String> {
        let env = self.environment();
        let this = format!("- This {}:", env.clock.noun);
        env.clock_lines(self.goal.lang)
            .lines()
            .find(|l| l.starts_with(&this))
            .map(|l| l.trim_start_matches("- ").to_owned())
    }

    /// 0.5.9 (the report-day gate: a project's briefing read "accounts 0",
    /// "What needs you now: nothing" for a project waiting on its user,
    /// "The Floor shows 0 sessions running" and a "Rename…" ability, chat's
    /// reads beside the facts it was given, and wrote them): a
    /// background run whose caller gave it its facts holds those facts
    /// only. True when it did.
    pub(super) fn given_only(&mut self) -> bool {
        if self.goal.context.is_empty() || self.cx.kind != RunKind::Background {
            return false;
        }
        self.card.clear();
        self.you.clear();
        self.known.held.clear();
        self.world = self.goal.context.clone();
        true
    }

    /// 0.5.8 (the gate: "what is 3+5" was drafted "You have 4 accounts."
    /// off the card): the counts only for a turn asking how many, by its
    /// meaning (embeddings, never a word list); they stay the run's, so an
    /// answer that says one is still checked. 0.5.11 (no keyword routing):
    /// no aside path: the turn's context, card heading and reply paths are
    /// the same for small talk as for work (the instructions keep a thanks
    /// or a joke short), and no word exempts a turn from anything.
    pub(super) fn card_counts(&mut self) {
        self.join_meaning();
        if super::sense::about_counts(self.model, &self.goal.question, self.goal.lang)
            == Some(false)
        {
            self.card.retain(|line| line.starts_with("Bot runs on"));
        }
    }

    /// 0.5.9 (AJ-E3872): the question's meaning against the world model's
    /// feature nodes and facets too, each said against every section; the
    /// sections' own margins stay as they were.
    fn join_meaning(&mut self) {
        if let Some(meaning) = self.meaning.as_mut() {
            crate::features::bot::meaning::join(
                self.model,
                &crate::features::bot::seed::sections(),
                &crate::features::bot::features::sections(),
                meaning,
            );
        }
    }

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
        // 0.5.11: an older sitting's records are named here only.
        let talked: Vec<&crate::features::bot::dto::BotRowInfo> =
            thread.talked.iter().chain(&thread.earlier).collect();
        let others: Vec<&crate::features::bot::dto::BotRowInfo> = thread.others.iter().collect();
        for (rows, out) in [(&talked, &mut lines.talked), (&others, &mut lines.others)] {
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

    /// 0.5.9 (AJ-E3873): who Bot talks to, the user's card, read once a
    /// run (a sub-agent's task is Bot's, not the user's).
    ///
    /// Bot v3 §3.4: the aside check never removes it (0.5.9 stripped an
    /// aside turn's card to the name and language; on the gate that took
    /// what Bot knows of the user away from "what do you know about me"
    /// whenever the meaning read it as small talk). The instructions keep
    /// a thanks or a joke short; the block stays.
    pub(super) fn give_you(&mut self, sink: &mut dyn RunSink) {
        self.take_setup(sink);
        self.you = if self.cx.kind == RunKind::Sub {
            Vec::new()
        } else {
            self.cx.reads.user_card(self.cx.on_device)
        };
        self.read_walk(sink);
        if self.draft.is_some() {
            // The step clicked or chosen is taken: the walk's line saying
            // how to take one would only ask for it again.
            use crate::features::bot::setup::{IDLE_LEAD, LINE_LEAD};
            self.you.retain(|line| {
                !line.text.starts_with(IDLE_LEAD) && !line.text.starts_with(LINE_LEAD)
            });
            // A setup step is the turn's subject: the counts of what the
            // user holds only drew recitals ("You have 12 sessions open")
            // on run 5. They stay the run's, so a count said is checked.
            if matches!(
                self.draft,
                Some(crate::features::ai::tools::ConfirmDraft::Setup { .. })
            ) {
                self.card.retain(|line| line.starts_with("Bot runs on"));
            }
        }
    }

    /// 0.5.11 (the control run on Bot's memory rows): with Bot's memory
    /// topic in the context, what was told and noticed is said there
    /// only, every item once; the card keeps who the user is.
    pub(super) fn you_beside_memory(&mut self) {
        let memory = |line: &String| {
            crate::features::bot::about::LABELS
                .iter()
                .any(|label| line.starts_with(&format!("{label} (memory):")))
        };
        if !self.you.is_empty() && self.world.iter().any(memory) {
            self.you = crate::features::bot::user_card::without_memory(&self.you);
        }
    }

    /// 0.5.9 (AJ-E3872 req. 2): AI Juggler's own features as world-model
    /// nodes, each that ranks for the question (by its meaning and words,
    /// like every section) with its live facts, read through `status_read`
    /// (Bot's reports' schedule from the scheduler's own rows, the watches,
    /// the usage readings, the progress note). A line of Bot's own topic
    /// saying only one of its facts gives way to the node. 0.5.10: AI
    /// Juggler's screens and settings too (the Floor, cleanup, alerts and
    /// the notification centre, backups, AI models, notification
    /// settings), each with its settings and where they are changed; they
    /// were answer-ready status lines read in the gathering's ready step.
    fn give_features(&mut self, sink: &mut dyn RunSink) {
        /// A line this much longer than a fact holds more than it.
        const ONE_FACT_SLACK: usize = 80;
        /// A node under this share of the best one's score stays out.
        const NEAR_BEST: f32 = 0.75;
        use crate::features::bot::features::{FEATURES, Feature, area, node_line};
        use crate::features::bot::seed;
        let cx = self.cx;
        if cx.kind == RunKind::Sub {
            return;
        }
        let here = seed::Here {
            screen: self.goal.place.screen.as_deref(),
            filter: self.goal.place.filter.as_deref(),
            holds_selected: false,
        };
        // Each that ranks, best first; one far below the best (under
        // [`NEAR_BEST`] of its score) stays out, so the one asked about
        // isn't cut for room by a neighbour.
        let question = &self.goal.question;
        let meaning = self.meaning.as_ref();
        let mut ranked: Vec<(f32, &Feature, String)> = FEATURES
            .iter()
            .filter_map(|feature| {
                let why = seed::seeded_by(&feature.section, question, here, meaning)?;
                Some((
                    seed::score(&feature.section, question, meaning),
                    feature,
                    why.said(),
                ))
            })
            .collect();
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
        let best = ranked.first().map_or(0.0, |r| r.0);
        let mut nodes: Vec<String> = Vec::new();
        // 0.5.11: Bot debug log, what ranked below the bar (while a turn is
        // recorded).
        crate::features::bot::debug_log::note("left_out", || {
            let below: Vec<serde_json::Value> = ranked
                .iter()
                .filter(|(score, ..)| *score < best * NEAR_BEST)
                .map(|(score, feature, _)| {
                    serde_json::json!({
                        "key": feature.section.key,
                        "why": "ranked below the bar",
                        "score": score,
                        "bar": best * NEAR_BEST,
                    })
                })
                .collect();
            serde_json::json!({ "by": "features", "best": best, "items": below })
        });
        for (score, feature, why) in ranked {
            if score < best * NEAR_BEST {
                continue;
            }
            let Ok(facts) = cx.reads.status(&area(feature)) else {
                continue;
            };
            if facts.is_empty() {
                continue;
            }
            // The node says each fact once: a line that holds only one of
            // them (Bot's own topic line, which may be cut later) goes.
            self.world.retain(|line| {
                !facts.iter().any(|fact| {
                    let fact = fact.trim().trim_end_matches('.');
                    line.contains(fact) && line.len() < fact.len() + ONE_FACT_SLACK
                })
            });
            // 0.5.10: Bot's own topic for the feature (its reports) keeps
            // its first line, how it is going, first: "is it working or
            // what?" is answered by it, the node holds the settings.
            let lead = crate::features::bot::about::topic_lead(feature.section.key);
            if let Some(at) = self.world.iter().position(|l| l.starts_with(&lead)) {
                nodes.insert(0, self.world.remove(at));
            }
            nodes.push(node_line(feature, &why, &facts));
            self.seeded_step(sink, "seeded_status", feature.section.key, &[]);
        }
        self.world.splice(0..0, nodes);
    }

    /// 0.5.9 (the misses audit 223: "what changed most recently" had no
    /// section): what changed lately, when the question asks about recent
    /// change (by its meaning and words): each kind's newest change, then
    /// the next newest, newest first, each record handled with its state
    /// and when.
    fn give_recent(&mut self, sink: &mut dyn RunSink) {
        use crate::features::bot::dto::BotRowInfo;
        use crate::features::bot::features::RECENT;
        use crate::features::bot::seed;
        let cx = self.cx;
        if cx.kind != RunKind::Turn {
            return;
        }
        let here = seed::Here {
            screen: self.goal.place.screen.as_deref(),
            filter: self.goal.place.filter.as_deref(),
            holds_selected: false,
        };
        let Some(why) = seed::seeded_by(&RECENT, &self.goal.question, here, self.meaning.as_ref())
        else {
            return;
        };
        let Ok(world) = cx.reads.world() else {
            return;
        };
        let timed = |rows: &'_ [BotRowInfo]| -> Vec<(i64, BotRowInfo)> {
            let mut out: Vec<(i64, BotRowInfo)> = rows
                .iter()
                .filter(|r| !r.name_hidden)
                .filter_map(|r| r.at_ms.map(|at| (at, r.clone())))
                .collect();
            out.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
            out
        };
        let kinds = [
            (newest_rows(&world.sessions), timed(&world.sessions)),
            (newest_rows(&world.tasks), timed(&world.tasks)),
            (newest_rows(&world.pools), timed(&world.pools)),
        ];
        // Each kind's newest first (all of them on a tie, as its listing
        // says them), then the newest of the rest.
        let mut picked: Vec<(i64, BotRowInfo)> = kinds
            .iter()
            .flat_map(|(newest, _)| newest.iter().map(|(at, r)| (*at, (*r).clone())))
            .collect();
        let mut rest: Vec<(i64, BotRowInfo)> = kinds
            .iter()
            .flat_map(|(newest, all)| all.iter().skip(newest.len()).cloned())
            .collect();
        rest.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
        picked.extend(
            rest.into_iter()
                .take(RECENT_MAX.saturating_sub(picked.len())),
        );
        picked.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
        if picked.is_empty() {
            return;
        }
        let mut handles = Vec::new();
        let said: Vec<String> = picked
            .iter()
            .map(|(at, row)| {
                let handle = self.refs.issue(row);
                handles.push(handle.clone());
                let state = row
                    .state
                    .map(|s| format!(" {}", s.code().replace('_', " ")))
                    .unwrap_or_default();
                // 0.5.11 (the gate, must 81: "When did my last project
                // change?" told a task's change as the project's): a
                // record's project, as its own line says it.
                let project = row
                    .project
                    .as_deref()
                    .map(|p| format!(" in project {}", quoted(p)))
                    .unwrap_or_default();
                format!(
                    "{} {} [{handle}]{project}{state} since {}",
                    crate::features::bot::tools::count::kind_noun(row.kind),
                    quoted(&row.title),
                    crate::features::bot::environment::time_words(*at, world.now_ms)
                )
            })
            .collect();
        // 0.5.11 (the gate, must 79: "Which account changed most
        // recently?" named a pool, the newest change listed): a kind whose
        // records keep no time of change says so, read from the records.
        let said: Vec<String> = said
            .into_iter()
            .chain(untimed_kinds(&[&world.accounts]))
            .collect();
        // Bot v3 (principle 2): one record a line under the head, never
        // "; "-joined.
        self.world.insert(
            0,
            format!(
                "What changed lately, newest first (read by code, why: {}):{}{}",
                why.said(),
                crate::features::bot::features::NODE_FACT,
                said.join(crate::features::bot::features::NODE_FACT)
            ),
        );
        self.seeded_step(sink, "seeded_status", RECENT.key, &handles);
    }

    /// What needs the user, read by code, as a smart context section
    /// ranked like every other ([`crate::features::bot::seed`]: the whole
    /// question against its label, Home and a selected record of it
    /// adding to that, 0.5.7 its meaning too): whole and first when it
    /// ranks, else not at all; each record with its handle so an answer
    /// cites it without a read. What brought it in whole is a step, so What Bot looked at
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
        // any item on the whole question (its meaning and its words),
        // never on one word. A question they rank for ("anything for me to
        // look at?", "anything blocking me") gets them whole, first; any
        // other doesn't get them ("thx", "what's a webhook"): the control
        // run's Apple copied their handles into unrelated reads, and a
        // line in brief beside every question was recited on 19 of 30
        // questions about something else.
        let ranked = crate::features::bot::seed::seeded_by(
            &count::NEEDS_SECTION,
            &self.goal.question,
            here,
            self.meaning.as_ref(),
        );
        if let Some(why) = ranked {
            self.needs_in(sink, &needs, &why.said(), false);
        }
    }

    /// The current screen's own summary, in brief, when nothing else came
    /// in (the coordinator's ruling on must 43, north star §1's "current
    /// screen on top": "whats up with my stuff" on Home had no section and
    /// read nothing): on Home the needs line without what finished, on the
    /// Accounts the room, on This computer its load. Never beside a
    /// section that ranked, the thread's records, or a turn whose meaning
    /// is aside (thanks, small talk, general knowledge,
    /// [`super::sense::about_work`]; no embeddings: no floor). It only
    /// adds context: the turn runs the model's loop as every turn does.
    pub(super) fn give_floor(&mut self, sink: &mut dyn RunSink) {
        use crate::features::bot::{ready, seed, tools::count};
        let cx = self.cx;
        if cx.kind == RunKind::Sub
            || !self.goal.context.is_empty()
            || !self.world.is_empty()
            || !self.goal.thread.talked.is_empty()
            || cx.reads.world().is_err()
        {
            return;
        }
        let Some(screen) = self.goal.place.screen.clone() else {
            return;
        };
        let Some(own) = seed::sections()
            .into_iter()
            .find(|s| s.screens.iter().any(|on| on.eq_ignore_ascii_case(&screen)))
        else {
            return;
        };
        if !super::sense::about_work(self.model, &self.goal.question, self.goal.lang)
            .is_some_and(|(work, _)| work)
        {
            return;
        }
        let why = format!("asked on {screen}, where it is the screen's summary");
        if own.key == count::NEEDS_SECTION.key {
            let needs = count::needing(cx.reads, cx.last_messages);
            self.needs_in(sink, &needs, &why, true);
        } else if own.key == ready::ACCOUNTS.key {
            self.room_in(sink, &why);
        } else if own.key == ready::MAC.key
            && let Some(line) = ready::load_line(&cx.reads.machine(), &why)
        {
            self.world.insert(0, line);
            self.seeded_step(sink, "seeded_load", &why, &[]);
        }
    }

    /// The needs line and what finished lately (and, unless `brief`, what
    /// shipped and a finished question's own line) brought
    /// in for `why`, first, its records handled.
    fn needs_in(
        &mut self,
        sink: &mut dyn RunSink,
        needs: &[crate::features::bot::dto::BotRowInfo],
        why: &str,
        brief: bool,
    ) {
        use crate::features::bot::tools::count;
        let cx = self.cx;
        {
            // 0.5.11 (no keyword routing): the needs and what finished come
            // together whatever the words say; "finished in the last day: N"
            // beside the needs answers "what finished today?" (0.5.7's
            // control run, must 11, cut the needs line by the words).
            let picked: Vec<crate::features::bot::dto::BotRowInfo> =
                needs.iter().take(count::NEEDS_HANDLED).cloned().collect();
            let mut handles: Vec<String> = picked.iter().map(|row| self.refs.issue(row)).collect();
            let world = cx.reads.world().ok();
            let now_ms = world.as_ref().map_or(0, |w| w.now_ms);
            // The screen's summary in brief still says what finished (the
            // bank, must 43 on Home: "her needs first, then one line on
            // what's working or finished"); what shipped stays out.
            let mut finished = world
                .as_deref()
                .map(count::finished_lately)
                .unwrap_or_default();
            for row in finished.iter_mut().take(count::FINISHED_NAMED) {
                use crate::features::bot::dto::BotState;
                if row.quote.is_none() {
                    row.quote = count::said_in(
                        cx.reads,
                        row,
                        cx.last_messages,
                        &[BotState::Finished, BotState::Done],
                    );
                }
            }
            let finished_handles: Vec<String> = finished
                .iter()
                .take(count::FINISHED_NAMED)
                .map(|row| self.refs.issue(row))
                .collect();
            // Why it came in, beside it, as What Bot looked at shows it
            // (the accepted gate, runs 51 to 54; without it Apple's greedy
            // step asked "what needs me" back, runs 57 and 58).
            let said = count::needs_line_of(needs, &handles, now_ms);
            // 0.5.7 (the control run, must 11: the finished clause, last
            // in the needs line after three needs, was read past): what
            // finished is a line of its own, right after the needs.
            // The final bank (must 45: "anything I missed" got the needs
            // and the tasks that finished, never "PR #57 merged at 5:10
            // PM"): what shipped in the last day comes with what finished.
            if !brief && let Some((line, shipped)) = self.shipped(now_ms, 1, why) {
                self.world.insert(0, line);
                handles.extend(shipped);
            }
            if let Some(done) = count::finished_line_of(&finished, &finished_handles, now_ms) {
                self.world.insert(0, format!("{done} (why: {why})"));
            }
            handles.extend(finished_handles);
            // 0.5.11 (no keyword routing): how many finished in the last
            // day, a data line beside the needs (0 says none did), so a
            // question about what finished is answered by the model, not
            // routed by its words.
            // 0.5.11 (the gate, must 12 on the long-running fixture:
            // "what failed?" with none failed called a finished session
            // failed): how many failed, a data line beside it (0 says none).
            let failed = world.as_deref().map_or(0, |w| {
                w.sessions
                    .iter()
                    .chain(&w.tasks)
                    .filter(|r| r.state == Some(crate::features::bot::dto::BotState::Failed))
                    .count()
            });
            let line = format!(
                "{said} (why: {why}){item}finished in the last day: {}{item}failed now: {failed}",
                finished.len(),
                item = crate::features::bot::abilities::ITEM,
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
                        args: vec![why.to_owned()],
                    },
                    ..StepRecord::default()
                },
            );
            for handle in handles {
                if !self.pre_issued.contains(&handle) {
                    self.pre_issued.push(handle);
                }
            }
        }
    }

    /// 0.5.7 (P3): the actions the question touches, from the app's own
    /// registry ([`crate::features::bot::abilities`]), each with where it
    /// is and whether Bot can do it; nothing when it touches none. The
    /// user's record names count as covered words ("stop blog-rss").
    pub(super) fn give_abilities(&mut self, sink: &mut dyn RunSink) {
        use crate::features::bot::abilities;
        let cx = self.cx;
        if cx.kind == RunKind::Sub {
            return;
        }
        let names = cx
            .reads
            .world()
            .ok()
            .map(|w| record_words(&w))
            .unwrap_or_default();
        let mut touched =
            abilities::touched_all(self.model, &self.goal.question, self.goal.lang, &names);
        // 0.5.11 (the gate, must 53: "open my personal max" was given
        // "Open its page" from a session's, an ended session's and a
        // project's menu, and said it couldn't open an Account): the
        // actions done on the kind of a record the question names, or of
        // the one talked about last, go first. Only a reorder: none is cut.
        let on_named: Vec<String> = cx
            .reads
            .world()
            .ok()
            .map(|world| {
                crate::features::ai::world::assemble::named_in(&world, &self.goal.question)
                    .into_iter()
                    .filter_map(|key| key.split_once(':').map(|(kind, _)| kind.to_owned()))
                    .chain(
                        self.goal
                            .thread
                            .talked
                            .first()
                            .map(|row| row.kind.wire().to_owned()),
                    )
                    .collect()
            })
            .unwrap_or_default();
        touched.sort_by_key(|(ability, _)| !on_named.contains(&abilities::target(ability)));
        // 0.5.10 (AJ-E3888, must 73 on the real model: "how do I add an
        // account" was answered "Switch account… in an ended session's
        // menu"): with the guide's passage in the context, the actions it
        // names go first. 0.5.11 (no keyword routing): the passage, found
        // by search, brings the actions it names by their labels (data
        // linked to data), then the ones the question ranks; never a cut
        // by the question's words. Each action says what it is done on
        // and what it makes (`on=`, `makes=`), and the model weighs them.
        let passage: Vec<&String> = self
            .world
            .iter()
            .filter(|l| l.starts_with(crate::features::bot::tools::guide::PASSAGE_LEAD))
            .collect();
        let same = |a: &abilities::Ability, b: &abilities::Ability| {
            a.key == b.key || (a.label == b.label && a.place == b.place)
        };
        let mut ranked: Vec<(&'static abilities::Ability, crate::features::bot::seed::Why)> =
            Vec::new();
        for ability in &abilities::ABILITIES {
            if passage.iter().any(|l| l.contains(ability.label))
                && !ranked.iter().any(|(b, _)| same(ability, b))
            {
                ranked.push((
                    ability,
                    crate::features::bot::seed::Why::Named(ability.label.to_owned()),
                ));
            }
        }
        for (ability, why) in touched {
            if !ranked.iter().any(|(b, _)| same(ability, b)) {
                ranked.push((ability, why));
            }
        }
        let mut touched = ranked;
        touched.truncate(abilities::MOST);
        if let Some(mut line) = abilities::line(&touched) {
            // 0.5.7 (the control run, must 39: "hide alder" had "Showing:"
            // with nothing to pick in the request): its choices, with
            // handles, the ones the question names left out.
            if touched.iter().any(|(a, _)| a.key == "screen.home-showing")
                && let Ok(world) = cx.reads.world()
                && let Some((choices, handles)) =
                    showing_choices(&world, &self.goal.question, &mut self.refs)
            {
                line.push_str(&choices);
                // Context, never records read.
                for handle in handles {
                    if !self.pre_issued.contains(&handle) {
                        self.pre_issued.push(handle);
                    }
                }
            }
            // 0.5.11 (no keyword routing): its place never depends on how
            // an action was found; the actions are in score order.
            self.world.push(line);
            let why: Vec<String> = touched.iter().map(|(a, _)| a.label.to_owned()).collect();
            self.seeded_step(sink, "seeded_abilities", &why.join(", "), &[]);
        }
    }

    /// 0.5.7 answer-ready facts ([`crate::features::bot::ready`]): the
    /// Accounts' room and This Mac's load, each when it ranks for the
    /// question like every section; the room's Accounts with their
    /// handles, and kept as the run's usage verdict (D-160) as a read's.
    pub(super) fn give_ready(&mut self, sink: &mut dyn RunSink) {
        use crate::features::bot::{ready, seed};
        let cx = self.cx;
        if cx.kind == RunKind::Sub {
            return;
        }
        let question = self.goal.question.clone();
        let meaning = self.meaning.clone();
        let screen = self.goal.place.screen.clone();
        let filter = self.goal.place.filter.clone();
        let on_account = self
            .goal
            .place
            .about
            .as_ref()
            .is_some_and(|about| about.kind == crate::features::ai::tools::RefKind::Account);
        let here = |holds_selected: bool| seed::Here {
            screen: screen.as_deref(),
            filter: filter.as_deref(),
            holds_selected,
        };
        let world = cx.reads.world().ok();
        let names = world
            .as_ref()
            .map(|w| ready::names_of(&w.accounts))
            .unwrap_or_default();
        // The final bank (must 16 and 28: "work just died" on a session
        // that reached its limit got no room, no reset, no Switch): a
        // record on the screen at its limit brings the room with it, a
        // rule of the world model's, whatever the words rank.
        let at_limit = self.goal.place.about.as_ref().and_then(|about| {
            world.as_ref().and_then(|w| {
                w.sessions
                    .iter()
                    .chain(&w.accounts)
                    .find(|r| {
                        r.id == about.id
                            && crate::features::ai::tools::RefKind::of_row(r.kind) == about.kind
                            && r.state == Some(crate::features::bot::dto::BotState::Limit)
                    })
                    .map(|r| {
                        format!(
                            "the {} on your screen reached its limit",
                            crate::features::bot::tools::count::kind_noun(r.kind)
                        )
                    })
            })
        });
        if let Some(why) = seed::seeded_naming(
            &ready::ACCOUNTS,
            &question,
            here(on_account),
            meaning.as_ref(),
            &names,
        )
        .map(|why| why.said())
        .or(at_limit)
        .or_else(|| {
            // D-184 (bank4, maya 14: "and the other one?" after Work Max
            // had only Work Max, so "the other one" had nothing to be and
            // its room went unchecked): an Account talked about brings its
            // kind's room, a rule of the world model's.
            self.goal
                .thread
                .talked
                .iter()
                .any(|r| r.kind == crate::features::bot::dto::BotRowKind::Account)
                .then(|| "an account was talked about".to_owned())
        }) {
            self.room_in(sink, &why);
        }
        let shipped_in = self
            .world
            .iter()
            .any(|l| l.starts_with(ready::SHIPPED_HEAD));
        if !shipped_in
            && let Some(why) =
                seed::seeded_by(&ready::SHIPPED, &question, here(false), meaning.as_ref())
            && let Some((line, handles)) = self.shipped(cx.now_ms, 7, &why.said())
        {
            self.world.insert(0, line);
            self.seeded_step(sink, "seeded_shipped", &why.said(), &handles);
        }
        if let Some(why) = seed::seeded_by(&ready::SPEND, &question, here(false), meaning.as_ref())
        {
            self.spend_in(sink, &why.said());
        }
        if let Some(why) = seed::seeded_by(&ready::MAC, &question, here(false), meaning.as_ref())
            && let Some(line) = ready::load_line(&cx.reads.machine(), &why.said())
        {
            self.world.insert(0, line);
            self.seeded_step(sink, "seeded_load", &why.said(), &[]);
        }
    }

    /// 0.5.9 (AJ-E3872): the world model's feature nodes and what changed
    /// lately, each when it ranks ([`Self::give_features`],
    /// [`Self::give_recent`]). 0.5.11 (no keyword routing): no kind's
    /// complete listing by the question's kind words; a find's result is
    /// the listing (its total, names and "none is called X").
    pub(super) fn give_listing(&mut self, sink: &mut dyn RunSink) {
        self.give_features(sink);
        self.give_recent(sink);
    }

    /// What the user pays and spends, brought in for `why`; the account
    /// talked about last (or on the screen) first, on its own.
    fn spend_in(&mut self, sink: &mut dyn RunSink, why: &str) {
        use crate::features::bot::ready;
        let cx = self.cx;
        if let Some(line) = cx
            .reads
            .spend(&crate::features::ai::tools::reads::SpendAsk::default())
            .ok()
            .and_then(|facts| ready::spend_line(&facts, why))
        {
            self.world.insert(0, line);
            // 0.5.11 (the gate, must 35: "last month's per-client numbers
            // for invoicing" had this month's alone): last month, whole,
            // beside it, whatever the question's words.
            if let Some(line) = cx
                .reads
                .spend(&crate::features::ai::tools::reads::SpendAsk {
                    period: crate::features::ai::tools::reads::SpendPeriod::LastMonth,
                    ..crate::features::ai::tools::reads::SpendAsk::default()
                })
                .ok()
                .and_then(|facts| ready::spend_line_last_month(&facts, why))
            {
                self.world.insert(1, line);
            }
            // The final bank (must 34: "and what did that cost?" after a
            // turn about Birch · Claude got every account's sum, and the
            // answer gave $500 for all): the account talked about last, or
            // on the screen, is said first, on its own.
            let about = self
                .goal
                .thread
                .talked
                .first()
                .filter(|r| r.kind == crate::features::bot::dto::BotRowKind::Account)
                .map(|r| (r.id.clone(), r.title.clone()))
                .or_else(|| {
                    self.goal
                        .place
                        .about
                        .as_ref()
                        .filter(|a| a.kind == crate::features::ai::tools::RefKind::Account)
                        .map(|a| (a.id.clone(), a.name.clone()))
                });
            if let Some((id, name)) = about
                && let Some(line) = cx
                    .reads
                    .spend(&crate::features::ai::tools::reads::SpendAsk {
                        account: Some(id),
                        ..crate::features::ai::tools::reads::SpendAsk::default()
                    })
                    .ok()
                    .and_then(|facts| ready::spend_line_for(&facts, &name, why))
            {
                self.world.insert(0, line);
            }
            self.seeded_step(sink, "seeded_spend", why, &[]);
        }
    }

    /// What shipped in the last `days`, its pull requests handled (feed
    /// items), with the handles issued.
    fn shipped(&mut self, now_ms: i64, days: i64, why: &str) -> Option<(String, Vec<String>)> {
        use crate::features::ai::tools::{Issued, RefKind};
        let ask = crate::features::ai::tools::reads::FeedAsk {
            since_ms: now_ms.saturating_sub(days * 24 * 3_600_000),
            until_ms: now_ms,
            about: None,
            category: None,
            page: 0,
        };
        let window = self.cx.reads.feed_window(&ask).ok()?;
        let mut handles = Vec::new();
        let refs = &mut self.refs;
        let line = crate::features::bot::ready::shipped_line(
            &window.items,
            now_ms,
            days,
            why,
            &mut |item, name| {
                let handle = refs.issue_named(&Issued {
                    kind: RefKind::FeedItem,
                    id: item.id.clone(),
                    name: name.to_owned(),
                });
                handles.push(handle.clone());
                Some(handle)
            },
        )?;
        Some((line, handles))
    }

    /// The Accounts' room brought in for `why`, its Accounts handled, and
    /// kept as the run's usage verdict (D-160).
    fn room_in(&mut self, sink: &mut dyn RunSink, why: &str) {
        use crate::features::bot::{ready, usage};
        let cx = self.cx;
        let Ok(world) = cx.reads.world() else {
            return;
        };
        let verdict = usage::room(self.goal.lang, &world.accounts, &cx.reads.clock());
        let handles: Vec<String> = verdict
            .rows
            .iter()
            .map(|row| self.refs.issue(row))
            .collect();
        if let Some(line) = ready::room_line(&verdict, &handles, why) {
            self.world.insert(0, line);
            self.seeded_step(sink, "seeded_room", why, &handles);
            if self.usage.is_none() {
                self.usage = Some(verdict);
            }
        }
    }

    /// A smart context section brought in: a step, so What Bot looked at
    /// shows it; its handles are given before any read.
    pub(super) fn seeded_step(
        &mut self,
        sink: &mut dyn RunSink,
        key: &'static str,
        why: &str,
        handles: &[String],
    ) {
        self.record(
            sink,
            StepRecord {
                kind: Some(StepKind::Tool),
                tool: Some("smart_context".to_owned()),
                outcome: "ok".to_owned(),
                refs: handles.to_vec(),
                count: u32::try_from(handles.len()).ok().filter(|n| *n > 0),
                line: StepLine {
                    key,
                    args: vec![why.to_owned()],
                },
                ..StepRecord::default()
            },
        );
        for handle in handles {
            if !self.pre_issued.contains(handle) {
                self.pre_issued.push(handle.clone());
            }
        }
    }

    /// 0.5.7: what the smart context brought in about Bot itself (its
    /// memory, its reports, its model) is a step, so What Bot looked at
    /// shows it and the answer links its screen.
    pub(super) fn give_about(&mut self, sink: &mut dyn RunSink) {
        let mut topics: Vec<String> = Vec::new();
        for line in &self.world {
            // "You told Bot (memory): …", "About you, Bot (reports): …".
            let Some((topic, _)) = crate::features::bot::about::LABELS
                .iter()
                .find_map(|label| line.strip_prefix(label)?.strip_prefix(" ("))
                .and_then(|r| r.split_once("): "))
            else {
                continue;
            };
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

    /// After a second failed check, the draft a sub-agent's, background
    /// job's or report's run ends on: the first, checked as the fallback
    /// is, else this one if it passes that check, says more than a hedge
    /// and asks nothing back. A chat turn's: none (0.5.9: a refused draft
    /// never ships; [`Run::settled`] goes on to what passes or is found).
    pub(super) fn kept_draft(
        &mut self,
        args: &serde_json::Value,
    ) -> Option<(super::answer::Checked, &'static str)> {
        if self.cx.kind == RunKind::Turn {
            return None;
        }
        if let Some(first) = self.fallback.take() {
            return Some((first, "answer_first_draft"));
        }
        self.with_cx(false, true, |cx| {
            super::answer::check(args, cx).ok().filter(|c| {
                !super::answer::asks_back_only(c.parts.iter().map(|p| p.text.as_str()), cx.sense)
            })
        })
        .filter(|c| c.parts.iter().any(|p| !super::answer::hedges(&p.text)))
        .map(|second| (second, "answer_second_draft"))
    }
}

/// 0.5.7: the most records talked about that seed the smart context's
/// world model (the screen's record comes first, beside them).
const TALKED_SEEDS: usize = 5;

/// The words the user's own records are known by: each session's, Account's
/// and pool's name (a session's without its pasted detail) and tool, and
/// each project's name; lower case, once each.
fn record_words(world: &crate::features::bot::world::World) -> Vec<String> {
    let mut rows: Vec<crate::features::bot::dto::BotRowInfo> = world
        .sessions
        .iter()
        .chain(&world.accounts)
        .chain(&world.pools)
        .cloned()
        .collect();
    for row in &mut rows {
        if let Some((name, _)) = row.title.split_once(" \u{b7} ") {
            row.title = name.to_owned();
        }
    }
    let mut known = crate::features::bot::ready::names_of(&rows);
    for project in &world.projects {
        for part in project.name.split(|c: char| !c.is_alphanumeric()) {
            let lower = part.to_lowercase();
            if !lower.is_empty() && !known.contains(&lower) {
                known.push(lower);
            }
        }
    }
    known
}

/// What the last resort may link of the user (0.5.11, Bot v3 §3.6, item
/// 7): the smart context's lines that name nodes, with them, in the
/// context's order.
#[derive(Debug, Default)]
pub(super) struct Known {
    /// The smart context's lines naming nodes (Bot's memory topic's
    /// habits), as their builder made them.
    pub held: Vec<crate::features::bot::keyed::Keyed>,
}

/// The smart context read before the first step (north star §1): the
/// screen's record on top and the records talked about seed the world
/// model beside the question's words and meaning. Its lines that name
/// nodes go to `held` too, with them (0.5.11, item 7).
pub(super) fn smart_context(
    cx: &super::RunCx<'_>,
    goal: &super::Goal,
    (meaning, about_user, room): (Option<&crate::features::bot::meaning::Meaning>, bool, u32),
    (refs, held): (
        &mut crate::features::ai::tools::refs::RefTable,
        &mut Vec<crate::features::bot::keyed::Keyed>,
    ),
) -> Vec<String> {
    let screen = goal.place.about.as_ref().map(|about| {
        crate::features::bot::world::empty_row(
            about.kind.row_kind(),
            about.id.clone(),
            about.name.clone(),
        )
    });
    let talked = &goal.thread.talked[..goal.thread.talked.len().min(TALKED_SEEDS)];
    cx.reads
        .smart_context_cited(&crate::features::ai::tools::reads::SmartAsk {
            question: &goal.question,
            screen: screen.as_ref(),
            talked,
            on_device: cx.on_device,
            meaning,
            about_user,
            room,
        })
        .unwrap_or_default()
        .into_iter()
        // 0.5.7 (the control run, must 38): each line naming a record
        // carries its handle, as every other section's does, so an answer
        // cites it instead of making one up; 0.5.9: the records it holds
        // too (a project's sessions, a pool's tasks).
        .map(|(line, rows)| {
            if !line.nodes.is_empty() {
                held.push(line.clone());
            }
            if rows.is_empty() {
                return line.text;
            }
            let handles: Vec<String> = rows.iter().map(|row| refs.issue(row)).collect();
            crate::features::ai::world::resolve::cite(&line.text, &rows, &handles)
        })
        .collect()
}

/// 0.5.11 (no keyword routing): what the smart context's meaning ranks
/// against: the question, and on a follow-up the last exchange before it
/// (its question and what Bot said), so a follow-up is ranked by what the
/// conversation is about, never kept to a subject by its words.
pub(super) fn ranked_text(goal: &super::Goal) -> String {
    // 0.5.11 (the reviewer: in an old conversation "What do you know about
    // me?" was searched with a question from days ago): only an exchange
    // of the current sitting that asks something else joins
    // (`talked::Thread::current`).
    let joined = goal.thread.current.last().copied().unwrap_or(false);
    match goal.thread.recent.last().filter(|_| joined) {
        Some((asked, said)) => format!("{}\n{asked}\n{said}", goal.question),
        None => goal.question.clone(),
    }
}

#[cfg(test)]
mod cited_tests {
    /// A handle follows each record's quoted name, its own first; its own
    /// record unquoted gets it before the why.
    #[test]
    fn a_handle_follows_each_name() {
        use crate::features::bot::dto::BotRowKind;
        use crate::features::bot::world::empty_row;
        let cite = crate::features::ai::world::resolve::cite;
        let session = empty_row(BotRowKind::Session, "s1".into(), "login-flow".into());
        assert_eq!(
            cite(
                "session \u{201c}login-flow\u{201d}, asks you now (why: close in meaning)",
                std::slice::from_ref(&session),
                &["r2".to_owned()]
            ),
            "session \u{201c}login-flow\u{201d} [r2], asks you now (why: close in meaning)"
        );
        let pool = empty_row(BotRowKind::Pool, "p1".into(), "Release".into());
        let task = empty_row(BotRowKind::Task, "t1".into(), "Tag the release".into());
        let other = empty_row(BotRowKind::Task, "t2".into(), "Unsaid".into());
        assert_eq!(
            cite(
                "pool \u{201c}Release\u{201d}, 1 task (1 ready): \u{201c}Tag the release\u{201d} ready (why: named in your question)",
                &[pool, task, other],
                &["r1".to_owned(), "r4".to_owned(), "r5".to_owned()]
            ),
            "pool \u{201c}Release\u{201d} [r1], 1 task (1 ready): \u{201c}Tag the release\u{201d} [r4] ready (why: named in your question)"
        );
        assert_eq!(
            cite(
                "note x (why: matches your words)",
                &[session],
                &["r1".to_owned()]
            ),
            "note x [r1] (why: matches your words)"
        );
    }

    /// Run 8, case 40 ("When did my last pool change?": one line said
    /// "Team", another "Release", both changed at 2:01 AM): one newest
    /// read, every tied record in it, in their order.
    #[test]
    fn a_tie_for_the_newest_keeps_every_tied_record() {
        use crate::features::bot::dto::{BotRowInfo, BotRowKind};
        use crate::features::bot::world::empty_row;
        let pool = |id: &str, name: &str, at: i64| BotRowInfo {
            at_ms: Some(at),
            ..empty_row(BotRowKind::Pool, id.into(), name.into())
        };
        let rows = [
            pool("p1", "Team", 5),
            pool("p2", "Release", 5),
            pool("p3", "api", 1),
        ];
        let newest: Vec<&str> = super::newest_rows(&rows)
            .iter()
            .map(|(_, r)| r.title.as_str())
            .collect();
        assert_eq!(newest, ["Team", "Release"]);
        assert_eq!(
            juggler_core::words::and_list(&[
                "\u{201c}Team\u{201d}".to_owned(),
                "\u{201c}Release\u{201d}".to_owned()
            ]),
            "\u{201c}Team\u{201d} and \u{201c}Release\u{201d}"
        );
        assert!(super::newest_rows(&rows[2..]).len() == 1);
    }
}
