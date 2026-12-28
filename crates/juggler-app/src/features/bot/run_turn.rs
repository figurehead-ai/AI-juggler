//! ADR-0040 §13 step 15 (AJ-E3836, D-162): **Bot answers through the
//! agent loop.** A question is a `turn` run ([`super::agent::run`]): the
//! model chooses what to read, code runs the read tools and checks the
//! answer. The turn keeps what the window shows (the checked sentences
//! and the records they cite, or what was checked when no answer could
//! be), and the run is kept with its steps ([`super::jobs::keep_run`]).
//!
//! **What stays code** (§12): "Remember …". 0.5.6: the loop is the only
//! path; a question whose first step fits no `BotStep` row fails as too
//! long, and nothing answers in its place.
//!
//! **A run's draft is its turn's card** (ADR-0040 §3.3): the `draft`
//! tool's watch or reminder opens the Watches form or the reminder draft
//! (`watch_draft::of_loop`), a report preference its card. When a run's
//! budget runs out on long work, its card offers the background job.

use std::sync::Arc;

use juggler_core::storage::memory::{Actor, NewEvent, NewTurn, Stream};

use super::agent::budget::RunKind;
use super::agent::{GOAL_MAX, Goal, NoSink, Outcome, RunCx, RunEnd, StepKind, run};
use super::dto::{
    BotGeneral, BotLooked, BotOutcome, BotRef, BotRowInfo, BotScope, BotTurnInfo, BotUnknown,
    BotWritten,
};
use super::history::{Meta, cites_json, shown_text, turn_info};
use super::model::BotModel;
use super::world::World;
use crate::error::{AppError, AppResult};
use crate::features::ai::engine::Stop;
use crate::features::ai::run::AiFailure;
use crate::state::AppState;

/// The most records a turn shows as "what I checked".
const SHOWN: usize = 8;

/// What one question brings to its run.
pub struct Ask<'a> {
    /// The question as kept (secrets masked).
    pub question: &'a str,
    /// The user's own words (a post's ask without the post's words).
    pub asked: &'a str,
    /// Its chips.
    pub refs: Vec<BotRef>,
    /// The scope it rode on, kept with the turn.
    pub scope: Option<BotScope>,
    /// What the turn keeps beside it so far (its language, chips, memories
    /// used).
    pub meta: Meta,
    /// The records now.
    pub world: &'a World,
    /// The user's own words in this topic, oldest first, this question
    /// last.
    pub user_words: Vec<String>,
    /// The memories the question used, by subject: each is linked to the
    /// turn, so its forget reaches the turn too (ADR-0037 §1.5).
    pub linked: Vec<String>,
    /// 0.5.5 J23: the window's own id for this ask and the topic it is
    /// in: each step is told to the window as it ends, so the working row
    /// lists them (none: nothing is told).
    pub live: Option<(String, String)>,
    /// 0.5.6: the screen it was asked from.
    pub here: Option<super::dto::BotHere>,
    /// 0.5.10 (AJ-E3888): the setup way in clicked, if one was.
    pub setup: Option<String>,
    /// When the user sent it: the turn's wall counts from here.
    pub sent: std::time::Instant,
}

/// 0.5.5 J23: a foreground run's steps, told to the window as they end
/// (`bot://run-changed`, the background jobs' own event, its run the
/// ask's id), never kept: the run is kept whole with its turn.
struct AskSink {
    ask: String,
    topic: String,
}

impl super::agent::RunSink for AskSink {
    fn step(&mut self, step: &super::agent::StepRecord) {
        super::background::tell(&super::background::BotRunChanged {
            run_id: self.ask.clone(),
            conversation_id: self.topic.clone(),
            state: "running".to_owned(),
            step: Some(super::background::step_line(step)),
        });
    }
}

