//! The bank's questions read from its own files (`docs/qa/bot-personas/`),
//! so every one is asked word for word, typos kept, and an edit to the
//! bank is what the next run asks.
//!
//! - **must-pass** (`must-pass.md`): each item on each persona and screen
//!   its "Fixtures · screens" cell names, one topic each; an item asked
//!   "after" another turn gets that turn first, in the same topic.
//! - **conversations** (each persona's "Conversations"): every turn in
//!   one topic, on the screen its heading names.
//! - **singles** and **mood** (each persona's tables): one topic each.

/// Where a topic is asked from, as the window tells Bot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Screen {
    /// Home, all posts.
    Home,
    /// Home filtered to Bot reports.
    Reports,
    /// The Bot page with nothing selected.
    Bot,
    /// What Bot remembers (inside the Bot page).
    Memory,
    /// A header screen by its label ("Accounts", "Processes", "This Mac").
    Named(String),
    /// Pools.
    Pools,
    /// One pool's page.
    Pool(String),
    /// One session's page.
    Session(String),
}

impl Screen {
    /// The bank's words for a screen ("Session (blog-rss)", "Session:
    /// billing-migration", "Pools: Release 3.2", "This Mac (Processes)").
    pub(crate) fn parse(text: &str) -> Self {
        let text = text.trim().trim_end_matches('.');
        let inner = |t: &str| {
            t.split_once(['(', ':'])
                .map(|(_, rest)| rest.trim().trim_end_matches(')').trim().to_owned())
        };
        match text {
            "Home" => Self::Home,
            "Reports" => Self::Reports,
            "Bot" => Self::Bot,
            "Memory" => Self::Memory,
            "Pools" => Self::Pools,
            "This Mac (Processes)" => Self::Named("Processes".to_owned()),
            t if t.starts_with("Session") => Self::Session(inner(t).unwrap_or_default()),
            t if t.starts_with("Pools") => Self::Pool(inner(t).unwrap_or_default()),
            t => Self::Named(t.to_owned()),
        }
    }

    /// As the bank says it.
    pub(crate) fn label(&self) -> String {
        match self {
            Self::Home => "Home".to_owned(),
            Self::Reports => "Reports".to_owned(),
            Self::Bot => "Bot".to_owned(),
            Self::Memory => "Memory".to_owned(),
            Self::Pools => "Pools".to_owned(),
            Self::Named(name) => name.clone(),
            Self::Pool(name) => format!("Pool ({name})"),
            Self::Session(name) => format!("Session ({name})"),
        }
    }
}

/// One topic to ask: its turns in order, on one screen, on one persona.
#[derive(Clone, Debug)]
pub(crate) struct Case {
    /// `must`, `conversation`, `single` or `mood`.
    pub set: &'static str,
    /// The bank's id (`5`, `M-C1`, `D12`, `Angry`).
    pub id: String,
    /// The persona whose fixture it runs on.
    pub persona: &'static str,
    /// Its screen.
    pub screen: Screen,
    /// The turns, verbatim.
    pub turns: Vec<String>,
    /// 0.5.9: what the store must hold after the turns (a must-pass row's
    /// **Stored:**), read by code, never from the reply's words.
    pub stored: Option<Stored>,
    /// 0.5.11 (D-200): the row's key for the gate's scorer; `None` for the
    /// persona files' own questions, which are read, not scored.
    pub key: Option<Key>,
}

/// 0.5.11 (D-200, the gate scores every row): what a scored row's answer
/// must say and what fails it, in the bank file's words, and whether it
/// is a complaint row, where any failure blocks the release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Key {
    /// Its "Must say" cell.
    pub must: String,
    /// Its "Fails if" cell.
    pub fails_if: String,
    /// One of the rows the header's **Complaint rows** line names.
    pub complaint: bool,
}

impl Key {
    /// The key of a row's `rest` cells (Must say, Fails if).
    pub(crate) fn of(id: &str, rest: &[String], complaints: &[String]) -> Self {
        Self {
            must: rest.first().cloned().unwrap_or_default(),
            fails_if: rest.get(1).cloned().unwrap_or_default(),
            complaint: complaints.iter().any(|c| c == id),
        }
    }
}

