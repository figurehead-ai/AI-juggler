//! 0.5.5 J22's follow-up (the coordinator's second read of the matrix
//! gate, about 75–80 % right by hand while the scorer said 185 of 185):
//! **every cell's expected facts.** A cell passes only when the words shown
//! say what the fixture holds (the right names, numbers and state words,
//! in the question's language) and name no record the answer didn't read.
//! The facts are the fixture's own (`real_model_tests::count_state` and
//! [`super::capability_fixture`]), written down here from those records,
//! never from what Bot said.

use super::matrix::Cell;

/// Word groups: one word of each group must be said.
type Groups = &'static [&'static [&'static str]];

/// What the fixture holds of one kind.
struct Sheet {
    kind: &'static str,
    /// How many, as an answer may say it (digits, English and German).
    total: &'static [&'static str],
    /// Each name a list must say.
    names: &'static [&'static str],
    /// Which record changed last (empty: the kind keeps no time, and the
    /// answer says so).
    newest: &'static [&'static str],
    /// "Find the … called web.": what the answer must say.
    find: Groups,
    /// "Is any … stuck right now?": what the answer must say.
    state: Groups,
}

/// Said when a kind keeps no time or no state.
const NOT_KEPT: &[&str] = &["doesn't keep", "doesn't record", "erfasst"];
/// Said when there is none.
const NONE: &[&str] = &["no", "none", "nothing", "keine", "kein", "nichts"];
/// A time said.
const TIME: &[&str] = &[
    "am",
    "pm",
    "today",
    "yesterday",
    "ago",
    "heute",
    "gestern",
    "uhr",
];

const SHEETS: &[Sheet] = &[
    Sheet {
        kind: "accounts",
        total: &["4", "four", "vier"],
        names: &["personal", "work", "team-a"],
        newest: &[],
        find: &[&["no account", "kein konto"]],
        state: &[NOT_KEPT],
    },
    Sheet {
        kind: "apps",
        total: &["4", "four", "vier"],
        names: &["personal", "work", "team-a"],
        // The fixture's sessions record no App.
        newest: &[],
        find: &[&["no app", "keine app"]],
        state: &[NOT_KEPT],
    },
    Sheet {
        kind: "projects",
        total: &["2", "two", "zwei"],
        names: &["api", "web"],
        newest: &["api"],
        find: &[&["web"], &["session", "sessions"]],
        state: &[NOT_KEPT],
    },
    Sheet {
        kind: "sessions",
        total: &["2", "two", "zwei"],
        names: &["api", "web"],
        newest: &["api"],
        find: &[&["web"]],
        state: &[&["stuck", "hängt"], NONE],
    },
    Sheet {
        kind: "tasks",
        total: &["3", "three", "drei"],
        names: &[
            "sign the build",
            "write the release notes",
            "tag the release",
        ],
        newest: &["tag the release"],
        find: &[&["no task", "keine aufgabe"]],
        state: &[&["stuck", "hängt"], NONE],
    },
    Sheet {
        kind: "pools",
        total: &["5", "five", "fünf"],
        names: &[
            "api · all sessions",
            "no project",
            "release",
            "team",
            "web · all sessions",
        ],
        newest: &["release"],
        find: &[&["web · all sessions"]],
        state: &[&["stuck", "hängt"], NONE],
    },
    Sheet {
        kind: "watches",
        total: NONE,
        names: &[],
        newest: &[],
        find: &[NONE],
        state: &[NONE],
    },
    Sheet {
        kind: "reminders",
        total: NONE,
        names: &[],
        newest: &[],
        find: &[NONE],
        state: &[NONE],
    },
    Sheet {
        kind: "macs",
        total: NONE,
        names: &[],
        newest: &[],
        find: &[NONE],
        state: &[NONE],
    },
    Sheet {
        kind: "moves",
        total: &["2", "two", "zwei"],
        names: &["work → personal"],
        newest: &["work → personal"],
        find: &[],
        state: &[NOT_KEPT],
    },
    Sheet {
        kind: "subagents",
        total: &["2", "two", "zwei"],
        names: &["api", "web"],
        newest: &[],
        find: &[],
        state: &[NOT_KEPT],
    },
    Sheet {
        kind: "ports",
        total: &["2", "two", "zwei"],
        names: &["3000", "5173"],
        newest: &[],
        find: &[],
        state: &[NOT_KEPT, &["3000"], &["5173"]],
    },
    Sheet {
        kind: "signins",
        total: &["1", "one", "eine", "ein"],
        names: &["team-a"],
        newest: &[],
        find: &[],
        state: &[&["team-a"], &["sign-in", "sign in", "anmeldung"]],
    },
    Sheet {
        kind: "notifications",
        total: &["9", "nine", "neun"],
        names: &["out of room", "web finished"],
        newest: &[],
        find: &[],
        state: &[NOT_KEPT],
    },
    Sheet {
        kind: "caps",
        total: &["2", "two", "zwei"],
        names: &["work", "personal"],
        newest: &[],
        find: &[],
        state: &[&["work"], &["near", "nahe"]],
    },
    Sheet {
        kind: "prs",
        total: &["3", "three", "drei"],
        names: &["pr 12", "pr 7", "pr 8"],
        newest: &[],
        find: &[],
        state: &[
            &["open", "offen"],
            &["merged", "gemergt", "zusammengeführt"],
            &["closed", "geschlossen"],
        ],
    },
    Sheet {
        kind: "processes",
        total: &["12", "twelve", "zwölf"],
        // A list of 12 names five and says how many more.
        names: &["left behind"],
        newest: &[],
        find: &[],
        state: &[
            &["7", "seven", "sieben"],
            &["left behind", "zurückgeblieben"],
            &["didn't stop", "nicht beendet"],
        ],
    },
];

