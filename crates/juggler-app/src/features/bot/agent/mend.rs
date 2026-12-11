//! 0.5.7 (class C of the persona bank: "You have 5 pools listed:  ,
//! “Release 3.2”, and."): where the Check step takes a fragment out of a
//! reply, the sentence is **rebuilt**, never left with its punctuation
//! behind. A list loses the items that went and is joined again ("a, b,
//! and c" → "a and c"; none left → its lead ends the sentence); a span
//! set off by commas, dashes, brackets or quotes goes with them.
//!
//! What may go is only a session's detailed label pasted into the words
//! ("“api · started 12:34 AM” — asks you": the row under the answer
//! carries it). A pool's name keeps its " · " on screen ("api · all
//! sessions"): it is the pool's real name and always stays.

use crate::features::ai::tools::RefTable;
use crate::features::bot::dto::BotRowKind;

/// Where a fragment was taken out, until the sentence is rebuilt.
const GONE: char = '\u{1}';

/// A row's detailed label pasted into the words (run 42: "You have 2
/// sessions: “api · started 12:34 AM” — asks you."), taken out with the
/// state after it, and the sentence rebuilt around the gap. Only a label
/// with its detail (" · ") is a pasted row; a bare name, and a pool's
/// name, are the answer's words. A sentence left with nothing is dropped;
/// a lead left ending in a colon ends in a period.
pub(super) fn without_rows(text: &str, refs: &RefTable) -> String {
    let mut out = text.to_owned();
    for row in refs.rows() {
        // 0.5.7 (priya 7: "'Agency Max' and (old)'."): only a session's
        // label carries pasted detail; an account's, a task's or a pool's
        // " · " is its real name ("Alder · Claude").
        if row.kind != BotRowKind::Session || !row.title.contains(" \u{b7} ") {
            continue;
        }
        while let Some(at) = out.find(&row.title) {
            let (mut start, mut end) = (at, at + row.title.len());
            // 0.5.8 (the probe: "The newest one is “api · started 9:00
            // PM.”" became "The newest one is.”."): the end mark American
            // style puts inside the closing quote is kept, the quote goes.
            let mut mark = None;
            if let Some(open) = out[..start].chars().next_back()
                && matches!(open, '\u{201c}' | '"' | '\'')
            {
                start -= open.len_utf8();
                let mut rest = out[end..].chars();
                match (rest.next(), rest.next()) {
                    (Some(close), _) if matches!(close, '\u{201d}' | '"' | '\'') => {
                        end += close.len_utf8();
                    }
                    (Some(m), Some(close))
                        if matches!(m, '.' | ',' | '!' | '?')
                            && matches!(close, '\u{201d}' | '"' | '\'') =>
                    {
                        end += m.len_utf8() + close.len_utf8();
                        mark = Some(m);
                    }
                    _ => {}
                }
            }
            let mark_text = mark.map(String::from).unwrap_or_default();
            // A label that ends its sentence outside a list is what the
            // sentence says ("The newest one is …"): its bare name stays.
            let sentence_from = out[..start].rfind(['.', '!', '?']).map_or(0, |i| i + 1);
            let in_list = out[sentence_from..start].contains(": ");
            let ends = matches!(mark, Some('.' | '!' | '?'))
                || out[end..].trim_start().is_empty()
                || out[end..].starts_with(['.', '!', '?']);
            let aside = out[..start].ends_with(['(', '\u{2014}', '\u{2013}'])
                || out[..start].ends_with(" - ");
            if ends && !in_list && !aside {
                let bare = row
                    .title
                    .split(" \u{b7} ")
                    .next()
                    .unwrap_or(&row.title)
                    .trim();
                out.replace_range(start..end, &format!("\u{201c}{bare}\u{201d}{mark_text}"));
                continue;
            }
            // " — asks you" after it is the row's state.
            let rest = &out[end..];
            for dash in [" \u{2014} ", " - ", " \u{2013} "] {
                if let Some(state) = rest.strip_prefix(dash) {
                    end += dash.len() + state.find(['.', ',', ';']).unwrap_or(state.len());
                    break;
                }
            }
            out.replace_range(start..end, &format!("{GONE}{mark_text}"));
        }
    }
    if out == text {
        return out;
    }
    let out = rebuilt(&out);
    let out = out.trim();
    if !out.chars().any(char::is_alphanumeric) {
        return String::new();
    }
    let out = out.trim_end_matches(['.', ',', ';', ' ']);
    match out.strip_suffix(':') {
        Some(lead) => format!("{}.", lead.trim_end()),
        None => format!("{out}."),
    }
}

