//! ADR-0040 §3.1: the read-only services a tool may call. **No method
//! here writes, sends, switches, stops or approves**, and an
//! implementation hands out owned snapshots, never a handle to the app's
//! state or its storage. The app's implementation is
//! `features::bot::tools::app_reads::AppReads`; the tests use fixtures.

use std::sync::Arc;

use super::{Row, ToolError};
use crate::features::bot::environment::{ClockEnv, MachineStatus};
use crate::features::bot::world::World;
use crate::features::feed::dto::FeedItemInfo;

/// A window of the feed's posts, newest first (the `history` tool).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FeedWindow {
    /// The posts on this page, at most 8.
    pub items: Vec<FeedItemInfo>,
    /// Every post in the window, counted by kind (newest kind first).
    pub counts: Vec<(String, u32)>,
    /// How many posts the window holds in all.
    pub total: u32,
    /// Another page follows.
    pub more: bool,
}

/// A smart-context line with the nodes it names, and the records it cites
/// by handle ([`Reads::smart_context_cited`]).
pub type CitedLine = (
    crate::features::bot::keyed::Keyed,
    Vec<crate::features::bot::dto::BotRowInfo>,
);

/// What the smart context is read for (0.5.7: the north star's "with
/// the current screen on top", and its whole-prompt search).
#[derive(Clone, Copy)]
pub struct SmartAsk<'a> {
    /// The question (the user's words).
    pub question: &'a str,
    /// The record the screen is about: it seeds the world model, and
    /// its own node always goes in.
    pub screen: Option<&'a Row>,
    /// The records the conversation talked about, newest first: they
    /// seed the world model too.
    pub talked: &'a [Row],
    /// The engine runs on this computer (what Bot noticed joins).
    pub on_device: bool,
    /// The question's meaning, when the engine has embeddings.
    pub meaning: Option<&'a crate::features::bot::meaning::Meaning>,
    /// Bot v3 §3.4: the question's meaning is about the user themselves
    /// (`agent::sense::about_user`): their own node seeds at full weight.
    pub about_user: bool,
    /// Bot v3 §3.1: the room the request leaves the smart context
    /// (`BudgetRow::elastic_room`); 0 keeps the world model's own share.
    pub room: u32,
}

impl<'a> SmartAsk<'a> {
    /// `question` alone: no screen record, nothing talked about.
    #[must_use]
    pub const fn of(
        question: &'a str,
        on_device: bool,
        meaning: Option<&'a crate::features::bot::meaning::Meaning>,
    ) -> Self {
        Self {
            question,
            screen: None,
            talked: &[],
            on_device,
            meaning,
            about_user: false,
            room: 0,
        }
    }
}

/// What a window of the feed is narrowed to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FeedAsk {
    /// From, epoch ms.
    pub since_ms: i64,
    /// Until, epoch ms.
    pub until_ms: i64,
    /// Only posts about this record (a session, project, pool or
    /// Account).
    pub about: Option<super::Issued>,
    /// Only posts under this filter chip (`needs`, `sessions`, `tasks`,
    /// `pools`, `switches`, `mac`).
    pub category: Option<String>,
    /// The page, from 0.
    pub page: u32,
}

/// A pool as the `pools` tool reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoolBrief {
    /// Its id.
    pub id: String,
    /// Its name on screen, before the guard.
    pub name: String,
    /// 0.5.11: the Pools screen lists it (`pools::is_listed`); one it
    /// doesn't is found by its name only, never listed.
    pub listed: bool,
}

/// One turn of a session as `session_turns` reads it: through the
/// conversation reader's own redaction (D-14), kept nowhere (D-37).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TurnBrief {
    /// `user` or `assistant`.
    pub speaker: String,
    /// When it was written, epoch ms.
    pub at_ms: Option<i64>,
    /// Its words, redacted (empty with Last messages off).
    pub words: String,
    /// One line per tool call (`ran "pnpm test"`), redacted (empty with
    /// Last messages off).
    pub steps: Vec<String>,
    /// How many tool calls it made.
    pub calls: u32,
}

/// 0.5.9 (must 66): when Bot's reports come, that what Bot says of its
/// own schedule is held to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReportSchedule {
    /// The set times, 24-hour (hour, minute).
    pub times: Vec<(u8, u8)>,
    /// Every day, weekends included (else weekdays only).
    pub every_day: bool,
    /// 0.5.10 (AJ-E3888, must 69): Bot's latest reports, newest first,
    /// each by its time of day and whether it went out, that what Bot says
    /// of one ("the report was posted at 4:53 PM") is held to.
    pub written: Vec<WrittenReport>,
}

