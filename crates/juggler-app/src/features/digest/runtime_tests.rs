//! A digest end to end: made from the window's observations and the
//! session rows, kept on the store, read back as the feed's digest item,
//! and its calm news told as one notification; seven finishes with the
//! digest on are that one notification; the switch off makes none.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use juggler_core::storage::memory::Writers;

use super::*;
use crate::features::feed::dto::FeedFiltersInfo;
use crate::features::feed::page::{self, Read};
use crate::features::notifications::batch::BATCH_MS;
use crate::features::notifications::{Outgoing, prefs, session_status, show_due_at};
use crate::features::observe::EndKind;
use crate::paging::PageRequest;

fn finished(at: i64) -> Vec<(i64, Observed)> {
    vec![
        (
            at,
            Observed::StateEntered {
                state: SessionState::Finished,
            },
        ),
        (
            at,
            Observed::Ended {
                how: EndKind::Clean,
            },
        ),
    ]
}

fn window(events: &BTreeMap<String, Vec<(i64, Observed)>>, end: i64) -> Due {
    Due {
        start_ms: end - 30 * 60_000,
        end_ms: end,
        agents: events.keys().cloned().collect(),
        trigger: super::super::scheduler::Trigger::Scheduled,
        important: Vec::new(),
        long: false,
    }
}

fn digests_in_feed(
    state: &AppState,
    filters: &FeedFiltersInfo,
) -> Vec<super::super::rollup::DigestInfo> {
    let storage = state.storage.lock().unwrap();
    page::page(&storage, &PageRequest::first(30), filters, Read::default())
        .unwrap()
        .items
        .into_iter()
        .filter(|item| item.kind == "agent_digest")
        .filter_map(|item| item.digest)
        .collect()
}

#[test]
fn a_digest_is_kept_and_shown_in_the_feed_needs_first_every_agent_counted() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::seven_sessions(dir.path());
    // Named as the rail names them (G21: never "web (1)" by folder).
    crate::test_support::name_seven(&state);
    let writers = Writers::for_tests();
    let now = crate::commands::now_millis();
    let mut events = BTreeMap::new();
    events.insert(
        "s2".to_owned(),
        vec![(
            now - 60_000,
            Observed::StateEntered {
                state: SessionState::Failed,
            },
        )],
    );
    events.insert(
        "s1".to_owned(),
        vec![(
            now - 50_000,
            Observed::StateEntered {
                state: SessionState::AsksYou,
            },
        )],
    );
    events.insert("s3".to_owned(), finished(now - 40_000));
    assert!(make_with(
        &state,
        &writers.digest,
        &window(&events, now),
        events
    ));
    let shown = digests_in_feed(&state, &FeedFiltersInfo::default());
    assert_eq!(shown.len(), 1, "one digest item");
    let digest = &shown[0];
    let order: Vec<(&str, &str)> = digest
        .lines
        .iter()
        .map(|l| (l.name.as_str(), l.state.as_str()))
        .collect();
    assert_eq!(
        order,
        [("web", "failed"), ("api", "asks"), ("docs", "finished")]
    );
    assert_eq!(digest.quiet, 4, "the four open sessions with nothing new");
    assert!(!digest.ai, "the rollup wrote it (no engine in this test)");
    // A digest is about every agent: a filter leaves it out.
    let needs = FeedFiltersInfo {
        category: Some("needs".into()),
        ..FeedFiltersInfo::default()
    };
    assert!(digests_in_feed(&state, &needs).is_empty());
    // Its log event says the rollup wrote it, and why.
    let made: i64 = state
        .storage
        .lock()
        .unwrap()
        .raw_conn()
        .query_row(
            "SELECT count(*) FROM ai_log WHERE stream = 'digest' AND verb = 'made'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(made, 1);
}

