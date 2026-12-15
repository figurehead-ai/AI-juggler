//! 0.5.9 (must 66, the coordinator's condition (b) on `claimed_act`):
//! what Bot says of its own reports' schedule is held to the Bot-reports
//! feature node's facts. Rosa once said "no reports on weekends", kept as
//! a note only; Apple's model answered "every day, including weekends"
//! and then "I don't create reports on weekends anymore, as I've told
//! you". A sentence about Bot's reports that says other days, other times
//! or another number a day than the schedule holds is a provable fault.

use crate::features::ai::tools::reads::ReportSchedule;

/// Words that make a sentence one about Bot's reports.
const REPORT: [&str; 3] = ["report", "bericht", "digest"];
/// Words naming the weekend.
const WEEKEND: [&str; 10] = [
    "weekend",
    "weekends",
    "saturday",
    "saturdays",
    "sunday",
    "sundays",
    "samstag",
    "sonntag",
    "wochenende",
    "wochenenden",
];
/// Words saying none, not, never.
const NOT: [&str; 12] = [
    "not", "no", "none", "never", "don't", "doesn't", "won't", "nicht", "kein", "keine", "keinen",
    "nie",
];

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '\u{2019}'))
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase().replace('\u{2019}', "'"))
        .collect()
}

/// A clock time said: where among the words, 24-hour (hour, minute), and
/// whether AM or PM came with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Said {
    /// Its word's place in the text, by whitespace.
    at: usize,
    /// 24-hour (hour, minute); with no AM or PM, as written.
    pub time: (u8, u8),
    /// AM or PM was said with it.
    pub meridiem: bool,
}

impl Said {
    /// Whether this is `time` (24-hour): with no AM or PM said, either
    /// half of the day ("7:40" is 7:40 AM or PM).
    #[must_use]
    pub fn is(&self, time: (u8, u8)) -> bool {
        self.time.1 == time.1
            && if self.meridiem {
                self.time.0 == time.0
            } else {
                self.time.0 % 12 == time.0 % 12
            }
    }
}

/// The text's words by whitespace, trimmed to letters, digits and ":" and
/// lowercased (a curly apostrophe as a straight one).
fn tokens(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !(c.is_alphanumeric() || c == ':'))
                .to_lowercase()
                .replace('\u{2019}', "'")
        })
        .collect()
}

/// The clock times a sentence says ("9:00 AM", "1:00 PM", "18:00", "9
/// AM"), 24-hour, with where each is and whether AM or PM was said.
#[must_use]
pub(crate) fn said_times(text: &str) -> Vec<Said> {
    let tokens = tokens(text);
    let mut out = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        let meridiem = tokens
            .get(at + 1)
            .map(String::as_str)
            .filter(|m| matches!(*m, "am" | "pm" | "a.m" | "p.m"));
        let (hour, minute) = match token.split_once(':') {
            Some((h, m)) => match (h.parse::<u8>(), m.parse::<u8>()) {
                (Ok(h), Ok(m)) if m < 60 => (h, m),
                _ => continue,
            },
            None if meridiem.is_some() => match token.parse::<u8>() {
                Ok(h) => (h, 0),
                Err(_) => continue,
            },
            None => continue,
        };
        let hour = match meridiem {
            Some(m) if hour == 12 => {
                if m.starts_with('a') {
                    0
                } else {
                    12
                }
            }
            Some(m) if m.starts_with('p') && hour < 12 => hour + 12,
            _ => hour,
        };
        if hour < 24 {
            out.push(Said {
                at,
                time: (hour, minute),
                meridiem: meridiem.is_some(),
            });
        }
    }
    out
}

/// Whether the time at word `at` of `tokens` is said as not this
/// ("7:40 isn't one of my set times", "not at 7:40"): a "not" two words
/// before it or four after (its AM or PM counted).
fn said_as_not(tokens: &[String], at: usize) -> bool {
    let not = |w: &String| NOT.contains(&w.as_str()) || w.ends_with("n't");
    tokens[at.saturating_sub(2)..at].iter().any(not) || tokens.iter().skip(at + 1).take(4).any(not)
}

