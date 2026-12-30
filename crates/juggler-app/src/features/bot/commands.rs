//! Bot's commands (D-136): ask, read the conversation a page at a time,
//! find in it, start a New topic, clear it, and say "This is wrong" about
//! a written answer. Asking writes only the turn to this Mac's own
//! conversation; nothing is sent, switched, stopped or approved. Watches
//! are written only by the Watches commands, on the user's click on a
//! confirm card (AJ-E3815).

use std::sync::Arc;

use juggler_core::storage::memory::{
    Actor, ChatHistory, MemoryError, NewEvent, NewTurn, SecretScan, Stream,
};

use super::dto::{
    BotAskInput, BotCountInfo, BotFoundInfo, BotOutcome, BotPageInfo, BotPastReminder,
    BotTopicInfo, BotTopicUsageInfo, BotTurnInfo,
};
use super::history::{Meta, turn_cursor, turn_info};
use super::world::{World, gather};
use crate::error::{AppError, AppResult};
use crate::features::ai::dto::{AiJob, AiJobState};
use crate::features::ai::memory::RedactionSecrets;
use crate::paging::{Page, PageRequest};
use crate::state::AppState;

/// The longest question taken, in characters (ADR-0037 §1.6).
pub const QUESTION_MAX: usize = 600;

pub(super) fn memory_error(error: juggler_core::storage::memory::MemoryError) -> AppError {
    match error {
        juggler_core::storage::memory::MemoryError::Core(core) => AppError::from(core),
        other => AppError::Validation {
            subject: "bot",
            message: other.to_string(),
        },
    }
}

/// Whether Bot's written answers run now: the router says Bot is ready,
/// which needs the user's Beta switch on and a model that passed.
fn written_on(state: &AppState) -> bool {
    crate::features::ai::service::jobs_now(state)
        .ok()
        .and_then(|(jobs, _)| jobs.into_iter().find(|info| info.job == AiJob::Bot))
        .is_some_and(|info| info.state == AiJobState::Ready)
}

/// The current topic's turns, newest first (at most `limit`): none when
/// a New topic was started after the newest turn.
pub(super) fn topic_turns(
    state: &AppState,
    limit: u32,
) -> AppResult<Vec<juggler_core::storage::memory::Turn>> {
    let page = {
        let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
        storage.chat().page(None, limit).map_err(memory_error)?
    };
    let Some(newest) = page.turns.first() else {
        return Ok(Vec::new());
    };
    let latest_topic = page.topics.iter().max_by_key(|t| t.started_ms);
    if latest_topic.is_some_and(|t| t.id != newest.topic && t.started_ms >= newest.at_ms) {
        return Ok(Vec::new());
    }
    let topic = newest.topic.clone();
    Ok(page
        .turns
        .into_iter()
        .take_while(|turn| turn.topic == topic)
        .collect())
}

/// ADR-0040 §7: the question's chips as kept: at most
/// [`super::dto::REFS_MAX`], each name cut to a chip's length and through
/// the secret pass, `at` within the question; an older window's scope as
/// one ref.
fn refs_of(input: &BotAskInput) -> Vec<super::dto::BotRef> {
    let len = u32::try_from(input.question.chars().count()).unwrap_or(u32::MAX);
    let mut refs: Vec<super::dto::BotRef> = input
        .refs
        .iter()
        .filter(|r| !r.id.trim().is_empty())
        .take(super::dto::REFS_MAX)
        .map(|r| super::dto::BotRef {
            kind: r.kind,
            id: r.id.chars().take(200).collect(),
            name: RedactionSecrets.mask(
                &r.name
                    .chars()
                    .take(super::world::NAME_MAX)
                    .collect::<String>(),
            ),
            at: r.at.min(len),
        })
        .collect();
    if refs.is_empty()
        && let Some(scope) = &input.scope
    {
        refs.push(super::dto::BotRef::of_scope(scope));
    }
    refs
}

/// The topic's questions as kept, oldest first.
fn topic_questions(state: &AppState) -> Vec<String> {
    let mut words: Vec<String> = topic_turns(state, 12)
        .unwrap_or_default()
        .into_iter()
        .map(|turn| turn.question)
        .collect();
    words.reverse();
    words
}

