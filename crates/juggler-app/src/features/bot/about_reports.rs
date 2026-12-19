//! 0.5.7 (class E of the persona bank: "is it working or what?" on Bot
//! reports was answered "I'm not sure if it's working", "what did you say
//! in your last report" with a session's state, and "do you send my stuff
//! anywhere?" / "does talking to you use up my claude" with "I couldn't
//! find anything on that"): two more of `about_bot`'s code-written line
//! sets ([`super::about`]), read-only, each line facts as fields (Bot v3,
//! principle 2), never a sentence for the model to recite:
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

/// Whether reports are working, by code, in one plain sentence with the
/// newest's time and why it didn't post: the control run, must 6 ("is it
/// working or what?" was answered "I'm unsure if it's working", then "the
/// newest hasn't been sent yet… a delay" when the line left the reason
/// out). When the next can come is a line of its own. Never `key=value`
/// (the gate on slices 2-4: fields were copied into answers as they
/// stood).
fn verdict(sent: &[Sent]) -> String {
    let (went, all) = (sent.iter().filter(|s| s.posted).count(), sent.len());
    let Some(newest) = sent.first() else {
        return String::new();
    };
    let state = if went == all {
        "working"
    } else if went == 0 {
        "not going out"
    } else {
        "mostly working"
    };
    let mut line = format!(
        "- Reports are {state}: {went} of the last {all} went out, and the newest ({}) ",
        newest.at
    );
    if newest.posted {
        line.push_str("went out.");
    } else {
        let _ = write!(line, "didn't go out, as {}.", newest.why);
    }
    line
}

#[cfg(test)]
#[test]
fn the_verdict_says_whether_reports_work_and_why() {
    let sent = |posted: bool, at: &str| Sent {
        posted,
        at: at.to_owned(),
        why: why_not(Some("check")),
    };
    assert_eq!(
        verdict(&[sent(false, "1:59 PM today"), sent(true, "9:36 AM today")]),
        "- Reports are mostly working: 1 of the last 2 went out, and the newest (1:59 PM today) didn't go out, as one of its facts didn't match what AI Juggler knows."
    );
    assert_eq!(
        verdict(&[sent(true, "9:36 AM today")]),
        "- Reports are working: 1 of the last 1 went out, and the newest (9:36 AM today) went out."
    );
    assert_eq!(
        verdict(&[sent(false, "9:36 AM today"), sent(false, "7:00 AM today")]),
        "- Reports are not going out: 0 of the last 2 went out, and the newest (9:36 AM today) didn't go out, as one of its facts didn't match what AI Juggler knows."
    );
}

