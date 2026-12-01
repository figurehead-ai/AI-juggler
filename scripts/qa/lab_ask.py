#!/usr/bin/env python3
"""Stage "this session asks you" on a LAB session, for walks and persona runs.

It goes through the product's own path: the session's stand-in
(`lab_standin.sh`, the lab's `claude` and `codex`) is nudged to ask at its
prompt, and asks as when a line is typed there: its screen shows Claude
Code's permission question and it runs the hooks AI Juggler gave it
(`juggler-agent hook PermissionRequest` and `Notification`, from its own
environment). AI Juggler then marks the session "Asks you" exactly as a
real prompt would.

D-37 (H47, 0.5.4): no other process's environment is ever read. The hook
settings (the session's report key above all) live only in the session's
environment, so the session runs its hooks itself; this script only finds
the process by its arguments (`ps -o args=`: the stand-in's path inside the
lab, `<lab HOME>/.aij-lab-bin/`) and writes the nudge
`<lab HOME>/.aij-lab-bin/ask-now-<pid>`, which the stand-in takes within
5 s and removes. A real tool's session (not a stand-in) is made to ask by
a real prompt that needs an approval: its own hooks report it.

Lab sessions only: the lab HOME is under `/tmp/aij-lab…`, and nothing
outside it is read or written.

Usage: scripts/qa/lab_ask.py <session pid> <lab HOME>
       (the pid from launch_session's answer, or the lab's process list)
       scripts/qa/lab_ask.py --selftest

A launched session reports through its hooks only when the app trusts its
`juggler-agent`: beside the app's own binary, in folders only you can
write (`/tmp` isn't one), and with the pool page's "Let agents … work
together?" answered (the lab route `agent_bridge_answer`).
"""
from __future__ import annotations

import os
import re
import subprocess
import sys
import time

TAKEN_WITHIN_S = 12  # the stand-in looks every 5 s


def spellings(lab: str) -> list[str]:
    """The lab HOME as written and as macOS resolves it (/tmp is /private/tmp)."""
    out = [lab.rstrip("/")]
    if out[0].startswith("/tmp/"):
        out.append("/private" + out[0])
    elif out[0].startswith("/private/tmp/"):
        out.append(out[0][len("/private"):])
    return out


def is_lab_standin(args: str, lab: str) -> bool:
    """A process's arguments (`ps -o args=`) run this lab's stand-in: its
    path, `<lab>/.aij-lab-bin/<tool>`, is the program or the script bash
    runs (`/bin/bash <lab>/.aij-lab-bin/claude …`)."""
    words = args.split()
    for word in words[:2]:
        for home in spellings(lab):
            if word.startswith(f"{home}/.aij-lab-bin/") and "/" not in word[len(home) + len("/.aij-lab-bin/"):]:
                return True
    return False


def in_lab(args: str, lab: str) -> bool:
    return any(f"{home}/" in args for home in spellings(lab))


def selftest() -> int:
    lab = "/tmp/aij-lab-k3"
    good = [
        "/bin/bash /tmp/aij-lab-k3/.aij-lab-bin/claude --settings /x/s.json --session-id 1",
        "/tmp/aij-lab-k3/.aij-lab-bin/codex",
        "/bin/bash /private/tmp/aij-lab-k3/.aij-lab-bin/claude --lab-idle",
    ]
    bad = [
        "/opt/homebrew/bin/claude --settings /tmp/aij-lab-k3/s.json",  # a real tool, its settings in the lab
        "/bin/bash /tmp/aij-lab-k3-other/.aij-lab-bin/claude",  # another lab
        "/bin/bash /tmp/aij-lab-k3/.aij-lab-bin/sub/claude",
        "/usr/bin/python3 x.py /tmp/aij-lab-k3/.aij-lab-bin/claude",  # named, not run
    ]
    failed = [a for a in good if not is_lab_standin(a, lab)] + [a for a in bad if is_lab_standin(a, lab)]
    if not in_lab(bad[0], lab) or in_lab(bad[1], lab):
        failed.append("in_lab")
    for line in failed:
        print(f"FAIL: {line}")
    print(f"lab_ask selftest: {'OK' if not failed else f'{len(failed)} failed'}")
    return 0 if not failed else 1


def main(argv: list[str]) -> int:
    if argv == ["--selftest"]:
        return selftest()
    if len(argv) != 2:
        print(__doc__)
        return 2
    pid, lab = argv
    if not re.fullmatch(r"/tmp/aij-lab[\w.-]*", lab) or not pid.isdigit():
        print("lab_ask: give a session's pid and a lab HOME under /tmp/aij-lab…", file=sys.stderr)
        return 2
    # Its arguments only (D-37: never its environment).
    args = subprocess.run(["/bin/ps", "-ww", "-o", "args=", "-p", pid], capture_output=True, text=True).stdout.strip()
    if not is_lab_standin(args, lab):
        if in_lab(args, lab):
            print("lab_ask: that process isn't the lab's stand-in; make a real tool ask with a real prompt (see this script's notes)", file=sys.stderr)
        else:
            print("lab_ask: that process doesn't run in the lab", file=sys.stderr)
        return 1
    nudge = os.path.join(lab, ".aij-lab-bin", f"ask-now-{pid}")
    fd = os.open(nudge, os.O_WRONLY | os.O_CREAT | os.O_TRUNC | os.O_NOFOLLOW, 0o600)
    os.close(fd)
    deadline = time.monotonic() + TAKEN_WITHIN_S
    while os.path.exists(nudge) and time.monotonic() < deadline:
        time.sleep(0.2)
    if os.path.exists(nudge):
        os.unlink(nudge)
        print("lab_ask: the stand-in didn't take the nudge (an older stand-in? run lab_scenario.sh setup again)", file=sys.stderr)
        return 1
    print(f"lab_ask: session {pid} now asks you")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
