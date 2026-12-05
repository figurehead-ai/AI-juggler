#!/usr/bin/env python3
"""AJ-E819 (D-128 point 2): the lab-Mac compatibility run.

When a tool updates, one run says whether AI Juggler still reads and
switches it, and says so where the update was noticed. Run it through
`scripts/qa/compat_run.sh` (the lab's clean environment, a bounded
lifetime); this file is the run itself. No tool is named here: what runs
for a tool is read from the gate watch and the adapters.

1. **What is due** comes from `scripts/gate_watch.py`: each installed tool
   (or desktop app) whose version differs from the last recorded compat
   run (`docs/qa/evidence/AJ-E819/last-run.json`), and the AJ-E808 switch
   routes it lists as due (a tool on a new major).
2. **For each tool** (`<tool>` and `<tool> app` share one family, the
   tool id's first word, which names its adapter's modules and test
   binaries):
   - its adapter's fixture suites: `cargo nextest` on juggler-adapters,
     every test of the family (the conformance suite's included);
   - its shape checks: each `compat_shape_check_<feature>` an adapter
     declares (an ignored test that reads only), against a lab profile's
     folder the installed version wrote (`--shape <feature>=<folder>`).
     Without a folder it is "not run: needs a lab profile" (the sign-in
     sitting), never a pass;
   - the switch routes due: `just switch-lab` with `--switch-lab`'s lab
     profiles (AJ-E808 records its cells), else "not run".
3. **One comment** on the matching `tool-update` issue (the title
   `scripts/tool_versions.py` opens: "Tool update: <name> <version>"), only
   with `--post`: "parsers pass, shapes match, switch routes pass", or each
   failing line. With no issue the result stays in the evidence folder; a
   second issue is never opened.
4. **A failure** is a bug against the tool and version (`bugs.md`); a shape
   check that fails drafts the compat entry that hides only that option
   for that version and later (`draft-compat.json`). The draft is published
   only through the Publish config workflow after review, never here.
5. **The record** moves forward only for a tool whose every part ran and
   passed; anything failed or not run stays due.

Lab profiles only, and read-only: the suites run on fixtures, a shape
check reads a lab folder, a switch route runs through `lab_env.sh` (its
recipe). Every step is its own process group, killed when the run's time
is up, and checked gone after.

Usage: compat_run.sh [--shape FEATURE=FOLDER]... [--switch-lab "PROJECT A B CODEX"]
                     [--only PROBE]... [--all] [--post] [--no-record]
                     [--minutes N] [--out DIR]
       compat_run.sh --selftest
"""
from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import re
import signal
import subprocess
import sys
import tempfile
import time
from dataclasses import dataclass, field
from pathlib import Path
from typing import Callable

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))

import gate_watch  # noqa: E402
import tool_versions  # noqa: E402

ADAPTERS = ROOT / "crates/juggler-adapters/src"
EVIDENCE = ROOT / "docs/qa/evidence/AJ-E819"
SCHEMA = ROOT / "config/remote/schema.json"
SHAPE_TEST = re.compile(r"fn compat_shape_check_([a-z0-9_]+)\s*\(")
NEXTEST_SUMMARY = re.compile(r"Summary \[.*?\]\s+(\d+) tests? run: (\d+) passed(?:.*?(\d+) failed)?")
HOME = str(Path.home())
USER = Path.home().name


@dataclass
class Step:
    """What one command did: its exit, its output, whether time ran out."""
    code: int
    out: str
    timed_out: bool = False


@dataclass
class Part:
    """One part of a tool's check: parsers, shapes or switch routes."""
    name: str            # parsers | shapes | switch routes
    verdict: str         # PASS | FAIL | NOT RUN
    words: str           # "parsers pass (412 tests)"
    failing: list[str] = field(default_factory=list)


