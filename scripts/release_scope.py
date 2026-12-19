#!/usr/bin/env python3
"""A release ships its whole roadmap scope, or says what it defers and why.

docs/plan/ROADMAP.md gives each minor version a section (`## 0.4 — …`)
whose table names its tasks: single ids (`AJ-E3207`), ranges
(`AJ-E2001…AJ-E2019`) and whole epics (`E29`, every task in
docs/tasks/E29-*.md). Each named task must be DONE (its header's
`Status: DONE…`) AND proven: docs/qa/evidence/<id>/manifest.md has, for
every numbered requirement N of the task, a line naming `R<N>` with PASS
(or `DEFERRED (D-NN)` for a requirement the maintainer moved). A status
word alone proves nothing. Otherwise the task must be listed in the
section's deferral line, which names the maintainer's decision:

    **Deferred (D-90):** AJ-E2008, AJ-E2010 — to 0.5, scheduled fuzzing ...

A task replaced by later work is closed by its status, `SUPERSEDED (date,
by D-NN or AJ-E…; …)`, with nothing to build (docs/tasks/README.md). It
counts as closed only with its "by <D-number or task>" pointer; without
one it is UNPROVEN, so a task can't be dropped by a status word alone.

The Stable promotion's own tasks (D-156) are named on a line of the
section, which the Beta check and every build check leave out:

    **At the Stable promotion (D-156):** AJ-E807, AJ-E1010 — ...

In the Stable check each counts as done when its manifest has a table row
naming a rehearsal with a PASS verdict (printed as AT-STABLE: the rehearsal
is the gate evidence, and Promote's record job proves it live); one with no
such row stays open.

A table row that names no task at all is reported too, so a promise can't
hide in a row nothing checks.

Work added for a later patch goes under its own sub-section of the
minor's section (`### 0.4.2 — …`). `check 0.4.1` then needs the section's
own rows and the sub-sections up to 0.4.1, not 0.4.2's; `check 0.4.2`
needs all of them up to 0.4.2. A promotion (`--channel beta` or
`--channel stable`) is measured against the whole section, every
sub-section included.

Only a minor's first Stable is gated on completeness (D-199, amending
D-155): a line's first Stable needs its planned scope complete (D-85).
Nightly and Beta report it and are never held by it: features merge
into main one by one and each night's version is where they stand, and
Beta's bar is real use (3+ days on nightly) and the quality checks below,
which still fail Beta. A later Stable on a minor that already has one
(a `stable/vX.Y.*` tag) reports it too.

Presence (ADR-0032, D-100) is the exception, on every channel from 0.4.2:
`check x.y.z` fails unless docs/qa/evidence/presence/x.y.z.txt ends in a
PASS line, the report `scripts/qa/presence_check.py --record` writes on
the real Mac (the rail's Open now is exactly the Apps that run, none in
two sections). The rail matching reality is the trust foundation; a
release isn't tried without it.

Usage:
    release_scope.py report 0.4      # the list, exit 0
    release_scope.py check 0.4.1     # the list, exit 0 (report only, D-99)
    release_scope.py check 0.4.1 --channel beta     # the whole 0.4; exit 1
                                                    # when anything is open
    release_scope.py check 0.4.3 --channel stable   # the same
    release_scope.py check 0.4.3 --channel stable --json scope.json
                     # also writes every named task's state and the output
                     # (promote.yml's sign-off record reads it, D-109)
    release_scope.py --selftest
System prompts (the maintainer's standing rule, 2026-11-23, AJ-E1547) are
gated like presence, on every channel from 0.5.1: `check x.y.z` fails
unless docs/qa/evidence/os-prompts/x.y.z.md (the walks' log of every
system dialog they saw, each with the priming sheet or setup card that
came before it) has no UNPRIMED line and ends in a PASS line, and the
registry docs/design/os-prompts.md exists. A system dialog the user wasn't
told about first reads as a bug or a crash.

Bot's real-model check (AJ-E3829) is gated the same way from 0.5.4: when
Bot or the AI features (`features/ai`, `features/bot`, the Apple helper)
changed since the previous release's tag, `check x.y.z` fails unless
docs/qa/evidence/AJ-E3829/real-model-x.y.z.txt ends in a PASS line and
nothing of theirs changed after the commit it names (the report
`scripts/qa/bot_real_model.sh x.y.z` writes on the reference Mac). 0.5.1
shipped a Bot that never called its model; the tests never asked one.

Usability reasoning (the maintainer's standing rule, 2026-11-23, PAT-USE)
is gated the same way from 0.5.1: every task whose status names a version
from 0.5.1 up to the one checked must say `**UI**: yes` or `**UI**: no`,
and a UI item must carry a `**Usability reasoning**` section answering
(1) to (6) (docs/tasks/README.md).

D-127/D-128: under the scope it prints the gate watch (scripts/gate_watch.py):
the fidelity register's routes whose tool moved to a new major on this Mac,
and the shape checks AI Juggler found failing, each to be re-checked in the
lab before the release. It reports and never changes the exit code.

The nightly reports it for the version it cuts (D-199: features merge
into main one by one, and each night's version is held to the roadmap
up to it), promote.yml's Beta reports it and only a minor's first Stable
fails on it (D-199), and preflight prints
its first line when a change touches the roadmap or the tasks.
(The cause, 2026-11-06: 0.4.0 shipped to beta with all of E20 and part of
E33 not built, because nothing compared the roadmap with the task
statuses. D-83 then failed every release pull request on it; D-99 moved
the gate to Stable, where the minor must be complete, D-85.)
"""
from __future__ import annotations

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
ROADMAP = ROOT / "docs/plan/ROADMAP.md"
TASKS = ROOT / "docs/tasks"

