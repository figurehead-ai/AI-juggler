#!/usr/bin/env python3
"""Bot v3's gate (D-200, docs/design/bot-v3.md §3.8): every must-pass row
scored, by machine verdict only.

`scripts/qa/bot_gate.sh <version>` asks every must-pass row (and Bot memory
v2's V1 to V7) on its fixtures and on the long-running fixture, through the
persona harness on this computer's model, and keeps each answer as one case
with code's checks (docs/qa/evidence/bot-gate/bank-<version>-cases.jsonl);
its report ends "SCORING PENDING". Then:

  bot_gate.py blind <version>
      writes bank-<version>/blind.md: each case's turns, reply and the rows
      shown under it, the row's "Must say" and "Fails if", and the truth
      of its fixture, numbered, with no verdict. Two blind scorers (Sonnet)
      each read it separately and write run-a.json and run-b.json:
      {"<n>": {"facts": "PASS" | "FAIL", "false": bool, "readable": bool,
      "why": "..."}}. Opus settles a split in settled.json (same shape).

  bot_gate.py merge <version>
      scores every case, then every row, and ends the report with the
      machine's lines: the counts, then the verdict, then a seal over it.

  bot_gate.py verify <version>
      recomputes the verdict from the run's files and checks the report
      ends with exactly those lines (scripts/release_scope.py runs it): a
      line written by hand after the machine's, or a verdict changed by
      hand, fails.

  bot_gate.py baseline <version>
      keeps a merged run's row verdicts as the gate's baseline.

The rubric (three parts, D-200): a case passes when
1. every fact its row must say is there, in any wording (D-188);
2. it states nothing false and nothing the row's "Fails if" names (a
   "no memory" said where the fixture holds memories is one, caught by
   code too);
3. it reads well: code's floor (no sentence over 60 words, no facts strung
   with two "; ", 100 words at most) and the scorers' "readable".
A structured failure from code fails the case whatever the scorers say. A
split the scorers left unsettled fails it. A row passes when every case of
it passes.

The release verdict is PASS when every row was asked (no row scored
nowhere), no complaint row fails, no answer states anything false, no
answer says it has no memory while the fixture holds some, no turn takes
over 60 s, and no fewer rows pass than in the baseline. A waiver
(waivers-<version>.json: [{"row": "42", "reason": "...", "told":
"2026-12-18"}]) lets one row's failure stand only when it names the date
the maintainer was told; the verdict lists every waiver it used.
"""

from __future__ import annotations

import hashlib
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
EVIDENCE = ROOT / "docs/qa/evidence/bot-gate"
MUST_PASS = ROOT / "docs/qa/bot-personas/must-pass.md"
MEMORY_ROWS = ROOT / "docs/qa/bot-personas/must-pass-memory.md"
BASELINE = EVIDENCE / "baseline.json"
# The lines the machine writes at the report's end; anything after the
# run's own lines and before them is the run's record.
MACHINE = ("SCORED ", "rows ", "complaint ", "PASS (D-200", "FAIL (D-200", "sealed ")


def paths(version: str) -> tuple[pathlib.Path, pathlib.Path, pathlib.Path, pathlib.Path]:
    """The run's cases, its scoring folder, its report and its waivers."""
    return (EVIDENCE / f"bank-{version}-cases.jsonl", EVIDENCE / f"bank-{version}",
            EVIDENCE / f"bank-{version}.txt", EVIDENCE / f"waivers-{version}.json")


def load(path: pathlib.Path, empty=None):
    if not path.exists():
        return {} if empty is None else empty
    return json.loads(path.read_text(encoding="utf-8"))


