<!-- captures: 9af4efb480b8 -->
# 99-typed-conversation: a session's conversation, typed block by block

Design critique (D-57, Opus, 2026-12-04, the 0.5.5 baseline round) of AJ-E3401–E3405: the conversation drawn from its typed blocks (pictures, the plan, a subagent's card, code with its colours, links, the turn's cost), the run opened onto an output, a diff and its thinking, find (⌘F), the composer, the reply area's choice for a Claude app session, the quick-reply sheet from Needs you, the picture viewer and a link's confirmation. Scored against `docs/design/DESIGN-SYSTEM.md` (COL-12's reading surface, the dialog order, PAT-SURF), the reading-surfaces mock (`AIJuggler-design-refs/feed-x-reports-055/6-reading-surfaces`) and 99-conversation-feed. Captured by `ui/tests/visual/typed-conversation-gallery.spec.ts` in both themes, the card alone at 1280 and 1024 for the rest frames, at 1280 for the others; axe has 0 critical or serious findings on each. These images are for review pages and are not committed, so the stamp is over no tracked capture (`none`).

All 28 images were opened, dark and light.

## What each capture shows

- **rest-{theme}-{1280,1024}**: the top of the conversation: "The start of the conversation", the person's message as a bubble, then their picture at its held height. Under it, the reply area for a Claude app session (see reply-held).
- **rest-end-{theme}-{1280,1024}**: the end: the code block ("ts", Copy, colours), then "The rounding rule is in the payments guide, and a reference chart: Image: rounding chart on cdn.example.com" (a link and a picture's link in words). At 1024 the code wraps one line sooner.
- **opened-{theme}**: the turn's run opened. The diff has its red and green lines, then the steps "updated the task list", "ran a subagent" and "took a screenshot", then "Hide thinking" and the thought in italics.
- **find-{theme} / find-older-{theme}**: the find bar under the header: "rounding", "1 of 3" then "2 of 3", up and down arrows, Done. The current match is amber and the others carry the accent tint.
- **composer-{theme} / composer-slash-{theme}**: a session AI Juggler can answer. The header reads "Runs through Claude Code without a terminal (Beta) · Idle", with Open in terminal. The composer holds "Is the rounding right now?" over "Sends as your message". Then a picture chip with its ×, "/re", and the `/` list (/release Cut a release, /review Review the open diff) opened above the composer.
- **reply-held-{theme} / reply-held-explain-{theme}**: "AI Juggler can't send to Claude app yet, so answer it there.", Go to Claude app · Continue here…, and "What does this mean?" opened onto three plain bullets and "Learn more in the guide".
- **quick-reply-{theme}**: over Home, blurred: the sheet "Draft the migration plan · Claude Code CLI · Personal", its composer focused with "Yes, go ahead with the migration." and "Typed into its terminal as your message", then Close · Open its page.
- **viewer-{theme}**: "Picture 1440 × 900", 100 %, Copy, Save…, Close, the picture whole.
- **open-link-{theme}** (the whole page): "Open this link in your browser?" "It came from the agent's words. Check where it goes before you open it." It shows the address in full and Cancel · Open link.

## Checklist

| Check | Finding |
|---|---|
| Grid | The conversation keeps one reading column inside the card: the person's bubbles sit to the right and the agent's words to the left. Code, the diff and the subagent card are insets on the column's edges. The reply area and the composer span the card's width under it. |
| Hierarchy | The agent's words are in ink at body size. Step lines and hints are smaller and muted. The header's "Conversation · Live" leads, with "From its transcript · not saved" quieter to the right. |
| Spacing | Turns and blocks keep an even rhythm. The reply area's hint line and its box sit 24 px apart, which separates the hint from the buttons it explains (Weak). |
| Icons | Find's magnifier; the composer's + and its round send arrow; Go to Claude app's open-out mark; Continue here…'s switch mark; the disclosure chevron. |
| Shared controls | The dialogs use the shared sheet: Cancel then the primary at the trailing edge, as DESIGN-SYSTEM's dialog order says. The find field uses the shared input with its clear ×. The `/` list uses the picker popover. |
| Disabled reasons | None shown here. Send is live with text and the held session explains itself instead of a greyed composer. |
| Plain words | "AI Juggler can't send to Claude app yet, so answer it there.", "Typed into its terminal as your message", "It came from the agent's words. Check where it goes before you open it.", "1 of 3". The open steps keep the tool's own lowercase words ("updated the task list"). |
| Type sizes | Body 14 px, steps and hints 13 px, code 13 px mono; no text under 12 px. |
| Both themes | Checked. The card is the reading surface (`.reading` on LastMessages, COL-12), plain white in light. Code colours, the diff's red and green, and both find highlights read in both themes. In light the current match is a brown-amber block, which is still clearly the current one. |
| 1280 and 1024 | The rest frames are captured at both widths: the column narrows and the code wraps one line sooner. Everything else is captured at 1280. |

## Good

- The conversation reads like the tool's own: the words come first, and code, a diff, a picture or a subagent each draws as its kind, not as raw text.
- Find behaves like a browser's: the count, next and previous, the current match set apart from the rest, and Done.
- A session AI Juggler can't send to says so and why, in one line, with the two ways forward as buttons. The explanation is one click away and has an example ("you paste with ⌘V").
- A link from the agent's words never opens silently: the confirmation shows the whole address in mono, in macOS's button order.
- The quick-reply sheet says what Send does ("Typed into its terminal as your message") and offers the page as the second way.
- The picture viewer gives the size and zoom, and offers Copy and Save… next to Close.

## Weak

- **The reply area takes the conversation's room.** At 1280×800 the held choice (the hint line, then the box with "What does this mean?") is about 200 of the card's 490 px, so about 240 px of the conversation shows (rest, rest-end, find, opened). The hint "Go to it brings Claude · Work to the front; if another session is showing there, pick this one in its sidebar." sits above the box, apart from the "Go to Claude app" it explains. The page header's "Go to it" and the box's "Go to Claude app" are two names for one action.
- **The open steps are in mono and lowercase** ("updated the task list", "ran a subagent", "took a screenshot", TurnWork's `font-mono`). The fold lines in 99-conversation-feed and the reading-surfaces mock ("Ran 1 command") are sentence case in the body face. "Hide thinking" is a bare line with no chevron, unlike the other folds.
- **The rest frames miss the middle.** The plan card ("Plan · 1 of 3 done"), the subagent card and the turn's cost are asserted by the spec but sit in no rest frame; only the composer frames show the subagent card. A middle frame would put them in front of a reviewer.
- Code wraps at the card's width in the middle of an expression ("round(item.price *" / "item.qty)"). This keeps the column free of a sideways scroll, but long lines read broken.
- composer-slash: the `/` list opens over the code block and cuts a code line in half behind it (a popover's normal overlap, but on code it reads like a rendering fault).
- open-link (the page behind the dialog): "Apps that can take it over" shows the account as "P…@EXAMPLE.COM" in letter-spaced capitals (an email styled as a section label), and its "Not measured" chip repeats the line "Not measured yet" under it. "from the apps' own session files and the end of its transcript" floats loose under the cards. These belong to the session page (92-session-pages), not this family; they are listed so they're not lost.

## Scores

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 5 | Read what the agent did and said, find a word, answer it, or learn why it can't be answered here. |
| 2 | Prominence | 3 | The held reply area takes about 40 % of the card at 1280×800, so less of the conversation shows. |
| 3 | Default | 5 | Opens at the newest; steps and thinking folded; find closed. |
| 4 | Mode | 4 | Calm reading surface; the composer's focus ring is the one bright edge, and only while typing. |
| 5 | Mock-up | 4 | The reading-surfaces mock's conversation page: the surface and the levels match; the mock's fold lines are sentence case, the open steps here are mono. |
| 6 | Areas | 4 | Header, find, conversation, reply area; the reply area's hint and its box read as two areas. |
| 7 | Colour | 4 | Accent only on links, the send button, the focused field and the find tint; amber for the current match; red and green only in the diff. |
| 8 | Type | 4 | Body, meta and mono kept apart; the open steps' mono is the one departure (above). |
| 9 | Actions | 4 | Copy on code, Copy and Save… on a picture, Go to and Continue here… where the session can't be answered, Open its page from the sheet. |
| 10 | Serious | 5 | Opening an agent's link asks first and shows where it goes. |
| 11 | Doors | 4 | "See in Subagents", the guide link, Open its page, Open in terminal. |
| 12 | Words | 4 | Plain throughout. The open steps keep the tool's lowercase words. "Go to it" and "Go to Claude app" name one action two ways. |
| 13 | States | 4 | Rest, opened, finding, composing, held, held explained, sheet, viewer and confirmation are covered. Not captured: a picture that failed to load, and find with no match. |
| 14 | Consistency | 4 | The shared sheet, input and picker are used. The step lines differ from 99-conversation-feed's fold lines. |
| 15 | Accessibility | 4 | axe clean on all 28. Find opens with ⌘F and moves with Enter. The sheet focuses its composer and closes with Escape (the spec). |
| 16 | Hand walk | 4 | Driven by the spec in a built app with fixture data; not walked by hand in Dev in this round. |
| 17 | System prompts | 5 | None; a link opens only after AI Juggler's own confirmation. |
| 18 | Usability | 4 | AJ-E3404's answer to "why can't I type here?" is right where the composer would be; it costs reading room (line 2). |
| 19 | Rich-mode colour | 4 | Not a create, edit or settings surface. The composer is the one making control here; it has its accent focus ring and violet send, and the chips sit on the reading inset. |

Lowest: 3 (line 2: the held reply area's share of the card). Proposed fix, not made in this round: fold the hint line into the box, under its buttons, and keep "What does this mean?" there, which gives back about 50 px. Name the header's action and the box's action the same way.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** These 28 captures are committed now, in this round, so the stamp covers them (it was `none` while they lived only on review pages). They are the same images the Scores section above was written from today: rest and rest-end at 1024 and 1280, composer, composer-slash, find, find-older, open-link, opened, quick-reply, reply-held and reply-held-explain, viewer, both themes.

Scores stand. The held reply area is the J32 item noted above.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** Under the conversation, the reply area is one compact row: the sentence, then Go to it or Continue here… beside it, and What does this mean? under it (J32). The conversation keeps its room. The button reads Go to it (was Go to Claude app); the hint line above the reply area is gone, so the held reply and its explanation take less room (reply-held-explain changed size). viewer is unchanged.

Scores stand (the held reply area the Scores section called J32 is fixed).

## The reply area without "Continue here…" (2026-12-24)

The maintainer on Nightly 0.5.15: beside Go to it, "Continue here…" read as a way to answer, and it switched accounts, which the page's own Switch account… already does. It is gone from under the conversation. What is left is one sentence and, where the session is open, Go to it. Every re-captured picture was compared with its last one, the change outlined, and opened by eye in every theme it has: Go to it stands alone at the right of its sentence, nothing moved over anything else, and no picture says "Continue here…" any more.

Scores stand.
