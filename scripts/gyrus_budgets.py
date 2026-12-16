#!/usr/bin/env python3
"""The world model's budgets gate (`just gyrus-budgets`, ADR-0038 §3).

Every run checks gyrus's budgets in the CPU time each operation's thread
spent (`crates/gyrus/tests/budgets.rs`), at factor 1:

- 10k links, and the two tests that keep the measure honest, against the
  absolute budgets, always.
- 100k and 1M links: against the absolute budgets when the Mac is quiet
  (load average under its count of performance cores). When it is loaded,
  an interleaved A/B at each size instead (the coordinator's rulings,
  2026-12-15): the last release tag's gyrus and the tip's, eight runs each,
  alternating, both measured by the tip's harness. Each operation passes
  when the median of the tip's p95s is within its absolute budget (the
  promise), or else at most 1.1 times the median of the base's. A
  difference under 2 % of the operation's budget counts as the same: it
  can't move a budget, and a loaded Mac doesn't resolve it (touch's p95,
  about 0.3 ms, moved 0.06 ms between identical builds). So the A/B decides
  only an operation over its budget, and noise in tiny ones can't fail the
  gate. The gate then shows the injected per-node cost fails (over budget
  and past 1.1×), and says plainly which operations were judged by the A/B
  rather than their budget.

The base is built from a temporary worktree of the tag into its own
target (AIJuggler-shared-target/gyrus-ab/target, kept as a cache; the
worktree is removed after), through scripts/heavy.sh, gyrus and its
dependencies only, offline.

  python3 -I scripts/gyrus_budgets.py              # the gate
  python3 -I scripts/gyrus_budgets.py --mode ab    # force the A/B
  python3 -I scripts/gyrus_budgets.py --selftest   # the judge's own tests
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GYRUS = Path("crates/gyrus")
HARNESS = [GYRUS / "tests/budgets.rs", GYRUS / "benches/workload.rs"]
RATIO = 1.1
FLOOR_SHARE = 0.02
RUNS = 8
# Sizes the A/B takes over under load; 10k is absolute always.
LOADED = (("100k", 100_000, "budgets_at_100k_links"), ("1M", 1_000_000, "budgets_at_1m_links"))
# The budgets, ms (crates/gyrus/benches/workload.rs BUDGETS; the selftest
# checks they match).
BUDGETS = {
    "seed": 5.0,
    "expand": 5.0,
    "matches": 5.0,
    "as_of": 5.0,
    "rank": 1.0,
    "touch": 3.0,
    "forget": 20.0,
    "dream": 200.0,
}


def _ms(xs: list[float]) -> str:
    return ", ".join(f"{x:.3f}" for x in xs)


def median(xs: list[float]) -> float:
    xs = sorted(xs)
    mid = len(xs) // 2
    return xs[mid] if len(xs) % 2 else (xs[mid - 1] + xs[mid]) / 2


def judge(base: list[dict[str, float]], tip: list[dict[str, float]]) -> tuple[bool, list[str]]:
    """Each operation's median p95 (ms) of the runs: within its budget, or
    else tip against base (at most 1.1×, or under the noise floor). Returns
    (all pass, the table); a failing row starts `  {op} ` and holds `FAIL (`."""
    ok = True
    lines = [f"  {'operation':<8} {'base p95s (ms)':<58} {'tip p95s (ms)':<58} median base  median tip  ratio  verdict"]
    for op in BUDGETS:
        b = [run[op] for run in base if op in run]
        t = [run[op] for run in tip if op in run]
        if not b or not t:
            ok = False
            lines.append(f"  {op:<8} missing from {'base' if not b else 'tip'}: FAIL")
            continue
        med_b, med_t = median(b), median(t)
        ratio = med_t / med_b if med_b > 0 else float("inf")
        if med_t <= BUDGETS[op]:
            verdict = f"ok (within its {BUDGETS[op]} ms budget)"
        elif med_t <= RATIO * med_b or med_t - med_b < FLOOR_SHARE * BUDGETS[op]:
            verdict = f"ok by the A/B (over its {BUDGETS[op]} ms budget, within {RATIO}× {med_b:.3f})"
        else:
            ok = False
            verdict = (f"FAIL (over its {BUDGETS[op]} ms budget, > {RATIO}× the base "
                       f"and > {FLOOR_SHARE * BUDGETS[op]:.3f} ms)")
        lines.append(f"  {op:<8} {_ms(b):<58} {_ms(t):<58} {med_b:11.3f} {med_t:10.3f} {ratio:6.2f}  {verdict}")
    return ok, lines


def seed_failed(lines: list[str]) -> bool:
    """The judged table failed seed on a measured slowdown (both sides
    present), not on a missing row."""
    return any(line.split()[:1] == ["seed"] and "FAIL (" in line for line in lines)


def parse_ab(out: str) -> dict[str, float]:
    """`ab: op p50 p95 wall_p50 wall_p95` → {op: p95 of CPU time}. The test
    harness prints its own `test ab_measure ... ` before the first line, so
    a record starts wherever `ab: ` does."""
    got = {}
    for line in out.splitlines():
        at = line.find("ab: ")
        parts = line[at:].split() if at >= 0 else []
        if len(parts) == 6:
            try:
                got[parts[1]] = float(parts[3])
            except ValueError:
                continue
    return got


def selftest() -> int:
    fails = []

    def runs(**over: float) -> list[dict[str, float]]:
        return [dict({op: 1.0 for op in BUDGETS}, **over) for _ in range(RUNS)]

    def passes(base: list, tip: list) -> bool:
        return judge(base, tip)[0]

    if not passes(runs(), runs()):
        fails.append("the same numbers must pass")
    # Within its budget passes, whatever the base: touch 0.39 against 0.33,
    # as_of 0.29 against 0.16 (identical builds on a loaded Mac).
    if not passes(runs(touch=0.33, as_of=0.16), runs(touch=0.39, as_of=0.29)):
        fails.append("tiny operations within their budgets must pass")
    # Over budget: the A/B decides. 1.05× passes, 2× fails, on seed.
    if not passes(runs(seed=7.0), runs(seed=7.3)):
        fails.append("seed over budget at 1.04× the base must pass by the A/B")
    if passes(runs(seed=7.0), runs(seed=14.0)) or not seed_failed(judge(runs(seed=7.0), runs(seed=14.0))[1]):
        fails.append("seed over budget at 2× the base must fail, on seed")
    # The injected cost at 10k: base 1.6 ms, tip 11.6 ms: over budget and past 1.1×.
    if not seed_failed(judge(runs(seed=1.6), runs(seed=11.6))[1]):
        fails.append("the injected cost must fail seed")
    # Over budget but under the noise floor (forget 20 ms: 0.4 ms) passes.
    if not passes(runs(forget=21.0), runs(forget=21.3)):
        fails.append("forget over budget by noise under its floor must pass")
    # The median: one slow tip run doesn't decide.
    noisy = runs(seed=7.0)
    noisy[0] = dict(noisy[0], seed=30.0)
    if not passes(runs(seed=7.0), noisy):
        fails.append("one slow tip run must not fail")
    if median([3.0, 1.0, 2.0]) != 2.0 or median([4.0, 1.0, 2.0, 3.0]) != 2.5:
        fails.append("median")
    no_seed = [{op: 1.0 for op in BUDGETS if op != "seed"} for _ in range(RUNS)]
    if seed_failed(judge(no_seed, runs(seed=14.0))[1]):
        fails.append("seed missing from the base is not a measured seed failure")
    missing = [{op: 1.0 for op in BUDGETS if op != "dream"} for _ in range(RUNS)]
    if passes(runs(), missing):
        fails.append("an operation missing from the tip must fail")
    out = "test ab_measure ... ab: seed 4.0 5.5 4.1 5.9\nab: rank 0.001 0.002 0.001 0.002\nnoise\n"
    if parse_ab(out) != {"seed": 5.5, "rank": 0.002}:
        fails.append(f"parse_ab: {parse_ab(out)}")
    src = (ROOT / GYRUS / "benches/workload.rs").read_text()
    for op, ms in BUDGETS.items():
        if f'("{op}", {ms})' not in src:
            fails.append(f"BUDGETS out of step with workload.rs: {op} {ms}")
    for f in fails:
        print(f"gyrus_budgets selftest: FAIL: {f}")
    if not fails:
        print("gyrus_budgets selftest: OK")
    return 1 if fails else 0


def perf_cores() -> int:
    for key in ("hw.perflevel0.logicalcpu", "hw.physicalcpu"):
        try:
            n = int(subprocess.run(["sysctl", "-n", key], capture_output=True, text=True, check=True).stdout)
            if n > 0:
                return n
        except (OSError, subprocess.CalledProcessError, ValueError):
            pass
    return os.cpu_count() or 1


def built_exe(cwd: Path, env: dict[str, str], locked: bool) -> Path:
    """Builds gyrus's budgets test (release) and returns its executable."""
    cmd = [str(ROOT / "scripts/heavy.sh"), "cargo", "test", "--offline", "-p", "gyrus", "--release",
           "--test", "budgets", "--no-run", "--message-format=json"]
    if locked:
        cmd.insert(4, "--locked")
    run = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True)
    if run.returncode != 0:
        sys.stderr.write(run.stderr[-4000:])
        raise SystemExit(f"gyrus budgets: FAIL: the build in {cwd} failed")
    for line in run.stdout.splitlines():
        try:
            msg = json.loads(line)
        except json.JSONDecodeError:
            continue
        if msg.get("reason") == "compiler-artifact" and msg.get("target", {}).get("name") == "budgets" \
                and msg.get("executable"):
            return Path(msg["executable"])
    raise SystemExit(f"gyrus budgets: FAIL: no budgets executable from the build in {cwd}")