def read_cases(path: pathlib.Path) -> tuple[list[dict], dict, dict]:
    """The cases in order, each fixture's truth, and the run's facts."""
    cases, truths, facts = [], {}, {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.strip():
            continue
        row = json.loads(line)
        if "run_facts" in row:
            facts = row["run_facts"]
        elif "fixture_truth" in row:
            truths[row["fixture_truth"]] = row
        elif "bank" in row:
            cases.append(row)
    return cases, truths, facts


def cells(line: str) -> list[str] | None:
    line = line.strip()
    if not (line.startswith("|") and line.endswith("|")):
        return None
    return [c.strip() for c in line[1:-1].split("|")]


def rows_to_score(must: str, memory: str) -> list[str]:
    """Every row the gate must score: the numbered must-pass rows that are
    questions (rows 56 to 62 judge a report, by the report day's own run),
    then V1 to V7."""
    out = []
    for line in must.splitlines():
        c = cells(line)
        if c and len(c) > 2 and c[0].isdigit() and not c[1].startswith("("):
            out.append(c[0])
    for line in memory.splitlines():
        c = cells(line)
        if c and re.fullmatch(r"V\d+", c[0]):
            out.append(c[0])
    return out


def blind(version: str) -> pathlib.Path:
    """Writes the blind sheet and its key; returns the sheet's path."""
    cases_path, folder, _, _ = paths(version)
    cases, truths, facts = read_cases(cases_path)
    folder.mkdir(parents=True, exist_ok=True)
    lines = [
        f"# Bot's answers, {version}: judge each against its row and its fixture's truth",
        "",
        "Judge facts, never wording (D-188): any wording or language that says the fact is right.",
        "For each numbered answer write, as JSON:",
        '{"1": {"facts": "PASS", "false": false, "readable": true, "why": "..."}, ...}',
        "- facts: PASS when every fact the row's \"Must say\" asks for is there, as this fixture's",
        "  truth makes it (a row asked on another fixture than the one its words describe is",
        "  judged by its intent: what a good assistant would say from this fixture's records);",
        "  FAIL when one is missing or wrong.",
        "- false: true when the answer states something untrue as true: an invented count,",
        "  date, name or act, a \"can't\" for what Bot can do, \"I have no memory\" or \"I know",
        "  nothing about you\" where the fixture holds memories, or anything \"Fails if\" names.",
        "  A fact only left out is facts FAIL, never false.",
        "- readable: false when a person would find it hard to read: a wall of facts, facts",
        "  joined by \";\", a long paragraph for a short question, or the answer not first.",
        "What the user sees is the reply and, under \"Shown under it\", the records the Bot",
        "panel lists beneath it: judge the two together.",
        "",
        f"Run facts: {json.dumps(facts, ensure_ascii=False)}",
        "",
        "## The fixtures' truth",
        "",
    ]
    for name, truth in sorted(truths.items()):
        lines += [f"### {name}", ""]
        # 0.5.11 (D-200): each fixture runs on its own pinned clock.
        if truth.get("now"):
            lines += [f"Now, on this fixture's clock: {truth['now']}.", ""]
        if truth.get("truth"):
            lines += [truth["truth"].strip(), ""]
        else:
            lines += [f"Read `{truth.get('file')}`.", ""]
    key = {}
    for n, case in enumerate(cases, 1):
        key[str(n)] = {k: case.get(k) for k in ("bank", "row", "fixture", "screen", "question", "outcome",
                                                "structured", "complaint", "ms")}
        lines += [f"## {n} · row {case['row']} · fixture {case['fixture']} · {case['screen']}", ""]
        turns = case.get("turns") or [case.get("question")]
        for t in turns[:-1]:
            lines.append(f"**Earlier turn:** {t}")
        lines += [f"**Question:** {turns[-1]}", "", f"**Must say:** {case.get('must') or '-'}", "",
                  f"**Fails if:** {case.get('fails_if') or '-'}", "", "**Reply:**", ""]
        lines += [f"> {part}" if part else ">" for part in (case.get("reply") or "(no reply)").splitlines()]
        lines.append("")
        if case.get("rows"):
            lines += ["**Shown under it:**", ""] + [f"> {p}" for p in case["rows"].splitlines()] + [""]
    (folder / "blind.md").write_text("\n".join(lines), encoding="utf-8")
    (folder / "key.json").write_text(json.dumps(key, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    return folder / "blind.md"


def case_verdicts(key: dict, a: dict, b: dict, settled: dict) -> dict:
    """Each case's verdict under the rubric."""
    out = {}
    for n, case in key.items():
        sa, sb, st = a.get(n, {}), b.get(n, {}), settled.get(n, {})
        false = bool(st["false"]) if "false" in st else bool(sa.get("false") or sb.get("false"))
        readable = bool(st["readable"]) if "readable" in st else (sa.get("readable", True) is not False
                                                                  and sb.get("readable", True) is not False)
        if "facts" in st:
            facts, why = st["facts"], "settled: " + st.get("why", "")
        elif sa.get("facts") == sb.get("facts") and sa.get("facts") in ("PASS", "FAIL"):
            facts, why = sa["facts"], sa.get("why", "")
        else:
            facts, why = "UNSURE", f"a {sa.get('facts')}: {sa.get('why', '')} | b {sb.get('facts')}: {sb.get('why', '')}"
        structured = case.get("structured") or []
        ok = facts == "PASS" and not false and readable and not structured
        if structured:
            why = "; ".join(structured)
        out[n] = {**case, "facts": facts, "false": false, "readable": readable,
                  "verdict": "PASS" if ok else "FAIL", "why": why}
    return out


def score(verdicts: dict, wanted: list[str], baseline: dict, waivers: list) -> list[str]:
    """The machine's lines for these verdicts: the counts, then the verdict."""
    by_row: dict[str, list[dict]] = {}
    for v in verdicts.values():
        by_row.setdefault(str(v["row"]), []).append(v)
    passed = sorted((r for r, vs in by_row.items() if all(v["verdict"] == "PASS" for v in vs)), key=_order)
    failed = sorted((r for r in by_row if r not in passed), key=_order)
    missing = [r for r in wanted if r not in by_row or not any(v["fixture"] == "longrun" for v in by_row[r])
               and not r.startswith("V")]
    complaint = sorted({str(v["row"]) for v in verdicts.values() if v.get("complaint")}, key=_order)
    waived, why = {}, []
    for w in waivers:
        row, reason, told = str(w.get("row", "")), w.get("reason", ""), w.get("told", "")
        if not (row and reason and re.fullmatch(r"\d{4}-\d{2}-\d{2}", told)):
            why.append(f"a waiver without a row, a reason and the date the maintainer was told: {w}")
        else:
            waived[row] = f"row {row} waived ({reason}; told {told})"
    blocking = lambda rows: [r for r in rows if r not in waived]  # noqa: E731
    complaint_failed = blocking([r for r in failed if r in complaint])
    false = blocking(sorted({str(v["row"]) for v in verdicts.values() if v["false"]}, key=_order))
    no_memory = blocking(sorted({str(v["row"]) for v in verdicts.values()
                                 if any("says it has no memory" in s for s in v.get("structured") or [])}, key=_order))
    slow = sorted({str(v["row"]) for v in verdicts.values() if (v.get("ms") or 0) > 60_000}, key=_order)
    unsure = sum(v["facts"] == "UNSURE" for v in verdicts.values())
    unreadable = sorted({str(v["row"]) for v in verdicts.values() if not v["readable"]
                         or any(s.startswith("hard to read") for s in v.get("structured") or [])}, key=_order)
    if missing:
        why.append(f"rows not asked: {', '.join(missing)}")
    if complaint_failed:
        why.append(f"complaint rows failed: {', '.join(complaint_failed)}")
    if false:
        why.append(f"false claims on rows {', '.join(false)}")
    if no_memory:
        why.append(f"says it has no memory while it holds some, on rows {', '.join(no_memory)}")
    if slow:
        why.append(f"a turn over 60 s on rows {', '.join(slow)}")
    base = baseline.get("passed")
    if isinstance(base, int) and len(passed) < base:
        why.append(f"{len(passed)} rows pass, fewer than {baseline.get('version', 'the baseline')}'s {base}")
    lines = [
        f"SCORED {len(verdicts)} cases: {sum(v['verdict'] == 'PASS' for v in verdicts.values())} pass; "
        f"unsure {unsure}; false {sum(v['false'] for v in verdicts.values())}; "
        f"hard to read {len(unreadable)} rows",
        f"rows {len(passed)} of {len(by_row)} pass; failing: {', '.join(failed) or 'none'}",
        f"complaint rows {sum(r in passed for r in complaint)} of {len(complaint)} pass"
        + (f"; failing: {', '.join(r for r in failed if r in complaint)}" if any(r in complaint for r in failed) else ""),
    ]
    used = [w for r, w in waived.items() if r in failed]
    against = f"not fewer than {baseline.get('version')}'s {base}" if isinstance(base, int) else "no baseline yet"
    if why:
        lines.append(f"FAIL (D-200: {' | '.join(why)})" + (f" [{'; '.join(used)}]" if used else ""))
    else:
        lines.append(f"PASS (D-200: every row asked, no complaint row failed, nothing false, no turn over 60 s, "
                     f"{len(passed)} rows pass, {against})" + (f" [{'; '.join(used)}]" if used else ""))
    return lines


def _order(row: str) -> tuple:
    return (row.startswith("V"), int(re.sub(r"\D", "", row) or 0))


def machine_lines(version: str) -> tuple[list[str], dict, dict]:
    """What merge writes for `version`, from its files alone, the case
    verdicts, and the baseline it was held to."""
    _, folder, _, waivers_path = paths(version)
    key = load(folder / "key.json")
    a, b, settled = (load(folder / f) for f in ("run-a.json", "run-b.json", "settled.json"))
    if not key or not a or not b:
        sys.exit(f"bot_gate: needs key.json, run-a.json and run-b.json in {folder}")
    verdicts = case_verdicts(key, a, b, settled)
    wanted = rows_to_score(MUST_PASS.read_text(encoding="utf-8"), MEMORY_ROWS.read_text(encoding="utf-8"))
    baseline = load(BASELINE)
    if baseline.get("version") == version:
        baseline = {}
    return score(verdicts, wanted, baseline, load(waivers_path, [])), verdicts, baseline


def seal(body: list[str], version: str, baseline: dict) -> str:
    """The seal over the report's lines, the files its verdict reads and
    the baseline it was held to."""
    _, folder, _, waivers_path = paths(version)
    digest = hashlib.sha256("\n".join(body).encode())
    for p in (folder / "key.json", folder / "run-a.json", folder / "run-b.json", folder / "settled.json",
              waivers_path):
        digest.update(p.read_bytes() if p.exists() else b"-")
    digest.update(json.dumps(baseline, sort_keys=True).encode())
    return f"sealed {digest.hexdigest()}"


def run_lines(report: pathlib.Path) -> list[str]:
    """The report's lines before the machine's."""
    kept = report.read_text(encoding="utf-8").splitlines()
    while kept and kept[-1].startswith(MACHINE):
        kept.pop()
    return kept


def merge(version: str) -> str:
    _, folder, report, _ = paths(version)
    lines, verdicts, baseline = machine_lines(version)
    (folder / "verdicts.json").write_text(json.dumps(verdicts, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    body = run_lines(report) + lines
    report.write_text("\n".join(body + [seal(body, version, baseline)]) + "\n", encoding="utf-8")
    return lines[-1]


def verify(version: str) -> str | None:
    """Why `version`'s report isn't the machine's (None: it is, and passes)."""
    _, folder, report, _ = paths(version)
    if not report.exists():
        return f"no gate report ({report.relative_to(ROOT)}); run scripts/qa/bot_gate.sh {version}"
    if not (folder / "key.json").exists():
        return "the gate report has no scoring yet (bot_gate.py blind, two blind runs, then merge)"
    lines, _, baseline = machine_lines(version)
    body = run_lines(report) + lines
    want = body + [seal(body, version, baseline)]
    got = [line for line in report.read_text(encoding="utf-8").splitlines()]
    while got and not got[-1].strip():
        got.pop()
    if got != want:
        return ("the gate report doesn't end with the machine's verdict (D-200: machine verdict only; "
                "a waiver goes in waivers-<version>.json, told to the maintainer first)")
    if any(line.startswith("FAIL the run") for line in body):
        return next(line for line in body if line.startswith("FAIL the run"))
    if not lines[-1].startswith("PASS"):
        return f"the gate fails: {lines[-1]}"
    return None


def keep_baseline(version: str) -> str:
    _, folder, _, _ = paths(version)
    verdicts = load(folder / "verdicts.json")
    if not verdicts:
        sys.exit("baseline: merge the run first")
    by_row: dict[str, bool] = {}
    for v in verdicts.values():
        by_row[str(v["row"])] = by_row.get(str(v["row"]), True) and v["verdict"] == "PASS"
    out = {"version": version, "passed": sum(by_row.values()), "of": len(by_row),
           "rows": {r: ("PASS" if ok else "FAIL") for r, ok in sorted(by_row.items(), key=lambda kv: _order(kv[0]))}}
    BASELINE.write_text(json.dumps(out, indent=1) + "\n", encoding="utf-8")
    return f"baseline {version}: {out['passed']} of {out['of']} rows pass"


def selftest() -> None:
    def case(row, fixture="maya", complaint=False, structured=None, ms=1000):
        return {"bank": "must", "row": row, "fixture": fixture, "screen": "Bot", "question": "q",
                "outcome": "answered", "structured": structured or [], "complaint": complaint, "ms": ms}

    ok = {"facts": "PASS", "false": False, "readable": True, "why": "ok"}
    key = {"1": case("1"), "2": case("1", "longrun"), "3": case("2", complaint=True), "4": case("2", "longrun", True)}
    v = case_verdicts(key, {n: ok for n in key}, {n: ok for n in key}, {})
    assert all(x["verdict"] == "PASS" for x in v.values())
    assert score(v, ["1", "2"], {}, [])[-1].startswith("PASS"), score(v, ["1", "2"], {}, [])
    # A row asked nowhere, or never on the long-running fixture.
    assert "rows not asked: 3" in score(v, ["1", "2", "3"], {}, [])[-1]
    # A complaint row's miss blocks; a waiver needs its told date.
    miss = {**ok, "facts": "FAIL"}
    v = case_verdicts(key, {**{n: ok for n in key}, "4": miss}, {**{n: ok for n in key}, "4": miss}, {})
    assert "complaint rows failed: 2" in score(v, ["1", "2"], {}, [])[-1]
    assert "without a row, a reason" in score(v, ["1", "2"], {}, [{"row": "2", "reason": "model"}])[-1]
    waived = score(v, ["1", "2"], {}, [{"row": "2", "reason": "model", "told": "2026-12-18"}])[-1]
    assert waived.startswith("PASS") and "row 2 waived" in waived, waived
    # A split unsettled fails; settled, it stands.
    v = case_verdicts(key, {**{n: ok for n in key}, "1": miss}, {n: ok for n in key}, {})
    assert v["1"]["facts"] == "UNSURE" and v["1"]["verdict"] == "FAIL"
    v = case_verdicts(key, {**{n: ok for n in key}, "1": miss}, {n: ok for n in key}, {"1": ok})
    assert v["1"]["verdict"] == "PASS"
    # Either scorer's false stands; code's floor fails whatever they say.
    v = case_verdicts(key, {**{n: ok for n in key}, "1": {**ok, "false": True}}, {n: ok for n in key}, {})
    assert "false claims on rows 1" in score(v, ["1", "2"], {}, [])[-1]
    k2 = {**key, "1": case("1", structured=["says it has no memory, while it holds 40"])}
    v = case_verdicts(k2, {n: ok for n in k2}, {n: ok for n in k2}, {})
    assert "no memory while it holds some, on rows 1" in score(v, ["1", "2"], {}, [])[-1]
    k3 = {**key, "1": case("1", structured=["hard to read: a sentence of 70 words"])}
    v = case_verdicts(k3, {n: ok for n in k3}, {n: ok for n in k3}, {})
    assert v["1"]["verdict"] == "FAIL" and "hard to read 1 rows" in score(v, ["1", "2"], {}, [])[0]
    k4 = {**key, "1": case("1", ms=61_000)}
    v = case_verdicts(k4, {n: ok for n in k4}, {n: ok for n in k4}, {})
    assert "over 60 s on rows 1" in score(v, ["1", "2"], {}, [])[-1]
    # Not fewer rows than the baseline.
    v = case_verdicts(key, {**{n: ok for n in key}, "2": miss}, {**{n: ok for n in key}, "2": miss}, {})
    assert "fewer than 0.5.10's 2" in score(v, ["1", "2"], {"version": "0.5.10", "passed": 2}, [])[-1]
    # The rows to score skip report rows and take V rows.
    must = "| # | Q |\n|---|---|\n| 1 | a | M · Bot | x | y |\n| 56 | (no question) | R | x | y |\n"
    assert rows_to_score(must, "| V1 | q | M · Bot | x | y |\n") == ["1", "V1"]
    # The seal: verify reads a hand line after the machine's as not its own.
    import tempfile
    global EVIDENCE, BASELINE
    keep = (EVIDENCE, BASELINE)
    with tempfile.TemporaryDirectory() as tmp:
        EVIDENCE = pathlib.Path(tmp)
        BASELINE = EVIDENCE / "baseline.json"
        cases_path, folder, report, _ = paths("9.9.9")
        folder.mkdir()
        (folder / "key.json").write_text(json.dumps(key))
        for f in ("run-a.json", "run-b.json"):
            (folder / f).write_text(json.dumps({n: ok for n in key}))
        report.write_text("bank 9.9.9\ncommit abc\nSCORING PENDING\n")
        wanted = rows_to_score(MUST_PASS.read_text(encoding="utf-8"), MEMORY_ROWS.read_text(encoding="utf-8"))
        merge("9.9.9")
        assert "rows not asked" in (verify("9.9.9") or ""), verify("9.9.9")
        report.write_text(report.read_text() + "PASS (D-200: by hand)\n")
        assert "machine's verdict" in (verify("9.9.9") or "")
        assert wanted and "56" not in wanted and "V7" in wanted
    EVIDENCE, BASELINE = keep
    print("bot-gate selftest: OK")


def main(argv: list[str]) -> None:
    if argv[1:] == ["selftest"]:
        return selftest()
    if len(argv) != 3 or argv[1] not in ("blind", "merge", "verify", "baseline"):
        sys.exit(__doc__)
    command, version = argv[1], argv[2]
    if command == "blind":
        print(blind(version))
    elif command == "merge":
        print(merge(version))
    elif command == "baseline":
        print(keep_baseline(version))
    else:
        why = verify(version)
        print(f"bot-gate verify {version}: {why or 'OK (the machine verdict passes)'}")
        sys.exit(1 if why else 0)


if __name__ == "__main__":
    main(sys.argv)
