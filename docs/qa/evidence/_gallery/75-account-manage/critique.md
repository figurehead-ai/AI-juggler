<!-- captures: 871e139aa9d8 -->
# 75-account-manage: renaming and removing accounts on the Accounts page

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

The Accounts page (default, account-menu, renamed-accounts) separates its account cards from the page in both themes, with dark cards a step lighter than the canvas and white cards on grey in light; the long "No current reading…" sentence is brighter than the labels. The row menu in account-menu is a raised surface with icons and a red Remove at the bottom, set apart by a rule, though it covers the card it was opened from. The dialogs read well: remove-copy offers two radio cards with the chosen one tinted violet, remove-in-place and remove-refused state plainly what happens, and rename-duplicate puts the clash in red text above a solid violet Save; Remove stays a quiet red outline, which keeps the destructive step from shouting. renamed-rail and renamed-usage carry the new name ("Side projects", "Max (personal)") through the rail, the legend and the chart without layout changes. After the design fixes the dark accent is lighter on the logo mark, the selected radio in remove-copy, the four Usage sparklines in renamed-usage and the rail's New session outline; the top bar stays one row and nothing else moved. The second pass changes only the rail: its Open now row reads "ai-j… · 3 h ago" with the time whole (in the dialog captures only the blurred rail behind the dialog moved). Two things are still off: the monogram for "Max (personal)" is "M(" in renamed-accounts, and the default, account-menu and renamed-accounts captures open scrolled with the first card's top cut under the header.

## Weak

- renamed-accounts-1280x800 (both themes): the profile monogram for "Max (personal)" is "M(", a bracket taken as a letter.
- default-1280x800, account-menu-1280x800, renamed-accounts-1280x800: the page is captured scrolled, so the top card's header is cut under the app header (only "m…@example.com" shows).
- account-menu-1280x800: the menu covers its own card's row, so it is not obvious which account it belongs to beyond its small "acme-max" header.

## 0.4.2 (2026-11-12): the fixture renamed

Only the captures that showed the old fixture folder name were re-shot: the copy, its menu header and its row now read "acme-max". Nothing else on these screens moved; the critique above stands.

## 0.5.1

Re-captured against 0.5.1: the remove, rename and refused dialogs are tonal panels with soft shadows, the chosen Trash radio row has the F53 fill, and Remove is red words on a faint red tone. Then F86 (67149141a): remove-refused-* names all three open sessions ("Set up the billing webhooks, Fix the flaky login test and Refactor the read model"), so the count matches the names (past three it says "and N more", which opens the rest in place); rename-duplicate-* is the red ✕ mark beside words in ink.

Nothing broken (checked both themes).

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed (since its 0.5.1 stamp, both 0.5.5 rounds).** Remove refused is in the dialog style: an icon title with "Its folder is in AI Juggler's data" and an amber note "3 sessions are running: Set up the billing webhooks, Fix the flaky login test and Refactor the read model. Stop them first, then remove the app." (J37, was "has 3 sessions open"). Remove copy offers Keep the folder or Move to the Trash as choice cards, then Forgets / Its folder / Original / History rows, and a button that says what happens ("Remove acme-max, folder to Trash"). Accounts' rows say "1 session now" and "No sessions" (were "1 open now", "Nothing open"); the rail's Needs you rows drop their leading colour dot. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Scores stand: each change follows the design system's dialog and wording rules.

## 0.5.7 round (2026-12-06)

Re-captured on release/0.5.7 after D-178 (consistent options), D-179 (moves gated on formats) and D-176 (no "started by AI Juggler" words). Every changed capture was diffed against its HEAD image (a pixel diff, the changed box per capture); Opus opened old and new side by side for the most-changed ones.

**What changed.** The account's ⋯ menu lists "Sign in again…" after Start a session (D-178: Sign in always in place, "Sign in again…" while signed in).

Scores stand unless a table below says otherwise: the change follows the design system's patterns and opens no new weakness.
