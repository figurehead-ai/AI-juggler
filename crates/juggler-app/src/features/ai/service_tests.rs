//! The one query end to end over a fake Apple helper: the compiled flags
//! and the verdicts, the user's switches and their defaults (D-157), the
//! remote kill of each, Apple Intelligence turned off
//! mid-session, a remote kill, a narrowed verdict, the recommendation as
//! Automatic, and laziness.

use std::collections::BTreeMap;

use super::{Probe, Service};
use crate::features::ai::dto::{AiJob, AiJobInfo, AiJobState};
use crate::features::ai::engines::{Registry, apple::Apple, local::Local};
use crate::features::ai::models::Job;
use crate::features::remote_config::Snapshot;

// The query tests run over a fake Apple helper, a shell script: Unix
// only, with every helper and import only they use (the build-windows
// job, 0.5.10).
#[cfg(unix)]
use {
    super::answer_for,
    crate::features::ai::dto::AiJobWhy,
    crate::features::ai::jobs,
    crate::features::ai::models::recommend::{AppleAi, HostChip, MacFacts},
    crate::features::ai::models::{Chip, builtin},
    crate::features::remote_config::snapshot_fixtures::{facts, file, registry},
    serde_json::json,
    std::path::Path,
};

#[cfg(unix)]
fn helper(dir: &Path, available: &str) -> std::path::PathBuf {
    let path = dir.join("helper");
    let script = format!(
        "#!/bin/sh\necho '{{\"hello\":true,\"protocol\":2,\"available\":\"{available}\",\"context_size\":8192}}'\ncat > /dev/null\n"
    );
    crate::test_support::script(&path, &script)
}

/// The engines with Apple's helper (Apple Intelligence available) and
/// the local engine's own, nothing installed.
#[cfg(unix)]
fn apple_only(dir: &Path) -> Registry {
    Registry::with(
        Apple::with_program(Some(helper(dir, "available"))),
        Local::default(),
    )
}

#[cfg(unix)]
fn state_of(jobs: &[AiJobInfo], job: AiJob) -> (AiJobState, bool, Option<AiJobWhy>) {
    let info = jobs.iter().find(|info| info.job == job).unwrap();
    (info.state, info.beta, info.why)
}

#[cfg(unix)]
fn beta_for(on: &'static [Job]) -> impl Fn(Job) -> bool {
    move |job| on.contains(&job)
}

/// Each job's switch as a user who never touched one has it (D-157).
#[cfg(unix)]
fn defaults(job: Job) -> bool {
    jobs::switch_on(jobs::of(job).unwrap(), None)
}

/// D-157 (0.5.3, and its amendment): on a Mac with Apple Intelligence and
/// no switch ever touched, the feed's summaries, the turn review, the
/// digest and Bot's written answers run on Apple's model with no opt-in,
/// none of them labelled Beta; Watches keeps the plain path by its
/// `not_yet` verdict.
#[cfg(unix)]
#[test]
fn on_a_mac_with_apple_intelligence_every_job_runs_by_default() {
    let dir = tempfile::tempdir().unwrap();
    let service = Service::new(apple_only(dir.path()));
    let compiled = Snapshot::default();
    let (jobs, changed) = service.answer(
        &compiled,
        &defaults,
        &BTreeMap::new(),
        dir.path(),
        Probe::IfStale,
    );
    assert!(changed, "the first answer is news");
    assert_eq!(jobs.len(), 5, "every routed job, attention aside");
    for job in [AiJob::Feed, AiJob::Review, AiJob::Digest, AiJob::Bot] {
        let info = jobs.iter().find(|info| info.job == job).unwrap();
        assert_eq!(
            (info.state, info.beta, info.beta_on),
            (AiJobState::Ready, false, true),
            "{job:?}: on by default, never labelled Beta (D-157)"
        );
        assert_eq!(info.model_id.as_deref(), Some(builtin()[0].id.as_str()));
    }
    assert_eq!(
        state_of(&jobs, AiJob::Watches).0,
        AiJobState::NoEngine,
        "watches: on, and Bot fills the form by its not_yet verdict (D-153)"
    );
    let chat = jobs.iter().find(|info| info.job == AiJob::Bot).unwrap();
    assert_eq!(chat.model_id.as_deref(), Some(builtin()[0].id.as_str()));
    assert_eq!(chat.model_name.as_deref(), Some(builtin()[0].name.as_str()));
    assert!(
        matches!(chat.why, Some(AiJobWhy::Recommended | AiJobWhy::Only)),
        "{chat:?}"
    );

    let (_, changed) = service.answer(
        &compiled,
        &defaults,
        &BTreeMap::new(),
        dir.path(),
        Probe::IfStale,
    );
    assert!(
        !changed,
        "the same answer isn't news, and a fresh probe isn't repeated"
    );
}

