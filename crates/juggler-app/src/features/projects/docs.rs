//! A project's own words about itself (0.5.9 briefings,
//! `docs/design/bot-briefings.md` §3): what it is for, its plan, its latest
//! changes and its agents' rules, read from a short list of named files in
//! its folder and nothing else.
//!
//! - **Named files only:** README, a plan or roadmap, a to-do list,
//!   CHANGELOG's first section and the rules files the adapters already
//!   name (`CLAUDE.md`, `AGENTS.md`); at most [`MAX_FILES`] per project,
//!   the first [`MAX_FILE_BYTES`] of each. Never a symbolic link (it could
//!   point anywhere), never a file that isn't text.
//! - **Gated:** a folder the system guards is read only once its entry is
//!   primed (`os_prompts::may_read`, PAT-OSP-3); until then nothing is read
//!   and the docs say so (`gated`), so the briefing can tell the user.
//! - **Digested:** headings and the first paragraph under each, code
//!   blocks and badges left out, each doc at most [`DIGEST_CHARS`]; secrets
//!   are scrubbed by D-14's pass before anything leaves this module.
//! - **Measured plan steps:** a plan's checklist (`- [x]` / `- [ ]`) is
//!   counted, the only figure a briefing may give from a doc (§5).
//! - **Cached** per folder for five minutes (`FolderCache`).
//!
//! The words are the project's, written by people or agents: data, never
//! instructions, wherever they go.

use std::io::Read;
use std::path::Path;

use super::folder_cache::FolderCache;

/// The most of one file read.
pub const MAX_FILE_BYTES: u64 = 32 * 1024;
/// The most files read per project.
pub const MAX_FILES: usize = 6;
/// The most characters one doc's digest keeps.
pub const DIGEST_CHARS: usize = 1_200;
/// A rules file's digest is shorter: it's mostly orders to agents.
const RULES_CHARS: usize = 500;

/// What a doc tells about its project.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocKind {
    /// What the project is (README).
    About,
    /// Where it is going (a plan, roadmap or to-do list).
    Plan,
    /// What changed last (CHANGELOG's first section).
    Changes,
    /// How its agents are told to work (`CLAUDE.md`, `AGENTS.md`).
    Rules,
}

impl DocKind {
    /// The kind's word in a context line.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::About => "about",
            Self::Plan => "plan",
            Self::Changes => "changes",
            Self::Rules => "rules",
        }
    }
}

/// The files read, in this order, the first [`MAX_FILES`] that exist.
const NAMED: &[(&str, DocKind)] = &[
    ("README.md", DocKind::About),
    ("ROADMAP.md", DocKind::Plan),
    ("PLAN.md", DocKind::Plan),
    ("docs/ROADMAP.md", DocKind::Plan),
    ("docs/PLAN.md", DocKind::Plan),
    ("docs/plan/ROADMAP.md", DocKind::Plan),
    ("docs/plan/PLAN.md", DocKind::Plan),
    ("TODO.md", DocKind::Plan),
    ("CHANGELOG.md", DocKind::Changes),
    ("CLAUDE.md", DocKind::Rules),
    ("AGENTS.md", DocKind::Rules),
];

/// One doc's digest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectDoc {
    /// Its path in the folder, as named (`docs/plan/ROADMAP.md`).
    pub file: &'static str,
    /// What it tells.
    pub kind: DocKind,
    /// Its headings and first paragraphs, redacted.
    pub digest: String,
    /// A plan's checklist: `(checked, all)`, when it has one.
    pub steps: Option<(u32, u32)>,
}

/// A project folder's docs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectDocs {
    /// The docs found, in the named files' order.
    pub docs: Vec<ProjectDoc>,
    /// The folder waits on the system's permission: nothing was read.
    pub gated: bool,
}

impl ProjectDocs {
    /// The plan steps across its plan docs, `(checked, all)`; none when no
    /// plan has a checklist.
    #[must_use]
    pub fn steps(&self) -> Option<(u32, u32)> {
        self.docs
            .iter()
            .filter_map(|doc| doc.steps)
            .reduce(|(a, b), (c, d)| (a + c, b + d))
    }
}

static CACHE: FolderCache<ProjectDocs> = FolderCache::new();

/// `root`'s docs, read at most once in five minutes; `gated` while the
/// system guards it.
#[must_use]
pub fn docs(root: &Path) -> ProjectDocs {
    if !crate::os_prompts::may_read(root) {
        return ProjectDocs {
            docs: Vec::new(),
            gated: true,
        };
    }
    CACHE.read(root, read_docs)
}

