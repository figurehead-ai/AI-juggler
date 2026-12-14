# Evidence manifest: AJ-E3877 (the Codex app's agents give their progress note)

Checked 2026-12-14 on release/0.5.10 (Opus). The item's own first requirement gates everything built
on Route K: the identity probe must pass on the model's path in a lab Codex app first. It can't be run
here, so nothing was built on the route and the honest words stay (R4). The record:

| Req | Verdict | Evidence |
|---|---|---|
| R1 the identity probe passes in a lab Codex app | BLOCKED (no lab Codex sign-in) | The probe's **direct path** passed before (`docs/qa/evidence/AJ-E3013/c2-staging.md`, preflight, codex 0.163.0, no model, no sign-in): one MCP server per thread, each the app-server's child, no thread id in its environment, `_meta.threadId` naming the calling thread on each call, no approval prompt. The **model's path** (`scripts/qa/c2_probe.py run`, a model asked to call the probe in two threads) needs a signed-in lab Codex home. None exists, and the standing rule is that lab sign-ins are never asked for (Claude lab and OpenCode only). The ChatGPT app now bundles codex-cli 0.171.0-alpha.13.2 (`Contents/Resources/codex-cli/bin/codex --version`, read only); the probe pins the bundled binary by sha256, so its next run re-pins it and runs `preflight` then `run` in the same sitting. |
| R2 pull only: an open note offered at the agent's next call, answered with `progress_note` | NOT BUILT (R1's gate) | R1 says nothing is built on Route K before its probe passes. The connector's caller attestation for a Codex app thread would rest on `_meta.threadId`, which only the direct path has shown. |
| R3 every D-196 rule kept | NOT BUILT (R1's gate) | As R2. The rules themselves are unchanged and proven for the routes that exist (`docs/qa/evidence/AJ-E3878/manifest.md` R3, `note_readers_tests`). |
| R4 the honest words stay until a Codex app session can be reached | PASS | The report still says "I can't ask the Codex app's agents yet; this uses their turns and tasks" (`reports::notes::Skip::NoRoute`, `notes_tests::an_idle_agent_is_asked_and_every_other_is_skipped_with_its_reason`, `the_skips_say_what_can_and_cant_be_asked_never_who_started_it`); no wording promises a note from a Codex app agent. |

What unblocks it: one lab Codex home signed in (the maintainer's step, never asked for by an agent),
then `python3 -I scripts/qa/c2_probe.py stage`, re-pin the bundled CLI, `preflight`, `run`, `reap`.
If `_meta.threadId` names the calling thread on the model's path, R2 and R3 are built on the
connector's existing caller rules.
