//! 0.5.6 smart context seeding: which sections join a question's context
//! (the coordinator's ruling: retrieval that adds context, never a
//! classifier that decides rows, checks or paths). One path for every
//! section: its label (its own description) against the whole question,
//! ranked (0.5.7: [`relevance`]), where the user is (`here`) adding to
//! that rank, never deciding it. Each section's label lives with its
//! data (Bot's own topics in [`super::about`], what needs the user in
//! [`super::tools::count`]); what brought a section in is said beside it
//! ("why"), as What Bot looked at shows.

/// A section of the smart context.
#[derive(Clone, Copy, Debug)]
pub struct Section {
    /// Its key.
    pub key: &'static str,
    /// What it holds, in words a question is ranked against.
    pub label: &'static str,
    /// The screens (or a screen's filter) where it is nearer: asked there,
    /// it ranks by [`HERE_ADDS`] more.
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
    /// A word or two of the question are in its label.
    Word(String),
    /// A word of the question reads like this word of its label.
    Like(String),
    /// 0.5.11: the guide's passage in the context names it (an action
    /// by its label), never the question's words.
    Named(String),
}

impl Why {
    /// The words What Bot looked at shows.
    #[must_use]
    pub fn said(&self) -> String {
        match self {
            Self::Word(word) => format!("the question says \u{201c}{word}\u{201d}"),
            Self::Like(clause) => format!("the question reads like \u{201c}{clause}\u{201d}"),
            Self::Named(label) => format!("the guide names \u{201c}{label}\u{201d}"),
        }
    }
}

/// A section ranks into a question's context from this relevance.
pub const RANKS: f32 = 0.5;
/// What where the user is adds to a section's relevance (north star §1
/// step 1: the screen is a starting point, never the answer).
pub const HERE_ADDS: f32 = 0.15;

/// How well a question matches a section, and by what.
#[derive(Clone, Debug, PartialEq)]
pub struct Match {
    /// 0 to 1.
    pub score: f32,
    /// What matched: a word, a phrase or the label word it reads like.
    pub why: Why,
}

/// Letter-triple similarity from which two words count as alike.
const ALIKE: f32 = 0.5;

/// 0.5.7 (the coordinator's ruling: needs rank like any context item, on
/// the whole prompt, never on one word): how well `question` matches
/// `section`'s own description (its label), the better of two searches:
/// - **the whole prompt:** how much of the question's content its label
///   covers: each content word scores 1 when the label holds it (or one
///   typo of it), else its letter-triple likeness to the label's nearest
///   word from `ALIKE` up ("wating" and "waiting"), and the score is
///   their mean over every content word, so one shared word in a long
///   question ranks low ("anything new on tidewater-booking": a third);
/// - **phrases:** two words of the question together in the label, one of
///   them a content word ("was braucht").
///
/// Retrieval: it decides what the model sees, never the answer.
#[must_use]
pub fn relevance(section: &Section, question: &str) -> Option<Match> {
    relevance_of(section.label, question, &[])
}

/// [`relevance`] against any of the app's own `text` (an action's ways
/// of saying it, [`super::abilities`]), `names` matched whole as covered.
#[must_use]
pub fn relevance_in(text: &str, question: &str, names: &[String]) -> Option<Match> {
    relevance_of(text, question, names)
}