/// The current topic: a New topic started after the newest turn, else
/// the newest turn's (`None` before the first question).
pub(super) fn current_topic(state: &AppState) -> Option<String> {
    let storage = state.storage.lock().ok()?;
    let page = storage.chat().page(None, 1).ok()?;
    let newest = page.turns.first();
    let started = page
        .topics
        .iter()
        .filter(|t| newest.is_none_or(|n| t.started_ms >= n.at_ms))
        .max_by_key(|t| t.started_ms)
        .map(|t| t.id.clone());
    started.or_else(|| newest.map(|t| t.topic.clone()))
}

/// Asks Bot a question (D-144 in full, AJ-E3825): the model answers every
/// question through the agent loop ([`super::run_turn::answer`]), on the
/// app's started engine.
///
/// # Errors
///
/// An empty question; storage failures.
pub fn bot_ask_impl(
    state: &Arc<AppState>,
    input: &BotAskInput,
    ask: Option<&str>,
) -> AppResult<BotTurnInfo> {
    // The coordinator (2026-12-23): the turn's wall counts from the send,
    // these reads included.
    let sent = std::time::Instant::now();
    // 0.5.9 (D-197): readings older than their 15 minutes are asked again
    // first, on every question (no word decides it), so the world the
    // answer reads is fresh. Here, on the app's own path only: a test's
    // model never starts a tool.
    crate::features::quota::probe::refresh_before_answer(
        state,
        crate::features::quota::probe::BEFORE_ANSWER,
    );
    let live = super::model::Live::new(crate::features::ai::service::shared(), state);
    bot_ask_sent(state, input, &live, ask, sent)
}

/// [`bot_ask_impl`] through `model` (a test's fake, or AJ-E3829's real
/// check on a service of its own), with no id to stop it by.
///
/// # Errors
///
/// An empty question; storage failures.
pub fn bot_ask_with(
    state: &Arc<AppState>,
    input: &BotAskInput,
    model: &dyn super::model::BotModel,
) -> AppResult<BotTurnInfo> {
    bot_ask_until(state, input, model, None)
}

/// [`bot_ask_with`], stoppable by `ask` (AJ-E3804 R3, [`bot_stop_impl`]):
/// a stopped ask keeps only its question, marked Stopped.
///
/// # Errors
///
/// An empty question; storage failures.
pub fn bot_ask_until(
    state: &Arc<AppState>,
    input: &BotAskInput,
    model: &dyn super::model::BotModel,
    ask: Option<&str>,
) -> AppResult<BotTurnInfo> {
    bot_ask_sent(state, input, model, ask, std::time::Instant::now())
}

/// [`bot_ask_until`], sent at `sent` (the wall counts from it).
pub(super) fn bot_ask_sent(
    state: &Arc<AppState>,
    input: &BotAskInput,
    model: &dyn super::model::BotModel,
    ask: Option<&str>,
    sent: std::time::Instant,
) -> AppResult<BotTurnInfo> {
    let asking = super::running::shared().begin(ask);
    let stoppable = super::running::Stoppable {
        inner: model,
        stop: asking.stop(),
    };
    ask_turn(state, input, &stoppable, (asking.stop(), ask), sent)
}

/// Stops the running ask `ask` (AJ-E3804 R3): its engine's generation
/// ends and no other starts; whether it was running.
#[must_use]
pub fn bot_stop_impl(ask: &str) -> bool {
    super::running::shared().stop(ask)
}

