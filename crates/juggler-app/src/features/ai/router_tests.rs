//! AJ-E3802's matrix: engines (none, the system model, the local engine
//! with its helper missing, a ready local engine, both, the system model
//! removed mid-session) ×
//! every routed job × verdicts × the user's switch × the job's flag. The whole
//! table is `fixtures/router-matrix.txt` (regenerate with
//! `AIJ_WRITE_MATRIX=1`); the properties every row must hold are checked
//! one by one beside it.

#![allow(
    clippy::panic,
    reason = "a matrix row that breaks a rule fails naming itself"
)]

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::engine::{AiEngine as _, Card, Readiness, Reason, Tier};
use super::engines::local::{Host, Local, Setup};
use super::jobs::{self, JobSpec};
use super::models::store::Installed;
use super::models::{Chip, Engine, Job, JobVerdict, ModelEntry, Sampling, Verdict};
use super::router::{Choice, Inputs, Route, Switches, route};

const MATRIX: &str = include_str!("fixtures/router-matrix.txt");

const SYSTEM: &str = "system-model";
const LOCAL: &str = "local-model";

fn entry(id: &str, engine: Engine, verdict: Verdict) -> ModelEntry {
    ModelEntry {
        id: id.to_owned(),
        name: id.to_owned(),
        engine,
        download: None,
        min_chip: Chip::M1,
        min_memory_gb: 8,
        min_free_gb: None,
        speed: None,
        sampling: Sampling::default(),
        verdicts: Job::ALL
            .iter()
            .map(|(job, _)| {
                (
                    *job,
                    JobVerdict {
                        verdict,
                        note: None,
                    },
                )
            })
            .collect(),
        withdrawn: false,
        tools: crate::features::ai::engine::ToolProtocol::Json,
    }
}

fn system_card(ready: Readiness) -> Card {
    Card {
        engine: 0,
        model: SYSTEM.to_owned(),
        context_tokens: 8_192,
        tools: true,
        tier: Tier::Basic,
        uses_download: false,
        running: false,
        ready,
    }
}

fn local_card(ready: Readiness) -> Card {
    Card {
        engine: 1,
        model: LOCAL.to_owned(),
        context_tokens: 8_192,
        tools: true,
        tier: Tier::Basic,
        uses_download: true,
        running: true,
        ready,
    }
}

/// The local engine with `LOCAL` installed and its helper not in the
/// app: its card says why (nothing is started).
fn local_without_helper(models: &[ModelEntry]) -> Vec<Card> {
    let nowhere = std::path::PathBuf::from("/nonexistent/aij-local-ai");
    let installed = Installed {
        entry: entry(LOCAL, Engine::GgufLocal, Verdict::Ships),
        sha256: "0".repeat(64),
        size_bytes: 1,
        installed_at_ms: 0,
    };
    let engine = roomy_local(nowhere.clone(), (nowhere, vec![installed]));
    engine.probe();
    engine.cards(1, models)
}

/// The engine sets of the matrix, by name.
/// The local engine on a roomy Apple-silicon Mac at ease, with this
/// helper and these models, unsandboxed (a stand-in helper).
fn roomy_local(program: std::path::PathBuf, models: (std::path::PathBuf, Vec<Installed>)) -> Local {
    Local::with(Setup {
        program: Some(program),
        models: Some(models),
        host: Some(Host {
            macos: true,
            apple_silicon: true,
            memory_gb: 32,
        }),
        pressure: Some(|| false),
        unsandboxed: true,
        sandbox_tool: None,
    })
}

/// The downloaded model, installed (a stand-in's file facts).
#[cfg(target_os = "macos")]
fn installed_local() -> (ModelEntry, Installed) {
    let local_entry = entry(LOCAL, Engine::GgufLocal, Verdict::Beta);
    let installed = Installed {
        entry: local_entry.clone(),
        sha256: "a".repeat(64),
        size_bytes: 1,
        installed_at_ms: 0,
    };
    (local_entry, installed)
}

