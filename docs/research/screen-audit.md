# Screen audit for the 0.5 tree (AJ-E3618, D-117 and D-126)

A Sonnet survey and draft (2026-11-18), reviewed and re-ranked by Opus on 2026-11-30 for 0.5.4 (AJ-E3618): §0, §2, §3 and §5 are the 0.5.4 reading. Read-only: nothing in the app was changed by the audit itself.

**What was done.** Every folder under `ui/tests/visual/__baselines__/linux/gallery/` (125 folders in this tree) was matched to a screen or dialog, and the captures at the top of each ranking were opened by eye. Some captures still show an older rail and top bar; that was ignored on purpose. The earlier 0.4.6 audit (`docs/qa/evidence/AJ-E3618/screen-audit-d126.md`, 142 folders) was used as a cross-check. Where this file repeats one of its readings without a fresh look, the line says so.

**Path shorthand.** `G/` means `ui/tests/visual/__baselines__/linux/gallery/`.

**The two classes (D-117, D-126).**
- **Calm** (monitoring): scarce status colour, nothing competes for attention. Rich styling is not required here.
- **Rich** (making and editing: wizards, forms, setup, settings, decision dialogs): the accent for choice, progress and preview, tinted surfaces, logos on every choice, choice cards with previews, a live summary. Calm never means plain.
- **Mixed** is a monitoring screen with one editing panel inside it. It is counted on its own line.

## 0. Where the kit stands in this tree (refreshed 2026-11-30, 0.5.4)

The 2026-11-18 reading ("the kit has not landed") is out of date. 0.4.6 merged and 0.5.0 to 0.5.3 adopted the kit in several places. Here is what's in `ui/src/components/` now:

| Piece | File | Used by (outside the kit) |
|---|---|---|
| Type scale, `Section`, `FoldSection` | `Section.tsx`, `.type-title` / `.type-section` / `.type-help` | about 30 files: Settings panes, switch, Watches, pages |
| `ToggleRow`, `CheckRow`, `PickRow`, `RowList` | `controls/ControlRow.tsx` | Settings panes, Notifications, switch, pool wizard, setup wizard |
| `RadioCards`, `RadioCard`, `CheckCard` | `controls/RadioCard.tsx` | pool wizard, switch, Watches, Privacy, General |
| `DateField`, `TimeField`, `Segmented`, `Picker` | `controls/` | renewal, Watches, Settings |
| `ToolLogo`, `LogoTile` | `ToolLogo.tsx` | pool wizard, switch, Add an app, first run, Watches |
| `FlowLayout`, `FlowSteps`, `FlowFoot` | `FlowLayout.tsx` | pool wizard, setup wizard, Watches |
| `Alert` (info, needs you, broken) | `Alert.tsx` | switch, pools, Models, New project |
| `StatePill`, `Pill` | `Pill.tsx` | pool header, switch |
| `DialogFrame` | `DialogFrame.tsx` | 0.5.0 (GAPS A1); 35 hand-made overlays still to move (A2) |