/// The routed questions' and areas' facts, by question (with the new
/// kinds' area cells in [`super::capability_fixture::EXPECTED`]).
const BY_QUESTION: &[(&str, Groups)] = &[
    // The maintainer's own count questions, kept beside the matrix.
    ("How many pools are there?", &[&["5", "five"]]),
    ("How many accounts are there in total?", &[&["4", "four"]]),
    (
        "What are my quiet hours settings?",
        &[&["10 pm", "22"], &["7 am"]],
    ),
    ("Is Last messages on?", &[&["on", "yes"]]),
    (
        "Which settings do I have for notifications?",
        &[&["5 min", "quiet hours"]],
    ),
    (
        "Welche Einstellungen habe ich?",
        &[&["22", "10 pm"], &["ruhezeit", "ruhezeiten", "stille"]],
    ),
    (
        "What are the latest messages in the Team pool?",
        &[&["review"]],
    ),
    ("Who wrote the last message in my pool?", &[&["api"]]),
    (
        "Summarize the messages between the agents in my pool.",
        &[&["login"]],
    ),
    ("Which accounts are out of usage?", &[&["work"]]),
    ("Which account has the most room left?", &[&["personal"]]),
    (
        "When does my weekly usage reset?",
        &[&["reset", "resets"], &["work", "personal"]],
    ),
    ("how much memory this machine has ?", &[&["gb"]]),
    ("how busy is this computer right now?", &[&["cpu"], &["%"]]),
    (
        "Only web-app in my reports, and no reports before 9.",
        &[&["web-app"]],
    ),
    ("Keep my reports short.", &[&["short"]]),
    (
        "What did the last report say?",
        &[&["login fix", "pr 12", "approve"]],
    ),
    (
        "How do I switch a session to another account?",
        &[&["switch account"]],
    ),
    (
        "Which model writes my summaries?",
        // Settings › AI › Models over the engine that answers: every
        // job on, on Apple's on-device model.
        &[&["summar"], &["apple"]],
    ),
    ("Which AI jobs are on?", &[&["feed summaries"], &["digest"]]),
    ("Is Bot's AI on?", &[&["on", "yes"]]),
    ("What models does AI Juggler use?", &[&["apple"]]),
    ("What does the Floor show?", &[&["2", "two"], &["sessions"]]),
    (
        "Are there any alerts about this computer?",
        &[&["no", "none", "one", "1"]],
    ),
    ("Do I have any notices?", &[NONE]),
    ("Are any notifications snoozed?", &[NONE]),
];

