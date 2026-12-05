# ADR-0024: The conversation feed — append-only, by offset, followed while shown

- Status: Accepted (0.3.5, 2026-11-02)
- Date: 2026-11-02
- Deciders: the maintainer (report of 2026-11-02: "it should append, and sync properly … the whole presentation layer of conversation, its architecture, needs to be rethought"); feed builder (draft)
- Relates to: D-14 (secrets redacted), D-37 (read while the page shows, kept nowhere), ADR-0023 (memory tiers), AJ-E2108 (a session's last messages), AJ-E1520 (subagents), ENGINEERING-GUIDE T1/T2/T3/I4/I6/U4

## Context

In 0.3.4 a session's page read its conversation by polling: every 4 s the page asked for "everything from where my first turn starts" and replaced its whole list with the answer. The backend read a fixed 2 MiB window, rebuilt every turn in it and sent up to 200 turns each time.

Watching a long Claude turn, the card emptied mid-turn ("The end of its transcript holds no messages." under "Claude is working") and the page flashed. The causes, reproduced with synthetic transcripts:

- **A fixed window that gave up.** When a turn grew more than 2 MiB past the page's start (big tool results, a subagent's lines in the main file, progress records, one 3 MiB tool output), the read fell back to the last 2 MiB and treated "no turn found there" as "no turns". The page then followed from the window's start, so the earlier turns never came back on their own.
- **Replace, not append.** Each answer gave every turn a new identity. Turns were keyed by their index, so rows were reused for other turns and what the reader had opened moved to another turn. The live last turn switched element trees when it finished.
- **Scroll.** Every update counted as a prepend, so a reader who had scrolled up was pulled down; any status other than "shown" swapped the list for a message, and the scroller remounted at the bottom.

## Decision

