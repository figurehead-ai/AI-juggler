//! AJ-E3871 (`docs/design/bot-onboarding.md`): **setting AI Juggler up
//! by talking to Bot**, skippable and resumable. Bot leads one topic at
//! a time (§4): it asks or reads what is known, explains in the guide's
//! words, and proposes the step as a card; the user's own click opens the
//! app's existing flow (Find my apps, the priming cards, Keep running,
//! the pool sheet, Report and Notification settings, the tour). Bot adds
//! nothing, raises no system prompt and writes no task.
//!
//! This file is the walk's data and its pure rules: the topics (a table,
//! never a `match` over their names), the walk's state as kept in Bot's
//! memory, the next topic, the core context line and the card. Writes are
//! `setup_commands`' (the user's clicks) and `run_turn`'s (a turn's
//! draft, like `remember` and `forget`).
//!
//! **How the model is involved** (north star §4: model reasoning, no
//! keyword routing): every Bot turn in the walk is a run of the agent
//! loop. The walk's state is a core line of the user's card on every call
//! ([`core_line`]); the model proposes a topic, skips one, or skips or
//! pauses the walk through `draft` (`what: setup`), reading intent ("not
//! now", "later", "skip pools") from the user's words. Code checks the
//! topic against [`TOPICS`] and builds the card.
//!
//! **Usability reasoning (PAT-USE)**, for the walk's cards, the footer
//! under Bot's newest answer and the empty state's entry:
//! 1. *Who and what they expect:* a newcomer on day one with several
//!    accounts, or a returning user who skipped the wizard. "Set up with
//!    Bot" and "Continue setup" say what happens: a conversation that
//!    sets AI Juggler up. Each card's button names the flow it opens.
//! 2. *A newcomer who knows nothing:* each card says its step in one
//!    sentence ("Opens Find my apps. Nothing is added until you choose."),
//!    shows "3 of 8", and links the guide page it teaches from. No step
//!    downloads anything; permissions show the system's dialog first.
//! 3. *Its value, in one place:* it is the wizard's own pieces reached by
//!    talking, so nothing is duplicated; Bot explains the why the wizard
//!    can't. The walk lives in Bot only; Settings › AI models' Bot card
//!    has the quiet "Set up again".
//! 4. *Unavailable or empty:* with no AI model there is no Bot walk; the
//!    setup wizard runs as before and its Meet Bot step says Bot can walk
//!    them through the rest once a model is set up. A step that can't run
//!    yet (a pool with no project) shows disabled with its reason and the
//!    fix (D-127 amended).
//! 5. *System prompts:* only topic 3, which opens the setup wizard at its
//!    Permissions step (its priming cards, the registry's own words,
//!    `osPromptPrime` through the gate), and Keep running's login switch
//!    (its notice said in its hint); never a dialog without its card
//!    first (PAT-OSP).
//! 6. *What could surprise:* being nagged, or something added behind
//!    their back. Bot offers the walk once; after a skip it never offers
//!    again by itself (no notification, badge or feed item); skipping one
//!    topic skips only that one; every card is proposed and only the
//!    user's click opens its flow.

use serde::{Deserialize, Serialize};

/// The memory key the walk's state is kept under: a user-tier note, the
/// user its authority, shown in What Bot remembers and forgettable
/// (forgetting it makes the walk offerable again, §5).
pub const KEY: &str = "setup:user";

/// One topic of the walk (the design's §4 table), as data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Topic {
    /// Its id, as `draft` and the card name it.
    pub id: &'static str,
    /// Its title, in plain words.
    pub title: &'static str,
    /// What Bot asks or explains on it, for the model (code's words,
    /// checked against the guide page it teaches from).
    pub teach: &'static str,
    /// The guide page it teaches from (`docs/guide/<page>.md`).
    pub page: &'static str,
    /// The heading of that page's passage the model is given (none: the
    /// page's opening).
    pub heading: Option<&'static str>,
    /// Its card has a button (a flow to open). A topic without one (the
    /// name, what you use, tasks) is done once it is proposed: saying it
    /// is the whole step.
    pub clicks: bool,
}