#[test]
fn seven_finishes_with_the_digest_on_are_one_notification() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::seven_sessions(dir.path());
    let writers = Writers::for_tests();
    prefs::notifications_set_impl(
        &state,
        prefs::SystemNotificationsInfo {
            finished: true,
            digest: true,
            ..Default::default()
        },
    )
    .unwrap();
    let base = crate::commands::now_millis();
    state.notifier.local_hour_seen(Some(12), base);
    for i in 1..=7 {
        session_status(&state, &format!("s{i}"), "finished");
    }
    let list = Arc::new(Mutex::new(Vec::<Outgoing>::new()));
    let into = Arc::clone(&list);
    state
        .notifier
        .set_sink(Box::new(move |out| into.lock().unwrap().push(out.clone())));
    show_due_at(&state, base);
    assert!(
        list.lock().unwrap().is_empty(),
        "the finishes wait for the digest"
    );
    let events: BTreeMap<String, Vec<(i64, Observed)>> =
        (1..=7).map(|i| (format!("s{i}"), finished(base))).collect();
    assert!(make_with(
        &state,
        &writers.digest,
        &window(&events, base),
        events
    ));
    show_due_at(&state, crate::commands::now_millis() + BATCH_MS + 1_000);
    let sent = list.lock().unwrap().clone();
    assert_eq!(sent.len(), 1, "one notification, not seven: {sent:?}");
    assert_eq!(sent[0].title, "Digest · 7 agents");
    assert_eq!(sent[0].body, "7 agents finished");
}

#[test]
fn the_switch_off_makes_no_digest() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::seven_sessions(dir.path());
    let writers = Writers::for_tests();
    state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set(ON_KEY, "false")
        .unwrap();
    let now = crate::commands::now_millis();
    let mut events = BTreeMap::new();
    events.insert("s1".to_owned(), finished(now));
    assert!(!make_with(
        &state,
        &writers.digest,
        &window(&events, now),
        events
    ));
    assert!(digests_in_feed(&state, &FeedFiltersInfo::default()).is_empty());
}

#[test]
fn nothing_heard_nothing_scheduled_and_a_heard_burst_is_one_due_digest() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::seven_sessions(dir.path());
    // No quiet hours: a due time held to their end would make the test
    // depend on the hour it runs (it failed after 10 PM, 2026-12-03).
    state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set("alert_quiet_hours", "0-0")
        .unwrap();
    assert_eq!(state.digests.due_at(), None, "quiet: no timer");
    let now = crate::commands::now_millis();
    let obs = |session: &str| Observation {
        at_ms: now,
        subject: crate::features::observe::Subject {
            session: Some(session.into()),
            ..Default::default()
        },
        event: Observed::Ended {
            how: EndKind::Error,
        },
        replayed: false,
    };
    heard(&state, &[obs("s1"), obs("s2"), obs("s3")]);
    assert_eq!(
        state.digests.due_at(),
        Some(now + super::super::scheduler::NOTABLE_DELAY_MS),
        "three error endings: one report a minute later"
    );
    // Replayed observations are the watches' alone.
    let dir2 = tempfile::tempdir().unwrap();
    let other = crate::test_support::seven_sessions(dir2.path());
    let mut replayed = obs("s1");
    replayed.replayed = true;
    heard(&other, &[replayed]);
    assert_eq!(other.digests.due_at(), None);
}

#[test]
fn the_digest_has_no_clock_of_its_own_its_due_time_is_the_schedulers() {
    // AJ-E2027 (ADR-0039 §11.4): what was the digest thread's sleep is a
    // transient `At` on the one scheduler; the same due time, the same
    // digest when it fires, and nothing before.
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::seven_sessions(dir.path());
    // No quiet hours (as 3f17f31d8 did for its siblings): after 10 PM the
    // next due time is quiet hours' end, so it failed by the hour it ran.
    state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set("alert_quiet_hours", "0-0")
        .unwrap();
    let now = crate::commands::now_millis();
    let obs = Observation {
        at_ms: now,
        subject: crate::features::observe::Subject {
            session: Some("s1".into()),
            ..Default::default()
        },
        event: Observed::Ended {
            how: EndKind::Error,
        },
        replayed: false,
    };
    heard(&state, &[obs]);
    let due = state.digests.due_at().unwrap();
    assert_eq!(
        state.schedules.transient_due(super::TRANSIENT),
        Some(due),
        "published to the scheduler"
    );
    super::due_now_at(&state, due - 1);
    assert_eq!(state.digests.made(), 0, "not before its time");
    assert_eq!(state.schedules.transient_due(super::TRANSIENT), Some(due));
    super::due_now_at(&state, due);
    assert_eq!(state.digests.due_at(), None, "taken: nothing changed since");
    assert_eq!(state.schedules.transient_due(super::TRANSIENT), None);
}

