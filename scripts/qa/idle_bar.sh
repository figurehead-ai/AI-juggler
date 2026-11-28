#!/usr/bin/env bash
# AJ-E805 R3: the idle bar's readings of a lab AI Juggler build, by pid
# only, by idle-0.4.5.md's method: one launch on the lab's HOME, SETTLE
# seconds (default 150, the grown lab's first read), then with the window
# shown five 60 s readings and one 180 s reading, then the app hidden by
# pid, 15 s, and the same six readings hidden. Each reading is the app,
# its web content and its GPU process summed (% of one core,
# scripts/qa/idle_cpu.py), with the 1-minute load at its start and end,
# the window's uncovered share, which app was in front, and the outside
# events from the app's own log that drop it (AJ-E812's rule). The app's
# threads are read the whole time (scripts/qa/idle_threads.py), so each
# reading can be split by thread afterwards.
#
#   scripts/qa/idle_bar.sh APP LAB OUT_DIR TAG [SETTLE=150]
#
# The Mac is shared: before each reading it waits, in steps of 30 s (at
# most 10 minutes before a state's first reading, 2 minutes before the
# others), for no cargo, rustc, swift, vitest or Playwright process, no
# node process at work (5 % of a core or more: resident ones at rest don't
# count) and a 1-minute load under QUIET_LOAD (default 2); a reading taken
# without that says what was busy on its line ("busy: …"). It never stops
# another program. The build runs as `lab_scenario.sh open` starts it (its
# binary, never `open`; lab_env.sh's clean environment; the lab's HOME and
# stand-ins); it is ended by TERM on its pid, with whatever it started.
# Live sessions (`scripts/replica.py live`) are the caller's to run.
#
# Each reading prints one line:
#   TAG shown|hidden 60s#N|180s ALL app WEB gpu load=A,B uncovered=S front=P KEEP|DROP (why) [busy: …]
set -euo pipefail
app="$1"; lab="$2"; out="$3"; tag="$4"; settle="${5:-150}"
quiet_load="${QUIET_LOAD:-2}"
here="$(cd "$(dirname "$0")" && pwd)"
case "$lab" in /tmp/aij-lab-*|/private/tmp/aij-lab-*) ;; *) echo "idle-bar: $lab isn't a lab (/tmp/aij-lab-*)" >&2; exit 1 ;; esac
exe="$app/Contents/MacOS/juggler-app"
[ -x "$exe" ] || { echo "idle-bar: no $exe" >&2; exit 1; }
python3 -I "$here/lab_dev_place.py" check "$app/Contents/MacOS/juggler-agent" || exit 1
cover_bin="${TMPDIR:-/tmp}/aij-window-cover"
if [ ! -x "$cover_bin" ] || [ "$here/window_cover.swift" -nt "$cover_bin" ]; then
  swiftc -O -o "$cover_bin" "$here/window_cover.swift"
fi
mkdir -p "$out"
csv="$out/$tag.csv"; threads="$out/$tag.threads.csv"; lines="$out/$tag.readings"; : > "$lines"
now() { python3 -c 'import time; print(f"{time.time():.3f}")'; }
load1() { sysctl -n vm.loadavg | awk '{print $2}'; }
pgrep -f "^$exe" > /dev/null && { echo "idle-bar: a run of $app is still up" >&2; exit 1; }

bins=()
for tool in claude codex opencode kimi grok; do
  upper="$(echo "$tool" | tr '[:lower:]' '[:upper:]')"
  [ -x "$lab/.aij-lab-bin/$tool" ] && bins+=("AI_JUGGLER_${upper}_BIN=$lab/.aij-lab-bin/$tool")