def measured(exe: Path, links: int, inject: bool) -> dict[str, float]:
    env = dict(os.environ, AIJ_GYRUS_AB_LINKS=str(links), AIJ_GYRUS_AB_INJECT="1" if inject else "0")
    run = subprocess.run([str(exe), "--exact", "ab_measure", "--nocapture", "--test-threads=1"],
                         env=env, capture_output=True, text=True)
    got = parse_ab(run.stdout)
    if run.returncode != 0 or not got:
        sys.stderr.write(run.stdout[-2000:] + run.stderr[-2000:])
        raise SystemExit(f"gyrus budgets: FAIL: the A/B measurement from {exe} failed")
    return got


def alternated(base_exe: Path, tip_exe: Path, links: int, inject_tip: bool) -> tuple[list, list]:
    base, tip = [], []
    for _ in range(RUNS):
        base.append(measured(base_exe, links, False))
        tip.append(measured(tip_exe, links, inject_tip))
    return base, tip


def git(*args: str, cwd: Path = ROOT) -> str:
    return subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, check=True).stdout.strip()


def base_tag() -> str:
    own = git("tag", "--points-at", "HEAD").split()
    cmd = ["describe", "--tags", "--abbrev=0", "--match", "v[0-9]*"]
    for tag in own:
        cmd += ["--exclude", tag]
    return git(*cmd, "HEAD")


