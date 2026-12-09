//! 0.5.5 (the accuracy round: "how much of team-a's 5-hour window is
//! used" was answered "20% of team-a's 5-hour window is used.", 20 % being
//! work's window, team-a's 85 %): **a record's figure is said only of that
//! record.** A sentence's measured figure (a percentage used, a count of
//! files changed) belongs to the cited record named nearest to it, quoted
//! ("“team-a”") or not ("team-a's", "web"), and must be that record's own
//! figure. Before, a number was checked against every cited row, so a
//! number from one row could be said of another whose name wasn't quoted.
//! A figure with no record named in its sentence keeps the check's rule
//! (any cited row's).

use super::check::{Refused, names_of};
use super::dto::BotRowInfo;

/// One mention of a cited record's name: its byte span and the rows it
/// names.
struct Mention<'r> {
    start: usize,
    end: usize,
    rows: Vec<&'r BotRowInfo>,
}

/// Whether `c` may stand next to a name and leave it a whole word.
fn boundary(c: Option<char>) -> bool {
    c.is_none_or(|c| !c.is_alphanumeric())
}

/// Every whole-word, case-blind mention of a cited record's name in
/// `text` (a possessive "team-a's" names "team-a"); where several rows
/// share a span (a name and a project alike), the span names them all.
fn mentions<'r>(text: &str, cited: &[&'r BotRowInfo]) -> Vec<Mention<'r>> {
    let lower = text.to_lowercase();
    let mut out: Vec<Mention<'r>> = Vec::new();
    for row in cited {
        for name in names_of(row) {
            let name = name.trim().to_lowercase();
            if name.chars().count() < 2 {
                continue;
            }
            let mut from = 0;
            while let Some(at) = lower[from..].find(&name) {
                let start = from + at;
                let end = start + name.len();
                from = start + name.len().max(1);
                if !boundary(lower[..start].chars().next_back())
                    || !boundary(lower[end..].chars().next())
                {
                    continue;
                }
                match out.iter_mut().find(|m| m.start == start && m.end == end) {
                    Some(m) => {
                        if !m.rows.iter().any(|r| std::ptr::eq(*r, *row)) {
                            m.rows.push(row);
                        }
                    }
                    None => out.push(Mention {
                        start,
                        end,
                        rows: vec![row],
                    }),
                }
            }
        }
    }
    // A shorter name inside a longer one ("web" in "web · started …") is
    // the longer one's.
    let spans: Vec<(usize, usize)> = out.iter().map(|m| (m.start, m.end)).collect();
    out.retain(|m| {
        !spans
            .iter()
            .any(|&(s, e)| s <= m.start && m.end <= e && (e - s) > (m.end - m.start))
    });
    out
}

/// The figures a sentence states as a record's measure, with their byte
/// spans: a number before "%", "percent" or "prozent" (a window used), or
/// before "file"/"files"/"datei"/"dateien" (files changed). A time
/// ("12:40") or a date is not a figure.
fn figures(text: &str) -> Vec<(u64, usize, usize)> {
    let lower = text.to_lowercase();
    let bytes: Vec<(usize, char)> = lower.char_indices().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let (start, c) = bytes[i];
        let after_digit = i > 0 && bytes[i - 1].1.is_ascii_digit();
        if !c.is_ascii_digit() || after_digit {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < bytes.len() && bytes[j].1.is_ascii_digit() {
            j += 1;
        }
        let end = bytes.get(j).map_or(lower.len(), |(at, _)| *at);
        let next = lower[end..].trim_start();
        let measured = next.starts_with('%')
            || ["percent", "prozent", "file", "datei"]
                .iter()
                .any(|w| next.starts_with(w));
        if measured && let Ok(n) = lower[start..end].parse::<u64>() {
            out.push((n, start, end));
        }
        i = j;
    }
    out
}

/// The measured figures of a row.
fn held(row: &BotRowInfo) -> [Option<u64>; 3] {
    [
        row.used_percent.map(u64::from),
        // 0.5.7 (class D): the share left of that window, as Bot says room.
        row.used_percent
            .map(|u| u64::from(100_u32.saturating_sub(u))),
        row.files_changed.map(u64::from),
    ]
}

/// Each measured figure in `text` is the own figure of the cited record
/// named nearest to it (see the module); a figure no named record holds
/// is refused. Bot's answers only: with `free` (a feed line's or a turn
/// review's own-words check, whose records are an agent's words) nothing
/// is bound.
///
/// # Errors
///
/// [`Refused::Number`] naming the figure.
pub(super) fn figures_bound(text: &str, cited: &[&BotRowInfo], free: bool) -> Result<(), Refused> {
    let named = mentions(text, cited);
    if free || named.is_empty() {
        return Ok(());
    }
    for (n, start, end) in figures(text) {
        let gap = |m: &Mention<'_>| {
            if m.end <= start {
                start - m.end
            } else {
                m.start.saturating_sub(end)
            }
        };
        let Some(nearest) = named.iter().min_by_key(|m| gap(m)) else {
            continue;
        };
        if !nearest.rows.iter().any(|r| held(r).contains(&Some(n))) {
            return Err(Refused::Number(n.to_string()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

    use super::*;
    use crate::features::bot::dto::BotRowKind;
    use crate::features::bot::world::tests_support::row;

    fn account(name: &str, used: u32) -> BotRowInfo {
        BotRowInfo {
            used_percent: Some(used),
            ..row(BotRowKind::Account, name, None)
        }
    }

    /// The round's answer: work's 20 % said of team-a, team-a unquoted,
    /// is refused; team-a's own 85 % passes, quoted or not; a time or a
    /// date beside a name is no figure.
    #[test]
    fn a_figure_is_said_only_of_its_own_record() {
        let work = account("work", 20);
        let team = account("team-a", 85);
        let cited = [&work, &team];
        assert_eq!(
            figures_bound("20% of team-a's 5-hour window is used.", &cited, false),
            Err(Refused::Number("20".into()))
        );
        assert_eq!(
            figures_bound("85% of team-a's 5-hour window is used.", &cited, false),
            Ok(())
        );
        assert_eq!(
            figures_bound(
                "“team-a” has used 85% of its window; “work” 20 %.",
                &cited,
                false
            ),
            Ok(())
        );
        assert_eq!(
            figures_bound("“work” has used 85 percent of its window.", &cited, false),
            Err(Refused::Number("85".into()))
        );
        assert_eq!(
            figures_bound(
                "“work” resets on Sunday at 12:40 AM, 3 December.",
                &cited,
                false
            ),
            Ok(())
        );
        // No record named: the check's own rule stands.
        assert_eq!(
            figures_bound("One window is 20% used.", &cited, false),
            Ok(())
        );
    }
}
