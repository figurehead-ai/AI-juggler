#!/usr/bin/env python3
"""CPU by thread of a lab AI Juggler build, read by pid only (AJ-E805).

    idle_threads.py watch PID OUT.csv [--every S] [--seconds N]
        every S seconds (default 1) each thread's cumulative user+system
        CPU time (ns) and name, one CSV line per thread:
        epoch, thread id, name, cpu ns
    idle_threads.py top OUT.csv T0 T1 [--n 25]
        each thread name's share of one core (%) from T0 to T1 (epoch
        seconds), largest first; threads that started or ended inside the
        window count from their first or to their last sample
    idle_threads.py series OUT.csv NAME [--every S]
        one thread name's % of one core in each S-second step (default 10),
        to see a cadence (a sweep every few minutes, a tick)

Nothing is attached to the process (no `sample`, debugger or profiler, which
on an ad-hoc signed build asks for the developer-tools password): it reads
the thread list and each thread's counters with libproc's `proc_pidinfo`
(PROC_PIDLISTTHREADS, PROC_PIDTHREADINFO, PROC_PIDTASKINFO), the calls `ps -M` and Activity
Monitor make, for a process of this user. A thread's name is the one the
program gave it (Rust's `thread::Builder::name`, WebKit's own); unnamed
threads share the name "-".
"""
from __future__ import annotations

import ctypes
import sys
import time

_lib = ctypes.CDLL("/usr/lib/libproc.dylib")
_lib.proc_pidinfo.restype = ctypes.c_int
_lib.proc_pidinfo.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_uint64, ctypes.c_void_p, ctypes.c_int]

PROC_PIDTASKINFO = 4
PROC_PIDTHREADINFO = 5
PROC_PIDLISTTHREADS = 6


class TaskInfo(ctypes.Structure):
    _fields_ = [(name, ctypes.c_uint64) for name in (
        "virtual_size", "resident_size", "total_user", "total_system", "threads_user", "threads_system")] + [
        (name, ctypes.c_int32) for name in (
            "policy", "faults", "pageins", "cow_faults", "messages_sent", "messages_received",
            "syscalls_mach", "syscalls_unix", "csw", "threadnum", "numrunning", "priority")]


class Timebase(ctypes.Structure):
    _fields_ = [("numer", ctypes.c_uint32), ("denom", ctypes.c_uint32)]


_timebase = Timebase()
ctypes.CDLL(None).mach_timebase_info(ctypes.byref(_timebase))


def task(pid: int) -> TaskInfo | None:
    """The process's task record: its CPU time with its ended threads' (the
    task's total) and its live threads' alone, in Mach ticks; its counts of
    system calls, context switches and threads."""
    info = TaskInfo()
    if _lib.proc_pidinfo(pid, PROC_PIDTASKINFO, 0, ctypes.byref(info), ctypes.sizeof(info)) <= 0:
        return None
    return info


def ticks_ns(ticks: int) -> int:
    return ticks * _timebase.numer // _timebase.denom


class ThreadInfo(ctypes.Structure):
    _fields_ = [
        ("user", ctypes.c_uint64),
        ("system", ctypes.c_uint64),
        ("cpu_usage", ctypes.c_int32),
        ("policy", ctypes.c_int32),
        ("run_state", ctypes.c_int32),
        ("flags", ctypes.c_int32),
        ("sleep_time", ctypes.c_int32),
        ("curpri", ctypes.c_int32),
        ("priority", ctypes.c_int32),
        ("maxpriority", ctypes.c_int32),
        ("name", ctypes.c_char * 64),
    ]