def drop_worktree(src: Path) -> None:
    if src.exists():
        subprocess.run(["git", "worktree", "remove", "--force", str(src)], cwd=ROOT, capture_output=True)
        if src.exists():
            shutil.rmtree(src)
    subprocess.run(["git", "worktree", "prune"], cwd=ROOT, capture_output=True)


def ab(tip_exe: Path, target: Path, load: float, cores: int) -> int:
    tag = base_tag()
    shared = target.parent / "gyrus-ab"
    src, ab_target = shared / "src", shared / "target"
    shared.mkdir(parents=True, exist_ok=True)
    drop_worktree(src)
    print(f"gyrus budgets: loaded (load average {load:.1f}, {cores} performance cores): "
          f"100k and 1M links run an A/B, {tag}'s gyrus against the tip's, {RUNS} runs each, alternating")
    try:
        git("worktree", "add", "--detach", str(src), tag)
        for rel in HARNESS:
            shutil.copyfile(ROOT / rel, src / rel)
        manifest = src / GYRUS / "Cargo.toml"
        text = manifest.read_text()
        if "cpu-time" not in text:
            text = text.replace("[dev-dependencies]\n", "[dev-dependencies]\ncpu-time = { workspace = true }\n", 1)
            manifest.write_text(text)
        env = dict(os.environ, CARGO_TARGET_DIR=str(ab_target))
        base_exe = built_exe(src, env, locked=False)
        ok = True
        for name, links, _ in LOADED:
            base, tip = alternated(base_exe, tip_exe, links, False)
            size_ok, lines = judge(base, tip)
            ok = ok and size_ok
            print(f"gyrus budgets: {name} links, p95 of CPU time, {tag} (base) against the tip: "
                  + ("ok" if size_ok else "FAIL"))
            print("\n".join(lines))
        print(f"gyrus budgets: under this load (load average {load:.1f}, {cores} performance cores) an operation "
              f"over its budget at 100k or 1M links was judged against {tag} by the A/B, not by its budget; "
              "the rows say which.")
        # The A/B must fail on the injected cost (10k links: the judge is the same).
        ib, it = alternated(tip_exe, tip_exe, 10_000, True)
        _, ilines = judge(ib, it)
        print("gyrus budgets: the A/B on the injected per-node cost (10k links, the tip against itself + the cost):")
        print("\n".join(ilines))
        if not seed_failed(ilines):
            print("gyrus budgets: FAIL: the A/B didn't fail seed on the injected cost; it must")
            return 1
        print("gyrus budgets: the A/B fails the injected cost, as it must")
        print("gyrus budgets: " + ("ok (A/B)" if ok else f"FAIL: the tip is slower than {tag} past 1.1×"))
        return 0 if ok else 1
    finally:
        drop_worktree(src)


