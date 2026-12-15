//! AJ-E3878 (0.5.10, the maintainer's 7:00 AM report): **every sentence
//! carries a fact.** Apple's model posted "“shop-api” is moving, and the
//! fact that it is described as moving shows it is progressing.": every
//! check passed it, for it said nothing false. Here a sentence holds only
//! when it tells something the window's records, an agent's own note or
//! the project's docs hold, beyond its names and its verdict:
//!
//! - a number (the report's other checks hold it to the records' facts and
//!   measured figures);
//! - one of its cited records' outcome words ("closed a task", "merged",
//!   "is waiting on your answer", "ended 3 turns");
//! - or two words of what the records, the agents' notes and last words,
//!   and the project's docs say (its question, "checkout page's images",
//!   "recurring invoices").
//!
//! Names are no fact on their own (a quoted name and every record's and
//! project's name are taken out first), nor are the words a briefing uses
//! about itself ("moving", "progress", "shows", "measured", "described").
//! Words are compared by their stem, so "invoices" holds "invoice". In
//! another language a sentence that names a cited session as written, or
//! shares one word with the facts (names, file names and the agent's own
//! terms are kept as written), holds too: the facts are mostly English.
//! Kinds and languages are data here: no match over a project's kind.

use std::collections::{BTreeSet, HashMap};

use super::model::Seed;
use crate::features::ai::tools::Row;
use crate::features::bot::dto::BotLang;

/// What a briefing says about itself, never a fact (English and German).
const EMPTY_WORDS: &[&str] = &[
    // English function words of three letters and more.
    "the",
    "and",
    "with",
    "its",
    "has",
    "have",
    "had",
    "was",
    "were",
    "are",
    "for",
    "from",
    "that",
    "this",
    "these",
    "those",
    "which",
    "what",
    "while",
    "since",
    "into",
    "any",
    "all",
    "some",
    "more",
    "most",
    "not",
    "nothing",
    "none",
    "now",
    "still",
    "also",
    "been",
    "being",
    "there",
    "their",
    "they",
    "them",
    "you",
    "your",
    "our",
    "his",
    "her",
    "than",
    "then",
    "but",
    "yet",
    "one",
    "who",
    "whose",
    "will",
    "would",
    "can",
    "could",
    "may",
    "might",
    "does",
    "did",
    "doing",
    "about",
    "over",
    "under",
    "both",
    "each",
    "other",
    "such",
    "only",
    "just",
    "very",
    "here",
    // A briefing's words about itself.
    "project",
    "projects",
    "session",
    "sessions",
    "agent",
    "agents",
    "work",
    "works",
    "worked",
    "working",
    "move",
    "moves",
    "moved",
    "moving",
    "movement",
    "progress",
    "progressing",
    "measure",
    "measured",
    "measurable",
    "show",
    "shows",
    "showing",
    "shown",
    "stand",
    "stands",
    "standing",
    "stood",
    "describe",
    "described",
    "describes",
    "description",
    "fact",
    "facts",
    "status",
    "state",
    "states",
    "window",
    "report",
    "reports",
    "brief",
    "briefing",
    "mention",
    "mentioned",
    "say",
    "says",
    "said",
    "note",
    "notes",
    "own",
    "word",
    "words",
    "record",
    "records",
    "made",
    "make",
    "makes",
    "continue",
    "continues",
    "continuing",
    "ongoing",
    "active",
    "activity",
    "steady",
    "steadily",
    "forward",
    "ahead",
    "along",
    "going",
    "goes",
    "way",
    "sign",
    "signs",
    "indicate",
    "indicates",
    "indicating",
    "evident",
    "clear",
    "clearly",
    "appear",
    "appears",
    "seem",
    "seems",
    "likely",
    "recent",
    "recently",
    "current",
    "currently",
    "overall",
    "general",
    "noted",
    "keep",
    "keeps",
    "kept",
    "underway",
    "pace",
    "track",
    "toward",
    "towards",
    "goal",
    "anything",
    "something",
    "everything",
    "time",
    "period",
    "night",
    "today",
    "yesterday",
    "morning",
    "evening",
    "hour",
    "hours",
    "minute",
    "minutes",
    "happen",
    "happened",
    "happening",
    "nothing",
    "change",
    "changes",
    "changed",
    "closure",
    "update",
    "updates",
    "updated",
    // German.
    "und",
    "der",
    "die",
    "das",
    "den",
    "dem",
    "des",
    "ist",
    "sind",
    "mit",
    "von",
    "für",
    "auf",
    "aus",
    "bei",
    "nach",
    "noch",
    "nicht",
    "kein",
    "keine",
    "wird",
    "wurde",
    "hat",
    "haben",
    "sein",
    "seine",
    "seinen",
    "ihr",
    "ihre",
    "sich",
    "dass",
    "was",
    "wie",
    "ein",
    "eine",
    "einen",
    "projekt",
    "sitzung",
    "agenten",
    "arbeit",
    "arbeitet",
    "voran",
    "kommt",
    "fortschritt",
    "gemessen",
    "zeigt",
    "steht",
    "bewegt",
    "stand",
    "bericht",
    "notiz",
    "sagt",
    "laut",
    "weiter",
    "läuft",
    "aktiv",
];

