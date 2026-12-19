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

The 0.5.10 run is the baseline: the Bot code as it shipped in 0.5.10,
before any of Bot v3's answer work. It fails, as expected; the gate binds
from 0.5.11, and no later release may pass fewer rows.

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

| Claim | Result | Evidence | Walked |
|---|---|---|---|
| Every must-pass and memory row is asked on its fixtures and on the long-running one; complaint rows are listed and scored | PASS (offline) | `personas::bank::tests::every_must_pass_row_is_scored`, `personas::longrun::tests::the_long_running_fixture_holds_weeks_and_a_full_memory` | 2026-12-18 |
| The baseline on 0.5.10's Bot code: 98 of 245 cases, 16 of 87 rows, 0 of 15 complaint rows; FAIL, sealed | FAIL (real run, blind-scored, settled by Opus) | [bank-0.5.10.txt](docs/qa/evidence/bot-gate/bank-0.5.10.txt), [bank-0.5.10-cases.jsonl](docs/qa/evidence/bot-gate/bank-0.5.10-cases.jsonl), [verdicts](docs/qa/evidence/bot-gate/bank-0.5.10/verdicts.json), [baseline.json](docs/qa/evidence/bot-gate/baseline.json) | 2026-12-18 |
| A hand-written PASS, an edited verdict or a PASS after a FAIL is refused | PASS (offline) | `scripts/qa/bot_gate.py selftest`, `scripts/release_scope.py --selftest` | 2026-12-18 |