def main() -> int:
    args = sys.argv[1:]
    if args == ["--selftest"]:
        return selftest()
    mode = "auto"
    if len(args) == 2 and args[0] == "--mode" and args[1] in ("auto", "absolute", "ab"):
        mode = args[1]
    elif args:
        print(__doc__)
        return 2
    target = Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target")
    env = dict(os.environ, AIJ_BUDGET_FACTOR="1")
    tip_exe = built_exe(ROOT, env, locked=True)
    common = [str(tip_exe), "--include-ignored", "--nocapture", "--test-threads=1"]
    print("gyrus budgets: 10k links against the absolute budgets, and the measure's own tests")
    skips = [arg for _, _, test in LOADED for arg in ("--skip", test)]
    if subprocess.run([*common, *skips], env=env).returncode != 0:
        print("gyrus budgets: FAIL")
        return 1
    load, cores = os.getloadavg()[0], perf_cores()
    if mode == "absolute" or (mode == "auto" and load < cores):
        print(f"gyrus budgets: quiet (load average {load:.1f}, {cores} performance cores): "
              "100k and 1M links against the absolute budgets")
        code = 0
        for _, _, test in LOADED:
            code |= subprocess.run([*common, "--exact", test], env=env).returncode
        print("gyrus budgets: " + ("ok" if code == 0 else "FAIL"))
        return 0 if code == 0 else 1
    return ab(tip_exe, target, load, cores)


if __name__ == "__main__":
    sys.exit(main())
