//! Reading a question by code (ADR-0034 §6.6, the harness's `chat.py`
//! as a spec): what it asks about (states, kinds, a time), the words
//! that name its subject, and the questions AI Juggler has no record for.
//! English and German; no model. A subject the records don't hold is an
//! "I don't know", never a nearby answer.

use super::dto::{BotLang, BotState, BotUnknown};
use crate::features::ai::kinds::Kind;

/// What a question asks.
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is its own reading of the question's words, never a state machine"
)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    /// Its language.
    pub lang: BotLang,
    /// The states it asks about (empty: any).
    pub states: Vec<BotState>,
    /// The kinds of record it asks about.
    pub kinds: Kinds,
    /// The time it asks about.
    pub when: When,
    /// The words that name its subject, lower case.
    pub subject: Vec<String>,
    /// Something AI Juggler doesn't record.
    pub unknown: Option<BotUnknown>,
    /// Asks for the most room first ("which account has the most room").
    pub most_room: bool,
    /// A greeting or "what can you do".
    pub help: bool,
    /// Asks for work Bot doesn't do ("write me a function").
    pub out_of_scope: bool,
    /// "Remember …": the words to keep.
    pub remember: Option<String>,
    /// AJ-E3825: it asks about the user's own work (a state, a kind of
    /// record, a time, something AI Juggler doesn't record, "my …"): it
    /// always goes the grounded route, never a general answer.
    pub work: bool,
    /// AJ-E3825: "which model are you": answered from the engine's own
    /// name and version.
    pub which_model: bool,
    /// 0.5.2 G18: it asks what needs the user ("what needs me"): a
    /// session by Home's Needs you (a failure included), a task by the
    /// states it waits in.
    pub needs: bool,
    /// AJ-E3829 (D-160): it asks about now or this computer ("what time is
    /// it", "how much memory does this Mac have", "how busy is my Mac"):
    /// answered from the environment's facts on the general route, never
    /// a search of the records.
    pub environment: bool,
    /// AJ-E3829: an Accounts question about usage, answered by code from
    /// the Account rows ([`super::usage`]).
    pub usage: Option<Usage>,
    /// 0.5.5 J16: it asks how many ("how many accounts are there in
    /// total?"): the number is code's, from every match
    /// ([`super::count`]), never the model's.
    pub count: bool,
    /// 0.5.5 J21 (J22 §3.2): the kinds it names, by the one kind
    /// registry, in the order named (empty: none, the look-up's reach).
    pub asked: Vec<Kind>,
}

/// AJ-E3829: what an Accounts question asks about their usage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Usage {
    /// Out of usage, at or over a limit.
    Out,
    /// Near a limit.
    Near,
    /// When a window resets: the window named (`five_hour`, `weekly`), or
    /// any.
    Resets(Option<&'static str>),
    /// Which Account has the most room.
    MostRoom,
}

/// The kinds of record named.
#[allow(
    clippy::struct_excessive_bools,
    reason = "each says whether the question names one kind of record"
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Kinds {
    /// Sessions (agents).
    pub sessions: bool,
    /// Tasks.
    pub tasks: bool,
    /// Accounts, usage and runway.
    pub accounts: bool,
    /// 0.5.5 J21: pools, their own kind (their tasks with them).
    pub pools: bool,
}

impl Kinds {
    /// None named: every kind but Accounts (the "every session, task and
    /// pool" reach).
    #[must_use]
    pub const fn any(self) -> bool {
        self.sessions || self.tasks || self.accounts || self.pools
    }
}

/// The time a question names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum When {
    /// None.
    #[default]
    Any,
    /// Today (and "this morning").
    Today,
    /// Yesterday.
    Yesterday,
    /// This week.
    ThisWeek,
}

fn tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for c in text.chars() {
        let c = if c == '’' { '\'' } else { c };
        if c.is_alphanumeric()
            || (c == '\'' && !current.is_empty())
            || ((c == '-' || c == '_' || c == '.') && !current.is_empty())
        {
            current.extend(c.to_lowercase());
        } else if !current.is_empty() {
            out.push(
                std::mem::take(&mut current)
                    .trim_end_matches(['\'', '-', '.', '_'])
                    .to_owned(),
            );
        }
    }
    if !current.is_empty() {
        out.push(current.trim_end_matches(['\'', '-', '.', '_']).to_owned());
    }
    out.retain(|t| !t.is_empty());
    out
}

