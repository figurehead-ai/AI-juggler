//! 0.5.7 (class E of the persona bank: "is it working or what?" on Bot
//! reports was answered "I'm not sure if it's working", "what did you say
//! in your last report" with a session's state, and "do you send my stuff
//! anywhere?" / "does talking to you use up my claude" with "I couldn't
//! find anything on that"): two more of `about_bot`'s code-written line
//! sets ([`super::about`]), read-only:
//!
//! - the reports' **history**: the last ones, posted or not (and why not),
//!   what the newest posted one said, and when the next can come;
//! - **privacy**: where this answer runs, what Bot reads (Last messages
//!   only while that is on), what it keeps (never a secret) and sends.

use std::fmt::Write as _;
use std::sync::Arc;

use juggler_core::storage::memory::reports::ReportRow;

use crate::state::AppState;

/// The most reports the history names.
const LAST: usize = 4;
/// The most sentences of the newest posted report quoted.
const QUOTED: usize = 3;

/// Why a report didn't post, in the user's words (also the reports
/// header's last check).
pub(crate) fn why_not(code: Option<&str>) -> &'static str {
    match code {
        // 0.5.7 (the control run, must 6: "the records" read as pipeline
        // talk and the reply was cut): what happened, in the user's words.
        Some("check") => "one of its facts didn't match what AI Juggler knows",
        Some("engine") => "the AI engine couldn't write it",
        Some("budget") => "the AI had reached its limit for reports",
        Some("interrupted") => "it was interrupted before it finished",
        _ => "it was held back",
    }
}

/// One report, as the verdict reads it: whether it posted, when, and
/// why not.
struct Sent {
    posted: bool,
    at: String,
    why: &'static str,
}

/// Whether reports are working, by code, in one line with the newest's
/// time, why it didn't post, and when the next can come (`next`): the
/// control run, must 6 ("is it working or what?" was answered "I'm unsure
/// if it's working", then "the newest hasn't been sent yet… a delay"
/// when the line left the reason out).
fn verdict(sent: &[Sent], next: &str) -> String {
    let (went, all) = (sent.iter().filter(|s| s.posted).count(), sent.len());
    let Some(newest) = sent.first() else {
        return String::new();
    };
    let newest_said = if newest.posted {
        format!("the newest ({}) went out", newest.at)
    } else {
        format!("the newest ({}) didn't go out: {}", newest.at, newest.why)
    };
    let head = if all == 1 {
        if newest.posted {
            format!(
                "My reports are working: my last report ({}) went out",
                newest.at
            )
        } else {
            format!(
                "My reports aren't going out: my last report ({}) didn't go out: {}",
                newest.at, newest.why
            )
        }
    } else if went == all {
        format!("My reports are working: my last {all} went out; {newest_said}")
    } else if went == 0 {
        format!("My reports aren't going out: none of my last {all} went out; {newest_said}")
    } else {
        format!("My reports are mostly working: {went} of my last {all} went out; {newest_said}")
    };
    format!("- {head}. {next}")
}

#[cfg(test)]
#[test]
fn the_verdict_says_whether_reports_work_why_and_when_next() {
    let sent = |posted: bool, at: &str| Sent {
        posted,
        at: at.to_owned(),
        why: why_not(Some("check")),
    };
    let next = "The next report can come at 9:00 AM on 9 Dec.";
    assert_eq!(
        verdict(
            &[sent(false, "1:59 PM today"), sent(true, "9:36 AM today")],
            next
        ),
        "- My reports are mostly working: 1 of my last 2 went out; the newest (1:59 PM today) didn't go out: one of its facts didn't match what AI Juggler knows. The next report can come at 9:00 AM on 9 Dec."
    );
    assert_eq!(
        verdict(&[sent(true, "9:36 AM today")], next),
        "- My reports are working: my last report (9:36 AM today) went out. The next report can come at 9:00 AM on 9 Dec."
    );
    assert_eq!(
        verdict(
            &[sent(false, "9:36 AM today"), sent(false, "7:00 AM today")],
            next
        ),
        "- My reports aren't going out: none of my last 2 went out; the newest (9:36 AM today) didn't go out: one of its facts didn't match what AI Juggler knows. The next report can come at 9:00 AM on 9 Dec."
    );
}

