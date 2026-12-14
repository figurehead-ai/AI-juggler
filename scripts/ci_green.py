#!/usr/bin/env python3
"""Did CI pass on this commit? Nightly's gate (nightly.yml's ci-green job).

CI runs after a merge to main only (ci.yml's `on:` says why), so Nightly
must not build a commit CI hasn't passed: a red main would ship. CI passed
a commit when the newest check run of each required job on it concluded
success:

- `verify`, the aggregate every gate feeds (main's required check), and
- `full run`, which only a full run that `verify` passed adds, so a run
  that left gates out never counts.

Reads the commit's check runs as JSON lines on stdin, one object each
with `id`, `name`, `status` and `conclusion`, as
`gh api --paginate repos/OWNER/REPO/commits/SHA/check-runs --jq '.check_runs[]'`
prints them. Prints one line saying why, and exits 0 when CI passed the
commit, 1 when it didn't (not run, still running, or a job not green),
2 when the input can't be read.

  ci_green.py verdict < check-runs.jsonl
  ci_green.py --selftest
"""

from __future__ import annotations

import json
import sys

REQUIRED = ("verify", "full run")


def verdict(runs: list[dict]) -> tuple[bool, str]:
    """Whether CI passed, and why, from a commit's check runs."""
    newest: dict[str, dict] = {}
    for run in runs:
        name = run.get("name")
        if name in REQUIRED and (name not in newest or run.get("id", 0) > newest[name].get("id", 0)):
            newest[name] = run
    missing = [name for name in REQUIRED if name not in newest]
    if missing:
        return False, f"CI hasn't run on this commit ({', '.join(missing)} missing)"
    for name in REQUIRED:
        run = newest[name]
        if run.get("status") != "completed":
            return False, f"CI is still running on this commit ({name}: {run.get('status')})"
        if run.get("conclusion") != "success":
            return False, f"CI didn't pass this commit ({name}: {run.get('conclusion')})"
    return True, "CI passed this commit (verify and a full run)"


def read(lines) -> list[dict]:
    runs = []
    for line in lines:
        line = line.strip()
        if line:
            runs.append(json.loads(line))
    return runs


def selftest() -> None:
    ok = lambda i, n: {"id": i, "name": n, "status": "completed", "conclusion": "success"}  # noqa: E731
    cases = [
        ([], False, "hasn't run"),
        ([ok(1, "verify")], False, "full run missing"),
        ([ok(1, "verify"), ok(2, "full run")], True, "passed"),
        ([ok(1, "verify"), ok(2, "full run"), ok(3, "happo")], True, "passed"),
        # A newer failed verify (a re-run, or the scheduled run) wins.
        ([ok(1, "verify"), ok(2, "full run"), {**ok(5, "verify"), "conclusion": "failure"}], False, "verify: failure"),
        # A newer passing re-run wins over an older failure.
        ([{**ok(1, "verify"), "conclusion": "failure"}, ok(4, "verify"), ok(5, "full run")], True, "passed"),
        ([ok(1, "verify"), {"id": 2, "name": "full run", "status": "in_progress", "conclusion": None}], False, "still running"),
        # A skipped job is not a pass.
        ([ok(1, "verify"), {**ok(2, "full run"), "conclusion": "skipped"}], False, "full run: skipped"),
        ([{**ok(1, "verify"), "conclusion": "cancelled"}, ok(2, "full run")], False, "verify: cancelled"),
    ]
    for runs, want, words in cases:
        got, why = verdict(runs)
        assert got == want and words in why, (runs, got, why)
    assert read(['{"id": 1, "name": "verify"}', "", '{"id": 2}']) == [{"id": 1, "name": "verify"}, {"id": 2}]
    print(f"ci-green selftest: OK ({len(cases)} cases)")


def main(argv: list[str]) -> int:
    if argv[1:] == ["--selftest"]:
        selftest()
        return 0
    if argv[1:] != ["verdict"]:
        print(__doc__.strip().splitlines()[-2].strip(), file=sys.stderr)
        return 2
    try:
        runs = read(sys.stdin)
    except json.JSONDecodeError as error:
        print(f"ci-green: can't read the check runs: {error}", file=sys.stderr)
        return 2
    passed, why = verdict(runs)
    print(why)
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