done
env HOME="$lab" CFFIXED_USER_HOME="$lab" ${bins[@]+"${bins[@]}"} "$here/lab_env.sh" "$exe" > "$out/$tag.log" 2>&1 &
pid=$!
watcher=""; twatcher=""
cleanup() {
  [ -n "$watcher" ] && kill "$watcher" 2>/dev/null || true
  [ -n "$twatcher" ] && kill "$twatcher" 2>/dev/null || true
  kill -TERM "$pid" 2>/dev/null || true
  for _ in $(seq 1 50); do kill -0 "$pid" 2>/dev/null || break; sleep 0.2; done
  kill -9 "$pid" 2>/dev/null || true
  for left in $(pgrep -f "^$exe" || true); do kill -TERM "$left" 2>/dev/null || true; done
}
trap cleanup EXIT
trap 'exit 130' INT TERM
total=$((settle + 15 + 2 * (5 * 60 + 180) + 2 * 6 * 600 + 60))
python3 -I "$here/idle_cpu.py" watch "$pid" "$csv" --every 1 --seconds "$total" &
watcher=$!
python3 -I "$here/idle_threads.py" watch "$pid" "$threads" --every 1 --seconds "$total" &
twatcher=$!
wait_for() { sleep "$1" & wait $!; }
uncovered() { "$cover_bin" share "$pid" | sed -n 's/^share=\([^ ]*\).*/\1/p'; }
front() { lsappinfo info -only pid "$(lsappinfo front)" 2>/dev/null | sed -n 's/.*"pid"=\([0-9]*\).*/\1/p'; }
busy() { # what makes the Mac not quiet now, or nothing
  local what="" name hot
  for name in cargo rustc swift swiftc swift-frontend; do
    pgrep -x "$name" > /dev/null && what="$what $name"
  done
  pgrep -f "vitest" > /dev/null && what="$what vitest"
  pgrep -f "playwright|chrome-headless-shell" > /dev/null && what="$what playwright"
  # node itself: a resident one (an editor's or a tool's server) at rest
  # doesn't load the Mac; one at work (5 % of a core or more) does.
  hot="$(ps -axo %cpu=,comm= | awk '$2 ~ /(^|\/)node$/ && $1 >= 5 { n++ } END { print n + 0 }')"
  [ "$hot" -gt 0 ] && what="$what node($hot)"
  awk -v l="$(load1)" -v q="$quiet_load" 'BEGIN { exit !(l >= q) }' && what="$what load=$(load1)"
  echo "${what# }"
}
quiet() { # wait for a quiet Mac, at most $1 seconds in 30 s steps; prints what was still busy
  local left=$(( $1 / 30 )) what
  what="$(busy)"
  while [ -n "$what" ] && [ "$left" -gt 0 ]; do wait_for 30; left=$((left - 1)); what="$(busy)"; done
  echo "$what"
}
reading() { # state label seconds [longest wait for a quiet Mac, s]
  local why b t0 t1 l0 l1 s0 s1 f line verdict
  b="$(quiet "${4:-120}")"
  kill -0 "$pid" 2>/dev/null || { echo "$tag $1 $2 - (the app quit)" | tee -a "$lines"; return; }
  l0="$(load1)"; s0="$(uncovered)"; f="$(front)"; t0="$(now)"
  wait_for "$3"
  t1="$(now)"; l1="$(load1)"; s1="$(uncovered)"
  wait_for 2 # the watchers' next sample, after the reading's end
  echo "$1 $2 $t0 $t1" >> "$out/$tag.marks"
  line="$(python3 -I "$here/idle_cpu.py" windows "$csv" "$t0" "$t1" --window "$(python3 -c "print($t1 - $t0 - 0.01)")" | head -1)"
  verdict="$(python3 -I "$here/idle_cpu.py" events "$pid" "$t0" "$t1")"
  why="$(echo "$verdict" | grep -vE '^(KEEP|DROP)$' | tr '\n' ';' | sed 's/  */ /g' || true)"
  [ "$f" = "$pid" ] && f=lab || f="other"
  echo "$tag $1 $2 ${line#*s } load=$l0,$l1 uncovered=$s0/$s1 front=$f $(echo "$verdict" | tail -1) ($why)${b:+ busy: $b}" | tee -a "$lines"
}

wait_for "$settle"
reading shown "60s#1" 60 600
for n in 2 3 4 5; do reading shown "60s#$n" 60; done
reading shown 180s 180
"$cover_bin" hide "$pid" > /dev/null
wait_for 15
reading hidden "60s#1" 60 600
for n in 2 3 4 5; do reading hidden "60s#$n" 60; done
reading hidden 180s 180
