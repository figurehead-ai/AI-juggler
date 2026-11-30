//! ADR-0041 §4: the scheduling rule. **Pure**: no I/O, no clock of its
//! own (now is passed in, in milliseconds on the broker's own monotonic
//! clock), no threads. The actor keeps each request's payload by its id
//! and asks this queue which one runs next.
//!
//! **The pick**, each time a generation ends or something arrives:
//! 1. lane 1 first, always; nothing ages past it;
//! 2. then lanes 2 to 4 by effective lane: waiting improves a request's
//!    lane by one step per [`AGE_STEP_ATTENTION_MS`] (lane 3) or
//!    [`AGE_STEP_BACKGROUND_MS`] (lane 4), never above lane 2;
//! 3. within one effective lane, by owner, round-robin (the owner served
//!    longest ago goes first; requests with no owner share one);
//! 4. then the warm model, up to [`STICKY_MAX`] jumps in a row (lane 1
//!    ignores it: a question for a cold model is taken next anyway);
//! 5. then the oldest (submit order).
//!
//! A request held by its lane's pause or rest ([`super::pause`]) is not a
//! candidate; it keeps its place and its deadline.

use std::collections::HashMap;

use super::Lane;

/// A lane 3 request ages one lane per 30 s.
pub const AGE_STEP_ATTENTION_MS: u64 = 30_000;

/// A lane 4 request ages one lane per 120 s: at most four minutes behind
/// a busy agent.
pub const AGE_STEP_BACKGROUND_MS: u64 = 120_000;

/// The warm model goes first at most this many times in a row over an
/// older request for another model.
pub const STICKY_MAX: u32 = 4;

/// One waiting request, as the rule sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The request's id (the actor keeps its payload under it).
    pub id: u64,
    /// Its lane.
    pub lane: Lane,
    /// The run it belongs to (one agent run, one sub-agent, one feed
    /// conversation); `None` shares the anonymous owner.
    pub owner: Option<String>,
    /// The model it would run on now (the router's answer at the last
    /// re-route, or its pin); `None` when no model can serve it now.
    pub model: Option<String>,
    /// When it was submitted.
    pub since_ms: u64,
    /// Past this it leaves, never started.
    pub deadline_ms: u64,
}

/// The effective lane of a request of `lane` that has waited `waited_ms`:
/// lanes 1 and 2 as they are; 3 and 4 one step better per age step, never
/// above lane 2.
#[must_use]
pub const fn effective(lane: Lane, waited_ms: u64) -> u8 {
    let step = match lane {
        Lane::Interactive | Lane::Agent => return lane.number(),
        Lane::Attention => AGE_STEP_ATTENTION_MS,
        Lane::Background => AGE_STEP_BACKGROUND_MS,
    };
    match (lane, waited_ms / step) {
        (_, 0) => lane.number(),
        (Lane::Background, 1) => 3,
        _ => 2,
    }
}

/// The waiting requests and what the rule remembers between picks.
#[derive(Debug, Default, Clone)]
pub struct Queue {
    entries: Vec<Entry>,
    /// Picks so far, the clock owners' turns are kept by.
    picks: u64,
    /// The pick at which each owner (per effective lane) was last served.
    served: HashMap<(u8, Option<String>), u64>,
    /// Warm-model jumps in a row.
    sticky: u32,
}

impl Queue {
    /// An empty queue.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a request at the back.
    pub fn push(&mut self, entry: Entry) {
        self.entries.push(entry);
    }

    /// How many wait.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Nothing waits.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Every waiting request, in submit order.
    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Takes request `id` out (a cancel); `None` when it isn't waiting.
    pub fn remove(&mut self, id: u64) -> Option<Entry> {
        let at = self.entries.iter().position(|e| e.id == id)?;
        Some(self.entries.remove(at))
    }

    /// Takes out every request whose deadline is at or before `now_ms`.
    pub fn expired(&mut self, now_ms: u64) -> Vec<Entry> {
        let (late, kept): (Vec<Entry>, Vec<Entry>) = std::mem::take(&mut self.entries)
            .into_iter()
            .partition(|e| e.deadline_ms <= now_ms);
        self.entries = kept;
        late
    }

