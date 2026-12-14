# Evidence manifest — AJ-E3716

Task: `docs/tasks/E37-home-activity-feed.md` AJ-E3716, the Needs you lens
never says "nothing" under needs Home already shows (P2, 0.5.10). Found on
the 0.5.9 NA1 walk (light pass, 2026-12-13): "Nothing under Needs you yet."
right below "Needs you now ×3".
Status: **DONE** (2026-12-14, release/0.5.10).

| Req | Verdict | Evidence |
|---|---|---|
| R1 | PASS | `HomeFeed.tsx`: with the Needs you lens chosen (no state chip), nothing posted under it and Home's Needs you now listing needs (`needsShown`, Home's own `needCount`), the lens says "Everything that needs you is listed above, under Needs you now." in place of "Nothing under Needs you yet." Vitest `home-feed.test.tsx` "the Needs you lens with nothing posted points to the needs Home lists above, never 'nothing'". |
| R2 | PASS | With no needs anywhere the empty line stays "Nothing under Needs you yet.": vitest "the Needs you lens with no needs anywhere still says nothing is there". Every other lens keeps its own line ("Nothing under Switches & limits yet.", the existing test). |
| R3 | PASS | Both cases tested (above). The NA1 walk's Needs you step reads the new words on its next walk (the sheet's step 6 expects needs listed; this line now agrees with the panel's count). |

Quality gates: vitest `src/components/home-feed.test.tsx` 20/20; tsc and
verify-static at the release's preflight.