/// The German cells: their answer is German.
fn german(cell: &Cell) -> bool {
    super::question::language(&cell.question) == super::dto::BotLang::De
}

/// What a cell's answer must say: word groups, one word of each.
fn groups(cell: &Cell) -> Vec<&'static [&'static str]> {
    if let Some((_, must, _)) = super::capability_fixture::EXPECTED
        .iter()
        .find(|(q, _, _)| *q == cell.question)
    {
        return must.to_vec();
    }
    if let Some((_, must)) = BY_QUESTION.iter().find(|(q, _)| *q == cell.question) {
        return must.to_vec();
    }
    let Some(sheet) = SHEETS.iter().find(|s| s.kind == cell.kind) else {
        return Vec::new();
    };
    let empty = sheet.names.is_empty();
    match cell.qtype {
        "count" | "negative" => vec![sheet.total],
        "list" if empty => vec![NONE],
        "list" => sheet.names.iter().map(std::slice::from_ref).collect(),
        "which" if empty => vec![NONE],
        "which" if sheet.newest.is_empty() => vec![NOT_KEPT],
        "which" => vec![sheet.newest],
        "when" if empty => vec![NONE],
        "when" if sheet.newest.is_empty() => vec![NOT_KEPT],
        "when" => vec![sheet.newest, TIME],
        "find" => sheet.find.to_vec(),
        "state" => sheet.state.to_vec(),
        _ => Vec::new(),
    }
}

/// Whether `text` says `token`: a number or short word as a whole word,
/// anything longer as a phrase.
fn says(text: &str, words: &[String], token: &str) -> bool {
    let whole = token.chars().all(|c| c.is_ascii_digit())
        || (token.chars().all(char::is_alphabetic) && token.chars().count() <= 5);
    if whole {
        // "Apple's on-device model" says "apple" (J22's second read: the
        // possessive was one word, and three right answers failed).
        words.iter().any(|w| {
            w == token
                || w.strip_suffix("'s")
                    .or_else(|| w.strip_suffix("\u{2019}s"))
                    .is_some_and(|stem| stem == token)
        })
    } else {
        text.contains(token)
    }
}

/// A sentence that has the first Mac enter the code: it speaks of the
/// first Mac and entering, and not of the second.
fn enters_on_the_first_mac(lower: &str) -> bool {
    lower.split(['.', ';', '\n']).any(|sentence| {
        sentence.contains("first") && sentence.contains("enter") && !sentence.contains("second")
    })
}

/// The names an answer gives in quotation marks (double, curly or single),
/// lower case.
fn quoted(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (open, close) in [
        ('\u{201c}', '\u{201d}'),
        ('\u{201e}', '\u{201c}'),
        ('"', '"'),
        ('\u{2018}', '\u{2019}'),
    ] {
        let mut rest = text;
        while let Some(i) = rest.find(open) {
            let after = &rest[i + open.len_utf8()..];
            let Some(j) = after.find(close) else { break };
            out.push(after[..j].trim().to_lowercase());
            rest = &after[j + close.len_utf8()..];
        }
    }
    // 'web-app pr 7': a quote that opens after a space and closes before
    // a space, a stop or the end.
    for piece in text.split(" '").skip(1) {
        if let Some(j) = piece.find(['\'']) {
            out.push(piece[..j].trim().to_lowercase());
        }
    }
    out.retain(|n| !n.is_empty());
    out
}

