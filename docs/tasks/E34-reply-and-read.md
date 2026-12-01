# E34 — Reply and read in AI Juggler: a richer conversation, and an honest reply area

> Source: the maintainer, 2026-11-03, on the research
> ([`docs/research/reply-and-read.md`](../research/reply-and-read.md)),
> verbatim: "Plugin route is not worth it. We should have explanation that
> desktop apps have this limitation , and if they wanted to chat from
> within here they need to start sessions as CLI apps. Which we can offer
> that with our switch capabilities. But what we can and should do improve
> our chat content experience like we were proposing, so images, links and
> other content from chat is rendered even better. And right there where
> chat input is supposed to be we should have , a button like go to app
> and respond ...etc". Earlier the same day: "you can cache conversations,
> images everything locally … it really comes down to managing the cache
> and cleaning it up once it gets big". Planned for 0.5 (D-66).
>
> **The rule this epic builds.** A conversation in AI Juggler reads as the
> tool's own app shows it, or better: images, links, diffs, command output,
> plans and to-dos, thinking, tokens and cost, subagents. Where the chat
> input would be, a session says honestly how you can answer it: here
> (sessions AI Juggler runs, or runs in its own terminal), or in its app
> (a desktop app holds it: Go to app and respond), with Continue here as
> CLI (the switch) for chatting from AI Juggler from then on.
>
> **A standing rule (D-66).** Whenever a desktop app offers a sanctioned
> way to reply into its sessions (a documented protocol, an app-server,
> an MCP channel, an official URL scheme or SDK), AI Juggler supports it
> as that tool's reply route, and the reply area offers it instead of Go
> to app. Every tool's reply surfaces are checked again each release in
> `docs/research/capabilities/`; a new one becomes a task in the next
> release.
>
> **Order.** AJ-E3401 first (the typed feed every other task renders),
> then AJ-E3402 and AJ-E3403 beside each other, then AJ-E3404 and
> AJ-E3405. Each names its scenarios in [`docs/qa/0.4-validation-plan.md`](../qa/0.4-validation-plan.md)'s
> form and isn't done until they pass by hand.

