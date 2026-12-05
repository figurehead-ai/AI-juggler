<!-- captures: 124dde356b0c -->
# 89-limit-ready: "Personal hit its limit", continue now on a ready account or wait for the reset

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

The dialog is two option cards: the recommended "Continue now in Claude Code · Work Max" (0.4: the App by its full name, "in" it) has a violet outline and a full-width solid violet "Continue in Claude Code · Work Max", a clear single primary, and "Wait for the reset" has a full-width outlined "Park until 4:13 AM". The only change from the design fixes is in dark, where the recommended card's outline uses the lighter accent and separates it a little more clearly from the plain Wait card; the button fill is unchanged. It lifts well off the blurred page in both themes, the facts ("Last read in a session: 58% left · resets at 3:13 AM") sit a step dimmer than the heading, and nothing clips. The green "Ready to continue in Claude Code · Work Max · prepared 4 min ago" is small and, in light, a thin green on white that is the faintest line in the card though it is the reason to pick it. The copy still says beta twice in one sentence ("Switching is in beta (Same conversation, another app · Beta)"), and the footer pairs an underlined "Choose another app or tool…" with a plain "Not now". The second pass changed only a rail line in the blurred page behind the dialog; the dialog is unchanged.

## Weak

- limit-ready-light.png: the green "Ready to continue…" line is small and low-contrast on white.
- limit-ready-dark.png, limit-ready-light.png: "Switching is in beta (… · Beta)" repeats beta.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The limit dialog is unchanged; it names Claude Code CLI · Work Max.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Behind the dialog the rail and Needs you are in their 0.5.1 style; the dialog itself is unchanged; the lens switch's chosen segment is a solid fill. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The limit dialog as in 68-accounts: icon title, choice cards (Continue now in … chosen, "Ready to continue … prepared 4 min ago"; Wait for the reset), What carries over folded, the footer action.

Scores stand: the change follows the design system's patterns and opens no new weakness.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** The limit dialog is unchanged. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Only the backdrop changed. Scores stand.