/// The walk's topics, in order (§4: permissions after adding apps, since
/// they depend on which features the added apps use). The first, the
/// user's name, isn't counted in "3 of 8".
pub const TOPICS: [Topic; 9] = [
    Topic {
        id: "name",
        title: "What to call you",
        teach: "Ask what you should call them. When they say, keep it with remember (kind name) and say it back.",
        page: "bot",
        heading: Some("What Bot knows about you"),
        clicks: false,
    },
    Topic {
        id: "apps",
        title: "What you use",
        teach: "Ask which AI apps they use (Claude, Codex, a terminal CLI). Say which you already see in their records; never add any.",
        page: "first-run",
        heading: Some("Bring in your apps"),
        clicks: false,
    },
    Topic {
        id: "add",
        title: "Adding your apps",
        teach: "They add each app themselves from the card (Find my apps); nothing is added until they choose. With two or more accounts: when one runs out, its sessions wait for its limit to reset and nothing is lost; Switch account… on a session carries a conversation to an account with room, by their choice. AI Juggler never switches by itself.",
        page: "first-run",
        heading: Some("Bring in your apps"),
        clicks: true,
    },
    Topic {
        id: "permissions",
        title: "Permissions",
        teach: "Each permission is optional and only for a feature of the apps they added; the card shows what the system will ask and what to click before it asks.",
        page: "first-run",
        heading: Some("Optional permissions"),
        clicks: true,
    },
    Topic {
        id: "keep_running",
        title: "Keep running",
        teach: "Whether work keeps going while the computer is idle (open AI Juggler at login, keep it awake while sessions work), and whether a closed Claude app profile may be opened for a few seconds while they're away to read its usage.",
        page: "keep-work-going",
        heading: None,
        clicks: true,
    },
    Topic {
        id: "pools",
        title: "Pools",
        teach: "Several of their sessions can work as a team on one project (a lead, builders, a reviewer), sharing messages, notes and tasks, with them approving what matters. Every project already has its own pool; a pool never starts, stops or types into a session.",
        page: "pools",
        heading: None,
        clicks: true,
    },
    Topic {
        id: "reports",
        title: "Reports and notifications",
        teach: "Ask when they want Bot's reports (mornings, evenings, only when something needs them) and which notifications; the card opens Report and Notification settings.",
        page: "bot",
        heading: Some("How Bot reports"),
        clicks: true,
    },
    Topic {
        id: "tasks",
        title: "Tasks",
        teach: "Explain only: their agents write and run tasks; AI Juggler shows and tracks them. Nothing to set, and you never create a task.",
        page: "tasks",
        heading: None,
        clicks: false,
    },
    Topic {
        id: "tour",
        title: "A quick tour",
        teach: "Offer a quick look round the real screens: Home, Sessions, What's open, the Floor, Reports.",
        page: "whats-open",
        heading: None,
        clicks: true,
    },
];

/// How many topics "3 of 8" counts (every topic after the name).
pub const COUNTED: u32 = 8;

/// The topic named `id`.
#[must_use]
pub fn topic(id: &str) -> Option<&'static Topic> {
    TOPICS.iter().find(|t| t.id == id.trim())
}

/// A topic's place in "3 of 8" (the name is 0).
#[must_use]
pub fn number(topic: &Topic) -> u32 {
    TOPICS
        .iter()
        .position(|t| t.id == topic.id)
        .and_then(|i| u32::try_from(i).ok())
        .unwrap_or(0)
}

/// Where the walk stands (§5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum BotSetupState {
    /// Never offered (no memory kept): Bot's empty state offers it once.
    #[default]
    None,
    /// Offered once, not started: never offered again by itself.
    Offered,
    /// Under way.
    Walking,
    /// Paused ("later"): Continue setup picks it up.
    Paused,
    /// Skipped as a whole: never offered again by itself; Continue setup
    /// stays in Bot's empty state.
    Skipped,
    /// Every topic done or skipped.
    Done,
}