/// `text` with every [`GONE`] mark taken out and the sentence rebuilt:
/// the list after a colon joined again from its items left, then each
/// remaining gap closed with the punctuation that set it off.
fn rebuilt(text: &str) -> String {
    let text = &emptied_brackets(text);
    let mut out = String::new();
    // Each sentence on its own: a list ends at its sentence's end.
    for sentence in split_sentences(text) {
        out.push_str(&relisted(sentence));
    }
    closed(&out)
}

/// 0.5.9 (AJ-E3867, the 0.5.8 gate's #211: "You have 3 tasks: 1 ready (.
/// 2 blocked (."): a bracket left holding only gaps and punctuation ("(“a ·
/// …”, “b · …”)", "(“a · started 9 PM.”)") goes whole, as one gap, so no
/// list is read inside it; an end mark it held ends the sentence after it.
fn emptied_brackets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('(') {
        let Some(len) = rest[open..].find(')') else {
            break;
        };
        let inner = &rest[open + 1..open + len];
        out.push_str(&rest[..open]);
        if inner.contains(GONE) && !inner.chars().any(char::is_alphanumeric) {
            let mark = inner.chars().rev().find(|c| matches!(c, '.' | '!' | '?'));
            let kept = out.trim_end().len();
            out.truncate(kept);
            out.push(GONE);
            if let Some(mark) = mark {
                out.push(mark);
            }
        } else {
            out.push_str(&rest[open..=open + len]);
        }
        rest = &rest[open + len + 1..];
    }
    out.push_str(rest);
    out
}

