//! The memory score (0.5.7, ADR-0038, 2026-12-07 amendment): importance and the
//! strength of an outcome beside time and use, ranking and tiers alike.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::float_cmp,
    missing_docs,
    reason = "tests: a failed step fails the test"
)]

mod common;

use common::db;
use gyrus::dream::{self, DreamOpts};
use gyrus::{
    Authority, Batch, Error, Graph, KindSpec, Label, NewNode, NodeEntry, Op, Pack, Refusal, Tier,
    TierRules, score,
};

const DAY: i64 = 86_400_000;
const NOW: i64 = 400 * DAY;

fn pack() -> Pack {
    let tiers = TierRules::default();
    Pack::builder()
        .kind(KindSpec::new("note").half_life(30.0).tiers(tiers).rated())
        .kind(
            KindSpec::new("click")
                .half_life(30.0)
                .tiers(tiers)
                .importance(0.1),
        )
        .kind(KindSpec::new("session").tiers(tiers).not_searchable())
        .kind(
            KindSpec::new("account")
                .tiers(tiers)
                .not_searchable()
                .pointer()
                .rated(),
        )
        .build()
        .unwrap()
}

fn note(key: &str, days_ago: i64) -> NewNode {
    NewNode::new(
        "note",
        key,
        Label::Trusted(format!("about {key}")),
        NOW - days_ago * DAY,
    )
}

fn graph() -> (common::Db, Graph) {
    let db = db();
    let graph = Graph::new(pack());
    graph.build(&db.conn).unwrap();
    (db, graph)
}

fn write(graph: &Graph, db: &common::Db, batch: &Batch) {
    graph.write(&db.conn, batch, NOW).unwrap();
}

fn dreamed(graph: &Graph, db: &common::Db) -> dream::DreamCounts {
    let snap = graph.snapshot().unwrap();
    let planned = dream::plan(&db.conn, &snap, graph.pack(), &DreamOpts::new(NOW, 500)).unwrap();
    drop(snap);
    graph.write(&db.conn, &planned.batch, NOW).unwrap();
    planned.counts
}

fn entry(graph: &Graph, key: &str) -> NodeEntry {
    let snap = graph.snapshot().unwrap();
    snap.node(snap.id_of(key).unwrap()).unwrap().clone()
}

fn reinforce(key: &str, intensity: f32, valence: i8) -> Op {
    Op::Reinforce {
        key: key.to_owned(),
        intensity,
        valence,
        at: None,
    }
}

#[test]
fn one_intense_failure_goes_to_long() {
    let (db, graph) = graph();
    let mut b = Batch::new();
    b.node(note("note:release", 0))
        .op(reinforce("note:release", 0.9, -1));
    write(&graph, &db, &b);
    let counts = dreamed(&graph, &db);
    let release = entry(&graph, "note:release");
    assert_eq!(release.tier, Tier::Long, "{counts:?}");
    assert_eq!((release.intensity, release.valence), (0.9, -1));
    assert_eq!(counts.engrained, 1);
    // A success as strong engrains alike: failures don't weigh more.
    let mut b = Batch::new();
    b.node(note("note:shipped", 0))
        .op(reinforce("note:shipped", 0.9, 1));
    write(&graph, &db, &b);
    dreamed(&graph, &db);
    assert_eq!(entry(&graph, "note:shipped").tier, Tier::Long);
}

#[test]
fn a_repeat_of_the_same_outcome_engrains_it_further() {
    let (db, graph) = graph();
    let mut b = Batch::new();
    b.node(note("note:ci_twice", 0))
        .node(note("note:ci_four", 0));
    for _ in 0..2 {
        b.op(reinforce("note:ci_twice", 0.3, -1));
    }
    for _ in 0..4 {
        b.op(reinforce("note:ci_four", 0.3, -1));
    }
    write(&graph, &db, &b);
    // 0.3, then 0.3 + 0.3 × 0.7 = 0.51, …, 1 − 0.7⁴ = 0.76.
    assert!((entry(&graph, "note:ci_twice").intensity - 0.51).abs() < 1e-4);
    assert!(entry(&graph, "note:ci_four").intensity >= score::ENGRAIN_LONG);
    dreamed(&graph, &db);
    assert_eq!(entry(&graph, "note:ci_twice").tier, Tier::Mid);
    assert_eq!(entry(&graph, "note:ci_four").tier, Tier::Long);
}

