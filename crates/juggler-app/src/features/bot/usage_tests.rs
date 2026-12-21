#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

use super::*;
use crate::features::bot::dto::BotRowKind;
use crate::features::bot::environment::tests::sunday;
use crate::features::bot::world::empty_row;

const HOUR: i64 = 3_600_000;

/// Generic fixture Accounts: "work" out on its weekly window (its
/// five-hour window has room), "team-a" near, "personal" with the most
/// room, "spare" never measured.
fn accounts(env: &Environment) -> Vec<BotRowInfo> {
    let account = |title: &str, windows: Vec<BotWindow>| BotRowInfo {
        windows,
        ..empty_row(BotRowKind::Account, title.to_owned(), title.to_owned())
    };
    vec![
        account(
            "work",
            vec![
                BotWindow {
                    window: "five_hour",
                    used_percent: 20,
                    resets_at_ms: Some(env.clock.now_ms + 2 * HOUR),
                },
                BotWindow {
                    window: "weekly",
                    used_percent: 100,
                    // Tuesday 1 December, 7:00 PM in Berlin.
                    resets_at_ms: Some(env.clock.now_ms + 51 * HOUR + 15 * 60_000),
                },
            ],
        ),
        account(
            "team-a",
            vec![BotWindow {
                window: "five_hour",
                used_percent: 85,
                resets_at_ms: Some(env.clock.now_ms + HOUR + 15 * 60_000),
            }],
        ),
        account(
            "personal",
            vec![BotWindow {
                window: "weekly",
                used_percent: 12,
                resets_at_ms: Some(env.clock.now_ms + 5 * 24 * HOUR),
            }],
        ),
        account("spare", Vec::new()),
    ]
}

fn said(verdict: &Verdict) -> Vec<&str> {
    verdict.sentences.iter().map(|(s, _)| s.as_str()).collect()
}

/// AJ-E3829: out of usage, near the limit, the most room and when a window
/// resets are read by code from the Account rows: a weekly window at its
/// limit counts while the five-hour one has room.
#[test]
fn usage_is_read_from_every_window() {
    let env = sunday();
    let rows = accounts(&env);
    let out = account_usage(Usage::Out, BotLang::En, &rows, &env.clock);
    assert_eq!(
        said(&out),
        [
            "\u{201c}work\u{201d} is out of usage: 0% of its weekly window is left, 100% used, and it resets on Tuesday at 7:00 PM."
        ]
    );
    assert_eq!(out.rows.len(), 1);
    let near = account_usage(Usage::Near, BotLang::En, &rows, &env.clock);
    assert_eq!(
        near.rows
            .iter()
            .map(|r| r.title.as_str())
            .collect::<Vec<_>>(),
        ["work", "team-a"]
    );
    assert!(
        said(&near)[1].starts_with("\u{201c}team-a\u{201d} is near its limit: 15% of its five-hour window is left, 85% used"),
        "{:?}",
        said(&near)
    );
    assert!(
        said(&near)[1].contains("today at 5:00 PM"),
        "{:?}",
        said(&near)
    );
    let most = account_usage(Usage::MostRoom, BotLang::En, &rows, &env.clock);
    assert_eq!(
        said(&most),
        [
            "\u{201c}personal\u{201d} has the most room: 88% of its weekly window is left, 12% used, and it resets on Friday at 3:45 PM."
        ]
    );
    let weekly = account_usage(
        Usage::Resets(Some("weekly")),
        BotLang::En,
        &rows,
        &env.clock,
    );
    assert_eq!(
        weekly
            .rows
            .iter()
            .map(|r| r.title.as_str())
            .collect::<Vec<_>>(),
        ["work", "personal", "team-a"]
    );
    // J22's second read: an Account without the window asked says so.
    assert!(
        said(&weekly).contains(&"\u{201c}team-a\u{201d} has no weekly window tracked."),
        "{:?}",
        said(&weekly)
    );
    let five = account_usage(
        Usage::Resets(Some("five_hour")),
        BotLang::En,
        &rows,
        &env.clock,
    );
    assert_eq!(
        five.rows
            .iter()
            .map(|r| r.title.as_str())
            .collect::<Vec<_>>(),
        ["team-a", "work", "personal"]
    );
    assert!(said(&five).contains(&"\u{201c}personal\u{201d} has no five-hour window tracked."));
}

