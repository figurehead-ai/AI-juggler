//! 0.5.7: a reply's words taken clear of what the pipeline put in
//! them: a record's fields pasted from its line, the protocol's own words
//! and a tool's error codes ([`without_fields`]). Split from `answer.rs`
//! (the size budget); the answer check calls it on every sentence.

use super::disclaims::{denies_reach, disclaims_acting, hedges, then_where};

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

/// 0.5.7 (D-184, the bank on af0793dc9: "There was an error in the
/// arguments", "The forget action was refused", "The records mention …",
/// "… may be one of the two possible references", "The term 'macs' does
/// not appear in any …"): whether a sentence (lowercase) speaks of Bot's
/// own steps (its reads, their arguments, a refusal, the records it was
/// handed, a name's matches) rather than of the user's things. Quoted
/// words are a record's own and never count.
pub(super) fn speaks_of_the_pipeline(text: &str) -> bool {
    const STEPS: [&str; 54] = [
        "the arguments",
        "an argument",
        "wrong type",
        "was refused",
        "were refused",
        "possible references",
        "possible matches",
        "the reference",
        "does not appear in any",
        "doesn't appear in any",
        "did not match any",
        "didn't match any",
        "the records",
        "records show",
        "records mention",
        "mentioned records",
        "the forget action",
        "the remember action",
        "the tool",
        "a tool",
        "the handle",
        "the lookup",
        // 0.5.7 (P1 run: the reasoning questions' "Read its live state",
        // and the context's whys, said back to the user).
        "live state",
        "live usage",
        "i've read",
        "i have read",
        "i'm looking at",
        "i am looking at",
        "the question is about",
        "named in your question",
        "still hold?",
        "still current?",
        // 0.5.7 (P1 run 2: "The question was about “codex,” so I checked
        // …", "The phrase “fans are going nuts” matches a task …",
        // "failing due to bad arguments", "(records: today)", the needs
        // line's own header asked back).
        "the question was about",
        "the question about",
        "the phrase",
        "bad argument",
        "doesn't match any",
        "does not match any",
        "(records:",
        "what needs you now?",
        // P2 run: "I read the latest session, …", "I read the task
        // history and found that …" (Bot's own lines say "I read your").
        "i read the",
        // P3 run, must 23 on Home: "… not a standard pairing action in
        // the current records. The process is not documented in the
        // accounts, apps, or projects sections." under the right answer.
        "current records",
        "not documented",
        // v2 (D-186): the reasoning questions' own word ("To answer your
        // checks: …").
        "your checks",
        "the checks",
        // The final bank (audit5): the question said back ("The question
        // asks about “room on max,” …"), filler closing an answer ("That's
        // the information you asked for."), where a figure came from ("The
        // counts come from the pools record").
        "the question asks",
        "the question says",
        "the question is asking",
        "information you asked for",
        "i hope this helps",
        "let me know if",
        "come from the",
        "comes from the",
        "recorded in",
    ];
    let (_, rest) = crate::features::bot::check::split_quotes(text);
    let lower = rest.to_lowercase().replace('\u{2019}', "'");
    // The bank (must 13, 25): the user's question said back, in any form
    // ("The question “is it stuck?” refers to …"); the memory lines' old
    // label echoed as a source ("from About you, Bot (memory)").
    if lower.trim_start().starts_with("the question") || lower.contains("about you, bot") {
        return true;
    }
    // A record, a section, an unknown handle: the request's own nouns,
    // never the user's things ("There are no records in the state
    // section", "I've found two records tied to “Alder”").
    // A record as a counted thing ("two records", "no records") or a
    // sentence's last word ("… from the pools record") is the request's;
    // "Your account record for Work Max resets at 4 PM" is the user's.
    let words: Vec<&str> = lower
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .collect();
    let nouns = words.iter().enumerate().any(|(at, w)| match *w {
        "section" | "sections" | "unknown_ref" | "bad_args" => true,
        "record" | "records" => {
            at + 1 == words.len()
                || at
                    .checked_sub(1)
                    .and_then(|b| words.get(b))
                    .is_some_and(|before| {
                        matches!(*before, "no" | "any" | "these" | "those")
                            || before.parse::<u32>().is_ok()
                            || crate::features::bot::check::number_word(before).is_some()
                    })
        }
        _ => false,
    });
    nouns || STEPS.iter().any(|said| lower.contains(said))
}

