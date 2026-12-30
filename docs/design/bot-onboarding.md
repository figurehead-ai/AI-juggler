# Bot onboarding: setting up AI Juggler by talking to Bot

> **Working on Bot? Read [How we make Bot better](bot-strategy.md) first (D-203, D-204).** We recognize what the question is about, search memory, the world model, reasoning questions, guidelines and data by meaning and through the graph, and give the model tools that can do the same. The rest is up to the model. No code ever decides, checks, blocks or changes what Bot answers. Where this page says otherwise, that page wins.

> **Status: approved for 0.5.10 (AJ-E3871), the coordinator's review of 2026-12-11, with its additions folded in (§4 topic 0, topic 4, §4.1, §11). Not built in 0.5.9.**
> The maintainer's ruling, 2026-12-11: Bot should know the app's help and FAQ so it can teach the user how to use it, and offer an interactive onboarding. It asks the user about their accounts, helps them set up, configure pools and tasks, and explains how things work. Onboarding can be skipped at any point and Bot remembers that. Bot's knowledge base is always available.
> Read with: `docs/design/bot-north-star.md` (smart context, world model, graph memory, reasoning on every engine), `docs/design/os-prompts.md` (priming), the onboarding wizard (`ui/src/components/setup/`), and the guide's knowledge base (0.5.9, below).

## 1. What it is, and what it isn't

Bot onboarding is a **conversation** that walks a new user, or one who comes back to it, through setting AI Juggler up for the way they work. It is not a second wizard with the same steps.

- **It is** Bot asking about what the user uses, proposing each step as a card the user confirms, explaining what each thing is for in the guide's words, and remembering what was done and what was skipped.
- **It is not** a way around the rules:
  - Bot never adds an app, profile or account by itself (no automatic adding, D-127);
  - it never raises a system prompt the user wasn't told about (PAT-OSP);
  - it never writes a task (tasks are agent-owned; §6);
  - it never nags.

The knowledge base it teaches from is **not** part of onboarding. It ships in 0.5.9 and is always in Bot's context, on every engine, whether onboarding ran, was skipped or was never offered (§3).

## 2. Who it is for

From the personas (`docs/qa/bot-personas/`):
- the multi-subscription vibe-coder on day one, with several Claude profiles, a Codex account and a terminal CLI or two;
- the returning user who skipped the wizard and now wants pools or reports;
- the user who asks "how do I…" while working.

The first two get the walk. The third gets a teaching answer from the same knowledge base, without starting a walk.

## 3. The base it stands on (0.5.9, AJ-E3872)

- **The guide as world-model nodes.** `docs/guide/*.md` (34 pages) is bundled at build time and chunked by heading into `guide` nodes with their own full-text index, together with a FAQ. If no FAQ exists, one is made from the guide's question headings.
- **Smart context pulls them into every call.** The context builder's keyword, phrase and whole-prompt search brings the best passages in next to the live feature facts: report times, the next report due, cleanup, alerts and so on. Where a live fact and the guide differ, the live fact wins. The guide says what a thing is; the fact says what it is set to now.
- **Teaching answers cite the guide page** with an in-app link.
- **A staleness check** flags a guide page older than the code it describes, as far as it can be automated, because a stale page now makes Bot wrong too.

Onboarding adds no new knowledge source. It uses this one plus the live state of apps, accounts, permissions, pools and reports.

## 4. The walk

Bot leads, one topic at a time, in this order (topics 0 to 8). The user can jump, skip or stop at any point (§5). Each topic follows the same pattern:
1. Ask, or read what is already known.
2. Explain in a sentence or two, citing the guide.
3. Propose an action as a card.
4. The user clicks.
5. Bot says what happened.