/// D-175 tests: a state whose sessions are all in the user's own apps
/// (as the maintainer works), no quiet hours, and one observation's maker.
fn own_apps(dir: &std::path::Path) -> (Arc<AppState>, impl Fn(&str, Observed) -> Observation) {
    own_apps_seen(dir, None)
}

/// [`own_apps`] with a report seen `seen_ago` ms before its clock, kept
/// before anything goes on the bus: its live look wakes the watches'
/// thread, whose first hearing resumes the window on its own, so a report
/// seen after that is one the resume never read.
fn own_apps_seen(
    dir: &std::path::Path,
    seen_ago: Option<i64>,
) -> (Arc<AppState>, impl Fn(&str, Observed) -> Observation) {
    use crate::features::conversations::scan::State;
    let state = crate::test_support::bare_state(dir.join("data"));
    state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set("alert_quiet_hours", "0-0")
        .unwrap();
    let docs = dir.join("docs");
    std::fs::create_dir_all(&docs).unwrap();
    let now = crate::commands::now_millis();
    if let Some(ago) = seen_ago {
        seen_report(&state, now - ago);
    }
    for (id, title) in [
        ("c-docs", "Update the summary cell in the report notebook"),
        ("c-api", "Add a retry helper to the API client"),
    ] {
        crate::test_support::outside_conversation(
            &state,
            ("acc-1", "claude-code"),
            id,
            title,
            &docs,
            now - 60_000,
        );
    }
    crate::test_support::live_look(
        &state,
        &[
            ("acc-1", "claude-code", "c-docs", State::Working),
            ("acc-1", "claude-code", "c-api", State::Idle),
        ],
    );
    let obs = move |session: &str, event: Observed| Observation {
        at_ms: now,
        subject: crate::features::observe::Subject {
            session: Some(session.into()),
            ..Default::default()
        },
        event,
        replayed: false,
    };
    (state, obs)
}

#[test]
fn sessions_in_the_users_own_apps_mark_changed_and_a_time_of_day_makes_a_report_due() {
    let dir = tempfile::tempdir().unwrap();
    let (state, obs) = own_apps(dir.path());
    let key = crate::features::sessions::seen::source_key("acc-1", "c-docs");
    heard(
        &state,
        &[obs(
            &key,
            Observed::TurnEnded {
                outcome: crate::features::observe::TurnOutcome::Completed,
            },
        )],
    );
    assert_eq!(
        state.digests.changed(),
        1,
        "a session in the user's own app counts"
    );
    assert_eq!(
        state.digests.due_at(),
        None,
        "one finished turn alone isn't due yet"
    );
    // The 6 PM time of day runs (its `Calendar` row): a report is due now.
    let now = crate::commands::now_millis();
    state.digests.shared.lock().unwrap().scheduler.slot(now);
    publish(&state);
    assert_eq!(state.digests.due_at(), Some(now), "due at the time of day");
    assert_eq!(state.schedules.transient_due(super::TRANSIENT), Some(now));
    // Its facts name the session as the rail does, by its app and account.
    let day = super::super::clock::day_start(now, &crate::features::schedule::zone::local());
    let (due, events) = {
        let mut inner = state.digests.shared.lock().unwrap();
        let due = inner.scheduler.take(now, day).unwrap();
        let events = std::mem::take(&mut inner.window);
        (due, events)
    };
    assert_eq!(due.agents, vec![key.clone()]);
    let (agents, quiet) = gather(
        &state,
        events,
        Window {
            start_ms: due.start_ms,
            end_ms: due.end_ms,
        },
    );
    assert_eq!(agents.len(), 1);
    assert_eq!(agents[0].session, key);
    assert_eq!(
        agents[0].name,
        "Update the summary cell in the report notebook"
    );
    assert_eq!(agents[0].author.provider.as_deref(), Some("claude-code"));
    assert_eq!(agents[0].author.folder.as_deref(), Some("acc-1"));
    assert_eq!(quiet, 1, "the other open session in the user's app, quiet");
    let writers = Writers::for_tests();
    let mut window = BTreeMap::new();
    window.insert(key.clone(), finished(now - 30_000));
    assert!(
        make_with(&state, &writers.digest, &due, window),
        "the report is written"
    );
    let shown = digests_in_feed(&state, &FeedFiltersInfo::default());
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].lines[0].session_id, key);
    assert_eq!(
        shown[0].lines[0].name,
        "Update the summary cell in the report notebook"
    );
}

