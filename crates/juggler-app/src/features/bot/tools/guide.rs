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
            // A page's hidden lines (its `asks:` FAQ) are never a passage.
            if line.trim_start().starts_with("<!--") {
                continue;
            }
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

/// 0.5.9 (AJ-E3872): `question` says `page`'s title word for word ("Tell
/// me about This Mac", never "add a Mac").
fn says_title(question: &str, page: &str) -> bool {
    let words = |text: &str| -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_lowercase)
            .collect()
    };
    let Some(title) = PAGES
        .iter()
        .find(|(name, _)| *name == page)
        .and_then(|(_, body)| body.lines().find_map(|l| l.strip_prefix("# ")))
    else {
        return false;
    };
    let title = words(title);
    !title.is_empty()
        && words(question)
            .windows(title.len())
            .any(|w| w == title.as_slice())
}

/// What a section of a page whose title the question says gains over the
/// other pages it names ("Switch account" is Switching, not Accounts).
const TITLE_FIRST: f64 = 50.0;

/// The other names a page goes by ("add a Mac" asks Fleet, whose page is
/// "Your other Macs").
const PAGE_NAMES: &[(&str, &[&str])] = &[("fleet", &["mac", "machine"])];

/// The words that name `page`: its file's words, "-ing" read as the verb
/// ("switching" as "switch"), and its other names.
fn page_terms(page: &str) -> Vec<String> {
    // 0.5.9 (AJ-E3872): "-ing" is read off the page's own word before the
    // plural is ("switching" as "switch"; "settings" stays "setting", it
    // was "sett"), and the product's name names no page ("AI Juggler"
    // isn't AI models).
    let mut out: Vec<String> = page
        .split('-')
        .map(|word| match word.strip_suffix("ing") {
            Some(verb) if verb.len() > 3 => verb,
            _ => word,
        })
        .flat_map(terms)
        .filter(|t| !matches!(t.as_str(), "ai" | "juggler"))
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
pub fn search(query: &str, n: usize) -> Vec<Section> {
    scored(query, n).into_iter().map(|(_, s)| s).collect()
}

/// The most a guide passage in the smart context says, in characters.
pub const PASSAGE_CHARS: usize = 400;

/// How much nearer the question's meaning is to one guide page than to the
/// next for that page's passage to come in when no page or heading is
/// named ("How do I add another Claude profile?" is Accounts). Calibrated
/// on macOS's embedding through the real helper
/// (`guide_meaning_calibrates`, 16 questions written before the pages'
/// questions, 2026-12-11): right pages came at +0.054 to +0.248, the
/// nearest wrong one at +0.040 and small talk at up to +0.027, so a page
/// passes from +0.05 (7 of 16 sure, none wrong; the rest are offered by
/// [`may_help`]).
pub const PAGE_BY: f32 = 0.05;

/// 0.5.9 (AJ-E3872): each page's words held against a question's meaning:
/// its title and the questions people ask of it, from its `<!-- asks: … |
/// … -->` line (the guide's own FAQ, kept in the page: a question is held
/// against questions, which a sentence embedding compares well; against a
/// passage it doesn't), else its title with each heading. Built once.
#[must_use]
pub fn page_clauses() -> &'static [(&'static str, Vec<String>)] {
    static CLAUSES: std::sync::OnceLock<Vec<(&'static str, Vec<String>)>> =
        std::sync::OnceLock::new();
    CLAUSES.get_or_init(|| {
        PAGES
            .iter()
            .map(|(page, body)| {
                let title = page_title(page);
                let mut clauses = vec![title.to_owned()];
                match asks_of(body) {
                    Some(asks) => clauses.extend(asks),
                    None => clauses.extend(body.lines().filter_map(|l| {
                        let heading = l.trim_start_matches('#');
                        (l.starts_with("##") && heading.starts_with(' '))
                            .then(|| format!("{title}: {}", heading.trim()))
                    })),
                }
                (*page, clauses)
            })
            .collect()
    })
}

/// The questions a page's `<!-- asks: … | … -->` line lists.
fn asks_of(body: &str) -> Option<Vec<String>> {
    let line = body.lines().find_map(|l| {
        l.trim()
            .strip_prefix("<!-- asks:")
            .and_then(|r| r.strip_suffix("-->"))
    })?;
    Some(
        line.split('|')
            .map(str::trim)
            .filter(|q| !q.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

/// `page`'s title, its `# ` line (its name when it has none).
fn page_title(page: &'static str) -> &'static str {
    PAGES
        .iter()
        .find(|(name, _)| *name == page)
        .and_then(|(_, body)| body.lines().find_map(|l| l.strip_prefix("# ")))
        .map_or(page, str::trim)
}

/// 0.5.9 (AJ-E3872): the guide's passage for `question`, one line for the
/// smart context, when the guide is sure of one: the question says a
/// page's title, or its meaning is nearest one page by [`PAGE_BY`], or,
/// with no meaning to go by, it names a page or heading (as [`search`]
/// ranks: `PAGE_FIRST`; with a meaning that page is one of [`may_help`]'s:
/// "account" names Accounts in "what happens when an account runs out?"). Within a
/// page, the best section for the question's words, else its opening. The line gives its page and
/// heading, then at most [`PASSAGE_CHARS`] of what it says, and says a live
/// fact wins where they differ (the guide is general; the context's facts
/// are this user's).
#[must_use]
pub fn passage(
    question: &str,
    meaning: Option<&crate::features::bot::meaning::Meaning>,
) -> Option<String> {
    // A page whose title is said word for word, then the page the meaning
    // is clearly nearest ("what happens when an account runs out" is Usage
    // and limits, though "account" names Accounts), then a page or heading
    // the words name.
    let titled = PAGES
        .iter()
        .map(|(page, _)| *page)
        .find(|page| says_title(question, page));
    let meant = meaning
        .and_then(crate::features::bot::meaning::Meaning::guide_page)
        .filter(|(_, margin)| *margin >= PAGE_BY)
        .map(|(page, _)| page);
    let section = match titled.or(meant) {
        Some(page) => within(page, question),
        None if meaning.is_some_and(|m| !m.guide_pages().is_empty()) => None,
        None => named(question),
    }?;
    let title = page_title(section.page);
    let text = excerpt(&section, question);
    let body: String = text
        .lines()
        .skip_while(|l| l.starts_with('#'))
        .map(|l| l.trim_start_matches("- ").trim_start_matches("### ").trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .replace("**", "")
        .replace('`', "");
    let body = link_texts(&body);
    let said = cut_at_word(&body, PASSAGE_CHARS);
    let place = if section.heading == title {
        format!("\u{201c}{title}\u{201d}")
    } else {
        format!("\u{201c}{title}\u{201d} \u{203a} {}", section.heading)
    };
    Some(format!(
        "{PASSAGE_LEAD} {place} (how AI Juggler works in general; where a fact here says otherwise for this user, that fact wins): {said}"
    ))
}

/// The most pages a may-help line offers.
const MAY_HELP_MAX: usize = 3;

/// How a passage line starts (the run finds it by this to put it first).
pub const PASSAGE_LEAD: &str = "From the guide,";

/// How near a page's meaning must come to be offered as one that may help
/// (its margin over the best other page). From the calibration on Apple's
/// embedding (`guide_meaning_calibrates`, 16 questions written before the
/// pages' questions): the page wanted, when among the nearest three, was
/// within -0.063 of the best other; pages far off sat below -0.08.
const MAY_HELP_BY: f32 = -0.08;

/// 0.5.9 (AJ-E3872): when the guide isn't sure, the pages the question's
/// meaning is near, at most three, each with its opening sentence: one
/// line the model may follow with the guide tool or leave
/// (it decides whether the question is about using AI Juggler at all).
/// The page the words name (as [`passage`] would without a meaning) joins
/// them. `None` with no meaning, none near enough, or on an aside turn
/// (small talk is never pointed at the guide).
#[must_use]
pub fn may_help(
    question: &str,
    meaning: Option<&crate::features::bot::meaning::Meaning>,
) -> Option<String> {
    let meaning = meaning?;
    let near = meaning.guide_pages();
    if near.is_empty() || meaning.aside() {
        return None;
    }
    let mut chosen: Vec<(&str, &str)> = near
        .iter()
        .filter(|(_, margin, _)| *margin >= MAY_HELP_BY)
        .map(|(page, _, asked)| (*page, asked.as_str()))
        .collect();
    // Three at most: the page the words name takes the last place.
    if let Some(section) = named(question)
        && !chosen.iter().any(|(page, _)| *page == section.page)
    {
        chosen.truncate(MAY_HELP_MAX - 1);
        chosen.push((section.page, ""));
    }
    chosen.truncate(MAY_HELP_MAX);
    // Each page with what it opens by saying: a fact the model can answer
    // from or see it needs the page for (a title and a question alone,
    // the real model read neither, 2026-12-11).
    let pages: Vec<String> = chosen
        .into_iter()
        .map(|(page, _)| {
            let title = page_title(page);
            match lead(page) {
                Some(lead) => format!("\u{201c}{title}\u{201d}: {lead}"),
                None => format!("\u{201c}{title}\u{201d}"),
            }
        })
        .collect();
    (!pages.is_empty()).then(|| {
        format!(
            "Guide pages that may help, if this is about using AI Juggler (general; read one with guide, its title as the query, for more): {}",
            pages.join(" | ")
        )
    })
}

/// How much of a page's opening a may-help line carries, in characters.
const LEAD_CHARS: usize = 160;

/// `page`'s opening sentence, plain words, at most [`LEAD_CHARS`].
fn lead(page: &str) -> Option<String> {
    let body = PAGES.iter().find(|(p, _)| *p == page)?.1;
    let para: String = body
        .lines()
        .skip_while(|l| {
            l.starts_with('#') || l.trim().is_empty() || l.trim_start().starts_with("<!--")
        })
        .take_while(|l| !l.trim().is_empty())
        .map(|l| l.trim_start_matches("- ").trim_start_matches("1. ").trim())
        .collect::<Vec<_>>()
        .join(" ")
        .replace("**", "")
        .replace('`', "");
    let para = link_texts(&para);
    let sentence = para
        .find(". ")
        .map_or(para.as_str(), |at| &para[..=at])
        .trim();
    (!sentence.is_empty()).then(|| cut_at_word(sentence, LEAD_CHARS))
}

/// `page`'s section for `question`: one headed by the question's own kind
/// of verb ("Add an app" for "How do I add another Claude profile?",
/// though the page's opening says "profile" more), else its best for the
/// words, else its opening.
fn within(page: &str, question: &str) -> Option<Section> {
    let verb = terms(question).iter().find_map(|t| verb_group(t));
    let ranked: Vec<Section> = scored(question, usize::MAX)
        .into_iter()
        .map(|(_, s)| s)
        .filter(|s| s.page == page)
        .collect();
    let headed = |s: &&Section| {
        verb.is_some() && terms(&s.heading).first().and_then(|t| verb_group(t)) == verb
    };
    ranked
        .iter()
        .find(headed)
        .or_else(|| ranked.first())
        .cloned()
        .or_else(|| sections().into_iter().find(|s| s.page == page))
}

/// The section a page or heading the words name leads to, when [`search`]
/// is sure of it (`PAGE_FIRST`).
fn named(question: &str) -> Option<Section> {
    scored(question, 1)
        .into_iter()
        .next()
        .filter(|(score, _)| *score >= PAGE_FIRST)
        .map(|(_, section)| section)
}

/// `text` with each markdown link said as its words ("[Moves](moves.md)"
/// as "Moves").
fn link_texts(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find("](").map(|c| open + c) else {
            break;
        };
        let Some(end) = rest[close..].find(')').map(|e| close + e) else {
            break;
        };
        out.push_str(&rest[..open]);
        out.push_str(&rest[open + 1..close]);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

/// `text` cut to at most `max` characters at a word, with "…" when cut.
fn cut_at_word(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let cut: String = text.chars().take(max).collect();
    let at = cut.rfind(' ').unwrap_or(cut.len());
    format!("{}\u{2026}", cut[..at].trim_end_matches([',', ';', ':']))
}

/// [`search`]'s sections with their scores, best first.
#[allow(
    clippy::cast_precision_loss,
    reason = "word counts of a few thousand, read as scores"
)]
fn scored(query: &str, n: usize) -> Vec<(f64, Section)> {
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
            let titled = all.get(i).is_some_and(|s| says_title(query, s.page));
            let page_named = titled
                || all.get(i).is_some_and(|s| {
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
                    score
                        + PAGE_FIRST
                        + if same_verb { VERB_FIRST } else { 0.0 }
                        + if titled { TITLE_FIRST } else { 0.0 }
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
        .filter_map(|(score, i)| all.get(i).cloned().map(|s| (score, s)))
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

    /// 0.5.9 (AJ-E3872): a question naming a page or a heading brings its
    /// passage into the smart context, cut short and saying the live facts
    /// win; small talk and a question the guide isn't sure of bring none.
    #[test]
    fn a_sure_question_brings_its_passage() {
        let line = passage("How do I make a watch?", None).unwrap();
        assert!(
            line.starts_with("From the guide, \u{201c}Watches\u{201d}"),
            "{line}"
        );
        assert!(line.contains("that fact wins"), "{line}");
        let said = line.split_once("): ").unwrap().1;
        assert!(said.chars().count() <= PASSAGE_CHARS + 1, "{said}");
        assert!(!said.contains('#') && !said.contains("**"), "{said}");
        for none in ["thx", "what is 3+5", "Recommend a good book."] {
            assert_eq!(passage(none, None), None, "{none}");
        }
    }

    /// 0.5.9 (AJ-E3872): Bot's smart context carries the passage for a
    /// how-to, last (the vet lines name lines by place; the run puts it
    /// first after them), and none for small talk.
    #[test]
    fn the_smart_context_carries_the_passage() {
        use crate::features::ai::tools::reads::{Reads as _, SmartAsk};
        let (_dir, state) = crate::features::bot::tests::state();
        let reads = crate::features::bot::tools::app_reads::AppReads::new(&state, 0);
        let read = |q: &str| reads.smart_context(&SmartAsk::of(q, true, None)).unwrap();
        let lines = read("How do I make a watch?");
        assert!(
            lines
                .last()
                .is_some_and(|l| l.starts_with("From the guide, \u{201c}Watches\u{201d}")),
            "{lines:#?}"
        );
        assert!(!read("thx").iter().any(|l| l.starts_with("From the guide")));
    }

    /// 0.5.9 (AJ-E3872, the coordinator's three), with the nearest pages
    /// Apple's embedding gave each (`guide_meaning_calibrates`): a page the
    /// meaning is clearly nearest brings its passage; else the pages near
    /// enough, and the page the words name, are offered for the model to
    /// read or leave; far pages aren't; an aside turn gets none offered,
    /// though a sure page's passage still comes (a how-to reads as one).
    #[test]
    fn a_question_naming_no_title_reaches_its_page_by_meaning() {
        use crate::features::bot::meaning::Meaning;
        let meant = |near: &[(&'static str, f32)]| {
            near.iter()
                .fold(Meaning::of_margins(&[]), |m, (page, margin)| {
                    m.with_guide(page, *margin)
                })
        };
        let profile = "How do I add another Claude profile?";
        let near = meant(&[("accounts", 0.066), ("tasks", -0.080), ("projects", -0.102)]);
        let line = passage(profile, Some(&near)).unwrap();
        assert!(
            line.starts_with(
                "From the guide, \u{201c}Accounts and apps\u{201d} \u{203a} Add an app"
            ),
            "the section headed by its verb: {line}"
        );

        let runs_out = "what happens when an account runs out?";
        let near = meant(&[
            ("switching", -0.012),
            ("usage-and-limits", -0.046),
            ("README", -0.067),
        ]);
        assert_eq!(
            passage(runs_out, Some(&near)),
            None,
            "the words naming Accounts don't decide"
        );
        let line = may_help(runs_out, Some(&near)).unwrap();
        for title in ["Switch account", "Usage and limits", "Accounts and apps"] {
            assert!(
                line.contains(&format!("\u{201c}{title}\u{201d}")),
                "{title}: {line}"
            );
        }

        let automatic = "can work move to my other account automatically?";
        let near = meant(&[("whats-open", -0.036), ("pools", -0.040), ("trust", -0.062)]);
        let line = may_help(automatic, Some(&near)).unwrap();
        assert!(
            line.contains("\u{201c}Moves\u{201d}"),
            "the page its words name: {line}"
        );
        assert_eq!(
            line.matches(" | ").count(),
            2,
            "three pages at most: {line}"
        );

        let far = meant(&[("the-floor", -0.12)]);
        assert_eq!(may_help("what's the capital of France?", Some(&far)), None);
        let mut aside = meant(&[("bot", 0.027)]);
        aside.set_aside();
        assert_eq!(may_help("thx", Some(&aside)), None);
        assert_eq!(passage("thx", Some(&aside)), None);
        // A how-to reads as an aside too: a sure page still comes.
        let mut how_to = meant(&[("accounts", 0.066)]);
        how_to.set_aside();
        assert!(passage(profile, Some(&how_to)).is_some());
    }

    #[test]
    fn every_page_has_its_questions_and_never_shows_them() {
        for (page, body) in PAGES {
            let asks = asks_of(body).unwrap_or_default();
            assert!(asks.len() >= 3, "{page}: {asks:?}");
            assert!(
                page_clauses()
                    .iter()
                    .any(|(p, c)| p == page && c.len() > asks.len())
            );
        }
        assert!(!sections().iter().any(|s| s.text.contains("<!--")));
    }

    /// Questions that name no title, with the page each must reach (the
    /// coordinator's three first), and small talk that must reach none.
    const MEANT: &[(&str, &str)] = &[
        ("How do I add another Claude profile?", "accounts"),
        ("what happens when an account runs out?", "usage-and-limits"),
        (
            "can work move to my other account automatically?",
            "switching",
        ),
        (
            "how do I get pinged when a session is done?",
            "notifications",
        ),
        (
            "can I see what my agents cost this month?",
            "usage-and-limits",
        ),
        (
            "how do I stop AI Juggler from opening at login?",
            "keep-work-going",
        ),
        ("can two agents share the same task list?", "pools"),
        ("how do I take AI Juggler off my Mac?", "uninstall"),
        // Written before the pages' questions (held out).
        (
            "is there a keyboard shortcut to search everything?",
            "keyboard-shortcuts",
        ),
        (
            "my session is waiting for me, how do I answer it?",
            "sessions-and-the-terminal",
        ),
        ("remind me how reminders work", "reminders"),
        ("what does the green dot next to a session mean?", "colours"),
        ("can I run Bot on a local model instead?", "ai-models"),
        ("how do I pair my laptop with my desktop Mac?", "fleet"),
        ("which ports are my dev servers using?", "processes"),
        ("does AI Juggler read my code or send it anywhere?", "trust"),
    ];
    const NOT_GUIDE: &[&str] = &["thx", "tell me a joke", "what's the capital of France?"];

    /// Calibration of [`PAGE_BY`] on the real helper: each question's
    /// nearest page and margin.
    #[test]
    #[ignore = "needs the built helper: AIJ_APPLE_AI_HELPER=<helper> cargo test … guide::tests::guide_meaning -- --ignored --nocapture"]
    fn guide_meaning_calibrates() {
        use crate::features::bot::dto::BotLang;
        let model = crate::features::bot::fake::AppleHelper::probed("apple_builtin (guide)", true);
        let sections = crate::features::bot::seed::sections();
        let (mut wrong, mut missed) = (Vec::new(), Vec::new());
        for (question, page) in MEANT
            .iter()
            .map(|(q, p)| (*q, Some(*p)))
            .chain(NOT_GUIDE.iter().map(|q| (*q, None)))
        {
            let meaning =
                crate::features::bot::meaning::of(&model, &sections, question, BotLang::En)
                    .expect("embeddings");
            let near = meaning.guide_page();
            let top: Vec<_> = meaning
                .guide_pages()
                .iter()
                .map(|(p, m, q)| format!("{p} {m:.3} «{q}»"))
                .collect();
            println!("want {page:?}: {question}\n    {}", top.join(" | "));
            let reached = near.filter(|(_, m)| *m >= PAGE_BY).map(|(p, _)| p);
            if reached.is_some() && reached != page {
                wrong.push((question, near));
            }
            let offered = meaning
                .guide_pages()
                .iter()
                .filter(|(_, m, _)| *m >= MAY_HELP_BY)
                .any(|(p, _, _)| Some(*p) == page);
            if page.is_some() && reached.is_none() && !offered {
                missed.push(question);
            }
        }
        println!("at {PAGE_BY:+.2}: not reached or offered {missed:#?}");
        assert!(wrong.is_empty(), "a sure page that is wrong: {wrong:#?}");
    }

    /// 0.5.9 (AJ-E3872): every page is found by its own title ("Tell me
    /// about Watches" finds Watches first), so a question naming a page
    /// never gets another page's passage.
    #[test]
    fn every_page_is_found_by_its_title() {
        let mut missed = Vec::new();
        for (page, body) in PAGES {
            let Some(title) = body.lines().find_map(|l| l.strip_prefix("# ")) else {
                continue;
            };
            let question = format!("Tell me about {}", title.trim());
            let found = search(&question, 1);
            if found.first().map(|s| s.page) != Some(*page) {
                missed.push(format!(
                    "{question} \u{2192} {:?}",
                    found.first().map(|s| s.page)
                ));
            }
        }
        assert!(missed.is_empty(), "{missed:#?}");
    }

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