/// The number said right before "a day" / "times a day" / "am Tag"
/// ("3 a day", "three times a day", "3-mal am Tag").
fn said_per_day(said: &[String]) -> Option<u64> {
    let day_at = said.iter().enumerate().find_map(|(at, w)| {
        let next = said.get(at + 1).map(String::as_str);
        ((w == "a" || w == "am" || w == "per" || w == "pro") && matches!(next, Some("day" | "tag")))
            .then_some(at)
    })?;
    said[..day_at].iter().rev().take(3).find_map(|w| {
        w.trim_end_matches("-mal")
            .parse::<u64>()
            .ok()
            .or_else(|| crate::features::bot::check::number_word(w))
    })
}

/// Whether `text`, a sentence about Bot's reports, says days, times or a
/// number a day that `schedule` doesn't hold. A sentence about anything
/// else, or one saying nothing of when, is never judged here.
#[must_use]
pub fn contradicts(text: &str, schedule: &ReportSchedule) -> bool {
    if !about_reports(text) {
        return false;
    }
    // 0.5.10 (AJ-E3888, must 69: an example the user may say, "a report
    // at 8 on weekdays", is no claim about the schedule): quoted words
    // are left out.
    let text = unquoted(text);
    let text = text.as_str();
    // 0.5.10 (AJ-E3888, must 66 on the real model: a draft that said the
    // node's facts back in one sentence, "…3 a day, at 9:00 AM, 1:00 PM
    // and 6:00 PM, every day, weekends included; never during quiet
    // hours, 10:00 PM to 7:00 AM; …", was refused: the quiet hours' times
    // read as set times, and "never" as the weekend's "not"): each clause
    // is judged on its own.
    text.split(';')
        .any(|clause| clause_contradicts(clause, schedule))
}

/// [`contradicts`] for one clause of a sentence about Bot's reports.
fn clause_contradicts(text: &str, schedule: &ReportSchedule) -> bool {
    let said = words(text);
    let not = |w: &String| NOT.contains(&w.as_str()) || w.ends_with("n't");
    let weekend_at: Vec<usize> = said
        .iter()
        .enumerate()
        .filter(|(_, w)| WEEKEND.contains(&w.as_str()))
        .map(|(at, _)| at)
        .collect();
    let weekend = !weekend_at.is_empty();
    // The weekend said as none: a "not" near it, five words before or
    // three after ("I don't create reports on weekends", "none on
    // Saturday", "weekends have no report"), never one about something
    // else in the sentence ("nothing changed, even on weekends").
    let negated = weekend_at.iter().any(|at| {
        said[at.saturating_sub(5)..*at].iter().any(not) || said.iter().skip(at + 1).take(3).any(not)
    });
    let weekdays_only = said.iter().any(|w| {
        matches!(
            w.as_str(),
            "weekdays" | "weekday" | "werktags" | "wochentags"
        )
    });
    let every_day = text.to_lowercase().contains("every day")
        || said
            .iter()
            .any(|w| matches!(w.as_str(), "daily" | "täglich"))
        || text.to_lowercase().contains("jeden tag");
    if schedule.every_day {
        // "none on weekends", "weekdays only": not this schedule.
        if (weekend && negated) || (weekdays_only && !weekend && !every_day) {
            return true;
        }
    } else if (weekend && !negated) || (every_day && !weekdays_only) {
        // "weekends included", "every day": not this schedule.
        return true;
    }
    // Said as the set times ("3 a day, at 9:00 AM …"): each time and
    // the number a day are the schedule's own. A report's own time ("the
    // last one came at 9:02 AM") is no claim about the schedule.
    if let Some(n) = said_per_day(&said) {
        if usize::try_from(n).ok() != Some(schedule.times.len()) {
            return true;
        }
        // 0.5.10 (must 69): a time said as not one of them ("3 a day, at
        // 9:00 AM, 1:00 PM and 6:00 PM, so 7:40 isn't one") is none.
        let tokens = tokens(text);
        if said_times(text)
            .iter()
            .filter(|t| !said_as_not(&tokens, t.at))
            .any(|t| !schedule.times.contains(&t.time))
        {
            return true;
        }
    }
    called_set_time(text, schedule)
}