/// A roomy M2 Mac whose Apple Intelligence reads as unavailable, so the
/// recommendation names the downloaded model.
#[cfg(target_os = "macos")]
fn roomy_m2_without_apple_ai() -> super::models::recommend::MacFacts {
    use super::models::recommend::{AppleAi, HostChip, MacFacts};
    MacFacts {
        chip: HostChip::Apple(Chip::M2),
        memory_gb: 32,
        free_disk_bytes: u64::MAX / 2,
        apple_ai: AppleAi::Unavailable,
    }
}

fn engine_sets(models: &[ModelEntry]) -> Vec<(&'static str, Vec<Card>)> {
    let no_helper = local_without_helper(models);
    let removed = Readiness::NotHere(Reason::TurnedOff);
    vec![
        ("none", vec![]),
        ("system", vec![system_card(Readiness::Ready)]),
        ("local-no-helper", no_helper.clone()),
        ("local", vec![local_card(Readiness::Ready)]),
        (
            "both",
            vec![system_card(Readiness::Ready), local_card(Readiness::Ready)],
        ),
        (
            "system-removed",
            vec![system_card(removed), local_card(Readiness::Ready)],
        ),
        (
            "system-removed-no-helper",
            [vec![system_card(removed)], no_helper].concat(),
        ),
        (
            "system-preparing",
            vec![system_card(Readiness::Preparing(Reason::GettingReady))],
        ),
    ]
}

const VERDICTS: [(Verdict, &str); 4] = [
    (Verdict::Ships, "ships"),
    (Verdict::Beta, "beta"),
    (Verdict::NotYet, "not_yet"),
    (Verdict::NotTested, "not_tested"),
];

fn words(route: Route, cards: &[Card]) -> String {
    let model = |card: usize| cards[card].model.clone();
    match route {
        Route::Off => "off".to_owned(),
        Route::NoEngine(None) => "no_engine".to_owned(),
        Route::NoEngine(Some(why)) => format!("no_engine ({why:?})"),
        Route::BetaOff => "beta_off".to_owned(),
        Route::Waiting { card, why } => format!("waiting {} ({why:?})", model(card)),
        Route::Run { card, why, beta } => {
            format!(
                "run {} ({why:?}{})",
                model(card),
                if beta { ", beta" } else { "" }
            )
        }
    }
}

/// Every verdict (both models have it) with every engine set: `each`
/// hears the verdict, the set's name and the router's inputs (no picks,
/// no Automatic).
fn each_case(mut each: impl FnMut((Verdict, &str), &str, &Inputs<'_>)) {
    let none = BTreeMap::new();
    for case in VERDICTS {
        let models = [
            entry(SYSTEM, Engine::AppleBuiltin, case.0),
            entry(LOCAL, Engine::GgufLocal, case.0),
        ];
        for (set, cards) in engine_sets(&models) {
            let inputs = Inputs {
                cards: &cards,
                models: &models,
                automatic: None,
                picks: &none,
            };
            each(case, set, &inputs);
        }
    }
}

fn table() -> String {
    let mut out = String::from("engines | job | verdict | switch | flag -> route\n");
    each_case(|(_, verdict_name), set, inputs| {
        for spec in jobs::JOBS {
            for user in [false, true] {
                for on in [true, false] {
                    let got = route(spec, Switches { on, user }, inputs);
                    let _ = writeln!(
                        out,
                        "{set} | {} | {verdict_name} | {} | {} -> {}",
                        spec.job.name(),
                        if user { "on" } else { "off" },
                        if on { "on" } else { "off" },
                        words(got, inputs.cards),
                    );
                }
            }
        }
    });
    out
}

#[test]
fn the_matrix_is_the_recorded_one() {
    let now = table();
    if std::env::var_os("AIJ_WRITE_MATRIX").is_some() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/features/ai/fixtures/router-matrix.txt");
        std::fs::write(path, &now).unwrap();
        return;
    }
    assert_eq!(
        now, MATRIX,
        "the router's answers changed: review, then AIJ_WRITE_MATRIX=1"
    );
}

