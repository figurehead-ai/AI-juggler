#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

use super::*;

/// Sunday 29 November 2026, 3:45 PM in Berlin, on a 48 GB M4 Pro with its
/// CPU at 23 % and 30 GB in use.
pub(crate) fn sunday() -> Environment {
    let local: jiff::Zoned = "2026-11-29T15:45:00[Europe/Berlin]".parse().unwrap();
    Environment {
        clock: ClockEnv {
            now_ms: local.timestamp().as_millisecond(),
            zone: local.time_zone().clone(),
            locale: Some("en_DE".to_owned()),
            region: Some((Some("Germany".to_owned()), "DE".to_owned())),
            zone_country: Some("DE".to_owned()),
            noun: "Mac",
            computer: computer::Facts {
                model: Some("Mac16,7".to_owned()),
                chip: Some("Apple M4 Pro".to_owned()),
                memory_bytes: Some(48 * 1_073_741_824),
                system: Some("macOS 26.1".to_owned()),
            },
            app_version: "0.5.4".to_owned(),
        },
        machine: MachineStatus {
            cpu_pct: Some(23.4),
            memory_used: Some(30 * 1_073_741_824),
            pressure: Some("normal".to_owned()),
            room: Some("Plenty of room".to_owned()),
            disks: vec![DiskStatus {
                name: "Data".to_owned(),
                total_bytes: 994_000_000_000,
                available_bytes: 120_000_000_000,
            }],
            ..MachineStatus::default()
        },
    }
}

fn ok(text: &str) -> bool {
    check(text, &sunday(), "", &Also::default()).is_ok()
}

/// D-160: every fact goes with the request: the date, time, weekday,
/// zone and offset, region, the computer and its live load, the version.
#[test]
fn the_block_carries_now_and_this_computer() {
    let block = sunday().block(BotLang::En);
    for part in [
        "Sunday, 29 November 2026, 3:45 PM",
        "Europe/Berlin, UTC+01:00",
        "Region: Germany (DE)",
        "Mac16,7",
        "Apple M4 Pro chip",
        "48 GB of memory",
        "macOS 26.1",
        "version 0.5.4",
        "CPU 23% of all cores",
        "memory 30.0 GB of 48 GB in use (63%)",
        "memory pressure normal",
        "Disks: Data 120 GB free of 994 GB",
    ] {
        assert!(block.contains(part), "{part} missing from:\n{block}");
    }
    let de = sunday().block(BotLang::De);
    assert!(de.contains("Sonntag, 29 November 2026"), "{de}");
}

/// The guard accepts what the facts hold.
#[test]
fn a_reply_grounded_in_the_facts_passes() {
    for text in [
        "It's 3:45 PM.",
        "It is 3:46 pm on Sunday.",
        "Es ist 15:45 Uhr.",
        "Today is Sunday, 29 November 2026.",
        "Today is Sunday, November 29.",
        "Your Mac has 48 GB of memory.",
        "About 30 GB of memory is in use.",
        "Your Mac is fairly quiet: the CPU is at 23 % and memory pressure is normal.",
        "It runs macOS 26.1 on an Apple M4 Pro.",
        "You're in Germany, on Berlin time (UTC+01:00).",
        "AI Juggler is version 0.5.4.",
        "Your disk has 120 GB free.",
        "3 + 5 is 8.",
        "Hi! I'm Bot.",
        "Tomorrow is Monday.",
    ] {
        assert!(
            ok(text),
            "{text}: {:?}",
            check(text, &sunday(), "", &Also::default())
        );
    }
}

/// … and refuses what it makes up.
#[test]
fn a_made_up_fact_is_refused() {
    for text in [
        "It's 10:15 AM.",
        "It is 4:30 PM.",
        "It's 9 PM.",
        "Today is Monday.",
        "Today is 28 November 2026.",
        "It's December.",
        "Today is Sunday, 29 November 2025.",
        "Your Mac has 16 GB of memory.",
        "The CPU is at 80 %.",
        "It runs macOS 15.2.",
        "It has an M2 chip.",
        "You're on UTC-05:00.",
        "Memory pressure is critical.",
        "AI Juggler is version 0.4.9.",
    ] {
        assert!(!ok(text), "{text} passed");
        assert!(states_a_fact(text), "{text} reads as no fact");
    }
    assert!(!states_a_fact("3 + 5 is 8."));
    assert!(!states_a_fact("Hi! I'm Bot."));
}