@dataclass
class ToolResult:
    tool: str
    probes: dict[str, str]          # "<tool>" / "<tool> app" -> version
    parts: list[Part] = field(default_factory=list)
    draft: dict[str, dict] = field(default_factory=dict)  # compat values

    @property
    def verdict(self) -> str:
        verdicts = {p.verdict for p in self.parts}
        return "FAIL" if "FAIL" in verdicts else "NOT RUN" if "NOT RUN" in verdicts else "PASS"

    def summary(self) -> str:
        return ", ".join(p.words for p in self.parts)


def family(tool: str) -> str:
    """The tool id's first word: its adapter's modules and test binaries."""
    return tool.split("-")[0]


def scrub(text: str) -> str:
    """No home path or login name in evidence."""
    text = text.replace(HOME, "~")
    return text.replace(USER, "<user>") if len(USER) > 2 else text


def kept(out: str) -> str:
    """What a step's log keeps as evidence: its summary, failures, shape
    lines and errors (not every passing test), scrubbed."""
    lines = [line for line in out.splitlines()
             if re.search(r"Summary \[|^\s*(FAIL|TIMEOUT|SIG\w+)\b|^SHAPE |^error|panicked at|time was up", line)]
    return scrub("\n".join(lines[-400:])) + "\n"


def shape_checks(directory: Path = ADAPTERS) -> dict[str, str]:
    """feature -> family, for every shape check an adapter declares."""
    out: dict[str, str] = {}
    for path in sorted(directory.glob("*.rs")):
        for match in SHAPE_TEST.finditer(path.read_text(encoding="utf-8")):
            out[match.group(1)] = path.stem.split("_")[0]
    return out


# --- running a step ------------------------------------------------------

class Runner:
    """Each command in its own process group, within the run's deadline."""

    def __init__(self, deadline: float):
        self.deadline = deadline
        self.left_running: list[str] = []

    def __call__(self, argv: list[str], env: dict[str, str] | None = None) -> Step:
        left = self.deadline - time.monotonic()
        if left <= 0:
            return Step(124, "the run's time was up before this step", True)
        proc = subprocess.Popen(argv, cwd=ROOT, env={**os.environ, **(env or {})}, text=True,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                stdin=subprocess.DEVNULL, start_new_session=True)
        try:
            out, _ = proc.communicate(timeout=left)
            step = Step(proc.returncode, out or "")
        except subprocess.TimeoutExpired:
            os.killpg(proc.pid, signal.SIGTERM)
            try:
                out, _ = proc.communicate(timeout=10)
            except subprocess.TimeoutExpired:
                os.killpg(proc.pid, signal.SIGKILL)
                out, _ = proc.communicate()
            step = Step(124, (out or "") + "\n(the run's time was up: stopped)", True)
        # Nothing it started outlives it.
        try:
            os.killpg(proc.pid, 0)
            os.killpg(proc.pid, signal.SIGKILL)
            self.left_running.append(" ".join(argv[:4]))
        except ProcessLookupError:
            pass
        return step


def nextest(expr: str, ignored: bool = False) -> list[str]:
    argv = ["scripts/heavy.sh", "cargo", "nextest", "run", "--offline", "--locked", "--no-fail-fast",
            "-p", "juggler-adapters", "-E", expr]
    if ignored:
        argv += ["--run-ignored", "only", "--no-capture"]
    return argv


def failing_lines(out: str) -> list[str]:
    lines = [line.strip() for line in out.splitlines()]
    fails = [line for line in lines if re.match(r"^(FAIL|TIMEOUT|SIGSEGV|SIGABRT)\b", line)]
    return sorted(set(scrub(line) for line in fails))


# --- one tool ------------------------------------------------------------