/// The walk as kept (the memory's payload).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Walk {
    /// Where it stands.
    pub state: BotSetupState,
    /// When it last changed, epoch ms.
    pub at_ms: i64,
    /// The topics done, by id, in the order done.
    #[serde(default)]
    pub done: Vec<String>,
    /// The topics skipped, by id.
    #[serde(default)]
    pub skipped: Vec<String>,
}

/// What a turn's `draft` (`what: setup`) asks for, applied when the turn
/// is kept, as `remember` and `forget` are.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "act", content = "topic")]
pub enum SetupAct {
    /// Proposes a topic's card (starts or resumes the walk).
    Propose(String),
    /// Skips one topic; the next one's card is proposed in its place.
    SkipTopic(String),
    /// Skips the whole walk.
    SkipAll,
    /// Pauses it ("later").
    Pause,
    /// Starts, resumes or goes on with the walk at its next topic
    /// ("start", "continue", "next"): the model needn't know the walk's
    /// place when it isn't under way (no core line then).
    Next,
}

/// `draft`'s words for a setup act: `start` (or `continue`, `next`) goes
/// on at the next topic; a topic's id proposes it; `skip <id>` skips that
/// one; `skip` skips the walk; `later` pauses it.
///
/// # Errors
///
/// Words naming no topic: why, for the model.
pub fn act_of(words: &str) -> Result<SetupAct, &'static str> {
    const NONE: &str = "start, a topic (name, apps, add, permissions, keep_running, pools, reports, tasks, tour), skip <topic>, skip or later";
    let words = words.trim().to_lowercase();
    let words = words.trim_matches(|c: char| c == '"' || c == '.');
    match words {
        "skip" | "skip all" | "skip setup" => return Ok(SetupAct::SkipAll),
        "later" | "pause" => return Ok(SetupAct::Pause),
        "start" | "continue" | "next" | "resume" => return Ok(SetupAct::Next),
        _ => {}
    }
    if let Some(id) = words.strip_prefix("skip ") {
        return topic(id)
            .map(|t| SetupAct::SkipTopic(t.id.to_owned()))
            .ok_or(NONE);
    }
    topic(words)
        .map(|t| SetupAct::Propose(t.id.to_owned()))
        .ok_or(NONE)
}

impl Walk {
    /// Whether `id` is done or skipped (the name counts as done once the
    /// user's name is kept: a known answer isn't asked again, §4.1).
    #[must_use]
    pub fn settled(&self, id: &str, name_known: bool) -> bool {
        (id == "name" && name_known)
            || self.done.iter().any(|d| d == id)
            || self.skipped.iter().any(|s| s == id)
    }

