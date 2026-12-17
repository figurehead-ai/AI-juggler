//! 0.5.5 J21, J22 (`docs/research/bot-capability-context.md` §3.1): **one
//! declaration of the kinds of things AI Juggler holds.** Each kind's
//! words (English and German), its nouns, the row kind an answer cites it
//! by, the kinds whose rows an answer about it may cite (a pool's tasks),
//! and the specialist tools a question about it routes in. The question
//! reader, Bot's count, the tools' kind arguments, the step's tool offer
//! and the answer check all read this table, so a word can never name two
//! kinds ("pools" sat in the task words, and "How many pools are there?"
//! was answered "You have no tasks.").

use serde::Deserialize;

use crate::features::bot::dto::{BotLang, BotRowKind};

/// A kind of thing AI Juggler holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// An Account (a subscription).
    Account,
    /// An App (an app or CLI in one profile).
    App,
    /// A project (a code folder).
    Project,
    /// A session (a chat in an App).
    Session,
    /// A task.
    Task,
    /// A pool.
    Pool,
    /// A watch.
    Watch,
    /// A reminder.
    Reminder,
    /// A move to another account.
    Move,
    /// A process the Processes page shows.
    Process,
    /// A paired Mac (Fleet).
    Mac,
    /// 0.5.5 J22's follow-up: a subagent running now (the rail's count).
    Subagent,
    /// A port an AI session's process listens on (This Mac's ports).
    Port,
    /// An App whose Account isn't signed in, or whose sign-in AI Juggler
    /// is waiting on (status only: never a code, a token or its words).
    SignIn,
    /// A notification in the notification centre (its history).
    Notification,
    /// A monthly cap (Usage › Set a monthly cap).
    Cap,
    /// A pull request an agent opened, as Home's feed shows it.
    Pr,
}

/// One kind's declaration.
#[derive(Debug)]
pub struct KindSpec {
    /// The kind.
    pub kind: Kind,
    /// Its key, plural ("pools"): the `count` tool's argument and "Looked
    /// at"'s word.
    pub key: &'static str,
    /// Its English nouns, one and many.
    pub en: (&'static str, &'static str),
    /// Its German nouns, one and many.
    pub de: (&'static str, &'static str),
    /// Every word naming it, lower case, English and German.
    pub words: &'static [&'static str],
    /// The row kind an answer cites it by (none: counted, never cited).
    pub row: Option<BotRowKind>,
    /// The kinds of row an answer about it may cite besides its own (a
    /// pool's tasks, a project's sessions and tasks).
    pub linked: &'static [BotRowKind],
    /// The specialist tools a question about it routes in (§3.3).
    pub routes: &'static [&'static str],
    /// What one at work is said to be doing, English and German ("2
    /// processes running", "2 tasks in progress").
    pub working: (&'static str, &'static str),
    /// The kinds a question naming this one is about only through it
    /// ("which apps need a sign-in" asks about sign-ins, "my agents'
    /// pull requests" about pull requests): named beside it, they are
    /// left out of what is asked, and an answer about it may name them.
    pub within: &'static [Kind],
}

impl KindSpec {
    /// Its noun for `n`, in `lang`.
    #[must_use]
    pub const fn noun(&self, n: u32, lang: BotLang) -> &'static str {
        match (lang, n == 1) {
            (BotLang::En, true) => self.en.0,
            (BotLang::En, false) => self.en.1,
            (BotLang::De, true) => self.de.0,
            (BotLang::De, false) => self.de.1,
        }
    }
}

