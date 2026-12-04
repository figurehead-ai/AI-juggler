//! 0.5.5 J16: **counts come from code, never from the model.** "How many
//! accounts are there in total?" was refused on the 0.5.4 Nightly ("Bot's
//! answer didn't check out against your records"): the check accepts a
//! count only of the rows a sentence cites, all of them, so a total over
//! more rows than were shown could never pass.
//!
//! A how-many question over Accounts, sessions, tasks, what waits on the
//! user, Apps, projects, pools, watches, reminders, moves, processes or
//! paired Macs is counted here, over every record: the look-up's own
//! total for the kinds it reads ([`look_up`] with [`Reading::count`]),
//! the world's lists for the rest (J21: "How many pools are there?" was
//! read as a question about tasks). Code writes the
//! sentence ("You have 4 accounts: “Work”, “Personal”, “Team” and
//! “Lab”."), naming the first few and "and N more"; the model says it,
//! and [`check`] shows a reply only when its every number is one code
//! counted, its every quoted name one of the counted things, and its other
//! words the sentence's own, the question's or plain grammar.
//!
//! The agent loop's `count` tool ([`super::tools::count`]) returns the
//! same [`Count`], and its answer check reads it the same way.

use serde::Deserialize;

use super::check::{NONE_WORDS, Refused, number_word, numbers_in, split_quotes, words};
use super::dto::{BotLang, BotLooked, BotRowInfo, BotRowKind, BotScope, BotState, BotWrittenPart};
use super::lookup::{Found, SHOWN, look_up, tally};
use super::question::{Kinds, Reading, When};
use super::world::World;
use crate::features::ai::kinds::{self, Kind};

/// The most names a count's sentence says before "and N more".
pub const NAMED: usize = 5;

/// What is counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Of {
    /// Accounts.
    Accounts,
    /// Sessions.
    Sessions,
    /// Tasks.
    Tasks,
    /// Sessions and tasks ("how many are waiting on me").
    Records,
    /// The user's Apps.
    Apps,
    /// Projects.
    Projects,
    /// Pools.
    Pools,
    /// Watches (watching and paused).
    Watches,
    /// The user's reminders.
    Reminders,
    /// Moves to another account.
    Moves,
    /// Processes the Processes page shows.
    Processes,
    /// Paired Macs (Fleet).
    Macs,
    /// 0.5.5 J22's follow-up: subagents running now.
    Subagents,
    /// Ports AI sessions' processes listen on.
    Ports,
    /// Apps to sign in.
    Signins,
    /// The notification centre's notifications.
    Notifications,
    /// Monthly caps.
    Caps,
    /// Pull requests agents opened.
    Prs,
}

impl Of {
    /// The registry's kind it counts (none: sessions and tasks together).
    #[must_use]
    pub const fn kind(self) -> Option<Kind> {
        Some(match self {
            Self::Accounts => Kind::Account,
            Self::Sessions => Kind::Session,
            Self::Tasks => Kind::Task,
            Self::Records => return None,
            Self::Apps => Kind::App,
            Self::Projects => Kind::Project,
            Self::Pools => Kind::Pool,
            Self::Watches => Kind::Watch,
            Self::Reminders => Kind::Reminder,
            Self::Moves => Kind::Move,
            Self::Processes => Kind::Process,
            Self::Macs => Kind::Mac,
            Self::Subagents => Kind::Subagent,
            Self::Ports => Kind::Port,
            Self::Signins => Kind::SignIn,
            Self::Notifications => Kind::Notification,
            Self::Caps => Kind::Cap,
            Self::Prs => Kind::Pr,
        })
    }

    /// The count of a registry kind.
    #[must_use]
    pub const fn of_kind(kind: Kind) -> Self {
        match kind {
            Kind::Account => Self::Accounts,
            Kind::Session => Self::Sessions,
            Kind::Task => Self::Tasks,
            Kind::App => Self::Apps,
            Kind::Project => Self::Projects,
            Kind::Pool => Self::Pools,
            Kind::Watch => Self::Watches,
            Kind::Reminder => Self::Reminders,
            Kind::Move => Self::Moves,
            Kind::Process => Self::Processes,
            Kind::Mac => Self::Macs,
            Kind::Subagent => Self::Subagents,
            Kind::Port => Self::Ports,
            Kind::SignIn => Self::Signins,
            Kind::Notification => Self::Notifications,
            Kind::Cap => Self::Caps,
            Kind::Pr => Self::Prs,
        }
    }