/// 0.5.7 (P1 run: "I've read the live usage for the accounts: “Personal
/// Max” — 62% left …"): a sentence whose lead before its colon speaks of
/// Bot's own steps, with the answer after it: the answer, capitalised.
/// `None` when there is no such lead.
pub(super) fn after_a_pipeline_lead(text: &str) -> Option<String> {
    let (lead, rest) = at_lead_colon(text)?;
    let rest = rest.trim();
    if rest.is_empty() || !speaks_of_the_pipeline(lead) {
        return None;
    }
    // 0.5.7 (the control run, must 10: "I read the Accounts' room and
    // found that “Work Max” is near its limit: 4% …" lost "“Work Max” is
    // near its limit"): what follows "that" is what was found, and stays.
    if let Some(at) = lead.rfind(" that ")
        && speaks_of_the_pipeline(&lead[..at])
        && !speaks_of_the_pipeline(&lead[at..])
    {
        let found = lead[at + " that ".len()..].trim();
        let mut chars = found.chars();
        let first = chars.next()?;
        return Some(format!(
            "{}: {rest}",
            first.to_uppercase().chain(chars).collect::<String>()
        ));
    }
    let mut chars = rest.chars();
    let first = chars.next()?;
    Some(first.to_uppercase().chain(chars).collect())
}

/// 0.5.7 (P3 run, must 38: "I can't directly move the login to Team B
/// because the tool for switching accounts isn't available yet." was
/// dropped whole for "the tool"): a sentence whose reason speaks of Bot's
/// own steps while what it says doesn't: what it says, without the reason.
/// `None` otherwise.
pub(super) fn without_a_pipeline_reason(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    let at = lower.find(" because ")?;
    let (said, reason) = text.split_at(at);
    (speaks_of_the_pipeline(reason) && !speaks_of_the_pipeline(said))
        .then(|| format!("{}.", said.trim_end_matches([',', ' '])))
}

/// P4 (must 28: "I'm looking at the session “billing-migration,” which hit
/// its limit, and it's tied to project “shop” …" was dropped whole for its
/// lead, and the limit with it): a sentence led by Bot's looking at a
/// record, with what the record does after "which": the record and what
/// it does. `None` otherwise.
pub(super) fn without_a_narration_lead(text: &str) -> Option<String> {
    const LEADS: [&str; 4] = [
        "i'm looking at ",
        "i am looking at ",
        "i'm reading ",
        "looking at ",
    ];
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    let lead = LEADS.iter().find(|lead| lower.starts_with(*lead))?;
    // By characters: the text's apostrophe may be a curly one.
    let start = text.char_indices().nth(lead.chars().count())?.0;
    let rest = text.get(start..)?;
    // "the session “api,” which …" (the comma inside the quote) or "the
    // session “api”, which …".
    let (record, said) = [(",\u{201d} which ", "\u{201d}"), (", which ", "")]
        .iter()
        .find_map(|(join, keep)| {
            let at = rest.find(join)?;
            Some((format!("{}{keep}", &rest[..at]), &rest[at + join.len()..]))
        })?;
    let mut chars = record.chars();
    let first = chars.next()?;
    let line = format!("{}{} {said}", first.to_uppercase(), chars.as_str());
    (!speaks_of_the_pipeline(&line)).then_some(line)
}

/// Whether a sentence (lowercase) speaks of what Bot was given rather than
/// of the user's things: "the given data", "my training", "the context
/// shows", "the system didn't find". A context window is the user's thing.
pub(super) fn speaks_of_inputs(lower: &str) -> bool {
    const INPUTS: [&str; 8] = [
        "given data",
        "provided data",
        "given records",
        "my training",
        "training data",
        "the context",
        "the system didn",
        "the system doesn",
    ];
    let lower = lower.replace('\u{2019}', "'");
    INPUTS.iter().any(|said| {
        lower
            .match_indices(said)
            .any(|(at, _)| !lower[at..].starts_with("the context window"))
    })
}

/// Bot speaking of itself in the third person ("Bot posts a report at
/// 9:00 AM": runs 43 to 46): what Bot does, said with these verbs.
const SELF_VERBS: [&str; 16] = [
    "posts",
    "keeps",
    "runs",
    "remembers",
    "writes",
    "reads",
    "is",
    "has",
    "does",
    "doesn't",
    "can",
    "will",
    "learns",
    "builds",
    "checks",
    "sends",
];