    /// Sets each request's model to what `model` says now (the router at
    /// dispatch, ADR-0041 §3: a pick or a turned-off engine is seen at
    /// once).
    pub fn reroute(&mut self, model: &dyn Fn(&Entry) -> Option<String>) {
        for entry in &mut self.entries {
            entry.model = model(entry);
        }
    }

    /// The earliest deadline among the waiters: when the actor must wake
    /// to send a late one away.
    #[must_use]
    pub fn next_deadline(&self) -> Option<u64> {
        self.entries.iter().map(|e| e.deadline_ms).min()
    }

    /// Whether a request of one of `lanes` waits.
    #[must_use]
    pub fn waits_in(&self, lanes: &[Lane]) -> bool {
        self.entries.iter().any(|e| lanes.contains(&e.lane))
    }

    /// The next request to run, taken out of the queue: the rule above
    /// over the requests `held` doesn't hold back. `warm` is the model
    /// loaded now. `None` when nothing may run.
    pub fn pick(
        &mut self,
        now_ms: u64,
        warm: Option<&str>,
        held: &dyn Fn(&Entry) -> bool,
    ) -> Option<Entry> {
        let at = self.choose(now_ms, warm, held)?;
        let entry = self.entries.remove(at.index);
        self.picks += 1;
        self.served
            .insert((at.lane, entry.owner.clone()), self.picks);
        if at.jumped {
            self.sticky += 1;
        } else {
            self.sticky = 0;
        }
        Some(entry)
    }

    /// The pick order now, without taking anything (the status's waiting
    /// list): the order picks would take them in if nothing changed,
    /// held requests last in submit order.
    #[must_use]
    pub fn order(
        &self,
        now_ms: u64,
        warm: Option<&str>,
        held: &dyn Fn(&Entry) -> bool,
    ) -> Vec<Entry> {
        let mut sim = self.clone();
        let mut out = Vec::with_capacity(sim.entries.len());
        while let Some(next) = sim.pick(now_ms, warm, held) {
            out.push(next);
        }
        out.extend(sim.entries);
        out
    }

    fn choose(
        &self,
        now_ms: u64,
        warm: Option<&str>,
        held: &dyn Fn(&Entry) -> bool,
    ) -> Option<Choice> {
        let candidates: Vec<(usize, &Entry, u8)> = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| !held(e))
            .map(|(i, e)| (i, e, effective(e.lane, now_ms.saturating_sub(e.since_ms))))
            .collect();
        // 1–2: the best effective lane (lane 1 is only ever lane 1).
        let lane = candidates.iter().map(|(_, _, lane)| *lane).min()?;
        let in_lane: Vec<&(usize, &Entry, u8)> =
            candidates.iter().filter(|(_, _, l)| *l == lane).collect();
        // 3: the owner served longest ago (never served first), ties to
        // the owner whose oldest request is oldest.
        let owner = in_lane
            .iter()
            .min_by_key(|(i, e, _)| {
                let served = self
                    .served
                    .get(&(lane, e.owner.clone()))
                    .copied()
                    .unwrap_or(0);
                (served, *i)
            })
            .map(|(_, e, _)| e.owner.clone())?;
        let theirs: Vec<&&(usize, &Entry, u8)> = in_lane
            .iter()
            .filter(|(_, e, _)| e.owner == owner)
            .collect();
        // 5: the oldest (entries are kept in submit order).
        let oldest = theirs.first().map(|(i, _, _)| *i)?;
        // 4: the warm model, unless lane 1 or the run of jumps is spent.
        if lane > Lane::Interactive.number()
            && self.sticky < STICKY_MAX
            && let Some(warm) = warm
            && let Some((i, _, _)) = theirs
                .iter()
                .find(|(_, e, _)| e.model.as_deref() == Some(warm))
            && *i != oldest
        {
            return Some(Choice {
                index: *i,
                lane,
                jumped: true,
            });
        }
        Some(Choice {
            index: oldest,
            lane,
            jumped: false,
        })
    }
}

/// What [`Queue::choose`] picked.
struct Choice {
    index: usize,
    lane: u8,
    /// The warm model jumped an older request.
    jumped: bool,
}

#[cfg(test)]
#[path = "queue_tests.rs"]
mod tests;
