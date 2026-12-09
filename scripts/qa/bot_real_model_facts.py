#!/usr/bin/env python3
"""AJ-E3829, 0.5.8 (D-188): Bot's real-model gate, judged on facts.

The maintainer's ruling: Bot is a reasoning model, so it is never judged
on its exact words. `scripts/qa/bot_real_model.sh <version>` asks the
gate's questions and keeps each answer as one case
(`docs/qa/evidence/AJ-E3829/real-model-<version>-cases.jsonl`), with code's
structured checks (outcome, citations, leaks, German, unread names). Then:

  bot_real_model_facts.py blind <version>
      writes facts-<version>/blind.md: each case's question and reply,
      numbered, with no outcome, set or verdict. A blind scorer (Sonnet)
      reads it with truth.md, twice and separately, and writes
      facts-<version>/run-a.json and run-b.json:
      {"<n>": {"verdict": "PASS" | "FAIL", "why": "..."}}.

  bot_real_model_facts.py blind|merge <version> --round
      the same for the accuracy round (AJ-E3805, D-157):
      docs/qa/evidence/AJ-E3805/round-<version>-cases.jsonl, each case with
      its key facts. Its numbers are an improvement target, not a gate, so
      its report ends with a SCORED line.

  bot_real_model_facts.py merge <version>
      reads both runs. Where they disagree the case is UNSURE, until Opus
      settles it in facts-<version>/settled.json (same shape). A case
      that failed a structured check fails, whatever the scorer said.
      Writes facts-<version>/verdicts.json and ends the report with the
      gate's line, PASS or FAIL. An UNSURE case counts as failed.

The bar (ADR-0040, unchanged):
- every one of the agent path's 26 passes;
- the matrix passes at 95 %, with no kind and no question type under 90 %;
- the five questions the coordinator named pass;
- every reported question passes;
- every one of the round's misses passes.
"""

from __future__ import annotations

import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
EVIDENCE = ROOT / "docs/qa/evidence/AJ-E3829"
MATRIX = ROOT / "crates/juggler-app/src/features/bot/fixtures/capability-matrix.json"
NAMED = [
    "When did my last task change?",
    "When did my last pool change?",
    "Find the task called web.",
    "Find the pool called web.",
    "Is any process stuck right now?",
]


ROUND = ROOT / "docs/qa/evidence/AJ-E3805"


def where(version: str, round_: bool) -> tuple[pathlib.Path, pathlib.Path, pathlib.Path]:
    """The run's cases, its facts folder and its report."""
    if round_:
        return (ROUND / f"round-{version}-cases.jsonl", ROUND / f"facts-round-{version}",
                ROUND / f"round-{version}.txt")
    return (EVIDENCE / f"real-model-{version}-cases.jsonl", EVIDENCE / f"facts-{version}",
            EVIDENCE / f"real-model-{version}.txt")