pub(super) fn third_person(text: &str) -> bool {
    let mut words = text.split_whitespace();
    let first = words.next();
    let bot_does = first == Some("Bot")
        && words.next().is_some_and(|w| {
            SELF_VERBS.contains(&w.trim_end_matches([',', '.']).to_lowercase().as_str())
        });
    // 0.5.7 (the Nightly's "Bot's memory includes …", "what the user told
    // Bot"): Bot's own things said as Bot's, the user named as "the user"
    // (a record's "waiting on the user" field aside, and a quoted record's
    // own words: the real engine's "migration for the users table" was
    // sent back twice for a question it quoted).
    let (_, rest) = crate::features::bot::check::split_quotes(text);
    let said = crate::features::bot::check::words(&rest);
    let user = |w: &String| matches!(w.as_str(), "user" | "user's" | "user\u{2019}s");
    let the_user = said
        .windows(3)
        .any(|w| w[0] != "on" && w[1] == "the" && user(&w[2]))
        || said.first().is_some_and(|w| w == "the") && said.get(1).is_some_and(user);
    bot_does || first.is_some_and(|w| w == "Bot's" || w == "Bot\u{2019}s") || the_user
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

/// What follows a reach denial or a hedge joined by ", but" ("I can't
/// directly access the records, but here's what I read: …" → "…"), its
/// opener left out and capitalised; none when the lead is no such thing,
/// says "can't … yet" or where (the answer to an act asked for), or
/// disclaims acting.
pub(super) fn after_a_disclaimer_lead(text: &str) -> Option<String> {
    // The coordinator, must 6 on Home: "I'm unsure if it's working, as my
    // latest report didn't go out …" is a hedge lead too; left out in
    // code, never sent back (the send-back swapped the verdict away).
    let (at_but, join) = [", but ", ", as ", ", because ", ", since "]
        .iter()
        .filter_map(|join| text.find(join).map(|at| (at, join.len())))
        .min_by_key(|(at, _)| *at)?;
    let lead = text.get(..at_but)?;
    let lower = lead.to_lowercase().replace('\u{2019}', "'");
    if crate::features::bot::acting::not_yet(lead) || then_where(&lower) || disclaims_acting(&lower)
    {
        return None;
    }
    if !(denies_reach(&lower) || hedges(lead)) {
        return None;
    }
    let rest = text.get(at_but + join..)?.trim();
    let rest = after_opener(rest, 8, false).unwrap_or_else(|| rest.to_owned());
    let mut chars = rest.chars();
    let first = chars.next()?;
    Some(first.to_uppercase().chain(chars).collect())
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

/// `text` without a narrated lead-in ([`without_lead_in`]'s), the words
/// after "I read" / "I found" / "I checked" kept when they name what
/// follows ("I read your usage this month: $1,080.00" → "Your usage this
/// month: $1,080.00").
pub(super) fn without_a_narrated_lead(text: &str) -> String {
    // D-184 (sam 21: "I read that talking to me uses this Mac's own AI"):
    // a "that" lead narrates the read; what follows is the answer.
    let lower = text.to_lowercase().replace('\u{2019}', "'");
    if let Some(rest) = ["i read that ", "i found that ", "i see that "]
        .iter()
        .find(|lead| lower.starts_with(*lead))
        .and_then(|lead| text.get(lead.len()..))
    {
        let mut chars = rest.chars();
        if let Some(first) = chars.next() {
            return first.to_uppercase().chain(chars).collect();
        }
    }
    let Some(rest) = after_opener(text, 8, true) else {
        return text.to_owned();
    };
    let lead = at_lead_colon(text).map_or("", |(lead, _)| lead).trim();
    let lower = lead.to_lowercase().replace('\u{2019}', "'");
    let named = ["i read ", "i've read ", "i found ", "i checked "]
        .iter()
        .find_map(|verb| lower.strip_prefix(verb))
        .filter(|after| after.starts_with("your "));
    match named {
        Some(after) => {
            let label = lead.get(lead.len() - after.len()..).unwrap_or(after);
            let mut chars = label.chars();
            let first: String = chars
                .next()
                .map(|c| c.to_uppercase().collect())
                .unwrap_or_default();
            format!("{first}{}: {}", chars.as_str(), rest.trim_start())
        }
        None => rest,
    }
}

/// A narrated opener ("I read the records: …", "Here's what needs you:
/// …"): "I" or "Here", at most six words to the colon, no number and no
/// quote. Left out of a first draft shown after its send-back failed (the
/// coordinator's ruling); never touched otherwise.
pub(super) fn without_opener(text: &str) -> String {
    after_opener(text, 6, false).unwrap_or_else(|| text.to_owned())
}

/// What follows an opener of at most `most` words before the first colon
/// ("I …:", "Here …:" with no number or quote, or with `following` any
/// lead holding "the following"), capitalised; none when there is none.
pub(super) fn after_opener(text: &str, most: usize, following: bool) -> Option<String> {
    let (lead, rest) = at_lead_colon(text)?;
    // "I can't stop them yet: …" is the answer, never an opener (must 37
    // and 14: it was cut to "Stop this session, in its menu.").
    if crate::features::bot::acting::not_yet(lead) {
        return None;
    }
    let lead = lead.trim().to_lowercase().replace('\u{2019}', "'");
    if then_where(&lead) || disclaims_acting(&lead) {
        return None;
    }
    let rest = rest.trim();
    let announces = (following && lead.contains("the following"))
        || ((lead.starts_with("i ") || lead.starts_with("here"))
            && !lead.chars().any(|c| c.is_ascii_digit())
            && !lead
                .split_whitespace()
                .any(|w| crate::features::bot::check::number_word(w).is_some())
            // A quote, never an apostrophe inside a word ("here's").
            && !lead.contains(['"', '\u{201c}'])
            && !lead
                .split_whitespace()
                .any(|w| w.starts_with('\'') || w.ends_with('\'')));
    if !announces || lead.split_whitespace().count() > most || rest.is_empty() {
        return None;
    }
    let mut chars = rest.chars();
    let first = chars.next()?;
    Some(first.to_uppercase().chain(chars).collect())
}

/// A lead-in that announces what follows ("I have the following
/// information: …"):
/// the words after it are the answer.
pub(super) fn without_lead_in(text: &str) -> String {
    // "I have the following information:", "I read the records:",
    // "Here's what needs you:" announce; "I found 2 blocked tasks:" and
    // "You have 2 sessions:" are a list's lead, never a lead-in. Eight
    // words: "I read the records and the question:" (run 45).
    after_opener(text, 8, true).unwrap_or_else(|| text.to_owned())
}

/// A record's field as a record's line gives it: an answer saying one
/// is pasting the record, not answering.
const FIELDS: [&str; 5] = [
    ", project \u{201c}",
    ", app \u{201c}",
    ", branch \u{201c}",
    ", pool \u{201c}",
    "(waiting on the user)",
];

/// A sentence listing records: a record's field, three records named, or
/// two after a colon ("You have 2 sessions: api and web.").
pub(super) fn lists(text: &str, refs: &crate::features::ai::tools::refs::RefTable) -> bool {
    let named = |part: &str| {
        super::given::attributed(&[part.to_owned()], refs)
            .first()
            .map_or(0, |(_, named)| named.len())
    };
    // 0.5.7 (the control run, must 24: "$100.00 from “Work Max,” $100.00
    // from “Personal Max” and $20.00 from “ChatGPT Plus”" went back as a
    // list, and the note named the wrong problem): a figure beside each
    // name is a breakdown, not a list.
    let figures = text
        .split_whitespace()
        .filter(|w| {
            (w.starts_with('$') || w.contains('%')) && w.chars().any(|c| c.is_ascii_digit())
        })
        .count();
    let breakdown = |n: usize| n > 0 && figures >= n;
    // The final bank (must 44, 45, 5): "the session “e2e-flake” is out of
    // usage until 2:58 AM, “login-flow” is waiting on you, and
    // “retry-backoff” failed" went back as a list. A list is names
    // standing bare, joined by commas and "and"; a record said with its
    // own words (its state) is a summary.
    // A record by its name's head (a title carries its detail after
    // " · ": "api · started 12:26 AM").
    // A memory said back is the user's own words, the answer to "what do
    // you remember" (the G step audit, maya 1: the three memories went
    // back as a list and passed unchanged one step later): no record's
    // name in a list.
    let heads: Vec<String> = refs
        .rows()
        .filter(|row| row.kind != crate::features::bot::dto::BotRowKind::Memory)
        .map(|row| row.title.split(" \u{b7} ").next().unwrap_or(&row.title))
        .filter(|head| head.trim().chars().count() >= 3)
        .map(super::given::lowered_words)
        .collect();
    let names_a_record = |part: &str| {
        let said = super::given::lowered_words(part);
        heads.iter().any(|head| said.contains(head.as_str()))
    };
    let bare = |part: &str| {
        part.split([',', ';'])
            .flat_map(|p| p.split(" and "))
            .flat_map(|p| p.split(" or "))
            .filter(|p| names_a_record(p) && own_words(p) <= 2)
            .count()
    };
    FIELDS.iter().any(|f| text.contains(f))
        || (bare(text) >= 3 && !breakdown(named(text)))
        || super::fields::at_lead_colon(text).is_some_and(|(_, after)| bare(after) >= 2)
}

/// The words of `part` outside its quoted names and handles ("the
/// session “web” [r1]": 2).
fn own_words(part: &str) -> usize {
    let mut out = String::new();
    let mut quoted = false;
    for c in part.chars() {
        match c {
            '\u{201c}' | '"' if !quoted => quoted = true,
            '\u{201d}' | '"' if quoted => quoted = false,
            _ if !quoted => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace()
        .filter(|w| !(w.starts_with("[r") || w.starts_with("[@")))
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .count()
}

/// Whether `lower` (a sentence, lowercased) says Bot can't tell when,
/// after an earlier sentence of the same answer (`kept`) said a time: the
/// bank's must 40, a contradiction. Without a time said it is the honest
/// answer and stays.
pub(super) fn untold_after_a_time<C>(lower: &str, kept: &[(String, C)]) -> bool {
    let untold = [
        "can't tell you when",
        "cannot tell you when",
        "can't say when",
        "cannot say when",
    ]
    .iter()
    .any(|p| lower.replace('\u{2019}', "'").contains(p));
    let a_time = |t: &str| {
        let t = t.to_lowercase();
        t.contains(" am")
            || t.contains(" pm")
            || t.split_whitespace().any(|w| {
                let w = w.trim_matches(|c: char| !c.is_ascii_digit() && c != ':');
                w.split_once(':').is_some_and(|(h, m)| {
                    !h.is_empty()
                        && h.chars().all(|c| c.is_ascii_digit())
                        && m.len() == 2
                        && m.chars().all(|c| c.is_ascii_digit())
                })
            })
    };
    untold && kept.iter().any(|(t, _)| a_time(t))
}

#[cfg(test)]
#[test]
fn narration_of_the_request_is_the_pipelines() {
    for said in [
        "The question asks about \u{201c}room on max,\u{201d} and Work Max is near its limit.",
        "That\u{2019}s the information you asked for.",
        "There are no records in the state section.",
        "The counts come from the pools record.",
        "I've found two records tied to \u{201c}Alder\u{201d}.",
        "Work Max has 4% left, as recorded in r1.",
    ] {
        assert!(speaks_of_the_pipeline(said), "{said}");
    }
    for said in [
        "Work Max has 4% left of its 5-hour window.",
        "The session \u{201c}records-sync\u{201d} is waiting on you.",
        "Your last report went out at 9:00 AM.",
    ] {
        assert!(!speaks_of_the_pipeline(said), "{said}");
    }
}

#[cfg(test)]
#[test]
fn a_cant_yet_lead_is_never_an_opener() {
    assert_eq!(
        after_opener(
            "I can't stop them yet: Stop this session, in its menu.",
            8,
            false
        ),
        None
    );
    assert_eq!(
        after_opener(
            "I can't stop sessions for you: use Stop in its menu.",
            8,
            false
        ),
        None
    );
    assert_eq!(
        after_opener("I read the records: two sessions wait.", 8, false).as_deref(),
        Some("Two sessions wait.")
    );
}

#[cfg(test)]
#[test]
fn a_hedge_lead_before_as_is_left_out() {
    assert_eq!(
        after_a_disclaimer_lead(
            "I\u{2019}m unsure if it\u{2019}s working, as my latest report didn\u{2019}t go out."
        )
        .as_deref(),
        Some("My latest report didn\u{2019}t go out.")
    );
    assert_eq!(
        after_a_disclaimer_lead("It finished, as planned, at 4 PM."),
        None
    );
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

#[cfg(test)]
#[test]
fn a_clock_time_is_never_a_lead() {
    let draft = "I've read the account \u{201c}Alder\u{201d} (needs a sign-in since 8:05 PM today, resets on Saturday at 8:20 PM).";
    assert_eq!(at_lead_colon(draft), None);
    assert_eq!(after_a_pipeline_lead(draft), None);
    assert_eq!(without_a_narrated_lead(draft), draft);
    assert_eq!(
        at_lead_colon("I read the records at 8:05: two are blocked."),
        Some(("I read the records at 8:05", " two are blocked."))
    );
}

#[cfg(test)]
mod lead_tests {
    /// The control run, must 10: what was found after "that" stays.
    #[test]
    fn what_was_found_stays() {
        assert_eq!(
            super::after_a_pipeline_lead(
                "I read the Accounts' room and found that \u{201c}Work Max\u{201d} is near its limit: 4% is left."
            )
            .as_deref(),
            Some("\u{201c}Work Max\u{201d} is near its limit: 4% is left.")
        );
    }
}