/// Every kind, in the order the card says them.
pub const KINDS: &[KindSpec] = &[
    KindSpec {
        kind: Kind::Account,
        key: "accounts",
        en: ("account", "accounts"),
        de: ("Konto", "Konten"),
        words: &["account", "accounts", "konto", "konten"],
        row: Some(BotRowKind::Account),
        linked: &[],
        routes: &["account_usage"],
        working: ("working", "aktiv"),
        within: &[],
    },
    KindSpec {
        kind: Kind::App,
        key: "apps",
        en: ("App", "Apps"),
        de: ("App", "Apps"),
        words: &["app", "apps"],
        row: None,
        // 0.5.5 J22: an App counted is cited by its own row.
        linked: &[BotRowKind::Session, BotRowKind::App],
        routes: &[],
        working: ("running", "laufen"),
        within: &[],
    },
    KindSpec {
        kind: Kind::Project,
        key: "projects",
        en: ("project", "projects"),
        de: ("Projekt", "Projekte"),
        words: &["project", "projects", "projekt", "projekte", "projekten"],
        row: None,
        linked: &[
            BotRowKind::Session,
            BotRowKind::Task,
            BotRowKind::Pool,
            BotRowKind::Project,
        ],
        routes: &[],
        working: ("active", "aktiv"),
        within: &[],
    },
    KindSpec {
        kind: Kind::Session,
        key: "sessions",
        en: ("session", "sessions"),
        de: ("Sitzung", "Sitzungen"),
        words: &[
            "session",
            "sessions",
            "agent",
            "agents",
            "sitzung",
            "sitzungen",
            "agenten",
        ],
        row: Some(BotRowKind::Session),
        linked: &[],
        routes: &["session_turns"],
        working: ("working", "arbeiten"),
        within: &[],
    },
    KindSpec {
        kind: Kind::Task,
        key: "tasks",
        en: ("task", "tasks"),
        de: ("Aufgabe", "Aufgaben"),
        words: &["task", "tasks", "aufgabe", "aufgaben", "ticket", "tickets"],
        row: Some(BotRowKind::Task),
        linked: &[BotRowKind::Pool],
        routes: &["tasks"],
        working: ("in progress", "in Arbeit"),
        within: &[],
    },
    KindSpec {
        kind: Kind::Pool,
        key: "pools",
        en: ("pool", "pools"),
        de: ("Pool", "Pools"),
        words: &["pool", "pools"],
        row: Some(BotRowKind::Pool),
        linked: &[BotRowKind::Task],
        routes: &["pools"],
        working: ("active", "aktiv"),
        within: &[],
    },
    KindSpec {
        kind: Kind::Watch,
        key: "watches",
        en: ("watch", "watches"),
        de: ("Watch", "Watches"),
        words: &["watch", "watches"],
        row: None,
        linked: &[BotRowKind::Session],
        routes: &[],
        working: ("watching", "aktiv"),
        within: &[],
    },
    KindSpec {
        kind: Kind::Reminder,
        key: "reminders",
        en: ("reminder", "reminders"),
        de: ("Erinnerung", "Erinnerungen"),
        words: &["reminder", "reminders"],
        row: None,
        linked: &[],
        routes: &[],
        working: ("set", "gesetzt"),
        within: &[],
    },
    KindSpec {
        kind: Kind::Move,
        key: "moves",
        en: ("move", "moves"),
        de: ("Umzug", "Umzüge"),
        words: &["move", "moves", "umzug", "umzüge"],
        row: None,
        linked: &[BotRowKind::Session, BotRowKind::Account],
        routes: &[],
        working: ("running", "laufen"),
        within: &[],
    },
    KindSpec {
        kind: Kind::Process,
        key: "processes",
        en: ("process", "processes"),
        de: ("Prozess", "Prozesse"),
        words: &["process", "processes", "prozess", "prozesse"],
        row: None,
        linked: &[BotRowKind::Session],
        routes: &["machine_status"],
        working: ("running", "laufen"),
        within: &[],
    },
    KindSpec {
        kind: Kind::Mac,
        key: "macs",
        en: ("paired computer", "paired computers"),
        de: ("verbundener Computer", "verbundene Computer"),
        words: &["mac", "macs", "machine", "machines", "fleet", "rechner"],
        row: None,
        linked: &[BotRowKind::Session],
        routes: &["machine_status"],
        working: ("online", "online"),
        within: &[],
    },
    KindSpec {
        kind: Kind::Subagent,
        key: "subagents",
        en: ("running subagent", "running subagents"),
        de: ("laufender Subagent", "laufende Subagenten"),
        words: &["subagent", "subagents", "subagenten"],
        row: None,
        linked: &[BotRowKind::Session],
        routes: &[],
        working: ("running", "laufen"),
        within: &[Kind::Session],
    },
    KindSpec {
        kind: Kind::Port,
        key: "ports",
        // J22's follow-up: the ports AI sessions hold, not every port in
        // use (another program's 8080 isn't one).
        en: ("port held by a session", "ports held by your sessions"),
        de: (
            "von einer Sitzung belegter Port",
            "von deinen Sitzungen belegte Ports",
        ),
        words: &["port", "ports"],
        row: None,
        linked: &[BotRowKind::Session],
        routes: &[],
        working: ("in use", "belegt"),
        within: &[Kind::Session, Kind::Process],
    },
    KindSpec {
        kind: Kind::SignIn,
        key: "signins",
        en: ("App to sign in", "Apps to sign in"),
        de: ("App zum Anmelden", "Apps zum Anmelden"),
        // "sign in", "log in", "signed out" are read as one word
        // ([`joined`]).
        words: &[
            "signins",
            "signin",
            "login",
            "logins",
            "signedout",
            "loggedout",
            "anmeldung",
            "anmeldungen",
            "anmelden",
        ],
        row: None,
        linked: &[BotRowKind::App],
        routes: &[],
        working: ("waiting", "warten"),
        within: &[Kind::App, Kind::Account],
    },
    KindSpec {
        kind: Kind::Notification,
        key: "notifications",
        en: ("notification", "notifications"),
        de: ("Benachrichtigung", "Benachrichtigungen"),
        words: &[
            "notification",
            "notifications",
            "benachrichtigung",
            "benachrichtigungen",
            "mitteilung",
            "mitteilungen",
        ],
        row: None,
        linked: &[BotRowKind::Session],
        routes: &["status_read"],
        working: ("waiting", "offen"),
        within: &[Kind::Session, Kind::Task],
    },
    KindSpec {
        kind: Kind::Cap,
        key: "caps",
        en: ("monthly cap", "monthly caps"),
        de: ("Monatslimit", "Monatslimits"),
        words: &[
            "caps",
            "cap",
            "budget",
            "budgets",
            "monatslimit",
            "monatslimits",
        ],
        row: None,
        linked: &[BotRowKind::Account, BotRowKind::Project],
        routes: &["status_read"],
        working: ("counting", "aktiv"),
        within: &[Kind::Account, Kind::App, Kind::Project],
    },
    KindSpec {
        kind: Kind::Pr,
        key: "prs",
        en: ("pull request", "pull requests"),
        de: ("Pull Request", "Pull Requests"),
        // "pull request" is read as one word ([`joined`]).
        words: &["prs", "pr", "pullrequest", "pullrequests"],
        row: None,
        linked: &[BotRowKind::Session, BotRowKind::FeedItem],
        routes: &["status_read"],
        working: ("open", "offen"),
        within: &[Kind::Session, Kind::Project],
    },
];

