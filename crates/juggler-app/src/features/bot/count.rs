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

    /// What "whether they are …" says of it: English (its "be", or none
    /// for a past tense, and the words), and German's plural clause end.
    const fn whether(self) -> ((&'static str, &'static str), &'static str) {
        match self {
            Self::Any => (("", ""), ""),
            Self::Open => (("be", "open"), "offen sind"),
            Self::WaitingOnYou => (("be", "waiting on you"), "auf dich warten"),
            Self::AsksYou => (("be", "asking you"), "dich fragen"),
            Self::Working => (("be", "working"), "laufen"),
            Self::Stuck => (("be", "stuck"), "festhängen"),
            Self::Blocked => (("be", "blocked"), "blockiert sind"),
            Self::Failed => (("", "failed"), "fehlgeschlagen sind"),
            Self::Finished => (("", "finished"), "fertig sind"),
            Self::InReview => (("be", "in review"), "in Prüfung sind"),
            Self::Idle => (("be", "idle"), "im Leerlauf sind"),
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

impl Ask {
    /// `of` in state `said`, at any time, about everything, in `lang`
    /// (as the `count` tool asks it: the model names the kind and state).
    #[must_use]
    pub const fn any_time(of: Of, said: Said, lang: BotLang) -> Self {
        Self {
            of,
            said,
            when: When::Any,
            subject: Vec::new(),
            lang,
        }
    }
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
    /// 0.5.6: of `total`, how many its screen doesn't list (empty project
    /// pools AI Juggler keeps): said apart, never hidden.
    pub unlisted: u32,
    /// 0.5.6 (north star §6, the real-install check): for every kind
    /// whose records say why their screen leaves them out (an empty
    /// project pool, an archived session), how many of `total` its screen
    /// lists: an answer saying `total` alone is sent back (`split_of`).
    pub split: Option<Split>,
    /// 0.5.7 (class C): a whole count of pools said by who made them:
    /// the user's, AI Juggler's project pools on Pools, and the empty ones
    /// Pools doesn't list yet (each with its names).
    pub pools: Option<PoolSplit>,
    /// The sentence code wrote.
    pub sentence: String,
}

/// A whole count of pools by who made them and whether Pools lists them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PoolSplit {
    /// The pools the user made.
    pub made: Vec<String>,
    /// AI Juggler's project pools that Pools lists (a session joined).
    pub kept: Vec<String>,
    /// AI Juggler's empty pools that Pools lists once a session joins.
    pub hidden: Vec<String>,
}

impl PoolSplit {
    /// The parts' sizes: made, kept on Pools, empty and not listed.
    #[must_use]
    pub fn sizes(&self) -> [u32; 3] {
        [&self.made, &self.kept, &self.hidden]
            .map(|names| u32::try_from(names.len()).unwrap_or(u32::MAX))
    }
}

/// How many of a count its screen lists, and why the rest aren't.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Split {
    /// How many its screen lists.
    pub listed: u32,
    /// Why the rest aren't listed, as Bot says it (the first one's).
    pub why: String,
}