    /// Its word, for "Looked at" (`BotLooked::counted`): the registry's
    /// key.
    #[must_use]
    pub fn word(self) -> &'static str {
        self.kind().map_or("records", |kind| kinds::spec(kind).key)
    }

    /// Its words for the step list ("Counted the pull requests"): the
    /// registry's English plural, lower case.
    #[must_use]
    pub fn said(self) -> String {
        self.kind()
            .map_or("records", |kind| kinds::spec(kind).en.1)
            .to_lowercase()
    }

    /// The record kinds it reads through the look-up (none for what is
    /// read from the world's lists).
    #[must_use]
    pub const fn kinds_read(self) -> Option<Kinds> {
        let (sessions, tasks, accounts) = match self {
            Self::Accounts => (false, false, true),
            Self::Sessions => (true, false, false),
            Self::Tasks => (false, true, false),
            Self::Records => (true, true, false),
            Self::Apps
            | Self::Projects
            | Self::Pools
            | Self::Watches
            | Self::Reminders
            | Self::Moves
            | Self::Processes
            | Self::Macs
            | Self::Subagents
            | Self::Ports
            | Self::Signins
            | Self::Notifications
            | Self::Caps
            | Self::Prs => return None,
        };
        Some(Kinds {
            sessions,
            tasks,
            accounts,
            pools: false,
        })
    }
}

/// The state a count asks about, as the question says it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Said {
    /// Any state.
    #[default]
    Any,
    /// Open: working, between turns or waiting (`check::OPEN`).
    Open,
    /// Waiting on the user, by Home's Needs you.
    WaitingOnYou,
    /// Asking the user.
    AsksYou,
    /// Working.
    Working,
    /// Stuck.
    Stuck,
    /// Blocked (as the reader reads "blocked": waiting on someone).
    Blocked,
    /// Failed.
    Failed,
    /// Finished or done.
    Finished,
    /// In review.
    InReview,
    /// Idle.
    Idle,
}

impl Said {
    /// The states it asks about, and whether "needs" is Home's rule.
    fn states(self) -> (Vec<BotState>, bool) {
        use BotState as S;
        match self {
            Self::Any => (Vec::new(), false),
            Self::Open => (super::check::OPEN.to_vec(), false),
            Self::WaitingOnYou => (
                vec![S::AsksYou, S::Stuck, S::Limit, S::Blocked, S::InReview],
                true,
            ),
            Self::AsksYou => (vec![S::AsksYou], false),
            Self::Working => (vec![S::Working], false),
            Self::Stuck => (vec![S::Stuck], false),
            Self::Blocked => (vec![S::AsksYou, S::Stuck, S::Limit, S::Blocked], false),
            Self::Failed => (vec![S::Failed], false),
            Self::Finished => (vec![S::Finished, S::Done], false),
            Self::InReview => (vec![S::InReview], false),
            Self::Idle => (vec![S::Idle], false),
        }
    }

    /// Its words after the noun ("You have 2 sessions open").
    const fn words(self, lang: BotLang) -> &'static str {
        match (self, lang) {
            (Self::Any, _) => "",
            (Self::Open, BotLang::En) => " open",
            (Self::Open, BotLang::De) => " (offen)",
            (Self::WaitingOnYou, BotLang::En) => " waiting on you",
            (Self::WaitingOnYou, BotLang::De) => " (warten auf dich)",
            (Self::AsksYou, BotLang::En) => " asking you",
            (Self::AsksYou, BotLang::De) => " (fragen dich)",
            (Self::Working, BotLang::En) => " working",
            (Self::Working, BotLang::De) => " (laufen)",
            (Self::Stuck, BotLang::En) => " stuck",
            (Self::Stuck, BotLang::De) => " (hängen fest)",
            (Self::Blocked, BotLang::En) => " blocked",
            (Self::Blocked, BotLang::De) => " (blockiert)",
            (Self::Failed, BotLang::En) => " that failed",
            (Self::Failed, BotLang::De) => " (fehlgeschlagen)",
            (Self::Finished, BotLang::En) => " that finished",
            (Self::Finished, BotLang::De) => " (fertig)",
            (Self::InReview, BotLang::En) => " in review",
            (Self::InReview, BotLang::De) => " (in Prüfung)",
            (Self::Idle, BotLang::En) => " idle",
            (Self::Idle, BotLang::De) => " (im Leerlauf)",
        }
    }
}

