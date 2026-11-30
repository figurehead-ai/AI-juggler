# Evidence manifest — AJ-E3601

Task: AJ-E3601 (the calm foundation, E36, D-117), requirements as
rewritten 2026-11-28. Status: **IN-PROGRESS**: R1, R2, R4 to R7 and R9
pass; R3 is superseded by PAT-COLOR-4 and its replacement passes
(ee26b18fd removed the last words saying muted); R8's baseline glance run on the 0.5.3 build
and the Increase Contrast captures are left for the walk batch (D-137).

Built in fa5b883d8 (tokens, Increase Contrast, Reduce Motion), 151b11d77
(the classic flag), 975fb8ec0 (the budget gate, contrast pairs, the
colourfulness metric, the glance sheet), 21633a541 (the selected look),
379acac83 (`attentionLevel()`), a8b428be7 (PAT-COLOR-4: App icons always
in full colour); R4's test aaa112633 (2026-11-28).

One row per requirement. A row's verdict is PASS only when the whole
requirement is proven; what a walk or a capture still has to show is
"walk batch (D-137)".

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 `attentionLevel()` in `ui/src/lib/attention.ts`, the one source, every row of proposal §(a) placed, no per-tool branch, the backend's mirror on the same table, 0.05 ms an item | vitest `ui/src/lib/attention-level.test.ts` (one case per row of `ui/src/lib/fixtures/attention-levels.json`; "places 10,000 items in 500 ms or less"); cargo `juggler-app` `features::notifications::centre::tests::attention_levels_match_the_windows_table` (run 2026-11-18); `rg -n "claude\|codex\|provider" ui/src/lib/attention.ts` | every case equal on both sides; ≤ 500 ms for 10,000; no tool named | vitest re-run 2026-11-28: pass; the Rust test passed 2026-11-18; no tool named | PASS | 379acac83 | 2026-11-28 | Claude Opus (self) |
| R2 the tokens (section, fill, divider, count and alarm count with their inks, the four level tokens), the dark status ladder retuned, the washes and logo glow gone | vitest `ui/src/lib/attention-tokens.test.ts` (every text token AA on the five surfaces in both themes, the badges' ink, danger on its tint, the dark APCA floors, the level aliases); naming note: the section colour is `--color-section-label` (`ui/src/styles.css`; a `--color-section` token turned 101 `text-section` titles that colour) | AA everywhere; warning ≥ Lc 60, danger ≥ Lc 52 in dark | re-run 2026-11-28: pass | PASS | fa5b883d8 | 2026-11-28 | Claude Opus (self) |
| R3 superseded by PAT-COLOR-4 (AJ-E1550 R5, a8b428be7): App icons always in full colour, `.app-tone` a marker class with no filter, state said by the dot, the words and the order; the old "muted at rest" claim of this row (2026-11-18) is withdrawn | vitest `ui/src/lib/attention-tokens.test.ts` "name the status tokens, once" (no `--tone-saturate`, `saturate(` or `grayscale(` in styles.css) and "leaves App icons in full colour: no filter, fade or tone on any icon under it"; `python3 scripts/design_tokens_lint.py` (its grayscale rule); `ui/src/screens/home-places.test.tsx` "the strip keeps the list's order: … every icon in full colour (PAT-COLOR-4)" (d47f73489: the narrow strip drew remembered Apps at 70 %, fixed) | no filter or fade on any App icon, and no words saying one | the drawing passes; two stale lines of words remain, outside this batch's files: `toneTip()` in `ui/src/lib/app-folder.ts` ("Muted while nothing here needs you; in full colour when something does, or when you point at it.", the tooltip on App icons in Your apps and elsewhere) and the legend's last line in `ui/src/components/indicator.tsx` ("An App's icon is in full colour while it needs you or is open; muted otherwise.") | the drawing passes, and since ee26b18fd no word says an icon is muted: `toneTip()` keeps only why an App's sessions can't be shown, and the legend says icons are always in full colour (`app-folder.test.ts`, `place-header-folder.test.tsx` "its icon is in full colour with no muted note") | superseded (by PAT-COLOR-4); its replacement PASS (test) | a8b428be7, d47f73489, ee26b18fd | Claude Opus (self) |
| R4 Increase Contrast raises dividers to hairline and hairline to faint, ghost buttons bordered (App icons stay in full colour, PAT-COLOR-4); Reduce Motion turns off the 600 ms entry fade; no setting of our own | vitest `ui/src/lib/attention-tokens.test.ts` "Increase Contrast (prefers-contrast: more), AJ-E3601 R4": "raises the divider and the hairline to faint, so a line is a 3:1 edge on every surface", "turns a ghost button into a bordered one, and keeps a filled control's outline", "leaves App icons in full colour: no filter, fade or tone on any icon under it", "Reduce Motion stops the feed's 600 ms entry fade" | divider, hairline and border-subtle = faint (3:1 on all five surfaces, both themes); `.btn-ghost` bordered; no `filter`, `saturate`, `grayscale`, `opacity` or `.app-tone` under the query; `.feed-fresh` `animation: none` | 23 tests pass (2026-11-28); the code applies no saturate anywhere (`rg saturate ui/src` finds comments and the tests' own patterns only; the lint bans the filter) | PASS | aaa112633 | 2026-11-28 | Claude Opus (self) |
| R5 the hidden `aij.attention=classic` flag, 0.5 betas only, read in a try/catch, no Settings UI, no baselines; a test that fails once a 0.5 Stable sign-off exists while the flag's code remains | vitest `ui/src/lib/attention-classic.test.ts`; `ui/tests/bundle/attention-classic-beta-only.test.ts` "the classic look is gone once 0.5 is Stable" (the path was cited as `ui/src/bundle/…` until 2026-11-28) | flag read guarded; the guard test present | both re-run 2026-11-28: pass | PASS | 151b11d77 | 2026-11-28 | Claude Opus (self) |
| R6 the attention-budget test `ui/tests/visual/attention-budget.spec.ts`: allStatuses, typical and flood (and the L3-heavy fixture), per area, both themes, items (i)–(vii) | `cd ui && ./node_modules/.bin/playwright test tests/visual/attention-budget.spec.ts` | all green | the spec exists with (i)–(vii); 34 passed on 7989b7b5c (2026-11-19, the AJ-E3603 manifest); its re-run on 0.5.3 is in the walk batch's gate run | PASS | 975fb8ec0, 7989b7b5c | 2026-11-19 | Claude Opus (self) |
| R7 the colourfulness metric `scripts/qa/colourfulness.py` (Hasler–Süsstrunk M and the loud-pixel share per area) | `python3 scripts/qa/colourfulness.py --selftest`; numbers in 975fb8ec0 (typical Home, dark, rail: M 25.3 → 11.2, loud 2.41 % → 0.48 %) | selftest OK; rail loud ≤ 1.5 % | selftest OK (re-run 2026-11-28) | PASS | 975fb8ec0 | 2026-11-28 | Claude Opus (self) |
| R8 the glance test and colour-vision walk sheet, with the 0.5.3 build as its baseline run | `docs/qa/0.5-walks/calm-glance.md` (written, 975fb8ec0); the baseline run: a Sonnet persona glance per the sheet on the 0.5.3 build, verdicts checked by Opus | a reusable sheet; 4 of 5 right at 5 s | the sheet is written; the baseline run is not done | walk batch (D-137) | 975fb8ec0 | 2026-11-28 | — |
| R9 contrast gated: the count-badge pairs, the section colour, the dark APCA floors; the mark hues re-run against the new status hues | `ui/tests/visual/contrast.spec.ts` (`TEXT` includes `section`; `BADGES`); vitest `ui/src/lib/rail-model.test.ts` (reads styles.css's status colours; ΔE ≥ 0.12 and the hue gaps) | all pairs pass | rail-model re-run 2026-11-28: pass; contrast.spec green in the 2026-11-18 a11y run | PASS | 975fb8ec0 | 2026-11-28 | Claude Opus (self) |
| Visual testing: the gallery's Home, rail and status states at 1024 and 1280, both themes, with and without Increase Contrast | the gallery with `contrast: "more"` emulation | the look as R4 says | not captured | walk batch (D-137) | — | 2026-11-28 | — |

## Design reference (not evidence)

The round-2 mock the maintainer approved on 2026-11-14 (D-117), built by
hand from generic fixture names, no real accounts. Each image shows
before, round 2, and round 2 with a crashed session (L3). Opened and
checked by eye on 2026-11-14 before it was committed.

- `mock-r2-dark.png`: dark theme.
- `mock-r2-light.png`: light theme.

The proposal, research and audit behind them:
`docs/research/calm-attention/`.

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here (secret scan ran)
- [x] Paths hashed or generalised where they reveal private layout
- [x] Transcript excerpts scrubbed of personal content
