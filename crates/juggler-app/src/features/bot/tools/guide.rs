//! 0.5.5 J22 (`docs/research/bot-capability-context.md` §2.4, the
//! maintainer's yes of 2026-12-03): `guide`, how to do anything in AI
//! Juggler, read from the user's guide as it ships inside the app for
//! this version (`docs/guide/*.md`, built into the app as data): its
//! sections, found by keyword search (BM25 over each section's words; no
//! embeddings, no download), at most two a call. The guide is AI
//! Juggler's own words, given as quoted data like any result.

use serde::Deserialize;

use crate::features::ai::tools::{
    Cost, Quoted, StepLine, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, line_quote, shape,
};

/// The most characters of one quoted passage a step is shown at once:
/// an excerpt keeps its matching passage within them.
pub(crate) const EXTRA_WORDS: usize = 600;

/// The guide's pages, by name, as this version ships them.
pub const PAGES: &[(&str, &str)] = &[
    (
        "README",
        include_str!("../../../../../../docs/guide/README.md"),
    ),
    (
        "accounts",
        include_str!("../../../../../../docs/guide/accounts.md"),
    ),
    (
        "ai-models",
        include_str!("../../../../../../docs/guide/ai-models.md"),
    ),
    ("bot", include_str!("../../../../../../docs/guide/bot.md")),
    (
        "colours",
        include_str!("../../../../../../docs/guide/colours.md"),
    ),
    (
        "coming-from-other-tools",
        include_str!("../../../../../../docs/guide/coming-from-other-tools.md"),
    ),
    (
        "first-run",
        include_str!("../../../../../../docs/guide/first-run.md"),
    ),
    (
        "fleet",
        include_str!("../../../../../../docs/guide/fleet.md"),
    ),
    (
        "history",
        include_str!("../../../../../../docs/guide/history.md"),
    ),
    (
        "home-feed",
        include_str!("../../../../../../docs/guide/home-feed.md"),
    ),
    (
        "install-and-updates",
        include_str!("../../../../../../docs/guide/install-and-updates.md"),
    ),
    (
        "keep-work-going",
        include_str!("../../../../../../docs/guide/keep-work-going.md"),
    ),
    (
        "keyboard-shortcuts",
        include_str!("../../../../../../docs/guide/keyboard-shortcuts.md"),
    ),
    (
        "moves",
        include_str!("../../../../../../docs/guide/moves.md"),
    ),
    (
        "notifications",
        include_str!("../../../../../../docs/guide/notifications.md"),
    ),
    (
        "pools",
        include_str!("../../../../../../docs/guide/pools.md"),
    ),
    (
        "processes",
        include_str!("../../../../../../docs/guide/processes.md"),
    ),
    (
        "projects",
        include_str!("../../../../../../docs/guide/projects.md"),
    ),
    (
        "reminders",
        include_str!("../../../../../../docs/guide/reminders.md"),
    ),
    (
        "rules-and-servers",
        include_str!("../../../../../../docs/guide/rules-and-servers.md"),
    ),
    (
        "search",
        include_str!("../../../../../../docs/guide/search.md"),
    ),
    (
        "sessions-and-the-terminal",
        include_str!("../../../../../../docs/guide/sessions-and-the-terminal.md"),
    ),
    (
        "settings-advanced",
        include_str!("../../../../../../docs/guide/settings-advanced.md"),
    ),
    (
        "settings",
        include_str!("../../../../../../docs/guide/settings.md"),
    ),
    (
        "switching",
        include_str!("../../../../../../docs/guide/switching.md"),
    ),
    (
        "tasks",
        include_str!("../../../../../../docs/guide/tasks.md"),
    ),
    (
        "the-floor",
        include_str!("../../../../../../docs/guide/the-floor.md"),
    ),
    (
        "this-mac",
        include_str!("../../../../../../docs/guide/this-mac.md"),
    ),
    (
        "trust",
        include_str!("../../../../../../docs/guide/trust.md"),
    ),
    (
        "uninstall",
        include_str!("../../../../../../docs/guide/uninstall.md"),
    ),
    (
        "usage-and-limits",
        include_str!("../../../../../../docs/guide/usage-and-limits.md"),
    ),
    (
        "watches",
        include_str!("../../../../../../docs/guide/watches.md"),
    ),
    (
        "whats-open",
        include_str!("../../../../../../docs/guide/whats-open.md"),
    ),
    (
        "when-a-provider-is-down",
        include_str!("../../../../../../docs/guide/when-a-provider-is-down.md"),
    ),
];