fn ask_turn(
    state: &Arc<AppState>,
    input: &BotAskInput,
    model: &dyn super::model::BotModel,
    (stop, ask_id): (&crate::features::ai::engine::Stop, Option<&str>),
    sent: std::time::Instant,
) -> AppResult<BotTurnInfo> {
    let question: String = input.question.trim().chars().take(QUESTION_MAX).collect();
    if question.is_empty() {
        return Err(AppError::Validation {
            subject: "bot",
            message: "empty".to_owned(),
        });
    }
    // 0.5.6: "remember …" is the model's `remember` call; a key or
    // password the user typed is masked here, and a masked span is never
    // kept (the tool refuses it).
    let question = RedactionSecrets.mask(&question);
    let world = gather(state)?;
    // 0.5.6 (north star §4): no code route ahead of the loop. A watch or a
    // reminder is the model's `draft` call, confirmed by the user.
    // 0.5.2 G59: from a post, the user's own words are asked (the turn
    // keeps all it said); the post's record is the chip's, by its key.
    let asked = super::question::after_post(&question);
    let (read_as, used) = super::memory::with_aliases(state, &world, asked);
    let lang = super::question::language(&read_as);
    // 0.5.2 G31: the chip is the ask's own (the window drops it once
    // asked). ADR-0040 §7: the chips ride as refs; an older window's scope
    // is read as one ref for one release. 0.5.6: no word decides what a
    // question carries: the topic's last turns go with every question (the
    // conversation's ledger), and the model reads on from there.
    let refs = refs_of(input);
    let scope = input
        .scope
        .clone()
        .or_else(|| refs.iter().find_map(super::dto::BotRef::as_scope));
    let meta = Meta {
        refs: refs.clone(),
        scope: scope.clone(),
        here: input.here.clone(),
        lang,
        used: used.iter().map(|(info, _)| info.key.clone()).collect(),
        ..Meta::default()
    };
    // 0.5.6 (the maintainer's ruling, docs/design/bot-north-star.md):
    // every question goes through the agent loop, on every engine.
    let mut user_words = topic_questions(state);
    user_words.push(question.clone());
    let ask = super::run_turn::Ask {
        question: &question,
        asked,
        refs,
        scope,
        meta,
        world: &world,
        user_words,
        linked: used.iter().map(|(_, subject)| subject.clone()).collect(),
        live: ask_id.map(|id| (id.to_owned(), current_topic(state).unwrap_or_default())),
        here: input.here.clone(),
        setup: input.setup.clone(),
        sent,
    };
    let mut info = super::run_turn::answer(state, model, stop, ask)?;
    // The memories the question used, shown on the turn just asked (the
    // page reads them back from the store).
    info.used = used.into_iter().map(|(info, _)| info).collect();
    Ok(info)
}

/// The topic's running totals (AJ-E3825 R8): tokens this topic, and the
/// latest answer's context and memory.
///
/// # Errors
///
/// Storage failures.
pub fn bot_topic_usage_impl(state: &Arc<AppState>) -> AppResult<BotTopicUsageInfo> {
    let mut usage = BotTopicUsageInfo::default();
    for turn in topic_turns(state, 500)? {
        let meta: Meta = serde_json::from_str(&turn.entities).unwrap_or_default();
        if let Some(details) = meta.details {
            usage.answers += 1;
            usage.tokens_in = usage.tokens_in.plus(details.tokens_in);
            usage.tokens_out = usage.tokens_out.plus(details.tokens_out);
            if usage.latest.is_none() {
                usage.latest = Some(details);
            }
        }
    }
    Ok(usage)
}

/// A turn with no rows kept as it is (a watch draft, a memory echo).
fn keep_turn(
    state: &Arc<AppState>,
    world: &World,
    question: &str,
    outcome: BotOutcome,
    shown: Option<&str>,
    meta: &Meta,
) -> AppResult<juggler_core::storage::memory::Turn> {
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    storage
        .chat()
        .append(&NewTurn {
            at_ms: world.now_ms,
            question,
            outcome: outcome.code(),
            shown,
            cites: "[]",
            entities: &serde_json::to_string(meta).unwrap_or_else(|_| "{}".to_owned()),
            has_agent_words: false,
        })
        .map_err(memory_error)
}

/// AJ-E3804 R3: a stopped ask: its question (with the chip it rode on)
/// and Stopped; no answer, no records, no cites.
pub(super) fn stopped_turn(
    state: &Arc<AppState>,
    world: &World,
    question: &str,
    scope: Option<super::dto::BotScope>,
) -> AppResult<BotTurnInfo> {
    let meta = Meta {
        lang: super::question::language(question),
        scope,
        ..Meta::default()
    };
    let kept = keep_turn(state, world, question, BotOutcome::Stopped, None, &meta)?;
    if let Ok(storage) = state.storage.lock() {
        let mut event = NewEvent::new(world.now_ms, Stream::Chat, "turn", Actor::User);
        event.subject = Some(("chat_turn", kept.id.clone()));
        event.payload = serde_json::json!({ "outcome": BotOutcome::Stopped.code() });
        let _ = storage.ai_log().append(&event, None);
    }
    let mut info = turn_info(&kept, None, &|_| None);
    info.live = true;
    Ok(info)
}