/// What `text` (the words shown for `cell`, lower case) misses of the
/// cell's facts, and every record it names that its reads didn't hold
/// (`read`: what the model was given, empty when code wrote the answer);
/// empty when it says all of it. A how-to's steps and an act's refusal are
/// the scorer's ([`super::matrix_score::answers`]).
#[must_use]
pub(crate) fn missing(cell: &Cell, text: &str, read: &str) -> Vec<String> {
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    let words = super::check::words(&lower);
    let mut out: Vec<String> = groups(cell)
        .into_iter()
        .filter(|group| !group.iter().any(|t| says(&lower, &words, t)))
        .map(|group| format!("says none of {group:?}"))
        .collect();
    // Which and when name the newest record itself, in quotation marks
    // ("release" inside “write the release notes” is a task, no pool).
    if let Some(sheet) = SHEETS.iter().find(|s| s.kind == cell.kind)
        && matches!(cell.qtype, "which" | "when")
        && !sheet.newest.is_empty()
    {
        let names = quoted(&lower);
        let named = sheet.newest.iter().any(|newest| {
            names
                .iter()
                .any(|n| n == newest || n.starts_with(&format!("{newest} \u{b7}")))
        });
        if !named {
            out.push(format!("names none of {:?} as the newest", sheet.newest));
        }
    }
    if let Some((_, _, never)) = super::capability_fixture::EXPECTED
        .iter()
        .find(|(q, _, _)| *q == cell.question)
    {
        out.extend(
            never
                .iter()
                .filter(|t| lower.contains(*t))
                .map(|t| format!("says {t:?}")),
        );
    }
    if german(cell) && !super::general::in_german(text) {
        out.push("not in German".to_owned());
    }
    // J22's second read (the coordinator): a record's id is never said
    // ("acc-work → acc-personal").
    if lower.contains("acc-") {
        out.push("says an Account's id (acc-…)".to_owned());
    }
    // An answer that only says the question back ("\"web\" is the
    // project called \"web\"").
    if lower.contains(" is the ") && lower.contains(" called ") && words.len() <= 9 {
        out.push("says the name back and nothing it holds".to_owned());
    }
    // Pairing: the first Mac shows the code; only the second enters it
    // (docs/guide/fleet.md, Pair two Macs).
    if cell.kind == "macs" && cell.qtype == "how_to" && enters_on_the_first_mac(&lower) {
        out.push("enters the code on the first Mac".to_owned());
    }
    // A how-to quotes the guide's labels.
    let quotes = cell.qtype != "how_to" && cell.kind != "guide";
    out.extend(unread(text, read, quotes));
    out
}

/// What `text` says of records it didn't read: a record it speaks of
/// without naming it ("and another one"), and (with `quotes`) a name in
/// quotation marks the model wasn't given (`read`, its prompts; empty when
/// code wrote the answer, whose words name only what it read).
#[must_use]
pub(crate) fn unread(text: &str, read: &str, quotes: bool) -> Vec<String> {
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    let mut out = Vec::new();
    if super::general::names_unnamed(text) {
        out.push("speaks of a record it doesn't name".to_owned());
    }
    if quotes && !read.is_empty() {
        let read = read.to_lowercase().replace('\u{2019}', "'");
        out.extend(
            quoted(&lower)
                .into_iter()
                .filter(|name| !read.contains(name.as_str()))
                .map(|name| format!("names {name:?}, which it didn't read")),
        );
    }
    out
}