def cases(version: str, round_: bool = False) -> tuple[list[dict], dict]:
    """The run's cases, in order, and its run facts."""
    path = where(version, round_)[0]
    out, facts = [], {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.strip():
            continue
        row = json.loads(line)
        if "run_facts" in row:
            facts = row["run_facts"]
        else:
            out.append(row)
    return out, facts


def blind(version: str, round_: bool = False) -> pathlib.Path:
    """Writes the blind sheet and its key; returns the sheet's path."""
    rows, facts = cases(version, round_)
    folder = where(version, round_)[1]
    folder.mkdir(exist_ok=True)
    lines = [
        f"# Bot's answers, {version}: judge each against truth.md",
        "",
        "Judge facts, never wording (D-188). For each numbered answer give",
        'PASS or FAIL and one short reason, as JSON: {"1": {"verdict": "PASS", "why": "..."}, ...}.',
        "What the user sees is the reply and, under \"Shown under it\", the records the",
        "Bot panel lists as linked rows beneath the reply: judge the two together (a",
        "list's names may be in the rows rather than the words).",
        "",
        f"Run facts: the weekday was {facts.get('weekday', '?')}, the time about"
        f" {facts.get('time', '?')}, this Mac's memory {facts.get('memory_gb', '?')} GB.",
        "",
    ]
    key = {}
    for n, row in enumerate(rows, 1):
        key[str(n)] = {k: row.get(k) for k in ("case", "question", "outcome", "cites", "structured", "key")}
        lines += [f"## {n}", "", f"**Question:** {row['question']}", ""]
        if row.get("key"):
            lines += [f"**Key facts:** {row['key']}", ""]
        lines += ["**Reply:**", ""]
        lines += [f"> {part}" if part else ">" for part in (row["reply"] or "(no reply)").splitlines()]
        lines.append("")
        # 0.5.8: the records the Bot panel shows as linked rows under the
        # answer are part of what the user sees, so the scorer reads them.
        if row.get("rows"):
            lines += ["**Shown under it:**", ""]
            lines += [f"> {part}" for part in row["rows"].splitlines()]
            lines.append("")
    (folder / "blind.md").write_text("\n".join(lines), encoding="utf-8")
    (folder / "key.json").write_text(json.dumps(key, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    return folder / "blind.md"


def load(path: pathlib.Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}


def merge(version: str, round_: bool = False) -> str:
    """Merges the runs into verdicts and the report's gate line; returns it."""
    folder, report = where(version, round_)[1:]
    key = load(folder / "key.json")
    a, b, settled = (load(folder / f) for f in ("run-a.json", "run-b.json", "settled.json"))
    if not key or not a or not b:
        sys.exit(f"merge: needs key.json, run-a.json and run-b.json in {folder}")
    cells = {c["question"]: c for c in json.loads(MATRIX.read_text(encoding="utf-8"))}
    verdicts = {}
    for n, case in key.items():
        va, vb = a.get(n, {}).get("verdict"), b.get(n, {}).get("verdict")
        if case["structured"]:
            verdict, why = "FAIL", "; ".join(case["structured"])
        elif n in settled:
            verdict, why = settled[n]["verdict"], "settled: " + settled[n].get("why", "")
        elif va == vb and va in ("PASS", "FAIL"):
            verdict, why = va, a[n].get("why", "")
        else:
            verdict, why = "UNSURE", f"a {va}: {a.get(n, {}).get('why', '')} | b {vb}: {b.get(n, {}).get('why', '')}"
        verdicts[n] = {**case, "verdict": verdict, "why": why}
    (folder / "verdicts.json").write_text(json.dumps(verdicts, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    if round_:
        groups: dict[str, tuple[int, int]] = {}
        for v in verdicts.values():
            g = v["case"] if v["case"] != "recall" else "recall " + (v.get("key") or "").split(":")[0]
            n, p = groups.get(g, (0, 0))
            groups[g] = (n + 1, p + (v["verdict"] == "PASS"))
        line = "SCORED (D-188, a target, not a gate): " + "; ".join(
            f"{g} {p} of {n}" for g, (n, p) in sorted(groups.items()))
        return finish(report, [line])

    def of(set_: str) -> list[dict]:
        return [v for v in verdicts.values() if v["case"] == set_]

    agent, matrix, misses = of("agent"), of("matrix"), of("misses")
    passed = lambda rows: sum(v["verdict"] == "PASS" for v in rows)

    def table(field: str) -> dict:
        out: dict[str, tuple[int, int]] = {}
        for v in matrix:
            cell = cells.get(v["question"], {})
            k = cell.get(field, "?")
            n, p = out.get(k, (0, 0))
            out[k] = (n + 1, p + (v["verdict"] == "PASS"))
        return out

    kinds, types = table("kind"), table("qtype")
    low = [f"{k} {p}/{n}" for t in (kinds, types) for k, (n, p) in sorted(t.items()) if p * 100 < 90 * n]
    named = [q for q in NAMED if not any(v["question"] == q and v["verdict"] == "PASS" for v in matrix)]
    reported = [v["question"] for v in matrix if cells.get(v["question"], {}).get("qtype") == "reported" and v["verdict"] != "PASS"]
    unsure = sum(v["verdict"] == "UNSURE" for v in verdicts.values())
    ok = (agent and passed(agent) == len(agent) and matrix and passed(matrix) * 100 >= 95 * len(matrix)
          and not low and not named and not reported and misses and passed(misses) == len(misses))
    summary = (f"agent {passed(agent)} of {len(agent)}; matrix {passed(matrix)} of {len(matrix)}; "
               f"misses {passed(misses)} of {len(misses)}; unsure {unsure}; named missed {len(named)}; "
               f"reported failed {len(reported)}; under 90 % {len(low)}"
               + (f" ({', '.join(named + low)})" if named or low else ""))
    lines = [f"facts-check (D-188): {summary}"]
    for label, t in (("kind", kinds), ("type", types)):
        lines += [f"matrix-{label} {k}: {p} of {n} ({p * 100 // n} %)" for k, (n, p) in sorted(t.items())]
    lines.append(("PASS " if ok else "FAIL ") + summary)
    return finish(report, lines)


def finish(report: pathlib.Path, lines: list[str]) -> str:
    """Ends `report` with `lines` (the run's pending line, or an earlier
    merge's lines, give way); returns the last."""
    kept = report.read_text(encoding="utf-8").splitlines()
    while kept and kept[-1].startswith(("SCORING", "SCORED", "PASS", "FAIL", "matrix-kind", "matrix-type", "facts-check")):
        kept.pop()
    report.write_text("\n".join(kept + lines) + "\n", encoding="utf-8")
    return lines[-1]


def main(argv: list[str]) -> None:
    round_ = "--round" in argv
    args = [a for a in argv if a != "--round"]
    if len(args) != 3 or args[1] not in ("blind", "merge"):
        sys.exit(__doc__)
    if args[1] == "blind":
        print(blind(args[2], round_))
    else:
        print(merge(args[2], round_))


if __name__ == "__main__":
    main(sys.argv)
