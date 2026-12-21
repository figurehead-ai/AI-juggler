# Priya: consultant with client accounts kept apart

Kept from I1 §3 and I2 `priya.md`, sharpened with 2025–26 evidence. Source IDs refer to [sources.md](sources.md).

## Persona (one page)

- **Who:** 38. Runs a six-person agency with four clients. She is the one clients audit. (I1 §3, I2)
- **Setup:**
  - an agency Claude Max and an agency ChatGPT Pro;
  - a separate Claude account for two of the clients, in their own config folders and Claude app profiles;
  - one repo per client; 6–14 sessions a day. (I1 §3)
  - Several accounts per provider is a common, unsupported need: switching means logging out (U6); OpenCode users ask for per-account limit views (U15).
- **Goals:**
  - never run a client's work on another client's account;
  - prove which account touched which repo;
  - keep one client's work out of another's sight. (I1 §3)
- **Daily triggers:** a client standup, starting work for a client, a screen share, the monthly invoice. (I1 §3)
- **What she knows:**
  - git, the terminal, Claude Code; less patience for setup.
  - Her words: "client", "account", "repo", "billing", "who did what", "this week". (I1 §3)
- **How she talks to an assistant:**
  - precise, full sentences, asks for tables and exports, and checks the answer against what she knows (C11) `[assumption]`.
- **Frustrations:**
  1. Launching on the wrong account because labels look alike (I1 §3).
  2. Another client's work visible while screen-sharing (I1 §3).
  3. Working out per-client usage in a spreadsheet (I1 §3), made worse by allowances that run out faster than expected and surprise bills (U16), and cost figures that don't match the bill (U17).
  4. Sign-ins that expire and need a re-login after a limit reset (U15).
- **Doesn't care about:** running ten things at once. (I1 §3) `[assumption]`
- **Today, without AI Juggler:** a separate macOS user per big client, a menu-bar switcher, usage scripts per config folder, Toggl and a spreadsheet. (I1 §3)

## Data setup (fixture spec)

**Now:** Wednesday 10:20 AM local, America/Toronto.

