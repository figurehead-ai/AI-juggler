//! The app's [`Reads`] (ADR-0040 §3.1): owned snapshots of the app's read
//! models for one run. It holds the app's state privately; a tool sees
//! only the trait, which has no method that writes. Every read goes
//! through the module that owns the data: the world Bot's look-up reads
//! ([`crate::features::bot::world::gather`]), the feed's own page
//! ([`crate::features::feed::commands::feed_page_impl`]: named and
//! redacted as Home shows it), the pools' repository's list, and D-160's
//! functions.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

use crate::features::ai::tools::reads::{FeedAsk, FeedWindow, PoolBrief, Reads, TurnBrief};
use crate::features::ai::tools::{RefKind, ToolError};
use crate::features::bot::dto::BotRowInfo;
use crate::features::bot::environment::{ClockEnv, MachineStatus, clock_env, machine_status};
use crate::features::bot::world::{World, gather};
use crate::features::feed::dto::{FeedFiltersInfo, FeedItemInfo};
use crate::paging::PageRequest;
use crate::state::AppState;

/// The most feed pages one read walks (30 posts a page).
const FEED_PAGES: usize = 14;

/// See the module.
pub struct AppReads {
    state: Arc<AppState>,
    now_ms: i64,
    world: OnceLock<Arc<World>>,
    /// The feed posts this run's reads walked (AJ-E3805 R7: a tool's cost
    /// in rows read).
    walked: AtomicUsize,
    /// 0.5.10 (AJ-E3886): the conversation's topic and its last exchanges
    /// (already sent as the history), so the world model's context seeds
    /// from the topic's own earlier turns; none for a run that isn't a
    /// conversation's (a report, a sub-agent).
    topic: Option<(String, Vec<(String, String)>)>,
    /// 0.5.11: the memories the topic's last answer asked to forget.
    asked_forget: Vec<String>,
    forget_fresh: bool,
}

impl AppReads {
    /// The world model's context for `question` about `rows`, the
    /// screen's record on top, seeded by `vector` too when there is one.
    fn assembled(
        &self,
        question: &str,
        (rows, screen): (
            &[crate::features::ai::tools::Row],
            Option<&crate::features::ai::tools::Row>,
        ),
        vector: Option<&[f32]>,
        (observed, about_user, room): (bool, bool, u32),
        facets: crate::features::ai::world::resolve::FacetScores<'_>,
        skip: &[String],
    ) -> Result<crate::features::ai::world::assemble::WorldContext, ToolError> {
        let world = self.world()?;
        Ok(crate::features::ai::world::assemble::assemble(
            &self.state,
            &crate::features::ai::world::assemble::Ask {
                question,
                world: &world,
                rows,
                screen,
                vector,
                topic: self.topic.as_ref().map(|(topic, _)| topic.as_str()),
                recent: self
                    .topic
                    .as_ref()
                    .map_or(&[][..], |(_, recent)| recent.as_slice()),
                observed,
                facets,
                about_user,
                room,
                skip,
            },
        ))
    }

    /// The reads for one run at `now_ms`.
    #[must_use]
    pub fn new(state: &Arc<AppState>, now_ms: i64) -> Self {
        Self {
            state: Arc::clone(state),
            now_ms,
            world: OnceLock::new(),
            walked: AtomicUsize::new(0),
            topic: None,
            asked_forget: Vec::new(),
            forget_fresh: true,
        }
    }

    /// 0.5.11: the memories the conversation's open card asks to forget
    /// (its keys), for the user's yes or no in this turn, and whether a
    /// bare yes may answer it (`fresh`).
    #[must_use]
    pub fn with_asked_forget(mut self, keys: Vec<String>, fresh: bool) -> Self {
        self.asked_forget = keys;
        self.forget_fresh = fresh;
        self
    }

    /// The reads for a conversation's turn: its topic and its last
    /// exchanges seed the world model's context (the topic's earlier
    /// turns, never those already sent as the history).
    #[must_use]
    pub fn in_topic(mut self, topic: Option<&str>, recent: &[(String, String)]) -> Self {
        self.topic = topic.map(|topic| (topic.to_owned(), recent.to_vec()));
        self
    }

    /// Whether this run's snapshot of the records has been read.
    #[must_use]
    pub fn world_read(&self) -> bool {
        self.world.get().is_some()
    }