/// D-157: each job's switch is the user's, one by one. Never set, every
/// job reads on (Bot's too, by the amendment); a job turned off is stored
/// `0` and stays off (a choice made under the opt-in Betas included), and
/// only that job goes off.
#[cfg(unix)]
#[test]
fn each_job_is_switched_off_by_the_user_alone() {
    let (_data, state) = {
        let dir = tempfile::tempdir().unwrap();
        let state = crate::test_support::bare_state(dir.path().to_path_buf());
        (dir, state)
    };
    let stored = super::beta_switches(&state).unwrap();
    assert_eq!(
        stored,
        BTreeMap::from([
            (Job::Feed, true),
            (Job::Review, true),
            (Job::Bot, true),
            (Job::Digest, true),
            (Job::Watches, true),
        ]),
        "never touched: on by default, Bot's included"
    );
    let dir = tempfile::tempdir().unwrap();
    let service = Service::new(apple_only(dir.path()));
    let compiled = Snapshot::default();
    let _ = service.answer(
        &compiled,
        &defaults,
        &BTreeMap::new(),
        dir.path(),
        Probe::Now,
    );
    for off in [Job::Feed, Job::Review, Job::Digest, Job::Bot, Job::Watches] {
        let key = jobs::beta_key(off);
        state
            .storage
            .lock()
            .unwrap()
            .app_settings()
            .set(&key, "0")
            .unwrap();
        let switches = super::beta_switches(&state).unwrap();
        for (job, on) in &switches {
            let expected = *job != off;
            assert_eq!(*on, expected, "{off:?} off: {job:?}");
        }
        let (answer, _) = service.answer(
            &compiled,
            &|job: Job| switches[&job],
            &BTreeMap::new(),
            dir.path(),
            Probe::Never,
        );
        if let Some(wire) = AiJob::of(off).filter(|job| *job != AiJob::Watches) {
            assert_eq!(
                state_of(&answer, wire).0,
                AiJobState::BetaOff,
                "{off:?} switched off by the user"
            );
        }
        for other in [Job::Feed, Job::Review, Job::Digest, Job::Bot] {
            if other != off {
                let wire = AiJob::of(other).unwrap();
                assert_eq!(
                    state_of(&answer, wire).0,
                    AiJobState::Ready,
                    "{other:?} stays on while {off:?} is off"
                );
            }
        }
        state
            .storage
            .lock()
            .unwrap()
            .app_settings()
            .set(&key, "1")
            .unwrap();
    }
}

