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

mod passage;
mod showing;
mod walk;
pub(super) use passage::pointed_at;
use showing::showing_choices;

/// The names a listing section says at most; the rest are counted.
const LISTED_MAX: usize = 12;

/// How a kind's listing starts.
const LISTING_LEAD: &str = "Every one of your ";

/// The most records "what changed lately" names.
const RECENT_MAX: usize = 5;

/// A record's name as a listing says it: neutral, in quotation marks.
fn quoted(name: &str) -> String {
    format!(
        "\u{201c}{}\u{201d}",
        crate::features::bot::written::neutral(name)
    )
}

/// A counted kind's listing (Apps, watches, processes, …), from its own
/// page's source: the names it keeps, processes' clean-up split, and the
/// newest, with the names; `None` when it couldn't be read.
fn listed_listing(
    cx: &super::RunCx<'_>,
    kind: crate::features::ai::kinds::Kind,
    noun: &str,
) -> Option<(String, Option<Vec<String>>)> {
    use std::fmt::Write as _;
    let listed = cx
        .reads
        .listed(crate::features::bot::count::Of::of_kind(kind))
        .ok()?;
    let said: Vec<String> = listed
        .names
        .iter()
        .take(LISTED_MAX)
        .map(|n| quoted(n))
        .collect();
    let mut beside = String::new();
    if listed.stuck > 0 {
        let _ = write!(
            beside,
            "; {} to clean up: {} left behind, {} didn't stop",
            listed.stuck, listed.left_behind, listed.didnt_stop
        );
    }
    match &listed.newest {
        Some((name, _)) => {
            let _ = write!(beside, "; the newest is {}", quoted(name));
        }
        // 0.5.10 (run 8, cases 10 and 12: "Which app changed most
        // recently?" named a pool and an Account): an App keeps no time
        // of its own, said as the record kinds' listings say it.
        None if kind == crate::features::ai::kinds::Kind::App => {
            let _ = write!(beside, "; AI Juggler keeps no time of change for {noun}");
        }
        None => {}
    }
    let total = usize::try_from(listed.total).unwrap_or(usize::MAX);
    let mut line = listing(noun, total, &said, 0, &beside);
    // 0.5.10 (run 9, case 84: "all read" while 2 were unread; the
    // alerts line saying so was cut for room): the states the names
    // carry, counted, lead the listing, so they stay with its rows.
    if listed.names.len() == total
        && let Some(counts) = state_counts(&listed.names)
    {
        line = with_note(&line, &counts);
    }
    // A kind that keeps only its number can't say what none is called.
    let names = (total == 0 || !listed.names.is_empty()).then_some(listed.names);
    Some((line, names))
}

/// How many of `names` carry each state mark (" · unread", " · open"),
/// the most first: "2 unread"; none when no name carries one. Only for a
/// complete list: a count of part of one would be wrong.
fn state_counts(names: &[String]) -> Option<String> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for mark in names
        .iter()
        .filter_map(|n| n.rsplit_once(" \u{b7} ").map(|(_, m)| m))
    {
        match counts.iter_mut().find(|(m, _)| m == mark) {
            Some((_, n)) => *n += 1,
            None => counts.push((mark.to_owned(), 1)),
        }
    }
    counts.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    (!counts.is_empty()).then(|| {
        counts
            .iter()
            .map(|(mark, n)| format!("{n} {mark}"))
            .collect::<Vec<_>>()
            .join(", ")
    })
}