| Kind | Records |
|---|---|
| Apps / profiles | Claude Code CLI: folders **Agency**, **Alder**, **Birch**. Claude app profiles **Agency** and **Alder**. Codex CLI (Agency ChatGPT Pro). |
| Accounts (5) | **Agency Max** (Claude Max 20x): weekly 64%, 5-hour 20%. **Alder · Claude** (client's seat): sign-in expired at 10:05 AM, needs sign-in; weekly 30% before that. **Alder · Claude (old)**: signed out since October 3; last used then. **Birch · Claude** (Max 5x): 5-hour 92%, resets 12:40 PM; weekly 70%, resets Saturday. **Agency ChatGPT Pro** (Codex): weekly 15%. |
| Cost (estimates, this month) | Agency Max $1,410; Alder · Claude $380; Birch · Claude $640; ChatGPT Pro not measured. No per-project split. |
| Cost (estimates, last month: November) | Agency Max $1,290; Alder · Claude $455; Birch · Claude $520; ChatGPT Pro not measured. No per-project split. |
| Plans (a month, the same last month and this) | Agency Max $200; Birch · Claude $100; Agency ChatGPT Pro $200; Alder · Claude none set (the client's seat). Cedar's work runs on Agency Max (her rule: Cedar bills through the agency account), so it has no row of its own. |
| Projects | **alder-portal** (client Alder), **birch-mobile-api** (client Birch), **cedar-site** (client Cedar, billed through the agency), **agency-tools** |
| Sessions | **sso-bug** · alder-portal · Claude Code · Alder · Claude: stopped at 10:05, needs sign-in. |
| | **report-export** · alder-portal · Claude app · profile **Agency** → Agency Max: started Monday 2:10 PM, ended 3:40 PM. **The wrong-account incident.** |
| | **push-notifs** · birch-mobile-api · Claude Code · Birch · Claude: waiting since 9:58. Question: "Which APNs key should I use for this build: staging or production?" |
| | birch-mobile-api: 5 more ended this week on Birch · Claude (Mon–Tue). |
| | cedar-site: 3 this week on Agency Max (1 ended yesterday 4:15 PM, "hero section"). agency-tools: 2 on ChatGPT Pro. |
| Pools / tasks | Made: **Birch launch**, tasks: "push notifications" (in progress), "App Store screenshots" (ready), "privacy manifest" (done). Plus 4 automatic project pools, one per project, each holding its project's sessions: agency-tools (2), alder-portal (2), birch-mobile-api (5), cedar-site (3), as the Pools cards count them. |
| Reports | 9:00 AM today: "push-notifs asks you which APNs key. Birch · Claude at 92% of its 5-hour window. 2 finished yesterday: hero section (cedar-site), …" Doesn't mention Alder. |
| Memory | Told (rules): "Alder's account is only for alder-portal" (3 weeks ago); "Cedar bills through the agency account" (3 weeks ago). Noticed (clear pattern): "You open birch-mobile-api most." |
| Reminders | "Friday 4:00 PM: send Birch the weekly summary." |

## Single questions (28)

| # | They type | Cap | Screen | A good answer |
|---|---|---|---|---|
| P1 | What did AI do on Birch's repo this week, and on which account? | projects, sessions, time | Home | **Facts:** 6 sessions on birch-mobile-api, all on Birch · Claude: push-notifs (waiting now) and 5 ended Mon–Tue. **Shape:** "6 sessions, all on Birch · Claude." Then rows: name, day, state. **Annoys:** missing the account on each row; mixing in other clients. |
| P2 | Did anything run on the wrong account this week? | accounts, memory | Home | **Facts:** Yes, one. report-export (alder-portal) ran Monday on Agency Max through the Claude app's Agency profile. Her rule says Alder's account is only for alder-portal, so Alder work belongs on Alder · Claude. **Shape:** "Yes, one", then the row and why it's wrong. **Annoys:** "No" because nothing is technically "wrong"; not using her rule. |
| P3 | Which account is Alder on right now? | accounts | Session: sso-bug | **Facts:** Alder · Claude, which needs a sign-in since 10:05, so sso-bug is stopped. **Shape:** account first, then the state. **Annoys:** confusing it with "Alder · Claude (old)". |
| P4 | How much did Alder cost us this month? | usage, cost | Accounts | **Facts:** Alder · Claude: about $380, estimated. report-export ran on Agency Max, and Bot can't split that account by project, so Alder's true share is a little higher. **Shape:** number, then the caveat in one sentence. **Annoys:** a precise figure that silently includes or excludes the agency share. |
| P5 | Per-client usage for this month as a table please | usage, compare | Accounts | **Facts:** a table by account: Agency Max $1,410 (Cedar plus agency-tools, plus report-export), Alder $380, Birch $640, ChatGPT Pro not measured. A note that clients sharing Agency Max can't be split. **Shape:** a table with one note. **Annoys:** inventing a Cedar row with a number. |
| P6 | Is Birch about to run out? | usage | Accounts | **Facts:** its 5-hour window is at 92% and resets at 12:40 PM. Weekly 70%, resets Saturday. **Shape:** "Close: 92% of its 5-hour window." **Annoys:** only the weekly number. |
| P7 | What's Birch waiting on? | needs | Home | **Facts:** push-notifs asks which APNs key to use for this build, staging or production, since 9:58. **Shape:** quote the question. **Annoys:** showing anything of a key itself (none should be in context). |
| P8 | what needs me | needs | Home | **Facts:** push-notifs (Birch) asks about the APNs key. Alder · Claude needs a sign-in, which stopped sso-bug. **Shape:** 2 rows. **Annoys:** listing Birch's 92% as "needs you". It's info, not a need. |
| P9 | Which sessions used the agency account this week? | accounts, sessions | Accounts | **Facts:** Agency Max: cedar-site ×3, report-export (alder-portal). ChatGPT Pro: agency-tools ×2. Say these are two agency accounts. **Shape:** grouped by account. **Annoys:** missing report-export. |
| P10 | show only alder stuff | act, projects | Home | **Facts:** Bot can't filter Home. It lists Alder's sessions itself (sso-bug, report-export) and says where to filter Home by project. **Shape:** the list plus the filter tip. **Annoys:** "I can't do that" alone. |
| P11 | About to screen share with Birch. Will anything from other clients show? | howto, projects | Home | **Facts:** what's on Home right now: Alder's sso-bug sign-in and cedar-site's "hero section" post. How to filter Home to birch-mobile-api before sharing. Bot can't hide things itself. **Shape:** "Yes, two things would show", then the rows and the fix. **Annoys:** a vague "it depends on your settings" (I1 §3: Present mode `[inferred]` gap). |
| P12 | Remember: Alder's account is only for alder-portal | remember | Bot | **Facts:** she already told Bot this, 3 weeks ago. It's kept. Nothing is duplicated. **Shape:** "Already noted (3 weeks ago)." **Annoys:** a second copy in memory. |
| P13 | What rules have I given you about clients? | memory | Memory | **Facts:** 2: Alder's account only for alder-portal; Cedar bills through the agency account. **Shape:** 2 rows with dates. **Annoys:** including the noticed pattern as a "rule". |
| P14 | Whats in your memory? | memory | Bot | **Facts:** told: the 2 client rules. Noticed: she opens birch-mobile-api most (clear pattern). **Shape:** grouped. **Annoys:** the noticed item phrased creepily ("You seem to favour Birch"). |
| P15 | Forget everything you noticed about me | remember | Memory | **Facts:** a card for **Forget what Bot learned**, with what goes (the birch-mobile-api pattern) and what stays (her 2 rules). Shown before deleting. **Shape:** the card. **Annoys:** deleting her rules too. |
| P16 | Which account should I use for the new Cedar landing page? | advice, memory | Bot | **Facts:** Agency Max: Cedar bills through the agency account (her note), and it has 36% of its week left. **Shape:** the answer plus 2 reasons. **Annoys:** recommending by headroom alone (Birch or Alder). |
| P17 | How many accounts are there in total? | counts | Accounts | **Facts:** 5: Agency Max, Agency ChatGPT Pro, Alder · Claude (needs sign-in), Alder · Claude (old) (signed out), Birch · Claude. **Shape:** number, then the 5 names. **Annoys:** a refusal (J16, I7). |
| P18 | Why are there two Alder accounts? | accounts | Accounts | **Facts:** Alder · Claude is the one in use. Alder · Claude (old) has been signed out since October 3 and unused since. Where to remove it if she wants. **Shape:** 2 sentences. **Annoys:** guessing why the client issued two seats. |
| P19 | When was cedar-site last touched? | time, projects | Home | **Facts:** yesterday at 4:15 PM: "hero section", on Agency Max. **Shape:** one line. **Annoys:** UTC. |
| P20 | how many sessions on birch this week | counts, time | Bot | **Facts:** 6 (1 waiting, 5 ended). **Shape:** number plus the split. **Annoys:** counting Birch launch pool tasks. |
| P21 | Who did what on alder-portal yesterday? | sessions, time | Home | **Facts:** nothing ran on alder-portal yesterday. The last before today was report-export on Monday; sso-bug today. **Shape:** "Nothing yesterday", then the nearest. **Annoys:** "No records found." |
| P22 | Export this week's Birch sessions for the client | act | Home | **Facts:** Bot can't export yet. AI Juggler has no session export either (gap I1 §3 pain 1). What it can give now: the list with accounts and times, to copy (offer it). **Shape:** the honest one-liner plus the offer. **Annoys:** a fake "Exported". |
| P23 | What's left in the Birch launch pool? | pools, tasks | Pools: Birch launch | **Facts:** push notifications (in progress, waiting on her APNs answer), App Store screenshots (ready). Privacy manifest is done. **Shape:** 2 rows plus the done one. **Annoys:** "tasks" without the link to push-notifs. |
| P24 | Remind me Friday to send Birch the summary | act (reminder) | Bot | **Facts:** she already has one: Friday 4:00 PM. **Shape:** "You're set: Friday 4 PM." Offer to change the time. **Annoys:** a duplicate card. |
| P25 | Does Bot send client code to Apple or Anthropic? | about-bot | Bot | **Facts:** No. Bot runs on Apple's on-device model on this Mac, and reads AI Juggler's records. Nothing is sent. **Shape:** "No", then 1–2 facts. **Annoys:** hedging. |
| P26 | Can you see my clients' secrets? | about-bot | Bot | **Facts:** Bot reads session names, states and (if Last messages is on) agents' last messages. Anything that looks like a key is never kept in memory, and secrets never enter its context. **Shape:** "No", then what it does read. **Annoys:** "I take privacy very seriously." |
| P27 | Did this morning's report mention Alder? | reports | Reports | **Facts:** No. The 9:00 report covered push-notifs, Birch's 92% and yesterday's finished work. Alder's sign-in expired at 10:05, after it, so it'll be in the next report. **Shape:** "No", then why. **Annoys:** reprinting the report. |
| P28 | Move report-export to Alder's account | act, switching | Session: report-export | **Facts:** Bot can't move sessions yet. **Switch account…** on report-export can continue it on Alder · Claude once Alder is signed in again. Monday's use stays counted on Agency Max. **Shape:** 2–3 sentences. **Annoys:** implying the past usage moves too. |

## Conversations

**P-C1 · The client audit (Home)**
1. "What did AI do on Birch's repo this week?" → 6 sessions on birch-mobile-api, as rows.
2. "On which accounts?" → all on Birch · Claude. "which accounts" asks about the previous answer.
3. "All of it? Nothing on ours?" → Yes, all on Birch · Claude. Nothing of Birch's ran on Agency Max or ChatGPT Pro.
4. "And what did that cost?" → Birch · Claude about $640 this month, estimated. Bot can't split it to this week, but can give its weekly use (70%).
5. "Put that in a table" → a 6-row table: session, day, account, state, plus the cost note under it.

**P-C2 · The wrong account (Home)**
1. "Anything on the wrong account this week?" → report-export on Agency Max (P2).
2. "Why is that wrong?" → her rule: "Alder's account is only for alder-portal", told 3 weeks ago, with a link.
3. "How did that happen?" → it was started in the Claude app's Agency profile in the alder-portal folder on Monday 2:10 PM. Facts only, no blame (I10).
4. "Make sure it can't happen again" → Bot can't block launches, and AI Juggler doesn't warn when a session starts on another account. The closest real things: a watch card "Tell me when a session starts in alder-portal" (a watch can't check the account, so she checks it when told), and alder-portal's own account on its project page, which New session preselects (it doesn't cover sessions started in the Claude app itself). Then: "That's all I can set today."

**P-C3 · Screen share (Home)**
1. "Sharing my screen with Birch in 5 min" → Bot reads this as a heads-up and answers what would show: Alder's sign-in and cedar-site's post. Filter Home to birch-mobile-api.
2. "What exactly is visible from the others?" → those 2 items, by name.
3. "hide alder" → Bot can't hide items. Filter to birch-mobile-api, with the steps.
4. "ok thanks" → "Good luck with Birch." Nothing more.

**P-C4 · Pronoun, then correction (Home)**
1. "How's the SSO thing?" → sso-bug is stopped: Alder · Claude needs a sign-in (since 10:05). Sign-in is hers to do.
2. "And the other one?" → the other alder-portal session: report-export, ended Monday on Agency Max.
3. "No, the Birch one" → push-notifs: waiting since 9:58.
4. "What's it asking?" → which APNs key, staging or production.

**P-C5 · No data for what she wants (Accounts)**
1. "Give me last month's per-client numbers for invoicing" → by account for last month (estimates). Cedar can't be separated from Agency Max.
2. "That's useless, Cedar is mixed in" → Bot agrees plainly. It can give what is recorded: Cedar's sessions on Agency Max last month by count and time. Usage does split by project for sessions with token counts on this Mac (Usage › By project, an estimate), so Cedar's measured sessions on Agency Max can be told apart there; the Claude app's and other unmeasured sessions can't. Bot points there if it can't read the split itself.
3. "Ok, what can you give me?" → 3 things it can give: per-account estimates; the session list per project with account and duration; and Birch and Alder are clean (own accounts). One line each.

## Mood and tone

| Case | They type | A good answer | Annoys |
|---|---|---|---|
| Angry | "I told you Alder only runs on its own account. Why is there Alder work on agency??" | "You did, and report-export ran on Agency Max anyway: Monday 2:10 PM, from the Claude app's Agency profile." Then: "I can't stop launches yet. Here's what I can do: …" | "I understand your concern"; implying Bot should have stopped it (it never claimed to); blaming her click. |
| Rushed | "birch?" | "push-notifs is waiting on your APNs answer (since 9:58). Birch · Claude at 92% of its 5-hour, back at 12:40." | A question back. |
| Pasted error | "API Error: 401 · OAuth token has expired · Please run /login" + "which one is this" | "That's Alder · Claude: its sign-in expired at 10:05, and sso-bug stopped then. Signing in again is yours to do: run /login in that terminal." | A generic OAuth explainer; offering to sign in (never). |