/// The reports' history and the next one, at `now_ms`.
pub fn history_lines(state: &Arc<AppState>, now_ms: i64, out: &mut Vec<String>) {
    let time = |at: i64| super::environment::time_words(at, now_ms);
    let rows = latest(state, now_ms, LAST);
    if rows.is_empty() {
        out.push("- I haven't posted a report yet.".to_owned());
    } else {
        let sent: Vec<Sent> = rows
            .iter()
            .map(|r| Sent {
                posted: r.state == "posted",
                at: time(r.posted_ms.unwrap_or(r.created_ms)),
                why: why_not(r.refusal.as_deref()),
            })
            .collect();
        out.push(verdict(&sent, &next_words(state, now_ms, &time)));
        // Oldest first, as the day went; one line each (the control run,
        // must 6: "7:21 AM: posted; 11:21 AM: not posted" read back as
        // one report that "didn't go out").
        for r in rows.iter().rev() {
            let at = time(r.posted_ms.unwrap_or(r.created_ms));
            out.push(if r.state == "posted" {
                format!("- My report at {at} went out.")
            } else {
                format!(
                    "- My report at {at} didn't go out: {}.",
                    why_not(r.refusal.as_deref())
                )
            });
        }
        if let Some(newest) = rows.iter().find(|r| r.state == "posted") {
            let sentences: Vec<String> =
                serde_json::from_str::<Vec<serde_json::Value>>(&newest.sentences)
                    .unwrap_or_default()
                    .iter()
                    .filter_map(|s| s.get("text").and_then(serde_json::Value::as_str))
                    .take(QUOTED)
                    .map(|t| format!("\u{201c}{}\u{201d}", super::written::neutral(t)))
                    .collect();
            if !sentences.is_empty() {
                out.push(format!(
                    "- My last posted report ({}) said: {}",
                    time(newest.posted_ms.unwrap_or(newest.created_ms)),
                    sentences.join(" ")
                ));
            }
        }
    }
    // With reports, the verdict says when the next comes.
    if rows.is_empty() {
        out.push(format!("- {}", next_words(state, now_ms, &time)));
    }
}

/// The most reports what Bot says of one is held to ([`written`]).
const HELD: usize = 12;

/// Bot's latest `most` reports at `now_ms`, posted or not, newest first.
fn latest(state: &Arc<AppState>, now_ms: i64, most: usize) -> Vec<ReportRow> {
    state
        .storage
        .lock()
        .ok()
        .and_then(|storage| storage.bot_reports().page(None, now_ms, most).ok())
        .unwrap_or_default()
}

/// When `row` was written (posted, else made), epoch ms.
fn written_ms(row: &ReportRow) -> i64 {
    row.posted_ms.unwrap_or(row.created_ms)
}

/// The time of day `at_ms` is on this computer's clock, 24-hour.
fn clock_of(at_ms: i64) -> Option<(u8, u8)> {
    let at = jiff::Timestamp::from_millisecond(at_ms)
        .ok()?
        .to_zoned(crate::features::schedule::zone::local());
    Some((
        u8::try_from(at.hour()).ok()?,
        u8::try_from(at.minute()).ok()?,
    ))
}

/// 0.5.10 (AJ-E3888, must 69): Bot's latest reports, newest first, by
/// their time of day and whether each went out, as the history says them
/// ([`history_lines`]); what Bot says of one is held to them.
#[must_use]
pub fn written(
    state: &Arc<AppState>,
    now_ms: i64,
) -> Vec<crate::features::ai::tools::reads::WrittenReport> {
    latest(state, now_ms, HELD)
        .iter()
        .filter_map(|r| {
            Some(crate::features::ai::tools::reads::WrittenReport {
                at: clock_of(written_ms(r))?,
                went_out: r.state == "posted",
            })
        })
        .collect()
}

