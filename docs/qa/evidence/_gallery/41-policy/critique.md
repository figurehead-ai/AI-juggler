<!-- captures: e4e4e905ba1f -->
# 41-policy: a profile's launch settings, its keys and passwords choice, and deleting launch settings

Design critique (D-57, AJ-E2814) against the reference screens: the row menus (77-menus), Settings' cards (98-local-cache) and the remove-account sheet. The baseline note says what changed on purpose; this says whether it is good. First critique of this family: its captures were last taken at 0.1 and were re-rendered for 0.3.1 (D-60).

## Checklist

| Check | Finding |
|---|---|
| Grid | Launch settings sit in one card under their profile: name, model chip, Options, then delete and Launch on the right edge. Settings › Switching is one card of three choices, then the per-tool pickers. |
| Hierarchy | Account, then profile, then "Launch settings · used when you start on this profile"; in Switching, "Your choice (all tools)" over its three lines, then "Per-tool choice". |
| Spacing | The settings card's rows keep the account card's rhythm; the env override row lines its fields up with the name above. |
| Icons | Delete is the bin; Launch carries the terminal mark; the confirm has no icon, as the remove-account sheet. |
| Shared controls | The shared Picker for "If a session crashes" and the per-tool choice (E28); radios with a hint under each label; the shared Modal for the confirm. |
| Disabled reasons | "Save overrides" is greyed until a value changes. |
| Plain words | "Hide them (recommended)", "Leave them in", "Ask on every switch"; the confirm: "It's removed from this account's launch settings and won't start new sessions. Sessions already made with it stay in History." |
| Type sizes | Names 14 px, hints and labels 12–13 px. |
| Both themes | Checked dark and light. |
| 1280×800 and 1024×680 | Both; the folded rail at 1024 leaves the settings their width. |

## Good

- Deleting launch settings asks first and says the one thing a user worries about: the sessions made with them stay. A refusal (an open session) is shown in the backend's own words, naming the session.
- The keys and passwords choice says what each option means for the user, with the safe one marked as recommended.

## Weak

- The per-tool choice lists the preview's stand-in tool by its id ("fake-desktop"). Real tools show their names (`providerDisplayName`); only the preview's fixture lacks one.
- The confirm says nothing about the profile's other launch settings, so deleting the last one leaves the profile with none and its Start disabled ("Add launch settings first"). That is said on the profile afterwards, not before.
- accounts-pack-secrets-*: four solid violet buttons in one view at 1280 (New session, Add an account, and Launch on Deep work and on Quick fixes; three at 1024), so none of them reads as the page's primary.
- accounts-pack-secrets-*: the disabled "Save overrides" under the env override is a pale violet that reads as pressed, not unavailable.
- settings-pack-secrets-1024x680-dark: the page opens scrolled, so its "Switching" title is out of view above "Handovers and keys"; the page is only about 40 px taller than the window.
- accounts-pack-secrets-1280x800-*: the rail rows read "Working · 748 d" and "Ended · 748 d ago"; the fixture's clock makes the ages look broken.

## Fixed

- 0.3.1 (D-60): one click on the bin deleted launch settings and, through the sessions table's cascade, every session made with them. It now asks first; the settings are marked removed, start nothing, and their sessions stay in History; while one is open the delete is refused, naming it. Vitest: `delete-launch-settings.test.tsx`; Rust: `manage_accounts.rs` "deleting_launch_settings_keeps_their_sessions_and_waits_for_open_ones".

## Captures

| Capture | What is on it |
|---|---|
| accounts-pack-secrets-1280x800, -1024x680 | Work Max's profile with its launch settings open: Deep work (opus) with an override CLAUDE_CODE_MAX_OUTPUT_TOKENS = 8000 and "If a session crashes: As in Settings", Quick fixes (sonnet). |
| settings-pack-secrets-1280x800, -1024x680 | Settings › Switching › Handovers and keys: Hide them (recommended), Leave them in, Ask on every switch; not chosen yet; the per-tool choice for each tool. |
| accounts-delete-launch-settings-1280x800, -1024x680 | "Delete the launch settings “Quick fixes”?" over the Accounts page (Quick fixes has no live session): it's removed from this app's launch settings and won't start new sessions; sessions already made with it stay in History; Cancel · Delete. |
| accounts-delete-launch-settings-refused-1280x800, -1024x680 | AJ-E2907 R3: Work Max's launch settings open; Deep work has three live sessions, so its bin is greyed before any click (its title: "3 live sessions use these launch settings — stop them first."), while Quick fixes' bin is live. |

## 0.3.2

The dark Accounts page (accounts-pack-secrets) separates its layers: the Work Max account card stands off the canvas and the Launch settings box sits a step lighter inside it, and in light the white card has a soft edge on the grey canvas. The lighter dark accent shows on New session, Add an account and both Launch buttons, which makes the remaining problem plainer: four solid violet buttons in one view at 1280, so there is no single primary and Launch competes with Add an account. The disabled "Save overrides" is still a pale violet that reads like a pressed button rather than an unavailable one. Settings at 1024 (settings-pack-secrets-1024x680-dark) had its "Switching" page title back after the first pass, but after the second pass it opens scrolled again: the page starts at "Handovers and keys" with the "Switching" title scrolled out of view (the page is only about 40 px taller than the window, and the capture shows its end, with the footnote whole), so nothing on screen names the page except the selected Switching row in the side list; the three option boxes under "Your choice (all tools)" are a step apart from their card, the hints under each label are readable, and the per-tool pickers still list the preview tool as "fake-desktop". The rail at 1280 now shows "Stopped with an error" whole, without the cut-off age, but the fixture's other rows read "Working · 748 d" and "Ended · 748 d ago", an age no real session has. The delete confirm keeps its plain wording with a red-tinted Delete. All captures were re-rendered; the second pass changed only settings-pack-secrets-1024x680-dark.