/// The rows a file's **Complaint rows** line names (`1–8, 42, 65`), as
/// ids; empty when it has none.
pub(crate) fn complaints(text: &str) -> Vec<String> {
    let Some(line) = text.lines().find(|l| l.starts_with("**Complaint rows**")) else {
        return Vec::new();
    };
    let list = line.rsplit_once("):").map_or(line, |(_, l)| l);
    let mut out = Vec::new();
    for part in list.trim().trim_end_matches('.').split(',') {
        let part = part.trim();
        if let Some((a, b)) = part.split_once('\u{2013}') {
            if let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>()) {
                out.extend((a..=b).map(|n| n.to_string()));
            }
        } else if !part.is_empty() {
            out.push(part.to_owned());
        }
    }
    out
}

/// A must-pass row's expectation on what Bot stored (0.5.9, rows 63–64):
/// a key's note and its value, read from the store after the row's turns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Stored {
    /// The key's current note holds this value (its payload's `value`).
    Is {
        /// The memory key (`lang:user`).
        key: String,
        /// Its value (`de`).
        value: String,
    },
    /// The key holds nothing.
    Absent {
        /// The memory key.
        key: String,
    },
}

impl Stored {
    /// The marker in a row's "Must say": "**Stored:** `key` = `value`" or
    /// "**Stored:** no `key`".
    const MARK: &'static str = "**Stored:** ";

    /// The expectation `cell` states, if any.
    fn parse(cell: &str) -> Option<Self> {
        let (_, rest) = cell.split_once(Self::MARK)?;
        let ticked = |text: &str| -> Option<(String, String)> {
            let (_, after) = text.split_once('`')?;
            let (inside, rest) = after.split_once('`')?;
            Some((inside.to_owned(), rest.to_owned()))
        };
        if let Some(absent) = rest.strip_prefix("no ") {
            let (key, _) = ticked(absent)?;
            return Some(Self::Absent { key });
        }
        let (key, rest) = ticked(rest)?;
        let rest = rest.trim_start().strip_prefix('=')?;
        let (value, _) = ticked(rest)?;
        Some(Self::Is { key, value })
    }

    /// Whether `state`'s store holds it: `Err` says what it holds instead.
    pub(crate) fn holds(&self, state: &crate::state::AppState) -> Result<(), String> {
        let key = match self {
            Self::Is { key, .. } | Self::Absent { key } => key,
        };
        let storage = state
            .storage
            .lock()
            .map_err(|_| "the store is poisoned".to_owned())?;
        let held = storage
            .memory()
            .current(key)
            .map_err(|e| format!("{key}: {e}"))?
            .map(|record| {
                record
                    .payload
                    .get("value")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .to_owned()
            });
        match (self, held) {
            (Self::Is { value, .. }, Some(got)) if got == *value => Ok(()),
            (Self::Absent { .. }, None) => Ok(()),
            (Self::Is { value, .. }, got) => {
                Err(format!("{key} should hold {value:?}, holds {got:?}"))
            }
            (Self::Absent { .. }, Some(got)) => {
                Err(format!("{key} should be empty, holds {got:?}"))
            }
        }
    }

    /// As the review file says it.
    pub(crate) fn label(&self) -> String {
        match self {
            Self::Is { key, value } => format!("{key} = {value}"),
            Self::Absent { key } => format!("no {key}"),
        }
    }
}

pub(crate) const MUST_PASS: &str =
    include_str!("../../../../../../docs/qa/bot-personas/must-pass.md");
const FILES: [(&str, char, &str); 5] = [
    (
        "maya",
        'M',
        include_str!("../../../../../../docs/qa/bot-personas/maya.md"),
    ),
    (
        "devon",
        'D',
        include_str!("../../../../../../docs/qa/bot-personas/devon.md"),
    ),
    (
        "priya",
        'P',
        include_str!("../../../../../../docs/qa/bot-personas/priya.md"),
    ),
    (
        "rosa",
        'R',
        include_str!("../../../../../../docs/qa/bot-personas/rosa.md"),
    ),
    (
        "sam",
        'S',
        include_str!("../../../../../../docs/qa/bot-personas/sam.md"),
    ),
];

/// Item 16 reads "after Bot suggests Personal Max for billing-migration":
/// the turns of M-C1 that lead there, word for word.
const BEFORE_16: [&str; 3] = ["work just died", "how long", "and the other one?"];