/// The reports' history and the next one, at `now_ms`.
pub fn history_lines(state: &Arc<AppState>, now_ms: i64, out: &mut Vec<String>) {
    let time = |at: i64| super::environment::time_words(at, now_ms);
    let rows = latest(state, now_ms, LAST);
    if rows.is_empty() {
        out.push("- No report has been posted yet.".to_owned());
    } else {
        let sent: Vec<Sent> = rows
            .iter()
            .map(|r| Sent {
                posted: r.state == "posted",
                at: time(r.posted_ms.unwrap_or(r.created_ms)),
                why: why_not(r.refusal.as_deref()),
            })
            .collect();
        out.push(verdict(&sent));
    }
    out.push(format!("- {}.", next_sentence(state, now_ms, &time)));
    // Oldest first, as the day went; one line each (the control run,
    // must 6: "7:21 AM: posted; 11:21 AM: not posted" read back as one
    // report that "didn't go out").
    for r in rows.iter().rev() {
        let at = time(r.posted_ms.unwrap_or(r.created_ms));
        out.push(if r.state == "posted" {
            format!("- The report at {at} went out.")
        } else {
            format!(
                "- The report at {at} didn't go out, as {}.",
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
                "- The last posted report ({}) said: {}",
                time(newest.posted_ms.unwrap_or(newest.created_ms)),
                sentences.join(" ")
            ));
        }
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
/// model needn't guess, in plain sentences: whether the time is one of
/// the set times (with them, and what else posts a report), the report at
/// that time, gone out or not, else that none was and the latest ones.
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
    // back for one she got.
    let went = |r: &ReportRow| {
        if r.state == "posted" {
            "went out".to_owned()
        } else {
            format!(
                "didn't go out ({}), never reached the user",
                why_not(r.refusal.as_deref())
            )
        }
    };
    let mut line = String::from("-");
    if let Some(schedule) = super::features::report_schedule(state) {
        let times: Vec<String> = schedule
            .times
            .iter()
            .map(|(h, m)| super::features::clock(*h, *m))
            .collect();
        let set = schedule.times.iter().any(|t| asked.is(*t));
        let _ = write!(
            line,
            " {said} {} one of the set report times ({}).",
            if set { "is" } else { "isn't" },
            super::cost::joined(&times)
        );
        if !set && let Some(besides) = super::features::besides_set_times_what(state) {
            let _ = write!(line, " A report also comes {besides}.");
        }
    }
    let then: Vec<String> = rows
        .iter()
        .filter(|r| clock_of(written_ms(r)).is_some_and(|at| asked.is(at)))
        .map(|r| format!("{}, {}", time(written_ms(r)), went(r)))
        .collect();
    if then.is_empty() {
        let latest: Vec<String> = rows
            .iter()
            .take(LAST)
            .map(|r| format!("{}, {}", time(written_ms(r)), went(r)))
            .collect();
        let _ = write!(line, " No report was written at {said}.");
        if !latest.is_empty() {
            let _ = write!(line, " The latest: {}.", super::cost::joined(&latest));
        }
    } else {
        let _ = write!(line, " At {said}: {}.", super::cost::joined(&then));
    }
    Some(line)
}

/// When the next report can come, as a plain sentence ("The next report
/// can come at 9:00 AM on 9 Dec, if something changes by then"), never
/// first person.
pub(crate) fn next_sentence(
    state: &Arc<AppState>,
    now_ms: i64,
    time: &dyn Fn(i64) -> String,
) -> String {
    let next = crate::features::reports::next::next(state, now_ms);
    match next.state.as_str() {
        "off" => "No report comes: reports are switched off until they are turned on".to_owned(),
        "battery" => "The next report waits, as the battery is low".to_owned(),
        "away" => format!(
            "The next report comes when the user is back at the {}, covering what they missed",
            juggler_platform::system::computer_noun().0
        ),
        _ => format!(
            "The next report can come {}",
            next_words(state, now_ms, time)
        ),
    }
}

/// When the next report can come, the words after "can come" ("at 9:00
/// AM on 9 Dec, if something changes by then", "after quiet hours end
/// (7:00 AM today)").
fn next_words(state: &Arc<AppState>, now_ms: i64, time: &dyn Fn(i64) -> String) -> String {
    let next = crate::features::reports::next::next(state, now_ms);
    let at = next.next_ms.map(time).unwrap_or_default();
    match (next.state.as_str(), next.waits.as_str()) {
        // 0.5.10 (AJ-E3888, must 67 on the real model after midnight: "The
        // next report comes after quiet hours end (7:00 AM today)" in
        // every report answer, when nothing was due and the next set time
        // was 9:00 AM): quiet hours' end is when one due waits for; with
        // none due, the next set time after it is the next report's, said
        // as any next set time is.
        ("quiet", waits) if !at.is_empty() => {
            let due = state.digests.due_at().is_some();
            let set = next
                .next_ms
                .filter(|_| !due)
                .and_then(|end| super::features::next_set_time(state, end - 1));
            match (set, waits) {
                (Some(set), "slot") => format!("at {}", time(set)),
                (Some(set), _) => format!("at {}, if something changes by then", time(set)),
                (None, _) => format!("after quiet hours end ({at})"),
            }
        }
        (_, "change") if !at.is_empty() => format!("at {at}, if something changes by then"),
        (_, _) if !at.is_empty() => format!("at {at}"),
        // AJ-E3888: no row made yet, the set times the schedule says.
        ("on", _) if let Some(set) = super::features::next_set_time(state, now_ms) => {
            format!("at {}, if something changes by then", time(set))
        }
        _ => "when something breaks or a lot gets done".to_owned(),
    }
}

/// Bot v3 §3.1: the `<now>` block's facts besides the clock, a line
/// each: quiet hours (and whether now is inside them) and the next
/// report, as [`next_words`] says it.
#[must_use]
pub fn now_facts(state: &Arc<AppState>, now_ms: i64) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(n) = crate::settings_policy::notification_prefs_get_impl(state)
        && n.quiet_start != n.quiet_end
    {
        let clock = |h: u32| super::features::clock(u8::try_from(h).unwrap_or(0), 0);
        let inside = if crate::features::reports::next::next(state, now_ms).state == "quiet" {
            ", and now is inside them"
        } else {
            ""
        };
        out.push(format!(
            "Quiet hours are {} to {}{inside}.",
            clock(n.quiet_start),
            clock(n.quiet_end)
        ));
    }
    let time = |at: i64| super::environment::time_words(at, now_ms);
    out.push(format!("{}.", next_sentence(state, now_ms, &time)));
    out
}

