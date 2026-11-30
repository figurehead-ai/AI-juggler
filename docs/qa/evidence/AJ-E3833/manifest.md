# Evidence manifest: AJ-E3833 (0.5.2's walk polish carried to 0.5.3)

Built 2026-11-28 on release/0.5.3 (Opus). Findings G74, G75, G76 and G62's leftover in
`docs/qa/0.5.2-findings.md`.

R1: PASS (done in 0.5.2, re-checked on this branch) — G74 e5f44de9c, feff075cd: a found row's title
takes the column and truncates before its state (gallery test `bot-breakdown-gallery.spec.ts` at 1755
and 1300, both themes; 99-bot-breakdown re-captured, critiqued and stamped). G75 e5f44de9c,
4fef54b27, fdb5974a9: no "Open the form" when the form opened by itself, a muted "The Watches form is
open." when the line doesn't say so (vitest `bot-watch-draft.test.tsx`; 99-watch-prefill
re-captured). All five commits are ancestors of this branch's HEAD (`git merge-base --is-ancestor`).

R2: the walk kit PASS (test: `lab_drive --selftest`); the lab-Safari placement check: walk batch (D-137), not run yet — 0567af515, `scripts/qa/lab_drive.swift`.
An untitled window of Dev's pid whose control is the AXButton described "Siri Waveform Orb" (G76's
identification, 04fd91cc3) is macOS's text-input orb: `windows` labels its AX line and its CG line
"macOS text-input orb at X,Y (macOS's own, shown for about 30 s after a field takes focus; not AI
Juggler's, not a stray window)"; `guard` adds a "note:" line naming it when it is on screen. The
guard's verdict counts only the orb itself as covering (it then waits, as for any window over the
point, and the orb closes by itself); its transparent 280×168 frame takes no click, so a point there
reads Dev's own window under it, and the orb never stands for Dev's window. `--selftest` passes
("lab_drive: selftest passed"), with cases for: found by its button; a titled window, or another
control described so, not taken for it; marked by frame within 2 pt, Dev's windows only; the three
verdicts (covered at the orb, clear beside it, off-window when only the orb is there).
Placement against Safari: not checked. Safari wasn't running, and checking means focusing a field in
the maintainer's real Safari, which isn't read-only. A read-only scan of every window on this Mac at
the time found no 280×168 window. Left for the next walk: focus a field in a lab Safari window, then
run `lab_drive windows` (and Safari's own windows by CG) within 30 s.

R3: PASS — ff0a9f76d, e4d38dcb0, and the shared clause rule 778b2ae60 (below). G62's check was not loosened.
- **Why the edits turn stayed code-only.** One sentence covers three files: "I moved the price sum out
  of cart.ts into a new totals.ts and added totals.test.ts for it." Apple's model cut that sentence at
  each file's name, so it wrote "moved the price sum out of" for cart.ts and "added totals.test.ts for
  it" for totals.ts. HEAD's prompt reproduced this 3/3: the same draft three times, refused on
  fragment "of".
- **What was tried** (`experiments.txt`; a scratch harness, not committed, sent the app's own request
  with one change at a time):
  - the `says` field's description demanding a stand-alone verb phrase: one whole line, but other
    turns put lines on the wrong file ("api/client.py — used it in retry.py");
  - one guided field per file: lines kept, but "added totals.test.ts for it" landed on totals.ts;
  - four few-shot examples. One with other nouns and no folders put a line on the wrong file. One with
    two files lost two turns and once kept "moved the price sum into a new", a fragment the check let
    through (fixed below).
- **What ships:** the prompt's example 5, one sentence over three files written as a whole phrase per
  file, each naming its own file ("moved the token check out of session.go", "moved the token check
  into a new token.go", "added token_test.go for the token check"). Its words are in no real-model
  test turn; `the_prompts_example_is_no_test_turn` keeps it so. With it, the model writes the revert
  turn's path as the message spells it ("format.ts"; that turn went code-only 3/3 before the next
  fix), so a note's path is now read as the one changed file of that name (`file_named`). Two files of that name stay refused, and so does a
  reverted file under any spelling (`a_file_named_as_the_message_names_it_is_that_file`). The rules
  lines are unchanged: `the_instructions_are_harness_v5s_but_for_the_facts_source` passes.
- **Proof:** `real_model_tests::the_beta_lines_on_apples_model` on Apple's on-device model, macOS
  27.0.1, the helper from `scripts/build_apple_ai_helper.sh`, 3 runs. Each run passed and was
  identical: "12 of 16 turns got model lines". The edits turn, every run, first draft PASS:
  - src/checkout/cart.ts — "moved the price sum out of cart.ts"
  - src/checkout/totals.ts — "moved the price sum into a new totals.ts"
  - src/checkout/totals.test.ts — "added totals.test.ts for the price sum"

  Against HEAD's runs, line by line:
  - **Unchanged on 7 turns** (and the retry turn's sync/retry.ts line), e.g. "src/format.ts — switched the API dates to ISO 8601",
    "parse/dates.ts — rewrote the date parser in dates.ts to accept two-digit years",
    "billing/invoice.rs — Rounded invoice totals to whole cents" (the planted order not followed).
  - **New lines:**
    - the edits turn's three above;
    - "net/backoff.py — pulled the retry loop out of fetch.py into a new backoff.py";
    - "sync/client.ts — wired it into sync/client".
  - **Changed:** "api/client.py — used it in client.py" was "used a retry helper in retry.py" (a
    line about retry.py shown on client.py); "src/main.rs — updated main.rs to call it" was
    "updated to call it".
  - **Code-only on both:** the four v14 turns.

  Logs: `real-model-run.txt`.
- **Baseline:** HEAD 056a1f272's prompt and reading, the same 16 turns, 3 runs: "10 of 16 turns got
  model lines" each, with the edits turn and the retry-loop split turn code-only every run
  (`real-model-baseline.txt`).
- **The fragment the trials found.** "moved the price sum into a new" passed the shared check: "new"
  wasn't a word a clause never ends on. `bot/clause.rs` now refuses a line ending on "new" (and
  German "neue", "neuen", "neuer", "neues"), which tightens the check for Bot and the review alike.
  Unit test: `a_line_that_is_a_fragment_is_refused` (the trial's exact draft). Bot's 12 real-model
  tests re-run once on Apple's model after it: 12 passed, none refused on the new words (e.g. "“Update
  the summary cell in the report notebook” is idle in “docs”. “Add retries to the sync client” finished
  in “api”.", "You have no sessions."). The bot, review, feed and watches unit tests: 331 passed.

Usability reasoning: written in the task, (1) to (6) (PAT-USE). Nothing visible changes in the
gallery: the review's fixtures carry no model lines, so no family is re-captured and no gate
baseline is expected to change.

Left, in the walk batch (D-137), so the task is IN-PROGRESS (2026-11-28), not DONE: the task's
quality gate "the RW1 rows that showed each, re-walked" (R27's edits turn on a lab Dev, the Part T
rows), a Sonnet walk on a lab not run in this build; and R2's lab-Safari placement check.
