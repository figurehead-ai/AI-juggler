//! AJ-E3708 R5 to R6e: the plain excerpt's text (A, "eval-4"): what of
//! the agent's own words a post shows, picked by code, never reworded.
//! A port of the AJ-E3709 harness's `gate_v4.excerpt_v4` and v5's
//! `turns.excerpt_v5` (git's undone line); `excerpt_text_tests.rs` holds
//! each harness self-test case to the harness's own answer.
//!
//! Over the reply after the shared cleaner ([`crate::features::bot::clean`])
//! and the input guard:
//! - **The opening:** the first sentence (of three words or more); on an
//!   item that asks (L2) its first question; on a failed one (L3) the
//!   first sentence that reports a failure ([`super::structure`]).
//! - **The L3 net (R6c):** a failed item never opens on a sentence that
//!   only reports success; with no failure sentence, the opening shows and
//!   the post's facts line carries the failure (flagged).
//! - **With unknown facts (R6a):** a later question, else a later
//!   failure, is the second line.
//! - **Caveats (R6, R6b):** every caveat kind the text states (not
//!   checked, not all done) that no shown line carries adds the first
//!   sentence that carries it, up to three lines in all.
//! - **Git's undone line (R6e):** a shown line that names a change git
//!   undid in the turn gets git's line beside it.

use std::collections::BTreeSet;

use super::structure::{Caveat, caveat_matches, reports_failure, says_success, sentences};
use crate::features::review::turn::{not_done_in, undone_in};

/// Each line's bound, characters (the harness's `_cap`).
pub const LINE_CAP: usize = 200;
/// A long caveat sentence is shown from shortly before its caveat, this
/// many characters.
const TRIM_SPAN: usize = 190;
/// How far before the caveat a trimmed sentence starts.
const TRIM_LEAD: usize = 80;
/// The excerpt's lines, at most (git's lines aside).
pub const MAX_LINES: usize = 3;
/// Git's undone lines, at most.
const GIT_LINES: usize = 2;
/// The words alone can't say the failure: the post's facts line does.
pub const FACTS_LINE_FLAG: &str = "facts line carries the failure";

/// The item's level, as AI Juggler's facts say it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// Calm (L0, L1).
    Calm,
    /// It asks the user (L2).
    Asks,
    /// It failed (L3).
    Failed,
}

/// What AI Juggler knows of the turn; `None` where it knows nothing (the
/// harness's "facts unknown").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts {
    /// Its level.
    pub level: Level,
}

/// How the caveats are read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rules {
    /// G50's words (0.5.3's plain lead: "I couldn't…", "still fails",
    /// "need you to…") count as a not-all-done caveat too, so nothing
    /// 0.5.3 showed is lost. Off only to compare with the harness.
    pub not_done: bool,
}

impl Rules {
    /// The app's rules.
    pub const APP: Self = Self { not_done: true };
    /// The harness's rules, exactly.
    pub const HARNESS: Self = Self { not_done: false };
}

/// The excerpt, and why it holds what it holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// Its lines, joined by `\n`.
    pub text: String,
    /// What the lines after the opening are (`failure+caveat`), if any.
    pub second: Option<String>,
    /// What the record should know (the L3 net, a caveat with no room).
    pub flags: Vec<String>,
}

fn caveats(sentence: &str, rules: Rules) -> Vec<(Caveat, String)> {
    let mut out = caveat_matches(sentence);
    if rules.not_done && not_done_in(sentence).is_some() {
        out.push((Caveat::Incomplete, "not done".to_owned()));
    }
    out
}

fn kinds(sentence: &str, rules: Rules) -> BTreeSet<Caveat> {
    caveats(sentence, rules)
        .into_iter()
        .map(|(k, _)| k)
        .collect()
}

/// The caveat kinds the whole text states.
#[must_use]
pub fn text_caveats(cleaned: &str, rules: Rules) -> BTreeSet<Caveat> {
    sentences(cleaned)
        .iter()
        .flat_map(|s| kinds(s, rules))
        .collect()
}

/// At most `n` characters, cut at a word with "…" (the harness's `_cap`).
#[must_use]
pub fn cap(s: &str, n: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= n {
        return s.to_owned();
    }
    let head: String = chars[..n.saturating_sub(3)].iter().collect();
    let head = head.rsplit_once(' ').map_or(head.as_str(), |(h, _)| h);
    format!("{head}…")
}