/// Words calling a time one of the set times.
const SET: [&str; 8] = [
    "set",
    "scheduled",
    "schedule",
    "regular",
    "feste",
    "festen",
    "geplant",
    "geplanten",
];

/// Words saying a time is apart from the set times ("came outside the set
/// times", "between them").
const APART: [&str; 6] = [
    "outside",
    "between",
    "besides",
    "apart",
    "außerhalb",
    "zwischen",
];

/// 0.5.10 (AJ-E3888, must 69 on the real model after midnight: "one of
/// your scheduled reports went out at 12:43 AM today, which is a set
/// time", and run 8's "You got a report at 7:40 because it was posted at
/// one of your set times—9:00 AM, 1:00 PM, or 6:00 PM", of set times
/// 9:00 AM, 1:00 PM and 6:00 PM): whether `text` calls a time a set or
/// scheduled one that isn't. A time is judged with such a word four words
/// before it, or up to twelve after with nothing between that says not
/// one or apart from them ("7:40 isn't one of my set times", "came
/// outside the set times"); never one said as not one.
fn called_set_time(text: &str, schedule: &ReportSchedule) -> bool {
    let tokens = tokens(text);
    let not =
        |w: &String| NOT.contains(&w.as_str()) || w.ends_with("n't") || APART.contains(&w.as_str());
    said_times(text).iter().any(|t| {
        let before = &tokens[t.at.saturating_sub(4)..t.at];
        let set_before = before.iter().any(|w| SET.contains(&w.as_str()))
            && !before.iter().any(|w| APART.contains(&w.as_str()));
        let after = &tokens[(t.at + 1).min(tokens.len())..tokens.len().min(t.at + 13)];
        let set_after = after
            .iter()
            .position(|w| SET.contains(&w.as_str()))
            .is_some_and(|at| !after[..at].iter().any(not));
        (set_before || set_after)
            && !said_as_not(&tokens, t.at)
            && !schedule.times.iter().any(|s| t.is(*s))
    })
}

/// Whether `text` is about Bot's reports, by its words.
fn about_reports(text: &str) -> bool {
    words(text)
        .iter()
        .any(|w| REPORT.iter().any(|r| w.starts_with(r)))
}

/// `text` without what it quotes (“…”, "…", „…“).
fn unquoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut open: Option<char> = None;
    for c in text.chars() {
        match (open, c) {
            (None, '\u{201c}' | '\u{201e}') => open = Some('\u{201d}'),
            (None, '"') => open = Some('"'),
            (Some(close), c) if c == close || (close == '\u{201d}' && c == '\u{201c}') => {
                open = None;
            }
            (Some(_), _) => {}
            (None, c) => out.push(c),
        }
    }
    // An unclosed quote takes nothing away.
    if open.is_some() {
        return text.to_owned();
    }
    out
}

/// What a clause says of a report's going out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Went {
    Out,
    Held,
}

/// Said of a report that went out.
const WENT_OUT: [&str; 14] = [
    "went out",
    "was posted",
    "got posted",
    "was sent",
    "was delivered",
    "reached you",
    "you got",
    "you received",
    "ging raus",
    "rausgegangen",
    "wurde gesendet",
    "wurde gepostet",
    "wurde veröffentlicht",
    "hast du bekommen",
];

/// Said of a report that existed and was held back, why included: what
/// Bot's records say of one that didn't go out ("one of its facts didn't
/// match what AI Juggler knows").
const HELD_BACK: [&str; 16] = [
    "didn't go out",
    "did not go out",
    "never went out",
    "didn't match",
    "did not match",
    "held back",
    "kept back",
    "was refused",
    "preventing",
    "prevented",
    "ging nicht raus",
    "nicht rausgegangen",
    "stimmte nicht",
    "passte nicht",
    "zurückgehalten",
    "abgelehnt",
];