/// What one record lets a sentence say.
#[derive(Clone, Debug, Default)]
struct Known {
    /// Its names as written (its row's title, its outcome's name).
    names: Vec<String>,
    /// Its outcome's words (what it did, its need), stems.
    outcome: BTreeSet<String>,
    /// Its agent's words, its note, its project's docs: stems.
    words: BTreeSet<String>,
    /// Its agent gave a progress note.
    noted: bool,
}

/// The window's facts, by record id.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    by_record: HashMap<String, Known>,
    /// Every name a sentence may hold (projects', sessions', Apps'), taken
    /// out before its words are read.
    names: Vec<String>,
}

impl Facts {
    /// The facts of `seed`'s records: their outcomes and agents' words,
    /// the notes their agents gave, and their projects' docs.
    #[must_use]
    pub fn of_seed(seed: &Seed) -> Self {
        let mut facts = Self::default();
        for outcome in &seed.outcomes {
            let row = seed.rows.iter().find(|r| r.id == outcome.id);
            let notes: Vec<&str> = seed
                .notes
                .iter()
                .filter(|n| n.line.session_id == outcome.id)
                .filter_map(|n| n.answer.as_deref())
                .collect();
            let docs: Vec<&str> = row
                .and_then(|r| r.project_id.as_deref())
                .and_then(|p| seed.docs.get(p))
                .into_iter()
                .flatten()
                .map(String::as_str)
                .collect();
            facts.add(outcome, row, &notes, &docs);
        }
        facts.settle();
        facts
    }

    /// The facts of one project's briefing: its records, its agents'
    /// notes and its docs.
    #[must_use]
    pub fn of_project(project: &super::briefing::Project<'_>) -> Self {
        let mut facts = Self::default();
        let notes: Vec<&str> = project.notes.iter().map(String::as_str).collect();
        let docs: Vec<&str> = project.about.iter().map(String::as_str).collect();
        for (outcome, row) in &project.records {
            let notes: &[&str] = if outcome.noted || project.records.len() == 1 {
                &notes
            } else {
                &[]
            };
            facts.add(outcome, Some(row), notes, &docs);
        }
        facts.names.push(project.name());
        facts.settle();
        facts
    }

    fn add(
        &mut self,
        outcome: &super::outcome::Outcome,
        row: Option<&Row>,
        notes: &[&str],
        docs: &[&str],
    ) {
        let mut known = Known {
            names: [Some(outcome.name.clone()), row.map(|r| r.title.clone())]
                .into_iter()
                .flatten()
                .filter(|n| !n.trim().is_empty())
                .collect(),
            ..Known::default()
        };
        let mut said = outcome.did().unwrap_or_default();
        if let Some(need) = outcome.need_words(false) {
            said.push(' ');
            said.push_str(need);
            said.push(' ');
            said.push_str(need_terms(&outcome.state));
            // Every need waits on the user ("“export-bookings” waits on
            // you": a stop, a limit or a stuck session, not only a question).
            said.push_str(" waits needs");
        }
        if outcome.turns.is_some() {
            said.push_str(" ended turns");
        }
        if outcome.runway_left.is_some() {
            said.push_str(" usage limit room left");
        }
        known.outcome = stems(&said);
        let words: Vec<&str> = [&outcome.last_words, &outcome.asked, &outcome.account]
            .into_iter()
            .flatten()
            .map(String::as_str)
            .chain(notes.iter().copied())
            .chain(docs.iter().copied())
            .collect();
        known.words = stems(&words.join(" "));
        known.noted = !notes.is_empty();
        known.words.extend(known.outcome.iter().cloned());
        self.names.extend(known.names.iter().cloned());
        self.names.extend(outcome.project.iter().cloned());
        self.names.extend(row.and_then(|r| r.project.clone()));
        self.names.extend(row.and_then(|r| r.app_label.clone()));
        self.names.extend(outcome.account.iter().cloned());
        self.by_record.insert(outcome.id.clone(), known);
    }