#[test]
fn coming_back_to_the_mac_makes_one_report_covering_the_time_away() {
    let dir = tempfile::tempdir().unwrap();
    let (state, obs) = own_apps(dir.path());
    let now = crate::commands::now_millis();
    // No input for three hours: away. What happens meanwhile is kept.
    state
        .notifier
        .presence()
        .set_last_input_for_test(now - 3 * 3_600_000);
    let key = crate::features::sessions::seen::source_key("acc-1", "c-docs");
    heard(
        &state,
        &[obs(
            &key,
            Observed::Ended {
                how: EndKind::Error,
            },
        )],
    );
    state.digests.shared.lock().unwrap().scheduler.slot(now);
    publish(&state);
    assert_eq!(state.digests.changed(), 1);
    assert_eq!(
        state.digests.due_at(),
        None,
        "away: nothing written for no one"
    );
    // Input again: the return, once.
    assert!(state.notifier.presence().input(now, 0));
    returned(&state, now);
    assert_eq!(state.digests.due_at(), Some(now), "one report at once");
    let due = take_at(&state, now);
    assert_eq!(due.trigger, super::super::scheduler::Trigger::Returned);
    assert_eq!(due.agents, vec![key]);
    publish(&state);
    assert_eq!(
        state.digests.due_at(),
        None,
        "one report, not one per trigger"
    );
}

/// 0.5.7 (found on Dev: the 7:00 report's window started at 6:01:42, 27 s
/// after the app launched): AI Juggler restarts mid-absence (an update)
/// with the evening's report posted and a later one refused. The next
/// report's window starts at the posted report's end, never at the
/// launch, and the sessions active since then are carried for it.
#[test]
fn after_a_restart_mid_absence_the_next_report_spans_from_the_last_posted_one() {
    use juggler_core::storage::memory::reports::{NewReport, PostedReport};
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::seven_sessions(dir.path());
    let now = crate::commands::now_millis();
    let evening = now - 11 * 3_600_000;
    {
        let storage = state.storage.lock().unwrap();
        let topic = storage.chat().reports_topic(0).unwrap();
        for (id, end) in [("evening", evening), ("late", evening + 3_600_000)] {
            storage
                .bot_reports()
                .insert_writing(&NewReport {
                    id,
                    conversation_id: &topic,
                    trigger: "important",
                    trigger_ids: "[]",
                    window_start_ms: end - 3_600_000,
                    window_end_ms: end,
                    prompt_version: 1,
                    now_ms: end,
                    ..NewReport::default()
                })
                .unwrap();
        }
        let repo = storage.bot_reports();
        repo.post(
            "evening",
            &PostedReport {
                needs: "[]",
                sentences: r#"[{"text":"x.","cites":[0]}]"#,
                cites: "[]",
                now_ms: evening,
                ..PostedReport::default()
            },
        )
        .unwrap();
        repo.refuse("late", "check", evening + 3_600_000).unwrap();
    }
    // The first thing the restarted app hears.
    heard(
        &state,
        &[Observation {
            at_ms: now,
            subject: crate::features::observe::Subject {
                session: Some("s1".into()),
                ..Default::default()
            },
            event: Observed::StateEntered {
                state: SessionState::Stuck,
            },
            replayed: false,
        }],
    );
    let inner = state.digests.shared.lock().unwrap();
    assert_eq!(
        inner.scheduler.window_start(),
        Some(evening),
        "from the last posted report, past the refused one and the launch"
    );
    assert!(inner.scheduler.changed() >= 1);
}

/// A report the user saw, its window ending at `end`.
fn seen_report(state: &AppState, end: i64) {
    use juggler_core::storage::memory::reports::{NewReport, PostedReport};
    let storage = state.storage.lock().unwrap();
    let topic = storage.chat().reports_topic(0).unwrap();
    storage
        .bot_reports()
        .insert_writing(&NewReport {
            id: "seen",
            conversation_id: &topic,
            trigger: "scheduled",
            trigger_ids: "[]",
            window_start_ms: end - 3_600_000,
            window_end_ms: end,
            prompt_version: 1,
            now_ms: end,
            ..NewReport::default()
        })
        .unwrap();
    storage
        .bot_reports()
        .post(
            "seen",
            &PostedReport {
                needs: "[]",
                sentences: r#"[{"text":"x.","cites":[0]}]"#,
                cites: "[]",
                now_ms: end,
                ..PostedReport::default()
            },
        )
        .unwrap();
}