/// The most sections a call returns.
pub const SECTIONS: usize = 2;

/// The most characters of one section a result keeps (about 350 tokens).
pub const SECTION_CHARS: usize = 1_200;

/// One section of a page: the text under one heading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// Its page's name (`pools`).
    pub page: &'static str,
    /// Its heading, as written.
    pub heading: String,
    /// Its text, the heading's line included.
    pub text: String,
}

/// Every page cut at its `#` and `##` headings.
#[must_use]
pub fn sections() -> Vec<Section> {
    let mut out = Vec::new();
    for (page, body) in PAGES {
        let mut current: Option<Section> = None;
        for line in body.lines() {
            let heading = line
                .strip_prefix("## ")
                .or_else(|| line.strip_prefix("# "))
                .map(str::trim);
            if let Some(heading) = heading {
                out.extend(current.take());
                current = Some(Section {
                    page,
                    heading: heading.to_owned(),
                    text: String::new(),
                });
            }
            let section = current.get_or_insert_with(|| Section {
                page,
                heading: (*page).to_owned(),
                text: String::new(),
            });
            section.text.push_str(line);
            section.text.push('\n');
        }
        out.extend(current);
    }
    out.retain(|s| s.text.trim().lines().count() > 1);
    out
}

/// What a section of a page the question names gains, so it ranks above
/// every other page's.
const PAGE_FIRST: f64 = 1_000.0;

/// What a section headed by the question's kind of verb gains within its
/// page (more than any word score, less than a page named).
const VERB_FIRST: f64 = 100.0;

/// The kind of thing a how-to's verb asks: make, see, change or remove
/// ("Pair two Macs" makes a Mac part of Fleet, "Remind me…" makes a
/// reminder, "Opening it" opens).
fn verb_group(word: &str) -> Option<u8> {
    Some(match word {
        "add" | "adding" | "make" | "making" | "new" | "create" | "set" | "setting" | "start"
        | "starting" | "build" | "write" | "pair" | "join" | "connect" | "remind" => 0,
        "open" | "opening" | "see" | "view" | "show" | "find" | "look" | "check" => 1,
        "edit" | "change" | "rename" | "update" | "pause" | "resume" => 2,
        "remove" | "delete" | "stop" | "end" | "close" | "archive" | "forget" => 3,
        _ => return None,
    })
}

/// The other names a page goes by ("add a Mac" asks Fleet, whose page is
/// "Your other Macs").
const PAGE_NAMES: &[(&str, &[&str])] = &[("fleet", &["mac", "machine"])];

/// The words that name `page`: its file's words, "-ing" read as the verb
/// ("switching" as "switch"), and its other names.
fn page_terms(page: &str) -> Vec<String> {
    let mut out: Vec<String> = terms(page)
        .into_iter()
        .map(|t| match t.strip_suffix("ing") {
            Some(verb) if verb.len() > 3 => verb.to_owned(),
            _ => t,
        })
        .collect();
    for (name, also) in PAGE_NAMES {
        if *name == page {
            out.extend(also.iter().map(|t| (*t).to_owned()));
        }
    }
    out
}