def check_tool(tool: str, probes: dict[str, str], shapes: dict[str, Path], routes: list[str],
               switch_lab: str | None, out_dir: Path, run: Callable[..., Step],
               declared: dict[str, str], schema: dict) -> ToolResult:
    result = ToolResult(tool, probes)
    fam = family(tool)
    # Parsers: the adapter's fixture suites.
    step = run(nextest(f"test(/^{fam}/) | binary(/^{fam}/)"))
    (out_dir / f"suites-{fam}.txt").write_text(kept(step.out), encoding="utf-8")
    summary = NEXTEST_SUMMARY.search(step.out)
    count = int(summary.group(1)) if summary else 0
    if step.code == 0 and count > 0:
        result.parts.append(Part("parsers", "PASS", f"parsers pass ({count} tests)"))
    elif not summary and "could not compile" in step.out:
        # The tree didn't build (work in progress beside the run): nothing
        # was learnt about the tool, so no bug against it; it stays due.
        first = next((line.strip() for line in step.out.splitlines() if line.startswith("error")), "")
        result.parts.append(Part("parsers", "NOT RUN", "parsers not run (the suites didn't build)",
                                 [scrub(f"the suites didn't build: {first}")]))
    else:
        fails = failing_lines(step.out) or [f"the fixture suites ended with exit {step.code}"
                                            + (" (time was up)" if step.timed_out else "")
                                            + ("" if count else ", no test ran")]
        result.parts.append(Part("parsers", "FAIL", f"parsers FAIL ({len(fails)})", fails))
    # Shapes: each shape check this family declares.
    mine = sorted(feature for feature, owner in declared.items() if owner == fam)
    if not mine:
        result.parts.append(Part("shapes", "PASS", "shapes match (no shape check: it rewrites none of the tool's files)"))
    for feature in mine:
        folder = shapes.get(feature)
        if folder is None:
            result.parts.append(Part("shapes", "NOT RUN",
                                     f"shapes not run ({feature}: needs a lab profile's folder, --shape {feature}=<folder>)"))
            continue
        step = run(nextest(f"test(/compat_shape_check_{feature}$/)", ignored=True),
                   {"AIJ_COMPAT_SHAPE_DIR": str(folder)})
        (out_dir / f"shape-{feature}.txt").write_text(kept(step.out), encoding="utf-8")
        found = sorted({scrub(m) for m in re.findall(r"^SHAPE (.+)$", step.out, re.M)})
        if step.code == 0:
            result.parts.append(Part("shapes", "PASS", f"shapes match ({feature})"))
            continue
        fails = [f"{feature}: {line}" for line in found] or \
            [f"{feature}: the shape check ended with exit {step.code}" + (" (time was up)" if step.timed_out else "")]
        result.parts.append(Part("shapes", "FAIL", f"shapes FAIL ({feature})", fails))
        if found:
            version = probe_version(feature, probes)
            entry = draft_entry(feature, version, schema)
            if entry:
                result.draft.update(entry)
    # Switch routes due for this tool.
    mine_routes = [r for r in routes if route_tool(r) == tool]
    if not mine_routes:
        result.parts.append(Part("switch routes", "PASS", "switch routes pass (none due)"))
    elif not switch_lab:
        result.parts.append(Part("switch routes", "NOT RUN",
                                 f"switch routes not run ({len(mine_routes)} due: needs the lab's signed-in profiles, --switch-lab)",
                                 mine_routes))
    else:
        lab_out = out_dir / f"switch-{fam}"
        lab_out.mkdir(exist_ok=True)
        step = run(["just", "switch-lab", *switch_lab.split(), str(lab_out)])
        (out_dir / f"switch-{fam}.txt").write_text(kept(step.out), encoding="utf-8")
        if step.code == 0:
            result.parts.append(Part("switch routes", "PASS", f"switch routes pass ({len(mine_routes)})"))
        else:
            result.parts.append(Part("switch routes", "FAIL", "switch routes FAIL",
                                     failing_lines(step.out) or [f"just switch-lab ended with exit {step.code}"]))
    return result


def route_tool(line: str) -> str | None:
    match = re.search(r": (\S+) is ", line)
    return match.group(1) if match else None


def probe_version(feature: str, probes: dict[str, str]) -> str | None:
    """The version a feature's shape check was run on: an app's feature
    (`*_app_*`) is the desktop app's, else the command's."""
    app = [v for k, v in probes.items() if k.endswith(" app")]
    command = [v for k, v in probes.items() if not k.endswith(" app")]
    pick = app if "_app_" in feature else command
    return pick[0] if pick else None