/// 0.5.10 (the maintainer's install: the last report at 20:44, then none
/// for 10 hours after the update to 0.5.9 started): the app starts with
/// the last report seen hours ago and sessions active since. One report
/// covering the whole time is due at once, as on a return, without
/// waiting for the bus to hear anything; and only one.
#[test]
fn started_after_a_night_one_report_is_due_at_once_and_only_one() {
    let dir = tempfile::tempdir().unwrap();
    let (state, _) = own_apps(dir.path());
    let now = crate::commands::now_millis();
    let evening = now - 10 * 3_600_000;
    seen_report(&state, evening);
    started_at(&state, now);
    assert_eq!(state.digests.changed(), 2, "both sessions active since");
    assert_eq!(state.digests.due_at(), Some(now), "one report at once");
    assert_eq!(state.schedules.transient_due(super::TRANSIENT), Some(now));
    let due = take_at(&state, now);
    assert_eq!(due.trigger, super::super::scheduler::Trigger::Returned);
    assert_eq!(due.start_ms, evening, "from the last report seen");
    assert_eq!(due.agents.len(), 2);
    // Started again in the same run: nothing more.
    started_at(&state, now + 60_000);
    publish(&state);
    assert_eq!(state.digests.due_at(), None, "one report, once");
}

/// 0.5.10: a restart soon after a report (an update an hour after it)
/// makes no report of its own: the window resumes and waits for its
/// triggers.
#[test]
fn started_soon_after_a_report_waits_for_its_triggers() {
    let dir = tempfile::tempdir().unwrap();
    let (state, _) = own_apps(dir.path());
    let now = crate::commands::now_millis();
    seen_report(&state, now - 3_600_000);
    started_at(&state, now);
    assert_eq!(state.digests.changed(), 2, "the sessions are carried");
    assert_eq!(state.digests.due_at(), None, "a change alone isn't due");
}

/// 0.5.10: the catch-up report waits while the user is away (an app
/// restarted with no one at the Mac), and comes once on their return.
#[test]
fn started_while_away_the_catch_up_waits_for_the_return() {
    let dir = tempfile::tempdir().unwrap();
    let (state, _) = own_apps(dir.path());
    let now = crate::commands::now_millis();
    seen_report(&state, now - 10 * 3_600_000);
    state
        .notifier
        .presence()
        .set_last_input_for_test(now - 3 * 3_600_000);
    started_at(&state, now);
    assert_eq!(state.digests.due_at(), None, "away: nothing for no one");
    assert!(state.notifier.presence().input(now, 0));
    returned(&state, now);
    assert_eq!(state.digests.due_at(), Some(now), "one report on return");
}

/// 0.5.10 (found in `slot_on`: the slot was asked before the window
/// resumed, so a 9:00 time of day that came before anything was heard
/// after a restart found nothing changed and was dropped): a time of day
/// right after a restart, with nothing heard, still takes its report.
#[test]
fn a_time_of_day_after_a_restart_with_nothing_heard_takes_its_report() {
    let dir = tempfile::tempdir().unwrap();
    let (state, _) = own_apps(dir.path());
    let now = crate::commands::now_millis();
    let before = now - 90 * 60_000;
    seen_report(&state, before);
    slot_on(&state, now, None);
    assert_eq!(
        state
            .digests
            .shared
            .lock()
            .unwrap()
            .scheduler
            .window_start(),
        Some(now),
        "the time of day took a report covering the sessions since the last"
    );
}