const GERMAN: &[&str] = &[
    // J22's follow-up: "Wie viele belegte ports gibt es?", "Wie kann ich
    // eine Erinnerung setzen?" read as English with only "wie" known.
    "viele",
    "wieviele",
    "gibt",
    "es",
    "zeige",
    "zeig",
    "meine",
    "meinen",
    "mein",
    "kann",
    "ich",
    "eine",
    "einen",
    "setzen",
    "alle",
    // A German reply's own words (`general::in_german` reads them too).
    "du",
    "hast",
    "deine",
    "dein",
    "keine",
    "kein",
    "für",
    "auf",
    "mit",
    "von",
    "dann",
    "oder",
    "wähle",
    "wird",
    "werden",
    "was",
    "welche",
    "welcher",
    "welches",
    "wie",
    "wer",
    "wann",
    "wo",
    "ist",
    "sind",
    "hat",
    "haben",
    "gerade",
    "heute",
    "gestern",
    "fertig",
    "hängt",
    "hängen",
    "sitzung",
    "sitzungen",
    "aufgabe",
    "aufgaben",
    "mich",
    "mir",
    "noch",
    "läuft",
    "laufen",
    "konto",
    "konten",
    "braucht",
    "wartet",
    "fest",
    "festgefahren",
    "blockiert",
    "dass",
    "merk",
    "merke",
    "nicht",
    "und",
    "der",
    "die",
    "das",
    "den",
    "dem",
    "fehlgeschlagen",
    "diese",
    "woche",
];

/// Whether `word` (lower case) is one of German's own words.
#[must_use]
pub fn is_german_word(word: &str) -> bool {
    (word != "was" && GERMAN.contains(&word))
        || matches!(
            word,
            "sie" | "wurde" | "wurden" | "nach" | "bei" | "eines" | "einem"
        )
}

/// The question's language, from its words (German when two or more of
/// its words are German's own).
#[must_use]
pub fn language(text: &str) -> BotLang {
    let words = tokens(text);
    let german = words
        .iter()
        .filter(|w| GERMAN.contains(&w.as_str()) && !matches!(w.as_str(), "was" | "die"))
        .count()
        + usize::from(
            text.chars()
                .any(|c| matches!(c, 'ä' | 'ö' | 'ü' | 'ß' | 'Ä' | 'Ö' | 'Ü')),
        );
    if german >= 2 || (german >= 1 && words.len() <= 3) {
        BotLang::De
    } else {
        BotLang::En
    }
}

/// Words that say nothing of the subject (the harness's `STOP`, trimmed
/// to Bot's records).
/// AJ-E3832 R6 (Apple's model): words of the question itself, never part of
/// a record's name: "which app is web running in?" and "what did I ask you
/// to remember about api?" found nothing while they stayed in the name.
const QUESTION_WORDS: &[&str] = &[
    "app",
    "apps",
    "running",
    "runs",
    "remember",
    "remembered",
    "asked",
    "told",
    "about",
    "läuft",
    "laufen",
    "erinnern",
    "gemerkt",
    "gesagt",
    "über",
];

const STOP: &[&str] = &[
    "happen",
    "happened",
    "happens",
    "happening",
    "change",
    "changed",
    "changes",
    "went",
    "go",
    "goes",
    "doing",
    "make",
    "made",
    "how",
    "what",
    "what's",
    "whats",
    "which",
    "when",
    "where",
    "who",
    "why",
    "did",
    "does",
    "do",
    "done",
    "is",
    "are",
    "was",
    "were",
    "be",
    "been",
    "being",
    "has",
    "have",
    "had",
    "the",
    "a",
    "an",
    "in",
    "on",
    "of",
    "for",
    "to",
    "at",
    "by",
    "with",
    "from",
    "into",
    "it",
    "its",
    "it's",
    "this",
    "that",
    "these",
    "those",
    "my",
    "me",
    "i",
    "we",
    "our",
    "us",
    "you",
    "your",
    "take",
    "took",
    "now",
    "right",
    "please",
    "tell",
    "show",
    "can",
    "could",
    "would",
    "will",
    "much",
    "many",
    "any",
    "all",
    "so",
    "far",
    "just",
    "also",
    "still",
    "again",
    "about",
    "as",
    "and",
    "or",
    "but",
    "not",
    "no",
    "yes",
    "there",
    "here",
    "anything",
    "else",
    "something",
    "everything",
    "list",
    // The capability matrix's run (2026-12-03): "Find the session called
    // web." looked for "find called web", "Zeige meine pools." for "zeige
    // meine".
    "find",
    "called",
    "named",
    "zeige",
    "zeig",
    "meine",
    "mein",
    "liste",
    "finde",
    "give",
    "get",
    "got",
    "let",
    "know",
    "see",
    "look",
    "looks",
    "need",
    "needs",
    "me?",
    "up",
    // AJ-E3829: "which accounts are out of usage" named no Account "out".
    "out",
    "their",
    "they",
    "them",
    "one",
    "ones",
    "some",
    "who's",
    "most",
    "least",
    "more",
    "less",
    "left",
    "used",
    "use",
    "using",
    "currently",
    "current",
    "latest",
    "recent",
    "recently",
    "time",
    "times",
    "today",
    "yesterday",
    "week",
    "morning",
    "this",
    "since",
    "last",
    "did",
    "i've",
    "id",
    "wie",
    "was",
    "welche",
    "welcher",
    "welches",
    "welchen",
    "welchem",
    "wann",
    "wo",
    "wer",
    "hat",
    "haben",
    "hatte",
    "ist",
    "sind",
    "war",
    "waren",
    "wurde",
    "wurden",
    "werden",
    "wird",
    "der",
    "die",
    "das",
    "den",
    "dem",
    "des",
    "ein",
    "eine",
    "einen",
    "einem",
    "einer",
    "im",
    "in",
    "am",
    "an",
    "auf",
    "von",
    "für",
    "mit",
    "bei",
    "zu",
    "zum",
    "zur",
    "es",
    "mir",
    "mich",
    "ich",
    "du",
    "dir",
    "uns",
    "hier",
    "da",
    "noch",
    "jetzt",
    "heute",
    "gestern",
    "gerade",
    "bitte",
    "mal",
    "und",
    "oder",
    "aber",
    "nicht",
    "kein",
    "keine",
    "woche",
    "diese",
    "dieser",
    "dieses",
    "alle",
    "etwas",
    "sonst",
    "gibt",
];