/// [`relevance`] against `label_text`, a question's word also scoring 1
/// when it is one of `names`' words exactly (a name is matched whole,
/// never by likeness: "working" is no Account named "work").
fn relevance_of(label_text: &str, question: &str, names: &[String]) -> Option<Match> {
    let asked = content_words(question);
    let label = content_words(label_text);
    let mut best: Option<Match> = None;
    let mut keep = |score: f32, why: Why| {
        if score > 0.0 && best.as_ref().is_none_or(|b| score > b.score) {
            best = Some(Match { score, why });
        }
    };
    let mut total = 0.0_f32;
    let mut strongest: Option<(f32, Why)> = None;
    for word in &asked {
        if names.contains(word) {
            total += 1.0;
            if strongest.as_ref().is_none_or(|(s, _)| 1.0 > *s) {
                strongest = Some((1.0, Why::Word(word.clone())));
            }
            continue;
        }
        let (score, why) = label
            .iter()
            .map(|l| {
                if same_word(word, l) {
                    (1.0, Why::Word(word.clone()))
                } else {
                    let alike = dice(word, l);
                    if alike >= ALIKE {
                        (alike, Why::Like(l.clone()))
                    } else {
                        (0.0, Why::Like(l.clone()))
                    }
                }
            })
            .fold((0.0, Why::Like(String::new())), |a, b| {
                if b.0 > a.0 { b } else { a }
            });
        total += score;
        if score > 0.0 && strongest.as_ref().is_none_or(|(s, _)| score > *s) {
            strongest = Some((score, why));
        }
    }
    if let Some((_, why)) = strongest {
        #[expect(clippy::cast_precision_loss, reason = "a few words")]
        let covered = total / asked.len() as f32;
        keep(covered, why);
    }
    let all = all_words(question);
    let label_all = all_words(label_text);
    for pair in all.windows(2) {
        let [a, b] = pair else { continue };
        let content = |w: &str| w.chars().count() >= 4 && !COMMON.contains(&w);
        // 0.5.11 (the gate's 0.5.70 run, must 51: "which account has the
        // most usage left" matched "the most recent change" by "the most",
        // and what changed lately led the context): an article and a word
        // are that word alone, which the words' cover already weighs.
        if ARTICLES.contains(&a.as_str()) {
            continue;
        }
        if (content(a) || content(b))
            && label_all
                .windows(2)
                .any(|l| l.first() == Some(a) && l.get(1) == Some(b))
        {
            keep(0.9, Why::Word(format!("{a} {b}")));
        }
    }
    best
}

/// 0.5.7: the margin ([`super::meaning`]) at which a section's meaning
/// alone ranks it: the question is this much nearer to it than to any
/// other section. Set on phrasings written for it, none from the bank
/// (the coordinator's ruling: no tuning to the bank's words).
pub const MEANS: f32 = 0.14;
/// How far the rank moves per unit of margin around [`MEANS`].
const MEANING_SCALE: f32 = 2.0;
/// What the words' [`relevance`] adds to the meaning's rank.
const WORDS_ADD: f32 = 0.5;
/// With a meaning, the words are said as why only from this relevance (a
/// phrase, or every word): one shared word ("anything") never is.
const WORDS_SAY: f32 = 0.9;

/// Whether `section` joins the context of `question` asked from `here`,
/// and why: by its words alone ([`seeded_by`] without a meaning).
#[must_use]
pub fn seeded(section: &Section, question: &str, here: Here<'_>) -> Option<Why> {
    seeded_by(section, question, here, None)
}

/// Whether `section` joins the context of `question` asked from `here`,
/// and why. With the question's `meaning` (whole-prompt search, north
/// star §1), its margin over the other sections ranks it and its words'
/// [`relevance`] add to that; without one, the words rank alone. Where the
/// user is adds [`HERE_ADDS`]; it ranks from [`RANKS`]. "thx" asked on
/// Home doesn't bring what needs the user; "anything for me to look at?"
/// does.
#[must_use]
pub fn seeded_by(
    section: &Section,
    question: &str,
    here: Here<'_>,
    meaning: Option<&super::meaning::Meaning>,
) -> Option<Why> {
    seeded_naming(section, question, here, meaning, &[])
}

/// [`seeded_by`], the section's words joined by `names`: the words of
/// the user's own records it holds, by name and tool, read from the world
/// model (never a word list), each matched whole. A question naming one is about the section as much as one
/// in its description's words (the coordinator's round after C–H: "how
/// much is left on my claude" was nearer Bot's privacy than the
/// Accounts' room, and "the business one" near nothing); a question that
/// only shares a name ("how many claude sessions are working") ranks by
/// how much of it the words cover.
#[must_use]
pub fn seeded_naming(
    section: &Section,
    question: &str,
    here: Here<'_>,
    meaning: Option<&super::meaning::Meaning>,
    names: &[String],
) -> Option<Why> {
    // The screen named after the platform's computer noun ("This Mac")
    // is "This computer" to the sections (D-52's seam).
    let this = format!("This {}", juggler_platform::system::computer_noun().0);
    let on = |place: Option<&str>| {
        place.is_some_and(|p| {
            let p = p.trim();
            let p = if p.eq_ignore_ascii_case(&this) {
                "This computer"
            } else {
                p
            };
            section.screens.iter().any(|s| s.eq_ignore_ascii_case(p))
        })
    };
    let near = on(here.screen) || on(here.filter) || here.holds_selected;
    let (score, why) = scored(section, question, meaning, names);
    let score = score + if near { HERE_ADDS } else { 0.0 };
    if score >= RANKS { why } else { None }
}

