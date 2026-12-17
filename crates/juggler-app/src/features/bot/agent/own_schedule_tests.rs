//! 0.5.10 (AJ-E3888, must 68 and 69 on Apple's model, run 6): what Bot
//! says of its own reports, each false reply refused and each answer the
//! key asks for kept.

use super::{contradicts, denies_change, misstates_written, said_times};
use crate::features::ai::tools::reads::{ReportSchedule, WrittenReport};

/// Rosa's day in run 6: a report at 12:52 PM that went out, one at
/// 4:53 PM that didn't; none at 7:40.
fn rosas() -> Vec<WrittenReport> {
    vec![
        WrittenReport {
            at: (16, 53),
            went_out: false,
        },
        WrittenReport {
            at: (12, 52),
            went_out: true,
        },
    ]
}

#[test]
fn a_report_said_gone_out_or_held_is_held_to_bots_records() {
    let written = rosas();
    // Run 6's reply to "why did I get a report at 7:40", sentence by
    // sentence: a cause made from a report that didn't go out, and that
    // one said as posted.
    assert!(misstates_written(
        "You got a report at 7:40 PM because one of your progress notes didn\u{2019}t match what AI Juggler knows, preventing the report from going out.",
        &written
    ));
    assert!(misstates_written(
        "The report was posted at 4:53 PM today, and it didn\u{2019}t include a fact that aligns with the system\u{2019}s expectations.",
        &written
    ));
    assert!(misstates_written(
        "Mein Bericht um 12:52 ging nicht raus.",
        &written
    ));
    assert!(misstates_written(
        "Your report at 4:53 PM went out.",
        &written
    ));
    // The key's answer, and Bot's own lines said back: kept.
    for kept in [
        "7:40 isn't one of your set times (9:00 AM, 1:00 PM and 6:00 PM).",
        "There's no report at 7:40 in your records; a report also comes when something important happens or enough progress adds up, which is the likely reason.",
        "I didn't post a report at 7:40.",
        "You got a report at 7:40, so it most likely came because something important happened.",
        "My reports are mostly working: 1 of my last 2 went out; the newest (4:53 PM today) didn't go out: one of its facts didn't match what AI Juggler knows.",
        "My report at 12:52 PM today went out.",
        "My report at 4:53 PM today didn't go out: one of its facts didn't match what AI Juggler knows.",
        "The next report can come at 9:00 AM on 15 Dec, if something changes by then.",
        "You asked about 7:40: none of my reports was written at 7:40 (my latest: 4:53 PM today, which didn't go out, so it never reached you; 12:52 PM today, which went out).",
        "Mein Bericht um 16:53 ging nicht raus, weil ein Fakt nicht stimmte.",
        "Your 4:53 PM session didn't go out.",
    ] {
        assert!(!misstates_written(kept, &written), "{kept}");
    }
}

#[test]
fn a_time_said_as_not_a_set_time_is_none_of_them() {
    let every_day = ReportSchedule {
        times: vec![(9, 0), (13, 0), (18, 0)],
        every_day: true,
        written: Vec::new(),
    };
    for kept in [
        "I post 3 reports a day, at 9:00 AM, 1:00 PM and 6:00 PM, so 7:40 isn't one of them.",
        "I post 3 a day, at 9:00 AM, 1:00 PM and 6:00 PM, not at 7:40 AM.",
        "I post 3 reports a day, at 9:00 AM, 1:00 PM and 6:00 PM, every day; tell me \u{201c}a report at 8 on weekdays\u{201d} to change them.",
    ] {
        assert!(!contradicts(kept, &every_day), "{kept}");
    }
    assert!(contradicts(
        "I post 3 reports a day, at 7:40 AM, 1:00 PM and 6:00 PM.",
        &every_day
    ));
    // "7:40" is 7:40 in the morning or the evening; with PM, the evening.
    let said = said_times("why did I get a report at 7:40");
    assert_eq!(said.len(), 1);
    assert!(said[0].is((7, 40)) && said[0].is((19, 40)));
    let evening = said_times("at 7:40 PM");
    assert!(evening[0].is((19, 40)) && !evening[0].is((7, 40)));
}

