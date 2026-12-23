# Evidence manifest: Bot's gate (D-200, Bot v3 slice 1)

Bot's release gate asks every must-pass row (`docs/qa/bot-personas/must-pass.md`)
and every memory row on the real on-device engine, on each persona fixture
the row names and on the long-running fixture (`personas/longrun.rs`: weeks
of sessions, six Accounts, a full memory). Two blind scorers judge each
case by facts (`scripts/qa/bot_gate.py blind`); Opus settles where they
split; `bot_gate.py merge` writes the verdict and seals it. Only the
machine's verdict counts: a waiver names its row, its reason and the date
the maintainer was told. `scripts/release_scope.py` refuses a release from
0.5.11 on without a sealed PASS on its own commit.

The 0.5.10 run was the first baseline: the Bot code as it shipped in
0.5.10, before any of Bot v3's answer work. It fails, as expected; the
gate binds from 0.5.11. Since D-201 (2026-12-19) the baseline is main's
0.5.45, measured on the tight sheet with the clock pinned (below): a
release passes more rows than it and every complaint row.

| Fixture | Cases | Pass |
|---|---|---|
| maya | 55 | 26 |
| rosa | 32 | 11 |
| devon | 22 | 9 |
| sam | 21 | 10 |
| priya | 10 | 1 |
| maintainer (memory) | 13 | 7 |
| gate (count fixtures) | 12 | 3 |
| longrun | 80 | 31 |
| **All** | **245** | **98** |

Rows: 16 of 87 pass; complaint rows: 0 of 15. The scorers split on 12
facts verdicts, 8 false-claim marks and 3 deciding readability marks;
each settlement is in `settled.json` with its reason. Five agreed false
marks were settled too: the run's truth sheet for the long-running
fixture was hand-written and gave Grok a usage reading and the user 5
Apps, where the app shows Grok no reading and lists 9 Apps (a CLI App on
every signed-in folder is the user's). Its truth sheet now writes the
usage display's and the Apps list's own reads.

### 0.5.150 and 0.5.160: #311's fifth round, and the mixed scoring

**0.5.150** is #311 at 12708c9c1: round 3 (da95bd39b) plus round 4 and
round 5.
- Round 4: same-action merge c3fc2ccc3; aside, focus and leak guard
  9bfe81482 and c9d7b7e03; style 9c874faee.
- Round 5: guide plain text 1e6c70492; act words from the registries
  12708c9c1.

Settled: 80 cases, 16 rows, complaint rows 51 and 54, false 43, unreadable
41/54. Against 0.5.70: lost 14, 23 and 48; gained 10, 20, 50, 51, 53, 55
and 83. **It fails the bar: false 43 > 37.**

Against 0.5.110, reply by reply (cases keyed by row, fixture, screen and
question). Fields used: a case is "worse" when its verdict went from PASS
to FAIL, or it gained a false mark, or it lost readable; "better" is the
reverse.

| | Cases | Worse | Better | False gained | False lost |
|---|---|---|---|---|---|
| Reply changed | 36 | 9 | 7 | 3 | 3 |
| Reply identical (scorer variance) | 217 | 28 | 8 | 13 | 2 |

Counted by the verdict alone, with reply and shown rows both identical,
it is 215 identical cases, 4 worse and 2 better. The whole rise in false
claims from 32 to 43 is on identical replies. Both scorers agreed on 37
of the 43; the stricter-value rule added 6.

The changed replies that got worse:
- 9bfe81482 (no aside note): "thx" answered with a recap on rows 49
  and 30, in 5 cases, three with a false claim.
- 1e6c70492: rows 48 (Sam · Accounts) and 23 (Rosa) now say the right
  facts, but each says one twice (R5).
- Rows 17 and 37: left to the 0.5.160 run to split between rounds.

**0.5.160** is the candidate the coordinator asked for: round 3 plus only
1e6c70492. Plain revert commits take the rest out (666c5724e, 0bfcbcb87,
5ee29f220, 9a0e5d882, d2599d483), and those commits move to the next PR
(local ref parked/bot-v3-r4-r5-next-pr). It is scored as usual against
the approved bar.

**0.5.160 settled** (sealed 297a2365; agreement 237/253, 6 decisive): 83
cases, 15 rows, complaint rows 51 and 54, **false 39 (the old fixed limit
of 37: not met)**, unreadable 35/52. Rows: 10, 20, 36, 51, 52, 54, 55, 67,
69, 72, 83, V1, V4, V5, V6. Against 0.5.70: lost 14, 23 and 48; gained 10,
20, 51, 55, 72 and 83.

**mixed-1** (0.5.70 and 0.5.160 on one blind sheet, seed 311, 483 cases,
23 identical replies scored once; 8 Sonnet scorers in 4 parts, agreement
443/483, 31 auto, 9 decisive settled by Opus on content alone, paired
cases held to one standard):

| Run, same sitting | Cases | Rows | Complaint | False | Unreadable |
|---|---|---|---|---|---|
| main's 0.5.70 | 63 | 9 | 54 | **43** | 46 / 58 |
| 0.5.160 | 78 | 13 | 51, 54 | **39** | 41 / 49 |

Against 0.5.70 in this sitting: lost none; gained 20, 51, 55 and 83. Main
scored 43 false claims in this sitting against the 37 it scored on its own.

**Row 48 by the 3-of-4 test.** The base passes 4 of 4 (0.5.70 and 0.5.114
to 0.5.116). The branch fails 4 of 4: 0.5.160, then 0.5.161 to 0.5.163,
which are the same replies with two separate blind scorers per sheet
(sealed 5077cd8b, bf4d14ea, 9963be1a). Facts pass in every scoring. Sam ·
Bot is unreadable (R5) in all 8 marks: its last sentence repeats that
another profile is a new app. Sam · Accounts split, and Opus settled it R5.
In mixed-1, main's own Sam · Accounts reply also failed R5, but the test
counts the four earlier base scorings, so **row 48 is lost**. Rows 14 and
23 are not lost (base 1 of 4).

**The bar for #311** (the coordinator's ruling of 2026-12-21 under D-201,
D-194 point 4 and best-now; not a new maintainer rule). #311 merges when:
- D-201's floor holds (rows above 0.5.45's 6, no complaint row 0.5.45
  passed is lost);