/// 0.5.10 (AJ-E3888, must 69 on the real model: "why did I get a report
/// at 7:40" was answered with a cause made from the report that didn't
/// go out, and that one said as posted): when `question` names a clock
/// time, whether Bot wrote a report then, read from its reports, so the
/// model needn't guess: the one at that time, gone out or not, else that
/// none was and which were; and whether the time is one of the set times.
#[must_use]
pub fn asked_time_line(state: &Arc<AppState>, question: &str, now_ms: i64) -> Option<String> {
    let asked = crate::features::bot::agent::own_schedule::said_times(question)
        .into_iter()
        .next()?;
    let time = |at: i64| super::environment::time_words(at, now_ms);
    let rows = latest(state, now_ms, HELD);
    // As the question said it: "7:40", "7:40 PM".
    let said = if asked.meridiem {
        super::features::clock(asked.time.0, asked.time.1)
    } else {
        format!("{}:{:02}", asked.time.0, asked.time.1)
    };
    // Whether it went out, said so a small model can't mistake one held
    // back for one she got; the asked one with why (the rest are said
    // short: the history line says theirs, and room is tight).
    let went = |r: &ReportRow, why: bool| {
        if r.state == "posted" {
            "went out".to_owned()
        } else if why {
            format!(
                "didn't go out ({}), so it never reached you",
                why_not(r.refusal.as_deref())
            )
        } else {
            "didn't go out, so it never reached you".to_owned()
        }
    };
    let then: Vec<String> = rows
        .iter()
        .filter(|r| clock_of(written_ms(r)).is_some_and(|at| asked.is(at)))
        .map(|r| format!("my report at {} {}", time(written_ms(r)), went(r, true)))
        .collect();
    // 0.5.10 (AJ-E3888, must 69, run 8 on the Reports page: "You got a
    // report at 7:40 because it was posted at one of your set times—9:00
    // AM, 1:00 PM, or 6:00 PM"): the answer first, in plain words: whether
    // the time is a set one, the set times beside it, and what else posts
    // a report; then what Bot's records hold for that time.
    let mut line = format!("You asked about {said}: ");
    if let Some(schedule) = super::features::report_schedule(state) {
        let times: Vec<String> = schedule
            .times
            .iter()
            .map(|(h, m)| super::features::clock(*h, *m))
            .collect();
        if schedule.times.iter().any(|t| asked.is(*t)) {
            let _ = write!(line, "{said} is one of my set times. ");
        } else {
            let _ = write!(
                line,
                "{said} isn't one of my set times ({}). ",
                super::cost::joined(&times)
            );
            if let Some(besides) = super::features::besides_set_times(state) {
                let _ = write!(line, "{besides}. ");
            }
        }
    }
    if then.is_empty() {
        let latest: Vec<String> = rows
            .iter()
            .take(LAST)
            .map(|r| format!("{}, which {}", time(written_ms(r)), went(r, false)))
            .collect();
        let _ = write!(line, "None of my reports was written at {said}");
        if !latest.is_empty() {
            let _ = write!(line, " (my latest: {})", latest.join("; "));
        }
    } else {
        let mut first = then.join("; ");
        if let Some(c) = first.get(..1) {
            first = format!("{}{}", c.to_uppercase(), &first[1..]);
        }
        line.push_str(&first);
    }
    line.push('.');
    Some(format!("- {line}"))
}

/// When the next report can come, in one sentence.
pub(crate) fn next_words(
    state: &Arc<AppState>,
    now_ms: i64,
    time: &dyn Fn(i64) -> String,
) -> String {
    let next = crate::features::reports::next::next(state, now_ms);
    let at = next.next_ms.map(time).unwrap_or_default();
    match (next.state.as_str(), next.waits.as_str()) {
        ("off", _) => {
            "My reports are switched off, so no report comes until you turn them on.".to_owned()
        }
        ("battery", _) => "The next report waits: the battery is low.".to_owned(),
        ("away", _) => format!(
            "The next report comes when you're back at the {}, covering what you missed.",
            juggler_platform::system::computer_noun().0
        ),
        // 0.5.10 (AJ-E3888, must 67 on the real model after midnight: "The
        // next report comes after quiet hours end (7:00 AM today)" in
        // every report answer, when nothing was due and the next set time
        // was 9:00 AM): quiet hours' end is when one due waits for; with
        // none due, the next set time after it is the next report's, said
        // as any next set time is (the quiet hours are a fact of their
        // own, and a longer line here pushed the reports' node out of a
        // small model's context).
        ("quiet", waits) if !at.is_empty() => {
            let due = state.digests.due_at().is_some();
            let set = next
                .next_ms
                .filter(|_| !due)
                .and_then(|end| super::features::next_set_time(state, end - 1));
            match (set, waits) {
                (Some(set), "slot") => format!("The next report comes at {}.", time(set)),
                (Some(set), _) => format!(
                    "The next report can come at {}, if something changes by then.",
                    time(set)
                ),
                (None, _) => format!("The next report comes after quiet hours end ({at})."),
            }
        }
        (_, "change") if !at.is_empty() => {
            format!("The next report can come at {at}, if something changes by then.")
        }
        (_, _) if !at.is_empty() => format!("The next report comes at {at}."),
        // AJ-E3888: no row made yet, the set times the schedule says.
        ("on", _) if let Some(set) = super::features::next_set_time(state, now_ms) => format!(
            "The next report can come at {}, if something changes by then.",
            time(set)
        ),
        _ => "The next report comes when something breaks or a lot gets done.".to_owned(),
    }
}