/// The steps that read or delegated, counted by code.
fn reads(end: &RunEnd) -> u32 {
    let n = end
        .steps
        .iter()
        .filter(|s| {
            matches!(
                s.kind,
                Some(StepKind::Tool | StepKind::Sub | StepKind::Note)
            )
        })
        .count();
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// How the run ended, as the turn shows it.
pub(super) struct Shown {
    /// The turn's outcome.
    pub outcome: BotOutcome,
    /// The records it shows: the ones cited, or what was checked.
    pub rows: Vec<BotRowInfo>,
    /// The checked sentences, citing `rows`.
    pub written: Option<BotWritten>,
    /// A general answer (no record cited).
    pub general: Option<BotGeneral>,
    /// Why the engine failed.
    pub failure: Option<AiFailure>,
    /// Why there is no answer.
    pub unknown: Option<BotUnknown>,
}

/// A run's end as a turn shows it (a question's, or a background job's
/// result).
pub(super) fn shown(end: &RunEnd, model_name: String) -> Shown {
    let checked_rows = || end.refs.rows().take(SHOWN).cloned().collect::<Vec<_>>();
    let mut out = Shown {
        outcome: BotOutcome::DontKnow,
        rows: Vec::new(),
        written: None,
        general: None,
        failure: None,
        unknown: None,
    };
    match &end.outcome {
        Outcome::Answered(checked) if checked.general => {
            out.outcome = BotOutcome::General;
            out.general = Some(BotGeneral {
                // 0.5.11: one sentence per line, so the window shows the
                // answer first and lists what follows it.
                text: checked
                    .parts
                    .iter()
                    .map(|p| p.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n"),
                model_name,
                off_topic: false,
            });
        }
        Outcome::Answered(checked) => {
            out.outcome = BotOutcome::Answered;
            out.rows.clone_from(&checked.rows);
            out.written = Some(BotWritten {
                parts: checked.parts.clone(),
                model_name,
                on_this_mac: true,
            });
        }
        Outcome::Failed(failure) => {
            out.outcome = BotOutcome::Failed;
            out.failure = Some(*failure);
            out.rows = checked_rows();
        }
        // ADR-0040 §2.3: long work offers the background job (its card
        // says so), with what was read so far.
        Outcome::OfferJob => out.rows = checked_rows(),
        // 0.5.7: no refusal box. A question's loop ends on what checks or
        // on the last resort (`agent::ending`); a background job's result
        // that didn't check ends on the last resort too, in the turn's
        // language (Bot v3 §3.6): the records it read as linked rows under
        // one neutral line, else the line that Bot couldn't answer. Code
        // writes no sentence about the records.
        Outcome::Unchecked(_) | Outcome::Budget(_) => {
            let rows: Vec<BotRowInfo> = checked_rows()
                .into_iter()
                .filter(|row| !row.title.trim().is_empty())
                .collect();
            if rows.is_empty() {
                out.outcome = BotOutcome::General;
                out.general = Some(BotGeneral {
                    text: super::agent::resort::unanswered_with(end.draft.as_ref(), end.lang)
                        .to_owned(),
                    model_name,
                    off_topic: false,
                });
            } else {
                out.outcome = BotOutcome::Answered;
                out.written = Some(BotWritten {
                    parts: vec![super::dto::BotWrittenPart {
                        text: super::agent::resort::lead(end.lang).to_owned(),
                        cites: Vec::new(),
                    }],
                    model_name,
                    on_this_mac: true,
                });
                out.rows = rows;
            }
        }
        Outcome::Stopped | Outcome::NoRow | Outcome::Sliced | Outcome::Paused => {}
    }
    out
}

/// ADR-0040 §2.3 and §3.3: the card a run's end offers the user: the
/// background job when its budget ran out on long work, or the
/// report-preferences card its draft filled (ADR-0042 §6.2).
pub(super) fn card_of(end: &RunEnd) -> Option<super::dto::BotCard> {
    use crate::features::ai::tools::ConfirmDraft;
    if end.outcome == Outcome::OfferJob {
        return Some(super::dto::BotCard::BackgroundJob);
    }
    match &end.draft {
        Some(ConfirmDraft::ReportPrefs { changes }) => super::report_card::card(changes.clone()),
        _ => None,
    }
}

/// The card a question's turn shows: [`card_of`]'s, or (AJ-E3871) a
/// setup step's, from the walk before this turn.
fn turn_card(state: &AppState, world: &World, end: &RunEnd) -> Option<super::dto::BotCard> {
    match &end.draft {
        Some(crate::features::ai::tools::ConfirmDraft::Setup { act }) => {
            super::setup_commands::card_for(state, world, act)
        }
        Some(crate::features::ai::tools::ConfirmDraft::ForgetAsk { keys, more }) => {
            Some(super::dto::BotCard::Forget {
                keys: keys.clone(),
                more: *more,
            })
        }
        _ => card_of(end),
    }
}

/// 0.5.6 (the coordinator's ruling: the link, never the words): an answer
/// that read what Bot keeps or how it reports links that screen under it.
fn about_bot_link(end: &RunEnd, general: bool) -> Option<super::dto::BotShortcut> {
    let topic = end
        .steps
        .iter()
        // 0.5.7: read by the model, or brought in by the smart context.
        // An answer that cites no record (the bank's "whats a webhook",
        // after the model read the memory topic on its own) links only a
        // topic the question itself brought in.
        .filter(|s| {
            let tools: &[&str] = if general {
                &["smart_context"]
            } else {
                &["about_bot", "smart_context"]
            };
            s.tool.as_deref().is_some_and(|t| tools.contains(&t)) && s.outcome == "ok"
        })
        .filter_map(|s| s.args.as_deref())
        .filter_map(|args| serde_json::from_str::<serde_json::Value>(args).ok())
        .filter_map(|args| args["topic"].as_str().map(str::to_owned))
        .next_back()?;
    match topic.as_str() {
        "memory" => Some(super::dto::BotShortcut::Memory),
        "reports" => Some(super::dto::BotShortcut::HowReports),
        _ => None,
    }
}

/// The screen's lines, its records issued as chips; 0.5.7: the record the
/// screen is about said with its state now, when the world holds it.
fn screen_lines(
    ask: &Ask<'_>,
    chips: &mut Vec<crate::features::ai::tools::Issued>,
    on_device: bool,
) -> Vec<String> {
    let Some(here) = ask.here.as_ref() else {
        return Vec::new();
    };
    let world = ask.world;
    let about = here.about.as_ref().and_then(|about| {
        let kind = super::background::row_kind(about.kind)?;
        world
            .sessions
            .iter()
            .chain(&world.tasks)
            .chain(&world.accounts)
            .chain(&world.pools)
            .find(|row| row.kind == kind && row.id == about.id)
    });
    super::agent::given::here_lines_live(
        here,
        chips,
        on_device,
        about.map(|row| (row, world.now_ms, world.offset_hours)),
    )
}

/// 0.5.9: the language the user asked Bot to answer and report in (the
/// `lang:user` key's tag), when Bot writes it (English or German); none
/// for no key, or a language Bot doesn't write (the question's language
/// answers then).
fn asked_lang(state: &AppState) -> Option<super::dto::BotLang> {
    let storage = state.storage.lock().ok()?;
    let tag = super::memory::kept_lang(&storage)?;
    crate::features::reports::reader::of_locale(&tag)
}

/// The turn's language and this question against the conversation.
/// 0.5.9: the language the user asked Bot to answer in (its one key, the
/// model's structured tag), when Bot writes it; else (0.5.7) the engine's
/// language recognizer when it is sure, the question's own reading
/// otherwise. 0.5.11: Bot's earlier words of this sitting only, never its
/// answer to the same question.
fn lang_and_asked(
    state: &AppState,
    model: &dyn BotModel,
    ask: &Ask<'_>,
    (now, turns): (i64, &[juggler_core::storage::memory::Turn]),
) -> (super::dto::BotLang, super::talked::Asked) {
    let lang = asked_lang(state).unwrap_or_else(|| {
        super::agent::sense::question_lang(model, ask.asked.trim(), ask.meta.lang)
    });
    let asked = super::talked::Asked {
        now_ms: now,
        again: super::talked::asked_again(model, ask.asked.trim(), lang, turns),
    };
    (lang, asked)
}

/// The turn's reads in the conversation's topic, told what is already
/// given: the exchanges the history sends whole, then (0.5.10) the
/// questions the ledger lists, so the smart context says neither again
/// as "earlier".
fn reads_in_topic(
    state: &Arc<AppState>,
    now: i64,
    recent: &[(String, String)],
    (turns, open): (
        &[juggler_core::storage::memory::Turn],
        Option<super::open_card::OpenCard>,
    ),
) -> (
    super::tools::app_reads::AppReads,
    Option<super::open_card::OpenCard>,
) {
    use crate::features::ai::tools::reads::Reads;
    let mut given = recent.to_vec();
    for question in super::ledger::covered(turns, super::talked::RECENT) {
        if !given.iter().any(|(q, _)| *q == question) {
            given.push((question, String::new()));
        }
    }
    let reads = super::tools::app_reads::AppReads::new(state, now)
        .in_topic(turns.first().map(|t| t.topic.as_str()), &given);
    // 0.5.11: the open card, with only the memories still kept.
    let open =
        open.and_then(|o| super::open_card::still_kept(state, o, &|key| reads.memory_text(key)));
    let (keys, fresh) = super::open_card::forget_keys(open.as_ref());
    (reads.with_asked_forget(keys, fresh), open)
}

/// 0.5.11 (the seeded-card run): the open card's line, first on the
/// screen part (its fixed lines are never cut), so a reply can answer it.
fn open_card_line(
    reads: &super::tools::app_reads::AppReads,
    open: Option<&super::open_card::OpenCard>,
) -> Option<String> {
    use crate::features::ai::tools::reads::Reads;
    super::open_card::line(&open?.card, &|key| reads.memory_text(key).ok().flatten())
}

/// 0.5.11: whether the user's `question` reads as about the open forget
/// card (its memories read now).
fn about_open_card(
    reads: &super::tools::app_reads::AppReads,
    question: &str,
    open: &super::open_card::OpenCard,
) -> bool {
    use crate::features::ai::tools::reads::Reads;
    let super::dto::BotCard::Forget { keys, .. } = &open.card else {
        return false;
    };
    let shown: Vec<(String, String)> = keys
        .iter()
        .filter_map(|key| Some((key.clone(), reads.memory_text(key).ok().flatten()?)))
        .collect();
    super::tools::more::about_card(question, &shown)
}

/// A run's outcome with its failure named. 0.5.11 (D-200; the
/// five-angle review: the recorded-request harness read a window of 0 on
/// this Mac and every request failed "too long"): a run with no row
/// because the engine gave no window at all (its route can't serve: the
/// helper didn't start, the model is off) fails with the engine's own
/// reason, never as a prompt too long; any other run with no row, or a
/// core that overflowed, is too long.
fn failed_why(outcome: Outcome, model: &dyn BotModel) -> Outcome {
    if outcome == Outcome::NoRow && model.status().context_tokens.is_none() {
        return Outcome::Failed(model.status().failure.unwrap_or(AiFailure::Off));
    }
    if matches!(
        outcome,
        Outcome::NoRow | Outcome::Unchecked("core_overflow")
    ) {
        return Outcome::Failed(AiFailure::TooLong);
    }
    outcome
}

/// Answers `ask` through the loop (0.5.6: Bot's only path): the turn as
/// the window shows it. An engine whose window holds no `BotStep` row
/// can't run Bot's steps: the turn says so (too long), nothing else
/// answers.
///
/// # Errors
///
/// Storage failures.
#[expect(
    clippy::too_many_lines,
    reason = "one turn in order: its thread, its run, then what is kept"
)]
pub fn answer(
    state: &Arc<AppState>,
    model: &dyn BotModel,
    stop: &Stop,
    ask: Ask<'_>,
) -> AppResult<BotTurnInfo> {
    let now = ask.world.now_ms;
    // The listing timer gives way while a question is answered.
    let asking = super::tools::count::asking();
    let status = model.status();
    let mut chips: Vec<_> = ask.refs.iter().map(BotRef::issued).collect();
    // 0.5.6: the screen first; its records are chips a tool may open.
    let here = screen_lines(&ask, &mut chips, status.on_this_computer());
    let turns = super::commands::topic_turns(state, super::ledger::TURNS).unwrap_or_default();
    let open = super::open_card::of(&turns);
    let (lang, asked) = lang_and_asked(state, model, &ask, (now, &turns));
    let mut goal = Goal {
        question: ask.asked.trim().chars().take(GOAL_MAX).collect(),
        lang,
        chips,
        // AJ-E3819 R1: ADR-0037 §5.4's ledger, built by code from the
        // topic's kept turns; 0.5.6: on every question (the short-term
        // tier), never gated by the question's words. 0.5.7: the turns
        // before the thread's recent ones.
        conversation: super::ledger::older(&turns, super::talked::RECENT),
        // 0.5.7: the last exchanges and the records talked about, above
        // the screen (the coordinator's ruling on follow-ups).
        thread: super::talked::Thread {
            // Bot v3 §3.6: what the conversation's last answered turns
            // were given, read again by key before it is trusted.
            given: turns
                .first()
                .map(|t| super::given_before::of(&t.topic))
                .unwrap_or_default(),
            ..super::talked::thread(&turns, Some(ask.world), &asked)
        },
        here,
        place: super::agent::Place::of(ask.here.as_ref()).clicked(ask.setup.clone()),
        context: Vec::new(),
    };
    // 0.5.7 (D-184): the records as they relate now, in the world model
    // before the walk, so a first question on a fresh install walks the
    // user's records. 0.5.10 (AJ-E3886, Bot memory v2 §13.9): only when
    // they changed since the last sync (a fingerprint, no diff), and only
    // then the changed nodes' meanings embedded, so the question's meaning
    // seeds the walk beside its words; the upkeep catches up the rest.
    if crate::features::ai::world::maintain::sync_if_changed(state, ask.world) {
        super::graph_meaning::fill_in(state, model, ask.world, super::graph_meaning::FILL_PER_TURN);
    }
    // 0.5.10 (AJ-E3886): the conversation's topic seeds the context with
    // its own earlier turns (production passed none, so none ever did).
    let (reads_now, open) = reads_in_topic(state, now, &goal.thread.recent, (&turns, open));
    if let Some(line) = open_card_line(&reads_now, open.as_ref()) {
        goal.here.insert(0, line);
    }
    let registry = crate::features::ai::tools::registry::shared();
    let cx = RunCx {
        reads: &reads_now,
        registry: &registry,
        kind: RunKind::Turn,
        lane: None,
        on_device: status.on_this_computer(),
        last_messages: crate::features::conversations::last_messages::enabled(state),
        now_ms: now,
        stop,
        user_words: &ask.user_words,
        // ADR-0042 §6.2: a run's report-preferences draft shows as its
        // card (the other drafts are code's, before the loop).
        drafts: true,
        budget: None,
        // The coordinator (2026-12-23): the wall counts from the send.
        waited_ms: u64::try_from(ask.sent.elapsed().as_millis()).unwrap_or(u64::MAX),
    };
    let _recording = super::debug_log::begin_turn(state, &status, &goal, &ask, &turns);
    let mut end = match ask.live.clone() {
        Some((ask_id, topic)) => run(&cx, &goal, model, &mut AskSink { ask: ask_id, topic }),
        None => run(&cx, &goal, model, &mut NoSink),
    };
    end.outcome = failed_why(end.outcome, model);
    if end.outcome == Outcome::Stopped || stop.stopped() {
        super::debug_log::ended(&end, None, Some("stopped"));
        let info = super::commands::stopped_turn(state, ask.world, ask.question, ask.scope)?;
        super::open_card::carry_onto(state, &info.id, open.as_ref());
        keep(state, &info.id, &goal, &end);
        return Ok(info);
    }
    // 0.5.6: a watch or a reminder the loop drafted opens its form (or
    // its confirm card); only the user's click adds it.
    if let Some(drafted) = end
        .draft
        .as_ref()
        .and_then(|draft| super::watch_draft::of_loop(state, ask.world, ask.asked, draft))
    {
        super::debug_log::ended(&end, None, Some("watch_form"));
        let info = super::commands::watch_turn(state, ask.world, ask.question, drafted)?;
        super::open_card::carry_onto(state, &info.id, open.as_ref());
        keep(state, &info.id, &goal, &end);
        return Ok(info);
    }
    let model_name = end
        .model_name
        .clone()
        .or(status.model_name)
        .unwrap_or_default();
    let shown = shown(&end, model_name);
    super::debug_log::ended(&end, Some(&shown), None);
    let run_id = super::jobs::fresh_id(now);
    let mut meta = Meta {
        refs: ask.refs.clone(),
        scope: ask.scope.clone(),
        looked: Some(BotLooked {
            reach: "run".to_owned(),
            scope: None,
            memories: u32::try_from(ask.meta.used.len()).unwrap_or(0),
            run: Some(run_id.clone()),
            steps: Some(reads(&end)),
            records: Some(end.records_checked),
            counted: None,
        }),
        total: end.records_checked,
        unknown: shown.unknown,
        failure: shown.failure,
        ..ask.meta
    };
    meta.answered_by(shown.written.as_ref(), shown.general.as_ref());
    // 0.5.11: a card stays open until answered ([`super::open_card`]).
    let about = |o: &super::open_card::OpenCard| about_open_card(&reads_now, ask.asked, o);
    let new_card = turn_card(state, ask.world, &end);
    super::open_card::this_turns(state, &mut meta, new_card, &end, open.as_ref(), &about);
    if shown.unknown.is_none() {
        meta.shortcut = about_bot_link(&end, shown.general.is_some());
    }
    // 0.5.6: the memory the user asked to keep is named by the turn as it
    // is kept (one write), then written from it.
    meta.memory = remembered_key(ask.world, end.draft.as_ref());
    let kept = keep_turn(state, ask.question, &ask.linked, &shown, &end, &meta, now)?;
    super::given_before::keep(&kept.topic, &kept.id, end.given.clone());
    keep_as(state, &run_id, &kept, &goal, &end);
    let memory = kept_memory(state, ask.world, &end, &kept.id)?;
    let mut info = turn_info(&kept, None, &|_| None);
    info.memory = memory;
    info.rows = shown.rows;
    info.written = shown.written;
    info.general = shown.general;
    info.live = true;
    drop(asking);
    time_listings_later(state, now);
    Ok(info)
}