def draft_entry(feature: str, version: str | None, schema: dict) -> dict[str, dict]:
    """R3: the compat values that hide only `feature`, from `version` on,
    keeping its compiled lower bound (a range's max is exclusive)."""
    if not version:
        return {}
    for section in schema.get("sections", []):
        control = section.get("controls", {}).get(f"{feature}_versions")
        if section.get("name") == "compat" and control:
            default = control.get("versions", {}).get("default", {})
            values = {"max": version}
            if default.get("min"):
                values = {"min": default["min"], "max": version}
            return {f"{feature}_versions": values}
    return {}


# --- the tool-update issue -----------------------------------------------

def issue_titles(tool: str, version: str) -> list[str]:
    feeds = [f for f in tool_versions.catalog() if f.tool == tool]
    return sorted({tool_versions.issue_title(f, version) for f in feeds})


def find_issue(repo: str, title: str) -> int | None:
    done = subprocess.run(["gh", "issue", "list", "--repo", repo, "--state", "all", "--label", tool_versions.LABEL,
                           "--search", f'"{title}" in:title', "--json", "number,title", "--limit", "20"],
                          capture_output=True, text=True, check=False, timeout=60)
    if done.returncode:
        raise RuntimeError(done.stderr.strip()[:200] or "gh failed")
    rows = json.loads(done.stdout or "[]")
    return next((row["number"] for row in rows if row["title"] == title), None)


def comment_body(result: ToolResult, run_dir: str) -> str:
    lines = [f"Lab compatibility run (AJ-E819) on {', '.join(f'{k} {v}' for k, v in sorted(result.probes.items()))}:", ""]
    if result.verdict == "PASS":
        lines.append(result.summary() + ".")
    else:
        lines.append(f"**{result.verdict}**: {result.summary()}.")
        for part in result.parts:
            lines += [f"- {line}" for line in part.failing]
        if result.draft:
            lines += ["", "A compat entry that hides only the failing option is drafted beside the result; "
                      "it is published only through the Publish config workflow after review."]
    lines += ["", f"Evidence: `{run_dir}`. Posted by `scripts/qa/compat_run.sh`."]
    return "\n".join(lines)


# --- the run -------------------------------------------------------------

def plan(report: gate_watch.Report, only: list[str], everything: bool) -> dict[str, dict[str, str]]:
    """tool -> {probe: version} to check."""
    due = {c["probe"]: c["version"] for c in report.compat}
    if everything:
        due = dict(report.installed)
    if only:
        due = {k: v for k, v in report.installed.items() if k in only}
    tools: dict[str, dict[str, str]] = {}
    for probe, version in sorted(due.items()):
        tools.setdefault(probe.removesuffix(" app"), {})[probe] = version
    return tools


def write_result(out_dir: Path, results: list[ToolResult], notes: list[str]) -> None:
    rows = ["| Tool | Versions | Verdict | Result |", "|---|---|---|---|"]
    for r in results:
        versions = ", ".join(f"{k} {v}" for k, v in sorted(r.probes.items()))
        rows.append(f"| {r.tool} | {versions} | {r.verdict} | {r.summary()} |")
    body = [f"# Lab compatibility run, {out_dir.name}", "", *rows, ""]
    for r in results:
        for part in r.parts:
            body += [f"- {r.tool}, {part.name}: {line}" for line in part.failing]
    body += ["", *notes, ""]
    (out_dir / "result.md").write_text("\n".join(body), encoding="utf-8")
    (out_dir / "result.json").write_text(json.dumps([{
        "tool": r.tool, "probes": r.probes, "verdict": r.verdict, "summary": r.summary(),
        "parts": [{"name": p.name, "verdict": p.verdict, "words": p.words, "failing": p.failing} for p in r.parts],
    } for r in results], indent=2) + "\n", encoding="utf-8")
    bugs = [f"- BUG {r.tool} {', '.join(sorted(r.probes.values()))}: {line}"
            for r in results if r.verdict == "FAIL" for p in r.parts for line in p.failing]
    if bugs:
        (out_dir / "bugs.md").write_text("# Bugs against the tool and version\n\n" + "\n".join(bugs) + "\n", encoding="utf-8")
    draft = {k: v for r in results for k, v in r.draft.items()}
    if draft:
        (out_dir / "draft-compat.json").write_text(json.dumps({
            "_note": "A draft only: merge into config/remote/<channel>.json's compat values and publish "
                     "through the Publish config workflow after review (AJ-E2022).",
            "compat": {"schema": 1, "values": draft}}, indent=2) + "\n", encoding="utf-8")


