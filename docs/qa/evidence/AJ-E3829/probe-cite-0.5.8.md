# 0.5.8 — the cite-check fix, probed on the real model (no full run)

The coordinator's call (2026-12-09): no full re-run for the cite-check fix
(af497d198); probe the cite-check cells and the two agent count questions
on this Mac's Apple engine, and record the probe beside the full run
(`real-model-0.5.8.txt`). Asked through `AIJ_MATRIX_ONLY`, the gate's own
harness and fixture, twelve questions, at af497d198. Every turn under 60 s
(slowest 15.7 s).

## The gate's cite check (names the model didn't read)

| Question | Before (the full run) | Probe | Verdict |
|---|---|---|---|
| What's on the Floor right now? | names "No project · all sessions" (code's own sentence) | none | fixed |
| Is anyone waiting on me on the Floor? | the same | none | fixed |
| What does the Floor show? | the same | none | fixed |
| How do I open the Floor? | the same | names "Window ‘The Floor’" | the model's own (a menu item it wasn't given) |
| Which app changed most recently? | not flagged (asked again for its reply) | none | passes |
| List my sessions. | names "api · started 7:07 PM" (a time it made up) | none | passes the check; reply broken, see below |
| Zeige meine Sitzungen. | names "api · gestartet 7:15 Uhr" and "api · alle Sitzungen" (translated labels) | none | passes |
| Wie viele Umzüge gibt es? | "arbeit → privat" | the same | the model's own: it translates the record's name |
| Wie viele Benachrichtigungen gibt es? | five translated notice titles | the same | the model's own: it translates the titles |

Not probed: "which sessions are open right now" and "which session matters
most to me?" (each named "api · started 7:30 PM", a time the model made
up); the full gate asks them again.

So the check now passes what code read, and still fails a name the
model made up or translated (as the code test
`a_name_code_read_passes_and_one_from_nowhere_fails` asserts).

## The two count questions

- "How many sessions are there?" said the count ("2 total, 1 open, 1
  working.") but ended on a broken "The newest one is.”.": the label mend
  took the session's label with its quote and left the full stop American
  style puts inside it. Fixed in 2968522b8 (the name stays: "The newest
  one is “api”.").
- "How many accounts are there?" no longer brings in the notifications
  section (af497d198), but the draft's count came last ("… You have 4
  accounts.") and the plain cut to four sentences dropped it. Fixed in
  2968522b8 (a count past the cut takes the last kept place).

Both fixes are code-tested (lib, `features::bot`: 425 passed). Their
real-model proof is the one full gate on the final Bot commit (D-194),
which follows the screenshot work.