    /// How many feed posts this run's reads have walked so far.
    #[must_use]
    pub fn walked(&self) -> usize {
        self.walked.load(Ordering::Relaxed)
    }

    /// Walks the feed newest first, page by page, handing each post to
    /// `visit` until it says stop or the pages run out (also Bot's count
    /// of pull requests, `bot::listed_more`).
    pub(crate) fn walk(
        &self,
        category: Option<&str>,
        mut visit: impl FnMut(FeedItemInfo) -> bool,
    ) -> Result<(), ToolError> {
        let filters = FeedFiltersInfo {
            category: category.map(str::to_owned),
            ..FeedFiltersInfo::default()
        };
        let mut request = PageRequest::first(crate::features::feed::page::FEED_PAGE);
        for _ in 0..FEED_PAGES {
            let page =
                crate::features::feed::commands::feed_page_impl(&self.state, &request, &filters)
                    .map_err(|_| ToolError::Failed("the feed couldn't be read"))?;
            for item in page.items {
                self.walked.fetch_add(1, Ordering::Relaxed);
                if !visit(item) {
                    return Ok(());
                }
            }
            match page.next_cursor {
                Some(cursor) => {
                    request = PageRequest::after(&cursor, crate::features::feed::page::FEED_PAGE);
                }
                None => return Ok(()),
            }
        }
        Ok(())
    }

    /// 0.5.7: what the user has of each kind now (this read's records),
    /// what Bot's map of their work is said against; none when the
    /// records can't be read.
    fn totals(&self) -> Vec<(&'static str, usize)> {
        self.world().map_or_else(
            |_| Vec::new(),
            |world| {
                vec![
                    ("account", world.accounts.len()),
                    ("session", world.sessions.len()),
                    ("project", world.projects.len()),
                    ("pool", world.pools.len()),
                    (
                        "task",
                        world.tasks.len() + usize::try_from(world.tasks_beyond).unwrap_or(0),
                    ),
                ]
            },
        )
    }
}

/// Whether `item` is about `about`.
fn is_about(item: &FeedItemInfo, about: &crate::features::ai::tools::Issued) -> bool {
    let id = Some(about.id.as_str());
    match about.kind {
        RefKind::Session => item.target.session_id.as_deref() == id,
        RefKind::Project => item.facts.project_id.as_deref() == id,
        RefKind::Pool => item.facts.pool_id.as_deref() == id,
        RefKind::Account => item.target.account_id.as_deref() == id,
        RefKind::Task => item.target.task_id.as_deref() == id,
        RefKind::FeedItem => item.id == about.id,
        RefKind::App | RefKind::Memory => false,
    }
}

impl Reads for AppReads {
    fn world(&self) -> Result<Arc<World>, ToolError> {
        if let Some(world) = self.world.get() {
            return Ok(Arc::clone(world));
        }
        let world = Arc::new(
            gather(&self.state).map_err(|_| ToolError::Failed("the records couldn't be read"))?,
        );
        Ok(Arc::clone(self.world.get_or_init(|| world)))
    }

    fn record(
        &self,
        kind: RefKind,
        id: &str,
    ) -> Result<Option<crate::features::ai::tools::Row>, ToolError> {
        // A session read alone, unless this run's snapshot is already read
        // (then it is free) or it isn't a stored one (a conversation-index
        // one is in the snapshot only).
        if self.world.get().is_none() {
            let alone = match kind {
                RefKind::Session => crate::features::bot::world::session_one(&self.state, id),
                RefKind::Task => crate::features::bot::world::task_one(&self.state, id),
                _ => None,
            };
            if alone.is_some() {
                return Ok(alone);
            }
        }
        let world = self.world()?;
        let rows = match kind {
            RefKind::Session => &world.sessions,
            RefKind::Task => &world.tasks,
            RefKind::Account => &world.accounts,
            RefKind::Pool => &world.pools,
            _ => return Ok(None),
        };
        Ok(rows.iter().find(|row| row.id == id).cloned())
    }

    fn feed_item(&self, id: &str) -> Result<Option<FeedItemInfo>, ToolError> {
        let mut found = None;
        self.walk(None, |item| {
            if item.id == id {
                found = Some(item);
                return false;
            }
            true
        })?;
        Ok(found)
    }

