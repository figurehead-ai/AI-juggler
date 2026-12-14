# Evidence manifest: AJ-E825 (hdiutil convert retried on "Resource temporarily unavailable")

Built 2026-12-11 on release/0.5.9 (Opus). Found on 0.5.8's Nightly run 48699963471, attempt 1, job
"build / sign nightly" (149715597847), after Apple's notarization was Accepted:
`::error::hdiutil failed (exit 1): hdiutil convert …/rw.dmg -format UDZO -o …/AI-Juggler-Nightly-0.5.8-universal.dmg -ov`
and `  stderr: hdiutil: convert failed - Resource temporarily unavailable` (AJ-E2028's report, which
is why the reason was known). The failed job was re-run; the scheduled run 48703472144 on the same
commit then signed and published 0.5.8.

R1: PASS — `scripts/sign_macos.sh`: `hdi` asks `hdi_tries` how many tries a failure gets in all: 5
for a code in `hdi_transient` (16, as before), 3 when hdiutil's stderr holds
`hdi_transient_message` ("Resource temporarily unavailable"), whatever the exit code, 1 otherwise.
The waits stay `attempt × 3` s (3 s, then 6 s). Every hdiutil call in the script goes through `hdi`,
so the convert step and the others get it alike.

R2: PASS — exit 1 with any other stderr still stops at once with the full report: the selftest's
`other` case (exit 1, "stand-in reason other": one call, `hdiutil failed (exit 1)`, no "retried")
is unchanged and passes. The comment beside `hdi_transient` names run 48699963471 as the proof.

R3: PASS — each retry prints `hdiutil <verb>: exit N, retried (try K of T): <first stderr line>`
(T is 3 or 5 by the reason); the last failure prints `hdi_report`'s full lines.

R4: PASS — `bash scripts/sign_macos.sh --selftest` → "sign_macos selftest: ok" (run by
`just release-selftest` and CI's static job). Two new cases on the stand-in hdiutil:
`eagain` (exit 1 with that message, then 0: 2 calls, status 0, "retried (try 1 of 3)", no failure
line) and `eagain-busy` (that message every time: 3 calls, status 1, "(try 2 of 3)" but no
"(try 3 of 3)", then the failure line with its stderr). Mutation check: the same selftest on a copy
with `hdi_message_tries=1` fails ("sign_macos selftest: FAILED", the eagain case's failure line).
Not run on a real runner: the next Nightly's sign log is the live proof.