/// 0.5.5 J21: a kind's words, from the one kind registry
/// ([`crate::features::ai::kinds`]): "pool" is a pool's, never a task's.
fn kind_words(kind: Kind) -> &'static [&'static str] {
    crate::features::ai::kinds::spec(kind).words
}

/// Words asking about an Account's usage besides its name ("how much
/// room is left").
const ACCOUNT_WORDS: &[&str] = &[
    "usage",
    "runway",
    "room",
    "limit",
    "limits",
    "quota",
    "konto",
    "konten",
    "nutzung",
    "verbrauch",
    "platz",
    "contingent",
    "kontingent",
    "use",
    "used",
];

/// Each state cue: its words, and the states it asks about.
const STATE_CUES: &[(&[&str], &[BotState])] = &[
    (
        &["needs", "need", "waiting", "waits", "braucht", "brauchen"],
        &[
            BotState::AsksYou,
            BotState::Stuck,
            BotState::Limit,
            BotState::Blocked,
            BotState::InReview,
        ],
    ),
    (
        &[
            "ask",
            "asks",
            "asking",
            "question",
            "questions",
            "permission",
            "fragt",
            "fragen",
            "frage",
        ],
        &[BotState::AsksYou],
    ),
    (
        &[
            "stuck",
            "hung",
            "hangs",
            "hängt",
            "hängen",
            "festgefahren",
            "fest",
        ],
        &[BotState::Stuck],
    ),
    (
        &["blocked", "blocking", "blockiert", "blockieren"],
        &[
            BotState::AsksYou,
            BotState::Stuck,
            BotState::Limit,
            BotState::Blocked,
        ],
    ),
    (
        &[
            "finished",
            "finish",
            "finishes",
            "complete",
            "completed",
            "ended",
            "done",
            "fertig",
            "abgeschlossen",
            "beendet",
            "erledigt",
        ],
        &[BotState::Finished, BotState::Done],
    ),
    (
        &[
            "failed",
            "fail",
            "fails",
            "failing",
            "error",
            "errors",
            "crashed",
            "fehlgeschlagen",
            "fehler",
            "abgestürzt",
        ],
        &[BotState::Failed],
    ),
    (
        &[
            "running", "working", "busy", "active", "läuft", "laufen", "arbeitet", "arbeiten",
            "aktiv",
        ],
        &[BotState::Working],
    ),
    (
        &["review", "reviews", "prüfung", "überprüfung"],
        &[BotState::InReview],
    ),
    // 0.5.2 G45: open, between turns (the rail's Idle).
    (&["idle", "inaktiv", "leerlauf"], &[BotState::Idle]),
    // 0.5.5 (the accuracy round: "which sessions are open right now" and
    // "which task is ready" matched "open" and "ready" as names): an open
    // session is one not ended; a ready task is Ready.
    (
        &["open", "offen", "offene", "offenen"],
        &[
            BotState::Working,
            BotState::AsksYou,
            BotState::Stuck,
            BotState::Limit,
            BotState::Idle,
        ],
    ),
    (&["ready", "bereit"], &[BotState::Ready]),
];

/// 0.5.5: words of an order ("which session started first"), never a
/// record's name.
const ORDER_WORDS: &[&str] = &[
    "first", "earliest", "oldest", "newest", "latest", "recently", "recent", "started", "last",
    "zuerst", "zuletzt", "neueste", "älteste",
];

/// A count, or a whole list of one kind (code's, as a count's).
fn counts(words: &[String], lower: &str, reading: &Reading) -> bool {
    asks_count(words, lower) || asks_list(words, reading)
}

/// 0.5.5: "list my pools": a list of a kind, nothing narrowing it, is
/// code's whole list (the count's), so every one is named and no other
/// kind is (the round listed tasks for pools, and two of three tasks).
fn asks_list(words: &[String], reading: &Reading) -> bool {
    let first = words.first().map(String::as_str);
    // J22's follow-up: German's "Zeige meine pools." too (answered with
    // tasks, in English).
    let lists = matches!(first, Some("list" | "zeige" | "zeig" | "liste"))
        || (first == Some("show") && words.iter().any(|w| w == "all" || w == "every"));
    lists
        && reading.subject.is_empty()
        && reading.states.is_empty()
        && reading.when == When::Any
        && crate::features::ai::kinds::asked(words).len() == 1
}

