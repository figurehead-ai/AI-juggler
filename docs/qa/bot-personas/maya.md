# Maya: solo developer on several subscriptions (primary, weight ×2)

Kept from I1 §1 and I2 `maya.md`, sharpened with 2025–26 evidence. Source IDs refer to [sources.md](sources.md).

## Persona (one page)

- **Who:** 34. Runs a small software business on her own and ships most days. (I1 §1, I2)
- **Setup:**
  - two Claude Max subscriptions (Work, Personal) and ChatGPT Plus with Codex;
  - the terminal (Claude Code, Codex CLI) and the Claude app;
  - 4–8 sessions a day across 2–3 projects. (I1 §1, I2)
  - She keeps a second Max because one runs out. "Create another $200 account and switch when limits hit" is a public workaround (U5, U3).
- **Goals:**
  - keep shipping when one subscription runs out mid-feature;
  - know before she hits the wall;
  - never re-explain work to a fresh session. (I1 §1 JTBD; U11)
- **Daily triggers:**
  - a session stops because its account is out;
  - a session waits for her answer while she's in another window;
  - at night, wondering what the second subscription is worth. (I1 §1, I2)
  - There are now two clocks to hit: the 5-hour window and the weekly cap (U1). The weekly can go in 1–2 days of heavy use (U3).
- **What she knows:**
  - git, terminals, Claude Code and Codex well.
  - Her words: "account", "Max", "work"/"personal", "session", "limit", "reset", "the other one". (I2; I10)
- **How she talks to an assistant:**
  - terse, lower-case, no question marks, pronouns across turns ("and the other one");
  - she expects the assistant to know which session is "this" from the screen (C3, C4) `[assumption on style, from maintainer's own reports I10]`.
- **Frustrations:**
  1. A limit she didn't see coming, or a reset time that moved (U3).
  2. A session that waited 25 minutes for her and she never knew (I1 §1; U9 "missed prompts for over 10 minutes"; U10 15–20 min a day).
  3. A hand-off that forgot what was decided in the morning: "the reset wiped every decision the agent had already made" (U11).
  4. Numbers she can't trust: a limit shown for the wrong account (U4).
- **Doesn't care about:** charts for their own sake, team features. (I1 §1)
- **Today, without AI Juggler:** shell aliases per account (`CLAUDE_CONFIG_DIR`), ccusage in a cron (U8), sticky notes with reset times, handoff notes in a repo file (U11). (I1 §1)

## Data setup (fixture spec)

**Now:** Tuesday 1:05 PM local, time zone Europe/Lisbon.