/// Where this answer runs, and what Bot reads, keeps and sends, one
/// short plain sentence each (D-184, sam 21 in every bank3 variant: from
/// one long clause chain Apple's model took only "uses none of your …
/// plans" and dropped that Bot runs on this Mac's own AI).
pub fn privacy_lines(state: &Arc<AppState>, on_device: bool, out: &mut Vec<String>) {
    // The vendor's noun for this computer ("Mac" on macOS; D-52's seam).
    let here = juggler_platform::system::computer_noun().0;
    if on_device {
        out.push(format!(
            "- Bot runs on this {here}'s own AI and uses none of the user's Claude, ChatGPT or other plans."
        ));
        out.push("- Nothing the user asks or Bot reads is sent anywhere.".to_owned());
    } else {
        out.push(format!(
            "- Bot runs on the AI service set in Settings, not on this {here}."
        ));
        out.push(
            "- What Bot reads to answer is sent to that service and counts toward its plan or bill."
                .to_owned(),
        );
    }
    let last_messages = crate::features::conversations::last_messages::enabled(state);
    out.push(if last_messages {
        "- Bot reads sessions' records (names, states, times, their questions) and their last messages, as Last messages is on in Settings.".to_owned()
    } else {
        "- Bot reads sessions' records (names, states, times, their questions), not their messages, as Last messages is off in Settings.".to_owned()
    });
    let learning = state
        .storage
        .lock()
        .is_ok_and(|storage| crate::features::learning::enabled(&storage));
    out.push(format!(
        "- Bot keeps only what the user tells it to remember{}, on this {here}.",
        if learning {
            " and what it notices from what they do"
        } else {
            ""
        }
    ));
    out.push("- Nothing that looks like a password or key is ever kept.".to_owned());
    out.push("- All of it can be seen or forgotten on What Bot remembers.".to_owned());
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
        assert_eq!(out[0], "- No report has been posted yet.");
        assert!(out[1].starts_with("- The next report "), "{out:?}");
        let mut out = Vec::new();
        privacy_lines(&state, true, &mut out);
        assert!(
            out[0].contains("own AI and uses none of the user's Claude"),
            "{out:?}"
        );
        assert!(out[1].starts_with("- Nothing the user asks"), "{out:?}");
        assert!(out[2].contains("Last messages is"), "{out:?}");
        assert!(
            out[4].contains("Nothing that looks like a password"),
            "{out:?}"
        );
        // Plain sentences, never first person and never a field.
        for line in &out {
            assert!(!line.contains(" I ") && !line.contains(" me "), "{line}");
            assert!(
                !crate::features::bot::features::is_field(line.trim_start_matches("- ")),
                "{line}"
            );
            assert!(line.ends_with('.'), "{line}");
        }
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
        assert_eq!(words, format!("at <{set}>, if something changes by then"));
        assert!(set >= end, "the set time is after quiet hours: {words}");
    }
}