/// `kind`'s declaration.
#[must_use]
pub fn spec(kind: Kind) -> &'static KindSpec {
    KINDS.iter().find(|s| s.kind == kind).unwrap_or(&KINDS[0])
}

/// The kind `word` (lower case) names.
#[must_use]
pub fn of_word(word: &str) -> Option<Kind> {
    KINDS
        .iter()
        .find(|s| s.words.contains(&word))
        .map(|s| s.kind)
}

/// Two words that name a kind together ("sign in", "pull request"),
/// read as the one word the registry holds.
const PAIRS: &[(&str, &str, &str)] = &[
    ("sign", "in", "signin"),
    ("sign", "ins", "signins"),
    ("log", "in", "login"),
    ("logged", "out", "loggedout"),
    ("signed", "out", "signedout"),
    ("pull", "request", "pullrequest"),
    ("pull", "requests", "pullrequests"),
    ("sub", "agent", "subagent"),
    ("sub", "agents", "subagents"),
    ("monthly", "cap", "cap"),
    ("monthly", "caps", "caps"),
    // 0.5.7 (class C): AI Juggler's project pools are pools ("2 project
    // pools", "Projekt-Pools"), never a word about projects.
    ("project", "pool", "pool"),
    ("project", "pools", "pools"),
    ("projekt", "pool", "pool"),
    ("projekt", "pools", "pools"),
];

/// `words` with each pair of words that name a kind together ("sign
/// in", "pull request") read as its one word.
#[must_use]
pub fn joined(words: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(words.len());
    let mut at = 0;
    while at < words.len() {
        let pair = words.get(at + 1).and_then(|next| {
            PAIRS
                .iter()
                .find(|(a, b, _)| words[at] == *a && next == b)
                .map(|(_, _, one)| (*one).to_owned())
        });
        if let Some(one) = pair {
            out.push(one);
            at += 2;
        } else {
            out.push(words[at].clone());
            at += 1;
        }
    }
    out
}

/// The kinds `words` name, in the order first named.
#[must_use]
pub fn named(words: &[String]) -> Vec<Kind> {
    let mut out: Vec<Kind> = Vec::new();
    for kind in joined(words).iter().filter_map(|w| of_word(w)) {
        if !out.contains(&kind) {
            out.push(kind);
        }
    }
    out
}

/// §3.2: the kinds a question asks about, read by code before any step:
/// the kinds its words name, less those another one named is about only
/// through it ("which apps need a sign-in" asks about sign-ins: a kind's
/// `within`), a paired Mac only when nothing else is named ("what's
/// running on my Mac" asks about sessions). Empty: none named (the
/// look-up's own reach).
#[must_use]
pub fn asked(question_words: &[String]) -> Vec<Kind> {
    let mut kinds = named(question_words);
    let within: Vec<Kind> = kinds
        .iter()
        .flat_map(|k| spec(*k).within.iter().copied())
        .collect();
    kinds.retain(|k| !within.contains(k));
    if kinds.len() > 1 || this_computer(question_words) {
        kinds.retain(|k| *k != Kind::Mac);
    }
    kinds
}