#[test]
fn many_trivial_clicks_stay_short() {
    let (db, graph) = graph();
    let mut b = Batch::new();
    b.node(NewNode::new(
        "click",
        "click:readme",
        Label::Trusted("opened a readme".into()),
        NOW,
    ));
    for _ in 0..50 {
        b.op(reinforce("click:readme", 0.1, 0));
    }
    for n in 0..30 {
        b.node(NewNode::new(
            "click",
            &format!("click:{n}"),
            Label::Trusted(format!("opened file {n}")),
            NOW,
        ))
        .op(reinforce(&format!("click:{n}"), 0.05, 0));
    }
    write(&graph, &db, &b);
    let readme = entry(&graph, "click:readme");
    assert_eq!(readme.intensity, 0.1, "trivial repeats never add");
    let counts = dreamed(&graph, &db);
    assert_eq!(counts.promoted, 0, "{counts:?}");
    let snap = graph.snapshot().unwrap();
    for id in snap.ids() {
        assert_eq!(snap.node(id).unwrap().tier, Tier::Short);
    }
}

#[test]
fn fading_curves_by_importance_and_intensity() {
    let (db, graph) = graph();
    let mut b = Batch::new();
    for days in [40, 70] {
        b.node(NewNode {
            tier: Tier::Long,
            ..note(&format!("note:plain_{days}"), days)
        })
        .node(NewNode {
            tier: Tier::Long,
            importance: Some(0.9),
            ..note(&format!("note:important_{days}"), days)
        })
        .node(NewNode {
            tier: Tier::Long,
            intensity: 0.9,
            valence: -1,
            ..note(&format!("note:intense_{days}"), days)
        });
    }
    write(&graph, &db, &b);
    let pack = pack();
    // The curves (0.5.10: an outcome fades over the node's half-life): 30
    // days after an outcome of 0.9 it is 0.45, so the half-life is
    // stretched 1.9×; an important node starts higher and holds its
    // priority twice as long.
    let plain = entry(&graph, "note:plain_40");
    let intense = entry(&graph, "note:intense_40");
    let important = entry(&graph, "note:important_40");
    let at30 = |e: &NodeEntry| score::recency(&pack, e, e.as_of + 30 * DAY);
    assert!((at30(&plain) - 0.5).abs() < 1e-9);
    assert!((at30(&intense) - 0.5f64.powf(1.0 / 1.9)).abs() < 1e-6);
    assert!(score::score(&pack, &important, NOW) > score::score(&pack, &plain, NOW));
    assert!(score::score(&pack, &intense, NOW) > score::score(&pack, &plain, NOW));
    assert_eq!(score::hold_days(&pack, &plain, 30.0, NOW), 30.0);
    assert_eq!(score::hold_days(&pack, &important, 30.0, NOW), 60.0);
    // 40 days on, 0.9 × 0.5^(4/3) ≈ 0.357 is left: × 1.714.
    let held = score::hold_days(&pack, &intense, 30.0, NOW);
    assert!((held - 51.43).abs() < 0.01, "{held}");
    dreamed(&graph, &db);
    let tier = |key: &str| {
        let e = entry(&graph, key);
        (e.tier, e.priority)
    };
    // Idle 40 days: the plain one fades; the important and intense hold.
    assert_eq!(tier("note:plain_40"), (Tier::Mid, 0));
    assert_eq!(tier("note:important_40"), (Tier::Long, 1));
    assert_eq!(tier("note:intense_40"), (Tier::Long, 1));
    // Idle 70: the important one fades too, and so does the intense one:
    // its outcome has calmed to 0.18 (it no longer holds it 84 days).
    assert_eq!(tier("note:important_70"), (Tier::Mid, 0));
    assert_eq!(tier("note:intense_70"), (Tier::Mid, 0));
}