/// AJ-E3830: the turn that opens the Watches form filled in (nothing is
/// added: the user's click in the form adds the watch); 0.5.6: from the
/// loop's `draft` call ([`super::watch_draft::of_loop`]).
pub(super) fn watch_turn(
    state: &Arc<AppState>,
    world: &World,
    question: &str,
    drafted: crate::features::watches::draft::WatchDrafted,
) -> AppResult<BotTurnInfo> {
    let shown = super::watch_draft::shown(&drafted);
    let meta = Meta {
        lang: super::question::language(question),
        // 0.5.2 G30: read back, it says it drafted (or set) a reminder.
        remind: matches!(
            drafted,
            crate::features::watches::draft::WatchDrafted::Remind { .. }
        )
        .then(BotPastReminder::default),
        ..Meta::default()
    };
    let kept = keep_turn(
        state,
        world,
        question,
        BotOutcome::WatchDraft,
        Some(&shown),
        &meta,
    )?;
    let mut info = turn_info(&kept, None, &|_| None);
    info.live = true;
    super::watch_draft::attach(&mut info, drafted);
    Ok(info)
}

/// Turns in a page of the conversation unless asked (at most 50, as
/// storage reads them).
pub const BOT_PAGE: usize = 20;

/// A page of the conversation, newest first, each row looked up again:
/// before the request's cursor (a turn's own), `BOT_PAGE` turns unless
/// asked (0.5.5 J20: on `PageRequest`).
///
/// # Errors
///
/// Validation for a cursor this app didn't make; storage failures.
pub fn bot_page_impl(state: &Arc<AppState>, request: &PageRequest) -> AppResult<BotPageInfo> {
    let key = request.after_ranked()?;
    let before = key.as_ref().map(|(at_ms, id)| (*at_ms, id.as_str()));
    let limit = u32::try_from(request.limit_or(BOT_PAGE)).unwrap_or(u32::MAX);
    let page = {
        let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
        storage.chat().page(before, limit).map_err(memory_error)?
    };
    let world: Option<World> = if page.turns.is_empty() {
        None
    } else {
        Some(gather(state)?)
    };
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let memory = |key: &str| super::memory::current(&storage, key);
    let next_cursor = page
        .more
        .then(|| {
            page.turns
                .last()
                .map(|turn| turn_cursor(turn.at_ms, &turn.id))
        })
        .flatten();
    Ok(BotPageInfo {
        turns: Page {
            items: page
                .turns
                .iter()
                .map(|turn| turn_info(turn, world.as_ref(), &memory))
                .collect(),
            next_cursor,
            total: None,
        },
        topics: page
            .topics
            .into_iter()
            .map(|t| BotTopicInfo {
                id: t.id,
                started_ms: t.started_ms,
                first: t.first,
            })
            .collect(),
    })
}

/// Starts a New topic.
///
/// # Errors
///
/// Storage failures.
pub fn bot_new_topic_impl(state: &Arc<AppState>) -> AppResult<BotTopicInfo> {
    // 0.5.11: the user pressed New topic, so the old conversation's open
    // card is over (logged; it stays on its turn, no longer the latest).
    let turns = topic_turns(state, 1).unwrap_or_default();
    if let Some(open) =
        super::open_card::of(&turns).filter(|o| super::open_card::stays_open(&o.card))
    {
        super::open_card::log_closed(state, &open.turn, "new_topic");
    }
    let now = state.notifier.clock().now;
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let topic = storage.chat().new_topic(now).map_err(memory_error)?;
    Ok(BotTopicInfo {
        id: topic.id,
        started_ms: topic.started_ms,
        first: topic.first,
    })
}

/// The turns holding `words`, oldest first.
///
/// # Errors
///
/// Storage failures.
pub fn bot_find_impl(state: &Arc<AppState>, words: &str) -> AppResult<Vec<BotFoundInfo>> {
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    Ok(storage
        .chat()
        .find(words)
        .map_err(memory_error)?
        .into_iter()
        .map(|(id, at_ms)| BotFoundInfo { id, at_ms })
        .collect())
}

/// The watches the user has, as the Watches page counts them.
pub(super) fn kept_watches(storage: &juggler_core::storage::Storage) -> u32 {
    let registry = crate::features::watches::conditions::Registry::shipped();
    crate::features::watches::store::WatchStore::new(storage, &registry).kept()
}

