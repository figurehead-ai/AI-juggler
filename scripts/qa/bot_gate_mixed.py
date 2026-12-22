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

  bot_gate_mixed.py delta <base> <prev> <prev_mixed> <head> <label> <rows> <scorings> [--seed N]
      after a fix (#311, 2026-12-21, the coordinator's method): a case whose
      reply is word for word <prev>'s keeps its sealed verdicts (<prev>'s
      own and <prev_mixed>'s); only the changed cases go on a new blind
      sheet, each beside <base>'s reply, so both are judged in the same
      sitting. The cases of <rows> (comma-separated) go on it too, and on
      <scorings>-1 more small sheets (<label>-r2 ...), each with its own
      two scorers: the 3-of-4 test, base and head scored together. `tally
      <label>` then gives the same-sitting counts for both runs, the head's
      own counts, and each repeated row's test. The result stands either
      way.

  When <prev> is <base> (the PR after a merge: main's own last gate is the
  base; the coordinator's method, 2026-12-21), <prev_mixed> is that gate's
  own delta label, whose `own-verdicts.json` holds the base's sealed
  verdict per case. A case whose reply is word for word the base's is the
  same reply on both sides and keeps that verdict for both; only the
  changed cases are scored, each beside the base's reply. <rows> may be
  "-" (none yet).

  bot_gate_mixed.py repeat <label> <rows> <scorings> [--seed N]
      the 3-of-4 test for rows a scored delta sheet shows lost (the base's
      row passes, the head's fails): writes <label>-r2..r<scorings>, each
      with only those rows' cases, base beside head, for two more scorers
      each, and records them in <label>'s sources, so `tally <label>`
      gives each row's test. Rule set before scoring: every row lost on
      the sheet gets it, and a row is lost only when the base passes it in
      at least 3 of the 4 scorings and the head fails it in at least 3.

  bot_gate_mixed.py multi <anchor> <anchor_mixed> <base_runs> <head_runs> <label> [--seed N]
      two runs a side (the coordinator's method, 2026-12-22, set before any
      of these replies was scored: one frozen run of main is too thin a
      base, since main's own two runs differ in 11 of 253 replies). The
      anchor is main's gate with sealed verdicts (<anchor_mixed>'s
      own-verdicts.json); <base_runs> and <head_runs> are comma-separated
      runs (main's side holds the anchor and main's other run). A case
      whose reply is the anchor's in every run keeps the sealed verdict for
      every run. For any other case, every distinct reply it got (the
      anchor's included) goes on ONE blind sheet, each once, and each run
      takes the verdict of its own reply. `tally <label>` gives each run's
      counts and each side's totals over its two runs: point 3 holds when
      the head side's false total is no higher than main's side's, and the
      same for unreadable. Points 1, 2 and 4 are read per head run: D-201's
      floor and row 54 in each, and a row a head run loses against the
      anchor gets the 3-of-4 test (`repeat <label> <rows> 4`).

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


def _read_pair(base: str, head: str) -> tuple[list[dict], list[dict], dict]:
    cases_a, truths_a, _ = bot_gate.read_cases(bot_gate.paths(base)[0])
    cases_b, truths_b, _ = bot_gate.read_cases(bot_gate.paths(head)[0])
    if truths_a != truths_b:
        sys.exit(f"bot_gate_mixed: {base} and {head} hold different fixture truths")
    if [_key(c) for c in cases_a] != [_key(c) for c in cases_b]:
        sys.exit(f"bot_gate_mixed: {base} and {head} ask different cases")
    return cases_a, cases_b, truths_a


def _pairs(base: str, head: str, cases_a: list[dict], cases_b: list[dict], wanted) -> list:
    """Each wanted case once when identical in both runs, else once per run."""
    entries: list[tuple[dict, list[list]]] = []
    for n, (a, b) in enumerate(zip(cases_a, cases_b), 1):
        if n not in wanted:
            continue
        if _same(a, b):
            entries.append((a, [[base, n], [head, n]]))
        else:
            entries.append((a, [[base, n]]))
            entries.append((b, [[head, n]]))
    return entries


def _write(label: str, truths: dict, entries: list, seed: int, meta: dict) -> pathlib.Path:
    random.Random(seed).shuffle(entries)
    cases_path, folder, _, _ = bot_gate.paths(label)
    facts = {"cases": len(entries), "time": "each fixture's own pinned clock"}
    lines = [json.dumps({"run_facts": facts}, ensure_ascii=False)]
    lines += [json.dumps(t, ensure_ascii=False) for _, t in sorted(truths.items())]
    lines += [json.dumps(case, ensure_ascii=False) for case, _ in entries]
    cases_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    sheet = bot_gate.blind(label)
    sources = {**meta, "seed": seed, "cases": {str(n): src for n, (_, src) in enumerate(entries, 1)}}
    (folder / "sources.json").write_text(json.dumps(sources, indent=1) + "\n", encoding="utf-8")
    once = sum(1 for _, src in entries if len(src) == 2)
    print(f"{label}: {len(entries)} cases on the sheet: {once} identical in both runs (scored once), "
          f"{len(entries) - once} from one run each")
    return sheet


def build(base: str, head: str, label: str, seed: int) -> pathlib.Path:
    cases_a, cases_b, truths = _read_pair(base, head)
    entries = _pairs(base, head, cases_a, cases_b, range(1, len(cases_a) + 1))
    return _write(label, truths, entries, seed, {"base": base, "head": head})


def build_delta(base: str, prev: str, prev_mixed: str, head: str, label: str, rows: list[str],
                scorings: int, seed: int) -> None:
    """After a fix: only the cases whose reply changed from `prev` (already
    scored, and in the mixed sitting `prev_mixed`) go on a new blind sheet,
    each beside `base`'s reply; the cases of `rows` go on it too, and on
    `scorings - 1` more small sheets, for the 3-of-4 test."""
    cases_a, cases_p, truths = _read_pair(base, prev)
    _, cases_b, _ = _read_pair(base, head)
    changed = [n for n, (p, b) in enumerate(zip(cases_p, cases_b), 1) if not _same(p, b)]
    repeat = [n for n, c in enumerate(cases_b, 1) if c["row"] in rows]
    meta = {"base": base, "head": head, "prev": prev, "prev_mixed": prev_mixed, "changed": changed,
            "rows": rows, "repeats": [f"{label}-r{k}" for k in range(2, scorings + 1)]}
    _write(label, truths, _pairs(base, head, cases_a, cases_b, set(changed) | set(repeat)), seed, meta)
    for k in range(2, scorings + 1):
        _write(f"{label}-r{k}", truths, _pairs(base, head, cases_a, cases_b, set(repeat)), seed + k,
               {"base": base, "head": head, "repeat_of": label})
    print(f"{len(changed)} replies changed from {prev}; rows {rows} on {scorings} sheets")


def build_multi(anchor: str, anchor_mixed: str, base_runs: list[str], head_runs: list[str],
                label: str, seed: int) -> None:
    """Two runs a side: every distinct reply of a case that changed in any
    run goes on one blind sheet once; the rest keep the anchor's sealed
    verdict."""
    runs = list(dict.fromkeys([anchor] + base_runs + head_runs))
    anchor_cases, truths = None, None
    by_run = {}
    for run in runs:
        cases, run_truths = _read_pair(anchor, run)[1:]
        by_run[run] = cases
        anchor_cases = anchor_cases or _read_pair(anchor, run)[0]
        truths = truths or run_truths
    changed = [n for n in range(1, len(anchor_cases) + 1)
               if any(not _same(anchor_cases[n - 1], by_run[r][n - 1]) for r in runs)]
    entries = []
    for n in changed:
        groups: list[tuple[dict, list[list]]] = []
        for run in runs:
            case = by_run[run][n - 1]
            for first, src in groups:
                if _same(first, case):
                    src.append([run, n])
                    break
            else:
                groups.append((case, [[run, n]]))
        entries.extend(groups)
    meta = {"multi": True, "anchor": anchor, "anchor_mixed": anchor_mixed, "base_runs": base_runs,
            "head_runs": head_runs, "base": anchor, "head": head_runs[0], "changed": changed,
            "rows": [], "repeats": []}
    _write(label, truths, entries, seed, meta)
    print(f"{len(changed)} cases changed in some run from {anchor}; {len(entries)} distinct replies")


def tally_multi(label: str) -> dict:
    folder = bot_gate.paths(label)[1]
    s = bot_gate.load(folder / "sources.json")
    anchor = s["anchor"]
    sealed = {int(n): v for n, v in bot_gate.load(bot_gate.paths(s["anchor_mixed"])[1]
                                                    / "own-verdicts.json").items()}
    new = _verdicts(label)
    runs = list(dict.fromkeys([anchor] + s["base_runs"] + s["head_runs"]))
    per = {run: {n: (new[run][n] if n in new.get(run, {}) else sealed[n]) for n in sealed} for run in runs}
    out: dict = {run: _stats(per[run]) for run in runs}
    for side in ("base_runs", "head_runs"):
        out[side + "_total"] = {
            "false": sum(out[r]["false"] for r in s[side]),
            "unreadable": sum(sum(out[r]["unreadable"]) for r in s[side]),
        }
    repeats = [new] + [_verdicts(r) for r in s["repeats"]]
    test = {}
    for head in s["head_runs"]:
        for row in s["rows"]:
            marks = {}
            for version in (anchor, head):
                marks[version] = [all(v["verdict"] == "PASS" for n, v in
                                      ((n, sheet.get(version, {}).get(n, per[version][n])) for n in sealed)
                                      if v["row"] == row)
                                  for sheet in repeats]
            test[f"{head} row {row}"] = {"base_passes": sum(marks[anchor]), "head_passes": sum(marks[head]),
                                         "of": len(repeats),
                                         "lost": sum(marks[anchor]) >= 3 and marks[head].count(False) >= 3}
    out["repeat_test"] = test
    out["lost"] = {h: sorted(set(out[anchor]["rows"]) - set(out[h]["rows"]), key=bot_gate._order)
                   for h in s["head_runs"]}
    (folder / "tally.json").write_text(json.dumps(out, indent=1) + "\n", encoding="utf-8")
    for run in runs:
        r = out[run]
        print(f"{run}: cases {r['cases']}, rows {len(r['rows'])}, complaint rows {r['complaint_rows']}, "
              f"false {r['false']}, unreadable {r['unreadable'][0]}/{r['unreadable'][1]}")
    b, h = out["base_runs_total"], out["head_runs_total"]
    print(f"main's side {s['base_runs']}: false {b['false']}, unreadable {b['unreadable']}")
    print(f"head side {s['head_runs']}: false {h['false']}, unreadable {h['unreadable']}")
    print(f"point 3: {'holds' if h['false'] <= b['false'] and h['unreadable'] <= b['unreadable'] else 'FAILS'}")
    for head, lost in out["lost"].items():
        print(f"{head} against {anchor}: lost {lost}")
    for key, r in test.items():
        print(f"{key}: base passes {r['base_passes']}/{r['of']}, head {r['head_passes']}/{r['of']}: "
              f"{'LOST' if r['lost'] else 'not lost'}")
    return out


def repeat(label: str, rows: list[str], scorings: int, seed: int) -> None:
    """The 3-of-4 test's further sheets for `rows` of a scored delta sheet."""
    folder = bot_gate.paths(label)[1]
    s = bot_gate.load(folder / "sources.json")
    if s.get("multi"):
        sheet = bot_gate.load(folder / "sources.json")["cases"]
        cases_path = bot_gate.paths(label)[0]
        _, truths, _ = bot_gate.read_cases(cases_path)
        listed, _, _ = bot_gate.read_cases(cases_path)
        anchor_cases = _read_pair(s["anchor"], s["anchor"])[0]
        wanted = [(listed[int(k) - 1], src) for k, src in sheet.items()
                  if anchor_cases[src[0][1] - 1]["row"] in rows]
        s["rows"] = rows
        s["repeats"] = [f"{label}-r{k}" for k in range(2, scorings + 1)]
        for k in range(2, scorings + 1):
            _write(f"{label}-r{k}", truths, [(c, [list(x) for x in src]) for c, src in wanted], seed + k,
                   {"repeat_of": label})
        (folder / "sources.json").write_text(json.dumps(s, indent=1) + "\n", encoding="utf-8")
        print(f"rows {rows} on {scorings - 1} more sheets")
        return
    cases_a, cases_b, truths = _read_pair(s["base"], s["head"])
    # Only the changed cases: an unchanged one is the same reply on both
    # sides and keeps its sealed verdict in every scoring.
    wanted = {n for n, c in enumerate(cases_b, 1) if c["row"] in rows and n in s["changed"]}
    s["rows"] = rows
    s["repeats"] = [f"{label}-r{k}" for k in range(2, scorings + 1)]
    for k in range(2, scorings + 1):
        _write(f"{label}-r{k}", truths, _pairs(s["base"], s["head"], cases_a, cases_b, wanted), seed + k,
               {"base": s["base"], "head": s["head"], "repeat_of": label})
    (folder / "sources.json").write_text(json.dumps(s, indent=1) + "\n", encoding="utf-8")
    print(f"rows {rows} on {scorings - 1} more sheets")


def _sealed(s: dict) -> dict[int, dict]:
    """`prev`'s sealed verdict per case: its own gate's, or (a gate scored
    by a delta sheet) that delta's own scoring."""
    own = bot_gate.paths(s["prev_mixed"])[1] / "own-verdicts.json"
    if s["prev"] == s["base"]:
        return {int(n): v for n, v in bot_gate.load(own).items()}
    return {int(n): v for n, v in bot_gate.load(bot_gate.paths(s["prev"])[1] / "verdicts.json").items()}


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


def _verdicts(label: str) -> dict[str, dict[int, dict]]:
    """Each run's verdict per original case on a mixed sheet."""
    folder = bot_gate.paths(label)[1]
    key = bot_gate.load(folder / "key.json")
    verdicts = bot_gate.case_verdicts(key, bot_gate.load(folder / "run-a.json"),
                                      bot_gate.load(folder / "run-b.json"),
                                      bot_gate.load(folder / "settled.json"))
    per: dict[str, dict[int, dict]] = {}
    for n, src in bot_gate.load(folder / "sources.json")["cases"].items():
        for version, orig in src:
            per.setdefault(version, {})[orig] = verdicts[n]
    return per


def _stats(cases: dict[int, dict]) -> dict:
    rows: dict[str, list] = {}
    for v in cases.values():
        rows.setdefault(v["row"], []).append(v)
    passed = {r for r, vs in rows.items() if all(v["verdict"] == "PASS" for v in vs)}
    complaint = {r for r in passed if any(v.get("complaint") for v in rows[r])}
    return {
        "cases": sum(1 for v in cases.values() if v["verdict"] == "PASS"),
        "rows": sorted(passed, key=bot_gate._order),
        "complaint_rows": sorted(complaint, key=bot_gate._order),
        "false": sum(1 for v in cases.values() if v["false"]),
        "unreadable": [sum(1 for n, v in cases.items() if not v["readable"] and n <= HALF),
                       sum(1 for n, v in cases.items() if not v["readable"] and n > HALF)],
    }


def _report(out: dict, base: str, head: str, folder: pathlib.Path) -> None:
    out["lost"] = sorted(set(out[base]["rows"]) - set(out[head]["rows"]), key=bot_gate._order)
    out["gained"] = sorted(set(out[head]["rows"]) - set(out[base]["rows"]), key=bot_gate._order)
    (folder / "tally.json").write_text(json.dumps(out, indent=1) + "\n", encoding="utf-8")
    for version in (base, head):
        s = out[version]
        print(f"{version}: cases {s['cases']}, rows {len(s['rows'])}, complaint rows {s['complaint_rows']}, "
              f"false {s['false']}, unreadable {s['unreadable'][0]}/{s['unreadable'][1]}")
    print(f"{head} against {base}: lost {out['lost']}, gained {out['gained']}")


def tally(label: str) -> dict:
    folder = bot_gate.paths(label)[1]
    sources = bot_gate.load(folder / "sources.json")
    if sources.get("multi"):
        return tally_multi(label)
    if "prev" in sources:
        return tally_delta(label)
    per = _verdicts(label)
    base, head = sources["base"], sources["head"]
    out = {base: _stats(per[base]), head: _stats(per[head])}
    _report(out, base, head, folder)
    return out


def tally_delta(label: str) -> dict:
    """The same sitting for both runs: a changed case (and every case of the
    repeated rows) by the new sheet, any other by the mixed sitting it was
    scored in; the head's own score: changed cases by the new sheet, the
    rest by `prev`'s sealed verdicts. Then each repeated row's 3-of-4 test."""
    folder = bot_gate.paths(label)[1]
    s = bot_gate.load(folder / "sources.json")
    base, head, prev = s["base"], s["head"], s["prev"]
    new = _verdicts(label)
    sealed = _sealed(s)
    # Main's own last gate as the base: an unchanged reply is the same on
    # both sides and keeps its sealed verdict for both.
    mixed = {base: sealed, prev: sealed} if prev == base else _verdicts(s["prev_mixed"])
    redone = set(s["changed"]) | {n for n, v in new[head].items() if v["row"] in s["rows"]}
    redone &= set(new[head])
    sitting = {base: {}, head: {}}
    for n in sealed:
        fresh = n in redone
        sitting[base][n] = new[base][n] if fresh else mixed[base][n]
        sitting[head][n] = new[head][n] if fresh else mixed[prev][n]
    own = {n: (new[head][n] if n in s["changed"] else sealed[n]) for n in sealed}
    (folder / "own-verdicts.json").write_text(
        json.dumps({str(n): v for n, v in sorted(own.items())}, indent=1) + "\n", encoding="utf-8")
    out = {base: _stats(sitting[base]), head: _stats(sitting[head]), "own_scoring": _stats(own)}
    repeats = [new] + [_verdicts(r) for r in s["repeats"]]
    test = {}
    for row in s["rows"]:
        marks = {}
        for version in (base, head):
            # A case not on the sheets (unchanged, main as the base) keeps its
            # sealed verdict in every scoring.
            kept = all(v["verdict"] == "PASS" for n, v in sealed.items()
                       if v["row"] == row and n not in redone) if prev == base else True
            marks[version] = [kept and all(v["verdict"] == "PASS" for v in per.get(version, {}).values()
                                           if v["row"] == row)
                              for per in repeats]
        lost = sum(marks[base]) >= 3 and marks[head].count(False) >= 3
        test[row] = {"base_passes": sum(marks[base]), "head_passes": sum(marks[head]),
                     "of": len(repeats), "lost": lost}
    out["repeat_test"] = test
    _report(out, base, head, folder)
    o = out["own_scoring"]
    print(f"{head} own scoring: cases {o['cases']}, rows {len(o['rows'])}, false {o['false']}, "
          f"unreadable {o['unreadable'][0]}/{o['unreadable'][1]}")
    for row, r in test.items():
        print(f"row {row}: base passes {r['base_passes']}/{r['of']}, head {r['head_passes']}/{r['of']}: "
              f"{'LOST' if r['lost'] else 'not lost'}")
    return out


def main(argv: list[str]) -> None:
    if len(argv) >= 5 and argv[1] == "build":
        seed = int(argv[argv.index("--seed") + 1]) if "--seed" in argv else 311
        print(build(argv[2], argv[3], argv[4], seed))
    elif len(argv) >= 9 and argv[1] == "delta":
        seed = int(argv[argv.index("--seed") + 1]) if "--seed" in argv else 311
        rows = [] if argv[7] == "-" else argv[7].split(",")
        build_delta(argv[2], argv[3], argv[4], argv[5], argv[6], rows, int(argv[8]), seed)
    elif len(argv) >= 7 and argv[1] == "multi":
        seed = int(argv[argv.index("--seed") + 1]) if "--seed" in argv else 311
        build_multi(argv[2], argv[3], argv[4].split(","), argv[5].split(","), argv[6], seed)
    elif len(argv) >= 5 and argv[1] == "repeat":
        seed = int(argv[argv.index("--seed") + 1]) if "--seed" in argv else 311
        repeat(argv[2], argv[3].split(","), int(argv[4]), seed)
    elif len(argv) == 4 and argv[1] == "split":
        split(argv[2], int(argv[3]))
    elif len(argv) == 3 and argv[1] == "tally":
        tally(argv[2])
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv)
