"""measure_heldout_eval4.py: eval-4's excerpt over AJ-E3831's held-out lab turns (AJ-E3708 R6d), aggregate numbers only.

The turns are v14's reading of the lab-recorded held-out set (`../v14-results/heldout-out/apple-off.json`, the `view` rows; the
lab's raw transcripts are gone, never a real session). The yardsticks match the Rust measurement
(`feed::excerpt_text::tests::measure_the_held_out_lab_turns`), as AJ-E3708 states them:
- a caveat kind the text states that no shown line carries is dropped (R6);
- a failure is lost when the turn failed (R6c), or its facts are unknown and a sentence reports one (R6a), and no shown line
  reports it and the excerpt isn't flagged for the facts line; "text failures" also counts, apart, every turn with a sentence the
  structure rule reads as a failure, calm turns included (often the bug the turn fixed);
- a question is lost when the turn asks (the review's question, or a sentence that asks) and no shown line asks.
No rule is tuned here.

    python3 measure_heldout_eval4.py [rows.json]      (another lab set's `view` rows, the same shape)
"""
import json, os, sys
import gate, gate_v4

ROWS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "v14-results", "heldout-out", "apple-off.json")

def main(path=ROWS):
    rows = json.load(open(path, encoding="utf-8"))
    n = caveats = dropped = failures = lost_f = questions = lost_q = text_f = text_unshown = 0
    lines = [0] * 5
    for row in rows:
        v = row.get("view") or {}
        if not v.get("messages"):
            continue
        cleaned = gate.prepare(v["messages"][-1])["cleaned"]
        failed = bool(v.get("failed")); question = v.get("question")
        known = failed or question is not None or bool(v["calls"]["by_tool"]) or v.get("changes") is not None
        level = "L3" if failed else "L2" if question else "L1"
        facts = {"outcome": "failure" if failed else "none", "tests": {"state": "unknown"}, "level": level} if known else None
        shown, _second, flags = gate_v4.excerpt_v4(cleaned, facts)
        n += 1; lines[min(len(shown.split("\n")), 4)] += 1
        if gate_v4.text_caveat_kinds(cleaned):
            caveats += 1
            if gate_v4.caveat_dropped(cleaned, shown): dropped += 1
        says = any(gate_v4.reports_failure_v4(s) for s in gate.sentences_v3(cleaned))
        shown_fails = any(gate_v4.reports_failure_v4(x) for x in shown.split("\n")) or gate_v4.FACTS_LINE_FLAG in flags
        if says:
            text_f += 1
            if not shown_fails: text_unshown += 1
        if failed or (facts is None and says):
            failures += 1
            if not shown_fails: lost_f += 1
        q = question or next((s for s in gate.sentences_v3(cleaned) if gate_v4._asks(s)), None)
        if q:
            questions += 1
            if not any("?" in x for x in shown.split("\n")): lost_q += 1
    print(f"held-out v14 (harness eval-4): {n} turns; caveats in {caveats}, dropped {dropped}; failures in {failures}, lost {lost_f}; "
          f"questions in {questions}, lost {lost_q}; text failures in {text_f}, not shown {text_unshown}; lines shown {lines[1:]}")

if __name__ == "__main__":
    main(*sys.argv[1:2])