#[test]
fn tiers_move_with_hysteresis() {
    let (db, graph) = graph();
    let mut b = Batch::new();
    // Between the lines (score ≈ 0.67): idle past its demote time, a long
    // node stays long (below 0.7 it would never have been promoted).
    b.node(NewNode {
        tier: Tier::Long,
        importance: Some(0.65),
        ..note("note:between", 35)
    });
    write(&graph, &db, &b);
    let id = graph.snapshot().unwrap().id_of("note:between").unwrap();
    graph.touch(&[id; 20]);
    graph.flush_uses(&db.conn, NOW - 35 * DAY).unwrap();
    let before = entry(&graph, "note:between");
    let s = score::score(&pack(), &before, NOW);
    assert!((score::DOWN_LONG..score::UP_LONG).contains(&s), "score {s}");
    dreamed(&graph, &db);
    assert_eq!(entry(&graph, "note:between").tier, Tier::Long);
    dreamed(&graph, &db);
    assert_eq!(entry(&graph, "note:between").tier, Tier::Long, "no flap");
}

#[test]
fn what_the_user_stated_is_never_scored_down() {
    let (db, graph) = graph();
    let mut b = Batch::new();
    b.node(NewNode {
        tier: Tier::Mid,
        priority: 2,
        authority: Authority::User,
        ..note("note:told", 300)
    });
    write(&graph, &db, &b);
    let told = entry(&graph, "note:told");
    assert_eq!(score::importance(&pack(), &told), 1.0);
    // The model never rates it down.
    let mut rate = Batch::new();
    rate.op(Op::Rate {
        key: "note:told".into(),
        importance: 0.1,
        reason: "a guess".into(),
    });
    assert!(matches!(
        graph.write(&db.conn, &rate, NOW),
        Err(Error::Refused(Refusal::LowerAuthority))
    ));
    dreamed(&graph, &db);
    let after = entry(&graph, "note:told");
    assert_eq!(
        (after.tier, after.priority, after.archived),
        (Tier::Mid, 2, false)
    );
    // A strong outcome may still raise it.
    let mut b = Batch::new();
    b.op(reinforce("note:told", 0.9, 1));
    write(&graph, &db, &b);
    dreamed(&graph, &db);
    assert_eq!(entry(&graph, "note:told").tier, Tier::Long);
    let snap = graph.snapshot().unwrap();
    assert_eq!(
        dream::to_rate(&snap, graph.pack(), 0, 10).0,
        Vec::<i64>::new()
    );
}

#[test]
fn the_models_rating_stands_and_is_asked_once() {
    let (db, graph) = graph();
    let mut b = Batch::new();
    b.node(note("note:a", 1))
        .node(note("note:b", 1))
        .node(note("note:c", 1))
        .node(NewNode::new("session", "session:x", Label::none(), NOW));
    write(&graph, &db, &b);
    let snap = graph.snapshot().unwrap();
    let (first, next) = dream::to_rate(&snap, graph.pack(), 0, 2);
    assert_eq!(first.len(), 2, "rated kinds only: sessions aren't");
    let (rest, done) = dream::to_rate(&snap, graph.pack(), next.unwrap(), 2);
    assert_eq!((rest.len(), done), (1, None));
    drop(snap);
    let mut rate = Batch::new();
    rate.op(Op::Rate {
        key: "note:a".into(),
        importance: 0.8,
        reason: "the release it blocked".into(),
    });
    write(&graph, &db, &rate);
    // A later write's rule never replaces the model's judgement.
    let mut b = Batch::new();
    b.node(NewNode {
        importance: Some(0.2),
        ..note("note:a", 0)
    });
    write(&graph, &db, &b);
    let a = entry(&graph, "note:a");
    assert_eq!((a.importance, a.rated), (Some(0.8), true));
    let row =
        gyrus::store::node_by_id(&db.conn, graph.snapshot().unwrap().id_of("note:a").unwrap())
            .unwrap()
            .unwrap();
    assert_eq!(row.matters, "the release it blocked");
    let snap = graph.snapshot().unwrap();
    assert_eq!(dream::to_rate(&snap, graph.pack(), 0, 10).0.len(), 2);
    // A reason past its bound is refused.
    let mut long = Batch::new();
    long.op(Op::Rate {
        key: "note:b".into(),
        importance: 0.5,
        reason: "x".repeat(gyrus::types::MATTERS_MAX + 1),
    });
    assert!(matches!(
        graph.write(&db.conn, &long, NOW),
        Err(Error::Refused(Refusal::Bounds))
    ));
}

