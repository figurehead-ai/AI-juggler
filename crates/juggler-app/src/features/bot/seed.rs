//! 0.5.6 smart context seeding: which sections join a question's context
//! (the coordinator's ruling: retrieval that adds context, never a
//! classifier that decides rows, checks or paths). One path for every
//! section: its label against the question's words, and where the user
//! is (`here`) ranking it to the top. Each section's label lives with its
//! data (Bot's own topics in [`super::about`], what needs the user in
//! [`super::tools::count`]); what brought a section in is said beside it
//! ("why"), as What Bot looked at shows.

/// A section of the smart context.
#[derive(Clone, Copy, Debug)]
pub struct Section {
    /// Its key.
    pub key: &'static str,
    /// What it holds, in words a question is matched against.
    pub label: &'static str,
    /// The screens (or a screen's filter) it is first on, whatever the
    /// question's words.
    pub screens: &'static [&'static str],
}

/// Where the user asked from, as the seeding reads it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Here<'a> {
    /// The screen and its filter ("Home", "Bot reports").
    pub screen: Option<&'a str>,
    /// The filter or view, if any.
    pub filter: Option<&'a str>,
    /// Whether the record the screen is about is one of the section's.
    pub holds_selected: bool,
}

/// Why a section came in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// `here` ranks it first.
    Here(String),
    /// A word of the question matched its label.
    Word(String),
}

impl Why {
    /// The words What Bot looked at shows.
    #[must_use]
    pub fn said(&self) -> String {
        match self {
            Self::Here(place) => format!("asked from {place}"),
            Self::Word(word) => format!("the question says \u{201c}{word}\u{201d}"),
        }
    }

    /// Whether it goes in at the top.
    #[must_use]
    pub const fn ranks_first(&self) -> bool {
        matches!(self, Self::Here(_))
    }
}

/// Whether `section` joins the context of `question` asked from `here`,
/// and why; `here` first.
#[must_use]
pub fn seeded(section: &Section, question: &str, here: Here<'_>) -> Option<Why> {
    let on = |place: Option<&str>| {
        place.and_then(|p| {
            section
                .screens
                .iter()
                .find(|s| s.eq_ignore_ascii_case(p.trim()))
                .map(|s| (*s).to_owned())
        })
    };
    if let Some(place) = on(here.screen).or_else(|| on(here.filter)) {
        return Some(Why::Here(place));
    }
    if here.holds_selected {
        return Some(Why::Here("a record of it".to_owned()));
    }
    let label = content_words(section.label);
    content_words(question)
        .into_iter()
        .find(|asked| label.iter().any(|l| same_word(asked, l)))
        .map(Why::Word)
}

/// Words too common to match a section by.
const COMMON: [&str; 24] = [
    "what", "whats", "your", "yours", "with", "that", "this", "have", "about", "there", "their",
    "which", "does", "tell", "show", "from", "into", "when", "where", "much", "many", "will",
    "would", "could",
];

fn content_words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .map(|w| w.replace('\'', "").to_lowercase())
        .filter(|w| w.chars().count() >= 4 && !COMMON.contains(&w.as_str()))
        .collect()
}

/// Two words match when one's first five letters start the other's
/// ("report" and "reports", "need" and "needs").
fn same_word(a: &str, b: &str) -> bool {
    let stem = |w: &str| w.chars().take(5).collect::<String>();
    let (a, b) = (stem(a), stem(b));
    a.starts_with(&b) || b.starts_with(&a)
}

#[cfg(test)]
mod tests {
    use super::{Here, Section, Why, seeded};

    const NEEDS: Section = crate::features::bot::tools::count::NEEDS_SECTION;

    /// The ruling: what needs the user comes in by its label's words or
    /// by where the user is; a question that names none of it gets none.
    #[test]
    fn a_section_comes_in_by_its_words_or_by_where_the_user_is() {
        let nowhere = Here::default();
        assert_eq!(
            seeded(&NEEDS, "what needs me", nowhere),
            Some(Why::Word("needs".to_owned()))
        );
        assert!(seeded(&NEEDS, "How many tasks are blocked?", nowhere).is_some());
        assert!(seeded(&NEEDS, "what does web need", nowhere).is_some());
        assert_eq!(seeded(&NEEDS, "what is 3+5", nowhere), None);
        assert_eq!(seeded(&NEEDS, "what time is it", nowhere), None);
        // Missed by its words: the model still has records(needs_you).
        assert_eq!(seeded(&NEEDS, "anything for me to look at?", nowhere), None);
        let home = Here {
            screen: Some("Home"),
            ..Here::default()
        };
        let why = seeded(&NEEDS, "anything for me to look at?", home).unwrap();
        assert!(why.ranks_first());
        assert_eq!(why.said(), "asked from Home");
        let selected = Here {
            screen: Some("Pool"),
            holds_selected: true,
            ..Here::default()
        };
        assert!(seeded(&NEEDS, "what is this?", selected).is_some_and(|w| w.ranks_first()));
    }
}
