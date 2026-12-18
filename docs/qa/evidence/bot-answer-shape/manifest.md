# Evidence manifest: Bot's answers, readable (0.5.11)

The maintainer's complaint (2026-12-18, the 0.5.10 Nightly): "How often do
you create bot reports?" came back as one paragraph of about 130 words,
eight facts joined by "; ". The facts were right; the shape wasn't.

Captured from the Bot gallery (`ui/src/preview/bot.ts`, state `shape`) in
the pinned Playwright container, at 1280 px, mocked data only. The
"before" is the same answer as one line, as the window showed every
answer before this change (one paragraph); it was captured once from a
temporary gallery state and isn't kept in the gallery.

| | Dark | Light |
|---|---|---|
| Before | ![before, dark](before-dark.png) | ![before, light](before-light.png) |
| After | ![after, dark](after-dark.png) | ![after, light](after-light.png) |

What changed in each screenshot:
- **Before:** the whole answer is one 13-line paragraph in the Bot panel.
  The answer to the question ("three a day") is buried mid-sentence, and
  eight facts run together with semicolons.
- **After:** the first line answers the question on its own ("Three times
  a day: 9 AM, 1 PM and 6 PM."). Three short points follow as a bulleted
  list, one fact each. The Settings › Advanced › Scheduled work link is
  still a link. The answer takes 6 lines instead of 13.

How it gets there: the model is handed the facts one per line (never one
"; "-joined line). Its instructions ask for the answer first, in one short
sentence, then at most three short facts. An answer that still runs on
(a sentence over 60 words, two or more "; ", or over 100 words in all) is
sent back once to be reshaped. The window lists every sentence after the
first when there are three or more.

| Claim | Result | Evidence | Walked |
|---|---|---|---|
| The answer leads in one short sentence, with the rest as short points; the Settings link is kept | PASS (captured, checked by eye) | `after-dark.png`, `after-light.png` against `before-*.png`, from the gallery state `shape` (its spec checks the lead, 3 points and the link) | 2026-12-18 |
| A run-on answer is sent back once and the reshaped one is shown; a redraft that still runs on is shown as written | PASS (offline) | `agent::loop_regressions_tests::a_run_on_answer_is_sent_back_once_to_be_reshaped` | 2026-12-18 |
| A feature node reaches the model one fact a line | PASS (offline) | `agent::loop_regressions_tests::a_feature_node_is_one_fact_a_line`, `personas::first_minutes_tests` (rows 67–73 and 88) | 2026-12-18 |
| On Apple's on-device model, rows 66–68, 88 and 89 (13 cases, Maya and Rosa): no answer is marked hard to read; each is 4 lines or fewer | PASS (real run, read by Opus) | the persona bank's real-engine run (`personas::harness`, `AIJ_BANK_ITEMS=66,67,68,88,89`); rows 68 and 88 on Rosa still miss facts (the acting check refuses "I can change your schedule"), a follow-up | 2026-12-18 |