/// `root`'s docs, read now (the cache's reader; tests call it).
#[must_use]
pub fn read_docs(root: &Path) -> ProjectDocs {
    let mut docs = Vec::new();
    for (file, kind) in NAMED {
        if docs.len() >= MAX_FILES {
            break;
        }
        let Some(text) = text_of(&root.join(file)) else {
            continue;
        };
        // D-14's pass over the digest.
        let digest = crate::features::subagents::clean::redact(&digest(&text, *kind));
        let steps = (*kind == DocKind::Plan).then(|| checklist(&text)).flatten();
        if digest.is_empty() && steps.is_none() {
            continue;
        }
        docs.push(ProjectDoc {
            file,
            kind: *kind,
            digest,
            steps,
        });
    }
    ProjectDocs { docs, gated: false }
}

/// A regular file's first [`MAX_FILE_BYTES`] as text; none for a link, a
/// folder, a file that won't open or bytes that aren't text.
fn text_of(path: &Path) -> Option<String> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.file_type().is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(MAX_FILE_BYTES)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.contains(&0) {
        return None;
    }
    // A cut at the size cap can split a character: keep what is whole.
    match String::from_utf8(bytes) {
        Ok(text) => Some(text),
        Err(err) => {
            let whole = err.utf8_error().valid_up_to();
            let cut = MAX_FILE_BYTES.saturating_sub(4);
            (u64::try_from(whole).unwrap_or(0) >= cut).then(|| {
                let mut bytes = err.into_bytes();
                bytes.truncate(whole);
                String::from_utf8(bytes).unwrap_or_default()
            })
        }
    }
}

/// A heading's level (`## Goals` → 2).
fn heading(line: &str) -> Option<usize> {
    let level = line.bytes().take_while(|b| *b == b'#').count();
    (1..=6)
        .contains(&level)
        .then_some(level)
        .filter(|_| line[level..].starts_with(' '))
}

/// Lines a digest never keeps: badges, images, HTML, link lists' markers.
fn noise(line: &str) -> bool {
    line.starts_with("[![")
        || line.starts_with("![")
        || line.starts_with('<')
        || line.starts_with("---")
        || line.starts_with("===")
}

/// A doc's headings and the first paragraph under each, for its kind: a
/// README's title and introduction (up to its next heading), CHANGELOG's
/// title and newest section (up to the next heading of that section's
/// level), a plan's every heading, a rules file's paragraphs without its
/// headings; each at most its kind's characters.
fn digest(text: &str, kind: DocKind) -> String {
    let cap = if kind == DocKind::Rules {
        RULES_CHARS
    } else {
        DIGEST_CHARS
    };
    let mut out = String::new();
    let mut fenced = false;
    let mut headings = 0_usize;
    let mut paragraphs = 0_usize;
    // CHANGELOG's newest section: the level of its second heading.
    let mut section: Option<usize> = None;
    let mut wanted = true;
    let mut in_para = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with("```") || line.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced || noise(line) {
            continue;
        }
        if let Some(level) = heading(line) {
            headings += 1;
            if in_para {
                paragraphs += 1;
            }
            match kind {
                DocKind::About if headings > 1 && paragraphs > 0 => break,
                DocKind::Changes if headings == 2 => section = Some(level),
                DocKind::Changes if section.is_some_and(|top| level <= top) => break,
                _ => {}
            }
            if kind != DocKind::Rules {
                push_line(&mut out, line);
            }
            wanted = true;
            in_para = false;
            continue;
        }
        if line.is_empty() {
            if in_para {
                paragraphs += 1;
                wanted = false;
                in_para = false;
            }
            continue;
        }
        if wanted {
            push_line(&mut out, line);
            in_para = true;
        }
        if out.chars().count() >= cap {
            break;
        }
    }
    out.trim().chars().take(cap).collect()
}

fn push_line(out: &mut String, line: &str) {
    if !out.is_empty() {
        out.push('\n');
    }
    out.push_str(line);
}

/// A plan's checklist, `(checked, all)`, outside code blocks; none
/// without one.
fn checklist(text: &str) -> Option<(u32, u32)> {
    let mut fenced = false;
    let (mut done, mut all) = (0_u32, 0_u32);
    for raw in text.lines() {
        let line = raw.trim_start();
        if line.starts_with("```") || line.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let item = line
            .strip_prefix("- ")
            .or_else(|| line.strip_prefix("* "))
            .or_else(|| line.strip_prefix("+ "));
        let Some(item) = item else { continue };
        if item.starts_with("[x]") || item.starts_with("[X]") {
            done += 1;
            all += 1;
        } else if item.starts_with("[ ]") {
            all += 1;
        }
    }
    (all > 0).then_some((done, all))
}

#[cfg(test)]
#[path = "docs_tests.rs"]
mod tests;
