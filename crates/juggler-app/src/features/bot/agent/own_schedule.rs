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

/// The clock times a sentence says, 24-hour: "9:00 AM", "1:00 PM",
/// "18:00", "9 AM".
fn clock_times(text: &str) -> Vec<(u8, u8)> {
    let tokens: Vec<String> = text
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !(c.is_ascii_alphanumeric() || c == ':'))
                .to_lowercase()
        })
        .collect();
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
            out.push((hour, minute));
        }
    }
    out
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
    if !words(text)
        .iter()
        .any(|w| REPORT.iter().any(|r| w.starts_with(r)))
    {
        return false;
    }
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
        if clock_times(text)
            .iter()
            .any(|t| !schedule.times.contains(t))
        {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::contradicts;
    use crate::features::ai::tools::reads::ReportSchedule;

    fn three(every_day: bool) -> ReportSchedule {
        ReportSchedule {
            times: vec![(9, 0), (13, 0), (18, 0)],
            every_day,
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