/// What one count asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    /// What is counted.
    pub of: Of,
    /// In what state.
    pub said: Said,
    /// In what time.
    pub when: When,
    /// The words naming what it is narrowed to ("in shop").
    pub subject: Vec<String>,
    /// The answer's language.
    pub lang: BotLang,
}

/// A count, made by code.
#[derive(Clone, Debug, PartialEq)]
pub struct Count {
    /// What it asked.
    pub ask: Ask,
    /// How many, over every record.
    pub total: u32,
    /// Sessions and tasks apart, for [`Of::Records`] (each kind with any).
    pub by_kind: Vec<(BotRowKind, u32)>,
    /// The rows given to cite, the first [`SHOWN`] (none for what has no
    /// row of its own: watches, reminders, moves, processes, Macs).
    pub rows: Vec<BotRowInfo>,
    /// The names the sentence says, the first [`NAMED`].
    pub named: Vec<String>,
    /// The rows the sentence names, 1-based into `rows`.
    pub cites: Vec<u32>,
    /// The chip it was asked within.
    pub scope: Option<BotScope>,
    /// The sentence code wrote.
    pub sentence: String,
}

/// How many beyond the names said.
fn more(count: &Count) -> u32 {
    count
        .total
        .saturating_sub(u32::try_from(count.named.len()).unwrap_or(u32::MAX))
}

impl Count {
    /// The look-up's result for the turn: its rows, total, tallies and
    /// "Looked at" (what was counted, never an age).
    #[must_use]
    pub fn found(&self) -> Found {
        Found {
            rows: self.rows.clone(),
            total: self.total,
            tallies: tally(&self.rows.iter().collect::<Vec<_>>()),
            unknown: None,
            shortcut: None,
            looked: BotLooked {
                reach: "counted".to_owned(),
                scope: self.scope.clone(),
                memories: 0,
                run: None,
                steps: None,
                records: None,
                counted: Some(self.ask.of.word().to_owned()),
            },
        }
    }

    /// What the model is told: the sentence to say, and how to cite it.
    #[must_use]
    pub fn note(&self) -> String {
        let cite = if self.cites.is_empty() {
            "citing no record"
        } else {
            "citing the records it names by their numbers"
        };
        format!(
            "AI Juggler counted this by code, over every record: \u{201c}{}\u{201d} Say exactly that sentence, {cite}, with each name in quotation marks as written. Never change the number.",
            self.sentence
        )
    }
}

/// The question's state, by its own words (the first one it says).
fn said_of(words: &[String], reading: &Reading) -> Said {
    let has = |any: &[&str]| words.iter().any(|w| any.contains(&w.as_str()));
    if has(&["open", "offen", "offene", "offenen"]) {
        Said::Open
    } else if has(&[
        "waiting", "waits", "wait", "needs", "need", "braucht", "brauchen", "wartet", "warten",
    ]) {
        Said::WaitingOnYou
    } else if has(&["ask", "asks", "asking", "fragt", "fragen"]) {
        Said::AsksYou
    } else if has(&["stuck", "hung", "hängt", "hängen", "festgefahren"]) {
        Said::Stuck
    } else if has(&["blocked", "blockiert"]) {
        Said::Blocked
    } else if reading.states == [BotState::Failed] {
        Said::Failed
    } else if reading.states == [BotState::Finished, BotState::Done] {
        Said::Finished
    } else if reading.states == [BotState::Working] {
        Said::Working
    } else if reading.states == [BotState::InReview] {
        Said::InReview
    } else if reading.states == [BotState::Idle] {
        Said::Idle
    } else {
        Said::Any
    }
}