/// 0.5.8 (the gate: "how much memory this machine has" and "how busy is
/// my Mac" read the paired computers, 0, and never this one): "this Mac",
/// "my machine", "diesem Rechner" name the computer AI Juggler runs on,
/// never the paired-computers kind.
///
/// Context seeding, not routing: it only decides which kinds' context the
/// run starts with ("Asked about:", a listing). It routes no answer,
/// action or loop path; meaning ranking runs beside it, and the This Mac
/// line goes in with every question whatever this says.
#[must_use]
pub fn this_computer(question_words: &[String]) -> bool {
    const OWN: [&str; 9] = [
        "this", "my", "our", "dieser", "diesem", "diesen", "mein", "meinem", "meinen",
    ];
    // The one computer, never "my macs" or "my machines".
    const ONE: [&str; 4] = ["mac", "machine", "computer", "rechner"];
    question_words
        .windows(2)
        .any(|pair| OWN.contains(&pair[0].as_str()) && ONE.contains(&pair[1].as_str()))
}

/// The kinds the look-up reaches when a question names none.
pub const REACH: &[Kind] = &[
    Kind::Session,
    Kind::Task,
    Kind::Pool,
    Kind::Project,
    Kind::App,
    Kind::Mac,
];

/// §3.2's rule for words: every kind `sentence` speaks of is one `asked`
/// names (or, with none asked, one the look-up reaches).
#[must_use]
pub fn speaks_only_of(sentence: &[String], asked: &[Kind]) -> bool {
    named(sentence).iter().all(|kind| {
        if asked.is_empty() {
            REACH.contains(kind)
        } else {
            asked.contains(kind) || asked.iter().any(|a| spec(*a).within.contains(kind))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// §3.1: no word names two kinds, and every kind has its words in
    /// both languages' nouns.
    #[test]
    fn no_word_names_two_kinds() {
        for (i, a) in KINDS.iter().enumerate() {
            assert!(!a.words.is_empty(), "{:?}", a.kind);
            assert!(a.words.contains(&a.key), "{:?}: its key is a word", a.kind);
            for b in &KINDS[i + 1..] {
                for word in a.words {
                    assert!(
                        !b.words.contains(word),
                        "{word}: {:?} and {:?}",
                        a.kind,
                        b.kind
                    );
                }
            }
        }
        for s in KINDS {
            assert_eq!(spec(s.kind).kind, s.kind);
        }
    }

    /// 0.5.8: "this Mac", "my machine" and "diesem Rechner" are the
    /// computer AI Juggler runs on, never the paired computers; "my Macs"
    /// and "the machines" still are.
    #[test]
    fn this_computer_is_never_the_paired_ones() {
        let words = |q: &str| crate::features::bot::check::words(q);
        for q in [
            "how much memory this machine has ?",
            "how busy is my Mac",
            "how much memory does this Mac have",
            "Wie viel Speicher hat dieser Rechner?",
        ] {
            assert!(!asked(&words(q)).contains(&Kind::Mac), "{q}");
        }
        assert_eq!(asked(&words("How many macs are there?")), [Kind::Mac]);
        assert_eq!(asked(&words("List my macs.")), [Kind::Mac]);
    }

    /// J21: pools are their own kind, never tasks.
    #[test]
    fn pools_are_their_own_kind() {
        let words = |q: &str| crate::features::bot::check::words(q);
        assert_eq!(asked(&words("How many pools are there?")), [Kind::Pool]);
        assert!(!speaks_only_of(&words("You have no tasks."), &[Kind::Pool]));
        assert!(speaks_only_of(&words("You have 2 pools."), &[Kind::Pool]));
        assert_eq!(
            asked(&words("what's running on my Mac in sessions")),
            [Kind::Session]
        );
    }

    /// J22's follow-up: the kinds read beyond the records are asked by
    /// their own words, two-word names included, and a kind a question is
    /// about only through another ("which apps need a sign-in") isn't.
    #[test]
    fn the_newer_kinds_are_asked_by_their_words() {
        let words = |q: &str| crate::features::bot::check::words(q);
        for (question, kind) in [
            ("Which apps need a sign-in?", Kind::SignIn),
            ("Am I signed out of any app?", Kind::SignIn),
            ("How many subagents are running?", Kind::Subagent),
            ("Which ports do my sessions use?", Kind::Port),
            ("How many notifications do I have?", Kind::Notification),
            ("List my monthly caps.", Kind::Cap),
            ("Am I over budget?", Kind::Cap),
            ("Which pull requests did my agents open?", Kind::Pr),
            ("Wie viele Benachrichtigungen habe ich?", Kind::Notification),
        ] {
            assert_eq!(asked(&words(question)), [kind], "{question}");
        }
        assert!(speaks_only_of(
            &words("You have 2 Apps to sign in."),
            &[Kind::SignIn]
        ));
        assert!(!speaks_only_of(&words("You have 2 pools."), &[Kind::Port]));
        assert_eq!(joined(&words("pull requests")), ["pullrequests".to_owned()]);
    }
}