- row 54 is kept;
- in the mixed sitting, it has no more false claims and no more unreadable
  cases than 0.5.70;
- no row is lost by the 3-of-4 test;
- CI is green, with the static stamp.

The fixed 37 was ours, compared across sittings, and is reported only for
the record. At 0.5.160 every line holds except row 48, so the next step is
a fix for row 48 only, with at most two tries.

**The mixed scoring (evidence only; it decides nothing).** Asked by the
coordinator on 2026-12-21, and put to the maintainer as a possible
replacement for the fixed 37; not approved. `scripts/qa/bot_gate_mixed.py`:
- puts main's 0.5.70 replies and the head run's replies on one blind
  sheet, shuffled with a fixed seed (311), with no version named;
- puts a case whose reply and shown rows are identical in both runs on
  the sheet once, counting for both;
- keeps which run each case came from sealed in sources.json;
- uses the same rubric, checklists and briefs as a gate run.

The same scorers mark both runs in the same sitting: two blind Sonnet
scorers per case, the sheet split into parts. Opus settles decisive
splits; a split that fails either way keeps the stricter value, as in
every run. `tally` reports each run's cases, rows, complaint rows, false
and unreadable per half, and the rows lost and gained. This method was
committed before anyone scored with it.

**How the row-48 fix is measured** (the coordinator's method, committed
before anyone scores; the result stands either way). After the fix the
full gate runs once, and its replies are diffed against 0.5.160's (the
reply and the rows shown under it):
- A word-for-word identical reply keeps its sealed verdicts: 0.5.160's own
  and mixed-1's.
- Only the changed replies go on one new blind sheet, each beside main's
  0.5.70 reply to the same case (once if they're identical), so both are
  judged in one sitting by the same scorers.
- Row 48's cases, base and branch, go on that sheet and on three more small
  sheets, each with its own two blind scorers. That gives four scorings per
  side for the 3-of-4 test.
- `scripts/qa/bot_gate_mixed.py delta 0.5.70 0.5.160 mixed-1 <new> <label>
  48 4` builds the sheets. `tally <label>` gives:
  - the same-sitting counts for both runs: a changed case by the new sheet,
    any other by mixed-1;
  - the new run's own counts: changed cases by the new sheet, the rest by
    0.5.160's sealed verdicts;
  - row 48's test.
- The bar is the one above.

**How the claim check's second try is measured** (the coordinator's method
of 2026-12-22, committed before 0.5.220's replies or any try-2 reply is
scored; the result stands either way, with no third run):
- **Why it changed.** One frozen run of main is too thin a base for a
  difference of 1 or 2: main's own two runs, 0.5.190 and 0.5.220, differ in
  11 of 253 replies.
- **0.5.220 is main's product code.** It is commit 611827f1c, built from a
  clean worktree, with the requests recorded through the test-only
  `AIJ_BANK_REQUESTS`.
- **Main's side** is both runs, 0.5.190 and 0.5.220. **Try 2's side** is
  two full gate runs of one head.
