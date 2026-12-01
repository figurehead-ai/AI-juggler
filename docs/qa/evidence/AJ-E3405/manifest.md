# Evidence manifest: AJ-E3405

Task: AJ-E3405, quick reply from Needs you and a notification (E34, Reply and read). Built to the requirements as rewritten on 2026-11-30 (`docs/plan/0.5.4-task-fit.md`).

**Status: IN-PROGRESS.** R1 to R3 pass on fixtures, and R5 (the captures) in the visual gate's container. Two rows are **PENDING** for the release walk batch (D-137), so the task isn't DONE yet:

- R4: the lab walk from a notification (the task's own evidence line), with the sheet's 150 ms budget.
- R6: the design critique and the persona glance on screen.

Fixtures only, never real sessions. The usability answers (PAT-USE) are in the task block.

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 a Needs you item and a notification for a session waiting on the user open a quick-reply sheet for that session, by id; it holds AJ-E3403's composer when `replyCaps` has a route and AJ-E3404's choice when not | vitest `ui/src/components/quick-reply.test.tsx` (6): which items take it (`wantsQuickReply`: asks or review, no open ask the AskCard answers); a notification's click on a waiting session asks for the sheet and else its page (`notificationReply`, the open asks read on the click); only a notification's own click (`page: "reply"`, set in `notifications::clicked` for a session) goes there, a Floor door still opens the page (`routeOpen`); the sheet by its id (`data-session`) holds the composer, focused, Return makes a line, ⌘↩ sends and closes it; a desktop session's sheet holds the choice (`reply-held`, no box), Open its page opens it by id, Esc closes; a session gone from the lists closes it. The sheet renders the session page's own `ReplyArea` (one composer, one answer path). Home's tests updated to the new primary (`home.test.tsx`, `home-places.test.tsx`, `home-needs-order.test.tsx`: 56 pass), the keys and routing suites pass (`app-keys`, `shortcut-bindings`, `outside`, `system-notifications`: 99 with Home's) | as the requirement | all pass | PASS | c15ee788c | 2026-11-30 | Claude Opus (self) |
| R2 an open ask keeps its AskCard, answered in place; the sheet is for free replies only | `wantsQuickReply` is false while the session has an ask with choices or parts (the AskCard batch's own filter, `useBatchAsks`), so its card keeps "Open its page" and the batch above answers it; tested, and a free question (no choices, no parts) is a free reply | AskCard kept | kept | PASS | c15ee788c | 2026-11-30 | Claude Opus (self) |
| R3 the item's existing primary opens the sheet; nothing new on the bell (D-117) | `HomeNeeds`: the same button (the first card's one filled primary, Enter, R) reads "Reply…" and opens the sheet; no new button, no bell change (`NotificationBell` untouched); the R key's label in the shortcuts list now says it replies. The rail's Needs you rows keep their click (open the page, whose reply area is the same one) | same primary; no bell change | as the threshold | PASS | c15ee788c | 2026-11-30 | Claude Opus (self) |
| R4 a lab walk from a notification; the sheet opens in ≤ 150 ms | Dev build, the sanctioned lab App only: a session waiting on the user notifies; its click opens the sheet over the page showing; the reply sent; a permission's notification still opens its page with its AskCard | ≤ 150 ms; each step as said | not run | PENDING: the release walk batch (D-137) | — | 2026-11-30 | — |
| R5 visual: the sheet, both themes | `typed-conversation-gallery.spec.ts` "the quick-reply sheet from Needs you (AJ-E3405)" (dark and light: Home's Needs you, "+2 more" opened, Reply… on the waiting session, the sheet over Home with words typed, then Esc closes it), axe on each capture, run in the visual gate's pinned container as AJ-E3404's R6 (the gallery spec isn't a regression-config family); captures `quick-reply-*` in `docs/qa/evidence/_gallery/99-typed-conversation/`, not committed | axe 0 critical/serious; each opened by eye | 2 passed, axe 0 critical/serious on both captures. Each opened by eye: Home dimmed and blurred behind a size-M sheet: "Draft the migration plan" over "Claude Code CLI · Personal", × at the right; the composer with the words typed, + greyed at its left, "Typed into its terminal as your message" muted, the round accent Send; the footer Close (ghost) and Open its page (secondary); the box holds the focus ring. No "It asks" line (the fixture's session says nothing it asks). Both themes read | PASS | 55fdc9e4e | 2026-11-30 | Claude Opus (self) |
| R6 the design critique and the persona glance on screen | the walk batch's review page | as VALIDATION line 18 | not run | PENDING: the release walk batch (D-137) | — | 2026-11-30 | — |

## Security

- **Only the user's Send.** The sheet holds AJ-E3403's composer; `reply_send` stays the one way a message reaches a session (the runtime guardrails test, unchanged). Opening the sheet sends nothing; a notification's click only opens it.
- **No answer path of its own.** Asks with choices stay on their AskCard (`runtime_answer`, the user's click); the sheet never answers them.

## Open

- The rail's Needs you rows: their click opens the session's page, where the same reply area is. A sheet there would replace the rail's navigation, so it's left as it is for the walk batch's critique to judge.
