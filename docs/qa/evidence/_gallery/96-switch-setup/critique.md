<!-- captures: a35296ba4c1f -->
# 96-switch-setup: what the other account is missing before you switch, and how to set it up

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

These are close crops of the switch's set-up section: can-set-up lists release-notes (ticked, set up as it is) and github (needs your GITHUB_TOKEN) with numbered Terminal steps, a command block and Copy / Check again; turn-on adds computer-use with Show me how, Open claude.ai settings and its own steps; unused says Personal already has everything, with the extra items folded under one disclosure; nothing-missing is now re-rendered as the "Ready to switch to Personal" summary: a "Continues exactly · Beta · Not proven yet" chip on one line, three bullets (the whole conversation carried over, the original stays, nothing needs you), then an open Details with "Goes along" chips (The whole conversation, Project rules, Your uncommitted changes, Subagents' work) and "Recreated on Personal" (The task list). The words are good: each item says what it is, why it is listed ("Used here") and what you do, and the secret is never copied. The command block is a lighter surface that stands off the darker page and a grey well on white in light; in dark the ticked release-notes checkbox shows the lighter accent. The design fix landed where it mattered most: turn-on's "Switch now" is now the solid violet primary in both themes, beside a quiet Cancel. After the second pass the command block wraps at spaces, so "--scope user", "user github" and "command" are no longer split mid-word; it still breaks at hyphens, though: "github --" / "scope user" and "server-" / "github"]", so the flag and the package name still look split even though Copy pastes the command whole (the "-y" stays whole). turn-on's dialog is still wider than the frame: its × sits on the right edge, the computer-use steps box and Switch now are cut at it, and it now opens scrolled one line further, to "Tick it to set github up…", with its heading, the first items and the "…never copies a secret." line above the fold. nothing-missing says "Personal has everything this account has set up" in its bullets and again as "Personal already has 3 of the 3 things this account has set up" at the bottom, and its text runs flush to the frame's left edge.

## Weak

