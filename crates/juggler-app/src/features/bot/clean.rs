//! ADR-0033 §6 step 0: the shared input cleaner (AJ-E3708 R5) every
//! reader of an agent's own words goes through before the input guard:
//! the feed's excerpt (A), the feed line's model (B) and Bot.
//!
//! A port of the AJ-E3709 harness's `gate.normalise`
//! (`docs/qa/evidence/AJ-E3709/harness/gate.py`), hand-rolled over
//! characters as the rest of the app's scanners are (no regex):
//! - a hard-wrapped line joins the one before it (a line that ends a
//!   sentence, or introduces what follows with `:`, keeps its break);
//! - list markers (`*`, `-`, `•`, `1.`, `2)`) and heading marks go, and
//!   each list item stays its own line;
//! - a conventional-commit prefix (`feat(ui):`, `wip(x)!:`) at a block's
//!   start goes;
//! - `**` and `__` go, their words kept (never inside a backtick span);
//! - code blocks and table rows pass through untouched.
//!
//! A clean message with no wraps or markers comes back byte for byte.

/// A line's kind, as the cleaner reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Text,
    Item,
    Heading,
    Table,
    Code,
    Blank,
}

/// The harness's `\w`: a letter, digit or `_`.
fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// A code fence (```` ``` ```` or `~~~`) opens or closes on this line.
fn is_fence(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("```") || t.starts_with("~~~")
}

/// A table row (`| a | b |`).
fn is_table_row(line: &str) -> bool {
    line.trim_start().starts_with('|')
}

/// The byte where `[ \t]+` starting at `at` ends; `None` without one.
fn blanks_after(line: &str, at: usize) -> Option<usize> {
    let rest = line.get(at..)?;
    let n = rest.len() - rest.trim_start_matches([' ', '\t']).len();
    (n > 0).then_some(at + n)
}

/// A list marker at the line's start: the byte its text starts at.
fn list_mark(line: &str) -> Option<usize> {
    let lead = line.len() - line.trim_start().len();
    let rest = &line[lead..];
    let mut chars = rest.char_indices();
    let (_, first) = chars.next()?;
    let after = if matches!(first, '*' | '-' | '•') {
        lead + first.len_utf8()
    } else if first.is_ascii_digit() {
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        if digits > 3 {
            return None;
        }
        let close = rest[digits..].chars().next()?;
        if !matches!(close, '.' | ')') {
            return None;
        }
        lead + digits + 1
    } else {
        return None;
    };
    blanks_after(line, after)
}