### AJ-E3401 The typed conversation: images, links, diffs, output, plans, thinking, tokens, subagents | Status: IN-PROGRESS (2026-11-30: R1–R6 PASS on fixtures, `docs/qa/evidence/AJ-E3401/manifest.md`; the lab walk (R7) and the critique and persona glance (R8) are the release walk batch's, D-137) | Priority P0 | Effort L | Depends: —
**Goal**: The conversation shows what the transcripts already hold, drawn as the tool's app draws it.
**User story**: As someone reading a session in AI Juggler, I see the screenshot I pasted, the diff Claude made, the command's output and the plan, without opening the app.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, written before building; no E34 mock exists under the design refs, so the session page's calm grammar (AJ-E3611) and the tools' own apps are the reference; the walk batch re-checks it on screen):
(1) Someone reading a session's conversation on its page: catching up on what an agent did, or watching it work. They expect it to read as the tool's own app shows it: the screenshot they pasted shows as a picture, an edit opens onto its diff, a command onto what it printed, a plan is a checklist, thinking sits behind "Show thinking", and a turn says what it cost. The words are the apps' own: "Output", "Diff", "Show thinking", "Copy", "Open link", "Save…". Nothing is renamed and no tab is added.
(2) A newcomer sees, in their own bubble or under the run that took it, a picture at a fixed height (its space held before it loads, so nothing jumps); a click opens a viewer with Fit and 100 %, Copy, Save… and Close (Esc). A picture that is too big (over 20 MB) or not a picture format AI Juggler opens (PNG, JPEG, GIF, WebP) says so in one line instead; a picture on the web is a link, "Image on example.com", never fetched. A link in the agent's words is underlined; clicking it asks "Open this link in your browser?" with the whole address, Open link or Cancel. A code block has its language (or "Code") and Copy ("Copied" for a moment); its colours arrive once it scrolls into view. A run of work opens as before; a step that printed something or changed a file has "Output" or "Diff" beside it, which opens the head and tail of what it printed (with "Show all N lines") or the change in red and green lines; a plan shows as "Plan · 3 of 7 done" with its items ticked; the run's thinking is behind "Show thinking" when the tool kept it in words; a subagent shows as a small card with its kind, its task and its state, and "See in Subagents". An assistant turn's head says "1.6k tokens · $0.02" in muted words beside its time, the breakdown on hover. Images opened are kept in the local cache: Settings › Advanced › Local cache lists "Conversation images" with its size, and Clear cache empties it. Nothing to download, nothing to choose.
(3) Value: the session reads without opening its app: the pasted screenshot, what changed, what the command printed, the plan, what the turn cost. One place: the session page's conversation (and a driven session's panel, which now draws the same turns). Images never appear in rows, Home, the rail or notifications; the Subagents tab stays the full list, the card only points there; the Usage tab stays the session's totals.
(4) Unavailable or empty: with Last messages off, the conversation's own "Last messages are off" line, as today. A step whose tool recorded no output has no Output button (hidden, D-127). A picture no longer in its transcript (the file rewritten or gone) says "This picture is no longer in its transcript."; a detail that can't be read says "Couldn't read it just now." with Try again. With the local cache off, pictures still show and nothing is kept.
(5) System prompts: none of AI Juggler's own. Open link starts the default browser after the user's own confirmation; Save… opens the Mac's own save panel, and the file goes only where the user picks (a user-chosen file needs no folder permission). Nothing reads the network.
(6) Watch for: a step line now has small Output and Diff buttons, and a turn's head a muted cost; links, once inert words, now open (always after the confirmation, never on a single click); pictures appear where only words were; a code block's colours come in a moment after it scrolls into view (calm hues, no flash); the driven panel's list of "You / Agent / Ran" lines becomes the same turns the session page shows, with its live text under them.
**Requirements**:
1. The feed (ADR-0024, amended) SHALL carry typed blocks: image references (no pixels in the feed; size read from the header), call details by byte offset (output, diff, plan, web), plans and to-dos, thinking, tokens and cost per turn, subagent cards, for Claude Code transcripts and Codex rollouts.
2. Images SHALL load lazily from the transcript or the tool's file by offset, PNG, JPEG, GIF and WebP only (never SVG, never a remote URL), into a registered, clearable local cache (D-58; the 2026-11-03 ruling: cache freely, manage its size), with a lightbox (zoom, copy, save).
3. Links SHALL open after a confirmation showing the full address; a remote image is a link, never loaded.
4. Code blocks SHALL have Copy and a language label; highlighting loads lazily, for blocks in view.
5. Driven sessions SHALL read the same feed (one renderer).
6. A message whose line is long only because of inline image data SHALL show (0.4 keeps it; this task draws its image).
**UI/UX reasoning**: the default view matches the tool's own app; depth one click deeper (`native-conversation-display.md`).
**Performance budget**: opening a session with 20 screenshots paints in ≤ 150 ms with placeholders, each image ≤ 100 ms after it scrolls into view; a 10 000-line output's head and tail in ≤ 50 ms.
**Quality gates**: fixtures per tool version; image refs carry no pixels; details re-redacted (D-14); the cache registered and cleared by the user.
**Evidence/validation proof**: a lab walk on spare profiles with pasted images, edits and long outputs.
**Visual testing**: a conversation gallery, both themes, 1024 and 1280.
**Files to touch**: `crates/juggler-adapters/src/conversation_feed.rs`, `conversation_lines.rs`, `ui/src/pages/session/`.
**Research basis**: `docs/research/reply-and-read.md` §3.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch.