/// What the question counts, by the kind it names (the one kind
/// registry: [`kinds::asked`]); sessions and tasks together, or neither
/// with a state ("how many are waiting on me"), are what Home's Needs you
/// reads.
fn of_words(words: &[String], reading: &Reading) -> Option<Of> {
    let has = |any: &[&str]| words.iter().any(|w| any.contains(&w.as_str()));
    // A count of something no record is ("how many tokens did I use").
    if has(&[
        "token",
        "tokens",
        "message",
        "messages",
        "turn",
        "turns",
        "file",
        "files",
        "line",
        "lines",
        "hour",
        "hours",
        "minute",
        "minutes",
        "percent",
        "commit",
        "commits",
        "time",
        "times",
        "words",
        "nachrichten",
        "dateien",
        "stunden",
        "minuten",
        "prozent",
    ]) {
        return None;
    }
    let asked = kinds::asked(words);
    match asked.as_slice() {
        [] if !reading.states.is_empty() || reading.needs => Some(Of::Records),
        [one] => Some(Of::of_kind(*one)),
        [a, b] if [*a, *b].contains(&Kind::Session) && [*a, *b].contains(&Kind::Task) => {
            Some(Of::Records)
        }
        _ => None,
    }
}

/// The words a count reads itself, never a name to match.
const COUNT_WORDS: &[&str] = &[
    "total",
    "totals",
    "count",
    "number",
    "altogether",
    "overall",
    "exist",
    "open",
    "offen",
    "offene",
    "offenen",
    "insgesamt",
    "anzahl",
    "gesamt",
    "viele",
    "wieviele",
    "project",
    "projects",
    "projekt",
    "projekte",
    "projekten",
    "pool",
    "pools",
    "app",
    "apps",
    "watch",
    "watches",
    "reminder",
    "reminders",
    "move",
    "moves",
    "process",
    "processes",
    "mac",
    "macs",
    "machine",
    "machines",
    "fleet",
    "paired",
    "connected",
    "subagent",
    "subagents",
    "port",
    "ports",
    "signin",
    "signins",
    "login",
    "logins",
    "notification",
    "notifications",
    "cap",
    "caps",
    "budget",
    "budgets",
    "pr",
    "prs",
    "pullrequest",
    "pullrequests",
    "added",
    "there",
    "thing",
    "things",
    "records",
    "items",
    "habe",
    "hast",
    "gibt",
    "waiting",
    "waits",
    "wait",
    "wartet",
    "warten",
];

/// The count a how-many question asks, when it is one code can count
/// (`None`: the question's other routes answer it).
#[must_use]
pub fn ask_of(question: &str, reading: &Reading) -> Option<Ask> {
    if !reading.count || reading.usage.is_some() || reading.unknown.is_some() {
        return None;
    }
    // J22's follow-up: "how many unread notifications", "how many
    // processes are left behind": an area's figures answer it, not a count.
    if super::status::area_of(question).is_some() || super::agent::asked::about_models(question) {
        return None;
    }
    let words = words(question);
    let of = of_words(&words, reading)?;
    Some(Ask {
        of,
        said: said_of(&words, reading),
        when: reading.when,
        subject: reading
            .subject
            .iter()
            .filter(|w| !COUNT_WORDS.contains(&w.as_str()))
            .cloned()
            .collect(),
        lang: reading.lang,
    })
}

/// The things counted from a list (Apps, projects, pools, and the rest
/// read from their own pages: [`World::listed`]): their names sorted (none
/// where only a number is kept); `None` when the ask narrows what such a
/// list can't.
fn listed(
    ask: &Ask,
    world: &World,
    scope: Option<&BotScope>,
) -> Option<(Vec<String>, Vec<BotRowInfo>, u32)> {
    // Processes are counted as running ("how many processes are running").
    let said = ask.said == Said::Any || (ask.of == Of::Processes && ask.said == Said::Working);
    // Projects and pools are records with names a question may narrow by;
    // the rest are counted whole.
    let narrowed = !ask.subject.is_empty() && matches!(ask.of, Of::Projects | Of::Pools);
    if !said || ask.when != When::Any || narrowed || scope.is_some() {
        return None;
    }
    let mut names: Vec<String>;
    let rows: Vec<BotRowInfo>;
    let total;
    match ask.of {
        Of::Projects => {
            // 0.5.5 J22: each project a row an answer cites and links.
            let mut projects: Vec<BotRowInfo> = world
                .projects
                .iter()
                .map(|n| super::world::empty_row(BotRowKind::Project, n.id.clone(), n.name.clone()))
                .collect();
            projects.sort_by_key(|p| p.title.to_lowercase());
            total = projects.len();
            names = projects.iter().map(|p| p.title.clone()).collect();
            rows = projects.into_iter().take(SHOWN).collect();
        }
        Of::Pools => {
            let mut pools = world.pools.clone();
            pools.sort_by_key(|p| p.title.to_lowercase());
            total = pools.len();
            names = pools.iter().map(|p| p.title.clone()).collect();
            rows = pools.into_iter().take(SHOWN).collect();
        }
        _ => {
            let listed = world.listed.as_ref().filter(|l| l.of == ask.of)?;
            total = usize::try_from(listed.total).unwrap_or(usize::MAX);
            names = listed.names.clone();
            rows = listed.rows.iter().take(SHOWN).cloned().collect();
        }
    }
    names.retain(|n| !n.trim().is_empty());
    Some((names, rows, u32::try_from(total).unwrap_or(u32::MAX)))
}

