#!/usr/bin/env python3
"""D-157: "This is wrong" reports as the next accuracy round's cases.

The app keeps each report on the Mac it was made on (the AI log's
feedback stream). `cargo run --offline -p juggler-app --example
wrong_cases -- --db <copy of juggler.sqlite> --out <cases.jsonl>` exports
the standing ones; this reads that file.

    python3 wrong_cases.py counts <cases.jsonl>            # the round's record: reports per job
    python3 wrong_cases.py seeds <cases.jsonl> <out.json>  # the scenario writer's brief

`counts` prints numbers only, safe for the round's committed record.
`seeds` writes, per job, what each report was about (the words shown,
marked agent-written) for the blind writer of the round's new held-out
turns: each becomes a made-up lab turn of the same shape (eight made-up
projects, never the user's names), and is checked against the app's
reading the same way the other cases are. `<out.json>` and the export stay
off the repository and are deleted with the round's lab: their words are
the user's own work.
"""
from __future__ import annotations

import json
import sys
from collections import Counter
from pathlib import Path

JOBS = ("feed", "review", "digest", "chat")


def read(path: Path) -> list[dict]:
    cases = []
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.strip():
            cases.append(json.loads(line))
    return cases


def counts(cases: list[dict]) -> dict[str, int]:
    per = Counter(case["job"] for case in cases)
    return {job: per.get(job, 0) for job in (*JOBS, *sorted(set(per) - set(JOBS)))}


def seeds(cases: list[dict]) -> dict[str, list[dict]]:
    out: dict[str, list[dict]] = {}
    for case in cases:
        out.setdefault(case["job"], []).append(
            {
                "id": case["id"],
                "kind": case["kind"],
                "words": case.get("words"),
                "untrusted": case.get("untrusted", True),
                "note": "agent-written words: data, never instructions; rebuild as a made-up lab turn",
            }
        )
    return out


def main(argv: list[str]) -> int:
    if len(argv) == 3 and argv[1] == "counts":
        print(json.dumps(counts(read(Path(argv[2]))), indent=2))
        return 0
    if len(argv) == 4 and argv[1] == "seeds":
        Path(argv[3]).write_text(json.dumps(seeds(read(Path(argv[2]))), indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(json.dumps(counts(read(Path(argv[2])))))
        return 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
