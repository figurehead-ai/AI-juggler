<!-- captures: 7e562ba8fc3e -->
# 51-identity: a session's identity chip on its page, and the wrong-account dialog that stops a launch

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

In rail-and-chip the darker dark canvas and the grey light canvas lift the terminal, Where it runs and Runway cards off the page, and New session in the top bar is one solid violet that clearly outranks Switch account… and Relaunch. The red "Stopped with an error" pill and the blue Work Max account chip sit side by side under the title and read well in both themes. Two design fixes show here. In the Where it runs card, "Not signed in yet — the identity is checked once it is" is now a plain line of text that fits inside the card at 1280 instead of a chip running past its right edge. In the rail, status lines now show their extra parts whole or not at all, so the selected row reads "Stopped with an error", the next "Probably stuck" and the Fake Desk row "Ended", with nothing cut; the cost for this family is that the sign-in state ("not signed in", "identity unchecked") these rows used to carry is gone from the rail, while rows with room still show "first sign-in". At 1024 the top bar keeps one row with the broom and 7. The second pass takes the terminal's black to its card's edge, so the lighter frame is gone and "Work Max · session" and the prompt sit on a black margin instead of against the edge; in the wrong-account captures only the dimmed terminal behind the dialog changed. The wrong-account dialogs are clear: an amber-edged dark card or a white light card, with an Expected / Signed in as table and a brighter sentence below, and the way out, "Use «Personal» (Default) — it is signed in as …", is now a solid violet bar above the outlined Check again and Cancel, so the dialog has one obvious action. All eight captures were re-rendered.

## Weak

- rail-and-chip (all four): the rail rows for sessions not signed in drop their sign-in state entirely ("Stopped with an error", "Probably stuck", "Ended"), so the rail no longer shows which sessions have an unchecked identity.
- rail-and-chip (all four): the selected rail row shows a small "···" under its status icon with no visible meaning.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The wrong-account dialog keeps its layout; its wording says app (Wrong account for Claude Code CLI · Work Max).

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Behind the dialog the rail and Needs you are in their 0.5.1 style; the dialog itself is unchanged. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.2 (2026-11-25, AJ-E1557, AJ-E1556)

Re-captured `rail-and-chip` and `wrong-account` at 1024 and 1280, both themes. What changed: no dot before the idle and ended rows (behind the dialog, their soft blots gone); the chip, the dialog and the words are unchanged (AJ-E1557). Each re-captured state was diffed against its last capture (pixel counts per region: the rail, the top bar, the content) and opened by eye, old and new side by side, both themes. Nothing broken. Scores unchanged; the rail is calmer: the eye goes to the four marked states.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The wrong-account dialog: app-mark title "Claude Code CLI · Work Max is signed in to another account · Nothing has started. Pick how to go on.", an amber "Wrong account." note, Set up with / Signed in as rows, two choice cards (Use Claude Code CLI · Personal, Recommended; Fix the sign-in, then check again), Cancel · Start on Claude Code CLI · Personal.

| # | Line | Score | Note |
|---|---|---|---|
| 3 | Default | 5 | The safe way on is chosen and marked. |
| 10 | Serious | 4 | Says nothing has started before asking. |

The other lines are as the sections above scored them.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** The wrong-account dialog is unchanged apart from a few pixels. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Only the backdrop changed. Scores stand.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** The "About this session" panel's slim edge carries a panel icon and "Hide" (cause 1). Where it runs, Account and the "Not signed in yet" line are as before; the header's "Relaunch", "Resume" and "Run in AI Juggler" are unchanged.

Scores stand.

## The reply area without "Continue here…" (2026-12-24)

The maintainer on Nightly 0.5.15: beside Go to it, "Continue here…" read as a way to answer, and it switched accounts, which the page's own Switch account… already does. It is gone from under the conversation. What is left is one sentence and, where the session is open, Go to it. Every re-captured picture was compared with its last one, the change outlined, and opened by eye in every theme it has: Go to it stands alone at the right of its sentence (an ended session has the sentence and What does this mean? only), nothing moved over anything else, and no picture says "Continue here…" any more.

Scores stand.