    /// The first topic neither done nor skipped.
    #[must_use]
    pub fn next(&self, name_known: bool) -> Option<&'static Topic> {
        TOPICS.iter().find(|t| !self.settled(t.id, name_known))
    }

    /// The first topic after `id` neither done nor skipped.
    #[must_use]
    pub fn next_after(&self, id: &str, name_known: bool) -> Option<&'static Topic> {
        let from = TOPICS.iter().position(|t| t.id == id).map_or(0, |i| i + 1);
        TOPICS
            .iter()
            .skip(from)
            .chain(TOPICS.iter().take(from))
            .find(|t| t.id != id && !self.settled(t.id, name_known))
    }

    /// `act` applied at `now`. A topic proposed starts or resumes the
    /// walk; one skipped is skipped alone (§5: per topic, not all or
    /// nothing); the walk ends done once every topic is settled.
    #[must_use]
    pub fn applied(&self, act: &SetupAct, now: i64, name_known: bool) -> Self {
        let act = &self.resolved(act, name_known);
        let mut next = self.clone();
        next.at_ms = now;
        match act {
            SetupAct::Propose(id) => {
                next.state = BotSetupState::Walking;
                if topic(id).is_some_and(|t| !t.clicks) && !next.done.contains(id) {
                    next.skipped.retain(|s| s != id);
                    next.done.push(id.clone());
                }
            }
            SetupAct::SkipTopic(id) => {
                next.done.retain(|d| d != id);
                if !next.skipped.contains(id) {
                    next.skipped.push(id.clone());
                }
                next.state = BotSetupState::Walking;
            }
            SetupAct::Next => next.state = BotSetupState::Walking,
            SetupAct::SkipAll => next.state = BotSetupState::Skipped,
            SetupAct::Pause => next.state = BotSetupState::Paused,
        }
        next.finished(name_known)
    }

    /// `id` marked done by the user's click on its card.
    #[must_use]
    pub fn marked_done(&self, id: &str, now: i64, name_known: bool) -> Self {
        let mut next = self.clone();
        next.at_ms = now;
        next.skipped.retain(|s| s != id);
        if !next.done.iter().any(|d| d == id) {
            next.done.push(id.to_owned());
        }
        if matches!(next.state, BotSetupState::None | BotSetupState::Offered) {
            next.state = BotSetupState::Walking;
        }
        next.finished(name_known)
    }

    /// Done once a walk under way has every topic settled.
    fn finished(mut self, name_known: bool) -> Self {
        if self.state == BotSetupState::Walking && self.next(name_known).is_none() {
            self.state = BotSetupState::Done;
        }
        self
    }

    /// The topic `act`'s card shows, from the walk before it: the topic
    /// proposed, or the one after the topic skipped; none for a skip or
    /// pause of the whole walk, or when nothing is left.
    #[must_use]
    pub fn shown(&self, act: &SetupAct, now: i64, name_known: bool) -> Option<&'static Topic> {
        match &self.resolved(act, name_known) {
            SetupAct::Propose(id) => topic(id),
            SetupAct::SkipTopic(id) => self
                .applied(act, now, name_known)
                .next_after(id, name_known),
            SetupAct::Next | SetupAct::SkipAll | SetupAct::Pause => None,
        }
    }

    /// `act` with [`SetupAct::Next`] as the next topic proposed (it stays
    /// `Next` when nothing is left).
    #[must_use]
    pub fn resolved(&self, act: &SetupAct, name_known: bool) -> SetupAct {
        match (act, self.next(name_known)) {
            (SetupAct::Next, Some(topic)) => SetupAct::Propose(topic.id.to_owned()),
            _ => act.clone(),
        }
    }

    /// The memory's words, Bot's to the user (What Bot remembers).
    #[must_use]
    pub fn said(&self) -> String {
        let done = u32::try_from(self.done.iter().filter(|d| *d != "name").count()).unwrap_or(0);
        let skipped: Vec<&str> = self
            .skipped
            .iter()
            .filter_map(|id| topic(id))
            .map(|t| t.title)
            .collect();
        let skipped = if skipped.is_empty() {
            String::new()
        } else {
            format!(" Skipped: {}.", skipped.join(", "))
        };
        match self.state {
            BotSetupState::None | BotSetupState::Offered => {
                "I offered to set AI Juggler up with you.".to_owned()
            }
            BotSetupState::Walking => format!(
                "You're setting AI Juggler up with me: {done} of {COUNTED} steps done.{skipped}"
            ),
            BotSetupState::Paused => format!(
                "You paused setting AI Juggler up with me: {done} of {COUNTED} steps done.{skipped}"
            ),
            BotSetupState::Skipped => "You skipped setting AI Juggler up with me.".to_owned(),
            BotSetupState::Done => {
                format!("You finished setting AI Juggler up with me.{skipped}")
            }
        }
    }
}

/// The titles of `ids`, joined ("Pools, Tasks"), or "none".
fn titles(ids: &[String]) -> String {
    let said: Vec<&str> = ids
        .iter()
        .filter_map(|id| topic(id))
        .map(|t| t.title)
        .collect();
    if said.is_empty() {
        "none".to_owned()
    } else {
        said.join(", ")
    }
}

/// How the walk's core line starts (an aside turn keeps it too).
pub const LINE_LEAD: &str = "- Setting up AI Juggler with you:";