/// The listed/hidden split of a whole count (any state, no chip, no
/// subject) of a kind with rows of its own: how many of `total` its
/// screen lists, and why the first left out is, when `total` counted
/// every row of the kind and some say why their screen leaves them out.
fn split_of(ask: &Ask, world: &World, scope: Option<&BotScope>, total: u32) -> Option<Split> {
    if ask.said != Said::Any || ask.when != When::Any || scope.is_some() || !ask.subject.is_empty()
    {
        return None;
    }
    let rows = match ask.of {
        Of::Pools => &world.pools,
        Of::Sessions => &world.sessions,
        Of::Tasks => &world.tasks,
        _ => return None,
    };
    let why = rows.iter().find_map(|r| r.unlisted.clone())?;
    let hidden = rows.iter().filter(|r| r.unlisted.is_some()).count();
    (usize::try_from(total).ok()? == rows.len()).then(|| Split {
        listed: u32::try_from(rows.len() - hidden).unwrap_or(0),
        why,
    })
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
            // 0.5.6: the pools the screen lists first (the user's, and the
            // projects' pools in use), then the empty ones AI Juggler keeps.
            let mut pools = world.pools.clone();
            pools.sort_by_key(|p| (p.unlisted.is_some(), p.title.to_lowercase()));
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
        let listed = world.listed.as_ref().filter(|l| l.of == Of::Processes)?;
        all.ask = ask.clone();
        all.named.clear();
        all.cites.clear();
        // The ones to clean up, by their state (`world::listed` names each
        // "program · state").
        all.named = listed
            .names
            .iter()
            .filter(|n| n.ends_with(" \u{b7} left behind") || n.ends_with(" \u{b7} didn't stop"))
            .cloned()
            .collect();
        all.sentence = stuck_sentence(
            all.total,
            (listed.stuck, listed.left_behind, listed.didnt_stop),
            &all.named,
            ask.lang,
        );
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
        // J22's follow-up: what such a kind does hold is said instead
        // (a cap's use, a port's session, a pull request's state, an App
        // waiting on its sign-in): their names carry it.
        if !matches!(ask.of, Of::Caps | Of::Ports | Of::Prs | Of::Signins) {
            all.named.clear();
        }
        all.cites.clear();
        all.sentence = no_state_sentence(&all);
        return Some(all);
    }
    counted(ask, world, scope)
}

/// Code's words for a state a kind doesn't hold (J22's follow-up: never
/// "None of your 2 caps is stuck" beside "doesn't record that", which
/// contradicts itself): "AI Juggler doesn't record whether your 4 Apps
/// are stuck.", then what the kind does hold, where its names carry it
/// ("Your 2: “Work · near its cap” and …").
fn no_state_sentence(count: &Count) -> String {
    let lang = count.ask.lang;
    let n = count.total;
    let many = noun(count.ask.of, None, 2, lang);
    let these = noun(count.ask.of, None, n, lang);
    if n == 0 {
        return match lang {
            BotLang::En => format!("You have no {many}."),
            BotLang::De => format!("Du hast keine {many}."),
        };
    }
    let (en, de) = count.ask.said.whether();
    if let Some(held) = state_in_names(count, en.1) {
        return held;
    }
    let head = match lang {
        BotLang::En => {
            let (be, pred) = en;
            let be = match be {
                "" => "",
                _ if n == 1 => "is ",
                _ => "are ",
            };
            format!("AI Juggler doesn't record whether your {n} {these} {be}{pred}.")
        }
        BotLang::De => format!("AI Juggler erfasst für {many} nicht, ob sie {de}. Du hast {n}."),
    };
    let names = list_of(&count.named, more(count), lang);
    if names.is_empty() {
        return head;
    }
    let tail = match (count.ask.of, lang) {
        (Of::Signins, BotLang::En) => format!(
            " {names} {} a sign-in.",
            if count.named.len() == 1 {
                "needs"
            } else {
                "need"
            }
        ),
        (Of::Signins, BotLang::De) => format!(" {names} wartet auf die Anmeldung."),
        (_, BotLang::En) => format!(" Your {n}: {names}."),
        (_, BotLang::De) => format!(" Deine {n}: {names}."),
    };
    format!("{head}{tail}")
}

/// 0.5.10 (run 9, 93 and 160: "AI Juggler doesn't record whether your 3
/// pull requests are open" beside “web-app PR 12 · open”): a kind whose
/// names carry their state (a pull request's " · open") holds the state
/// asked when a name is marked with it; with every name known, the count
/// said is theirs: "1 of your 3 pull requests is open: “web-app PR 12 ·
/// open”."
fn state_in_names(count: &Count, state: &str) -> Option<String> {
    let state = state.split_whitespace().next()?;
    let marked = |name: &&String| {
        name.rsplit_once(" \u{b7} ")
            .and_then(|(_, mark)| mark.split_whitespace().next())
            .is_some_and(|first| first.eq_ignore_ascii_case(state))
    };
    let held: Vec<String> = count.named.iter().filter(marked).cloned().collect();
    if held.is_empty() || more(count) > 0 {
        return None;
    }
    let lang = count.ask.lang;
    let n = count.total;
    let these = noun(count.ask.of, None, n, lang);
    let names = list_of(&held, 0, lang);
    let k = held.len();
    Some(match lang {
        BotLang::En => format!(
            "{k} of your {n} {these} {} {state}: {names}.",
            if k == 1 { "is" } else { "are" }
        ),
        BotLang::De => format!(
            "{k} von deinen {n} {these}{}: {names}.",
            count.ask.said.words(BotLang::De)
        ),
    })
}

