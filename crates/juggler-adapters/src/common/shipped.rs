//! AJ-E3706: the one shared, pure parser of what a command shipped
//! ([`juggler_adapter::shipped`]): a `git commit` that succeeded, read
//! from its `[branch sha] subject` line, and a `gh pr create` or
//! `glab mr create` that printed its pull request's link; and Claude
//! Code's own `pr-link` transcript line ([`pr_link`]).
//!
//! **Pure.** Text in, facts out: nothing runs git or `gh`, nothing is
//! fetched, no file is read. A command is read as a shell line (quotes,
//! `&&`, `;`, `|`, `git -C dir`), and its output only from its head
//! ([`OUTPUT_HEAD`]).
//!
//! **Never guessed.** A command whose exit says it failed ships nothing;
//! one whose exit isn't kept ships only what its output shows (a commit's
//! line, a link). A commit is told only when its line is in the output,
//! never from the command alone; a link only in a known pull request
//! shape ([`PullRequest::from_url`]), and never one the tool says already
//! existed.

use juggler_adapter::shipped::{Commit, PullRequest, SUBJECT_MAX, Shipped};
use serde_json::Value;

/// How much of a command's output is read, at most (its head).
pub const OUTPUT_HEAD: usize = 2_048;

/// The head of `output`: at most [`OUTPUT_HEAD`] bytes, cut on a
/// character's boundary.
#[must_use]
pub fn head(output: &str) -> &str {
    if output.len() <= OUTPUT_HEAD {
        return output;
    }
    let mut end = OUTPUT_HEAD;
    while !output.is_char_boundary(end) {
        end -= 1;
    }
    &output[..end]
}

/// Whether `command` might ship something (a cheap look before its
/// output is kept: `git … commit`, `gh pr create`, `glab mr create`).
#[must_use]
pub fn may_ship(command: &str) -> bool {
    (command.contains("git") && command.contains("commit"))
        || (command.contains("gh") && command.contains("pr") && command.contains("create"))
        || (command.contains("glab") && command.contains("mr") && command.contains("create"))
}

/// What one shell command asks for.
#[derive(Debug, PartialEq, Eq)]
enum Asks {
    Commit,
    PullRequest { title: Option<String> },
}

/// What `command` shipped, by its exit (`None`: not kept) and the head of
/// its output: each commit whose line its output shows (at most one per
/// `git commit` in it), then the pull request whose link it printed.
#[must_use]
pub fn parse(command: &str, exit: Option<i64>, output: &str) -> Vec<Shipped> {
    if exit.is_some_and(|code| code != 0) || !may_ship(command) {
        return Vec::new();
    }
    let asks: Vec<Asks> = segments(command)
        .iter()
        .filter_map(|words| asks_of(words))
        .collect();
    if asks.is_empty() {
        return Vec::new();
    }
    let output = head(output);
    let mut out = Vec::new();
    let commits = asks.iter().filter(|ask| **ask == Asks::Commit).count();
    let amend = command.contains("--amend");
    out.extend(
        output
            .lines()
            .filter_map(commit_line)
            .take(commits)
            .map(|mut commit| {
                commit.amended = amend;
                Shipped::Commit(commit)
            }),
    );
    if let Some(title) = asks.iter().find_map(|ask| match ask {
        Asks::PullRequest { title } => Some(title.clone()),
        Asks::Commit => None,
    }) && let Some(mut pr) = printed_link(output)
    {
        pr.title = title;
        out.push(Shipped::PullRequest(pr));
    }
    out
}

/// A shell line's simple commands, each as its words (quotes taken off,
/// a backslash's next character kept), split at `&&`, `||`, `;`, `|`,
/// `&` and line breaks outside quotes.
fn segments(command: &str) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut chars = command.chars().peekable();
    let end_word = |words: &mut Vec<String>, word: &mut String, in_word: &mut bool| {
        if *in_word {
            words.push(std::mem::take(word));
            *in_word = false;
        }
    };
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                in_word = true;
                for q in chars.by_ref() {
                    if q == '\'' {
                        break;
                    }
                    word.push(q);
                }
            }
            '"' => {
                in_word = true;
                while let Some(q) = chars.next() {
                    match q {
                        '"' => break,
                        '\\' => {
                            if let Some(next) = chars.next() {
                                word.push(next);
                            }
                        }
                        _ => word.push(q),
                    }
                }
            }
            '\\' => {
                if let Some(next) = chars.next()
                    && next != '\n'
                {
                    in_word = true;
                    word.push(next);
                }
            }
            '&' | '|' | ';' | '\n' => {
                end_word(&mut words, &mut word, &mut in_word);
                if !words.is_empty() {
                    out.push(std::mem::take(&mut words));
                }
            }
            c if c.is_whitespace() => end_word(&mut words, &mut word, &mut in_word),
            c => {
                in_word = true;
                word.push(c);
            }
        }
    }
    end_word(&mut words, &mut word, &mut in_word);
    if !words.is_empty() {
        out.push(words);
    }
    out
}

/// The program's own name (a path's last part).
fn program(word: &str) -> &str {
    std::path::Path::new(word)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(word)
}