/// The walk's core line on the user's card (§4.1: the current topic, the
/// ones done and skipped, on every call while it is under way, so a small
/// model never loses its place). None otherwise: the line costs every
/// call its tokens, and a walk not under way is started or resumed by
/// `draft`'s `start` (its next topic), which needs no place.
#[must_use]
pub fn core_line(walk: Option<&Walk>, name_known: bool) -> Option<String> {
    let walk = walk.filter(|w| w.state == BotSetupState::Walking)?;
    let place = |t: &Topic| match number(t) {
        0 => format!("\u{201c}{}\u{201d} (id {}, first)", t.title, t.id),
        n => format!(
            "\u{201c}{}\u{201d} (id {}, {n} of {COUNTED})",
            t.title, t.id
        ),
    };
    let next = walk
        .next(name_known)
        .map_or_else(|| "nothing left".to_owned(), place);
    Some(format!(
        "{LINE_LEAD} next {next}; done: {}; skipped: {}. Offer one step a turn as a setup draft, its words the step's id (start for the next one, skip <id> to skip one, skip or later to stop).",
        titles(&walk.done),
        titles(&walk.skipped)
    ))
}

/// 0.5.10 (AJ-E3888, the coordinator's ruling: a walk of confirmed
/// steps never rests on the small model's luck): code's own words for a
/// setup step taken this turn, what Bot says when the model's wording
/// was refused twice (on run 5 "I have read the guide and your notes. I
/// will now ask…" ended on "I couldn't find anything on that"). The card
/// under it says what its button does.
#[must_use]
pub fn said(act: &SetupAct) -> String {
    let title = |id: &str| topic(id).map_or("", |t| t.title);
    match act {
        // 0.5.10 (run 11, the coordinator's ruling): the walk's first
        // step is code's own, as any wizard's: the welcome and the name
        // question, never the model's words (run 11 answered "Set up AI
        // Juggler with me" with a starter question).
        SetupAct::Propose(id) if id == "name" => "Let's set AI Juggler up together, one step at a time. First: what should I call you? Type it in the box below.".to_owned(),
        SetupAct::Propose(id) => format!(
            "Here's a step of setting AI Juggler up: \u{201c}{}\u{201d}, on the card below.",
            title(id)
        ),
        SetupAct::SkipTopic(id) => format!(
            "Skipped \u{201c}{}\u{201d}. The next step is on the card below.",
            title(id)
        ),
        SetupAct::Next => "Every setup step is done or skipped: setup is finished.".to_owned(),
        SetupAct::SkipAll => "Setup is skipped. I won't offer it again; Continue setup on Bot's start screen picks it up any time.".to_owned(),
        SetupAct::Pause => "Setup is paused where you left it. Continue setup on Bot's start screen picks it up again.".to_owned(),
    }
}

/// 0.5.10 (run 11, the coordinator's ruling): the setup steps whose
/// words are always code's ([`said`]): the walk's first step (the name),
/// and a pause or a skip the model chose from the user's words; the
/// model's draft for them is never shown.
#[must_use]
pub fn fixed(act: &SetupAct) -> bool {
    matches!(act, SetupAct::Pause | SetupAct::SkipAll)
        || matches!(act, SetupAct::Propose(id) if id == "name")
}

/// 0.5.10 (run 11, turn 4: "not now" answered "I need to continue it on
/// Bot's start screen. … What do you use?"): whether `text` pushes a
/// walk that `given` says is paused or skipped (it asks a step's
/// question, or says setup must go on), when no setup step was taken this
/// turn (`stepped`). Bot never brings it up again by itself.
#[must_use]
pub fn pushes_paused_walk(text: &str, given: &str, stepped: bool) -> bool {
    let idle = given.contains(&format!("{}paused", IDLE_LEAD.trim_start_matches("- ")))
        || given.contains(&format!("{}skipped", IDLE_LEAD.trim_start_matches("- ")));
    if !idle || stepped {
        return false;
    }
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    let words = super::check::words(&lower);
    let has = |w: &str| words.iter().any(|x| x == w);
    let of_setup = has("setup")
        || lower.contains("set up")
        || lower.contains("setting up")
        || has("einrichtung")
        || has("einrichten");
    let pushes = ["continue", "proceed", "resume", "fortsetzen"]
        .iter()
        .any(|w| has(w))
        || lower.contains("next step")
        || lower.contains("nächste schritt")
        || (of_setup && (has("next") || lower.contains("need to")));
    // A step's own question ("What do you use?", "what should I call
    // you?"), asked while the walk rests.
    let asks_step = text.contains('?')
        && TOPICS.iter().any(|t| {
            let title = t.title.to_lowercase();
            (title.split_whitespace().count() >= 3 && lower.contains(&title))
                || (t.id == "apps" && lower.contains("do you use"))
                || (t.id == "name" && lower.contains("call you"))
        });
    let asks = text.trim_end().ends_with('?');
    (of_setup && pushes) || asks_step || (asks && pushes)
}

