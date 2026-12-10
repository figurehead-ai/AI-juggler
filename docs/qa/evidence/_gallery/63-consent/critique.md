<!-- captures: 79fe857d4e8f -->
# 63-consent: the "Usage statistics changed" dialog asking again over Home

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design fixes.

## 0.3.2

The dialog reads well in both themes and at both sizes. The three choices are full-width boxes with a bold title and a quieter line under each, the selected "Share weekly usage stats" is outlined and tinted, and Save is one solid violet fill that clearly outranks the quieter "Ask me next time". In dark, Save, the selected ring and tile, Open its page, the runway bar and New session now use the lighter violet, which lifts them off the dimmed page. Behind the dialog, the Needs you and Runway by account cards stand off the darker canvas (dark) and sit white on grey (light). At 1024×680 the dialog covers most of the two columns, so fragments of the Runway card still peek out on its right ("58% left", "0% left", "Measure its limits ›"), which looks untidy but is not wrong for a modal. In the 1280 rail, the first ai-juggler row now reads "Stopped with an error" whole; the first pass cut it to "Stopped with an error · 7…".

## Weak

- reask-1024x680-dark/light: text fragments of the Runway card show at the dialog's right edge; a scrim or a narrower dialog would hide them.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The usage-statistics dialog is unchanged; Home behind it is the new feed.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Needs you's cards are tone fills with their level's mark (a stopped one in the broken tone), the most urgent first (F53, F66, F80), under the dimmed overlay. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** "Usage statistics changed": the three choices are icon cards. Home behind is in its new style.

Scores stand: the change follows the design system's patterns and opens no new weakness.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** The Usage statistics changed dialog is unchanged. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Only the backdrop changed. Scores stand.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** The re-ask sheet lists the same everything-that-is-sent text as Privacy (consent v2, cause 4), so it is taller; Home behind it has the single Your apps card (cause 2): Home's right column is one "Your apps" card (D-192): each App's row carries its Account's runway (bar and "58% left · resets at 3:13 AM", or an "Out · resets 4:13 AM" chip), the separate "Runway by account" card is gone and the column is taller. The "Out" chip wraps to two lines ("Out · resets / 4:13 AM").

Scores stand. Weak: In the Your apps card a wrapped fact line starts with a stray "·" ("· Limits not measured yet", "· c…@example.com") where the separator lands at the line start; a nit, not a clip.

**Opus check (2026-12-10).** the Your apps rows behind the dialog showed a leading “·” where a not-measured line wrapped; that line is now clipped like the room line, and the final render has no stray dot.