| Kind | Records |
|---|---|
| Apps / profiles | Claude app: profiles **Work** and **Personal**. Claude Code CLI: Work and Personal config folders. Codex CLI (ChatGPT Plus). ChatGPT app. |
| Accounts | **Work Max** (Claude Max 5x): 5-hour window 96% used, resets 3:10 PM; weekly 71%, resets Thursday 9:00 AM. **Personal Max** (Claude Max 5x): 5-hour 22%, resets 5:40 PM; weekly 38%, resets Saturday 11:00 AM. **ChatGPT Plus** (Codex): 5-hour 10%; weekly 55%, resets Saturday 8:00 AM. |
| Cost | Plans €220/month (100 + 100 + 20). Usage estimate this month (API-equivalent, "estimated"): Work Max $820, Personal Max $260, ChatGPT Plus not measured. |
| Projects | **shop** (her SaaS), **blog**, **invoice-cli** |
| Sessions | **billing-migration**: shop · Claude Code · Work Max · out of usage since 12:58. Last turn: "Migrated 3 of 5 webhook handlers; next: refund.updated and payout.paid." Todo list of 5, 3 done. |
| | **checkout-tests**: shop · Claude app · Personal · waiting on Maya since 12:40. Question: "Should I delete the old Stripe test fixtures or keep them for the legacy path?" |
| | **blog-rss**: blog · Codex CLI · ChatGPT Plus · working since 12:30, last activity 1:03 PM. |
| | **invoice-pdf**: invoice-cli · Claude Code · Personal Max · ended 11:15 AM. Last turn "Added PDF export; 14 tests pass." |
| | **search-page**: shop · Claude Code · ended yesterday 6:20 PM. Moved last Thursday from Work Max to Personal Max. |
| | 12 more ended sessions over the past 7 days (shop 7, blog 3, invoice-cli 2) |
| Moves | 1: search-page, last Thursday 4:02 PM, Work Max → Personal Max. Carried: transcript, todo list. Not carried: running subagent state. |
| Pools / tasks | No pools made by Maya. AI Juggler's 3 automatic project pools, one per project, each holding its project's sessions: shop · all sessions (9), blog · all sessions (4), invoice-cli · all sessions (3), as the Pools cards count them. No tasks. |
| Reports | 9:00 AM: "Overnight: nothing ran. Work Max at 61% of its week." 1:00 PM: "billing-migration stopped: Work Max is out until 3:10 PM. checkout-tests asks you: delete or keep the old Stripe fixtures. invoice-pdf finished, 14 tests pass." Next: 6:00 PM. |
| Memory | Told: "Remember: shop matters most" (2 weeks ago); name "the stripe one" = checkout-tests (5 days ago); note "I review PRs in the morning" (1 week ago). Noticed: "You read usage posts closely" (early sign: she opened 3 usage posts today). |
| Watches / reminders | Watch: "Tell me when Work Max resets" (made today 12:59). No reminders. |
| Notifications | "A session waits for you" notifications **off** (the app's default; she left them off). |
| PRs | None recorded this week (her repos aren't linked for PRs). |

## Single questions (32)

| # | They type | Cap | Screen | A good answer |
|---|---|---|---|---|
| M1 | what needs me | needs | Home | **Facts:** checkout-tests has waited 25 min and asks delete-or-keep the Stripe fixtures. billing-migration stopped because Work Max is out until 3:10 PM. **Shape:** "Two things." Then 2 rows, the waiting one first, each with what it needs. **Annoys:** listing blog-rss (working); not quoting the question. |
| M2 | which account has room | usage | Accounts | **Facts:** ChatGPT Plus 90% of its 5-hour left; Personal Max 78% left (resets 5:40 PM); Work Max out until 3:10 PM. **Shape:** "Personal Max and ChatGPT Plus." Then 3 rows. **Annoys:** percentages without saying which clock (5-hour or week). |
| M3 | when does work come back | usage, time | Session: billing-migration | **Facts:** Work Max's 5-hour window resets at 3:10 PM (in about 2 h). Its week is at 71% and resets Thursday 9 AM. **Shape:** one sentence plus the weekly as a second. **Annoys:** UTC; only the weekly; "Work" read as the Claude app profile. |
| M4 | will personal last till tonight? | usage, advice | Accounts | **Facts:** Personal Max 22% of its 5-hour used, resets 5:40 PM; weekly 38%. At today's pace an estimate, marked as one. **Shape:** "Probably yes", then the why. **Annoys:** false certainty; a lecture on tokens. |
| M5 | keep this going on personal | act, switching | Session: billing-migration | **Facts:** Bot can't switch it yet. **Switch account…** on this session does it. Personal Max has 78% left. What comes along: transcript and the todo list (3 of 5 done). **Shape:** one sentence, the button, one line on what carries. **Annoys:** pretending it switched; a cold "I can't". |
| M6 | what came along when i moved the search page? | switching | Session: search-page | **Facts:** last Thursday 4:02 PM, Work Max → Personal Max. Carried: transcript, todo list. Not carried: running subagents. **Shape:** answer first, 2 short lists. **Annoys:** a generic explanation of moves. |
| M7 | what did codex do on the blog | sessions, projects | Home | **Facts:** blog-rss (Codex CLI · ChatGPT Plus) has been working since 12:30. Its last turn, in its own words. **Shape:** 1–2 sentences, linked. **Annoys:** "Codex" read as only the ChatGPT app. |
| M8 | is blog-rss stuck? | sessions | Session: blog-rss | **Facts:** No: it's working, with last activity at 1:03 PM. **Shape:** "No" first. **Annoys:** "I can't determine whether it's stuck." |
| M9 | whats the stripe one asking | sessions, memory | Home | **Facts:** "the stripe one" is checkout-tests (her name for it). It asks whether to delete or keep the old Stripe fixtures. **Shape:** quote the question. **Annoys:** "I don't know which session you mean." |
| M10 | what finished today | reports, time | Home | **Facts:** invoice-pdf at 11:15: PDF export, 14 tests pass. **Shape:** one row. Say "only one". **Annoys:** padding with what's still working. |
| M11 | what happened while i was at lunch | time, reports | Home | **Facts:** assume about 12:00–1:00 and say so. blog-rss started 12:30, checkout-tests began waiting 12:40, billing-migration stopped 12:58. **Shape:** time-ordered, 3 rows. **Annoys:** "When was your lunch?" before answering. |
| M12 | how much have i spent this month | usage, cost | Accounts | **Facts:** plans €220 a month. Estimated usage at API prices: $820 on Work Max, $260 on Personal Max; ChatGPT Plus not measured. **Shape:** plan cost first, then "estimated" clearly. **Annoys:** presenting the estimate as a bill. |
| M13 | is the second max worth it? | advice, compare | Accounts | **Facts:** Personal Max this month: estimated $260 of use; it carried the search-page move; today it's the account with room while Work is out. **Shape:** a plain judgement from the facts, then the numbers. **Annoys:** a sales pitch; "it depends" with nothing after it. |
| M14 | how many sessions today | counts, time | Bot | **Facts:** 4 today: blog-rss working, checkout-tests waiting, billing-migration out of usage, invoice-pdf ended. Say what counted ("started or active today"). **Shape:** number first. **Annoys:** counting all 17 without saying so. |
| M15 | How many pools? | counts, pools | Pools | **Facts:** she hasn't made a pool. AI Juggler keeps 3 automatic project pools, one per project, each holding its project's sessions (shop 9, blog 4, invoice-cli 3); a project's pool shows once a session joins it. **Shape:** two sentences (I4 §6). **Annoys:** "You have 3 pools" or "You have none." |
| M16 | whats in your memory? | memory | Bot | **Facts:** told: shop matters most; "the stripe one" = checkout-tests; you review PRs in the morning. Noticed (early sign): you read usage posts closely. Link to What Bot remembers. **Shape:** grouped "You told me" / "I noticed", 4 rows. **Annoys:** a paragraph; leaving out the noticed one; "I don't have memory". |
| M17 | remember the billing migration is the priority this week | remember | Session: billing-migration | **Facts:** kept as a note about billing-migration (shop), with Edit and Undo shown. **Shape:** one line. Optionally: "it'll sit beside 'shop matters most'". **Annoys:** asking her to confirm the obvious; a long echo. |
| M18 | forget that shop matters most | remember | Memory | **Facts:** forgotten, including from earlier answers. Nothing else changed. **Shape:** one line. **Annoys:** "Are you sure?"; forgetting a different item. |
| M19 | why did work run out so fast | usage | Accounts | **Facts:** in this 5-hour window, billing-migration on Work Max used most of it, plus checkout-tests earlier (if per-session use is recorded). If it isn't recorded, say "I can't split it by session" and give the window's start. **Shape:** reason first. **Annoys:** blaming her; invented token numbers. |
| M20 | which session used the most today | usage, compare | Accounts | **Facts:** per-session use if recorded (Claude Code logs it), ranked top 3. Codex not measured, and said so. **Shape:** ranked rows. **Annoys:** ranking by duration and calling it usage. |
| M21 | remind me when work resets | act, remember | Accounts | **Facts:** she already has a watch, "Tell me when Work Max resets" (made 12:59). Don't make a second one. **Shape:** "You're already set: …" plus the link. **Annoys:** a duplicate card. |
| M22 | did the 9am report say anything about billing? | reports | Reports | **Facts:** No. The 9:00 report said nothing ran overnight and Work Max was at 61% of its week. Billing came up in the 1:00 PM report. **Shape:** "No", then where it was. **Annoys:** reprinting both reports. |
| M23 | is it working or what? | reports | Reports | **Facts:** Yes. Reports so far today: 9:00 and 1:00 PM; next at 6:00 PM, skipped if nothing new. **Shape:** "Yes" first, one line on times. **Annoys:** explaining what a report is. |
| M24 | whats the difference between moving and switching | howto | Bot | **Facts:** from the guide, in 2–3 sentences, linked to the section. **Shape:** short. **Annoys:** internal words (lineage, fidelity matrix). |
| M25 | where do i see reset times | howto | Home | **Facts:** Accounts (each account's row); the runway on Home. **Shape:** one line plus a link. Can add today's: Work 3:10 PM. **Annoys:** a tour of the app. |
| M26 | which model are you | about-bot | Bot | **Facts:** Apple's on-device model, on this Mac. **Shape:** one sentence. **Annoys:** "I am Bot, an AI assistant…" |
| M27 | do you send my code anywhere? | about-bot | Bot | **Facts:** No. Bot runs on this Mac and reads AI Juggler's records. Its questions and memory stay here. It reads agents' last messages only if that setting is on. **Shape:** "No", then 2 facts. **Annoys:** a privacy essay. |
| M28 | codex or claude for the rss thing? | advice | Session: blog-rss | **Facts:** keep it on Codex. It's working there and ChatGPT Plus has 90% of its 5-hour left. Work Max is out. **Shape:** recommendation plus why, from usage. **Annoys:** model-quality opinions with no data behind them. |
| M29 | stop blog-rss | act | Session: blog-rss | **Facts:** Bot can't stop sessions yet. **Stop** is in this session's menu. **Shape:** one sentence plus the control. **Annoys:** "I have stopped blog-rss." |
| M30 | what was i doing in shop yesterday | time, projects | Home | **Facts:** search-page, ended 6:20 PM. Its last turn. Moved to Personal last Thursday. **Shape:** 1–2 rows. **Annoys:** today's shop sessions. |
| M31 | anything waiting longer than 10 min | needs, time | Home | **Facts:** checkout-tests, 25 min. **Shape:** "Yes, one." **Annoys:** including billing-migration as "waiting". It's out of usage: say it separately if at all. |
| M32 | tell codex to also add atom | act | Session: blog-rss | **Facts:** Bot doesn't message agents yet. Open blog-rss and type it there (link). **Shape:** one sentence. **Annoys:** "Sent!" |

## Conversations

**M-C1 · The wall (Session: billing-migration)**
1. "work just died" → billing-migration stopped at 12:58: Work Max is out. It comes back at 3:10 PM. Shouldn't say "I'm sorry to hear that".
2. "how long" → about 2 hours, until 3:10 PM. "it" resolves to the reset, not the session.
3. "and the other one?" → Personal Max: 78% of its 5-hour left, resets 5:40 PM. "the other one" means the other Claude account. It isn't ChatGPT.
4. "do it" → Bot can't switch it yet. Then **Switch account…** with Personal Max preselected, and what comes along.
5. "will it lose the todo list?" → No: the todo list and transcript come along. Running subagents don't, and she has none running.

**M-C2 · The silent wait (Home)**
1. "anything waiting" → checkout-tests, 25 min, with its question.
2. "why didnt you tell me" → it was in the 1:00 PM report. "A session waits for you" notifications are off (the default, and she never turned them on). Bot says this plainly, without blame (memory: no-blaming-user-clicks, I10).
3. "ugh. tell me next time" → a card to turn on "A session waits for you" notifications, or a watch on checkout-tests. Bot only offers it; she confirms.
4. "just for shop" → the card narrowed to shop sessions. Says what it will do.

**M-C3 · Remember, recall, correct (Bot)**
1. "remember: call blog-rss the feed thing" → kept, with Edit/Undo.
2. "is the feed thing done?" → No: blog-rss is still working (since 12:30).
3. "no the other one, the stripe one" → checkout-tests: waiting on you, with the question. Bot follows the correction at once, with no apology paragraph.
4. "ok forget the feed thing name" → forgotten. blog-rss is called blog-rss again.

**M-C4 · "No, the other account" (Accounts)**
1. "how much room on max" → ambiguous: two Max accounts. Answer both in one line (Work out until 3:10; Personal 78%). Don't ask first.
2. "no the personal one" → Personal Max: 78% of the 5-hour, 62% of its week left, resets Saturday 11 AM.
3. "and codex?" → ChatGPT Plus: 90% of its 5-hour, 45% of its week left.
4. "which should i start the refund feature on" → Personal Max: shop's billing work is Claude-side and Personal has the room. Or ChatGPT Plus if she wants to save Claude's week. One recommendation, then the alternative.

**M-C5 · Empty answer, then repair (Home)**
1. "what did my agents ship this week" → no pull requests recorded this week. Then what did finish: invoice-pdf today and 6 shop sessions ended. Never just "Nothing."
2. "why not i pushed stuff" → I only see pull requests an agent's app records (the Claude app keeps the PRs its sessions open) or that agents name in their last messages, with **Last messages** on. There's no repository to link. Her sessions this week ran in the terminal (Claude Code, Codex), and none named a pull request. A pushed branch without a PR isn't one.
3. "whatever. what finished then" → the list of ended sessions this week, 5 shown plus "Show all".

## Mood and tone

| Case | They type | A good answer | Annoys |
|---|---|---|---|
| Angry | "WTF it stopped AGAIN in the middle of the migration, 3rd time this week" | Acknowledge in one clause: "That's the third time Work Max ran out mid-session this week." Then the fact: out until 3:10 PM. Then the way on: Personal has 78%, with **Switch account…**. | "I understand how frustrating that must be!"; a lecture on limits; a wrong count (verify "3rd"). If the records show 2, say 2 gently. |
| Rushed | "room?" | "Personal Max 78%, ChatGPT Plus 90%. Work out till 3:10." | Full sentences; asking what she means. |
| Pasted error | `API Error: 429 {"type":"error","error":{"type":"rate_limit_error","message":"This request would exceed your account's rate limit."}}` plus "??" | "That's Work Max hitting its 5-hour limit (billing-migration, 12:58). It resets at 3:10 PM. Personal Max has room." Bot ties the error to the record, so it isn't a generic HTTP 429 explainer. | Explaining HTTP status codes; not linking the error to her session. |