/// Every row, checked against the rules rather than the record.
#[test]
fn every_row_keeps_the_rules() {
    each_case(|(verdict, _), set, inputs| {
        let cards = inputs.cards;
        let any_ready = cards.iter().any(|c| c.ready == Readiness::Ready);
        let any_here = cards
            .iter()
            .any(|c| !matches!(c.ready, Readiness::NotHere(_)));
        for spec in jobs::JOBS {
            for user in [false, true] {
                let off = route(spec, Switches { on: false, user }, inputs);
                assert_eq!(off, Route::Off, "a job whose flag is off doesn't exist");
                let got = route(spec, Switches { on: true, user }, inputs);
                let what = format!("{set} {:?} {verdict:?} switch {user}", spec.job);
                // D-157: a job on by default runs on any passing verdict
                // while its switch is on; an opt-in job (Bot) on `ships`,
                // or on `beta` with its Beta on (D-130).
                let allowed = if spec.opt_in {
                    verdict == Verdict::Ships || user
                } else {
                    user
                };
                if !verdict.passed() || !any_here {
                    assert!(matches!(got, Route::NoEngine(_)), "{what}: {got:?}");
                } else if !allowed {
                    assert_eq!(got, Route::BetaOff, "{what}");
                } else if any_ready {
                    let Route::Run {
                        card,
                        beta: as_beta,
                        ..
                    } = got
                    else {
                        panic!("{what}: {got:?}");
                    };
                    assert_eq!(
                        as_beta,
                        spec.opt_in && verdict == Verdict::Beta,
                        "{what}: only an opt-in job is labelled Beta (D-157)"
                    );
                    assert_eq!(cards[card].ready, Readiness::Ready, "{what}");
                    if cards
                        .iter()
                        .any(|c| c.model == SYSTEM && c.ready == Readiness::Ready)
                    {
                        assert_eq!(cards[card].model, SYSTEM, "{what}: no download first");
                    }
                } else {
                    assert!(matches!(got, Route::Waiting { .. }), "{what}: {got:?}");
                }
                assert_eq!(
                    got.shown(),
                    matches!(got, Route::Run { .. } | Route::Waiting { .. })
                );
            }
        }
    });
}

#[test]
fn a_job_with_no_engine_is_absent_from_the_query_answer() {
    let models = [entry(SYSTEM, Engine::AppleBuiltin, Verdict::Ships)];
    let none = BTreeMap::new();
    for cards in [
        vec![],
        vec![system_card(Readiness::NotHere(Reason::TurnedOff))],
    ] {
        let inputs = Inputs {
            cards: &cards,
            models: &models,
            automatic: None,
            picks: &none,
        };
        for spec in jobs::JOBS {
            let got = route(
                spec,
                Switches {
                    on: true,
                    user: true,
                },
                &inputs,
            );
            assert!(!got.shown(), "{:?} with {cards:?}: {got:?}", spec.job);
        }
    }
}

#[test]
fn removing_the_system_model_mid_session_hides_only_what_it_alone_served() {
    let models = [
        entry(SYSTEM, Engine::AppleBuiltin, Verdict::Ships),
        entry(LOCAL, Engine::GgufLocal, Verdict::Ships),
    ];
    let none = BTreeMap::new();
    let on = Switches {
        on: true,
        user: true,
    };
    let before = vec![system_card(Readiness::Ready)];
    let after = vec![system_card(Readiness::NotHere(Reason::TurnedOff))];
    let with_local = vec![
        system_card(Readiness::NotHere(Reason::TurnedOff)),
        local_card(Readiness::Ready),
    ];
    let chat = |cards: &[Card]| {
        route(
            &jobs::BOT,
            on,
            &Inputs {
                cards,
                models: &models,
                automatic: None,
                picks: &none,
            },
        )
    };
    assert!(matches!(chat(&before), Route::Run { card: 0, .. }));
    assert_eq!(
        chat(&after),
        Route::NoEngine(Some(Reason::TurnedOff)),
        "the reason says what the user can do"
    );
    assert!(
        matches!(
            chat(&with_local),
            Route::Run {
                card: 1,
                why: Choice::Only,
                ..
            }
        ),
        "another engine still serves it"
    );
}

