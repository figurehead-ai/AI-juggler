<!-- captures: cb1dd7eeae50 -->
# 99-conversation-feed: a Claude session's conversation, followed live

Design critique (D-57, AJ-E2814) for 0.3.5 (ADR-0024), against the Claude app's Code tab (`docs/research/native-conversation-display.md` §1) and the reference screens of 92-session-pages. The captures are the Conversation card alone, at 1280×800, both themes.

## What each capture shows

- **stretches**: a Claude turn drawn as the Claude app draws it: the narration line, then each run of work as one line ("Ran the checkout test 40 times", "Read 2 files, searched code", opened onto its three steps), the texts in full between them. No "Worked for" row.
- **running**: opened at the bottom; the person's mid-turn message as their bubble, then the turn still working with its current run in the "-ing" form ("Running the unit tests") and a pulsing dot.
- **new-messages**: the reader scrolled to the top while the reply arrived: the view did not move, and a "New messages ↓" pill sits over the bottom of the list.
- **banner**: the latest changes couldn't be read: one line under the header says so; the turns stay, and the newest is still in view.

## Checklist

| Check | Finding |
|---|---|
| Grid | Turns on the card's 760 px reading column; fold lines indented with the agent's text under its name. |
| Hierarchy | Words in ink at body size; fold lines muted at meta size, so the text reads first, as in the Claude app. |
| Spacing | 12 px between a turn's parts, 24 px between turns, unchanged from 0.3.4. |
| Icons | The fold's chevron is the one the 0.3.4 work row used; the pill's arrow is a plain down arrow. |
| Shared controls | Fold lines are buttons (focus ring, `aria-expanded`); the pill is a button; no system controls. |
| Disabled reasons | "Show earlier messages" is disabled only while a page loads or the follow restarts. |
| Plain words | "New messages", "Couldn't read the latest changes. Trying again.", "Running the unit tests". |
| Type sizes | Text 14 px, fold lines and banner 13 px. |
| Both themes | Checked dark and light; the running dot is the live colour in both. |
| 1280×800 and 1024×700 | 1280×800 only: the card is the same column at 1024 (92-session-pages covers the page at both). |

## Good

- A Claude turn reads like the app: the words, with the work between them one quiet line each.
- New words never move a reader who scrolled up; the pill is the only change on screen.
- A problem reading is a line over the turns, not an empty card.

## Weak

- The pill covers a line of text while it shows (it floats over the list, as the apps' own do).
- The banner is neutral grey; "Trying again" problems and "it ended" notes look the same.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The conversation card is unchanged; its status says not saved instead of nothing kept.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The conversation opens on its last turns (J20: older ones load above); a find icon sits in its header; "Claude is working" is a quiet line with its dot; under it, for a Claude app session, the reply area: "AI Juggler can't send to Claude app yet, so answer it there." with Go to Claude app · Continue here… · What does this mean?

**Weak.**
- The reply area takes about a third of the conversation box for one line and three links (J32, open).

| # | Line | Score | Note |
|---|---|---|---|
| 6 | Areas | 3 | The turns lose a third of the box to the reply area (J32). |
| 12 | Words | 4 | Says why it can't send and where to answer. |
| 13 | States | 4 | Working, windowed and ended states each say themselves. |

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** Under the conversation, the reply area is one compact row: the sentence, then Go to it or Continue here… beside it, and What does this mean? under it (J32). The conversation keeps its room. For a Claude app session the button reads Go to it (was Go to Claude app), and the hint line above the reply area is gone.

**Held back.** banner-dark and -light aren't in this commit: their spec fails (the newest turn sits 36 px short of the bottom with the banner shown) and waits for a decision. The stamp covers this commit's captures with those two at their last version.

| # | Line | Score | Note |
|---|---|---|---|
| 6 | Areas | 4 | Was 3: the turns keep their room; the reply area is one row (J32 fixed). |

The other lines are as the sections above scored them.

## The reply area without "Continue here…" (2026-12-24)

The maintainer on Nightly 0.5.15: beside Go to it, "Continue here…" read as a way to answer, and it switched accounts, which the page's own Switch account… already does. It is gone from under the conversation. What is left is one sentence and, where the session is open, Go to it. Every re-captured picture was compared with its last one, the change outlined, and opened by eye in every theme it has: Go to it stands alone at the right of its sentence, nothing moved over anything else, and no picture says "Continue here…" any more.

Scores stand.

The two banner pictures held back earlier are in this commit: their spec passes again, and the newest turn is in view under the banner.
