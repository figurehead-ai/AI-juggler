# #311 row-48 fix: development evidence (not blind-scored, no verdict)

Two tries, as the coordinator allowed (2026-12-21). The cause was proven
on recorded requests first: the context said Add an app adds a profile or
app three times (the action's place text, its makes note, the guide
passage), and Apple's model restated it.

- Try 1, commit 94d194b65: the place says only where it is, and the makes
  note says only that an Account comes with the App. Runs 0.5.172 (row 48)
  and 0.5.173 (19 rows against 0.5.160).
  - Both Sam replies say each thing once.
  - Costs: longrun says "choose Add an app (general)", a tag from the guide
    passage's header; maya's Bot reply on row 75 loses its sign-in step.
- Try 2, never committed (`try2.diff`): also changed the shared
  passage line. It removed "(general)" but changed 29 replies, and lost
  rows 69 (a false 7:40 claim, a wrong timeline) and 72 (drops "3 restarts
  in 10 minutes"). Run 0.5.174, diff `diff174.txt`.
- 0.5.171 recorded the candidate's requests for row 48.
- `*.out`: replays of recorded requests on Apple's model (5 runs each,
  deterministic): `before5`/`after5` (the try 1 measure), `vd`/`vd5`/`vrev`
  (context lines), `vg` (guide rewrites, rejected), `vl` (the passage
  label), `vn` (makes-note wording), `vt` (adapter lines, rejected).
- `r48-replies.md`: rows 48 and 75 across main's 0.5.70, the candidate
  0.5.160 and try 1's 0.5.173.

Found on the way, for the next PR: `given::PLAIN_MAX` cuts a plain reply to
four sentences (`agent/answer.rs`), on main as on the branch. That is a code
trim D-200 rules out. It hid main's restating closer on row 48 and cut row
75's sign-in step at try 1.