    fn feed_window(&self, ask: &FeedAsk) -> Result<FeedWindow, ToolError> {
        let mut kept: Vec<FeedItemInfo> = Vec::new();
        self.walk(ask.category.as_deref(), |item| {
            if item.at_ms < ask.since_ms {
                return false;
            }
            if item.at_ms <= ask.until_ms
                && ask
                    .about
                    .as_ref()
                    .is_none_or(|about| is_about(&item, about))
            {
                kept.push(item);
            }
            true
        })?;
        let mut counts: Vec<(String, u32)> = Vec::new();
        for item in &kept {
            match counts.iter_mut().find(|(kind, _)| *kind == item.kind) {
                Some((_, n)) => *n = n.saturating_add(1),
                None => counts.push((item.kind.clone(), 1)),
            }
        }
        let total = u32::try_from(kept.len()).unwrap_or(u32::MAX);
        let from = usize::try_from(ask.page)
            .unwrap_or(usize::MAX)
            .saturating_mul(super::PAGE);
        let more = kept.len() > from.saturating_add(super::PAGE);
        Ok(FeedWindow {
            items: kept.into_iter().skip(from).take(super::PAGE).collect(),
            counts,
            total,
            more,
        })
    }

    fn pools(&self) -> Result<Vec<PoolBrief>, ToolError> {
        let storage = self
            .state
            .storage
            .lock()
            .map_err(|_| ToolError::Failed("the pools couldn't be read"))?;
        // 0.5.11: the Pools screen's own read, each pool by its name on
        // screen and whether the screen lists it.
        Ok(crate::features::pools::pools_on_screen(&storage)
            .map_err(|_| ToolError::Failed("the pools couldn't be read"))?
            .into_iter()
            .map(|on| PoolBrief {
                id: on.pool.id,
                name: on.name,
                listed: on.listed,
            })
            .collect())
    }

    fn listed(
        &self,
        of: crate::features::bot::count::Of,
    ) -> Result<crate::features::bot::world::Listed, ToolError> {
        crate::features::bot::world::listed(&self.state, of)
            .ok_or(ToolError::Failed("that couldn't be read"))
    }

    fn clock(&self) -> ClockEnv {
        clock_env(self.now_ms)
    }

    fn pool_messages(
        &self,
        pool: &str,
        limit: u32,
    ) -> Result<Vec<(String, String, i64, String)>, ToolError> {
        crate::features::messages::views::peek(&self.state, pool, limit)
            .map(|messages| {
                messages
                    .into_iter()
                    .map(|m| (m.thread, m.sender, m.at_ms, m.body))
                    .collect()
            })
            .map_err(|_| ToolError::Failed("the pool's messages couldn't be read"))
    }

    fn settings(&self, area: &str) -> Result<Vec<String>, ToolError> {
        Ok(allowed_settings(&self.state, area))
    }

    fn status(&self, area: &str) -> Result<Vec<String>, ToolError> {
        Ok(crate::features::bot::status::lines(
            &self.state,
            area,
            self.now_ms,
        ))
    }

    fn spend(
        &self,
        ask: &crate::features::ai::tools::reads::SpendAsk,
    ) -> Result<Vec<String>, ToolError> {
        Ok(crate::features::bot::cost::lines(
            &self.state,
            ask,
            self.now_ms,
        ))
    }

    fn machine(&self) -> MachineStatus {
        machine_status(&self.state)
    }

    fn asked_forget(&self) -> Vec<String> {
        self.asked_forget.clone()
    }

    fn forget_card_fresh(&self) -> bool {
        self.forget_fresh
    }

    fn memory_text(&self, key: &str) -> Result<Option<String>, ToolError> {
        let storage = self
            .state
            .storage
            .lock()
            .map_err(|_| ToolError::Failed("the memory couldn't be read"))?;
        Ok(crate::features::bot::memory::current(&storage, key).map(|memory| memory.text))
    }