/// AJ-E3829: words asking the time or the date.
const NOW_WORDS: &[&str] = &[
    "time",
    "clock",
    "date",
    "day",
    "weekday",
    "month",
    "year",
    "timezone",
    "zone",
    "today",
    "today's",
    "uhr",
    "uhrzeit",
    "datum",
    "tag",
    "wochentag",
    "monat",
    "jahr",
    "zeitzone",
    "spät",
    "heute",
];

/// AJ-E3829: words naming the computer's own parts and system.
const HARDWARE_WORDS: &[&str] = &[
    "cpu",
    "cpus",
    "processor",
    "chip",
    "ram",
    "memory",
    "macos",
    "cores",
    "gpu",
    "specs",
    "hardware",
    "speicher",
    "arbeitsspeicher",
    "prozessor",
    "region",
    "country",
    "located",
];

/// AJ-E3829: the computer itself.
const COMPUTER_WORDS: &[&str] = &[
    "mac", "macbook", "imac", "computer", "machine", "laptop", "rechner", "juggler",
];

/// AJ-E3829: what is asked of the computer (its load, model, version).
const LOAD_WORDS: &[&str] = &[
    "busy",
    "load",
    "loaded",
    "fast",
    "slow",
    "hot",
    "model",
    "version",
    "doing",
    "pressure",
    "free",
    "auslastung",
    "ausgelastet",
    "beschäftigt",
    "much",
];

/// AJ-E3829: words of a usage question, never part of an Account's name.
const USAGE_WORDS: &[&str] = &[
    "reset",
    "resets",
    "resetting",
    "refresh",
    "refreshes",
    "renew",
    "renews",
    "weekly",
    "five",
    "hour",
    "5-hour",
    "five-hour",
    "5h",
    "near",
    "close",
    "almost",
    "nearly",
    "low",
    "exhausted",
    "maxed",
    "hit",
    "reached",
    "over",
    "ran",
    "run",
    "runs",
    "limited",
    "best",
    "should",
    "zurückgesetzt",
    "aufgebraucht",
    "wöchentlich",
    "wöchentliche",
];

/// AJ-E3829: what a usage question asks, from its words; none when it asks
/// none of it.
fn usage(words: &[String], lower: &str, most_room: bool) -> Option<Usage> {
    let said = |phrases: &[&str]| phrases.iter().any(|p| lower.contains(p));
    if most_room
        || said(&[
            "most left",
            "most usage left",
            "least used",
            "lowest usage",
            "should i use",
            "best account",
        ])
    {
        return Some(Usage::MostRoom);
    }
    if has(
        words,
        &[
            "reset",
            "resets",
            "resetting",
            "refresh",
            "refreshes",
            "renew",
            "renews",
            "zurückgesetzt",
        ],
    ) {
        let window = if has(
            words,
            &["weekly", "week", "wöchentlich", "wöchentliche", "woche"],
        ) {
            Some("weekly")
        } else if has(words, &["5-hour", "five-hour", "5h"])
            || said(&["five hour", "5 hour", "session limit"])
        {
            Some("five_hour")
        } else {
            None
        };
        return Some(Usage::Resets(window));
    }
    if said(&[
        "near the limit",
        "near their limit",
        "near its limit",
        "near limit",
        "close to",
        "almost",
        "nearly",
        "running low",
        "low on",
        "about to run out",
        "running out",
        "knapp",
    ]) {
        return Some(Usage::Near);
    }
    if said(&[
        "out of",
        "ran out",
        "run out",
        "runs out",
        "used up",
        "exhausted",
        "maxed",
        "at the limit",
        "at their limit",
        "at its limit",
        "at limit",
        "at a limit",
        "hit the limit",
        "hit their limit",
        "hit a limit",
        "reached the limit",
        "reached their limit",
        "over the limit",
        "limited",
        "no usage left",
        "aufgebraucht",
        "am limit",
        "ausgeschöpft",
    ]) || has(words, &["out"])
    {
        return Some(Usage::Out);
    }
    None
}

const HELP: &[&str] = &[
    "hi", "hello", "hey", "hallo", "help", "hilfe", "thanks", "danke", "moin",
];

const CODE_WORK: &[&str] = &[
    "write",
    "implement",
    "refactor",
    "code",
    "program",
    "function",
    "debug",
    "translate",
    "schreib",
    "schreibe",
    "programmier",
    "programmiere",
    "implementiere",
    "übersetze",
    "erkläre",
    "explain",
];

/// "My …": the user's own things (AJ-E3825: the grounded route).
const MINE: &[&str] = &["my", "mine", "mein", "meine", "meinen", "meiner", "meinem"];