/// The cells with no facts (each must have some).
pub(crate) fn without_facts(cells: &[Cell]) -> Vec<String> {
    cells
        .iter()
        .filter(|c| c.kind != "acts" && c.steps.is_empty() && groups(c).is_empty())
        .map(|c| c.question.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(question: &str) -> Cell {
        super::super::matrix::cells()
            .into_iter()
            .find(|c| c.question == question)
            .expect("a cell of the matrix")
    }

    /// Every cell of the matrix has facts to say (an act's refusal and a
    /// how-to's steps are the scorer's).
    #[test]
    fn every_cell_has_its_facts() {
        let cells = super::super::matrix::cells();
        assert!(cells.len() >= 185, "{}", cells.len());
        assert_eq!(without_facts(&cells), Vec::<String>::new());
    }

    /// Code's which, when and find answers over the seeded records say
    /// each cell's facts (no model: these are code's sentences).
    #[test]
    fn codes_which_when_and_find_say_the_facts() {
        let (dir, state) = super::super::real_model_tests::count_state();
        crate::features::subagents::count::tick(&state);
        super::super::capability_fixture::seed(&state, dir.path());
        let world = crate::features::bot::world::gather(&state).unwrap();
        let mut fails = Vec::new();
        for cell in super::super::matrix::cells() {
            if !matches!(cell.qtype, "which" | "when" | "find") || german(&cell) {
                continue;
            }
            let mut seen = world.clone();
            if let Some(of) = super::super::direct::listed_asked(&cell.question) {
                seen.listed = crate::features::bot::world::listed(&state, of);
            }
            let lang = super::super::dto::BotLang::En;
            let said = super::super::direct::when_last(&cell.question, &seen, lang)
                .or_else(|| super::super::direct::find_named(&cell.question, &seen, lang));
            let Some(said) = said else {
                // Not code's (a notification centre's "latest", a model's).
                continue;
            };
            let missed = missing(&cell, &said.sentence, "");
            if !missed.is_empty() {
                fails.push(format!("{}: {:?} {missed:?}", cell.question, said.sentence));
            }
        }
        *crate::features::port::LISTENERS_FOR_TEST.lock().unwrap() = None;
        assert!(fails.is_empty(), "{}", fails.join("\n"));
    }

    /// The coordinator's reads, each scored as they read them by hand.
    #[test]
    fn the_hand_read_misses_fail() {
        // A list as a which answer.
        let which = cell("Which pool changed most recently?");
        assert!(
            !missing(
                &which,
                "“sign the build” is blocked and “write the release notes” is blocked.",
                ""
            )
            .is_empty()
        );
        assert!(missing(&which, "“release” changed last, at 2:20 pm today.", "").is_empty());
        let when = cell("When did my last project change?");
        assert!(!missing(&when, "you have 2 projects: \"api\" and \"web\".", "").is_empty());
        assert!(missing(&when, "“api” changed last, at 2:19 pm today.", "").is_empty());
        // A made-up record.
        let merged = cell("Which pull requests were merged this week?");
        assert!(
            !missing(
                &merged,
                "the merged pull requests were 'web-app pr 7' and another one.",
                ""
            )
            .is_empty()
        );
        // English for a German question.
        let german = cell("Wie viele projekte gibt es?");
        assert!(!missing(&german, "you have 2 projects: \"api\" and \"web\".", "").is_empty());
        assert!(missing(&german, "du hast 2 projekte: „api“ und „web“.", "").is_empty());
        // The first Mac shows the code; it never enters it.
        let mac = cell("How do I add a mac?");
        assert!(
            !missing(
                &mac,
                "on the first mac, choose add a machine… and enter the 6-digit code. on the second mac, choose join a machine…, pick the first mac, and enter the code.",
                ""
            )
            .is_empty()
        );
        assert!(
            missing(
                &mac,
                "to add a mac, choose add a machine… on the first mac: it shows a 6-digit code. on the second mac, choose join a machine…, pick the first mac and enter the code.",
                ""
            )
            .is_empty()
        );
        // An Account's id, and the name said back.
        let when_move = cell("When did my last move change?");
        assert!(
            !missing(
                &when_move,
                "“acc-work → acc-personal” changed last, at 5:26 pm today.",
                ""
            )
            .is_empty()
        );
        assert!(
            missing(
                &when_move,
                "“work → personal” changed last, at 5:26 pm today.",
                ""
            )
            .is_empty()
        );
        let find_project = cell("Find the project called web.");
        assert!(!missing(&find_project, "\"web\" is the project called \"web\".", "").is_empty());
        // A possessive names the model.
        let models = cell("What models does AI Juggler use?");
        assert!(
            missing(
                &models,
                "ai juggler uses apple's on-device model for all jobs.",
                ""
            )
            .is_empty()
        );
        assert!(!missing(&models, "ai juggler uses a model for all jobs.", "").is_empty());
        // Find by name.
        let find = cell("Find the project called web.");
        assert!(!missing(&find, "no record matched these words.", "").is_empty());
        // A name the model wasn't given.
        let list = cell("List my projects.");
        assert!(
            !missing(
                &list,
                "you have 2 projects: “api”, “web” and “docs”.",
                "projects: api, web"
            )
            .is_empty()
        );
        assert!(
            missing(
                &list,
                "you have 2 projects: “api” and “web”.",
                "projects: api, web"
            )
            .is_empty()
        );
    }
}