- **One sitting.** A case whose reply is 0.5.190's in all four runs keeps
  0.5.190's sealed verdict (delta-1's own scoring) for every run. For every
  other case, each distinct reply it got (0.5.190's included) goes on one
  blind sheet, once, labels hidden. The scorers' brief and the way splits
  are settled stay the same. Each run takes the verdict of its own reply.
  (`bot_gate_mixed.py multi 0.5.190 delta-1 0.5.190,0.5.220 <h1>,<h2>
  <label>`, then `split`, Opus settles, `tally`.)
- **Point 3** holds when try 2's false total over its two runs is no
  higher than main's total over its two runs, and the same for
  unreadable.
- **Points 1, 2 and 4 don't change.** D-201's floor and row 54 must hold
  in each of try 2's runs. A row either try-2 run loses against 0.5.190
  gets the 3-of-4 test (`repeat <label> <rows> 4`: three more sheets with
  every distinct reply of that row's changed cases).
- 0.5.220 may score better than 0.5.190; whatever the total is stands.

**0.5.240 and 0.5.241: the claim check's second try** (a07270c7b, the
two-runs-a-side method above; the last try for this PR). The same head ran
twice. 22 cases changed from 0.5.190 in some run, giving 56 distinct
replies on sheet claims-2. Two scorers agreed on 50. Three splits were
settled by Opus, each as 0.5.190's sealed verdict for the same reply or
the same required items (cases 10, 17 and 36).

| One sitting | Cases | Rows | Complaint | False | Unreadable |
|---|---|---|---|---|---|
| main 0.5.190 | 86 | 16 | 51, 54 | 39 | 36 / 50 |
| main 0.5.220 | 86 | 16 | 51, 54 | 40 | 37 / 49 |
| try 2, 0.5.240 | 85 | 16 | 51, 54 | 40 | 37 / 51 |
| try 2, 0.5.241 | 85 | 16 | 51, 54 | 40 | 36 / 51 |

- **Point 3 fails:** false 80 against main's 79, unreadable 175 against
  172. The result stands; this PR is parked.
- **Points 1, 2 and 4 hold** in each run: D-201's floor (16 rows > 6),
  row 54 kept, no row lost against 0.5.190.
- **Where the totals moved:**
  - V7 maintainer Bot: false in both main runs, right in both try-2 runs
    (the share note fixed all three shares; −2 false).
  - V2 maintainer Bot: the same false draft in 0.5.220 and both try-2
    runs; 0.5.190 had shown no reply (+1 false, an artefact of that run).
  - Row 79, gate Bot: main passed it twice; try 2 drafted differently
    and said Work's weekly window "resets in an hour" (about 50 hours
    away). No check reads reset times, so nothing sent it back (+2 false,
    +2 unreadable). The draft changed without a send-back; its cause is
    not proven.
  - V7 maintainer Home: try 2 gives the windows without the limit hits
    (+2 unreadable).
  - devon Pools and longrun 37: one case each way.
- **Send-backs with more than one fault:** 2 in each run, the same two
  cases, and their redrafts were word for word the same in both runs.
  - rosa Home ("What needs me?", 2 faults: the count, and a sentence the
    records don't back). The count went, but "stuck since 5:20 PM" stayed,
    and the blocked and finished tasks were dropped. That redraft was
    refused, so the reply shown was the last resort's "I couldn't answer
    that".
  - V7 Bot ("brief me", 3 wrong shares): all three were fixed exactly, and
    the limit hits were dropped.
  - The small model fixed what a note named and dropped what it didn't. A
    note that names no fact ("something the cited records don't hold")
    was not fixed.

**0.5.230: the claim check's first try** (fb793b8a1), scored by the
single-base delta method: 20 replies changed from main's 0.5.190, on sheet
claims-1 (40 cases). Two scorers agreed on 35. Opus settled 4 decisive
cases (2, 18, 7, 37) as main's sealed verdicts for rows 21 and 5.

| One sitting | Cases | Rows | Complaint | False | Unreadable |
|---|---|---|---|---|---|
| main 0.5.190 | 86 | 16 | 51, 54 | 38 | 36 / 50 |
| 0.5.230 | 86 | 16 | 51, 54 | 40 | 38 / 49 |

- **Point 3 fails** (+2 false, +1 unreadable). No row was lost or gained.
- **Gained false claims:**
  - V2 maintainer Bot: the same false draft main shows in its 0.5.220
    run; only 0.5.190 had shown nothing ("no reply (failed)", cause not
    known).
  - devon Home 44: model variance, then an existing figures send-back
    produced "login-flow is waiting for a real Redis".
- **The new checks sent back 8 replies:** 4 came back right, 4 were still
  wrong, and 2 lost facts they had right. On rosa Home the miscount used
  the only retry; the state fault stayed, as it does on main.

**How the plain-whole PR is measured** (the PR after #311: code no longer
cuts a plain reply to four sentences; the coordinator's bar and method of
2026-12-21, committed before anyone scores; the result stands either way):
- The base is main at 611827f1c, whose replies are 0.5.190's. Its sealed
  verdict per case is delta-1's own scoring
  (`bank-delta-1/own-verdicts.json`).
- The head's full gate runs once. A reply word for word the base's is the
  same on both sides and keeps that verdict for both.
- Only the changed replies go on one blind sheet, each beside main's reply
  to the same case, so both are judged in one sitting by the same two
  scorers: `bot_gate_mixed.py delta 0.5.190 0.5.190 delta-1 <new> <label> -
  1`.
- Every row the sheet shows lost (main's row passes, the head's fails) gets
  the 3-of-4 test: `bot_gate_mixed.py repeat <label> <rows> 4` writes three
  more small sheets of those rows' changed cases, base beside head, each
  with its own two blind scorers. A row is lost only when main passes it in
  at least 3 of the 4 scorings and the head fails it in at least 3.
- `tally <label>` gives the same-sitting counts, the head's own counts and
  each repeated row's test.
- The bar is #311's five points with main as the base:
  1. D-201's floor.
  2. Row 54 is kept.
  3. No more false claims and no more unreadable cases than main in the
     sitting.
  4. No row lost by the 3-of-4 test.
  5. CI green with the static stamp.
- Longer replies are expected once the cut is gone. If the unreadable count
  rises beside main, the PR holds and gets its second try; no trim comes
  back in code.

**0.5.190: the row-48 fix measured** (try 1, commit 94d194b65, on the
committed delta method; Bot code at the head is the same). 21 replies
changed from 0.5.160. The changed replies and row 48 were scored blind
beside main's 0.5.70 replies, on sheets delta-1 (42 cases) and delta-1-r2
to r4 (6 cases each). Two scorers per sheet; they split on 2 of 60 cases,
none decisive.

| Same sitting (changed cases by delta-1, the rest by mixed-1) | Cases | Rows | Complaint | False | Unreadable |
|---|---|---|---|---|---|
| main's 0.5.70 | 61 | 9 | 54 | 44 | 47 / 60 |
| 0.5.190 | 81 | 14 | 51, 54 | 38 | 42 / 47 |

- **0.5.190's own scoring** (changed cases by delta-1, the rest by 0.5.160's
  sealed verdicts): 86 cases, 16 rows (10, 20, 36, 48, 51, 52, 54, 55, 67,
  69, 72, 83, V1, V4, V5, V6), complaint rows 51 and 54, 38 false claims
  (under the old fixed 37: not met), unreadable 36 / 50. Against 0.5.70:
  rows 14 and 23 lost, but not by the test (base 1 of 4).