/// 0.5.10 (the NA1 replay with a restart: the report due after it was
/// taken and then dropped, as nothing the bus heard before the restart
/// was kept, so no agent was gathered): after a restart the report on
/// return is written, each session told by where it stands now, and one
/// with nothing to say doesn't count against the day's reports.
#[test]
fn the_report_after_a_restart_tells_each_session_as_it_stands_now() {
    use crate::features::conversations::scan::State;
    let dir = tempfile::tempdir().unwrap();
    // 0.5.10 (failed about once in three runs in parallel, never alone):
    // `own_apps`' own live look goes on the bus and starts the watches'
    // thread, whose first hearing resumes the window. When that came
    // before the seen report was kept, it resumed with none: no catch-up,
    // no session marked, and the looks' events still queued, so nothing
    // was due. The store is now as a restart finds it before anything is
    // heard (in the app it always is), and the report is taken when it is
    // due, whichever resume came first.
    let (state, _) = own_apps_seen(dir.path(), Some(10 * 3_600_000));
    let now = crate::commands::now_millis();
    crate::test_support::live_look(
        &state,
        &[
            ("acc-1", "claude-code", "c-docs", State::AsksYou),
            ("acc-1", "claude-code", "c-api", State::Working),
        ],
    );
    started_at(&state, now);
    // The look above is heard on the watches' thread: when that thread
    // resumed first, where c-docs stands now reaches the window only when
    // it hears the look, so the report is taken once it has (a bounded
    // wait on the bus, as the app's tick would find it).
    let docs = crate::features::sessions::seen::source_key("acc-1", "c-docs");
    let asks = Observed::StateEntered {
        state: SessionState::AsksYou,
    };
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while std::time::Instant::now() < deadline
        && !state
            .digests
            .shared
            .lock()
            .unwrap()
            .window
            .get(&docs)
            .is_some_and(|events| events.iter().any(|(_, e)| *e == asks))
    {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let day = super::super::clock::day_start(now, &crate::features::schedule::zone::local());
    let (due, events) = {
        let mut inner = state.digests.shared.lock().unwrap();
        let (at, _) = inner
            .scheduler
            .due_at(day)
            .expect("a catch-up report is due after the restart");
        let due = inner.scheduler.take(at.max(now), day).unwrap();
        let events: BTreeMap<String, Vec<(i64, Observed)>> = due
            .agents
            .iter()
            .map(|agent| {
                (
                    agent.clone(),
                    inner.window.remove(agent).unwrap_or_default(),
                )
            })
            .collect();
        (due, events)
    };
    assert!(
        events[&docs].iter().any(|(_, event)| *event == asks),
        "where it stands now is kept for the window"
    );
    let writers = Writers::for_tests();
    assert!(
        make_with(&state, &writers.digest, &due, events),
        "the report after the restart is written"
    );
    let shown = digests_in_feed(&state, &FeedFiltersInfo::default());
    assert_eq!(shown.len(), 1);
    assert!(shown[0].lines.iter().any(|line| line.session_id == docs));
}

/// 0.5.10: what the bus heard is kept on disk on the app's tick, so a
/// restart (an update) resumes with it: the session that stopped with an
/// error before the restart still makes its Important report due after,
/// with the facts that tell it.
#[test]
fn what_the_bus_heard_before_a_restart_is_kept_and_resumed() {
    let dir = tempfile::tempdir().unwrap();
    let now = crate::commands::now_millis();
    let key = crate::features::sessions::seen::source_key("acc-1", "c-docs");
    {
        let (state, obs) = own_apps(dir.path());
        seen_report(&state, now - 30 * 60_000);
        started_at(&state, now - 20 * 60_000);
        heard(
            &state,
            &[obs(
                &key,
                Observed::Ended {
                    how: EndKind::Error,
                },
            )],
        );
        keep(&state);
    }
    // The next run, on the same data, a minute on (the heard event is
    // stamped on own_apps' clock, read just after `now`).
    let now = now + 60_000;
    let state = crate::test_support::bare_state(dir.path().join("data"));
    started_at(&state, now);
    let inner = state.digests.shared.lock().unwrap();
    assert!(
        inner.window[&key].iter().any(|(_, event)| *event
            == Observed::Ended {
                how: EndKind::Error
            }),
        "what was heard before the restart is resumed"
    );
    let day = super::super::clock::day_start(now, &crate::features::schedule::zone::local());
    assert_eq!(
        inner.scheduler.due_at(day).map(|(_, trigger)| trigger),
        Some(super::super::scheduler::Trigger::Important),
        "and still makes its report due"
    );
}

/// The report due at `now`, taken from the scheduler.
fn take_at(state: &Arc<AppState>, now: i64) -> super::super::scheduler::Due {
    let day = super::super::clock::day_start(now, &crate::features::schedule::zone::local());
    state
        .digests
        .shared
        .lock()
        .unwrap()
        .scheduler
        .take(now, day)
        .unwrap()
}