/// After the answer, off the turn: the card's kinds whose listing was
/// never timed (every turn started past the gathering limit) are timed,
/// one at a time, giving way as soon as another question starts, so the
/// next turn knows which are quick.
fn time_listings_later(state: &Arc<AppState>, now: i64) {
    if super::tools::count::untimed().is_empty() {
        return;
    }
    // A test's listing times are its thread's own, and its app state goes
    // when it ends: there the timer runs on the turn's thread, and only
    // in a test that asks for it.
    #[cfg(test)]
    if super::tools::count::later_here() {
        let reads = super::tools::app_reads::AppReads::new(state, now);
        super::tools::count::time_untimed(&reads, &super::tools::count::asking_now);
    }
    #[cfg(not(test))]
    {
        let state = Arc::clone(state);
        super::tools::count::time_off_turn(
            &super::tools::count::TIMER,
            move || super::tools::app_reads::AppReads::new(&state, now),
            super::tools::count::asking_now,
        );
    }
}

/// The key the memory this turn keeps goes under, named before it is
/// written (0.5.9, AJ-E3873: a name's one key; a reply language's one
/// key).
fn remembered_key(
    world: &super::world::World,
    draft: Option<&crate::features::ai::tools::ConfirmDraft>,
) -> Option<String> {
    use crate::features::ai::tools::ConfirmDraft;
    match draft? {
        ConfirmDraft::Remember { name: Some(_), .. } => Some(super::memory::NAME_KEY.to_owned()),
        ConfirmDraft::Remember {
            reply_language: Some(_),
            ..
        } => Some(super::memory::LANG_KEY.to_owned()),
        ConfirmDraft::Remember {
            text, about, slot, ..
        } => Some(super::memory::key_for_told(
            world,
            text,
            told(
                about.as_ref(),
                slot.as_deref().and_then(super::memory::Slot::of),
            ),
        )),
        _ => None,
    }
}

