#!/usr/bin/env python3
"""A mixed blind scoring of two gate runs (evidence only; it decides no gate).

Two runs of `bot_gate.sh` scored apart are scored by different scorers, and
a false-claim count can move by ten on replies that are word for word the
same (#311, 0.5.110 against 0.5.150: 13 false claims gained, 2 lost, on
identical replies). Here both runs' replies go on ONE blind sheet, shuffled,
with no version named anywhere a scorer reads, and the same scorers mark
both in the same sitting, so any scorer's leaning falls on both runs alike.

  bot_gate_mixed.py build <base> <head> <label> [--seed N]
      reads bank-<base>-cases.jsonl and bank-<head>-cases.jsonl (same rows,
      same fixtures, same truths, or it stops). A case whose reply and
      shown rows are identical in both runs goes on the sheet once and
      counts for both; any other case goes on twice, once per run. The
      cases are shuffled with a fixed seed (default 311) and written as
      bank-<label>-cases.jsonl; bot_gate.py's own `blind` then writes
      bank-<label>/blind.md and key.json, the same sheet and rubric a gate
      run gets. Which run each case came from is sealed in
      bank-<label>/sources.json, which no scorer reads.

  bot_gate_mixed.py split <label> <parts>
      joins the scorers' files run-a1..run-a<parts>.json and
      run-b1..run-b<parts>.json into run-a.json and run-b.json, keeps the
      stricter value of a split that fails either way (as every gate run
      does), and lists the decisive splits for Opus in
      bank-<label>/decisive.md; Opus writes settled.json (bot_gate's shape).

  bot_gate_mixed.py tally <label>
      reads the verdicts (bot_gate's own case_verdicts), opens the seal,
      and prints for each run what a gate run's report counts: cases
      passed, rows passed (a row passes when all its cases pass), complaint
      rows passed, false claims, unreadable per half (the run's own cases
      1-126 and 127-253), and the rows the head lost or gained against the
      base. Writes bank-<label>/tally.json.

Scorers' briefs are the gate's own (two blind Sonnet scorers per case, marks
by reading only); a reply identical in both runs is scored once.
"""

from __future__ import annotations

import json
import pathlib
import random
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bot_gate  # noqa: E402

HALF = 126


def _key(case: dict) -> tuple:
    return (case["bank"], case["row"], case["fixture"], case["screen"], case["question"],
            json.dumps(case.get("turns"), ensure_ascii=False))


def _same(a: dict, b: dict) -> bool:
    return (a.get("reply") or "") == (b.get("reply") or "") and (a.get("rows") or "") == (b.get("rows") or "")


def build(base: str, head: str, label: str, seed: int) -> pathlib.Path:
    cases_a, truths_a, _ = bot_gate.read_cases(bot_gate.paths(base)[0])
    cases_b, truths_b, _ = bot_gate.read_cases(bot_gate.paths(head)[0])
    if truths_a != truths_b:
        sys.exit(f"bot_gate_mixed: {base} and {head} hold different fixture truths")
    if [_key(c) for c in cases_a] != [_key(c) for c in cases_b]:
        sys.exit(f"bot_gate_mixed: {base} and {head} ask different cases")
    entries: list[tuple[dict, list[list]]] = []
    for n, (a, b) in enumerate(zip(cases_a, cases_b), 1):
        if _same(a, b):
            entries.append((a, [[base, n], [head, n]]))
        else:
            entries.append((a, [[base, n]]))
            entries.append((b, [[head, n]]))
    random.Random(seed).shuffle(entries)
    cases_path, folder, _, _ = bot_gate.paths(label)
    facts = {"cases": len(entries), "time": "each fixture's own pinned clock"}
    lines = [json.dumps({"run_facts": facts}, ensure_ascii=False)]
    lines += [json.dumps(t, ensure_ascii=False) for _, t in sorted(truths_a.items())]
    lines += [json.dumps(case, ensure_ascii=False) for case, _ in entries]
    cases_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    sheet = bot_gate.blind(label)
    sources = {"base": base, "head": head, "seed": seed,
               "cases": {str(n): src for n, (_, src) in enumerate(entries, 1)}}
    (folder / "sources.json").write_text(json.dumps(sources, indent=1) + "\n", encoding="utf-8")
    once = sum(1 for _, src in entries if len(src) == 2)
    print(f"{len(entries)} cases on the sheet: {once} identical in both runs (scored once), "
          f"{len(entries) - once} from one run each")
    return sheet


def _ok(v: dict) -> bool:
    return v["facts"] == "PASS" and not v["false"] and v["readable"]


