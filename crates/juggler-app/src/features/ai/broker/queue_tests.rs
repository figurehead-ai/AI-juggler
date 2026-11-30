//! ADR-0041 §11: the pure rule, by example and by property.

use proptest::prelude::*;

use super::*;

const DAY: u64 = 86_400_000;

fn entry(id: u64, lane: Lane, since_ms: u64) -> Entry {
    Entry {
        id,
        lane,
        owner: None,
        model: Some("m".to_owned()),
        since_ms,
        deadline_ms: since_ms + DAY,
    }
}

fn owned(id: u64, lane: Lane, owner: &str, since_ms: u64) -> Entry {
    Entry {
        owner: Some(owner.to_owned()),
        ..entry(id, lane, since_ms)
    }
}

fn on(id: u64, lane: Lane, model: &str, since_ms: u64) -> Entry {
    Entry {
        model: Some(model.to_owned()),
        ..entry(id, lane, since_ms)
    }
}

fn none(_: &Entry) -> bool {
    false
}

fn ids(queue: &mut Queue, now: u64, warm: Option<&str>) -> Vec<u64> {
    let mut out = Vec::new();
    while let Some(next) = queue.pick(now, warm, &none) {
        out.push(next.id);
    }
    out
}

#[test]
fn lanes_go_in_order_and_ties_by_submit_order() {
    let mut q = Queue::new();
    q.push(entry(1, Lane::Background, 0));
    q.push(entry(2, Lane::Attention, 1));
    q.push(entry(3, Lane::Agent, 2));
    q.push(entry(4, Lane::Interactive, 3));
    q.push(entry(5, Lane::Interactive, 4));
    assert_eq!(ids(&mut q, 10, None), vec![4, 5, 3, 2, 1]);
}

#[test]
fn a_question_jumps_a_full_background_queue() {
    let mut q = Queue::new();
    for id in 0..30 {
        q.push(entry(id, Lane::Background, id));
    }
    q.push(entry(99, Lane::Interactive, 100));
    assert_eq!(q.pick(101, Some("m"), &none).map(|e| e.id), Some(99));
}

#[test]
fn effective_lanes_age_and_stop_at_two() {
    assert_eq!(effective(Lane::Interactive, DAY), 1);
    assert_eq!(effective(Lane::Agent, DAY), 2);
    assert_eq!(effective(Lane::Attention, 29_999), 3);
    assert_eq!(effective(Lane::Attention, 30_000), 2);
    assert_eq!(effective(Lane::Attention, DAY), 2);
    assert_eq!(effective(Lane::Background, 119_999), 4);
    assert_eq!(effective(Lane::Background, 120_000), 3);
    assert_eq!(effective(Lane::Background, 240_000), 2);
    assert_eq!(effective(Lane::Background, DAY), 2);
}

#[test]
fn lane_four_ages_but_never_passes_lane_one() {
    let mut q = Queue::new();
    q.push(entry(1, Lane::Background, 0));
    q.push(entry(2, Lane::Agent, 200_000));
    q.push(entry(3, Lane::Interactive, 300_000));
    // At 300 s the lane 4 request is lane 2 and older than the agent step:
    // it goes before the step, never before the question.
    assert_eq!(ids(&mut q, 300_000, None), vec![3, 1, 2]);
    // Before it aged, the agent step goes first.
    let mut q = Queue::new();
    q.push(entry(1, Lane::Background, 0));
    q.push(entry(2, Lane::Agent, 1));
    assert_eq!(ids(&mut q, 239_999, None), vec![2, 1]);
}

#[test]
fn owners_take_turns() {
    let mut q = Queue::new();
    for n in 0..3 {
        q.push(owned(n, Lane::Agent, "a", n));
    }
    for n in 10..13 {
        q.push(owned(n, Lane::Agent, "b", n));
    }
    q.push(owned(20, Lane::Agent, "c", 20));
    // One long run can't starve another: a, b, c, then a, b, a, b.
    assert_eq!(ids(&mut q, 100, None), vec![0, 10, 20, 1, 11, 2, 12]);
}

#[test]
fn the_warm_model_goes_first_up_to_four() {
    let mut q = Queue::new();
    let mut id = 0;
    for _ in 0..3 {
        q.push(on(id, Lane::Background, "cold", id));
        id += 1;
    }
    for _ in 0..6 {
        q.push(on(id, Lane::Background, "warm", id));
        id += 1;
    }
    // Four warm jumps, then the oldest (cold), then warm again.
    assert_eq!(
        ids(&mut q, 100, Some("warm")),
        vec![3, 4, 5, 6, 0, 7, 8, 1, 2]
    );
}

#[test]
fn lane_one_takes_a_cold_model() {
    let mut q = Queue::new();
    q.push(on(1, Lane::Interactive, "cold", 0));
    q.push(on(2, Lane::Interactive, "warm", 1));
    assert_eq!(q.pick(5, Some("warm"), &none).map(|e| e.id), Some(1));
}

#[test]
fn held_requests_keep_their_place() {
    let mut q = Queue::new();
    q.push(entry(1, Lane::Background, 0));
    q.push(entry(2, Lane::Attention, 1));
    let hold_four = |e: &Entry| e.lane == Lane::Background;
    assert_eq!(q.pick(5, None, &hold_four).map(|e| e.id), Some(2));
    assert_eq!(q.pick(5, None, &hold_four), None);
    assert_eq!(q.len(), 1);
    assert_eq!(q.pick(5, None, &none).map(|e| e.id), Some(1));
}