/// Counts what `ask` asks over `world`, within `scope`; `None` when its
/// words name nothing the records hold (the question's other routes say
/// so).
#[must_use]
pub fn count(ask: &Ask, world: &World, scope: Option<&BotScope>) -> Option<Count> {
    // 0.5.5 (the capability matrix, tightened): a state asked of a kind
    // that holds no states ("Is any app stuck right now?") is answered with
    // that: none is, and AI Juggler doesn't record it for that kind.
    // The capability matrix's last misses: processes are stuck or left
    // behind, in the Processes page's own words, with the count.
    if ask.of == Of::Processes && ask.said == Said::Stuck {
        let every = Ask {
            said: Said::Any,
            ..ask.clone()
        };
        let mut all = counted(&every, world, scope)?;
        let stuck = world
            .listed
            .as_ref()
            .filter(|l| l.of == Of::Processes)?
            .stuck;
        all.ask = ask.clone();
        all.named.clear();
        all.cites.clear();
        all.sentence = stuck_sentence(all.total, stuck, ask.lang);
        return Some(all);
    }
    let stateless = matches!(
        ask.of,
        Of::Accounts
            | Of::Apps
            | Of::Projects
            | Of::Watches
            | Of::Reminders
            | Of::Moves
            | Of::Macs
            | Of::Subagents
            | Of::Ports
            | Of::Signins
            | Of::Notifications
            | Of::Caps
            | Of::Prs
    ) || (ask.of == Of::Processes && !matches!(ask.said, Said::Working));
    if stateless && ask.said != Said::Any {
        let every = Ask {
            said: Said::Any,
            ..ask.clone()
        };
        let mut all = counted(&every, world, scope)?;
        all.ask = ask.clone();
        all.named.clear();
        all.cites.clear();
        all.sentence = no_state_sentence(&all);
        return Some(all);
    }
    counted(ask, world, scope)
}

/// "None of your 4 Apps is stuck: AI Juggler doesn't record that for
/// Apps.", code's words for a state a kind doesn't hold.
fn no_state_sentence(count: &Count) -> String {
    let lang = count.ask.lang;
    let many = noun(count.ask.of, None, 2, lang);
    let state = count
        .ask
        .said
        .words(lang)
        .trim()
        .trim_start_matches("that ")
        .trim_matches(|c| c == '(' || c == ')');
    match lang {
        BotLang::En if count.total == 0 => format!("You have no {many}."),
        BotLang::En => format!(
            "None of your {} {} is {state}: AI Juggler doesn't record that for {many}.",
            count.total,
            noun(count.ask.of, None, count.total, lang)
        ),
        BotLang::De if count.total == 0 => format!("Du hast keine {many}."),
        BotLang::De => format!(
            "Keine deiner {} {} {state}: AI Juggler erfasst das für {many} nicht.",
            count.total,
            noun(count.ask.of, None, count.total, lang)
        ),
    }
    .replace("  ", " ")
}

/// "None of your 12 processes is stuck or left behind.", code's words for
/// the Processes page's to-clean count.
fn stuck_sentence(total: u32, stuck: u32, lang: BotLang) -> String {
    let many = |n: u32| if n == 1 { "process" } else { "processes" };
    let viele = |n: u32| if n == 1 { "Prozess" } else { "Prozesse" };
    match (lang, total, stuck) {
        (BotLang::En, 0, _) => "No process is running, so none is stuck or left behind.".to_owned(),
        (BotLang::En, _, 0) => format!(
            "None of your {total} {} is stuck or left behind.",
            many(total)
        ),
        (BotLang::En, _, _) => format!(
            "{stuck} of your {total} {} {} stuck or left behind: the Processes page offers to clean them up.",
            many(total),
            if stuck == 1 { "is" } else { "are" }
        ),
        (BotLang::De, 0, _) => {
            "Es läuft kein Prozess, also hängt keiner fest und keiner ist zurückgeblieben."
                .to_owned()
        }
        (BotLang::De, _, 0) => format!(
            "Keiner deiner {total} {} hängt fest oder ist zurückgeblieben.",
            viele(total)
        ),
        (BotLang::De, _, _) => format!(
            "{stuck} deiner {total} {} hängen fest oder sind zurückgeblieben: die Prozesse-Seite bietet an, sie aufzuräumen.",
            viele(total)
        ),
    }
}

