# Evidence manifest: AJ-E2028 (the DMG step says why hdiutil failed)

Built 2026-11-28 on release/0.5.3 (Opus), commit d0ca7d516. Found on the 0.5.2 Nightly's dispatched
run 46100223190 (sign nightly, job 140851316141): the log ends on "updater signature OK" and, 17 s
later, "Process completed with exit code 1", nothing in between (`hdi create -quiet`).

R1: PASS — `scripts/sign_macos.sh` runs hdiutil without `-quiet` (it closes hdiutil's stdout and
stderr, which is why run 46100223190 said nothing). `hdi_run` keeps both in `$work/hdiutil/`; on any
failure `hdi_report` prints `::error::hdiutil failed (exit N): hdiutil <the command, quoted>`, then
each stderr line as `  stderr: …` (or `(empty)`), then stdout's if any. `detach` prints the same after
its last, forced try. Checked by the selftest (R3) and once with the real hdiutil on this Mac
(macOS 27.0, a throwaway image in the scratchpad): create, attach, detach and convert passed and
printed nothing; a convert of a missing image printed
`::error::hdiutil failed (exit 1): hdiutil convert …/nope.dmg -format UDZO -o …/x.dmg -ov` and
`  stderr: hdiutil: convert failed - No such file or directory` (and macOS 27's deprecation warning
for `convert`, which a passing run no longer shows).

R2: PASS — only 16 (EBUSY) is retried (`hdi_transient=(16)`), the one code a real run proved: the
2026-10-21 rehearsal's Nightly edition, as the script's comment said. Searched for others: the
repository's history and docs (`git log --all --grep`, `git grep` for hdiutil, busy, EBUSY), and the
failed release runs GitHub still keeps (Nightly 46100223190 and 40921434907; Release rehearsal
46062625050, 45509569655, 44800971482, 44785392971, 44773220896): no hdiutil failure in any of them
but 46100223190's, whose exit 1 hid its reason, so it is not known to be transient and stops at once.
The evidence is in the script's comment; a code is added only with a real run's log behind it.

R3: PASS — `bash scripts/sign_macos.sh --selftest` ("sign_macos selftest: ok"), run by
`just release-selftest` (so `just verify-static`) and CI's static job ("Release and CI scripts");
`scripts/ci_parity.py` OK. A stand-in `hdiutil` on PATH exits with the codes given, one per call, and
writes a given stderr; `sleep` is a no-op in the test. Cases: 16, 16, 0 (retried twice, then made, no
failure line); 1 (one call, stops, prints the command, `exit 1` and the stderr, no retry); 16 five
times (five calls, the failure line with `exit 16` and the stderr); 0 (nothing printed). Mutation
checks: adding 1 to the transient list fails the "other" case ("the log has 'retried'"); dropping the
kept stderr fails the busy case (`stderr: (empty)`).

Quality gate left: one Nightly or rehearsal run whose log would show the new failure line if hdiutil
fails; it needs a push, which this build doesn't make (the release's push runs it).