/// 0.5.10 (must 69 on Apple's model after midnight): a time called a set
/// or scheduled one is one of the schedule's, unless said as not one.
#[test]
fn a_time_called_a_set_time_is_one_of_them() {
    let every_day = ReportSchedule {
        times: vec![(9, 0), (13, 0), (18, 0)],
        every_day: true,
        written: Vec::new(),
    };
    for refused in [
        "You got a report at 7:40 because one of your scheduled reports went out at 12:43 AM today, which is a set time.",
        "Your report at 12:43 AM was one of your set times.",
        "Der Bericht um 7:40 kam zu einer deiner festen Zeiten.",
        // Run 8, the Reports page: the set word nine words on.
        "You got a report at 7:40 because it was posted at one of your set times\u{2014}9:00 AM, 1:00 PM, or 6:00 PM\u{2014}even though it wasn\u{2019}t during quiet hours (10:00 PM to 7:00 AM).",
    ] {
        assert!(contradicts(refused, &every_day), "{refused}");
    }
    for kept in [
        "7:40 isn't one of my set times (9:00 AM, 1:00 PM and 6:00 PM).",
        "The next report can come at 9:00 AM, one of my set times, if something changes by then.",
        "The report at 7:40 came outside the set times, because something important happened.",
        "Quiet hours end at 7:00 AM; the next report can come at 9:00 AM, if something changes by then.",
        "My report at 12:43 AM today went out.",
        "You got a report at 7:40 because something important happened, not at one of your set times.",
        "A report at 7:40 comes besides the set times, when a session fails.",
        "Your scheduled reports come at 9:00 AM, 1:00 PM and 6:00 PM, and the one at 12:43 AM came because a session failed.",
    ] {
        assert!(!contradicts(kept, &every_day), "{kept}");
    }
}

#[test]
fn saying_bot_cant_change_its_reports_is_bounded_or_false() {
    // Run 6's reply to "can you report less often".
    assert!(denies_change(&[
        "I can't directly control how often Bot reports, but I can help you set a limit.",
        "The next report can come at 9:00 AM on 15 Dec, if something changes by then.",
        "Would you like me to draft a reminder to stop weekend reports?",
    ]));
    assert!(denies_change(&[
        "Ich kann nicht ändern, wie oft ich Berichte schreibe."
    ]));
    // The re-run on the fix (Apple, Bot screen): a how beside the "can't"
    // doesn't make it true.
    assert!(denies_change(&[
        "I can't directly control how often reports are generated, but I can help you adjust the behavior.",
        "You can set the report frequency by modifying the scheduled times in Settings \u{203a} Advanced \u{203a} Scheduled work, or by requesting a change.",
    ]));
    assert!(denies_change(&[
        "Ich kann nicht direkt steuern, wie oft Berichte kommen.",
        "Sag mir, welche Zeiten du willst.",
    ]));
    // The key's answer, and honest ones that say how: kept.
    for kept in [
        &[
            "Yes: I post reports at 9:00 AM, 1:00 PM and 6:00 PM.",
            "Tell me which to drop, for example \u{201c}only at 6 PM\u{201d}, and I'll show a card; nothing changes until you press Save.",
            "A time with nothing new posts nothing.",
        ][..],
        &[
            "I can't change my report times myself.",
            "Tell me the times you want and I'll show a card to save.",
        ][..],
        &["Ich kann die Zeiten meiner Berichte nicht ohne dich ändern."][..],
        &["I can't change how often I report until you press Save on the card."][..],
        &[
            "You can change my report times by telling me; they're in Settings \u{203a} Advanced \u{203a} Scheduled work.",
        ][..],
        &["I can't read that report's words, but it went out."][..],
    ] {
        assert!(!denies_change(kept), "{kept:?}");
    }
}