- **Row 48** on the four delta sheets: the branch passes 4 of 4, the base 0
  of 4, so it is not lost. Every scorer marked main's three row-48 replies
  R5 (Add an app said twice, "so this is how you add another profile").
  Every scorer marked the branch's three readable, longrun's "(general)"
  included. The earlier base result was 4 of 4 (0.5.70, 0.5.114 to 0.5.116,
  scored apart from the branch). Main's row 48 had already failed R5 in
  mixed-1, before this method was set. The committed method decides, as
  set before scoring.
- **Costs, said plainly:**
  - Maya's Bot reply on row 75 loses its sign-in step. Row 75 failed at
    0.5.160 already.
  - Longrun's row-48 reply says "choose Add an app (general)", a tag from
    the guide passage's header.
  - Both go to the next PR, after its first item: the PLAIN_MAX four-sentence
    cut (D-200).
- **The coordinator's bar holds:** the D-201 floor (16 > 6), row 54 kept, no
  worse than main in one sitting, no row lost by the 3-of-4 test. CI on the
  final head decides the last line.

### 0.5.110: #311's third round, against 0.5.70, 0.5.80 and 0.5.90

Run 0.5.110 is PR #311 at head da95bd39b, round 3 on 0.5.90:
- Apple's adapter drops the "keeps no time of change" example. With it,
  the recorded requests of rows 69 and V6 failed in replay; without it
  they passed 5 of 5.
- A question that says a kind of record and names none brings that
  kind's newest records into the context. Kinds are read from the pack
  data, and this only adds context.
- The Accounts' room line starts with a count by status, made by code.
- The room check takes an Account the question names by its tool as
  asked about, as it already did for one named by its name.

Same clocks, fixtures and sheet; four blind scorers; Opus settled the 14
decisive splits (agreement 221 of 253).

| On the 253 cases | This round (0.5.110) | 0.5.90 | 0.5.80 | 0.5.70 | Bar |
|---|---|---|---|---|---|
| Cases pass | 83 | 84 | 65 | 71 | |
| Rows pass (of 89) | 15 | 15 | 10 | 12 | no row lost against 0.5.70 (3-of-4 test) |
| Complaint rows pass (of 15) | 2 (51, 54) | 2 (51, 54) | 2 (51, 54) | 1 (54) | row 54 kept |
| Cases with a false claim | 32 | 22 | 48 | 37 | at most 37 |
| Unreadable cases, 1 to 126 / 127 to 253 | 39 / 45 | 33 / 50 | 57 / 52 | 52 / 54 | must not rise |

**Rows:**
- Rows 52, 69 and V6, all lost in 0.5.90, pass again.
- Against 0.5.70, rows 20, 51, 53, 55, 72 and 83 are gained.
- Rows 14, 23 and 48 are lost against 0.5.70. Rows 14 and 23 can't count
  as lost: the repeat test above shows the base passes them only 1 time
  in 4.

**Cases:**
- Against 0.5.70 it wins 26 cases and loses 14. 40 turned readable and
  18 unreadable.
- Against 0.5.90 it wins 16 and loses 17. 24 turned readable and 25
  unreadable.

**Two settled splits show our own annotation leaking into a reply.** On
"the German shop matters most" (row 64) the reply ends "it's a general
question, not tied to your work", which echoes the aside line's wording.
Round 3 saw the same echo on row 49. The next round drops that line and
keeps only the reorder; checks why a statement about the user's own work
read as an aside; and adds our internal phrasings to the answer check's
leak guard.

**The row-48 repeat test:**
- Branch: da95bd39b (0.5.110, then 0.5.111, 0.5.112, 0.5.113).
- Base: main's 1212fd06c (0.5.70, then 0.5.114, 0.5.115, 0.5.116).
- Two blind Sonnet scorers agreed on every case.

| Row | Base: 0.5.70, .114, .115, .116 | Branch: 0.5.110, .111, .112, .113 | By the test |
|---|---|---|---|
| 48 | P P P P | F F F F | lost |