/// German words of a how-to read as the guide's English ones (the guide
/// is written in English): "Wie kann ich eine Erinnerung setzen?".
const GERMAN: &[(&str, &str)] = &[
    ("erinnerung", "reminder"),
    ("erinnerungen", "reminder"),
    ("setzen", "set"),
    ("anlegen", "add"),
    ("erstellen", "add"),
    ("hinzufügen", "add"),
    ("öffnen", "open"),
    ("sitzung", "session"),
    ("sitzungen", "session"),
    ("konto", "account"),
    ("konten", "account"),
    ("aufgabe", "task"),
    ("aufgaben", "task"),
    ("projekt", "project"),
    ("projekte", "project"),
    ("beobachtung", "watch"),
    ("benachrichtigungen", "notification"),
    ("einstellungen", "setting"),
    ("wechseln", "switch"),
];

/// Words that say nothing of what is asked.
const STOP: &[&str] = &[
    "a", "an", "the", "is", "are", "be", "to", "of", "in", "on", "for", "and", "or", "it", "its",
    "do", "does", "how", "what", "can", "i", "my", "me", "you", "your", "with", "from", "at",
    "this", "that", "where", "when", "which", "there", "will", "if", "as", "by", "not", "no",
];

/// Lower-cased words, plurals read as one ("pools" as "pool").
fn terms(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .filter(|w| !STOP.contains(&w.as_str()))
        .map(|w| {
            if let Some((_, english)) = GERMAN.iter().find(|(de, _)| *de == w) {
                return (*english).to_owned();
            }
            // "watches" as "watch", "pools" as "pool", "class" as itself.
            if let Some(one) = w.strip_suffix("es")
                && ["ch", "sh", "x", "ss"].iter().any(|end| one.ends_with(end))
            {
                return one.to_owned();
            }
            match w.strip_suffix('s') {
                Some(one) if one.len() > 2 && !one.ends_with('s') => one.to_owned(),
                _ => w,
            }
        })
        .collect()
}

/// At most [`SECTION_CHARS`] of `section` for `query`: from its start,
/// or, when the passage that says the most of the question ends past
/// what the model reads of it (Usage's "Monthly caps", the
/// feed's "Commits and pull requests"), its heading's line and the text
/// from that passage on.
#[must_use]
pub fn excerpt(section: &Section, query: &str) -> String {
    let start: String = section.text.chars().take(SECTION_CHARS).collect();
    let mut asked = terms(query);
    // A heading that already says the question's verb ("Make a pool" for
    // "add a pool") answers it from its start: the verb alone never
    // moves the passage on ("Add the AI Juggler connector…").
    let heading_verb = terms(&section.heading).first().and_then(|t| verb_group(t));
    if heading_verb.is_some() {
        asked.retain(|t| verb_group(t) != heading_verb);
    }
    // Its passages: each paragraph, list item and sub-heading, by where
    // it starts.
    let mut starts = vec![0];
    let mut at = 0;
    let mut blank = false;
    for line in section.text.split_inclusive('\n') {
        if at > 0 && (blank || line.starts_with("- ") || line.starts_with("### ")) {
            starts.push(at);
        }
        blank = line.trim().is_empty();
        at += line.len();
    }
    starts.push(section.text.len());
    let mut best = (0, 0, 0);
    for pair in starts.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let said = terms(section.text.get(from..to).unwrap_or_default());
        let score = asked.iter().filter(|t| said.contains(t)).count();
        if score > best.0 {
            best = (score, from, to);
        }
    }
    // The start holds that passage whole where the model reads
    // (its first `EXTRA_WORDS` characters): kept as it is.
    let (score, from, to) = best;
    let read = section
        .text
        .char_indices()
        .nth(EXTRA_WORDS)
        .map_or(section.text.len(), |(at, _)| at);
    if score == 0 || to <= read {
        return at_a_sentence_end(&start, section.text.chars().count() > SECTION_CHARS);
    }
    let heading = section.text.lines().next().unwrap_or_default();
    let rest = section.text.get(from..).unwrap_or_default();
    let whole = format!("{heading}\n\n{rest}");
    let cut = whole.chars().count() > SECTION_CHARS;
    at_a_sentence_end(&whole.chars().take(SECTION_CHARS).collect::<String>(), cut)
}