/// One of Bot's latest reports ([`ReportSchedule::written`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WrittenReport {
    /// Its time of day on this computer's clock, 24-hour (hour, minute).
    pub at: (u8, u8),
    /// It went out (else it was held back).
    pub went_out: bool,
}

/// 0.5.7 (class E): what a spending read covers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpendPeriod {
    /// Since midnight.
    Today,
    /// Yesterday, whole.
    Yesterday,
    /// Since Monday.
    ThisWeek,
    /// Since the 1st (the default).
    #[default]
    ThisMonth,
    /// Last month, whole.
    LastMonth,
    /// Everything recorded.
    All,
}

impl SpendPeriod {
    /// Every period by the one value the tool's schema offers (a closed
    /// list the model picks from, read exactly: never words matched).
    pub const NAMES: [&'static str; 6] = [
        "today",
        "yesterday",
        "this_week",
        "this_month",
        "last_month",
        "all",
    ];

    /// The period `name` is, exactly one of [`Self::NAMES`]; `None` for
    /// anything else (the tool's error, which the model can retry).
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "today" => Self::Today,
            "yesterday" => Self::Yesterday,
            "this_week" => Self::ThisWeek,
            "this_month" => Self::ThisMonth,
            "last_month" => Self::LastMonth,
            "all" => Self::All,
            _ => return None,
        })
    }
}

/// 0.5.7 (class E): a spending read's subject: one Account or every one,
/// one project or none, the period, and whether to say it by project.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpendAsk {
    /// One Account's id, or every Account.
    pub account: Option<String>,
    /// One project's id.
    pub project: Option<String>,
    /// The period.
    pub period: SpendPeriod,
    /// Say the usage by project too.
    pub by_project: bool,
}

/// The services (ADR-0040 §3.1's `Reads`).
pub trait Reads: Send + Sync {
    /// The records now: sessions, tasks with their pools, Accounts with
    /// their windows (read once per run, then the same snapshot).
    ///
    /// # Errors
    ///
    /// The records can't be read.
    fn world(&self) -> Result<Arc<World>, ToolError>;

    /// One feed post by its id, named and redacted as the feed shows it.
    ///
    /// # Errors
    ///
    /// The feed can't be read.
    fn feed_item(&self, id: &str) -> Result<Option<FeedItemInfo>, ToolError>;

    /// The feed's posts `ask` names, newest first, at most 8 a page.
    ///
    /// # Errors
    ///
    /// The feed can't be read.
    fn feed_window(&self, ask: &FeedAsk) -> Result<FeedWindow, ToolError>;

    /// Every pool, as the Pools screen reads it (`pools::pools_on_screen`).
    ///
    /// # Errors
    ///
    /// The pools can't be read.
    fn pools(&self) -> Result<Vec<PoolBrief>, ToolError>;

    /// 0.5.5 J16, J21: what a count reads beyond the records (the
    /// user's Apps, watches, reminders, moves, processes, paired Macs),
    /// from its own page's source (`bot::world::listed`).
    ///
    /// # Errors
    ///
    /// It can't be read.
    fn listed(
        &self,
        of: crate::features::bot::count::Of,
    ) -> Result<crate::features::bot::world::Listed, ToolError> {
        let _ = of;
        Err(ToolError::Failed("that couldn't be read"))
    }

    /// D-160's `clock_env`: now and what this computer is.
    fn clock(&self) -> ClockEnv;

    /// D-160's `machine_status`: how this computer is doing now.
    fn machine(&self) -> MachineStatus;

    /// One record of `kind` by its id, read alone where the service can
    /// (0.5.5: a record tool reads only what it needs); by default from
    /// [`Self::world`]'s snapshot. `None`: no such record now.
    ///
    /// # Errors
    ///
    /// The records can't be read.
    fn record(&self, kind: super::RefKind, id: &str) -> Result<Option<Row>, ToolError> {
        let world = self.world()?;
        let rows = match kind {
            super::RefKind::Session => &world.sessions,
            super::RefKind::Task => &world.tasks,
            super::RefKind::Account => &world.accounts,
            super::RefKind::Pool => &world.pools,
            _ => return Ok(None),
        };
        Ok(rows.iter().find(|row| row.id == id).cloned())
    }

    /// Something the user told Bot to remember, as rows: current records
    /// only, untrusted ones never (ADR-0037 §4's retriever).
    ///
    /// # Errors
    ///
    /// The memory can't be read.
    fn memories(&self, query: &str) -> Result<Vec<Row>, ToolError> {
        let _ = query;
        Ok(Vec::new())
    }

