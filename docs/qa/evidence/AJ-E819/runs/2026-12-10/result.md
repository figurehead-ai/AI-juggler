# Lab compatibility run, 2026-12-10

| Tool | Versions | Verdict | Result |
|---|---|---|---|
| claude-code | claude-code 2.1.341, claude-code app 18.35363.2 | PASS | parsers pass (326 tests), shapes match (claude_app_move), switch routes pass (none due) |
| muse-code | muse-code 1.4.28 | PASS | parsers pass (58 tests), shapes match (no shape check: it rewrites none of the tool's files), switch routes pass (none due) |


Run with: --shape claude_app_move=~/Library/Application Support/ClaudeProfiles/aij-test.
claude-code 2.1.341: no tool-update issue for it; the result stays here.
claude-code app 18.35363.2: no tool-update issue for it; the result stays here.
muse-code 1.4.28: no tool-update issue for it; the result stays here.
No process the run started was left running (each step's process group checked).