### AJ-E3402 Find in a conversation | Status: IN-PROGRESS (2026-11-30: R1 PASS on fixtures and the find bar's gallery, `docs/qa/evidence/AJ-E3402/manifest.md`; the walk on a long lab session (R2) and the critique and persona glance (R4) are the release walk batch's, D-137) | Priority P0 | Effort M | Depends: AJ-E3401
**Goal**: ⌘F in a conversation finds words in all of it, not just what's loaded.
**User story**: As someone looking for what was said yesterday, I search and jump to it.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, written before building; no E34 mock exists under the design refs, so the terminal's own find bar (AJ-E1506, `TerminalSearch`) is the pattern it reuses, and the session page's calm grammar (AJ-E3611) the surface; the walk batch re-checks it on screen):
(1) Someone reading a session's conversation (its page, or a driven session's panel) who wants something said earlier. They expect ⌘F to work as it does in the terminal beside it and in a browser: a small bar, type, Enter for the next match, Shift+Enter for the previous, Esc closes, "3 of 12". The words are the terminal bar's: "Find", ↑, ↓, "Done", "No matches".
(2) A newcomer presses ⌘F with the conversation on screen, or the Find button (a magnifier, "Find in the conversation (⌘F)") in the conversation's header. A bar opens at the top of the messages with the field focused. Typing finds the words anywhere in the conversation, newest first, not only in what is loaded: matches in the loaded messages are marked at once, and older ones are read from the transcript; going to one loads the earlier messages up to it ("Loading earlier messages…") and scrolls it into view, the current match in amber, the others in the accent's tint. A match inside a closed run of work or behind "Show thinking" opens that fold. While it still reads back, the count says "12 so far"; past what one search reads (256 MB of transcript) it offers "Search further back". The case is ignored. Nothing to set, nothing to download.
(3) Value: finding what was said yesterday without scrolling back or opening the tool's app. One place: the conversation card it searches. ⌘K stays the search across sessions (which session said it); ⌘F is where in this one. No new tab, no index of its own: it reads the tool's own transcript (the outside-conversation index when the user turned it on, for what lies past the first read).
(4) Unavailable or empty: with Last messages off, no transcript on this computer, or a transcript stored compressed, there is nothing to search, so there is no Find button and ⌘F leaves the page alone (hidden, D-127). Nothing found: "No matches". A transcript that can't be read just then: "Couldn't search just now." in the bar, which stays open. Keys taken out of the conversation (D-14) aren't found: what isn't shown can't be found.
(5) System prompts: none. It reads only the tool's own transcript file, read-only, as the conversation does.
(6) Watch for: ⌘F with focus in the terminal still finds in the terminal (focus decides; the conversation's bar only takes ⌘F when the terminal doesn't have it). Going to an old match loads earlier messages, so the list grows above. A fold opens by itself when a match is inside it. What only a step's Output or Diff holds isn't searched (it isn't on screen until opened); words are matched as written in the transcript, so `**bold**` is found by "bold".
**Requirements**:
1. ⌘F SHALL search the whole conversation (the outside-conversation index when on, else a bounded scan, newest first) and jump to each hit, paging older turns in.
**UI/UX reasoning**: instant and paged.
**Performance budget**: first hit ≤ 300 ms on a 50 MB transcript.
**Quality gates**: hits agree with the words on screen.
**Evidence/validation proof**: a walk on a long lab session.
**Visual testing**: the find bar, both themes.
**Files to touch**: `crates/juggler-app/src/features/conversations/`, `ui/src/pages/session/`.
**Research basis**: `docs/research/reply-and-read.md` §3.4.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch.

### AJ-E3403 One composer for the sessions AI Juggler can answer | Status: IN-PROGRESS (2026-11-30: R1–R3 PASS on fixtures and fakes, R5 the composer's gallery, `docs/qa/evidence/AJ-E3403/manifest.md`; the lab walks for each route (R4) and the critique and persona glance (R6) are the release walk batch's, D-137) | Priority P0 | Effort M | Depends: AJ-E3401
**Goal**: Where AI Juggler can send to a session, it has a real message box.
**User story**: As someone working in AI Juggler, I reply with several lines, a pasted screenshot, a slash command or an @file.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, written before building; the reference is the Bot panel's composer in the design refs (`chat-panel/full-*.png`: one box, a + for extras, a round send button) and the tools' own boxes; the walk batch re-checks it on screen):
(1) Someone working in AI Juggler who wants to answer a session it can send to: one it drives, one it runs in its own terminal, or an idle conversation nothing holds. They expect a message box like the tool's own app: several lines, a pasted screenshot, `/` for the tool's commands, `@` for a file. The words are the apps': "Message Claude…", "Send", and while it works "Add to what it's doing…".
(2) A newcomer sees, under the conversation, one box with a + (Add a picture) and a round Send. ⌘↩ sends; Return makes a new line (said in Send's tip, "Send (⌘↩)"). A picture pasted (⌘V), dropped or picked with + shows as a small chip with its thumbnail and ✕; a picture over 5 MB or not PNG, JPEG, GIF or WebP says so in one line instead. A `/` at the start of the box opens the tool's commands (Suggested: the ones used here, then All); an `@` opens the project's files (Suggested: the recently changed ones, then All); typing narrows either list, ↑ ↓ and Return pick, Esc closes. One muted line under the box says where it goes: "Sends as your message", "Typed into its terminal as your message", "Continues it here, then sends". A route that takes no pictures (typed into a terminal) greys the + and says why on hover. Nothing to set.
(3) Value: answering without switching windows, with what the tool's own box takes. One place: the reply area under the conversation (the driven panel's one-line box is replaced by it). The Needs you row and the notification get the quick reply in AJ-E3405, and sessions a desktop app holds get AJ-E3404's choice in this same spot; nothing here duplicates either.
(4) Unavailable or empty: a session a desktop app holds, one running in another terminal, or one that ended with no way to continue it has no composer (hidden, D-127; AJ-E3404 fills that spot). A terminal session that is asking a question or for a permission keeps the box but Send waits, greyed with "It's asking something: answer it in its terminal first" (the user clears it by answering). A tool that lists no commands has no `/` list; a session with no project folder has no `@` list (the characters are typed as text).
(5) System prompts: none of AI Juggler's own. A paste reads the clipboard only on the user's own ⌘V (the webview's paste, no permission prompt); a dropped or picked picture is read only once dropped or picked (a file the user chose needs no folder permission).
(6) Watch for: Return makes a new line where the tool's terminal sends; a message typed while it works is queued by the tool and sent after its turn (said in the line under the box); a terminal session's box waits while a question is open there; Continue here starts the conversation again in AI Juggler before it sends, so a new session appears in the sidebar.
**Requirements**:
1. Multi-line text (⌘↩ sends), pasted and dropped images, a `/` picker fed by the adapter and an `@` file picker (suggested, then all), steer while it works.
2. Routes, declared per adapter (no per-tool branches outside adapters): driven sessions (Codex app-server, Claude stream-json); AI Juggler's own terminal sessions, typed only when the exact state is idle or working, never while a question or permission is open, control characters stripped; Continue here for an idle session nothing holds.
3. Only a user's gesture in AI Juggler sends (the runtime guardrails test extended).
**UI/UX reasoning**: progressive disclosure: one box, its extras on demand.
**Performance budget**: the box answers a keystroke in ≤ 16 ms.
**Quality gates**: a fake TUI with a dialog open refuses the typed route.
**Evidence/validation proof**: lab walks for each route.
**Visual testing**: the composer, both themes.
**Files to touch**: `crates/juggler-adapter/src/runtime/`, `ui/src/pages/session/`.
**Research basis**: `docs/research/reply-and-read.md` §2, §3.5.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch; `ui/src/pages/session/ReplyArea.tsx` returns nothing when `replyCaps` has no route, and that spot is AJ-E3404's.

### AJ-E3404 Where the input would be: how this session can be answered | Status: IN-PROGRESS (2026-11-30: R1–R4 PASS on fixtures, R6 the captures, `docs/qa/evidence/AJ-E3404/manifest.md`; the lab walk with a Claude app session (R5) and the critique and persona glance (R7) are the release walk batch's, D-137) | Priority P0 | Effort S | Depends: AJ-E3403
**Goal**: A session always says how you can answer it, and gives the one click that does it.
**User story**: As someone reading a Claude app session in AI Juggler, I see why I can't reply here, and I can go to the app to answer or continue it here as a CLI session.
**Usability reasoning** (Opus, 2026-11-30, written before building; the reference is AJ-E3403's composer spot under the conversation and the side column's Switch account… (D-143); the walk batch re-checks it on screen):
(1) Someone reading a session AI Juggler can't send to: one a desktop app holds (the Claude app, the Codex app), one running in a terminal AI Juggler didn't start, or one that ended with no way on. Where the box would be, they expect to learn why there's none and get the one click that lets them answer.
(2) A newcomer sees, in the composer's spot, one muted line of why: the app's own line from its adapter's data ("The Claude app has no way for another app to answer its sessions, so open the session and answer it there."), "It runs in a terminal AI Juggler didn't start, so answer it there.", or "It ended, and its tool can't go on with it from here.". Under it, two buttons: **Go to Claude app** (the existing Go to, by the session's id; anything typed is copied first, said in one line) and **Continue here…** (the existing Switch account… list, CLI Apps first; once it runs there, AJ-E3403's composer is under its conversation). Then a "What does this mean?" disclosure: the consequence, an example and "Learn more in the guide". Nothing to set.
(3) Value: no dead end where the box would be; one spot for every session (composer or choice), and no second open or switch path: both buttons call what the header and the side column already call.
(4) Unavailable or empty: **Continue here…** only when a CLI App exists; **Go to** only while the app runs it or AI Juggler knows the app it's in (the page passes no Go to otherwise); a paired Mac's session shows nothing (its messages stay there). An adapter that declares a sanctioned route gets a `replyCaps` route and the composer instead, with no per-app branch.
(5) System prompts: none of AI Juggler's own. The copy writes the clipboard on the user's click (no permission). Go to is the app's own link, as today.
(6) Watch for: Continue here while the app still holds the conversation makes a copy and leaves the original open (the switch screen says so); copied words wait on the clipboard, so the line says to paste them; an ended desktop session reads as the app's, not "ended", since the app can open it again.
**Requirements**:
1. In the reply area's spot, a session AI Juggler can't answer SHALL show:
   - one line on why: a desktop app takes replies only in its own window, it runs in another terminal, or it ended with no way on;
   - **Go to app**: the existing Go to, by the session's id, copying anything typed first;
   - **Continue here**: the existing "Switch account…" flow with CLI Apps first, after which AJ-E3403's composer shows.
   There is no second open or switch path.
2. Where an adapter declares a sanctioned reply route for a desktop app (D-66, AJ-E1610), it SHALL arrive as a `replyCaps` route, and AJ-E3403's composer shows instead. There are no per-app branches.
3. "Why?" opens the serious-choice explanation: the consequence, an example, a docs link.
4. Choices that can't be used are hidden (D-127): Continue here only when a target App exists, Go to app only while that app is installed.
**Rewritten 2026-11-30 (the 0.5.4 task fit, verified by the coordinator)**: The spot exists (`ui/src/pages/session/ReplyArea.tsx` renders nothing when `replyCaps` has no route), and Go to, "Switch account…" (D-143) and the App picker (AJ-E213) exist, so this task reuses them by id (actions-target-by-id) and adds no new path. A desktop reply route arrives as a `replyCaps` route. The old R3 (Needs you and notifications) moved to AJ-E3405, so it is built once.
**UI/UX reasoning**: honest about limits; one click to either way out.
**Performance budget**: Go to app brings the window forward in ≤ 1 s.
**Quality gates**: never a scripted click or keystroke into another app (terms; ADR-0003).
**Evidence/validation proof**: a walk with a Claude app session on a lab profile.
**Visual testing**: the reply area for each kind of session, both themes.
**Files to touch**: `ui/src/pages/session/`, `ui/src/components/Home*`.
**Research basis**: `docs/research/reply-and-read.md` §2.2, §2.3.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): REWRITTEN, see the note above.

