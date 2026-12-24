<!-- captures: 9f971590f2d7 -->
# 52-worktree: a session in its own git worktree, the offer to make one, and removing a worktree with uncommitted files

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

In chips the Where it runs card stands off both canvases, and it carries the worktree story clearly: "branch juggler/a1b2c3 · 3 uncommitted files · 2 ahead · 0 behind · own worktree", now wrapped over two lines inside the card, with a small Remove worktree… button. New session in the bar is solid violet. After the second pass the terminal's black fills its card to the edges (no lighter frame in dark, no white frame in light), with the text inset from the black's edge. The rail fix shows on the selected row, which now reads "Stopped with an error" whole. Under "More below", the Runway card's heading is still sliced in half by the column's bottom edge. The offer dialog explains the choice well: a highlighted "Its own worktree (recommended)" tile with the path, against "Share the checkout", and "Create the worktree and launch" is now solid violet (the lighter accent in dark), so it clearly outranks Cancel. In dirty-removal the type-to-confirm field has a strong violet focus ring and the warning explains what is lost, but Discard and remove is still a neutral grey outline. In offer and dirty-removal only the blurred terminal behind the dialog changed with the second pass. All eight captures were re-rendered.

## Weak

- chips-1280x800-dark/light: the Runway card's heading is cut in half by the right column's bottom edge just above "More below".
- chips-1280x800-dark/light: the selected rail row shows a small "···" under its status icon with no visible meaning.
- dirty-removal (all four): "Discard and remove" is a neutral grey outline; nothing marks it as destructive once it is enabled.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. Both worktree dialogs are unchanged; the session page behind shows the conversation.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Behind the dialog the rail and Needs you are in their 0.5.1 style; the dialog itself is unchanged. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The worktree offer: icon title "ai-juggler is busy · Work Max is already working in it. Where should this session work?", choice cards with icons (Its own worktree, Recommended; Share the checkout), "Worktree folder · Made when you start; nothing is created before." with the path, the button "Make the worktree and start".

Scores stand: the change follows the design system's patterns and opens no new weakness.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** The worktree offer is unchanged apart from a few pixels. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Only the backdrop changed. Scores stand.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** The Remove this worktree dialog ("Discards 2 changed and 1 untracked files", type the id) is unchanged; the panel edge behind it carries "Hide" (cause 1).

Only the backdrop changed; the family's own screen did not. Scores stand.

## The reply area without "Continue here…" (2026-12-24)

The maintainer on Nightly 0.5.15: beside Go to it, "Continue here…" read as a way to answer, and it switched accounts, which the page's own Switch account… already does. It is gone from under the conversation. What is left is one sentence and, where the session is open, Go to it. Every re-captured picture was compared with its last one, the change outlined, and opened by eye in every theme it has: Go to it stands alone at the right of its sentence (an ended session has the sentence and What does this mean? only), nothing moved over anything else, and no picture says "Continue here…" any more.

Scores stand.