#[test]
fn none_out_says_so_and_names_the_fullest() {
    let env = sunday();
    let rows: Vec<BotRowInfo> = accounts(&env).into_iter().skip(1).collect();
    let out = account_usage(Usage::Out, BotLang::En, &rows, &env.clock);
    assert_eq!(said(&out)[0], "No Account is out of usage right now.");
    assert!(out.sentences[0].1.is_empty());
    assert_eq!(out.rows[0].title, "team-a");
    let none = account_usage(Usage::Out, BotLang::En, &[], &env.clock);
    assert_eq!(
        said(&none),
        ["AI Juggler has no usage reading for any Account yet."]
    );
}

fn part(text: &str, cites: &[u32]) -> BotWrittenPart {
    BotWrittenPart {
        text: text.to_owned(),
        cites: cites.to_vec(),
    }
}

/// The model says what code found, in its own short words; a made-up
/// share, time, Account or claim is refused.
#[test]
fn only_what_code_found_is_shown() {
    let env = sunday();
    let rows = accounts(&env);
    let out = account_usage(Usage::Out, BotLang::En, &rows, &env.clock);
    for good in [
        out.sentences[0].0.as_str(),
        "\u{201c}work\u{201d} is out of usage.",
        "\u{201c}work\u{201d} is out of usage; its weekly window resets on Tuesday at 7:00 PM.",
        "Your \u{201c}work\u{201d} account has used 100 % of its weekly window.",
        // The note's closing quote echoed after the end is taken off, and
        // a mark naming a row the draft didn't list is a cite.
        "\u{201c}work\u{201d} is out of usage.\u{201d}.",
        "\u{201c}work\u{201d} is out of usage.\u{201d}, ",
        "\u{201c}work\u{201d} is out of usage. (record 1)",
    ] {
        let checked = check(
            &[part(good, &[])],
            &out,
            &env,
            "which accounts are out of usage",
        );
        assert!(checked.is_ok(), "{good}: {checked:?}");
        assert_eq!(checked.unwrap()[0].cites, [1], "a named row is cited");
    }
    for bad in [
        "\u{201c}work\u{201d} is out of usage: 90 % of its weekly window is used.",
        "\u{201c}work\u{201d} resets on Tuesday at 8:00 PM.",
        "\u{201c}work\u{201d} resets on Wednesday at 7:00 PM.",
        "\u{201c}team-a\u{201d} is out of usage.",
        "\u{201c}work\u{201d} is not out of usage.",
        "\u{201c}work\u{201d} has the most room.",
        "All your accounts are out of usage.",
        // 0.5.5's round: a stray quote inside is never shown.
        "\u{201c}work\u{201d} is \u{201d}out of usage.",
    ] {
        assert!(
            check(
                &[part(bad, &[1])],
                &out,
                &env,
                "which accounts are out of usage"
            )
            .is_err(),
            "{bad} passed"
        );
    }
    let near = account_usage(Usage::Near, BotLang::En, &rows, &env.clock);
    assert!(
        check(
            &[part("\u{201c}team-a\u{201d} is near its limit.", &[2])],
            &near,
            &env,
            ""
        )
        .is_ok()
    );
    assert!(
        check(
            &[part("\u{201c}team-a\u{201d} is out of usage.", &[2])],
            &near,
            &env,
            ""
        )
        .is_err()
    );
    assert!(
        check(
            &[part(
                "\u{201c}work\u{201d} and \u{201c}team-a\u{201d} are near their limit.",
                &[1, 2]
            )],
            &near,
            &env,
            ""
        )
        .is_err(),
        "work is out, not near"
    );
    let none = account_usage(Usage::Out, BotLang::En, &rows[1..], &env.clock);
    assert!(
        check(
            &[part("No Account is out of usage right now.", &[])],
            &none,
            &env,
            ""
        )
        .is_ok()
    );
    assert!(
        check(
            &[part("No Account is near its limit right now.", &[])],
            &none,
            &env,
            ""
        )
        .is_err()
    );
}