/// `text` ended at its last sentence end or line end when it was `cut`
/// (0.5.7, the control run, must 23: the pairing steps ended "turns
/// pairing off after"), never mid-sentence; whole otherwise.
fn at_a_sentence_end(text: &str, cut: bool) -> String {
    if !cut {
        return text.to_owned();
    }
    let end = text
        .char_indices()
        .filter(|(at, c)| {
            *c == '\n'
                || (matches!(c, '.' | '!' | '?')
                    && text[at + c.len_utf8()..]
                        .chars()
                        .next()
                        .is_none_or(char::is_whitespace))
        })
        .map(|(at, c)| at + c.len_utf8())
        .next_back();
    match end {
        Some(end) => text[..end].trim_end().to_owned(),
        None => text.to_owned(),
    }
}

/// The sections that best answer `query`, best first, at most `n`
/// (BM25, k1 1.2, b 0.75; a heading's and its page's words count three
/// times).
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    reason = "word counts of a few thousand, read as scores"
)]
pub fn search(query: &str, n: usize) -> Vec<Section> {
    let all = sections();
    let docs: Vec<Vec<String>> = all
        .iter()
        .map(|s| {
            // A heading's words and its page's name weigh more: a pools
            // question belongs on the Pools page first.
            let mut words = terms(&s.text);
            for _ in 0..2 {
                words.extend(terms(&s.heading));
                words.extend(page_terms(s.page));
            }
            words
        })
        .collect();
    let count = docs.len().max(1) as f64;
    let average = docs.iter().map(Vec::len).sum::<usize>() as f64 / count;
    let mut asked = terms(query);
    let verb = asked.iter().find_map(|t| verb_group(t));
    // The question's first word ("switch" in "switch a session to…").
    let lead = asked.first().cloned();
    asked.sort();
    asked.dedup();
    let mut scored: Vec<(f64, usize)> = docs
        .iter()
        .enumerate()
        .map(|(i, doc)| {
            let length = doc.len() as f64;
            let score: f64 = asked
                .iter()
                .map(|term| {
                    let holding = docs.iter().filter(|d| d.contains(term)).count() as f64;
                    let tf = doc.iter().filter(|w| *w == term).count() as f64;
                    if tf == 0.0 {
                        return 0.0;
                    }
                    let idf = ((count - holding + 0.5) / (holding + 0.5) + 1.0).ln();
                    idf * tf * 2.2 / (tf + 1.2 * (0.25 + 0.75 * length / average.max(1.0)))
                })
                .sum();
            // A page named by the question comes first ("pools" on Pools).
            // J22's follow-up: so is a section whose heading is all words
            // the question says, each a rare one in the guide ("Subagents"
            // for "a session's subagents", though "session" names another
            // page; never "Apps"), and no page's own name (a Floor question
            // stays on the Floor's page).
            let rare = |t: &String| {
                docs.iter().filter(|d| d.contains(t)).count() as f64 * 10.0 <= count
                    && !all.iter().any(|s| page_terms(s.page).contains(t))
            };
            let heading = all.get(i).map(|s| terms(&s.heading)).unwrap_or_default();
            // A section headed by the question's own kind of verb ("add a
            // watch" → "Make a watch", not "Open the Watches page"), or by
            // "Start a …" its first word ("switch a session" → "Start a
            // switch").
            let heading_verb = heading.first().and_then(|t| verb_group(t));
            let object = heading.get(1..).unwrap_or_default();
            let same_verb = (verb.is_some() && heading_verb == verb)
                || (heading_verb == Some(0) && lead.as_ref().is_some_and(|l| object.contains(l)));
            let page_named = all.get(i).is_some_and(|s| {
                page_terms(s.page).iter().any(|t| asked.contains(t))
                    || (!heading.is_empty()
                        && heading.iter().all(|t| asked.contains(t) && rare(t)))
                    // "Add an app" for "add a app": its verb and all it
                    // names asked, on whichever page.
                    || (same_verb
                        && !object.is_empty()
                        && object.iter().all(|t| asked.contains(t)))
            });
            (
                if page_named && score > 0.0 {
                    score + PAGE_FIRST + if same_verb { VERB_FIRST } else { 0.0 }
                } else {
                    score
                },
                i,
            )
        })
        .filter(|(score, _)| *score > 0.0)
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    // A section headed by the question's own verb on the page it names
    // ("Make a pool" for "add a pool") is the answer whole: another
    // section beside it only draws the writer off ("Desktop apps in a
    // pool").
    let n = if scored
        .first()
        .is_some_and(|(score, _)| *score >= PAGE_FIRST + VERB_FIRST)
    {
        1
    } else {
        n
    };
    scored
        .into_iter()
        .take(n)
        .filter_map(|(_, i)| all.get(i).cloned())
        .collect()
}

