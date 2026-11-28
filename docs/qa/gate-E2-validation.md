# E2 validation gate (D-04) — beta-exit per pair

Generated from `juggler_handover::validation::validation_matrix()` — regenerate with `just e2-gate`. 3 of 17 pairs validated; 14 open beta debt.

A pair graduates out of "Beta" ONLY when its real-adapter CI row is green AND one
live dogfood cell passed on real binaries. Fake-harness mechanism fixtures never
promote a badge. A FAILED live cell lowers that pair's advertised ceiling one level
until fixed and re-run.

| Pair | Mechanism | Researched | Advertised | CI row | Live cell | Status |
|---|---|---|---|---|---|---|
| claude-code→claude-code | transplant | F3 | F3 | green | PENDING | Tested: every part of the switch was tried with the real tools |
| codex→codex | transplant | F3 | F3 | green | PENDING | In beta: 2 of 8 parts tried with the real tools so far Tested on sample Codex 0.163.0 sessions only; resuming a copied long session is unproven until it's tried by hand |
| zcode→zcode | transplant | F1 | F1 | not landed | PENDING | In beta: the automatic tests with the real tools aren't in place yet Not available: Z Code keeps the chat in a database whose layout changes between versions, so moving it stays off until it works on two versions |
| claude-code→codex | replay | F1 | F1 | green | PENDING | Tested: every part of the switch was tried with the real tools Replays the story into a new Codex session; tested with stand-in tools |
| codex→claude-code | replay | F1 | F1 | green | PENDING | Tested: every part of the switch was tried with the real tools Replays a Codex session's story; tested with stand-in tools |
| claude-code→zcode | replay | F0 | F0 | not landed | PENDING | In beta: the automatic tests with the real tools aren't in place yet Handover notes only: a switch starts its target with the story as a first message, and Z Code takes none (its app ships no terminal, and its app server opens a session empty or with a chat it imports); a handover comes in through Z Code's own import, with no model call |
| zcode→claude-code | replay | F1 | F1 | not landed | PENDING | In beta: the automatic tests with the real tools aren't in place yet A Z Code session's chat is read for a saved handover; switching from it waits for the live check |
| codex→zcode | replay | F0 | F0 | not landed | PENDING | In beta: the automatic tests with the real tools aren't in place yet Handover notes only: a switch starts its target with the story as a first message, and Z Code takes none (its app ships no terminal, and its app server opens a session empty or with a chat it imports); a handover comes in through Z Code's own import, with no model call |
| zcode→codex | replay | F1 | F1 | not landed | PENDING | In beta: the automatic tests with the real tools aren't in place yet A Z Code session's chat is read for a saved handover; switching from it waits for the live check |
| claude-code→gemini-cli | pack-only | F0 | F0 | not landed | PENDING | In beta: the automatic tests with the real tools aren't in place yet Handover notes only: starting this tool from a story isn't planned for the beta |
| claude-code→opencode | pack-only | F0 | F0 | not landed | PENDING | In beta: the automatic tests with the real tools aren't in place yet Handover notes only: starting this tool from a story isn't planned for the beta |
| claude-code→claude-code+service | transplant | F3 | F3 | not landed | PENDING | In beta: the automatic tests with the real tools aren't in place yet Another service answers on one side: the model changes, and whether it takes the conversation as it is hasn't been tried, so this switch stays in beta |
| claude-code+service→claude-code | transplant | F3 | F3 | not landed | PENDING | In beta: the automatic tests with the real tools aren't in place yet Another service answers on one side: the model changes, and whether it takes the conversation as it is hasn't been tried, so this switch stays in beta |
| claude-code+service→claude-code+service | transplant | F3 | F3 | not landed | PENDING | In beta: the automatic tests with the real tools aren't in place yet Another service answers on one side: the model changes, and whether it takes the conversation as it is hasn't been tried, so this switch stays in beta |
| codex→codex+service | transplant | F3 | F3 | not landed | PENDING | In beta: the automatic tests with the real tools aren't in place yet Another service answers on one side: the model changes, and whether it takes the conversation as it is hasn't been tried, so this switch stays in beta |
| codex+service→codex | transplant | F3 | F3 | not landed | PENDING | In beta: the automatic tests with the real tools aren't in place yet Another service answers on one side: the model changes, and whether it takes the conversation as it is hasn't been tried, so this switch stays in beta |
| codex+service→codex+service | transplant | F3 | F3 | not landed | PENDING | In beta: the automatic tests with the real tools aren't in place yet Another service answers on one side: the model changes, and whether it takes the conversation as it is hasn't been tried, so this switch stays in beta |

## Open beta debt (never listed as passed)

- codex→codex — In beta: 2 of 8 parts tried with the real tools so far (Tested on sample Codex 0.163.0 sessions only; resuming a copied long session is unproven until it's tried by hand)
- zcode→zcode — In beta: the automatic tests with the real tools aren't in place yet (Not available: Z Code keeps the chat in a database whose layout changes between versions, so moving it stays off until it works on two versions)
- claude-code→zcode — In beta: the automatic tests with the real tools aren't in place yet (Handover notes only: a switch starts its target with the story as a first message, and Z Code takes none (its app ships no terminal, and its app server opens a session empty or with a chat it imports); a handover comes in through Z Code's own import, with no model call)
- zcode→claude-code — In beta: the automatic tests with the real tools aren't in place yet (A Z Code session's chat is read for a saved handover; switching from it waits for the live check)
- codex→zcode — In beta: the automatic tests with the real tools aren't in place yet (Handover notes only: a switch starts its target with the story as a first message, and Z Code takes none (its app ships no terminal, and its app server opens a session empty or with a chat it imports); a handover comes in through Z Code's own import, with no model call)
- zcode→codex — In beta: the automatic tests with the real tools aren't in place yet (A Z Code session's chat is read for a saved handover; switching from it waits for the live check)
- claude-code→gemini-cli — In beta: the automatic tests with the real tools aren't in place yet (Handover notes only: starting this tool from a story isn't planned for the beta)
- claude-code→opencode — In beta: the automatic tests with the real tools aren't in place yet (Handover notes only: starting this tool from a story isn't planned for the beta)
- claude-code→claude-code+service — In beta: the automatic tests with the real tools aren't in place yet (Another service answers on one side: the model changes, and whether it takes the conversation as it is hasn't been tried, so this switch stays in beta)
- claude-code+service→claude-code — In beta: the automatic tests with the real tools aren't in place yet (Another service answers on one side: the model changes, and whether it takes the conversation as it is hasn't been tried, so this switch stays in beta)
- claude-code+service→claude-code+service — In beta: the automatic tests with the real tools aren't in place yet (Another service answers on one side: the model changes, and whether it takes the conversation as it is hasn't been tried, so this switch stays in beta)
- codex→codex+service — In beta: the automatic tests with the real tools aren't in place yet (Another service answers on one side: the model changes, and whether it takes the conversation as it is hasn't been tried, so this switch stays in beta)
- codex+service→codex — In beta: the automatic tests with the real tools aren't in place yet (Another service answers on one side: the model changes, and whether it takes the conversation as it is hasn't been tried, so this switch stays in beta)
- codex+service→codex+service — In beta: the automatic tests with the real tools aren't in place yet (Another service answers on one side: the model changes, and whether it takes the conversation as it is hasn't been tried, so this switch stays in beta)

## Failure-taxonomy evidence (S-F1..S-F9)

S-F1..S-F9 copy + handling are exercised by the E205 pipeline, E206 door, E207 switch-back, and E208 redaction suites; per-pair taxonomy counts accrue as live cells run (recorded per cell, never aggregated).