/// D-157: the remote file still stops each job everywhere (`OffOnly`),
/// whatever the user's switch, Bot's included.
#[cfg(unix)]
#[test]
fn the_remote_kill_stops_each_of_the_four_whatever_the_switch() {
    let dir = tempfile::tempdir().unwrap();
    let service = Service::new(apple_only(dir.path()));
    for (flag, job) in [
        ("ai_feed_on", AiJob::Feed),
        ("ai_review_on", AiJob::Review),
        ("ai_digest_on", AiJob::Digest),
        ("ai_watches_on", AiJob::Watches),
        ("ai_chat_on", AiJob::Bot),
    ] {
        let killed = Snapshot::build(
            &registry(),
            Some(&file(
                json!({ "flags": { "schema": 1, "values": { flag: false } } }),
            )),
            &facts(1),
        );
        let (jobs, _) =
            service.answer(&killed, &|_| true, &BTreeMap::new(), dir.path(), Probe::Now);
        assert_eq!(
            state_of(&jobs, job),
            (AiJobState::Off, false, None),
            "{flag}"
        );
        for other in [AiJob::Feed, AiJob::Review, AiJob::Digest, AiJob::Bot] {
            if other != job {
                assert_eq!(
                    state_of(&jobs, other).0,
                    AiJobState::Ready,
                    "{flag}: {other:?}"
                );
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn apple_intelligence_turned_off_mid_session_hides_the_jobs_with_the_reason() {
    let dir = tempfile::tempdir().unwrap();
    let service = Service::new(apple_only(dir.path()));
    let compiled = Snapshot::default();
    let beta = beta_for(&[Job::Review, Job::Bot]);
    let (jobs, _) = service.answer(&compiled, &beta, &BTreeMap::new(), dir.path(), Probe::Now);
    assert_eq!(state_of(&jobs, AiJob::Bot).0, AiJobState::Ready);
    helper(dir.path(), "apple_intelligence_not_enabled");
    let (jobs, changed) =
        service.answer(&compiled, &beta, &BTreeMap::new(), dir.path(), Probe::Now);
    assert!(changed);
    assert_eq!(
        state_of(&jobs, AiJob::Bot),
        (AiJobState::NoEngine, false, Some(AiJobWhy::TurnedOff))
    );
    assert_eq!(
        state_of(&jobs, AiJob::Review),
        (AiJobState::NoEngine, false, Some(AiJobWhy::TurnedOff)),
        "the review hides with Bot's, for the same reason"
    );
    helper(dir.path(), "available");
    let (jobs, changed) =
        service.answer(&compiled, &beta, &BTreeMap::new(), dir.path(), Probe::Now);
    assert!(changed, "turned back on, the jobs return");
    assert_eq!(state_of(&jobs, AiJob::Bot).0, AiJobState::Ready);
}

#[cfg(unix)]
#[test]
fn a_remote_kill_and_a_narrowed_verdict_each_hide_a_job() {
    let dir = tempfile::tempdir().unwrap();
    let service = Service::new(apple_only(dir.path()));
    let beta = beta_for(&[Job::Review, Job::Bot]);
    let killed = Snapshot::build(
        &registry(),
        Some(&file(
            json!({ "flags": { "schema": 1, "values": { "ai_chat_on": false, "ai_feed_on": true } } }),
        )),
        &facts(1),
    );
    let (jobs, _) = service.answer(&killed, &beta, &BTreeMap::new(), dir.path(), Probe::Now);
    assert_eq!(
        state_of(&jobs, AiJob::Bot),
        (AiJobState::Off, false, None),
        "the kill switch: off, and not called unbuilt (AJ-E3826)"
    );
    assert_eq!(
        state_of(&jobs, AiJob::Feed).0,
        AiJobState::BetaOff,
        "the feed's flag is on, and its switch, turned off here, keeps it off"
    );
    assert_eq!(
        state_of(&jobs, AiJob::Review).0,
        AiJobState::Ready,
        "AJ-E3820 R4: on, its switch on here, the kill left it alone"
    );

    let mut apple = serde_json::to_value(json!({
        "id": builtin()[0].id, "name": "Built-in", "engine": "apple_builtin", "min_chip": "m1",
        "min_memory_gb": 8, "review": "beta", "chat": "not_yet", "attention": "ships"
    }))
    .unwrap();
    // The Bot job's state with `apple` as the list's one model.
    let bot_with = |apple: &serde_json::Value, beta: &dyn Fn(Job) -> bool| {
        let listed = Snapshot::build(
            &registry(),
            Some(&file(
                json!({ "models": { "schema": 1, "items": [apple] } }),
            )),
            &facts(1),
        );
        let (jobs, _) = service.answer(&listed, beta, &BTreeMap::new(), dir.path(), Probe::Never);
        state_of(&jobs, AiJob::Bot)
    };
    assert_eq!(
        bot_with(&apple, &beta_for(&[])).0,
        AiJobState::NoEngine,
        "not_yet: the plain path"
    );

    apple["chat"] = json!("ships");
    let shipped = bot_with(&apple, &beta_for(&[Job::Bot]));
    assert_eq!(shipped.0, AiJobState::Ready, "ships, its switch on");
    assert!(!shipped.1, "and isn't labelled Beta");
    assert_eq!(
        bot_with(&apple, &beta_for(&[])).0,
        AiJobState::BetaOff,
        "D-157: the user's switch off stops even a ships verdict"
    );

    apple["withdrawn"] = json!(true);
    assert_eq!(
        bot_with(&apple, &beta).0,
        AiJobState::NoEngine,
        "a withdrawn model is offered for nothing"
    );
}

#[cfg(unix)]
#[test]
fn nothing_is_started_before_a_query_asks() {
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("started");
    let program = dir.path().join("helper");
    crate::test_support::script(
        &program,
        &format!("#!/bin/sh\ntouch '{}'\n", marker.display()),
    );
    let service = Service::new(Registry::with(
        Apple::with_program(Some(program)),
        Local::default(),
    ));
    let (jobs, _) = service.answer(
        &Snapshot::default(),
        &beta_for(&[Job::Bot]),
        &BTreeMap::new(),
        dir.path(),
        Probe::Never,
    );
    assert!(!marker.exists(), "a re-answer never starts the helper");
    assert_eq!(
        state_of(&jobs, AiJob::Bot),
        (AiJobState::NoEngine, false, Some(AiJobWhy::Unknown)),
        "not asked yet: unknown fails closed"
    );
    let _ = service.answer(
        &Snapshot::default(),
        &beta_for(&[Job::Bot]),
        &BTreeMap::new(),
        dir.path(),
        Probe::IfStale,
    );
    assert!(marker.exists(), "the first query asks");
}

/// The recommendation is the router's Automatic default (AJ-E3811): with
/// Apple Intelligence on it names Apple's model; with it off nothing is
/// recommended and Apple's card, if it could still run, is the only one.
#[cfg(unix)]
#[test]
fn the_recommendation_is_the_automatic_default() {
    let dir = tempfile::tempdir().unwrap();
    let engines = apple_only(dir.path());
    engines.probe(&|_| true);
    let mac = |apple_ai| MacFacts {
        chip: HostChip::Apple(Chip::M4),
        memory_gb: 16,
        free_disk_bytes: 200_000_000_000,
        apple_ai,
    };
    let chat = |mac: Option<&MacFacts>| {
        let jobs = answer_for(
            &engines,
            &builtin(),
            &[],
            mac,
            &Snapshot::default(),
            &beta_for(&[Job::Bot]),
            &BTreeMap::new(),
        );
        state_of(&jobs, AiJob::Bot)
    };
    assert_eq!(
        chat(Some(&mac(AppleAi::On))),
        (AiJobState::Ready, false, Some(AiJobWhy::Recommended))
    );
    assert_eq!(
        chat(Some(&mac(AppleAi::Off))),
        (AiJobState::Ready, false, Some(AiJobWhy::Only))
    );
    assert_eq!(chat(None), (AiJobState::Ready, false, Some(AiJobWhy::Only)));
}

/// AJ-E3812's per-job override: the user's pick wins and the answer says
/// so, and carries the pick; only a model whose verdict passed the job may
/// be picked (D-127).
#[cfg(unix)]
#[test]
fn a_pick_wins_and_only_a_model_that_passed_may_be_picked() {
    let dir = tempfile::tempdir().unwrap();
    let engines = apple_only(dir.path());
    engines.probe(&|_| true);
    let off = MacFacts {
        chip: HostChip::Apple(Chip::M4),
        memory_gb: 16,
        free_disk_bytes: 200_000_000_000,
        apple_ai: AppleAi::Off,
    };
    let picks = BTreeMap::from([(Job::Bot, "apple-on-device".to_owned())]);
    let jobs = answer_for(
        &engines,
        &builtin(),
        &[],
        Some(&off),
        &Snapshot::default(),
        &beta_for(&[Job::Bot]),
        &picks,
    );
    let chat = jobs.iter().find(|info| info.job == AiJob::Bot).unwrap();
    assert_eq!(chat.why, Some(AiJobWhy::Picked));
    assert_eq!(chat.pick.as_deref(), Some("apple-on-device"));
    let review = jobs.iter().find(|info| info.job == AiJob::Review).unwrap();
    assert_eq!(review.pick, None, "Automatic");
    // Apple's model passed review, Chat and the feed's summaries (D-154),
    // not watches.
    assert!(super::may_pick(&builtin(), Job::Bot, "apple-on-device"));
    assert!(super::may_pick(&builtin(), Job::Feed, "apple-on-device"));
    assert!(!super::may_pick(
        &builtin(),
        Job::Watches,
        "apple-on-device"
    ));
    assert!(!super::may_pick(&builtin(), Job::Bot, "no-such-model"));
}

/// The query on this Mac with the real helper (run by hand after
/// `scripts/build_apple_ai_helper.sh`): every job with the Beta switches
/// off, then with the review's and Chat's on.
#[test]
#[ignore = "needs the built helper; run by hand"]
fn the_query_on_this_mac() {
    let exe = std::env::current_exe().unwrap();
    let program = exe
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join(crate::features::ai::engines::apple::PROGRAM);
    let dir = tempfile::tempdir().unwrap();
    let service = Service::new(Registry::with(
        Apple::with_program(Some(program)),
        Local::default(),
    ));
    for (label, on) in [
        ("beta off", &[][..]),
        ("beta on", &[Job::Review, Job::Bot][..]),
    ] {
        let beta = move |job: Job| on.contains(&job);
        let (jobs, _) = service.answer(
            &Snapshot::default(),
            &beta,
            &BTreeMap::new(),
            dir.path(),
            Probe::Now,
        );
        for info in jobs {
            println!("{label}: {}", serde_json::to_string(&info).unwrap());
        }
    }
}

/// ADR-0042 §3 (amended): the `report` job follows the digest's route,
/// so the filter appears wherever an engine writes reports, and not
/// where none can.
#[test]
fn the_report_job_follows_the_digest_route() {
    let digest = AiJobInfo {
        job: AiJob::Digest,
        state: AiJobState::Ready,
        beta: false,
        beta_on: true,
        model_id: Some("apple-on-device".to_owned()),
        model_name: Some("Apple on-device".to_owned()),
        why: None,
        pick: None,
        covers: Vec::new(),
    };
    let mut ready = vec![digest.clone()];
    super::with_report(&mut ready);
    let report = ready.iter().find(|info| info.job == AiJob::Report).unwrap();
    assert_eq!(report.state, AiJobState::Ready);
    assert_eq!(report.model_id.as_deref(), Some("apple-on-device"));
    let mut none = vec![AiJobInfo {
        state: AiJobState::NoEngine,
        model_id: None,
        ..digest
    }];
    super::with_report(&mut none);
    assert_eq!(none[1].state, AiJobState::NoEngine);
    let mut empty = Vec::new();
    super::with_report(&mut empty);
    assert!(empty.is_empty(), "no digest route, no report job");
}

/// 0.5.7 (item 1): a job asked for in the background before anyone
/// opened Bot (a report slot, the feed's line) routes on the engine that
/// can serve it: the first ask probes, as Bot's own status does. Before,
/// the Apple card read "not asked yet" and the report slot wrote nothing.
#[cfg(unix)]
#[test]
fn a_background_job_routes_before_anyone_opened_bot() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().join("app-data"));
    let service = Service::new(apple_only(dir.path()));
    let routed = super::route_on(&service, &state, Job::Digest)
        .expect("the digest (Bot's reports) routes on a fresh launch");
    assert_eq!(routed.card.model, builtin()[0].id);
}