#[test]
fn what_mattered_ranks_above_what_was_merely_recent() {
    let (db, graph) = graph();
    let mut b = Batch::new();
    b.node(NewNode {
        importance: Some(0.9),
        ..note("note:mattered", 60)
    })
    .node(NewNode {
        importance: Some(0.05),
        ..note("note:opened", 0)
    });
    write(&graph, &db, &b);
    let pack = pack();
    let mattered = gyrus::ops::node_factor(&pack, &entry(&graph, "note:mattered"), NOW);
    let opened = gyrus::ops::node_factor(&pack, &entry(&graph, "note:opened"), NOW);
    assert!(mattered > opened, "{mattered} vs {opened}");
}

/// An outcome read late (the upkeep's first pass over weeks of notices)
/// counts by when it happened: as of that time, never fresher, and its
/// strength discounted by its age over the kind's half-life, so a failure
/// a day ago engrains and the same failure three months ago doesn't; a
/// time ahead of the write's is the write's.
#[test]
fn an_old_outcome_read_late_counts_by_when_it_happened() {
    let (db, graph) = graph();
    let mut b = Batch::new();
    b.node(note("old", 0)).node(note("recent", 0));
    for (key, days_ago) in [("old", 90), ("recent", 1)] {
        b.op(Op::Reinforce {
            key: key.into(),
            intensity: 0.8,
            valence: -1,
            at: Some(NOW - days_ago * DAY),
        });
    }
    write(&graph, &db, &b);
    // note's half-life is 30 days: 90 days old is an eighth (0.1), one
    // day old nearly all (0.78).
    let old = entry(&graph, "old");
    assert!((old.intensity - 0.1).abs() < 1e-3, "{}", old.intensity);
    let recent = entry(&graph, "recent");
    assert!(
        recent.intensity > score::ENGRAIN_LONG,
        "{}",
        recent.intensity
    );
    dreamed(&graph, &db);
    assert_eq!(
        entry(&graph, "old").tier,
        Tier::Short,
        "an old failure stays"
    );
    assert_eq!(
        entry(&graph, "recent").tier,
        Tier::Long,
        "a recent one engrains"
    );
    // The node's own time: written now, so as of now; never ahead of it.
    let mut ahead = Batch::new();
    ahead.op(Op::Reinforce {
        key: "old".into(),
        intensity: 0.5,
        valence: -1,
        at: Some(NOW + DAY),
    });
    write(&graph, &db, &ahead);
    assert_eq!(entry(&graph, "old").as_of, NOW, "never ahead of the write");
    // A node seen long ago keeps that time when an old outcome is read.
    let mut seen = Batch::new();
    seen.node(note("seen", 60)).op(Op::Reinforce {
        key: "seen".into(),
        intensity: 0.5,
        valence: -1,
        at: Some(NOW - 50 * DAY),
    });
    write(&graph, &db, &seen);
    assert_eq!(entry(&graph, "seen").as_of, NOW - 50 * DAY);
}

/// Bot memory v2 (0.5.10): a pointer (a thing its host reads live) carries
/// no outcome of its own. An outcome written on it, or reinforced, is
/// refused; one stored before is cleared by the idle pass, which leaves
/// its tier alone; it is never offered for rating.
#[test]
fn a_pointer_carries_no_outcome_of_its_own() {
    let (db, graph) = graph();
    let mut b = Batch::new();
    b.node(NewNode::new("account", "account:work", Label::none(), NOW));
    write(&graph, &db, &b);
    let mut hit = Batch::new();
    hit.op(reinforce("account:work", 0.9, -1));
    assert!(matches!(
        graph.write(&db.conn, &hit, NOW),
        Err(Error::Refused(Refusal::Pointer))
    ));
    let mut scored = Batch::new();
    scored.node(NewNode {
        intensity: 0.8,
        valence: 1,
        ..NewNode::new("account", "account:home", Label::none(), NOW)
    });
    assert!(matches!(
        graph.write(&db.conn, &scored, NOW),
        Err(Error::Refused(Refusal::Pointer))
    ));
    // One stored by an older build (straight in SQLite) is cleared.
    db.conn
        .execute(
            "UPDATE gyrus_nodes SET intensity = 0.9, valence = 1 WHERE key = 'account:work'",
            [],
        )
        .unwrap();
    graph.build(&db.conn).unwrap();
    let before = entry(&graph, "account:work");
    assert_eq!(score::intensity_now(graph.pack(), &before, NOW), 0.0);
    let counts = dreamed(&graph, &db);
    assert_eq!(counts.settled, 1, "{counts:?}");
    let after = entry(&graph, "account:work");
    assert_eq!((after.intensity, after.valence), (0.0, 0));
    assert_eq!(after.tier, before.tier, "a pointer keeps its tier");
    let snap = graph.snapshot().unwrap();
    let (asked, _) = dream::to_rate(&snap, graph.pack(), 0, 10);
    assert!(asked.is_empty(), "a pointer is never rated");
}

