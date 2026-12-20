//! Bot v3 Phase 1, slice 1 (D-200): **the gate's first fixture** as a
//! persona of the bank, so must-pass rows 74 and 76 to 87, which name it,
//! run scored like every other row. Before this they named a fixture the
//! bank didn't know, and dropped out with no word: about a dozen rows the
//! gate never asked. It is the real-model gate's own counting fixture
//! with the capability records (`real_model_tests::count_state`,
//! `capability_fixture::seed`); its truth is `docs/qa/evidence/AJ-E3829/
//! truth.md`, Fixtures A and B.

use super::Fixture;

pub(super) fn build() -> Fixture {
    // 0.5.11 (D-200): the run's clock (its truth judges the time by the
    // run facts), before anything reads it.
    let (clock, now) = super::pin_clock(super::RUN_CLOCK);
    let (dir, state) = crate::features::bot::real_model_tests::count_state();
    crate::features::subagents::count::tick(&state);
    crate::features::bot::capability_fixture::seed(&state, dir.path());
    let sessions = [("web", "s-web"), ("api", "s-api")]
        .into_iter()
        .map(|(name, id)| (name.to_owned(), id.to_owned()))
        .collect();
    Fixture {
        persona: "gate",
        spec_now: "the run's now (no clock)",
        _dir: dir,
        state,
        now,
        anchors: Vec::new(),
        sessions,
        pools: std::collections::BTreeMap::new(),
        notes: vec!["the real-model gate's counting fixture with the capability records (truth.md, Fixtures A and B)".to_owned()],
        _clock: clock,
    }
}