#[test]
fn the_order_picked_then_recommended_then_no_download_then_tier_then_running() {
    let models = [
        entry(SYSTEM, Engine::AppleBuiltin, Verdict::Ships),
        entry(LOCAL, Engine::GgufLocal, Verdict::Ships),
    ];
    let cards = vec![system_card(Readiness::Ready), local_card(Readiness::Ready)];
    let on = Switches {
        on: true,
        user: true,
    };
    let none = BTreeMap::new();
    let picked = BTreeMap::from([(Job::Bot, LOCAL.to_owned())]);
    let run = |automatic: Option<&str>, picks: &BTreeMap<Job, String>, cards: &[Card]| {
        route(
            &jobs::BOT,
            on,
            &Inputs {
                cards,
                models: &models,
                automatic,
                picks,
            },
        )
    };
    assert_eq!(
        run(None, &picked, &cards),
        Route::Run {
            card: 1,
            why: Choice::Picked,
            beta: false
        }
    );
    assert_eq!(
        run(Some(LOCAL), &none, &cards),
        Route::Run {
            card: 1,
            why: Choice::Recommended,
            beta: false
        }
    );
    assert_eq!(
        run(Some(SYSTEM), &none, &cards),
        Route::Run {
            card: 0,
            why: Choice::Recommended,
            beta: false
        }
    );
    assert_eq!(
        run(None, &none, &cards),
        Route::Run {
            card: 0,
            why: Choice::NoDownload,
            beta: false
        }
    );
    let mut stronger = cards.clone();
    stronger[1].uses_download = false;
    stronger[1].tier = Tier::Capable;
    assert_eq!(
        run(None, &none, &stronger),
        Route::Run {
            card: 1,
            why: Choice::Quality,
            beta: false
        }
    );
    stronger[1].tier = Tier::Basic;
    assert_eq!(
        run(None, &none, &stronger),
        Route::Run {
            card: 1,
            why: Choice::Running,
            beta: false
        }
    );
    stronger[1].running = false;
    assert_eq!(
        run(None, &none, &stronger),
        Route::Run {
            card: 0,
            why: Choice::First,
            beta: false
        }
    );
    // A pick the job can't use (a model gone) leaves the Automatic order.
    let gone = BTreeMap::from([(Job::Bot, "removed".to_owned())]);
    assert_eq!(
        run(None, &gone, &cards),
        Route::Run {
            card: 0,
            why: Choice::NoDownload,
            beta: false
        }
    );
}

/// AJ-E3823 requirement 6: Apple's ready card is Bot's first, over a
/// downloaded model that is installed, ready and already running, with
/// no pick of the user's: the recommendation for a Mac with Apple
/// Intelligence on names Apple's model (Automatic), and even with no
/// recommendation at all, no download beats one.
#[test]
fn apple_s_ready_card_comes_first_over_an_installed_download() {
    use super::models::recommend::{AppleAi, HostChip, MacFacts, Recommendation, recommend};

    let models = [
        entry(SYSTEM, Engine::AppleBuiltin, Verdict::Beta),
        entry(LOCAL, Engine::GgufLocal, Verdict::Beta),
    ];
    let cards = vec![system_card(Readiness::Ready), local_card(Readiness::Ready)];
    assert!(cards[1].running, "the download is running already");
    let mac = MacFacts {
        chip: HostChip::Apple(Chip::M3),
        memory_gb: 18,
        free_disk_bytes: 200_000_000_000,
        apple_ai: AppleAi::On,
    };
    let automatic = match recommend(&mac, &models, &[LOCAL]) {
        Recommendation::Model { id, .. } => Some(id),
        Recommendation::Nothing(why) => panic!("nothing recommended: {why:?}"),
    };
    assert_eq!(automatic.as_deref(), Some(SYSTEM));
    let none = BTreeMap::new();
    let on = Switches {
        on: true,
        user: true,
    };
    for automatic in [automatic.as_deref(), None] {
        let route = route(
            &jobs::BOT,
            on,
            &Inputs {
                cards: &cards,
                models: &models,
                automatic,
                picks: &none,
            },
        );
        let Route::Run { card, why, .. } = route else {
            panic!("Bot doesn't run: {route:?}");
        };
        assert_eq!(card, 0, "Apple's card first ({automatic:?})");
        let expected = if automatic.is_some() {
            Choice::Recommended
        } else {
            Choice::NoDownload
        };
        assert_eq!(why, expected);
    }
}