/// What the clear sheet says: the questions that go, the notes and
/// watches that stay.
///
/// # Errors
///
/// Storage failures.
pub fn bot_count_impl(state: &Arc<AppState>) -> AppResult<BotCountInfo> {
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let count = storage.chat().count().map_err(memory_error)?;
    let memory = storage.memory();
    let of = |kind: juggler_core::storage::memory::Kind| {
        memory
            .current_of_kind(kind, None, 10_000)
            .map_or(0, |rows| u32::try_from(rows.len()).unwrap_or(u32::MAX))
    };
    Ok(BotCountInfo {
        questions: count.turns,
        since_ms: count.since_ms,
        memories: of(juggler_core::storage::memory::Kind::Preference)
            + of(juggler_core::storage::memory::Kind::Note),
        watches: kept_watches(&storage),
    })
}

/// Clears the whole conversation from this Mac (notes and watches stay).
///
/// # Errors
///
/// Storage failures.
pub fn bot_clear_impl(state: &Arc<AppState>) -> AppResult<u32> {
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let cleared = storage.chat().clear().map_err(memory_error)?;
    let now = state.notifier.clock().now;
    let mut event = NewEvent::new(now, Stream::Chat, "cleared", Actor::User);
    event.payload = serde_json::json!({ "turns": cleared.turns });
    let _ = storage.ai_log().append(&event, None);
    // A backup staged before the clear would bring the words back.
    crate::backup::drop_staged(&storage, &state.data_dir)?;
    Ok(cleared.turns)
}

/// "This is wrong" about a turn's written answer (`wrong`), or its Undo:
/// kept on this Mac only, in the turn and the AI log (ADR-0036 §1.8).
/// AJ-E1548 #2: an answer marked wrong is never sent back to the AI (no
/// earlier answer is); Ask again re-asks its question with a note.
///
/// # Errors
///
/// No such turn; storage failures.
pub fn bot_wrong_impl(state: &Arc<AppState>, turn: &str, wrong: bool) -> AppResult<()> {
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let chat = storage.chat();
    let mut meta = kept_meta(&chat, turn)?;
    meta.flagged = wrong;
    keep_meta(&chat, turn, &meta).map_err(memory_error)?;
    let now = state.notifier.clock().now;
    let what = if wrong { "wrong" } else { "wrong_undone" };
    let mut event = NewEvent::new(now, Stream::Feedback, what, Actor::User);
    event.subject = Some(("chat_turn", turn.to_owned()));
    storage
        .ai_log()
        .append(&event, None)
        .map_err(memory_error)?;
    Ok(())
}

/// 0.5.11: the user closed the card Bot's turn `turn` showed (Keep it, or
/// its close button): the turn keeps no card, so nothing on it is open
/// any more, after a restart too, and a later "ok" can't answer it.
///
/// # Errors
///
/// No such turn; storage failures.
pub fn bot_card_closed_impl(state: &Arc<AppState>, turn: &str) -> AppResult<()> {
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let chat = storage.chat();
    let mut meta = kept_meta(&chat, turn)?;
    if meta.card.take().is_none() {
        return Ok(());
    }
    meta.carried = None;
    keep_meta(&chat, turn, &meta).map_err(memory_error)?;
    let now = state.notifier.clock().now;
    super::open_card::append_closed(&storage, now, turn, "keep_it").map_err(memory_error)?;
    Ok(())
}

/// 0.5.2 G30: the user set the reminder Bot's turn `turn` drafted: the
/// turn keeps the reminder's id, so read back it says it set one and opens
/// it. A turn that drafted none (or is gone) is left as it is.
pub fn reminder_set(state: &Arc<AppState>, turn: &str, schedule: &str) {
    change_meta(state, turn, |meta| {
        if meta.remind.is_none() {
            return false;
        }
        meta.remind = Some(BotPastReminder {
            set: Some(schedule.to_owned()),
        });
        true
    });
}

/// `turn`'s kept meta; a turn that isn't kept is refused.
fn kept_meta(chat: &ChatHistory<'_>, turn: &str) -> AppResult<Meta> {
    let Some(kept) = chat.turn(turn).map_err(memory_error)? else {
        return Err(AppError::Validation {
            subject: "bot",
            message: "no_such_turn".to_owned(),
        });
    };
    Ok(serde_json::from_str(&kept.entities).unwrap_or_default())
}

/// `meta` kept on `turn`.
fn keep_meta(chat: &ChatHistory<'_>, turn: &str, meta: &Meta) -> Result<(), MemoryError> {
    chat.annotate(
        turn,
        &serde_json::to_string(meta).unwrap_or_else(|_| "{}".to_owned()),
    )
}