/// What one simple command asks for: past its environment and a plain
/// wrapper (`env`, `command`, `time`, `nohup`) and inside a shell's
/// `-c` script, `git` past its global options and then `commit`, `gh pr
/// create`, `glab mr create`.
fn asks_of(words: &[String]) -> Option<Asks> {
    let mut at = 0;
    while let Some(word) = words.get(at) {
        let assignment = word.split_once('=').is_some_and(|(name, _)| {
            !name.is_empty() && name.chars().all(|c| c == '_' || c.is_ascii_alphanumeric())
        });
        if assignment || matches!(word.as_str(), "env" | "command" | "time" | "nohup") {
            at += 1;
        } else {
            break;
        }
    }
    let rest = &words[at..];
    // A shell's script (`bash -lc "…"`, Codex's argument vector joined).
    if matches!(program(rest.first()?), "bash" | "sh" | "zsh")
        && rest
            .get(1)
            .is_some_and(|flag| flag.starts_with('-') && flag.ends_with('c'))
    {
        let script = rest[2..].join(" ");
        return segments(&script).iter().find_map(|words| asks_of(words));
    }
    match program(rest.first()?) {
        "git" => {
            let mut at = 1;
            while let Some(word) = rest.get(at) {
                match word.as_str() {
                    "-C" | "-c" | "--git-dir" | "--work-tree" | "--namespace" => at += 2,
                    w if w.starts_with('-') => at += 1,
                    _ => break,
                }
            }
            (rest.get(at).map(String::as_str) == Some("commit")).then_some(Asks::Commit)
        }
        "gh" if rest.get(1).map(String::as_str) == Some("pr")
            && rest.get(2).map(String::as_str) == Some("create") =>
        {
            Some(Asks::PullRequest {
                title: title_of(&rest[3..]),
            })
        }
        "glab"
            if rest.get(1).map(String::as_str) == Some("mr")
                && matches!(rest.get(2).map(String::as_str), Some("create" | "new")) =>
        {
            Some(Asks::PullRequest {
                title: title_of(&rest[3..]),
            })
        }
        _ => None,
    }
}

/// The `--title` / `-t` a pull request command gave.
fn title_of(args: &[String]) -> Option<String> {
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let given = match word.as_str() {
            "--title" | "-t" => words.next().cloned(),
            w => w.strip_prefix("--title=").map(str::to_owned),
        };
        if let Some(title) = given {
            return bounded(&title);
        }
    }
    None
}

/// One line of words: control characters as spaces, at most
/// [`SUBJECT_MAX`] characters, trimmed; `None` when nothing is left.
fn bounded(text: &str) -> Option<String> {
    let line: String = text
        .lines()
        .next()
        .unwrap_or_default()
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(SUBJECT_MAX)
        .collect();
    let line = line.trim();
    (!line.is_empty()).then(|| line.to_owned())
}

/// A `git commit` line: `[branch sha] subject`, `[branch (root-commit)
/// sha] subject` or `[detached HEAD sha] subject`.
fn commit_line(line: &str) -> Option<Commit> {
    let rest = line.trim_start().strip_prefix('[')?;
    let (inside, subject) = rest.split_once("] ")?;
    let mut words: Vec<&str> = inside.split(' ').collect();
    let sha = words.pop()?;
    if !(7..=40).contains(&sha.len()) || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    if words.last() == Some(&"(root-commit)") {
        words.pop();
    }
    let branch = match words.as_slice() {
        ["detached", "HEAD"] => None,
        [branch] if !branch.is_empty() && !branch.contains(char::is_control) => {
            Some((*branch).to_owned())
        }
        _ => return None,
    };
    Some(Commit {
        branch,
        sha: sha.to_ascii_lowercase(),
        subject: bounded(subject)?,
        amended: false,
    })
}

/// The first pull request link the output printed, unless it says the
/// pull request already existed (`gh` prints that link on the next line).
fn printed_link(output: &str) -> Option<PullRequest> {
    if output.to_ascii_lowercase().contains("already exists") {
        return None;
    }
    output
        .split_whitespace()
        .filter(|word| word.starts_with("https://"))
        .find_map(|word| PullRequest::from_url(word.trim_end_matches(['.', ',', ')', '"', '\''])))
}

/// Claude Code's `pr-link` line (the pull request it opened, written
/// when it links the session to it): `{type, prNumber, prRepository,
/// prUrl, sessionId, timestamp}`, all five there, its link a pull
/// request's whose number and repository are the line's. A line of
/// another shape is no link (skipped, never guessed).
#[must_use]
pub fn pr_link(line: &Value) -> Option<PullRequest> {
    if line.get("type").and_then(Value::as_str) != Some("pr-link") {
        return None;
    }
    let number = line.get("prNumber").and_then(Value::as_u64)?;
    let repo = line.get("prRepository").and_then(Value::as_str)?;
    let url = line.get("prUrl").and_then(Value::as_str)?;
    line.get("sessionId").and_then(Value::as_str)?;
    line.get("timestamp")
        .filter(|at| at.is_string() || at.is_number())?;
    let pr = PullRequest::from_url(url)?;
    (pr.number == number && pr.repo.eq_ignore_ascii_case(repo)).then_some(pr)
}

#[cfg(test)]
#[path = "shipped_tests.rs"]
mod tests;