    /// The names, longest first (a longer name is taken out before a name
    /// inside it), each once.
    fn settle(&mut self) {
        self.names.retain(|n| !n.trim().is_empty());
        self.names
            .sort_by_key(|n| (std::cmp::Reverse(n.chars().count()), n.clone()));
        self.names.dedup();
    }

    /// `text`, citing `rows` (every record when none), tells a fact (the
    /// module's rules) for a reader of `lang`.
    #[must_use]
    pub fn says(&self, text: &str, rows: &[Row], lang: BotLang) -> bool {
        if states_a_number(text) {
            return true;
        }
        let cited: Vec<&Known> = if rows.is_empty() {
            self.by_record.values().collect()
        } else {
            rows.iter()
                .filter_map(|row| self.by_record.get(&row.id))
                .collect()
        };
        // A record the facts don't know (a test's, or a cite the other
        // checks judge) is no reason to drop a sentence here.
        if cited.is_empty() {
            return true;
        }
        let plain = self.without_names(text);
        // A note told where no cited agent gave one is no fact but a false
        // one (Apple's loop: "The agent's note says a task was closed" of
        // a session whose note hadn't come).
        if lang == BotLang::En
            && plain
                .split(|c: char| !c.is_alphanumeric())
                .any(|w| tells_a_note(&w.to_ascii_lowercase()))
            && !cited.iter().any(|k| k.noted)
        {
            return false;
        }
        let said = stems(&plain);
        let outcome = cited
            .iter()
            .any(|k| k.outcome.iter().any(|w| said.contains(w)));
        let shared: BTreeSet<&String> = cited
            .iter()
            .flat_map(|k| k.words.iter())
            .filter(|w| said.contains(*w))
            .collect();
        if outcome || shared.len() >= 2 {
            return true;
        }
        lang != BotLang::En
            && (!shared.is_empty()
                || cited
                    .iter()
                    .any(|k| k.names.iter().any(|n| text.contains(n.as_str()))))
    }

    /// `text` with every quotation and every known name taken out.
    fn without_names(&self, text: &str) -> String {
        let mut plain = super::check::unquoted(text);
        for name in &self.names {
            if !name.trim().is_empty() {
                plain = plain.replace(name.as_str(), " ");
            }
        }
        plain
    }
}

/// The plain words a need is told in, beside code's own (a decision says
/// "asks whether …", a progress "is held up by an error"), by the record's
/// state: data, as [`super::outcome::Outcome::need_words`] is.
fn need_terms(state: &str) -> &'static str {
    match state {
        "asks" => "asks asked question answer decide decision choose choice wait",
        "failed" => "error failed failing stopped crashed",
        "limit" => "limit usage reached quota",
        "stuck" => "stuck hung",
        _ => "",
    }
}

/// `text` holds a number, in digits or (English, German) words: the
/// report's count and claim checks judge which.
fn states_a_number(text: &str) -> bool {
    const WORDS: &[&str] = &[
        "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "zwei", "drei",
        "vier", "fünf", "sechs", "sieben", "acht", "neun", "zehn",
    ];
    let plain = super::check::unquoted(text);
    plain.chars().any(|c| c.is_ascii_digit())
        || plain
            .split(|c: char| !c.is_alphanumeric())
            .any(|w| WORDS.contains(&w.to_lowercase().as_str()))
}

/// The stems of `text`'s words that may carry a fact: three letters or
/// more, none of [`EMPTY_WORDS`].
fn stems(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|w| w.chars().count() >= 3 && !w.chars().all(|c| c.is_ascii_digit()))
        .map(|w| stem(&w))
        .filter(|w| w.chars().count() >= 3 && !EMPTY_WORDS.iter().any(|e| stem(e) == *w))
        .collect()
}

/// An English word for an agent's note, by its root and endings ("note",
/// "notes", "noted", "noting"): English prose, not a memory kind.
fn tells_a_note(word: &str) -> bool {
    word.strip_prefix("not")
        .is_some_and(|end| ["e", "es", "ed", "ing"].contains(&end))
}

/// A word's stem: its common English endings taken off ("invoices",
/// "invoiced", "invoicing": "invoic"), when four letters stay.
fn stem(word: &str) -> String {
    for ending in ["ings", "ing", "ed", "es", "s", "e"] {
        if let Some(root) = word.strip_suffix(ending)
            && root.chars().count() >= 4
            && !(ending == "s" && root.ends_with('s'))
        {
            return root.to_owned();
        }
    }
    word.to_owned()
}

#[cfg(test)]
#[path = "facts_tests.rs"]
mod tests;