    fn memories(&self, query: &str) -> Result<Vec<crate::features::ai::tools::Row>, ToolError> {
        use juggler_core::storage::memory::Kind;
        const SHOWN: usize = 40;
        const PAGE: u32 = 200;
        let words: Vec<String> = query
            .split_whitespace()
            .map(str::to_lowercase)
            .filter(|w| w.chars().count() > 2)
            .collect();
        let storage = self
            .state
            .storage
            .lock()
            .map_err(|_| ToolError::Failed("the memory couldn't be read"))?;
        let store = storage.memory();
        let mut rows = Vec::new();
        // What the user stated to Bot (an alias, a focus, a note): their
        // own words, current records only; nothing an agent wrote. With
        // words, every one is searched, newest first (0.5.11, the
        // reviewer: the latest 40 left older told items unfindable); at
        // most `SHOWN` of each kind go back.
        for kind in [Kind::Preference, Kind::Note] {
            let mut after: Option<(i64, String)> = None;
            let mut shown = 0;
            'pages: loop {
                let page = store
                    .current_of_kind(
                        kind,
                        after.as_ref().map(|(at, id)| (*at, id.as_str())),
                        PAGE,
                    )
                    .map_err(|_| ToolError::Failed("the memory couldn't be read"))?;
                let Some(last) = page.last() else {
                    break;
                };
                after = Some((last.created_ms, last.id.clone()));
                let whole = page.len() == PAGE as usize;
                for record in page {
                    let row = crate::features::bot::memory::row_of(&record);
                    let title = row.title.to_lowercase();
                    if words.is_empty() || words.iter().any(|w| title.contains(w.as_str())) {
                        rows.push(row);
                        shown += 1;
                        if shown >= SHOWN {
                            break 'pages;
                        }
                    }
                }
                if !whole {
                    break;
                }
            }
        }
        Ok(rows)
    }

    fn session_turns(
        &self,
        session: &str,
        last: usize,
        words: bool,
    ) -> Result<Option<Vec<TurnBrief>>, ToolError> {
        use crate::features::conversations::last_messages::{shown_turns, words_of};
        let path = {
            let storage = self
                .state
                .storage
                .lock()
                .map_err(|_| ToolError::Failed("the session couldn't be read"))?;
            storage
                .sessions()
                .get(&juggler_core::model::SessionId::new(session))
                .ok()
                .and_then(|record| record.transcript_ref)
                .map(|transcript| transcript.path)
        };
        // 0.5.7 (P2, must 5: calendar-sync's question in Rosa's Claude app
        // never reached the needs line): a session in a Desktop app is
        // addressed by its key, as one in a CLI app by its row; one rule
        // for both.
        let path = path.or_else(|| {
            let row = crate::features::sessions::seen::outside_of(&self.state, [session])
                .into_values()
                .next()?;
            self.state.conversations.path_of(&row.account_id, &row.id)
        });
        let Some(path) = path else {
            return Ok(None);
        };
        // The conversation reader's own redaction (D-14), read now and
        // kept nowhere (D-37), as find-in-conversation reads.
        let Some(turns) = shown_turns(&path, last) else {
            return Ok(None);
        };
        Ok(Some(
            turns
                .into_iter()
                .map(|turn| {
                    let calls: usize = turn.blocks.iter().map(|b| b.steps.len()).sum();
                    let said = if words {
                        words_of(&turn)
                    } else {
                        String::new()
                    };
                    TurnBrief {
                        speaker: turn.speaker,
                        at_ms: turn.at_ms,
                        words: said,
                        steps: if words {
                            turn.blocks
                                .iter()
                                .flat_map(|b| b.steps.iter().cloned())
                                .collect()
                        } else {
                            Vec::new()
                        },
                        calls: u32::try_from(calls).unwrap_or(u32::MAX),
                    }
                })
                .collect(),
        ))
    }

    fn last_report(&self) -> Result<Option<(String, Vec<String>)>, ToolError> {
        let failed = |_| ToolError::Failed("the last report couldn't be read");
        let storage = self
            .state
            .storage
            .lock()
            .map_err(|_| ToolError::Failed("the last report couldn't be read"))?;
        let rows = storage
            .bot_reports()
            .page(None, self.now_ms, 5)
            .map_err(failed)?;
        drop(storage);
        let Some(row) = rows.into_iter().find(|r| r.state == "posted") else {
            return Ok(None);
        };
        let sentences: Vec<String> = serde_json::from_str::<Vec<serde_json::Value>>(&row.sentences)
            .unwrap_or_default()
            .iter()
            .filter_map(|s| s.get("text").and_then(|t| t.as_str()).map(str::to_owned))
            .collect();
        let at = row.posted_ms.unwrap_or(row.created_ms);
        Ok(Some((
            crate::features::bot::environment::time_words(at, self.now_ms),
            sentences,
        )))
    }

    fn report_schedule(&self) -> Option<crate::features::ai::tools::reads::ReportSchedule> {
        crate::features::bot::features::report_schedule(&self.state)
    }

    fn told_count(&self) -> Option<u64> {
        use juggler_core::storage::memory::Kind;
        let storage = self.state.storage.lock().ok()?;
        let store = storage.memory();
        let count = |kind: Kind| store.count_current(kind).ok();
        Some(count(Kind::Note)? + count(Kind::Preference)?)
    }

    fn report_prefs(&self) -> Result<(Vec<String>, Vec<String>), ToolError> {
        use juggler_core::storage::memory::Kind;
        let failed = |_| ToolError::Failed("the report preferences couldn't be read");
        let storage = self
            .state
            .storage
            .lock()
            .map_err(|_| ToolError::Failed("the report preferences couldn't be read"))?;
        let stated = crate::features::reports::prefs::read(&storage)
            .map_err(failed)?
            .rows
            .into_iter()
            .map(|(_, label)| label)
            .collect();
        // 0.5.10 (Bot memory v2 §10a): what Bot noticed, with the counts
        // and dates its behaviour Pattern rests on.
        let zone = crate::features::schedule::zone::local();
        let reader = storage.world();
        let noticed = storage
            .memory()
            .current_of_kind(Kind::Observed, None, 50)
            .map_err(failed)?
            .into_iter()
            .map(|record| {
                let key = juggler_core::storage::memory::world::memory_key(&record.subject_id);
                crate::features::ai::world::memories::pattern_of_record(&reader, &key)
                    .and_then(|p| {
                        crate::features::ai::world::memories::counted_words(
                            &p.props,
                            self.now_ms,
                            &zone,
                        )
                    })
                    .map_or_else(
                        || record.text.clone(),
                        |counted| format!("{} (seen {counted})", record.text),
                    )
            })
            .collect();
        Ok((stated, noticed))
    }

    fn smart_context(
        &self,
        ask: &crate::features::ai::tools::reads::SmartAsk<'_>,
    ) -> Result<Vec<String>, ToolError> {
        Ok(self
            .smart_context_cited(ask)?
            .into_iter()
            .map(|(line, _)| line.text)
            .collect())
    }

    fn smart_context_cited(
        &self,
        ask: &crate::features::ai::tools::reads::SmartAsk<'_>,
    ) -> Result<Vec<crate::features::ai::tools::reads::CitedLine>, ToolError> {
        use crate::features::ai::world::questions;
        let crate::features::ai::tools::reads::SmartAsk {
            question,
            on_device,
            meaning,
            ..
        } = *ask;
        let facets = crate::features::bot::features::facet_scores(question, meaning);
        // Bot's own topics first: the memory topic names the memories it
        // says (0.5.11), and the walk leaves those out (one fact, one slot).
        let (about, covered) = crate::features::bot::about::retrieved(
            &self.state,
            question,
            (on_device, ask.about_user),
            self.now_ms,
            &self.totals(),
            meaning,
        );
        let context = self.assembled(
            question,
            (ask.talked, ask.screen),
            meaning.and_then(crate::features::bot::meaning::Meaning::vector),
            (on_device, ask.about_user, ask.room),
            &facets,
            &covered,
        )?;
        let mut out: Vec<crate::features::ai::tools::reads::CitedLine> = context
            .lines
            .iter()
            .zip(&context.items)
            .enumerate()
            .map(|(at, (line, item))| {
                let rows = context.rows.get(at).cloned().unwrap_or_default();
                (format!("{line} (why: {})", item.why).into(), rows)
            })
            .collect();
        let bare = |line: String| -> crate::features::ai::tools::reads::CitedLine {
            (line.into(), Vec::new())
        };
        out.extend(about.into_iter().map(|line| (line, Vec::new())));
        // 0.5.9 (AJ-E3872, "passages, not titles"): the guide's best one or
        // two passages for the question, by meaning (words without
        // embeddings), when one reaches the floor; never a page's title
        // alone. Last (the run moves it up, `seeded::passage::passage_first`).
        out.extend(super::guide::passage(question, meaning).map(bare));
        // 0.5.10 (AJ-E3872 req. 1): the guide's FAQ entry the question
        // finds by phrase, meaning or words, pointing at its section.
        out.extend(super::guide::faq::line(question, meaning).map(bare));
        // 0.5.7 (D-184, X4): the questions of the nodes that went in, which
        // this read used to drop. 0.5.10 (AJ-E3886, north star §1 step 6
        // and §4): listed on every engine, the one on this computer too,
        // for the model to reason over, never answered by code; last, so
        // on a small row they give way before any fact.
        out.extend(
            context
                .questions
                .iter()
                .map(|q| questions::question_line(q))
                .map(bare),
        );
        Ok(out)
    }

    fn now_facts(&self) -> Vec<String> {
        crate::features::bot::about_reports::now_facts(&self.state, self.now_ms)
    }

    fn user_card(&self, on_device: bool) -> Vec<crate::features::bot::keyed::Keyed> {
        use crate::features::bot::user_card::{TOLD_MAX, block_keyed, noticed, told};
        let Ok(world) = self.world() else {
            return Vec::new();
        };
        let (told, noticed) = self
            .state
            .storage
            .lock()
            .map(|storage| {
                (
                    told(&storage, TOLD_MAX),
                    noticed(&storage, &world, on_device),
                )
            })
            .unwrap_or_default();
        let mut card = block_keyed(&told, &noticed, &world);
        // AJ-E3871 (§4.1): the setup walk's state, a core line on every
        // call.
        let (walk, name_known) = crate::features::bot::setup_commands::read(&self.state);
        // AJ-E3888 (the real-model walk: "Set up AI Juggler with me", the
        // window's own words, was answered with the Accounts on this
        // computer's model, which was never told the walk exists): a walk
        // not under way says so, and how it starts when the user asks.
        let line = crate::features::bot::setup::core_line(walk.as_ref(), name_known)
            .or_else(|| crate::features::bot::setup::idle_line(walk.as_ref()));
        // 0.5.11 (the reviewers: "What do you know about me?" opened on
        // the setup walk): it goes last, after what Bot knows of the user.
        card.extend(line.map(Into::into));
        card
    }

    fn node_rows(&self, nodes: &[String]) -> Vec<BotRowInfo> {
        let Ok(world) = self.world() else {
            return Vec::new();
        };
        self.state
            .storage
            .lock()
            .map(|storage| crate::features::bot::keyed::rows(&storage, &world, nodes, self.now_ms))
            .unwrap_or_default()
    }

    fn setup_walk(&self) -> (Option<crate::features::bot::setup::Walk>, bool) {
        crate::features::bot::setup_commands::read(&self.state)
    }

    fn about_bot(&self, topic: &str, on_device: bool) -> Result<Vec<String>, ToolError> {
        Ok(crate::features::bot::about::lines(
            &self.state,
            topic,
            on_device,
            self.now_ms,
            &self.totals(),
        ))
    }

    fn world_model(
        &self,
        query: &str,
        about: &[crate::features::ai::tools::Row],
    ) -> Result<Vec<String>, ToolError> {
        Ok(self
            .world_cited(query, about)?
            .into_iter()
            .map(|(line, _)| line)
            .collect())
    }

    /// 0.5.9 (AJ-E3872, the misses audit 214 and 221: the tool said only
    /// `kind "name": why`, the resolved facts dropped): each node the
    /// world model connects, as its kind resolves it now (a session's
    /// branch, project, App, state, start and last activity; a project's
    /// sessions; a pool's tasks by state; an Account's every window), the
    /// facts the words ask about first, with why it came in; then the
    /// feature nodes the words rank (their live facts).
    fn world_cited(
        &self,
        query: &str,
        about: &[crate::features::ai::tools::Row],
    ) -> Result<Vec<(String, Vec<crate::features::ai::tools::Row>)>, ToolError> {
        self.world_meant(query, about, None)
    }

    /// [`Self::world_cited`] with the words' sentence embedding: the
    /// graph's kept vectors (what the user told among them) seed by
    /// meaning beside the words.
    fn world_meant(
        &self,
        query: &str,
        about: &[crate::features::ai::tools::Row],
        vector: Option<&[f32]>,
    ) -> Result<Vec<(String, Vec<crate::features::ai::tools::Row>)>, ToolError> {
        let facets = crate::features::bot::features::facet_scores(query, None);
        let context = self.assembled(
            query,
            (about, None),
            vector,
            (false, false, 0),
            &facets,
            &[],
        )?;
        let mut out: Vec<(String, Vec<crate::features::ai::tools::Row>)> = context
            .lines
            .into_iter()
            .zip(context.items)
            .zip(context.rows)
            .map(|((line, item), rows)| (format!("{line} (why: {})", item.why), rows))
            .collect();
        for feature in &crate::features::bot::features::FEATURES {
            let Some(why) = crate::features::bot::seed::seeded(
                &feature.section,
                query,
                crate::features::bot::seed::Here::default(),
            ) else {
                continue;
            };
            let node_facts = crate::features::bot::features::facts(
                &self.state,
                feature.section.key,
                self.now_ms,
            );
            if !node_facts.is_empty() {
                out.push((
                    crate::features::bot::features::node_line(feature, &why.said(), &node_facts),
                    Vec::new(),
                ));
            }
        }
        Ok(out)
    }

    fn smart_skipped(&self, question: &str) -> Vec<String> {
        self.state.world.skipped_for(question)
    }
}