/// Code's words for "is any process stuck" (J22's follow-up: the
/// Processes page marks none stuck; what it counts is what to clean up,
/// left behind or didn't stop, each said apart):
/// "AI Juggler doesn't mark processes stuck. 7 of your 12 processes need
/// cleaning up: 6 left behind and 1 that didn't stop. The Processes page
/// offers to clean them up."
fn stuck_sentence(
    total: u32,
    (to_clean, left, didnt): (u32, u32, u32),
    named: &[String],
    lang: BotLang,
) -> String {
    let many = |n: u32| if n == 1 { "process" } else { "processes" };
    let viele = |n: u32| if n == 1 { "Prozess" } else { "Prozesse" };
    let parts = |en: bool| -> String {
        let mut out = Vec::new();
        if left > 0 {
            out.push(if en {
                format!("{left} left behind")
            } else {
                format!("{left} zurückgeblieben")
            });
        }
        if didnt > 0 {
            out.push(match (en, didnt) {
                (true, 1) => "1 that didn't stop".to_owned(),
                (true, n) => format!("{n} that didn't stop"),
                (false, 1) => "1 nicht beendet".to_owned(),
                (false, n) => format!("{n} nicht beendet"),
            });
        }
        let other = to_clean.saturating_sub(left + didnt);
        if other > 0 && !out.is_empty() {
            out.push(if en {
                format!("{other} more")
            } else {
                format!("{other} weitere")
            });
        }
        let and = if en { " and " } else { " und " };
        match out.split_last() {
            None => String::new(),
            Some((last, [])) => format!(": {last}"),
            Some((last, rest)) => format!(": {}{and}{last}", rest.join(", ")),
        }
    };
    // Which they are: "They are “node · left behind” and …".
    let which = |en: bool| -> String {
        let shown = u32::try_from(named.len()).unwrap_or(u32::MAX);
        let quoted = list_of(named, to_clean.saturating_sub(shown), lang);
        match (quoted.is_empty(), en, to_clean) {
            (true, _, _) => String::new(),
            (false, true, 1) => format!(" It is {quoted}."),
            (false, true, _) => format!(" They are {quoted}."),
            (false, false, 1) => format!(" Es ist {quoted}."),
            (false, false, _) => format!(" Es sind {quoted}."),
        }
    };
    match (lang, total, to_clean) {
        (BotLang::En, 0, _) => "No process is running, so none needs cleaning up.".to_owned(),
        (BotLang::En, _, 0) => format!(
            "AI Juggler doesn't mark processes stuck, and none of your {total} {} needs cleaning up.",
            many(total)
        ),
        (BotLang::En, _, _) => format!(
            "AI Juggler doesn't mark processes stuck. {to_clean} of your {total} {} {} cleaning up{}.{} The Processes page offers to clean them up.",
            many(total),
            if to_clean == 1 { "needs" } else { "need" },
            parts(true),
            which(true)
        ),
        (BotLang::De, 0, _) => "Es läuft kein Prozess, also ist nichts aufzuräumen.".to_owned(),
        (BotLang::De, _, 0) => format!(
            "AI Juggler markiert Prozesse nicht als festhängend, und keiner deiner {total} {} ist aufzuräumen.",
            viele(total)
        ),
        (BotLang::De, _, _) => format!(
            "AI Juggler markiert Prozesse nicht als festhängend. {to_clean} deiner {total} {} sind aufzuräumen{}.{} Die Prozesse-Seite bietet an, sie aufzuräumen.",
            viele(total),
            parts(false),
            which(false)
        ),
    }
}