/// Words that point back at the conversation (0.5.2 G16): "it", "that
/// one", "why", "what about …", "and …", "more". English and German.
const BACK: &[&str] = &[
    "it", "its", "it's", "that", "this", "those", "these", "they", "them", "their", "theirs",
    "then", "one", "ones", "same", "again", "more", "else", "too", "other", "others", "another",
    "instead", "why", "previous", "last", "earlier", "before", "above", "just", "former", "latter",
    "first", "second", "es", "das", "dies", "diese", "dieser", "dieses", "denen", "dort", "dann",
    "ihn", "ihm", "warum", "wieso", "weshalb", "nochmal", "wieder", "mehr", "sonst", "andere",
    "anderen", "erste", "letzte", "vorhin", "oben", "beide",
];

/// 0.5.2 G16: whether a question refers back to the conversation, so the
/// topic's last exchanges and what it connects to go with it. One that
/// doesn't ("3+5" after a question about sessions) is read on its own:
/// its grounding is decided by its own words, never inherited from the
/// topic's last answer.
#[must_use]
pub fn refers_back(text: &str) -> bool {
    let words = tokens(text);
    words.iter().any(|w| BACK.contains(&w.as_str()))
        || words
            .first()
            .is_some_and(|w| matches!(w.as_str(), "and" | "und" | "or" | "oder" | "also" | "so"))
        || words
            .windows(2)
            .any(|pair| matches!(pair, [a, b] if (a == "what" || a == "how") && b == "about"))
        || words
            .windows(2)
            .any(|pair| matches!(pair, [a, b] if a == "und" && b == "was"))
}

/// 0.5.2 G59: the user's own words after the feed's "About this post:
/// “…”" (Ask Bot on a post starts the question with the post's sentence;
/// the post's record rides on the chip, by its key). The sentence's
/// closing quote is found by its pairs, a session's quoted name inside it
/// included. The whole text when it doesn't start so, or nothing follows.
#[must_use]
pub fn after_post(text: &str) -> &str {
    let Some(rest) = text.trim_start().strip_prefix("About this post:") else {
        return text;
    };
    let rest = rest.trim_start();
    if !rest.starts_with('\u{201c}') {
        return text;
    }
    let mut depth = 0_u32;
    for (at, c) in rest.char_indices() {
        match c {
            '\u{201c}' => depth += 1,
            '\u{201d}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    let own = rest[at + c.len_utf8()..].trim();
                    return if own.is_empty() { text } else { own };
                }
            }
            _ => {}
        }
    }
    text
}

impl Reading {
    /// 0.5.2 G53, G58: the question names the user's work: a record by its
    /// words, a state, a kind, a time, something not recorded or a work
    /// word. "What is 3+5" names none of it (D-144: never refused by the
    /// records; [`super::answer`]).
    #[must_use]
    pub fn names_work(&self) -> bool {
        self.work
            || !self.subject.is_empty()
            || !self.states.is_empty()
            || self.kinds.any()
            || self.when != When::Any
            || self.unknown.is_some()
    }
}

/// A model, as "which model are you" names it.
const MODEL_WORDS: &[&str] = &[
    "model",
    "llm",
    "ai",
    "engine",
    "modell",
    "ki",
    "sprachmodell",
];

const REMEMBER: &[&str] = &[
    "remember",
    "don't forget",
    "dont forget",
    "from now on",
    "merk dir",
    "merke dir",
    "vergiss nicht",
];

fn has(words: &[String], any: &[&str]) -> bool {
    words.iter().any(|w| any.contains(&w.as_str()))
}

/// What AI Juggler has no record of, from the question's own words.
fn unknown(words: &[String], text: &str) -> Option<BotUnknown> {
    let lower = text.to_lowercase();
    let tests = has(
        words,
        &["test", "tests", "suite", "testsuite", "testlauf", "tests?"],
    );
    let long = lower.contains("how long")
        || lower.contains("wie lange")
        || has(words, &["duration", "dauer", "dauerte"]);
    if tests && long {
        return Some(BotUnknown::TestDurations);
    }
    if tests
        && has(
            words,
            &[
                "pass",
                "passed",
                "passing",
                "fail",
                "failed",
                "failing",
                "green",
                "red",
                "bestanden",
                "grün",
                "rot",
                "results",
                "ergebnis",
                "ergebnisse",
            ],
        )
    {
        return Some(BotUnknown::TestResults);
    }
    if has(
        words,
        &[
            "cost", "costs", "spend", "spent", "kosten", "gekostet", "dollars", "usd", "price",
        ],
    ) {
        return Some(BotUnknown::Costs);
    }
    if has(words, &["who", "wer", "author", "autor"])
        && has(
            words,
            &[
                "wrote",
                "written",
                "made",
                "committed",
                "geschrieben",
                "gemacht",
            ],
        )
    {
        return Some(BotUnknown::Authors);
    }
    None
}

fn when(words: &[String], text: &str) -> When {
    let lower = text.to_lowercase();
    if has(words, &["yesterday", "gestern"]) {
        When::Yesterday
    } else if has(words, &["today", "heute"]) || lower.contains("this morning") {
        When::Today
    } else if lower.contains("this week")
        || lower.contains("diese woche")
        || lower.contains("dieser woche")
    {
        When::ThisWeek
    } else {
        When::Any
    }
}