All six repeats gave their first run's replies word for word. On Sam's
Accounts screen the branch's reply says "Add an app" but never says a
fresh app starts empty or with an existing app's settings. On his Bot
screen it says three times that adding a profile means a new app (R5).
Row 48 is lost: #311 does not merge, and the row goes to the next round.

**The repeat method from here on (coordinator, 2026-12-21).** With the
clock pinned, Bot's replies are identical run to run, so running the
model again measures only the scorers. A lost row's existing replies,
the base's and the branch's, now go through 3 more blind scoring passes
instead of 3 more Bot runs. The 3-of-4 test is unchanged.

| Claim | Result | Evidence | Walked |
|---|---|---|---|
| Every must-pass and memory row is asked on its fixtures and on the long-running one; complaint rows are listed and scored | PASS (offline) | `personas::bank::tests::every_must_pass_row_is_scored`, `personas::longrun::tests::the_long_running_fixture_holds_weeks_and_a_full_memory` | 2026-12-18 |
| The baseline on 0.5.10's Bot code: 98 of 245 cases, 16 of 87 rows, 0 of 15 complaint rows; FAIL, sealed | FAIL (real run, blind-scored, settled by Opus) | [bank-0.5.10.txt](docs/qa/evidence/bot-gate/bank-0.5.10.txt), [bank-0.5.10-cases.jsonl](docs/qa/evidence/bot-gate/bank-0.5.10-cases.jsonl), [verdicts](docs/qa/evidence/bot-gate/bank-0.5.10/verdicts.json), [baseline.json](docs/qa/evidence/bot-gate/baseline.json) | 2026-12-18 |
| A hand-written PASS, an edited verdict or a PASS after a FAIL is refused | PASS (offline) | `scripts/qa/bot_gate.py selftest`, `scripts/release_scope.py --selftest` | 2026-12-18 |

## The fair comparison: this branch against main (2026-12-19)

The 0.5.10 baseline ran on the wall clock and the first scoring sheet, so a
later run never compares with it. These two runs do compare: both pin each
fixture's clock and zone (`personas::pin_clock`; main's tree got the same
pin as a throwaway commit), both use the same fixtures (with Priya's last
month, row 52's two turns and longrun's project times), and both were scored
on the same tight sheet (`checklists.md`: a checklist on every case, the
false rule F1 to F5, the readable rule R1 to R6, R1 checked against each
checklist) by four blind scorers each, with Opus settling where they split.
On 0.5.40's replies, scored twice on this sheet, the scorers agree on 98.8 %
of verdicts and 89.3 % of all marks. Two runs of each Bot give the same
reply on 250 of 253 cases (this branch) and 234 of 245 (main).

| On the 245 cases both banks share | This branch (0.5.44) | Main (0.5.45) |
|---|---|---|
| Cases pass | 62 | 54 |
| Rows pass (of 87) | 10 | 6 |
| Complaint rows pass (of 15) | 1 (row 54) | 0 |
| Cases with a false claim | 42 | 72 |
| Cases with every required fact | 78 | 87 |

This branch passes 31 cases main fails and fails 23 main passes. It drops
a required fact main gives on 33 cases (rows 21, 26, 30, 37, 49, 51, 66, 79
and 86 twice each), the next work. Both runs FAIL D-200, so neither is a
Beta candidate. D-201 (the maintainer, "Re-base, still block") made main's
0.5.45 the baseline: 6 of 87 rows, 0 of 15 complaint rows, kept with its
rule in `baseline.json`. A release passes more rows than it and every
complaint row, so Beta stays blocked until Bot passes all 15. Both reports
were merged again against it: this branch's 10 rows clear the floor, and
it fails on its complaint rows and false claims.


## 0.5.50: Bot chooses by meaning, never by the question's words

Run 0.5.50 is the keyword-routing removal (`feat/bot-v3-meaning-not-words`):
no word in the question picks a filter, count, tool, context section or
reply path any more. The question's words may still add to or reorder the
smart context (ranked retrieval over the world model), never cut, veto or
decide. Same pinned clocks, fixtures and tight sheet as 0.5.44 and 0.5.45,
four blind scorers, Opus settling the 11 decisive splits (agreement 222 of
253).

| On the 253 cases | This branch (0.5.50) | Main now (0.5.44) | Floor (0.5.45, 245 cases) |
|---|---|---|---|
| Cases pass | 58 | 62 | 54 |
| Rows pass (of 89) | 7 | 10 | 6 (of 87) |
| Complaint rows pass (of 15) | 1 (row 54) | 1 (row 54) | 0 |
| Cases with a false claim | 58 | 46 | 72 |

It clears the D-201 floor (more rows than 0.5.45) and fails D-200 on its
complaint rows, as main does. Against main now it passes 21 cases main
fails and fails 25 main passes; rows only here: 83, V1, V6; only on main:
20, 33, 52, 53, 69, V4. A first run of this branch (before the retrieval
fixes for account names, report times and quoted limit-hit times) passed
49 cases and 7 rows; its replies are not kept.

### 0.5.60: the second round, against the adjusted bar

Run 0.5.60 is the same branch after a second round of ranked-retrieval and
data-line fixes (kinds read from the registry, a tool's word seeds its
Accounts, open falls back to the model's words, the 7:40 report line names
what else brings a report, the counts card names kinds with none and the
projects). Same clocks, fixtures and tight sheet; four blind scorers; Opus
settled the 8 decisive splits (agreement 228 of 253).

