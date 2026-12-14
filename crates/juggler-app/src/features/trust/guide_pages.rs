//! AJ-E3872 R4: the user guide's pages the app opens, by id: every page
//! bundled for Bot (`bot::tools::guide::PAGES`, the one list), with its
//! title and its sections' headings, each with the anchor the guide route
//! opens it at (the repository's own, GitHub's rule).
//!
//! A Bot answer that names a guide page or one of its sections ("the
//! guide's “Accounts” › Add an app") is linked by the UI to it by id
//! (`ui/src/lib/bot-places.ts`), through the guide route
//! (`trust_open("guide", "accounts#add-an-app")`). Like the command map,
//! [`tests::guide_pages_ts_is_written`] writes the list for the UI
//! (`ui/src/types/generated/guidePages.ts`) when `cargo test` runs, and
//! `scripts/ts_types_fresh.sh` fails when what it wrote isn't committed,
//! so the UI never names a page or section the guide doesn't have.

use serde::Serialize;

use crate::features::bot::tools::guide::PAGES;

/// One section of a page: its heading in plain words and its anchor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GuideSection {
    /// Its heading, in plain words ("Add an app").
    pub heading: String,
    /// Its anchor on the page ("add-an-app").
    pub anchor: String,
}

/// One page: its id (its file's name), its title and its sections.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GuidePage {
    /// Its file's name, the id the guide route opens (`accounts`).
    pub id: &'static str,
    /// Its title ("Accounts").
    pub title: String,
    /// Its sections, in order.
    pub sections: Vec<GuideSection>,
}

/// Whether the guide has page `id`.
#[must_use]
pub fn known(id: &str) -> bool {
    PAGES.iter().any(|(name, _)| *name == id)
}

/// Every page, in the bundle's order.
#[must_use]
pub fn pages() -> Vec<GuidePage> {
    PAGES.iter().map(|(id, body)| page(id, body)).collect()
}

fn page(id: &'static str, body: &str) -> GuidePage {
    let mut title = String::new();
    let mut sections = Vec::new();
    let mut taken: Vec<String> = Vec::new();
    let mut fenced = false;
    for line in body.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let hashes = line.chars().take_while(|c| *c == '#').count();
        let Some(words) = line.get(hashes..).and_then(|rest| rest.strip_prefix(' ')) else {
            continue;
        };
        if hashes == 0 || hashes > 6 {
            continue;
        }
        let words = plain(words);
        let slug = slug(&words);
        // GitHub numbers a repeated anchor: the second is `-1`.
        let repeats = taken.iter().filter(|one| **one == slug).count();
        let anchor = if repeats == 0 {
            slug.clone()
        } else {
            format!("{slug}-{repeats}")
        };
        taken.push(slug);
        if hashes == 1 {
            if title.is_empty() {
                title = words;
            }
            continue;
        }
        // Only an anchor the guide route opens: plain letters, digits and
        // hyphens (a heading with others is linked by its page alone).
        let plain_anchor = !anchor.is_empty()
            && anchor
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if plain_anchor {
            sections.push(GuideSection {
                heading: words,
                anchor,
            });
        }
    }
    GuidePage {
        id,
        title: if title.is_empty() {
            id.to_owned()
        } else {
            title
        },
        sections,
    }
}

/// A heading as it reads: no emphasis, code marks or link targets.
fn plain(words: &str) -> String {
    let mut out = String::with_capacity(words.len());
    let mut rest = words.trim();
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find("](").map(|at| open + at) else {
            break;
        };
        let Some(end) = rest[close..].find(')').map(|at| close + at) else {
            break;
        };
        out.push_str(&rest[..open]);
        out.push_str(&rest[open + 1..close]);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out.replace(['*', '`'], "").trim().to_owned()
}

/// GitHub's anchor for a heading: lower case, punctuation dropped (but
/// hyphens and underscores), each space a hyphen.
fn slug(words: &str) -> String {
    words
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The UI's copy of the list.
    fn rendered() -> String {
        // A page a line: small to ship, and a page's change is one line.
        let lines: Vec<String> = pages()
            .iter()
            .map(|page| serde_json::to_string(page).unwrap_or_default())
            .collect();
        let json = format!("[\n  {}\n]", lines.join(",\n  "));
        format!(
            "// Generated by crates/juggler-app/src/features/trust/guide_pages.rs (AJ-E3872 R4).\n\
             // Do not edit: `cargo test -p juggler-app --lib guide_pages` writes it.\n\n\
             /** A section of a guide page: its heading and its anchor. */\n\
             export interface GuideSection {{\n  heading: string;\n  anchor: string;\n}}\n\n\
             /** A guide page the app opens by id (`trust_open(\"guide\", id)`). */\n\
             export interface GuidePage {{\n  id: string;\n  title: string;\n  sections: readonly GuideSection[];\n}}\n\n\
             /** Every page of the user guide as this version ships it. */\n\
             export const GUIDE_PAGES: readonly GuidePage[] = {json};\n"
        )
    }

    /// Writes `guidePages.ts`; `scripts/ts_types_fresh.sh` fails when it
    /// isn't committed.
    #[test]
    fn guide_pages_ts_is_written() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../ui/src/types/generated/guidePages.ts");
        let text = rendered();
        if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
            std::fs::write(&path, text).unwrap();
        }
    }

    #[test]
    fn every_page_has_its_title_and_its_sections_their_anchors() {
        let all = pages();
        assert_eq!(all.len(), PAGES.len());
        let accounts = all.iter().find(|page| page.id == "accounts").unwrap();
        assert_eq!(accounts.title, "Accounts and apps");
        assert!(
            accounts
                .sections
                .iter()
                .any(|s| s.heading == "Add an app" && s.anchor == "add-an-app"),
            "{:?}",
            accounts.sections
        );
        for page in &all {
            assert!(!page.title.is_empty(), "{}", page.id);
            for section in &page.sections {
                assert!(
                    !section.anchor.starts_with('-'),
                    "{}#{}",
                    page.id,
                    section.anchor
                );
            }
        }
    }

    #[test]
    fn anchors_follow_the_repository_s_rule() {
        assert_eq!(slug("About & updates"), "about--updates");
        assert_eq!(slug("\"This is wrong\""), "this-is-wrong");
        assert_eq!(slug("Settings › Desktop apps"), "settings--desktop-apps");
        assert_eq!(
            plain("**Keep alive** and [Moves](moves.md)"),
            "Keep alive and Moves"
        );
        let page = page(
            "x",
            "# X\n\n## Same\n\n```\n## not a heading\n```\n\n## Same\n\n## Café\n",
        );
        let anchors: Vec<&str> = page.sections.iter().map(|s| s.anchor.as_str()).collect();
        assert_eq!(
            anchors,
            ["same", "same-1"],
            "a repeat numbered; an anchor the route refuses left out"
        );
    }
}