/// The words after a remember cue, when the message is one.
fn remember(text: &str) -> Option<String> {
    let trimmed = text.trim();
    let lower = trimmed.to_lowercase();
    REMEMBER.iter().find_map(|cue| {
        let rest = lower.strip_prefix(cue)?;
        let at = trimmed.len() - rest.len();
        let words = trimmed[at..]
            .trim_start_matches([':', ',', ' ', '—', '-'])
            .trim();
        let words = words
            .strip_prefix("that ")
            .unwrap_or(words)
            .trim_end_matches(['.', '!'])
            .trim();
        (!words.is_empty()).then(|| words.to_owned())
    })
}

/// AJ-E3829 (D-160): whether the question asks about now or this
/// computer, with nothing else named (no record kind, no word left that
/// could name one): then it is asked of the facts, its words name no
/// subject and its state words ("busy") are the computer's.
fn read_environment(reading: &mut Reading, words: &[String], text: &str) {
    let lower = text.to_lowercase();
    // AJ-E3829 (D-160): now, or this computer, asked of the facts.
    let bot_memory = super::memory::asks_about_memory(text);
    let hardware = words
        .iter()
        .any(|w| HARDWARE_WORDS.contains(&w.as_str()) && !(w == "memory" && bot_memory));
    let machine = hardware || (has(words, COMPUTER_WORDS) && has(words, LOAD_WORDS));
    let now = reading.unknown.is_none()
        && reading.states.is_empty()
        && (has(
            words,
            &[
                "date",
                "datum",
                "uhrzeit",
                "timezone",
                "zeitzone",
                "weekday",
                "wochentag",
                "clock",
            ],
        ) || [
            "what time",
            "time is it",
            "the time",
            "what day",
            "which day is",
            "day is it",
            "day of the week",
            "what year",
            "which year",
            "what month",
            "which month",
            "time zone",
            "wie spät",
            "welcher tag",
            "welches datum",
        ]
        .iter()
        .any(|phrase| lower.contains(phrase)));
    // Now or this computer, when nothing else is named: no record kind,
    // and no word left that could name one.
    let env_words = |w: &String| {
        NOW_WORDS.contains(&w.as_str())
            || HARDWARE_WORDS.contains(&w.as_str())
            || COMPUTER_WORDS.contains(&w.as_str())
            || LOAD_WORDS.contains(&w.as_str())
            || MINE.contains(&w.as_str())
            || matches!(w.as_str(), "ai" | "much" | "free" | "use" | "left" | "late")
    };
    if (now || machine)
        && !reading.kinds.any()
        && reading.unknown.is_none()
        && reading.subject.iter().all(env_words)
    {
        reading.environment = true;
        reading.subject.clear();
        reading.states.clear();
        reading.needs = false;
        reading.when = When::Any;
    }
}

/// 0.5.5 J16: the words of a count ("how many", "in total", "number
/// of", "wie viele", "Anzahl").
fn asks_count(words: &[String], lower: &str) -> bool {
    [
        "how many",
        "in total",
        "number of",
        "total number",
        "wie viele",
        "wieviele",
        "insgesamt",
    ]
    .iter()
    .any(|phrase| lower.contains(phrase))
        || ["count my", "count the", "count of", "count all"]
            .iter()
            .any(|phrase| lower.contains(phrase))
        || has(words, &["anzahl", "wieviele"])
}

/// The kinds of record a question's words name (the kind registry's
/// words; an Account's usage words too).
fn kinds_of(words: &[String]) -> Kinds {
    Kinds {
        sessions: has(words, kind_words(Kind::Session)),
        tasks: has(words, kind_words(Kind::Task)),
        accounts: has(words, kind_words(Kind::Account)) || has(words, ACCOUNT_WORDS),
        pools: has(words, kind_words(Kind::Pool)),
    }
}