/// 0.5.10 (run 8, cases 7, 14 and 55: "Find the account called web."
/// named an Account): the names the question names that none of `names`
/// (a kind's records) is called, each with the kinds that hold it: "none
/// is called “web”, a project's and a pool's name". Crossed from the
/// records the question named, never its words alone.
fn not_called(resolved: &[(&'static str, String)], names: &[String]) -> Option<String> {
    let norm = |s: &str| s.trim().to_lowercase();
    let mut said: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for (_, name) in resolved {
        let key = norm(name);
        if seen.contains(&key) {
            continue;
        }
        seen.push(key.clone());
        let held = names
            .iter()
            .any(|n| n.split(" \u{b7} ").any(|part| norm(part) == key));
        if held {
            continue;
        }
        let mut kinds: Vec<String> = Vec::new();
        for (kind, other) in resolved {
            let owner = format!(
                "{} {kind}'s",
                if kind.starts_with(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U']) {
                    "an"
                } else {
                    "a"
                }
            );
            if norm(other) == key && !kinds.contains(&owner) {
                kinds.push(owner);
            }
        }
        said.push(format!(
            "none is called {}, {} name",
            quoted(name),
            juggler_core::words::and_list(&kinds)
        ));
    }
    (!said.is_empty()).then(|| said.join("; "))
}

/// `line` (a [`listing`]) with `note` inside its head's brackets, so it
/// leads: "Every one of your accounts (read by code, complete: 4; none is
/// called “web”, …): …".
fn with_note(line: &str, note: &str) -> String {
    match line.split_once("): ") {
        Some((head, rest)) => format!("{head}; {note}): {rest}"),
        None => format!("{line}; {note}"),
    }
}

/// A listing section's line: `total` `noun`, the names `said`, any not
/// said (past the cap, or hidden), then `beside`.
fn listing(noun: &str, total: usize, said: &[String], hidden: usize, beside: &str) -> String {
    if said.is_empty() && total > 0 {
        // A kind that keeps only its number.
        return format!(
            "Every one of your {noun} (read by code, complete: {total}): their names aren't kept{beside}"
        );
    }
    let unsaid = total.saturating_sub(said.len());
    let rest = if unsaid == 0 {
        format!("; no other {noun}")
    } else if hidden > 0 && hidden == unsaid {
        format!("; and {unsaid} whose names are hidden")
    } else {
        format!("; and {unsaid} more")
    };
    let names = if said.is_empty() {
        "none".to_owned()
    } else {
        said.join(", ")
    };
    format!("Every one of your {noun} (read by code, complete: {total}): {names}{rest}{beside}")
}

/// The records changed last, every one of them on a tie, in their order
/// (run 8, case 40: a stable sort said "Team" where `max_by_key` said
/// "Release", both changed at 2:01 AM).
fn newest_rows(
    rows: &[crate::features::bot::dto::BotRowInfo],
) -> Vec<(i64, &crate::features::bot::dto::BotRowInfo)> {
    let timed: Vec<_> = rows
        .iter()
        .filter(|r| !r.name_hidden)
        .filter_map(|r| r.at_ms.map(|at| (at, r)))
        .collect();
    let Some(top) = timed.iter().map(|(at, _)| *at).max() else {
        return Vec::new();
    };
    timed.into_iter().filter(|(at, _)| *at == top).collect()
}

impl Run<'_, '_> {
    /// The line of now: the clock's date, time and zone lines.
    pub(super) fn now_line(&self) -> String {
        let env = self.environment();
        env.clock_lines(self.goal.lang)
            .lines()
            .filter(|l| l.starts_with("- Now") || l.starts_with("- Time zone"))
            .map(|l| l.trim_start_matches("- ").to_owned())
            .collect::<Vec<_>>()
            .join("; ")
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
        self.world = self.goal.context.clone();
        true
    }

    /// 0.5.8 (the gate: "what is 3+5" was drafted "You have 4 accounts."
    /// off the card): a turn whose meaning is aside (general knowledge,
    /// small talk: [`super::sense::about_work`]) that names no kind and follows
    /// no talk keeps only the card's model line. Its counts stay the
    /// run's, so an answer that says one is still checked; the turn runs
    /// the model's loop as every turn does, and can still read.
    ///
    /// 0.5.9 (the misses audit 214, 228, 229; the complaints audit 66):
    /// never a turn that names one of the user's records ("what branch is
    /// web on"), one that asks Bot to keep something ("Remember: web
    /// matters most"), or one a feature node or Bot's own topic ranks for
    /// ("How often do you create Bot reports?"): those are about the
    /// user's world, and stripping the context left nothing to answer from.
    pub(super) fn card_aside(&mut self) {
        self.join_meaning();
        if self.cx.kind == RunKind::Sub
            || !super::asked::kinds_of(&self.goal.question).is_empty()
            || !self.goal.thread.talked.is_empty()
            || crate::features::bot::memory::asks_to_keep(&self.goal.question)
            || self.names_a_record()
            || self.asks_of_the_app()
        {
            return;
        }
        if super::sense::about_work(self.model, &self.goal.question, self.goal.lang)
            .is_some_and(|(work, _)| !work)
        {
            self.card.retain(|line| line.starts_with("Bot runs on"));
            self.aside = true;
            if let Some(meaning) = self.meaning.as_mut() {
                meaning.set_aside();
            }
        }
    }

    /// Whether the question names one of the user's records whole (the
    /// world model's own match, [`crate::features::ai::world::assemble::named_in`]).
    fn names_a_record(&self) -> bool {
        self.cx.reads.world().is_ok_and(|world| {
            !crate::features::ai::world::assemble::named_in(&world, &self.goal.question).is_empty()
        })
    }

    /// Whether a feature node or Bot's own topic ranks for the question
    /// (by its meaning and words, like every section).
    fn asks_of_the_app(&self) -> bool {
        crate::features::bot::features::FEATURES
            .iter()
            .map(|f| &f.section)
            .chain(crate::features::bot::about::TOPICS.iter())
            .any(|section| {
                crate::features::bot::seed::seeded_by(
                    section,
                    &self.goal.question,
                    crate::features::bot::seed::Here::default(),
                    self.meaning.as_ref(),
                )
                .is_some()
            })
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

    /// 0.5.9 (AJ-E3873): who Bot talks to, the user's card, read once a
    /// run (a sub-agent's task is Bot's, not the user's).
    ///
    /// 0.5.9 (the complaints audit, 30, 65; devon 49: the card fed every
    /// unwanted recap): an aside turn (thanks, a joke, small talk) keeps
    /// only who the user is (their name, the language they asked for), not
    /// what they told Bot to keep or their Accounts and projects.
    pub(super) fn give_you(&mut self, sink: &mut dyn RunSink) {
        self.take_setup(sink);
        self.you = if self.cx.kind == RunKind::Sub {
            Vec::new()
        } else {
            self.cx.reads.user_card()
        };
        self.read_walk(sink);
        // AJ-E3888: a setup step taken keeps who the user is whole (run 5:
        // "Next setup step", read as aside, lost "You use 3 Accounts", so
        // "say which apps you already see" had none to say).
        if self.aside && self.draft.is_none() {
            self.you.retain(|line| {
                line.starts_with("- Your name is ")
                    || line.starts_with("- You want my answers")
                    // AJ-E3871: "skip" or "later" in the setup walk may
                    // read as an aside; the walk's line stays.
                    || line.starts_with(crate::features::bot::setup::LINE_LEAD)
            });
        }
        if self.draft.is_some() {
            // The step clicked or chosen is taken: the walk's line saying
            // how to take one would only ask for it again.
            use crate::features::bot::setup::{IDLE_LEAD, LINE_LEAD};
            self.you
                .retain(|line| !line.starts_with(IDLE_LEAD) && !line.starts_with(LINE_LEAD));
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
        let carried = self.subject_carried();
        let lower = question.to_lowercase();
        let mut ranked: Vec<(f32, &Feature, String)> = FEATURES
            .iter()
            .filter(|feature| !carried || lower.contains(&feature.name.to_lowercase()))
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
                format!(
                    "{} {} [{handle}]{state} since {}",
                    crate::features::bot::tools::count::kind_noun(row.kind),
                    quoted(&row.title),
                    crate::features::bot::environment::time_words(*at, world.now_ms)
                )
            })
            .collect();
        self.world.insert(
            0,
            format!(
                "What changed lately, newest first (read by code; why: {}): {}",
                why.said(),
                said.join("; ")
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
            self.needs_in(sink, &needs, here, &why.said(), false);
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
        let here = seed::Here {
            screen: Some(&screen),
            filter: None,
            holds_selected: false,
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
            self.needs_in(sink, &needs, here, &why, true);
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
        here: crate::features::bot::seed::Here<'_>,
        why: &str,
        brief: bool,
    ) {
        use crate::features::bot::tools::count;
        let cx = self.cx;
        {
            // 0.5.7 (the control run, must 11: "what finished today?" read
            // the needs first and answered "two finished today or
            // yesterday"): a question the finished section matches by its
            // own words, and the needs alone don't, gets what finished,
            // without the needs line.
            let direct = !brief && self.finished_is_direct(here);
            let picked: Vec<crate::features::bot::dto::BotRowInfo> = if direct {
                Vec::new()
            } else {
                needs.iter().take(count::NEEDS_HANDLED).cloned().collect()
            };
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
            match count::finished_line_of(&finished, &finished_handles, now_ms) {
                Some(done) => self.world.insert(0, format!("{done} (why: {why})")),
                // Asked what finished, "nothing" is the answer.
                None if direct => self.world.insert(
                    0,
                    format!("Nothing finished in the last day (read by code; why: {why})."),
                ),
                None => {}
            }
            handles.extend(finished_handles);
            if !direct {
                let line = format!("{said} (why: {why})");
                self.world.insert(0, line);
            }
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

    /// Whether the question asks what finished in its own words, and the
    /// needs alone don't match it ([`count::FINISHED_SECTION`]).
    fn finished_is_direct(&self, here: crate::features::bot::seed::Here<'_>) -> bool {
        use crate::features::bot::tools::count;
        let by_words = |section| {
            matches!(
                crate::features::bot::seed::seeded_by(
                    section,
                    &self.goal.question,
                    here,
                    self.meaning.as_ref()
                ),
                Some(crate::features::bot::seed::Why::Word(_))
            )
        };
        by_words(&count::FINISHED_SECTION) && !by_words(&count::NEEDS_ONLY)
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
        let kinds = cx
            .reads
            .world()
            .ok()
            .map(|w| named_kinds(&w, &self.goal.question))
            .unwrap_or_default();
        let mut touched =
            abilities::touched_all(self.model, &self.goal.question, self.goal.lang, &names);
        // 0.5.10 (AJ-E3888, must 73 on the real model: "how do I add an
        // account" was answered "Switch account… in an ended session's
        // menu", an action its word "account" alone brought in beside the
        // guide's passage on Add an app): a question that says an FAQ
        // question whole is the guide's to answer, so of the actions only
        // those its passage names stay, before the most are taken.
        let passage: Vec<&String> = self
            .world
            .iter()
            .filter(|l| l.starts_with(crate::features::bot::tools::guide::PASSAGE_LEAD))
            .collect();
        if !passage.is_empty()
            && crate::features::bot::tools::guide::faq::found(
                &self.goal.question,
                self.meaning.as_ref(),
            )
            .is_some_and(|(_, by)| by == crate::features::bot::tools::guide::faq::By::Phrase)
        {
            touched.retain(|(a, _)| passage.iter().any(|l| l.contains(a.label)));
        }
        touched.truncate(abilities::MOST);
        let touched = abilities::fitting(touched, &kinds);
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
            // 0.5.7 (the control run, must 39: "hide alder" read the two
            // Alder accounts first and answered with one's sign-in): an
            // action the question names by its own word is the answer, so
            // it leads; one found only by meaning follows the facts.
            let by_its_word = touched
                .iter()
                .any(|(_, why)| matches!(why, crate::features::bot::seed::Why::Word(_)));
            if by_its_word {
                self.world.insert(0, line);
            } else {
                self.world.push(line);
            }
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
        let shipped_in = self.world.iter().any(|l| l.starts_with("What shipped ("));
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

    /// 0.5.8 (the gate: "List my accounts." answered "You have 4
    /// accounts." with the names refused, and "Find the account called
    /// web." named two that were close in meaning): each kind the question
    /// asks about ([`super::asked::kinds_of`], the one kind registry),
    /// every record of it by name, read by code and complete, so a list
    /// says them, a find says when none is called that, and "which"
    /// reads the newest. Records are handled; past [`LISTED_MAX`] names
    /// the rest are counted.
    ///
    /// 0.5.9 (AJ-E3872): then the world model's feature nodes and what
    /// changed lately, each when it ranks ([`Self::give_features`],
    /// [`Self::give_recent`]).
    pub(super) fn give_listing(&mut self, sink: &mut dyn RunSink) {
        self.give_kinds(sink);
        if self.subject_carried() {
            // Bot's own topic lines a phrase brought in give way too,
            // unless the question says the topic.
            let question = self.goal.question.to_lowercase();
            self.world.retain(|line| {
                !line.starts_with(crate::features::bot::about::LABELS[3])
                    || line
                        .split_once(" (")
                        .and_then(|(_, r)| r.split_once(')'))
                        .is_some_and(|(topic, _)| question.contains(topic))
            });
        }
        self.give_features(sink);
        self.give_recent(sink);
    }

    /// 0.5.10 (AJ-E3888, the coordinator's ruling on ranking): a follow-up
    /// that names no record and no kind ("how often this week?" right
    /// after Work's limit) is about what the conversation was about: its
    /// subject carries over, and a feature or Bot's own topic outranks it
    /// only when the question says its name.
    fn subject_carried(&self) -> bool {
        self.cx.kind == RunKind::Turn
            && !self.goal.thread.talked.is_empty()
            && super::asked::kinds_of(&self.goal.question).is_empty()
            && !self.names_a_record()
    }

    /// The asked kinds' listings ([`Self::give_listing`]).
    fn give_kinds(&mut self, sink: &mut dyn RunSink) {
        use crate::features::ai::kinds::{self, Kind};
        let cx = self.cx;
        // The user's turn only: a background job's slices each start
        // again, and its task reads what it needs.
        if cx.kind != RunKind::Turn {
            return;
        }
        let asked = super::asked::kinds_of(&self.goal.question);
        let Ok(world) = cx.reads.world() else {
            return;
        };
        let de = self.goal.lang == crate::features::bot::dto::BotLang::De;
        let resolved =
            crate::features::ai::world::assemble::named_records(&world, &self.goal.question);
        for kind in asked.into_iter().take(2) {
            let spec = kinds::spec(kind);
            let noun = if de { spec.de.1 } else { spec.en.1 };
            let rows = match kind {
                Kind::Account => Some(&world.accounts),
                Kind::Session => Some(&world.sessions),
                Kind::Task => Some(&world.tasks),
                Kind::Pool => Some(&world.pools),
                _ => None,
            };
            let (line, handles, names) = if let Some(rows) = rows {
                let (line, handles) = self.rows_listing(rows, noun, &world);
                (
                    line,
                    handles,
                    Some(rows.iter().map(|r| r.title.clone()).collect()),
                )
            } else if kind == Kind::Project {
                let said: Vec<String> = world
                    .projects
                    .iter()
                    .take(LISTED_MAX)
                    .map(|p| quoted(&p.name))
                    .collect();
                // Run 9, 17: which changed last, by its newest session.
                let newest: Vec<String> = crate::features::bot::world::newest_projects(&world)
                    .iter()
                    .map(|n| quoted(n))
                    .collect();
                let beside = match newest.as_slice() {
                    [] => String::new(),
                    [one] => format!("; the newest is {one}"),
                    tied => format!(
                        "; {} changed at the same time",
                        juggler_core::words::and_list(tied)
                    ),
                };
                (
                    listing(noun, world.projects.len(), &said, 0, &beside),
                    Vec::new(),
                    Some(world.projects.iter().map(|p| p.name.clone()).collect()),
                )
            } else {
                let Some((line, names)) = listed_listing(cx, kind, noun) else {
                    continue;
                };
                (line, Vec::new(), names)
            };
            let line = match names.and_then(|names| not_called(&resolved, &names)) {
                Some(note) => with_note(&line, &note),
                None => line,
            };
            self.world.insert(0, line);
            self.seeded_step(sink, "seeded_listing", spec.key, &handles);
        }
    }

    /// A record kind's listing: each by name with its handle and state (a
    /// task with its pool, a pool with how many tasks it holds: 220), how
    /// many are in each state (plainly when none is stuck: the gate's "Is
    /// any task stuck right now?" said two blocked tasks were), which
    /// started first when start times are kept (213), and the newest, or
    /// that no time of change is kept. 212: never "the newest: X", whose
    /// colon a cut sentence ended on.
    fn rows_listing(
        &mut self,
        rows: &[crate::features::bot::dto::BotRowInfo],
        noun: &str,
        world: &crate::features::bot::world::World,
    ) -> (String, Vec<String>) {
        use std::fmt::Write as _;
        let mut handles = Vec::new();
        let mut said = Vec::new();
        let mut hidden = 0usize;
        let mut states: Vec<(&'static str, usize)> = Vec::new();
        for row in rows {
            if let Some(state) = row.state {
                let code = state.code();
                match states.iter_mut().find(|(c, _)| *c == code) {
                    Some((_, n)) => *n += 1,
                    None => states.push((code, 1)),
                }
            }
            if row.name_hidden {
                hidden += 1;
            } else if said.len() < LISTED_MAX {
                let handle = self.refs.issue(row);
                let mut state = row
                    .state
                    .map(|s| format!(", {}", s.code().replace('_', " ")))
                    .unwrap_or_default();
                if let Some(pool) = &row.pool {
                    let _ = write!(state, ", in pool {}", quoted(pool));
                }
                if row.kind == crate::features::bot::dto::BotRowKind::Pool {
                    let tasks = world
                        .tasks
                        .iter()
                        .filter(|t| t.pool_id.as_deref() == Some(row.id.as_str()))
                        .count();
                    let _ = write!(
                        state,
                        ", {tasks} {}",
                        if tasks == 1 { "task" } else { "tasks" }
                    );
                }
                said.push(format!("{} [{handle}]{state}", quoted(&row.title)));
                handles.push(handle);
            }
        }
        let mut beside = String::new();
        // 0.5.10 (run 9, case 84): the count by state leads the listing,
        // in its head, so a tight fit keeps it with the rows.
        let mut by_state = None;
        if !states.is_empty() {
            let each: Vec<String> = states
                .iter()
                .map(|(c, n)| format!("{n} {}", c.replace('_', " ")))
                .collect();
            by_state = Some(format!("by state: {}", each.join(", ")));
            let stuck = crate::features::bot::dto::BotState::Stuck.code();
            if !states.iter().any(|(c, _)| *c == stuck) {
                let _ = write!(beside, "; none of these {noun} is stuck");
            }
        }
        // 213: the start order, first to last, when starts are kept.
        let mut started: Vec<(i64, &crate::features::bot::dto::BotRowInfo)> = rows
            .iter()
            .filter(|r| !r.name_hidden)
            .filter_map(|r| r.started_ms.map(|at| (at, r)))
            .collect();
        started.sort_by_key(|(at, _)| *at);
        if started.len() > 1 {
            let order: Vec<String> = started
                .iter()
                .take(LISTED_MAX)
                .map(|(_, r)| quoted(&r.title))
                .collect();
            let _ = write!(
                beside,
                "; {} started first; in the order they started: {}",
                order.first().cloned().unwrap_or_default(),
                order.join(", then ")
            );
        }
        match newest_rows(rows).as_slice() {
            [] => {
                let _ = write!(beside, "; AI Juggler keeps no time of change for {noun}");
            }
            [(_, r)] => {
                let _ = write!(beside, "; the newest is {}", quoted(&r.title));
            }
            tied @ [(at, _), ..] => {
                let names: Vec<String> = tied.iter().map(|(_, r)| quoted(&r.title)).collect();
                let _ = write!(
                    beside,
                    "; {} {} changed at {}",
                    juggler_core::words::and_list(&names),
                    if tied.len() == 2 { "both" } else { "all" },
                    crate::features::bot::environment::time_words(*at, world.now_ms)
                );
            }
        }
        let line = listing(noun, rows.len(), &said, hidden, &beside);
        let line = by_state.map_or_else(|| line.clone(), |counts| with_note(&line, &counts));
        (line, handles)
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
    /// shows it and the answer links its screen; its lines are what Bot
    /// read about itself, said when nothing else checks.
    pub(super) fn give_about(&mut self, sink: &mut dyn RunSink) {
        let mut topics: Vec<String> = Vec::new();
        for line in &self.world {
            // "You told Bot (memory): …", "About you, Bot (reports), in your
            // own words: …".
            let Some((topic, said)) = crate::features::bot::about::LABELS
                .iter()
                .find_map(|label| line.strip_prefix(label)?.strip_prefix(" ("))
                .and_then(|r| {
                    let own = format!("){}: ", crate::features::bot::about::OWN_WORDS);
                    r.split_once(own.as_str()).or_else(|| r.split_once("): "))
                })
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

/// The kinds of the records `question` names by their whole name (an
/// Account "Team B" in "move login to team B"): "account", "pool".
fn named_kinds(world: &crate::features::bot::world::World, question: &str) -> Vec<&'static str> {
    let asked = format!(
        " {} ",
        question.to_lowercase().replace(['?', '!', ','], " ")
    );
    let mut kinds = Vec::new();
    for (rows, kind) in [(&world.accounts, "account"), (&world.pools, "pool")] {
        let named = rows.iter().any(|row| {
            let name = row
                .title
                .split(" \u{b7} ")
                .next()
                .unwrap_or(&row.title)
                .to_lowercase();
            !name.is_empty() && asked.contains(&format!(" {name} "))
        });
        if named {
            kinds.push(kind);
        }
    }
    kinds
}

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

/// The smart context read before the first step (north star §1): the
/// screen's record on top and the records talked about seed the world
/// model beside the question's words and meaning.
pub(super) fn smart_context(
    cx: &super::RunCx<'_>,
    goal: &super::Goal,
    meaning: Option<&crate::features::bot::meaning::Meaning>,
    refs: &mut crate::features::ai::tools::refs::RefTable,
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
        })
        .unwrap_or_default()
        .into_iter()
        // 0.5.7 (the control run, must 38): each line naming a record
        // carries its handle, as every other section's does, so an answer
        // cites it instead of making one up; 0.5.9: the records it holds
        // too (a project's sessions, a pool's tasks).
        .map(|(line, rows)| {
            if rows.is_empty() {
                return line;
            }
            let handles: Vec<String> = rows.iter().map(|row| refs.issue(row)).collect();
            crate::features::ai::world::resolve::cite(&line, &rows, &handles)
        })
        .collect()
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

    /// Run 8, cases 7, 14 and 55 ("Find the account called web." named
    /// an Account): a name the question resolved to other kinds' records
    /// leads the listing, with whose name it is.
    #[test]
    fn a_listings_states_lead_it_and_survive_a_tight_fit() {
        // Run 9, case 84: "all read" while 2 of 9 were unread.
        let names: Vec<String> = [
            "Pull request 8 is closed",
            "team-a is almost out of room \u{b7} unread",
            "web finished its turn \u{b7} unread",
            "4 new commits on main",
        ]
        .map(str::to_owned)
        .to_vec();
        assert_eq!(super::state_counts(&names).as_deref(), Some("2 unread"));
        assert_eq!(super::state_counts(&names[..1]), None);
        let said: Vec<String> = names.iter().map(|n| super::quoted(n)).collect();
        let line = super::with_note(
            &super::listing("notifications", 4, &said, 0, ""),
            "2 unread",
        );
        assert!(
            line.starts_with(
                "Every one of your notifications (read by code, complete: 4; 2 unread): "
            ),
            "{line}"
        );
    }

    #[test]
    fn a_name_no_record_of_the_kind_has_is_said() {
        let named = [("project", "web".to_owned()), ("pool", "web".to_owned())];
        let accounts = ["Work".to_owned(), "work".to_owned()];
        let note = super::not_called(&named, &accounts).unwrap();
        assert_eq!(
            note,
            "none is called \u{201c}web\u{201d}, a project's and a pool's name"
        );
        assert_eq!(
            super::with_note(
                "Every one of your accounts (read by code, complete: 2): \u{201c}Work\u{201d}; no other accounts",
                &note
            ),
            "Every one of your accounts (read by code, complete: 2; none is called \u{201c}web\u{201d}, a project's and a pool's name): \u{201c}Work\u{201d}; no other accounts"
        );
        // A record of the kind called that: nothing to say.
        let pools = ["web \u{b7} all sessions".to_owned()];
        assert_eq!(super::not_called(&named, &pools), None);
        assert_eq!(super::not_called(&[], &accounts), None);
    }
}