/// What the model's `remember` call said the memory is (0.5.11).
const fn told(
    about: Option<&crate::features::ai::tools::Issued>,
    slot: Option<super::memory::Slot>,
) -> super::memory::Told<'_> {
    super::memory::Told { slot, about }
}

/// 0.5.6: what the user asked Bot to remember or forget in this turn (the
/// `remember` and `forget` tools' drafts), applied once the turn is kept:
/// the memory is written from this turn (so forgetting it clears the
/// message it came from) through the store's write gate, or forgotten,
/// every version. The memory kept, for the turn's receipt.
fn kept_memory(
    state: &Arc<AppState>,
    world: &super::world::World,
    end: &RunEnd,
    turn: &str,
) -> AppResult<Option<super::dto::BotMemoryInfo>> {
    use crate::features::ai::tools::ConfirmDraft;
    match &end.draft {
        Some(ConfirmDraft::Remember {
            name: Some(name), ..
        }) => super::memory::remember_name(state, world, name, turn),
        Some(ConfirmDraft::Remember {
            reply_language: Some(tag),
            ..
        }) => super::memory::remember_lang(state, world, tag, turn),
        Some(ConfirmDraft::Remember {
            text, about, slot, ..
        }) => super::memory::remember_told(
            state,
            world,
            text,
            told(
                about.as_ref(),
                slot.as_deref().and_then(super::memory::Slot::of),
            ),
            turn,
        ),
        Some(ConfirmDraft::Forget { key, .. }) => {
            super::memory::forget(state, key)?;
            Ok(None)
        }
        // AJ-E3871: the setup walk's step, kept as the user's own memory.
        Some(ConfirmDraft::Setup { act }) => {
            super::setup_commands::apply(state, act, turn, world.now_ms)?;
            Ok(None)
        }
        _ => Ok(None),
    }
}

