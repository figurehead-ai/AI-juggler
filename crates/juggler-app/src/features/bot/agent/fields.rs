//! 0.5.7: a reply's words taken clear of what the pipeline put in
//! them: a record's fields pasted from its line, the protocol's own words
//! and a tool's error codes ([`without_fields`]). Split from `answer.rs`
//! (the size budget); the answer check calls it on every sentence.

/// A record's fields a reply pasted from a record's line (", since 10:17
/// PM today, project 'api', app 'Work'") and the protocol's own words
/// (`(about_their_work: true)`), taken out: the rows under the answer
/// carry them. Only those spans are removed; the words around them stay.
pub(super) fn without_fields(text: &str) -> String {
    const FIELD: [&str; 8] = [
        ", since ",
        " since ",
        ", project ",
        ", app ",
        ", branch ",
        ", pool ",
        ", in pool ",
        " in pool ",
    ];
    let mut out = text.to_owned();
    // "(about_their_work: …)" and "(waiting on the user)".
    for open in ["(about_their_work", "(waiting on the user)"] {
        while let Some(at) = out.find(open) {
            let end = out[at..].find(')').map_or(out.len(), |e| at + e + 1);
            let start = out[..at].trim_end().len();
            out.replace_range(start..end, "");
        }
    }
    // 0.5.7 (must 31: "… the account record for Work Max (unknown_ref)."):
    // a tool's error code is the pipeline's, never the user's words. Its
    // span goes, in parentheses, brackets or backticks ("failed" and
    // "refused" are words a reply means, so they stay).
    for code in [
        "unknown_ref",
        "bad_args",
        "not_offered",
        "unknown_tool",
        "timed_out",
    ] {
        for span in [
            format!("({code})"),
            format!("[{code}]"),
            format!("`{code}`"),
        ] {
            while let Some(at) = out.find(&span) {
                let start = out[..at].trim_end().len();
                out.replace_range(start..at + span.len(), "");
            }
        }
    }
    // A field runs to the next comma, period or end; a quoted value is
    // whole ('…' or “…”). "since" is a field only before a time ("since
    // 10:27 PM today"), never in "since you asked".
    let quoted = |rest: &str| rest.starts_with(['\'', '\u{201c}', '"']);
    loop {
        let found = FIELD
            .iter()
            .flat_map(|f| {
                out.match_indices(f)
                    .map(|(at, _)| (at, *f))
                    .collect::<Vec<_>>()
            })
            .filter(|(at, f)| {
                let rest = &out[at + f.len()..];
                quoted(rest)
                    || (f.ends_with("since ") && rest.starts_with(|c: char| c.is_ascii_digit()))
            })
            .min_by_key(|(at, f)| (*at, std::cmp::Reverse(f.len())));
        let Some((at, field)) = found else {
            break;
        };
        let value = at + field.len();
        let rest = &out[value..];
        let end = if quoted(rest) {
            let close = rest
                .char_indices()
                .skip(1)
                .find(|(_, c)| matches!(c, '\'' | '\u{201d}' | '"'))
                .map_or(rest.len(), |(i, c)| i + c.len_utf8());
            value + close
        } else {
            value + rest.find([',', '.', ';']).unwrap_or(rest.len())
        };
        out.replace_range(at..end, "");
    }
    out.trim().to_owned()
}