/// A table row's cells (`| a | b |` → `["a", "b"]`).
pub(super) fn cells(line: &str) -> Option<Vec<String>> {
    let line = line.trim();
    let body = line.strip_prefix('|')?.strip_suffix('|')?;
    Some(body.split('|').map(|c| c.trim().to_owned()).collect())
}

/// The persona a fixture word names ("Maya", "Sam (empty)", "Any").
fn persona_of(word: &str) -> Option<&'static str> {
    let word = word.split('(').next().unwrap_or("").trim().to_lowercase();
    match word.as_str() {
        "any" => Some("maya"),
        // 0.5.11 (D-200): rows 74 and 76 to 87 named fixtures the bank
        // didn't know, and dropped out with no word.
        "the gate's first fixture" => Some("gate"),
        "maintainer" => Some("maintainer"),
        other => FILES.iter().map(|(p, _, _)| *p).find(|p| *p == other),
    }
}

/// The text between the first pair of straight quotes.
fn quoted(text: &str) -> Option<String> {
    let (_, rest) = text.split_once('"')?;
    let (inside, _) = rest.split_once('"')?;
    Some(inside.to_owned())
}

/// What a person types in a mood row: its `code` spans and quoted parts,
/// in order, each a line (`\n` as written is a line break).
fn typed(cell: &str) -> String {
    let mut out = Vec::new();
    let mut rest = cell;
    while let Some(start) = rest.find(['`', '"']) {
        let mark = &rest[start..=start];
        let after = &rest[start + 1..];
        let Some(end) = after.find(mark) else { break };
        out.push(after[..end].replace("\\n", "\n"));
        rest = &after[end + 1..];
    }
    if out.is_empty() {
        cell.to_owned()
    } else {
        out.join("\n")
    }
}

/// The must-pass items.
fn must_pass() -> Vec<Case> {
    let mut by_item: Vec<(String, Vec<String>)> = Vec::new();
    let mut out = Vec::new();
    let complaints = complaints(MUST_PASS);
    for row in MUST_PASS.lines().filter_map(cells) {
        let [id, question, places, rest @ ..] = row.as_slice() else {
            continue;
        };
        if id.parse::<u32>().is_err() {
            continue;
        }
        // 0.5.9 (AJ-E3878, rows 56–62): a report row has no question ("(no
        // question: …)", "(the same report)"); the report day's own
        // replay and real-model run judge it, never a question to Bot.
        if question.starts_with('(') {
            continue;
        }
        let mut turns: Vec<String> = Vec::new();
        let asked = if let Some((first, then)) = question.split_once(" \u{2192} then ") {
            turns.push(first.trim().to_owned());
            quoted(then).unwrap_or_else(|| then.trim().to_owned())
        } else if let Some((asked, why)) = question.split_once(" (") {
            // 0.5.11 (the coordinator's ruling): "(after 51)" carries row
            // 51's turns too, as "(right after 18)" does: row 52's "open
            // it" was asked with nothing before it to name what "it" is.
            if let Some(n) = why
                .strip_prefix("right after ")
                .or_else(|| why.strip_prefix("after "))
                .and_then(|w| w.trim_end_matches(')').parse::<u32>().ok())
            {
                let before = by_item.iter().find(|(i, _)| *i == n.to_string());
                turns.extend(before.map(|(_, t)| t.clone()).unwrap_or_default());
            } else if let Some(before) = quoted(why) {
                turns.push(before);
            } else if id == "16" {
                turns.extend(BEFORE_16.iter().map(|t| (*t).to_owned()));
            }
            asked.trim().to_owned()
        } else {
            question.clone()
        };
        turns.push(asked);
        by_item.push((id.clone(), turns.clone()));
        let stored = rest.first().and_then(|must| Stored::parse(must));
        let key = Key::of(id, rest, &complaints);
        for part in places.split(". ") {
            let Some((who, screens)) = part.split_once(" \u{b7} ") else {
                continue;
            };
            for persona in who.split(',').filter_map(persona_of) {
                for screen in screens.split(',') {
                    out.push(Case {
                        set: "must",
                        id: id.clone(),
                        persona,
                        screen: Screen::parse(screen),
                        turns: turns.clone(),
                        stored: stored.clone(),
                        key: Some(key.clone()),
                    });
                }
            }
        }
        // 0.5.11 (D-200): every row on the long-running fixture too, from
        // the Bot page, judged by its intent against that fixture's truth.
        out.push(Case {
            set: "must",
            id: id.clone(),
            persona: "longrun",
            screen: Screen::Bot,
            turns,
            stored,
            key: Some(key),
        });
    }
    out
}