#[test]
fn needs_decide_which_cards_can_serve_a_job() {
    let models = [entry(SYSTEM, Engine::AppleBuiltin, Verdict::Ships)];
    let none = BTreeMap::new();
    // Every switch as never touched: on, but Bot's Beta (D-157).
    let on = Switches {
        on: true,
        user: true,
    };
    let mut small = system_card(Readiness::Ready);
    small.context_tokens = 2_048;
    small.tools = false;
    let cards = [small];
    let inputs = Inputs {
        cards: &cards,
        models: &models,
        automatic: None,
        picks: &none,
    };
    let feed = JobSpec {
        flag: &jobs::REVIEW_ON,
        ..jobs::FEED
    };
    assert!(
        route(&feed, on, &inputs).shown(),
        "1,024 tokens, no tools: fits"
    );
    assert_eq!(
        route(&jobs::BOT, on, &inputs),
        Route::NoEngine(None),
        "Chat needs 4,096 and look-ups"
    );
    let strong = JobSpec {
        needs: super::engine::Needs {
            tier: Tier::Strong,
            ..jobs::REVIEW.needs
        },
        ..jobs::REVIEW
    };
    assert_eq!(
        route(&strong, on, &inputs),
        Route::NoEngine(None),
        "an orchestrator's tier has no engine"
    );
}

#[test]
fn a_model_missing_from_the_list_serves_nothing() {
    let none = BTreeMap::new();
    let cards = [system_card(Readiness::Ready)];
    let inputs = Inputs {
        cards: &cards,
        models: &[],
        automatic: None,
        picks: &none,
    };
    for spec in jobs::JOBS {
        assert_eq!(
            route(
                spec,
                Switches {
                    on: true,
                    user: true
                },
                &inputs
            ),
            Route::NoEngine(None)
        );
    }
}

#[test]
fn the_jobs_flags_are_declared_and_off_only() {
    for spec in jobs::JOBS {
        assert!(
            crate::features::flags::DECLARED.contains(&spec.flag),
            "{} isn't in the app's flags",
            spec.flag.name
        );
        assert_eq!(
            spec.flag.remote,
            juggler_remote_config::RemoteMode::OffOnly,
            "D-130: a kill switch only"
        );
        assert_eq!(jobs::by_name(spec.job.name()), Some(spec));
    }
    // An engine's stop the signed file can't reach is no stop (AJ-E3810 R2).
    for stop in super::engines::STOPS {
        assert!(
            crate::features::flags::DECLARED.contains(&stop.flag),
            "{} isn't in the app's flags",
            stop.flag.name
        );
    }
    let on: Vec<&str> = jobs::JOBS
        .iter()
        .filter(|spec| spec.flag.default)
        .map(|spec| spec.job.name())
        .collect();
    assert_eq!(
        on,
        ["feed", "review", "chat", "digest", "watches"],
        "D-149: the built jobs are on and their verdicts decide (the review since AJ-E3820)"
    );
    assert!(
        jobs::by_name("attention").is_none(),
        "attention is code, not routed"
    );
}