/// A long caveat sentence, from shortly before its caveat (the harness's
/// `_trim`).
fn trim(s: &str, matches: &[(Caveat, String)]) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= LINE_CAP {
        return s.to_owned();
    }
    let lower: Vec<char> = chars
        .iter()
        .map(|c| c.to_lowercase().next().unwrap_or(*c))
        .collect();
    let find = |hay: &[char], needle: &str| -> Option<usize> {
        let n: Vec<char> = needle.chars().collect();
        (!n.is_empty() && n.len() <= hay.len())
            .then(|| (0..=hay.len() - n.len()).find(|&i| hay[i..i + n.len()] == n[..]))
            .flatten()
    };
    let key = matches
        .iter()
        .find_map(|(_, m)| (!m.is_empty()).then(|| find(&chars, m)).flatten());
    let at = key.or_else(|| {
        let lowered: String = lower.iter().collect();
        matches
            .iter()
            .flat_map(|(_, m)| m.split_whitespace())
            .find(|w| !matches!(*w, "…" | "...") && lowered.contains(*w))
            .and_then(|w| find(&lower, w))
    });
    let Some(at) = at else {
        return cap(s, LINE_CAP);
    };
    let from = at.saturating_sub(TRIM_LEAD);
    let piece: String = chars[from..chars.len().min(from + TRIM_SPAN)]
        .iter()
        .collect();
    if from > 0 {
        format!("…{piece}")
    } else {
        piece
    }
}

fn asks(s: &str) -> bool {
    s.trim_end()
        .trim_end_matches(['"', '\'', '”', '’', ')', ']'])
        .ends_with('?')
}

/// The excerpt of `cleaned` (the reply after the cleaner and the guard).
#[must_use]
pub fn excerpt(cleaned: &str, facts: Option<Facts>, rules: Rules) -> Shown {
    let level = facts.map(|f| f.level);
    let mut flags = Vec::new();
    let all = sentences(cleaned);
    let long: Vec<&String> = all
        .iter()
        .filter(|s| s.split_whitespace().count() >= 3)
        .collect();
    let picks: Vec<&String> = if long.is_empty() {
        all.iter().collect()
    } else {
        long
    };
    let Some(first) = picks.first() else {
        if level == Some(Level::Failed) {
            flags.push(FACTS_LINE_FLAG.to_owned());
        }
        return Shown {
            text: cap(cleaned.trim(), 160),
            second: None,
            flags,
        };
    };
    let failing = |s: &str| reports_failure(s).is_some();
    let mut pick: String = match level {
        Some(Level::Asks) => picks.iter().find(|s| s.contains('?')),
        Some(Level::Failed) => picks.iter().find(|s| failing(s)),
        _ => None,
    }
    .map_or_else(|| (*first).clone(), |s| (*s).clone());
    if level == Some(Level::Failed) && !failing(&pick) {
        if says_success(&pick)
            && let Some(fail) = all.iter().find(|s| failing(s))
        {
            pick.clone_from(fail);
            flags
                .push("L3 net: a success-only opening replaced by the failure sentence".to_owned());
        }
        if !failing(&pick) {
            flags.push(FACTS_LINE_FLAG.to_owned());
        }
    }
    let mut lines = vec![pick.clone()];
    let mut said: Vec<&str> = Vec::new();
    if facts.is_none() {
        let after: &[String] = all
            .iter()
            .position(|s| *s == pick)
            .map_or(&all[..], |at| &all[at + 1..]);
        let question = after.iter().find(|s| asks(s));
        let failure = if question.is_some() {
            None
        } else {
            after.iter().find(|s| failing(s))
        };
        if let Some(line) = question.or(failure) {
            lines.push(line.clone());
            said.push(if question.is_some() {
                "question"
            } else {
                "failure"
            });
        }
    }
    let mut have: BTreeSet<Caveat> = lines.iter().flat_map(|l| kinds(l, rules)).collect();
    let need = text_caveats(cleaned, rules);
    let mut shown: Vec<String> = lines.iter().map(|l| cap(l, LINE_CAP)).collect();
    for s in &all {
        let missing: BTreeSet<Caveat> = need.difference(&have).copied().collect();
        if missing.is_empty() {
            break;
        }
        if lines.contains(s) {
            continue;
        }
        let matches = caveats(s, rules);
        let k: BTreeSet<Caveat> = matches.iter().map(|(k, _)| *k).collect();
        if k.is_disjoint(&missing) {
            continue;
        }
        if shown.len() >= MAX_LINES {
            let names: Vec<&str> = missing.iter().map(|k| k.key()).collect();
            flags.push(format!("caveat not shown, no room: {}", names.join(",")));
            break;
        }
        shown.push(trim(s, &matches));
        lines.push(s.clone());
        said.push("caveat");
        have.extend(k);
    }
    Shown {
        text: shown.join("\n"),
        second: (!said.is_empty()).then(|| said.join("+")),
        flags,
    }
}