**Added by AJ-E3618 (commit 072874c43).** All of these were promoted from where they already worked, or built where nothing existed. Nothing is duplicated.
- **`FactPanel`, `Fact`**, promoted from `switch/Facts.tsx` to `components/FactPanel.tsx`. This is the tinted "What happens" summary panel (DESIGN-SYSTEM §8, PAT-SER-5).
- **`CarryList`**, new, in `FactPanel.tsx`. It shows what a copy takes and what it never takes as two short lists with ✓ and ✕ ("Copied · Never copied", the d126 Add a fresh app mock).
- **`StepMarks`**, promoted from `switch/SwitchDialogFrame.tsx` to `components/StepMarks.tsx`. It's the header stepper for a flow of 2 or 3 steps (WIZ-1; "1 Name it — 2 Sign in").
- **`FlowHead`**, in `FlowLayout.tsx`. It's a step's eyebrow, title and why line. It was promoted from the pool wizard's `StepHead`, which now draws through it.
- **`FlowPreview`, `PreviewLine`, `FlowPreviewStrip`**, new, in `components/FlowPreview.tsx`. This is the live preview for a flow without a diagram: the result's own line, a line each, the edited one lit, and what comes next. Under 960 px it folds to a strip (WIZ-8). Its frame and lit row match the pool wizard's preview.
- **`RecommendedTag`**, in `Pill.tsx`. It's the one accent "Recommended" (RC-3), and the switch's three now use it.
- **`data-kit` marks** on `RadioCard`, `CheckCard`, `ToggleRow`, `CheckRow`, `Section` and the new pieces. VALIDATION N6's rich-mode check reads these.
- **A kit page** at `?kit` (design preview only, `ui/src/preview/KitSheet.tsx`) draws every piece in both themes. It's captured by `ui/tests/visual/kit-gallery.spec.ts` (gallery family `99-kit`).

**Duplicates to retire when AJ-E3619 touches their screens:**
- `screens/FirstRunSteps.tsx` has its own `StepMarks` (text-xs).
- `PackSecretsCard.tsx` and `FirstRunMore.tsx` draw "Recommended" by hand: an accent span, and muted words.
- `NewPoolPreview.tsx` keeps its own frame for the diagram. It matches `FlowPreview`'s look and can draw through it when next changed.