/// How [`idle_line`] starts.
pub const IDLE_LEAD: &str = "- Setting AI Juggler up with you is ";

/// 0.5.10 (AJ-E3888): the line for a walk not under way (never offered,
/// offered, skipped or paused; none once done): that it isn't, and that
/// it starts or resumes only when the user asks, through `draft`. Short,
/// as it costs every call its tokens; it never asks the model to offer.
#[must_use]
pub fn idle_line(walk: Option<&Walk>) -> Option<String> {
    let state = walk.map_or(BotSetupState::None, |w| w.state);
    let how = match state {
        BotSetupState::Walking | BotSetupState::Done => return None,
        BotSetupState::None | BotSetupState::Offered => "not started",
        BotSetupState::Skipped => "skipped",
        BotSetupState::Paused => "paused",
    };
    // The gate on slices 2-4: "draft what=setup, words=start" on every
    // call was copied into answers ("what=Short reports, words=…") and
    // read as a reason ("I can't yet because the setup is not started");
    // the draft tool's own words say how a setup step is drafted.
    let goes = if matches!(state, BotSetupState::Paused | BotSetupState::Skipped) {
        "goes on"
    } else {
        "starts"
    };
    Some(format!(
        "{IDLE_LEAD}{how}, and it {goes} only when the user asks for it."
    ))
}

/// The card a proposed topic shows (its id, place and title; the UI
/// holds its buttons' words), and why it can't run yet when it can't.
#[must_use]
pub fn card(topic: &Topic, blocked: Option<String>) -> super::dto::BotCard {
    super::dto::BotCard::Setup {
        topic: topic.id.to_owned(),
        number: number(topic),
        of: COUNTED,
        title: topic.title.to_owned(),
        page: topic.page.to_owned(),
        blocked,
    }
}

/// Why a topic can't run yet in `world`, with the fix (D-127 amended:
/// shown disabled with its reason, never hidden): a pool needs a project.
#[must_use]
pub fn blocked(topic: &Topic, world: &super::world::World) -> Option<String> {
    (topic.id == "pools" && world.projects.is_empty()).then(|| {
        "Pools need a project first: work in a project folder in any of your apps, and it shows up here.".to_owned()
    })
}

/// The walk as the window shows it (`bot_setup_get`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotSetupInfo {
    /// Where it stands.
    pub state: BotSetupState,
    /// The next topic's id (none once every topic is settled).
    pub next: Option<String>,
    /// Its place in "3 of 8" (the name is 0).
    pub number: u32,
    /// How many "3 of 8" counts.
    pub of: u32,
    /// The topics done, by id.
    pub done: Vec<String>,
    /// The topics skipped, by id.
    pub skipped: Vec<String>,
}

/// The walk as the window shows it.
#[must_use]
pub fn info(walk: Option<&Walk>, name_known: bool) -> BotSetupInfo {
    let walk = walk.cloned().unwrap_or_default();
    let next = walk.next(name_known);
    let mut done = walk.done.clone();
    if name_known && !done.iter().any(|d| d == "name") {
        done.insert(0, "name".to_owned());
    }
    BotSetupInfo {
        state: walk.state,
        next: next.map(|t| t.id.to_owned()),
        number: next.map_or(0, number),
        of: COUNTED,
        done,
        skipped: walk.skipped,
    }
}

#[cfg(test)]
#[path = "setup_tests.rs"]
mod tests;