### AJ-E3405 Quick reply from Needs you and a notification | Status: IN-PROGRESS (2026-11-30: R1–R3 PASS on fixtures, R5 the captures, `docs/qa/evidence/AJ-E3405/manifest.md`; the lab walk from a notification (R4) and the critique and persona glance (R6) are the release walk batch's, D-137) | Priority P0 | Effort S | Depends: AJ-E3403, AJ-E3404, AJ-E3702
**Goal**: A decision without opening the session.
**User story**: As someone told a session needs me, I answer from the notice.
**Usability reasoning** (Opus, 2026-11-30, written before building; the reference is Home's pinned Needs you (D-118, `home-feed` refs) and the dialog frame (DESIGN-SYSTEM §4.2); the walk batch re-checks it on screen):
(1) Someone told a session waits on them, on Home's pinned Needs you or by a notification, who wants to answer without leaving what they're doing.
(2) A newcomer sees the need's own primary read **Reply…** (Enter on the first card) instead of "Open its page". It opens a sheet over the page they're on: the session's name and App, what it last asked when its tool said, then the same reply area as its page: AJ-E3403's composer (⌘↩ sends) when AI Juggler can send to it, else AJ-E3404's choice. The footer has Open its page and Close (Esc). A sent message closes the sheet. A notification for such a session opens the same sheet.
(3) Value: a decision without opening the session; one composer and one answer path (the sheet holds the page's reply area, not a copy).
(4) Unavailable or empty: an open ask (a permission or a question with choices) keeps its AskCard in the batch above, and its need keeps "Open its page"; a paired Mac's session opens its page as before; a session that stopped waiting meanwhile still shows its reply area or choice. Nothing is added to the bell (D-117).
(5) System prompts: none new; the notification and its click are AJ-E1510's.
(6) Watch for: Return makes a line, so a stray Enter never sends; Esc closes and gives the keyboard back to what opened it; a click from a notification lands over whatever page is showing, so the sheet names its session and App.
**Requirements**:
1. A Needs you item (the feed's pinned zone, AJ-E3702, or the rail's Needs you) and a notification for a session waiting on the user (AJ-E1510's click routing) SHALL open a quick-reply sheet for that session, by id. The sheet holds AJ-E3403's composer when `replyCaps` has a route, and AJ-E3404's choice when it has none.
2. An open ask (a permission or a question) keeps its `AskCard` (AJ-E2307), answered in place. The sheet is for free replies only.
3. The item's existing primary opens the sheet; nothing new is added to the bell (D-117).
**Rewritten 2026-11-30 (the 0.5.4 task fit, verified by the coordinator)**: Asks already answer in place through `AskCard` (AJ-E2307), the feed pins Needs you (AJ-E3702) and a notification's click opens its session (AJ-E1510), so the sheet is for free replies only and reuses AJ-E3403's composer. AJ-E3404's old R3 moved here. AJ-E3702 added to Depends.
**UI/UX reasoning**: the shortest path to a decision.
**Performance budget**: the sheet opens in ≤ 150 ms.
**Quality gates**: as AJ-E3403.
**Evidence/validation proof**: a lab walk from a notification.
**Visual testing**: the sheet, both themes.
**Files to touch**: `ui/src/components/`.
**Research basis**: `docs/research/reply-and-read.md` §2.6.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): REWRITTEN, see the note above.