/// Generic fixture Accounts with the usage pipeline's own readings in
/// `state`'s store: "work" at 100 % of its weekly window (its five-hour
/// window at 20 %), "team-a" at 85 % of its five-hour window, "personal"
/// at 12 % of its weekly window. Each reading is a Measured sample after
/// a few calls, as the vendor's meter gives one.
pub(crate) fn seed_usage(state: &std::sync::Arc<crate::state::AppState>, root: &std::path::Path) {
    use juggler_core::quota::{QuotaSample, UsageEvent, WindowKind};
    let now = crate::commands::now_millis();
    let storage = state.storage.lock().unwrap();
    for (id, label, samples) in [
        (
            "acc-work",
            "work",
            vec![
                (WindowKind::FiveHour, 20.0, now + 2 * HOUR),
                (
                    WindowKind::Weekly { anchor_ms: None },
                    100.0,
                    now + 50 * HOUR,
                ),
            ],
        ),
        (
            "acc-team-a",
            "team-a",
            vec![(WindowKind::FiveHour, 85.0, now + HOUR)],
        ),
        (
            "acc-personal",
            "personal",
            vec![(
                WindowKind::Weekly { anchor_ms: None },
                12.0,
                now + 120 * HOUR,
            )],
        ),
    ] {
        let mut account = crate::test_support::account(id, "claude-code", label, root.join(id));
        account.plan = Some(juggler_core::model::PlanTier::new("max"));
        storage.accounts().insert(&account).unwrap();
        let events: Vec<UsageEvent> = (0..3)
            .map(|back| UsageEvent {
                account: id.into(),
                session: None,
                ts: now - i64::from(back) * 60_000,
                model: Some("claude-opus-4".into()),
                tokens: juggler_core::model::TokenCounts {
                    input: 1_000,
                    ..juggler_core::model::TokenCounts::default()
                },
                credits: None,
                usd_est: None,
                source: juggler_core::quota::UsageSource::Transcript,
                confidence: juggler_core::model::Confidence::Measured,
                detail: juggler_core::quota::UsageDetail::default(),
                msg_uuid: Some(format!("{id}-{back}")),
            })
            .collect();
        storage.usage().insert_events(&events).unwrap();
        for (window, used, resets) in samples {
            storage
                .usage()
                .insert_sample(
                    id,
                    window,
                    &QuotaSample {
                        ts: now - 60_000,
                        used_pct: used,
                        resets_at: Some(resets),
                        confidence: juggler_core::model::Confidence::Measured,
                        held_until: None,
                    },
                )
                .unwrap();
        }
    }
}

/// The Account rows Bot reads carry every tracked window from the usage
/// pipeline: "work"'s weekly window at its limit is there beside its
/// five-hour one.
#[test]
fn the_account_rows_carry_every_window() {
    let (dir, state) = crate::features::bot::tests::state();
    seed_usage(&state, dir.path());
    let world = crate::features::bot::world::gather(&state).unwrap();
    let work = world.accounts.iter().find(|r| r.title == "work").unwrap();
    let windows: Vec<(&str, u32)> = work
        .windows
        .iter()
        .map(|w| (w.window, w.used_percent))
        .collect();
    assert_eq!(windows, [("five_hour", 20), ("weekly", 100)]);
}

/// D-160: a key pasted into a prompt that became a session's title never
/// reaches an engine; the names that identify the user's things do.
#[test]
fn a_secret_in_a_name_is_masked_and_a_name_is_kept() {
    let key = "sk-ant-api03-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
    let mut removed = Vec::new();
    let (name, _) =
        crate::features::bot::world::guarded_into(&format!("deploy with {key}"), &mut removed);
    assert!(!name.contains(key), "{name}");
    assert!(name.starts_with("deploy with"), "{name}");
    let (name, hidden) = crate::features::bot::world::guarded_into("team-a billing", &mut removed);
    assert_eq!((name.as_str(), hidden), ("team-a billing", false));
}

