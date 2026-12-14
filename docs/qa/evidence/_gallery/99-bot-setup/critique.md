<!-- captures: 22f024d7858e -->
<!-- captures: pending -->
# 99-bot-setup: setting AI Juggler up with Bot

Design critique (D-57, Opus, 2026-12-14) of AJ-E3871's walk (`docs/design/bot-onboarding.md`): the one-time offer and the quiet Continue setup entry on Bot's start screen, each step's card under Bot's answer (add, permissions, keep running, pools disabled with its reason, reports, tasks, tour), a card once its step is done, Keep running opened inside its card, and the line under an answer without a card. Against the reference screens: Bot's panel and its report card (the bot gallery, ADR-0042's confirm card), the calm kit (`AIJuggler-design-refs/calm-ui`) and the d126 kit for the setup wizard's rows. Captured by `ui/tests/visual/bot-setup-gallery.spec.ts` (`AIJ_BOT_SETUP_OUT`), both themes at 1280×860, generic fixture names only; axe has 0 critical or serious findings on each.

## Checklist

| Check | Finding |
|---|---|
| Grid | One column in the panel: Bot's answer, its status line, then the card at the answer's width. The card is the report card's shell: eyebrow and close on one row, title, one sentence, the buttons, then a foot row with the guide link left and Skip setup right. |
| Hierarchy | Eyebrow in the accent's small caps ("SETUP · 6 OF 8"), the step's title in ink at section size, what the button does in ink-2, the reason a step can't run in muted. |
| Spacing | The confirm card's padding and gaps; the foot row keeps Skip setup out of the step's own buttons so they never wrap to two rows at 1280. |
| Icons | Only the ✓ beside "Done." and the start screen entry's sparkle and arrow (the Try one rows' arrow). |
| Shared controls | The app's Button (accent for the step's flow and Next step, secondary for a second flow, ghost for Skip this and Skip setup); Keep running is the wizard's own step and Settings' own Usage readings row, not copies. |
| Disabled reasons | Pools with no project: "Set up a pool…" disabled, with "Pools need a project first: work in a project folder in any of your apps, and it shows up here." under the words (D-127 amended). |
| Plain words | "Want me to set AI Juggler up with you?", "Each step is a card you click; skip anything.", "Opens Find my apps, with the apps found on this computer. Nothing is added until you choose.", "Nothing to set: your agents write and run tasks". No internal term (walk, topic, draft, node). |
| Type sizes | Section title 15 px, body 14 px, eyebrow and meta 12 px: the report card's. |
| Both themes | Checked by eye; the card on its soft accent tint in both, the dark one on surface-2 under it; axe colour contrast clean. |
| 1280 | Captured at 1280, the panel's usual width. The cards wrap their buttons within the panel; none is cut. |

## Good

- A step reads as one decision: what it is (Bot's sentence above), what the button does (the card's sentence), and one button to the app's own screen. Nothing happens until that click, and the card says so.
- Skipping is always one click away and never a dead end: Skip this moves on, Skip setup says where Continue setup lives.
- The start screen's offer is the only loud moment, shown once; after it the entry is a quiet row like Try one's, with how far setup got.
- The pool step is honest: disabled with the reason and the fix, not hidden.

## Weak

- The tour's card holds the wizard's own tour offer inside it, which repeats "about a minute" from the card's sentence. Kept: it is the wizard's piece, not a copy, and the tour starts from its own button.
- Keep running opened inside the card is long (three switch rows with their hints); it scrolls inside Bot's panel. It is the wizard's step as it is.

## Scores

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 5 | Set AI Juggler up in a conversation, one confirmed step at a time. |
| 2 | Prominence | 4 | Loud once (the offer), then a quiet entry and the card under the answer that asked for it. |
| 3 | Default | 5 | Nothing is on or added by default; every flow opens on a click. |
| 4 | Mode | 4 | Rich where it acts (the card's tint, the accent buttons), calm elsewhere. |
| 5 | Mock-up | 4 | No mock of its own; built on the report card and the calm kit's rows, as the design asked. |
| 6 | Areas | 5 | Answer, card, foot; the start screen's offer above Bot's can and can't list. |
| 7 | Colour | 4 | Accent on the eyebrow and the step's buttons; ✓ success; the disabled reason in muted. |
| 8 | Type | 4 | Three sizes, ink, ink-2 and muted. |
| 9 | Actions | 5 | One step button (two for reports), Next step once settled, Skip this, Skip setup, the guide. |
| 10 | Serious | n/a | Nothing destructive; Skip setup is undone by Continue setup. |
| 11 | Doors | 5 | Each button opens the app's own screen; the guide link opens the page Bot teaches from. |
| 12 | Words | 4 | Plain and short; "Setup · First" for the name step could read "Setup · Getting to know you". |
| 13 | States | 5 | Offer, continue, every card, done, disabled, opened inside, the line without a card. |
| 14 | Consistency | 4 | The confirm card's shell and the setup wizard's rows; the Try one row for the entry. |
| 15 | Accessibility | 4 | axe clean on all 24; every control a button with its words; the disabled pool button keeps its reason in text beside it. |
| 16 | Hand walk | 4 | Driven by the spec in a built app with fixture data; the backend's walk by the persona bank's newcomer through Bot's loop with a fake engine. |
| 17 | System prompts | 5 | None from the cards; permissions open setup's own step, where each prompt's card comes first. |
| 18 | Usability | 4 | The six answers in `bot/setup.rs` hold: said in one sentence, nothing surprising, skips kept, no nagging. |
| 19 | Rich-mode colour | 4 | The card's soft accent tint marks the step as something to do; the step's button accent-tinted, never the filled primary (one per view). |

Lowest: 4 (lines 2, 4, 5, 7, 8, 12, 14, 15, 16, 18, 19). Fixed in this round: the permissions step opened inside the card was squeezed into one word per line at the panel's width (it now opens setup at its own Permissions step, made for it); the card's five buttons wrapped to a second row (Skip setup moved to the foot row beside the guide link); the Usage readings row inside the card was a list item outside a list (axe; it has its list now).
