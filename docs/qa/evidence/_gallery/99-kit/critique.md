<!-- captures: 2c33cb98d1d4 -->
# 99-kit: the making and editing kit

Design critique (D-57, AJ-E2814) for the kit page (`/?kit`, a design preview only, AJ-E3618 under D-126), against `docs/design/DESIGN-SYSTEM.md` and the d126 kit mock-ups. The captures come from `ui/tests/visual/kit-gallery.spec.ts`: the whole page at 1440×900 and 1024×680, both themes. The spec checks axe (no critical or serious), exactly one primary action, nine kit pieces and each kit mark (RadioCard, ToggleRow, CheckRow, section, summary, CarryList, the preview and its folded strip, step marks, the flow head, Recommended).

This family gets a critique, not a line in `scripts/critique.allow`: the allow list only shrinks (it holds two retired families), and the kit is a screen people's eyes check like any other, since every making and editing surface copies it.

## 0.5.5 round (2026-12-04)

First critique, written from the captures of 0.5.5's baseline round on HEAD 2dc2fab4d; Opus opened all four.

**What the page shows.** "Making and editing kit" over one line on what it shares with the calm screens. Then nine cards on the page's tone: Type and section (a step label, a title, its sentence, a section with a ToggleRow); Buttons, segmented and tags (one filled "Create and sign in", a secondary, a plain Cancel, the Diagram · List segmented, tags and state words); ToolLogo at its three sizes, read at run time; CheckRow and ToggleRow; RadioCard (Claude Code chosen and Recommended, Codex, Kimi Code unusable with its reason); Fields (a date and a time range); Alert at its three levels (Info, Needs you, Broken, each with its mark, the two that act with a button); Step marks, What happens and CarryList (Copied / Never copied); Live preview, with its folded strip and the rule for when it folds. At 1440 the cards sit three across; at 1024 they stack in one column.

**Good.**
- One filled button on the page, as the spec checks; the accent otherwise only marks chosen, on, Recommended and progress.
- The chosen RadioCard has three cues (the fill, the outline and the check), never colour alone.
- Every Alert level has its mark and a word ("Info.", "Needs you.", "Broken.") ahead of its sentence; amber only where you must act.
- The words in the samples are the app's own, so the kit also shows the voice.

**Weak.**
- The section labels are component names (TOOLLOGO, CHECKROW AND TOGGLEROW, RADIOCARD, CARRYLIST). That's fine for a builders' page, but they're the only place the app's type shows code names.
- In ToolLogo, two different marks are both labelled "Desktop app", so the row doesn't say which tool each one is.
- At 1440 the grid leaves the space right of Live preview empty: the last row holds one card.
- The Alert levels carry a coloured left edge. That's the kit's one deliberate line, but it's a line where PAT-SURF otherwise asks for tone.

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 5 | One page that shows each making and editing piece as the screens use it. |
| 2 | Prominence | 4 | One primary; the cards are equal, as a catalogue should be. |
| 3 | Default | 4 | Chosen and on states shown beside their off states. |
| 4 | Mode | 5 | Rich mode's dials throughout (D-126). |
| 5 | Mock-up | 4 | The d126 kit mock's pieces; the grid's order is the page's own. |
| 6 | Areas | 4 | Cards by tone, not outlines; the empty corner at 1440. |
| 7 | Colour | 4 | The accent for choice, progress and preview; status hues for the alerts; the alerts' edge lines. |
| 8 | Type | 4 | The type roles in Type and section; the labels in small capitals. |
| 9 | Actions | 4 | Buttons say what they do ("Create and sign in", "Restart it"). |
| 10 | Serious | n/a | Nothing on the page changes anything. |
| 11 | Doors | n/a | A preview page with no way out to the app, by design. |
| 12 | Words | 4 | Samples in the app's voice; the labels are component names; the two "Desktop app" labels. |
| 13 | States | 4 | On, off, chosen, unusable with its reason, three alert levels, the folded preview. |
| 14 | Consistency | 5 | It is the source the screens copy. |
| 15 | Accessibility | 4 | axe clean in the spec; the chosen card has three cues; not walked by keyboard. |
| 16 | Hand walk | 3 | Not walked by hand; a builders' page. |
| 17 | System prompts | n/a | None. |
| 18 | Usability | 4 | A builder finds each piece by its name and sees its states side by side. |
| 19 | Rich-mode colour | 4 | Icons on rows and choices, the accent's soft step for on and chosen, a fill for the chosen card. |