/// Reads a question.
#[must_use]
pub fn read(text: &str) -> Reading {
    let lang = language(text);
    if let Some(words) = remember(text) {
        return Reading {
            lang,
            remember: Some(words),
            ..Reading::default()
        };
    }
    let words = tokens(text);
    let mut reading = Reading {
        lang,
        when: when(&words, text),
        unknown: unknown(&words, text),
        most_room: (text.to_lowercase().contains("most room")
            || text.to_lowercase().contains("meisten platz")),
        ..Reading::default()
    };
    let mut states: Vec<BotState> = Vec::new();
    for (cues, named) in STATE_CUES {
        if has(&words, cues) {
            for state in *named {
                if !states.contains(state) {
                    states.push(*state);
                }
            }
        }
    }
    // "needs me" is Home's Needs you; "asks" alone is only asks.
    reading.states = states;
    reading.needs = has(&words, &["needs", "need", "braucht", "brauchen"]);
    reading.kinds = kinds_of(&words);
    // 0.5.5 J21 (J22 §3.2): the kinds asked about, read by code first.
    reading.asked = crate::features::ai::kinds::asked(&words);
    // AJ-E3829: an Accounts question about usage is read by code.
    let lower = text.to_lowercase();
    let accounts_only = reading.kinds.accounts
        && !reading.kinds.sessions
        && !reading.kinds.tasks
        && !reading.kinds.pools;
    reading.usage = usage(&words, &lower, reading.most_room).filter(|_| accounts_only);
    if reading.usage.is_some() {
        // "running low", "blocked by its limit": the Account's usage, no
        // session's state.
        reading.states.clear();
        reading.needs = false;
    }
    let cue_words: Vec<&str> = STATE_CUES
        .iter()
        .flat_map(|(cues, _)| cues.iter().copied())
        .chain(kind_words(Kind::Session).iter().copied())
        .chain(kind_words(Kind::Task).iter().copied())
        .chain(kind_words(Kind::Pool).iter().copied())
        .chain(kind_words(Kind::Account).iter().copied())
        .chain(ACCOUNT_WORDS.iter().copied())
        .chain(HELP.iter().copied())
        .chain([
            "tests", "test", "long", "lange", "much", "most", "meisten", "did", "dauer",
            "duration", "else", "sonst",
        ])
        .chain(ORDER_WORDS.iter().copied())
        .chain(QUESTION_WORDS.iter().copied())
        .chain(USAGE_WORDS.iter().copied())
        .collect();
    reading.subject = words
        .iter()
        .filter(|w| {
            !STOP.contains(&w.as_str()) && !cue_words.contains(&w.as_str()) && w.chars().count() > 1
        })
        .filter(|w| !w.chars().all(|c| c.is_ascii_digit()))
        .cloned()
        .collect();
    read_environment(&mut reading, &words, text);
    reading.count = !reading.environment && counts(&words, &lower, &reading);
    let asks_anything = !reading.states.is_empty()
        || reading.kinds.any()
        || reading.when != When::Any
        || reading.unknown.is_some();
    reading.work =
        !reading.environment && (asks_anything || reading.most_room || has(&words, MINE));
    reading.which_model = !reading.kinds.any()
        && has(&words, MODEL_WORDS)
        && has(
            &words,
            &[
                "you", "your", "yourself", "du", "dich", "dein", "deine", "bist",
            ],
        );
    if !asks_anything
        && !reading.environment
        && words.iter().all(|w| {
            HELP.contains(&w.as_str())
                || STOP.contains(&w.as_str())
                || matches!(w.as_str(), "can" | "you" | "kannst" | "du")
        })
    {
        reading.help = true;
        reading.subject.clear();
    } else if !asks_anything
        && words
            .first()
            .is_some_and(|w| CODE_WORK.contains(&w.as_str()))
    {
        reading.out_of_scope = true;
    }
    reading
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0.5.5's round: "open" and "ready" are states, an order word is no
    /// name, and "list my pools" is code's whole list.
    #[test]
    fn open_ready_order_and_list_are_read_by_code() {
        let open = read("which sessions are open right now");
        assert!(
            open.states.contains(&BotState::Working) && open.states.contains(&BotState::AsksYou)
        );
        assert!(!open.states.contains(&BotState::Ended));
        assert!(open.subject.is_empty(), "{:?}", open.subject);
        let ready = read("which task is ready");
        assert_eq!(ready.states, vec![BotState::Ready]);
        assert!(ready.subject.is_empty());
        assert!(read("which session started first").subject.is_empty());
        assert!(read("list my pools").count);
        assert!(read("list my tasks").count);
        assert!(
            !read("list the tasks in web").count,
            "narrowed: not the whole list"
        );
        assert!(!read("which pools are there").count);
    }

    /// 0.5.2 G16: a question is a follow-up only when its words point back
    /// at the conversation; "3+5" after a question about sessions isn't.
    #[test]
    fn a_follow_up_is_known_by_its_own_words() {
        for standalone in [
            "3+5",
            "what is 3+5",
            "what needs me",
            "what are my sessions",
            "Is the front agent working?",
            "Welche Sitzungen laufen gerade?",
        ] {
            assert!(!refers_back(standalone), "{standalone}");
        }
        for follow_up in [
            "and api?",
            "what about api?",
            "why is it waiting?",
            "tell me more",
            "which one?",
            "And is the front agent working?",
            "und was ist mit api?",
            "warum hängt es?",
        ] {
            assert!(refers_back(follow_up), "{follow_up}");
        }
    }

    /// 0.5.2 G59: Ask Bot on a post asks the user's own words; the post's
    /// sentence (its quoted names too) isn't read as the question.
    #[test]
    fn a_post_s_sentence_is_not_the_question() {
        let asked = "About this post: \u{201c}\u{201c}Fix the login\u{201d} finished in shop, in under a minute.\u{201d} did it finish cleanly?";
        assert_eq!(after_post(asked), "did it finish cleanly?");
        assert_eq!(read(after_post(asked)).subject, ["cleanly"]);
        let bare = "About this post: \u{201c}Fix the login finished.\u{201d} ";
        assert_eq!(after_post(bare), bare, "nothing asked after it");
        assert_eq!(after_post("what is 3+5"), "what is 3+5");
        assert_eq!(
            after_post("About this post: no quote here"),
            "About this post: no quote here"
        );
    }

    #[test]
    fn states_kinds_and_time_come_from_the_question_s_own_words() {
        let r = read("What is blocked?");
        assert_eq!(
            r.states,
            [
                BotState::AsksYou,
                BotState::Stuck,
                BotState::Limit,
                BotState::Blocked
            ]
        );
        assert!(r.subject.is_empty());
        let r = read("What changed in shop yesterday?");
        assert_eq!(r.when, When::Yesterday);
        assert_eq!(r.subject, ["shop"]);
        let r = read("Welche Sitzungen sind heute fertig?");
        assert_eq!(r.lang, BotLang::De);
        assert_eq!(r.states, [BotState::Finished, BotState::Done]);
        assert!(r.kinds.sessions);
        assert_eq!(r.when, When::Today);
        assert!(r.subject.is_empty(), "{:?}", r.subject);
        assert_eq!(read("Was hängt gerade fest?").states, [BotState::Stuck]);
        assert!(read("Which account has the most room?").most_room);
    }

    #[test]
    fn what_ai_juggler_does_not_record_is_named() {
        let r = read("How long did the tests take in api?");
        assert_eq!(r.unknown, Some(BotUnknown::TestDurations));
        assert_eq!(r.subject, ["api"]);
        assert_eq!(
            read("Did the deploy to staging work?").subject,
            ["deploy", "staging", "work"]
        );
    }

    /// AJ-E3825: a question about the user's own work always goes the
    /// grounded route; "which model are you" is told apart; a general
    /// question is neither.
    #[test]
    fn work_and_which_model_are_told_apart() {
        for work in [
            "Tell me about my session",
            "What needs me?",
            "Which sessions finished today?",
            "Welche Sitzungen sind fertig?",
            "Which account has the most room?",
        ] {
            assert!(read(work).work, "{work}");
        }
        for general in ["what is 3+5", "What is the capital of France?", "Hi!"] {
            let r = read(general);
            assert!(!r.work && !r.which_model, "{general}");
        }
        for which in [
            "what LLM model are you",
            "Which model are you?",
            "Welches Modell bist du?",
        ] {
            assert!(read(which).which_model, "{which}");
        }
        assert!(!read("Which model does my api session use?").which_model);
    }

    /// AJ-E3829: the maintainer's 0.5.3 questions. "out" and "of" never
    /// name an Account; a usage question is read as one; now and this
    /// computer are asked of the facts, never searched for.
    #[test]
    fn usage_now_and_this_computer_are_read() {
        let r = read("Which accounts are out of usage?");
        assert_eq!(r.usage, Some(Usage::Out));
        assert!(r.subject.is_empty(), "{:?}", r.subject);
        assert!(r.kinds.accounts && r.work);
        let r = read("When does my weekly limit reset?");
        assert_eq!(r.usage, Some(Usage::Resets(Some("weekly"))));
        assert!(r.subject.is_empty(), "{:?}", r.subject);
        assert_eq!(
            read("When does the 5-hour limit reset?").usage,
            Some(Usage::Resets(Some("five_hour")))
        );
        assert_eq!(
            read("Which account has the most room?").usage,
            Some(Usage::MostRoom)
        );
        let r = read("Which accounts are close to their limit?");
        assert_eq!(r.usage, Some(Usage::Near));
        assert!(r.subject.is_empty(), "{:?}", r.subject);
        assert_eq!(
            read("Which accounts hit the limit?").usage,
            Some(Usage::Out)
        );
        assert_eq!(read("How much of work did I use?").usage, None);
        for asked in [
            "What time is it?",
            "what day is it",
            "What's the date today?",
            "How much memory does this Mac have?",
            "How busy is my Mac?",
            "How is my Mac doing?",
            "Which chip does this computer have?",
            "Wie spät ist es?",
        ] {
            let r = read(asked);
            assert!(r.environment, "{asked}");
            assert!(!r.work && !r.help, "{asked}");
            assert!(
                r.subject.is_empty() && r.states.is_empty(),
                "{asked}: {r:?}"
            );
        }
        for work in [
            "What happened today?",
            "Which day had the most failures?",
            "What's running on my Mac?",
            "What did I ask you to remember?",
            "What time did the api session finish?",
        ] {
            assert!(!read(work).environment, "{work}");
        }
        assert_eq!(read("what's out of date in api").subject, ["date", "api"]);
    }

    #[test]
    fn greetings_code_work_and_remember_are_told_apart() {
        assert!(read("Hi!").help);
        assert!(read("what can you do?").help);
        assert!(read("Write me a function that parses dates").out_of_scope);
        assert_eq!(
            read("Remember: call web the api agent").remember.as_deref(),
            Some("call web the api agent")
        );
        assert_eq!(
            read("Merk dir: shop ist am wichtigsten")
                .remember
                .as_deref(),
            Some("shop ist am wichtigsten")
        );
    }
}