/// `guide`'s arguments.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct GuideArgs {
    /// What to look up, in the user's words.
    pub query: String,
}

/// `guide`.
pub struct Guide;

const GUIDE: ToolSpec = ToolSpec::read(
    "guide",
    "How to do something in AI Juggler: the user guide's sections for it.",
    || {
        shape::object(
            "Guide",
            &[("query", "What to look up, in a few words.", shape::text())],
        )
    },
    Cost::Cheap,
    700,
);

impl TypedTool for Guide {
    type Args = GuideArgs;

    fn spec(&self) -> &ToolSpec {
        &GUIDE
    }

    fn validate(&self, args: &GuideArgs) -> Result<(), ToolError> {
        super::query_within(&args.query)
    }

    fn run(&self, args: GuideArgs, _cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let found = search(&args.query, SECTIONS);
        let quoted = found
            .iter()
            .map(|s| Quoted {
                row: None,
                by: "guide",
                text: excerpt(s, &args.query),
            })
            .collect();
        Ok(ToolOutput {
            total: u32::try_from(found.len()).unwrap_or(u32::MAX),
            quoted,
            line: StepLine {
                key: "read_guide",
                args: vec![line_quote(&args.query)],
            },
            ..ToolOutput::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every page of `docs/guide` ships in the app (a page added there and
    /// not listed here fails).
    #[test]
    fn every_guide_page_ships() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/guide");
        let mut on_disk: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .filter_map(Result::ok)
            .filter_map(|e| e.file_name().to_str().map(str::to_owned))
            .filter_map(|n| n.strip_suffix(".md").map(str::to_owned))
            .collect();
        on_disk.sort();
        let mut listed: Vec<String> = PAGES.iter().map(|(p, _)| (*p).to_owned()).collect();
        listed.sort();
        assert_eq!(listed, on_disk);
    }

    /// `query` finds a section of `page` first.
    fn first_is(query: &str, page: &str) {
        let found = search(query, SECTIONS);
        assert!(
            found.first().is_some_and(|s| s.page == page),
            "{query}: {:?}",
            found
                .iter()
                .map(|s| (s.page, &s.heading))
                .collect::<Vec<_>>()
        );
    }

    /// A how-to question finds its own page's section first.
    #[test]
    fn a_how_to_finds_its_section() {
        for (query, page) in [
            ("how do I create a pool", "pools"),
            ("set a reminder", "reminders"),
            ("watch a session", "watches"),
            ("move a session to another account", "moves"),
        ] {
            first_is(query, page);
        }
        assert!(search("zzqx", SECTIONS).is_empty());
    }

    /// J22's follow-up: the how-to questions of the kinds and areas Bot
    /// now reads find their own page first, never Bot's page listing what
    /// to ask.
    #[test]
    fn the_newer_how_tos_find_their_pages() {
        for (query, page) in [
            ("How do I set a monthly cap?", "usage-and-limits"),
            (
                "How do I set a monthly cap on spending?",
                "usage-and-limits",
            ),
            ("How do I turn off notifications?", "notifications"),
            ("How do I stop notifications?", "notifications"),
            ("How do I see which ports are in use?", "processes"),
            ("How do I sign in to an app?", "first-run"),
            ("How do I see a session's subagents?", "whats-open"),
            ("How do I see the pull requests agents opened?", "home-feed"),
            ("How do I open the Floor?", "the-floor"),
            ("How do I add a watch?", "watches"),
        ] {
            first_is(query, page);
        }
    }

    /// A long section's passage that answers the question is kept, past
    /// the length its start would be cut at.
    #[test]
    fn a_long_section_keeps_the_passage_asked_about() {
        for (query, said) in [
            (
                "How do I set a monthly cap?",
                "choose **Set a monthly cap**",
            ),
            (
                "How do I see the pull requests agents opened?",
                "with a card for it",
            ),
            (
                "How do I turn off notifications?",
                "To turn notifications off",
            ),
            ("How do I add a watch?", "New watch"),
        ] {
            let found = search(query, SECTIONS);
            let first = found.first().unwrap();
            let read: String = excerpt(first, query).chars().take(EXTRA_WORDS).collect();
            assert!(read.contains(said), "{query}: {read}");
            assert!(excerpt(first, query).chars().count() <= SECTION_CHARS);
            // The control run, must 23: never cut mid-sentence.
            let said = excerpt(first, query);
            assert!(
                said.ends_with(['.', '!', '?', ':', ')', '`', '*'])
                    || said.chars().count() < SECTION_CHARS,
                "{query}: …{}",
                said.chars()
                    .rev()
                    .take(60)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>()
            );
        }
    }

    /// The control run, must 23: a cut text ends at a sentence end.
    #[test]
    fn a_cut_ends_at_a_sentence() {
        assert_eq!(
            super::at_a_sentence_end("Pair them. A code shows. It turns pairing off after", true),
            "Pair them. A code shows."
        );
        assert_eq!(super::at_a_sentence_end("Whole text", false), "Whole text");
        assert_eq!(
            super::at_a_sentence_end("v1.2 is out\nand more", true),
            "v1.2 is out"
        );
    }

    /// J22's follow-up: each how-to of the capability matrix finds the
    /// section that says how first, by its verb ("add a watch" → "Make a
    /// watch", "add a Mac" → "Pair two Macs", "switch a session" → "Start
    /// a switch", German words read as the guide's).
    #[test]
    fn each_how_to_finds_the_section_that_says_how() {
        for (query, page, heading) in [
            ("How do I add a account?", "accounts", "Add an app"),
            ("How do I add a app?", "accounts", "Add an app"),
            ("How do I add a project?", "projects", "Start a new project"),
            (
                "How do I add a session?",
                "sessions-and-the-terminal",
                "Start a session",
            ),
            ("How do I add a task?", "tasks", "Tasks"),
            ("How do I add a pool?", "pools", "Make a pool"),
            ("How do I make a pool?", "pools", "Make a pool"),
            ("How do I add a watch?", "watches", "Make a watch"),
            (
                "How do I add a reminder?",
                "reminders",
                "Remind me on a post",
            ),
            (
                "Wie kann ich eine Erinnerung setzen?",
                "reminders",
                "Remind me on a post",
            ),
            ("How do I add a move?", "moves", "Make a move"),
            ("How do I add a mac?", "fleet", "Pair two Macs"),
            (
                "How do I switch a session to another account?",
                "switching",
                "Start a switch",
            ),
            ("How do I open the Floor?", "the-floor", "Opening it"),
        ] {
            let found = search(query, SECTIONS);
            let first = found.first().unwrap();
            assert_eq!(
                (first.page, first.heading.as_str()),
                (page, heading),
                "{query}"
            );
        }
    }
}