/// The turn kept for a run's answer, the AI log's event, the memories it
/// used linked to it, and the turn in the world model (ADR-0038 §5), as
/// the single-shot path keeps a turn.
fn keep_turn(
    state: &Arc<AppState>,
    question: &str,
    linked: &[String],
    shown: &Shown,
    end: &RunEnd,
    meta: &Meta,
    now: i64,
) -> AppResult<juggler_core::storage::memory::Turn> {
    let entities = serde_json::to_string(meta).unwrap_or_else(|_| "{}".to_owned());
    let text = shown_text(shown.written.as_ref())
        .or_else(|| shown.general.as_ref().map(|g| g.text.clone()));
    let agent_words =
        shown.rows.iter().any(|r| r.quote.is_some()) || end.steps.iter().any(|s| s.untrusted);
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let kept = storage
        .chat()
        .append(&NewTurn {
            at_ms: now,
            question,
            outcome: shown.outcome.code(),
            shown: text.as_deref(),
            cites: &cites_json(&shown.rows),
            entities: &entities,
            has_agent_words: agent_words,
        })
        .map_err(super::commands::memory_error)?;
    let mut event = NewEvent::new(now, Stream::Chat, "turn", Actor::User);
    event.subject = Some(("chat_turn", kept.id.clone()));
    event.payload = serde_json::json!({
        "outcome": shown.outcome.code(),
        "rows": shown.rows.len(),
        "run": end.outcome.code(),
        "steps": end.used.steps,
        "tools": end.used.tools,
        "records": end.records_checked,
        "failure": shown.failure.map(AiFailure::code),
    });
    let _ = storage.ai_log().append(&event, None);
    // ADR-0042 §7.1: what the question was about is observed (its scope
    // and the projects of the records shown), never its words (0.5.6: the
    // loop's turn records it, as the single-shot path did).
    crate::features::learning::asked(&storage, meta.scope.as_ref(), &shown.rows, now);
    for subject in linked {
        storage
            .memory()
            .link_turn(&kept.id, subject)
            .map_err(super::commands::memory_error)?;
    }
    // The turn in the world model, about the records its answer rested
    // on (ADR-0038 §5), as the single-shot path links it.
    let about: Vec<(super::dto::BotRowKind, String)> = shown
        .rows
        .iter()
        .filter(|_| shown.outcome == BotOutcome::Answered)
        .map(|r| (r.kind, r.id.clone()))
        .collect();
    in_world(state, &storage, &kept, &about, now);
    Ok(kept)
}