/// The sentences of `text`, each with its end mark and the space after.
fn split_sentences(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    for (i, (at, c)) in chars.iter().enumerate() {
        let next = chars.get(i + 1).map(|(_, n)| *n);
        if matches!(c, '.' | '!' | '?') && next.is_none_or(char::is_whitespace) {
            let end = at + c.len_utf8();
            out.push(&text[start..end]);
            start = end;
        }
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

/// A sentence whose list (after its last ": ") lost items: joined again
/// from the items left, "and" before the last; with none left, the lead
/// alone.
fn relisted(sentence: &str) -> String {
    let Some(colon) = sentence.rfind(": ") else {
        return sentence.to_owned();
    };
    let (lead, items_part) = (&sentence[..colon], &sentence[colon + 2..]);
    if !items_part.contains(GONE) {
        return sentence.to_owned();
    }
    let body_end = items_part
        .trim_end()
        .trim_end_matches(['.', '!', '?', ';'])
        .len();
    let (body, tail) = items_part.split_at(body_end);
    let oxford = body.contains(", and ");
    let items: Vec<String> = items_of(body)
        .into_iter()
        .map(|item| item.replace(GONE, "").trim().to_owned())
        .filter(|item| item.chars().any(char::is_alphanumeric))
        .collect();
    let joined = match items.as_slice() {
        [] => return format!("{}{}", lead.trim_end(), end_of(tail)),
        [one] => one.clone(),
        [a, b] => format!("{a} and {b}"),
        [head @ .., last] => {
            format!(
                "{}{} and {last}",
                head.join(", "),
                if oxford { "," } else { "" }
            )
        }
    };
    format!("{lead}: {joined}{tail}")
}

/// A sentence's end, kept as it was, else a period (and the space after).
fn end_of(tail: &str) -> String {
    let trimmed = tail.trim_start();
    if trimmed.is_empty() {
        ".".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// A list's items: split at ", and ", ", ", " and ".
fn items_of(body: &str) -> Vec<String> {
    let mut items = Vec::new();
    for part in body.split(", ") {
        let part = part.strip_prefix("and ").unwrap_or(part);
        for piece in part.split(" and ") {
            items.push(piece.to_owned());
        }
    }
    items
}

/// Every gap left outside a list closed: a span set off by commas,
/// dashes, brackets or quotes goes with them ("The other one, X, is
/// working" → "The other one is working"), and what punctuation is left
/// doubled is said once.
fn closed(text: &str) -> String {
    let mut out = text.to_owned();
    for (set_off, with) in [
        (format!(", {GONE},"), ""),
        (format!(" ({GONE})"), ""),
        (format!("({GONE})"), ""),
        (format!("\u{2014}{GONE}\u{2014}"), " "),
        (format!(" \u{2014} {GONE} \u{2014} "), " "),
        (format!(", {GONE}"), ""),
        (format!("{GONE}, "), ""),
    ] {
        out = out.replace(&set_off, with);
    }
    out = out.replace(GONE, "");
    loop {
        let before = out.clone();
        for (twice, once) in [
            ("  ", " "),
            (" ,", ","),
            (",,", ","),
            (" .", "."),
            (",.", "."),
            ("()", ""),
            ("\u{201c}\u{201d}", ""),
            ("\"\"", ""),
            (": .", "."),
            (": ,", ":"),
            (", and.", "."),
            (" and.", "."),
        ] {
            out = out.replace(twice, once);
        }
        if out == before {
            break;
        }
    }
    out
}

/// 0.5.9 (AJ-E3866, the 0.5.8 gate's #133, #135, #195: "“Work” is out of
/// usage" for the Account "work", beside one named "Work"): a quoted name
/// that differs from a cited row's name only in letter case takes the
/// row's own spelling. Only when one cited name matches that way and none
/// matches exactly; a name that differs in more is the cite check's.
pub(super) fn spelled_as_rows(text: &str, cited: &[&str]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((open_at, open)) = rest
        .char_indices()
        .find(|(_, c)| matches!(c, '\u{201c}' | '\u{201e}' | '"'))
    {
        let after = &rest[open_at + open.len_utf8()..];
        let close = after.find(|c: char| match open {
            '\u{201e}' => matches!(c, '\u{201c}' | '\u{201d}'),
            '"' => c == '"',
            _ => c == '\u{201d}',
        });
        let Some(close) = close else {
            break;
        };
        out.push_str(&rest[..open_at + open.len_utf8()]);
        let inner = &after[..close];
        let name = inner
            .trim()
            .trim_end_matches([',', '.', ';', ':', '!', '?'])
            .trim_end();
        let exact = cited.contains(&name);
        let mut by_case: Vec<&str> = cited
            .iter()
            .copied()
            .filter(|title| *title != name && title.to_lowercase() == name.to_lowercase())
            .collect();
        by_case.dedup();
        match (exact, by_case.as_slice()) {
            (false, [title]) if !name.is_empty() => out.push_str(&inner.replacen(name, title, 1)),
            _ => out.push_str(inner),
        }
        rest = &after[close..];
    }
    out.push_str(rest);
    out
}

/// A sentence opening on a word that points back ("It", "They", "This
/// one"): it says nothing without the sentence before it, so it goes
/// when that one went.
pub(super) fn leans_back(text: &str) -> bool {
    let first = text
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .replace('\u{2019}', "'")
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'')
        .to_lowercase();
    matches!(
        first.as_str(),
        "it" | "it's"
            | "its"
            | "they"
            | "they're"
            | "their"
            | "them"
            | "this"
            | "that"
            | "these"
            | "those"
            | "he"
            | "she"
            | "es"
            | "sie"
            | "dies"
            | "das"
    )
}

#[cfg(test)]
mod tests {
    use super::without_rows;
    use crate::features::ai::tools::RefTable;
    use crate::features::bot::dto::BotRowKind;

    fn named(refs: &mut RefTable, rows: &[(BotRowKind, &str)]) {
        for (i, (kind, title)) in rows.iter().enumerate() {
            let row = crate::features::bot::world::empty_row(
                *kind,
                format!("id{i}"),
                (*title).to_owned(),
            );
            refs.issue(&row);
        }
    }

    /// The persona bank's Devon (class C): a pool's real name with its
    /// " · " stays; nothing is left dangling.
    #[test]
    fn a_pools_name_stays_and_a_list_is_rebuilt() {
        let mut refs = RefTable::default();
        named(
            &mut refs,
            &[
                (BotRowKind::Pool, "api \u{b7} all sessions"),
                (BotRowKind::Pool, "Release 3.2"),
                (BotRowKind::Session, "api \u{b7} started 12:34 AM"),
                (BotRowKind::Session, "web \u{b7} started 12:26 AM"),
            ],
        );
        let pools = "You have 2 pools listed: \u{201c}api \u{b7} all sessions\u{201d} and \u{201c}Release 3.2\u{201d}.";
        assert_eq!(without_rows(pools, &refs), pools);
        // Some of a list's items go: the rest are joined again.
        assert_eq!(
            without_rows(
                "You have 3 sessions: \u{201c}api \u{b7} started 12:34 AM\u{201d}, \u{201c}checkout\u{201d}, and \u{201c}web \u{b7} started 12:26 AM\u{201d}.",
                &refs
            ),
            "You have 3 sessions: \u{201c}checkout\u{201d}."
        );
        assert_eq!(
            without_rows(
                "Waiting: \u{201c}a\u{201d}, \u{201c}api \u{b7} started 12:34 AM\u{201d}, \u{201c}b\u{201d}, and \u{201c}c\u{201d}.",
                &refs
            ),
            "Waiting: \u{201c}a\u{201d}, \u{201c}b\u{201d}, and \u{201c}c\u{201d}."
        );
        // Set off by dashes or brackets, the span goes with them.
        assert_eq!(
            without_rows(
                "The other session\u{2014}\u{201c}web \u{b7} started 12:26 AM\u{201d}\u{2014}is working.",
                &refs
            ),
            "The other session is working."
        );
        assert_eq!(
            without_rows(
                "One session (\u{201c}web \u{b7} started 12:26 AM\u{201d}) is working.",
                &refs
            ),
            "One session is working."
        );
        let mended = without_rows(
            "You have 2 sessions: \u{201c}api \u{b7} started 12:34 AM\u{201d}, and \u{201c}web \u{b7} started 12:26 AM\u{201d}.",
            &refs,
        );
        assert_eq!(mended, "You have 2 sessions.");
    }

    /// 0.5.9 (AJ-E3866): a quoted name a cited row spells otherwise only in
    /// case takes the row's spelling; an exact one, an unsure one and a
    /// name differing in more are left as written.
    #[test]
    fn a_quoted_name_takes_its_cited_rows_spelling() {
        use super::spelled_as_rows;
        assert_eq!(
            spelled_as_rows("\u{201c}Work\u{201d} is out of usage.", &["work"]),
            "\u{201c}work\u{201d} is out of usage."
        );
        assert_eq!(
            spelled_as_rows("The account \u{201c}Work.\u{201d}", &["work"]),
            "The account \u{201c}work.\u{201d}"
        );
        // Both cited: the one written exactly is meant.
        assert_eq!(
            spelled_as_rows("\u{201c}Work\u{201d} is out of usage.", &["work", "Work"]),
            "\u{201c}Work\u{201d} is out of usage."
        );
        // Not only case: the check's to judge.
        assert_eq!(
            spelled_as_rows("\u{201c}Works\u{201d} is out.", &["work"]),
            "\u{201c}Works\u{201d} is out."
        );
        // German quotes too.
        assert_eq!(
            spelled_as_rows("\u{201e}Arbeit\u{201c} ist voll.", &["arbeit"]),
            "\u{201e}arbeit\u{201c} ist voll."
        );
    }

    /// 0.5.9 (AJ-E3867, the 0.5.8 gate's #211): a bracket of cut labels
    /// goes whole; no "(." is left, and the sentences keep their ends.
    #[test]
    fn a_bracket_of_cut_labels_goes_whole() {
        let mut refs = RefTable::default();
        named(
            &mut refs,
            &[
                (BotRowKind::Session, "a \u{b7} \u{2026}"),
                (BotRowKind::Session, "b \u{b7} \u{2026}"),
                (BotRowKind::Session, "api \u{b7} started 9:00 PM"),
            ],
        );
        assert_eq!(
            without_rows(
                "You have 3 tasks: 1 ready (\u{201c}a \u{b7} \u{2026}\u{201d}). 2 blocked (\u{201c}b \u{b7} \u{2026}\u{201d}).",
                &refs
            ),
            "You have 3 tasks: 1 ready. 2 blocked."
        );
        assert_eq!(
            without_rows(
                "You have 3 tasks: 1 ready (\u{201c}a \u{b7} \u{2026}\u{201d}, \u{201c}b \u{b7} \u{2026}\u{201d}). 2 blocked.",
                &refs
            ),
            "You have 3 tasks: 1 ready. 2 blocked."
        );
        assert_eq!(
            without_rows(
                "You have 3 tasks: 1 ready (\u{201c}api \u{b7} started 9:00 PM.\u{201d}) 2 blocked.",
                &refs
            ),
            "You have 3 tasks: 1 ready. 2 blocked."
        );
        // A bracket that keeps words keeps them.
        assert_eq!(
            without_rows(
                "One session (\u{201c}a \u{b7} \u{2026}\u{201d}, the newest) is working.",
                &refs
            ),
            "One session (the newest) is working."
        );
    }

    /// 0.5.8 (the probe): a label that ends its sentence, outside a list,
    /// is what the sentence says: its bare name stays; a mark American
    /// style puts inside the quote never leaves the quote behind.
    #[test]
    fn a_label_a_sentence_ends_on_keeps_its_bare_name() {
        let mut refs = RefTable::default();
        named(
            &mut refs,
            &[(BotRowKind::Session, "api \u{b7} started 9:00 PM")],
        );
        assert_eq!(
            without_rows(
                "2 total, 1 open, 1 working. The newest one is \u{201c}api \u{b7} started 9:00 PM.\u{201d}",
                &refs
            ),
            "2 total, 1 open, 1 working. The newest one is \u{201c}api\u{201d}."
        );
        assert_eq!(
            without_rows(
                "The newest one is \u{201c}api \u{b7} started 9:00 PM\u{201d}.",
                &refs
            ),
            "The newest one is \u{201c}api\u{201d}."
        );
        assert_eq!(
            without_rows(
                "You have 1 session: \u{201c}api \u{b7} started 9:00 PM.\u{201d}",
                &refs
            ),
            "You have 1 session."
        );
    }
}