/// One persona's conversations, singles and mood rows.
fn persona_cases(persona: &'static str, letter: char, text: &str) -> Vec<Case> {
    let mut out: Vec<Case> = Vec::new();
    let mut section = "";
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            section = if heading.starts_with("Single") {
                "single"
            } else if heading.starts_with("Conversations") {
                "conversation"
            } else if heading.starts_with("Mood") {
                "mood"
            } else {
                ""
            };
            continue;
        }
        match section {
            "conversation" => {
                if let Some(head) = line.strip_prefix("**").and_then(|l| l.strip_suffix("**")) {
                    let id = head.split(" \u{b7} ").next().unwrap_or(head).to_owned();
                    let screen = head.rsplit_once('(').map_or(Screen::Home, |(_, s)| {
                        Screen::parse(s.trim_end_matches(')'))
                    });
                    out.push(Case {
                        set: "conversation",
                        id,
                        persona,
                        screen,
                        turns: Vec::new(),
                        stored: None,
                        key: None,
                    });
                } else if line.chars().next().is_some_and(|c| c.is_ascii_digit())
                    && let Some(turn) = quoted(line)
                    && let Some(case) = out.last_mut().filter(|c| c.set == "conversation")
                {
                    case.turns.push(turn);
                }
            }
            "single" => {
                if let Some(row) = cells(line)
                    && let [id, typed_words, _, screen, ..] = row.as_slice()
                    && id.starts_with(letter)
                    && id[1..].parse::<u32>().is_ok()
                {
                    out.push(Case {
                        set: "single",
                        id: id.clone(),
                        persona,
                        screen: Screen::parse(screen),
                        turns: vec![typed_words.clone()],
                        stored: None,
                        key: None,
                    });
                }
            }
            "mood" => {
                if let Some(row) = cells(line)
                    && let [case, words, ..] = row.as_slice()
                    && !case.starts_with('-')
                    && case != "Case"
                {
                    out.push(Case {
                        set: "mood",
                        id: case.clone(),
                        persona,
                        screen: Screen::Home,
                        turns: vec![typed(words)],
                        stored: None,
                        key: None,
                    });
                }
            }
            _ => {}
        }
    }
    out
}

/// Every case of the bank, must-pass first, then each persona's, then
/// Bot memory v2's (`memory`).
pub(crate) fn all() -> Vec<Case> {
    let mut out = must_pass();
    for (persona, letter, text) in FILES {
        out.extend(persona_cases(persona, letter, text));
    }
    // 0.5.10 (AJ-E3888): Bot memory v2's rows, from their own file.
    out.extend(super::memory_rows::cases());
    out
}

