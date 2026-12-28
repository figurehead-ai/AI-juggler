//! The free-text reader ⌘K's Search needs (ADR-0034 §6.6, the
//! harness's `chat.py` as a spec): what typed words ask about (states,
//! kinds, a time), the words that name its subject, and what AI Juggler
//! has no record for. English and German; no model.
//!
//! 0.5.11 (no keyword routing): moved out of [`crate::features::bot::question`]
//! into Search's private module, so Bot's loop can't reach it; Bot's
//! record tools fill the same [`Reading`] from the model's typed
//! arguments.

use crate::features::ai::kinds::Kind;
use crate::features::bot::dto::{BotState, BotUnknown};
use crate::features::bot::question::{Kinds, Reading, STOP, Usage, When, language, tokens};

/// What kind of ask the typed words are, besides their filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ask {
    /// Words that may name records.
    Records,
    /// A greeting or "what can you do".
    Help,
    /// Work Bot doesn't do ("write me a function").
    OutOfScope,
    /// "Remember …".
    Remember,
}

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

/// 0.5.11: whether `text` asks Bot not to forget something ("don't
/// forget …", "vergiss nicht …"): the remember cues that name forgetting.
pub(crate) fn asks_not_to_forget(text: &str) -> bool {
    let lower = text.to_lowercase().replace(['\u{2019}', '\u{2018}'], "'");
    REMEMBER
        .iter()
        .filter(|cue| cue.contains("forget") || cue.contains("vergiss"))
        .any(|cue| lower.contains(cue))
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

/// Reads a question typed into Search: its filter, and what kind of ask
/// it is.
#[must_use]
pub(crate) fn read(text: &str) -> (Reading, Ask) {
    let lang = language(text);
    if remember(text).is_some() {
        return (
            Reading {
                lang,
                ..Reading::default()
            },
            Ask::Remember,
        );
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
    reading.count = counts(&words, &lower, &reading);
    let asks_anything = !reading.states.is_empty()
        || reading.kinds.any()
        || reading.when != When::Any
        || reading.unknown.is_some();
    let ask = if !asks_anything
        && words.iter().all(|w| {
            HELP.contains(&w.as_str())
                || STOP.contains(&w.as_str())
                || matches!(w.as_str(), "can" | "you" | "kannst" | "du")
        }) {
        reading.subject.clear();
        Ask::Help
    } else if !asks_anything
        && words
            .first()
            .is_some_and(|w| CODE_WORK.contains(&w.as_str()))
    {
        Ask::OutOfScope
    } else {
        Ask::Records
    };
    (reading, ask)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::bot::dto::BotLang;

    /// 0.5.5's round: "open" and "ready" are states, an order word is no
    /// name, and "list my pools" is code's whole list.
    #[test]
    fn open_ready_order_and_list_are_read_by_code() {
        let (open, _) = read("which sessions are open right now");
        assert!(
            open.states.contains(&BotState::Working) && open.states.contains(&BotState::AsksYou)
        );
        assert!(!open.states.contains(&BotState::Ended));
        assert!(open.subject.is_empty(), "{:?}", open.subject);
        let (ready, _) = read("which task is ready");
        assert_eq!(ready.states, vec![BotState::Ready]);
        assert!(ready.subject.is_empty());
        assert!(read("which session started first").0.subject.is_empty());
        assert!(read("list my pools").0.count);
        assert!(read("list my tasks").0.count);
        assert!(
            !read("list the tasks in web").0.count,
            "narrowed: not the whole list"
        );
        assert!(!read("which pools are there").0.count);
    }

    /// 0.5.2 G59: a post's sentence (its quoted names too) isn't read.
    #[test]
    fn a_post_s_sentence_is_not_the_question() {
        let asked = "About this post: \u{201c}\u{201c}Fix the login\u{201d} finished in shop, in under a minute.\u{201d} did it finish cleanly?";
        let own = crate::features::bot::question::after_post(asked);
        assert_eq!(read(own).0.subject, ["cleanly"]);
    }

    #[test]
    fn states_kinds_and_time_come_from_the_question_s_own_words() {
        let (r, _) = read("What is blocked?");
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
        let (r, _) = read("What changed in shop yesterday?");
        assert_eq!(r.when, When::Yesterday);
        assert_eq!(r.subject, ["shop"]);
        let (r, _) = read("Welche Sitzungen sind heute fertig?");
        assert_eq!(r.lang, BotLang::De);
        assert_eq!(r.states, [BotState::Finished, BotState::Done]);
        assert!(r.kinds.sessions);
        assert_eq!(r.when, When::Today);
        assert!(r.subject.is_empty(), "{:?}", r.subject);
        assert_eq!(read("Was hängt gerade fest?").0.states, [BotState::Stuck]);
        assert!(read("Which account has the most room?").0.most_room);
    }

    #[test]
    fn what_ai_juggler_does_not_record_is_named() {
        let (r, _) = read("How long did the tests take in api?");
        assert_eq!(r.unknown, Some(BotUnknown::TestDurations));
        assert_eq!(r.subject, ["api"]);
        assert_eq!(
            read("Did the deploy to staging work?").0.subject,
            ["deploy", "staging", "work"]
        );
    }

    /// AJ-E3829: the maintainer's 0.5.3 questions. "out" and "of" never
    /// name an Account; a usage question is read as one.
    #[test]
    fn usage_questions_are_read() {
        let (r, _) = read("Which accounts are out of usage?");
        assert_eq!(r.usage, Some(Usage::Out));
        assert!(r.subject.is_empty(), "{:?}", r.subject);
        assert!(r.kinds.accounts);
        let (r, _) = read("When does my weekly limit reset?");
        assert_eq!(r.usage, Some(Usage::Resets(Some("weekly"))));
        assert!(r.subject.is_empty(), "{:?}", r.subject);
        assert_eq!(
            read("When does the 5-hour limit reset?").0.usage,
            Some(Usage::Resets(Some("five_hour")))
        );
        assert_eq!(
            read("Which account has the most room?").0.usage,
            Some(Usage::MostRoom)
        );
        let (r, _) = read("Which accounts are close to their limit?");
        assert_eq!(r.usage, Some(Usage::Near));
        assert!(r.subject.is_empty(), "{:?}", r.subject);
        assert_eq!(
            read("Which accounts hit the limit?").0.usage,
            Some(Usage::Out)
        );
        assert_eq!(read("How much of work did I use?").0.usage, None);
        assert_eq!(read("what's out of date in api").0.subject, ["date", "api"]);
    }

    #[test]
    fn greetings_code_work_and_remember_are_told_apart() {
        assert_eq!(read("Hi!").1, Ask::Help);
        assert_eq!(read("what can you do?").1, Ask::Help);
        assert_eq!(
            read("Write me a function that parses dates").1,
            Ask::OutOfScope
        );
        assert_eq!(read("Remember: call web the api agent").1, Ask::Remember);
        assert_eq!(read("Merk dir: shop ist am wichtigsten").1, Ask::Remember);
        assert_eq!(read("What is blocked?").1, Ask::Records);
    }
}