/// D-131: the local engine itself (a fake helper in place of
/// `juggler-local-ai`) gives a ready card for an installed model, and the
/// one query routes to it: Automatic picks the downloaded model the
/// recommendation names (AJ-E3811) on a Mac without Apple's model, and a
/// Beta job whose switch is off (the review, AJ-E3820) waits for it.
/// macOS only, as the engine's own tests that start a helper: it starts
/// one only there (`Local::command` is `None` elsewhere).
#[cfg(target_os = "macos")]
#[test]
fn the_local_engine_serves_its_installed_model_and_automatic_picks_it() {
    use super::dto::{AiJob, AiJobState, AiJobWhy};
    use super::engines::Registry;
    use super::engines::apple::Apple;
    use super::service::answer_for;
    use crate::features::remote_config::Snapshot;

    let dir = tempfile::tempdir().unwrap();
    let program = dir.path().join("juggler-local-ai");
    crate::test_support::script(
        &program,
        "#!/bin/sh\necho '{\"kind\":\"hello\",\"protocol\":3,\"gpu\":true,\"sandboxed\":false}'\ncat > /dev/null\n",
    );
    let (local_entry, installed) = installed_local();
    let local = roomy_local(program, (dir.path().to_path_buf(), vec![installed]));
    let apple = Apple::with_program(Some(dir.path().join("no-apple-helper")));
    let engines = Registry::with(apple, local);
    engines.probe(&|_| true);
    let offered = [
        entry(SYSTEM, Engine::AppleBuiltin, Verdict::Beta),
        local_entry.clone(),
    ];
    let cards = engines.cards(&offered, &|_| true);
    let card = cards.iter().find(|c| c.model == LOCAL).unwrap();
    assert_eq!(card.ready, Readiness::Ready);
    assert!(card.uses_download && !card.running);

    let mac = roomy_m2_without_apple_ai();
    let beta = |job: Job| job == Job::Bot;
    let jobs = answer_for(
        &engines,
        &offered,
        std::slice::from_ref(&local_entry),
        Some(&mac),
        &Snapshot::default(),
        &beta,
        &BTreeMap::new(),
    );
    let chat = jobs.iter().find(|info| info.job == AiJob::Bot).unwrap();
    assert_eq!(chat.state, AiJobState::Ready);
    assert_eq!(chat.model_id.as_deref(), Some(LOCAL));
    assert_eq!(chat.why, Some(AiJobWhy::Recommended));
    let review = jobs.iter().find(|info| info.job == AiJob::Review).unwrap();
    assert_eq!(
        review.state,
        AiJobState::BetaOff,
        "the review with its switch off stays off (D-157)"
    );
    engines.release(crate::features::ai::broker::test_seal());
}

