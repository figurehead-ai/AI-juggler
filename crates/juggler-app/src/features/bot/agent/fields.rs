//! 0.5.7: a reply's words taken clear of what the pipeline put in
//! them: a record's fields pasted from its line, the protocol's own words
//! and a tool's error codes ([`without_fields`]). Split from `answer.rs`
//! (the size budget); the answer check calls it on every sentence.

/// A record's fields a reply pasted from a record's line (", since 10:17
/// PM today, project 'api', app 'Work'") and the protocol's own words
/// (`(about_their_work: true)`), taken out: the rows under the answer
/// carry them. Only those spans are removed; the words around them stay.
pub(super) fn without_fields(text: &str) -> String {
    // 0.5.7 (the control run, must 19: "It has been active since 3:29 PM
    // today." lost the time it answered with): a time in a sentence's own
    // words stays; only a pasted ", since …" field goes.
    const FIELD: [&str; 7] = [
        ", since ",
        ", project ",
        ", app ",
        ", branch ",
        ", pool ",
        ", in pool ",
        " in pool ",
    ];
    let Some(mut out) = in_second_person(text) else {
        return String::new();
    };
    // "(about_their_work: …)" and the state words "(waiting on the user)",
    // read as "(waiting on you)" by now.
    // 0.5.7 (the control run, must 38: "… to 'Team B' (handles:
    // sessions.login-flow, accounts.Team B)."): a cite written into the
    // words is the protocol's too; the refs field carries it.
    for open in [
        "(about_their_work",
        "(waiting on you)",
        "(handles:",
        "(handle:",
        "(refs:",
        "(ref:",
    ] {
        while let Some(at) = out.find(open) {
            let end = out[at..].find(')').map_or(out.len(), |e| at + e + 1);
            let start = out[..at].trim_end().len();
            out.replace_range(start..end, "");
        }
    }
    // 0.5.7 (must 31: "… the account record for Work Max (unknown_ref).";
    // the final-tip bank: "… tied to 'alder-portal' (records: unknown_ref)."):
    // a tool's error code is the pipeline's, never the user's words. The
    // parentheses, brackets or backticks holding it go whole, the tool's
    // name with it; a bare code goes alone ("failed" and "refused" are
    // words a reply means, so they stay).
    out = without_codes(&out);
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
        } else if field.ends_with("since ") {
            // 0.5.7 (rosa 5: "It needs you since 7:09 PM today for the
            // project “tidewater-booking,” …" lost its project and kept a
            // stray quote): "since" takes its time words only.
            value + time_words_len(rest)
        } else {
            value + unquoted_end(rest)
        };
        out.replace_range(at..end, "");
    }
    out.trim().to_owned()
}

/// How long the time words at the start of `rest` are ("7:09 PM today",
/// "10 AM yesterday", "3:46 PM on Friday").
fn time_words_len(rest: &str) -> usize {
    let mut end = 0;
    let words: Vec<(usize, &str)> = rest
        .split(' ')
        .scan(0, |at, w| {
            let start = *at;
            *at += w.len() + 1;
            Some((start, w))
        })
        .collect();
    let mut i = 0;
    let bare = |w: &str| w.trim_end_matches([',', '.', ';']).to_lowercase();
    if let Some((at, w)) = words.first()
        && w.starts_with(|c: char| c.is_ascii_digit())
    {
        end = at + w.trim_end_matches([',', '.', ';']).len();
        i = 1;
    }
    for (at, w) in words.iter().skip(i).take(3) {
        let b = bare(w);
        let time = matches!(b.as_str(), "am" | "pm" | "today" | "yesterday" | "on")
            || [
                "monday",
                "tuesday",
                "wednesday",
                "thursday",
                "friday",
                "saturday",
                "sunday",
            ]
            .contains(&b.as_str());
        if !time {
            break;
        }
        end = at + w.trim_end_matches([',', '.', ';']).len();
    }
    end
}

/// Where an unquoted field's value ends: the next comma, period or
/// semicolon outside quotes.
fn unquoted_end(rest: &str) -> usize {
    let mut open = false;
    for (i, c) in rest.char_indices() {
        match c {
            '\u{201c}' => open = true,
            '\u{201d}' => open = false,
            ',' | '.' | ';' if !open => return i,
            _ => {}
        }
    }
    rest.len()
}

/// A tool's error codes, as the loop hands them to the model.
const CODES: [&str; 5] = [
    "unknown_ref",
    "bad_args",
    "not_offered",
    "unknown_tool",
    "timed_out",
];

