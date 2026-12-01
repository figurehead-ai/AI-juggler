//! AJ-E3402: the words a conversation's page shows for an agent's text,
//! so a find matches what is on screen ("hits agree with the words on
//! screen"). The page draws an agent's words as markdown
//! (`ui/src/pages/session/Markdown.tsx`): marks come off (`**`, `` ` ``,
//! `#`, `>`, a list's bullet), a link shows its words, a remote picture
//! shows as "Image on example.com", a code block shows its lines without
//! its fences. This is the same reading, block by block and mark by mark,
//! in the order the page's own reader tries them; whitespace doesn't
//! matter (a find folds it).

/// The words the page shows for `markdown`, blocks a line each.
#[must_use]
pub fn shown_text(markdown: &str) -> String {
    let text = markdown.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out: Vec<String> = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        if let Some(close) = fence(line) {
            index += 1;
            while index < lines.len() && !lines[index].trim().starts_with(close) {
                out.push(lines[index].to_owned());
                index += 1;
            }
            index += 1;
            continue;
        }
        if line.trim().is_empty() || rule(line) {
            index += 1;
            continue;
        }
        if let Some(words) = heading(line) {
            out.push(inline(words));
            index += 1;
            continue;
        }
        if line.contains('|') && lines.get(index + 1).is_some_and(|next| table_sep(next)) {
            out.push(cells(line));
            index += 2;
            while index < lines.len()
                && lines[index].contains('|')
                && !lines[index].trim().is_empty()
            {
                out.push(cells(lines[index]));
                index += 1;
            }
            continue;
        }
        if let Some(words) = quoted(line) {
            out.push(inline(words));
            index += 1;
            continue;
        }
        if let Some(words) = bullet(line).or_else(|| numbered(line)) {
            out.push(inline(words.trim()));
            index += 1;
            continue;
        }
        out.push(inline(line));
        index += 1;
    }
    out.join("\n")
}

/// A fence line's closing mark (```` ``` ```` or `~~~`), when `line` opens
/// a code block (its language, if any, is a word).
fn fence(line: &str) -> Option<&'static str> {
    let trimmed = line.trim();
    let mark = ["```", "~~~"]
        .into_iter()
        .find(|mark| trimmed.starts_with(mark))?;
    let rest = &trimmed[mark.len()..];
    rest.trim()
        .chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '+' || c == '-')
        .then_some(mark)
}