The bar for merging (the coordinator's ruling, 2026-12-20): rows at least 8,
false claims at most 46, complaint row 54 kept, CI green. Main's 0.5.44
passes 10 rows, but its passes on rows 52 and 53 came only from the
code-written fallback ("Here's what I found:" plus the row) after the
model's own drafts were refused. That is a canned reply, so those two rows
don't count for main. The false-claim bar stays at 46 with no matching
adjustment for main's 10 canned or empty replies (the coordinator's
ruling, 2026-12-20): a non-answer fails but doesn't mislead, a false claim
misleads, and that is the maintainer's main complaint.

| On the 253 cases | This branch (0.5.60) | Main now (0.5.44) | Bar |
|---|---|---|---|
| Cases pass | 68 | 62 | |
| Rows pass (of 89) | 11 | 10 (8 without the canned 52, 53) | at least 8 |
| Complaint rows pass (of 15) | 2 (51, 54) | 1 (54) | row 54 kept |
| Cases with a false claim | 61 | 46 | at most 46 |

It misses the bar on false claims, so it does not merge. Against main it
passes 21 cases main fails and fails 15 main passes; rows only here: 48,
51, 83, V1, V6; only on main: 20, 52, 53, V4. Of the 30 cases false only
here, 10 were a canned fallback, a cut-off or an empty reply on main, which
makes no claim; the other 20 are pipeline faults left for the next round.

### 0.5.70: the third round, and the pools' truth corrected

Run 0.5.70 is the same branch after a third round aimed at the false
claims (open reads the record the last answer led with, a state code is
never quoted, each pool's line says how many sessions its card counts, the
account and session reasoning questions ask what the record's own line
says, data lines for failed counts, project changes, last month's spend
and report history, and the guide says plainly that Keep alive is off by
default and that switching is never automatic). Same clocks, fixtures and
sheet; four blind scorers; Opus settled the 11 decisive splits (agreement
215 of 253).

**The pools' truth is corrected, for both runs (the coordinator's ruling,
2026-12-21).** The persona truth said each persona's automatic project
pools were empty. A project's own pool takes its project's sessions as
members by design (pool setup, 0.4.6), and every persona's projects have
sessions, so the Pools cards count them. Maya's, Devon's, Priya's, Rosa's
and Sam's truth now give each automatic pool's member count as the app's
own reader (`pools::pools_on_screen`) prints it; only the hidden "No
project" pool is empty. Row 4's requirement is unchanged in meaning (the
pools the user made apart from AI Juggler's automatic ones, never counted
as "your pools"); its "Must say" and checklist items now state what the
automatic pools hold, and row 4's recorded "Must say" in
`bank-0.5.70-cases.jsonl` carries the corrected words. Main's 0.5.44 was
re-read against the corrected truth on every pool case (rows 4, 8 and 18):
its replies say "0 tasks" and never "no sessions", and its row 4 and 8
failures are for never saying the pools are automatic, so no 0.5.44
verdict changes.

| On the 253 cases | This branch (0.5.70) | Main now (0.5.44) | Bar |
|---|---|---|---|
| Cases pass | 71 | 62 | |
| Rows pass (of 89) | 12 | 10 (8 without the canned 52, 53) | at least 8 |
| Complaint rows pass (of 15) | 1 (54) | 1 (54) | row 54 kept |
| Cases with a false claim | 37 | 46 | at most 46 |

It meets the bar. Against main it passes 21 cases main fails and fails 12
main passes; 17 cases are false only here and 26 only on main. Rows only
here: 14, 23, 48, V1, V6; only on main: 20, 33, 53. Complaint row 51,
which 0.5.60 passed, fails here. Like main, it fails D-200 on its
complaint rows, so it is no Beta candidate.

### 0.5.80: the next round (#311), against 0.5.70