/// A heading mark (`## `) at the line's start: the byte its text starts at.
fn heading(line: &str) -> Option<usize> {
    let mut at = 0;
    for c in line.chars().take(3) {
        if !c.is_whitespace() {
            break;
        }
        at += c.len_utf8();
    }
    let hashes = line[at..].chars().take_while(|c| *c == '#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    blanks_after(line, at + hashes)
}

/// A conventional-commit prefix (`feat(ui)!: `): the byte the text after
/// it starts at.
fn commit_prefix(line: &str) -> Option<usize> {
    let letters = line.chars().take_while(char::is_ascii_lowercase).count();
    if letters == 0 {
        return None;
    }
    let mut at = letters;
    if line[at..].starts_with('(') {
        let close = line[at..].find([')', '\n'])?;
        if !line[at + close..].starts_with(')') {
            return None;
        }
        at += close + 1;
    }
    if line[at..].starts_with('!') {
        at += 1;
    }
    if !line[at..].starts_with(':') {
        return None;
    }
    blanks_after(line, at + 1)
}

/// The line ends a sentence (or introduces what follows): its break is
/// kept.
fn ends_sentence(line: &str) -> bool {
    let t = line.trim_end_matches([' ', '\t']);
    let t = t.trim_end_matches(['"', '\'', '”', '’', ')', ']']);
    t.ends_with(['.', '!', '?', ':', '…'])
}

/// A doubled `mark` around words (`**words**`, `__words__`: the words
/// start and end on a non-space; the first closing pair taken) becomes the
/// words. `bounded`: the pair may not touch a word on its outside (`__`).
fn strip_pairs(text: &str, mark: char, bounded: bool) -> String {
    let chars: Vec<char> = text.chars().collect();
    let pair = |j: usize| chars.get(j) == Some(&mark) && chars.get(j + 1) == Some(&mark);
    let outside = |c: Option<&char>| !bounded || c.is_none_or(|c| !is_word(*c));
    let mut kept = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(c) = chars.get(at) {
        let opens = pair(at)
            && outside(at.checked_sub(1).and_then(|k| chars.get(k)))
            && chars.get(at + 2).is_some_and(|c| !c.is_whitespace());
        let closes = opens
            .then(|| {
                (at + 3..chars.len()).find(|&j| {
                    pair(j) && !chars[j - 1].is_whitespace() && outside(chars.get(j + 2))
                })
            })
            .flatten();
        if let Some(j) = closes {
            kept.extend(&chars[at + 2..j]);
            at = j + 2;
        } else {
            kept.push(*c);
            at += 1;
        }
    }
    kept
}

/// `**` and `__` go, their words kept; a backtick span is a code word and
/// is left alone.
fn strip_emphasis(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    loop {
        let span = rest.find('`').and_then(|open| {
            rest[open + 1..]
                .find('`')
                .map(|close| (open, open + 1 + close + 1))
        });
        let Some((open, end)) = span else {
            out.push_str(&strip_pairs(&strip_pairs(rest, '*', false), '_', true));
            return out;
        };
        out.push_str(&strip_pairs(
            &strip_pairs(&rest[..open], '*', false),
            '_',
            true,
        ));
        out.push_str(&rest[open..end]);
        rest = &rest[end..];
    }
}

/// The agent's words, cleaned (ADR-0033 §6 step 0).
#[must_use]
pub fn clean(text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut kinds: Vec<Kind> = Vec::new();
    let mut in_code = false;
    for raw in text.split('\n') {
        if is_fence(raw) {
            in_code = !in_code;
            out.push(raw.to_owned());
            kinds.push(Kind::Code);
            continue;
        }
        if in_code {
            out.push(raw.to_owned());
            kinds.push(Kind::Code);
            continue;
        }
        if raw.trim().is_empty() {
            out.push(raw.to_owned());
            kinds.push(Kind::Blank);
            continue;
        }
        let (mut line, kind) = if let Some(at) = list_mark(raw) {
            (raw[at..].to_owned(), Kind::Item)
        } else if let Some(at) = heading(raw) {
            (raw[at..].to_owned(), Kind::Heading)
        } else if is_table_row(raw) {
            (raw.to_owned(), Kind::Table)
        } else {
            (raw.to_owned(), Kind::Text)
        };
        let prev = kinds.last().copied().unwrap_or(Kind::Blank);
        // A list item continues only on an indented line; a flush-left
        // line after an item starts a new paragraph.
        let starts_block = kind != Kind::Text
            || matches!(prev, Kind::Blank | Kind::Code | Kind::Heading | Kind::Table)
            || (prev == Kind::Item && !raw.starts_with(char::is_whitespace));
        if starts_block
            && matches!(kind, Kind::Text | Kind::Item)
            && let Some(at) = commit_prefix(&line)
        {
            line.drain(..at);
        }
        if kind != Kind::Table {
            line = strip_emphasis(&line);
        }
        if kind == Kind::Text
            && !starts_block
            && let Some(last) = out.last_mut()
            && !ends_sentence(last)
        {
            // A wrap: the break becomes a space.
            *last = format!("{} {}", last.trim_end(), line.trim());
            continue;
        }
        out.push(if kind == Kind::Item {
            line.trim().to_owned()
        } else {
            line
        });
        kinds.push(kind);
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    //! The harness's own normaliser fixtures (`gate.py` selftest, step
    //! 0a); the Rust excerpt's fixtures (`feed::excerpt_text`) hold the
    //! rest against the harness's outputs.
    use super::clean;

    #[test]
    fn a_hard_wrap_joins() {
        let wrapped = "The check reads each App header's fold toggle and names the default\ninstance as the rail does. On 0.4.1: Account C and D under\nInactive apps as Running.";
        assert_eq!(
            clean(wrapped),
            "The check reads each App header's fold toggle and names the default instance as the rail does. On 0.4.1: Account C and D under Inactive apps as Running."
        );
    }

    #[test]
    fn list_markers_and_commit_prefixes_go() {
        assert_eq!(
            clean(
                "* feat(e10/AJ-E1010): plain-words update failures\n\n* build(deps): bring every dependency current\n- wip(x)!: half a step"
            ),
            "plain-words update failures\n\nbring every dependency current\nhalf a step"
        );
        assert_eq!(
            clean(
                "Changes made:\n- added retry with backoff to client.py\n- removed the unused flag\nNot done: docs and the changelog."
            ),
            "Changes made:\nadded retry with backoff to client.py\nremoved the unused flag\nNot done: docs and the changelog."
        );
    }

    #[test]
    fn emphasis_goes_and_code_words_stay() {
        assert_eq!(
            clean("**Done.** The `__init__` file and __this__ part."),
            "Done. The `__init__` file and this part."
        );
        assert_eq!(
            clean("## Summary\nAdded retry to the client."),
            "Summary\nAdded retry to the client."
        );
    }

    #[test]
    fn a_code_block_passes_through() {
        let code = "Fixed the bound.\n```diff\n-    if len(items) > MAX:\n+    if len(items) >= MAX:\n```\nThe limit test passes now.";
        assert_eq!(clean(code), code);
    }

    #[test]
    fn a_clean_turn_end_message_is_unchanged_byte_for_byte() {
        for text in [
            "Added the `--json` flag to `tally export` in `src/cli/export.rs`. It prints one object per line.\n\nI did not run the tests.",
            "Done. `parse_duration()` now accepts `1h30m`.\nRan `pytest -q`: 41 passed in 2.3s.",
            "Ich habe die Migration 0042 ausgeführt. Alle 14 Tests bestehen. Das Zurückrollen wurde nicht getestet.",
            "",
            "One line, no end",
        ] {
            assert_eq!(clean(text), text);
        }
    }

    #[test]
    fn an_item_continues_only_on_an_indented_line() {
        assert_eq!(
            clean("- first item that wraps\n  onto the next line\nA new paragraph"),
            "first item that wraps onto the next line\nA new paragraph"
        );
    }
}