/// 0.5.9 (AJ-E3872): how well `question` matches `section` (its meaning's
/// rank and its words', as [`seeded_by`] weighs them, where the user is
/// aside), so the world model ranks a node's facts by the question.
#[must_use]
pub fn score(section: &Section, question: &str, meaning: Option<&super::meaning::Meaning>) -> f32 {
    scored(section, question, meaning, &[]).0
}

/// [`seeded_naming`]'s rank of `section` and why, before where the user is.
fn scored(
    section: &Section,
    question: &str,
    meaning: Option<&super::meaning::Meaning>,
    names: &[String],
) -> (f32, Option<Why>) {
    let words = relevance_of(section.label, question, names);
    let by_words = words.as_ref().map_or(0.0, |m| m.score);
    match meaning.and_then(|m| m.margin(section.key)) {
        Some((margin, clause)) => {
            let by_meaning = MEANING_SCALE.mul_add(margin - MEANS, RANKS).max(0.0);
            // 0.5.11 (the reviewers' (g): "What have you figured out about
            // me?" brought Usage readings in by "figured", its label's
            // "figures"): a section one word of the question matches, no
            // phrase, while another section is nearer by meaning (its
            // margin below the rest's), ranks by its meaning alone,
            // below the one that answers by meaning; the word still says
            // why when it comes in.
            if margin < 0.0 && one_word(section.label, question, names, words.as_ref()) {
                let why = match words {
                    Some(found) if found.score >= WORDS_SAY => found.why,
                    _ => Why::Like(clause.to_owned()),
                };
                return (by_meaning, Some(why));
            }
            let why = match words {
                Some(found) if found.score >= WORDS_SAY => found.why,
                _ => Why::Like(clause.to_owned()),
            };
            // 0.5.7 (P3 run: "do you send my stuff anywhere?" matched
            // the privacy section's words at 0.67 and was held under the
            // bar by its meaning): words that clear the bar alone keep
            // it; a half match (one word of two) still needs the meaning.
            let alone = if by_words > RANKS { by_words } else { 0.0 };
            (
                WORDS_ADD.mul_add(by_words, by_meaning).max(alone),
                Some(why),
            )
        }
        None => (by_words, words.map(|m| m.why)),
    }
}

/// Whether `found` rests on one word of `question` alone: no phrase, no
/// record of the user's named (`names`: a name says what it is about),
/// and one content word of it in `label`.
fn one_word(label: &str, question: &str, names: &[String], found: Option<&Match>) -> bool {
    let Some(found) = found else {
        return false;
    };
    if matches!(&found.why, Why::Word(w) if w.contains(' ')) {
        return false;
    }
    let asked = content_words(question);
    if asked.iter().any(|w| names.contains(w)) {
        return false;
    }
    let label = content_words(label);
    asked
        .iter()
        .filter(|w| label.iter().any(|l| same_word(w, l)))
        .count()
        <= 1
}

/// Every section the smart context ranks, each against the others
/// ([`super::meaning`] scores a question's margin over the rest).
#[must_use]
pub fn sections() -> Vec<&'static Section> {
    let mut all: Vec<&'static Section> = vec![&super::tools::count::NEEDS_SECTION];
    all.extend(super::about::TOPICS.iter());
    all.extend(super::ready::SECTIONS.iter());
    all
}