def record(results: list[ToolResult], path: Path, run_dir: str) -> list[str]:
    """Moves the record forward for the tools that passed; returns them."""
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        data = {}
    versions = data.get("versions") if isinstance(data.get("versions"), dict) else {}
    moved = []
    for r in results:
        if r.verdict == "PASS":
            versions.update(r.probes)
            moved += sorted(r.probes)
    if moved:
        path.write_text(json.dumps({"at": dt.date.today().isoformat(), "run": run_dir,
                                    "versions": dict(sorted(versions.items()))}, indent=2) + "\n", encoding="utf-8")
    return moved


def run_dir_for(base: Path) -> Path:
    stem = dt.date.today().isoformat()
    for n in range(1, 100):
        path = base / (stem if n == 1 else f"{stem}-{n}")
        if not path.exists():
            path.mkdir(parents=True)
            return path
    raise RuntimeError("too many runs today")


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description="AJ-E819: the lab-Mac compatibility run")
    parser.add_argument("--selftest", action="store_true")
    parser.add_argument("--shape", action="append", default=[], metavar="FEATURE=FOLDER")
    parser.add_argument("--switch-lab", metavar='"PROJECT CLAUDE_A CLAUDE_B CODEX"')
    parser.add_argument("--only", action="append", default=[], metavar="PROBE")
    parser.add_argument("--all", action="store_true", help="every installed tool, due or not")
    parser.add_argument("--post", action="store_true", help="comment on the matching tool-update issue")
    parser.add_argument("--no-record", action="store_true")
    parser.add_argument("--minutes", type=float, default=60.0)
    parser.add_argument("--out", type=Path, default=EVIDENCE / "runs")
    parser.add_argument("--repo", default="figurehead-ai/AI-juggler")
    args = parser.parse_args(argv)
    if args.selftest:
        return selftest()
    shapes: dict[str, Path] = {}
    for item in args.shape:
        feature, _, folder = item.partition("=")
        if not folder or not Path(folder).expanduser().is_dir():
            print(f"compat_run: --shape {item}: not a folder", file=sys.stderr)
            return 2
        shapes[feature] = Path(folder).expanduser()
    report = gate_watch.watch()
    tools = plan(report, args.only, args.all)
    if not tools:
        print("compat_run: nothing due (every installed version was checked by the last run)")
        return 0
    deadline = time.monotonic() + args.minutes * 60
    runner = Runner(deadline)
    out_dir = run_dir_for(args.out)
    rel = scrub(str(out_dir.relative_to(ROOT) if out_dir.is_relative_to(ROOT) else out_dir))
    declared = shape_checks()
    schema = json.loads(SCHEMA.read_text(encoding="utf-8"))
    results = []
    for tool, probes in tools.items():
        print(f"compat_run: {tool} ({', '.join(f'{k} {v}' for k, v in probes.items())})", flush=True)
        result = check_tool(tool, probes, shapes, report.due, args.switch_lab, out_dir, runner, declared, schema)
        print(f"  {result.verdict}: {result.summary()}", flush=True)
        results.append(result)
    notes = [f"Run with: {' '.join(scrub(a) for a in argv) or '(no options)'}."]
    for result in results:
        for probe, version in sorted(result.probes.items()):
            titles = issue_titles(result.tool, version)
            number = None
            for title in titles:
                try:
                    number = find_issue(args.repo, title)
                except (RuntimeError, OSError, subprocess.TimeoutExpired, ValueError) as error:
                    notes.append(f"{probe} {version}: the tool-update issue couldn't be looked up ({error}).")
                    break
                if number:
                    break
            if not number:
                notes.append(f"{probe} {version}: no tool-update issue for it; the result stays here.")
                continue
            body = comment_body(result, rel)
            (out_dir / f"comment-{number}.md").write_text(body + "\n", encoding="utf-8")
            if args.post:
                done = subprocess.run(["gh", "issue", "comment", str(number), "--repo", args.repo, "--body-file",
                                       str(out_dir / f"comment-{number}.md")], capture_output=True, text=True,
                                      check=False, timeout=60)
                notes.append(f"{probe} {version}: commented on #{number}" if done.returncode == 0
                             else f"{probe} {version}: the comment on #{number} failed ({done.stderr.strip()[:120]})")
            else:
                notes.append(f"{probe} {version}: the comment for #{number} is drafted (comment-{number}.md); --post sends it.")
    if runner.left_running:
        notes.append("A step left processes running; they were stopped: " + "; ".join(runner.left_running))
    else:
        notes.append("No process the run started was left running (each step's process group checked).")
    write_result(out_dir, results, notes)
    if not args.no_record:
        moved = record(results, EVIDENCE / "last-run.json", rel)
        print(f"compat_run: record moved for {', '.join(moved) or 'nothing'}")
    print(f"compat_run: {rel}/result.md")
    return 1 if any(r.verdict == "FAIL" for r in results) else 0