fn heading(line: &str) -> Option<&str> {
    let hashes = line.chars().take_while(|c| *c == '#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let rest = &line[hashes..];
    rest.starts_with(char::is_whitespace).then(|| rest.trim())
}

fn rule(line: &str) -> bool {
    let marks: Vec<char> = line.chars().filter(|c| !c.is_whitespace()).collect();
    marks.len() >= 3 && matches!(marks[0], '-' | '*' | '_') && marks.iter().all(|c| *c == marks[0])
}

fn table_sep(line: &str) -> bool {
    let inner = line.trim().trim_start_matches('|').trim_end_matches('|');
    !inner.is_empty()
        && inner.split('|').all(|cell| {
            let cell = cell.trim().trim_start_matches(':').trim_end_matches(':');
            cell.len() >= 2 && cell.chars().all(|c| c == '-')
        })
}

fn cells(line: &str) -> String {
    let inner = line.trim();
    let inner = inner.strip_prefix('|').unwrap_or(inner);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    inner
        .split('|')
        .map(|cell| inline(cell.trim()))
        .collect::<Vec<_>>()
        .join(" ")
}

fn quoted(line: &str) -> Option<&str> {
    let rest = line.trim_start().strip_prefix('>')?;
    Some(rest.strip_prefix(' ').unwrap_or(rest))
}

fn bullet(line: &str) -> Option<&str> {
    let rest = line.trim_start();
    let mut chars = rest.chars();
    let mark = chars.next()?;
    let after = chars.as_str();
    (matches!(mark, '-' | '*' | '+') && after.starts_with(char::is_whitespace))
        .then(|| after.trim_start())
}

fn numbered(line: &str) -> Option<&str> {
    let rest = line.trim_start();
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let after = rest[digits..].strip_prefix(['.', ')'])?;
    after
        .starts_with(char::is_whitespace)
        .then(|| after.trim_start())
}

/// The page's inline marks taken off `text`, tried at each place in the
/// page's order: code, bold, italic, a link or picture, a bare address.
fn inline(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut at = 0;
    while at < chars.len() {
        if let Some((shown, next)) = mark_at(&chars, at) {
            out.push_str(&shown);
            at = next;
        } else {
            out.push(chars[at]);
            at += 1;
        }
    }
    out
}

/// The mark starting at `at`, when one does: what it shows and where the
/// text goes on after it.
fn mark_at(chars: &[char], at: usize) -> Option<(String, usize)> {
    let close_of = |mark: char, from: usize| {
        chars[from..]
            .iter()
            .position(|c| *c == mark || *c == '\n')
            .map(|offset| from + offset)
            .filter(|end| chars[*end] == mark)
    };
    let words = |from: usize, to: usize| chars[from..to].iter().collect::<String>();
    let first = chars[at];
    // `code`
    if first == '`'
        && let Some(end) = close_of('`', at + 1)
        && end > at + 1
    {
        return Some((words(at + 1, end), end + 1));
    }
    // **bold** or __bold__
    if (first == '*' || first == '_')
        && chars.get(at + 1) == Some(&first)
        && let Some(end) = close_of(first, at + 2)
        && end > at + 2
        && chars.get(end + 1) == Some(&first)
    {
        return Some((inline(&words(at + 2, end)), end + 2));
    }
    // *italic* or _italic_
    if (first == '*' || first == '_')
        && chars
            .get(at + 1)
            .is_some_and(|c| !c.is_whitespace() && *c != first)
        && let Some(end) = close_of(first, at + 2)
    {
        return Some((inline(&words(at + 1, end)), end + 1));
    }
    if let Some(found) = link_at(chars, at) {
        return Some(found);
    }
    bare_at(chars, at)
}

/// `[words](href)` or `![words](href)`: the link's words, or the
/// picture's "Image: words on host".
fn link_at(chars: &[char], at: usize) -> Option<(String, usize)> {
    let picture = chars[at] == '!';
    let open = if picture { at + 1 } else { at };
    if chars.get(open) != Some(&'[') {
        return None;
    }
    let close = open
        + 1
        + chars[open + 1..]
            .iter()
            .position(|c| *c == ']' || *c == '\n')?;
    if chars[close] != ']' || chars.get(close + 1) != Some(&'(') {
        return None;
    }
    let href_from = close + 2;
    let href_len = chars[href_from..]
        .iter()
        .position(|c| *c == ')' || c.is_whitespace())?;
    let end = href_from + href_len;
    if href_len == 0 || chars[end] != ')' {
        return None;
    }
    let words: String = chars[open + 1..close].iter().collect();
    let href: String = chars[href_from..end].iter().collect();
    let shown = if picture {
        let named = if words.is_empty() {
            String::new()
        } else {
            format!(": {words}")
        };
        format!("Image{named} on {}", host_of(&href))
    } else {
        inline(&words)
    };
    Some((shown, end + 1))
}

/// A bare `http(s)://` address, shown as written (its trailing
/// punctuation left to the sentence).
fn bare_at(chars: &[char], at: usize) -> Option<(String, usize)> {
    let rest: String = chars[at..chars.len().min(at + 8)].iter().collect();
    let scheme = if rest.starts_with("https://") {
        8
    } else if rest.starts_with("http://") {
        7
    } else {
        return None;
    };
    let allowed = |c: char| !c.is_whitespace() && !"<>()`".contains(c);
    let mut end = at + scheme;
    while end < chars.len() && allowed(chars[end]) {
        end += 1;
    }
    while end > at + scheme && ".,;:!?'\"*_".contains(chars[end - 1]) {
        end -= 1;
    }
    (end > at + scheme).then(|| (chars[at..end].iter().collect(), end))
}

/// An address's host, as the page names it (the whole address when it
/// has none).
fn host_of(href: &str) -> String {
    let Some((_, rest)) = href.split_once("://") else {
        return href.to_owned();
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority.rsplit('@').next().unwrap_or_default();
    let host = if host.starts_with('[') {
        host.split(']')
            .next()
            .map(|h| format!("{h}]"))
            .unwrap_or_default()
    } else {
        host.split(':').next().unwrap_or_default().to_owned()
    };
    if host.is_empty() {
        href.to_owned()
    } else {
        host.to_lowercase()
    }
}

#[cfg(test)]
mod tests {
    use super::shown_text;

    #[test]
    fn marks_come_off_as_the_page_draws_them() {
        let text = "# Plan\n\nSome **bold** and *slanted* words with `code`.\n\n- first item\n2. second\n> quoted\n\n---\n| a | b |\n|---|---|\n| one | two |";
        let shown = shown_text(text);
        assert_eq!(
            shown,
            "Plan\nSome bold and slanted words with code.\nfirst item\nsecond\nquoted\na b\none two"
        );
    }

    #[test]
    fn links_show_their_words_and_pictures_their_host() {
        assert_eq!(
            shown_text(
                "See [the docs](https://example.com/a) and ![shot](https://img.example.org/x.png)"
            ),
            "See the docs and Image: shot on img.example.org"
        );
        assert_eq!(
            shown_text("Go to https://example.com/a_b_c."),
            "Go to https://example.com/a_b_c."
        );
    }

    #[test]
    fn a_code_block_shows_its_lines_without_its_fences() {
        assert_eq!(
            shown_text("Run:\n```sh\npnpm **test**\n```\nDone"),
            "Run:\npnpm **test**\nDone"
        );
    }
}
