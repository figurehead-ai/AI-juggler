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
                words.extend(terms(s.page));
            }
            words
        })
        .collect();
    let count = docs.len().max(1) as f64;
    let average = docs.iter().map(Vec::len).sum::<usize>() as f64 / count;
    let mut asked = terms(query);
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
            let page_named = all
                .get(i)
                .is_some_and(|s| terms(s.page).iter().any(|t| asked.contains(t)));
            (
                if page_named && score > 0.0 {
                    score + PAGE_FIRST
                } else {
                    score
                },
                i,
            )
        })
        .filter(|(score, _)| *score > 0.0)
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    scored
        .into_iter()
        .take(n)
        .filter_map(|(_, i)| all.get(i).cloned())
        .collect()
}

/// Whether a question asks how to do something (the `guide` is routed
/// in for it, J22 §3.3).
#[must_use]
pub fn asks_how(question: &str) -> bool {
    let lower = question.trim().to_lowercase();
    [
        "how do i ",
        "how can i ",
        "how to ",
        "how does ",
        "where do i ",
        "where can i ",
        "can i ",
        "what is a ",
        "wie kann ich ",
        "wie mache ich ",
        "wo finde ich ",
        "was ist ein ",
    ]
    .iter()
    .any(|cue| lower.starts_with(cue))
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
        if args.query.chars().count() > 200 {
            return Err(ToolError::BadArgs {
                field: "query".to_owned(),
                why: "must be at most 200 characters",
            });
        }
        Ok(())
    }

    fn run(&self, args: GuideArgs, _cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let found = search(&args.query, SECTIONS);
        let quoted = found
            .iter()
            .map(|s| Quoted {
                row: None,
                by: "guide",
                text: s.text.chars().take(SECTION_CHARS).collect(),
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

    /// A how-to question finds its own page's section first.
    #[test]
    fn a_how_to_finds_its_section() {
        for (query, page) in [
            ("how do I create a pool", "pools"),
            ("set a reminder", "reminders"),
            ("watch a session", "watches"),
            ("move a session to another account", "moves"),
        ] {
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
        assert!(search("zzqx", SECTIONS).is_empty());
    }

    /// Only a how-to question routes the guide in.
    #[test]
    fn only_a_how_to_asks_the_guide() {
        for how in [
            "How do I create a pool?",
            "how can I set a reminder",
            "Wie kann ich einen Pool anlegen?",
        ] {
            assert!(asks_how(how), "{how}");
        }
        for not in [
            "what are my sessions",
            "what is api doing",
            "How many pools are there?",
        ] {
            assert!(!asks_how(not), "{not}");
        }
    }
}