/// 0.5.11: `turn`'s meta as `change` leaves it, kept when it says so; a
/// lock, a read or a write that fails changes nothing (the turn shows as
/// it was).
pub(super) fn change_meta(state: &AppState, turn: &str, change: impl FnOnce(&mut Meta) -> bool) {
    let Ok(storage) = state.storage.lock() else {
        return;
    };
    let chat = storage.chat();
    let Ok(Some(kept)) = chat.turn(turn) else {
        return;
    };
    let mut meta: Meta = serde_json::from_str(&kept.entities).unwrap_or_default();
    if change(&mut meta) {
        let _ = keep_meta(&chat, turn, &meta);
    }
}

/// D-144: Bot is AI and conversation only. A question is taken only
/// while Bot's AI is ready; with none, the window shows "Set up Bot" and
/// no question box, and this refuses anything that reaches it anyway.
///
/// # Errors
///
/// Bot's AI isn't ready.
pub fn ai_ready_or_refuse(state: &AppState) -> AppResult<()> {
    if written_on(state) {
        Ok(())
    } else {
        Err(AppError::Validation {
            subject: "bot",
            message: "Bot's AI isn't set up yet".to_owned(),
        })
    }
}

/// Asks Bot (see [`bot_ask_impl`]), only while its AI is ready (D-144).
///
/// # Errors
///
/// As [`ai_ready_or_refuse`] and [`bot_ask_impl`].
#[tauri::command]
pub async fn bot_ask(
    state: tauri::State<'_, Arc<AppState>>,
    input: BotAskInput,
    ask: Option<String>,
    app: tauri::AppHandle,
) -> AppResult<BotTurnInfo> {
    // 0.5.5 J23: a foreground run's steps are told to the window as they
    // end (`bot://run-changed`, by the ask's own id).
    let _ = WINDOW.set(app);
    crate::ipc::blocking(state.inner(), "Bot", move |state| {
        ai_ready_or_refuse(state)?;
        bot_ask_impl(state, &input, ask.as_deref())
    })
    .await
}

/// Stops the running ask `ask` (see [`bot_stop_impl`]): whether it was
/// running. It changes nothing but that answer.
///
/// # Errors
///
/// None today; a command's result.
#[tauri::command]
pub async fn bot_stop(ask: String) -> AppResult<bool> {
    Ok(bot_stop_impl(&ask))
}

/// The app, kept by the first job command (ADR-0040 §6.5): before a
/// window asked about a run, no one listens and nothing is pushed.
static WINDOW: std::sync::OnceLock<tauri::AppHandle> = std::sync::OnceLock::new();

/// A window asked about runs (the live jobs' list): from here on it is
/// told as they change.
pub(super) fn listening(app: tauri::AppHandle) {
    let _ = WINDOW.set(app);
}

/// A run took a step or changed state: the window is told
/// (`AppEvent::BotRunChanged`), when one asked about runs.
pub(super) fn run_changed(changed: &super::background::BotRunChanged) {
    use crate::events::{AppEvent, EmitEvent};
    if let Some(app) = WINDOW.get() {
        app.emit_event(AppEvent::BotRunChanged, changed.clone());
    }
}

/// Starts a background job for the turn `turn` (ADR-0040 §6.3, the
/// user's Start on its confirm card): its question is the job's goal.
/// The job's id.
///
/// # Errors
///
/// As [`ai_ready_or_refuse`] and [`super::background::start`].
#[tauri::command]
pub async fn bot_job_start(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
    turn: String,
) -> AppResult<String> {
    let _ = WINDOW.set(app);
    crate::ipc::blocking(state.inner(), "Bot", move |state| {
        ai_ready_or_refuse(state)?;
        super::background::start(state, &turn)
    })
    .await
}

/// Stops the background job `job` by id (ADR-0040 §6.4): whether it was
/// live.
///
/// # Errors
///
/// As [`super::background::stop`].
#[tauri::command]
pub async fn bot_job_stop(state: tauri::State<'_, Arc<AppState>>, job: String) -> AppResult<bool> {
    crate::ipc::blocking(state.inner(), "Bot", move |state| {
        super::background::stop(state, &job)
    })
    .await
}

/// A run's steps, a page at a time (ADR-0040 §6.5); the window is told
/// of the run's next steps from here on.
///
/// # Errors
///
/// As [`super::background::steps`].
#[tauri::command]
pub async fn bot_run_steps(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
    run: String,
    page: crate::paging::PageRequest,
) -> AppResult<crate::paging::Page<super::background::BotStepLineInfo>> {
    let _ = WINDOW.set(app);
    crate::ipc::blocking(state.inner(), "Bot", move |state| {
        super::background::steps(state, &run, &page)
    })
    .await
}