/// Where this answer runs, and what Bot reads, keeps and sends, one short
/// line each (D-184, sam 21 in every bank3 variant: from one long clause
/// chain Apple's model took only "uses none of your … plans" and dropped
/// that Bot runs on this Mac's own AI).
pub fn privacy_lines(state: &Arc<AppState>, on_device: bool, out: &mut Vec<String>) {
    // The vendor's noun for this computer ("Mac" on macOS; D-52's seam).
    let here = juggler_platform::system::computer_noun().0;
    if on_device {
        out.push(format!(
            "- Talking to me uses this {here}'s own AI, none of your Claude, ChatGPT or other plans."
        ));
        out.push("- What you ask me and what I read are never sent anywhere.".to_owned());
    } else {
        out.push(format!(
            "- I run on the AI service set in Settings, not on this {here}."
        ));
        out.push(
            "- What I read to answer is sent to it, and it counts toward that service's plan or bill."
                .to_owned(),
        );
    }
    let last_messages = crate::features::conversations::last_messages::enabled(state);
    out.push(if last_messages {
        "- I read your sessions' records (names, states, times, their questions) and their last messages, because Last messages is on in Settings.".to_owned()
    } else {
        "- I read your sessions' records (names, states, times, their questions), not their messages: Last messages is off in Settings.".to_owned()
    });
    let learning = state
        .storage
        .lock()
        .is_ok_and(|storage| crate::features::learning::enabled(&storage));
    out.push(format!(
        "- I keep only what you tell me to remember{}, on this {here}.",
        if learning {
            " and what I notice from what you do"
        } else {
            ""
        }
    ));
    out.push("- I never keep anything that looks like a password or key.".to_owned());
    out.push("- You can see or forget all of it on What Bot remembers.".to_owned());
}

#[cfg(test)]
mod tests {
    use super::{history_lines, privacy_lines};

    /// No report yet: said so, with when the next can come; privacy says
    /// where the answer runs and that Last messages is read only while on.
    #[test]
    fn no_report_yet_and_where_the_answer_runs_are_said() {
        let (_dir, state) = crate::features::bot::tests::state();
        let mut out = Vec::new();
        history_lines(&state, 1_700_000_000_000, &mut out);
        assert_eq!(out[0], "- I haven't posted a report yet.");
        assert!(out[1].starts_with("- "), "{out:?}");
        let mut out = Vec::new();
        privacy_lines(&state, true, &mut out);
        assert!(out[0].contains("own AI, none of your Claude"), "{out:?}");
        assert!(out[1].contains("never sent anywhere"), "{out:?}");
        assert!(out[2].contains("Last messages"), "{out:?}");
        assert!(
            out[4].contains("never keep anything that looks like a password"),
            "{out:?}"
        );
    }

    /// 0.5.10 (must 67 after midnight): in quiet hours with nothing due,
    /// the next report is the next set time after they end, never their
    /// end ("after quiet hours end (7:00 AM)" when 9:00 AM was next).
    #[test]
    fn in_quiet_hours_the_next_report_is_the_next_set_time_after_them() {
        let (_dir, state) = crate::features::bot::tests::state();
        crate::features::reports::slots::ensure_from_prefs(
            &state,
            &crate::features::schedule::handlers(),
        );
        let now = crate::commands::now_millis();
        let zone = crate::features::schedule::zone::local();
        let hour = jiff::Timestamp::from_millisecond(now)
            .unwrap()
            .to_zoned(zone)
            .hour();
        // Quiet from this hour for two hours, so now is inside them.
        let (from, until) = (hour, (hour + 2) % 24);
        state
            .storage
            .lock()
            .unwrap()
            .app_settings()
            .set("alert_quiet_hours", &format!("{from}-{until}"))
            .unwrap();
        let next = crate::features::reports::next::next(&state, now);
        assert_eq!(next.state, "quiet", "{next:?}");
        let end = next.next_ms.unwrap();
        let set = crate::features::bot::features::next_set_time(&state, end - 1).unwrap();
        let time = |ms: i64| format!("<{ms}>");
        let words = super::next_words(&state, now, &time);
        assert_eq!(
            words,
            format!("The next report can come at <{set}>, if something changes by then.")
        );
        assert!(set >= end, "the set time is after quiet hours: {words}");
    }
}
