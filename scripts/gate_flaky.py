#!/usr/bin/env python3
"""The tests a local container gate passed only on its retry (Playwright's
"flaky"), from its list-reporter log.

scripts/visual_gate.sh and scripts/a11y_gate_container.sh run CI's amd64
image emulated on a shared Mac with AIJ_GATE_LOCAL=1 (ui/tests/visual/
gate-time.ts): 3x every time limit and one retry. A test that fails and
then passes doesn't fail the gate, and this names it in the gate's
summary, so a test that keeps needing the retry is seen. Failing twice
still fails.

    gate_flaky.py NAME LOG     # prints "NAME: N flaky (...)" and each test; always exits 0
    gate_flaky.py --selftest
"""
from __future__ import annotations

import re
import sys

COUNT = re.compile(r"^\s+(\d+) (passed|failed|flaky|skipped|did not run|interrupted)\b")


def flaky(log: str) -> list[str]:
    out: list[str] = []
    inside = False
    for line in log.splitlines():
        m = COUNT.match(line)
        if m:
            inside = m.group(2) == "flaky"
            continue
        if inside:
            if line.startswith("    ") and line.strip():
                out.append(line.strip())
            else:
                inside = False
    return out


def selftest() -> None:
    log = """
  1) [gallery] › a.spec.ts:1:1 › one

  2 failed
    [gallery] › a.spec.ts:1:1 › one
    [gallery] › b.spec.ts:2:1 › two
  2 flaky
    [gallery] › c.spec.ts:3:1 › three ───
    [gallery] › d.spec.ts:4:1 › four
  357 passed (14.5m)
"""
    assert flaky(log) == ["[gallery] › c.spec.ts:3:1 › three ───", "[gallery] › d.spec.ts:4:1 › four"], flaky(log)
    assert flaky("  10 passed (1m)\n") == []
    print("gate-flaky: selftest ok")


def main() -> int:
    if sys.argv[1:] == ["--selftest"]:
        selftest()
        return 0
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    name, path = sys.argv[1], sys.argv[2]
    try:
        tests = flaky(open(path, encoding="utf-8", errors="replace").read())
    except OSError as err:
        print(f"{name}: no log to read flaky tests from ({err})")
        return 0
    if tests:
        print(f"{name}: {len(tests)} flaky (failed, then passed on the local retry; AIJ_GATE_LOCAL):")
        for test in tests:
            print(f"  {test}")
    else:
        print(f"{name}: no flaky test")
    return 0


if __name__ == "__main__":
    sys.exit(main())