/// Said of a report that didn't go out, but also of one never written
/// ("I didn't post a report at 7:40"): judged only against a report Bot
/// has at that time.
const NOT_OUT: [&str; 10] = [
    "wasn't posted",
    "was not posted",
    "wasn't sent",
    "was not sent",
    "didn't post",
    "didn't send",
    "never reached you",
    "nicht gesendet",
    "nicht gepostet",
    "nicht veröffentlicht",
];

/// Words that make a clause about what may come, never what happened.
const MAY: [&str; 12] = [
    "will", "can", "could", "would", "if", "may", "might", "wird", "kann", "könnte", "würde",
    "wenn",
];

/// 0.5.10 (AJ-E3888, must 69 on the real model: "why did I get a report
/// at 7:40" was answered "You got a report at 7:40 PM because one of your
/// progress notes didn't match what AI Juggler knows, preventing the
/// report from going out. The report was posted at 4:53 PM today", of a
/// 4:53 PM report that didn't go out and none at 7:40): whether `text`, a
/// sentence about Bot's reports, says a report at a time went out or not
/// against Bot's own reports (`written`): one at a time Bot has that
/// went out said as held back, or the other way round; or one held back
/// for a reason at a time Bot has none. Judged clause by clause, a clause
/// with one time; a clause about what may come ("can come at 9:00 AM"),
/// one with no time and one not about a report's going out are never.
#[must_use]
pub fn misstates_written(
    text: &str,
    written: &[crate::features::ai::tools::reads::WrittenReport],
) -> bool {
    if !about_reports(text) {
        return false;
    }
    let text = unquoted(text);
    text.split([';', ','])
        .flat_map(|part| part.split(" but ").flat_map(|p| p.split(" aber ")))
        .any(|clause| clause_misstates(clause, written))
}

/// [`misstates_written`] for one clause.
fn clause_misstates(
    clause: &str,
    written: &[crate::features::ai::tools::reads::WrittenReport],
) -> bool {
    let said = words(clause);
    if said.iter().any(|w| MAY.contains(&w.as_str())) {
        return false;
    }
    let times = said_times(clause);
    let [time] = times.as_slice() else {
        return false;
    };
    let joined = format!(" {} ", said.join(" "));
    let has = |phrases: &[&str]| phrases.iter().any(|p| joined.contains(&format!(" {p} ")));
    let held_for_a_reason = has(&HELD_BACK);
    let went = if held_for_a_reason || has(&NOT_OUT) {
        Went::Held
    } else if has(&WENT_OUT) {
        Went::Out
    } else {
        return false;
    };
    match written.iter().find(|w| time.is(w.at)) {
        Some(report) => (went == Went::Out) != report.went_out,
        None => held_for_a_reason,
    }
}

/// Words saying Bot can't do something.
const CANT: [&str; 12] = [
    "can't",
    "cannot",
    "can not",
    "unable to",
    "not able to",
    "no way to",
    "not possible",
    "kann nicht",
    "kann ich nicht",
    "können nicht",
    "nicht möglich",
    "keine möglichkeit",
];

/// Words of changing how often or when reports come.
const CHANGE: [&str; 21] = [
    "change",
    "control",
    "adjust",
    "reduce",
    "lower",
    "alter",
    "modify",
    "set",
    "decide",
    "less often",
    "fewer",
    "ändern",
    "anpassen",
    "steuern",
    "reduzieren",
    "verringern",
    "einstellen",
    "festlegen",
    "beeinflussen",
    "seltener",
    "weniger",
];

/// Words that bound a "can't" to what is true: Bot changes its reports
/// only with the user's Save, so "I can't change them myself", "… until
/// you press Save", "… ohne dich" are true; a bare or "directly" one is
/// not. Said in the denying sentence itself: an answer that says Bot
/// can't change them and then points at a setting still says it can't.
const ALONE: [&str; 18] = [
    "myself",
    "by myself",
    "on my own",
    "alone",
    "without you",
    "without your",
    "until you",
    "unless you",
    "before you",
    "selbst",
    "selber",
    "allein",
    "alleine",
    "ohne dich",
    "ohne deine",
    "ohne dein",
    "bis du",
    "erst wenn",
];