/// [`count`] for a state the kind holds, or none asked.
fn counted(ask: &Ask, world: &World, scope: Option<&BotScope>) -> Option<Count> {
    let (names, rows, total, by_kind) = if let Some(kinds) = ask.of.kinds_read() {
        let (states, needs) = ask.said.states();
        if ask.of == Of::Accounts && ask.said != Said::Any {
            return None;
        }
        let reading = Reading {
            lang: ask.lang,
            states,
            needs,
            kinds,
            when: ask.when,
            subject: ask.subject.clone(),
            work: true,
            count: true,
            ..Reading::default()
        };
        let found = look_up(&reading, world, scope);
        let held = |row: &BotRowInfo| match row.kind {
            BotRowKind::Session => kinds.sessions,
            BotRowKind::Task => kinds.tasks,
            BotRowKind::Account => kinds.accounts,
            _ => false,
        };
        if found.unknown.is_some() || !found.rows.iter().all(held) {
            return None;
        }
        let by_kind: Vec<(BotRowKind, u32)> = [BotRowKind::Session, BotRowKind::Task]
            .into_iter()
            .filter(|_| ask.of == Of::Records)
            .map(|kind| {
                let n = found
                    .tallies
                    .iter()
                    .filter(|t| t.kind == kind)
                    .map(|t| t.n)
                    .sum::<u32>();
                (kind, n)
            })
            .filter(|(_, n)| *n > 0)
            .collect();
        let names = found
            .rows
            .iter()
            .filter(|r| !r.name_hidden && !r.title.trim().is_empty())
            .map(|r| r.title.clone())
            .collect();
        (names, found.rows, found.total, by_kind)
    } else {
        let (names, rows, total) = listed(ask, world, scope)?;
        (names, rows, total, Vec::new())
    };
    let said: Vec<String> = names.into_iter().take(NAMED).collect();
    let cites = rows
        .iter()
        .zip(1_u32..)
        .filter(|(row, _)| said.contains(&row.title))
        .map(|(_, n)| n)
        .collect();
    let mut count = Count {
        ask: ask.clone(),
        total,
        by_kind,
        rows,
        named: said,
        cites,
        scope: scope.cloned(),
        sentence: String::new(),
    };
    count.sentence = sentence(&count);
    Some(count)
}

/// The noun for `n` of `of` (of `kind`'s, for sessions and tasks apart),
/// the registry's.
fn noun(of: Of, kind: Option<BotRowKind>, n: u32, lang: BotLang) -> &'static str {
    let named = match kind {
        Some(BotRowKind::Session) => Some(Kind::Session),
        Some(BotRowKind::Task) => Some(Kind::Task),
        _ => of.kind(),
    };
    match (named, lang) {
        (Some(kind), _) => kinds::spec(kind).noun(n, lang),
        (None, BotLang::En) => "sessions or tasks",
        (None, BotLang::De) => "Sitzungen oder Aufgaben",
    }
}

/// "“a”, “b” and “c”", or "“a”, …, “e” and 3 more".
fn list(named: &[String], more: u32, lang: BotLang) -> String {
    let and = match lang {
        BotLang::En => "and",
        BotLang::De => "und",
    };
    // Nothing named (a count kept only as a number): no list at all.
    if named.is_empty() {
        return String::new();
    }
    let mut items: Vec<String> = named
        .iter()
        .map(|n| format!("\u{201c}{n}\u{201d}"))
        .collect();
    if more > 0 {
        items.push(match lang {
            BotLang::En => format!("{more} more"),
            BotLang::De => format!("{more} weitere"),
        });
    }
    match items.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} {and} {last}", rest.join(", ")),
    }
}