/// An outcome fades over the node's own half-life (an event kind's, props
/// `half_life`), and a repeat adds to what is left of it; once it has
/// calmed, the idle pass clears it.
#[test]
fn an_outcome_fades_by_the_nodes_own_half_life() {
    let (db, graph) = graph();
    let mut b = Batch::new();
    b.node(NewNode {
        props: serde_json::json!({ "half_life": 7.0 }),
        ..note("note:weekly", 14)
    })
    .node(note("note:monthly", 14));
    for key in ["note:weekly", "note:monthly"] {
        b.op(Op::Reinforce {
            key: key.into(),
            intensity: 0.8,
            valence: -1,
            at: Some(NOW - 14 * DAY),
        });
    }
    write(&graph, &db, &b);
    let pack = graph.pack().clone();
    let weekly = entry(&graph, "note:weekly");
    assert_eq!(weekly.half_life, Some(7.0));
    // Stored as it was then; read 14 days on, halved twice by its own
    // half-life, the other by its kind's 30 days.
    assert_eq!(weekly.intensity, 0.8);
    let w = score::intensity_now(&pack, &weekly, NOW);
    assert!((w - 0.2).abs() < 1e-3, "{w}");
    let monthly = entry(&graph, "note:monthly");
    let fourteen = 0.8 * 0.5f32.powf(14.0 / 30.0);
    assert!((score::intensity_now(&pack, &monthly, NOW) - fourteen).abs() < 1e-3);
    // As of now, 14 more days: halved twice more for the weekly one.
    let later = NOW + 14 * DAY;
    let w = score::intensity_now(&pack, &weekly, later);
    assert!((w - 0.05).abs() < 1e-3, "{w}");
    // A repeat adds to what is left: 0.05 + 0.8 × 0.95 = 0.81.
    let mut again = Batch::new();
    again.op(reinforce("note:weekly", 0.8, -1));
    graph.write(&db.conn, &again, later).unwrap();
    let repeated = entry(&graph, "note:weekly");
    assert!(
        (repeated.intensity - 0.81).abs() < 1e-3,
        "{}",
        repeated.intensity
    );
    // Two months of quiet: calmed below the line, it is cleared.
    let quiet = later + 60 * DAY;
    let snap = graph.snapshot().unwrap();
    let planned = dream::plan(&db.conn, &snap, &pack, &DreamOpts::new(quiet, 500)).unwrap();
    drop(snap);
    assert!(
        planned
            .batch
            .ops
            .iter()
            .any(|op| matches!(op, Op::Settle { key } if key == "note:weekly")),
        "{:?}",
        planned.batch.ops
    );
}

/// A consolidated memory is removed as a forget removes it, links and
/// all; what the user stated never is.
#[test]
fn remove_deletes_a_node_with_its_links_but_never_what_the_user_said() {
    let (db, graph) = graph();
    let mut b = Batch::new();
    b.node(note("note:old_day", 0)).node(NewNode {
        authority: Authority::User,
        ..note("note:told", 0)
    });
    write(&graph, &db, &b);
    let mut gone = Batch::new();
    gone.op(Op::Remove {
        key: "note:old_day".into(),
    });
    write(&graph, &db, &gone);
    assert!(graph.snapshot().unwrap().id_of("note:old_day").is_none());
    let count: i64 = db
        .conn
        .query_row(
            "SELECT COUNT(*) FROM gyrus_nodes WHERE key = 'note:old_day'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 0);
    let mut told = Batch::new();
    told.op(Op::Remove {
        key: "note:told".into(),
    });
    assert!(matches!(
        graph.write(&db.conn, &told, NOW),
        Err(Error::Refused(Refusal::LowerAuthority))
    ));
}