/// 0.5.10 (AJ-E3888, must 68 on the real model: "can you report less
/// often" was answered "I can't directly control how often Bot reports,
/// … Would you like me to draft a reminder to stop weekend reports?"):
/// whether an answer, its `sentences`, says Bot can't change when or how
/// often its reports come, when the Bot-reports node holds that they
/// change by telling Bot. The re-run on 0.5.10's fix said "I can't
/// directly control how often reports are generated … modify the
/// scheduled times in Settings": a how said beside it doesn't make it
/// true, so only a "can't" bounded in its own sentence ([`ALONE`]: "I
/// can't change them myself", "until you press Save") passes. A correct
/// answer says what Bot does, never that it can't.
#[must_use]
pub fn denies_change(sentences: &[&str]) -> bool {
    let joined = |text: &str| format!(" {} ", words(&unquoted(text)).join(" "));
    let has = |text: &str, phrases: &[&str]| {
        let text = joined(text);
        phrases.iter().any(|p| text.contains(&format!(" {p} ")))
    };
    sentences.iter().any(|s| {
        about_reports(s) && has(s, &CANT) && !has(s, &ALONE) && {
            // The change word after the "can't": "I can't change how often
            // I report", never "the times change, but I can't …".
            let said = joined(s);
            CANT.iter()
                .filter_map(|c| said.find(&format!(" {c} ")))
                .min()
                .is_some_and(|at| {
                    let after = &said[at..];
                    CHANGE.iter().any(|w| {
                        after.contains(&format!(" {w} ")) || after.contains(&format!(" {w}s "))
                    })
                })
        }
    })
}

#[cfg(test)]
mod tests {
    use super::contradicts;
    use crate::features::ai::tools::reads::ReportSchedule;

    fn three(every_day: bool) -> ReportSchedule {
        ReportSchedule {
            times: vec![(9, 0), (13, 0), (18, 0)],
            every_day,
            written: Vec::new(),
        }
    }

    #[test]
    fn what_bot_says_of_its_schedule_is_the_schedules() {
        let every_day = three(true);
        // Rosa's real draft (must 66, bank run 6), sentence by sentence.
        assert!(!contradicts(
            "I create Bot reports 3 times a day, at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends.",
            &every_day
        ));
        assert!(!contradicts(
            "The next report can come at 9:00 AM today, if something changes by then.",
            &every_day
        ));
        assert!(contradicts(
            "I don\u{2019}t create reports on weekends anymore, as I\u{2019}ve told you.",
            &every_day
        ));
        assert!(contradicts("I post reports on weekdays only.", &every_day));
        assert!(contradicts(
            "I post 4 reports a day, at 9:00 AM, 1:00 PM, 6:00 PM and 9:00 PM.",
            &every_day
        ));
        assert!(contradicts(
            "I post 3 reports a day, at 8:00 AM, 1:00 PM and 6:00 PM.",
            &every_day
        ));
        assert!(contradicts("Keine Berichte am Samstag.", &every_day));
        // The node's facts said back in one sentence: the quiet hours'
        // and the next report's times are no set times said.
        assert!(!contradicts(
            "I create Bot reports at set times: 3 a day, at 9:00 AM, 1:00 PM and 6:00 PM, every day, weekends included; Never during quiet hours, 10:00 PM to 7:00 AM; The next report can come at 9:00 AM on 15 Dec.",
            &every_day
        ));
        assert!(!contradicts(
            "I don't write a report when nothing changed since the last one, even on weekends.",
            &every_day
        ));
        // Not about the schedule, or not about reports: never judged.
        assert!(!contradicts(
            "Your weekend plans don't need me.",
            &every_day
        ));
        assert!(!contradicts(
            "The last report came at 9:02 AM and named two sessions.",
            &every_day
        ));
        let weekdays = three(false);
        assert!(!contradicts(
            "I post 3 reports a day on weekdays only, none on Saturday or Sunday.",
            &weekdays
        ));
        assert!(contradicts(
            "I post reports every day, weekends included.",
            &weekdays
        ));
        assert!(contradicts("I also post reports on Saturday.", &weekdays));
    }
}

#[cfg(test)]
#[path = "own_schedule_tests.rs"]
mod written_tests;
