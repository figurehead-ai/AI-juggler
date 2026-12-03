#!/usr/bin/env bash
# AJ-E819 (D-128 point 2): the lab-Mac compatibility run. One bounded run,
# from what scripts/gate_watch.py says is due: each installed tool whose
# version the last run didn't check gets its adapter's fixture suites, its
# shape checks on a lab profile's folder, and the switch routes due; the
# result goes to docs/qa/evidence/AJ-E819/runs/<date>/ and, with --post,
# as one comment on the tool's `tool-update` issue. The run itself and its
# options: scripts/qa/compat_run.py.
#
#   scripts/qa/compat_run.sh [--shape FEATURE=FOLDER]... [--post] [...]
#   scripts/qa/compat_run.sh --selftest
#
# Everything runs in the lab's clean environment (lab_env.sh: no session
# markers, no auto-update) and within --minutes (60 by default): each
# step is its own process group, stopped when the time is up. Its cargo
# steps take heavy.sh's lock themselves, so don't wrap this in heavy.sh.
# No timer or daemon: run it by hand when the lab Mac is quiet.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
exec "$here/lab_env.sh" python3 -I "$here/compat_run.py" "$@"
