#!/usr/bin/env python3
"""No kill by port that can hit a port's clients (0.5.4 RC walk incident).

`lsof -t -i :PORT` lists every process with the port open: the server AND
every client connected to it. Setting up the 0.5.4 UI1 walk, a stop by
`kill $(lsof -t -i :5181)` killed the Claude app's own Browser pane helper,
a client of the walk's server. A stop by port takes the listener only and
checks its name before the kill:

    pid=$(lsof -t -iTCP:5181 -sTCP:LISTEN)
    [ "$(ps -o comm= -p "$pid")" = node ] && kill "$pid"

Fails, in scripts/, crates/, ui/ (not node_modules), .github/, the
justfile and docs/ (run sheets are run as written):

  port-lsof   an `lsof` asking for pids (`-t`, also in a cluster: `-ti`,
              `-nPt`) of a network address (`-i…`) without `-sTCP:LISTEN`
              on the same line.
  kill-port   a kill fed by such an `lsof` (`kill $(lsof … -i…)`,
              `lsof … -i… | xargs kill`, `for p in $(lsof … -i…)`) with no
              name check (`comm=`) on that line or the 3 lines around it.

A line that names the ban itself (it says "bare", "never", "lint" or
"listener only") is allowed, as this docstring is.

Usage: scripts/kill_by_port_lint.py [--selftest]
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCANNED_DIRS = ("scripts", "crates", "ui", ".github", "docs")
SCANNED_FILES = ("justfile",)
SKIP_DIRS = {"target", "node_modules", "__pycache__", ".git", "dist", "test-results", "playwright-report", "_gallery"}
SUFFIXES = {".sh", ".bash", ".zsh", ".py", ".js", ".mjs", ".cjs", ".ts", ".tsx", ".rs", ".swift", ".md", ".yml", ".yaml", ".toml", ""}
SELF = Path(__file__).resolve()

LSOF = re.compile(r"\blsof\b(?P<args>[^|;&)`\n]*)")
PIDS_FLAG = re.compile(r"(?:^|\s)-[A-Za-z]*t[A-Za-z]*(?=\s|$|:)")
NET_FLAG = re.compile(r"(?:^|\s)-[A-Za-z]*i(?:\S*)")
KILL_FED = re.compile(r"\bkill\b[^\n]*\$\(\s*lsof|\blsof\b[^\n]*\|\s*xargs\s+(?:-\S+\s+)*kill\b|\bfor\s+\w+\s+in\s+\$\(\s*lsof")
NAMES_BAN = re.compile(r"\b(?:bare|never|lint|listener only)\b", re.I)


def port_lsof(line: str) -> bool:
    """An lsof asking for pids of a network address, listener not required."""
    for m in LSOF.finditer(line):
        args = " " + m.group("args")
        if PIDS_FLAG.search(args) and NET_FLAG.search(args) and "-sTCP:LISTEN" not in args:
            return True
    return False


def check_text(text: str) -> list[tuple[int, str, str]]:
    lines = text.splitlines()
    out: list[tuple[int, str, str]] = []
    for i, line in enumerate(lines):
        if NAMES_BAN.search(line):
            continue
        if port_lsof(line):
            out.append((i + 1, "port-lsof", line.strip()))
        if KILL_FED.search(line) and any(port_lsof(l) or "-i" in l for l in [line]):
            window = lines[max(0, i - 3): i + 4]
            if not any("comm=" in w for w in window):
                out.append((i + 1, "kill-port", line.strip()))
    return out


def files() -> list[Path]:
    found: list[Path] = []
    for d in SCANNED_DIRS:
        base = ROOT / d
        if not base.is_dir():
            continue
        for p in base.rglob("*"):
            if not p.is_file() or any(part in SKIP_DIRS for part in p.parts):
                continue
            if p.suffix in SUFFIXES and p.resolve() != SELF:
                found.append(p)
    for f in SCANNED_FILES:
        if (ROOT / f).is_file():
            found.append(ROOT / f)
    return found


def selftest() -> int:
    bad = [
        "kill $(lsof -t -i :5181)",
        "lsof -ti :5173 | xargs kill",
        "for p in $(lsof -nPt -iTCP:5181); do kill $p; done",
        "pid=$(lsof -t -i tcp:4373)",
    ]
    good = [
        "pid=$(lsof -t -iTCP:5181 -sTCP:LISTEN)",
        'for pid in $(lsof -t -iTCP:$p -sTCP:LISTEN); do c=$(ps -o comm= -p $pid); [ "$c" = node ] && kill $pid; done',
        "lsof -t +D /tmp/aij-lab",
        "lsof -p 123 -Fn",
        "A bare `lsof -t -i :<P>` also lists every client",
        "the pids came from `lsof -t -i :<P>`: rule 8 now takes the listener only",
    ]
    ok = True
    for s in bad:
        if not check_text(s):
            print(f"kill-by-port-lint selftest: missed: {s}")
            ok = False
    for s in good:
        if check_text(s):
            print(f"kill-by-port-lint selftest: false hit: {s} -> {check_text(s)}")
            ok = False
    print("kill-by-port-lint selftest: " + ("OK" if ok else "FAILED"))
    return 0 if ok else 1


def main() -> int:
    if "--selftest" in sys.argv[1:]:
        return selftest()
    problems = []
    for p in files():
        try:
            text = p.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        if "lsof" not in text:
            continue
        for n, rule, line in check_text(text):
            problems.append(f"{p.relative_to(ROOT)}:{n}: {rule}: {line[:160]}")
    if problems:
        print("kill-by-port-lint: a stop by port must take the listener only (-sTCP:LISTEN) and check its name (ps -o comm=) before kill:")
        for line in problems:
            print("  " + line)
        return 1
    print("kill-by-port-lint: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