Run 0.5.80 is PR #311 (branch `feat/bot-v3-row51-open-remember`, head
2e926fcb5): complaint row 51, the refused open (row 53), the remember
alias (rows 18 and 19), Apple's on-device model adapter (five examples,
each from a gap a control run proved) and the 0.5.70 run's dropped facts.
The small-talk shortening of `<user>` was taken out on review before the
run (a cut decided by the turn's meaning). Same clocks, fixtures and
sheet; four blind scorers; Opus settled the 8 decisive splits (agreement
220 of 253).

| On the 253 cases | This round (0.5.80) | 0.5.70 | Main now (0.5.44) | Bar |
|---|---|---|---|---|
| Cases pass | 65 | 71 | 62 | |
| Rows pass (of 89) | 10 | 12 | 10 | no row lost against 0.5.70 |
| Complaint rows pass (of 15) | 2 (51, 54) | 1 (54) | 1 (54) | row 54 kept |
| Cases with a false claim | 48 | 37 | 46 | at most 37 |

It misses the bar. It gains complaint row 51 and rows 10, 55 and 83, but
loses rows 14, 23, 36, 52, 69 and V6, and its false claims rise by 11.
Against 0.5.70 it wins 17 cases and loses 23. The losses point at three
causes: the adapter's examples took their 220 tokens from the smart
context's share (330 to 110 on the 4K row), and facts the context held
before went missing (Maya's billing-migration need, the spend estimates,
what happened overnight); the open and per-client examples were
over-applied ("the account is open now", per-client figures made up);
and "thx" recaps the user block again. Like main, it fails D-200.

### 0.5.90: #311's second round, against 0.5.70 and 0.5.80

Run 0.5.90 is PR #311 at head ec6ba8790: the adapter's examples moved to a
spare share that takes only the room the smart context leaves (the 0.5.70
room is back on both rows); Apple's adapter keeps the two examples a
targeted run showed a gain for (open, keeps no time) and drops three; a
turn whose meaning is clearly aside reads its question after the context,
with one data line saying how it reads (an order and a line, nothing cut);
the six CI tests fixed by cause (the clock words in the local zone; the
FAQ speed as a median of CPU time, limit unchanged). Same clocks,
fixtures and sheet; four blind scorers; Opus settled the 16 decisive
splits (agreement 223 of 253).

| On the 253 cases | This round (0.5.90) | 0.5.80 | 0.5.70 | Bar |
|---|---|---|---|---|
| Cases pass | 84 | 65 | 71 | |
| Rows pass (of 89) | 15 | 10 | 12 | no row lost against 0.5.70 |
| Complaint rows pass (of 15) | 2 (51, 54) | 2 (51, 54) | 1 (54) | row 54 kept |
| Cases with a false claim | 22 | 48 | 37 | at most 37 |
| Unreadable cases, 1 to 126 / 127 to 253 | 33 / 50 | 57 / 52 | 52 / 54 | must not rise |

It misses the bar on one line: rows 14, 23, 52, 69 and V6 are lost against
0.5.70 (rows 10, 20, 27, 33, 49, 51, 53 and 83 gained). Against 0.5.70 it
wins 31 cases and loses 18; 46 cases turned readable and 23 unreadable.
The lost rows' causes: row 52 repeats the adapter's open example ("the
page will open on a click" three times, R5); row 23 opens "I cannot pair
another Mac directly" (R1, the "I cannot" lead) or with the first Mac's
step; row 14 gives Personal Max's week but not its 5-hour reading; row 69
ties the scheduled 1:00 PM report to an event; V6 leaves out that web
usually runs on Work. Like main, it fails D-200.

**The row-loss repeat test** (approved by the maintainer 2026-12-21, for
#311 and every later PR's row-loss bar): each lost row runs 3 more times
on the base and 3 more on the branch, with the same pinned clock,
fixtures, blind scoring (two Sonnet scorers) and Opus settling. A row is
lost only if it passes in at least 3 of 4 runs on the base and fails in
at least 3 of 4 on the branch; the first run counts as one. Here the base
is main's 1212fd06c (0.5.70, then 0.5.94, 0.5.95, 0.5.96) and the branch
ec6ba8790 (0.5.90, then 0.5.91, 0.5.92, 0.5.93), on rows 14, 23, 52, 69
and V6 (13 cases a run).

| Row | Base: 0.5.70, .94, .95, .96 | Branch: 0.5.90, .91, .92, .93 | By the test |
|---|---|---|---|
| 14 | P F F F (1 of 4) | F F F F | not lost |
| 23 | P F F F (1 of 4) | F F F F | not lost |
| 52 | P P P P | F F F F | lost |
| 69 | P P P P | F F F F | lost |
| V6 | P P P P | F F F F | lost |

With the clock pinned the engine answers the same each time: the three
branch repeats gave the 0.5.90 replies word for word, and the base
repeats gave 0.5.70's on 12 of 13 cases. So a repeat measures the
scoring, not the model. Rows 14 and 23 fail on the base too with the very
replies 0.5.70 passed (Personal Max's 5-hour reading missing; the "I
cannot" and repeated-step leads), so 0.5.70's pass of them was the
lenient call. Rows 52, 69 and V6 are lost: #311 does not merge, and they
go to a third round.

| Claim | Result | Evidence | Walked |
|---|---|---|---|
| This branch beats main on rows, complaint rows, cases and false claims, same clock, fixtures and sheet | PASS (real runs, blind-scored, settled by Opus); D-200 FAIL for both | [bank-0.5.44.txt](docs/qa/evidence/bot-gate/bank-0.5.44.txt) (sealed 15500b1c), [bank-0.5.45.txt](docs/qa/evidence/bot-gate/bank-0.5.45.txt) (sealed b3acd6b6), verdicts in each bank folder | 2026-12-19 |
| D-201: the floor and the complaint rule come from `baseline.json`; a run at or below 0.5.45's 6 rows fails, one above it that misses a complaint row fails, one above it with every complaint row passes | PASS (offline) | `scripts/qa/bot_gate.py selftest`, [baseline.json](docs/qa/evidence/bot-gate/baseline.json) | 2026-12-19 |
| Bot chooses by meaning: the keyword-routing removal clears the D-201 floor, same clock, fixtures and sheet | PASS against the floor (real run, blind-scored, settled by Opus); behind main's 0.5.44 by 4 cases and 3 rows; D-200 FAIL | [bank-0.5.50.txt](docs/qa/evidence/bot-gate/bank-0.5.50.txt) (sealed 2aed9725), verdicts in its bank folder | 2026-12-20 |
| Bot chooses by meaning, second round: beats main's 0.5.44 on cases (68 vs 62) and rows (11 vs 10) and keeps complaint row 54, same clock, fixtures and sheet | FAIL against the adjusted bar on false claims (61, bar at most 46) (real run, blind-scored, settled by Opus); D-200 FAIL | [bank-0.5.60.txt](docs/qa/evidence/bot-gate/bank-0.5.60.txt) (sealed 3ecaeebf), verdicts in its bank folder | 2026-12-20 |
| Bot chooses by meaning, third round: meets the adjusted bar (rows at least 8, false claims at most 46, row 54 kept) with 71 cases, 12 rows and 37 false claims, the pools' truth corrected for it and for main's 0.5.44 | PASS against the bar (real run, blind-scored, settled by Opus); D-200 FAIL | [bank-0.5.70.txt](docs/qa/evidence/bot-gate/bank-0.5.70.txt) (sealed ed6f25fd), verdicts in its bank folder | 2026-12-21 |
| Next round (#311): complaint row 51 passes, with rows 10, 55 and 83 gained | FAIL against the bar (rows 14, 23, 36, 52, 69, V6 lost; 48 false claims, bar at most 37) (real run, blind-scored, settled by Opus); D-200 FAIL | [bank-0.5.80.txt](docs/qa/evidence/bot-gate/bank-0.5.80.txt) (sealed ad207d32), verdicts in its bank folder | 2026-12-21 |
| #311 second round: 84 cases, 15 rows, 22 false claims and fewer unreadable cases than 0.5.70, row 54 kept | FAIL against the bar (rows 14, 23, 52, 69, V6 lost against 0.5.70) (real run, blind-scored, settled by Opus); D-200 FAIL | [bank-0.5.90.txt](docs/qa/evidence/bot-gate/bank-0.5.90.txt) (sealed db37316b), verdicts in its bank folder | 2026-12-21 |
| #311 second round, row-loss repeat test (3 more runs each on 1212fd06c and ec6ba8790): rows 14 and 23 not lost | FAIL: rows 52, 69 and V6 lost by the test (pass 4 of 4 on the base, fail 4 of 4 on the branch) (real runs, blind-scored, settled by Opus) | bank-0.5.91 to bank-0.5.96 (.txt and folders) | 2026-12-21 |
| #311 third round: rows 52, 69 and V6 back; 83 cases, 15 rows, 32 false claims; unreadable cases fall to 39 / 45 against 0.5.70's 52 / 54; row 54 kept | FAIL against the bar: row 48 lost by the 3-of-4 test (passes 4 of 4 on 1212fd06c, fails 4 of 4 on da95bd39b); rows 14 and 23 not lost (real runs, blind-scored, settled by Opus); D-200 FAIL | [bank-0.5.110.txt](docs/qa/evidence/bot-gate/bank-0.5.110.txt) (sealed b65f6d58), bank-0.5.111 to bank-0.5.116 (.txt and folders) | 2026-12-21 |
| #311 fifth round (0.5.150, rounds 4 and 5): 80 cases, 16 rows | FAIL against the bar then in force: 43 false claims (+11, all on replies identical to 0.5.110's); rows 14, 23, 48 lost against 0.5.70 (real run, blind-scored, settled by Opus); D-200 FAIL | [bank-0.5.150.txt](docs/qa/evidence/bot-gate/bank-0.5.150.txt) (sealed 5a6c5e87) | 2026-12-21 |
| #311 candidate (0.5.160, round 3 plus the guide's plain sentences): 83 cases, 15 rows, 39 false claims (old limit 37 not met); in one sitting with main's 0.5.70 (mixed-1) 39 false against main's 43, unreadable 41 / 49 against 46 / 58, no row lost | FAIL against the coordinator's bar: row 48 lost by the 3-of-4 test (base 4 of 4, branch fails 4 of 4 on readability); every other line holds (real runs, blind-scored, settled by Opus); D-200 FAIL | [bank-0.5.160.txt](docs/qa/evidence/bot-gate/bank-0.5.160.txt) (sealed 297a2365), bank-0.5.161 to bank-0.5.163, [mixed-1 tally](docs/qa/evidence/bot-gate/bank-mixed-1/tally.json) | 2026-12-21 |
| #311 row-48 fix (0.5.190, try 1 on the candidate), measured on changed replies beside main's 0.5.70 in one sitting: 38 false against main's 44, unreadable 42 / 47 against 47 / 60, no row lost; row 48 passes 4 of 4 on the branch, 0 of 4 on the base; own scoring 86 cases, 16 rows, 38 false (old limit 37 not met) | PASS against the coordinator's bar (D-201 floor, row 54, same sitting no worse than main, no row lost by the 3-of-4 test); costs: row 75 maya Bot loses its sign-in step, longrun says "(general)" (real run, blind-scored, delta method committed before scoring); D-200 FAIL | [bank-0.5.190.txt](docs/qa/evidence/bot-gate/bank-0.5.190.txt), [delta-1 tally](docs/qa/evidence/bot-gate/bank-delta-1/tally.json), bank-delta-1-r2 to r4 | 2026-12-21 |