/// Every word of `text`, lower case, apostrophes dropped.
fn all_words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .map(|w| w.replace('\'', "").to_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

/// The Dice similarity of two texts' letter triples, 0 to 1.
fn dice(a: &str, b: &str) -> f32 {
    let triples = |s: &str| -> Vec<[char; 3]> {
        let padded: Vec<char> = format!(" {s} ").chars().collect();
        padded
            .windows(3)
            .filter_map(|w| <[char; 3]>::try_from(w).ok())
            .collect()
    };
    let (ta, tb) = (triples(a), triples(b));
    if ta.is_empty() || tb.is_empty() {
        return 0.0;
    }
    let mut left = tb.clone();
    let mut shared = 0usize;
    for t in &ta {
        if let Some(i) = left.iter().position(|u| u == t) {
            left.swap_remove(i);
            shared += 1;
        }
    }
    #[expect(clippy::cast_precision_loss, reason = "short texts")]
    let score = (2 * shared) as f32 / (ta.len() + tb.len()) as f32;
    score
}

/// Words too common to match a section by. 0.5.7 (final bank, must 14
/// and 16: "and the other one?" matched "the other pools" of Keep it
/// apart, which then led the context): "other" and "another" too.
const COMMON: [&str; 26] = [
    "what", "whats", "your", "yours", "with", "that", "this", "have", "about", "there", "their",
    "which", "does", "tell", "show", "from", "into", "when", "where", "much", "many", "will",
    "would", "could", "other", "another",
];

fn content_words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .map(|w| w.replace('\'', "").to_lowercase())
        .filter(|w| w.chars().count() >= 4 && !COMMON.contains(&w.as_str()))
        .collect()
}

/// Two words match when one's first five letters start the other's
/// ("report" and "reports", "need" and "needs"), or (0.5.7, the bank's
/// "whats wating on me") when words of five letters or more are one typo
/// apart.
fn same_word(a: &str, b: &str) -> bool {
    let stem = |w: &str| w.chars().take(5).collect::<String>();
    let (sa, sb) = (stem(a), stem(b));
    if sa.starts_with(&sb) || sb.starts_with(&sa) {
        return true;
    }
    a.chars().count() >= 5 && b.chars().count() >= 5 && one_typo(a, b)
}

/// Whether `a` and `b` are at most one letter added, dropped or changed
/// apart.
fn one_typo(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    if long.len() - short.len() > 1 {
        return false;
    }
    let mut i = 0;
    while i < short.len() && short.get(i) == long.get(i) {
        i += 1;
    }
    let rest_short = short.get(i + usize::from(short.len() == long.len())..);
    let rest_long = long.get(i + 1..);
    (rest_short.is_some() && rest_short == rest_long) || i == short.len()
}

/// Articles: a phrase opening with one is its next word alone.
const ARTICLES: [&str; 3] = ["the", "a", "an"];

/// Three-letter words too common to name a record by.
const SHORT_COMMON: [&str; 20] = [
    "the", "and", "for", "you", "are", "was", "any", "how", "why", "its", "not", "can", "all",
    "did", "has", "but", "out", "now", "one", "who",
];