/// The sentence code writes for `count`.
fn sentence(count: &Count) -> String {
    let ask = &count.ask;
    let lang = ask.lang;
    let when = match (ask.when, lang) {
        (When::Any, _) => "",
        (When::Today, BotLang::En) => " today",
        (When::Yesterday, BotLang::En) => " yesterday",
        (When::ThisWeek, BotLang::En) => " this week",
        (When::Today, BotLang::De) => " heute",
        (When::Yesterday, BotLang::De) => " gestern",
        (When::ThisWeek, BotLang::De) => " diese Woche",
    };
    let within = count
        .scope
        .as_ref()
        .map(|s| format!(" in \u{201c}{}\u{201d}", s.name))
        .unwrap_or_default();
    // A kind at work in its own words ("processes running"), the
    // registry's.
    let state = match (ask.said, ask.of.kind()) {
        (Said::Working, Some(kind)) => {
            let working = kinds::spec(kind).working;
            match lang {
                BotLang::En => format!(" {}", working.0),
                BotLang::De => format!(" ({})", working.1),
            }
        }
        _ => ask.said.words(lang).to_owned(),
    };
    let tail = format!("{state}{when}{within}");
    let (have, none) = match lang {
        BotLang::En => ("You have", "You have no"),
        BotLang::De => ("Du hast", "Du hast keine"),
    };
    if count.total == 0 {
        return format!("{none} {}{tail}.", noun(ask.of, None, 0, lang));
    }
    let counted = match count.by_kind.as_slice() {
        [(a, n), (b, m)] => {
            let and = if lang == BotLang::De { "und" } else { "and" };
            format!(
                "{n} {} {and} {m} {}",
                noun(ask.of, Some(*a), *n, lang),
                noun(ask.of, Some(*b), *m, lang)
            )
        }
        [(kind, n)] => format!("{n} {}", noun(ask.of, Some(*kind), *n, lang)),
        _ => format!("{} {}", count.total, noun(ask.of, None, count.total, lang)),
    };
    let names = list(&count.named, more(count), lang);
    if names.is_empty() {
        format!("{have} {counted}{tail}.")
    } else {
        format!("{have} {counted}{tail}: {names}.")
    }
}

/// Plain words a reply saying a count may add to the sentence's own.
const GRAMMAR: &[&str] = &[
    "you",
    "your",
    "have",
    "has",
    "there",
    "are",
    "is",
    "in",
    "total",
    "of",
    "them",
    "these",
    "those",
    "they",
    "and",
    "a",
    "an",
    "the",
    "all",
    "right",
    "now",
    "currently",
    "altogether",
    "overall",
    "which",
    "with",
    "namely",
    "including",
    "at",
    "moment",
    "so",
    "far",
    "here",
    "more",
    "other",
    "others",
    "du",
    "hast",
    "es",
    "gibt",
    "sind",
    "ist",
    "insgesamt",
    "und",
    "weitere",
    "davon",
    "deine",
    "dein",
    "gerade",
    "jetzt",
    "zurzeit",
    "nämlich",
    "im",
    "ganzen",
];

/// The numbers a reply may say: the total, sessions and tasks apart, how
/// many more than the `named` it quotes (only beside "more" and names),
/// and the question's own.
fn allowed(count: &Count, says_more: bool, named: usize, question: &str) -> Vec<u64> {
    let mut out = vec![u64::from(count.total)];
    out.extend(count.by_kind.iter().map(|(_, n)| u64::from(*n)));
    if says_more && named > 0 {
        out.push(u64::from(count.total).saturating_sub(u64::try_from(named).unwrap_or(u64::MAX)));
    }
    out.extend(numbers_in(question));
    // A sentence that names nothing states only code's own figures ("7 of
    // your 12 processes are stuck or left behind"): saying them is never
    // a made-up number. (One that names things says "and 7 more", which a
    // reply may say only with the names.)
    if count.named.is_empty() {
        out.extend(numbers_in(&count.sentence));
    }
    out
}

