#!/usr/bin/env python3
"""Where a lab's Dev copy may live (0.5.2 G38, the RW1 walk's V1).

AI Juggler runs its own `juggler-agent` only from a folder no other user
can change (AJ-E3013, `file_trust::executable_trust`): every entry on the
way, up to `/` and through any link, is root's or the user's, never
writable by others, and writable by its group only when that group is the
administrators' (wheel, admin). A Dev bundle under `/tmp` fails that
(`/private/tmp` is writable by everyone): Dev refuses its own bridge, no
launch gets hooks, and a session stays "Working" after its turn ended.
So the lab keeps its Dev copy in a folder of the user's own, and refuses
to open one that the app itself would refuse.

  lab_dev_place.py path           the lab's Dev copy: $AIJ_LAB_DEV_DIR, else
                                  ~/Dev/AIJuggler-shared-target/lab-dev, + "/AI Juggler Dev.app"
  lab_dev_place.py check <path>   exit 1, naming the entry, when the app would
                                  refuse what is at <path> (the entries that
                                  exist, as file_trust walks them)
  lab_dev_place.py owns <lab> <app>
                                  exit 0 when the lab may sign <app> again: it
                                  lies under the lab's HOME or the lab's Dev
                                  place (the folder `path` names). Any other
                                  bundle (a shared release candidate, a build
                                  folder's) is never touched (0.5.5 J1)
  lab_dev_place.py --selftest
"""
from __future__ import annotations

import os
import stat
import sys
import tempfile
from pathlib import Path

APP = "AI Juggler Dev.app"
# file_trust::ADMIN_GROUPS on a Mac: wheel and admin.
ADMIN_GROUPS = (0, 80)


def default_dir(env: dict[str, str] | None = None) -> Path:
    env = os.environ if env is None else env
    chosen = env.get("AIJ_LAB_DEV_DIR")
    if chosen:
        return Path(chosen)
    return Path(env.get("HOME", os.path.expanduser("~"))) / "Dev/AIJuggler-shared-target/lab-dev"


def entry_trusted(owner: int, group: int, mode: int, is_link: bool, me: int) -> bool:
    """file_trust::entry_trusted, the same rule on raw ids."""
    owner_ok = owner in (0, me)
    others_ok = mode & 0o002 == 0
    group_ok = mode & 0o020 == 0 or group in ADMIN_GROUPS
    return owner_ok and (is_link or (others_ok and group_ok))


def first_untrusted(path: Path, me: int) -> str | None:
    """The first entry on the way that the app would refuse, in words;
    None when every entry that exists passes. The path and the one it
    resolves to are both walked, as file_trust does."""
    entries: list[Path] = []
    for walk in (path, Path(os.path.realpath(path))):
        for entry in (walk, *walk.parents):
            if entry not in entries:
                entries.append(entry)
    for entry in entries:
        try:
            meta = os.lstat(entry)
        except FileNotFoundError:
            continue
        if meta.st_uid not in (0, me):
            return f"{entry} belongs to another user"
        if not entry_trusted(meta.st_uid, meta.st_gid, meta.st_mode, stat.S_ISLNK(meta.st_mode), me):
            return f"other users can change {entry}"
    return None


def owns(lab: Path, app: Path, env: dict[str, str] | None = None) -> bool:
    """Whether `app` is the lab's own to sign again (0.5.5 J1): under the
    lab's HOME or the lab's Dev place, both as resolved, so a link into
    either from elsewhere (or out of it) counts by where it leads."""
    real = Path(os.path.realpath(app))
    for place in (lab, default_dir(env)):
        root = Path(os.path.realpath(place))
        if real != root and root in real.parents:
            return True
    return False


def selftest() -> int:
    me = 501
    assert entry_trusted(0, 0, 0o755, False, me)
    assert entry_trusted(me, 20, 0o700, False, me)
    assert not entry_trusted(502, 20, 0o755, False, me), "another user's"
    assert not entry_trusted(0, 20, 0o775, False, me), "staff can write"
    assert not entry_trusted(0, 0, 0o1777, False, me), "a shared /tmp"
    assert entry_trusted(me, 80, 0o775, False, me), "the admins' group may write"
    assert entry_trusted(0, 20, 0o777, True, me), "a link's own mode means nothing"
    assert default_dir({"HOME": "/Users/someone"}) == Path("/Users/someone/Dev/AIJuggler-shared-target/lab-dev")
    assert default_dir({"HOME": "/x", "AIJ_LAB_DEV_DIR": "/y/lab"}) == Path("/y/lab")
    real_me = os.getuid()
    # The old place (RW1 V1): /tmp is everyone's, so a copy there is refused.
    if Path("/tmp").exists() and os.stat("/tmp").st_mode & 0o002:
        why = first_untrusted(Path("/tmp/aij-lab-dev") / APP / "Contents/MacOS/juggler-agent", real_me)
        assert why and "other users can change" in why, why
    # A folder of one's own, closed to others, passes when the way to it does.
    with tempfile.TemporaryDirectory(dir=os.path.expanduser("~")) as tmp:
        own = Path(tmp)
        own.chmod(0o700)
        if first_untrusted(own.parent, real_me) is None:
            assert first_untrusted(own / APP / "Contents/MacOS/juggler-agent", real_me) is None
            own.chmod(0o777)
            why = first_untrusted(own / APP, real_me)
            assert why == f"other users can change {own}", why
            own.chmod(0o700)
    # J1: the lab signs only its own copies again, never a shared candidate.
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp)
        lab, place, shared = base / "aij-lab-x", base / "lab-dev", base / "rc"
        for folder in (lab, place, shared):
            (folder / APP).mkdir(parents=True)
        env = {"HOME": "/nowhere", "AIJ_LAB_DEV_DIR": str(place)}
        assert owns(lab, lab / APP, env), "a bundle in the lab's HOME"
        assert owns(lab, place / APP, env), "the lab's Dev copy"
        assert not owns(lab, shared / APP, env), "a shared candidate"
        assert not owns(lab, lab, env) and not owns(lab, place, env), "the folders themselves"
        (lab / "link.app").symlink_to(shared / APP)
        assert not owns(lab, lab / "link.app", env), "a link in the lab to a shared bundle"
        (base / "into.app").symlink_to(place / APP)
        assert owns(lab, base / "into.app", env), "a link to the lab's copy"
    print("lab-dev-place selftest: OK")
    return 0


def main(argv: list[str]) -> int:
    if argv == ["--selftest"]:
        return selftest()
    if argv == ["path"]:
        print(default_dir() / APP)
        return 0
    if len(argv) == 2 and argv[0] == "check":
        why = first_untrusted(Path(argv[1]), os.getuid())
        if why:
            print(f"lab-dev-place: {argv[1]}: {why}, so AI Juggler Dev won't run its own juggler-agent "
                  "there (AJ-E3013) and no session reports through hooks; keep the Dev copy in a folder "
                  f"of your own ({default_dir()})", file=sys.stderr)
            return 1
        return 0
    if len(argv) == 3 and argv[0] == "owns":
        return 0 if owns(Path(argv[1]), Path(argv[2])) else 1
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