fn on_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

/// "9 PM", "7 AM".
fn hour(h: u32) -> String {
    match h {
        0 => "12 AM".to_owned(),
        1..=11 => format!("{h} AM"),
        12 => "12 PM".to_owned(),
        _ => format!("{} PM", h - 12),
    }
}

/// 0.5.5 J22 `settings_read`: the allowed settings in `area`, one line each (the allowlist: nothing
/// else is ever read here).
#[must_use]
pub(crate) fn allowed_settings(state: &Arc<AppState>, area: &str) -> Vec<String> {
    let all = area == "all";
    let mut out = Vec::new();
    if (all || area == "notifications")
        && let Ok(prefs) = crate::settings_policy::notification_prefs_get_impl(state)
    {
        out.push(if prefs.quiet_start == prefs.quiet_end {
            "- Quiet hours: none".to_owned()
        } else {
            format!(
                "- Quiet hours: {} to {}",
                hour(prefs.quiet_start),
                hour(prefs.quiet_end)
            )
        });
        out.push(format!(
            "- A session waiting on you is notified after: {} min",
            prefs.wait_after_min
        ));
        out.push(format!(
            "- Usage warnings at: {}% and {}% of a window",
            prefs.quota_first_pct, prefs.quota_last_pct
        ));
    }
    if all || area == "privacy" {
        out.push(format!(
            "- Last messages (agents' words in the feed and Bot): {}",
            on_off(crate::features::conversations::last_messages::enabled(
                state
            ))
        ));
        if let Ok(storage) = state.storage.lock() {
            out.push(format!(
                "- Learn from what I do: {}",
                on_off(crate::features::learning::enabled(&storage))
            ));
        }
    }
    if (all || area == "ai")
        && let Ok((jobs, _)) = crate::features::ai::service::jobs_now(state)
    {
        // J22's follow-up ("ai job feed summaries, ai job turn reviews"
        // said as is): one heading, each job by its name.
        out.push("- The AI jobs, as Settings › AI › Models has them:".to_owned());
        for info in jobs {
            let state_word = match info.state {
                crate::features::ai::dto::AiJobState::Ready
                | crate::features::ai::dto::AiJobState::Waiting => "on",
                crate::features::ai::dto::AiJobState::NoEngine => "no AI set up",
                _ => "off",
            };
            let key = serde_json::to_value(info.job)
                .ok()
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_default();
            // J22's follow-up: each job as Settings › AI › Models names
            // it, so a reply says "Bot's answers" and not "chat".
            let job = match key.as_str() {
                "chat" => "Bot's answers (Bot)",
                "feed" => "Feed summaries",
                "review" => "Turn reviews",
                "digest" => "The digest",
                "watches" => "Watches",
                "report" => "Bot reports",
                other => other,
            };
            let model = info
                .model_name
                .filter(|_| state_word == "on")
                .map(|m| format!(", on {m}"))
                .unwrap_or_default();
            out.push(format!("- {job}: {state_word}{model}"));
        }
    }
    out
}
