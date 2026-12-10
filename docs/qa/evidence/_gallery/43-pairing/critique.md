<!-- captures: 363434623c2c -->
# 43-pairing: the Add a machine and Join a machine dialogs over Fleet, from code and fingerprint check to permissions, done and every failure

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design fixes.

## 0.3.2

Every step reads as one clear dialog over a dimmed Fleet page: the six-digit code in 1-host-find and host-new-code is the biggest thing on screen, the Find → Verify → Permissions stepper ticks off as you go, and the primary action (Connect, Fingerprints match, Pair, Done, Start over, Turn pairing back on, Try again) is one solid violet fill in both themes, clearly ahead of the outlined Cancel or Close. In light the white dialog lifts well off the grey canvas, and in dark the dialog surface is a visible step above the page, so nothing blurs together. Since the first pass the dark captures carry the lighter accent on the stepper's current step, the address field's focus ring in 1-join-address, the Link toggle and the page's Add a machine…, and the rail behind at 1280 now shows "Stopped with an error" whole instead of cutting its age. The failure dialogs (fail-cancelled, fail-disabled, fail-expired, fail-locked, fail-mismatch) are calm and short, but their title ("The code didn't match" and the like) is still plain body-weight text with no warning mark or colour, and the stepper still shows 1–2–3 as if nothing happened. In fail-none-found the disabled Connect is a pale violet that reads as pressed rather than unavailable. All captures were re-rendered.

## Weak

- fail-cancelled, fail-disabled, fail-expired, fail-locked, fail-mismatch: the failure title has no warning mark or colour, and the stepper gives no hint of where it stopped, so a failure looks like an ordinary step.
- fail-none-found: "No machines found…" sits in a bordered box styled like the machine picker, so it reads as a row you could select rather than a message.
- 4-done: the success line is a plain "✓ Paired with Laptop" in body text; it is the end of the journey and could carry the success colour.
- fail-none-found: the disabled Connect in the footer is a pale violet that reads as pressed, not unavailable.

## AJ-E710 retake (2026-11-07)

Retaken on release/0.4.1 for the Fleet gate's screenshot set (AJ-E710), both themes, every size the family has. First pass by a Sonnet agent against a written sheet; the points marked (checked) were confirmed by eye by Opus.

Each step a dialog over Fleet, the code large, one filled button each. The keyboard sweep found Join opened with nothing focused, Tab leaving the dialog and focus not given back; fixed in 2d6df1e07 (focus goes in, stays, returns; Pair by address focuses its field). Still: the failure titles have no warning mark.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The pairing dialogs read the same.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: The lens switch's chosen segment is a solid fill; rail rows carry a model mark where the model changed (F77). Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** Add a machine: steps Find › Verify › Permissions as marks; "What may Laptop do on this Mac? You can change it or unpair any time in Fleet."; the choices as cards with icons (View only, Recommended; View and control); the button "Pair with Laptop".

Scores stand: the change follows the design system's patterns and opens no new weakness.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image; a Sonnet checker opened old and new for the matching gate baselines, and Opus checked the flags.

**What changed.** Fleet no longer shows the "Find your Macs through your Figurehead account" chip: Find my Macs is unshipped (#36/#37), so nothing offers it. The This Mac card moves up into the freed space. Nothing else on these screens changed.

Scores stand: one fewer promise of a feature that does not ship.