/// Every error code taken out of `text`: the `(…)`, `[…]` or `` `…` ``
/// holding it whole (`(records: unknown_ref)`), else the bare code, with
/// the space before it.
fn without_codes(text: &str) -> String {
    let mut out = text.to_owned();
    while let Some((at, code)) = CODES
        .iter()
        .filter_map(|code| out.find(code).map(|at| (at, *code)))
        .min()
    {
        let before = &out[..at];
        let after = at + code.len();
        // The opener nearest before the code with no closer between, and
        // its closer after it.
        let held = before
            .char_indices()
            .rev()
            .take_while(|(_, c)| !matches!(c, ')' | ']' | '.'))
            .find(|(_, c)| matches!(c, '(' | '[' | '`'))
            .and_then(|(open, c)| {
                let close = match c {
                    '(' => ')',
                    '[' => ']',
                    _ => '`',
                };
                out[after..]
                    .find(close)
                    .map(|e| (open, after + e + close.len_utf8()))
            });
        let (open, end) = held.unwrap_or((at, after));
        let start = out[..open].trim_end().len();
        out.replace_range(start..end, "");
    }
    out
}

/// The protocol speaks of "the user"; a reply speaks to them (the final-tip
/// bank: "That session is waiting on the user", "This means the user has
/// reached a usage cap"). "The user" reads as "you" with its verb agreeing;
/// a sentence glossing the protocol's own field ("This is about the user's
/// work, as it concerns the app …") says nothing, and `None` drops it.
/// "The users table" is a name's words and stays.
fn in_second_person(text: &str) -> Option<String> {
    const SAID: [(&str, &str); 8] = [
        ("the user's", "your"),
        ("the user\u{2019}s", "your"),
        ("the user has", "you have"),
        ("the user is", "you are"),
        ("the user was", "you were"),
        ("the user does", "you do"),
        ("the user needs", "you need"),
        ("the user", "you"),
    ];
    let lower = text.to_lowercase();
    if lower.contains("the user's work") || lower.contains("the user\u{2019}s work") {
        return None;
    }
    if !lower.contains("the user") {
        return Some(text.to_owned());
    }
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    'scan: while at < text.len() {
        let rest = &text[at..];
        let starts_word = text[..at]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        if starts_word {
            for (said, you) in SAID {
                let Some(head) = rest.get(..said.len()) else {
                    continue;
                };
                let ends_word = rest[said.len()..]
                    .chars()
                    .next()
                    .is_none_or(|c| !c.is_alphanumeric());
                if head.eq_ignore_ascii_case(said) && ends_word {
                    if head.starts_with('T') {
                        out.push_str(&you[..1].to_uppercase());
                        out.push_str(&you[1..]);
                    } else {
                        out.push_str(you);
                    }
                    at += said.len();
                    continue 'scan;
                }
            }
        }
        let c = rest.chars().next().unwrap_or(' ');
        out.push(c);
        at += c.len_utf8();
    }
    Some(out)
}

/// A sentence with the protocol's JSON run on at its end taken off (the
/// final-tip bank: "… is not listed yet'},." and "… resets on Friday at
/// 4:52 PM”}, {."): the tail of quotes, braces, brackets and commas after
/// the words goes, a brace or bracket in it; a quote that closes one the
/// words opened is kept, and the sentence ends on a period.
pub(super) fn without_json_tail(text: &str) -> String {
    const JUNK: &[char] = &[
        '"', '\'', '\u{201c}', '\u{201d}', '\u{2018}', '\u{2019}', '}', ']', '{', '[', ',', '.',
        ':', ' ',
    ];
    let cut = text
        .char_indices()
        .rev()
        .take_while(|(_, c)| JUNK.contains(c))
        .last()
        .map_or(text.len(), |(at, _)| at);
    let tail = &text[cut..];
    if !tail.contains(['}', ']']) {
        return text.to_owned();
    }
    let mut out = text[..cut].trim_end().to_owned();
    // A quote the words opened and the tail closed.
    let opened = |open: char, close: char| {
        let opens = out.matches(open).count();
        let closes = out.matches(close).count();
        if open == close {
            opens % 2 == 1
        } else {
            opens > closes
        }
    };
    for (open, close) in [('\u{201c}', '\u{201d}'), ('\'', '\''), ('"', '"')] {
        if tail.contains(close) && opened(open, close) {
            out.push(close);
            break;
        }
    }
    if !out.ends_with(['.', '!', '?']) {
        out.push('.');
    }
    out
}