    /// 0.5.11: one memory's words by its key, as it stands now; none:
    /// gone. The list above is capped, so a card's older memory is read
    /// here.
    ///
    /// # Errors
    ///
    /// As [`Reads::memories`].
    fn memory_text(&self, key: &str) -> Result<Option<String>, ToolError> {
        Ok(self
            .memories("")?
            .into_iter()
            .find(|row| row.memory_key.as_deref() == Some(key))
            .map(|row| row.title))
    }

    /// 0.5.11: the memories the conversation's last answer asked to
    /// forget (its card's keys), for the user's yes or no in this message;
    /// none by default.
    fn asked_forget(&self) -> Vec<String> {
        Vec::new()
    }

    /// 0.5.11 (the coordinator's ruling on the card carried over): whether
    /// a bare yes may answer that card: it was just shown, or the user's
    /// message after it was about it too; true by default.
    fn forget_card_fresh(&self) -> bool {
        true
    }

    /// A session's last `last` turns, oldest first; `None` when it has no
    /// transcript on this computer. With `words` false (Last messages
    /// off) only the structure: times, calls, counts.
    ///
    /// # Errors
    ///
    /// The transcript can't be read.
    fn session_turns(
        &self,
        session: &str,
        last: usize,
        words: bool,
    ) -> Result<Option<Vec<TurnBrief>>, ToolError> {
        let _ = (session, last, words);
        Ok(None)
    }

    /// ADR-0042 §6.2: the report preferences the user stated and the ones
    /// Bot noticed (labels only), as lines; none by default.
    ///
    /// # Errors
    ///
    /// The store can't be read.
    fn report_prefs(&self) -> Result<(Vec<String>, Vec<String>), ToolError> {
        Ok((Vec::new(), Vec::new()))
    }

    /// 0.5.9 (must 66): Bot's reports' set times and days, as the
    /// Bot-reports feature node holds them; none when no time is set or
    /// reports are off (and by default).
    fn report_schedule(&self) -> Option<ReportSchedule> {
        None
    }

    /// 0.5.10 (run 9, 227): how many things the user told Bot to keep
    /// (notes and preferences now current), counted, never loaded; none
    /// when not read (and by default).
    fn told_count(&self) -> Option<u64> {
        None
    }

    /// J22's follow-up ("What did the last report say?" read only the
    /// preferences): the newest posted Bot report, when it was posted (in
    /// words) and its sentences; none by default.
    ///
    /// # Errors
    ///
    /// The store can't be read.
    fn last_report(&self) -> Result<Option<(String, Vec<String>)>, ToolError> {
        Ok(None)
    }

    /// 0.5.5 J22: a pool's newest messages, newest first, at most
    /// `limit`: (thread, sender, epoch ms, words), read without marking
    /// anything read (`messages::views::peek`). None by default.
    ///
    /// # Errors
    ///
    /// The messages can't be read.
    fn pool_messages(
        &self,
        pool: &str,
        limit: u32,
    ) -> Result<Vec<(String, String, i64, String)>, ToolError> {
        let _ = (pool, limit);
        Ok(Vec::new())
    }

    /// 0.5.5 J22: an allowed list of the user's settings in `area`
    /// (`notifications`, `privacy`, `ai` or `all`), one code-written line
    /// each: switches, hours and levels; never a path, a key or anything
    /// secret (the maintainer, 2026-12-03). None by default.
    ///
    /// # Errors
    ///
    /// The settings can't be read.
    fn settings(&self, area: &str) -> Result<Vec<String>, ToolError> {
        let _ = area;
        Ok(Vec::new())
    }

    /// 0.5.5 J22's follow-up: `status_read`'s lines for `area`
    /// (`bot::status::AREAS`), code-written from each screen's own read.
    /// None by default.
    ///
    /// # Errors
    ///
    /// The area can't be read.
    fn status(&self, area: &str) -> Result<Vec<String>, ToolError> {
        let _ = area;
        Ok(Vec::new())
    }

    /// 0.5.7 (class E): what the user pays for their plans and what their
    /// usage is worth at list prices for `ask`, one code-written line
    /// each (`bot::cost::lines`). None by default.
    ///
    /// # Errors
    ///
    /// It can't be read.
    fn spend(&self, ask: &SpendAsk) -> Result<Vec<String>, ToolError> {
        let _ = ask;
        Ok(Vec::new())
    }

    /// 0.5.6 `about_bot`: what Bot itself is on `topic` (`memory`,
    /// `reports`, `model` or `all`), one code-written line each, read
    /// from the app now; what Bot noticed only `on_device`. None by
    /// default.
    ///
    /// # Errors
    ///
    /// It can't be read.
    fn about_bot(&self, topic: &str, on_device: bool) -> Result<Vec<String>, ToolError> {
        let _ = (topic, on_device);
        Ok(Vec::new())
    }