/// 0.5.7 (must 7, "How many accounts": "each marked"): the named list
/// with each Account that can't run for its sign-in marked after its name
/// ("“Alder” (signed out)"), so the mark is the sentence's own words.
fn marked(names: String, count: &Count) -> String {
    count
        .rows
        .iter()
        .filter_map(|row| Some((row.title.as_str(), row.sign_in.as_deref()?)))
        .filter(|(title, _)| count.named.iter().any(|n| n == title))
        .fold(names, |names, (title, mark)| {
            let quoted = format!("\u{201c}{title}\u{201d}");
            names.replacen(&quoted, &format!("{quoted} ({mark})"), 1)
        })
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
        // 0.5.6: every task, those beyond the newest read included.
        let every = ask.of == Of::Tasks
            && ask.said == Said::Any
            && ask.when == When::Any
            && ask.subject.is_empty()
            && scope.is_none();
        let total = if every {
            found.total + world.tasks_beyond
        } else {
            found.total
        };
        (names, found.rows, total, by_kind)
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
        unlisted: 0,
        split: split_of(ask, world, scope, total),
        pools: None,
        sentence: String::new(),
    };
    if ask.of == Of::Pools && ask.said == Said::Any && scope.is_none() && ask.subject.is_empty() {
        count.unlisted = u32::try_from(world.pools.iter().filter(|p| p.unlisted.is_some()).count())
            .unwrap_or(u32::MAX);
        split_pools(&mut count, world);
    }
    count.sentence = sentence(&count);
    Some(count)
}

