//! 0.5.11 (the coordinator, must 64: "I kept …" said with no `remember`
//! run): the words Bot's acts are said by, read from the registries, never
//! from a verb list written for the check. A plain reply's claimed act
//! (`acting`) is read by these words and held to the turn's tool log
//! (`agent::did`); a new action in the app's registry, or a new tool of
//! Bot's, brings its words with it.
//!
//! - **Bot's own acts** (`kept`): each action Bot does itself whose key
//!   names one of its drafting tools (`bot.remember` → `remember`), by its
//!   label and by the first word of each way the user says it ("keep a
//!   nickname …", "note this down …"). A claim of one is held to that
//!   tool having run.
//! - **The app's acts** (`app`): each action the user has (abilities, held
//!   to the app's action registry both ways by a test), by its label's
//!   first word, when the registry says some action that way too ("Set
//!   its app…", "set a default …"): a label that names a place ("Floor",
//!   "New pool") brings none. Bot does none of these in 0.5; a claim of
//!   one is held to a tool that acts.
//!
//! Acts no action of the registry names (merge, deploy, send, reply) stay
//! in `acting::ACTS`: Bot claimed them in past runs, and no label says
//! them.
//!
//! The forms a verb takes ("opened", "kept", "set") are English grammar
//! (`IRREGULAR` and the regular endings in `acting`), the same for every
//! verb.

use std::sync::LazyLock;

use super::abilities::ABILITIES;

/// Words that open a way of saying an action without being its act
/// ("the user's name …", "this one matters …"): closed-class grammar.
const NOT_VERBS: [&str; 8] = ["the", "this", "that", "a", "an", "my", "its", "no"];

/// English verbs whose past is not base + "ed": (base, past forms).
pub const IRREGULAR: [(&str, &[&str]); 12] = [
    ("keep", &["kept"]),
    ("make", &["made"]),
    ("set", &["set"]),
    ("put", &["put"]),
    ("show", &["shown"]),
    ("go", &["went", "gone"]),
    ("forget", &["forgot", "forgotten"]),
    ("send", &["sent"]),
    ("run", &["ran"]),
    ("begin", &["began", "begun"]),
    ("give", &["gave", "given"]),
    ("write", &["wrote", "written"]),
];

/// The verbs Bot's acts are said by.
#[derive(Debug, Default)]
pub struct ActWords {
    /// Bot's own acts, each held to its drafting tool (remember, keep,
    /// note, save, forget, drop).
    pub kept: Vec<String>,
    /// The app's acts the user does (open, stop, set, move, …).
    pub app: Vec<String>,
}

/// The first word of `text`, lowercased, when it is a word of letters.
fn first_word(text: &str) -> Option<String> {
    let word: String = text
        .split_whitespace()
        .next()?
        .trim_end_matches(['\u{2026}', ':', ',', '.'])
        .to_lowercase();
    (!word.is_empty() && word.chars().all(char::is_alphabetic)).then_some(word)
}

impl ActWords {
    /// `word` is one of Bot's own acts' verbs.
    #[must_use]
    pub fn is_kept(&self, word: &str) -> bool {
        self.kept.iter().any(|w| w == word)
    }

    /// `word` is one of the app's acts' verbs.
    #[must_use]
    pub fn is_app(&self, word: &str) -> bool {
        self.app.iter().any(|w| w == word)
    }
}

/// The verbs read from the registries once.
#[must_use]
pub fn words() -> &'static ActWords {
    static WORDS: LazyLock<ActWords> = LazyLock::new(build);
    &WORDS
}

fn build() -> ActWords {
    let registry = crate::features::ai::tools::registry::shared();
    let drafts: Vec<&str> = registry
        .specs()
        .filter(|spec| spec.access == crate::features::ai::tools::Access::Draft)
        .map(|spec| spec.name)
        .collect();
    let mut kept: Vec<String> = Vec::new();
    for ability in ABILITIES.iter().filter(|a| a.bot_does) {
        let tool = ability.key.split_once('.').map_or("", |(_, tool)| tool);
        if !drafts.contains(&tool) {
            continue;
        }
        for said in std::iter::once(ability.label).chain(ability.words.iter().copied()) {
            if let Some(word) = first_word(said)
                && !NOT_VERBS.contains(&word.as_str())
                && !kept.contains(&word)
            {
                kept.push(word);
            }
        }
    }
    let opens: Vec<String> = ABILITIES
        .iter()
        .flat_map(|a| a.words.iter())
        .filter_map(|w| first_word(w))
        .collect();
    let mut app: Vec<String> = Vec::new();
    for ability in ABILITIES.iter().filter(|a| !a.bot_does) {
        if let Some(word) = first_word(ability.label)
            && opens.contains(&word)
            && !kept.contains(&word)
            && !app.contains(&word)
        {
            app.push(word);
        }
    }
    ActWords { kept, app }
}

/// The past forms of `base` that aren't base + "ed".
#[must_use]
pub fn irregular_past(base: &str) -> &'static [&'static str] {
    IRREGULAR
        .iter()
        .find(|(b, _)| *b == base)
        .map_or(&[], |(_, past)| past)
}

#[cfg(test)]
mod tests {
    use super::words;

    /// The act words are the registries' own: every app act opens a label
    /// of the app's registry, every kept act a way of saying one of Bot's
    /// drafting tools' actions; the ones the checks lean on are there.
    #[test]
    fn the_act_words_come_from_the_registries() {
        let words = words();
        for word in &words.app {
            assert!(
                super::ABILITIES
                    .iter()
                    .any(|a| !a.bot_does && a.label.to_lowercase().starts_with(word)),
                "{word}"
            );
        }
        for act in ["open", "stop", "set", "move", "archive", "delete", "rename"] {
            assert!(words.is_app(act), "{act}: {:?}", words.app);
        }
        for act in ["remember", "keep", "note", "save", "forget", "drop"] {
            assert!(words.is_kept(act), "{act}: {:?}", words.kept);
        }
        // A label naming a place brings no act; Bot's own acts aren't the
        // app's.
        for not in ["floor", "new", "its", "for", "until", "keep", "forget"] {
            assert!(!words.is_app(not), "{not}: {:?}", words.app);
        }
        for not in ["the", "this", "stop", "change"] {
            assert!(!words.is_kept(not), "{not}: {:?}", words.kept);
        }
    }
}
