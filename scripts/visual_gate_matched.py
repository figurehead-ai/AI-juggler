#!/usr/bin/env python3
"""0.5.8: a visual gate run that compared nothing fails, and says so.

`scripts/visual_gate.sh` calls this after every run (not `--list`). A
filter (`-g`, a spec path) that matches no test used to end in
Playwright's "No tests found" and nothing else, and a filter garbled on
its way into the container once matched nothing at all: a gate that ran
no test must never read as a pass. It fails when
  - the run's output says "No tests found", or
  - this run wrote no report (`test-results/visual-gate.json` missing or
    older than the run's start), or
  - the report counts 0 tests.
Otherwise it prints how many ran.

  visual_gate_matched.py --log LOG --report REPORT --since EPOCH_SECONDS [--what TEXT]
  visual_gate_matched.py --selftest
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import tempfile

NOTHING = "visual gate: the filter matched nothing (0 tests ran{what}), so nothing was compared. Check the -g regex or the spec path (`--list` shows what a filter selects)."


def verdict(log: str, report: str, since: float, what: str = "") -> tuple[bool, str]:
    """(passed, message) for one run."""
    where = f": {what}" if what else ""
    try:
        with open(log, encoding="utf-8", errors="replace") as handle:
            if "No tests found" in handle.read():
                return False, NOTHING.format(what=where)
    except OSError:
        pass
    try:
        if os.path.getmtime(report) < since:
            return False, f"visual gate: this run wrote no report ({report} is from an earlier run), so it can't say a test ran."
        with open(report, encoding="utf-8") as handle:
            stats = json.load(handle).get("stats", {})
    except FileNotFoundError:
        return False, f"visual gate: this run wrote no report ({report}), so it can't say a test ran."
    except (OSError, ValueError) as error:
        return False, f"visual gate: its report ({report}) couldn't be read: {error}"
    ran = sum(int(stats.get(key, 0)) for key in ("expected", "unexpected", "flaky", "skipped"))
    if ran == 0:
        return False, NOTHING.format(what=where)
    return True, f"visual gate: {ran} test{'s' if ran != 1 else ''} ran."


def selftest() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        log, report = os.path.join(tmp, "run.log"), os.path.join(tmp, "report.json")

        def write(path: str, text: str) -> None:
            with open(path, "w", encoding="utf-8") as handle:
                handle.write(text)

        def stats(**counts: int) -> str:
            return json.dumps({"stats": counts})

        write(log, "Running 3 tests using 2 workers\n")
        write(report, stats(expected=3, unexpected=0, flaky=0, skipped=0))
        ok, said = verdict(log, report, since=0)
        assert ok and said == "visual gate: 3 tests ran.", said

        write(log, "Error: No tests found\n")
        ok, said = verdict(log, report, since=0, what='-g "rail with pins"')
        assert not ok and "filter matched nothing" in said and "rail with pins" in said, said

        write(log, "")
        write(report, stats(expected=0, unexpected=0, flaky=0, skipped=0))
        ok, said = verdict(log, report, since=0)
        assert not ok and "filter matched nothing" in said, said

        ok, said = verdict(log, report, since=os.path.getmtime(report) + 60)
        assert not ok and "earlier run" in said, said

        os.remove(report)
        ok, said = verdict(log, report, since=0)
        assert not ok and "wrote no report" in said, said

        write(report, "{not json")
        ok, said = verdict(log, report, since=0)
        assert not ok and "couldn't be read" in said, said

        write(report, stats(unexpected=1))
        ok, said = verdict(log, report, since=0)
        assert ok and said == "visual gate: 1 test ran.", said
    print("visual_gate_matched selftest: OK")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--selftest", action="store_true")
    parser.add_argument("--log")
    parser.add_argument("--report")
    parser.add_argument("--since", type=float)
    parser.add_argument("--what", default="")
    args = parser.parse_args()
    if args.selftest:
        selftest()
        return 0
    if not (args.log and args.report and args.since is not None):
        parser.error("--log, --report and --since are needed")
    ok, said = verdict(args.log, args.report, args.since, args.what)
    print(said, file=sys.stdout if ok else sys.stderr)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
