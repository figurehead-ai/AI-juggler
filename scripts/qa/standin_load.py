#!/usr/bin/env python3
"""AJ-E805 R3a: the load a lab's sessions put on AI Juggler, stand-in or
real, measured the same way for both, so the idle bar's stand-ins count
only when they match real sessions.

    standin_load.py watch OUT_DIR SECONDS --roots PID[,PID…] FOLDER [FOLDER…]
        for SECONDS (a bounded lifetime): every file event the system
        reports under each FOLDER (an Account's folder: what AI Juggler's
        folder watch hears, scripts/qa/fs_events.swift), and every second
        the process table's rows under each root pid (the session's
        process and everything it started: what AI Juggler's process
        reader lists for a watched session), by pid, parent and command
        name only
    standin_load.py report OUT_DIR [--sessions N] [--from T0] [--to T1]
        per session and minute: file events (all, the conversation files,
        everything else in the Account's folder), distinct files written,
        the process rows (mean and most), and processes started and ended

What it reads: file names from the system's file events (no file is
opened) and `ps -axo pid=,ppid=,comm=` (never arguments or environments,
D-37). It stops on its own after SECONDS, and on TERM or INT.
"""
from __future__ import annotations

import json
import os
import signal
import statistics
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent


def fs_binary() -> str:
    target = Path(os.environ.get("TMPDIR", "/tmp")) / "aij-fs-events"
    source = HERE / "fs_events.swift"
    if not target.exists() or source.stat().st_mtime > target.stat().st_mtime:
        subprocess.run(["swiftc", "-O", "-o", str(target), str(source)], check=True)
    return str(target)


def table() -> dict[int, tuple[int, str]]:
    out = subprocess.run(["ps", "-axo", "pid=,ppid=,comm="], capture_output=True, text=True, check=False).stdout
    rows = {}
    for line in out.splitlines():
        parts = line.strip().split(None, 2)
        if len(parts) == 3:
            rows[int(parts[0])] = (int(parts[1]), os.path.basename(parts[2]))
    return rows


def under(rows: dict[int, tuple[int, str]], roots: set[int]) -> dict[int, str]:
    """The roots and every process below them, by pid."""
    children: dict[int, list[int]] = {}
    for pid, (ppid, _) in rows.items():
        children.setdefault(ppid, []).append(pid)
    found, stack = {}, [r for r in roots if r in rows]
    while stack:
        pid = stack.pop()
        if pid in found:
            continue
        found[pid] = rows[pid][1]
        stack.extend(children.get(pid, []))
    return found


def watch(out: Path, seconds: float, roots: set[int], folders: list[str]) -> None:
    out.mkdir(parents=True, exist_ok=True)
    (out / "meta.json").write_text(json.dumps({"roots": sorted(roots), "folders": folders,
                                                "start": time.time(), "seconds": seconds}))
    fs = subprocess.Popen([fs_binary(), str(seconds), str(out / "fs.csv"), *folders])
    stop = {"now": False}

    def end(*_: object) -> None:
        stop["now"] = True

    signal.signal(signal.SIGTERM, end)
    signal.signal(signal.SIGINT, end)
    deadline = time.time() + seconds
    with open(out / "procs.csv", "w", encoding="utf-8") as sink:
        while time.time() < deadline and not stop["now"]:
            now = time.time()
            for pid, name in sorted(under(table(), roots).items()):
                sink.write(f"{now:.3f},{pid},{name.replace(',', ' ')}\n")
            sink.write(f"{now:.3f},-,-\n")  # a sample with nothing under the roots still counts
            sink.flush()
            time.sleep(max(0.0, 1.0 - (time.time() - now)))
    fs.terminate()
    fs.wait(timeout=10)


def conversation_file(path: str) -> bool:
    """A conversation file as the adapters name them: Claude Code's
    `projects/…/*.jsonl` (subagents' included), Codex's `sessions/…/rollout-*.jsonl`."""
    return path.endswith(".jsonl") and ("/projects/" in path or "/sessions/" in path)


def report(out: Path, sessions: int, t0: float | None, t1: float | None) -> None:
    meta = json.loads((out / "meta.json").read_text())
    events = []
    for line in (out / "fs.csv").read_text(encoding="utf-8", errors="replace").splitlines():
        stamp, flags, path = line.split(",", 2)
        events.append((float(stamp), int(flags, 16), path))
    samples: dict[float, set[int]] = {}
    names: dict[int, str] = {}
    for line in (out / "procs.csv").read_text(encoding="utf-8").splitlines():
        stamp, pid, name = line.split(",", 2)
        rows = samples.setdefault(float(stamp), set())
        if pid != "-":
            rows.add(int(pid))
            names[int(pid)] = name
    stamps = sorted(samples)
    start = t0 if t0 is not None else stamps[0]
    end = t1 if t1 is not None else stamps[-1]
    minutes = (end - start) / 60
    inside = [e for e in events if start <= e[0] <= end]
    conv = [e for e in inside if conversation_file(e[2])]
    other = [e for e in inside if not conversation_file(e[2])]
    kept = [s for s in stamps if start <= s <= end]
    counts = [len(samples[s]) for s in kept]
    started = ended = 0
    for before, after in zip(kept, kept[1:]):
        started += len(samples[after] - samples[before])
        ended += len(samples[before] - samples[after])
    per = minutes * max(sessions, 1)
    other_by: dict[str, int] = {}
    for _, _, path in other:
        key = next((part for part in ("/projects/", "/sessions/", "/todos/", "/statsig/", "/shell-snapshots/",
                                      "/session-env/", "/debug/", "/plans/", "/file-history/", "/log/", "/ide/")
                    if part in path), None) or Path(path).name
        other_by[key] = other_by.get(key, 0) + 1
    result = {
        "minutes": round(minutes, 2),
        "sessions": sessions,
        "file events / session / min": round(len(inside) / per, 2),
        "conversation-file events / session / min": round(len(conv) / per, 2),
        "other file events / session / min": round(len(other) / per, 2),
        "files written / session": round(len({e[2] for e in inside}) / max(sessions, 1), 2),
        "process rows / session (mean)": round(statistics.mean(counts) / max(sessions, 1), 2) if counts else 0,
        "process rows (most, all sessions)": max(counts) if counts else 0,
        "processes started / session / min": round(started / per, 2),
        "processes ended / session / min": round(ended / per, 2),
        "process names": sorted(set(names.values())),
        "other files by kind (events)": dict(sorted(other_by.items(), key=lambda kv: -kv[1])[:12]),
    }
    print(json.dumps(result, indent=2))


def main() -> None:
    args = sys.argv[1:]
    if len(args) < 2:
        sys.exit(__doc__)
    flag = lambda name: args[args.index(name) + 1] if name in args else None  # noqa: E731
    if args[0] == "watch":
        roots = {int(p) for p in (flag("--roots") or "").split(",") if p}
        rest = [a for i, a in enumerate(args[3:], start=3) if a != "--roots" and args[i - 1] != "--roots"]
        watch(Path(args[1]), float(args[2]), roots, rest)
    elif args[0] == "report":
        report(Path(args[1]), int(flag("--sessions") or 1),
               float(flag("--from")) if flag("--from") else None, float(flag("--to")) if flag("--to") else None)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