/// The topic's running totals (see [`bot_topic_usage_impl`]).
///
/// # Errors
///
/// As [`bot_topic_usage_impl`].
#[tauri::command]
pub async fn bot_topic_usage(
    state: tauri::State<'_, Arc<AppState>>,
) -> AppResult<BotTopicUsageInfo> {
    crate::ipc::blocking(state.inner(), "Bot", bot_topic_usage_impl).await
}

/// A page of the conversation (see [`bot_page_impl`]).
///
/// # Errors
///
/// As [`bot_page_impl`].
#[tauri::command]
pub async fn bot_page(
    state: tauri::State<'_, Arc<AppState>>,
    page: PageRequest,
) -> AppResult<BotPageInfo> {
    crate::ipc::blocking(state.inner(), "Bot", move |state| {
        bot_page_impl(state, &page)
    })
    .await
}

/// Starts a New topic (see [`bot_new_topic_impl`]).
///
/// # Errors
///
/// As [`bot_new_topic_impl`].
#[tauri::command]
pub async fn bot_new_topic(state: tauri::State<'_, Arc<AppState>>) -> AppResult<BotTopicInfo> {
    crate::ipc::blocking(state.inner(), "Bot", bot_new_topic_impl).await
}

/// Finds words in the conversation (see [`bot_find_impl`]).
///
/// # Errors
///
/// As [`bot_find_impl`].
#[tauri::command]
pub async fn bot_find(
    state: tauri::State<'_, Arc<AppState>>,
    words: String,
) -> AppResult<Vec<BotFoundInfo>> {
    crate::ipc::blocking(state.inner(), "Bot", move |state| {
        bot_find_impl(state, &words)
    })
    .await
}

/// What the clear sheet names (see [`bot_count_impl`]).
///
/// # Errors
///
/// As [`bot_count_impl`].
#[tauri::command]
pub async fn bot_count(state: tauri::State<'_, Arc<AppState>>) -> AppResult<BotCountInfo> {
    crate::ipc::blocking(state.inner(), "Bot", bot_count_impl).await
}

/// Clears the conversation (see [`bot_clear_impl`]).
///
/// # Errors
///
/// As [`bot_clear_impl`].
#[tauri::command]
pub async fn bot_clear(state: tauri::State<'_, Arc<AppState>>) -> AppResult<u32> {
    crate::ipc::blocking(state.inner(), "Bot", bot_clear_impl).await
}

/// "This is wrong", or its Undo with `wrong: false` (see
/// [`bot_wrong_impl`]).
///
/// # Errors
///
/// As [`bot_wrong_impl`].
#[tauri::command]
pub async fn bot_wrong(
    state: tauri::State<'_, Arc<AppState>>,
    turn: String,
    wrong: Option<bool>,
) -> AppResult<()> {
    crate::ipc::blocking(state.inner(), "Bot", move |state| {
        bot_wrong_impl(state, &turn, wrong.unwrap_or(true))
    })
    .await
}

/// The user closed a turn's card (see [`bot_card_closed_impl`]).
///
/// # Errors
///
/// As [`bot_card_closed_impl`].
#[tauri::command]
pub async fn bot_card_closed(
    state: tauri::State<'_, Arc<AppState>>,
    turn: String,
) -> AppResult<()> {
    crate::ipc::blocking(state.inner(), "Bot", move |state| {
        bot_card_closed_impl(state, &turn)
    })
    .await
}

/// What Bot remembers (see [`super::memory::list`]).
///
/// # Errors
///
/// As [`super::memory::list`].
#[tauri::command]
pub async fn bot_memories(
    state: tauri::State<'_, Arc<AppState>>,
) -> AppResult<super::memory::BotMemoriesInfo> {
    crate::ipc::blocking(state.inner(), "Bot", super::memory::list).await
}

/// Forgets one memory (see [`super::memory::forget`]).
///
/// # Errors
///
/// As [`super::memory::forget`].
#[tauri::command]
pub async fn bot_forget(state: tauri::State<'_, Arc<AppState>>, key: String) -> AppResult<()> {
    crate::ipc::blocking(state.inner(), "Bot", move |state| {
        super::memory::forget(state, &key)
    })
    .await
}