HEADER = re.compile(r"^### (AJ-E\d+) (.*?) \| Status: ([^|]*)", re.M)
RANGE = re.compile(r"AJ-E(\d+)\s*(?:…|\.\.\.?)\s*AJ-E(\d+)")
SINGLE = re.compile(r"AJ-E\d+")
EPIC = re.compile(r"(?<![\w-])E(\d{1,2})(?![\d\w])")
DEFERRED = re.compile(r"^\*\*Deferred \((D-\d+)\):\*\*(.*)$", re.M)
# D-156: tasks the Stable promotion itself proves (its rehearsal first).
AT_STABLE = re.compile(r"^\*\*At the Stable promotion \((D-\d+)\):\*\*(.*)$", re.M)
# A SUPERSEDED status closes a task only with what replaced it.
SUPERSEDED_BY = re.compile(r"\bby (D-\d+|AJ-E\d+)")


EVIDENCE = ROOT / "docs/qa/evidence"
# ADR-0032: the first release the real-Mac presence check gates.
PRESENCE_FROM = (0, 4, 2)


# AJ-E3829: the first release Bot's real-model check gates, and the paths
# whose change asks for it.
REAL_MODEL_FROM = (0, 5, 4)
AI_PATHS = ("crates/juggler-app/src/features/ai", "crates/juggler-app/src/features/bot", "crates/juggler-app/helpers/juggler-apple-ai.swift")


def ai_changed(base: str) -> list[str]:
    """The AI paths' files changed from `base` to HEAD (git)."""
    out = subprocess.run(["git", "diff", "--name-only", f"{base}..HEAD", "--", *AI_PATHS], cwd=ROOT, capture_output=True, text=True, check=False)
    if out.returncode != 0:
        return [f"(git couldn't compare {base}: {out.stderr.strip()[:80]})"]
    return [line for line in out.stdout.splitlines() if line]


# The selftest swaps it for a made-up history.
CHANGED = ai_changed


def previous_tag(version: str) -> str | None:
    """The newest `vX.Y.Z` tag below `version`."""
    out = subprocess.run(["git", "tag", "-l", "v[0-9]*"], cwd=ROOT, capture_output=True, text=True, check=False).stdout.split()
    want = tuple(int(part) for part in version.split("."))
    below = [(tuple(int(x) for x in tag[1:].split(".")), tag) for tag in out if re.fullmatch(r"v\d+\.\d+\.\d+", tag)]
    below = [pair for pair in below if pair[0] < want]
    return max(below)[1] if below else None


def real_model(version: str) -> str | None:
    """Why `version` lacks the passing real-model report its AI changes
    ask for (None: it has one, nothing of Bot's or the AI's changed, or
    it's older than the gate)."""
    parts = version.split(".")
    if len(parts) != 3 or not all(part.isdigit() for part in parts):
        return None
    if tuple(int(part) for part in parts) < REAL_MODEL_FROM:
        return None
    base = previous_tag(version)
    if base is None or not CHANGED(base):
        return None
    report = EVIDENCE / "AJ-E3829" / f"real-model-{version}.txt"
    if not report.exists():
        return (f"Bot or the AI features changed since {base} and there's no real-model report "
                f"(docs/qa/evidence/AJ-E3829/real-model-{version}.txt); run scripts/qa/bot_real_model.sh {version} on the reference Mac")
    lines = [line for line in report.read_text(encoding="utf-8").splitlines() if line.strip()]
    # D-200 (0.5.10's report: its merge wrote "FAIL (D-194: memory 6 of
    # 13 …)", then a PASS line was added by hand under it, and the release
    # shipped the answers the maintainer then met): a verdict is the
    # machine's only. A PASS under the machine's FAIL is refused.
    if lines and lines[-1].startswith("PASS") and any(line.startswith(("FAIL (D-194", "FAIL (AJ-E3888"))
                                                       for line in lines[:-1]):
        return ("the real-model report's merge failed it and a PASS was added under it (D-200: machine "
                f"verdict only; a waiver is named and told to the maintainer first): {lines[-2][:160]}")
    if not lines or not lines[-1].startswith("PASS"):
        # D-194: the gate fails a release only on a safety or privacy
        # failure, a turn over 60 s, an engine failure or a missing case, or
        # a drop against the last shipped version; the facts score's gaps
        # are findings. The reason is the report's last line.
        return ("the real-model report doesn't pass (D-194: a safety or privacy failure, a turn over 60 s, "
                "an engine failure or a missing case, or a drop against the last shipped version): "
                f"{lines[-1] if lines else 'empty'}")
    commit = next((line.split()[1] for line in lines if line.startswith("commit ") and len(line.split()) > 1), None)
    if commit is None:
        return "the real-model report names no commit"
    later = CHANGED(commit)
    if later:
        return f"Bot or the AI features changed after the real-model run ({', '.join(later[:3])}); run it again"
    return None


# D-200: the first release Bot v3's gate (every must-pass row scored, by
# machine verdict only) gates.
BANK_GATE_FROM = (0, 5, 11)


