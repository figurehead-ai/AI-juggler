# Lab compatibility run, 2026-12-03

| Tool | Versions | Verdict | Result |
|---|---|---|---|
| claude-code | claude-code app 5.11492.5 | FAIL | parsers pass (324 tests), shapes FAIL (claude_app_move), switch routes pass (none due) |

- claude-code, shapes: claude_app_move: a file beside the records AI Juggler doesn't know (sessions.db)

Run with: --only claude-code app --shape claude_app_move=<scratch>/compat-shape-fixture --no-record --out docs/qa/evidence/AJ-E819/runs/shape-fixture.
claude-code app 5.11492.5: no tool-update issue for it; the result stays here.
No process the run started was left running (each step's process group checked).