/// The turn in the world model, part of its topic, about the records its
/// answer rested on (ADR-0038 §5); then the uses its context queued, in
/// the same hold.
pub(super) fn in_world(
    state: &Arc<AppState>,
    storage: &juggler_core::storage::Storage,
    kept: &juggler_core::storage::memory::Turn,
    about: &[(super::dto::BotRowKind, String)],
    now: i64,
) {
    let _ = state.world.write(
        state,
        storage,
        &crate::features::ai::world::link::turn_batch(&kept.id, &kept.topic, about, now),
        now,
    );
    state.world.flush_uses(storage, now);
}

/// The run kept with its steps beside its turn (§6.1); a failure to keep
/// it is logged, never the answer's.
fn keep_as(
    state: &Arc<AppState>,
    id: &str,
    turn: &juggler_core::storage::memory::Turn,
    goal: &Goal,
    end: &RunEnd,
) {
    if let Err(error) = super::jobs::keep_run(
        state,
        id,
        &turn.topic,
        Some(&turn.id),
        RunKind::Turn,
        goal,
        end,
    ) {
        tracing::warn!(?error, "bot run: couldn't keep it");
    }
}

/// [`keep_as`] for a turn known by id (a stopped one).
fn keep(state: &Arc<AppState>, turn_id: &str, goal: &Goal, end: &RunEnd) {
    let turn = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| storage.chat().turn(turn_id).ok().flatten());
    if let Some(turn) = turn {
        keep_as(state, &super::jobs::fresh_id(turn.at_ms), &turn, goal, end);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

    use crate::features::ai::run::AiFailure;
    use crate::features::bot::dto::{BotAskInput, BotOutcome};
    use crate::features::bot::fake::{Fake, ScriptStep};

    fn input(question: &str) -> BotAskInput {
        BotAskInput::asking(question)
    }

    /// 0.5.7 (the bank's "whats a webhook"): a general answer after the
    /// model read Bot's memory topic on its own carries no Memory link.
    #[test]
    fn a_general_answer_links_no_topic_the_model_only_read() {
        let (_dir, state) = crate::features::bot::tests::state();
        let fake = Fake::steps(vec![
            ScriptStep::call("about_bot", serde_json::json!({"topic": "memory"})),
            ScriptStep::answer(
                &[(
                    "A webhook is a message one system sends another when something happens.",
                    &[],
                )],
                false,
            ),
        ]);
        let turn =
            crate::features::bot::commands::bot_ask_with(&state, &input("whats a webhook"), &fake)
                .unwrap();
        assert_eq!(turn.outcome, BotOutcome::General, "{turn:?}");
        assert_eq!(turn.shortcut, None, "{turn:?}");
    }

    /// Step 15: a question goes through the loop on an engine that runs
    /// guided steps; the turn says what the run read ("Looked at" from
    /// the run, counted by code) and the run is kept beside it.
    #[test]
    fn a_question_is_answered_through_the_loop_and_its_run_kept() {
        let (_dir, state) = crate::features::bot::tests::state();
        let fake = Fake::steps(vec![
            ScriptStep::call(
                "records",
                serde_json::json!({"action": "count", "kind": "sessions"}),
            ),
            ScriptStep::answer(&[("Hello, how can I help?", &[])], false),
        ]);
        let turn =
            crate::features::bot::commands::bot_ask_with(&state, &input("hello"), &fake).unwrap();
        assert_eq!(turn.outcome, BotOutcome::General, "{turn:?}");
        assert_eq!(turn.looked.reach, "run");
        assert_eq!(turn.looked.steps, Some(1), "one read: the count");
        assert_eq!(fake.calls.get(), 2, "two steps, each one generation");
        assert_eq!(
            turn.general.as_ref().map(|g| g.text.as_str()),
            Some("Hello, how can I help?")
        );
        let run = turn.looked.run.clone().unwrap();
        let storage = state.storage.lock().unwrap();
        let kept = storage.bot_jobs().get(&run).unwrap().unwrap();
        assert_eq!(kept.kind, "turn");
        assert_eq!(kept.outcome.as_deref(), Some("answered"));
        assert_eq!(kept.turn_id.as_deref(), Some(turn.id.as_str()));
        let steps = storage.bot_jobs().steps(&run, 0, 100).unwrap();
        let tools: Vec<_> = steps.iter().filter_map(|s| s.tool.as_deref()).collect();
        assert_eq!(tools, ["records", "answer"]);
        // Read back, the turn keeps the run it came from.
        let page = storage.chat().page(None, 5).unwrap();
        let meta: crate::features::bot::history::Meta =
            serde_json::from_str(&page.turns[0].entities).unwrap();
        assert_eq!(meta.looked.unwrap().run.as_deref(), Some(run.as_str()));
    }

    /// The coordinator (2026-12-23), end to end through `answer`: a turn
    /// past the gathering limit leaves the never-timed kinds out; after
    /// its answer they are timed off the turn, so the next late turn reads
    /// the quick ones and still leaves a slow one out.
    #[test]
    fn a_kind_timed_after_a_late_turn_is_read_on_the_next_only_if_quick() {
        use crate::features::bot::tools::count::{forget_listings, time_later_here};
        let late = || {
            std::time::Instant::now()
                .checked_sub(std::time::Duration::from_secs(26))
                .unwrap()
        };
        // The "not read yet" line of a turn's first request.
        let unread = |fake: &Fake| {
            let prompt = fake.requests.borrow()[0].prompt.clone();
            prompt
                .lines()
                .find_map(|l| {
                    l.split_once("not read yet: ")
                        .map(|(_, keys)| keys.to_owned())
                })
                .unwrap_or_default()
        };
        let names_prs = |keys: &str| keys.split(", ").any(|k| k.ends_with("prs"));
        for slow in [false, true] {
            let (_dir, state) = crate::features::bot::tests::state();
            forget_listings();
            time_later_here(slow.then_some(("prs", 150)));
            let first = Fake::steps(vec![ScriptStep::answer(&[("Hello.", &[])], false)]);
            crate::features::bot::commands::bot_ask_sent(
                &state,
                &input("hello"),
                &first,
                None,
                late(),
            )
            .unwrap();
            assert!(
                names_prs(&unread(&first)),
                "never timed: {}",
                unread(&first)
            );
            let second = Fake::steps(vec![ScriptStep::answer(&[("Hello again.", &[])], false)]);
            crate::features::bot::commands::bot_ask_sent(
                &state,
                &input("hi"),
                &second,
                None,
                late(),
            )
            .unwrap();
            assert_eq!(
                names_prs(&unread(&second)),
                slow,
                "slow {slow}: {}",
                unread(&second)
            );
        }
    }

    /// The ladder (§2.3, 0.5.7): an answer that cites a record the run
    /// never issued fails its check, twice more, and is never shown; nor
    /// is a refusal box: Bot v3 §3.6's last resort (here, nothing found:
    /// the one line that Bot couldn't answer).
    #[test]
    fn an_answer_it_cant_check_is_never_shown() {
        let (_dir, state) = crate::features::bot::tests::state();
        let fake = Fake::steps(vec![ScriptStep::answer(
            &[("\u{201c}api\u{201d} finished.", &["r9"])],
            true,
        )]);
        let turn =
            crate::features::bot::commands::bot_ask_with(&state, &input("did api finish"), &fake)
                .unwrap();
        assert_eq!(turn.outcome, BotOutcome::General, "{turn:?}");
        assert_eq!(turn.unknown, None);
        assert!(turn.written.is_none());
        assert_eq!(
            turn.general.as_ref().map(|g| g.text.as_str()),
            Some(super::super::agent::resort::unanswered(
                super::super::dto::BotLang::En
            ))
        );
        // Bot v3 §3.6 (the reviewer's REDRAFTS = 2): the answer and its two
        // redrafts.
        assert_eq!(fake.calls.get(), 3, "the answer and its two redrafts");
    }

    /// §8 (0.5.6: the loop is the only path): a window under 4,096
    /// tokens has no `BotStep` row; the turn fails as too long, and no
    /// other path answers.
    #[test]
    fn a_small_window_fails_as_too_long() {
        fails_unasked(
            Fake::steps(vec![ScriptStep::answer(&[("8.", &[])], false)]).with_window(2048),
            AiFailure::TooLong,
        );
    }

    /// The turn fails with `failure` before `fake` is asked anything.
    fn fails_unasked(fake: Fake, failure: AiFailure) {
        let (_dir, state) = crate::features::bot::tests::state();
        let turn =
            crate::features::bot::commands::bot_ask_with(&state, &input("what is 3+5"), &fake)
                .unwrap();
        assert_eq!(turn.outcome, BotOutcome::Failed, "{turn:?}");
        assert_eq!(turn.failure, Some(failure), "{turn:?}");
        assert_eq!(fake.calls.get(), 0);
    }

    /// Bot v3 §3.6: a background job's result that didn't check ends on
    /// the last resort in the turn's own language: the records it read as
    /// linked rows under the neutral lead line (run_turn once said them in
    /// English sentences whatever the turn's language), else the one line
    /// that it couldn't answer.
    #[test]
    fn a_result_that_didnt_check_ends_on_the_last_resort_in_its_language() {
        use crate::features::bot::agent::{Outcome, RunEnd, resort};
        use crate::features::bot::dto::{BotLang, BotRowKind};
        let end = |lang: BotLang, rows: &[&str]| {
            let mut refs = crate::features::ai::tools::RefTable::default();
            for title in rows {
                refs.issue(&crate::features::bot::world::tests_support::row(
                    BotRowKind::Session,
                    title,
                    None,
                ));
            }
            RunEnd {
                outcome: Outcome::Unchecked("ungrounded"),
                steps: Vec::new(),
                used: crate::features::bot::agent::budget::Used::default(),
                records_checked: 0,
                refs,
                model_name: None,
                draft: None,
                notes: Vec::new(),
                now_ms: 0,
                offset_hours: 0,
                lang,
                queried_kinds: Vec::new(),
                given: Vec::new(),
            }
        };
        let found = super::shown(&end(BotLang::De, &["api", "web"]), String::new());
        assert_eq!(found.outcome, BotOutcome::Answered);
        let parts: Vec<String> = found
            .written
            .unwrap()
            .parts
            .into_iter()
            .map(|p| p.text)
            .collect();
        assert_eq!(parts, [resort::lead(BotLang::De)]);
        assert_eq!(found.rows.len(), 2);
        let none = super::shown(&end(BotLang::De, &[]), String::new());
        assert_eq!(none.outcome, BotOutcome::General);
        assert_eq!(
            none.general.map(|g| g.text),
            Some(resort::unanswered(BotLang::De).to_owned())
        );
    }

    /// 0.5.11 (D-200; the five-angle review: the recorded-request
    /// harness read a window of 0 on this Mac and every request failed as
    /// too long): an engine whose route can't serve gives no window, and
    /// the turn fails with its own reason, not as too long.
    #[test]
    fn an_engine_that_cannot_serve_fails_with_its_own_reason() {
        fails_unasked(
            Fake::steps(vec![ScriptStep::answer(&[("8.", &[])], false)])
                .unrouted(AiFailure::HelperDidntStart),
            AiFailure::HelperDidntStart,
        );
    }
}