## 0.4.1

AJ-E2907 R3 moved the refusal before the click: while a session started with launch settings runs, their bin is greyed and its title says "3 live sessions use these launch settings — stop them first." The gallery flow follows it (CI #218 timed out clicking that greyed bin): the refused capture now shows Deep work's greyed bin beside Quick fixes' live one, and the confirm is Quick fixes', the one with no live session ("Delete the launch settings “Quick fixes”?", sessions stay in History, a red-tinted Delete). The dialog reads well in both themes and at 1024. Weak: the greyed bin is faint (in light it is barely told apart from the live one beside it) and its reason is only in a tooltip, so nothing on screen says why it is off; the AJ-E2907 refusal dialog (a launch slipping in after the window's check) is no longer captured, since the preview can't stage that race. The fixture's rail ages read "757 d", as before. The other captures in this family were not re-rendered.

## 0.5.1 design critique (2026-11-24, Opus, VALIDATION §5, batch B3)

Re-captured (pack-secrets, delete and refused at 1280 and 1024, both themes); opened at full size: accounts-pack-secrets-1280x800-light. The Accounts page leads with the account's card (its 7-day tokens line), then the App row and its Launch settings (Deep work with an override, Quick fixes), Add an app the one filled button.

- **Closed since 0.3.2:** four filled violets: Launch is a secondary on each settings row, Add an app the page's one primary; the rail's "748 d" ages are gone (the fixture is on the capture clock).
- **Weak, kept:** the disabled "Save overrides" is a pale violet that reads as pressed; the Launch settings box keeps hairline rules between its rows (rules inside an area).

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 4 | Set an App's launch settings, its keys choice, and delete one safely. |
| 2 | Prominence | 4 | The account, its App, then its settings; delete is a small bin. |
| 3 | Default | 4 | "Hide them (recommended)" for keys; As in Settings for crashes. |
| 4 | Mode | 4 | Calm list; the confirm is the kit's dialog. |
| 5 | Mock-up | 4 | AJ-E2907's delete and refusal. |
| 6 | Areas | 4 | Account card, App row, settings box. |
| 7 | Colour | 4 | Violet only on Add an app and the field focus. |
| 8 | Type | 4 | Names 14 px, hints 12–13 px. |
| 9 | Actions | 4 | One filled primary per view; the confirm's Delete last. |
| 10 | Serious | 4 | Delete asks first and says the sessions stay in History; refused before the click while sessions run. |
| 11 | Doors | 4 | The App row opens its page; How it's measured › its guide. |
| 12 | Words | 4 | Plain; the env variable's own name is the user's. |
| 13 | States | 4 | Refused state said on the bin's title before the click. |
| 14 | Consistency | 4 | The row menus and the remove-account sheet. |
| 15 | Accessibility | 4 | axe clean in the capture runs (no serious or critical); keyboard and zoom not re-walked this round. |
| 16 | Hand walk | 4 | Not re-walked by hand here; captured from the fixtures, both themes. |
| 17 | System prompts | 5 | Causes no system prompt. |
| 18 | Usability | 4 | Re-read against PAT-USE: deleting the last settings set is said after, not before (0.3.2 weak, kept). Match otherwise. |

Lowest: 4 (every line 4 or 5).

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Behind the dialog the rail and Needs you are in their 0.5.1 style; the dialog itself is unchanged. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** Accounts scrolled to an app's Launch settings: rows with icons, "If a session crashes · As in Settings", Environment variables as Name/Value fields with Add variable, "No changes yet · Save", and Delete these settings… with "3 live sessions use these launch settings — stop them first".

Scores stand: the change follows the design system's patterns and opens no new weakness.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** A few pixels behind the Delete these settings dialogs (0.6 % at most); the dialogs are unchanged.

Scores stand.

## 0.5.7 round (2026-12-06)

Re-captured on release/0.5.7 after D-178 (consistent options), D-179 (moves gated on formats) and D-176 (no "started by AI Juggler" words). Every changed capture was diffed against its HEAD image (a pixel diff, the changed box per capture); Opus opened old and new side by side for the most-changed ones.

**What changed.** The Claude Max 20x row's "Last 7 days, new tokens" figure counts every session on the account (D-176), so the number on that line changed. Nothing else moved.

Scores stand unless a table below says otherwise: the change follows the design system's patterns and opens no new weakness.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** Settings › Switching › Handovers and keys: "Ask on every switch" now ends "Messages agents send each other are hidden, as no one is there to ask.", and the line under the card reads "When a conversation moves to a different tool, keys and passwords in it are handled as chosen here." (cause 3). Because of the added line the Per tool block sits lower. The delete-launch-settings dialog ("Delete the launch settings “Quick fixes”?") is unchanged.

Scores stand: the change follows the design system's patterns and opens no new weakness.