- can-set-up-dark, can-set-up-light, turn-on-dark, turn-on-light: the command block still breaks at hyphens ("github --" / "scope user", "server-" / "github"); mid-word breaks are fixed.
- turn-on-dark, turn-on-light: the dialog overflows the frame on the right (×, the computer-use steps box and Switch now cut at the edge) and opens scrolled past its heading, release-notes and github's first lines, to "Tick it to set github up…".
- nothing-missing-dark, nothing-missing-light: the content has no left margin (text flush to the frame's edge); "Personal has everything…" is said twice, in the bullets and in the last line.

## 0.3.5

The maintainer's report: the last step said "Continue here in AI Juggler", there was no choice between the Claude app and a terminal, and the wizard showed so much that it overwhelmed. Re-shot: can-set-up, turn-on, unused, nothing-missing; new: where-target-step, where-carried-step, where-desktop, where-carry-open, where-no-desktop, where-done-desktop, where-narrow (both themes).

- **where-desktop:** under "Ready to switch to Personal" and the fidelity badge, "Continue in" offers two cards side by side. **Desktop** has the app's mark, "Claude app · Personal" and a green "Same as the original" tag (the source ran in the Claude app), selected. **CLI** has a terminal mark and "Claude Code in a terminal". Under them, one quiet line: "AI Juggler starts it as it switches." Then one chip, "5 go along · 1 to set up" (warning tint, since one item waits on a decision), and one line: "The original stays open in Claude, untouched. It continues in Claude app · Personal." "Before you switch" keeps only the decision: copy Work Max's notes, one line, with "What does this mean?" closed. Details is closed. The button reads "Switch to Desktop".
- **where-carry-open:** the chip opened. "Goes along" chips are green with an icon each (speech bubble, document, branch, layers), "Recreated on Personal" is accent with a list icon, and "Not on Personal yet" is amber with a pencil.
- **where-no-desktop:** Desktop stays visible but greyed, with why: "No desktop app profile on Personal yet. Open a session on it in the app once, and Desktop is offered here." CLI is selected and the button reads "Switch to CLI".
- **where-done-desktop:** "Switched to Personal", a chip "Opened in Claude app · Personal", "The original stays open in Claude, untouched." and one button, "Open its page".
- **where-narrow:** the cards stack, the chip and lines wrap, and the footer stays put.
- **where-target-step / where-carried-step:** the step pills are tinted (done green with a check, current accent), and the Target step ends with "Nothing changes until the last step, where you pick Desktop or CLI and switch."
- **can-set-up / turn-on / unused:** each set-up row is one line: its name, kind, a coloured verdict tag ("Can copy", "Needs a step from you", "You turn it on") and "Used here". Where it came from, and the token steps, wait behind "What does this mean?" and "Show me how".

### Weak (0.3.5)

- The fidelity badge says "Continues exactly" and "Not proven yet" side by side, which can read as a contradiction. It is the register's honest pair, so it stays until the pair is validated.
- In the preview the Desktop card's mark is a generic app tile. The real app reads the Claude app's own icon at run time.

## 0.5.1 design critique (2026-11-24, Opus, VALIDATION §5, batch B2)

Re-captured after F53 (only where-narrow changed, at its top bar); every state opened as a dark|light pair. where-desktop is the Confirm step: Continue in as two cards (Desktop · Same as the original, chosen; CLI), "AI Juggler starts it as it switches.", What happens as four fact rows (Copies with "Continues exactly · Beta", Carries opening to "4 go along · 1 recreated · 1 to set up", Original, Disk space), then "Set up first". can-set-up, turn-on and unused are the set-up rows with a verdict tag each ("Can copy", "Needs a step from you", "You turn it on"), their how behind Show me how.

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 5 | What the other App lacks and how to set it up, before switching. |
| 2 | Prominence | 4 | Set up first comes after What happens; at 1280 it starts at the fold. |
| 3 | Default | 5 | What can be copied is ticked; Desktop chosen when the original ran there. |
| 4 | Mode | 5 | Rich. |
| 5 | Mock-up | 4 | As the kit. |
| 6 | Areas | 4 | |
| 7 | Colour | 4 | Verdict tags by status; "Needs a step from you" amber where the user must act. |
| 8 | Type | 5 | |
| 9 | Actions | 4 | "Switch to Desktop" names the kind, not the destination (design.md, item 4). |
| 10 | Serious | 5 | A secret is never copied, said in place. |
| 11 | Doors | 4 | Open claude.ai settings; Open its page after. |
| 12 | Words | 4 | "The original stays open in Claude" where the App is "Claude app · Work". |
| 13 | States | 4 | Nothing missing, can set up, turn on, unused, no desktop, done, narrow. |
| 14 | Consistency | 5 | |
| 15 | Accessibility | 4 | Not re-walked by hand. |
| 16 | Hand walk | 4 | Preview. |
| 17 | System prompts | 5 | None. |
| 18 | Usability | 4 | F69 (2af83d538): "Opened in Claude app · Personal" only when the app shows it open, by Move's check; where-done-sent: "Sent to Claude app · Personal", "AI Juggler couldn't see it open there yet" and Open in Claude app · Personal. |

Lowest: 3 (line 18), logged as F69.

**Fixed after the critique (F69), re-captured:** where-done-desktop is unchanged (the preview's app shows it open); the new where-done-sent (both themes) is the same done step when the app took the copy but didn't show it open: Where "Sent to Claude app · Personal" in the plain tone (no green tick), the sentence, and Open in Claude app · Personal as a secondary. Lowest now: 4.

**0.5.5: a retired capture removed.** where-no-desktop-* (both themes) is gone. AJ-E213 (e4fa73d8f) replaced the confirm step's Desktop and CLI cards with one read-only line, and the row you pick decides where the session continues, so there is no greyed Desktop card left to show. AJ-E2801's manifest cites it at its commit, and git history keeps it.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The Desktop/CLI choice is gone: "Continues in Claude app · Personal · AI Juggler starts it as it switches" is one line; a "Set up first · What Work Max doesn't have yet" section follows What happens.

**Weak.** where-narrow: the title reads "Switch to Work Max" / "Ready to switch to Work Max" while the target chip and Continues in say Claude app · Personal and the button says "Switch to Desktop": three names for one move (J36's mismatch in another form, open).

| # | Line | Score | Note |
|---|---|---|---|
| 12 | Words | 3 | Was 4: title, target and button disagree on what you switch to (J36). |

The other lines are as the sections above scored them.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** where-narrow names one target throughout: the title, the target chip, "Continues in Claude app · Work Max", the Original line and the button "Switch to Work Max" (J36). The other captures moved by a word or a few pixels.

**Held back.** where-desktop-dark and -light aren't in this commit: their "Set up first" block may name the other app where it means the target, and waits for a check. The stamp covers this commit's captures with those two at their last version, so the family goes stale again when they land.

| # | Line | Score | Note |
|---|---|---|---|
| 12 | Words | 4 | Back to 4: where-narrow's title, chip and button agree (J36); where-desktop is held for its Set up first wording. |

The other lines are as the sections above scored them.

## 0.5.7 round (2026-12-06)

Re-captured on release/0.5.7 after D-178 (consistent options), D-179 (moves gated on formats) and D-176 (no "started by AI Juggler" words). Every changed capture was diffed against its HEAD image (a pixel diff, the changed box per capture); Opus opened old and new side by side for the most-changed ones.

**What changed.**
- The confirm screens show How it continues (Move and Copy) and the stop choice greyed at rest, so they scroll further down to the same content.
- nothing-missing is captured as the dialog, scrolled to Details. The body grew past the dialog's scroll area, and an element capture showed the backdrop.

Scores stand unless a table below says otherwise: the change follows the design system's patterns and opens no new weakness.
