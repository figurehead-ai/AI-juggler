<!-- captures: 3c14bf2ec847 -->
<!-- captures: pending -->
# 99-bot-place-links: places in Bot's answers as links

Design critique (D-57, Opus, 2026-12-14) of AJ-E3872 requirement 4: a teaching answer whose named places are links in its own words, a guide section (“Accounts and apps” › Add an app) and a Settings path (Settings › Accounts › Usage readings). Against Bot's panel in the bot gallery and the feed's inline record links. Captured by `ui/tests/visual/bot-gallery.spec.ts` (state `teach`), both themes at 1280×860; axe 0 critical or serious.

## Checklist

| Check | Finding |
|---|---|
| Grid | The answer's paragraph as before; nothing added around it. |
| Hierarchy | Links in the accent's high step with a soft underline, inside ink body text. |
| Spacing | Unchanged; a link that doesn't fit its line moves whole to the next (as the feed's record links). |
| Icons | None. |
| Shared controls | Inline buttons like the feed's record links and the setup card's guide link. |
| Plain words | The model's own words; a hint says where each link opens (Settings, or the guide in your browser). |
| Type sizes | Body size; the link medium weight. |
| Both themes | Checked by eye; accent-hi AA on the panel in both. |
| 1280 | The Settings path wraps as one piece onto its own line. |

## Good

- The place an answer names is one click away, without changing a word of the answer.
- Nothing unknown is linked, so a click never lands nowhere.

## Weak

- A long path moves whole to the next line, leaving a short line above. Kept: the feed's links do the same, and splitting a link mid-path reads worse.

## Scores

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 5 | Get from Bot's answer to the place it names. |
| 2 | Prominence | 4 | Links only where a place is named. |
| 3 | Default | 5 | Always on; no setting. |
| 4 | Mode | 5 | Calm. |
| 5 | Mock-up | 4 | Bot's answer as drawn; the links as the feed's. |
| 6 | Areas | 5 | Inside the answer. |
| 7 | Colour | 4 | Accent-hi for links only. |
| 8 | Type | 5 | Body size. |
| 9 | Actions | 5 | Each link opens its place. |
| 10 | Serious | n/a | Nothing destructive. |
| 11 | Doors | 5 | Settings at its section; the guide's page at its section. |
| 12 | Words | 5 | The model's own. |
| 13 | States | 4 | Guide and Settings links; plain words for unknown places held by unit tests. |
| 14 | Consistency | 5 | The app's inline link look. |
| 15 | Accessibility | 4 | Buttons named by their words, with a hint where they open. |
| 16 | Hand walk | 4 | Driven by the spec on fixture data. |
| 17 | System prompts | 5 | None. |
| 18 | Usability | 4 | PAT-USE in `BotPlaceText.tsx` and AJ-E3872's (6). |

Lowest: 4.