/// A number the question says is the user's own, and a time the usage
/// reading worked out may be said too.
#[test]
fn the_question_s_numbers_and_the_also_list_stand() {
    let env = sunday();
    assert!(
        check(
            "20 % of 50 is 10.",
            &env,
            "what is 20% of 50",
            &Also::default()
        )
        .is_ok()
    );
    let also = Also {
        clock: vec![19 * 60],
        weekdays: vec![1],
        dates: vec![(12, 1)],
        percents: vec![100],
        sizes: vec![0.34],
    };
    assert!(check("It resets Tuesday, 1 December at 7:00 PM.", &env, "", &also).is_ok());
    assert!(check("It's at 100 % now.", &env, "", &also).is_ok());
    assert!(check("It's at 100% now.", &env, "", &also).is_ok());
    assert!(check("It resets at 8:00 PM.", &env, "", &also).is_err());
    // J22's follow-up: a size the reads stated, and no other.
    assert!(check("Your backups take 0.34 GB.", &env, "", &also).is_ok());
    assert!(check("Your backups take 9 GB.", &env, "", &also).is_err());
}

/// The summary carries its cause, as This Mac's line does, so "Getting
/// tight" never stands beside "pressure normal" as if about memory.
#[test]
fn the_room_summary_names_its_cause() {
    assert_eq!(
        super::room_line("Getting tight", Some("swap almost full")),
        "Getting tight (swap almost full)"
    );
    assert_eq!(super::room_line("Plenty of room", None), "Plenty of room");
    assert_eq!(
        super::room_line("Plenty of room", Some("")),
        "Plenty of room"
    );
}

/// The final bank, must 37 ("fans are going nuts": This Mac's load ranked,
/// its line empty), and the real install right after launch: before the
/// health monitor's first sample, the Processes page's facts are still
/// read, what was left behind among them.
#[test]
fn the_processes_are_read_before_the_first_health_sample() {
    use crate::features::processes::model::{AppNode, Graph, ProcState, tests_support};
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().to_path_buf());
    let mut left = tests_support::session("claude-code", "snapshot-fix", 0, false);
    left.processes = (0..3)
        .map(|n| {
            tests_support::process(
                900 + n,
                "vitest (worker)",
                ProcState::LeftBehind,
                1_200_000_000,
            )
        })
        .collect();
    state.processes.set_graph_for_test(Graph {
        apps: vec![AppNode {
            key: "a:claude-code".to_owned(),
            name: "Claude Code".to_owned(),
            kind: Some("terminal".to_owned()),
            sessions: vec![left],
            app_id: None,
            pid: None,
            ours: false,
            rollup: crate::features::processes::model::Rollup::default(),
        }],
        ..Graph::default()
    });
    let machine = machine_status(&state);
    assert_eq!(machine.cpu_pct, None, "no health sample yet");
    assert_eq!(
        machine.left_behind,
        [("snapshot-fix".to_owned(), 3, 3_600_000_000)]
    );
    let line = crate::features::bot::ready::load_line(&machine, "x").unwrap();
    assert!(
        line.contains("3 processes of \u{201c}snapshot-fix\u{201d} (3.6 GB)"),
        "{line}"
    );
}

/// AJ-E3888: a month said whole is quoted from a read that has its short
/// form, never another month.
#[test]
fn a_whole_month_is_quoted_from_its_short_form() {
    let read =
        "Work hit its usage limit 7 times on 5 days since 2 Dec; last time yesterday at 3:40 PM";
    assert!(quotes_read(
        "7 times since 2 December, the last yesterday at 3:40 PM.",
        read
    ));
    assert!(!quotes_read("7 times since 2 November.", read));
}