/// Whether a reply that passed [`check`] still means code's sentence: it
/// says the kind as code named it ("Apps to sign in", not "sign-ins";
/// "running subagents", not "subagents"), singular or plural, whenever
/// code's sentence does.
#[must_use]
pub fn keeps_meaning(parts: &[BotWrittenPart], count: &Count) -> bool {
    let Some(kind) = count.ask.of.kind() else {
        return true;
    };
    let spec = kinds::spec(kind);
    let (one, many) = match count.ask.lang {
        BotLang::De => spec.de,
        BotLang::En => spec.en,
    };
    let code = count.sentence.to_lowercase();
    let nouns: Vec<String> = [one, many]
        .iter()
        .map(|n| n.to_lowercase())
        .filter(|n| code.contains(n.as_str()))
        .collect();
    let said = parts
        .iter()
        .map(|p| p.text.to_lowercase())
        .collect::<Vec<_>>()
        .join(" ");
    // J22's follow-up (the third gate's read): "None of your 2 running
    // subagents is stuck" without code's "AI Juggler doesn't record that"
    // states a fact Bot doesn't hold.
    let unrecorded = [("doesn't record", "record"), ("erfasst das", "erfasst")]
        .iter()
        .all(|(code_says, reply_says)| !code.contains(code_says) || said.contains(reply_says));
    unrecorded && (nouns.is_empty() || nouns.iter().any(|n| said.contains(n.as_str())))
}

/// Checks a reply to a count: every number one code counted, every quoted
/// name a counted thing's, every other word the sentence's own, the
/// question's or plain grammar, each cite a row given, and the total said
/// (or "no" when there are none). The parts with their cite marks taken
/// out, as shown.
///
/// # Errors
///
/// The first rule it breaks.
pub fn check(
    parts: &[BotWrittenPart],
    count: &Count,
    question: &str,
    removed: &[String],
) -> Result<Vec<BotWrittenPart>, Refused> {
    if parts.is_empty() || parts.len() > 3 {
        return Err(Refused::Shape);
    }
    let own: Vec<String> = words(&split_quotes(&count.sentence).1);
    let question_words = words(question);
    let names: Vec<String> = count
        .named
        .iter()
        .chain(count.rows.iter().map(|r| &r.title))
        .map(|n| n.trim().to_lowercase())
        .collect();
    let mut said: Vec<u64> = Vec::new();
    let mut says_none = false;
    let mut out = Vec::new();
    for part in parts {
        let text = super::written::cite_marks_out(&part.text, &part.cites);
        if text.trim().is_empty() || !super::general::plain(&text, removed) {
            return Err(Refused::Shape);
        }
        if let Some(&bad) = part
            .cites
            .iter()
            .find(|&&c| c == 0 || c as usize > count.rows.len())
        {
            return Err(Refused::UnknownCite(bad));
        }
        let (quoted, rest) = split_quotes(&text);
        for name in &quoted {
            let name = name.trim().to_lowercase();
            if !names.contains(&name) {
                return Err(Refused::Name(name));
            }
        }
        let sentence = words(&rest);
        // 0.5.5 J21: only the kind counted ("You have no pools." is no
        // answer from a count of tasks, though the question says "pools").
        let counted_kinds: Vec<Kind> = count
            .ask
            .of
            .kind()
            .map_or_else(|| vec![Kind::Session, Kind::Task], |k| vec![k]);
        if !kinds::speaks_only_of(&sentence, &counted_kinds) {
            return Err(Refused::Kind("unasked".to_owned()));
        }
        let says_more = sentence
            .iter()
            .any(|w| matches!(w.as_str(), "more" | "other" | "others" | "weitere"));
        let numbers = allowed(count, says_more, quoted.len(), question);
        for n in numbers_in(&rest) {
            if !numbers.contains(&n) {
                return Err(Refused::Number(n.to_string()));
            }
            said.push(n);
        }
        for word in &sentence {
            if let Some(n) = number_word(word) {
                if !numbers.contains(&n) {
                    return Err(Refused::Number(n.to_string()));
                }
                said.push(n);
                continue;
            }
            if word.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            if NONE_WORDS.contains(&word.as_str()) {
                says_none = true;
            }
            if !(own.contains(word)
                || question_words.contains(word)
                || GRAMMAR.contains(&word.as_str()))
            {
                return Err(Refused::Name(word.clone()));
            }
        }
        out.push(BotWrittenPart {
            text,
            cites: part.cites.clone(),
        });
    }
    let total = u64::from(count.total);
    let stated = if total == 0 {
        says_none || said.contains(&0)
    } else {
        said.contains(&total)
            || (count.by_kind.len() > 1
                && count
                    .by_kind
                    .iter()
                    .all(|(_, n)| said.contains(&u64::from(*n))))
    };
    if !stated {
        return Err(Refused::Number(total.to_string()));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "count_tests.rs"]
mod tests;
