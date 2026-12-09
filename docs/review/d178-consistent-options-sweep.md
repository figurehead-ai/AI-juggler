# D-178 sweep: options that appeared only under a runtime condition

D-178 (amends D-127): an option that exists is always shown in the same
place. When a requirement isn't met right now it is shown disabled, with
the reason in plain words and the step that clears it. Only what this
user's setup never has is hidden, and it is hidden consistently.

How the list was made: a raw scan of `ui/src` (about 850 grep candidates,
300 itemised), then each item classified by hand. Paths are under `ui/src/`.
Line numbers are as of 0.5.7.

## Fixed in 0.5.7 (switch, session actions, Home actions, account and app menus)

| Where | Option | Was | Now |
|---|---|---|---|
| `components/switch/MoveChoice.tsx`, `MoveScreen.tsx` (`HowChoice`) | Move / Copy | Move hidden behind a setup block, a version gate or a failed read | Both always shown. Move is disabled with why: setup missing, not between these sides, or the check failed (with Check again). |
| `components/SwitchFreezeChoice.tsx`, `switch/ConfirmBody.tsx:116` | When to stop the original | shown only while the original ran | always shown for a session AI Juggler can stop; greyed at rest: "It isn't running now, so there's nothing to stop: it stays as it is." |
| `lib/action-specs.ts` `focus` | Go to it | left out once ended | greyed: "It has ended, so it isn't open anywhere" |
| `lib/action-specs.ts` `reveal-project` | Show its project | left out with no project | greyed: "It isn't in a project" |
| `lib/action-specs.ts` `watch` | Watch… | left out once ended | greyed: "It has ended, so there's nothing left to watch" |
| `lib/action-specs.ts` `replay` | Replay | left out while running | greyed: "It's still running: Replay plays a session back once it has ended" |
| `lib/action-specs.ts` `copy-id` | Copy the conversation's id | left out while running | runs whenever it has a conversation |
| `lib/action-specs.ts` `stop` | Stop this session | left out once ended | greyed: "It has already ended" |
| `lib/action-specs.ts` conversation `go-to`, `reveal-project` | Go to it, Show its project | left out when closed or without a project | greyed: "It isn't open in its app now", "It isn't in a project" |
| `lib/action-specs-setup.ts` `relocate` | Relocate… | only for a missing folder | greyed: "Its folder is where AI Juggler last saw it" |
| `lib/action-specs-setup.ts` `sign-in`, `screens/accounts/ProfileRow.tsx` | Sign in… | only while signed out | always: "Sign in again…" while signed in (a service account has no sign-in of its own) |
| `lib/action-specs-setup.ts` subscription `open`, `rename` | Open its page, Rename account… (and so the ⋯ button) | left out before the sign-in was read | greyed: "Its sign-in couldn't be read yet: signing in again fixes it" |
| `screens/accounts/AppsSection.tsx:173-178` | Restart…, Quit… | only while running | greyed: "It isn't running now: Start opens it" |
| `pages/app/AppPage.tsx:306` | Restart, Quit | only while running | greyed, with the same reason |
| `components/HomeFeedGestures.tsx:220` | Remind me | only once the scheduler answered a read | always, where the post has a target; a failure says the reminder couldn't be set |
| `components/HomeFeedGestures.tsx:222` | Ask Bot | only while Bot's AI is ready (D-144) | always; dimmed with "Set up Bot first", and its click opens Bot's setup |
| `pages/session/ResumeButton.tsx:174` | Run in AI Juggler | only when Resume could run | wherever its tool runs without a terminal; greyed with Resume's reason |

## Kept, with why

- **Toggle pairs in one place.** Snooze ↔ Unsnooze / unmute (`action-specs.ts:86-118`), Make ↔ Stop default, Archive ↔ Unarchive, Follow ↔ Following, Keep alive's check. The place stays; only the words change.
- **Content, not condition.** These items exist only for what the thing holds:
  - counts and pills (archived, folders gone, holders' doors, carried items, recreated, live counts);
  - a post's own actions (limit choices, PR actions, Review, a post with no target);
  - the switch's keys question (only when keys were found);
  - the Conflicts and Rules steps (only when there are some);
  - Show all / Show fewer;
  - group headers ("Running", "Most used", "Used in this project").
- **What this setup never has, consistently (D-127's exception):**
  - the CLI app's folder menu and tool chip (`AppPage.tsx:188,258`);
  - a service account's key items (`AccountCard.tsx:238`);
  - Measure limits for tools that don't report them (`ProfileRow.tsx:66`);
  - Copy update command for a tool with no install command;
  - Keep alive for an app with no place of its own (`AppsSection.tsx:183`);
  - Stop for a conversation-index session (D-08);
  - Open in <editor> only once an editor is chosen;
  - Keep apart only with pools (`AppActions.tsx:115`);
  - the palette's Watch / Find my apps where the host has them.
- **The carry choice** (`switch/CarryChoice.tsx:64`). It is an advanced disclosure that appears only for a long conversation (40+ turns): content. The cross-tool case is listed below.
- **⌘K's typed filter** (`PaletteActions.tsx:67`): a search narrows by what you typed. The greyed actions are listed like the menus.

## Listed for 0.5.8

| Where | Option | Condition | Proposed |
|---|---|---|---|
| `components/switch/CarryChoice.tsx:64` | "Very long conversation? Leave out its start" | hidden when the switch can't leave part out (another tool) | show it for a long conversation, greyed with why ("Leaving out part works only between accounts of the same app"). Needs the turn count from `switch_cut::preview_impl` when unsupported. |
| `lib/action-specs-setup.ts:181` | This Mac tree: Open session | `tree.session_id !== null` | greyed: "It has no session AI Juggler knows" |
| `pages/pool/NodeMenu.tsx:77` | Pool node: Stop session | `live && host.stopSession` | greyed once ended, as the session menu does |
| `components/UserMenu.tsx:135-140,201` | Cloud backup, My computers, Disconnect Figurehead… | only while linked | greyed with "Connect a Figurehead account first" beside Connect |
| `components/RuntimePick.tsx:111` | Run without a terminal | `canRunWithout(choices, app.id)` | check whether it's per tool (keep) or per moment (grey with why) |
| `components/bot/BotPage.tsx:154` | Reports tab | `reports ?` | check: a tab that appears with the first report |
| `pages/session/session-tabs.tsx:45` | session tabs (Messages, Tasks, Subagents, History) | per-tab facts | check: tabs appear with their first item |
| `pages/session/DrivenPanel.tsx:136` | Find | `fromFeed && chat.subscription !== null` | check the subscription half |
| `pages/pool/PaletteMore.tsx:89-117` | add / adding / added / blocked row controls | state per row | fine as states of one control; confirm they share one place |