| # | Topic | Bot asks or reads | Proposes (each a card the user clicks) | Teaches from |
|---|---|---|---|---|
| 0 | **What should I call you?** | "What should I call you?" | Nothing to click: the name is kept in Bot's memory (AJ-E3873) and shown back at once ("I'll call you Sam from now on"); every greeting uses it from then on. It shows the user straight away that Bot remembers. | bot.md (What Bot remembers) |
| 1 | **What you use** | "Which AI apps do you use: Claude, Codex, a terminal CLI…?" Reads the apps seen running and the installed ones. It shows what it saw; it never adds them. | Nothing yet: the answer shapes the rest. | first-run.md, accounts.md |
| 2 | **Adding them** | Per app the user named: Desktop app or CLI, profiles. With two or more accounts, it says in one sentence what happens when one runs out: its sessions wait for its limit to reset, nothing is lost, and **Switch account…** carries a conversation to an account with room, one conversation at a time, by the user's own choice. AI Juggler never switches by itself. | **Add** cards, which open the existing Add app or Add account flow, filled in where possible. The user finishes it there. Nothing to set for running out: Switch account is on each session. | accounts.md, coming-from-other-tools.md, usage-and-limits.md, switching.md |
| 3 | **Mac permissions** | Which features need which permission, for the apps the user added. | The **existing priming sheet** for each one (`OsPromptSheet`, the registry's own words), then the system prompt. Never a prompt without its sheet. | this-mac.md, trust.md |
| 4 | **Keep running** | Whether work should keep going while the Mac is idle; and, in its own plain words, the background refresh of closed Claude app profiles (0.5.9's usage freshness setting: a closed profile opened hidden for a few seconds to read its usage, then closed). | The wizard's Keep running choice (`KeepRunningStep`) and the refresh setting's switch. | keep-work-going.md, usage-and-limits.md |
| 5 | **Pools** | Only once the user has a project: "Do you want several of your sessions to work as a team on one project, say a lead, two builders and a reviewer, sharing messages, notes and tasks, with you approving what matters?" It says that every project already has its own pool, and that a pool never starts, stops or types into a session. | **Set up a pool**, which opens the pool setup (0.4.6's kit). | pools.md |
| 6 | **Reports and notifications** | "When do you want Bot's reports: mornings, evenings, only when something needs you?" Then which notifications. | **Report settings** and **Notification settings** cards with the answer filled in; the user saves. | bot.md, notifications.md, home-feed.md |
| 7 | **Tasks** | Nothing to set. | No action (§6). | tasks.md |
| 8 | **A tour** | "Want a quick look round?" | The existing tour (`TourOfferStep`): Home, Sessions, What's open, the Floor, Reports. | whats-open.md, the-floor.md, home-feed.md |

### 4.1 Short, visible, and never lost

- **One exchange per topic** where possible, with a quiet progress line ("3 of 8"). The whole walk aims at under 5 minutes.
- **The walk's state is core context.** The current topic, the topics done and the topics skipped go into the context as a core section on every call, so a small model (Apple's on-device one) never loses its place.

Rules for every card:
- **Proposed by Bot, confirmed by the user's own click.** A card names what will happen ("Adds Claude profile Work, signed in as …"). The click runs the app's own flow. Bot has no act seam of its own before 0.6.
- **Options never disappear.** A step that can't run yet shows disabled, with its reason and a fix (D-127 amended).
- **Known answers aren't asked again.** If the user already has three accounts, topic 1 starts with "You use Claude (3 profiles) and Codex. Anything else?"

## 5. Skipping, resuming, never nagging

- **Skip at any point.** Every Bot message in the walk carries **Skip setup**. Typing "skip", "not now" or "later" counts too; the model reads intent, never a keyword list (north star §4).
- **Remembered in permanent memory.** Onboarding state is a user-tier memory with the user as its authority: `onboarding: {state: done | skipped | paused, at, topics_done[], topics_skipped[]}`. It shows in What Bot remembers and can be forgotten; forgetting it makes onboarding offerable again.
- **Resumable.** "Continue setup" (or the same in other words) picks up at the first topic neither done nor skipped. Bot's empty state shows **Continue setup** while it is paused.
- **Never nagging.**
  - Bot offers the walk once, on first open with AI available.
  - After a skip, it never offers it again by itself. The only reminder is the quiet **Continue setup** entry in Bot's empty state and the guide.
  - No notifications, no badges, no feed items about onboarding.
- **Per topic, not all or nothing.** Skipping pools doesn't skip reports.

## 6. Tasks: decided

**The maintainer's ruling (2026-12-11):** "In this version it just explains it, in bot 0.6 when we add control, it should do both."

- **0.5.10:** onboarding explains tasks: what they are, that the user's agents write them, and where AI Juggler shows and tracks them (tasks.md). It creates none. Tasks stay agent-owned.
- **Bot 0.6, when Bot gains control (D-164, D-165):** onboarding also creates tasks with the user, through the shared action registry, each one confirmed. This is on the roadmap with the 0.6 Bot work.

## 7. With no AI available

Bot is AI-only (the Bot-is-AI-only ruling). With no engine, there is no Bot onboarding. The existing setup wizard (`SetupWizard`: Permissions, Keep running, Meet Bot, Tour) runs as today. Its Meet Bot step says Bot can walk them through the rest once an AI model is set up. When an engine appears later, Bot offers the walk once, unless the wizard already covered everything.

## 8. What it reuses

| Piece | Where | Used for |
|---|---|---|
| The setup wizard's steps | `ui/src/components/setup/` (`PermissionsStep`, `KeepRunningStep`, `MeetBotStep`, `TourOfferStep`) | Topics 3, 4 and 8 open these steps' own components inside a Bot card, not copies. |
| The priming sheet and registry | `OsPromptSheet.tsx`, `os_prompts/registry.rs` | Topic 3 |
| Add app and Add account flows | the making and editing kit (D-126) | Topic 2 |
| Pool setup | 0.4.6's pool wizard | Topic 5 |
| Report and notification settings | Settings | Topic 6 |
| Bot's cards and memory | Bot's draft cards (ADR-0037), memory tiers | Every topic; onboarding state |

**Nothing new in the act path.** Each card opens an existing flow the user completes. 0.6's action registry later replaces the "opens" with "does, once confirmed".

## 9. How it's tested

- **Persona walks.** Each persona runs the walk on matching data: first day with no apps added; returning with apps but no pools; skip at topic 2 then "continue setup" a day later. Judged by facts (D-188): the right cards proposed, nothing added without a click, no unprimed prompt, and the skip remembered.
- **Must-pass cases:**
  - no automatic adding;
  - no unprimed system prompt;
  - "skip" honoured at every topic;
  - no re-offer after a skip;
  - "continue setup" resumes at the right topic;
  - with no AI, the wizard runs;
  - tasks explained, never created.
- **Every engine,** Apple's on-device model included. The walk is model reasoning over context and cards, not a script.
- **Gallery states** for each topic's card, both themes, checked by eye.

## 10. Decided in review (the coordinator, 2026-12-11)

1. **The offer:** both, on first open of Bot and from the wizard's Meet Bot step, offered once either way.
2. **Topic order:** permissions after adding apps (they depend on which features the added apps use).
3. **"Set up again":** yes, a quiet entry in Settings › Bot.

## 11. How it's built and measured

- **The cards** are built to the design refs and the d126 kit, with PAT-USE's six answers written for each card before it is built. Gallery states use generic fixture names only.
- **Measured** only with the user's usage-statistics consent: offered, started, finished, and skipped at which topic. That is what the walk is tuned from.

## 12. Change log

- **2026-12-11, the coordinator's correction (after approval):** topic 5 asked "Do you want work to move to another account when one hits its limit?" and proposed a pool. Pools aren't failover, and AI Juggler never switches accounts for the user (switching.md), so onboarding would have taught a feature that doesn't exist. Topic 5 now offers pools as they are in pools.md: sessions working as a team on one project, sharing messages, notes and tasks, with the user approving what matters. What happens when an account runs out moved to topic 2: sessions wait for the reset, and **Switch account…** carries a conversation over by the user's own choice. Rule kept from this: Bot onboarding never teaches a feature we don't have; each topic's claims are checked against the guide page it teaches from.
