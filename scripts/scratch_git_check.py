#!/usr/bin/env python3
"""The selftests that run git in a scratch folder never act on the repo a
hook runs for (0.5.10: preflight, run from the pre-push hook, ran
`critique_check.py --selftest`; its `git init` inherited the hook's
GIT_DIR and made the shared repo bare, so every worktree stopped working).

Each selftest that runs git runs here with GIT_DIR pointing at a scratch
repo, as a hook sets it; afterwards that repo must still be a working-tree
repo (`core.bare` false) with no refs the selftest made.

  scratch_git_check.py   exits 1, naming the selftest, if one touched it
"""

from __future__ import annotations

import os
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SELFTESTS = [
    [sys.executable, "scripts/critique_check.py", "--selftest"],
    [sys.executable, "scripts/hooks/private_terms.py", "--selftest"],
    [sys.executable, "-I", "scripts/qa/lab_seed_worktrees.py", "--selftest"],
]
LOCAL = {"GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR", "GIT_OBJECT_DIRECTORY"}


def state(repo: Path, worktree: Path) -> tuple[str, str, str]:
    """The shared repo's `core.bare`, its refs and the worktree's index, read without the hook's variables."""
    env = {k: v for k, v in os.environ.items() if k not in LOCAL}
    read = lambda *a: subprocess.run(["git", "-C", str(worktree), *a], capture_output=True, text=True, env=env).stdout.strip()  # noqa: E731
    bare = subprocess.run(["git", "config", "-f", str(repo / ".git" / "config"), "--get", "core.bare"],
                          capture_output=True, text=True, env=env).stdout.strip()
    return bare, read("for-each-ref"), read("ls-files", "-s")


def main() -> int:
    failures = 0
    for cmd in SELFTESTS:
        with tempfile.TemporaryDirectory() as tmp:
            # As in the incident: a push from a linked worktree, whose hook
            # gets GIT_DIR = that worktree's folder under the shared .git.
            repo, worktree = Path(tmp) / "shared", Path(tmp) / "wt"
            clean = {k: v for k, v in os.environ.items() if k not in LOCAL}
            git = lambda *a: subprocess.run(["git", "-C", str(repo), "-c", "user.name=t", "-c", "user.email=t@example.com", *a], check=True, env=clean, capture_output=True)  # noqa: E731
            subprocess.run(["git", "init", "-q", str(repo)], check=True, env=clean)
            git("commit", "-q", "--allow-empty", "-m", "start")
            git("worktree", "add", "-q", "--detach", str(worktree))
            before = state(repo, worktree)
            hook_env = dict(clean, GIT_DIR=str(repo / ".git" / "worktrees" / "wt"))
            ran = subprocess.run(cmd, cwd=ROOT, env=hook_env, capture_output=True, text=True)
            after = state(repo, worktree)
            name = " ".join(cmd[1:])
            if ran.returncode != 0:
                failures += 1
                print(f"scratch-git: {name} failed under a hook's GIT_DIR:\n{ran.stdout}{ran.stderr}", file=sys.stderr)
            if after != before:
                failures += 1
                print(f"scratch-git: {name} changed the repo GIT_DIR names: {before} -> {after}", file=sys.stderr)
    if failures:
        return 1
    print(f"scratch-git: OK ({len(SELFTESTS)} selftests leave a hook's repo alone)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