#[test]
fn late_and_cancelled_waiters_leave() {
    let mut q = Queue::new();
    q.push(Entry {
        deadline_ms: 50,
        ..entry(1, Lane::Background, 0)
    });
    q.push(entry(2, Lane::Background, 0));
    q.push(entry(3, Lane::Background, 0));
    assert_eq!(q.next_deadline(), Some(50));
    assert_eq!(q.remove(2).map(|e| e.id), Some(2));
    assert_eq!(q.remove(2), None);
    let late = q.expired(50);
    assert_eq!(late.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1]);
    assert_eq!(ids(&mut q, 60, None), vec![3]);
}

#[test]
fn the_order_is_the_pick_order_without_taking() {
    let mut q = Queue::new();
    q.push(entry(1, Lane::Background, 0));
    q.push(entry(2, Lane::Interactive, 1));
    q.push(entry(3, Lane::Attention, 2));
    let order: Vec<u64> = q.order(5, None, &none).iter().map(|e| e.id).collect();
    assert_eq!(order, vec![2, 3, 1]);
    assert_eq!(q.len(), 3);
}

#[test]
fn rerouting_sets_each_model() {
    let mut q = Queue::new();
    q.push(entry(1, Lane::Background, 0));
    q.reroute(&|e| (e.id == 1).then(|| "other".to_owned()));
    assert_eq!(q.entries()[0].model.as_deref(), Some("other"));
}

/// An arrival in a property's run: when, which lane, which owner.
fn arrival() -> impl Strategy<Value = (u64, u8, u8)> {
    (0_u64..600_000, 1_u8..=4, 0_u8..3)
}

proptest! {
    /// Over random arrivals: a lane 1 request is never passed, and the
    /// pick always has the best effective lane of the candidates.
    #[test]
    fn the_pick_has_the_best_effective_lane(
        arrivals in proptest::collection::vec(arrival(), 1..60),
        now in 0_u64..900_000,
    ) {
        let mut q = Queue::new();
        for (id, (at, lane, owner)) in arrivals.iter().enumerate() {
            let at = (*at).min(now);
            q.push(owned(id as u64, Lane::of_number(*lane).unwrap(), &owner.to_string(), at));
        }
        while !q.is_empty() {
            let best = q
                .entries()
                .iter()
                .map(|e| effective(e.lane, now - e.since_ms))
                .min()
                .unwrap();
            let picked = q.pick(now, Some("m"), &none).unwrap();
            prop_assert_eq!(effective(picked.lane, now - picked.since_ms), best);
            if q.entries().iter().any(|e| e.lane == Lane::Interactive) {
                prop_assert_eq!(picked.lane, Lane::Interactive);
            }
        }
    }

    /// With lanes 1 and 2 empty and the model keeping up (at most one
    /// arrival per two generations), no request waits past its aging
    /// bound (lane 3: 30 s; lane 4: 240 s) plus one generation.
    #[test]
    fn no_request_waits_past_its_aging_bound(
        lanes in proptest::collection::vec(3_u8..=4, 1..200),
        gaps in proptest::collection::vec(2_000_u64..6_000, 200),
    ) {
        const GEN: u64 = 1_000;
        let mut arrivals = Vec::new();
        let mut at = 0;
        for (n, lane) in lanes.iter().enumerate() {
            at += gaps[n];
            arrivals.push((n as u64, Lane::of_number(*lane).unwrap(), at));
        }
        let mut q = Queue::new();
        let mut next = 0;
        let mut now = 0;
        while next < arrivals.len() || !q.is_empty() {
            while next < arrivals.len() && arrivals[next].2 <= now {
                let (id, lane, at) = arrivals[next];
                q.push(entry(id, lane, at));
                next += 1;
            }
            if let Some(picked) = q.pick(now, Some("m"), &none) {
                let bound = match picked.lane {
                    Lane::Attention => AGE_STEP_ATTENTION_MS,
                    _ => 2 * AGE_STEP_BACKGROUND_MS,
                };
                prop_assert!(now - picked.since_ms <= bound + GEN, "{picked:?} at {now}");
                now += GEN;
            } else {
                now = arrivals.get(next).map_or(now, |a| a.2);
            }
        }
    }

    /// Owners in one lane take turns: between two picks of one owner,
    /// every other owner with a request waiting since before the first is
    /// picked once.
    #[test]
    fn owners_never_starve(counts in proptest::collection::vec(1_usize..8, 2..5)) {
        let mut q = Queue::new();
        let mut id = 0;
        for (owner, count) in counts.iter().enumerate() {
            for _ in 0..*count {
                q.push(owned(id, Lane::Agent, &owner.to_string(), id));
                id += 1;
            }
        }
        let mut picked = Vec::new();
        while let Some(next) = q.pick(1_000, None, &none) {
            picked.push(next.owner.unwrap());
        }
        // While every owner still has work, a round holds each once.
        let rounds = counts.iter().min().copied().unwrap();
        let owners = counts.len();
        for round in picked.chunks(owners).take(rounds) {
            let mut seen: Vec<&String> = round.iter().collect();
            seen.sort();
            seen.dedup();
            prop_assert_eq!(seen.len(), owners);
        }
    }
}