    /// Bot v3 §3.1: the `<now>` block's facts besides the clock, each a
    /// line: quiet hours and the next report. None by default.
    fn now_facts(&self) -> Vec<String> {
        Vec::new()
    }

    /// 0.5.9 (AJ-E3873): the user's card, a core section of every step
    /// (`bot::user_card`): their name, what they told Bot to keep, what
    /// Bot noticed (what it learned from what they do, `on_device` only),
    /// the Accounts they use and the projects they work in, each line with
    /// the nodes it names (0.5.11, item 7). None by default.
    fn user_card(&self, on_device: bool) -> Vec<crate::features::bot::keyed::Keyed> {
        let _ = on_device;
        Vec::new()
    }

    /// 0.5.11 (Bot v3 §3.6, item 7): the linked rows the world-model nodes
    /// `nodes` name, in their order, by each key's own kind
    /// ([`crate::features::bot::keyed::rows`]); a node naming nothing now
    /// has none. None by default.
    fn node_rows(&self, nodes: &[String]) -> Vec<crate::features::bot::dto::BotRowInfo> {
        let _ = nodes;
        Vec::new()
    }

    /// AJ-E3871: setting AI Juggler up with Bot, as kept (none: never
    /// offered), and whether the user's name is known (its topic then
    /// counts as done). None and false by default.
    fn setup_walk(&self) -> (Option<crate::features::bot::setup::Walk>, bool) {
        (None, false)
    }

    /// 0.5.6 smart context (`docs/design/bot-north-star.md` §2): what
    /// the world model, the memories (stated, and noticed on this
    /// computer) and Bot's own facts connect to the question, one line
    /// each ending with why it came in (the matcher). Read once a run,
    /// sent on every step beside the tools' results. 0.5.7: the meaning
    /// ranks Bot's own topics with their words and seeds the world model
    /// by the question's embedding; the screen's record and the records
    /// talked about seed it too ([`SmartAsk`]). None by default.
    ///
    /// # Errors
    ///
    /// It can't be read.
    fn smart_context(&self, ask: &SmartAsk<'_>) -> Result<Vec<String>, ToolError> {
        let _ = ask;
        Ok(Vec::new())
    }

    /// 0.5.10 (Bot memory v2 §10a): what the last smart context for
    /// `question` ranked in and couldn't read now, in words (`Session
    /// “web”`), so What Bot looked at says it was left out.
    fn smart_skipped(&self, question: &str) -> Vec<String> {
        let _ = question;
        Vec::new()
    }

    /// [`Self::smart_context`]'s lines, each with the records it names,
    /// its own first (0.5.7, the control run, must 38: the loop cites each
    /// with a handle, as every other section does; 0.5.9: a project's
    /// sessions and a pool's tasks too), and the nodes it names (0.5.11,
    /// item 7: Bot's memory topic's habits).
    ///
    /// # Errors
    ///
    /// It can't be read.
    fn smart_context_cited(&self, ask: &SmartAsk<'_>) -> Result<Vec<CitedLine>, ToolError> {
        Ok(self
            .smart_context(ask)?
            .into_iter()
            .map(|line| (line.into(), Vec::new()))
            .collect())
    }

    /// What the world model connects to `query` and the records `about`
    /// (ADR-0038: gyrus seed, expand, rank), one line each: kind, name,
    /// why.
    ///
    /// # Errors
    ///
    /// The index can't be read.
    fn world_model(&self, query: &str, about: &[Row]) -> Result<Vec<String>, ToolError> {
        let _ = (query, about);
        Ok(Vec::new())
    }

    /// 0.5.9 (AJ-E3872): [`Self::world_model`]'s lines as the world model
    /// resolves them (each node's facts by its kind, read now), each with
    /// the records it names, its own first, for the loop to cite by handle.
    ///
    /// # Errors
    ///
    /// The index can't be read.
    fn world_cited(
        &self,
        query: &str,
        about: &[Row],
    ) -> Result<Vec<(String, Vec<Row>)>, ToolError> {
        Ok(self
            .world_model(query, about)?
            .into_iter()
            .map(|line| (line, Vec::new()))
            .collect())
    }

    /// Bot v3 (the control run's dog case: "my dog is called Biscuit" was
    /// kept, and the lookup for "dog's name" didn't return it):
    /// [`Self::world_cited`] with the words' sentence embedding too, so
    /// what the user told is found by meaning beside the words. `None`:
    /// the words alone.
    ///
    /// # Errors
    ///
    /// The index can't be read.
    fn world_meant(
        &self,
        query: &str,
        about: &[Row],
        vector: Option<&[f32]>,
    ) -> Result<Vec<(String, Vec<Row>)>, ToolError> {
        let _ = vector;
        self.world_cited(query, about)
    }
}