/// The real Apple model wrote its cite into the sentence ("… (record
/// 1)"): that is its cite, never words it says.
#[test]
fn a_cite_written_into_the_sentence_is_its_cite() {
    let env = sunday();
    let rows = accounts(&env);
    let most = account_usage(Usage::MostRoom, BotLang::En, &rows, &env.clock);
    let text = format!("{} (record 1)", most.sentences[0].0);
    let checked = check(
        &[part(&text, &[1])],
        &most,
        &env,
        "which account has the most room",
    );
    assert!(checked.is_ok(), "{checked:?}");
    assert!(!checked.unwrap()[0].text.contains("record"));
}

/// 0.5.7 (the coordinator's control run, on-device step 1: one named
/// Account's usage was read as every Account's, and the answer credited
/// another): `records` usage with an Account's handle reads that Account
/// alone, what is left and what is used; blank, each, fullest first.
#[test]
fn one_account_s_usage_is_read_alone() {
    use crate::features::bot::tools::facts::{Ask, UsageArgs};
    use crate::features::bot::tools::fixed::usage_args;
    let args = usage_args(&serde_json::json!({"action": "usage", "kind": "accounts", "ref": "r2"}))
        .unwrap();
    let args: UsageArgs = serde_json::from_value(args).unwrap();
    assert_eq!((args.account.as_str(), args.ask), ("r2", Ask::Left));
    let env = sunday();
    let rows = accounts(&env);
    let one: Vec<BotRowInfo> = rows
        .iter()
        .filter(|r| r.title == "team-a")
        .cloned()
        .collect();
    let out = account_usage(args.ask.usage(), BotLang::En, &one, &env.clock);
    assert_eq!(out.rows.len(), 1);
    assert!(
        said(&out)[0].starts_with(
            "\u{201c}team-a\u{201d} is near its limit: 15% of its five-hour window is left, 85% used"
        ),
        "{:?}",
        said(&out)
    );
    let each = account_usage(Usage::Left, BotLang::En, &rows, &env.clock);
    assert_eq!(
        each.rows
            .iter()
            .map(|r| r.title.as_str())
            .collect::<Vec<_>>(),
        ["work", "team-a", "personal"]
    );
}

/// 0.5.11 (the 0.5.90 gate, must 10): the room line's tally counts the
/// verdict's own marks, each status once, those with none left out.
#[test]
fn the_room_tally_counts_each_status() {
    let env = sunday();
    let rows = accounts(&env);
    let out = room(BotLang::En, &rows, &env.clock);
    let tally = out.tally().unwrap_or_default();
    let said = said(&out).join(" ");
    for (status, word) in [
        ("has the most room", "with room"),
        ("near its limit", "near its limit"),
        ("out of usage", "out of usage"),
    ] {
        assert_eq!(
            said.contains(status),
            tally.contains(word),
            "{tally} / {said}"
        );
    }
    assert!(tally.starts_with("1 with room"), "{tally}");
    assert_eq!(super::Verdict::default().tally(), None);
}

/// AJ-E3874 (the maintainer's "most usage left" on a reading 12 hours
/// old): the room claim carries the reading's age, and the model may say
/// it; a fresh reading says none.
#[test]
fn an_old_reading_s_age_goes_with_its_claim() {
    let env = sunday();
    let mut rows = accounts(&env);
    rows[2].used_note = Some("as of 12 hours ago".to_owned());
    let out = room(BotLang::En, &rows, &env.clock);
    let most = said(&out)[0];
    assert!(
        most.starts_with("\u{201c}personal\u{201d} has the most room (as of 12 hours ago): 88%"),
        "{most}"
    );
    assert!(
        !said(&out)[1].contains("ago"),
        "a fresh reading: {}",
        said(&out)[1]
    );
    for good in [
        most,
        "\u{201c}personal\u{201d} has the most room, as of 12 hours ago.",
    ] {
        let checked = check(
            &[part(good, &[])],
            &out,
            &env,
            "which account has the most usage left",
        );
        assert!(checked.is_ok(), "{good}: {checked:?}");
    }
    let checked = check(
        &[part(
            "\u{201c}personal\u{201d} has the most room, as of 47 hours ago.",
            &[],
        )],
        &out,
        &env,
        "which account has the most usage left",
    );
    assert!(checked.is_err(), "a made-up age");
    let de = room(BotLang::De, &rows, &env.clock);
    assert!(
        said(&de)[0].contains("(laut einer älteren Messung)"),
        "{}",
        said(&de)[0]
    );
}
