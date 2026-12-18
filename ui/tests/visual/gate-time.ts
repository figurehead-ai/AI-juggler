// The local container gates (scripts/visual_gate.sh and
// scripts/a11y_gate_container.sh, the full preflight's) run CI's amd64
// image emulated on a shared Mac, where a busy hour timed scans out at
// random (0.5.10's full preflight: 13 timeouts, no failure of the app).
// They set AIJ_GATE_LOCAL=1: every time limit is 3× and a failed test is
// tried once more (Playwright lists it as flaky; failing twice still
// fails). GitHub's CI sets nothing: its limits and its no-retry rule stay.
export const GATE_LOCAL = process.env.AIJ_GATE_LOCAL === "1";

/** 3 under the local container gates, else 1. */
const GATE_SLOW = GATE_LOCAL ? 3 : 1;

/** A time limit in ms, scaled for the local container gates. */
export const gateTime = (ms: number): number => ms * GATE_SLOW;