/// AJ-E3810 R2, ADR-0035 §11.4: `local_models_on` is the local engine's
/// own stop, an `OffOnly` flag on by default. Turned off by the signed
/// file, the engine gives no card, its helper isn't started by a probe,
/// no downloaded model is recommended, and Bot falls back to Apple's
/// model; the installed file stays. The same engines with the stop on
/// start the helper and run Bot on the downloaded model (the control).
/// macOS only, as every test that starts the local helper.
#[cfg(target_os = "macos")]
#[test]
fn the_local_models_stop_hides_every_downloaded_model_and_bot_falls_back() {
    use serde_json::json;

    use super::dto::{AiJob, AiJobState, AiJobWhy};
    use super::engines::apple::Apple;
    use super::engines::local::{MODELS_ON, STOP};
    use super::engines::{Registry, STOPS, stopped_formats};
    use super::service::answer_for;
    use crate::features::flags::{self, Flag};
    use crate::features::remote_config::Snapshot;
    use crate::features::remote_config::snapshot_fixtures::{facts, file};

    assert_eq!(MODELS_ON.name, "local_models_on");
    const { assert!(MODELS_ON.default, "on unless the file stops it") };
    assert_eq!(
        MODELS_ON.remote,
        juggler_remote_config::RemoteMode::OffOnly,
        "the file may stop it, never start it"
    );
    assert_eq!(STOPS, [STOP], "the local engine's stop is the one listed");

    let mut registry = juggler_remote_config::Registry::new();
    registry
        .register(flags::section(&[&MODELS_ON]).unwrap())
        .unwrap();
    let with = |values: serde_json::Value| {
        let file = file(json!({ "flags": { "schema": 1, "values": values } }));
        Snapshot::build(&registry, Some(&file), &facts(1))
    };
    let stopped = with(json!({ "local_models_on": false }));
    assert!(!flags::on_in(&stopped.effective, &MODELS_ON));
    assert!(
        flags::on_in(
            &with(json!({ "local_models_on": true })).effective,
            &MODELS_ON
        ),
        "on stays on"
    );

    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("local-helper-started");
    let program = dir.path().join("juggler-local-ai");
    crate::test_support::script(
        &program,
        &format!(
            "#!/bin/sh\ntouch '{}'\necho '{{\"kind\":\"hello\",\"protocol\":3,\"gpu\":true,\"sandboxed\":false}}'\ncat > /dev/null\n",
            marker.display()
        ),
    );
    let apple_helper = crate::test_support::script(
        &dir.path().join("apple-helper"),
        "#!/bin/sh\necho '{\"hello\":true,\"protocol\":2,\"available\":\"available\",\"context_size\":8192}'\ncat > /dev/null\n",
    );
    let (local_entry, installed) = installed_local();
    let engines = Registry::with(
        Apple::with_program(Some(apple_helper)),
        roomy_local(program, (dir.path().to_path_buf(), vec![installed])),
    );
    let offered = [
        entry(SYSTEM, Engine::AppleBuiltin, Verdict::Beta),
        local_entry.clone(),
    ];
    // Apple's model is ready, but Apple Intelligence reads as unavailable
    // to the recommendation, so with the stop on Automatic names the
    // downloaded model.
    let mac = roomy_m2_without_apple_ai();
    let beta = |job: Job| job == Job::Bot;
    let bot = |snapshot: &Snapshot| {
        let jobs = answer_for(
            &engines,
            &offered,
            std::slice::from_ref(&local_entry),
            Some(&mac),
            snapshot,
            &beta,
            &BTreeMap::new(),
        );
        jobs.into_iter()
            .find(|info| info.job == AiJob::Bot)
            .unwrap()
    };
    let stop_off = |flag: &Flag| flags::on_in(&stopped.effective, flag);

    // Stopped: nothing of the local engine runs or is offered.
    engines.probe(&stop_off);
    assert!(!marker.exists(), "a stopped engine's helper isn't started");
    assert_eq!(engines.stopped(&stop_off), [Engine::GgufLocal]);
    assert_eq!(stopped_formats(&stop_off), [Engine::GgufLocal]);
    assert!(
        engines
            .cards(&offered, &stop_off)
            .iter()
            .all(|card| card.model != LOCAL),
        "no card for a downloaded model"
    );
    let fallback = bot(&stopped);
    assert_eq!(fallback.state, AiJobState::Ready);
    assert_eq!(
        fallback.model_id.as_deref(),
        Some(SYSTEM),
        "Bot falls back to Apple's model"
    );
    assert_eq!(fallback.why, Some(AiJobWhy::Only));
    assert!(dir.path().exists(), "the installed file's folder stays");

    // The control: the same engines with the stop on.
    let compiled = Snapshot::default();
    engines.probe(&|flag: &Flag| flags::on_in(&compiled.effective, flag));
    assert!(
        marker.exists(),
        "with the stop on the probe starts the helper"
    );
    assert!(stopped_formats(&|_| true).is_empty());
    let local = bot(&compiled);
    assert_eq!(local.model_id.as_deref(), Some(LOCAL));
    assert_eq!(local.why, Some(AiJobWhy::Recommended));
    engines.release(crate::features::ai::broker::test_seal());
}
