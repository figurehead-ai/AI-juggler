# Lab compatibility run, 2026-12-03

| Tool | Versions | Verdict | Result |
|---|---|---|---|
| claude-code | claude-code 2.1.333, claude-code app 5.11492.5 | PASS | parsers pass (324 tests), shapes match (claude_app_move), switch routes pass (none due) |
| codex | codex 0.163.0 | PASS | parsers pass (167 tests), shapes match (no shape check: it rewrites none of the tool's files), switch routes pass (none due) |
| grok-build | grok-build 1.0.77 | PASS | parsers pass (46 tests), shapes match (no shape check: it rewrites none of the tool's files), switch routes pass (none due) |
| kimi-code | kimi-code 2.5.3 | PASS | parsers pass (74 tests), shapes match (no shape check: it rewrites none of the tool's files), switch routes pass (none due) |
| muse-code | muse-code 1.4.25 | PASS | parsers pass (58 tests), shapes match (no shape check: it rewrites none of the tool's files), switch routes pass (none due) |
| opencode | opencode 1.19.5 | FAIL | parsers FAIL (1), shapes match (no shape check: it rewrites none of the tool's files), switch routes pass (none due) |
| zcode | zcode app 4.1.2 | FAIL | parsers FAIL (1), shapes match (no shape check: it rewrites none of the tool's files), switch routes pass (none due) |

- opencode, parsers: the fixture suites ended with exit 101, no test ran
- zcode, parsers: the fixture suites ended with exit 101, no test ran

Run with: --shape claude_app_move=~/Library/Application Support/ClaudeProfiles/aij-test.
claude-code 2.1.333: no tool-update issue for it; the result stays here.
claude-code app 5.11492.5: no tool-update issue for it; the result stays here.
codex 0.163.0: no tool-update issue for it; the result stays here.
grok-build 1.0.77: no tool-update issue for it; the result stays here.
kimi-code 2.5.3: no tool-update issue for it; the result stays here.
muse-code 1.4.25: no tool-update issue for it; the result stays here.
opencode 1.19.5: no tool-update issue for it; the result stays here.
zcode app 4.1.2: no tool-update issue for it; the result stays here.
No process the run started was left running (each step's process group checked).

**Corrected after the run (2026-12-03):** opencode's and zcode's FAIL was not the tools: the shared tree didn't build at that moment (another builder's work in progress in juggler-core; `suites-opencode.txt`, `suites-zcode.txt`), so no test ran. `compat_run.py` now records a tree that doesn't build as NOT RUN, with no bug against the tool, and the gate watch kept both due; they passed in [`2026-12-03-2`](../2026-12-03-2/result.md).