def split(label: str, parts: int) -> None:
    folder = bot_gate.paths(label)[1]
    key = bot_gate.load(folder / "key.json")
    runs = {}
    for side in ("a", "b"):
        joined: dict = {}
        for p in range(1, parts + 1):
            joined.update(bot_gate.load(folder / f"run-{side}{p}.json"))
        if set(joined) != set(key):
            sys.exit(f"bot_gate_mixed: run-{side} covers {len(joined)} of {len(key)} cases")
        (folder / f"run-{side}.json").write_text(json.dumps(joined, indent=1, ensure_ascii=False) + "\n",
                                                 encoding="utf-8")
        runs[side] = joined
    sheet = (folder / "blind.md").read_text(encoding="utf-8")
    section = {m.group(1): m.group(0) for m in
               re.finditer(r"^## (\d+) · .*?(?=^## \d+ · |\Z)", sheet, re.S | re.M)}
    settled, decisive, agree = {}, [], 0
    fields = ("facts", "false", "readable")
    for n in sorted(key, key=int):
        x, y = runs["a"][n], runs["b"][n]
        if all(x[f] == y[f] for f in fields):
            agree += 1
        elif _ok(x) == _ok(y):
            settled[n] = {"facts": "FAIL" if "FAIL" in (x["facts"], y["facts"]) else "PASS",
                          "false": bool(x["false"] or y["false"]),
                          "readable": bool(x["readable"] and y["readable"]),
                          "why": "Not decisive: the case fails on an agreed field either way; "
                                 "the stricter value is kept."}
        else:
            decisive.append(n)
    (folder / "settled.json").write_text(json.dumps(settled, indent=1, ensure_ascii=False) + "\n",
                                         encoding="utf-8")
    out = []
    for n in decisive:
        x, y = runs["a"][n], runs["b"][n]
        out += [section.get(n, f"## {n}").rstrip(), "",
                f"SCORER A: facts={x['facts']} false={x['false']} readable={x['readable']} — {x.get('why', '')}",
                f"SCORER B: facts={y['facts']} false={y['false']} readable={y['readable']} — {y.get('why', '')}",
                "", "---"]
    (folder / "decisive.md").write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"{label}: agree {agree}/{len(key)}; auto {len(settled)}; decisive {len(decisive)}: {' '.join(decisive)}")


def tally(label: str) -> dict:
    folder = bot_gate.paths(label)[1]
    key = bot_gate.load(folder / "key.json")
    verdicts = bot_gate.case_verdicts(key, bot_gate.load(folder / "run-a.json"),
                                      bot_gate.load(folder / "run-b.json"),
                                      bot_gate.load(folder / "settled.json"))
    sources = bot_gate.load(folder / "sources.json")
    per: dict[str, dict[int, dict]] = {sources["base"]: {}, sources["head"]: {}}
    for n, src in sources["cases"].items():
        for version, orig in src:
            per[version][orig] = verdicts[n]
    out = {}
    for version, cases in per.items():
        rows: dict[str, list] = {}
        for v in cases.values():
            rows.setdefault(v["row"], []).append(v)
        passed = {r for r, vs in rows.items() if all(v["verdict"] == "PASS" for v in vs)}
        complaint = {r for r in passed if any(v.get("complaint") for v in rows[r])}
        out[version] = {
            "cases": sum(1 for v in cases.values() if v["verdict"] == "PASS"),
            "rows": sorted(passed, key=bot_gate._order),
            "complaint_rows": sorted(complaint, key=bot_gate._order),
            "false": sum(1 for v in cases.values() if v["false"]),
            "unreadable": [sum(1 for n, v in cases.items() if not v["readable"] and n <= HALF),
                           sum(1 for n, v in cases.items() if not v["readable"] and n > HALF)],
        }
    base, head = sources["base"], sources["head"]
    out["lost"] = sorted(set(out[base]["rows"]) - set(out[head]["rows"]), key=bot_gate._order)
    out["gained"] = sorted(set(out[head]["rows"]) - set(out[base]["rows"]), key=bot_gate._order)
    (folder / "tally.json").write_text(json.dumps(out, indent=1) + "\n", encoding="utf-8")
    for version in (base, head):
        s = out[version]
        print(f"{version}: cases {s['cases']}, rows {len(s['rows'])}, complaint rows {s['complaint_rows']}, "
              f"false {s['false']}, unreadable {s['unreadable'][0]}/{s['unreadable'][1]}")
    print(f"{head} against {base}: lost {out['lost']}, gained {out['gained']}")
    return out


def main(argv: list[str]) -> None:
    if len(argv) >= 5 and argv[1] == "build":
        seed = int(argv[argv.index("--seed") + 1]) if "--seed" in argv else 311
        print(build(argv[2], argv[3], argv[4], seed))
    elif len(argv) == 4 and argv[1] == "split":
        split(argv[2], int(argv[3]))
    elif len(argv) == 3 and argv[1] == "tally":
        tally(argv[2])
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv)