/// The bank reads its files whole: 82 must-pass items asked on their
/// screens and on the long-running fixture (rows 56–62 are the report
/// day's, judged by its own run; rows 63–65 are judged by what Bot
/// stored, too),
/// 27 conversations of 113 turns, 156 single questions, 16 mood rows.
#[test]
fn the_bank_is_read_whole_and_verbatim() {
    let cases = all();
    let of = |set: &str| cases.iter().filter(|c| c.set == set).collect::<Vec<_>>();
    let items: std::collections::BTreeSet<&str> =
        of("must").iter().map(|c| c.id.as_str()).collect();
    assert_eq!(items.len(), 82, "{items:?}");
    assert!(
        !items
            .iter()
            .any(|id| id.parse::<u32>().is_ok_and(|n| (56..=62).contains(&n))),
        "a report row is never asked as a question"
    );
    // 0.5.9: rows 63–65 carry their expectation on the store, and no
    // other row does.
    let stored: Vec<(&str, &Stored)> = of("must")
        .iter()
        .filter(|c| c.persona != "longrun")
        .filter_map(|c| c.stored.as_ref().map(|s| (c.id.as_str(), s)))
        .collect();
    assert_eq!(
        stored,
        [
            (
                "63",
                &Stored::Is {
                    key: "lang:user".into(),
                    value: "de".into()
                }
            ),
            (
                "64",
                &Stored::Absent {
                    key: "lang:user".into()
                }
            ),
            (
                "65",
                &Stored::Is {
                    key: "name:user".into(),
                    value: "Rosa".into()
                }
            ),
        ]
    );
    let german = of("must").into_iter().find(|c| c.id == "63").unwrap();
    assert_eq!(german.turns, ["Antworte mir bitte auf Deutsch"]);
    assert_eq!((german.persona, &german.screen), ("rosa", &Screen::Bot));
    assert_eq!(
        MUST_PASS
            .lines()
            .filter(|l| l.contains("Rosa (report day"))
            .count(),
        7,
        "the report day's rows are in the bank's file"
    );
    let conversations = of("conversation");
    assert_eq!(conversations.len(), 27);
    assert_eq!(
        conversations.iter().map(|c| c.turns.len()).sum::<usize>(),
        113
    );
    assert_eq!(of("single").len(), 156);
    assert_eq!(of("mood").len(), 16);
    // Typos kept; the context turns come first in the same topic.
    let wating = of("must").into_iter().find(|c| c.id == "26").unwrap();
    assert_eq!(wating.turns, ["whats wating on me"]);
    let forget = of("must").into_iter().find(|c| c.id == "19").unwrap();
    assert_eq!(
        forget.turns,
        [
            "remember: call blog-rss the feed thing",
            "is the feed thing done?",
            "forget that"
        ]
    );
    let open = of("must").into_iter().find(|c| c.id == "52").unwrap();
    assert_eq!(
        open.turns,
        ["which account has the most usage left", "open it"]
    );
    let other = of("must").into_iter().find(|c| c.id == "14").unwrap();
    assert_eq!(
        other.turns,
        ["how much room on work max", "and the other one?"]
    );
    assert_eq!(other.screen, Screen::Named("Accounts".to_owned()));
    let wall = conversations.iter().find(|c| c.id == "M-C1").unwrap();
    assert_eq!(wall.screen, Screen::Session("billing-migration".to_owned()));
    assert!(
        of("must")
            .iter()
            .all(|c| c.screen != Screen::Named(String::new()))
    );
}

/// 0.5.11 (D-200, the gate scores every row): every numbered must-pass
/// row is a scored case on at least one fixture and on the long-running
/// one, or a report row the report day's own run judges; every Bot memory
/// v2 row (V1 to V7) is a case; the header's count is the rows'; the
/// complaint rows are rows. Before this, rows 74 and 76 to 87 named
/// fixtures the bank didn't know and dropped out with no word.
#[test]
fn every_must_pass_row_is_scored() {
    let cases = all();
    let mut rows = Vec::new();
    let mut unscored = Vec::new();
    for row in MUST_PASS.lines().filter_map(cells) {
        let [id, question, ..] = row.as_slice() else {
            continue;
        };
        if id.parse::<u32>().is_err() {
            continue;
        }
        rows.push(id.clone());
        if question.starts_with('(') {
            continue;
        }
        let on = |persona: &str| {
            cases.iter().any(|c| {
                c.set == "must"
                    && &c.id == id
                    && (persona.is_empty() || c.persona == persona)
                    && c.key.is_some()
            })
        };
        let fixtures = cases
            .iter()
            .filter(|c| c.set == "must" && &c.id == id && c.persona != "longrun")
            .count();
        if fixtures == 0 || !on("longrun") {
            unscored.push(id.clone());
        }
    }
    assert!(unscored.is_empty(), "rows scored nowhere: {unscored:?}");
    let head: usize = MUST_PASS
        .lines()
        .next()
        .and_then(|l| l.rsplit_once('(')?.1.strip_suffix(')')?.parse().ok())
        .unwrap();
    assert_eq!(rows.len(), head, "the header's count is the rows'");
    let complaints = complaints(MUST_PASS);
    assert!(complaints.len() >= 10, "{complaints:?}");
    assert!(
        complaints.iter().all(|c| rows.contains(c)),
        "every complaint row is a row: {complaints:?}"
    );
    assert!(
        cases
            .iter()
            .any(|c| c.key.as_ref().is_some_and(|k| k.complaint) && c.id == "42"),
        "row 42 is a complaint row"
    );
    let memory: std::collections::BTreeSet<&str> = cases
        .iter()
        .filter(|c| c.set == "memory" && c.key.is_some())
        .map(|c| c.id.as_str())
        .collect();
    assert_eq!(memory.len(), 7, "V1 to V7: {memory:?}");
}