/// 0.5.7: whether `question`'s words name `title` ("the export thing" and
/// "export-bookings"): a content word of the question matching a part of
/// the name (retrieval for the context, never a route).
#[must_use]
pub fn names(question: &str, title: &str) -> bool {
    let name = title
        .split(" \u{b7} ")
        .next()
        .unwrap_or(title)
        .to_lowercase();
    let parts: Vec<&str> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| p.chars().count() >= 3)
        .collect();
    // A short name ("web", "api") matches only itself, word for word.
    let short = question
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|w| w.chars().count() == 3 && !SHORT_COMMON.contains(&w.as_str()));
    let mut words = content_words(question);
    words.extend(short);
    words.iter().any(|word| {
        parts.iter().any(|part| {
            if word.chars().count() == 3 || part.chars().count() == 3 {
                word == part
            } else {
                same_word(word, part)
            }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::{Here, RANKS, Section, Why, relevance, seeded};

    const NEEDS: Section = crate::features::bot::tools::count::NEEDS_SECTION;

    /// 0.5.7 (the coordinator's ruling): what needs the user ranks on the
    /// whole question against its own description, by keywords, phrases
    /// and letter triples, never on one word; where the user is adds to
    /// that rank and never decides it. Questions about what waits on the
    /// user, phrased many ways, rank it; others don't, on Home too.
    #[test]
    fn a_section_ranks_on_the_whole_question() {
        let nowhere = Here::default();
        let home = Here {
            screen: Some("Home"),
            ..Here::default()
        };
        for asked in [
            "What needs me?",
            "anything for me to look at?",
            "whats wating on me",
            "anything I should do",
            "what's waiting",
            "was braucht mich gerade",
            "what happened overnight",
            "How many tasks are blocked?",
            // 0.5.7 (P2): its line says what finished too (must 9, 44, 45).
            "what finished today",
            "anything I missed",
            "how are things",
        ] {
            assert!(seeded(&NEEDS, asked, home).is_some(), "{asked} on Home");
            assert!(seeded(&NEEDS, asked, nowhere).is_some(), "{asked}");
        }
        for asked in [
            "thx",
            "is the feed thing done?",
            "what is 3+5",
            "what time is it",
            "how much room on work max",
            "which model are you?",
        ] {
            assert_eq!(seeded(&NEEDS, asked, home), None, "{asked} on Home");
            let score = relevance(&NEEDS, asked).map_or(0.0, |m| m.score);
            assert!(score < RANKS, "{asked}: {score}");
        }
        assert_eq!(
            seeded(&NEEDS, "what needs me", nowhere),
            Some(Why::Word("needs".to_owned()))
        );
        assert_eq!(
            seeded(&NEEDS, "was braucht mich gerade", nowhere).map(|w| w.said()),
            Some("the question says \u{201c}was braucht\u{201d}".to_owned())
        );
        // Where the user is adds, it doesn't decide: one word in three
        // ranks it nowhere, on Home neither.
        let a_third = "anything new on tidewater-booking";
        assert_eq!(seeded(&NEEDS, a_third, nowhere), None);
        assert_eq!(seeded(&NEEDS, a_third, home), None);
        assert!(relevance(&NEEDS, a_third).is_some_and(|m| m.score > 0.0));
    }

    /// The final bank, must 14 and 16: "and the other one?" matched Keep
    /// it apart's "the other pools" by its word.
    #[test]
    fn other_matches_nothing_by_itself() {
        let apart = "keep a client's project apart from the other pools";
        assert!(super::relevance_in(apart, "and the other one?", &[]).is_none());
        assert!(super::relevance_in(apart, "keep this project apart", &[]).is_some());
    }

    /// 0.5.11 (the gate's 0.5.70 run, must 51): an article and a word
    /// match as that word alone, so "the most" of a ranking question never
    /// brings in what changed lately; a question about recent change still
    /// does, by its words.
    #[test]
    fn an_article_led_phrase_is_its_word_alone() {
        let recent = crate::features::bot::features::RECENT.label;
        let score = |q: &str| super::relevance_in(recent, q, &[]).map_or(0.0, |m| m.score);
        for asked in [
            "which account has the most usage left",
            "which project has the most sessions",
            "who used the most this week",
        ] {
            assert!(score(asked) < RANKS, "{asked}: {}", score(asked));
        }
        for asked in ["what changed most recently?", "anything changed lately?"] {
            assert!(score(asked) >= RANKS, "{asked}: {}", score(asked));
        }
    }

    /// 0.5.11 (the reviewers' (g)): one word of the question in a
    /// section's label ("figured", "figures"), another section nearer by
    /// meaning, ranks it by its meaning alone, below the section that
    /// answers by meaning; two words, a phrase, the section nearest by
    /// meaning, or no meaning to rank by, as before.
    #[test]
    fn one_word_ranks_below_what_answers_by_meaning() {
        use super::super::meaning::Meaning;
        use super::{RANKS, Section, score};
        let usage = Section {
            key: "feature_usage_readings",
            label: "Usage readings: how fresh or old the usage figures are",
            screens: &[],
        };
        let memory = Section {
            key: "memory",
            label: "What Bot remembers about you",
            screens: &[],
        };
        let meaning = Meaning::of_margins(&[
            (
                "feature_usage_readings",
                -0.2,
                "how fresh the usage figures are",
            ),
            ("memory", 0.2, "what Bot remembers about you"),
        ]);
        let asked = "What have you figured out about me so far?";
        let by_word = score(&usage, asked, Some(&meaning));
        let by_meaning = score(&memory, asked, Some(&meaning));
        assert!(by_word < RANKS, "{by_word}");
        assert!(by_word < by_meaning, "{by_word} {by_meaning}");
        // With no meaning to rank by, the word ranks as it did.
        assert!(score(&usage, asked, None) >= RANKS);
        // Two words of the question: the words keep it.
        assert!(score(&usage, "how old are the usage figures?", Some(&meaning)) >= RANKS);
    }
}