# --- selftest ------------------------------------------------------------

def selftest() -> int:
    """Made-up tools and canned steps: no cargo, no network, no gh."""
    schema = {"sections": [{"name": "compat", "controls": {
        "tool_app_move_versions": {"versions": {"default": {"min": "4.0.0"}, "bounds": {"min": "4.0.0"}}}}}]}
    declared = {"tool_app_move": "tool"}
    ok = "        PASS [   0.1s] juggler-adapters tool_x::t\n     Summary [   1.0s] 12 tests run: 12 passed, 0 skipped\n"
    changed = ("SHAPE a file beside the records AI Juggler doesn't know (sessions.db)\n"
               "        FAIL [   0.1s] juggler-adapters tool_move::tests::compat_shape_check_tool_app_move\n")

    def canned(shape_out: Step):
        calls: list[tuple[list[str], dict]] = []

        def run(argv, env=None):
            calls.append((argv, env or {}))
            return shape_out if "--run-ignored" in argv else Step(0, ok)
        return run, calls

    with tempfile.TemporaryDirectory() as tmp:
        out = Path(tmp)
        lab = out / "lab"
        lab.mkdir()
        probes = {"tool-a": "2.1.0", "tool-a app": "6.0.1"}
        # Everything passes: the comment's words, the record moves.
        run, calls = canned(Step(0, ok))
        good = check_tool("tool-a", probes, {"tool_app_move": lab}, [], None, out, run, declared, schema)
        assert good.verdict == "PASS" and good.summary() == \
            "parsers pass (12 tests), shapes match (tool_app_move), switch routes pass (none due)", good.summary()
        assert calls[0][0][-2:] == ["-E", "test(/^tool/) | binary(/^tool/)"], calls[0]
        assert calls[1][1] == {"AIJ_COMPAT_SHAPE_DIR": str(lab)}, calls[1]
        # A fixture that changes shape fails, with its line, a bug and a
        # draft that hides only that option from that version on.
        run, _ = canned(Step(100, changed))
        bad = check_tool("tool-a", probes, {"tool_app_move": lab}, [], None, out, run, declared, schema)
        assert bad.verdict == "FAIL", bad.parts
        assert bad.parts[1].failing == ["tool_app_move: a file beside the records AI Juggler doesn't know (sessions.db)"]
        assert bad.draft == {"tool_app_move_versions": {"min": "4.0.0", "max": "6.0.1"}}, bad.draft
        body = comment_body(bad, "docs/qa/evidence/AJ-E819/runs/x")
        assert "**FAIL**" in body and "- tool_app_move: a file beside" in body and "Publish config" in body, body
        # No lab folder: not run, never a pass; a due route without the lab: not run.
        run, _ = canned(Step(0, ok))
        unrun = check_tool("tool-a", probes, {}, ["tool-a→tool-b: tool-a is 3.0, the runs used 2.0 (1 area)"],
                           None, out, run, declared, schema)
        assert unrun.verdict == "NOT RUN" and [p.verdict for p in unrun.parts] == ["PASS", "NOT RUN", "NOT RUN"]
        # A tree that doesn't build says nothing about the tool: not run, no bug.
        broken = check_tool("tool-b", {"tool-b": "1.0"}, {}, [], None, out,
                            lambda argv, env=None: Step(101, "error: missing documentation\nerror: could not compile `x`\n"),
                            declared, schema)
        assert broken.verdict == "NOT RUN" and "didn't build" in broken.parts[0].failing[0], broken.parts
        # A suite that runs no test isn't a pass.
        empty = check_tool("tool-b", {"tool-b": "1.0"}, {}, [], None, out,
                           lambda argv, env=None: Step(0, "Summary [ 0.1s] 0 tests run: 0 passed\n"), declared, schema)
        assert empty.verdict == "FAIL" and "no test ran" in empty.parts[0].failing[0], empty.parts
        # The files: result, bugs, draft; the record only for the pass.
        write_result(out, [good, bad], ["note"])
        assert "| tool-a | tool-a 2.1.0, tool-a app 6.0.1 | FAIL |" in (out / "result.md").read_text()
        assert "BUG tool-a 2.1.0, 6.0.1: tool_app_move" in (out / "bugs.md").read_text()
        draft = json.loads((out / "draft-compat.json").read_text())
        assert draft["compat"]["values"] == {"tool_app_move_versions": {"min": "4.0.0", "max": "6.0.1"}}
        path = out / "last-run.json"
        assert record([bad, unrun], path, "x") == [] and not path.exists()
        assert record([good], path, "x") == ["tool-a", "tool-a app"]
        assert json.loads(path.read_text())["versions"] == probes
        # What is due: the gate watch's compat list, grouped by tool.
        report = gate_watch.Report(installed={"tool-a": "2.1.0", "tool-a app": "6.0.1", "tool-c": "1.0"},
                                   compat=[{"probe": "tool-a app", "version": "6.0.1", "last": "6.0.0"}])
        assert plan(report, [], False) == {"tool-a": {"tool-a app": "6.0.1"}}
        assert plan(report, ["tool-c"], False) == {"tool-c": {"tool-c": "1.0"}}
        assert len(plan(report, [], True)) == 2
    # The real adapters declare the move's shape check, under their family.
    real = shape_checks()
    assert real and all(owner == family(owner) for owner in real.values()), real
    assert kept("        PASS [ 0.1s] x\n     Summary [ 1.0s] 2 tests run: 2 passed\nSHAPE a\n") == \
        "     Summary [ 1.0s] 2 tests run: 2 passed\nSHAPE a\n"
    assert scrub(f"{HOME}/x /tmp/{USER}-y") == "~/x /tmp/<user>-y" or len(USER) <= 2
    assert route_tool("a→b: tool-b is 3.0, the runs used 2.0 (1 area)") == "tool-b"
    # A step past the deadline never starts; a step's group is gone after.
    assert Runner(time.monotonic() - 1)(["true"]).timed_out
    runner = Runner(time.monotonic() + 30)
    assert runner(["sh", "-c", "sleep 30 >/dev/null 2>&1 & echo started"]).code == 0 and runner.left_running, runner.left_running
    slow = Runner(time.monotonic() + 1)(["sleep", "5"])
    assert slow.timed_out and slow.code == 124
    print("compat_run selftest: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