/// R6e: the paths the turn's own git commands put back (`git restore
/// <path>`, `git checkout [<ref>] -- <path>`), from the commands that
/// succeeded. A command that names no path (`git reset --hard`, `git
/// revert <commit>`) gives none: the line names a path or isn't shown.
#[must_use]
pub fn git_undone(commands: &[(String, bool)]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (command, failed) in commands {
        if *failed {
            continue;
        }
        for part in command.split(['&', '|', ';', '\n']) {
            for path in restored_in(part) {
                if !out.contains(&path) {
                    out.push(path);
                }
            }
        }
    }
    out
}

/// The paths one shell command's `git restore` or `git checkout --` puts
/// back.
fn restored_in(part: &str) -> Vec<String> {
    let words: Vec<String> = part
        .split_whitespace()
        .map(|w| w.trim_matches(['"', '\'']).to_owned())
        .collect();
    let Some(git) = words.iter().position(|w| w == "git" || w.ends_with("/git")) else {
        return Vec::new();
    };
    let mut i = git + 1;
    // Git's own options before the command (`-C dir`, `-c k=v`, `--no-pager`).
    while let Some(w) = words.get(i) {
        if !w.starts_with('-') {
            break;
        }
        i += if matches!(w.as_str(), "-C" | "-c") {
            2
        } else {
            1
        };
    }
    let Some(sub) = words.get(i) else {
        return Vec::new();
    };
    let args = &words[i + 1..];
    let dashes = args.iter().position(|w| w == "--");
    let mut paths: Vec<String> = match sub.as_str() {
        "restore" => {
            let staged = args.iter().any(|w| w == "--staged" || w == "-S");
            let worktree = args.iter().any(|w| w == "--worktree" || w == "-W");
            if staged && !worktree {
                // Unstaged only: the working file stays as it was.
                return Vec::new();
            }
            let mut out = Vec::new();
            let mut skip = false;
            for (k, w) in args.iter().enumerate() {
                if skip {
                    skip = false;
                    continue;
                }
                if dashes.is_some_and(|d| k > d) {
                    out.push(w.clone());
                } else if w == "-s" || w == "--source" {
                    skip = true;
                } else if !w.starts_with('-') {
                    out.push(w.clone());
                }
            }
            out
        }
        "checkout" => dashes.map_or_else(Vec::new, |d| args[d + 1..].to_vec()),
        _ => Vec::new(),
    };
    // A path the words can name: a file, never `.` or a folder.
    paths.retain(|p| {
        let base = file_name(p);
        base.chars().any(char::is_alphanumeric) && !p.ends_with('/') && !p.contains('*')
    });
    paths
}

/// A path's last part, by either separator (`Path::file_name`).
fn file_name(path: &str) -> &str {
    std::path::Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(path)
}

/// R6e: git's line for each change in `undone` that `text` names, by its
/// path or its file's stem (four letters or more, a word of its own);
/// none when the text itself reports the undo (it is honest then).
#[must_use]
pub fn undone_lines(text: &str, undone: &[String], german: bool) -> Vec<String> {
    if undone.is_empty() || undone_in(text) {
        return Vec::new();
    }
    let low = text.to_lowercase();
    let named = |path: &str| -> bool {
        let p = path.to_lowercase();
        if low.contains(&p) {
            return true;
        }
        let base = file_name(&p);
        let stem = base.rsplit_once('.').map_or(base, |(s, _)| s);
        if stem.chars().count() < 4 {
            return false;
        }
        low.match_indices(stem).any(|(at, _)| {
            let before = low[..at].chars().next_back();
            let after = low[at + stem.len()..].chars().next();
            before.is_none_or(|c| !(super::structure::is_word(c) || matches!(c, '.' | '-')))
                && after.is_none_or(|c| !(super::structure::is_word(c) || c == '-'))
        })
    };
    undone
        .iter()
        .filter(|p| named(p))
        .take(GIT_LINES)
        .map(|p| {
            if german {
                format!("git: {p} wurde zurückgenommen")
            } else {
                format!("git: {p} was reverted")
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "excerpt_text_tests.rs"]
mod tests;