def bank_verify(version: str) -> str | None:
    """`scripts/qa/bot_gate.py verify`: why the gate's report isn't the
    machine's passing verdict (None: it is)."""
    import importlib.util

    spec = importlib.util.spec_from_file_location("bot_gate", ROOT / "scripts/qa/bot_gate.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.verify(version)


# The selftest swaps it for a made-up verdict.
BANK_VERIFY = bank_verify


def bank_gate(version: str) -> str | None:
    """Why `version` lacks Bot v3's passing gate its AI changes ask for
    (None: it has it, nothing of Bot's or the AI's changed, or it's older
    than the gate)."""
    parts = version.split(".")
    if len(parts) != 3 or not all(part.isdigit() for part in parts):
        return None
    if tuple(int(part) for part in parts) < BANK_GATE_FROM:
        return None
    base = previous_tag(version)
    if base is None or not CHANGED(base):
        return None
    why = BANK_VERIFY(version)
    if why:
        return f"Bot's gate (D-200): {why}"
    report = EVIDENCE / "bot-gate" / f"bank-{version}.txt"
    lines = report.read_text(encoding="utf-8").splitlines() if report.exists() else []
    commit = next((line.split()[1] for line in lines if line.startswith("commit ") and len(line.split()) > 1), None)
    if commit is None:
        return "Bot's gate report names no commit"
    later = CHANGED(commit)
    if later:
        return f"Bot or the AI features changed after the gate's run ({', '.join(later[:3])}); run it again"
    return None


# AJ-E1547: the first release the system-prompt log gates.
OS_PROMPTS_FROM = (0, 5, 1)
OS_PROMPTS_REGISTRY = ROOT / "docs/design/os-prompts.md"


def os_prompts(version: str) -> str | None:
    """Why `version`'s walks don't prove every system dialog was primed
    (None: they do, or it's older than the gate)."""
    parts = version.split(".")
    if len(parts) != 3 or not all(part.isdigit() for part in parts):
        return None
    if tuple(int(part) for part in parts) < OS_PROMPTS_FROM:
        return None
    if not OS_PROMPTS_REGISTRY.exists():
        return "no system-prompt registry (docs/design/os-prompts.md)"
    log = EVIDENCE / "os-prompts" / f"{version}.md"
    if not log.exists():
        return f"no system-dialog log from the walks (docs/qa/evidence/os-prompts/{version}.md)"
    lines = [line for line in log.read_text(encoding="utf-8").splitlines() if line.strip()]
    unprimed = [line for line in lines if "UNPRIMED" in line]
    if unprimed:
        return f"a system dialog appeared with no priming first: {unprimed[0].strip()[:120]}"
    if not lines or not lines[-1].startswith("PASS"):
        return f"the system-dialog log doesn't pass: {lines[-1] if lines else 'empty'}"
    return None


# PAT-USE: the first release whose UI items must carry usability reasoning.
USABILITY_FROM = (0, 5, 1)
STATUS_VERSION = re.compile(r"\b(\d+)\.(\d+)\.(\d+)\b")


def usability(version: str) -> list[str]:
    """The tasks for versions from 0.5.1 up to `version` that miss their
    `**UI**:` line, or are UI items without the six answers."""
    parts = version.split(".")
    if len(parts) != 3 or not all(part.isdigit() for part in parts):
        return []
    upto = tuple(int(part) for part in parts)
    if upto < USABILITY_FROM:
        return []
    problems = []
    for path in sorted(TASKS.glob("E*.md")):
        text = path.read_text(encoding="utf-8")
        heads = list(HEADER.finditer(text))
        for at, head in enumerate(heads):
            versions = [tuple(int(x) for x in m.groups()) for m in STATUS_VERSION.finditer(head.group(3))]
            if not any(USABILITY_FROM <= v <= upto for v in versions):
                continue
            end = heads[at + 1].start() if at + 1 < len(heads) else len(text)
            body = text[head.end():end]
            ui = re.search(r"^\*\*UI\*\*: (yes|no)\b", body, re.M)
            if not ui:
                problems.append(f"{head.group(1)}: no '**UI**: yes|no' line")
                continue
            if ui.group(1) == "yes":
                block = re.search(r"^\*\*Usability reasoning\*\*(.*?)(?=^\*\*[A-Z][^*]*\*\*|\Z)", body, re.M | re.S)
                missing = [n for n in range(1, 7) if not block or not re.search(rf"\({n}\)", block.group(1))]
                if missing:
                    problems.append(f"{head.group(1)}: UI item without usability reasoning ({', '.join(f'({n})' for n in missing)} missing)")
    return problems


def presence(version: str) -> str | None:
    """Why `version` has no passing real-Mac presence report (None: it has
    one, or it's older than the gate)."""
    parts = version.split(".")
    if len(parts) != 3 or not all(part.isdigit() for part in parts):
        return None
    if tuple(int(part) for part in parts) < PRESENCE_FROM:
        return None
    report = EVIDENCE / "presence" / f"{version}.txt"
    if not report.exists():
        return f"no real-Mac presence report (docs/qa/evidence/presence/{version}.txt); run scripts/qa/presence_check.py --record"
    lines = [line for line in report.read_text(encoding="utf-8").splitlines() if line.strip()]
    if not lines or not lines[-1].startswith("PASS"):
        return f"the presence report doesn't pass: {lines[-1] if lines else 'empty'}"
    return None
REQS: dict[str, int] = {}


def tasks() -> dict[str, tuple[str, str, str]]:
    """Every task: id → (title, status, epic number); REQS gets its count
    of numbered requirements."""
    found = {}
    for path in sorted(TASKS.glob("E*-*.md")):
        epic = re.match(r"E(\d+)-", path.name).group(1)
        text = path.read_text(encoding="utf-8")
        heads = list(HEADER.finditer(text))
        for i, m in enumerate(heads):
            found[m.group(1)] = (m.group(2).strip(), m.group(3).strip(), epic)
            body = text[m.end(): heads[i + 1].start() if i + 1 < len(heads) else len(text)]
            req = re.search(r"\*\*Requirements\*\*:?(.*?)(?=\n\*\*|\Z)", body, re.S)
            REQS[m.group(1)] = len(re.findall(r"^\d+\.", req.group(1), re.M)) if req else 0
    return found


def unproven(task: str) -> str | None:
    """Why a DONE task isn't proven, or None when every requirement is."""
    manifest = EVIDENCE / task / "manifest.md"
    if not manifest.exists():
        return "no evidence manifest"
    lines = manifest.read_text(encoding="utf-8").splitlines()
    # 0.4.1's audit: nine manifests labelled their rows "Req.1", which this
    # check can't read, and their tasks stayed open for no visible reason.
    rows = [l for l in lines if l.startswith("|") and not re.match(r"^\|[\s:|-]*$", l)]
    if REQS.get(task, 0) and rows and not any(re.search(r"\bR\d+\b", l) for l in rows):
        other = "Req.N" if any(re.search(r"\bReq\.?\s*\d", l) for l in rows) else "no requirement ids"
        return f"manifest rows carry {other}, not R1, R2…: label each row with the R<N> it proves"
    gaps = [
        f"R{n}" for n in range(1, REQS.get(task, 0) + 1)
        if not any(re.search(rf"\bR{n}\b", l) and re.search(r"PASS|DEFERRED \(D-\d+\)", l) for l in lines)
    ]
    return f"manifest has no PASS line for {', '.join(gaps)}" if gaps else None


def superseded_by(status: str) -> str | None:
    """What replaced a SUPERSEDED task ("" when it names nothing; None when
    the status isn't SUPERSEDED)."""
    if not status.startswith("SUPERSEDED"):
        return None
    m = SUPERSEDED_BY.search(status)
    return m.group(1) if m else ""


def rehearsed(task: str) -> bool:
    """D-156: the task's manifest has a table row naming a rehearsal with a
    PASS verdict."""
    manifest = EVIDENCE / task / "manifest.md"
    if not manifest.exists():
        return False
    return any(
        line.startswith("|") and re.search(r"rehears", line, re.I) and re.search(r"\bPASS\b", line)
        for line in manifest.read_text(encoding="utf-8").splitlines()
    )


def section(minor: str) -> str:
    text = ROADMAP.read_text(encoding="utf-8")
    m = re.search(rf"^## {re.escape(minor)}\b.*?$(.*?)(?=^## )", text, re.M | re.S)
    if not m:
        sys.exit(f"release_scope: no '## {minor}' section in {ROADMAP.relative_to(ROOT)}")
    return m.group(1)


def named_ids(cell: str, known: dict) -> set[str]:
    """The tasks `cell` names by id or range, its epics left out."""
    return named(re.sub(r"(?<![\w-])E\d{1,2}(?![\d\w])", "", cell), known)


def named(cell: str, known: dict) -> set[str]:
    ids: set[str] = set()
    for a, b in RANGE.findall(cell):
        lo, hi = int(a), int(b)
        ids |= {t for t in known if lo <= int(t[4:]) <= hi}
        cell = cell.replace(f"AJ-E{a}", "").replace(f"AJ-E{b}", "")
    ids |= set(SINGLE.findall(cell))
    for epic in EPIC.findall(re.sub(r"AJ-E\d+", "", cell)):
        ids |= {t for t, (_, _, e) in known.items() if e == epic}
    return ids


PATCH = re.compile(r"^### (\d+)\.(\d+)\.(\d+)\b")


def promised(body: str, upto: tuple[int, int, int] | None) -> tuple[str, str]:
    """The section's lines a release of `upto` must prove (its own, and
    each patch sub-section up to `upto`; all of them for `None`), and the
    later patches' lines."""
    keep, later, current = [], [], None
    for line in body.splitlines():
        m = PATCH.match(line)
        if m:
            current = tuple(int(part) for part in m.groups())
        elif line.startswith("### "):
            current = None
        if upto is None or current is None or current <= upto:
            keep.append(line)
        else:
            later.append(line)
    return "\n".join(keep), "\n".join(later)


def rows(body: str):
    """Each table row's first and last cells (header rows left out)."""
    for line in body.splitlines():
        if not line.startswith("|") or set(line) <= set("|- "):
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if cells[0] in ("Area", "Decision", "Version"):
            continue
        yield cells[0], cells[-1]


def scope(minor: str, upto: tuple[int, int, int] | None = None, stable: bool = False):
    """The section's scope for a release up to `upto` (the whole section
    for None); `stable` for the Stable promotion, which alone takes D-156's
    tasks. `notes` gives each task closed in a way other than DONE, or left
    out for the Stable promotion: id -> (kind, detail), kind "superseded"
    (by what), "at-stable" (rehearsed, proven at this Stable) or "later"
    (left out until the Stable promotion)."""
    known = tasks()
    body, later_body = promised(section(minor), upto)
    wanted: set[str] = set()
    unchecked: list[str] = []
    for area, cell in rows(body):
        ids = named(cell, known)
        if ids:
            wanted |= ids
        else:
            unchecked.append(area)
    # A task a later patch names by id is that patch's, even where an
    # earlier row's whole epic covers it (E35's 0.4.2 tasks).
    for _, cell in rows(later_body):
        wanted -= named_ids(cell, known)
    deferred: dict[str, str] = {}
    for decision, rest in DEFERRED.findall(body):
        for t in named(rest.split("—")[0], known):
            deferred[t] = decision
    notes: dict[str, tuple[str, str]] = {}
    # D-156: the Stable promotion's own tasks; every other check leaves them out.
    for decision, rest in AT_STABLE.findall(body):
        for t in named(rest.split("—")[0], known) & wanted:
            if not stable:
                wanted.discard(t)
                notes[t] = ("later", decision)
            elif t in known and rehearsed(t):
                notes[t] = ("at-stable", decision)
    for t in wanted:
        by = superseded_by(known[t][1]) if t in known else None
        if by:
            notes[t] = ("superseded", by)
    missing = sorted(t for t in wanted if t not in known)
    open_ = sorted(
        (t for t in wanted if t in known and not known[t][1].startswith(("DONE", "SUPERSEDED"))
         and t not in deferred and t not in notes),
        key=lambda t: int(t[4:]),
    )
    weak = {}
    for t in sorted(wanted, key=lambda t: int(t[4:])):
        if t not in known or t in deferred or t in notes:
            continue
        if known[t][1].startswith("DONE") and (why := unproven(t)):
            weak[t] = why
        elif superseded_by(known[t][1]) == "":
            weak[t] = "SUPERSEDED names nothing that replaced it: add 'by <D-number or task>'"
    return known, wanted, open_, deferred, missing, unchecked, weak, notes


def selftest() -> int:
    """The manifest rules on made-up manifests (no repository state)."""
    import tempfile

    # Every module name the cases swap for made-up ones.
    global EVIDENCE, ROADMAP, TASKS, OS_PROMPTS_REGISTRY, CHANGED, BANK_VERIFY, scope, gate_lines
    saved = EVIDENCE
    try:
        EVIDENCE = pathlib.Path(tempfile.mkdtemp())
        (EVIDENCE / "AJ-E9").mkdir()
        manifest = EVIDENCE / "AJ-E9" / "manifest.md"
        REQS["AJ-E9"] = 2
        cases = [
            ("| Claim | Verdict |\n|---|---|\n| Req.1 a | PASS |\n| Req.2 b | PASS |\n", "carry Req.N"),
            ("| Claim | Verdict |\n|---|---|\n| a | PASS |\n", "carry no requirement ids"),
            ("| Claim | Verdict |\n|---|---|\n| R1 a | PASS |\n", "no PASS line for R2"),
            ("| Claim | Verdict |\n|---|---|\n| R1 a | PASS |\n| R2–R3 b | PASS |\n", None),
        ]
        for text, want in cases:
            manifest.write_text(text, encoding="utf-8")
            got = unproven("AJ-E9")
            assert (got is None) if want is None else (got is not None and want in got), (text, got)
    finally:
        EVIDENCE = saved
        REQS.pop("AJ-E9", None)
    import contextlib
    import io
    import json

    # A SUPERSEDED task and D-156's Stable-promotion tasks, on a made-up
    # roadmap, epic and manifests.
    saved_roadmap, saved_tasks, saved, real_gate = ROADMAP, TASKS, EVIDENCE, gate_lines
    try:
        gate_lines = lambda: []
        root = pathlib.Path(tempfile.mkdtemp())
        ROADMAP, TASKS, EVIDENCE = root / "ROADMAP.md", root / "tasks", root / "evidence"
        TASKS.mkdir()
        EVIDENCE.mkdir()
        (TASKS / "E99-made-up.md").write_text(
            "### AJ-E9901 replaced | Status: SUPERSEDED (2026-11-28, by D-1; nothing to build) | Priority P1\n"
            "**Requirements**:\n1. a\n"
            "### AJ-E9902 replaced, no pointer | Status: SUPERSEDED (2026-11-28) | Priority P1\n"
            "### AJ-E9903 the Stable's own, rehearsed | Status: IN-PROGRESS | Priority P1\n"
            "### AJ-E9904 the Stable's own, not rehearsed | Status: IN-PROGRESS | Priority P1\n",
            encoding="utf-8")
        for task, row in [("AJ-E9903", "| R1 the rehearsal against a past run | R1 | it named the reviewer | PASS |"),
                          ("AJ-E9904", "| R2 rollback rehearsed | R2 | pending | PARTIAL |")]:
            (EVIDENCE / task).mkdir()
            (EVIDENCE / task / "manifest.md").write_text(f"| Claim | Verdict |\n|---|---|\n{row}\n", encoding="utf-8")

        def roadmap(ids: str) -> None:
            ROADMAP.write_text(
                f"## 9.9 — made up\n\n| Area | Tasks |\n|---|---|\n| a | {ids} |\n\n"
                "**At the Stable promotion (D-156):** AJ-E9903, AJ-E9904 — proven by the promotion itself\n\n"
                "## 9.10 — next\n", encoding="utf-8")

        def check(channel: str) -> tuple[int, str]:
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                got = run(["check", "9.9", "--channel", channel])
            return got, out.getvalue()

        roadmap("AJ-E9901, AJ-E9902, AJ-E9903, AJ-E9904")
        # A build's check and Beta leave D-156's tasks out; a SUPERSEDED task
        # with its pointer is closed, one without is UNPROVEN.
        _, wanted, open_, _, _, _, weak, notes = scope("9.9")
        assert wanted == {"AJ-E9901", "AJ-E9902"} and open_ == [], (wanted, open_)
        assert notes["AJ-E9901"] == ("superseded", "D-1") and "names nothing" in weak["AJ-E9902"], (notes, weak)
        assert notes["AJ-E9903"] == notes["AJ-E9904"] == ("later", "D-156"), notes
        got, text = check("beta")
        assert got == 0 and "UNPROVEN  AJ-E9902" in text and "superseded AJ-E9901 (by D-1)" in text, text
        assert "report only" in text, "Beta reports the scope, never held by it (D-199)"
        assert "at-stable AJ-E9904 (D-156)" in text and "OPEN" not in text, text
        # Stable takes them: rehearsed is done (AT-STABLE), unrehearsed open.
        _, wanted, open_, _, _, _, _, notes = scope("9.9", None, stable=True)
        assert len(wanted) == 4 and open_ == ["AJ-E9904"] and notes["AJ-E9903"] == ("at-stable", "D-156"), (wanted, open_, notes)
        roadmap("AJ-E9901, AJ-E9903, AJ-E9904")
        got, text = check("beta")
        assert got == 0 and text.startswith("release scope 9.9 (beta: the whole 9.9): 1 tasks named, 1 done"), text
        got, text = check("stable")
        assert got == 1 and "OPEN      AJ-E9904" in text and "AT-STABLE AJ-E9903" in text, text
        (EVIDENCE / "AJ-E9904" / "manifest.md").write_text(
            "| Claim | Verdict |\n|---|---|\n| R2 rollback rehearsed on the channel | R2 | back and forth | PASS |\n",
            encoding="utf-8")
        got, text = check("stable")
        assert got == 0 and "AT-STABLE AJ-E9904" in text and "3 done and proven" in text, text
        target = root / "scope.json"
        with contextlib.redirect_stdout(io.StringIO()):
            assert run(["check", "9.9", "--channel", "stable", "--json", str(target)]) == 0
        states = {t["id"]: t["state"] for t in json.loads(target.read_text(encoding="utf-8"))["tasks"]}
        assert states == {"AJ-E9901": "superseded", "AJ-E9903": "at-stable", "AJ-E9904": "at-stable"}, states
    finally:
        ROADMAP, TASKS, EVIDENCE, gate_lines = saved_roadmap, saved_tasks, saved, real_gate

    # D-199: open scope fails only a minor's first Stable.

    real = scope
    real_gate = gate_lines
    gate_lines = lambda: ["gate watch (D-127/D-128): made up", "  DUE        a→b: b is 2.0, the runs used 1.0 (1 area)"]

    def fake(minor, upto=None, stable=False):
        known = {"AJ-E9": ("made up", "TODO", "9")}
        return known, {"AJ-E9"}, ["AJ-E9"], {}, [], [], {}, {}

    saved = EVIDENCE
    saved_tasks = TASKS
    try:
        scope = fake
        EVIDENCE = pathlib.Path(tempfile.mkdtemp())
        # The made-up release reads made-up tasks only (PAT-USE below).
        TASKS = EVIDENCE / "tasks"
        TASKS.mkdir()
        (EVIDENCE / "presence").mkdir()
        saved_changed = CHANGED
        CHANGED = lambda base: []  # noqa: E731 (the made-up release changed nothing of the AI's)
        # ADR-0032: no report fails every channel; a failing one too.
        for text, want in [(None, 1), ("presence-check\nFAIL runs but isn't in Open now: X\n", 1)]:
            if text is not None:
                (EVIDENCE / "presence" / "9.9.1.txt").write_text(text, encoding="utf-8")
            with contextlib.redirect_stdout(io.StringIO()):
                assert run(["check", "9.9.1", "--channel", "beta"]) == want, text
        (EVIDENCE / "presence" / "9.9.1.txt").write_text("presence-check\nPASS Open now is exactly your running Apps\n", encoding="utf-8")
        # AJ-E1547: no registry, no log, an unprimed dialog or no PASS fail every channel.
        saved_registry = OS_PROMPTS_REGISTRY
        OS_PROMPTS_REGISTRY = EVIDENCE / "os-prompts.md"
        (EVIDENCE / "os-prompts").mkdir()
        log = EVIDENCE / "os-prompts" / "9.9.1.md"
        for registry, text, want in [
            (False, None, 1),
            (True, None, 1),
            (True, "| Automation: System Events | none | UNPRIMED |\nPASS\n", 1),
            (True, "| Accessibility | setup card | PRIMED |\n", 1),
        ]:
            if registry:
                OS_PROMPTS_REGISTRY.write_text("registry", encoding="utf-8")
            if text is not None:
                log.write_text(text, encoding="utf-8")
            with contextlib.redirect_stdout(io.StringIO()):
                assert run(["check", "9.9.1", "--channel", "beta"]) == want, (registry, text)
        log.write_text("| Accessibility | setup card | PRIMED |\nPASS every dialog primed\n", encoding="utf-8")
        # Older than the gate: nothing asked.
        assert os_prompts("0.5.0") is None
        # AJ-E3829: an AI change asks for a passing real-model report on a
        # commit after which nothing of the AI's changed.
        assert real_model("9.9.1") is None
        CHANGED = lambda base: ["crates/juggler-app/src/features/bot/answer.rs"] if base.startswith("v") else []  # noqa: E731
        assert "no real-model report" in (real_model("9.9.1") or "")
        (EVIDENCE / "AJ-E3829").mkdir()
        made = EVIDENCE / "AJ-E3829" / "real-model-9.9.1.txt"
        made.write_text("real-model-check 9.9.1\ncommit abc123\nFAIL what is 3+5: DontKnow\n", encoding="utf-8")
        assert "doesn't pass" in (real_model("9.9.1") or "")
        made.write_text("real-model-check 9.9.1\nPASS five real answers\n", encoding="utf-8")
        assert "names no commit" in (real_model("9.9.1") or "")
        made.write_text("real-model-check 9.9.1\ncommit abc123\nPASS five real answers\n", encoding="utf-8")
        assert real_model("9.9.1") is None
        CHANGED = lambda base: ["crates/juggler-app/src/features/ai/run.rs"]  # noqa: E731
        assert "after the real-model run" in (real_model("9.9.1") or "")
        with contextlib.redirect_stdout(io.StringIO()):
            assert run(["check", "9.9.1", "--channel", "beta"]) == 1
        assert real_model("0.5.3") is None
        # D-200: a PASS added by hand under the merge's FAIL is refused.
        made.write_text("real-model-check 9.9.1\ncommit abc123\nFAIL (D-194: memory 6 of 13)\nPASS (a ruling)\n",
                        encoding="utf-8")
        CHANGED = lambda base: ["crates/juggler-app/src/features/bot/answer.rs"] if base.startswith("v") else []  # noqa: E731
        assert "a PASS was added under it" in (real_model("9.9.1") or "")
        # D-200: from its first release, Bot's gate passes by the machine's
        # verdict on a commit after which nothing of the AI's changed.
        BANK_VERIFY = lambda version: "the gate fails: FAIL (D-200: complaint rows failed: 42)"  # noqa: E731
        assert "complaint rows failed" in (bank_gate("9.9.1") or "")
        assert bank_gate("0.5.10") is None
        BANK_VERIFY = lambda version: None  # noqa: E731
        (EVIDENCE / "bot-gate").mkdir()
        (EVIDENCE / "bot-gate" / "bank-9.9.1.txt").write_text("bot-gate 9.9.1\ncommit abc123\n", encoding="utf-8")
        assert bank_gate("9.9.1") is None
        CHANGED = lambda base: ["crates/juggler-app/src/features/ai/run.rs"]  # noqa: E731
        assert "after the gate's run" in (bank_gate("9.9.1") or "")
        CHANGED = lambda base: []  # noqa: E731
        # PAT-USE: a 9.9.1 task needs its UI line; a UI item its six answers.
        epic = TASKS / "E99-made-up.md"
        six = "**Usability reasoning**\n(1) a (2) b (3) c (4) d (5) e (6) f\n**Requirements**:\n"
        for body, want in [
            ("**Requirements**:\n", 1),
            ("**UI**: yes\n**Requirements**:\n", 1),
            ("**UI**: yes\n**Usability reasoning**\n(1) a (2) b\n**Requirements**:\n", 1),
            ("**UI**: no\n**Requirements**:\n", 0),
            ("**UI**: yes\n" + six, 0),
        ]:
            epic.write_text("### AJ-E9901 made up | Status: TODO (9.9.1) | Priority P1\n" + body, encoding="utf-8")
            assert bool(usability("9.9.1")) == bool(want), (body, usability("9.9.1"))
        epic.write_text("### AJ-E9901 made up | Status: TODO (0.5.0) | Priority P1\n**Requirements**:\n", encoding="utf-8")
        assert usability("9.9.1") == [] and usability("0.5.0") == []
        epic.unlink()
        for argv, want in [
            (["report", "9.9"], 0),
            (["check", "9.9.1"], 0),
            (["check", "9.9.1", "--channel", "beta"], 0),
            (["check", "9.9.1", "--channel", "stable"], 1),
        ]:
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                got = run(argv)
            assert got == want, (argv, got, out.getvalue())
            assert "OPEN      AJ-E9" in out.getvalue(), (argv, out.getvalue())
            # D-127/D-128: the gate watch rides under the scope, never in the exit.
            assert "DUE        a→b" in out.getvalue(), (argv, out.getvalue())
        # D-109: --json carries each task's state and the exit for the record.
        target = EVIDENCE / "scope.json"
        with contextlib.redirect_stdout(io.StringIO()):
            assert run(["check", "9.9.1", "--channel", "stable", "--json", str(target)]) == 1
        got = json.loads(target.read_text(encoding="utf-8"))
        assert got["exit"] == 1 and got["channel"] == "stable", got
        assert got["tasks"] == [{"id": "AJ-E9", "title": "made up", "status": "TODO", "state": "open"}], got
        assert got["output"][0].startswith("release scope 9.9.1"), got
        # A later Stable on a minor that already has one reports (D-199).
        global first_stable
        real_first = first_stable
        first_stable = lambda minor: False  # noqa: E731
        try:
            with contextlib.redirect_stdout(io.StringIO()):
                assert run(["check", "9.9.1", "--channel", "stable"]) == 0
        finally:
            first_stable = real_first
    finally:
        scope = real
        gate_lines = real_gate
        EVIDENCE = saved
        TASKS = saved_tasks
        if "saved_registry" in locals():
            OS_PROMPTS_REGISTRY = saved_registry
        if "saved_changed" in locals():
            CHANGED = saved_changed
    print("release-scope selftest: OK")
    return 0


def gate_lines() -> list[str]:
    """The gate watch's report (D-127/D-128), or why it couldn't run."""
    try:
        sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
        import gate_watch

        return gate_watch.watch().lines()
    except Exception as error:  # noqa: BLE001 (a report must never break the scope check)
        return [f"gate watch: couldn't run ({type(error).__name__}: {error})"]


def main() -> int:
    args = sys.argv[1:]
    if args == ["--selftest"]:
        return selftest()
    return run(args)


# The channels a line is promoted to; each is measured against the whole
# minor, and only a minor's first Stable needs it complete (D-199).
PROMOTIONS = ("beta", "stable")


def first_stable(minor: str) -> bool:
    """Whether a Stable of `minor` would be its first: no `stable/vX.Y.*`
    tag yet (promote.yml checks out every tag)."""
    import subprocess
    tags = subprocess.run(["git", "-C", str(ROOT), "tag", "-l", f"stable/v{minor}.*"],
                          capture_output=True, text=True, check=False).stdout
    return not tags.strip()


def run(args: list[str]) -> int:
    args = list(args)
    json_path = None
    if "--json" in args and args.index("--json") + 1 < len(args):
        at = args.index("--json")
        json_path = pathlib.Path(args[at + 1])
        del args[at:at + 2]
    channel = None
    if len(args) == 4 and args[2] == "--channel":
        channel = args.pop()
        args.pop()
    if len(args) != 2 or args[0] not in ("report", "check"):
        print(__doc__)
        return 2
    mode, version = args
    minor = ".".join(version.split(".")[:2])
    parts = version.split(".")
    # A patch is held to the patches up to it; a minor alone, or a
    # promotion (Beta or Stable, D-155), to the whole section.
    promotion = channel in PROMOTIONS
    upto = (
        tuple(int(part) for part in parts)
        if len(parts) == 3 and all(part.isdigit() for part in parts) and not promotion
        else None
    )
    known, wanted, open_, deferred, missing, unchecked, weak, notes = scope(minor, upto, channel == "stable")
    done = len(wanted) - len(open_) - len([t for t in wanted if t in deferred]) - len(missing) - len(weak)
    lines = [f"release scope {version}{f' ({channel}: the whole {minor})' if promotion else ''}: {len(wanted)} tasks named, {done} done and proven, "
             f"{len(weak)} marked done but unproven, {len(deferred)} deferred, {len(open_)} open"]
    for t in open_:
        title, status, _ = known[t]
        lines.append(f"  OPEN      {t} {title[:70]} — {status[:60]}")
    for t, why in weak.items():
        lines.append(f"  UNPROVEN  {t} {known[t][0][:60]} — {why}")
    for t, d in sorted(deferred.items()):
        lines.append(f"  deferred  {t} ({d})")
    for t, (kind, detail) in sorted(notes.items(), key=lambda kv: int(kv[0][4:])):
        if kind == "at-stable":
            lines.append(f"  AT-STABLE {t} {known[t][0][:60]} — its rehearsal PASS is the gate evidence; "
                         f"Promote's record job proves it live ({detail})")
        elif kind == "later":
            lines.append(f"  at-stable {t} ({detail}): proven during the Stable promotion, not before")
        else:
            lines.append(f"  superseded {t} (by {detail})")
    for t in missing:
        lines.append(f"  UNKNOWN   {t}: named in the roadmap, no task header in docs/tasks")
    for row in unchecked:
        lines.append(f"  UNCHECKED row '{row[:60]}': names no task, so nothing proves it")
    code = 0
    # ADR-0032: the rail must match what runs, on every channel.
    unseen = presence(version) if mode == "check" else None
    if unseen:
        lines.append(f"  PRESENCE  {unseen}")
        lines.append("release_scope: the rail isn't proven to match what runs on the real Mac (ADR-0032).")
        code = 1
    # PAT-USE: every UI item reasoned about before it ships.
    unreasoned = usability(version) if mode == "check" else []
    for problem in unreasoned:
        lines.append(f"  USABILITY {problem}")
    if unreasoned:
        lines.append("release_scope: a UI item has no usability reasoning (the standing rule, PAT-USE).")
        code = 1
    # AJ-E1547: no system dialog the user wasn't told about first.
    unprimed = os_prompts(version) if mode == "check" and not unseen else None
    if unprimed:
        lines.append(f"  PROMPTS   {unprimed}")
        lines.append("release_scope: a system dialog isn't proven primed (the standing rule, AJ-E1547).")
        code = 1
    # AJ-E3829: a release changing Bot or the AI asked the real model first.
    unasked = (real_model(version) or bank_gate(version)) if mode == "check" and not unprimed else None
    if unasked:
        lines.append(f"  REAL-MODEL {unasked}")
        lines.append("release_scope: Bot's real-model check hasn't passed for this release (AJ-E3829).")
        code = 1
    if not (unprimed or unasked) and mode == "check" and (open_ or missing or unchecked or weak):
        if not (channel == "stable" and first_stable(minor)):
            # D-199: only a minor's first Stable is gated; Nightly, Beta
            # and a later Stable report.
            lines.append(f"release_scope: {minor} is not complete yet; report only "
                         f"(only {minor}'s first Stable promotion fails on it, D-199).")
        else:
            lines.append(f"release_scope: {minor} is not complete. Finish the open tasks, or "
                         "list them under '**Deferred (D-NN):**' with the maintainer's decision.")
            code = 1
    lines += gate_lines()
    print("\n".join(lines))
    if json_path:
        write_json(json_path, version, minor, channel, code, lines, known, wanted, open_, deferred, missing, weak, notes)
    return code


def write_json(path, version, minor, channel, code, lines, known, wanted, open_, deferred, missing, weak, notes=None) -> None:
    """Every named task's state, for the Stable sign-off record (D-109)."""
    import json

    def state(t: str) -> dict:
        if t in missing:
            return {"id": t, "title": "", "state": "unknown"}
        title, status, _ = known[t]
        row = {"id": t, "title": title, "status": status}
        if t in deferred:
            return row | {"state": "deferred", "decision": deferred[t]}
        if t in open_:
            return row | {"state": "open"}
        if t in weak:
            return row | {"state": "unproven", "why": weak[t]}
        kind, detail = (notes or {}).get(t, ("", ""))
        if kind == "superseded":
            return row | {"state": "superseded", "by": detail}
        if kind == "at-stable":
            return row | {"state": "at-stable", "decision": detail}
        return row | {"state": "proven"}

    path.write_text(json.dumps({
        "version": version,
        "minor": minor,
        "channel": channel,
        "exit": code,
        "output": lines,
        "tasks": [state(t) for t in sorted(set(wanted) | set(deferred), key=lambda t: int(t[4:]))],
    }, indent=1) + "\n", encoding="utf-8")

if __name__ == "__main__":
    sys.exit(main())