/// v2.1 (D-186, the ablation: "Does “the stripe one” change my answer?",
/// "Is “login-flow” working, waiting on you, stuck, or done now?"):
/// whether a reply's sentence says one of the questions it was asked to
/// check back, judged against the exact texts sent (`asked`): most of a
/// question's own words, its quoted name aside, in the sentence.
pub(super) fn restates(text: &str, asked: &[String]) -> bool {
    fn words(text: &str) -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.chars().count() > 3)
            .map(str::to_lowercase)
            .collect()
    }
    let said = words(text);
    let lower = text.to_lowercase().replace('"', "\u{201c}");
    asked.iter().any(|question| {
        // Its opening to the first words of its quoted name, said even in
        // part ("Does “Tell you when an account has room again. Once.”").
        let opening: Option<String> = question.split_once('\u{201c}').map(|(lead, rest)| {
            let name: Vec<&str> = rest.split_whitespace().take(3).collect();
            format!(
                "{}\u{201c}{}",
                lead.to_lowercase(),
                name.join(" ").to_lowercase()
            )
        });
        if opening.is_some_and(|o| o.trim().len() > 6 && lower.contains(o.trim())) {
            return true;
        }
        let unquoted: String = question
            .split('\u{201c}')
            .enumerate()
            .map(|(at, part)| {
                if at == 0 {
                    part
                } else {
                    part.split_once('\u{201d}').map_or("", |(_, rest)| rest)
                }
            })
            .collect();
        let own = words(&unquoted);
        let found = own.iter().filter(|w| said.contains(w)).count();
        own.len() >= 3 && found * 5 >= own.len() * 3
    })
}

/// `text` split at its lead's colon: the first that isn't a clock's
/// ("since 8:05 PM"), the words before it and after. The control run,
/// must 39: "I've read the account “Alder · Claude” (… needs a sign-in
/// since 8:05 PM today, resets …)" was cut at "8:" as a narrated lead,
/// "05 PM today, …" was left, and its facts went back as wrong.
pub(super) fn at_lead_colon(text: &str) -> Option<(&str, &str)> {
    let bytes = text.as_bytes();
    // Nor one inside brackets ("… working (records: today)").
    let mut depth = 0_usize;
    let (at, _) = text.char_indices().find(|&(i, c)| {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        c == ':'
            && depth == 0
            && !(i > 0
                && bytes[i - 1].is_ascii_digit()
                && bytes.get(i + 1).is_some_and(u8::is_ascii_digit))
    })?;
    Some((&text[..at], &text[at + 1..]))
}

/// `text` without the handles a model pasted into its words ("… in the
/// session's menu [r2]"): the handles are the sentence's refs, never its
/// words (the control run, must 38: the right redraft was refused as
/// internals for its "[r2]").
pub(super) fn without_handles(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let after = &rest[open + 1..];
        let close = after.find(']');
        let handle = close.is_some_and(|c| {
            let inner = &after[..c];
            inner.len() >= 2
                && (inner.starts_with('r') || inner.starts_with('@'))
                && inner[1..].chars().all(|ch| ch.is_ascii_digit())
        });
        if let (true, Some(c)) = (handle, close) {
            out.push_str(rest[..open].trim_end_matches(' '));
            rest = &after[c + 1..];
        } else {
            out.push_str(&rest[..=open]);
            rest = after;
        }
    }
    out.push_str(rest);
    without_handle_notes(&out)
}

/// D-184 (bank5, devon 4: "… made by the user: \"Release 3.2\" (handle:
/// Pools)." was dropped whole as internals): a "(handle: …)" or
/// "(handles: …)" note the model wrote into a sentence, left out.
fn without_handle_notes(text: &str) -> String {
    let mut out = text.to_owned();
    loop {
        let lower = out.to_lowercase();
        let Some(open) = ["(handle:", "(handles:"]
            .iter()
            .filter_map(|lead| lower.find(lead))
            .min()
        else {
            return out;
        };
        let Some(close) = out[open..].find(')').map(|c| open + c) else {
            return out;
        };
        let before = out[..open].trim_end_matches(' ').len();
        out.replace_range(before..=close, "");
    }
}

#[cfg(test)]
#[test]
fn pasted_handles_are_left_out() {
    assert_eq!(
        without_handles("You made 1 pool: \"Release 3.2\" (handle: Pools). More (handles: a, b)."),
        "You made 1 pool: \"Release 3.2\". More."
    );
    assert_eq!(
        without_handles("Use Switch account\u{2026} in the session's menu [r2]."),
        "Use Switch account\u{2026} in the session's menu."
    );
    assert_eq!(
        without_handles("A list [of] things [r]."),
        "A list [of] things [r]."
    );
}

/// `text` with each "[…]" holding more than one word ("[0 tasks]") as
/// "(…)"; a bracket of one word ("[1]", "[r2]") stays.
pub(super) fn worded_brackets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find(']').map(|c| open + c) else {
            break;
        };
        let inner = &rest[open + 1..close];
        out.push_str(&rest[..open]);
        if inner.trim().contains(char::is_whitespace) {
            out.push('(');
            out.push_str(inner);
            out.push(')');
        } else {
            out.push_str(&rest[open..=close]);
        }
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod lead_tests {}