**A kit gap found on the kit page.** A `RadioCard` that can't be chosen now shows its reason only as a tooltip and to screen readers. RC-6 wants it inline. Add it when the first rebuilt screen needs it, with that screen's captures (it changes the pool wizard's disabled cards).

**Still open at the token level (GAPS Part A).** Each of these changes many baselines at once, so it's left for a planned baseline round rather than slipped in here:
- A5: map `text-xs` to `text-label` in `Button` and `Picker`.
- A6: merge `Chip` and `Pill` into one `Tag`.
- A7: split `Card` into a calm `Area` and a rich `Card`.
- A8: a required `icon` on `MenuItem`.

## 1. Every screen and dialog

Class: C = calm, R = rich, C+R = mixed. Kit?: n/a, None (bare form or bare list of controls), Partial.

| # | Screen or dialog | Gallery folders (G/) | Class | Kit? |
|---|---|---|---|---|
| 1 | Home: Needs you, feed, Your apps, Runway | 67-home, 68-home-feed, 55-triage, 54-summary, 93-messages, 94-places, 99-home-chips | C | n/a |
| 2 | Home empty, all-clear, first session | 55-triage, 67-home | C+R | None |
| 3 | Rail, folded rail, splitter, projects view | 01-rail, 01-rail-density, 01-rail-sort, 69-rail-narrow, 74-rail-projects, 99-rail-splitter, 94-places, 80-marks | C | n/a |
| 4 | Rail view menu (show / only filters) | 97-controls | C+R | Partial |
| 5 | Notification centre, bell, banners | 96-notification-centre, 23-alerts, 17-ledger | C | n/a |
| 6 | Command palette and Go to | 99-palette, 14-focus, 29-door | C | n/a |
| 7 | Session page, Overview and inspector | 05-session-panel, 06-inspector, 07-inspector-content, 12-model, 51-identity, 52-worktree, 53-parked, 79-pages, 82-terminal-tools, 92-session-pages, 99-resume | C | n/a |
| 8 | Session Usage and Quality tabs | 09-quality, 26-quota, 25-costs | C | n/a |
| 9 | Session Processes tab and recovery summary | 22-recovery, 18-ports | C | n/a |
| 10 | Subagents tab | 88-subagents | C | n/a |
| 11 | Desktop-app window preview and focus outcomes | 13-desktop, 15-preview, 47-remote-focus | C | n/a |
| 12 | Account page (Overview, Apps, Sessions) | 08-inspector-aggregate, 99-account-quality, 99-account-page | C | n/a |
| 13 | Account Settings card: plan, renewal, tidy-up | 07-inspector-content, 11-renewal | R | None |
| 14 | Accounts page: cards, usage, apps | 68-accounts, 93-accounts-profiles, 78-outside, 94-usage | C | n/a |
| 15 | Launch settings and keep-alive editor | 83-keep-going | R | None |
| 16 | App page and "find its other profiles" | 72-tool-view, 99-app-page | C | n/a |
| 17 | Usage page and burn-down | 87-burn-down, 99-usage-cost, 94-usage | C | n/a |
| 18 | Monthly cap sheet | 89-budget-caps | R | None |
| 19 | Processes page: table, counts, ports | 90-processes, 18-ports, 21-tiers | C | n/a |
| 20 | Processes: Automatic cleanup toggles | 21-tiers, 23-alerts | R | None |
| 21 | Stop, clean-up and group-clean confirmations | 20-kill, 48-remote-cleanup | R | None |
| 22 | This Mac, memory pressure, keep awake | 72-this-mac, 81-this-mac, 74-overload, 83-keep-going | C | n/a |
| 23 | History, archived, replay, delete | 56-history, 75-feedback | C | n/a |
| 24 | Fleet page: machines, board, sync | 42-fleet, 24-fleet, 46-fleet-board, 45-remote, 49-fleet-sync | C | n/a |
| 25 | Add a machine (pairing wizard) and its failures | 43-pairing, 44-settings | R | None |
| 26 | Remote launch sheet and access levels | 88-fleet-launch, 46-fleet-board | R | None |
| 27 | Compare an account's keys across Macs | 61-account-macs | R | None |
| 28 | Settings: General | 97-controls, 99-settings-search, 58-updates | R | Partial |
| 29 | Settings: Notifications and When to tell me | 84-notifications, 99-when-to-tell | R | None |
| 30 | Settings: Privacy and usage stats choice | 62-privacy, 63-consent, 84-privacy | R | Partial |
| 31 | Settings: Accounts (renewals, tools on this computer) | 65-settings-sections | R | None |
| 32 | Settings: Sessions | 65-settings-sections | R | None |
| 33 | Settings: Switching | 96-switch-setup, 99-carry-choice | R | None |
| 34 | Settings: Desktop apps | 65-settings-sections | R | None |
| 35 | Settings: Agent access | 92-agent-tools | R | None |
| 36 | Settings: Keyboard and key capture | 99-settings-keyboard, 76-keys | R | None |
| 37 | Settings: Advanced (backup, cache, diagnostics, debug) | 57-backup, 98-local-cache, 85-diagnostics, 99-debug-mode, 60-cloud-backup | R | None |
| 38 | Settings: The Floor | 99-floor-settings | R | None |
| 39 | Settings: Models (AJ-E3812, new) | none yet | R | None (to build) |
| 40 | The Floor: list, menu, 3D office | 99-floor-list, 99-floor-menu | C | n/a |
| 41 | Pool wizard and its review | pre-kit code in `ui/src/screens/pools/`; no baseline in this tree | R | None (kit arrives with 0.4.6) |
| 42 | Pool canvas: diagram and Needs you | 97-pool-canvas | C | n/a |
| 43 | Pool canvas inspector: who leads, roles, on their own | 97-pool-canvas, 92-agent-tools | R | None |
| 44 | Pools list, Move to pool, pool sheets | 91-pools | C+R | None |
| 45 | Tasks board | 95-tasks | C | n/a |
| 46 | Switch wizard (target, what is carried, confirm) | 28-switch, 30-switchback, 31-redaction, 32-graph, 33-beta, 50-cross-switch | R | None |
| 47 | Switch set-up offers and handover told | 96-switch-setup, 97-handover-told | R | None |
| 48 | "Hit its limit" decision dialog | 89-limit-ready | R | None |
| 49 | New session dialog and launch advisor | 73-launch-advisor, 86-open-pack | R | None |
| 50 | Add an app chooser | 38-flows-cde, 91-more-tools | R | None |
| 51 | Add a fresh app | 71-add-account | R | Partial (two-step stepper only) |
| 52 | Add an API-key account (service account) | 94-service-accounts | R | None |
| 53 | First run: bring in your apps, found list, where we looked | 37-flows, 39-import, 66-first-run, 99-first-run-confidence | R | Partial (stepper) |
| 54 | First run: computer access | 66-first-run | R | Partial (stepper) |
| 55 | Log in dialog | 40-login | R | None |
| 56 | Copy settings into another account | 83-account-settings | R | None |
| 57 | Delete, forget, pack-secrets confirmations | 41-policy, 76-project-manage | R | None |
| 58 | Crash report and stats re-ask | 63-consent, 64-crash | R | None |
| 59 | Cloud recovery code and vault | 59-vault, 60-cloud-backup | R | None |
| 60 | Report a bug | 99-report-bug | R | None |
| 61 | New project sheet and project sync sheet | 82-project-sync, 76-project-manage | R | None |
| 62 | Identity mismatch, isolation offer, worktree offers | 51-identity, 52-worktree | R | None |
| 63 | Update available and release notes | 58-updates, 33-beta | C+R | None |

**Counts: 63 screens and dialogs. Calm 20. Rich 39 (one of them, Models, is still to build). Mixed 4 (rows 2, 4, 44, 63). Using the full kit: 0. Partial: 6 (rows 4, 28, 30, 51, 53, 54). Bare (None): 37 of the 43 rich or mixed rows.**

## 2. The worst 25 making-and-editing screens (re-ranked 2026-11-30, 0.5.4)

This is the list AJ-E3619 rebuilds, in this order. It replaces the 2026-11-18 ranking.

**How it was read:**
- Each row was read from the current baseline capture (`G/`, retaken 24 to 30 November) and the current code.
- **Opus** opened the captures for ranks 1 to 4 and 14 by eye.
- **Sonnet** opened the others (marked "S"); those verdicts were checked against the code.
- "Not opened" means no capture shows the screen; the reading is from code only.

**Mock-ups.** Ranks 1 to 3 have D-126 mock-ups in both themes, kept outside the repo (they show vendor logos) in `AIJuggler-design-refs/d126-rich-ui/`:
- rank 1: `notif-*.png`
- rank 2: `addapp-*.png`
- rank 3: `addacct-*.png`
- the kit itself: `kit-*.png`

Ranks 4 to 25 need mock-ups in both themes before they're built (D-126 point 3).

**Rule ids** are from `docs/design/DESIGN-SYSTEM.md`.

| Rank | Screen (code) | Capture | What fails against D-126 | The fix, in kit pieces |
|---|---|---|---|---|
| 1 | **Settings › Notifications** (`components/NotificationSettings.tsx`) | `G/84-notifications/settings-chosen-1280x800-dark.png` (Opus) | Ten switch rows in one flat card, not grouped (TGL-3). No pane title: a two-line grey intro is the first thing (SEC-2). No count of what's on. Nothing shows what an alert outside the app looks like, and there's no way to try one (D-126: "a live preview that looks like the result"). | `Section` "Tell me outside AI Juggler" with "n of 10 on" as its help. `RowList`s labelled Sessions, Accounts and This computer, each `ToggleRow` (TGL-1: takes effect at once). A `FlowPreview` labelled "Looks like this" on the right, showing the notification with Send a test. Quiet hours as a `ToggleRow` with two `TimeField`s. One `Alert` (info) for "None showing? Allow it in System Settings". Mock: `notif-*`. |
| 2 | **Add a fresh app** ("Add app"; `screens/FreshAccountStep.tsx`) | `G/71-add-account/fresh-1280x800-dark.png` (Opus) | A narrow column centred on an empty page (D-126 space). No tool card with its logo (RC-2). No live preview of the app being made (WIZ-8). The intro is two bold lines as heavy as the title (type scale). What gets copied is two muted lines and a ▸ instead of a list. The buttons sit inline in the form instead of a foot (BTN-3), with Close at the top right. | `FlowLayout` with no steps column. `StepMarks` "Name it · Sign in" in the header, `FlowHead` "Step 1 of 2". A tool card with `ToolLogo` 40 and "Change tool", then the name field. A `CheckRow` "Start with the same settings as" with its `Picker` and a `CarryList` of copied and never copied. An `Alert` (info) for the provider's terms. A `FlowPreview` with the app's line, four `PreviewLine`s with the edited one lit, and "Next: sign in now, or later". `FlowFoot`: Cancel and "Import from a folder instead…" on the left; "Add, sign in later" secondary; "Create and sign in" primary. Mock: `addapp-*`. |
| 3 | **Add an account: the tool chooser** ("Add account"; titled "Add an app" today; `screens/AddProviderSheet.tsx`) | `G/91-more-tools/add-account-chooser-1280x800-dark.png` (Opus) | A list of rows, each a small mark and the same secondary button, so nothing is chosen and the view has no primary (RC-1, BTN-1). Only Close at the foot. The tools not on this computer hide behind a bare "More". | `DialogFrame` size M. `RadioCards` in 2 columns, each a `ToolLogo` 40 with "Installed · CLI" or "Installed · desktop app and CLI". A "More tools · n not on this computer" card. Footer: "AI Juggler never sees your password", Cancel, and the primary "Continue with <tool>". Mock: `addacct-*`. |
| 4 | **Sign-in dialog** (`components/SignInPanel.tsx`, `LoginQueueCard.tsx`) | `G/40-login/card-logged_out-1280x800-dark.png` (Opus) | Four buttons wrap onto two rows: Sign in plus three equal secondaries (BTN-1). The steps are a numbered grey list (WIZ-1). A green monospace command is the loudest thing on screen (COL). The header has no logo (RC-2). | `ToolLogo` in the header. `StepMarks` for "Sign in · Follow its prompts · Back here". The command behind a `Disclosure` with Copy. Open page and Re-check as text actions. One primary. |
| 5 | **First run: your apps (the found list)** (`screens/FirstRunFoundRow.tsx`, `FirstRunToolGroup.tsx`) | `G/66-first-run/found-1280x800-dark.png` (S) | Bare checkboxes (TGL-2). A coloured dot where each app's logo belongs (RC-2). A narrow column with an empty right half. Five text links, Skip and the primary compete in the foot (BTN-1). | A `CheckRow` per found app, led by its `ToolLogo` (a terminal badge for a CLI), in a `RowList` per tool. A `FlowPreview` "What you'll see in Open now". `FlowFoot` with one primary; Look again and Add from another folder go in a menu. Retire FirstRun's own `StepMarks`. |
| 6 | **Switch set-up offers and Copy settings into another account** (`components/SwitchSetupList.tsx`, `AccountSettingsSheet.tsx`) | `G/96-switch-setup/can-set-up-dark.png` (S) | Bare checkboxes (TGL-2). Text tags ("Can copy", "Used here", "Needs a step from you"). Four or more outline buttons on every row (BTN-1). Nothing says what a tick does (PAT-SER-5). | `CheckRow`s in a `RowList`, each with an icon and one tag. A `CarryList` of copied and never copied. A `FactPanel` "What happens" at the foot. One shared fix for both screens. |
| 7 | **An app's Settings: Tidying up and Desktop sessions** (`pages/account/Settings.tsx`, the instance section) | `G/21-tiers/toggles-off-1440x900-dark.png` (S) | Checkboxes for settings that take effect at once, in rows that have icons (TGL-1, TGL-2). A five-line grey paragraph (SEC-2, COL-2). | `ToggleRow`s in a `RowList` under a `Section`. The paragraph becomes one help line plus "Learn more". |
| 8 | **Launch settings and keep-alive editor** (`components/ExpertSetup.tsx`, `EnvOverlayEditor.tsx`) | `G/41-policy/accounts-pack-secrets-1280x800-dark.png`, which shows this editor (S) | A dense in-card form: monospace key=value rows, a greyed Save, a trash and a Launch on every row, and no order of importance (BTN-1, FRM-1). | A `Section` with labelled fields (FRM-1). Variables behind a `Disclosure`. One Save in the card's foot. |
| 9 | **Add a machine (pairing) and the pair confirm** (`screens/PairingWizard.tsx`, `AccountMacsCard.tsx`) | `G/43-pairing/fail-locked-1280x800-dark.png`, `G/61-account-macs/compare-1280x800-dark.png` (S) | The steps are inline text with arrows (WIZ-1). Failures are two plain lines (ALR-1). The access levels are bare radios with no icons (RC-1, RC-2). "Both match" is a bare checkbox. | `StepMarks` (3 steps). `Alert` at its level. `RadioCards` "View only · Control" with icons. A `CheckRow` for the fingerprints. |
| 10 | **Identity mismatch** (`components/IdentityMismatchDialog.tsx`) | `G/51-identity/wrong-account-1280x800-dark.png` (S) | An amber ⚠ in the title (ALR-2). A filled accent block reads as a second primary (BTN-1). A grey key=value box. | `Alert` (needs you) at the top of the body. `RadioCards` with `ToolLogo`. A `FactPanel` for the facts. One primary. |
| 11 | **Isolation and worktree offer** (`components/IsolationOfferDialog.tsx`) | `G/52-worktree/offer-1280x800-dark.png` (S) | Bare radios in two boxes (RC-1, RC-2). The risk of sharing the checkout is said in grey. | `RadioCards` with icons and a `RecommendedTag` on "Own worktree". An `Alert` (needs you) when sharing is chosen. |
| 12 | **Hit its limit** (`components/LimitDialog.tsx`) | `G/89-limit-ready/limit-ready-dark.png` (S) | A full-width filled block and a full-width grey block of equal weight (BTN-1). No logo for the account it would continue on (RC-2). "See what carries over" links to nothing visible. | `RadioCards` with `ToolLogo` ("Continue on …", "Wait"). A `CarryList` in a `Disclosure`. One primary. |
| 13 | **Remote launch sheet** (`components/RemoteLaunch.tsx`) | `G/88-fleet-launch/remote-sheet-1280x800-dark.png` (S) | Plain tiles without logos or a chosen mark (RC-2, RC-5). Tiny "Runs on" pills. | `RadioCards` with `ToolLogo`. A `Segmented` for the machine. |
| 14 | **New session dialog** (`screens/NewSession.tsx`, `new-session/*`) | `G/73-launch-advisor/ok-1280x800-dark.png` (Opus) | The stated choice is the right structure, but the app's mark is 16 px (RC-2). Under More options, labels sit beside pickers in another style (FRM-1). The machine's fact is a muted bullet. "Advanced" is a disclosure inside a disclosure (SEC-3). | `ToolLogo` 32 in the stated line. More options as `PickRow`s in a `RowList`. The machine's room as a `Fact`. One fold, not two. |
| 15 | **Stop and clean-up confirmations** (`components/KillSheet.tsx`, `RemoteCleanup.tsx`) | `G/20-kill/verify-pid-1440x900-dark.png`, `G/48-remote-cleanup/confirm-1440x900-dark.png` (S) | Rich-compact (DLG-2): plain radios without icons (RC-2). The warning is bare text. The remote confirm is a paragraph. | `RadioCards` with icons. `Alert` (needs you) for unsaved state. A `FactPanel` or `CarryList` of what is touched. |
| 16 | **First run: bring in a folder** (`screens/FirstRun.tsx`, the import step) | `G/39-import/f-normal-1280x800-dark.png` (S) | A narrow column. A raw monospace file list. The primary floats in the form. | `FlowLayout` with a `FlowPreview` and a `CarryList` of what is copied and never touched. `ToolLogo`. `FlowFoot`. |
| 17 | **Settings › Advanced** (`AdvancedPane.tsx`, `BackupRestoreCard.tsx`, `DiagnosticsCard.tsx`, `CloudBackupPanel.tsx`, `FigureheadCloudCard.tsx`) | `G/57-backup/progress-…`, `G/85-diagnostics/preview-…`, `G/60-cloud-backup/panel-…` (S) | Backup and Restore are small greyed buttons under a grey paragraph (BTN-1). Raw JSON on the page. A card inside a card (CRD). | `ToggleRow`s. "What the zip holds" as a closed `FactPanel`. One primary per section. |
| 18 | **Monthly cap sheet and cards** (`components/BudgetCaps.tsx`) | `G/89-budget-caps/usage-caps-1280x800-dark.png` (S) | Edit and Remove have equal weight (BTN-1). The sheet doesn't preview what happens at 80 and 100 percent. | A `FactPanel` "What happens at 80% and 100%". Remove goes in the card's menu. |
| 19 | **Processes: automatic cleanup cards** (`components/SettingsSections.tsx`, `CleanupSettingsCard`) | seen behind `G/48-remote-cleanup/confirm-…` (S) | Three identical cards of small switches. No logo on their titles (RC-2). "Preview" is a text link. | `ToggleRow`s under `ToolLogo` headers. Preview as a secondary button. |
| 20 | **Cloud recovery code** (`components/RecoveryCodeSheet.tsx`) | `G/59-vault/recovery-code-1280x800-dark.png` (S) | A bare checkbox (TGL-2). An amber ⚠ in a grey box (ALR-1). The primary isn't clear. | `Alert` (needs you). A `CheckRow` for "I've saved it". One primary. |
| 21 | **Settings › Accounts, Desktop apps, Switching, Agent access** (`screens/settings/*Pane.tsx`) | not opened (no capture of their own) | By code, AccountsPane and AgentAccessPane use no kit pieces. Walk them first. | `ToggleRow` and `ToolLogo` rows under `Section`s. |
| 22 | **Update available, the Settings card** (`components/UpdatesCard.tsx`) | `G/58-updates/available-1280x800-dark.png` (S) | The notes sit in a flat box, and Install isn't a clear primary. H46 moved only the app-wide banner, not this card. | One primary, Install. The notes behind a `Disclosure`. |
| 23 | **Add an API-key account** (`screens/accounts/ServiceAccountSheet.tsx`) | `G/94-service-accounts/add-account-more-1280x800-dark.png` (S); the key step not opened | Its chooser is rank 3's. The key step was not seen. | Rank 3's chooser. The key field to FRM-1 to FRM-8, with an `Alert` for a failed check. |
| 24 | **New project and project sync sheets** (`screens/NewProjectSheet.tsx`, `components/ProjectSyncSheet.tsx`) | not opened (`G/82-project-sync` is a one-line crop) | Partly on the kit by code. No preview of the project being made. | A `FlowPreview` of the project. `Section`s. One primary. |
| 25 | **Delete, forget and pack-secrets confirmations** (`components/ConfirmSheet.tsx`, `DeleteInstanceDialog.tsx`, `PackSecretsCard.tsx`) | not opened (the `G/41-policy` captures show another screen) | Rich-compact. By code, plain text with no kit pieces. `PackSecretsCard` draws its own "Recommended" (TAG-5, RC-3). | An `Alert` and a `FactPanel` "What is deleted". `RecommendedTag`. One primary. |

**Just below the cut:**
- Report a bug (the public note deserves an info `Alert`)
- First run: computer access (one card on an empty canvas)
- Settings › Privacy and the crash re-ask
- The setup wizard's Meet Bot and Tour steps (no kit pieces by code; not opened)

**On the kit now and off the list:**
- the pool wizard and the pool canvas inspector in setup
- the switch wizard. Its leftovers are the turn-limit group's bare radios and an amber line for a plain fact (ALR-1); fix them when it is next touched.
- Settings › Sessions, The Floor, Keyboard and General
- account renewal
- Watches

**Capture folders whose names mislead**, so AJ-E3619 checks before editing:
- `G/83-account-settings/collapsed-dark.png` shows Add a fresh app.
- `G/41-policy/accounts-pack-secrets-…` shows the launch-settings editor.
- `G/92-agent-tools/…` shows the pool setup checklist.
- `G/82-project-sync/header-line-dark.png` is a one-line crop.

## 3. Recurring problems and the fixes that reach many screens

Each fix is a kit piece, built once before any screen is touched (D-126, "fixed once, at the token and component level").

The **Rank** column names the screens in §2 that each fix reaches.

| Fix | What it replaces | Rank |
|---|---|---|
| `ToggleRow`, `CheckRow` and `RowList`, under a `Section` (built) | Bare checkboxes; checkboxes used for settings that take effect at once; flat lists | 1, 5, 6, 7, 9, 17, 19, 20, 21 |
| `RadioCards` with `ToolLogo` or an icon, and one `RecommendedTag` (built; the tag added by E3618) | Bare radios, rows that each carry the same button, plain tiles, Recommended drawn three ways | 3, 9, 10, 11, 12, 13, 15, 25 |
| `FlowLayout` with `FlowHead`, and `StepMarks` or `FlowSteps` (FlowHead and the shared StepMarks added by E3618) | A narrow column on an empty page, steps as inline text, tiny pills | 2, 4, 5, 9, 16 |
| `FlowPreview` and `FlowPreviewStrip` (added by E3618) | No picture of the result | 1, 2, 5, 16, 24 |
| `FactPanel` "What happens" and `CarryList` (promoted and added by E3618) | Consequences hidden in grey paragraphs; "what carries over" with nothing to read | 6, 10, 12, 15, 16, 17, 18, 25 |
| `Alert` at its level, one per section (built) | Amber boxes and ⚠ glyphs for plain facts, failures as plain lines | 1, 2, 9, 10, 11, 15, 20, 23 |
| One filled primary in `FlowFoot` or `DialogFrame`'s footer (built) | Several equal buttons, primaries that float in a form | 3, 4, 5, 8, 10, 12, 14, 18, 20, 22 |
| `DialogFrame` for the 35 hand-made overlays (built; GAPS A2) | Each overlay's own frame, focus trap and buttons | 3, 9, 10, 11, 12, 13, 15, 20 |

**Token-level fixes still open, for a planned baseline round:**
- GAPS A5: map `text-xs` to `text-label` in `Button` and `Picker`.
- GAPS A6: one `Tag` instead of `Chip` and `Pill`.
- GAPS A7: a calm `Area` and a rich `Card`.

Each of these changes hundreds of call sites and most baselines. They belong in one deliberate round, not inside a screen's rebuild.

## 4. Settings > AI > Models (AJ-E3812)

This is a new rich screen and has no capture yet. Design it on the kit from the start: a RadioCard per model with its logo, a plain line on what it is good for, a size and cost line, and a live summary of what it will be used for; progressive disclosure for the rest. It must pass the mock-up in both themes before it is built, like the rest of AJ-E3618.

## 5. What this audit did not do

- **§1's "Kit?" column is the 2026-11-18 reading.** The Class column still stands. For every ranked screen, §2 carries today's reading. For the rest, use §0's adoption table and §2's "On the kit now" list.
- **Not opened.** Five ranked screens have no capture of their own (ranks 21, 23's key step, 24 and 25). They were read from code and get walked before they are rebuilt.
- **Light theme.** It was checked only on the kit page (`99-kit`) and the three mocked screens' mock-ups. The rebuilt screens are captured in both themes under AJ-E3619.