def threads(pid: int) -> list[tuple[int, str, int]] | None:
    """(thread id, name, cpu ns) for each thread, or None once it's gone."""
    size = 4096
    while True:
        buf = (ctypes.c_uint64 * size)()
        got = _lib.proc_pidinfo(pid, PROC_PIDLISTTHREADS, 0, buf, ctypes.sizeof(buf))
        if got <= 0:
            return None
        if got < ctypes.sizeof(buf):
            break
        size *= 2
    out = []
    for handle in buf[: got // 8]:
        info = ThreadInfo()
        if _lib.proc_pidinfo(pid, PROC_PIDTHREADINFO, handle, ctypes.byref(info), ctypes.sizeof(info)) <= 0:
            continue
        name = info.name.decode("utf-8", "replace").replace(",", " ") or "-"
        out.append((handle, name, info.user + info.system))
    return out


def watch(pid: int, path: str, every: float, total: float) -> None:
    end = time.time() + total
    with open(path, "a", encoding="utf-8") as sink:
        while time.time() < end:
            now = time.time()
            rows = threads(pid)
            if rows is None:
                return
            for handle, name, ns in rows:
                sink.write(f"{now:.3f},{handle},{name},{ns}\n")
            info = task(pid)
            if info is not None:
                # The task's own line: CPU with ended threads, CPU of the
                # live threads, system calls (Unix, Mach), context switches.
                ended = ticks_ns(info.total_user + info.total_system) - ticks_ns(info.threads_user + info.threads_system)
                sink.write(f"{now:.3f},task,ended threads,{ended}\n")
                sink.write(f"{now:.3f},task,syscalls unix (count),{info.syscalls_unix}\n")
                sink.write(f"{now:.3f},task,syscalls mach (count),{info.syscalls_mach}\n")
                sink.write(f"{now:.3f},task,context switches (count),{info.csw}\n")
            sink.flush()
            time.sleep(max(0.0, every - (time.time() - now)))


def read(path: str) -> dict[int | str, list[tuple[float, str, int]]]:
    rows: dict[int | str, list[tuple[float, str, int]]] = {}
    with open(path, encoding="utf-8") as source:
        for line in source:
            parts = line.rstrip("\n").split(",")
            if len(parts) != 4:
                continue
            key = parts[1] if parts[1] == "task" else int(parts[1])
            rows.setdefault(key if key != "task" else f"task:{parts[2]}", []).append((float(parts[0]), parts[2], int(parts[3])))
    return rows


def used(samples: list[tuple[float, str, int]], t0: float, t1: float) -> float:
    """CPU seconds a thread used between t0 and t1, from its samples."""
    inside = [s for s in samples if t0 <= s[0] <= t1]
    if not inside:
        return 0.0
    before = [s for s in samples if s[0] < t0]
    start = before[-1][2] if before else inside[0][2]
    return (inside[-1][2] - start) / 1e9


def top(path: str, t0: float, t1: float, n: int) -> None:
    by_name: dict[str, float] = {}
    counts: dict[str, float] = {}
    for key, samples in read(path).items():
        if isinstance(key, str):
            # the task's lines: ended threads' CPU (ns) and the counters
            (counts if "(count)" in key else by_name)[samples[-1][1]] = used(samples, t0, t1)
            continue
        by_name[samples[-1][1]] = by_name.get(samples[-1][1], 0.0) + used(samples, t0, t1)
    span = t1 - t0
    total = sum(by_name.values())
    print(f"all threads {total * 100 / span:.3f} % over {span:.0f} s")
    for name, many in counts.items():
        print(f"{many * 1e9 / span:10.1f} /s  {name}")
    for name, cpu in sorted(by_name.items(), key=lambda kv: -kv[1])[:n]:
        print(f"{cpu * 100 / span:8.3f} %  {name}")


def series(path: str, name: str, step: float) -> None:
    rows = [s for s in read(path).values() if s[-1][1] == name]
    stamps = sorted({s[0] for samples in rows for s in samples})
    if not stamps:
        return
    at = stamps[0]
    while at + step <= stamps[-1]:
        cpu = sum(used(samples, at, at + step) for samples in rows)
        print(f"{time.strftime('%H:%M:%S', time.localtime(at))} {cpu * 100 / step:7.3f}")
        at += step


def main() -> None:
    args = sys.argv[1:]
    if not args:
        sys.exit(__doc__)
    flag = lambda name, default: float(args[args.index(name) + 1]) if name in args else default  # noqa: E731
    if args[0] == "watch":
        watch(int(args[1]), args[2], flag("--every", 1.0), flag("--seconds", 3600.0))
    elif args[0] == "top":
        top(args[1], float(args[2]), float(args[3]), int(flag("--n", 25)))
    elif args[0] == "series":
        series(args[1], args[2], flag("--every", 10.0))
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