1. **One turn builder, fed whole lines with their byte offsets** (`juggler-adapters/src/conversation_feed.rs`, `TurnLog`). Opening a page, following it and "Show earlier" use the same builder, so turn boundaries never disagree. The rules are the page's own: who spoke, one speaker's consecutive messages are one turn, a `<tag>` line of yours (a notification, a command's output) ends the turn before it, a message the person sent mid-turn is theirs, a subagent's lines stay out of a session's conversation. Lines are read one at a time (`conversation_lines.rs`), never matched to messages by position.

2. **A turn's id is `"{generation}:{offset of its first line}"`.** The offset is the same in every read of the file; `generation` changes only when the conversation's file changes (another file, a rewrite, a shorter one). A turn that grows keeps its id and its `revision` goes up.

3. **"Found nothing" is never "there is nothing".** The backward scan (`last_turns::scan_back`) reads windows of 256 KiB, 1, 4 and 16 MiB back from where a page ends, passes stretches with no turn (up to 48 MiB a call) and, when it stops before the file's start, says where (`earlier`). Only a read that reaches the start answers that there is nothing before. A window's first turn may have begun before it and is dropped when later ones follow (never when it is the only one: a run of replies longer than the window shows its end).

4. **The page follows; the backend sends only changes.**
   - `conversations_follow` / `subagents_follow` answer a snapshot (the latest turns, at most 60) and send each change after it on the page's own `tauri::ipc::Channel` (T3): `{generation, revision, kind: append | reset | state, upserts, dropped_before, status}`. Per subscriber, never broadcast, so conversation text never goes to a window that didn't ask.
   - `conversations_unfollow`, `conversations_keep` (a lease: the page says every 30 s which follows it still has; a page that went away without saying so is let go after 90 s) and `conversations_earlier` (a page of at most 60 turns before an offset: a keyset page, I6).
   - `conversations_last_messages` and `subagents_conversation` stay one release for the read-only preview callers, on the new reader; removed in 0.4.0 (I4).

5. **One registry, one thread** (`juggler-app/src/features/conversations/feed/`, managed as its own state, T2).
   - One feed per conversation (or subagent), shared by every page that shows it. It holds the transcript's tail and the turns read, **redacted as they are read** (D-14: the log holds no raw text past one line).
   - Bounded: a held line ≤ 8 MiB once its inline image data is left out (a pasted screenshot's base64: a `data` value or `data:` URL past 64 KiB is emptied as the line is read, in either direction, so the message shows with its words, calls and image parts; offsets stay the file's; longer lines, such as huge text or tool output, are passed over and counted), text ≤ 16,000 characters a block, ≤ 200 blocks a turn, ≤ 300 turns and 4 MiB a feed (oldest let go first, a "Show earlier" away), ≤ 100 turns a change (more is sent as a reset), ≤ 16 MiB read a pass (more on the next), a gap past 64 MiB read again from the end. Unfollowed feeds: kept a minute, 4/8/16 by memory tier (ADR-0023), at most 32 in all.
   - The thread `conversation-feeds` starts with the first follow. It is woken by the followed files' folders changing (`folder_wake.rs`: only those folders, not recursively, only while followed) and checks the files every second as the fallback (events can be late or dropped). Changes are batched: 150 ms after the last, at most 500 ms after the first. With nothing followed it sleeps.
   - A file replaced, made shorter or swapped for another (a resumed Codex thread writes a new rollout) is read again from its end and sent as a `reset`. A file stored compressed (a finished Codex rollout) has `ended`; one gone keeps what was shown and says so. Turned off in Settings, every page hears `off` within a second and everything is let go.

6. **The page** (`ui/src/lib/conversation-store.ts`, `conversation-feed-state.ts`, `pages/session/useConversation.ts`).
   - A module-level store per conversation, read through `useSyncExternalStore` (U4); the last 8 conversations stay in memory, so going back shows at once while the follow catches up.
   - Pure steps (`applySnapshot`, `applyDelta`, `applyEarlier`): a change replaces only the turns it names, so every other turn keeps its object and React its row; new turns go by offset; a stale change is dropped; a missed one (a gap in revisions) follows again and the snapshot merges with what is shown; earlier pages merge by id.
   - Rows are keyed by id and memoized; markdown is parsed once per text. A turn has one element tree whether working or done.
   - Once turns were shown, nothing replaces them with an empty card: a problem is a line over them ("Couldn't read the latest changes. Trying again.").
   - Scroll (`useStickToBottom`): opening shows the bottom; new words keep it there only when the reader is there; a reader who scrolled up stays put and a "New messages" pill takes them down; earlier turns put above keep the turn being read in place (found by id, not CSS scroll anchoring).

7. **The turn carries what a renderer needs, and its layout.** Each block says its kind (text, narration, a run of work), each call its tool and the inputs a title needs (description, command, file, path, pattern, query, subagent type), whether it is done or failed and what it did to a file; text says whether thinking came first and its message id. The adapter says how the tool's own app draws a turn (`layout`: the Claude app's stretches, ChatGPT's Codex fold) and writes a run's title by the app's own rules (`claude_folds.rs`), so the page draws it without knowing which tool it is.

## Consequences

- A long turn appends: the open turn grows under its id; nothing else is re-sent or re-rendered, and the page never empties mid-turn. Following costs one `stat` a second per followed file while a page shows it, and only the appended bytes are read.
- D-37 holds in a new form: words are kept in memory while a page shows them and a minute after, redacted, and never written. Settings and the trust page say so.
- Very long single turns (more than 16 MiB with no other turn) open on their end; their start, a "Show earlier" away, can show as a second row of the same speaker.
- A page reloaded without unfollowing costs at most 90 s of reads for its follows.
- `content-visibility` was left out: with it, rows not yet drawn have estimated heights, which would move the bottom the scroll sticks to. A list of a few hundred memoized rows is cheap; a virtualizer comes only if the kept window grows past that.

## Alternatives considered

- **A bigger window.** Moves the cliff, keeps "nothing found" as "nothing there", and re-reads more each tick.
- **Polling deltas by offset (`since`).** No push, but still a timer per page and a read per tick; the Channel sends only when something changed.
- **An app-wide event with the text.** Every window would receive every followed conversation's words (T3 reserves events for app-wide notices, and D-37 for what a page shows).

## Amendment (2026-11-28, AJ-E3705 Part C): a conversation kept in a store

ZCode and OpenCode keep every session in one SQLite store, not a transcript file. Their turns reach the same readers without a second reader path:

- **The contract:** `juggler_adapter::stored_turns`. An adapter declares `Capabilities::STORED_TURNS` and answers `ToolTranscripts::stored_turns(link, window)` and `stored_turns_stamp`. A turn carries its speaker, time and model, its words, and its calls with their results, the files each changed and its lines.
- **One reader per store family:** `juggler_adapters::common::store_turns`, for OpenCode's 1.x store and ZCode's fork of it.
- **One conversion:** `conversation_feed::stored_feed_turns` gives the same `FeedTurn`s a transcript does, through the same bounds and redaction.
- **The path readers:** `last_messages::read`, `last_turns::stamp` and `turn_changes` take a store's link (`<store>#<id>`) as they take a file, through `juggler_adapters::stored_turns`. That is the same reader the adapters answer with, and conformance check 16 holds the two alike.
- **Paging:** a store's turns are keyed by their first message's row. "Earlier" and "from" are rows, and the stamp is the session's message count and newest change.

The followed page (this ADR's `Feed`, `scan_back` on a file) opened transcripts only until 0.5.5; a store's page was the one-shot read. Research: `docs/research/tool-turn-history.md`.

**0.5.5 (AJ-E1620): the followed page follows a store.** A `Feed` reads either a transcript file or a store's conversation (`Source::Store`). A store's is read once through `stored_turns` (its newest turns, at most 300 held, as a transcript's log keeps), then, each time `TurnStore::stamp` moves (one small query, or a log's `stat`, within the one-second fallback check; a store's `-wal` change wakes it sooner), read again from the last turn held on: turns new or grown go out under the same ids (a grown turn's revision one more), a read that no longer starts at that turn (the store rewritten) is a `reset`, a session gone keeps what the page shows and says so. Earlier turns are a store read before a turn's key, and find on the page searches the store's turns (each hit at its turn's key). A store's record may itself be a file whose log sits beside it (Kimi Code's `state.json`, Grok Build's `summary.json`, AJ-E1617/AJ-E1618); it is read as a store, stamped by its log.

## Amendment (2026-11-30, AJ-E3401): the typed conversation

The feed carried words, narration and runs of work. It now also carries typed parts, for Claude Code transcripts and Codex rollouts, so the page draws what the tools' own apps draw (images, diffs, output, plans, thinking, tokens, subagents) while staying tool-blind. Each tool's lines are read by its own rules in the adapters.

- **Pictures by reference, never pixels** (`Block::Image`, `Step::images`; `juggler_adapters::conversation_media`).
  - A reference names the line a picture is in and which picture of that line (`nth`, one walk, `images_in`, for the feed and for the read that takes it out), with its media type and size read from its header.
  - Inline data left out as a line is held (decision 5's 64 KiB rule) now keeps the base64's first 4 KB (`inline_data::HEAD_KEEP`), enough for the PNG, GIF, WebP and most JPEG headers. A held line still never holds a picture.
  - The page asks for the bytes when the picture scrolls into view (`conversations_image(subscription, generation, line, nth)`): the line is read again by its offset, read-only, only if a line starts there. Formats are told by their bytes (PNG, JPEG, GIF, WebP; never SVG), at most 20 MB decoded, refused before decoding past it. A picture by web address is a link and never fetched. A Codex `view_image` file is read only inside the session's folder as the rollout records it, after resolving links.
  - Pictures shown are kept in the registered "Conversation images" cache (D-58 and the 2026-11-03 ruling: cache freely, manage the size). It is owner-only, trimmed by the cache's budget, emptied by Clear cache, dropped when Last messages are turned off, and each entry is stamped by the line's first bytes. This is the one exception to decision 5's "never written", and the Privacy page says so.
- **Call details by offset** (`Step::detail`; `juggler_adapters::conversation_detail`).
  - A call carries its detail's kind (output, diff, plan, web), the offsets of its call line and its result line, and the counts its line shows (`+12 −3`, lines printed, exit code).
  - `conversations_call_detail` reads the two lines again when the reader opens it, redacts the text (D-14) and gives back at most 256 KB, head and tail kept.
  - Diffs come from Claude Code's `toolUseResult.structuredPatch` (the file's line numbers) when it has one, else from a line diff of the edit's input (bounded to 1 M cells). Codex's `apply_patch` text is passed through as written.
- **Plans and to-dos** ride on their call as items (`Step::plan`, the one task-list reader): TodoWrite, `todowrite`, Codex's `update_plan` with its explanation. ExitPlanMode's plan is a detail by offset. A plan stays on its call, not its own block, so a run's fold title stays the tool's.
- **Codex results**: `*_call_output` lines now answer their calls (exit codes from their metadata). Codex reasoning summaries are thinking in words.
- **Tokens per turn** (`FeedTurn::usage`): Claude Code's per-message `usage`, counted once per message id (its lines repeat it); Codex's `token_count` (`last_token_usage`, cached input apart). Priced at the list rates by the app (`TurnUsageInfo::cost_micros`).
- **One renderer**: a driven session's panel follows the same feed and draws the same turns. Only words still streaming (not yet in the transcript) are its own line.
- **Links** in agent text open only after a confirmation showing the whole address (`conversations_open_link`: http and https, `Opened::ByUser`); other schemes stay words. Code blocks get Copy, a language label and colours from a hand-written tokenizer loaded on demand for blocks in view.

The page asks only by offsets into the read its follow was given (`Feeds::source_of(subscription, generation)`). A follow that ended or a file read again since answers `gone`, never another file's bytes, and no path ever comes from the page.

## Amendment (2026-11-30, AJ-E3402): find in a conversation

⌘F finds words in the whole conversation, not only the turns loaded.

- **Where the words come from.** `conversations_find(subscription, generation, query, before)` reads the same file the follow's turns come from (`Feeds::read_of`), so a hit's offset is a line of the read the turns are keyed by. The page pages back to it with `conversations_earlier` until the turn that holds it is loaded.
- **What is matched is what the page shows** ("hits agree with the words on screen"; `juggler_adapters::conversation_find`).
  - Each line is read by the feed's own line reader, with its rules: a subagent's lines left out of a session, a tool's own `<tag>` line, a repeated line counted once where it was first written.
  - It applies the feed's cuts (a text's end, a thought's) and its redaction: a key taken out isn't found.
  - The agent's words are read as the page's markdown shows them (`conversation_shown`: marks off, a link's words, a picture's "Image on host", a code block's lines).
  - The words searched are a message's text, its narration and thinking, and each call's line. A step's Output or Diff isn't on screen until opened, so it isn't searched.
  - The case is folded a character at a time, and whitespace runs count as one space. The query is matched anywhere within one piece of text, never across two. The page marks its matches by the same rule (`find-text.ts`), with the CSS Custom Highlight API, so no turn element changes.
- **Bounded, newest first.**
  - Each call reads back at most 64 MiB in 4 MiB windows. A window is searched with `memchr` for the query's longest plain word, and only lines holding it are parsed.
  - A call answers early, past a quarter of a second, with the hits it has, and says where to go on (`further`). The page asks again until the start, then offers "Search further back" past 256 MiB read.
- **The outside-conversation index, when the user turned it on** (AJ-E1538). For a conversation no AI Juggler session owns, the part more than 64 MiB from its end comes from the index's candidates (`TranscriptIndexRepo::search_before`, a read-only query on the existing tables). Each candidate is checked against what the page shows, so a hit is never a line whose shown words don't hold the query.
  - The index holds message words (not a call's line) and matches words by their start. A find there can miss a mid-word match or a command line. The newest 64 MiB is always read from the file, so a transcript up to that size is searched exactly.
- **Kept nowhere** (decision 5): read when asked, sent to the page only.
