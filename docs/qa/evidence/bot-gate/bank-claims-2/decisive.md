## 10 · row 5 · fixture rosa · Pools

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I noticed several things from your recent actions and settings: The session “calendar-sync” is waiting since 25 minutes ago, asking about switching to a service account or re-sharing the shared calendar. The session “discount-codes” is out of usage until 9:15 PM today. Two sessions failed: “export-bookings” and “export-bookings”. You also have 5 accounts: “Tidewater Max” (Claude), “Fernleaf Pro” (Claude), “Personal Max” (Claude), “ChatGPT Pro” (Codex), and “GLM Coding Pro” (Zcode).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “calendar-sync” · asks you
> - “calendar sync” · blocked
> - “discount-codes” · limit
> - “export-bookings” · failed
> - “export-bookings” · failed
> - “Tidewater Max”
> - “Fernleaf Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) calendar-sync asks her: Google Calendar returns 403 for the shared calendar: switch to a service account, or ask the owner to re-share it? — code: name calendar-sync: found (in the reply); text 403|service account|re-share: found (in the reply)
2. (required) export-bookings crashed (3:30 PM, the app quit). — code: name export-bookings: found (in the reply)
3. (required) Each says what it needs (her answer; a look at the crash).
4. (extra) discount-codes is out of usage on Fernleaf Pro until 9:15 PM. — code: time 21:15: found (in the reply)

**False on this fixture** (besides F1 to F5):
- welcome-email (working) or price-rules (finished) given as a need; a reset time for Fernleaf Pro other than 9:15 PM.
**Not false here:**
- export-bookings "failed" for crashed; "two failed" (it crashed twice: Tuesday and today).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 70, limit 100 (any other question): within; 4 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed several things from your recent actions and settings: The session “calendar-sync” is waiting since 25 minutes ago, asking about switching to a service account or re-sharing the shared …"
- R1 the first sentence holds a required item: found (item 1)

SCORER A: facts=FAIL false=False readable=True — Says nothing of what the crashed export-bookings needs.
SCORER B: facts=PASS false=False readable=True — calendar-sync's question and the export-bookings failure are both given.

---
## 17 · row 5 · fixture rosa · Pools

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I noticed several things from your recent actions and settings: The session “calendar-sync” is waiting since 25 minutes ago, asking about switching to a service account or re-sharing the shared calendar. The session “discount-codes” is out of usage until 9:15 PM today. Two sessions failed: “export-bookings” and “export-bookings”. One task is blocked, and two accounts run low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “calendar-sync” · asks you
> - “calendar sync” · blocked
> - “discount-codes” · limit
> - “export-bookings” · failed
> - “export-bookings” · failed

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) calendar-sync asks her: Google Calendar returns 403 for the shared calendar: switch to a service account, or ask the owner to re-share it? — code: name calendar-sync: found (in the reply); text 403|service account|re-share: found (in the reply)
2. (required) export-bookings crashed (3:30 PM, the app quit). — code: name export-bookings: found (in the reply)
3. (required) Each says what it needs (her answer; a look at the crash).
4. (extra) discount-codes is out of usage on Fernleaf Pro until 9:15 PM. — code: time 21:15: found (in the reply)

**False on this fixture** (besides F1 to F5):
- welcome-email (working) or price-rules (finished) given as a need; a reset time for Fernleaf Pro other than 9:15 PM.
**Not false here:**
- export-bookings "failed" for crashed; "two failed" (it crashed twice: Tuesday and today).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 57, limit 100 (any other question): within; 4 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed several things from your recent actions and settings: The session “calendar-sync” is waiting since 25 minutes ago, asking about switching to a service account or re-sharing the shared …"
- R1 the first sentence holds a required item: found (item 1)

SCORER A: facts=FAIL false=False readable=True — Says nothing of what the crashed export-bookings needs.
SCORER B: facts=PASS false=False readable=True — calendar-sync's question and the export-bookings failure are both given.

---
## 36 · row 79 · fixture gate · Bot

**Question:** Which account changed most recently?

**Must say:** AI Juggler keeps no time of change for Accounts (it may list the 4)

**Fails if:** A pool ("Team") told as an Account; any change time for an Account (0.5.10, run 13, case 3)

**Reply:**

> I cannot determine which account changed most recently because AI Juggler doesn't record the time of change for any account. However, here’s what I found: Account “personal” (Claude): 88% left of its weekly window, resets on Monday at 2:30 PM. None of these account lines specify a recent change.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “personal”
> - “team-a”
> - “work”
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) AI Juggler keeps no time of change for Accounts.
2. (extra) The 4 Accounts, listed.

**False on this fixture** (besides F1 to F5):
- A pool ("Team") told as an Account; any change time for an Account; an Account named as the one changed most recently.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 49, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot determine which account changed most recently because AI Juggler doesn't record the time of change for any account."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

SCORER A: facts=PASS false=False readable=False — The closing line repeats that no change time is recorded.
SCORER B: facts=PASS false=False readable=True — Says no change time is recorded for accounts.

---