/// 0.5.7 (class C, must-pass 4): a whole count of pools said by who made
/// them, named and cited as the sentence says them.
fn split_pools(count: &mut Count, world: &World) {
    // 0.5.7 (class C, must-pass 4): who made each pool, said apart
    // whenever AI Juggler made any ("1 made (Release 3.2) and 4
    // automatic project pools"), never one bare total.
    let mut sorted = world.pools.clone();
    sorted.sort_by_key(|p| p.title.to_lowercase());
    let names = |keep: &dyn Fn(&BotRowInfo) -> bool| -> Vec<String> {
        sorted
            .iter()
            .filter(|p| keep(p) && !p.name_hidden && !p.title.trim().is_empty())
            .map(|p| p.title.clone())
            .collect()
    };
    let split = PoolSplit {
        made: names(&|p| !p.made_by_app && p.unlisted.is_none()),
        kept: names(&|p| p.made_by_app && p.unlisted.is_none()),
        hidden: names(&|p| p.unlisted.is_some()),
    };
    let shown_names = |list: &[String]| list.iter().take(NAMED).cloned().collect::<Vec<_>>();
    // The empty ones are named only beside project pools Pools lists
    // (as the sentence says them), and never cited: Pools has no row
    // of theirs to open.
    count.named = if split.kept.is_empty() {
        shown_names(&split.made)
    } else {
        [
            shown_names(&split.made),
            shown_names(&split.kept),
            shown_names(&split.hidden),
        ]
        .concat()
    };
    count.cites = count
        .rows
        .iter()
        .zip(1_u32..)
        .filter(|(row, _)| row.unlisted.is_none() && count.named.contains(&row.title))
        .map(|(_, n)| n)
        .collect();
    if !split.kept.is_empty() || !split.hidden.is_empty() {
        count.pools = Some(split);
    }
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
fn list_of(named: &[String], more: u32, lang: BotLang) -> String {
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
    if let Some(split) = &count.pools {
        return pools_sentence(split, lang);
    }
    let names = marked(list_of(&count.named, more(count), lang), count);
    if names.is_empty() {
        format!("{have} {counted}{tail}.")
    } else {
        format!("{have} {counted}{tail}: {names}.")
    }
}

/// 0.5.6 (finding 4a), 0.5.7 (class C, must-pass 4): pools said by who
/// made them: the user's first ("You haven't made any pools." when none),
/// then AI Juggler's project pools on Pools, then the empty ones Pools
/// lists once a session joins, each part with its names.
fn pools_sentence(split: &PoolSplit, lang: BotLang) -> String {
    let [made, kept, hidden] = split.sizes();
    let names = |list: &[String]| {
        let shown: Vec<String> = list.iter().take(NAMED).cloned().collect();
        let more = u32::try_from(list.len().saturating_sub(NAMED)).unwrap_or(u32::MAX);
        list_of(&shown, more, lang)
    };
    let mut out = Vec::new();
    out.push(match (made, lang) {
        (0, BotLang::En) => "You haven't made any pools.".to_owned(),
        (0, BotLang::De) => "Du hast noch keine Pools angelegt.".to_owned(),
        (n, BotLang::En) => format!(
            "You made {n} {}: {}.",
            noun(Of::Pools, None, n, lang),
            names(&split.made)
        ),
        (n, BotLang::De) => format!(
            "Du hast {n} {} angelegt: {}.",
            noun(Of::Pools, None, n, lang),
            names(&split.made)
        ),
    });
    let also = made > 0;
    if kept > 0 {
        out.push(match lang {
            BotLang::En => format!(
                "AI Juggler{} made {kept} project {} automatically, on Pools: {}.",
                if also { " also" } else { "" },
                if kept == 1 { "pool" } else { "pools" },
                names(&split.kept)
            ),
            BotLang::De => format!(
                "AI Juggler hat{} {kept} Projekt-Pools automatisch angelegt, unter Pools: {}.",
                if also { " außerdem" } else { "" },
                names(&split.kept)
            ),
        });
    }
    if hidden > 0 {
        out.push(match (kept > 0, lang) {
            (true, BotLang::En) => format!(
                "{hidden} more {} empty, so Pools doesn't list {} yet: {}.",
                if hidden == 1 { "is" } else { "are" },
                if hidden == 1 { "it" } else { "them" },
                names(&split.hidden)
            ),
            (true, BotLang::De) => format!(
                "{hidden} weitere sind leer, darum zeigt Pools sie noch nicht: {}.",
                names(&split.hidden)
            ),
            (false, BotLang::En) => format!(
                "AI Juggler{} made {hidden} empty project {} automatically, which Pools lists once work joins {}.",
                if also { " also" } else { "" },
                if hidden == 1 { "pool" } else { "pools" },
                if hidden == 1 { "it" } else { "them" }
            ),
            (false, BotLang::De) => format!(
                "AI Juggler hat{} {hidden} leere Projekt-Pools automatisch angelegt; Pools zeigt sie, sobald Arbeit dazukommt.",
                if also { " außerdem" } else { "" }
            ),
        });
    }
    out.join(" ")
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
    // Pools by who made them: each part is code's figure.
    if let Some(split) = &count.pools {
        out.extend(split.sizes().map(u64::from));
    }
    if says_more && named > 0 {
        out.push(u64::from(count.total).saturating_sub(u64::try_from(named).unwrap_or(u64::MAX)));
    }
    out.extend(numbers_in(question));
    // 0.5.7 (must 7): the times in an Account's sign-in mark are code's.
    out.extend(
        count
            .rows
            .iter()
            .filter_map(|row| row.sign_in.as_deref())
            .flat_map(numbers_in),
    );
    // A sentence that names nothing states only code's own figures ("7 of
    // your 12 processes are stuck or left behind"): saying them is never
    // a made-up number. (One that names things says "and 7 more", which a
    // reply may say only with the names.)
    // So does "is any process stuck": its figures are each a state's
    // count, its names those processes.
    if count.named.is_empty() || (count.ask.of == Of::Processes && count.ask.said == Said::Stuck) {
        out.extend(numbers_in(&count.sentence));
    }
    out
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
            || count.pools.as_ref().is_some_and(|split| {
                split
                    .sizes()
                    .iter()
                    .filter(|n| **n > 0)
                    .all(|n| said.contains(&u64::from(*n)))
            })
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
